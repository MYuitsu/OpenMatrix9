// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for the halo, cluster and baguette builders (`OM9-L2-04-11`).
//!
//! The typed layout math lives in `crates/om9-core/src/gem_cluster.rs`; this file drives the same
//! command surface the icons and the command line use and proves the session wiring: preview,
//! one-transaction Apply, Undo/Redo, child id stability on edit, channel creation, orient and the
//! explicit refusals.

use std::collections::BTreeSet;

use om9_app::session::{
    Controller, InvocationOrigin,
    gem_cluster::{BETWEEN, CHANNEL, CLUSTER, HALO, LayoutKind, ORIENT, TAPERED},
};
use om9_core::{
    budget::Limits,
    gem::{GemId, GemRecord, GemSpec, build_mesh, gem_record_in},
    gem_cluster::ClusterKind,
    geometry::{Curve, Geometry, Mesh, Point3, Transform},
    identity::ObjectId,
    model::{Document, Entity, GEM_EXTENSION_SLOT},
};

fn base_document() -> Document {
    let mut document = Document::new("halo");
    let gem = om9_core::model::Layer::preset(om9_core::layers::PresetSlot::new(5).unwrap());
    let curve = om9_core::model::Layer::preset(om9_core::layers::PresetSlot::new(1).unwrap());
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
        let om9_app::session::gem_cluster::LayoutKind::Channel(params) = &controller.gem_cluster_session().unwrap().kind else { panic!("channel") };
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
    let om9_app::session::gem_cluster::LayoutKind::Channel(params) = &session.kind else { panic!("channel") };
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
        om9_core::gem_cluster::CLUSTER_EXTENSION_SLOT.to_owned(), feature.to_extension().unwrap());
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
    assert_eq!(migrated.channel_builder, Some(om9_core::gem_cluster::ChannelBuilder::Channel));
    assert_eq!(migrated.accents, ids);
    let path = std::env::temp_dir().join(format!("om9-channel-migration-{}.om9", ObjectId::new()));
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
    use om9_app::ui::MatrixApp;
    use om9_scene::{camera::Viewport, workspace::ViewId};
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
fn halo_and_cluster_pick_center_through_the_viewport() {
    use eframe::egui;
    use om9_app::ui::MatrixApp;
    use om9_scene::{camera::Viewport, workspace::ViewId};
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
    use om9_core::gem::GemInstance;
    use om9_core::gem_cluster::{OrientOptions, orient_to_gem};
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
    use om9_app::ui::MatrixApp;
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
    use om9_app::ui::MatrixApp;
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
    use om9_core::gem::GemInstance;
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
    use om9_app::session::gem_cluster::OrientPick;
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
    use om9_app::ui::MatrixApp;
    use om9_scene::{camera::Viewport, workspace::ViewId};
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
    let section = om9_app::dock_layout::SectionId::Tool(om9_app::tool_panel::ToolPanel::Cluster(
        om9_app::session::gem_cluster::ClusterTool::Orient));
    assert!(app.dock_menu_section(section, om9_app::dock_layout::DockSide::Right));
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
    use om9_app::ui::MatrixApp;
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
    use om9_app::ui::MatrixApp;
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
    let path = Temp(std::env::temp_dir().join(format!("om9-orient-brep-{}.om9", ObjectId::new())));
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
    controller.capture_brep_save_sources(om9_core::budget::Usage::default()).unwrap();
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
    use om9_app::ui::MatrixApp;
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
    assert_eq!(om9_app::session::gem_cluster::command_name("BuilderOrientToGem"), Some(om9_app::session::gem_cluster::ORIENT));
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
