// SPDX-License-Identifier: LGPL-2.1-or-later
#![cfg(all(windows, feature = "occt-brep", feature = "test-fixtures"))]

use lamynus_app::{display::ViewportDetail, session::Controller};
use lamynus_core::{budget::Limits, geometry::Geometry, model::Document};
use std::time::{Duration, Instant};

fn switch(controller: &mut Controller, detail: ViewportDetail) -> usize {
    let before = controller.document().clone();
    let publication = controller.scene().unwrap().publication_id();
    controller.request_viewport_detail(detail).unwrap();
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        if let Some(result) = controller.poll_viewport_detail() {
            assert_eq!(result.unwrap(), detail);
            break;
        }
        assert_eq!(controller.scene().unwrap().publication_id(), publication);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(4));
    }
    assert_eq!(&before, controller.document());
    assert_eq!(controller.viewport_detail(), detail);
    let scene = controller.scene().unwrap();
    assert_ne!(scene.publication_id(), publication);
    let mut triangles = 0;
    for entity in before.entities.values().filter(|e| matches!(e.geometry, Geometry::Brep(_))) {
        let stamp = before.stamp(entity.id).unwrap();
        assert!(scene.has_root_remesh_profile(&stamp, [detail.linear_mm().to_bits(), detail.angular().to_bits()]));
        let count = scene.root_brep_pick_display(&stamp).unwrap().triangles.len();
        assert!(count > 0);
        triangles += count;
    }
    eprintln!("{detail:?} triangles {triangles}");
    triangles
}

#[test]
fn reopened_and_live_sources_switch_atomically() {
    if option_env!("LAMYNUS_BREP_WORKER_SHA256").is_none() { return; }
    let limits = Limits::default();
    let mut app = Controller::new(Document::with_template_tolerance("archive detail"), limits).unwrap();
    app.solid_sphere_points([0.;3], 5.).unwrap();
    let path = std::env::temp_dir().join(format!("detail-{}.lamx", uuid::Uuid::new_v4()));
    app.save_archive_for_batch(&path).unwrap();
    let mut app = Controller::open_archive_for_batch(&path, limits).unwrap();
    std::fs::remove_file(path).unwrap();
    let original = app.scene().unwrap().publication_id();
    app.request_viewport_detail(ViewportDetail::Light).unwrap();
    app.cancel_viewport_detail();
    assert!(!app.viewport_detail_pending());
    assert_eq!(original, app.scene().unwrap().publication_id());
    app.solid_sphere_points([15.,0.,0.], 4.).unwrap();
    let light = switch(&mut app, ViewportDetail::Light);
    assert!(switch(&mut app, ViewportDetail::High) > light);
}

#[test]
#[ignore = "requires an external 602-object project and both packaged workers"]
fn full_ring_detail_roundtrip() {
    let path = std::env::var_os("LAMYNUS_DETAIL_SAMPLE").unwrap();
    let mut app = Controller::open_archive_for_batch(path.as_ref(), Limits::default()).unwrap();
    assert_eq!(app.document().entities.len(), 602);
    assert_eq!(app.document().entities.values().filter(|e| matches!(e.geometry, Geometry::Brep(_))).count(), 7);
    let rail = app.current_ring_rail().unwrap().unwrap();
    eprintln!("rail {rail:?}");
    let light = switch(&mut app, ViewportDetail::Light);
    let high = switch(&mut app, ViewportDetail::High);
    assert!(high > light);
    assert_eq!(app.current_ring_rail().unwrap(), Some(rail));
}
