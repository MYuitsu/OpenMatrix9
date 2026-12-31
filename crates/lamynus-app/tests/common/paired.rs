// SPDX-License-Identifier: LGPL-2.1-or-later
//! Integration input pairs, isolated to each libtest thread. Preserve the
//! supplied tessellation, including deliberate permutations in pick tests.
#![allow(dead_code)]
use lamynus_app::{session::Controller, ui::MatrixApp};
use lamynus_core::{
    brep::Brep,
    budget::Limits,
    geometry::{Geometry, NativeBrep},
    model::Document,
    transaction::Cancellation,
    Result,
};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, path::Path};

thread_local! {
    static INPUTS: RefCell<Vec<(Geometry, serde_json::Value)>> = const { RefCell::new(Vec::new()) };
}

pub fn body(body: Brep) -> Geometry {
    let pair = serde_json::to_value(&body).unwrap();
    let geometry = Geometry::Brep(body.into_canonical_and_representation().0);
    INPUTS.with_borrow_mut(|v| v.push((geometry.clone(), pair)));
    geometry
}

pub fn native(body: NativeBrep) -> Geometry {
    native_input(body, false)
}

/// Keep the real tessellation, then damage the payload to exercise command
/// rollback on a visible but non-convertible native entity.
pub fn damaged_native(body: NativeBrep) -> Geometry {
    native_input(body, true)
}

fn native_input(mut body: NativeBrep, damage: bool) -> Geometry {
    #[cfg(feature = "occt-brep")]
    if body.display.faces.is_empty() {
        if let Ok(solid) = lamynus_kernel::brep::from_3dm(&body.payload, 1e-6, 0.1, &Limits::default())
        {
            let d = solid.display();
            let mesh = std::sync::Arc::make_mut(&mut body.display);
            mesh.vertices.clone_from(&d.points);
            mesh.faces = d.triangles.iter().map(|t| t[..3].to_vec()).collect();
        }
    }
    if damage {
        assert!(!body.display.faces.is_empty());
        body.payload = vec![1, 2, 3, 4].into();
    }
    let geometry = Geometry::NativeBrep(body.canonical_source());
    INPUTS.with_borrow_mut(|v| v.push((geometry.clone(), serde_json::to_value(body).unwrap())));
    geometry
}

pub fn legacy(doc: &Document) -> Option<Vec<u8>> {
    INPUTS.with_borrow(|pairs| {
        let lookup = |geometry: &Geometry| {
            pairs
                .iter()
                .rev()
                .find_map(|(g, pair)| match (g, geometry) {
                    (Geometry::Brep(a), Geometry::Brep(b)) if a.identity() == b.identity() => {
                        Some(("Brep", pair))
                    }
                    (Geometry::NativeBrep(a), Geometry::NativeBrep(b))
                        if a.identity() == b.identity() =>
                    {
                        Some(("NativeBrep", pair))
                    }
                    _ => None,
                })
        };
        let mut metadata = None;
        for entity in doc.entities.values() {
            if let Some((tag, pair)) = lookup(&entity.geometry) {
                let root = metadata.get_or_insert_with(|| serde_json::to_value(doc).unwrap());
                root["entities"][entity.id.0.to_string()]["geometry"][tag] = pair.clone();
            }
        }
        for def in doc.definitions.values() {
            for (index, member) in def.members.iter().enumerate() {
                if let Some((tag, pair)) = lookup(&member.geometry) {
                    let root = metadata.get_or_insert_with(|| serde_json::to_value(doc).unwrap());
                    root["definitions"][def.id.0.to_string()]["members"][index]["geometry"][tag] =
                        pair.clone();
                }
            }
        }
        let bytes = serde_json::to_vec(&metadata?).unwrap();
        let mut archive = vec![0; 88];
        archive[..8].copy_from_slice(b"LAMX\r\n\x1a\n");
        archive[8..12].copy_from_slice(&4u32.to_le_bytes());
        archive[12..16].copy_from_slice(&1u32.to_le_bytes());
        archive[16..20].copy_from_slice(&1u32.to_le_bytes());
        archive[40..48].copy_from_slice(&88u64.to_le_bytes());
        archive[48..56].copy_from_slice(&(bytes.len() as u64).to_le_bytes());
        archive[56..88].copy_from_slice(&Sha256::digest(&bytes));
        archive.extend_from_slice(&bytes);
        Some(archive)
    })
}

