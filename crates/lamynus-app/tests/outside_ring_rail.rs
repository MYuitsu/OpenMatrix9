// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_app::session::{Controller, InvocationOrigin};
use lamynus_core::{
    budget::Limits,
    geometry::{Curve, Geometry},
    model::Document,
};

#[test]
fn outside_ring_rail_f6_edit_replays_after_inner_edit_and_undo() {
    use lamynus_app::f6::{Providers, context};
    let mut c = Controller::new(Document::new("pair"), Limits::default()).unwrap();
    for arg in ["RingRail", "Diameter=16.92", ""] {
        c.submit(arg).unwrap();
    }
    let inner = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[inner]).unwrap();
    c.dispatch("LAMYNUS-TOOLS-003", InvocationOrigin::Menu).unwrap();
    assert!(!c.builder().unwrap().is_dirty());
    c.submit("Shape=oval").unwrap();
    c.submit("Reset").unwrap();
    assert!(!c.builder().unwrap().is_dirty());
    for arg in [
        "Shape=bypass_taper",
        "TopThickness=2.48",
        "SideThickness=2.03",
        "BottomThickness=1.85",
        "Lock=On",
        "",
    ] {
        c.submit(arg).unwrap();
    }
    let outer = *c
        .document()
        .entities
        .keys()
        .find(|id| **id != inner)
        .unwrap();
    let ctx = context(
        c.document(),
        &[outer].into_iter().collect(),
        Providers {
            m04_builder: true,
            ..Default::default()
        },
    );
    let edit = ctx
        .actions
        .iter()
        .find(|a| a.label == "Edit Outside" && a.availability.enabled())
        .unwrap();
    c.select_objects(&[outer]).unwrap();
    c.dispatch(&edit.id, InvocationOrigin::Menu).unwrap();
    assert_eq!(
        c.builder().unwrap().field("side_mm").unwrap().numeric(),
        Some(2.03)
    );
    c.submit("TopThickness=4").unwrap();
    c.submit("").unwrap();
    let top = |c: &Controller| {
        let Geometry::Curve(Curve::Nurbs(n)) = &c.document().entities[&outer].geometry else {
            panic!()
        };
        n.poles[0][2]
    };
    assert!((top(&c) - 12.46).abs() < 1e-8);
    c.begin_builder_from_history(inner).unwrap();
    c.submit("Diameter=18").unwrap();
    c.submit("").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while c.join_history_worker_pending() {
        if let Some(result) = c.poll_join_history_worker() {
            result.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(c.document().entities.len(), 2);
    assert!((top(&c) - 13.).abs() < 1e-8);
    c.undo().unwrap();
    assert!((top(&c) - 12.46).abs() < 1e-8);
    c.redo().unwrap();
    assert!((top(&c) - 13.).abs() < 1e-8);
}

#[test]
fn outside_profile_is_saved_in_history_and_independent_of_inner_library_selection() {
    use lamynus_core::ring_rail_shape::RailShape;
    let mut c = Controller::new(Document::new("custom"), Limits::default()).unwrap();
    c.submit("RingRail").unwrap();
    c.submit("").unwrap();
    let inner = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[inner]).unwrap();
    let curve = lamynus_core::curve_build::polyline(&[
        [-10., 0., -10.],
        [10., 0., -10.],
        [10., 0., 10.],
        [-10., 0., 10.],
        [-10., 0., -10.],
    ])
    .unwrap();
    c.store_ring_rail_shape(RailShape::new("SquareTest", curve, &Limits::default()).unwrap())
        .unwrap();
    c.dispatch("LAMYNUS-TOOLS-003", InvocationOrigin::Menu).unwrap();
    c.submit("OutsideProfile=SquareTest").unwrap();
    assert_eq!(c.ring_rail_selected_shape().unwrap().name(), "SquareTest");
    c.submit("").unwrap();
    assert!(c.ring_rail_selected_shape().is_none());
    let outer = *c
        .document()
        .entities
        .keys()
        .find(|id| **id != inner)
        .unwrap();
    c.begin_builder_from_history(outer).unwrap();
    assert_eq!(c.ring_rail_selected_shape().unwrap().name(), "SquareTest");
    c.submit("OutsideProfile=Round").unwrap();
    assert!(c.ring_rail_selected_shape().is_none());
    c.submit("Cancel").unwrap();
    c.begin_builder_from_history(outer).unwrap();
    assert_eq!(c.ring_rail_selected_shape().unwrap().name(), "SquareTest");
}

