// SPDX-License-Identifier: LGPL-2.1-or-later
//! Optional OCCT implementation of the 3DM BRep import bridge.
//!
//! The exchange crate owns the transaction and BRep policy; this module only
//! forwards an already-projected native payload to the complete kernel
//! operation. It is absent unless the `occt-brep` feature is built.
#[cfg(feature = "occt-brep")]
pub struct OcctBrepBridge;

#[cfg(feature = "occt-brep")]
impl lamynus_exchange::BrepBridge for OcctBrepBridge {
    fn import(
        &self,
        payload: &[u8],
        tolerance_mm: f64,
        deflection_mm: f64,
        limits: &lamynus_core::budget::Limits,
    ) -> lamynus_core::Result<lamynus_core::brep::Brep> {
        lamynus_kernel::brep::from_3dm(payload, tolerance_mm, deflection_mm, limits)
            .map_err(|error| lamynus_core::Error::Io(format!("3DM editable BRep: {error}")))
    }

    fn import_admitted(&self, payload: &[u8], tolerance_mm: f64, deflection_mm: f64,
        limits: &lamynus_core::budget::Limits, admit: &mut dyn FnMut(u64, u64) -> lamynus_core::Result<()>)
        -> lamynus_core::Result<lamynus_core::brep::Brep> {
        Ok(import_snapshot(payload,tolerance_mm,deflection_mm,limits,admit)?.into_parts().0)
    }
}

#[cfg(feature = "occt-brep")]
pub(crate) struct DocumentImportBridge<'a> {
    pub coordinator: &'a lamynus_core::transaction::TransactionCoordinator,
    pub cache: &'a std::sync::Mutex<Option<std::sync::Arc<crate::session::BrepArchiveCache>>>,
    pub cancel: &'a lamynus_core::transaction::Cancellation,
}
#[cfg(feature = "occt-brep")]
impl lamynus_exchange::BrepBridge for DocumentImportBridge<'_> {
    fn import_group_admitted(
        &self, payloads: &[&[u8]], tolerance: f64, deflection: f64,
        limits: &lamynus_core::budget::Limits, output: &mut [Option<lamynus_core::brep::Brep>],
        reserve: &mut (dyn FnMut(u64) -> lamynus_core::Result<()> + Send),
    ) -> lamynus_core::Result<bool> {
        use lamynus_core::Error;
        use std::sync::Mutex;
        use lamynus_exchange::BREP_IMPORT_WINDOW as WIDTH;
        use std::sync::atomic::{AtomicBool, Ordering};
        // More concurrent OCCT snapshots increased conversion time on the
        // dense jewelry fixtures even with spare cores and physical memory.
        const MAX_LANES: usize = 6;
        let free = lamynus_native_owner::physical_memory().map_or(0, |s| s.available_bytes);
        let cpus = std::thread::available_parallelism().map_or(1, usize::from);
        let lanes = cpus.min(MAX_LANES).min(payloads.len());
        if lanes < 2 || payloads.len() > WIDTH || payloads.len() != output.len()
            || free < 2 << 30
        {
            return Ok(false);
        }
        let cancel = self.cancel;
        let started = std::time::Instant::now();
        // Start large archives first. Keep results and memory charges indexed
        // by input position, including completed snapshots awaiting publication.
        let mut order: [usize; WIDTH] = std::array::from_fn(|i| i);
        let order = &mut order[..payloads.len()];
        order.sort_unstable_by_key(|&i| std::cmp::Reverse(payloads[i].len()));
        let queue = Mutex::new(order.iter());
        let account = Mutex::new(([0u64; WIDTH], 0u64, reserve));
        let snapshots = Mutex::new([const { None }; WIDTH]);
        let stopped = AtomicBool::new(false);
        let run = || -> lamynus_core::Result<()> {
            while !stopped.load(Ordering::Acquire) {
                if cancel.is_canceled() { return Err(Error::Canceled); }
                let Some(&i) = queue.lock().unwrap_or_else(|e| e.into_inner()).next() else { break };
                let mut admit = |live: u64, pending: u64| {
                    if cancel.is_canceled() { return Err(Error::Canceled); }
                    let mut guard = account.lock().unwrap_or_else(|e| e.into_inner());
                    let (usage, total, reserve) = &mut *guard;
                    let bytes = live.checked_add(pending).ok_or(Error::Overflow("3DM BRep lane"))?;
                    let next = total.checked_sub(usage[i]).and_then(|v| v.checked_add(bytes))
                        .ok_or(Error::Overflow("3DM BRep group"))?;
                    reserve(next)?;
                    usage[i] = bytes;
                    *total = next;
                    Ok(())
                };
                let snapshot = import_snapshot(payloads[i], tolerance, deflection, limits, &mut admit)?;
                admit(snapshot.brep().storage_usage(limits)?.bytes, snapshot.manifest_bytes()?)?;
                snapshots.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(snapshot);
            }
            Ok(())
        };
        let task = || run().inspect_err(|_| stopped.store(true, Ordering::Release));
        let attempt = std::thread::scope(|scope| -> lamynus_core::Result<()> {
            let mut workers = [const { None }; MAX_LANES];
            let mut status = Ok(());
            for slot in &mut workers[..lanes] {
                match std::thread::Builder::new().stack_size(4 << 20).spawn_scoped(scope, &task) {
                    Ok(handle) => *slot = Some(handle),
                    Err(_) => {
                        stopped.store(true, Ordering::Release);
                        status = Err(Error::Budget("3DM BRep worker"));
                        break;
                    }
                }
            }
            for worker in workers.into_iter().flatten() {
                status = status.and(worker.join().unwrap_or(Err(Error::Invalid("3DM BRep worker panic"))));
            }
            status
        });
        if cancel.is_canceled() { return Err(Error::Canceled); }
        // Leave the serial bridge responsible for failed conversions, including
        // opaque fallback and retry on a smaller memory footprint.
        if attempt.is_err() {
            lamynus_kernel::editing::profile("3DM BRep group: serial retry", started);
            return Ok(false);
        }
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let mut staged = cache.clone();
        let snapshots = snapshots.into_inner().unwrap_or_else(|e| e.into_inner());
        for (slot, snapshot) in output.iter_mut().zip(snapshots) {
            let snapshot = snapshot.ok_or(Error::Invalid("missing 3DM BRep snapshot"))?;
            staged = match crate::session::BrepArchiveCache::from_import(
                self.coordinator, &snapshot, staged, cancel,
            ) {
                Ok(entry) => Some(entry),
                Err(Error::Budget(_)) => return Ok(false),
                Err(error) => return Err(error),
            };
            *slot = Some(snapshot.into_parts().0);
        }
        *cache = staged;
        lamynus_kernel::editing::profile("3DM BRep group: converted and cached", started);
        Ok(true)
    }
    fn import(&self, _: &[u8], _: f64, _: f64, _: &lamynus_core::budget::Limits)
        -> lamynus_core::Result<lamynus_core::brep::Brep> {
        Err(lamynus_core::Error::Unsupported("3DM import requires memory admission"))
    }
    fn import_admitted(&self, payload: &[u8], tolerance_mm: f64, deflection_mm: f64,
        limits: &lamynus_core::budget::Limits, admit: &mut dyn FnMut(u64, u64) -> lamynus_core::Result<()>)
        -> lamynus_core::Result<lamynus_core::brep::Brep> {
        let snapshot = import_snapshot(payload,tolerance_mm,deflection_mm,limits,admit)?;
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let next = crate::session::BrepArchiveCache::from_import(self.coordinator, &snapshot, cache.clone(), self.cancel)?;
        *cache = Some(next);
        Ok(snapshot.into_parts().0)
    }
}

