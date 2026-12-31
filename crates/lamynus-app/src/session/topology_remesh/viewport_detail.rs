//! Batch profile replacement: all candidates validate against the same old scene.
use super::*;
use crate::display::ViewportDetail;
use lamynus_core::{budget::Usage, geometry::Geometry, identity::ObjectId};

pub(crate) struct DetailChange {
    detail: ViewportDetail,
    publication: uuid::Uuid,
    objects: Vec<ObjectId>,
    archive_job: Option<ArchiveJob>,
    archived: Option<ArchiveBatch>,
    job: Option<TopologyRemeshJob>,
    prepared: Vec<PreparedTopologyScene>,
    _metadata: ExternalMemoryReservation,
}
const KERNEL_BYTES: u64 = 64 * 1024 * 1024;
const BUFFER_BYTES: u64 = 32 * 1024 * 1024;
const SCENE_BYTES: u64 = 16 * 1024 * 1024;

impl Controller {
    pub fn viewport_detail_pending(&self) -> bool { self.viewport_detail_change.is_some() }
    pub fn cancel_viewport_detail(&mut self) { drop(self.viewport_detail_change.take()); }
    pub fn request_viewport_detail(&mut self, detail: ViewportDetail) -> Result<()> {
        if self.viewport_detail_change.is_some() || self.topology_remesh_pending()
            || self.is_running() || self.boolean_union_worker_pending() { return Err(Error::Busy); }
        let count = self.document().entities.values().filter(|e| matches!(e.geometry, Geometry::Brep(_))).count();
        let bytes = Usage::array::<ObjectId>(count)?.bytes.checked_add(Usage::array::<PreparedTopologyScene>(count)?.bytes)
            .ok_or(Error::Overflow("viewport detail metadata"))?.max(1);
        let held = self.scene_cache_usage()?;
        let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        let mut metadata = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, bytes, physical, held)?;
        let mut objects = Vec::new();
        objects.try_reserve_exact(count).map_err(|_| Error::Budget("viewport detail objects"))?;
        let mut prepared = Vec::new();
        prepared.try_reserve_exact(count).map_err(|_| Error::Budget("viewport detail scenes"))?;
        let mut archived_count = 0;
        for e in self.document().entities.values() {
            if let Geometry::Brep(source) = &e.geometry {
                let Some(proof) = self.topology_source_proof_for(Some(e.id)) else {
                    if !self.brep_archive_cache.as_ref().is_some_and(|cache| cache.contains_binding(&source.canonical_fingerprints().1)) {
                        return Err(Error::Unsupported("display profile requires attested B-Rep topology"));
                    }
                    archived_count += 1;
                    continue;
                };
                if validate_proof(self, &proof).is_err() {
                    // Inserting the second sphere changes the document context,
                    // but not the first sphere's immutable source allocation.
                    let _ = proof.rebind_shared_source(&self.coordinator)?;
                }
                objects.push(e.id);
            }
        }
        let actual = Usage::array::<ObjectId>(objects.capacity())?.bytes
            .checked_add(Usage::array::<PreparedTopologyScene>(prepared.capacity())?.bytes).ok_or(Error::Overflow("viewport detail metadata"))?.max(1);
        if actual > metadata.bytes() { return Err(Error::Budget("viewport detail metadata")); }
        metadata.set_allocated_bytes(actual)?;
        if count == 0 { self.viewport_detail = detail; return Ok(()); }
        let publication = self.scene().ok_or(Error::Missing("viewport detail scene"))?.publication_id();
        let archive_job = if archived_count == 0 { None } else {
            Some(ArchiveJob::start(self, detail, archived_count, held)?)
        };
        self.viewport_detail_change = Some(DetailChange { detail, publication, objects, archive_job,
            archived: None, job: None, prepared, _metadata: metadata });
        Ok(())
    }
    pub fn poll_viewport_detail(&mut self) -> Option<Result<ViewportDetail>> {
        let mut change = self.viewport_detail_change.take()?;
        let result = change.poll(self);
        match result {
            Ok(Some(detail)) => Some(Ok(detail)),
            Ok(None) => { self.viewport_detail_change = Some(change); None },
            Err(error) => Some(Err(error)),
        }
    }
}
impl DetailChange {
    fn poll(&mut self, controller: &mut Controller) -> Result<Option<ViewportDetail>> {
        if controller.scene().ok_or(Error::Missing("viewport detail scene"))?.publication_id() != self.publication {
            return Err(Error::Stale("viewport detail scene"));
        }
        if let Some(job) = &self.archive_job {
            match job.receiver.try_recv() {
                Ok(batch) => { self.archived = Some(batch?); self.archive_job = None; }
                Err(mpsc::TryRecvError::Empty) => return Ok(None),
                Err(mpsc::TryRecvError::Disconnected) => return Err(Error::Missing("archive display worker")),
            }
        }
        for prepared in &self.prepared { prepared.validate_current(controller)?; }
        if let Some(job) = &mut self.job {
            let Some(receipt) = job.try_result() else { return Ok(None); };
            let prepared = receipt?.prepare_display(controller, BUFFER_BYTES)?.prepare_scene(controller, SCENE_BYTES)?;
            self.prepared.push(prepared);
            self.job = None;
        }
        if self.prepared.len() < self.objects.len() {
            let id = self.objects[self.prepared.len()];
            let kernel = controller.reserve_remesh_budget(MemoryClass::Kernel, KERNEL_BYTES, id)?;
            let display = controller.reserve_remesh_budget(MemoryClass::CpuCache, BUFFER_BYTES, id)?;
            self.job = Some(controller.start_topology_remesh_inner(self.detail.linear_mm(), self.detail.angular(), kernel, Some(display), Some(id))?);
            return Ok(None);
        }
        let held = controller.scene_cache_usage()?;
        let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        let mut reservation = controller.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, SCENE_BYTES, physical, held)?;
        let current = controller.scene().ok_or(Error::Missing("viewport detail scene"))?;
        let original_buffers = controller.share_scene_buffer_owner(current)?;
        let mut replacement = None;
        if let Some(batch) = self.archived.take() {
            let profile = [self.detail.linear_mm().to_bits(), self.detail.angular().to_bits()];
            for display in batch.displays {
                let ArchiveDisplay { stamp, candidate, buffers, owner } = display;
                if controller.document().stamp(stamp.object)? != stamp { return Err(Error::Stale("archive display")); }
                let base = replacement.as_ref().unwrap_or(current);
                replacement = Some(base.try_replace_root_brep_display(&stamp, candidate.candidate(), buffers,
                    profile, candidate.clone(), owner)?);
            }
        }
        for prepared in &self.prepared {
            let representation = prepared.scene.root_brep_representation(&prepared.owner._proof.stamp())?;
            replacement = Some(replacement.as_ref().unwrap_or(current).try_replace_root_brep_representation(&representation)?);
        }
        for prepared in &self.prepared { prepared.validate_current(controller)?; }
        let mut scene = replacement.ok_or(Error::Missing("viewport detail scene"))?;
        if scene.managed_memory_allowance()? > reservation.bytes() { return Err(Error::Budget("viewport detail scene")); }
        scene.transfer_memory_allowance(&mut reservation, &controller.coordinator, held)?;

