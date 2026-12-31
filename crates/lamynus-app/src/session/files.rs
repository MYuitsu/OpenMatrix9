// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::file_lifecycle::*;
use lamynus_archive::Archive;
use lamynus_core::budget::Usage;
use std::path::{Path, PathBuf};
const PATH_BYTES: usize = 32768;

fn is_rhino_document(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("3dm"))
}

/// Restore missing native displays only when the selected 3DM/OCCT adapter can
/// construct one from the retained payload. Sources remain opaque and are not
/// rewritten or made eligible for eviction.
#[cfg(feature = "occt-brep")]
fn rebuild_empty_native_displays(coordinator: &lamynus_core::transaction::TransactionCoordinator,
    document: &Document, displays: &mut lamynus_core::legacy_v4::LegacyDisplays,
    archive: &mut lamynus_core::transaction::ExternalMemoryReservation, held: Usage,
    check: &impl Fn() -> Result<()>, cancel: Option<&lamynus_core::transaction::Cancellation>) -> Result<()> {
    use lamynus_core::geometry::{Mesh, NativeBrep, NativeBrepRepresentation, NativeBrepSource, NativeBrepSourceIdentity};
    let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
    let sources = || document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
        .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot))
        .filter_map(|geometry| match geometry { Geometry::NativeBrep(source) => Some(source), _ => None });
    let source_count = sources().count();
    let scratch = if source_count == 0 { None } else {
        let scratch_bytes = Usage::btree::<NativeBrepSourceIdentity, ()>(source_count)?.bytes.max(1);
        let mut scratch = coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache, scratch_bytes, physical(), held)?;
        scratch.set_allocated_bytes(scratch_bytes)?;
        Some(scratch)
    };
    let mut missing_sources = std::collections::BTreeSet::new();
    for source in sources() {
        check()?;
        missing_sources.insert(source.identity());
    }
    for (source, _) in &displays.native {
        check()?;
        missing_sources.remove(&source.identity());
    }
    let missing = missing_sources.len();
    if missing != 0 {
        let target = displays.native.len().checked_add(missing).ok_or(Error::Overflow("native Open displays"))?;
        // The existing vector capacity is already covered by the archive
        // reservation. When it must grow, reserve the complete new allocation
        // as well, since both allocations can coexist during reallocation.
        let grows = target > displays.native.capacity();
        let slots = if grows { Usage::array::<(NativeBrepSource, NativeBrepRepresentation)>(target)?.bytes } else { 0 };
        let placeholders = ((std::mem::size_of::<Mesh>() + 2 * std::mem::size_of::<usize>()) as u64)
            .checked_mul(missing as u64).ok_or(Error::Overflow("native Open placeholders"))?;
        let planned = slots.checked_add(placeholders).ok_or(Error::Overflow("native Open displays"))?;
        coordinator.grow_external_memory_with_held(archive, planned.max(1), physical(), held)?;
        displays.native.try_reserve_exact(missing).map_err(|_| Error::Budget("native Open displays"))?;
        let actual_slots = Usage::array::<(NativeBrepSource, NativeBrepRepresentation)>(displays.native.capacity())?.bytes;
        if grows && actual_slots > slots { coordinator.grow_external_memory_with_held(archive, actual_slots - slots, physical(), held)?; }
        for source in sources() {
            check()?;
            if !missing_sources.remove(&source.identity()) { continue; }
            let empty = Mesh { vertices: Vec::new(), faces: Vec::new(), normals: Vec::new(), colors: Vec::new(), corner_uvs: Vec::new() };
            let candidate = NativeBrep { payload: source.payload.clone(), crc: source.crc, display: Arc::new(empty) };
            displays.native.push(candidate.into_source_and_representation());
        }
    }
    drop(missing_sources);
    drop(scratch);
    for (source, display) in &mut displays.native {
        if !display.display().vertices.is_empty() && !display.display().faces.is_empty() { continue; }
        let tolerance = document.effective_tolerance()?.absolute_mm;
        *display = rebuild_native_display(coordinator, source, tolerance, archive, held, check, cancel)?;
    }
    Ok(())
}

#[cfg(feature = "occt-brep")]
pub(super) fn rebuild_native_display(coordinator: &lamynus_core::transaction::TransactionCoordinator,
    source: &lamynus_core::geometry::NativeBrepSource, tolerance: f64,
    archive: &mut lamynus_core::transaction::ExternalMemoryReservation, held: Usage,
    check: &impl Fn() -> Result<()>, cancel: Option<&lamynus_core::transaction::Cancellation>) -> Result<lamynus_core::geometry::NativeBrepRepresentation> {
        use lamynus_core::{budget::memory::MemoryClass, geometry::{Mesh, NativeBrepRepresentation}};
        let limits = *coordinator.limits();
        let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        check()?;
        if let Some(cancel) = cancel.filter(|_| option_env!("LAMYNUS_NATIVE_BREP_WORKER_SHA256").is_some()) {
            let host = crate::brep_restore_host::NativeBrepRestoreHost::admit_packaged(lamynus_native_owner::ProcessLimits::default())?;
            let restored = host.restore_display(coordinator, source, tolerance,
                lamynus_kernel::creation::DEFAULT_DEFLECTION_MM, 0.3, held, cancel)?;
            let (original, display, mut owner) = restored.into_parts(coordinator)?;
            if original.identity() != source.identity() || !display.matches(source) {
                return Err(Error::Invalid("native BRep display source"));
            }
            check()?;
            let allocated = owner.bytes().checked_sub(owner.pending_bytes()).ok_or(Error::Overflow("native display reservation"))?;
            archive.transfer_allocated_from(&mut owner, allocated)?;
            return Ok(display);
        }
        let mut scratch = coordinator.reserve_external_memory_with_held(MemoryClass::Kernel, 1, physical(), held)?;
        let refused = std::cell::RefCell::new(None);
        let candidate = lamynus_kernel::brep::from_3dm_with_angle_admitted(source.payload(), tolerance,
            lamynus_kernel::creation::DEFAULT_DEFLECTION_MM, 0.3, &limits, |live, pending| {
                let result = (|| {
                    check()?;
                    let needed = live.checked_add(pending).ok_or(Error::Overflow("native Open rebuild"))?.max(1);
                    if needed > scratch.bytes() {
                        let extra = needed - scratch.bytes();
                        coordinator.grow_external_memory_with_held(&mut scratch, extra, physical(), held)?;
                    }
                    scratch.set_allocated_bytes(live)?;
                    scratch.recheck_pending()
                })();
                if let Err(error) = &result { *refused.borrow_mut() = Some(error.clone()); }
                result
            }).map_err(|error| refused.into_inner().unwrap_or_else(|| Error::Io(format!("native Open rebuild: {error}"))))?;
        let geometry = candidate.display();
        if geometry.points.is_empty() || geometry.triangles.is_empty() {
            return Err(Error::Unsupported("native BRep rebuild has no display"));
        }
        let face_count = geometry.triangles.len();
        let planned = Usage::array::<lamynus_core::geometry::Point3>(geometry.points.len())?.bytes
            .checked_add(Usage::array::<Vec<u32>>(face_count)?.bytes)
            .and_then(|n| n.checked_add(Usage::array::<u32>(3).ok()?.bytes.checked_mul(face_count as u64)?))
            .and_then(|n| n.checked_add((std::mem::size_of::<Mesh>() + 2 * std::mem::size_of::<usize>()) as u64))
            .ok_or(Error::Overflow("native Open display"))?;
        coordinator.grow_external_memory_with_held(archive, planned.max(1), physical(), held)?;
        let mut vertices = Vec::new();
        vertices.try_reserve_exact(geometry.points.len()).map_err(|_| Error::Budget("native Open vertices"))?;
        vertices.extend_from_slice(&geometry.points);
        let mut faces = Vec::new();
        faces.try_reserve_exact(face_count).map_err(|_| Error::Budget("native Open faces"))?;
        for triangle in &geometry.triangles {
            check()?;
            let mut face = Vec::new();
            face.try_reserve_exact(3).map_err(|_| Error::Budget("native Open face"))?;
            face.extend_from_slice(&triangle[..3]);
            faces.push(face);
        }
        let mesh = Mesh { vertices, faces, normals: Vec::new(), colors: Vec::new(), corner_uvs: Vec::new() };
        let replacement = NativeBrepRepresentation::from_source_mesh(source, mesh, &limits)?;
        let actual = replacement.display_bytes()?;
        if actual > planned { coordinator.grow_external_memory_with_held(archive, actual - planned, physical(), held)?; }
        drop(candidate);
        drop(scratch);
        Ok(replacement)
}

#[cfg(not(feature = "occt-brep"))]
fn rebuild_empty_native_displays(coordinator: &lamynus_core::transaction::TransactionCoordinator, document: &Document,
    displays: &mut lamynus_core::legacy_v4::LegacyDisplays, _: &mut lamynus_core::transaction::ExternalMemoryReservation,
    held: Usage, check: &impl Fn() -> Result<()>, _: Option<&lamynus_core::transaction::Cancellation>) -> Result<()> {
    use lamynus_core::geometry::NativeBrepSourceIdentity;
    check()?;
    let has_native = document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
        .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot))
        .any(|geometry| matches!(geometry, Geometry::NativeBrep(_)));
    if !has_native { return Ok(()); }
    let bytes = Usage::btree::<NativeBrepSourceIdentity, bool>(displays.native.len())?.bytes.max(1);
    let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
    let mut scratch = coordinator.reserve_external_memory_with_held(
        lamynus_core::budget::memory::MemoryClass::CpuCache, bytes, physical, held)?;
    scratch.set_allocated_bytes(bytes)?;
    let mut available = std::collections::BTreeMap::new();
    for (source, display) in &displays.native {
        check()?;
        available.entry(source.identity()).or_insert_with(||
            !display.display().vertices.is_empty() && !display.display().faces.is_empty());
    }
    let sources = document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
        .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot));
    for geometry in sources {
        check()?;
        let Geometry::NativeBrep(source) = geometry else { continue; };
        if available.get(&source.identity()) != Some(&true) {
            return Err(Error::Unsupported("native BRep display rebuild requires OCCT adapter"));
        }
    }
    Ok(())
}

struct PreparedFileOpen {
    initial: super::PreparedInitialScene,
    reservation: lamynus_core::transaction::ExternalMemoryReservation,
    path: PathBuf,
    diagnostics: Vec<String>,
    _owners: FileOpenOwners,
    #[cfg(feature = "occt-brep")]
    _brep_owners: Option<crate::brep_restore_host::BoundBrepOwners>,
    #[cfg(feature = "occt-brep")]
    brep_archive_cache: Option<Arc<BrepArchiveCache>>,
}

#[cfg(feature = "occt-brep")]
pub(crate) struct PreparedNamedBrepOpen {
    initial: super::PreparedInitialScene,
    reservation: lamynus_core::transaction::ExternalMemoryReservation,
    context: lamynus_core::transaction::OperationContext,
    diagnostics: Vec<String>,
    cache: Arc<BrepArchiveCache>,
    _owners: crate::brep_restore_host::BoundBrepOwners,
    _proof: super::project_state::ValidatedProjectResources,
    object_count: usize,
    layer_count: usize,
}

#[cfg(feature = "occt-brep")]
impl PreparedNamedBrepOpen {
    pub(crate) fn object_count(&self) -> usize { self.object_count }
    pub(crate) fn layer_count(&self) -> usize { self.layer_count }
}

/// Immutable verified input retained for rebuilding the same source packets
/// when a reopened BRep document is edited and saved again.
#[cfg(feature = "occt-brep")]
pub(crate) struct BrepArchiveCache {
    bytes: BrepCacheBytes,
    bindings: Vec<[u8; 32]>,
    pub(super) previous: Option<Arc<BrepArchiveCache>>,
    _owner: lamynus_core::transaction::ExternalMemoryReservation,
}
#[cfg(feature = "occt-brep")]
enum BrepCacheBytes { Owned(Vec<u8>), Shared(Arc<[u8]>) }
#[cfg(feature = "occt-brep")]
impl BrepCacheBytes {
    fn as_slice(&self) -> &[u8] { match self { Self::Owned(bytes) => bytes, Self::Shared(bytes) => bytes } }
    pub(super) fn same_shared(&self, other: &Self) -> bool {
        matches!((self, other), (Self::Shared(left), Self::Shared(right)) if Arc::ptr_eq(left, right))
    }
}

#[cfg(feature = "occt-brep")]
impl BrepArchiveCache {
    /// Retain a mapping hint from the same OCCT snapshot as the imported
    /// geometry. The normal isolated save worker must still verify it.
    pub(crate) fn from_import(coordinator: &TransactionCoordinator,
        snapshot: &lamynus_kernel::brep::CapturedTopologySnapshot,
        previous: Option<Arc<Self>>, cancel: &lamynus_core::transaction::Cancellation,
    ) -> Result<Arc<Self>> {
        use lamynus_core::brep::BrepSourceAccess;
        use lamynus_core::budget::memory::MemoryClass;
        let limits = coordinator.limits();
        let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes,s.available_bytes));
        let mut owner = coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, 1, physical(), Usage::default())?;
        let mut admit = |live: u64, pending: u64| {
            if cancel.is_canceled() { return Err(Error::Canceled); }
            let peak = live.checked_add(pending).ok_or(Error::Overflow("3DM BRep packet"))?;
            if peak > owner.bytes() {
                let extra = peak - owner.bytes();
                coordinator.grow_external_memory_with_held(&mut owner, extra, physical(), Usage::default())?;
            }
            owner.set_allocated_bytes(live)?;
            owner.recheck_pending()
        };
        let hint = lamynus_core::brep::topology_mapping::encode_source_hint(&snapshot.manifest(), limits, &mut admit)?;
        let source = snapshot.brep().to_canonical();
        let bytes = lamynus_archive::canonical_brep::encode_packet_with_admission(&source.canonical_record(), &hint, limits,
            |live,pending| admit(live.checked_add(hint.capacity() as u64).ok_or(Error::Overflow("3DM BRep hint"))?,pending))?;
        drop(hint);
        let overhead = (std::mem::size_of::<Self>() + 2*std::mem::size_of::<usize>() + 32) as u64;
        let retained = (bytes.capacity() as u64).checked_add(overhead).ok_or(Error::Overflow("3DM BRep cache"))?;
        admit(bytes.capacity() as u64, overhead)?;
        owner.set_allocated_bytes(retained)?;
        owner.shrink_to(retained)?;
        Ok(Arc::new(Self { bytes: BrepCacheBytes::Owned(bytes), bindings: vec![source.canonical_fingerprints().1],
            previous, _owner: owner }))
    }
    pub(super) fn archives(&self) -> impl Iterator<Item = &[u8]> {
        std::iter::successors(Some(self), |entry| entry.previous.as_deref()).map(|entry| entry.bytes.as_slice())
    }

    pub(super) fn contains_binding(&self, binding: &[u8; 32]) -> bool {
        std::iter::successors(Some(self), |entry| entry.previous.as_deref())
            .any(|entry| entry.bindings.binary_search(binding).is_ok())
    }

    pub(super) fn same_shared_archive(&self, other: &Self) -> bool { self.bytes.same_shared(&other.bytes) }

    pub(super) fn contains_archive(&self, bytes: &[u8]) -> bool {
        std::iter::successors(Some(self), |cache| cache.previous.as_deref())
            .any(|cache| cache.bytes.as_slice() == bytes)
    }
}