pub fn open(bytes: Vec<u8>, limits: Limits) -> Result<Controller> {
    let path = std::env::temp_dir().join(format!("lamynus-pair-{}.lamx", uuid::Uuid::new_v4()));
    std::fs::write(&path, bytes).map_err(|e| lamynus_core::Error::Io(e.to_string()))?;
    let opened = Controller::open_archive_for_batch(&path, limits);
    std::fs::remove_file(path).unwrap();
    opened
}

pub fn controller(doc: Document, limits: Limits) -> Result<Controller> {
    match legacy(&doc) {
        Some(bytes) => open(bytes, limits),
        None => Controller::new(doc, limits),
    }
}

pub fn app(doc: Document) -> Result<MatrixApp> {
    match legacy(&doc) {
        Some(bytes) => MatrixApp::from_controller(open(bytes, lamynus_app::document_limits())?),
        None => MatrixApp::new(doc),
    }
}

pub fn save(path: &Path, doc: &Document, limits: &Limits, cancel: &Cancellation) -> Result<()> {
    if let Some(bytes) = legacy(doc) {
        if cancel.is_canceled() {
            return Err(lamynus_core::Error::Canceled);
        }
        return std::fs::write(path, bytes).map_err(|e| lamynus_core::Error::Io(e.to_string()));
    }
    lamynus_archive::Archive::save(path, doc, limits, cancel)
}

pub fn fixture_display(
    source: &lamynus_core::brep::CanonicalBrep,
) -> Option<lamynus_core::brep::BrepDisplay> {
    INPUTS.with_borrow(|pairs| {
        pairs.iter().find_map(|(g, pair)| match g {
            Geometry::Brep(b) if b.identity() == source.identity() => {
                Some(serde_json::from_value(pair["display"].clone()).unwrap())
            }
            _ => None,
        })
    })
}

pub fn reopen(doc: &Document, limits: Limits) -> Result<Controller> {
    if let Some(bytes) = legacy(doc) {
        open(bytes, limits)
    } else {
        open(lamynus_archive::Archive::encode(doc, &limits)?, limits)
    }
}

/// Verify the actual completion of the worker started by MatrixApp before
/// inspecting the preview, output entities or history. Propagate worker errors.
pub fn finish_boolean(controller: &mut Controller) {
    let start = std::time::Instant::now();
    while controller.boolean_union_worker_pending() || controller.boolean_builder_worker_pending() {
        assert!(start.elapsed().as_secs() < 30, "Boolean worker timeout");
        if let Some(result) = controller.poll_boolean_union_worker() {
            result.expect("Boolean union");
        }
        if let Some(result) = controller.poll_boolean_builder_worker() {
            result.expect("Boolean builder");
        }
        std::thread::yield_now();
    }
}

/// Carry the exact displayed input across document clones used by legacy tests.
pub fn remember(controller: &Controller) {
    let doc = controller.document();
    for entity in doc
        .entities
        .values()
        .chain(doc.definitions.values().flat_map(|d| &d.members))
    {
        let pair = match &entity.geometry {
            Geometry::Brep(source) => {
                let shape = controller.coordinator().materialize_brep(source).unwrap();
                serde_json::to_value(shape).unwrap()
            }
            Geometry::NativeBrep(source) => {
                let store = controller.coordinator().representation_store();
                let lock = store.lock().unwrap();
                let mesh = lock.get_native(source).unwrap().display();
                serde_json::to_value(NativeBrep {
                    payload: source.payload.clone(),
                    crc: source.crc,
                    display: std::sync::Arc::new(mesh.clone()),
                })
                .unwrap()
            }
            _ => continue,
        };
        INPUTS.with_borrow_mut(|v| v.push((entity.geometry.clone(), pair)));
    }
}