        let owner = (scene.shared_buffer_bytes() != 0).then_some(original_buffers).map(|lease| super::super::SceneBufferOwner {
            epoch: scene.epoch, document: Arc::downgrade(&scene.document), bytes: scene.shared_buffer_bytes(), lease,
        });
        controller.publish_owned_scene(scene, owner);
        for prepared in self.prepared.drain(..) {
            let proof = prepared.owner._proof.clone();
            let PreparedTopologyScene { owner, receipt, display_bytes, .. } = prepared;
            drop(receipt);
            if let Ok(mut guard) = owner.kernel_reservation.lock() {
                let _ = guard.set_allocated_bytes(display_bytes);
                let _ = guard.shrink_to(display_bytes);
            }
            let _ = controller.retain_current_topology_proof(proof);
        }
        controller.viewport_detail = self.detail;
        Ok(Some(self.detail))
    }
}

// An archive attests packets, not interactive topology proofs. Keep every
// native parse in the pinned restore process, including profile changes.
use crate::brep_restore_host::{BrepRestoreHost, ReservedBrepCandidate};
use lamynus_core::{identity::SourceStamp, transaction::Cancellation};
use lamynus_scene::scene::{PreparedBrepBuffers, Scene};

struct ArchiveJob {
    cancel: Cancellation,
    receiver: mpsc::Receiver<Result<ArchiveBatch>>,
}
impl Drop for ArchiveJob {
    fn drop(&mut self) { self.cancel.cancel(); }
}
struct ArchiveBatch {
    displays: Vec<ArchiveDisplay>,
    _metadata: ExternalMemoryReservation,
}
struct ArchiveDisplay {
    stamp: SourceStamp,
    candidate: Arc<ReservedBrepCandidate>,
    buffers: PreparedBrepBuffers,
    owner: Arc<ExternalMemoryReservation>,
}

