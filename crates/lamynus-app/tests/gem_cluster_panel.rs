// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for the halo, cluster and baguette builders (`LAMYNUS-L2-04-11`).
//!
//! The typed layout math lives in `crates/lamynus-core/src/gem_cluster.rs`; this file drives the same
//! command surface the icons and the command line use and proves the session wiring: preview,
//! one-transaction Apply, Undo/Redo, child id stability on edit, channel creation, orient and the
//! explicit refusals.

use std::collections::BTreeSet;

use lamynus_app::session::{
    Controller, InvocationOrigin,
    gem_cluster::{BETWEEN, CHANNEL, CLUSTER, HALO, LayoutKind, ORIENT, TAPERED},
};
use lamynus_core::{
    budget::Limits,
    gem::{GemId, GemRecord, GemSpec, build_mesh, gem_record_in},
    gem_cluster::ClusterKind,
    geometry::{Curve, Geometry, Mesh, Point3, Transform},
    identity::ObjectId,
    model::{Document, Entity, GEM_EXTENSION_SLOT},
};

fn base_document() -> Document {
    let mut document = Document::new("halo");
    let gem = lamynus_core::model::Layer::preset(lamynus_core::layers::PresetSlot::new(5).unwrap());
    let curve = lamynus_core::model::Layer::preset(lamynus_core::layers::PresetSlot::new(1).unwrap());
    let curve_id = curve.id;
    document.layer_order = vec![gem.id, curve_id];
    document.layers.insert(gem.id, gem);
    document.layers.insert(curve_id, curve);
    document.current_layer = Some(curve_id);
    document
}

