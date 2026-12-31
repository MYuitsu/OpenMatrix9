// SPDX-License-Identifier: LGPL-2.1-or-later
#![cfg(feature = "occt-brep")]
use lamynus_app::{
    session::{Controller, InvocationOrigin},
    ui::MatrixApp,
};
use lamynus_core::{
    budget::Limits,
    geometry::{Curve, Geometry},
    identity::ObjectId,
    model::{Document, Entity},
    top11::Top11Action,
};

fn fixture() -> (MatrixApp, [ObjectId; 2]) {
    let mut doc = Document::with_template_tolerance("pipe");
    let ids = [0., 4.].map(|x| {
        let e = Entity::new(
            "axis",
            Geometry::Curve(Curve::Line {
                start: [x, x * 0.5, 0.],
                end: [x, x * 0.5, 3.],
                domain: [0., 1.],
            }),
            None,
        );
        let id = e.id;
        doc.entities.insert(id, e);
        id
    });
    (MatrixApp::new(doc).unwrap(), ids)
}
fn create(c: &mut Controller, ids: &[ObjectId], multiple: bool) {
    if multiple {
        c.submit("Pipe").unwrap();
        c.submit("Multiple").unwrap();
        c.select_objects(ids).unwrap();
        c.submit("").unwrap();
    } else {
        c.select_objects(ids).unwrap();
        c.dispatch("LAMYNUS-SOLID-011", InvocationOrigin::Menu).unwrap();
    }
    for line in ["Cap=Round", "0.49", "0.49", ""] {
        c.submit(line).unwrap();
    }
}
fn move_rail(c: &mut Controller, id: ObjectId) {
    c.select_objects(&[id]).unwrap();
    c.top11_invoke(Top11Action::Move).unwrap();
    c.accept_world_point([0.; 3]).unwrap();
    c.accept_world_point([1., 0., 0.]).unwrap();
    assert!(c.join_history_worker_pending());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while c.join_history_worker_pending() {
        if let Some(res) = c.poll_join_history_worker() {
            res.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
#[test]
fn menu_pipe_tracks_its_parent_and_undo() {
    let (mut app, ids) = fixture();
    let c = &mut app.controller;
    create(c, &ids[..1], false);
    assert_eq!(c.history_state_counts().get("clean"), Some(&1));
    let id = c
        .document()
        .history
        .recipes
        .values()
        .next()
        .unwrap()
        .outputs[0];
    let before = c.document().entities[&id].geometry.clone();
    move_rail(c, ids[0]);
    assert_ne!(c.document().entities[&id].geometry, before);
    assert!(matches!(
        c.document().entities[&id].geometry,
        Geometry::Brep(_)
    ));
    c.undo().unwrap();
    assert_eq!(c.document().entities[&id].geometry, before);
    c.redo().unwrap();
    assert_ne!(c.document().entities[&id].geometry, before);
}
#[test]
#[cfg_attr(
    not(feature = "test-fixtures"),
    ignore = "packaged BRep workers require test-fixtures"
)]
fn cmd_multiple_reopen_rebuilds_one_body_and_saves_again() {
    let (mut app, ids) = fixture();
    let c = &mut app.controller;
    create(c, &ids, true);
    assert_eq!(c.history_state_counts().get("clean"), Some(&2));
    let path = std::env::temp_dir().join(format!("pipe-{}.lamx", uuid::Uuid::new_v4()));
    c.save_archive_for_batch(&path).unwrap();
    let restored = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
    assert_eq!(restored.history_state_counts().get("clean"), Some(&2));
    let mut app = MatrixApp::from_controller(restored).unwrap();
    let c = &mut app.controller;
    let id = c
        .document()
        .history
        .recipes
        .values()
        .find(|r| r.inputs[0].source.object == ids[1])
        .unwrap()
        .outputs[0];
    let before = c.document().clone();
    move_rail(c, ids[1]);
    for (key, e) in &before.entities {
        assert_eq!(
            c.document().entities[key].geometry != e.geometry,
            *key == id
        );
    }
    let saved = path.with_extension("edited.lamx");
    c.save_archive_for_batch(&saved).unwrap();
    let after = Controller::open_archive_for_batch(&saved, Limits::default()).unwrap();
    assert_eq!(after.history_state_counts().get("clean"), Some(&2));
    assert_eq!(
        after.document().entities[&id].geometry,
        c.document().entities[&id].geometry
    );
    std::fs::remove_file(saved).unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn recording_off_leaves_a_static_pipe() {
    let (mut app, ids) = fixture();
    let c = &mut app.controller;
    c.set_history_record(false).unwrap();
    create(c, &ids[..1], false);
    assert!(c.document().history.recipes.is_empty());
    assert_eq!(c.document().entities.len(), 3);
}

#[test]
fn two_mirrors_and_multiple_follow_one_curve_in_all_four_quadrants() {
    let (mut app, ids) = fixture();
    let c = &mut app.controller;
    let mut axes = vec![ids[1]];
    for axis in ["XAxis", "YAxis"] {
        c.select_objects(&axes).unwrap();
        c.dispatch("TopIconMirror", InvocationOrigin::Menu).unwrap();
        c.submit("History=Yes").unwrap();
        c.submit(axis).unwrap();
        let old = axes.len();
        axes = c
            .document()
            .entities
            .keys()
            .filter(|id| **id != ids[0])
            .copied()
            .collect();
        assert_eq!(axes.len(), 2 * old);
    }
    c.select_objects(&[]).unwrap();
    c.dispatch("SolidGVDMultiPipe", InvocationOrigin::Menu)
        .unwrap();
    c.select_objects(&axes).unwrap();
    for t in ["", "Cap=Round", "0.49", "0.49", ""] {
        c.submit(t).unwrap();
    }
    assert_eq!(c.history_state_counts().get("clean"), Some(&7));
    let before = c.document().clone();
    move_rail(c, ids[1]);
    assert_eq!(c.history_state_counts().get("clean"), Some(&7));
    let mut coords = Vec::new();
    for id in axes {
        let e = &c.document().entities[&id];
        let Geometry::Curve(Curve::Line { start, .. }) = &e.geometry else {
            panic!()
        };
        let [x, y, _] = e.placement.point(*start).unwrap();
        coords.push((x as i32, y as i32));
        let pipe = c
            .document()
            .history
            .recipes
            .values()
            .find(|r| r.command == "Pipe" && r.inputs[0].source.object == id)
            .unwrap()
            .outputs[0];
        assert_ne!(
            c.document().entities[&pipe].geometry,
            before.entities[&pipe].geometry
        );
    }
    coords.sort();
    assert_eq!(coords, vec![(-5, -2), (-5, 2), (5, -2), (5, 2)]);
    c.undo().unwrap();
    for (id, e) in &before.entities {
        assert_eq!(c.document().entities[id].geometry, e.geometry);
        assert_eq!(c.document().entities[id].placement, e.placement);
    }
}
#[test]
fn ordinary_mirror_is_independent() {
    let (mut app, ids) = fixture();
    let c = &mut app.controller;
    c.select_objects(&ids[1..]).unwrap();
    for word in ["Mirror", "Copy=Yes", "XAxis"] {
        c.submit(word).unwrap();
    }
    assert_eq!(c.document().entities.len(), 3);
    assert!(c.document().history.recipes.is_empty());
}
#[test]
fn local_and_station_profiles_rebuild_after_move() {
    for steps in [
        &["ShapeBlending=Global", "0.2", "0.3", "0,0,1.5", "0.4", ""][..],
        &["ShapeBlending=Local", "Cap=Round", "0.2", "0.35", ""][..],
    ] {
        let (mut app, ids) = fixture();
        let c = &mut app.controller;
        c.select_objects(&ids[..1]).unwrap();
        c.submit("Pipe").unwrap();
        for step in steps {
            c.submit(step).unwrap();
        }
        let r = c.document().history.recipes.values().next().unwrap();
        let id = r.outputs[0];
        assert!(r.parameters.contains_key("station_0") || r.parameters.contains_key("local"));
        let old = c.document().entities[&id].geometry.clone();
        move_rail(c, ids[0]);
        assert_ne!(c.document().entities[&id].geometry, old);
        assert_eq!(c.history_state_counts().get("clean"), Some(&1));
    }
}