impl ArchiveJob {
    fn start(controller: &Controller, detail: ViewportDetail, count: usize, held: Usage) -> Result<Self> {
        let cache = controller.brep_archive_cache.clone().ok_or(Error::Missing("archive display cache"))?;
        let document = controller.document().id;
        let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        let bytes = Usage::array::<ArchiveDisplay>(count)?.bytes.checked_add(Usage::array::<ObjectId>(count)?.bytes)
            .ok_or(Error::Overflow("archive display batch"))?;
        let mut metadata = controller.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, bytes, physical, held)?;
        let mut ids = Vec::new();
        let mut displays = Vec::new();
        ids.try_reserve_exact(count).map_err(|_| Error::Budget("archive display batch"))?;
        displays.try_reserve_exact(count).map_err(|_| Error::Budget("archive display batch"))?;
        for entity in controller.document().entities.values() {
            if matches!(entity.geometry, Geometry::Brep(_)) && controller.topology_source_proof_for(Some(entity.id)).is_none() {
                if ids.len() == count { return Err(Error::Stale("archive display batch")); }
                ids.push(entity.id);
            }
        }
        if ids.len() != count || ids.capacity() > count || displays.capacity() > count {
            return Err(Error::Stale("archive display batch"));
        }
        metadata.set_allocated_bytes(bytes)?;
        let peer = controller.coordinator.capture_transaction_preparation_peer(held)?;
        let cancel = Cancellation::default();
        let token = cancel.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("lamynus-archive-detail".into()).spawn(move || {
            let run = || {
                let coordinator = peer.coordinator();
                let doc = coordinator.world().documents.get(&document).ok_or(Error::Stale("archive display document"))?;
                let geometry = || ids.iter().filter_map(|id| doc.entities.get(id).map(|e| &e.geometry));
                let host = BrepRestoreHost::for_project()?;
                host.with_source_packets(coordinator, geometry, &[], cache.archives(), held, &token, |packets| {
                    for id in &ids {
                        if token.is_canceled() { return Err(Error::Canceled); }
                        let entity = doc.entities.get(id).ok_or(Error::Stale("archive display object"))?;
                        let Geometry::Brep(source) = &entity.geometry else { return Err(Error::Stale("archive display source")); };
                        let binding = source.canonical_fingerprints().1;
                        let packet = packets.iter().find(|p| p.record().record().binding_fingerprint() == binding)
                            .ok_or(Error::Missing("archive display binding"))?;
                        let restored = host.restore_packet(coordinator, packet, detail.linear_mm(), detail.angular(), held, &token)?;
                        if restored.candidate().source() != source.source() || restored.candidate().topology() != source.topology() {
                            return Err(Error::Stale("archive display topology"));
                        }
                        let overhead = (std::mem::size_of::<ReservedBrepCandidate>() +
                            std::mem::size_of::<ExternalMemoryReservation>() + 4 * std::mem::size_of::<usize>()) as u64;
                        let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                        let mut owner = coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, overhead, physical(), held)?;
                        let (buffers, _) = Scene::prepare_brep_buffers(restored.candidate(), coordinator.limits(), |live, pending| {
                            if token.is_canceled() { return Err(Error::Canceled); }
                            let peak = live.checked_add(pending).and_then(|n| n.checked_add(overhead))
                                .ok_or(Error::Overflow("archive display buffers"))?;
                            if peak > owner.bytes() {
                                let extra = peak - owner.bytes();
                                coordinator.grow_external_memory_with_held(&mut owner, extra, physical(), held)?;
                            }
                            owner.set_allocated_bytes(live + overhead)?;
                            owner.recheck_pending()
                        })?;
                        displays.push(ArchiveDisplay { stamp: doc.stamp(*id)?, candidate: Arc::new(restored),
                            buffers, owner: Arc::new(owner) });
                    }
                    Ok(ArchiveBatch { displays, _metadata: metadata })
                })
            };
            let _ = sender.send(run());
        }).map_err(|e| Error::Io(e.to_string()))?;
        Ok(Self { cancel, receiver })
    }
}