fn add_gem(document: &mut Document, center: Point3) -> ObjectId {
    let spec = GemSpec::round(6.5, 3.95).expect("spec");
    let mesh = build_mesh(&spec).expect("mesh");
    let mut record = GemRecord::new(spec);
    record.gem_id = GemId::new();
    let mut entity = Entity::new("Round", Geometry::Mesh(mesh.mesh), None);
    entity.placement = Transform::translation(center);
    entity.extensions.insert(
        GEM_EXTENSION_SLOT.to_owned(),
        record.as_extension().unwrap(),
    );
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn add_line(document: &mut Document, start: Point3, end: Point3) -> ObjectId {
    let curve = Curve::Line {
        start,
        end,
        domain: [0.0, 1.0],
    };
    let entity = Entity::new("wall", Geometry::Curve(curve), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn add_cube(document: &mut Document) -> ObjectId {
    let mesh = Mesh {
        vertices: vec![
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ],
        faces: vec![
            vec![0, 1, 2, 3],
            vec![4, 7, 6, 5],
            vec![0, 4, 5, 1],
            vec![1, 5, 6, 2],
            vec![2, 6, 7, 3],
            vec![3, 7, 4, 0],
        ],
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    };
    let entity = Entity::new("object", Geometry::Mesh(mesh), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn gem_ids(controller: &Controller) -> BTreeSet<ObjectId> {
    controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record_in(controller.document(), entity.id).is_some())
        .map(|entity| entity.id)
        .collect()
}

#[test]
fn the_halo_builder_previews_and_commits_one_transaction() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(HALO, InvocationOrigin::Cmd)
        .expect("halo opens");
    let session = controller.gem_cluster_session().expect("session");
    assert_eq!(session.preview_count(), session.accents.len());
    assert!(session.preview_count() >= 8);

    let before = controller.document().entities.len();
    controller.submit("").expect("apply");
    assert!(controller.document().entities.len() > before);
    let feature = controller
        .cluster_feature(center)
        .expect("feature")
        .expect("halo feature");
    assert!(matches!(feature.kind, ClusterKind::Halo { .. }));
    assert!(feature.accents.len() >= 8);
    for id in &feature.accents {
        assert!(controller.document().entities.contains_key(&id.object()));
    }
}

#[test]
fn layout_rejects_changed_center_or_wall_after_preview() {
    for tool in [HALO, CLUSTER, CHANNEL, TAPERED, BETWEEN] {
        let mut document = base_document();
        let selection = if matches!(tool, HALO | CLUSTER) {
            vec![add_gem(&mut document, [0., 0., 0.])]
        } else {
            vec![add_line(&mut document, [0., 0., 0.], [20., 0., 0.]),
                 add_line(&mut document, [0., 4., 0.], [20., 4., 0.])]
        };
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&selection).unwrap();
        controller.dispatch(tool, InvocationOrigin::Cmd).unwrap();
        assert!(!controller.gem_cluster_world_preview().is_empty(), "{tool}");
        controller.select_objects(&[selection[0]]).unwrap();
        controller.numeric_move([0., 1., 0.]).unwrap();
        let changed = controller.document().entities.clone();
        assert!(controller.gem_cluster_world_preview().is_empty(), "{tool}");
        assert!(controller.submit("").is_err(), "{tool}");
        assert_eq!(controller.document().entities, changed, "{tool}");
    }
    let mut document = base_document();
    let center = add_gem(&mut document, [0., 0., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(HALO, InvocationOrigin::Cmd).unwrap();
    let mut session = controller.gem_cluster_session().unwrap().clone();
    session.brep = false;
    controller.gem_cluster_set(session).unwrap();
    controller.submit("").unwrap();
    let child = controller.cluster_feature(center).unwrap().unwrap().accents[0].object();
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(HALO, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[child]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    let changed = controller.document().entities.clone();
    assert!(controller.gem_cluster_world_preview().is_empty());
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, changed);
}

#[test]
fn channel_builders_accept_curves_selected_after_opening() {
    for tool in [CHANNEL, TAPERED, BETWEEN] {
        for preselect_first in [false, true] {
            let mut document = base_document();
            let first = add_line(&mut document, [0., 0., 0.], [20., 0., 0.]);
            let second = add_line(&mut document, [0., 4., 0.], [20., 4., 0.]);
            let mut controller = Controller::new(document, Limits::default()).unwrap();
            if preselect_first { controller.select_objects(&[first]).unwrap(); }
            controller.dispatch(tool, InvocationOrigin::Cmd).unwrap();
            assert!(controller.gem_cluster_session().unwrap().layout_pick);
            assert!(controller.submit("").is_err());
            if !preselect_first { controller.gem_cluster_pick_curve(first).unwrap(); }
            assert!(controller.gem_cluster_pick_curve(first).is_err());
            controller.gem_cluster_pick_curve(second).unwrap();
            assert!(!controller.gem_cluster_session().unwrap().layout_pick);
            assert!(!controller.gem_cluster_world_preview().is_empty());
            let before = controller.document().entities.clone();
            let mut session = controller.gem_cluster_session().unwrap().clone();
            session.brep = false;
            controller.gem_cluster_set(session).unwrap();
            controller.submit("").unwrap();
            assert!(controller.document().entities.len() > before.len());
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, before);
        }
    }
}

#[test]
fn channel_keeps_invalid_curve_selection_until_dimensions_are_fixed() {
    for preselect in [false, true] {
        let mut document = base_document();
        let first = add_line(&mut document, [0., 0., 0.], [20., 0., 0.]);
        let second = add_line(&mut document, [0., 6., 0.], [20., 6., 0.]);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        if preselect { controller.select_objects(&[first, second]).unwrap(); }
        controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
        if !preselect {
            controller.gem_cluster_pick_curve(first).unwrap();
            controller.gem_cluster_pick_curve(second).unwrap();
        }
        let session = controller.gem_cluster_session().unwrap();
        assert_eq!(session.curves.len(), 2);
        assert!(session.status.is_some());
        assert!(controller.gem_cluster_world_preview().is_empty());
        let before = controller.document().entities.clone();
        assert!(controller.gem_cluster_apply().is_err());
        assert_eq!(controller.document().entities, before);
        assert!(controller.submit("Length=5").is_err());
        let lamynus_app::session::gem_cluster::LayoutKind::Channel(params) = &controller.gem_cluster_session().unwrap().kind else { panic!("channel") };
        assert_eq!(params.section.length_mm, 5.);
        controller.submit("Length=8").unwrap();
        let mut session = controller.gem_cluster_session().unwrap().clone();
        session.brep = false;
        controller.gem_cluster_set(session).unwrap();
        assert!(controller.gem_cluster_session().unwrap().status.is_none());
        assert!(!controller.gem_cluster_world_preview().is_empty());
        controller.gem_cluster_apply().unwrap();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn channel_accepts_cmd_options_before_picking_sources() {
    let mut document = base_document();
    let first = add_line(&mut document, [0., 0., 0.], [20., 0., 0.]);
    let second = add_line(&mut document, [0., 6., 0.], [20., 6., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    controller.submit("Length=8 Spacing=0.3").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    let lamynus_app::session::gem_cluster::LayoutKind::Channel(params) = &session.kind else { panic!("channel") };
    assert_eq!(params.section.length_mm, 8.);
    assert_eq!(params.spacing_mm, 0.3);
    assert!(session.layout_pick);
    assert!(controller.submit("").is_err());
    controller.gem_cluster_pick_curve(first).unwrap();
    controller.gem_cluster_pick_curve(second).unwrap();
    assert!(!controller.gem_cluster_world_preview().is_empty());
}

#[test]
fn halo_and_cluster_pick_and_replace_center_after_opening() {
    for tool in [HALO, CLUSTER] {
        let mut document = base_document();
        let first = add_gem(&mut document, [0., 0., 0.]);
        let second = add_gem(&mut document, [15., 0., 0.]);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.dispatch(tool, InvocationOrigin::Menu).unwrap();
        assert!(controller.gem_cluster_session().unwrap().layout_pick);
        assert!(controller.submit("").is_err());
        controller.gem_cluster_pick_center(first).unwrap();
        assert_eq!(controller.gem_cluster_session().unwrap().center, Some(first));
        assert!(!controller.gem_cluster_world_preview().is_empty());
        controller.gem_cluster_request_center().unwrap();
        assert!(controller.gem_cluster_world_preview().is_empty());
        controller.gem_cluster_pick_center(second).unwrap();
        assert_eq!(controller.gem_cluster_session().unwrap().center, Some(second));
        let before = controller.document().entities.clone();
        let mut session = controller.gem_cluster_session().unwrap().clone();
        session.brep = false;
        controller.gem_cluster_set(session).unwrap();
        controller.submit("").unwrap();
        assert!(controller.cluster_feature(second).unwrap().is_some());
        assert!(controller.cluster_feature(first).unwrap().is_none());
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn existing_layout_cannot_be_overwritten_by_other_builder_or_walls() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0., 0., 0.]);
    let first = add_line(&mut document, [-10., 10., 0.], [10., 10., 0.]);
    let second = add_line(&mut document, [-10., 14., 0.], [10., 14., 0.]);
    let other = add_line(&mut document, [-10., 18., 0.], [10., 18., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(HALO, InvocationOrigin::Cmd).unwrap();
    let mut session = controller.gem_cluster_session().unwrap().clone();
    session.brep = false;
    controller.gem_cluster_set(session).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[center]).unwrap();
    assert!(controller.dispatch(CLUSTER, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[first, second]).unwrap();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    let mut session = controller.gem_cluster_session().unwrap().clone();
    session.brep = false;
    controller.gem_cluster_set(session).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[first, second]).unwrap();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_cluster_session().unwrap().edit.is_some());
    controller.gem_cluster_cancel();
    assert!(controller.dispatch(TAPERED, InvocationOrigin::Cmd).is_err());
    assert!(controller.dispatch(BETWEEN, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities, before);
    let mut legacy = controller.document().clone();
    let mut feature = controller.cluster_feature(first).unwrap().unwrap();
    feature.channel_builder = None;
    legacy.entities.get_mut(&first).unwrap().extensions.insert(
        lamynus_core::gem_cluster::CLUSTER_EXTENSION_SLOT.to_owned(), feature.to_extension().unwrap());
    let mut legacy = Controller::new(legacy, Limits::default()).unwrap();
    legacy.select_objects(&[first, second]).unwrap();
    assert!(legacy.dispatch(TAPERED, InvocationOrigin::Cmd).is_err());
    legacy.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    assert!(legacy.gem_cluster_session().unwrap().edit.is_some());
    let ids = feature.accents.clone();
    let mut session = legacy.gem_cluster_session().unwrap().clone();
    session.brep = false;
    legacy.gem_cluster_set(session).unwrap();
    legacy.submit("").unwrap();
    let migrated = legacy.cluster_feature(first).unwrap().unwrap();
    assert_eq!(migrated.channel_builder, Some(lamynus_core::gem_cluster::ChannelBuilder::Channel));
    assert_eq!(migrated.accents, ids);
    let path = std::env::temp_dir().join(format!("lamynus-channel-migration-{}.lamx", ObjectId::new()));
    legacy.save_archive_for_batch(&path).unwrap();
    let reopened = Controller::from_file(&path, Limits::default());
    std::fs::remove_file(&path).unwrap();
    let mut reopened = reopened.unwrap();
    assert_eq!(reopened.cluster_feature(first).unwrap().unwrap(), migrated);
    reopened.select_objects(&[first, second]).unwrap();
    assert!(reopened.dispatch(TAPERED, InvocationOrigin::Cmd).is_err());
    reopened.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    legacy.undo().unwrap();
    assert!(legacy.cluster_feature(first).unwrap().unwrap().channel_builder.is_none());
    controller.select_objects(&[first, other]).unwrap();
    assert!(controller.dispatch(CHANNEL, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities, before);
    controller.clear_selection();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    controller.gem_cluster_pick_curve(first).unwrap();
    assert!(controller.gem_cluster_pick_curve(other).is_err());
    assert_eq!(controller.document().entities, before);
}

#[test]
fn channel_builders_pick_two_curves_through_the_viewport() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    for tool in [CHANNEL, TAPERED, BETWEEN] {
    let mut document = base_document();
    let first = add_line(&mut document, [-10., -1.5, 0.], [10., -1.5, 0.]);
    let second = add_line(&mut document, [-10., 1.5, 0.], [10., 1.5, 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(tool, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, events, ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    for (point, expected) in [([8., -1.5, 0.], first), ([8., 1.5, 0.], second)] {
        let rect = app.view_rects[&ViewId::LookingDown];
        let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
        let screen = app.controller.workspace.views[&ViewId::LookingDown].camera.project(point, viewport).unwrap().unwrap().screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(&mut app, vec![egui::Event::PointerMoved(pos)]);
        frame(&mut app, vec![button(true)]);
        frame(&mut app, vec![button(false)]);
        assert_eq!(app.controller.gem_cluster_session().unwrap().curves.last().unwrap().0, expected, "{tool} at {point:?}, screen {screen:?}, viewport {rect:?}, events {:?}", app.controller.events.events());
    }
    assert!(!app.controller.gem_cluster_session().unwrap().layout_pick);
    assert!(!app.controller.gem_cluster_world_preview().is_empty());
    }
}

#[test]
fn tapered_baguette_dragging_either_wall_point_moves_its_end_in_preview_and_commit() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut doc = base_document();
    let a = add_line(&mut doc, [-8., -3., 0.], [8., -3., 0.]);
    let b = add_line(&mut doc, [-8., 3., 0.], [8., 3., 0.]);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[a, b]).unwrap();
    app.controller.dispatch(TAPERED, InvocationOrigin::Menu).unwrap();
    app.controller.submit("PointA=0.5 PointB=0.5 BRep=Off").unwrap();
    let before = app.controller.document().entities.clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    let view_id = ViewId::LookingDown;
    let rect = app.view_rects[&view_id];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let camera = app.controller.workspace.views[&view_id].camera.clone();
    let project = |point| {
        let screen = camera.project(point, viewport).unwrap().unwrap().screen;
        egui::pos2(screen[0] as f32, screen[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE
    };
    for (y, x, expected) in [(-3., 4., [0.75, 0.5]), (3., -4., [0.75, 0.25])] {
        let from = project([0., y, 0.]);
        let to = project([x, y, 0.]);
        frame(&mut app, vec![egui::Event::PointerMoved(from)]);
        frame(&mut app, vec![button(from, true)]);
        frame(&mut app, vec![egui::Event::PointerMoved(to)]);
        frame(&mut app, vec![button(to, false)]);
        let session = app.controller.gem_cluster_session().unwrap();
        let LayoutKind::Channel(p) = &session.kind else { panic!("expected channel parameters"); };
        assert!((p.point_a - expected[0]).abs() < 0.001 && (p.point_b - expected[1]).abs() < 0.001,
            "after dragging to {x},{y}: A {}, B {}", p.point_a, p.point_b);
        assert_eq!(app.controller.document().entities, before);
    }
    let instance = app.controller.gem_cluster_session().unwrap().accents[0].clone();
    assert!((instance.spec.length_mm - 10.0).abs() < 0.02);
    app.controller.submit("").unwrap();
    let feature = app.controller.cluster_feature(a).unwrap().unwrap();
    assert_eq!(feature.accents.len(), 1);
    let placed = &app.controller.document().entities[&feature.accents[0].object()];
    assert_eq!(placed.placement, instance.placement);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn channel_change_start_picks_either_rail_drags_and_commits_the_preview() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};

    let mut document = base_document();
    let a = add_line(&mut document, [-10., -1.5, 0.], [10., -1.5, 0.]);
    let b = add_line(&mut document, [-10., 1.5, 0.], [10., 1.5, 0.]);
    let before = document.entities.clone();
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[a, b]).unwrap();
    app.controller.dispatch(CHANNEL, InvocationOrigin::Menu).unwrap();
    app.controller.submit("Middle=On BRep=Off").unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
        output.shapes.iter().find_map(|item| {
            let egui::Shape::Text(text) = &item.shape else { return None; };
            let center = text.pos + text.galley.size() * 0.5;
            (text.galley.text() == "Change Start" && item.clip_rect.contains(center)).then_some(center)
        })
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    let id = ViewId::LookingDown;
    let rect = app.view_rects[&id];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let camera = app.controller.workspace.views[&id].camera.clone();
    let project = |x, y| {
        let p = camera.project([x, y, 0.], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
    };
    let change_start = frame(&mut app, vec![]).expect("visible Change Start button");
    frame(&mut app, vec![egui::Event::PointerMoved(change_start)]);
    frame(&mut app, vec![button(change_start, true)]);
    frame(&mut app, vec![button(change_start, false)]);
    assert!(app.controller.gem_cluster_session().unwrap().picking_channel_start);
    assert!(app.controller.gem_cluster_apply().is_err());
    let on_second = project(-5., 1.5);
    frame(&mut app, vec![egui::Event::PointerMoved(on_second)]);
    frame(&mut app, vec![button(on_second, true)]);
    frame(&mut app, vec![button(on_second, false)]);
    let first_center = |app: &MatrixApp| app.controller.gem_cluster_session().unwrap()
        .accents[0].placement.point([0.; 3]).unwrap();
    assert!((first_center(&app)[0] + 5.).abs() < 0.03);
    assert!(!app.controller.gem_cluster_session().unwrap().picking_channel_start);

    let from = project(-5., -1.5);
    let to = project(0., -1.5);
    frame(&mut app, vec![egui::Event::PointerMoved(from)]);
    frame(&mut app, vec![button(from, true)]);
    frame(&mut app, vec![egui::Event::PointerMoved(to)]);
    frame(&mut app, vec![button(to, false)]);
    assert!(first_center(&app)[0].abs() < 0.03);
    // The Matrix form also sends _ChangeStart. A missed pick must keep the prompt active.
    app.controller.submit("_ChangeStart").unwrap();
    let miss = project(0., 7.);
    frame(&mut app, vec![egui::Event::PointerMoved(miss)]);
    frame(&mut app, vec![button(miss, true)]);
    frame(&mut app, vec![button(miss, false)]);
    assert!(app.controller.gem_cluster_session().unwrap().picking_channel_start);
    assert!(first_center(&app)[0].abs() < 0.03);
    app.controller.submit("_ChangeStart=50").unwrap();
    assert_eq!(app.controller.document().entities, before);
    let preview = app.controller.gem_cluster_session().unwrap().accents[0].placement;
    app.controller.submit("").unwrap();
    let stored = app.controller.cluster_feature(a).unwrap().unwrap();
    assert_eq!(app.controller.document().entities[&stored.accents[0].object()].placement, preview);
    let ClusterKind::Channel { params } = stored.kind else { panic!("channel feature"); };
    assert!((params.start_fraction.unwrap() - 0.5).abs() < 0.001);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn channel_catalog_panel_adds_selects_and_removes_candidates_before_apply() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut doc = base_document();
    let a = add_line(&mut doc, [0., 0., 0.], [11., 0., 0.]);
    let b = add_line(&mut doc, [0., 2., 0.], [11., 2., 0.]);
    let before = doc.entities.clone();
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[a, b]).unwrap();
    app.controller.dispatch(CHANNEL, InvocationOrigin::Menu).unwrap();
    app.controller.submit("Spacing=0 BRep=Off").unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut out = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 900.))),
            events, focused: true, ..Default::default()
        }, |ui| app.show(ui));
        out.textures_delta.clear();
        out.shapes
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    let click = |app: &mut MatrixApp, column: &str, label: &str| {
        let shapes = frame(app, vec![]);
        let positions = |target: &str| shapes.iter().filter_map(|s| {
            let egui::Shape::Text(t) = &s.shape else { return None; };
            let center = t.pos + t.galley.size() * 0.5;
            (t.galley.text() == target && s.clip_rect.contains(center)).then_some(center)
        }).collect::<Vec<_>>();
        let columns = ["Size", "Aspect", "Banking"].map(|name| shapes.iter().find_map(|s| {
            let egui::Shape::Text(t) = &s.shape else { return None; };
            (t.galley.text() == name && s.clip_rect.contains(t.pos)).then_some(t.pos)
        }).unwrap_or_else(|| panic!("visible {name} heading")));
        let index = ["Size", "Aspect", "Banking"].iter().position(|&name| name == column).unwrap();
        let heading = columns[index];
        let width = columns[1].x - columns[0].x;
        let candidates = positions(label);
        let pos = candidates.iter().copied().find(|p| p.y > heading.y + 8. && p.y < heading.y + 185.
            && p.x >= heading.x - 3. && p.x < heading.x + width - 2.)
            .unwrap_or_else(|| panic!("{label} in {column} not visible: headings {columns:?}; text {candidates:?}"));
        frame(app, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(app, vec![egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            }]);
        }
    };
    let insert = |app: &mut MatrixApp, column, units, value: &str| {
        click(app, column, units);
        frame(app, vec![egui::Event::Text(value.to_owned())]);
        click(app, column, "▶");
    };
    let sizes = |app: &MatrixApp| app.controller.gem_cluster_session().unwrap().accents.iter()
        .map(|gem| gem.spec.length_mm).collect::<Vec<_>>();
    insert(&mut app, "Size", "mm", "3");
    assert_eq!(sizes(&app), [4., 4., 3.]);
    click(&mut app, "Size", "4 mm");
    click(&mut app, "Size", "Remove");
    assert_eq!(sizes(&app), [3., 3., 3.]);
    click(&mut app, "Size", "3 mm");
    click(&mut app, "Size", "Remove");
    assert!(sizes(&app).is_empty());
    assert!(app.controller.gem_cluster_apply().is_err());
    insert(&mut app, "Size", "mm", "3");
    insert(&mut app, "Aspect", "%", "80");
    click(&mut app, "Aspect", "100 %");
    click(&mut app, "Aspect", "Remove");
    insert(&mut app, "Banking", "°", "30");
    click(&mut app, "Banking", "Remove");
    let LayoutKind::Channel(params) = &app.controller.gem_cluster_session().unwrap().kind else { panic!("channel"); };
    assert_eq!(params.angles_deg.as_deref(), Some([0.].as_slice()));
    insert(&mut app, "Banking", "°", "30");
    assert_eq!(app.controller.document().entities, before);
    if let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        let out = std::path::Path::new(&dir).join("baguette-channel-catalog.png");
        lamynus_app::ui_replay::screenshot(&mut app, [1280., 900.], 1., 12, &out).unwrap();
    }
    let preview = app.controller.gem_cluster_session().unwrap().accents.clone();
    assert!(preview[0].spec.profile.is_some());
    app.controller.submit("").unwrap();
    let stored = app.controller.cluster_feature(a).unwrap().unwrap();
    let ClusterKind::Channel { params } = stored.kind else { panic!("channel"); };
    assert_eq!(params.lengths_mm.as_deref(), Some([3.].as_slice()));
    assert_eq!(params.aspects_pct.as_deref(), Some([80.].as_slice()));
    assert_eq!(params.angles_deg.as_deref(), Some([0., 30.].as_slice()));
    for (id, gem) in stored.accents.iter().zip(preview) {
        let id = id.object();
        assert_eq!(gem_record_in(app.controller.document(), id).unwrap().spec, gem.spec);
        assert_eq!(app.controller.document().entities[&id].placement, gem.placement);
    }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn channel_native_lists_choose_local_aspect_and_bank_and_reopen_for_edit() {
    let mut doc = base_document();
    let a = add_line(&mut doc, [0., 0., 0.], [11., 0., 0.]);
    // The walls narrow to half their initial span, in a plane banked by 30 degrees.
    let y = 30_f64.to_radians().cos();
    let b = add_line(&mut doc, [0., 2. * y, 1.], [11., y, 0.5]);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.select_objects(&[a,b]).unwrap();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    controller.submit("BRep=Off _Lengths 4 3 _Enter _Aspect 50 80 100 _Enter _Angles 0 30 _Enter _Spacing 0 _Enter _Enter").unwrap();
    let stored = controller.cluster_feature(a).unwrap().unwrap();
    let id = stored.accents[0].object();
    let record = gem_record_in(controller.document(), id).unwrap();
    let profile = record.spec.profile.as_ref().unwrap();
    assert!((profile[0][1] / profile[1][1] - 0.8).abs() < 1e-6);
    let basis = controller.document().entities[&id].placement.0;
    assert!((basis[2][1] - 0.5).abs() < 0.03);
    controller.select_objects(&[a,b]).unwrap();
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.accents.len(), 3);
    // The half-millimetre candidate fits in the tail longitudinally but cannot bridge the walls.
    controller.submit("Lengths=4,0.5").unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().accents.len(), 2);
    controller.submit("Angles=0 Aspect=100 Lengths=3").unwrap();
    let changed = &controller.gem_cluster_session().unwrap().accents[0];
    assert_eq!(changed.spec.length_mm, 3.);
    assert!(changed.spec.profile.is_none());
    assert!(changed.placement.0[2][1].abs() < 1e-8);
    assert!(controller.submit("Angles=-1").is_err());
    assert!(controller.gem_cluster_session().unwrap().accents[0].placement.0[2][1].abs() < 1e-8);
}