/// Each axis has four corner-to-corner edges and four face centre lines.
/// Check every world-space segment exactly once, independent of direction.
pub fn box_edges<'a>(
    curves: &[&'a lamynus_core::model::Entity],
    dimensions: [f64; 3],
    placement: lamynus_core::geometry::Transform,
) -> Vec<&'a lamynus_core::model::Entity> {
    assert_eq!(curves.len(), 24);
    verify_box_wires(curves, dimensions, placement)
}

/// Validate both groups and return the original edges plus any non-box wires.
pub fn verify_box_wires<'a>(
    curves: &[&'a lamynus_core::model::Entity],
    dimensions: [f64; 3],
    placement: lamynus_core::geometry::Transform,
) -> Vec<&'a lamynus_core::model::Entity> {
    use lamynus_core::evaluation::{evaluate_curve, Parameter};
    let mut expected = Vec::new();
    for axis in 0..3 {
        for u in 0..=2 {
            for v in 0..=2 {
                if u == 1 && v == 1 {
                    continue;
                }
                let mut start = [0.; 3];
                let a = (axis + 1) % 3;
                let b = (axis + 2) % 3;
                start[a] = dimensions[a] * u as f64 / 2.;
                start[b] = dimensions[b] * v as f64 / 2.;
                let mut end = start;
                end[axis] = dimensions[axis];
                expected.push((
                    u != 1 && v != 1,
                    placement.point(start).unwrap(),
                    placement.point(end).unwrap(),
                ));
            }
        }
    }
    let mut edges = Vec::new();
    let mut others = Vec::new();
    let mut isos = 0;
    for &entity in curves {
        let Geometry::Curve(curve) = &entity.geometry else {
            panic!("expected a wire")
        };
        let points = [0., 0.25, 0.5, 0.75, 1.].map(|t| {
            evaluate_curve(
                curve,
                Parameter::Fraction(t),
                0,
                entity.placement,
                &Limits::default(),
            )
            .unwrap()[0]
        });
        let matches = |a: [f64; 3], b: [f64; 3]| {
            points.iter().enumerate().all(|(j, p)| {
                (0..3).all(|i| (p[i] - (a[i] + (b[i] - a[i]) * j as f64 / 4.)).abs() < 1e-7)
            })
        };
        let Some(ix) = expected
            .iter()
            .position(|&(_, a, b)| matches(a, b) || matches(b, a))
        else {
            others.push(entity);
            continue;
        };
        if expected.swap_remove(ix).0 {
            edges.push(entity);
        } else {
            isos += 1;
        }
    }
    assert!(expected.is_empty());
    assert_eq!(edges.len(), 12);
    assert_eq!(isos, 12);
    edges.extend(others);
    edges
}

/// Prepare fresh, unreferenced root solids for the real v6 writer. Capture
/// topology before creating the controller so identity and proof agree.
#[cfg(feature = "occt-brep")]
pub fn save_attested(path: &Path, doc: &mut Document, limits: Limits, deflection: f64) {
    let mut proofs = Vec::new();
    for entity in doc.entities.values_mut() {
        let Geometry::Brep(source) = &entity.geometry else { continue };
        let capture = lamynus_kernel::brep::capture_source_topology(
            source.source(), deflection, 0.3, &limits, |_, _| Ok(())).unwrap();
        let (shape, proof) = capture.into_parts();
        assert_eq!(shape.source(), source.source());
        entity.geometry = body(shape);
        proofs.push((entity.id, proof));
    }
    assert!(!proofs.is_empty());
    let mut app = controller(doc.clone(), limits).unwrap();
    for (id, proof) in proofs {
        let bytes = proof.storage_bytes().unwrap();
        let mut lease = app.coordinator().reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache, bytes, None,
            app.scene_cache_usage().unwrap()).unwrap();
        lease.set_allocated_bytes(bytes).unwrap();
        app.adopt_topology_proof(app.document().stamp(id).unwrap(), proof, lease).unwrap();
    }
    app.save_archive_for_batch(path).unwrap();
    *doc = app.document().clone();
}