#[cfg(feature = "occt-brep")]
fn import_snapshot(payload: &[u8], tolerance_mm: f64, deflection_mm: f64,
    limits: &lamynus_core::budget::Limits, admit: &mut dyn FnMut(u64, u64) -> lamynus_core::Result<()>)
    -> lamynus_core::Result<lamynus_kernel::brep::CapturedTopologySnapshot> {
        use lamynus_core::Error;
        let mut refusal = None;
        let source = {
            let mut guarded = |live, pending| {
                let result = admit(live, pending);
                if let Err(error) = &result { refusal = Some(error.clone()); }
                result
            };
            lamynus_kernel::brep::from_3dm_source_typed_admitted(payload, tolerance_mm, limits, &mut guarded)
        }.map_err(|error| refusal.take().unwrap_or(error))?;
        let source_bytes = source.capacity() as u64;
        let remaining = limits.remaining_after(lamynus_core::budget::Usage { bytes: source_bytes, ..Default::default() })?;
        let snapshot = {
            let mut guarded = |live: u64, pending| {
                let total = source_bytes.checked_add(live).ok_or(Error::Overflow("3DM BRep source"))?;
                let result = admit(total, pending);
                if let Err(error) = &result { refusal = Some(error.clone()); }
                result
            };
            lamynus_kernel::brep::capture_source_topology(&source, deflection_mm, 0.3, &remaining, &mut guarded)
        }.map_err(|error| refusal.take().unwrap_or_else(|| Error::Io(format!("3DM editable BRep: {error}"))))?;
        Ok(snapshot)
}

#[cfg(feature = "occt-brep")]
impl lamynus_exchange::BrepExport for OcctBrepBridge {
    fn export(
        &self,
        brep: &dyn lamynus_core::brep::BrepSourceAccess,
        tolerance_mm: f64,
        limits: &lamynus_core::budget::Limits,
    ) -> lamynus_core::Result<lamynus_core::geometry::NativeBrep> {
        lamynus_kernel::brep::to_3dm(brep, tolerance_mm, limits)
            .map_err(|error| lamynus_core::Error::Io(format!("3DM BRep export: {error}")))
    }