#[test]
fn moving_a_closed_channel_start_rotates_the_complete_row_through_the_seam() {
    use lamynus_core::gem_cluster::{ChannelParams, baguette_channel};
    let circle = |radius| Curve::Circle {
        center: [0.; 3], x: [1., 0., 0.], y: [0., 1., 0.], radius,
        domain: [0., std::f64::consts::TAU], angle_domain: None,
    };
    let a = circle(10.);
    let b = circle(12.);
    let mut params = ChannelParams::new(GemSpec::baguette(4., 2., 0., 1.2, 0.15).unwrap()).unwrap();
    params.middle = true;
    let limits = Limits::default();
    let original = baguette_channel(&a, &b, &params, &limits).unwrap();
    // Older feature payloads omit the optional station and retain their original start.
    let legacy = serde_json::to_value(&params).unwrap();
    assert!(legacy.get("start_fraction").is_none());
    assert_eq!(serde_json::from_value::<ChannelParams>(legacy).unwrap(), params);
    params.start_fraction = Some(0.75);
    let moved = baguette_channel(&a, &b, &params, &limits).unwrap();
    assert_eq!(original.gems.len(), 14);
    assert_eq!(moved.gems.len(), original.gems.len());
    assert!((moved.total_length_mm - 10. * std::f64::consts::TAU).abs() < 1e-6);
    for (before, after) in original.gems.iter().zip(&moved.gems) {
        let expected = (before.station + 0.75).rem_euclid(1.);
        assert!((after.station - expected).abs() < 1e-9);
        let [x,y,_] = before.instance.placement.point([0.; 3]).unwrap();
        let rotated = after.instance.placement.point([0.; 3]).unwrap();
        assert!((rotated[0] - y).abs() < 1e-6 && (rotated[1] + x).abs() < 1e-6);
    }
    let closing_pitch = (moved.gems[0].station - moved.gems.last().unwrap().station)
        .rem_euclid(1.) * moved.total_length_mm;
    assert!(closing_pitch >= params.section.length_mm + params.spacing_mm - 1e-8);
}