#[cfg(feature = "occt-brep")]
#[test]
fn closed_sweep_history_follows_both_rails_without_replacing_section_sources() {
    use lamynus_core::{curve_build, model::Entity};
    let mut doc = Document::new("four stations");
    let mut profiles = Vec::new();
    for (x, z, h) in [(0., 1., 3.), (1., 0., 1.8), (0., -1., 1.5), (-1., 0., 1.8)] {
        let p = |r: f64, y: f64| [x * r, y, z * r];
        let curve = Curve::Nurbs(
            curve_build::interpolate(
                &[
                    p(9., 0.),
                    p(9. + h * 0.25, 1.),
                    p(9. + h * 0.75, 1.),
                    p(9. + h, 0.),
                ],
                3,
                curve_build::KnotMode::Uniform,
                &Limits::default(),
            )
            .unwrap(),
        );
        let entity = Entity::new("section", Geometry::Curve(curve), None);
        profiles.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    for arg in ["RingRail", "Diameter=18", ""] {
        c.submit(arg).unwrap();
    }
    let inner = c.current_ring_rail().unwrap().unwrap();
    c.select_objects(&[inner]).unwrap();
    c.dispatch("LAMYNUS-TOOLS-003", InvocationOrigin::Menu).unwrap();
    c.submit("Shape=euro_shank").unwrap();
    c.submit("").unwrap();
    let outer = *c
        .document()
        .entities
        .keys()
        .find(|id| **id != inner && !profiles.contains(id))
        .unwrap();
    let mut selection = vec![inner, outer];
    selection.extend_from_slice(&profiles);
    c.select_objects(&selection).unwrap();
    c.dispatch("LAMYNUS-SURFACE-104", InvocationOrigin::Menu)
        .unwrap();
    c.submit("").unwrap();
    let surface = *c
        .document()
        .entities
        .keys()
        .find(|id| !selection.contains(id))
        .unwrap();
    assert!(matches!(
        c.document().entities[&surface].geometry,
        Geometry::Surface(_)
    ));
    // Check between the four handles too. Equal arc-length fractions on
    // different contours would twist these intermediate sections.
    let check_alignment = |c: &Controller| {
        let Geometry::Surface(face) = &c.document().entities[&surface].geometry else {
            panic!()
        };
        let eval = lamynus_core::surface_kernel::point_evaluator(face, &Limits::default()).unwrap();
        for i in 0..=256 {
            let u = i as f64 / 256.;
            let a = eval(u, 0.).unwrap();
            for v in [0.25, 0.5, 0.75, 1.] {
                let b = eval(u, v).unwrap();
                let skew = (a[0] * b[2] - a[2] * b[0]).abs() / a[0].hypot(a[2]);
                assert!(skew < 0.0001, "skew {skew} at {u}, {v}");
            }
        }
    };
    check_alignment(&c);
    let original = c.document().clone();
    for (obj, text) in [(outer, "BottomThickness=2.1"), (inner, "Diameter=19")] {
        c.begin_builder_from_history(obj).unwrap();
        c.submit(text).unwrap();
        c.submit("").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while c.join_history_worker_pending() {
            if let Some(result) = c.poll_join_history_worker() {
                result.unwrap();
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_ne!(
            original.entities[&surface].geometry,
            c.document().entities[&surface].geometry
        );
        assert_eq!(
            original.entities[&surface].geometry_revision + 1,
            c.document().entities[&surface].geometry_revision
        );
        check_alignment(&c);
        for id in &profiles {
            assert_eq!(original.entities[id], c.document().entities[id]);
        }
        c.undo().unwrap();
        assert_eq!(&original, c.document());
    }
}

#[test]
fn euro_shank_extrema_stay_on_the_four_handles() {
    use lamynus_core::{outside_rail::Outside, ring_size::front_rail, surface_kernel::sample_curve};
    let limits = Limits::default();
    let rail = front_rail([4., -1., 2.], 16.92).unwrap();
    let contour = Outside {
        shape: "euro_shank",
        top: 2.48,
        side: 2.03,
        bottom: 1.85,
        lock: true,
        custom: None,
    }
    .build(&rail, &limits)
    .unwrap();
    let positions = sample_curve(&Curve::Nurbs(contour.curve), 4097, &limits).unwrap();
    let [top, right, bottom, left] = contour.handles.map(|v| v.0);
    for p in &positions {
        assert!(p[0] >= left[0] - 1e-9 && p[0] <= right[0] + 1e-9);
        assert!(p[2] >= bottom[2] - 1e-9 && p[2] <= top[2] + 1e-9);
    }
    for pair in positions[1024..=2048].windows(2) {
        assert!(pair[0][0] >= pair[1][0] && pair[0][2] >= pair[1][2]);
    }
}
