//! Background preparation of an imported bezel's finger cut.
//!
//! The caller must retain and revalidate its session, file, gem and Ring Rail
//! stamps before presenting or publishing this candidate. The job itself has
//! no authority to edit the document.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use lamynus_core::{
    budget::{memory::MemoryClass, Usage},
    brep::Brep,
    geometry::{Mesh, Transform},
    identity::{DocumentId, SourceStamp},
    transaction::{Cancellation, ExternalMemoryReservation, TransactionCoordinator},
    Error, Result,
};

/// The original inputs must all still match before a candidate is used.
#[allow(dead_code)]
pub(super) struct FingerCutGuard {
    pub session: uuid::Uuid,
    pub document: DocumentId,
    pub epoch: u64,
    pub targets: Vec<SourceStamp>,
    pub extras: Vec<lamynus_core::model::Entity>,
    pub extra_sources: Vec<SourceStamp>,
    pub rail: SourceStamp,
    pub radius: f64,
    pub path: Option<std::path::PathBuf>,
    pub digest: Option<[u8; 32]>,
    pub style_name: Option<String>,
    pub provenance: [u8; 32],
    pub match_source: Option<SourceStamp>,
    pub match_styles: std::collections::BTreeSet<String>,
}

#[allow(dead_code)]
pub(super) enum FingerCutState {
    Running { guard: FingerCutGuard, job: FingerCutJob, completed: Vec<FingerCutCandidate>,
        batch_owner: ExternalMemoryReservation },
    Ready { guard: FingerCutGuard, candidates: Vec<FingerCutCandidate>, batch_owner: ExternalMemoryReservation },
}

/// An uncommitted B-rep and its retained allocation reservation.
#[allow(dead_code)]
pub(super) struct FingerCutCandidate {
    pub body: Brep,
    pub owner: ExternalMemoryReservation,
    pub proof: lamynus_kernel::brep::TopologyAttestation,
    pub proof_owner: ExternalMemoryReservation,
}

/// A single, cancellable cut. Dropping the handle requests cancellation;
/// a native call already in progress may finish before its owner is released.
#[allow(dead_code)]
pub(super) struct FingerCutJob {
    cancel: Cancellation,
    receiver: Receiver<Result<FingerCutCandidate>>,
}

#[allow(dead_code)]
impl FingerCutJob {
    /// `input_owner` must already cover the mesh before it was allocated.
    /// `held` accounts for caller-owned scene data while capturing the peer.
    pub fn start(coordinator: &TransactionCoordinator, held: Usage, mesh: Mesh,
        input_owner: ExternalMemoryReservation, placement: Transform, radius: f64,
        deflection: f64, angular: f64) -> Result<Self> {
        let limits = *coordinator.limits();
        let input_bytes = mesh.validate(&limits)?.bytes;
        if !matches!(input_owner.class(), MemoryClass::CpuCache | MemoryClass::Kernel)
            || !input_owner.belongs_to(&coordinator.external_memory_account())
            || input_owner.bytes().saturating_sub(input_owner.pending_bytes()) < input_bytes {
            return Err(Error::Invalid("finger cut input owner"));
        }
        placement.validate()?;
        if !radius.is_finite() || radius <= 0. || !deflection.is_finite() || deflection <= 0. {
            return Err(Error::Invalid("finger cylinder dimensions"));
        }
        let peer = coordinator.capture_transaction_preparation_peer(held)?;
        let cancel = Cancellation::default();
        let worker_cancel = cancel.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("lamynus-style-finger-cut".into()).spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_> {
                let coordinator = peer.coordinator();
                let physical = || lamynus_native_owner::physical_memory().map(|p| (p.total_bytes, p.available_bytes));
                let mut owner = coordinator.reserve_external_memory_with_held(MemoryClass::Kernel, 1, physical(), Usage::default())?;
                let body = lamynus_kernel::gem::cut_setting_with_finger_cylinder_cancellable_admitted(
                    &mesh, placement, radius, deflection, &limits, &worker_cancel, |live, pending| {
                        let needed = live.checked_add(pending).ok_or(Error::Overflow("finger cut memory"))?.max(1);
                        if needed > owner.bytes() {
                            let additional = needed - owner.bytes();
                            coordinator.grow_external_memory_with_held(&mut owner, additional, physical(), Usage::default())?;
                        }
                        owner.set_allocated_bytes(live)?;
                        owner.recheck_pending()
                    })?;
                if worker_cancel.is_canceled() { return Err(Error::Canceled); }
                let bytes = body.storage_usage(&limits)?.bytes.max(1);
                if bytes > owner.bytes() {
                    let additional = bytes - owner.bytes();
                    coordinator.grow_external_memory_with_held(&mut owner, additional, physical(), Usage::default())?;
                }
                owner.set_allocated_bytes(bytes)?;
                owner.shrink_to(bytes)?;
                let (body, owner, proof, proof_owner) = super::Controller::capture_reserved_brep_topology(
                    coordinator, body, owner, Usage::default(), angular,
                )?;
                if worker_cancel.is_canceled() { return Err(Error::Canceled); }
                Ok(FingerCutCandidate { body, owner, proof, proof_owner })
            })).unwrap_or_else(|_| Err(Error::Invalid("finger cut worker panicked")));
            // The input remains charged until the worker has finished with it.
            drop(mesh);
            drop(input_owner);
            let _ = sender.send(result);
        }).map_err(|error| Error::Io(format!("finger cut worker: {error}")))?;
        Ok(Self { cancel, receiver })
    }

    pub fn poll(&self) -> Option<Result<FingerCutCandidate>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Error::Invalid("finger cut worker disconnected"))),
        }
    }

    pub fn cancel(&self) { self.cancel.cancel(); }
}

impl Drop for FingerCutJob {
    fn drop(&mut self) { self.cancel.cancel(); }
}