#[test]
fn halo_and_cluster_pick_center_through_the_viewport() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    for tool in [HALO, CLUSTER] {
    let mut document = base_document();
    let center = add_gem(&mut document, [0., 0., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(tool, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, events, ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    let rect = app.view_rects[&ViewId::LookingDown];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let screen = app.controller.workspace.views[&ViewId::LookingDown].camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
    let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    frame(&mut app, vec![egui::Event::PointerMoved(pos)]);
    frame(&mut app, vec![button(true)]);
    frame(&mut app, vec![button(false)]);
    assert_eq!(app.controller.gem_cluster_session().unwrap().center, Some(center));
    assert!(!app.controller.gem_cluster_world_preview().is_empty());
    }
}

#[test]
fn cluster_construction_curve_viewport_pick_commits_and_reopens_for_edit() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};

    let mut doc = base_document();
    doc.tolerance = Some(lamynus_core::history::Tolerance::lamynus_template());
    let rectangle = lamynus_core::curve_build::polyline(&[
        [-6.,-2.,0.], [-6.,2.,0.], [6.,2.,0.], [6.,-2.,0.], [-6.,-2.,0.],
    ]).unwrap();
    let mut entity = Entity::new("construction", Geometry::Curve(rectangle), doc.current_layer);
    entity.placement = Transform::translation([1., 3., 2.]);
    let host = entity.id;
    doc.entities.insert(host, entity);
    let line = add_line(&mut doc, [-8.,-6.,0.], [8.,-6.,0.]);
    let before = doc.entities.clone();
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.dispatch(CLUSTER, InvocationOrigin::Menu).unwrap();
    assert!(app.controller.gem_cluster_pick_center(line).is_err());
    assert!(app.controller.gem_cluster_session().unwrap().layout_pick);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1280., 900.))), focused: true, events, ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
        output
    };
    for _ in 0..4 { frame(&mut app, vec![]); }
    let rect = app.view_rects[&ViewId::LookingDown];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let at = app.controller.workspace.views[&ViewId::LookingDown].camera.project([1.,5.,2.], viewport).unwrap().unwrap().screen;
    let pos = egui::pos2(at[0] as f32, at[1] as f32);
    for pressed in [true, false] {
        frame(&mut app, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
        }]);
    }
    let preview = app.controller.gem_cluster_session().unwrap();
    assert_eq!(preview.center, Some(host));
    assert!(preview.center_instance.is_none() && preview.construction.is_some() && !preview.accents.is_empty());
    app.controller.submit("BRep=Off xy=0.4 z=0.5 count=8 start=top").unwrap();
    frame(&mut app, vec![]);
    let handle = ctx.data(|d| d.get_temp::<egui::Rect>(
        egui::Id::new(("gem-count-linear-rect", ViewId::LookingDown as u8, "XY"))
    )).expect("XY drag handle").center();
    let drag_to = handle - egui::vec2(0., 12.);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
    };
    frame(&mut app, vec![egui::Event::PointerMoved(handle), button(handle,true)]);
    frame(&mut app, vec![egui::Event::PointerMoved(drag_to)]);
    frame(&mut app, vec![button(drag_to,false)]);
    let session = app.controller.gem_cluster_session().unwrap();
    let LayoutKind::Cluster(params) = &session.kind else { panic!("cluster params"); };
    assert!(params.xy_offset_mm > 0.4, "outward drag changes XY offset");
    let gap = params.xy_offset_mm + session.accents[0].spec.width_mm / 2.;
    let sites: Vec<_> = session.accents.iter().map(|s| s.placement.point([0.;3]).unwrap()).collect();
    assert!((sites[0][0]-1.).abs() < 0.005 && (sites[0][1]-5.-gap).abs() < 0.005);
    for [x,y,z] in &sites {
        let dx = ((x-1.).abs()-6.).max(0.);
        let dy = ((y-3.).abs()-2.).max(0.);
        assert!((dx.hypot(dy)-gap).abs() < 0.005 && (z-1.5).abs() < 1e-8);
    }
    if let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        let path = std::path::PathBuf::from(dir).join("cluster-construction-curve.png");
        lamynus_app::ui_replay::screenshot(&mut app, [1280.,900.], 1., 16, &path).unwrap();
    }
    use lamynus_app::session::gem_cluster::ClusterStep;
    let click_label = |app: &mut MatrixApp, label: &str| {
        let output = frame(app, vec![]);
        let p = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label &&
                shape.clip_rect.contains(text.visual_bounding_rect().center()) => Some(text.visual_bounding_rect().center()),
            _ => None,
        }).unwrap_or_else(|| panic!("visible {label}"));
        frame(app, vec![egui::Event::PointerMoved(p), button(p,true)]);
        frame(app, vec![button(p,false)]);
        frame(app, vec![]);
    };
    for (label, step) in [("Next", ClusterStep::UnderBezels), ("Next", ClusterStep::Prongs),
        ("Back", ClusterStep::UnderBezels), ("1. Gems", ClusterStep::Gems)] {
        click_label(&mut app, label);
        assert_eq!(app.controller.gem_cluster_session().unwrap().cluster_step, step);
    }
    app.controller.submit("").unwrap();
    let feature = app.controller.cluster_feature(host).unwrap().unwrap();
    assert_eq!(feature.center, Some(host));
    assert_eq!(feature.accents.len(), 8);
    assert!(gem_record_in(app.controller.document(), host).is_none());
    for (id, point) in feature.accents.iter().zip(&sites) {
        assert_eq!(&app.controller.document().entities[&id.object()].placement.point([0.;3]).unwrap(), point);
    }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
    app.controller.redo().unwrap();
    let path = std::env::temp_dir().join(format!("cluster-boundary-{}.lamx", ObjectId::new()));
    app.controller.save_archive_for_batch(&path).unwrap();
    let mut reopened = Controller::from_file(&path, Limits::default()).unwrap();
    std::fs::remove_file(&path).unwrap();
    reopened.select_objects(&[host]).unwrap();
    reopened.dispatch(CLUSTER, InvocationOrigin::Cmd).unwrap();
    assert!(reopened.gem_cluster_session().unwrap().edit.is_some());
    reopened.submit("BRep=Off start=right count=7").unwrap();
    let first = reopened.gem_cluster_session().unwrap().accents[0].placement.point([0.;3]).unwrap();
    assert!((first[0]-7.-gap).abs() < 0.005 && (first[1]-3.).abs() < 0.005);
    reopened.submit("").unwrap();
    assert_eq!(reopened.cluster_feature(host).unwrap().unwrap().accents, feature.accents[..7]);
}

#[test]
fn cancel_leaves_the_document_untouched() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(HALO, InvocationOrigin::Cmd)
        .expect("halo opens");
    let before = controller.document().entities.len();
    assert!(controller.gem_cluster_cancel());
    assert_eq!(controller.document().entities.len(), before);
    assert!(controller.cluster_feature(center).unwrap().is_none());
}

#[test]
fn undoing_a_halo_removes_the_accents_and_the_feature() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(HALO, InvocationOrigin::Cmd)
        .expect("halo opens");
    let before = controller.document().entities.len();
    controller.submit("").expect("apply");
    let after = controller.document().entities.len();
    assert!(after > before);
    controller.undo().expect("undo");
    assert_eq!(controller.document().entities.len(), before);
    assert!(controller.cluster_feature(center).unwrap().is_none());
    controller.redo().expect("redo");
    assert_eq!(controller.document().entities.len(), after);
}

#[test]
fn editing_a_halo_reuses_the_existing_child_ids() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(HALO, InvocationOrigin::Cmd)
        .expect("halo opens");
    controller.submit("").expect("apply");
    let first = controller
        .cluster_feature(center)
        .unwrap()
        .unwrap()
        .accents
        .clone();
    assert!(!first.is_empty());
    let child_count = controller.document().entities.len();

    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(HALO, InvocationOrigin::Cmd)
        .expect("halo edit opens");
    let session = controller.gem_cluster_session().expect("session");
    assert!(session.edit.is_some(), "the builder detected the feature");
    let mut edited = session.clone();
    match &mut edited.kind {
        LayoutKind::Halo(params) => params.spacing_mm = 0.8,
        _ => panic!("a halo session"),
    }
    controller.gem_cluster_set(edited).expect("recompute");
    controller.gem_cluster_apply().expect("apply the edit");
    let after = controller
        .cluster_feature(center)
        .unwrap()
        .unwrap()
        .accents
        .clone();
    let shared: BTreeSet<ObjectId> = first
        .iter()
        .map(|id| id.object())
        .filter(|id| after.iter().any(|next| next.object() == *id))
        .collect();
    assert!(
        shared.len() >= after.len().min(3),
        "editing reused the existing children"
    );
    assert!(controller.document().entities.len() < child_count + first.len());
    controller.undo().expect("undo the edit");
    assert_eq!(
        controller.cluster_feature(center).unwrap().unwrap().accents,
        first
    );
}