    fn export_admitted(&self, brep: &dyn lamynus_core::brep::BrepSourceAccess, tolerance_mm: f64,
        limits: &lamynus_core::budget::Limits, admit: &mut dyn FnMut(u64,u64)->lamynus_core::Result<()>)
        -> lamynus_core::Result<lamynus_core::geometry::NativeBrep> {
        use lamynus_core::{Error,geometry::Mesh};
        let mut refused = None;
        let (payload,crc) = {
            let mut guarded = |live,pending| {
                let result = admit(live,pending);
                if let Err(error) = &result { refused = Some(error.clone()); }
                result
            };
            lamynus_kernel::brep::source_to_3dm_payload_admitted(brep.source(),tolerance_mm,limits,&mut guarded)
        }.map_err(|error| refused.take().unwrap_or_else(||Error::Io(format!("3DM BRep export: {error}"))))?;
        admit(payload.capacity() as u64,512)?;
        Ok(lamynus_core::geometry::NativeBrep {display:std::sync::Arc::new(Mesh {vertices:vec![],faces:vec![],normals:vec![],colors:vec![],corner_uvs:vec![]}),payload:std::sync::Arc::new(payload),crc})
    }

    fn export_trimmed_surface(&self, entity:&lamynus_core::model::Entity, tolerance_mm:f64,
        limits:&lamynus_core::budget::Limits, admit:&mut dyn FnMut(u64,u64)->lamynus_core::Result<()>)
        -> lamynus_core::Result<lamynus_core::geometry::NativeBrep> {
        use lamynus_core::{Error,geometry::{Geometry,Mesh},model::TRIM_SURFACE_EXTENSION_SLOT,rhino_semantics::TrimmedSurface};
        let Geometry::Surface(surface)=&entity.geometry else {return Err(Error::Invalid("3DM trim surface"));};
        // The metadata orientation contract is not yet established for export.
        if surface.reversed {return Err(Error::Unsupported("3DM reversed trimmed surface"));}
        let extension=entity.extensions.get(TRIM_SURFACE_EXTENSION_SLOT).ok_or(Error::Missing("3DM trim metadata"))?;
        if extension.payload.len()>lamynus_core::model::trim_surface_payload_limit(limits) {return Err(Error::Unsupported("3DM trim metadata size"));}
        let scratch=u64::try_from(extension.payload.len()).map_err(|_|Error::Overflow("3DM trim scratch"))?
            .checked_mul(64).and_then(|n|n.checked_add(4096)).ok_or(Error::Overflow("3DM trim scratch"))?;
        admit(0,scratch)?;
        let trim=TrimmedSurface::from_extension(extension,limits)?;
        if trim.underlying!=*surface {return Err(Error::Invalid("3DM trim surface mismatch"));}
        admit(scratch,0)?;
        let mut refused=None;
        let source={let mut guarded=|live:u64,pending:u64| {
            let result=admit(scratch.checked_add(live).ok_or(Error::Overflow("3DM trim scratch"))?,pending);
            if let Err(e)=&result {refused=Some(e.clone());}result
        };
        lamynus_kernel::measurement::trimmed_surface_to_face_source_admitted(&trim,limits,&mut guarded)}
            .map_err(|e|refused.take().unwrap_or_else(||Error::Io(format!("3DM trimmed face: {e}"))))?;
        let held=scratch.checked_add(source.capacity() as u64).ok_or(Error::Overflow("3DM trim source"))?;
        let (payload,crc)={let mut guarded=|live:u64,pending:u64| {
            let result=admit(held.checked_add(live).ok_or(Error::Overflow("3DM trim source"))?,pending);
            if let Err(e)=&result {refused=Some(e.clone());}result
        };
        lamynus_kernel::brep::source_to_3dm_payload_admitted(&source,tolerance_mm,limits,&mut guarded)}
            .map_err(|e|refused.take().unwrap_or_else(||Error::Io(format!("3DM trimmed BRep: {e}"))))?;
        admit(held.checked_add(payload.capacity() as u64).ok_or(Error::Overflow("3DM trim payload"))?,512)?;
        Ok(lamynus_core::geometry::NativeBrep {display:std::sync::Arc::new(Mesh {vertices:vec![],faces:vec![],normals:vec![],colors:vec![],corner_uvs:vec![]}),
            payload:std::sync::Arc::new(payload),crc})
    }
}

#[cfg(all(test, feature = "occt-brep"))]
mod tests {
    use super::OcctBrepBridge;
    use lamynus_exchange::BrepExport;

    #[test]
    fn export_bridge_forwards_tolerance_to_kernel() {
        let limits = lamynus_core::budget::Limits::default();
        let sphere = lamynus_kernel::brep::sphere_brep(3., 0.1, &limits).unwrap();
        assert!(OcctBrepBridge.export(&sphere, 0.0, &limits).is_err());
        let result = OcctBrepBridge.export(&sphere, 0.02, &limits).unwrap();
        assert!(!result.payload.is_empty());
    }
}