#[cfg(feature = "occt-brep")]
pub(crate) fn shared_brep_archive_cache(coordinator: &TransactionCoordinator, document: &Document,
    bytes: Arc<[u8]>, mut owner: lamynus_core::transaction::ExternalMemoryReservation, held: Usage) -> Result<Arc<BrepArchiveCache>> {
    if !owner.belongs_to(&coordinator.external_memory_account()) || owner.bytes().saturating_sub(owner.pending_bytes()) < bytes.len() as u64 {
        return Err(Error::Invalid("BRep archive cache owner"));
    }
    let geometry = || document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
        .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot));
    let count = geometry().filter(|item| matches!(item, Geometry::Brep(_))).count();
    let native_count = geometry().filter(|item| matches!(item, Geometry::NativeBrep(_))).count();
    let total = count.checked_add(native_count).ok_or(Error::Overflow("BRep archive cache sources"))?;
    if total == 0 || total as u64 > coordinator.limits().max_nodes { return Err(Error::Invalid("BRep archive cache sources")); }
    let base = (std::mem::size_of::<BrepArchiveCache>() + 2 * std::mem::size_of::<usize>()) as u64;
    let planned = base.checked_add(Usage::array::<[u8; 32]>(count)?.bytes).ok_or(Error::Overflow("BRep archive cache"))?;
    let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
    coordinator.grow_external_memory_with_held(&mut owner, planned, physical(), held)?;
    let mut bindings = Vec::new();
    bindings.try_reserve_exact(count).map_err(|_| Error::Budget("BRep archive cache"))?;
    for item in geometry() {
        if let Geometry::Brep(source) = item { bindings.push(source.canonical_fingerprints().1); }
    }
    bindings.sort_unstable(); bindings.dedup();
    let actual = (bytes.len() as u64).checked_add(base)
        .and_then(|n| n.checked_add(Usage::array::<[u8; 32]>(bindings.capacity()).ok()?.bytes))
        .ok_or(Error::Overflow("BRep archive cache"))?;
    if actual > owner.bytes() {
        let extra = actual - owner.bytes();
        coordinator.grow_external_memory_with_held(&mut owner, extra, physical(), held)?;
    }
    owner.set_allocated_bytes(actual)?;
    owner.shrink_to(actual)?;
    Ok(Arc::new(BrepArchiveCache { bytes: BrepCacheBytes::Shared(bytes), bindings, previous: None, _owner: owner }))
}

/// Immutable document and accounted source proofs captured from a Controller
/// for background v6 staging. Publication still requires the live owner.
#[cfg(feature = "occt-brep")]
pub struct BrepSaveCapture {
    peer: lamynus_core::transaction::TransactionPreparationPeer,
    document: DocumentId,
    sources: Vec<lamynus_kernel::brep::RegisteredTopologySource>,
    cached: Option<Arc<BrepArchiveCache>>,
    held: Usage,
    _metadata: lamynus_core::transaction::ExternalMemoryReservation,
}
#[cfg(feature = "occt-brep")]
impl BrepSaveCapture {
    pub fn prepare(self, host: &crate::brep_restore_host::BrepRestoreHost, path: &Path,
        cancel: &lamynus_core::transaction::Cancellation) -> Result<crate::brep_restore_host::PreparedBrepSave> {
        let coordinator = self.peer.coordinator();
        let document = coordinator.world().documents.get(&self.document).ok_or(Error::Stale("BRep save document"))?;
        let caches = std::iter::successors(self.cached.as_deref(), |cache| cache.previous.as_deref())
            .map(|cache| cache.bytes.as_slice());
        host.capture_and_prepare_document_candidate_with_archives(coordinator, path, document, &self.sources,
            caches, self.held, cancel)
    }

    pub fn encode_document(&self, host: &crate::brep_restore_host::BrepRestoreHost,
        document: &Document, cancel: &lamynus_core::transaction::Cancellation) -> Result<crate::brep_restore_host::ReservedBrepArchive> {
        if document.id != self.document { return Err(Error::Stale("BRep selection document")); }
        let caches = std::iter::successors(self.cached.as_deref(), |cache| cache.previous.as_deref())
            .map(|cache| cache.bytes.as_slice());
        host.capture_and_encode_document_with_archives(self.peer.coordinator(), document, &self.sources,
            caches, self.held, cancel)
    }
}

#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
impl Controller {
    pub fn test_brep_archive_cache_count(&self) -> usize {
        std::iter::successors(self.brep_archive_cache.as_deref(), |entry| entry.previous.as_deref()).count()
    }
}
struct FileOpenOwners {
    _metadata: lamynus_core::transaction::ExternalMemoryReservation,
    _current_scene: lamynus_core::transaction::ExternalMemoryReservation,
    _peer_metadata: Option<lamynus_core::transaction::ExternalMemoryReservation>,
    _source_file: Option<FileOpenSource>,
}

struct FileOpenSource {
    _file: std::fs::File,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    initial: std::fs::Metadata,
}

#[cfg(all(feature = "occt-brep", any(target_os = "macos", target_os = "linux")))]
impl FileOpenSource {
    fn recheck(&self, path: &Path) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        let identity = |m: &std::fs::Metadata| {
            (m.dev(), m.ino(), m.len(), m.ctime(), m.ctime_nsec())
        };
        let held = self._file.metadata().map_err(|error| Error::Io(error.to_string()))?;
        let named = std::fs::symlink_metadata(path).map_err(|error| Error::Io(error.to_string()))?;
        if !named.is_file() || identity(&self.initial) != identity(&held) || identity(&held) != identity(&named) {
            return Err(Error::Stale("BRep archive file changed"));
        }
        Ok(())
    }
}

#[cfg(feature = "occt-brep")]
fn is_brep_v6(path: &Path) -> Result<bool> {
    use std::io::Read;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let mut file = lamynus_native_owner::open_regular_read_locked(path).map_err(|error| Error::Io(error.to_string()))?;
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let mut file = std::fs::File::open(path).map_err(|error| Error::Io(error.to_string()))?;
    let mut header = [0u8; 12];
    let mut offset = 0;
    while offset < header.len() {
        let n = file.read(&mut header[offset..]).map_err(|error| Error::Io(error.to_string()))?;
        if n == 0 { return Ok(false); }
        offset += n;
    }
    Ok(crate::brep_restore_host::is_brep_archive(&header))
}

/// Read a locked snapshot and retain its handle until document publication.
/// Darwin locks are advisory, so the held file and its name are also rechecked.
#[cfg(all(feature = "occt-brep", any(windows, target_os = "macos", target_os = "linux")))]
fn read_locked_brep_file(peer: &lamynus_core::transaction::TransactionCoordinator, path: &Path,
    limits: &lamynus_core::budget::Limits, held: Usage, cancel: &lamynus_core::transaction::Cancellation)
    -> Result<(FileOpenSource, Vec<u8>, lamynus_core::transaction::ExternalMemoryReservation)> {
    use std::io::Read;
    use lamynus_core::budget::memory::MemoryClass;
    if cancel.is_canceled() { return Err(Error::Canceled); }
    #[cfg(windows)]
    let mut file = {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(1).open(path)
    }.map_err(|error| Error::Io(error.to_string()))?;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let mut file = lamynus_native_owner::open_regular_read_locked(path)
        .map_err(|error| Error::Io(error.to_string()))?;
    let metadata = file.metadata().map_err(|error| Error::Io(error.to_string()))?;
    if !metadata.is_file() { return Err(Error::Invalid("BRep archive file")); }
    let size = metadata.len();
    if size > limits.max_bytes { return Err(Error::Budget("BRep archive file")); }
    let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
    let mut owner = peer.reserve_external_memory_with_held(MemoryClass::CpuCache, size.max(1), physical(), held)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(usize::try_from(size).map_err(|_| Error::Overflow("BRep archive file"))?)
        .map_err(|_| Error::Budget("BRep archive file"))?;
    if bytes.capacity() as u64 > owner.bytes() {
        let extra = bytes.capacity() as u64 - owner.bytes();
        peer.grow_external_memory_with_held(&mut owner, extra, physical(), held)?;
    }
    owner.set_allocated_bytes(bytes.capacity() as u64)?;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        if cancel.is_canceled() { return Err(Error::Canceled); }
        let n = file.read(&mut buffer).map_err(|error| Error::Io(error.to_string()))?;
        if n == 0 { break; }
        if bytes.len().checked_add(n).is_none_or(|next| next as u64 > size) { return Err(Error::Stale("BRep archive file changed")); }
        bytes.extend_from_slice(&buffer[..n]);
    }
    if bytes.len() as u64 != size || file.metadata().map_err(|error| Error::Io(error.to_string()))?.len() != size {
        return Err(Error::Stale("BRep archive file changed"));
    }
    let source = FileOpenSource {
        _file: file,
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        initial: metadata,
    };
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    source.recheck(path)?;
    Ok((source, bytes, owner))
}

#[cfg(all(feature = "occt-brep", not(any(windows, target_os = "macos", target_os = "linux"))))]
fn read_locked_brep_file(_peer: &lamynus_core::transaction::TransactionCoordinator, _path: &Path,
    _limits: &lamynus_core::budget::Limits, _held: Usage, _cancel: &lamynus_core::transaction::Cancellation)
    -> Result<(FileOpenSource, Vec<u8>, lamynus_core::transaction::ExternalMemoryReservation)> {
    Err(Error::Unsupported("BRep archive file ownership on this platform"))
}

pub(super) struct FileOpenWorker {
    token: FileToken,
    scene_publication: uuid::Uuid,
    selection_revision: u64,
    sub_revision: u64,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    receiver: std::sync::mpsc::Receiver<Result<PreparedFileOpen>>,
}
impl Drop for FileOpenWorker {
    fn drop(&mut self) { self.cancel.store(true, std::sync::atomic::Ordering::Release); }
}

// The path is already allocated on entry; keep it before its lease on error.
struct ReservedFilePath {
    path: PathBuf,
    reservation: lamynus_core::transaction::ExternalMemoryReservation,
}

#[cfg(feature = "occt-brep")]
pub(super) struct FileSaveWorker {
    token: FileToken,
    destination: Option<ReservedFilePath>,
    hash: [u8; 32],
    cancel: lamynus_core::transaction::Cancellation,
    receiver: std::sync::mpsc::Receiver<Result<crate::brep_restore_host::PreparedBrepSave>>,
}
#[cfg(feature = "occt-brep")]
impl Drop for FileSaveWorker {
    fn drop(&mut self) { self.cancel.cancel(); }
}

#[cfg(test)]
mod file_memory_tests {
    use super::*;
    use lamynus_core::{budget::memory::MemoryClass, geometry::Mesh};

    fn fixture() -> Controller {
        let mut document = Document::with_template_tolerance("file memory");
        let entity = Entity::new("triangle", Geometry::Mesh(Mesh {
            vertices: vec![[0.,0.,0.], [1.,0.,0.], [0.,1.,0.]], faces: vec![vec![0,1,2]],
            normals: vec![], colors: vec![], corner_uvs: vec![],
        }), None);
        let id = entity.id;
        document.entities.insert(id, entity);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller
    }

    #[test]
    fn detached_capture_observes_file_destination_growth_and_cancel_release() {
        let mut controller = fixture();
        let capture = controller.capture_stl_selected().unwrap();
        controller.begin_file_operation(FileKind::SaveAs).unwrap();
        let token = controller.file_operation().unwrap().token();
        let peer = controller.coordinator.memory_admission_peer().unwrap();
        let (request, requested) = std::sync::mpsc::sync_channel(1);
        let (response, observed) = std::sync::mpsc::sync_channel(1);
        let epoch = capture.source_epoch();
        let worker = std::thread::spawn(move || {
            for _ in 0..5 {
                requested.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
                response.send((peer.retained_usage().unwrap().bytes, peer.external_reserved_bytes(MemoryClass::CpuCache))).unwrap();
            }
            capture.source_epoch()
        });
        let observe = || { request.send(()).unwrap(); observed.recv_timeout(std::time::Duration::from_secs(10)).unwrap() };
        let initial = observe().0;
        let held = controller.auxiliary_usage().unwrap();
        let target = std::env::temp_dir().join(format!("lamynus-file-owner-{}.lamx",uuid::Uuid::new_v4()));
        std::fs::write(&target,b"keep destination").unwrap();
        controller.accept_file_path(token,&target).unwrap();
        let bytes = controller.file.operation.as_ref().unwrap().destination.as_ref().unwrap().capacity() as u64;
        assert_eq!(observe().0-initial,bytes,"detached peer must see the live overwrite destination");
        assert_eq!(controller.auxiliary_usage().unwrap(),held,"owned paths must not also enter caller-held snapshots");
        let token = controller.file_operation().unwrap().token();
        controller.confirm_file_overwrite(token,false).unwrap();
        assert_eq!(observe().0,initial);
        let token = controller.file_operation().unwrap().token();
        controller.cancel_file_operation(token).unwrap();
        assert_eq!(observe().0,initial);
        assert_eq!(std::fs::read(&target).unwrap(),b"keep destination");
        drop(controller);
        assert_eq!(observe().1,0);
        assert_eq!(worker.join().unwrap(),epoch);
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn save_path_is_globally_owned_before_writer_and_released_on_failure() {
        let mut controller = fixture();
        controller.submit("Point").unwrap(); controller.submit("2,3,4").unwrap(); controller.undo().unwrap();
        controller.begin_file_operation(FileKind::SaveAs).unwrap();
        let token = controller.file_operation().unwrap().token();
        let peer = controller.coordinator.memory_admission_peer().unwrap();
        let baseline = peer.external_reserved_bytes(MemoryClass::CpuCache);
        let before = controller.coordinator.snapshot();
        let target = std::env::temp_dir().join(format!("lamynus-file-prewrite-{}.lamx",uuid::Uuid::new_v4()));
        std::fs::write(&target,b"keep destination").unwrap();
        let path = target.clone();
        let bytes = path.capacity() as u64;
        let result = controller.perform_file_save_guard(token,path,|| {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) >= baseline+bytes,
                "path must have a live owner while writer work is pending");
            Err(Error::Canceled)
        });
        assert!(matches!(result,Err(Error::Canceled)));
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache),baseline);
        assert_eq!(controller.coordinator.snapshot(),before);
        assert_eq!(controller.coordinator.redo_len(),1);
        assert!(controller.active_file_path().is_none());
        assert_eq!(std::fs::read(&target).unwrap(),b"keep destination");
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn refused_save_path_admission_keeps_destination_and_existing_state() {
        let mut controller = fixture();
        controller.submit("Point").unwrap(); controller.submit("2,3,4").unwrap(); controller.undo().unwrap();
        controller.begin_file_operation(FileKind::SaveAs).unwrap();
        let token = controller.file_operation().unwrap().token();
        let spheres = controller.scene().unwrap().object_spheres().unwrap();
        let index = controller.scene().unwrap().spatial_index().unwrap();
        let before = controller.coordinator.snapshot();
        let pressure = controller.coordinator.reserve_remaining_external_memory_with_held(
            MemoryClass::Kernel,None,controller.scene_cache_usage().unwrap()).unwrap();
        let target = std::env::temp_dir().join(format!("lamynus-file-refused-{}.lamx",uuid::Uuid::new_v4()));
        std::fs::write(&target,b"keep destination").unwrap();
        let result = controller.perform_file_save_guard(token,target.clone(),|| panic!("refused path must not reach writer"));
        assert!(matches!(result,Err(Error::Budget(_))));
        assert_eq!(controller.coordinator.snapshot(),before);
        assert_eq!(controller.file_operation().unwrap().token(),token);
        assert!(controller.file_save_receipt().is_none());
        assert!(controller.active_file_path().is_none());
        assert_eq!(std::fs::read(&target).unwrap(),b"keep destination");
        drop((pressure,spheres,index));
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn save_snapshot_restore_and_open_keep_only_live_file_storage() {
        let mut controller = fixture();
        let target = std::env::temp_dir().join(format!("lamynus-file-lifetime-{}.lamx",uuid::Uuid::new_v4()));
        controller.begin_file_operation(FileKind::SaveAs).unwrap();
        let token = controller.file_operation().unwrap().token();
        assert_eq!(controller.accept_file_path(token,&target).unwrap(),FileOutcome::Saved);
        let owned = controller.file.storage_usage().unwrap().bytes;
        assert!(owned>0);
        assert_eq!(controller.file.memory.as_ref().unwrap().bytes(),owned);
        assert_eq!(controller.file.memory.as_ref().unwrap().pending_bytes(),0);
        assert_eq!(controller.file.usage(controller.coordinator.limits()).unwrap().bytes,0);
        let snapshot = controller.capture_snapshot().unwrap();
        controller.submit("Point").unwrap(); controller.submit("10,20,30").unwrap();
        controller.restore_snapshot(&snapshot).unwrap();
        assert_eq!(controller.document().entities.len(),1);
        assert_eq!(controller.file.memory.as_ref().unwrap().bytes(),controller.file.storage_usage().unwrap().bytes);
        assert_eq!(controller.file.usage(controller.coordinator.limits()).unwrap().bytes,0);
        assert_eq!(controller.active_file_path(),Some(target.as_path()));
        let opened = Controller::from_file(&target,Limits::default()).unwrap();
        assert_eq!(opened.file.memory.as_ref().unwrap().bytes(),opened.file.storage_usage().unwrap().bytes);
        assert_eq!(opened.file.usage(opened.coordinator.limits()).unwrap().bytes,0);
        let peer = opened.coordinator.memory_admission_peer().unwrap();
        drop(opened);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache),0);
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn malformed_embedded_project_state_does_not_replace_document() {
        let mut controller = fixture();
        let original = controller.document().id;
        let mut replacement = Document::with_template_tolerance("invalid project state");
        let resource = lamynus_core::resource::Resource::from_bytes(
            super::super::project_state::PROJECT_STATE_RESOURCE,
            lamynus_core::resource::ResourceKind::OpaqueBinary,
            b"{invalid", controller.coordinator.limits(),
        ).unwrap();
        replacement.resources.insert(resource.id, resource);
        assert!(controller.restore_master_document(replacement).is_err());
        assert_eq!(controller.document().id, original);
    }

    #[test]
    fn corrupt_embedded_bag_archive_does_not_replace_document() {
        let mut controller = fixture();
        let original = controller.document().id;
        let selected = controller.document().entities.values().cloned().collect();
        let mut manager = crate::project_manager::ProjectManager::new("project");
        manager.capture_archive(0, selected, controller.document(), b"invalid archive".to_vec()).unwrap();
        let replacement = Document::with_template_tolerance("replacement");
        assert!(controller.restore_jobbag_document(replacement, &manager).is_err());
        assert_eq!(controller.document().id, original);
    }

    #[test]
    fn candidate_diagnostic_buffers_transfer_to_file_owner_before_replacement() {
        let mut controller = fixture();
        let peer = controller.coordinator.memory_admission_peer().unwrap();
        let document = Document::with_template_tolerance("restored diagnostics");
        let held = controller.replacement_hold(Usage::default()).unwrap();
        let auxiliary = controller.scene_cache_usage().unwrap();
        let reservation = controller.coordinator.reserve_external_memory_with_held(
            MemoryClass::CpuCache,document.validation_peak_estimate(controller.coordinator.limits(),true).unwrap().bytes.max(1),None,auxiliary).unwrap();
        let (mut candidate,reservation) = controller.build_reserved_document_replacement(document,held,auxiliary,reservation).unwrap();
        // Exercise the same candidate fields populated by the archive decoder.
        candidate.file.path = Some(PathBuf::from("restored-diagnostics.lamx"));
        let mut diagnostic = String::with_capacity(64*1024);
        diagnostic.push_str("restored input warning");
        candidate.file.diagnostics = vec![diagnostic];
        candidate.file.saved = None;
        let bytes = candidate.file.storage_usage().unwrap().bytes;
        assert!(bytes>=64*1024);
        controller.publish_reserved_file_replacement(reservation,candidate).unwrap();
        assert_eq!(controller.file.memory.as_ref().unwrap().bytes(),bytes);
        assert_eq!(controller.file.memory.as_ref().unwrap().pending_bytes(),0);
        assert_eq!(controller.file.usage(controller.coordinator.limits()).unwrap().bytes,0);
        assert_eq!(controller.file_diagnostics(),&["restored input warning"]);
        assert!(peer.external_reserved_bytes(MemoryClass::CpuCache)>=bytes);
        drop(controller);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache),0);
    }
}