#[test]
fn the_cluster_builder_places_a_ring_with_offsets() {
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[center]).expect("select");
    controller
        .dispatch(CLUSTER, InvocationOrigin::Cmd)
        .expect("cluster opens");
    controller
        .gem_cluster_text("xy=1.0")
        .expect("option")
        .expect("ok");
    controller
        .submit("z=0.5 count=10 start=top")
        .expect("options");
    controller.submit("").expect("apply");
    let feature = controller.cluster_feature(center).unwrap().unwrap();
    assert!(matches!(feature.kind, ClusterKind::Cluster { .. }));
    assert_eq!(feature.accents.len(), 10);
}

#[test]
fn the_baguette_channel_commits_between_two_curves() {
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = add_line(&mut document, [0.0, 3.0, 0.0], [10.0, 3.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[a, b]).expect("select");
    controller
        .dispatch(CHANNEL, InvocationOrigin::Cmd)
        .expect("channel opens");
    let session = controller.gem_cluster_session().expect("session");
    assert!(session.accents.len() >= 2);
    controller.submit("").expect("apply");
    let feature = controller
        .cluster_feature(a)
        .unwrap()
        .or_else(|| controller.cluster_feature(b).unwrap())
        .expect("channel feature");
    assert!(matches!(feature.kind, ClusterKind::Channel { .. }));
    assert!(feature.accents.len() >= 2);
    for id in &feature.accents {
        let gem = gem_record_in(controller.document(), id.object()).unwrap();
        assert!(
            (gem.spec.width_mm - 3.0).abs() < 0.05,
            "the stone touches both walls"
        );
    }
}

#[test]
fn the_tapered_baguette_between_two_curves_is_one_stone() {
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = add_line(&mut document, [0.0, 2.0, 0.0], [10.0, 3.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[a, b]).expect("select");
    controller
        .dispatch(TAPERED, InvocationOrigin::Cmd)
        .expect("taper opens");
    let session = controller.gem_cluster_session().expect("session");
    assert_eq!(session.accents.len(), 1);
    controller.submit("pointa=0.2 pointb=0.8").expect("points");
    controller.submit("").expect("apply");
    let feature = controller
        .cluster_feature(a)
        .unwrap()
        .or_else(|| controller.cluster_feature(b).unwrap())
        .expect("taper feature");
    assert!(matches!(feature.kind, ClusterKind::Channel { .. }));
    assert_eq!(feature.accents.len(), 1);
}

#[test]
fn gems_between_curves_uses_the_round_section_and_touches_both_walls() {
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = add_line(&mut document, [0.0, 1.6, 0.0], [10.0, 1.6, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[a, b]).expect("select");
    controller
        .dispatch(BETWEEN, InvocationOrigin::Cmd)
        .expect("between opens");
    controller.submit("").expect("apply");
    let feature = controller
        .cluster_feature(a)
        .unwrap()
        .or_else(|| controller.cluster_feature(b).unwrap())
        .expect("between feature");
    assert!(feature.accents.len() >= 2);
    for id in &feature.accents {
        let gem = gem_record_in(controller.document(), id.object()).unwrap();
        assert!((gem.spec.width_mm - 1.6).abs() < 0.05);
    }
}

#[test]
fn orient_to_gem_aligns_the_object_and_undo_restores_it() {
    let mut document = base_document();
    let center = add_gem(&mut document, [1.0, 2.0, 3.0]);
    let object = add_cube(&mut document);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    let before = controller.document().entities[&object].placement;
    controller
        .select_objects(&[center, object])
        .expect("select");
    controller
        .dispatch(ORIENT, InvocationOrigin::Cmd)
        .expect("orient opens");
    assert!(controller.gem_cluster_world_preview().is_empty(), "Orient must not preview a cluster of stones");
    let (preview_mesh, preview_placement) = controller.gem_orient_mesh_preview().expect("object preview");
    assert_eq!(preview_mesh.vertices.len(), 8);
    controller.submit("").expect("apply");
    let copy = *controller.document().entities.keys().find(|id| **id != center && **id != object).unwrap();
    let placement = controller.document().entities[&copy].placement;
    assert_eq!(placement, preview_placement);
    assert_eq!(
        [placement.0[0][3], placement.0[1][3], placement.0[2][3]],
        [1.0, 2.0, 3.0]
    );
    controller.undo().expect("undo");
    assert!(!controller.document().entities.contains_key(&copy));
    assert_eq!(controller.document().entities[&object].placement, before);
}

#[test]
fn orient_keeps_offset_and_nonuniform_scale_in_rotated_gem_frame() {
    use lamynus_core::gem::GemInstance;
    use lamynus_core::gem_cluster::{OrientOptions, orient_to_gem};
    let gem = GemInstance::at(GemSpec::round(6.5, 3.95).unwrap(), [10., 20., 3.]).unwrap()
        .with_rotation([0., 0., 90.]).unwrap();
    let object = Transform::translation([2., 1., 0.])
        .compose(Transform::scale([2., 3., 1.]).unwrap()).unwrap();
    let result = orient_to_gem(&gem, &object, &OrientOptions { scale_to_gem: false, ..Default::default() }).unwrap();
    for (point, expected) in [([0., 0., 0.], [9., 22., 3.]),
        ([1., 0., 0.], [9., 24., 3.]), ([0., 1., 0.], [6., 22., 3.])] {
        for (actual, expected) in result.point(point).unwrap().into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1.0e-9);
        }
    }
}

#[test]
fn orient_scale_to_gem_uses_ten_mm_reference_for_each_target() {
    let mut document = base_document();
    let a = add_gem(&mut document, [10., 0., 0.]);
    let b = add_gem(&mut document, [20., 0., 0.]);
    for (id, size) in [(a, 5.), (b, 10.)] {
        let spec = GemSpec::round(size, size * 0.6).unwrap();
        document.entities.get_mut(&id).unwrap().extensions.insert(GEM_EXTENSION_SLOT.to_owned(),
            GemRecord::new(spec).as_extension().unwrap());
    }
    let object = add_cube(&mut document);
    document.entities.get_mut(&object).unwrap().placement = Transform::translation([2., 0., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b, object]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let placements = |controller: &Controller| controller.gem_cluster_session().unwrap()
        .orient_placements(controller.document()).unwrap().into_iter()
        .map(|(_, transform)| transform.point([0., 0., 0.]).unwrap()).collect::<Vec<_>>();
    let scaled = placements(&controller);
    assert!(scaled.contains(&[11., 0., 0.]));
    assert!(scaled.contains(&[22., 0., 0.]));
    controller.submit("ScaleToGem=No").unwrap();
    let unscaled = placements(&controller);
    assert!(unscaled.contains(&[12., 0., 0.]));
    assert!(unscaled.contains(&[22., 0., 0.]));
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 3);
}

#[test]
fn orient_show_guide_creates_locked_gem_at_f4_and_undoes() {
    for (scale, expected) in [(true, 10.), (false, 6.5)] {
        let mut document = base_document();
        let gem = add_gem(&mut document, [10., 2., 3.]);
        let object = add_cube(&mut document);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&[gem, object]).unwrap();
        controller.dispatch(ORIENT, InvocationOrigin::Menu).unwrap();
        if !scale { controller.submit("ScaleToGem=No").unwrap(); }
        let id = controller.gem_orient_show_guide().unwrap();
        let guide = &controller.document().entities[&id];
        assert!(guide.attributes.locked);
        assert_eq!(guide.placement.point([0.; 3]).unwrap(), [0.; 3]);
        assert!((gem_record_in(controller.document(), id).unwrap().spec.length_mm - expected).abs() < 1e-8);
        assert!(controller.gem_orient_guide_preview().is_none());
        assert!(controller.gem_orient_show_guide().is_err());
        controller.submit(if scale { "ScaleToGem=No" } else { "ScaleToGem=Yes" }).unwrap();
        assert!(!controller.gem_cluster_session().unwrap().orient_guide_current(controller.document()));
        assert!(controller.gem_cluster_apply().is_err());
        controller.submit(if scale { "ScaleToGem=Yes" } else { "ScaleToGem=No" }).unwrap();
        assert!(controller.gem_cluster_session().unwrap().orient_guide_current(controller.document()));
        controller.gem_cluster_cancel();
        controller.undo().unwrap();
        assert!(!controller.document().entities.contains_key(&id));
    }
}

#[test]
fn orient_guide_at_f4_tracks_scale_and_does_not_modify_document() {
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 2., 3.]);
    let object = add_cube(&mut document);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[gem, object]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let (guide, frame) = controller.gem_orient_guide_preview().unwrap();
    assert!((guide.extents_mm[0] * frame.0[0][0] - 10.).abs() < 1e-6);
    assert_eq!(frame.point([0.; 3]).unwrap(), [0.; 3]);
    controller.submit("ScaleToGem=No").unwrap();
    let (guide, frame) = controller.gem_orient_guide_preview().unwrap();
    assert!((guide.extents_mm[0] * frame.0[0][0] - 6.5).abs() < 1e-6);
    controller.gem_cluster_cancel();
    assert!(controller.gem_orient_guide_preview().is_none());
    assert_eq!(controller.document().entities, before);
}

