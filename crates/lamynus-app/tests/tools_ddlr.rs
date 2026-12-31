// SPDX-License-Identifier: LGPL-2.1-or-later
#![cfg(feature = "test-fixtures")]
use lamynus_app::session::Controller;
use std::fs;

#[test]
#[ignore = "requires the private DDLR-651 reference assembly"]
fn tools_ddlr_round_trip_keeps_radial_sections_and_all_sources() {
    use lamynus_core::geometry::Geometry;
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("build/DDLR-651/History-1214/DDLR-651-History-v2.lamx");
    let file = std::env::temp_dir().join(format!("lamynus-ring-{}.lamx", uuid::Uuid::new_v4()));
    let limits = lamynus_app::document_limits();
    eprintln!("DDLR: loading the reference");
    let original = Controller::open_archive_for_batch(&source, limits).unwrap();
    eprintln!("DDLR: saving temporary copy");
    original.save_archive_for_batch(&file).unwrap();
    drop(original);
    eprintln!("DDLR: reopening temporary copy");
    let mut c = Controller::open_archive_for_batch(&file, limits).unwrap();
    fs::remove_file(&file).unwrap();
    let doc = c.document();
    assert_eq!(doc.entities.len(), 137);
    assert_eq!(doc.history.recipes.len(), 4);
    assert_eq!(
        doc.entities
            .values()
            .filter(|e| matches!(e.geometry, Geometry::Curve(_)))
            .count(),
        65
    );
    assert_eq!(
        doc.entities
            .values()
            .filter(|e| lamynus_core::gem::gem_record_in(doc, e.id).is_some())
            .count(),
        19
    );
    assert!(
        !doc.entities
            .values()
            .any(|e| matches!(e.geometry, Geometry::Mesh(_)))
    );
    let outer = doc
        .history
        .recipes
        .values()
        .find(|r| r.command == lamynus_core::producers::OUTSIDE_RAIL_COMMAND)
        .unwrap()
        .outputs[0];
    let Geometry::Curve(rail) = &doc.entities[&outer].geometry else {
        panic!("outside rail")
    };
    let pts = lamynus_core::surface_kernel::sample_curve(rail, 32769, &limits).unwrap();
    let extents = [
        (0, 1., 10.49),
        (0, -1., 10.49),
        (2, 1., 10.94),
        (2, -1., 10.31),
    ];
    for (axis, sign, want) in extents {
        let max = pts
            .iter()
            .map(|p| p[axis] * sign)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!((max - want).abs() < 1e-5, "{axis} {max}");
    }
    let surfaces: Vec<_> = doc
        .entities
        .values()
        .filter(|e| matches!(e.geometry, Geometry::Surface(_)))
        .map(|e| e.id)
        .collect();
    assert_eq!(surfaces.len(), 2);
    let check = |c: &Controller| {
        for id in &surfaces {
            let Geometry::Surface(face) = &c.document().entities[id].geometry else {
                panic!("surface")
            };
            let eval = lamynus_core::surface_kernel::point_evaluator(face, &limits).unwrap();
            for i in 0..=1024 {
                let u = i as f64 / 1024.;
                let p = eval(u, 0.).unwrap();
                let radius = p[0].hypot(p[2]);
                assert!((2. * radius - 16.92).abs() < 1e-4);
                for v in [0.25, 0.5, 0.75, 1.] {
                    let q = eval(u, v).unwrap();
                    assert!((p[0] * q[2] - p[2] * q[0]).abs() / radius < 0.0001);
                }
            }
        }
    };
    check(&c);
    let before = c.document().clone();
    eprintln!(
        "DDLR: source counts, extrema and radial alignment passed. Recomputing both surfaces."
    );
    c.begin_builder_from_history(outer).unwrap();
    c.submit("BottomThickness=1.95").unwrap();
    c.submit("").unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(360);
    while c.join_history_worker_pending() {
        if let Some(result) = c.poll_join_history_worker() {
            result.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < until, "DDLR rebuild timeout");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    check(&c);
    for (id, e) in &before.entities {
        let now = &c.document().entities[id];
        assert_eq!(e.attributes.layer, now.attributes.layer);
        assert_eq!(
            now.geometry != e.geometry,
            *id == outer || surfaces.contains(id)
        );
    }
    eprintln!("DDLR: rebuilt geometry and source IDs checked. Undo.");
    c.undo().unwrap();
    check(&c);
}