/// The single user-visible summary line for a completed 3DM import.
///
/// It is a pure function of the receipt so the UI can display it and a test can assert the
/// exact counts without opening a window or a native dialog.
pub fn format_import_summary(receipt: &lamynus_exchange::ImportReceipt) -> String {
    format!(
        "3DM import summary: Rhino {}, {} source objects, {} roots, {} blocks, {} layers, {} mesh substitutes, {} unavailable objects, {} editable BRep, {} opaque, {} displayable, {} display unavailable, {} annotation, {} hatch, {} light, {} group, {} line pattern, {} page-space, {} editable SubD cages, {} clipping surfaces",
        receipt.archive_version / 10,
        receipt.source_objects,
        receipt.root_objects,
        receipt.definitions,
        receipt.layers,
        receipt.display_meshes,
        receipt.unavailable_objects,
        receipt.breps_editable,
        receipt.breps_opaque,
        receipt.breps_displayable,
        receipt.breps_display_unavailable,
        receipt.annotations,
        receipt.hatches,
        receipt.lights,
        receipt.groups,
        receipt.line_patterns,
        receipt.page_space_objects,
        receipt.subd_cages,
        receipt.clipping_surfaces
    )
}

impl Controller {
    pub fn from_file(path: &Path, limits: Limits) -> Result<Self> {
        let mut controller = Self::new(Document::with_template_tolerance("Untitled"), limits)?;
        controller.begin_file_operation(FileKind::Open)?;
        let token = controller.file_operation().expect("Open path").token();
        controller.accept_file_path(token, path)?;
        Ok(controller)
    }
    pub fn file_operation(&self) -> Option<&FileOperation> {
        self.file.operation.as_ref()
    }
    pub fn active_file_path(&self) -> Option<&Path> {
        self.file.path.as_deref()
    }
    pub fn file_diagnostics(&self) -> &[String] {
        &self.file.diagnostics
    }
    /// Accepted filesystem work is observable even if a later replacement fails.
    pub fn file_save_receipt(&self) -> Option<&FileSaveReceipt> {
        self.file.accepted_save.as_ref()
    }
    fn reserve_file_path(&self, path: PathBuf) -> Result<ReservedFilePath> {
        let bytes = path.capacity() as u64;
        let reservation = self.coordinator.reserve_external_memory_with_allocated(
            lamynus_core::budget::memory::MemoryClass::CpuCache, bytes.max(1), bytes,
            lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes)), self.scene_cache_usage()?)?;
        Ok(ReservedFilePath { path, reservation })
    }
    /// Admission is complete before filesystem acceptance/publication. Only
    /// same-account materialized ownership moves here, never a new allocation.
    fn accept_file_path_owner(&mut self, mut incoming: ReservedFilePath) -> PathBuf {
        if let Some(current) = self.file.memory.as_mut() {
            current.transfer_allocated_from(&mut incoming.reservation, incoming.path.capacity() as u64)
                .expect("pre-admitted file path belongs to the same CPU account");
        } else {
            self.file.memory = Some(incoming.reservation);
        }
        incoming.path
    }
    fn release_file_storage(&mut self) {
        let bytes = self.file.storage_usage().expect("file storage already fit its admitted owner").bytes;
        if let Some(memory) = self.file.memory.as_mut() {
            memory.set_allocated_bytes(bytes).expect("file publication stays within its owner");
            memory.shrink_to(bytes).expect("file release cannot grow storage");
        }
    }
    fn bind_file_storage_from(&mut self, reservation: &mut lamynus_core::transaction::ExternalMemoryReservation) -> Result<u64> {
        let bytes = self.file.storage_usage()?.bytes;
        if bytes != 0 {
            let mut owner = reservation.split_off(bytes)?;
            owner.set_allocated_bytes(bytes)?;
            self.file.memory = Some(owner);
        }
        Ok(bytes)
    }
    fn next_file_token(&self, token: FileToken) -> Result<FileToken> {
        self.validate_file_operation(token)?;
        Ok(FileToken {
            serial: self
                .file
                .serial
                .checked_add(1)
                .ok_or(Error::Overflow("file response serial"))?,
            ..token
        })
    }
    fn publish_file_phase(
        &mut self,
        next: FileToken,
        phase: FilePhase,
        destination: Option<ReservedFilePath>,
    ) {
        let destination = destination.map(|path| self.accept_file_path_owner(path));
        self.reissue_file_phase(next, phase);
        self.file.operation.as_mut().expect("active operation").destination = destination;
        self.release_file_storage();
    }
    fn reissue_file_phase(&mut self, next: FileToken, phase: FilePhase) {
        self.file.serial = next.serial;
        let operation = self.file.operation.as_mut().expect("active operation");
        operation.token = next;
        operation.phase = phase;
    }
    fn advance_file_phase(
        &mut self,
        token: FileToken,
        phase: FilePhase,
        destination: Option<PathBuf>,
    ) -> Result<FileOutcome> {
        let next = self.next_file_token(token)?;
        let destination = destination.map(|path| self.reserve_file_path(path)).transpose()?;
        self.publish_file_phase(next, phase, destination);
        Ok(FileOutcome::Pending)
    }
    fn current_file_hash(&self) -> Result<[u8; 32]> {
        let epoch = self.coordinator.epoch();
        if let Some((cached, hash)) = self.file.cache.get()
            && cached == epoch
        {
            return Ok(hash);
        }
        let hash = fingerprint(self.document())?;
        self.file.cache.set(Some((epoch, hash)));
        Ok(hash)
    }
    pub fn is_dirty(&self) -> Result<bool> {
        Ok(self.file.saved != Some(self.current_file_hash()?))
    }
    fn file_owner(
        &self,
    ) -> (
        lamynus_core::identity::DocumentId,
        lamynus_core::identity::SessionId,
        u64,
        u64,
        u64,
        u64,
    ) {
        let d = self.document();
        (
            d.id,
            d.owner_session,
            d.epoch,
            d.session_generation,
            d.revision,
            d.context_revision,
        )
    }
    pub fn validate_file_operation(&self, token: FileToken) -> Result<()> {
        if self
            .file
            .operation
            .as_ref()
            .is_none_or(|op| op.token != token)
        {
            return Err(Error::Stale("file operation token"));
        }
        let (context, _) = self.coordinator.capture_context(None)?;
        if context != token.context || self.file_owner() != token.owner {
            return Err(Error::Stale("file operation document/context"));
        }
        Ok(())
    }
    fn file_phase(&self, token: FileToken, phase: FilePhase) -> Result<()> {
        self.validate_file_operation(token)?;
        if self.file.operation.as_ref().expect("checked").phase != phase {
            return Err(Error::Invalid("file operation phase"));
        }
        Ok(())
    }
    pub fn begin_file_operation(&mut self, kind: FileKind) -> Result<FileOutcome> {
        self.begin_file_intent(FileIntent::Command(kind))
    }
    pub fn begin_window_close(&mut self) -> Result<FileOutcome> {
        self.begin_file_intent(FileIntent::WindowClose)
    }
    fn begin_file_intent(&mut self, intent: FileIntent) -> Result<FileOutcome> {
        if self.layer_dialog.is_some() || self.file.operation.is_some() {
            return Err(Error::Busy);
        }
        // A rebuild that owns the document, or a recipe still waiting for its output
        // insert, must finish before the document can be replaced or closed (`-006`).
        if self.history_rebuilding || self.history_has_pending() {
            return Err(Error::Busy);
        }
        if self.is_running() {
            self.validate_session()?;
        }
        let dirty = self.is_dirty()?;
        let serial = self
            .file
            .serial
            .checked_add(1)
            .ok_or(Error::Overflow("file operation serial"))?;
        let (context, _) = self.coordinator.capture_context(None)?;
        let token = FileToken {
            context,
            owner: self.file_owner(),
            serial,
        };
        let phase = match intent {
            FileIntent::WindowClose if !dirty => FilePhase::CloseReady,
            FileIntent::WindowClose | FileIntent::Command(FileKind::New) => FilePhase::Unsaved,
            FileIntent::Command(FileKind::Open) if dirty => FilePhase::Unsaved,
            FileIntent::Command(FileKind::Open) => FilePhase::OpenPath,
            FileIntent::Command(FileKind::Save | FileKind::SaveAs) => FilePhase::SavePath,
        };
        self.file.operation = Some(FileOperation {
            initial_token: token,
            token,
            intent,
            phase,
            destination: None,
        });
        self.file.serial = serial;
        self.file.accepted_save = None;
        match intent {
            FileIntent::WindowClose if !dirty => Ok(FileOutcome::CloseReady),
            FileIntent::Command(FileKind::New) if !dirty => {
                let result = self.replace_with_new(token);
                if result.is_err() {
                    self.file.operation = None;
                    self.release_file_storage();
                }
                result
            }
            FileIntent::Command(FileKind::Save) if self.file.path.is_some() => {
                let result = self
                    .copy_file_path(self.file.path.as_deref().expect("path"))
                    .and_then(|path| self.perform_file_save(token, path));
                if result.is_err() {
                    self.file.operation = None;
                    self.release_file_storage();
                }
                result
            }
            _ => Ok(FileOutcome::Pending),
        }
    }
    pub fn decide_unsaved(
        &mut self,
        token: FileToken,
        decision: UnsavedDecision,
    ) -> Result<FileOutcome> {
        self.file_phase(token, FilePhase::Unsaved)?;
        match decision {
            UnsavedDecision::Discard => self.after_replacement_permission(token),
            UnsavedDecision::Save => {
                if let Some(path) = self.file.path.as_deref() {
                    let path = self.copy_file_path(path)?;
                    self.perform_file_save(token, path)
                } else {
                    self.advance_file_phase(token, FilePhase::SavePath, None)
                }
            }
        }
    }

    /// Stage the workspace manager only after the user chooses Save. The
    /// metadata transaction changes the document revision, so mint a fresh
    /// file token after the validated mutation and before continuing Save.
    pub fn stage_project_for_unsaved_save(&mut self, token: FileToken, manager: &crate::project_manager::ProjectManager) -> Result<FileToken> {
        self.file_phase(token, FilePhase::Unsaved)?;
        let serial = self.file.serial.checked_add(1).ok_or(Error::Overflow("file response serial"))?;
        self.store_project_manager(manager)?;
        let (context, _) = match self.coordinator.capture_context(None) {
            Ok(context) => context,
            Err(error) => {
                self.file.operation = None;
                self.release_file_storage();
                return Err(error);
            }
        };
        let next = FileToken { context, owner: self.file_owner(), serial };
        self.reissue_file_phase(next, FilePhase::Unsaved);
        Ok(next)
    }
    fn after_replacement_permission(&mut self, token: FileToken) -> Result<FileOutcome> {
        self.validate_file_operation(token)?;
        match self.file.operation.as_ref().expect("checked").intent {
            FileIntent::WindowClose => {
                self.advance_file_phase(token, FilePhase::CloseReady, None)?;
                Ok(FileOutcome::CloseReady)
            }
            FileIntent::Command(FileKind::New) => self.replace_with_new(token),
            FileIntent::Command(FileKind::Open) => {
                self.advance_file_phase(token, FilePhase::OpenPath, None)
            }
            _ => Err(Error::Invalid("replacement intent")),
        }
    }
    fn path_scratch(&self) -> Result<Usage> {
        let mut held = self.scene_cache_usage()?;
        held.add(
            Usage {
                bytes: (PATH_BYTES * 3) as u64,
                ..Usage::default()
            },
            self.coordinator.limits(),
        )?;
        self.coordinator.retained_usage_with_held_usage(held)
    }
    fn copy_file_path(&self, path: &Path) -> Result<PathBuf> {
        if path.as_os_str().as_encoded_bytes().len() > PATH_BYTES {
            return Err(Error::Budget("file path bytes"));
        }
        self.path_scratch()?;
        let mut owned = PathBuf::new();
        owned
            .try_reserve_exact(path.as_os_str().len())
            .map_err(|_| Error::Budget("file path allocation"))?;
        owned.push(path);
        Ok(owned)
    }
    fn native_file_path(&self, path: &Path, opening: bool) -> Result<PathBuf> {
        let encoded = path.as_os_str().as_encoded_bytes();
        if encoded.len() > PATH_BYTES {
            return Err(Error::Budget("file path bytes"));
        }
        if encoded.is_empty() || encoded.contains(&0) {
            return Err(Error::Invalid("file path"));
        }
        if !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case(lamynus_archive::PROJECT_EXTENSION))
            && !(opening && is_rhino_document(path))
        {
            return Err(Error::Unsupported(
                if opening { "choose .lamx or Rhino .3dm" } else { "selected file codec; choose native .lamx" },
            ));
        }
        if path.file_name().is_none() {
            return Err(Error::Invalid("file name"));
        }
        self.path_scratch()?;
        let path = std::path::absolute(path).map_err(|e| Error::Io(e.to_string()))?;
        if path.as_os_str().as_encoded_bytes().len() > PATH_BYTES {
            return Err(Error::Budget("absolute file path bytes"));
        }
        Ok(path)
    }
    pub fn accept_file_path(&mut self, token: FileToken, path: &Path) -> Result<FileOutcome> {
        self.validate_file_operation(token)?;
        let phase = self.file.operation.as_ref().expect("checked").phase;
        if !matches!(phase, FilePhase::OpenPath | FilePhase::SavePath) {
            return Err(Error::Invalid("file path phase"));
        }
        let next = self.next_file_token(token)?;
        let result = self.accept_file_path_inner(token, path);
        if result.is_err()
            && self
                .file
                .operation
                .as_ref()
                .is_some_and(|operation| operation.token == token)
        {
            self.publish_file_phase(next, phase, None);
        }
        result
    }
    fn accept_file_path_inner(&mut self, token: FileToken, path: &Path) -> Result<FileOutcome> {
        self.validate_file_operation(token)?;
        let phase = self.file.operation.as_ref().expect("checked").phase;
        if !matches!(phase, FilePhase::OpenPath | FilePhase::SavePath) {
            return Err(Error::Invalid("file path phase"));
        }
        let path = self.native_file_path(path, phase == FilePhase::OpenPath)?;
        if phase == FilePhase::OpenPath {
            return self.replace_from_file(token, path);
        }
        match std::fs::symlink_metadata(&path) {
            Ok(meta) => {
                if !meta.is_file() || meta.permissions().readonly() {
                    return Err(Error::Permission("save destination"));
                }
                self.advance_file_phase(token, FilePhase::Overwrite, Some(path))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.perform_file_save(token, path)
            }
            Err(e) => Err(Error::Io(e.to_string())),
        }
    }
    pub fn confirm_file_overwrite(&mut self, token: FileToken, yes: bool) -> Result<FileOutcome> {
        self.file_phase(token, FilePhase::Overwrite)?;
        let next = self.next_file_token(token)?;
        let result = self.confirm_file_overwrite_inner(token, yes);
        if result.is_err()
            && self
                .file
                .operation
                .as_ref()
                .is_some_and(|operation| operation.token == token)
        {
            self.reissue_file_phase(next, FilePhase::Overwrite);
        }
        result
    }
    fn confirm_file_overwrite_inner(&mut self, token: FileToken, yes: bool) -> Result<FileOutcome> {
        self.file_phase(token, FilePhase::Overwrite)?;
        if !yes {
            return self.advance_file_phase(token, FilePhase::SavePath, None);
        }
        let path = self.copy_file_path(
            self.file
                .operation
                .as_ref()
                .expect("checked")
                .destination
                .as_deref()
                .expect("overwrite target"),
        )?;
        self.perform_file_save(token, path)
    }
    fn perform_file_save(&mut self, token: FileToken, path: PathBuf) -> Result<FileOutcome> {
        self.perform_file_save_guard(token, path, || Ok(()))
    }
    fn perform_file_save_guard(&mut self, token: FileToken, path: PathBuf, guard: impl FnOnce() -> Result<()>) -> Result<FileOutcome> {
        self.validate_file_operation(token)?;
        let intent = self.file.operation.as_ref().expect("checked").intent;
        let next = if matches!(
            intent,
            FileIntent::WindowClose | FileIntent::Command(FileKind::New | FileKind::Open)
        ) {
            Some(self.next_file_token(token)?)
        } else {
            None
        };
        let hash = self.current_file_hash()?;
        let path = self.reserve_file_path(path)?;
        #[cfg(feature = "occt-brep")]
        if Self::document_has_brep_sources(self.document()) {
            guard()?;
            return self.start_brep_file_save(token, path, hash);
        }
        self.save_archive_for_batch_guard(&path.path, 0, guard)?;
        self.finish_file_save(token, path, hash, intent, next)
    }

    fn finish_file_save(&mut self, token: FileToken, path: ReservedFilePath, hash: [u8; 32],
        intent: FileIntent, next: Option<FileToken>) -> Result<FileOutcome> {
        let path = self.accept_file_path_owner(path);
        self.file.path = Some(path);
        self.release_file_storage();
        self.file.saved = Some(hash);
        self.file.accepted_save = Some(FileSaveReceipt {
            token,
            fingerprint: hash,
        });
        match intent {
            FileIntent::WindowClose => {
                self.publish_file_phase(next.expect("preflight"), FilePhase::CloseReady, None);
                Ok(FileOutcome::SavedAndCloseReady)
            }
            FileIntent::Command(FileKind::Open) => {
                self.publish_file_phase(next.expect("preflight"), FilePhase::OpenPath, None);
                Ok(FileOutcome::SavedPending)
            }
            FileIntent::Command(FileKind::New) => match self.replace_with_new(token) {
                Ok(_) => Ok(FileOutcome::SavedAndReplaced),
                Err(error) => {
                    self.publish_file_phase(next.expect("preflight"), FilePhase::Unsaved, None);
                    Err(error)
                }
            },
            FileIntent::Command(FileKind::Save | FileKind::SaveAs) => {
                self.file.operation = None;
                self.release_file_storage();
                Ok(FileOutcome::Saved)
            }
        }
    }

    #[cfg(feature = "occt-brep")]
    fn start_brep_file_save(&mut self, token: FileToken, destination: ReservedFilePath, hash: [u8; 32]) -> Result<FileOutcome> {
        if self.file_save_worker.is_some() || self.file_open_worker.is_some() || self.is_running() { return Err(Error::Busy); }
        let next = self.next_file_token(token)?;
        next.serial.checked_add(1).ok_or(Error::Overflow("file response serial"))?;
        let path_bytes = destination.path.capacity() as u64;
        let capture = self.capture_brep_save_sources(Usage { bytes: path_bytes, ..Usage::default() })?;
        let host = crate::brep_restore_host::BrepRestoreHost::for_project()?;
        let worker_path = self.reserve_file_path(self.copy_file_path(&destination.path)?)?;
        let cancel = lamynus_core::transaction::Cancellation::default();
        let worker_cancel = cancel.clone();
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        std::thread::Builder::new().name("lamynus-brep-save".into()).spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                capture.prepare(&host, &worker_path.path, &worker_cancel)))
                .unwrap_or_else(|_| Err(Error::Io("BRep save worker panicked".into())));
            let _ = sender.send(result);
        }).map_err(|error| Error::Io(format!("BRep save worker start: {error}")))?;
        self.publish_file_phase(next, FilePhase::SavePreparing, None);
        self.file_save_worker = Some(FileSaveWorker { token: next, destination: Some(destination), hash, cancel, receiver });
        Ok(FileOutcome::Pending)
    }

    pub fn file_save_worker_pending(&self) -> bool {
        #[cfg(feature = "occt-brep")]
        { self.file_save_worker.is_some() }
        #[cfg(not(feature = "occt-brep"))]
        { false }
    }

    #[cfg(feature = "occt-brep")]
    pub fn poll_file_save_worker(&mut self) -> Option<Result<FileOutcome>> {
        let mut worker = self.file_save_worker.take()?;
        let result = match worker.receiver.try_recv() {
            Ok(result) => result,
            Err(std::sync::mpsc::TryRecvError::Empty) => { self.file_save_worker = Some(worker); return None; }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Err(Error::Io("BRep save worker exited".into())),
        };
        let outcome = (|| {
            if worker.cancel.is_canceled() { return Err(Error::Canceled); }
            self.file_phase(worker.token, FilePhase::SavePreparing)?;
            let intent = self.file.operation.as_ref().expect("checked").intent;
            let next = if matches!(intent, FileIntent::WindowClose | FileIntent::Command(FileKind::New | FileKind::Open)) {
                Some(self.next_file_token(worker.token)?)
            } else { None };
            let prepared = result?;
            prepared.publish(&self.coordinator, &worker.cancel)?;
            self.finish_file_save(worker.token, worker.destination.take().expect("save destination"), worker.hash, intent, next)
        })();
        if outcome.is_err() && self.file.operation.as_ref().is_some_and(|operation| operation.token == worker.token) {
            if let Ok(next) = self.next_file_token(worker.token) {
                self.publish_file_phase(next, FilePhase::SavePath, None);
            } else {
                self.file.operation = None;
                self.release_file_storage();
            }
        }
        Some(outcome)
    }

    #[cfg(not(feature = "occt-brep"))]
    pub fn poll_file_save_worker(&mut self) -> Option<Result<FileOutcome>> { None }

    #[cfg(feature = "occt-brep")]
    pub(super) fn document_has_brep_sources(document: &Document) -> bool {
        document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
            .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot))
            .any(|geometry| matches!(geometry, Geometry::Brep(_) | Geometry::NativeBrep(_)))
    }

    /// Save a batch result using the same admission as interactive Save.
    pub fn save_archive_for_batch(&self, path: &Path) -> Result<()> {
        lamynus_archive::require_project_path(path)?;
        let path_bytes = path.as_os_str().as_encoded_bytes().len() as u64;
        #[cfg(feature = "occt-brep")]
        if Self::document_has_brep_sources(self.document()) {
            let capture = self.capture_brep_save_sources(Usage { bytes: path_bytes, ..Usage::default() })?;
            let host = crate::brep_restore_host::BrepRestoreHost::for_project()?;
            let cancel = lamynus_core::transaction::Cancellation::default();
            return capture.prepare(&host, path, &cancel)?.publish(&self.coordinator, &cancel);
        }
        self.save_archive_for_batch_guard(path, path_bytes, || Ok(()))
    }

    /// Capture all distinct attested BRep sources in the current document for
    /// off-thread staging. Unattested canonical sources are refused before
    /// starting the worker; no file or document is changed by this method.
    #[cfg(feature = "occt-brep")]
    pub fn capture_brep_save_sources(&self, extra: Usage) -> Result<BrepSaveCapture> {
        self.capture_brep_sources_for_document(self.document(), extra)
    }

    /// Capture source proofs for a detached projection of the current document.
    /// Its owning selection operation must still be revalidated at publication.
    #[cfg(feature = "occt-brep")]
    pub fn capture_brep_sources_for_document(&self, document: &Document, extra: Usage) -> Result<BrepSaveCapture> {
        use lamynus_core::budget::memory::MemoryClass;
        use lamynus_kernel::brep::{RegisteredTopologySource, SharedTopologyProof};
        if document.id != self.document || document.revision != self.document().revision {
            return Err(Error::Stale("BRep selection document"));
        }
        let limits = *self.coordinator.limits();
        let mut held = self.scene_cache_usage()?;
        held.add(extra, &limits)?;
        let geometry = || document.entities.values().chain(document.definitions.values().flat_map(|definition| &definition.members))
            .map(|entity| &entity.geometry).chain(document.results.values().map(|result| &result.geometry_snapshot));
        let count = geometry().filter(|item| matches!(item, Geometry::Brep(_) | Geometry::NativeBrep(_))).count();
        if count == 0 { return Err(Error::Invalid("BRep save sources")); }
        if count as u64 > limits.max_nodes { return Err(Error::Budget("BRep save sources")); }
        if let Some(cache) = &self.brep_archive_cache {
            let covered = geometry().all(|item| match item {
                Geometry::Brep(source) => std::iter::successors(Some(cache.as_ref()), |entry| entry.previous.as_deref())
                    .any(|entry| entry.bindings.binary_search(&source.canonical_fingerprints().1).is_ok()),
                Geometry::NativeBrep(_) => true,
                _ => true,
            });
            if covered {
                let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
                let metadata = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, 1, physical, held)?;
                let peer = self.coordinator.capture_transaction_preparation_peer(held)?;
                return Ok(BrepSaveCapture { peer, document: self.document, sources: Vec::new(),
                    cached: Some(Arc::clone(cache)), held, _metadata: metadata });
            }
        }
        let planned = Usage::array::<RegisteredTopologySource>(count)?.bytes
            .checked_add(Usage::btree::<[u8; 32], ()>(count)?.bytes)
            .ok_or(Error::Overflow("BRep save source metadata"))?.max(1);
        let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
        let mut metadata = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, planned, physical(), held)?;
        let mut sources = Vec::new();
        sources.try_reserve_exact(count).map_err(|_| Error::Budget("BRep save source metadata"))?;
        let actual = Usage::array::<RegisteredTopologySource>(sources.capacity())?.bytes
            .checked_add(Usage::btree::<[u8; 32], ()>(count)?.bytes)
            .ok_or(Error::Overflow("BRep save source metadata"))?.max(1);
        if actual > metadata.bytes() {
            let extra = actual - metadata.bytes();
            self.coordinator.grow_external_memory_with_held(&mut metadata, extra, physical(), held)?;
        }
        metadata.set_allocated_bytes(actual)?;
        let mut seen = std::collections::BTreeSet::new();
        for item in geometry() {
            let source = match item {
                Geometry::Brep(source) => source,
                Geometry::NativeBrep(_) => continue,
                _ => continue,
            };
            if !seen.insert(source.canonical_fingerprints().1) { continue; }
            if std::iter::successors(self.brep_archive_cache.as_deref(), |cache| cache.previous.as_deref())
                .any(|cache| cache.bindings.binary_search(&source.canonical_fingerprints().1).is_ok()) { continue; }
            let proof = self.topology_cache.as_ref().and_then(|cache| cache.find_shared_source(self.document(), source))
                .or_else(|| self.coordinator.first_current_evidence::<SharedTopologyProof>(self.document,
                    |_, proof, _| proof.shares_canonical_allocations(source)))
                .ok_or(Error::Missing("BRep save topology proof"))?;
            if proof.verify_unchanged_source(&self.coordinator).is_err() && !proof.rebind_shared_source(&self.coordinator)? {
                return Err(Error::Stale("BRep save topology proof"));
            }
            sources.push(super::topology_remesh::capture_proof_source(self, proof)?);
        }
        drop(seen);
        let retained = Usage::array::<RegisteredTopologySource>(sources.capacity())?.bytes.max(1);
        metadata.set_allocated_bytes(retained)?;
        metadata.shrink_to(retained)?;
        let peer = self.coordinator.capture_transaction_preparation_peer(held)?;
        Ok(BrepSaveCapture { peer, document: self.document, sources, cached: self.brep_archive_cache.clone(), held, _metadata: metadata })
    }

    fn save_archive_for_batch_guard(&self, path: &Path, path_bytes: u64, guard: impl FnOnce() -> Result<()>) -> Result<()> {
        let limits = *self.coordinator.limits();
        let mut auxiliary = self.scene_cache_usage()?;
        auxiliary.add(
            Usage {
                bytes: path_bytes,
                ..Usage::default()
            },
            &limits,
        )?;
        let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
        // Admit only the next phase, retaining actual buffers and old/new
        // overlap. Other shared-account work may use the remaining headroom.
        let mut reservation = Some(self.coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache,
            self.document().validation_scratch_usage(&limits)?.bytes.max(1), physical, auxiliary,
        )?);
        guard()?;
        Archive::save_with_admission(
            &path,
            self.document(),
            &limits,
            &lamynus_core::transaction::Cancellation::default(),
            |allocated, pending| {
                let requested = allocated.checked_add(pending).ok_or(Error::Overflow("save memory budget"))?;
                if requested == 0 { reservation = None; return Ok(()); }
                if let Some(lease) = reservation.as_mut() {
                    // JSON preflight reports each token. Reuse an admitted
                    // window within this phase instead of scanning all owners
                    // and sampling the OS for every scalar.
                    if pending != 0 && requested <= lease.bytes()
                        && lease.bytes() - lease.pending_bytes() == allocated { return Ok(()); }
                    lease.set_allocated_bytes(allocated.min(lease.bytes()))?;
                    if requested > lease.bytes() {
                        let additional = requested - lease.bytes();
                        let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                        // A bounded admission quantum, not a model/native peak
                        // multiplier. Near the ceiling retry the exact request.
                        let batch = additional.max(64 * 1024);
                        match self.coordinator.grow_external_memory_with_held(lease, batch, physical, auxiliary) {
                            Err(Error::Budget(_)) if batch > additional =>
                                self.coordinator.grow_external_memory_with_held(lease, additional, physical, auxiliary)?,
                            other => other?,
                        }
                    } else {
                        lease.shrink_to(requested)?;
                    }
                    lease.set_allocated_bytes(allocated)?;
                    if pending != 0 { lease.recheck_pending()?; }
                } else {
                    let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                    reservation = Some(self.coordinator.reserve_external_memory_with_allocated(
                        lamynus_core::budget::memory::MemoryClass::CpuCache, requested, allocated, physical, auxiliary)?);
                }
                Ok(())
            },
        )?;
        drop(reservation);
        Ok(())
    }
    pub(super) fn replacement_hold(&self, extra: Usage) -> Result<Usage> {
        let mut auxiliary = self.scene_cache_usage()?;
        auxiliary.add(extra, self.coordinator.limits())?;
        self.coordinator.retained_usage_with_held_usage(auxiliary)
    }
    fn candidate_controller_overhead(extra: Usage, limits: &Limits) -> Result<Usage> {
        let mut usage = extra;
        usage.add(Workspace::startup_usage()?, limits)?;
        usage.add(Usage::array::<Self>(1)?, limits)?;
        usage.add(Usage::btree::<DocumentId, Arc<Document>>(1)?, limits)?;
        usage.add(Usage::array::<Document>(1)?, limits)?;
        Ok(usage)
    }
    fn publish_reserved_file_replacement(
        &mut self,
        reservation: lamynus_core::transaction::ExternalMemoryReservation,
        candidate: Self,
    ) -> Result<()> {
        self.publish_reserved_replacement(reservation, candidate, lamynus_core::changes::ChangeCause::Replace, Usage::default())
    }
    pub(super) fn publish_reserved_replacement(
        &mut self,
        mut reservation: lamynus_core::transaction::ExternalMemoryReservation,
        mut candidate: Self,
        cause: lamynus_core::changes::ChangeCause,
        extra_held: Usage,
    ) -> Result<()> {
        candidate.coordinator.set_undo_policy(self.coordinator.undo_policy())?;
        let already_shared = reservation.belongs_to(&candidate.coordinator.external_memory_account());
        let candidate_bytes = if already_shared {
            let mut local = candidate.coordinator.local_retained_usage()?;
            local.add(candidate.scene_cache_usage()?, candidate.coordinator.limits())?;
            local.bytes
        } else {
            candidate.replacement_hold(Usage::default())?.bytes
        };
        let scene = candidate.scene.as_ref().ok_or(Error::Missing("replacement scene"))?;
        let buffer_bytes = scene.shared_buffer_bytes();
        let arena = scene.picking_arena_bytes()?;
        let metadata = scene.metadata_storage_usage()?.bytes;
        let owner_overhead = if buffer_bytes == 0 { 0 } else { super::scene_buffer_lease_overhead() };
        let required = candidate_bytes.checked_add(owner_overhead).and_then(|bytes| bytes.checked_add(arena))
            .ok_or(Error::Overflow("replacement scene owner"))?;
        let mut auxiliary = self.scene_cache_usage()?;
        auxiliary.add(extra_held, self.coordinator.limits())?;
        let additional = required.saturating_sub(reservation.bytes());
        if additional != 0 {
            let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut reservation, additional, physical, auxiliary)?;
        }
        if !already_shared {
            candidate.scene.as_mut().ok_or(Error::Missing("replacement scene"))?.clear_ordinary_brep_pins();
            candidate.coordinator.adopt_external_captures(&self.coordinator)?;
            candidate.scene.as_mut().ok_or(Error::Missing("replacement scene"))?.pin_ordinary_brep_displays(
                &candidate.coordinator, auxiliary,
                || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes)))?;
        }
        candidate.scene.as_ref().ok_or(Error::Missing("replacement scene"))?.transfer_memory_allowance(&mut reservation, &candidate.coordinator, auxiliary)?;
        if buffer_bytes != 0 {
            let bytes = buffer_bytes.checked_add(owner_overhead).ok_or(Error::Overflow("replacement scene owner"))?;
            let buffer_reservation = reservation.split_off(bytes)?;
            let scene = candidate.scene.as_ref().ok_or(Error::Missing("replacement scene"))?;
            let lease = super::SceneBufferLease::new(None, buffer_reservation)?;
            scene.bind_shared_buffer_owner(lease.clone());
            *candidate.scene_buffer_owner.lock().unwrap_or_else(|e| e.into_inner()) = Some(super::SceneBufferOwner {
                epoch: scene.epoch, document: Arc::downgrade(&scene.document), bytes: buffer_bytes, lease,
            });
        }
        let file_bytes = candidate.bind_file_storage_from(&mut reservation)?;
        let candidate_bytes = candidate_bytes.checked_sub(buffer_bytes).and_then(|bytes| bytes.checked_sub(metadata))
            .and_then(|bytes| bytes.checked_sub(file_bytes))
            .ok_or(Error::Invalid("replacement scene accounting"))?;
        let admission = self.coordinator.replacement_admission();
        let mut old = None;
        let retired;
        let old_stl_session = self.stl_session.token.clone();
        {
            let mut guard = admission.lock();
            let transfer = guard.prepare_candidate_reservation(&self.coordinator, &mut reservation,
                Usage { bytes: candidate_bytes, ..Usage::default() }, auxiliary)?;
            retired = transfer.publish_retaining_old(|| {
                // Serialize replacement with the final STL rename: whichever
                // acquires this guard first publishes before the other.
                let mut session = old_stl_session.lock().unwrap_or_else(|e| e.into_inner());
                candidate.move_contract_state(self);
                #[cfg(feature = "occt-brep")]
                { candidate.background_wireframe_enabled = self.background_wireframe_enabled; }
                old = Some(std::mem::replace(self, candidate));
                *session = false;
            });
        }
        drop(old);
        drop(retired);
        self.sync_published(cause);
        Ok(())
    }
    pub(super) fn build_reserved_document_replacement(
        &self,
        document: Document,
        held: Usage,
        auxiliary: Usage,
        mut reservation: lamynus_core::transaction::ExternalMemoryReservation,
    ) -> Result<(Self, lamynus_core::transaction::ExternalMemoryReservation)> {
        let limits = *self.coordinator.limits();
        self.validate_replacement_project_state(&document, auxiliary)?;
        let mut estimated = Self::candidate_controller_overhead(Usage::default(), &limits)?;
        estimated.add(document.validation_peak_estimate(&limits, true)?, &limits)?;
        estimated.add(Scene::candidate_preflight_scratch(&document, &limits)?, &limits)?;
        if estimated.bytes > reservation.bytes() {
            let additional = estimated.bytes - reservation.bytes();
            let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut reservation, additional, physical, auxiliary)?;
        }
        let scene_peak = Scene::candidate_scene_peak(&document, &limits)?;
        let required = estimated.bytes.checked_add(scene_peak).ok_or(Error::Overflow("replacement scene peak"))?;
        if required > reservation.bytes() {
            let additional = required - reservation.bytes();
            let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut reservation, additional, physical, auxiliary)?;
        }
        let candidate = Self::new_with_held(document, limits, held)?;
        Ok((candidate, reservation))
    }

    /// Prepare and publish an already bound experimental BRep document. The
    /// caller owns external input in `extra_held`; source guards remain live
    /// until the replacement coordinator and scene have taken ownership.
    #[cfg(feature = "occt-brep")]
    pub(crate) fn named_brep_replacement_hold(&self) -> Result<Usage> {
        self.replacement_hold(Usage::default())
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn prepare_named_brep_replacement(peer: &TransactionCoordinator,
        bound: crate::brep_restore_host::BoundBrepDocument, proof: super::project_state::ValidatedProjectResources,
        archive: Arc<[u8]>, input_owner: lamynus_core::transaction::ExternalMemoryReservation,
        held: Usage, auxiliary: Usage, cancel: &lamynus_core::transaction::Cancellation) -> Result<PreparedNamedBrepOpen> {
        use lamynus_core::budget::memory::MemoryClass;
        let result = (|| {
            let check = || if cancel.is_canceled() { Err(Error::Canceled) } else { Ok(()) };
            check()?;
            let cache = shared_brep_archive_cache(peer, bound.document(), archive, input_owner, auxiliary)?;
            let object_count = bound.document().entities.len();
            let layer_count = bound.document().layer_order.len();
            let (document, owners, context) = bound.into_replacement_parts();
            if peer.capture_context(None)?.0 != context { return Err(Error::Stale("BRep replacement context")); }
            let limits = *peer.limits();
            let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            let mut reservation = peer.reserve_external_memory_with_held(MemoryClass::CpuCache, 1, physical(), auxiliary)?;
            let restored = Archive::restore_document_with_admission(document, &limits, &crate::supported_replay_modules(), |needed| {
                check()?;
                if needed > reservation.bytes() {
                    let extra = needed - reservation.bytes();
                    peer.grow_external_memory_with_held(&mut reservation, extra, physical(), auxiliary)?;
                }
                reservation.recheck_pending()
            })?;
            proof.verify(&restored.document)?;
            let mut overhead = Self::candidate_controller_overhead(Usage::default(), &limits)?;
            overhead.add(Scene::candidate_preflight_scratch(&restored.document, &limits)?, &limits)?;
            let planning = peer.reserve_external_memory_with_held(MemoryClass::CpuCache, overhead.bytes.max(1), physical(), auxiliary)?;
            let store = peer.representation_store();
            let scene_peak = Scene::candidate_scene_peak_with_representations(&restored.document, &limits,
                &store.lock().unwrap_or_else(|error| error.into_inner()))?;
            drop((store, planning));
            let extra = overhead.bytes.checked_add(scene_peak).ok_or(Error::Overflow("BRep replacement scene"))?;
            if extra != 0 { peer.grow_external_memory_with_held(&mut reservation, extra, physical(), auxiliary)?; }
            let initial = Self::prepare_initial_scene(restored.document, limits, held, |coordinator, _| {
                check()?;
                coordinator.adopt_external_captures(peer)?;
                coordinator.share_brep_representations_for_replacement(peer, auxiliary, check)?;
                let mut scene_held = auxiliary;
                scene_held.add(Workspace::startup_usage()?, &limits)?;
                Ok(scene_held)
            })?;
            check()?;
            Ok(PreparedNamedBrepOpen { initial, reservation, context, diagnostics: restored.diagnostics,
                cache, _owners: owners, _proof: proof, object_count, layer_count })
        })();
        if result.is_err() { peer.prune_orphaned_brep_representations(); }
        result
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn publish_named_brep_replacement(&mut self, prepared: PreparedNamedBrepOpen,
        cancel: &lamynus_core::transaction::Cancellation) -> Result<()> {
        let result = (|| {
            if cancel.is_canceled() { return Err(Error::Canceled); }
            if self.coordinator.capture_context(None)?.0 != prepared.context { return Err(Error::Stale("BRep replacement context")); }
            let PreparedNamedBrepOpen { initial, reservation, diagnostics, cache, _owners, _proof, .. } = prepared;
            let mut candidate = Self::from_prepared_initial(initial)?;
            if !diagnostics.is_empty() { candidate.file.saved = None; }
            candidate.file.diagnostics = diagnostics;
            candidate.brep_archive_cache = Some(cache);
            if cancel.is_canceled() { return Err(Error::Canceled); }
            self.publish_reserved_replacement(reservation, candidate, lamynus_core::changes::ChangeCause::Replace, Usage::default())?;
            drop((_owners, _proof));
            Ok(())
        })();
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn replace_bound_brep_document(&mut self, bound: crate::brep_restore_host::BoundBrepDocument,
        extra_held: Usage, cancel: &lamynus_core::transaction::Cancellation) -> Result<()> {
        let result = (|| {
            use lamynus_core::budget::memory::MemoryClass;
            let (document, owners, context) = bound.into_replacement_parts();
            let check = || -> Result<()> {
                if cancel.is_canceled() { return Err(Error::Canceled); }
                if self.coordinator.capture_context(None)?.0 != context { return Err(Error::Stale("BRep replacement context")); }
                Ok(())
            };
            check()?;
            let limits = *self.coordinator.limits();
            let held = self.replacement_hold(extra_held)?;
            let mut auxiliary = self.scene_cache_usage()?;
            auxiliary.add(extra_held, &limits)?;
            let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            let mut reservation = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, 1, physical(), auxiliary)?;
            let restored = Archive::restore_document_with_admission(document, &limits, &crate::supported_replay_modules(), |needed| {
                check()?;
                if needed > reservation.bytes() {
                    let extra = needed - reservation.bytes();
                    self.coordinator.grow_external_memory_with_held(&mut reservation, extra, physical(), auxiliary)?;
                }
                reservation.recheck_pending()
            })?;
            check()?;
            self.validate_replacement_project_state(&restored.document, auxiliary)?;
            let mut overhead = Self::candidate_controller_overhead(Usage::default(), &limits)?;
            overhead.add(Scene::candidate_preflight_scratch(&restored.document, &limits)?, &limits)?;
            let planning = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, overhead.bytes.max(1), physical(), auxiliary)?;
            let store = self.coordinator.representation_store();
            let scene_peak = Scene::candidate_scene_peak_with_representations(&restored.document, &limits,
                &store.lock().unwrap_or_else(|error| error.into_inner()))?;
            drop((store, planning));
            let extra = overhead.bytes.checked_add(scene_peak).ok_or(Error::Overflow("BRep replacement scene"))?;
            if extra != 0 { self.coordinator.grow_external_memory_with_held(&mut reservation, extra, physical(), auxiliary)?; }
            let mut candidate = Self::new_with_held_and_setup(restored.document, limits, held, |coordinator, _| {
                check()?;
                coordinator.adopt_external_captures(&self.coordinator)?;
                coordinator.share_brep_representations_for_replacement(&self.coordinator, auxiliary, check)?;
                let mut scene_held = auxiliary;
                scene_held.add(Workspace::startup_usage()?, &limits)?;
                Ok(scene_held)
            })?;
            if !restored.diagnostics.is_empty() { candidate.file.saved = None; }
            candidate.file.diagnostics = restored.diagnostics;
            check()?;
            self.publish_reserved_replacement(reservation, candidate, lamynus_core::changes::ChangeCause::Replace, extra_held)?;
            drop(owners);
            Ok(())
        })();
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    pub fn test_replace_bound_brep_document(&mut self, bound: crate::brep_restore_host::BoundBrepDocument,
        extra_held: Usage, cancel: &lamynus_core::transaction::Cancellation) -> Result<()> {
        self.replace_bound_brep_document(bound, extra_held, cancel)
    }
    fn replace_with_new(&mut self, token: FileToken) -> Result<FileOutcome> {
        self.replace_with_new_guard(token, || Ok(()))
    }
    fn replace_with_new_guard<F>(&mut self, token: FileToken, guard: F) -> Result<FileOutcome>
    where F: FnOnce() -> Result<()> {
        self.replace_with_new_guards(token, || Ok(()), guard)
    }
    fn replace_with_new_guards<P, F>(&mut self, token: FileToken, preparing: P, guard: F) -> Result<FileOutcome>
    where P: FnOnce() -> Result<()>, F: FnOnce() -> Result<()> {
        self.validate_file_operation(token)?;
        let limits = *self.coordinator.limits();
        let held = self.replacement_hold(Usage {
            bytes: 512,
            ..Usage::default()
        })?;
        let document = Document::with_template_tolerance("Untitled");
        let auxiliary = self.scene_cache_usage()?;
        let mut estimated = Self::candidate_controller_overhead(Usage::default(), &limits)?;
        estimated.add(document.validation_peak_estimate(&limits, true)?, &limits)?;
        estimated.add(Scene::candidate_planning_scratch(&document)?, &limits)?;
        let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
        let mut reservation = self.coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache, estimated.bytes.max(1), physical, auxiliary,
        )?;
        let scene_peak = Scene::candidate_scene_peak(&document, &limits)?;
        if scene_peak != 0 {
            let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut reservation, scene_peak, physical, auxiliary)?;
        }
        preparing()?;
        let candidate = Self::new_with_held(document, limits, held)?;
        guard()?;
        // Observers and the published change ring survive a document
        // replacement: a caller that tracks the document keeps its subscription.
        self.publish_reserved_file_replacement(reservation, candidate)?;
        Ok(FileOutcome::Replaced)
    }
    /// Start the UI Open path without changing the published world or scene.
    pub fn request_file_open_worker(&mut self, token: FileToken, path: &Path) -> Result<FileOutcome> {
        self.file_phase(token, FilePhase::OpenPath)?;
        let path = self.native_file_path(path, true)?;
        self.start_file_open_worker(token, path, true)
    }

    fn start_file_open_worker(&mut self, token: FileToken, path: PathBuf, name_from_path: bool) -> Result<FileOutcome> {
        self.start_open_with_units(token, path, name_from_path, Default::default())
    }

    pub fn request_rhino_open_with_units(&mut self, token: FileToken, path: &Path, units: lamynus_exchange::UnitResolution) -> Result<FileOutcome> {
        let path = self.native_file_path(path, true)?;
        if !is_rhino_document(&path) { return Err(Error::Invalid("Rhino source path")); }
        self.start_open_with_units(token, path, true, units)
    }

    fn start_open_with_units(&mut self, token: FileToken, path: PathBuf, name_from_path: bool, units: lamynus_exchange::UnitResolution) -> Result<FileOutcome> {
        use lamynus_core::budget::memory::MemoryClass;
        self.file_phase(token, FilePhase::OpenPath)?;
        if self.file_open_worker.is_some() || self.is_running() { return Err(Error::Busy); }
        let next = self.next_file_token(token)?;
        let scene_publication = self.scene.as_ref().ok_or(Error::Missing("Open scene"))?.publication_id();
        let selection_revision = self.selection_state().revision;
        let sub_revision = self.sub_revision();
        let limits = *self.coordinator.limits();
        let path_usage = Usage { bytes: path.capacity() as u64, ..Usage::default() };
        let held = self.replacement_hold(path_usage)?;
        let mut auxiliary = self.scene_cache_usage()?;
        auxiliary.add(path_usage, &limits)?;
        let physical = lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        let scene_bytes = self.scene_cache_usage()?.bytes;
        let current_scene = self.coordinator.reserve_external_memory_with_allocated(
            MemoryClass::CpuCache, scene_bytes.checked_add(4096).ok_or(Error::Overflow("Open scene owner"))?,
            scene_bytes, physical, Usage::default())?;
        let metadata_bytes = (std::mem::size_of::<FileOpenWorker>() + std::mem::size_of::<PreparedFileOpen>()
            + 8 * std::mem::size_of::<usize>()) as u64 + path.capacity() as u64;
        let metadata = self.coordinator.reserve_external_memory_with_allocated(
            MemoryClass::CpuCache, metadata_bytes.max(1), path.capacity() as u64, physical, auxiliary)?;
        let peer = self.coordinator.memory_admission_peer_with_held(auxiliary)?;
        let peer_bytes = self.coordinator.peer_unshared_metadata_bytes()?;
        let peer_metadata = if peer_bytes == 0 { None } else {
            Some(self.coordinator.reserve_external_memory_with_allocated(MemoryClass::CpuCache,
                peer_bytes, peer_bytes, physical, Usage::default())?)
        };
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let owners = FileOpenOwners { _metadata: metadata, _current_scene: current_scene, _peer_metadata: peer_metadata, _source_file: None };
        std::thread::Builder::new().name("lamynus-open-scene".into()).spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Self::prepare_file_open_on_worker(&peer, path, limits, held, auxiliary, &worker_cancel, owners, name_from_path, units)
            })).unwrap_or_else(|_| Err(Error::Io("Open worker panicked".into())));
            if let Err(unsent) = sender.send(result) {
                drop(unsent);
                #[cfg(feature = "occt-brep")]
                peer.prune_orphaned_brep_representations();
            }
        }).map_err(|error| Error::Io(format!("Open worker start: {error}")))?;
        self.publish_file_phase(next, FilePhase::OpenPreparing, None);
        self.file_open_worker = Some(FileOpenWorker { token: next, scene_publication, selection_revision,
            sub_revision, cancel, receiver });
        Ok(FileOutcome::Pending)
    }

    fn prepare_file_open_on_worker(peer: &TransactionCoordinator, path: PathBuf, limits: Limits,
        held: Usage, auxiliary: Usage, cancel: &Arc<std::sync::atomic::AtomicBool>, owners: FileOpenOwners,
        name_from_path: bool, units: lamynus_exchange::UnitResolution) -> Result<PreparedFileOpen> {
        use lamynus_core::budget::memory::MemoryClass;
        use std::sync::atomic::Ordering;
        let check = || if cancel.load(Ordering::Acquire) { Err(Error::Canceled) } else { Ok(()) };
        let project_cancel = lamynus_core::transaction::Cancellation::from_shared_flag(cancel.clone());
        let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
        check()?;
        if is_rhino_document(&path) {
            // Build the entire imported world off-screen. The live session is
            // replaced only after the normal token, cancellation and scene checks.
            let host = crate::three_dm_host::ThreeDmHost::for_import(&limits)?;
            let name = path.file_stem().unwrap_or_default().to_string_lossy().chars().take(240).collect::<String>();
            let document = Document::with_template_tolerance(&name);
            let id = document.id;
            let mut diagnostics = Vec::new();
            let mut reservation = peer.reserve_external_memory_with_held(
                MemoryClass::CpuCache, 4096, physical(), auxiliary)?;
            let mut initial = Self::prepare_initial_scene(document, limits, held, |coordinator, scene_held| {
                coordinator.adopt_external_captures(peer)?;
                let options = lamynus_exchange::ImportOptions {
                    mode: lamynus_exchange::ImportMode::Geometry,
                    brep: if cfg!(feature = "occt-brep") { lamynus_exchange::BrepMode::EditableBestEffort } else { lamynus_exchange::BrepMode::RetainOpaque },
                    max_file_bytes: if limits.max_bytes >= 6 << 30 { 128 << 20 } else { 64 << 20 },
                    units, ..Default::default()
                };
                let receipt = host.import_with_options(coordinator, id, &path, &options, &project_cancel)?;
                check()?;
                let summary = format_import_summary(&receipt);
                diagnostics = receipt.diagnostics;
                diagnostics.push(summary);
                // Opening establishes the baseline. Only Import adds an Undo entry.
                coordinator.discard_oldest_undo()?;
                let world = coordinator.world();
                let doc = world.documents.get(&id).ok_or(Error::Missing("Rhino document"))?;
                let representations = coordinator.representation_store();
                let peak = Scene::candidate_scene_peak_with_representations(doc, &limits,
                    &representations.lock().unwrap_or_else(|e| e.into_inner()))?;
                if peak > 0 {
                    peer.grow_external_memory_with_held(&mut reservation, peak, physical(), auxiliary)?;
                }
                Ok(scene_held)
            })?;
            #[cfg(feature = "occt-brep")]
            super::topology_remesh::prepare_open_scene_wires(&mut initial, &mut reservation, auxiliary, cancel)?;
            check()?;
            return Ok(PreparedFileOpen { initial, reservation, path, diagnostics, _owners: owners,
                #[cfg(feature = "occt-brep")]
                _brep_owners: None,
                #[cfg(feature = "occt-brep")]
                brep_archive_cache: host.take_import_cache() });
        }
        #[cfg(feature = "occt-brep")]
        if is_brep_v6(&path)? {
            return Self::prepare_brep_file_open_on_worker(peer, path, limits, held, auxiliary, cancel, owners, name_from_path);
        }
        let (mut reservation, restored, mut displays) = Archive::open_restored_retaining_displays(
            &path, &limits.remaining_after(held)?, &crate::supported_replay_modules(),
            |bytes| { check()?; peer.reserve_external_memory_with_held(MemoryClass::CpuCache, bytes.max(1), physical(), auxiliary) },
            |reservation, bytes| { check()?; if bytes == 0 { Ok(()) } else {
                peer.grow_external_memory_with_held(reservation, bytes, physical(), auxiliary) } },
            |reservation, estimated| {
                check()?;
                let extra = estimated.saturating_sub(reservation.bytes());
                if extra == 0 { return Ok(()); }
                let batch = extra.max(64 * 1024);
                match peer.grow_external_memory_with_held(reservation, batch, physical(), auxiliary) {
                    Err(Error::Budget(_)) if batch != extra => peer.grow_external_memory_with_held(reservation, extra, physical(), auxiliary),
                    result => result,
                }
            },
        )?;
        check()?;
        super::project_state::validate_replacement_project_state_on(peer, &restored.document, auxiliary, Some(&project_cancel))?;
        rebuild_empty_native_displays(peer, &restored.document, &mut displays, &mut reservation, auxiliary, &check, Some(&project_cancel))?;
        let mut extra = Usage { bytes: path.capacity() as u64, ..Usage::default() };
        extra.add(Usage::array::<String>(restored.diagnostics.capacity())?, &limits)?;
        for diagnostic in &restored.diagnostics {
            extra.add(Usage { bytes: diagnostic.capacity() as u64, ..Usage::default() }, &limits)?;
        }
        let overhead = Self::candidate_controller_overhead(extra, &limits)?.bytes;
        if overhead != 0 { peer.grow_external_memory_with_held(&mut reservation, overhead, physical(), auxiliary)?; }
        let mut document = restored.document;
        if name_from_path && let Some(name) = path.file_name() {
            let bounded: String = name.to_string_lossy().chars().take(240).collect();
            if !bounded.is_empty() { document.name = bounded; }
        }
        let id = document.id;
        let mut initial = Self::prepare_initial_scene(document, limits, held, |coordinator, _| {
            check()?;
            coordinator.adopt_external_captures(peer)?;
            coordinator.adopt_legacy_displays(displays, &mut reservation, auxiliary)?;
            let mut scene_held = auxiliary;
            scene_held.add(Workspace::startup_usage()?, &limits)?;
            let document = coordinator.world().documents.get(&id).ok_or(Error::Missing("replacement document"))?;
            let scratch = Scene::candidate_preflight_scratch(document, &limits)?;
            let planning = coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache,
                scratch.bytes.max(1), physical(), scene_held)?;
            let representations = coordinator.representation_store();
            let peak = Scene::candidate_scene_peak_with_representations(document, &limits,
                &representations.lock().unwrap_or_else(|e| e.into_inner()))?;
            drop(planning);
            if peak != 0 { coordinator.grow_external_memory_with_held(&mut reservation, peak, physical(), scene_held)?; }
            check()?;
            Ok(scene_held)
        })?;
        #[cfg(feature = "occt-brep")]
        super::topology_remesh::prepare_open_scene_wires(&mut initial, &mut reservation, auxiliary, cancel)?;
        check()?;
        Ok(PreparedFileOpen { initial, reservation, path, diagnostics: restored.diagnostics, _owners: owners,
            #[cfg(feature = "occt-brep")]
            _brep_owners: None,
            #[cfg(feature = "occt-brep")]
            brep_archive_cache: None })
    }

    #[cfg(feature = "occt-brep")]
    fn prepare_brep_file_open_on_worker(peer: &TransactionCoordinator, path: PathBuf, limits: Limits,
        held: Usage, auxiliary: Usage, cancel: &Arc<std::sync::atomic::AtomicBool>, mut owners: FileOpenOwners,
        name_from_path: bool) -> Result<PreparedFileOpen> {
        use lamynus_core::budget::memory::MemoryClass;
        let result = (|| {
        let token = lamynus_core::transaction::Cancellation::from_shared_flag(cancel.clone());
        let check = || if token.is_canceled() { Err(Error::Canceled) } else { Ok(()) };
        let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
        check()?;
        let host = crate::brep_restore_host::BrepRestoreHost::for_project()?;
        let (file, bytes, mut input_owner) = read_locked_brep_file(peer, &path, &limits.remaining_after(held)?, auxiliary, &token)?;
        let bound = host.restore_bound_archive(peer, &bytes, true, auxiliary, &token)?;
        let geometry = || bound.document().entities.values().chain(bound.document().definitions.values().flat_map(|definition| &definition.members))
            .map(|entity| &entity.geometry).chain(bound.document().results.values().map(|result| &result.geometry_snapshot));
        let count = geometry().filter(|item| matches!(item, Geometry::Brep(_))).count();
        let base = (std::mem::size_of::<BrepArchiveCache>() + 2 * std::mem::size_of::<usize>()) as u64;
        let planned = base.checked_add(Usage::array::<[u8; 32]>(count)?.bytes).ok_or(Error::Overflow("BRep archive cache"))?;
        peer.grow_external_memory_with_held(&mut input_owner, planned, physical(), auxiliary)?;
        let mut bindings = Vec::new();
        bindings.try_reserve_exact(count).map_err(|_| Error::Budget("BRep archive cache"))?;
        for item in geometry() {
            if let Geometry::Brep(source) = item { bindings.push(source.canonical_fingerprints().1); }
        }
        bindings.sort_unstable(); bindings.dedup();
        let allocation = (bytes.capacity() as u64).checked_add(base)
            .and_then(|n| n.checked_add(Usage::array::<[u8; 32]>(bindings.capacity()).ok()?.bytes))
            .ok_or(Error::Overflow("BRep archive cache"))?;
        if allocation > input_owner.bytes() {
            let extra = allocation - input_owner.bytes();
            peer.grow_external_memory_with_held(&mut input_owner, extra, physical(), auxiliary)?;
        }
        input_owner.set_allocated_bytes(allocation)?;
        input_owner.shrink_to(allocation)?;
        let cache = Arc::new(BrepArchiveCache { bytes: BrepCacheBytes::Owned(bytes), bindings, previous: None, _owner: input_owner });
        let (document, brep_owners, context) = bound.into_replacement_parts();
        owners._source_file = Some(file);
        check()?;
        if peer.capture_context(None)?.0 != context { return Err(Error::Stale("BRep replacement context")); }
        let mut reservation = peer.reserve_external_memory_with_held(MemoryClass::CpuCache, 1, physical(), auxiliary)?;
        let restored = Archive::restore_document_with_admission(document, &limits, &crate::supported_replay_modules(), |needed| {
            check()?;
            if needed > reservation.bytes() {
                let extra = needed - reservation.bytes();
                peer.grow_external_memory_with_held(&mut reservation, extra, physical(), auxiliary)?;
            }
            reservation.recheck_pending()
        })?;
        super::project_state::validate_replacement_project_state_on(peer, &restored.document, auxiliary, Some(&token))?;
        let mut document = restored.document;
        if name_from_path && let Some(name) = path.file_name() {
            let bounded: String = name.to_string_lossy().chars().take(240).collect();
            if !bounded.is_empty() { document.name = bounded; }
        }
        let mut extra = Usage { bytes: path.capacity() as u64, ..Usage::default() };
        extra.add(Usage::array::<String>(restored.diagnostics.capacity())?, &limits)?;
        for diagnostic in &restored.diagnostics { extra.add(Usage { bytes: diagnostic.capacity() as u64, ..Usage::default() }, &limits)?; }
        let overhead = Self::candidate_controller_overhead(extra, &limits)?.bytes;
        if overhead != 0 { peer.grow_external_memory_with_held(&mut reservation, overhead, physical(), auxiliary)?; }
        let id = document.id;
        let mut initial = Self::prepare_initial_scene(document, limits, held, |coordinator, _| {
            check()?;
            coordinator.adopt_external_captures(peer)?;
            coordinator.share_brep_representations_for_replacement(peer, auxiliary, check)?;
            let mut scene_held = auxiliary;
            scene_held.add(Workspace::startup_usage()?, &limits)?;
            let document = coordinator.world().documents.get(&id).ok_or(Error::Missing("replacement document"))?;
            let scratch = Scene::candidate_preflight_scratch(document, &limits)?;
            let planning = coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, scratch.bytes.max(1), physical(), scene_held)?;
            let representations = coordinator.representation_store();
            let peak = Scene::candidate_scene_peak_with_representations(document, &limits,
                &representations.lock().unwrap_or_else(|error| error.into_inner()))?;
            drop((representations, planning));
            if peak != 0 { coordinator.grow_external_memory_with_held(&mut reservation, peak, physical(), scene_held)?; }
            check()?;
            Ok(scene_held)
        })?;
        super::topology_remesh::prepare_open_scene_wires(&mut initial, &mut reservation, auxiliary, cancel)?;
        check()?;
        Ok(PreparedFileOpen { initial, reservation, path, diagnostics: restored.diagnostics, _owners: owners,
            _brep_owners: Some(brep_owners), brep_archive_cache: Some(cache) })
        })();
        if result.is_err() { peer.prune_orphaned_brep_representations(); peer.prune_orphaned_native_representations(); }
        result
    }

    pub fn file_open_worker_pending(&self) -> bool { self.file_open_worker.is_some() }

    pub fn poll_file_open_worker(&mut self) -> Option<Result<FileOutcome>> {
        use std::sync::atomic::Ordering;
        let worker = self.file_open_worker.take()?;
        let result = match worker.receiver.try_recv() {
            Ok(result) => result,
            Err(std::sync::mpsc::TryRecvError::Empty) => { self.file_open_worker = Some(worker); return None; }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Err(Error::Io("Open worker exited".into())),
        };
        let outcome = (|| {
            if worker.cancel.load(Ordering::Acquire) { return Err(Error::Canceled); }
            self.file_phase(worker.token, FilePhase::OpenPreparing)?;
            if self.scene.as_ref().is_none_or(|scene| scene.publication_id() != worker.scene_publication)
                || self.selection_state().revision != worker.selection_revision || self.sub_revision() != worker.sub_revision {
                return Err(Error::Stale("Open scene context"));
            }
            let PreparedFileOpen { initial, reservation, path, diagnostics, _owners,
                #[cfg(feature = "occt-brep")]
                _brep_owners,
                #[cfg(feature = "occt-brep")]
                brep_archive_cache } = result?;
            #[cfg(all(feature = "occt-brep", any(target_os = "macos", target_os = "linux")))]
            if let Some(source) = &_owners._source_file {
                source.recheck(&path)?;
            }
            let mut candidate = Self::from_prepared_initial(initial)?;
            #[cfg(feature = "occt-brep")]
            { candidate.brep_archive_cache = brep_archive_cache; }
            if is_rhino_document(&path) {
                candidate.file.path = None;
                candidate.file.saved = None;
            } else {
                candidate.file.path = Some(path);
            }
            if !diagnostics.is_empty() { candidate.file.saved = None; }
            candidate.file.diagnostics = diagnostics;
            self.publish_reserved_file_replacement(reservation, candidate)?;
            Ok(FileOutcome::Replaced)
        })();
        #[cfg(feature = "occt-brep")]
        if outcome.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        if outcome.is_err() && self.file.operation.as_ref().is_some_and(|operation| operation.token == worker.token) {
            if let Ok(next) = self.next_file_token(worker.token) {
                self.publish_file_phase(next, FilePhase::OpenPath, None);
            } else {
                self.file.operation = None;
                self.release_file_storage();
            }
        }
        Some(outcome)
    }

    fn replace_from_file(&mut self, token: FileToken, path: PathBuf) -> Result<FileOutcome> {
        self.start_file_open_worker(token, path, true)?;
        self.wait_for_file_open_worker()
    }

    fn wait_for_file_open_worker(&mut self) -> Result<FileOutcome> {
        loop {
            if let Some(result) = self.poll_file_open_worker() { return result; }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    /// Load a batch input through the reserved Open path, preserving its saved
    /// document name and accepting an archive regardless of filename extension.
    pub fn open_archive_for_batch(path: &Path, limits: Limits) -> Result<Self> {
        if !is_rhino_document(path) {
            lamynus_archive::require_project_path(path)?;
        }
        let mut controller = Self::new(Document::with_template_tolerance("Batch input"), limits)?;
        if controller.begin_file_operation(FileKind::Open)? != FileOutcome::Pending {
            return Err(Error::Invalid("batch open state"));
        }
        let token = controller.file_operation().ok_or(Error::Missing("batch open"))?.token();
        let bytes = path.as_os_str().as_encoded_bytes();
        if bytes.is_empty() || bytes.len() > PATH_BYTES || bytes.contains(&0) || path.file_name().is_none() {
            return Err(Error::Invalid("batch Open path"));
        }
        let path = std::path::absolute(path).map_err(|error| Error::Io(error.to_string()))?;
        if path.as_os_str().as_encoded_bytes().len() > PATH_BYTES { return Err(Error::Budget("absolute file path bytes")); }
        controller.start_file_open_worker(token, path, false)?;
        let result = controller.wait_for_file_open_worker()?;
        if result != FileOutcome::Replaced { return Err(Error::Invalid("batch open outcome")); }
        Ok(controller)
    }
    fn replace_from_file_guard<F>(&mut self, token: FileToken, path: PathBuf, guard: F) -> Result<FileOutcome>
    where F: FnOnce() -> Result<()> {
        self.replace_from_file_with_planning_sample(token, path, guard, || {
            lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes))
        }, true)
    }
    fn replace_from_file_with_planning_sample<F, S>(&mut self, token: FileToken, path: PathBuf, guard: F, sample: S, name_from_path: bool) -> Result<FileOutcome>
    where F: FnOnce() -> Result<()>, S: FnOnce() -> Option<(u64, u64)> {
        self.file_phase(token, FilePhase::OpenPath)?;
        let limits = *self.coordinator.limits();
        let path_usage = Usage {
            bytes: path.capacity() as u64,
            ..Usage::default()
        };
        let held = self.replacement_hold(path_usage)?;
        let mut auxiliary = self.scene_cache_usage()?;
        auxiliary.add(path_usage, &limits)?;
        let (mut archive_reservation, restored, mut legacy_displays) = Archive::open_restored_retaining_displays(
            &path,
            &limits.remaining_after(held)?,
            &crate::supported_replay_modules(),
            |bytes| {
                let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
                self.coordinator.reserve_external_memory_with_held(
                    lamynus_core::budget::memory::MemoryClass::CpuCache, bytes.max(1), physical, auxiliary,
                )
            },
            |reservation, bytes| {
                if bytes == 0 { return Ok(()); }
                let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
                self.coordinator.grow_external_memory_with_held(reservation, bytes, physical, auxiliary)
            },
            |reservation, estimated| {
                let additional = estimated.saturating_sub(reservation.bytes());
                if additional == 0 { return Ok(()); }
                let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
                // Batch growth so streaming JSON does not query the OS or lock
                // the account for every node. Near the limit, retry exact size.
                let batch = additional.max(64 * 1024);
                match self.coordinator.grow_external_memory_with_held(reservation, batch, physical, auxiliary) {
                    Err(Error::Budget(_)) if batch != additional =>
                        self.coordinator.grow_external_memory_with_held(reservation, additional, physical, auxiliary),
                    result => result,
                }
            },
        )?;
        rebuild_empty_native_displays(&self.coordinator, &restored.document, &mut legacy_displays,
            &mut archive_reservation, auxiliary, &|| Ok(()), None)?;
        let mut extra = path_usage;
        extra.add(
            Usage::array::<String>(restored.diagnostics.capacity())?,
            &limits,
        )?;
        for diagnostic in &restored.diagnostics {
            extra.add(
                Usage {
                    bytes: diagnostic.capacity() as u64,
                    ..Usage::default()
                },
                &limits,
            )?;
        }
        let held = self.replacement_hold(extra)?;
        let candidate_overhead = Self::candidate_controller_overhead(extra, &limits)?;
        if candidate_overhead.bytes != 0 {
            let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut archive_reservation, candidate_overhead.bytes, physical, auxiliary)?;
        }
        // The document name follows the file it was opened from: the title, the
        // status line and a later Save As then name the same document. Without a
        // file name the archive's own name is kept, and the name is bounded so a
        // very long path cannot grow the document without limit.
        let mut document = restored.document;
        if name_from_path && let Some(name) = path.file_name() {
            let bounded: String = name.to_string_lossy().chars().take(240).collect();
            if !bounded.is_empty() {
                document.name = bounded;
            }
        }
        self.validate_replacement_project_state(&document, auxiliary)?;
        // The candidate controller builds its scene in a separate account.
        // Hold its estimated planner and construction peak on the shared
        // account too, before either phase starts.
        let scratch = Scene::candidate_preflight_scratch(&document, &limits)?;
        let planning = self.coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache, scratch.bytes.max(1), sample(), auxiliary,
        )?;
        let has_legacy_displays = !legacy_displays.occt.is_empty() || !legacy_displays.native.is_empty();
        // BRep scene planning needs its representations. The shared-account
        // scene constructor reserves that peak after the legacy handoff.
        let scene_peak = if has_legacy_displays { 0 } else { Scene::candidate_scene_peak(&document, &limits)? };
        drop(planning);
        if scene_peak != 0 {
            let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            self.coordinator.grow_external_memory_with_held(&mut archive_reservation, scene_peak, physical, auxiliary)?;
        }
        let candidate_id = document.id;
        let mut candidate = if has_legacy_displays {
            Self::new_with_held_and_setup(document, limits, held, |coordinator, _| {
                coordinator.adopt_external_captures(&self.coordinator)?;
                coordinator.adopt_legacy_displays(legacy_displays, &mut archive_reservation, auxiliary)?;
                let mut scene_held = auxiliary;
                scene_held.add(Workspace::startup_usage()?, &limits)?;
                let document = coordinator.world().documents.get(&candidate_id).ok_or(Error::Missing("replacement document"))?;
                let scratch = Scene::candidate_preflight_scratch(document, &limits)?;
                let physical = || lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                let planning = coordinator.reserve_external_memory_with_held(
                    lamynus_core::budget::memory::MemoryClass::CpuCache, scratch.bytes.max(1), physical(), scene_held)?;
                let representations = coordinator.representation_store();
                let peak = Scene::candidate_scene_peak_with_representations(document, &limits,
                    &representations.lock().unwrap_or_else(|e| e.into_inner()))?;
                drop(planning);
                if peak != 0 {
                    coordinator.grow_external_memory_with_held(&mut archive_reservation, peak, physical(), scene_held)?;
                }
                Ok(scene_held)
            })?
        } else {
            Self::new_with_held(document, limits, held)?
        };
        candidate.file.path = Some(path);
        if !restored.diagnostics.is_empty() {
            candidate.file.saved = None;
        }
        candidate.file.diagnostics = restored.diagnostics;
        guard()?;
        // Observers and the change ring survive an Open exactly like a New.
        self.publish_reserved_file_replacement(archive_reservation, candidate)?;
        Ok(FileOutcome::Replaced)
    }
    pub fn cancel_file_operation(&mut self, token: FileToken) -> Result<()> {
        if self
            .file
            .operation
            .as_ref()
            .is_none_or(|op| op.token != token)
        {
            return Err(Error::Stale("file operation token"));
        }
        if let Some(worker) = self.file_open_worker.take() {
            worker.cancel.store(true, std::sync::atomic::Ordering::Release);
            drop(worker);
            #[cfg(feature = "occt-brep")]
            self.coordinator.prune_orphaned_brep_representations();
        }
        #[cfg(feature = "occt-brep")]
        drop(self.file_save_worker.take());
        self.file.operation = None;
        self.release_file_storage();
        Ok(())
    }
    /// Import a Rhino 3DM into the open document as one transaction. The native executable is
    /// admitted by the host adapter from trusted configuration, never from the file.
    pub fn import_3dm(&mut self, source: &std::path::Path) -> Result<Vec<String>> {
        self.import_3dm_with_clipboard_metadata(source, None)
    }

    /// Batch conversion preserves Rhino BRep bytes in the project. Editable
    /// conversion belongs to the interactive kernel path and needs topology
    /// evidence before the resulting canonical source can be saved.
    pub fn import_3dm_for_batch(&mut self, source: &Path) -> Result<Vec<String>> {
        self.import_3dm_with_brep_mode(source, None, lamynus_exchange::BrepMode::RetainOpaque, Default::default())
    }

    pub(super) fn import_3dm_with_clipboard_metadata(
        &mut self,
        source: &std::path::Path,
        metadata: Option<&lamynus_exchange::three_dm::ThreeDmLayerSnapshot>,
    ) -> Result<Vec<String>> {
        let mode = if cfg!(feature = "occt-brep") {
            lamynus_exchange::BrepMode::EditableBestEffort
        } else {
            lamynus_exchange::BrepMode::RetainOpaque
        };
        self.import_3dm_with_brep_mode(source, metadata, mode, Default::default())
    }

    pub fn import_3dm_with_units(&mut self, source: &Path, units: lamynus_exchange::UnitResolution) -> Result<Vec<String>> {
        let mode = if cfg!(feature = "occt-brep") { lamynus_exchange::BrepMode::EditableBestEffort } else { lamynus_exchange::BrepMode::RetainOpaque };
        self.import_3dm_with_brep_mode(source, None, mode, units)
    }

    fn import_3dm_with_brep_mode(
        &mut self,
        source: &Path,
        metadata: Option<&lamynus_exchange::three_dm::ThreeDmLayerSnapshot>,
        brep: lamynus_exchange::BrepMode,
        units: lamynus_exchange::UnitResolution,
    ) -> Result<Vec<String>> {
        let host = crate::three_dm_host::ThreeDmHost::for_import(self.coordinator.limits())?;
        #[cfg(feature = "occt-brep")]
        host.seed_import_cache(self.brep_archive_cache.clone());
        let document = self.document;
        let next_selection_revision = self.selection_revision
            .checked_add(1).ok_or(Error::Overflow("selection revision"))?;
        let mut held = self.scene_cache_usage()?;
        let (prepared, receipt) = host.prepare_import_with_metadata(
            &self.coordinator,
            document,
            source,
            &lamynus_exchange::ImportOptions {
                mode: lamynus_exchange::ImportMode::Geometry,
                brep,
                max_file_bytes: if self.coordinator.limits().max_bytes >= 6 << 30 { 128 << 20 } else { 64 << 20 },
                units,
                ..Default::default()
            },
            metadata,
            &lamynus_core::transaction::Cancellation::default(),
        )?;
        held.add(prepared.held_usage(), self.coordinator.limits())?;
        self.commit_with_candidate_scene(prepared, held)?;
        #[cfg(feature = "occt-brep")]
        { self.brep_archive_cache = host.take_import_cache(); }
        self.selection.clear();
        self.selection_order.clear();
        self.release_removed_root_selection();
        self.selection_revision = next_selection_revision;
        let summary = format_import_summary(&receipt);
        let mut diagnostics = receipt.diagnostics;
        diagnostics.push(summary);
        Ok(diagnostics)
    }
    /// Export the current document to Rhino 3DM without changing the document, selection or Undo.
    pub fn export_3dm(&self, target: &std::path::Path) -> Result<Vec<String>> {
        let host = crate::three_dm_host::ThreeDmHost::configured()?;
        let receipt = host.export(
            self.coordinator(),
            self.document,
            target,
            &lamynus_core::transaction::Cancellation::default(),
        )?;
        Ok(receipt.diagnostics)
    }
}
#[cfg(test)]
mod replacement_budget_tests {
    use super::*;
    #[cfg(feature = "occt-brep")]
    #[test]
    fn document_replacement_preserves_background_wireframe_mode() {
        for enabled in [false, true] {
            let mut controller = Controller::new(Document::with_template_tolerance("original"), Limits::default()).unwrap();
            controller.background_wireframe_enabled = enabled;
            controller.restore_master_document(Document::with_template_tolerance("replacement")).unwrap();
            assert_eq!(controller.background_wireframe_enabled, enabled);
        }
    }
    #[test]
    fn late_restore_publication_refusal_keeps_observers_and_history() {
        struct Observer;
        impl super::super::contract::DocumentObserver for Observer {
            fn document_changed(&mut self, _: &lamynus_core::changes::ChangeBatch) -> Result<()> { Ok(()) }
        }
        let limits = Limits { max_bytes: 64 * 1024 * 1024, ..Limits::default() };
        let mut controller = Controller::new(Document::with_template_tolerance("current"), limits).unwrap();
        controller.submit("Point").unwrap(); controller.submit("1,2,3").unwrap();
        controller.add_document_observer(Box::new(Observer));
        let before = controller.coordinator().snapshot();
        let baseline = controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache);
        let candidate_document = Document::with_template_tolerance("restored");
        let held = controller.replacement_hold(Usage::default()).unwrap();
        let auxiliary = controller.scene_cache_usage().unwrap();
        let reservation = controller.coordinator().reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache, 1, None, auxiliary,
        ).unwrap();
        let (candidate, reservation) = controller.build_reserved_document_replacement(candidate_document.clone(), held, auxiliary, reservation).unwrap();
        let pressure = controller.coordinator().reserve_remaining_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::Export, None, auxiliary,
        ).unwrap();
        let result = controller.publish_reserved_replacement(reservation, candidate, lamynus_core::changes::ChangeCause::Restore, Usage::default());
        assert!(matches!(result, Err(Error::Budget(_))), "{result:?}");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.observer_count(), 1);
        assert_eq!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache), baseline);
        drop(pressure);
        controller.restore_master_document(candidate_document).unwrap();
        assert_eq!(controller.observer_count(), 1);
        assert!(controller.document().entities.is_empty());
    }
    use lamynus_core::{budget::memory::MemoryClass, geometry::{Cloud, Geometry}, model::Entity,
        transaction::{TransactionCoordinator, World}};

    #[test]
    fn detached_buffers_keep_old_and_replacement_reservations() {
        let limits = Limits::default();
        let mut original = Document::with_template_tolerance("original");
        let point = Entity::new("old", Geometry::Point([1., 2., 3.]), None);
        original.entities.insert(point.id, point);
        let mut controller = Controller::new(original, limits).unwrap();
        let mut peer = TransactionCoordinator::new(World::new(vec![Document::new("peer")], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let old = controller.scene().unwrap().objects[0].buffers.clone();
        let mut replacement = Document::with_template_tolerance("replacement");
        let point = Entity::new("new", Geometry::Point([4., 5., 6.]), None);
        replacement.entities.insert(point.id, point);
        controller.restore_master_document(replacement).unwrap();
        let new = controller.scene().unwrap().objects[0].buffers.clone();
        assert!(!old.ptr_eq(&new));
        drop(controller);
        let both = peer.external_reserved_bytes(MemoryClass::CpuCache);
        assert!(both > 0);
        drop(old);
        let remaining = peer.external_reserved_bytes(MemoryClass::CpuCache);
        assert!(remaining > 0 && remaining < both, "old and new buffer owners must release independently");
        drop(new);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), 0);
    }

    #[test]
    fn save_reserves_only_its_phases_and_allows_competing_work() {
        const MIB: u64 = 1024 * 1024;
        let limits = Limits { max_bytes: 32 * MIB, ..Limits::default() };
        let mut document = Document::new("save reservation");
        let resource = lamynus_core::resource::Resource::from_bytes("save payload",
            lamynus_core::resource::ResourceKind::OpaqueBinary, &vec![0x5a; MIB as usize], &limits).unwrap();
        document.resources.insert(resource.id, resource);
        let mut controller = Controller::new(document, limits).unwrap();
        let mut peer = TransactionCoordinator::new(World::new(vec![Document::new("peer")], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let path = std::env::temp_dir().join(format!("lamynus-save-lease-{}.lamx", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"original destination").unwrap();
        controller.begin_file_operation(FileKind::SaveAs).unwrap();
        let token = controller.file_operation().unwrap().token();
        let before = controller.coordinator().snapshot();
        let mut competing = None;
        let result = controller.perform_file_save_guard(token, path.clone(), || {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) > 0);
            competing = Some(peer.reserve_external_memory(MemoryClass::Export, 16 * MIB, None)?);
            Err(Error::Canceled)
        });
        assert!(matches!(result, Err(Error::Canceled)));
        assert_eq!(std::fs::read(&path).unwrap(), b"original destination");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), controller.scene.as_ref().unwrap().memory_allowance_bytes());
        drop(competing.take());
        assert!(matches!(controller.perform_file_save_guard(token, path.clone(), || {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) > 0);
            competing = Some(peer.reserve_external_memory(MemoryClass::Export, 16 * MIB, None)?);
            Ok(())
        }), Ok(FileOutcome::Saved)));
        assert_eq!(peer.external_reserved_bytes(MemoryClass::Export), 16 * MIB,
            "Save must finish while competing work retains its own admitted capacity");
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache),
            controller.scene.as_ref().unwrap().memory_allowance_bytes() + controller.file.storage_usage().unwrap().bytes);
        assert_eq!(Archive::open(&path, &limits).unwrap(), *controller.document());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_phase_growth_refusal_preserves_destination_document_and_redo() {
        let limits = Limits { max_bytes: 32 * 1024 * 1024, ..Limits::default() };
        let mut controller = Controller::new(Document::new("save failure"), limits).unwrap();
        for point in ["1,2,3", "4,5,6"] { controller.submit("Point").unwrap(); controller.submit(point).unwrap(); }
        controller.undo().unwrap();
        let mut peer = TransactionCoordinator::new(World::new(vec![], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let path = std::env::temp_dir().join(format!("lamynus-save-growth-{}.lamx", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"original destination").unwrap();
        let before = controller.coordinator().snapshot();
        let baseline = peer.external_reserved_bytes(MemoryClass::CpuCache);
        let mut competing = None;
        let result = controller.save_archive_for_batch_guard(&path, path.capacity() as u64, || {
            competing = Some(peer.reserve_remaining_external_memory_with_held(
                MemoryClass::Export, None, controller.scene_cache_usage()?)?);
            Ok(())
        });
        assert!(matches!(result, Err(Error::Budget(_))), "{result:?}");
        assert_eq!(std::fs::read(&path).unwrap(), b"original destination");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.coordinator().redo_len(), 1);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), baseline - controller.scene.as_ref().unwrap().picking_arena_bytes().unwrap());
        drop(competing);
        controller.redo().unwrap();
        assert_eq!(controller.document().entities.len(), 2);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn open_scene_planning_checks_fresh_physical_headroom_and_preserves_redo() {
        const MIB: u64 = 1024 * 1024;
        let limits = Limits { max_bytes: 64 * MIB, ..Limits::default() };
        let path = std::env::temp_dir().join(format!("lamynus-open-planning-{}.lamx", uuid::Uuid::new_v4()));
        Archive::save(&path, &Document::new("opened"), &limits, &lamynus_core::transaction::Cancellation::default()).unwrap();
        let mut controller = Controller::new(Document::with_template_tolerance("existing"), limits).unwrap();
        for point in ["1,2,3", "4,5,6"] { controller.submit("Point").unwrap(); controller.submit(point).unwrap(); }
        controller.undo().unwrap();
        controller.begin_file_operation(FileKind::Open).unwrap();
        let token = controller.file_operation().unwrap().token();
        controller.decide_unsaved(token, UnsavedDecision::Discard).unwrap();
        let token = controller.file_operation().unwrap().token();
        let before = controller.coordinator().snapshot();
        let mut sampled = false;
        let baseline = controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache);
        let mut published = false;
        let result = controller.replace_from_file_with_planning_sample(token, path.clone(), || { published = true; Ok(()) }, || {
            sampled = true;
            Some((1024 * MIB, 256 * MIB))
        }, true);
        assert!(sampled, "fixture must reach scene planning");
        assert!(matches!(result, Err(Error::Budget("available physical RAM"))));
        assert!(!published, "refused candidate must not reach publication");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.coordinator().redo_len(), 1);
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache), baseline - controller.scene.as_ref().unwrap().picking_arena_bytes().unwrap());
        assert!(matches!(controller.replace_from_file_with_planning_sample(token, path.clone(), || Ok(()), || Some((1024 * MIB, 1024 * MIB)), true), Ok(FileOutcome::Replaced)));
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache),
            controller.scene.as_ref().unwrap().memory_allowance_bytes() + controller.file.storage_usage().unwrap().bytes);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn replacement_inventory_counts_file_path_and_diagnostic_capacity() {
        let limits = Limits::default();
        let mut controller = Controller::new(Document::new("file accounting"), limits).unwrap();
        let before = controller.replacement_hold(Usage::default()).unwrap().bytes;
        controller.file.path = Some(PathBuf::from("a-longer-file-path-for-accounting.lamx"));
        controller.file.diagnostics = vec!["one diagnostic".repeat(100)];
        let file = controller.file.usage(&limits).unwrap().bytes;
        let after = controller.replacement_hold(Usage::default()).unwrap().bytes;
        assert!(file >= controller.file.path.as_ref().unwrap().capacity() as u64 + controller.file.diagnostics[0].capacity() as u64);
        assert_eq!(after - before, file);
    }

    #[test]
    fn archive_input_reservation_blocks_competing_peer_until_restore_finishes() {
        const MIB: u64 = 1024 * 1024;
        let limits = Limits { max_bytes: 64 * MIB, ..Limits::default() };
        let mut input = Document::new("archive input");
        let cloud = Entity::new("cloud", Geometry::Cloud(Cloud {
            points: vec![[1., 2., 3.]; 50_000], normals: vec![], colors: vec![], hidden: vec![],
        }), None);
        input.entities.insert(cloud.id, cloud);
        let path = std::env::temp_dir().join(format!("lamynus-open-input-reservation-{}.lamx", uuid::Uuid::new_v4()));
        Archive::save(&path, &input, &limits, &lamynus_core::transaction::Cancellation::default()).unwrap();
        let controller = Controller::new(Document::new("current"), limits).unwrap();
        let mut peer = TransactionCoordinator::new(World::new(vec![Document::new("peer")], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let held = controller.replacement_hold(Usage::default()).unwrap();
        let result = Archive::open_restored_reserved(&path, &limits.remaining_after(held).unwrap(), &Default::default(), |size| {
            assert!(size > 100_000);
            let probe = limits.max_bytes - peer.retained_usage()?.bytes - size / 2 - 8192;
            drop(peer.reserve_external_memory(MemoryClass::Export, probe, None)?);
            let guard = controller.coordinator().reserve_external_memory(MemoryClass::CpuCache, size, None)?;
            assert!(matches!(peer.reserve_external_memory(MemoryClass::Export, probe, None), Err(Error::Budget(_))));
            Ok(guard)
        });
        assert!(result.is_ok(), "archive restore must succeed");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn new_replacement_refuses_competing_reservation_without_losing_redo() {
        const MIB: u64 = 1024 * 1024;
        let limits = Limits { max_bytes: 64 * MIB, ..Limits::default() };
        let mut document = Document::with_template_tolerance("existing cloud");
        let cloud = Cloud { points: vec![[0., 0., 0.]; 100_000], normals: vec![], colors: vec![], hidden: vec![] };
        let cloud = Entity::new("cloud", Geometry::Cloud(cloud), None);
        document.entities.insert(cloud.id, cloud);
        let mut controller = Controller::new(document, limits).unwrap();
        for point in ["1,2,3", "4,5,6"] { controller.submit("Point").unwrap(); controller.submit(point).unwrap(); }
        controller.undo().unwrap();
        assert_eq!(controller.coordinator().redo_len(), 1);
        controller.begin_file_operation(FileKind::New).unwrap();
        let token = controller.file_operation().unwrap().token();
        let before = controller.coordinator().snapshot();
        let held_before = controller.replacement_hold(Usage::default()).unwrap().bytes;
        let baseline = controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache);
        assert!(held_before > 4 * MIB && held_before < limits.max_bytes / 2);
        let mut peer = TransactionCoordinator::new(World::new(vec![Document::new("peer")], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let interrupted = controller.replace_with_new_guards(token, || {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) > 0,
                "New's candidate must be reserved before controller construction");
            Err(Error::Canceled)
        }, || panic!("canceled preparation must not reach publication"));
        assert!(matches!(interrupted, Err(Error::Canceled)));
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.coordinator().redo_len(), 1);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), baseline);
        let mut reservation = None;
        let result = controller.replace_with_new_guard(token, || {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) > 0,
                "candidate preparation must be reserved before constructing New");
            reservation = Some(peer.reserve_external_memory(MemoryClass::Export, limits.max_bytes - held_before / 2, None)?);
            Ok(())
        });
        assert!(matches!(result, Err(Error::Budget(_))), "New must reject a competing reservation: {result:?}");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.coordinator().redo_len(), 1);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), baseline - controller.scene.as_ref().unwrap().picking_arena_bytes().unwrap(),
            "failed New returns its temporary owners and unused cache quota, retaining source/history");
        drop(reservation);
        assert!(matches!(controller.replace_with_new_guard(token, || Ok(())), Ok(FileOutcome::Replaced)));
        assert_eq!(controller.coordinator().redo_len(), 0);
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache), controller.scene.as_ref().unwrap().memory_allowance_bytes(), "New retains only its published scene owner");
    }

    #[test]
    fn open_replacement_refuses_competing_reservation_without_losing_redo() {
        const MIB: u64 = 1024 * 1024;
        let limits = Limits { max_bytes: 64 * MIB, ..Limits::default() };
        let path = std::env::temp_dir().join(format!("lamynus-replacement-race-{}.lamx", uuid::Uuid::new_v4()));
        Archive::save(&path, &Document::new("opened"), &limits, &lamynus_core::transaction::Cancellation::default()).unwrap();
        let scene_peak = Scene::candidate_scene_peak(&Document::new("opened"), &limits).unwrap();
        let overhead = Controller::candidate_controller_overhead(Usage::default(), &limits).unwrap().bytes;
        let minimum_reserved = std::fs::metadata(&path).unwrap().len() * 2 + scene_peak + overhead;
        let mut document = Document::with_template_tolerance("existing cloud");
        let cloud = Cloud { points: vec![[0., 0., 0.]; 100_000], normals: vec![], colors: vec![], hidden: vec![] };
        let cloud = Entity::new("cloud", Geometry::Cloud(cloud), None);
        document.entities.insert(cloud.id, cloud);
        let mut controller = Controller::new(document, limits).unwrap();
        for point in ["1,2,3", "4,5,6"] { controller.submit("Point").unwrap(); controller.submit(point).unwrap(); }
        controller.undo().unwrap();
        controller.begin_file_operation(FileKind::Open).unwrap();
        let token = controller.file_operation().unwrap().token();
        controller.decide_unsaved(token, UnsavedDecision::Discard).unwrap();
        let token = controller.file_operation().unwrap().token();
        let before = controller.coordinator().snapshot();
        let held_before = controller.replacement_hold(Usage::default()).unwrap().bytes;
        let baseline = controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache);
        let mut peer = TransactionCoordinator::new(World::new(vec![Document::new("peer")], &limits).unwrap(), limits).unwrap();
        peer.adopt_external_captures(controller.coordinator()).unwrap();
        let mut reservation = None;
        let result = controller.replace_from_file_guard(token, path.clone(), || {
            assert!(peer.external_reserved_bytes(MemoryClass::CpuCache) >= minimum_reserved,
                "archive input and candidate scene peak must remain reserved through construction");
            reservation = Some(peer.reserve_external_memory(MemoryClass::Export, limits.max_bytes - held_before / 2, None)?);
            Ok(())
        });
        assert!(matches!(result, Err(Error::Budget(_))), "Open must reject a competing reservation: {result:?}");
        assert_eq!(controller.coordinator().snapshot(), before);
        assert_eq!(controller.coordinator().redo_len(), 1);
        assert_eq!(peer.external_reserved_bytes(MemoryClass::CpuCache), baseline - controller.scene.as_ref().unwrap().picking_arena_bytes().unwrap(),
            "failed Open returns its temporary owners and unused cache quota, retaining source/history");
        drop(reservation);
        assert!(matches!(controller.replace_from_file_guard(token, path.clone(), || Ok(())), Ok(FileOutcome::Replaced)));
        assert_eq!(controller.coordinator().redo_len(), 0);
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::CpuCache),
            controller.scene.as_ref().unwrap().memory_allowance_bytes() + controller.file.storage_usage().unwrap().bytes,
            "Open retains its published scene and actual file heap owners");
        std::fs::remove_file(path).unwrap();
    }
}