#[test]
fn orient_guide_is_drawn_before_object_selection_and_removed_on_cancel() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 2., 3.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem]).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, ..Default::default() }, |ui| app.show(ui));
        let count = output.shapes.iter().filter(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(95, 224, 184))).count();
        output.textures_delta.clear();
        count
    };
    frame(&mut app);
    let shown = frame(&mut app);
    app.controller.gem_cluster_cancel();
    let hidden = frame(&mut app);
    assert!(shown > hidden, "guide strokes {shown}, after cancel {hidden}");
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn orient_scale_checkbox_changes_staged_placement() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 0., 0.]);
    let object = add_cube(&mut document);
    document.entities.get_mut(&object).unwrap().placement = Transform::translation([2., 0., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem, object]).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let raw = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
    for _ in 0..16 { let mut out = ctx.run_ui(raw(vec![]), |ui| app.show(ui)); out.textures_delta.clear(); }
    let mut out = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    let pos = out.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Scale to Gem" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(20., 5.)),
        _ => None,
    }).expect("Scale to Gem checkbox");
    out.textures_delta.clear();
    let before = app.controller.gem_cluster_session().unwrap().orient_placement(app.controller.document()).unwrap();
    let pointer = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut out = ctx.run_ui(raw(vec![egui::Event::PointerMoved(pos), pointer(true)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(raw(vec![pointer(false)]), |ui| app.show(ui)); out.textures_delta.clear();
    let session = app.controller.gem_cluster_session().unwrap();
    assert!(!session.orient_options.scale_to_gem);
    let after = session.orient_placement(app.controller.document()).unwrap();
    assert!((before.point([0.; 3]).unwrap()[0] - 11.3).abs() < 1e-9);
    assert!((after.point([0.; 3]).unwrap()[0] - 12.).abs() < 1e-9);
}

#[test]
fn orient_preview_commit_and_undo_keep_object_offset() {
    use lamynus_core::gem::GemInstance;
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 20., 3.]);
    document.entities.get_mut(&gem).unwrap().placement = GemInstance::at(
        GemSpec::round(6.5, 3.95).unwrap(), [10., 20., 3.]).unwrap()
        .with_rotation([0., 0., 90.]).unwrap().placement;
    let object = add_cube(&mut document);
    let before = Transform::translation([2., 1., 0.]);
    document.entities.get_mut(&object).unwrap().placement = before;
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem, object]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    controller.submit("ScaleToGem=No").unwrap();
    let (_, preview) = controller.gem_orient_mesh_preview().unwrap();
    for (actual, expected) in preview.point([0., 0., 0.]).unwrap().into_iter().zip([9., 22., 3.]) {
        assert!((actual - expected).abs() < 1.0e-9);
    }
    controller.submit("").unwrap();
    let copy = *controller.document().entities.keys().find(|id| **id != gem && **id != object).unwrap();
    assert_eq!(controller.document().entities[&copy].placement, preview);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&object].placement, before);
}

#[test]
fn orient_rejects_changed_source_and_hides_preview() {
    for change_gem in [true, false] {
    let mut document = base_document();
    let gem = add_gem(&mut document, [1., 2., 3.]);
    let object = add_cube(&mut document);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem, object]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_orient_mesh_preview().is_some());
    controller.select_objects(&[if change_gem { gem } else { object }]).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    let after_move = controller.document().entities[&object].placement;
    assert!(controller.gem_orient_mesh_preview().is_none());
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities[&object].placement, after_move);
    }
}

#[test]
fn orient_copies_two_objects_to_two_gems_as_one_transaction() {
    let mut document = base_document();
    let a = add_gem(&mut document, [10., 0., 0.]);
    let b = add_gem(&mut document, [20., 0., 0.]);
    let cube = add_cube(&mut document);
    let line = add_line(&mut document, [0., 0., 0.], [2., 0., 0.]);
    document.entities.get_mut(&cube).unwrap().placement = Transform::translation([0., 1., 0.]);
    document.entities.get_mut(&line).unwrap().placement = Transform::translation([0., 2., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[a, b, cube, line]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    controller.submit("ScaleToGem=No").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.preview_count(), 4);
    assert_eq!(session.orient_placements(controller.document()).unwrap().len(), 4);
    controller.submit("").unwrap();
    let copies: Vec<_> = controller.document().entities.values().filter(|entity| !before.contains_key(&entity.id)).collect();
    assert_eq!(copies.len(), 4);
    for expected in [[10., 1., 0.], [20., 1., 0.], [10., 2., 0.], [20., 2., 0.]] {
        assert!(copies.iter().any(|entity| entity.placement.point([0.; 3]).unwrap() == expected));
    }
    for (id, entity) in &before { assert_eq!(&controller.document().entities[id], entity); }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities.len(), before.len() + 4);
}

#[test]
fn orient_accepts_gems_and_objects_after_opening() {
    use lamynus_app::session::gem_cluster::OrientPick;
    let mut document = base_document();
    let a = add_gem(&mut document, [10., 0., 0.]);
    let b = add_gem(&mut document, [20., 0., 0.]);
    let object = add_cube(&mut document);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().orient_pick, Some(OrientPick::Gems));
    assert!(controller.submit("").is_err());
    controller.gem_orient_pick_object(a).unwrap();
    controller.gem_orient_pick_object(b).unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().orient_pick, Some(OrientPick::Objects));
    assert!(controller.gem_orient_pick_object(a).is_err());
    controller.gem_orient_pick_object(object).unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().orient_pick, None);
    assert_eq!(controller.gem_cluster_session().unwrap().preview_count(), 2);
    controller.gem_orient_request_pick(OrientPick::Gems).unwrap();
    assert!(controller.submit("Apply").is_err());
    controller.gem_orient_cancel_pick().unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().orient_pick, None);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 5);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 3);
}

#[test]
fn orient_replay_picks_gem() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut document = base_document();
    let gem = add_gem(&mut document, [0., 0., 0.]);
    let object = add_line(&mut document, [6., 0., 0.], [10., 0., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, events, ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    for _ in 0..16 { frame(&mut app, vec![]); }
    let rect = app.view_rects[&ViewId::LookingDown];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let screen = app.controller.workspace.views[&ViewId::LookingDown].camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
    let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    frame(&mut app, vec![egui::Event::PointerMoved(pos)]);
    frame(&mut app, vec![button(true)]);
    frame(&mut app, vec![button(false)]);
    assert_eq!(app.controller.gem_cluster_session().unwrap().orient_gems.len(), 1);
    assert_eq!(app.controller.gem_cluster_session().unwrap().orient_gems[0].0.object, gem);
    app.controller.submit("").unwrap();
    let section = lamynus_app::dock_layout::SectionId::Tool(lamynus_app::tool_panel::ToolPanel::Cluster(
        lamynus_app::session::gem_cluster::ClusterTool::Orient));
    assert!(app.dock_menu_section(section, lamynus_app::dock_layout::DockSide::Right));
    for _ in 0..16 { frame(&mut app, vec![]); }
    let rect = app.view_rects[&ViewId::LookingDown];
    let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
    let screen = app.controller.workspace.views[&ViewId::LookingDown].camera.project([8., 0., 0.], viewport).unwrap().unwrap().screen;
    let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    frame(&mut app, vec![egui::Event::PointerMoved(pos)]);
    frame(&mut app, vec![button(true)]);
    frame(&mut app, vec![button(false)]);
    assert_eq!(app.controller.gem_cluster_session().unwrap().orient_objects[0].object, object);
    app.controller.submit("").unwrap();
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 3);
}

#[test]
fn orient_multi_rejects_stale_secondary_gem_and_output_limit() {
    let mut document = base_document();
    let a = add_gem(&mut document, [10., 0., 0.]);
    let b = add_gem(&mut document, [20., 0., 0.]);
    let cube = add_cube(&mut document);
    let line = add_line(&mut document, [0., 0., 0.], [2., 0., 0.]);
    let line2 = add_line(&mut document, [0., 1., 0.], [2., 1., 0.]);
    let mut limited = Controller::new(document.clone(), Limits { max_outputs: 5, ..Limits::default() }).unwrap();
    limited.select_objects(&[a, b, cube, line, line2]).unwrap();
    assert!(limited.dispatch(ORIENT, InvocationOrigin::Cmd).is_err());
    assert_eq!(limited.document().entities, document.entities);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b, cube, line]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[b]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    let after_move = controller.document().entities.clone();
    assert!(!controller.gem_cluster_session().unwrap().orient_sources_current(controller.document()));
    assert!(controller.gem_orient_mesh_preview().is_none());
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, after_move);
}

#[test]
fn orient_curve_draws_preview_and_commits_source_placement() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 5., 3.]);
    let curve = add_line(&mut document, [0., 0., 0.], [2., 0., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem, curve]).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("ScaleToGem=No").unwrap();
    let preview = app.controller.gem_cluster_session().unwrap().orient_placement(app.controller.document()).unwrap();
    assert_eq!(preview.point([0., 0., 0.]).unwrap(), [10., 5., 3.]);
    assert_eq!(preview.point([2., 0., 0.]).unwrap(), [12., 5., 3.]);
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, ..Default::default() };
    let draw = |app: &mut MatrixApp| {
        let mut output = ctx.run_ui(input(), |ui| app.show(ui));
        let lines = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(255, 205, 105))).count();
        output.textures_delta.clear();
        lines
    };
    draw(&mut app);
    let preview_lines = draw(&mut app);
    app.controller.submit("").unwrap();
    let copy = *app.controller.document().entities.keys().find(|id| **id != gem && **id != curve).unwrap();
    assert_eq!(app.controller.document().entities[&copy].placement, preview);
    let committed_lines = draw(&mut app);
    assert!(preview_lines > committed_lines, "curve preview lines: {preview_lines} vs {committed_lines}");
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities[&curve].placement, Transform::identity());
}

#[cfg(feature = "occt-brep")]
#[test]
fn orient_brep_draws_preview_and_keeps_source_geometry() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let gem = add_gem(&mut document, [10., 5., 3.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.submit("Box").unwrap();
    app.controller.submit("0,0,0").unwrap();
    app.controller.submit("2,3,0").unwrap();
    app.controller.submit("4").unwrap();
    let object = *app.controller.document().entities.keys().find(|id| **id != gem).unwrap();
    assert!(matches!(app.controller.document().entities[&object].geometry, Geometry::Brep(_)));
    app.controller.select_objects(&[gem, object]).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let source = app.controller.document().entities[&object].geometry.clone();
    let preview = app.controller.gem_cluster_session().unwrap().orient_placement(app.controller.document()).unwrap();
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, ..Default::default() };
    let draw = |app: &mut MatrixApp| {
        let mut output = ctx.run_ui(input(), |ui| app.show(ui));
        let count = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(255, 205, 105))).count();
        output.textures_delta.clear();
        count
    };
    draw(&mut app);
    let before = draw(&mut app);
    app.controller.submit("").unwrap();
    let copy = *app.controller.document().entities.keys().find(|id| **id != gem && **id != object).unwrap();
    assert_eq!(app.controller.document().entities[&copy].placement, preview);
    assert_eq!(app.controller.document().entities[&copy].geometry, source);
    assert_eq!(app.controller.document().entities[&object].geometry, source);
    let after = draw(&mut app);
    assert!(before > after, "B-rep preview lines: {before} vs {after}");
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities[&object].placement, Transform::identity());
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires built, SHA-256-pinned isolated B-rep workers"]
fn orient_brep_copies_survive_save_reopen_and_undo_redo() {
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let path = Temp(std::env::temp_dir().join(format!("lamynus-orient-brep-{}.lamx", ObjectId::new())));
    let mut document = base_document();
    let a = add_gem(&mut document, [10., 0., 0.]);
    let b = add_gem(&mut document, [20., 0., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.submit("Box").unwrap(); controller.submit("0,0,0").unwrap();
    controller.submit("2,3,0").unwrap(); controller.submit("4").unwrap();
    let source = *controller.document().entities.keys().find(|id| **id != a && **id != b).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[a, b, source]).unwrap();
    controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let ids: Vec<_> = controller.document().entities.keys().filter(|id| !before.contains_key(id)).copied().collect();
    assert_eq!(ids.len(), 2);
    let expected: Vec<_> = ids.iter().map(|id| controller.document().entities[id].clone()).collect();
    for entity in &expected { assert!(matches!(entity.geometry, Geometry::Brep(_))); }
    controller.undo().unwrap(); assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    controller.save_archive_for_batch(&path.0).unwrap();
    let reopened = Controller::from_file(&path.0, Limits::default()).unwrap();
    for expected in &expected {
        let actual = &reopened.document().entities[&expected.id];
        assert_eq!(actual.placement, expected.placement);
        let (Geometry::Brep(a), Geometry::Brep(b)) = (&actual.geometry, &expected.geometry) else { panic!("expected B-reps") };
        assert_eq!(a.source(), b.source()); assert_eq!(a.topology(), b.topology());
        assert!(reopened.scene().unwrap().objects.iter().any(|item| item.root == actual.id));
    }
}

#[test]
fn orient_panel_shows_selected_inputs_instead_of_cluster_controls() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let gem = add_gem(&mut document, [1.0, 2.0, 3.0]);
    let object = add_cube(&mut document);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem, object]).unwrap();
    app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
        focused: true, ..Default::default()
    };
    let mut first = ctx.run_ui(input(), |ui| app.show(ui));
    first.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    output.textures_delta.clear();
    let texts: Vec<_> = output.shapes.iter().filter_map(|item| match &item.shape {
        egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
        _ => None,
    }).collect();
    for expected in ["Gem", "Round", "Object", "object", "Set to Gems"] {
        assert!(texts.contains(&expected), "missing {expected}: {texts:?}");
    }
    assert!(!texts.iter().any(|text| text.starts_with("Cluster ·")));
    let preview_lines = output.shapes.iter().filter(|item| matches!(&item.shape,
        egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(255, 205, 105))).count();
    assert!(app.controller.gem_cluster_world_preview().is_empty());
    app.controller.gem_cluster_cancel();
    let mut after = ctx.run_ui(input(), |ui| app.show(ui));
    after.textures_delta.clear();
    let after_lines = after.shapes.iter().filter(|item| matches!(&item.shape,
        egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(255, 205, 105))).count();
    assert!(preview_lines > after_lines, "object preview must be drawn: {preview_lines} vs {after_lines}");
    assert_eq!(app.controller.document().entities[&object].placement, Transform::identity());
}

#[test]
fn typed_command_names_open_the_same_builders() {
    for (name, expected) in [
        ("gvHaloBuilder", HALO),
        ("gvClusterBuilder", CLUSTER),
        ("gvTaperBagChannel", CHANNEL),
        ("gvTaperBagBetweenTwoCurves", TAPERED),
        ("gvGemsBetween2Crvs", BETWEEN),
        (HALO, HALO),
        (CLUSTER, CLUSTER),
        (CHANNEL, CHANNEL),
        (TAPERED, TAPERED),
        (BETWEEN, BETWEEN),
    ] {
        let mut document = base_document();
        if expected == CHANNEL || expected == TAPERED || expected == BETWEEN {
            let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
            let b = add_line(&mut document, [0.0, 2.0, 0.0], [10.0, 2.0, 0.0]);
            let mut controller = Controller::new(document, Limits::default()).expect("controller");
            controller.select_objects(&[a, b]).expect("select");
            controller
                .submit(name)
                .expect("command name opens the builder");
            assert_eq!(
                controller
                    .gem_cluster_session()
                    .map(|session| session.tool.command()),
                Some(expected)
            );
            controller.gem_cluster_cancel();
        } else {
            let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
            let mut controller = Controller::new(document, Limits::default()).expect("controller");
            controller.select_objects(&[center]).expect("select");
            controller
                .submit(name)
                .expect("command name opens the builder");
            assert_eq!(
                controller
                    .gem_cluster_session()
                    .map(|session| session.tool.command()),
                Some(expected)
            );
            controller.gem_cluster_cancel();
        }
    }
    assert_eq!(lamynus_app::session::gem_cluster::command_name("BuilderOrientToGem"), Some(lamynus_app::session::gem_cluster::ORIENT));
}

#[test]
fn a_bad_selection_is_refused_explicitly() {
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let gem = add_gem(&mut document, [0., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.dispatch(HALO, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_cluster_pick_center(a).is_err(), "a curve is not a center gem");
    controller.gem_cluster_cancel();
    controller.select_objects(&[a]).expect("select");
    controller.dispatch(CHANNEL, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_cluster_pick_curve(a).is_err(), "duplicate curve");
    assert!(controller.gem_cluster_pick_curve(gem).is_err(), "a gem is not a curve");
    let _ = gem_ids(&controller);
}

#[test]
fn cluster_degree_tilts_outward_tapered_bridges_and_between_steps_by_diameter() {
    // 1. Cluster Degree tilts accent table normals radially outward (not spinning about Z).
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(CLUSTER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Degree=30 Count=8").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.accents.len(), 8);
    for accent in &session.accents {
        let pos = accent.placement.point([0.0, 0.0, 0.0]).unwrap();
        let radial_len = pos[0].hypot(pos[1]);
        let radial = [pos[0] / radial_len, pos[1] / radial_len, 0.0];
        let z_axis = accent.basis()[2];
        let dot_radial = radial[0] * z_axis[0] + radial[1] * z_axis[1];
        assert!(
            (dot_radial - 30.0_f64.to_radians().sin()).abs() < 1e-6,
            "expected outward radial tilt sin(30deg), got {dot_radial}"
        );
        assert!((z_axis[2] - 30.0_f64.to_radians().cos()).abs() < 1e-6);
    }
    controller.gem_cluster_cancel();

    // 2. Tapered Baguette Between Two Curves bridges directly across from pa (Curve A) to pb (Curve B).
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = add_line(&mut document, [0.0, 4.0, 0.0], [10.0, 4.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(TAPERED, InvocationOrigin::Cmd).unwrap();
    controller.submit("PointA=0.5 PointB=0.5 WidthBottom=2.0 WidthTop=1.0").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.accents.len(), 1);
    let stone = &session.accents[0];
    let center = stone.placement.point([0.0, 0.0, 0.0]).unwrap();
    assert!((center[0] - 5.0).abs() < 1e-6);
    assert!((center[1] - 2.0).abs() < 1e-6);
    assert!((stone.spec.length_mm - 4.0).abs() < 1e-5, "bridges 4 mm gap");
    let x_axis = stone.basis()[0];
    assert!(x_axis[1].abs() > 0.999, "length axis crosses between curves: {x_axis:?}");
    controller.gem_cluster_cancel();

    // 3. Gems Between 2 Curves steps by actual graduated diameters without overlap + supports Mode=/GemTop=.
    let mut document = base_document();
    let a = add_line(&mut document, [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    let b = add_line(&mut document, [0.0, 1.5, 0.0], [20.0, 4.5, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(BETWEEN, InvocationOrigin::Cmd).unwrap();
    controller.submit("Spacing=0.2 Mode=Spacing GemTop=On").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert!(session.accents.len() >= 4, "got {} stones", session.accents.len());
    for pair in session.accents.windows(2) {
        let p0 = pair[0].placement.point([0.0, 0.0, 0.0]).unwrap();
        let p1 = pair[1].placement.point([0.0, 0.0, 0.0]).unwrap();
        let dist = (p1[0] - p0[0]).hypot(p1[1] - p0[1]).hypot(p1[2] - p0[2]);
        let min_clear = 0.5 * (pair[0].spec.length_mm + pair[1].spec.length_mm) + 0.15;
        assert!(
            dist >= min_clear,
            "adjacent graduated stones overlapped: dist={dist:.3} < min={min_clear:.3}"
        );
    }
    let first_z = session.accents[0].placement.point([0.0, 0.0, 0.0]).unwrap()[2];
    assert!(first_z < -0.05, "GemTop=On lowers girdle below curve plane, got z={first_z}");
    controller.submit("Mode=Shape").unwrap();
    let shaped = controller.gem_cluster_session().unwrap();
    assert!(shaped.accents.len() >= 4);
    controller.gem_cluster_cancel();
}

#[test]
fn halo_and_cluster_generate_real_metal_and_prongs_atomically() {
    // 1. Halo builds both rail & prongs by default, records metal_objects, and cleans up on Undo.
    let mut document = base_document();
    let center = add_gem(&mut document, [0.0, 0.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(HALO, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.metal_previews.len(), 2, "Halo Rail + Halo Prongs");
    controller.submit("").unwrap();
    let feature = controller.cluster_feature(center).unwrap().unwrap();
    assert_eq!(feature.metal_objects.len(), 2);
    for id in &feature.metal_objects {
        assert!(controller.document().entities.contains_key(id));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);

    // 2. Cluster Step 2 (Under Bezels) & Step 3 (Prongs) generate real meshes + atomic Undo.
    controller.select_objects(&[center]).unwrap();
    controller.dispatch(CLUSTER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Count=8 UnderBezels=On Prongs=On").unwrap();
    let session = controller.gem_cluster_session().unwrap();
    assert_eq!(session.accents.len(), 8);
    assert_eq!(session.metal_previews.len(), 2, "Under Bezels + Prongs");
    controller.submit("").unwrap();
    let feature = controller.cluster_feature(center).unwrap().unwrap();
    assert_eq!(feature.metal_objects.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn cluster_under_bezel_graphic_picker_changes_committed_section() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let center = add_gem(&mut document, [0.; 3]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[center]).unwrap();
    app.controller.dispatch(CLUSTER, InvocationOrigin::Menu).unwrap();
    app.controller.submit("Count=4 BRep=Off UnderBezels=On").unwrap();
    let ctx = egui::Context::default();
    for _ in 0..4 { cluster_test_frame(&ctx, &mut app, vec![]); }
    cluster_click(&ctx, &mut app, "2. Bezels");
    cluster_click(&ctx, &mut app, "Circle");
    cluster_click(&ctx, &mut app, "Chamfer");
    let first = app.controller.gem_cluster_session().unwrap().metal_previews[0].1.clone();
    cluster_click(&ctx, &mut app, "Chamfer");
    cluster_click(&ctx, &mut app, "Step");
    let session = app.controller.gem_cluster_session().unwrap();
    let LayoutKind::Cluster(params) = &session.kind else { panic!("cluster") };
    assert_eq!(params.bezel_section.as_ref().unwrap().profile, "Step");
    assert_ne!(session.metal_previews[0].1, first);
    app.controller.submit("EdgeProfile=Step BezelHeightPercent=65 BezelDiameterPercent=80 GirdleDistance=0.2").unwrap();
    let preview = app.controller.gem_cluster_session().unwrap().metal_previews[0].1.clone();
    app.controller.submit("").unwrap();
    let feature = app.controller.cluster_feature(center).unwrap().unwrap();
    assert_eq!(feature.metal_objects.len(), 1);
    assert_eq!(app.controller.document().entities[&feature.metal_objects[0]].geometry, Geometry::Mesh(preview));
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
    app.controller.redo().unwrap();
    assert_eq!(app.controller.cluster_feature(center).unwrap().unwrap(), feature);
}

fn cluster_test_frame(ctx: &eframe::egui::Context, app: &mut lamynus_app::ui::MatrixApp,
    events: Vec<eframe::egui::Event>) -> eframe::egui::FullOutput {
    use eframe::egui;
    let mut out = ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 900.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    out.textures_delta.clear();
    out
}

fn cluster_click(ctx: &eframe::egui::Context, app: &mut lamynus_app::ui::MatrixApp, label: &str) {
    use eframe::egui;
    let output = cluster_test_frame(ctx, app, vec![]);
    let pos = output.shapes.iter().rev().find_map(|shape| match &shape.shape {
        egui::Shape::Text(text) if text.galley.job.text == label &&
            shape.clip_rect.contains(text.visual_bounding_rect().center()) =>
                Some(text.visual_bounding_rect().center()),
        _ => None,
     }).unwrap_or_else(|| {
        let labels: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if shape.clip_rect.contains(text.visual_bounding_rect().center()) =>
                Some(text.galley.job.text.as_str()),
            _ => None,
        }).collect();
        panic!("missing {label}, stage {:?}, labels {labels:?}", app.controller.gem_cluster_session().map(|s| s.cluster_step))
    });
    for pressed in [true, false] {
        cluster_test_frame(ctx, app, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
        }]);
    }
    cluster_test_frame(ctx, app, vec![]);
}

#[test]
fn cluster_stage_buttons_publish_select_and_undo_only_their_own_objects() {
    use lamynus_app::ui::MatrixApp;
    let mut doc = base_document();
    let center = add_gem(&mut doc, [5., 3., 1.]);
    let unrelated = add_line(&mut doc, [-9., 2., 1.], [-8., 3., 1.]);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[center]).unwrap();
    app.controller.dispatch(CLUSTER, InvocationOrigin::Menu).unwrap();
    app.controller.submit("Count=4 BRep=Off").unwrap();
    let ctx = eframe::egui::Context::default();
    for _ in 0..4 { cluster_test_frame(&ctx, &mut app, vec![]); }
    cluster_click(&ctx, &mut app, "Add Gems");
    let edge = app.controller.cluster_feature(center).unwrap().unwrap();
    let profile = edge.edge_profile_object.unwrap();
    let Geometry::Curve(curve) = &app.controller.document().entities[&profile].geometry else { panic!("edge profile"); };
    let first = lamynus_core::curve_ops::point_at(curve, 0., &Limits::default()).unwrap();
    assert_eq!(first, lamynus_core::curve_ops::point_at(curve, 1., &Limits::default()).unwrap());
    assert!((first[2] - 1.).abs() < 1e-8);
    assert_eq!(edge.accents.len(), 4);
    cluster_click(&ctx, &mut app, "Select");
    let stones: Vec<_> = edge.accents.iter().map(|id| id.object()).collect();
    assert_eq!(app.controller.selected_ordered(), stones.iter().copied().chain([profile]).collect::<Vec<_>>());
    let unchanged: Vec<_> = stones.iter().chain([&profile]).map(|id| app.controller.document().stamp(*id).unwrap()).collect();
    cluster_click(&ctx, &mut app, "Next");
    cluster_click(&ctx, &mut app, "Add Bezels");
    let with_bezels = app.controller.cluster_feature(center).unwrap().unwrap();
    assert_eq!(with_bezels.metal_objects.len(), 4);
    cluster_click(&ctx, &mut app, "Select");
    assert_eq!(app.controller.selected_ordered(), with_bezels.metal_objects);
    cluster_click(&ctx, &mut app, "Next");
    cluster_click(&ctx, &mut app, "Add Prongs");
    let all = app.controller.cluster_feature(center).unwrap().unwrap();
    assert_eq!(&all.metal_objects[..4], &with_bezels.metal_objects);
    let prongs = app.controller.document().stamp(all.metal_objects[4]).unwrap();
    cluster_click(&ctx, &mut app, "Back");
    cluster_click(&ctx, &mut app, "Undo");
    assert_eq!(app.controller.cluster_feature(center).unwrap().unwrap().metal_objects, vec![prongs.object]);
    for stamp in &unchanged { app.controller.document().resolve(stamp).unwrap(); }
    assert!(with_bezels.metal_objects.iter().all(|id| !app.controller.document().entities.contains_key(id)));
    cluster_click(&ctx, &mut app, "Done");
    assert!(app.controller.gem_cluster_session().is_none());
    app.controller.undo().unwrap();
    assert_eq!(app.controller.cluster_feature(center).unwrap().unwrap(), all);
    app.controller.redo().unwrap();
    let path = std::env::temp_dir().join(format!("cluster-stages-{}.lamx", ObjectId::new()));
    app.controller.save_archive_for_batch(&path).unwrap();
    let mut reopen = Controller::from_file(&path, Limits::default()).unwrap();
    std::fs::remove_file(&path).unwrap();
    reopen.select_objects(&[center]).unwrap();
    reopen.dispatch(CLUSTER, InvocationOrigin::Cmd).unwrap();
    reopen.submit("SelectStage").unwrap();
    assert!(reopen.selected_ordered().contains(&profile));
    reopen.submit("UndoStage").unwrap();
    let left = reopen.cluster_feature(center).unwrap().unwrap();
    assert!(left.accents.is_empty() && left.edge_profile_object.is_none());
    assert_eq!(left.metal_objects, vec![prongs.object]);
    for id in [center, unrelated, prongs.object] { assert!(reopen.document().entities.contains_key(&id)); }
    reopen.submit("").unwrap();
    assert_eq!(reopen.document().entities.len(), 3);
}
