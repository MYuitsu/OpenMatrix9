// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for gems on curves and surfaces (`LAMYNUS-L2-04-10`).
//!
//! Every test drives the same command surface the palette icons and the command line use. The
//! geometry oracle lives in `crates/lamynus-core/tests/gem_placement.rs`; this file proves the
//! session wiring: preview without an object, one-transaction Apply, Undo/Redo, Cancel without a
//! phantom, follow conflicts, flow/splop retargeting, profile/guide insertion and the persisted
//! `lamynus.gem.placement` link.

use std::collections::BTreeSet;

use lamynus_app::session::{
    Controller, InvocationOrigin,
    gem_placement::{
        COUNT_ON_CURVE, FLOW, FOLLOW, REFRESH_LINKS, GUIDES, LIST_ON_CURVE, ON_CURVE, ON_CURVE_ADVANCED,
        ON_CURVE_MULTI, ON_SURFACE, PROFILE, SPLOP, EDIT_CURVE_ROW, command_name,
    },
};
use lamynus_core::{
    budget::Limits,
    gem::{GemCut, GemId, GemRecord, GemShape, GemSpec, build_mesh, gem_record},
    gem_placement::{PlacementLink, PlacementSource},
    geometry::{Curve, Geometry, NurbsSurface, Transform},
    identity::ObjectId,
    model::{Document, Entity, GEM_EXTENSION_SLOT, GEM_PLACEMENT_EXTENSION_SLOT},
};

fn controller_with(entities: Vec<Entity>) -> Controller {
    let mut document = Document::with_template_tolerance("placement");
    for entity in entities {
        document.entities.insert(entity.id, entity);
    }
    Controller::new(document, Limits::default()).expect("controller")
}

#[test]
fn gem_follow_aligns_unlinked_gems_with_preview_and_single_undo() {
    let spec = GemSpec::round(2., 1.3).unwrap();
    let gems: Vec<_> = [6.,0.,3.].into_iter().map(|x| {
        let mut entity = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        entity.placement = Transform::translation([x,0.,0.]);
        entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec.clone()).as_extension().unwrap());
        entity
    }).collect();
    let ids: Vec<_> = gems.iter().map(|gem| gem.id).collect();
    let mut controller = controller_with(gems);
    controller.select_objects(&ids).unwrap();
    controller.submit("_gvGemFollow _NorthAxis=_YPositive").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 3);
    assert!(controller.gem_placement_session().unwrap().preview_stations().all(|s| s.transform.0[0][1] > 0.999));
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
    controller.submit("Z").unwrap();
    assert!(controller.gem_placement_session().unwrap().preview_stations().all(|s| s.transform.0[0][1] < -0.999));
    controller.submit("").unwrap();
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][1] < -0.999));
    assert!(ids.iter().all(|id| !controller.document().entities[id].extensions.contains_key(GEM_PLACEMENT_EXTENSION_SLOT)));
    controller.undo().unwrap();
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
    controller.dispatch(FOLLOW, InvocationOrigin::Menu).unwrap();
    controller.gem_placement_cancel();
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
    controller.select_objects(&ids).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::F6).unwrap();
    controller.delete_objects(&[ids[0]]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(ids[1..].iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
}

#[test]
fn gem_follow_can_pick_stones_after_opening() {
    let spec = GemSpec::round(2., 1.3).unwrap();
    let gems: Vec<_> = [0.,4.,8.].into_iter().map(|x| {
        let mut entity = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        entity.placement = Transform::translation([x,0.,0.]);
        entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec.clone()).as_extension().unwrap());
        entity
    }).collect();
    let ids: Vec<_> = gems.iter().map(|gem| gem.id).collect();
    let mut controller = controller_with(gems);
    controller.submit("_gvGemFollow").unwrap();
    controller.gem_placement_pick_target(ids[0]).unwrap();
    assert!(controller.submit("").is_err());
    controller.gem_placement_pick_target(ids[1]).unwrap();
    controller.gem_placement_pick_target(ids[2]).unwrap();
    controller.gem_placement_pick_target(ids[2]).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 2);
    controller.gem_placement_pick_target(ids[2]).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 3);
    controller.submit("").unwrap(); // Finish selecting; do not commit yet.
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
    controller.submit("NorthAxis=XNegative").unwrap();
    controller.submit("").unwrap();
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] < -0.999));
    controller.undo().unwrap();
    assert!(ids.iter().all(|id| controller.document().entities[id].placement.0[0][0] == 1.));
}

#[test]
fn gem_follow_replays_each_selected_curve_row_independently() {
    let paths = [line("first", [0., 0., 0.], [24., 0., 0.]),
                 line("second", [0., 10., 0.], [24., 10., 0.])];
    let mut controller = controller_with(paths.to_vec());
    let mut rows = Vec::new();
    for (path, roll) in paths.iter().zip(["Roll=15", "Roll=35"]) {
        let previous: BTreeSet<_> = gem_ids(&controller).into_iter().collect();
        controller.select_objects(&[path.id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.submit(roll).unwrap();
        controller.submit("").unwrap();
        rows.push(gem_ids(&controller).into_iter().filter(|id| !previous.contains(id)).collect::<Vec<_>>());
    }
    let all: Vec<_> = rows.iter().flatten().copied().collect();
    controller.select_objects(&all).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    let expected: Vec<_> = all.iter().map(|id| controller.document().entities[id].placement).collect();
    for row in &rows {
        controller.select_objects(&[row[0]]).unwrap();
        controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
        controller.submit("").unwrap();
    }
    for (id, expected) in all.iter().zip(expected) {
        let actual = controller.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j] - expected.0[i][j]).abs() < 1e-7); } }
    }
}

#[test]
fn curve_prong_dimensions_update_preview_and_survive_row_edit() {
    let curve = line("row", [0., 0., 0.], [20., 0., 0.]);
    let id = curve.id;
    let mut controller = controller_with(vec![curve]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let before = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!before.is_empty());
    controller.submit("ProngDiameter=1.4").unwrap();
    controller.submit("ProngHeight=1.5").unwrap();
    controller.submit("ProngDrop=0.3").unwrap();
    let preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(preview, before);
    assert!(controller.submit("ProngHeight=-1").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    controller.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn curve_prong_parameters_survive_save_reopen_and_edit_undo() {
    let path = line("row", [0., 0., 0.], [20., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["ShowProngs=On", "ProngDiameter=1.4", "ProngHeight=1.5", "ProngDrop=0.3", "ProngMode=4 Prongs 45 Degrees"] {
        controller.submit(option).unwrap();
    }
    let expected = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(controller.submit("ProngMode=unknown style").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, expected);
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let file = std::env::temp_dir().join(format!("lamynus-prong-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    let mut reopened = reopened.unwrap();
    let before = reopened.document().entities.clone();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
    reopened.submit("ProngDiameter=1.7").unwrap();
    let edited = reopened.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(edited, expected);
    reopened.submit("").unwrap();
    assert_ne!(reopened.document().entities, before);
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities, before);
    reopened.redo().unwrap();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, edited);
}

#[test]
fn tapered_curve_prong_settings_control_preview_and_reopen_for_edit() {
    let path = line("tapered row", [0., 0., 0.], [40., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["StartSize=4", "TaperGems=On", "EndSize=2", "ShowProngs=On", "ProngDiameter=1.4"] {
        controller.submit(option).unwrap();
    }
    let before = controller.gem_placement_session().unwrap().curve_prongs.clone();
    for option in ["ProngSmallDiameter=0.6", "ProngSmallHeight=1.3", "ProngNudge=0.2", "ProngFillet=0.2", "ProngTaper=0.1", "ProngRotate=10"] {
        controller.submit(option).unwrap();
    }
    let preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(preview, before);
    controller.submit("ProngBlend=Off").unwrap();
    let legacy_preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(legacy_preview, preview);
    controller.submit("ProngBlend=On").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    assert!(controller.submit("ProngSmallDiameter=3").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let mut old_document = controller.document().clone();
    for entity in old_document.entities.values_mut() {
        if let Some(extension) = entity.extensions.get_mut(lamynus_core::model::GEM_CURVE_ROW_SLOT) {
            let mut recipe: serde_json::Value = serde_json::from_str(&extension.payload).unwrap();
            recipe["options"].as_object_mut().unwrap().remove("prong_blend");
            extension.payload = serde_json::to_string(&recipe).unwrap();
        }
    }
    let mut old = Controller::new(old_document, Limits::default()).unwrap();
    old.select_objects(&[gem]).unwrap();
    old.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(old.gem_placement_session().unwrap().curve_prongs, legacy_preview);
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
}

#[test]
fn curve_prong_style_thumbnail_is_clickable() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::gem_placement::GemPlacementTool,
        tool_panel::ToolPanel, ui::MatrixApp};
    let path = line("row", [0., 0., 0.], [20., 0., 0.]);
    let id = path.id;
    let mut document = Document::with_template_tolerance("prong style picture");
    document.entities.insert(id, path);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("ShowProngs=On").unwrap();
    let original = app.controller.gem_placement_session().unwrap().curve_prongs.clone();
    let ctx = egui::Context::default();
    let input = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1500., 1050.))), focused: true, events, ..Default::default() };
    for _ in 0..4 { let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui)); out.textures_delta.clear(); }
    let section = SectionId::Tool(ToolPanel::Placement(GemPlacementTool::OnCurve));
    assert!(app.dock_menu_section(section, DockSide::Right));
    assert!(app.float_menu_section(section, FloatRect { x: 400., y: 100., width: 450., height: 850. }));
    for _ in 0..4 { let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui)); out.textures_delta.clear(); }
    let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let combo = out.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "2 Shared Prongs" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("current prong style");
    out.textures_delta.clear();
    let click = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut out = ctx.run_ui(input(vec![egui::Event::PointerMoved(combo), click(combo, true)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![click(combo, false)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let image = out.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "1 Shared Prongs" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(-40., 5.)),
        _ => None,
    }).expect("first prong style image");
    out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![egui::Event::PointerMoved(image), click(image, true)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![click(image, false)]), |ui| app.show(ui)); out.textures_delta.clear();
    assert_ne!(app.controller.gem_placement_session().unwrap().curve_prongs, original);
    let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    assert!(out.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text == "1 Shared Prongs" && item.clip_rect.contains(text.pos))));
    out.textures_delta.clear();
}

#[test]
fn curve_row_edit_rejects_inconsistent_member_recipes() {
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let mut extra = controller.document().entities[&gems[0]].clone();
    extra.id = ObjectId::new();
    let slot = lamynus_core::model::GEM_CURVE_ROW_SLOT;
    let extension = extra.extensions.get_mut(slot).unwrap();
    let mut recipe: serde_json::Value = serde_json::from_str(&extension.payload).unwrap();
    recipe["index"] = serde_json::json!(999);
    recipe["roll"] = serde_json::json!(47.0);
    extension.payload = serde_json::to_string(&recipe).unwrap();
    controller.insert_jobbag_entities(vec![extra]).unwrap();
    controller.select_objects(&[gems[0]]).unwrap();
    assert!(controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).is_err());
    assert!(controller.gem_placement_session().is_none());
}

#[test]
fn curve_row_edit_rejects_a_member_added_after_preview() {
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    controller.select_objects(&[gems[0]]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    let mut extra = controller.document().entities[&gems[0]].clone();
    extra.id = ObjectId::new();
    let extra_id = extra.id;
    controller.insert_jobbag_entities(vec![extra]).unwrap();
    let before: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    assert!(controller.submit("").is_err());
    assert!(controller.document().entities.contains_key(&extra_id));
    for (id, placement) in gems.iter().zip(before) {
        assert_eq!(controller.document().entities[id].placement, placement);
    }
    assert!(controller.gem_placement_session().is_some());
}

#[test]
fn gem_follow_basic_curve_row_keeps_per_stone_orientation_after_reopen_and_edit() {
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert!(gems.len() >= 3);
    let original: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    controller.select_objects(&gems[..2]).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    let aligned: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    assert_ne!(aligned[0], original[0]);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gems[0]].placement, original[0]);
    controller.redo().unwrap();
    let filename = std::env::temp_dir().join(format!("lamynus-follow-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut controller = reopened.unwrap();
    controller.select_objects(&[gems[0]]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in gems.iter().zip(&aligned) {
        let actual = controller.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j] - expected.0[i][j]).abs() < 1e-7); } }
    }
    controller.undo().unwrap();
    for (id, expected) in gems.iter().zip(&aligned) { assert_eq!(controller.document().entities[id].placement, *expected); }
    controller.select_objects(&[gems[0]]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in gems.iter().zip(&aligned) {
        let actual = controller.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j] - expected.0[i][j]).abs() < 1e-7); } }
    }
    controller.select_objects(&[gems[0]]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    controller.submit("End=60%").unwrap();
    controller.submit("").unwrap();
    for (id, expected) in gems.iter().zip(&aligned) {
        if let Some(entity) = controller.document().entities.get(id) {
            for i in 0..3 { for j in 0..3 { assert!((entity.placement.0[i][j] - expected.0[i][j]).abs() < 1e-7); } }
        }
    }
    controller.undo().unwrap();
    assert!(gems.iter().all(|id| controller.document().entities.contains_key(id)));
}

#[test]
fn gem_follow_does_not_rewrite_divergent_curve_row_recipe() {
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let mut controller = controller_with(vec![path.clone()]);
    controller.select_objects(&[path.id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    controller.select_objects(&[gems[0]]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    let slot = lamynus_core::model::GEM_CURVE_ROW_SLOT;
    let before = controller.document().entities[&gems[0]].extensions[slot].clone();
    controller.select_objects(&gems[..2]).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&gems[0]].extensions[slot], before);
}

#[test]
fn gem_follow_synchronizes_matching_curve_links_across_reopen_and_refresh() {
    let path = line("row", [0.,0.,0.], [40.,0.,0.]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Position=10", "Count=3", "Tilt=20", "Roll=25"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let original: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    let aligned: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    assert!(gems.iter().all(|id| (link(&controller, *id).spin_deg.unwrap() - 25.).abs() > 1.));
    controller.undo().unwrap();
    for (id, expected) in gems.iter().zip(&original) { assert_eq!(controller.document().entities[id].placement, *expected); }
    assert!(gems.iter().all(|id| (link(&controller, *id).spin_deg.unwrap() - 25.).abs() < 1e-9));
    controller.redo().unwrap();
    let filename = std::env::temp_dir().join(format!("lamynus-follow-link-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&gems).unwrap();
    reopened.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    reopened.submit("").unwrap();
    for (id, expected) in gems.iter().zip(&aligned) {
        let actual = reopened.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j]-expected.0[i][j]).abs() < 1e-7); } }
    }
}

#[test]
fn gem_follow_preserves_a_divergent_curve_link() {
    let path = line("row", [0.,0.,0.], [40.,0.,0.]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Position=10", "Count=3"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let old_link = link(&controller, gems[0]);
    controller.select_objects(&[gems[0]]).unwrap();
    controller.numeric_move([0.,1.,0.]).unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    assert_eq!(link(&controller, gems[0]), old_link);
    assert!(gems[1..].iter().any(|id| link(&controller, *id).spin_deg.unwrap().abs() > 1.));
}

#[test]
fn gem_follow_synchronizes_surface_rotation_and_flip_in_saved_links() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.select_objects(&[surface_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    for option in ["Grid=2", "Angle=25", "VerticalOffset=0.5", "Flip=On"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    controller.select_objects(&gems).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    let updated: Vec<_> = gems.iter().map(|id| link(&controller, *id)).collect();
    assert!(updated.iter().all(|link| link.surface_flipped && link.surface_rotation_deg.is_some()));
    assert!(updated.iter().any(|link| (link.surface_rotation_deg.unwrap() - 25.).abs() > 1.));
    let Geometry::Surface(surface) = &controller.document().entities[&surface_id].geometry else { unreachable!() };
    for (id, saved) in gems.iter().zip(&updated) {
        let uv = saved.uv.unwrap();
        let derivatives = lamynus_core::surface_kernel::derivatives(surface, uv[0], uv[1], &Limits::default()).unwrap();
        let normal = lamynus_core::surface_kernel::normal(surface, uv[0], uv[1], &Limits::default()).unwrap();
        let rebuilt = lamynus_core::gem_placement::station_on_surface_frame(derivatives.point, derivatives.du, normal,
            uv, &record(&controller, *id).spec, saved.z_offset_mm, saved.surface_rotation_deg.unwrap(), saved.surface_flipped).unwrap();
        let actual = controller.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j] - rebuilt.transform.0[i][j]).abs() < 1e-7); } }
    }
    controller.undo().unwrap();
    assert!(gems.iter().all(|id| link(&controller, *id).surface_rotation_deg == Some(25.)));
    controller.redo().unwrap();
    let filename = std::env::temp_dir().join(format!("lamynus-follow-surface-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let reopened = reopened.unwrap();
    for (id, expected) in gems.iter().zip(updated) { assert_eq!(link(&reopened, *id), expected); }
}

#[test]
fn refresh_surface_links_tracks_uv_rotation_flip_and_undo() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.select_objects(&[surface_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    for option in ["Grid=1", "Angle=25", "VerticalOffset=0.5", "Flip=On"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let original = controller.document().entities[&gem].placement;
    let original_link = link(&controller, gem);
    controller.select_objects(&[surface_id]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.numeric_rotate(lamynus_core::gumball::Axis::X, 30.).unwrap();
    let surface_placement = controller.document().entities[&surface_id].placement;
    let expected = surface_placement.compose(original).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap().transform;
    for i in 0..3 { for j in 0..4 { assert!((preview.0[i][j] - expected.0[i][j]).abs() < 1e-7); } }
    assert_eq!(controller.document().entities[&gem].placement, original);
    controller.submit("").unwrap();
    let applied = controller.document().entities[&gem].placement;
    for i in 0..3 { for j in 0..4 { assert!((applied.0[i][j] - expected.0[i][j]).abs() < 1e-7); } }
    let updated_link = link(&controller, gem);
    assert_eq!(updated_link.uv, original_link.uv);
    assert_eq!(updated_link.surface_rotation_deg, Some(25.));
    assert!(updated_link.surface_flipped);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem].placement, original);
    assert_eq!(link(&controller, gem), original_link);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&gem].placement, applied);
}

#[test]
fn refresh_surface_links_refuses_a_source_changed_after_preview() {
    let surface = plane("surface", 0.);
    let surface_id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.select_objects(&[surface_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Grid=1").unwrap();
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[surface_id]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    let before = controller.document().clone();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document(), &before);
}

#[test]
fn refresh_upgrades_legacy_surface_frame_only_when_source_and_pose_match() {
    let surface = plane("legacy surface", 5.);
    let source = surface.id;
    let Geometry::Surface(geometry) = &surface.geometry else { unreachable!() };
    let uv = [0.3, 0.4];
    let derivatives = lamynus_core::surface_kernel::derivatives(geometry, uv[0], uv[1], &Limits::default()).unwrap();
    let normal = lamynus_core::surface_kernel::normal(geometry, uv[0], uv[1], &Limits::default()).unwrap();
    let spec = GemSpec::round(2., 1.3).unwrap();
    let station = lamynus_core::gem_placement::station_on_surface_frame(derivatives.point, derivatives.du, normal,
        uv, &spec, 0.4, 37., true).unwrap();
    let mut gem = Entity::new("legacy gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = station.transform;
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let legacy = PlacementLink::new(GemId(id), PlacementSource::Surface { id: source }, 0., 0.,
        surface.geometry_revision, 2., 0.4).unwrap().with_uv(uv).unwrap();
    gem.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), legacy.to_extension().unwrap());
    let mut document = Document::with_template_tolerance("legacy surface link");
    for entity in [surface, gem] { document.entities.insert(entity.id, entity); }
    let mut changed_source = Controller::new(document.clone(), Limits::default()).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let upgraded = link(&controller, id);
    assert!(upgraded.surface_flipped);
    assert!((upgraded.surface_rotation_deg.unwrap() - 37.).abs() < 1e-7);
    controller.undo().unwrap();
    assert_eq!(link(&controller, id), legacy);

    changed_source.select_objects(&[source]).unwrap();
    changed_source.numeric_move([0., 0., 2.]).unwrap();
    changed_source.select_objects(&[id]).unwrap();
    changed_source.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(changed_source.gem_placement_session().unwrap().preview_count(), 0);
    assert!(!changed_source.gem_placement_session().unwrap().conflicts.is_empty());
    changed_source.submit("").unwrap();
    assert_eq!(changed_source.document().entities[&id].placement, station.transform);
    assert_eq!(link(&changed_source, id).state, lamynus_core::gem_placement::LinkState::Conflict);
}

#[cfg(feature = "occt-brep")]
#[test]
fn refresh_surface_brep_link_tracks_the_identified_face() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let mut controller = controller_with(vec![]);
    controller.solid_box_dimensions([5., 5., 0.], 10., 10., 10., lamynus_scene::camera::CPlane::world_xy()).unwrap();
    let source = *controller.document().entities.keys().next().unwrap();
    let camera = Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 15.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let screen = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface
        && candidate.root == Some(source) && (candidate.world[2] - 10.).abs() < 1e-7).unwrap();
    let face_source = hit.surface_source.as_ref().unwrap();
    let face = face_source.face.unwrap();
    let witness = face_source.face_witness.unwrap();
    controller.clear_selection();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_brep_face(source, face, witness, ray).unwrap();
    controller.submit("Angle=30").unwrap();
    controller.submit("VerticalOffset=0.4").unwrap();
    controller.gem_surface_click(ray, None).unwrap();
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let original = controller.document().entities[&gem].placement;
    controller.select_objects(&[source]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap().transform;
    assert!((preview.0[2][3] - original.0[2][3] - 2.).abs() < 1e-6);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&gem].placement, preview);
    assert_eq!(link(&controller, gem).surface_face, Some(face));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem].placement, original);
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn surface_brep_link_refreshes_after_save_and_reopen() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let first = Temp(std::env::temp_dir().join(format!("lamynus-surface-first-{}.lamx", ObjectId::new())));
    let second = Temp(std::env::temp_dir().join(format!("lamynus-surface-second-{}.lamx", ObjectId::new())));
    let mut controller = controller_with(vec![]);
    controller.solid_box_dimensions([5., 5., 0.], 10., 10., 10., lamynus_scene::camera::CPlane::world_xy()).unwrap();
    let source = *controller.document().entities.keys().next().unwrap();
    let camera = Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 15.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let screen = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface
        && candidate.root == Some(source) && (candidate.world[2] - 10.).abs() < 1e-7).unwrap();
    let face_source = hit.surface_source.as_ref().unwrap();
    let face = face_source.face.unwrap();
    let witness = face_source.face_witness.unwrap();
    controller.clear_selection();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_brep_face(source, face, witness, ray).unwrap();
    controller.submit("Angle=30").unwrap();
    controller.submit("VerticalOffset=0.4").unwrap();
    controller.gem_surface_click(ray, None).unwrap();
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let original = controller.document().entities[&gem].placement;
    let original_link = link(&controller, gem);
    controller.save_archive_for_batch(&first.0).unwrap();

    let mut reopened = Controller::from_file(&first.0, Limits::default()).unwrap();
    assert_eq!(link(&reopened, gem), original_link);
    reopened.select_objects(&[source]).unwrap();
    reopened.numeric_move([0., 0., 2.]).unwrap();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    let preview = reopened.gem_placement_session().unwrap().preview_stations().next().unwrap().transform;
    assert!((preview.0[2][3] - original.0[2][3] - 2.).abs() < 1e-6);
    reopened.submit("").unwrap();
    let updated = link(&reopened, gem);
    assert_eq!(updated.surface_face, Some(face));
    assert_eq!(updated.uv, original_link.uv);
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities[&gem].placement, original);
    reopened.redo().unwrap();
    assert_eq!(reopened.document().entities[&gem].placement, preview);
    reopened.save_archive_for_batch(&second.0).unwrap();
    let final_document = Controller::from_file(&second.0, Limits::default()).unwrap();
    assert_eq!(final_document.document().entities[&gem].placement, preview);
    assert_eq!(link(&final_document, gem), updated);
}

#[test]
fn gem_follow_preserves_compatible_gem_control_history() {
    use lamynus_app::session::gem_edits::{CONTROL, LOAD_STYLE, GemControlGuide, linked_setting_styles};
    use lamynus_core::{gem_placement::{GemControlDirection, GemControlRecipe, GemNorthAxis}, request::Value};
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gems = Vec::new();
    for x in [0., 6.] {
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.placement = Transform::translation([x, 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(gem.id)).as_extension().unwrap());
        gems.push(gem);
    }
    let ids = [gems[0].id, gems[1].id];
    let guide = Entity::new("culet point", Geometry::Point([0., 0., -10.]), None);
    let guide_id = guide.id;
    let mut controller = controller_with(gems.into_iter().chain([guide]).collect());
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let bezel = linked_setting_styles(&controller, GemId(ids[0])).unwrap()[0].objects[0];
    controller.select_objects(&ids).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::XPositive).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let local = lamynus_core::top11::inverse_affine(before[&ids[0]].placement).unwrap().compose(before[&bezel].placement).unwrap();
    controller.select_objects(&ids).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&bezel].placement,
        controller.document().entities[&ids[0]].placement.compose(local).unwrap());
    let owner = controller.document().history.owner(bezel).unwrap();
    assert_eq!(controller.document().history.recipes[&owner].command, lamynus_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND);
    for id in ids {
        let owner = controller.document().history.owner(id).unwrap();
        let recipe = &controller.document().history.recipes[&owner];
        let Some(Value::Text(text)) = recipe.parameters.get("control") else { panic!("control recipe") };
        let control: GemControlRecipe = serde_json::from_str(text).unwrap();
        let replayed = control.frame(controller.document(), id, controller.coordinator().limits()).unwrap();
        let actual = controller.document().entities[&id].placement;
        for i in 0..4 { for j in 0..4 { assert!((replayed.0[i][j] - actual.0[i][j]).abs() < 1e-8); } }
    }
    let after_follow = controller.document().entities.clone();
    let stamp = controller.document().stamp(guide_id).unwrap();
    controller.request_join_history_edit_worker(lamynus_core::transaction::TransactionRequest::new("move guide", vec![
        lamynus_core::transaction::Mutation::Placement { source: stamp, placement: Transform::translation([0., 2., 0.]) },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(controller.document().entities[&ids[0]].placement, after_follow[&ids[0]].placement);
    let expected = controller.document().entities[&ids[0]].placement.compose(local).unwrap();
    let actual = controller.document().entities[&bezel].placement;
    for i in 0..4 { for j in 0..4 { assert!((actual.0[i][j] - expected.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, after_follow);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn gem_follow_rotates_linked_bezel_scallop_and_head() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE};
    for name in ["Lamynus Round Bezel", "Lamynus Round Scallop", "Lamynus Round Head"] {
        let spec = GemSpec::round(4., 2.48).unwrap();
        let mut gems = Vec::new();
        for x in [0., 8.] {
            let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
            gem.placement = Transform::translation([x, 0., 0.]);
            gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(gem.id)).as_extension().unwrap());
            gems.push(gem);
        }
        let ids = [gems[0].id, gems[1].id];
        let mut controller = controller_with(gems);
        controller.select_objects(&[ids[0]]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_load_builtin_setting(name).unwrap();
        controller.gem_edits_apply().unwrap();
        let settings = linked_setting_styles(&controller, GemId(ids[0])).unwrap();
        let body = settings[0].objects[0];
        let before = controller.document().entities.clone();
        controller.select_objects(&ids).unwrap();
        controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
        controller.submit("z").unwrap();
        controller.submit("").unwrap();
        assert_ne!(controller.document().entities[&body].placement, before[&body].placement, "{name}");
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before, "{name}");
    }
}

#[test]
fn gem_follow_rotates_linked_prongs_and_undoes_together() {
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gems = Vec::new();
    for x in [0., 6.] {
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.placement = Transform::translation([x, 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(gem.id)).as_extension().unwrap());
        gems.push(gem);
    }
    let ids = [gems[0].id, gems[1].id];
    let row = GemRow::open(vec![GemStone::round(GemId(ids[0]).to_string(), [0.,0.,0.], 2., [0.,0.,1.]).unwrap(),
        GemStone::round(GemId(ids[1]).to_string(), [6.,0.,0.], 2., [0.,0.,1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default();
    params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let mut bodies = Vec::new();
    for site in prong::place_prongs(&row, &params).unwrap().into_iter().filter(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })) {
        let mut body = Entity::new("prong", Geometry::Mesh(prong::build_prong(&site, &params).unwrap()), None);
        body.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("follow-prongs", &site, &params).extension().unwrap());
        bodies.push(body);
    }
    assert!(!bodies.is_empty());
    let prong_id = bodies[0].id;
    let mut controller = controller_with(gems.into_iter().chain(bodies).collect());
    let before = controller.document().entities.clone();
    controller.select_objects(&ids).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    assert_ne!(controller.document().entities[&prong_id].placement, before[&prong_id].placement);
    assert_ne!(controller.document().entities[&ids[0]].placement, before[&ids[0]].placement);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(ids[0]).unwrap();
    controller.gem_placement_pick_target(ids[1]).unwrap();
    controller.submit("").unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    assert_ne!(controller.document().entities[&prong_id].placement, before[&prong_id].placement);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn gem_follow_panel_and_viewport_z_change_preview() {
    use lamynus_app::ui::MatrixApp;
    use eframe::egui;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut document = Document::with_template_tolerance("gem follow UI");
    let mut ids = Vec::new();
    for x in [0., 4., 8.] {
        let mut entity = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        entity.placement = Transform::translation([x,0.,0.]);
        entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec.clone()).as_extension().unwrap());
        ids.push(entity.id);
        document.entities.insert(entity.id, entity);
    }
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&ids).unwrap();
    app.controller.dispatch(FOLLOW, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut out = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        out.textures_delta.clear();
    };
    for _ in 0..8 { frame(&mut app, vec![]); }
    let press_z = |app: &mut MatrixApp| {
        let key = |pressed| egui::Event::Key { key: egui::Key::Z, physical_key: None,
            pressed, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(app, vec![key(true), egui::Event::Text("z".to_owned())]);
        frame(app, vec![key(false)]);
    };
    for _ in 0..4 { press_z(&mut app); }
    assert!(app.controller.gem_placement_session().unwrap().preview_stations().all(|s| s.transform.0[0][0] > 0.999),
        "four consecutive Z presses must restore the original orientation");
    press_z(&mut app);
    assert!(app.controller.gem_placement_session().unwrap().preview_stations().all(|s| s.transform.0[0][0] < -0.999));
    app.focus_command_editor();
    frame(&mut app, vec![]);
    assert!(ctx.memory(|m| m.has_focus(egui::Id::new("matrix-command-transcript"))));
    press_z(&mut app);
    assert!(app.controller.gem_placement_session().unwrap().preview_stations().all(|s| s.transform.0[0][0] < -0.999),
        "focused CMD input must not change the preview");
    assert_eq!(app.transcript.draft(), "z");
    assert!(ids.iter().all(|id| app.controller.document().entities[id].placement.0[0][0] == 1.));
}

#[test]
fn object_on_curve_copies_multiple_sources_and_reopens_for_edit() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let first = line("first", [-1., 0., 0.], [1., 0., 0.]);
    let mut second = line("second", [-1., 1., 0.], [1., 1., 0.]);
    second.placement = Transform::translation([0., 1., 0.]);
    let ids = [row.id, first.id, second.id];
    let mut controller = controller_with(vec![row, first, second]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("Size=4").unwrap();
    let count = controller.gem_placement_session().unwrap().plans[0].stations.len();
    assert!(count > 1);
    controller.submit("").unwrap();
    let created: Vec<_> = controller.document().entities.keys().copied().filter(|id| !ids.contains(id)).collect();
    assert_eq!(created.len(), count * 2);
    assert!(created.iter().all(|id| matches!(controller.document().entities[id].geometry, Geometry::Curve(_))));
    let filename = std::env::temp_dir().join(format!("lamynus-object-curve-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(&filename).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&[created[0]]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::Cmd).unwrap();
    reopened.submit("Size=3").unwrap();
    reopened.submit("").unwrap();
    assert!(ids.iter().all(|id| reopened.document().entities.contains_key(id)));
    assert!(reopened.document().entities.len() > ids.len());
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities.len(), ids.len() + created.len());
}

#[test]
fn object_on_curve_edit_remeasures_changed_source_after_reopen() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let source = line("pattern", [-1., 0., 0.], [1., 0., 0.]);
    let ids = [row.id, source.id];
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("Size=4").unwrap();
    controller.submit("").unwrap();
    let created: Vec<_> = controller.document().entities.keys().copied().filter(|id| !ids.contains(id)).collect();
    assert!(created.len() > 1);

    controller.select_objects(&[ids[1]]).unwrap();
    controller.numeric_scale(None, 2.).unwrap();
    let file = std::env::temp_dir().join(format!("lamynus-object-curve-remeasure-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let mut reopened = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    reopened.select_objects(&[created[0]]).unwrap();
    let before = reopened.document().entities.clone();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::Cmd).unwrap();
    let session = reopened.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 4.).abs() < 1e-8);
    let source_placement = reopened.document().entities[&ids[1]].placement;
    let expected: Vec<_> = session.plans[0].stations.iter().map(|station|
        station.transform.compose(source_placement).unwrap()).collect();
    reopened.submit("").unwrap();
    for placement in &expected {
        assert!(created.iter().any(|id| reopened.document().entities.get(id).is_some_and(|entity| entity.placement == *placement)));
    }
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities, before);
}

#[test]
fn object_on_curve_uses_degree_one_nurbs_knots_for_size_and_commit() {
    let row = line("row", [0., 10., 0.], [40., 10., 0.]);
    let nurbs = lamynus_core::geometry::NurbsCurve {
        degree: 1, poles: vec![[0.,0.,0.], [10.,0.,0.], [0.,0.,0.]],
        weights: vec![1.,1.,1.], knots: vec![0.,0.,0.0001,1.,1.],
        domain: [0.00005,0.5], periodic: false, reversed: false, seam: None,
    };
    let mut source = Entity::new("pattern", Geometry::Curve(Curve::Nurbs(nurbs)), None);
    source.placement = Transform([[2.,0.,0.,1.], [0.,1.,0.,0.], [0.,0.,1.,0.], [0.,0.,0.,1.]]);
    let source_placement = source.placement;
    let ids = [row.id, source.id];
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 10.).abs() < 1e-8);
    let count = session.plans[0].stations.len();
    let expected: Vec<_> = session.plans[0].stations.iter().map(|station| {
        let scale = station.spec.length_mm / 10.;
        station.transform.compose(Transform::scale([scale; 3]).unwrap()).unwrap().compose(source_placement).unwrap()
    }).collect();
    assert!(count > 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), ids.len() + count);
    for placement in expected {
        assert!(controller.document().entities.values().any(|entity| !ids.contains(&entity.id) && entity.placement == placement));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), ids.len());
}

#[test]
fn object_on_curve_measures_both_sides_of_a_discontinuous_nurbs_knot() {
    let row = line("row", [0.,10.,0.], [40.,10.,0.]);
    let source = Entity::new("discontinuous pattern", Geometry::Curve(Curve::Nurbs(
        lamynus_core::geometry::NurbsCurve {
            degree: 1, poles: vec![[0.,0.,0.], [10.,0.,0.], [3.,0.,0.], [0.,0.,0.]],
            weights: vec![1.; 4], knots: vec![0.,0.,0.0001,0.0001,1.,1.],
            domain: [0.,1.], periodic: false, reversed: false, seam: None,
        })), None);
    let ids = [row.id, source.id];
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 10.).abs() < 1e-8);
    let count = session.plans[0].stations.len();
    assert!(count > 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), ids.len() + count);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), ids.len());
}

#[test]
fn object_curve_round_gem_prongs_preview_commit_edit_and_undo() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut source = Entity::new("round gem object", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    source.placement = Transform::translation([0., 0., 0.5]);
    let (row_id, source_id) = (row.id, source.id);
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[source_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("ShowProngs=On").unwrap();
    controller.submit("ProngDiameter=1.2").unwrap();
    let preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!preview.is_empty());
    controller.submit("").unwrap();
    let prongs: Vec<_> = controller.document().entities.values().filter(|entity| entity.label == "Gem on Curve prong")
        .filter_map(|entity| match &entity.geometry { Geometry::Mesh(mesh) => Some(mesh.clone()), _ => None }).collect();
    assert_eq!(prongs.len(), preview.len());
    assert!(preview.iter().all(|mesh| prongs.contains(mesh)));
    let gem = gem_ids(&controller).into_iter().find(|id| *id != source_id).unwrap();
    let file = std::env::temp_dir().join(format!("lamynus-object-prong-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, preview);
    let before_edit = reopened.document().entities.clone();
    reopened.submit("ProngDiameter=1.5").unwrap();
    let edited = reopened.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(edited, preview);
    reopened.submit("").unwrap();
    let committed: Vec<_> = reopened.document().entities.values().filter(|entity| entity.label == "Gem on Curve prong")
        .filter_map(|entity| match &entity.geometry { Geometry::Mesh(mesh) => Some(mesh.clone()), _ => None }).collect();
    assert_eq!(committed.len(), edited.len());
    assert!(edited.iter().all(|mesh| committed.contains(mesh)));
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities, before_edit);
    reopened.redo().unwrap();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, edited);
    assert!(reopened.gem_placement_session().unwrap().curve_preview_is_current(&reopened));
    reopened.select_objects(&[source_id]).unwrap();
    reopened.numeric_move([1., 0., 0.]).unwrap();
    assert!(!reopened.gem_placement_session().unwrap().curve_preview_is_current(&reopened));
    let changed = reopened.document().entities.clone();
    assert!(reopened.submit("").is_err());
    assert_eq!(reopened.document().entities, changed);
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    controller.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[test]
fn object_curve_prongs_resolve_one_nested_gem_occurrence() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut leaf = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    leaf.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    leaf.placement = Transform::translation([0., 0., 0.4]);
    let inner = lamynus_core::model::Definition::new("inner", vec![leaf.clone()]);
    let mut child = Entity::new("child", Geometry::Instance(inner.id), None);
    child.placement = Transform::translation([0.25, 0., 0.]);
    let outer = lamynus_core::model::Definition::new("outer", vec![child.clone()]);
    let mut root = Entity::new("pattern", Geometry::Instance(outer.id), None);
    root.placement = Transform([[0.,-1.,0.,2.],[1.,0.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
    let (row_id, root_id) = (row.id, root.id);
    let mut direct = leaf;
    direct.placement = root.placement.compose(child.placement).unwrap().compose(direct.placement).unwrap();
    let direct_id = direct.id;
    let mut direct_controller = controller_with(vec![row.clone(), direct]);
    direct_controller.select_objects(&[row_id]).unwrap();
    direct_controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    direct_controller.select_objects(&[direct_id]).unwrap();
    direct_controller.submit("ObjectType=Object").unwrap();
    direct_controller.submit("ShowProngs=On").unwrap();
    let expected = direct_controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!expected.is_empty());

    let mut document = Document::with_template_tolerance("nested object prongs");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(row_id, row);
    document.entities.insert(root_id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[root_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("ShowProngs=On").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, expected);
    controller.submit("").unwrap();
    let output = controller.document().entities.values().find(|entity| entity.id != root_id && entity.id != row_id
        && matches!(entity.geometry, Geometry::Instance(_))).unwrap().id;
    let file = std::env::temp_dir().join(format!("lamynus-nested-prongs-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let mut reopened = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    reopened.select_objects(&[output]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
    let before = reopened.document().entities.clone();
    reopened.submit("ProngDiameter=1.2").unwrap();
    assert_ne!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
    reopened.submit("").unwrap();
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities, before);
}

#[test]
fn object_curve_prongs_use_verified_gem_metadata_on_instance() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut body = Entity::new("body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    body.placement = Transform::translation([0., 0., 0.3]);
    let mut direct = body.clone();
    direct.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    let definition = lamynus_core::model::Definition::new("single gem", vec![body]);
    let mut root = Entity::new("gem block", Geometry::Instance(definition.id), None);
    root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let (row_id, root_id, direct_id) = (row.id, root.id, direct.id);
    let mut direct_controller = controller_with(vec![row.clone(), direct]);
    direct_controller.select_objects(&[row_id]).unwrap();
    direct_controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    direct_controller.select_objects(&[direct_id]).unwrap();
    direct_controller.submit("ObjectType=Object").unwrap();
    direct_controller.submit("ShowProngs=On").unwrap();
    let expected = direct_controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!expected.is_empty());
    let mut doc = Document::with_template_tolerance("instance gem record");
    doc.definitions.insert(definition.id, definition);
    doc.entities.insert(row_id, row);
    doc.entities.insert(root_id, root);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[root_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("ShowProngs=On").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, expected);
    controller.submit("").unwrap();
    let output = controller.document().entities.values().find(|entity| entity.id != root_id && entity.id != row_id
        && matches!(entity.geometry, Geometry::Instance(_))).unwrap().id;
    let file = std::env::temp_dir().join(format!("lamynus-instance-gem-prongs-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let mut reopened = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    reopened.select_objects(&[output]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
    reopened.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[cfg(feature = "occt-brep")]
fn nested_brep_prongs_in_session() {
    use sha2::{Digest, Sha256};
    fn replace(value: &mut serde_json::Value, id: &str, legacy: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) if map.get("id").and_then(|value| value.as_str()) == Some(id)
                && map.get("geometry").is_some_and(|geometry| geometry.get("Brep").is_some()) => {
                    map.get_mut("geometry").unwrap()["Brep"] = legacy.clone(); true
                }
            serde_json::Value::Object(map) => map.values_mut().any(|child| replace(child, id, legacy)),
            serde_json::Value::Array(items) => items.iter_mut().any(|child| replace(child, id, legacy)),
            _ => false,
        }
    }
    for metadata_on_instance in [false, true] {
        let row = line("row", [0., 10., 0.], [20., 10., 0.]);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let brep = lamynus_kernel::gem::gem_brep(&build_mesh(&spec).unwrap(), &Limits::default()).unwrap();
        let legacy = serde_json::to_value(&brep).unwrap();
        let (source, _) = brep.into_canonical_and_representation();
        let mut direct = Entity::new("direct", Geometry::Brep(source.clone()), None);
        direct.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
        let mut leaf = Entity::new("leaf", Geometry::Brep(source), None);
        if !metadata_on_instance {
            leaf.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
        }
        let inner = lamynus_core::model::Definition::new("gem body", vec![leaf.clone()]);
        let child = Entity::new("child", Geometry::Instance(inner.id), None);
        let outer = lamynus_core::model::Definition::new("outer", vec![child]);
        let mut root = Entity::new("gem block", Geometry::Instance(outer.id), None);
        if metadata_on_instance {
            root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        }
        let (row_id, direct_id, root_id) = (row.id, direct.id, root.id);
        let mut doc = Document::with_template_tolerance("nested BRep prongs");
        doc.definitions.insert(inner.id, inner); doc.definitions.insert(outer.id, outer);
        for entity in [row, direct, root] { doc.entities.insert(entity.id, entity); }
        let mut metadata = serde_json::to_value(doc).unwrap();
        assert!(replace(&mut metadata, &direct_id.to_string(), &legacy));
        assert!(replace(&mut metadata, &leaf.id.to_string(), &legacy));
        let metadata = serde_json::to_vec(&metadata).unwrap();
        let template = include_bytes!("../../lamynus-archive/tests/fixtures/Boolean2-D-after.lamx");
        let start = u64::from_le_bytes(template[40..48].try_into().unwrap()) as usize;
        let mut fixture = template[..start].to_vec();
        fixture[48..56].copy_from_slice(&(metadata.len() as u64).to_le_bytes());
        fixture[56..88].copy_from_slice(&Sha256::digest(&metadata));
        fixture.extend_from_slice(&metadata);
        let path = std::env::temp_dir().join(format!("lamynus-nested-gem-brep-{}.lamx", ObjectId::new()));
        std::fs::write(&path, fixture).unwrap();
        let mut controller = Controller::from_file(&path, Limits::default()).unwrap();
        std::fs::remove_file(path).unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[direct_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        controller.submit("ShowProngs=On").unwrap();
        let expected = controller.gem_placement_session().unwrap().curve_prongs.clone();
        assert!(!expected.is_empty());
        controller.submit("Cancel").unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[root_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        controller.submit("ShowProngs=On").unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, expected);
        controller.submit("").unwrap();
        let output = controller.document().entities.values().find(|entity| entity.id != root_id && entity.id != row_id
            && entity.id != direct_id && matches!(entity.geometry, Geometry::Instance(_))).unwrap().id;
        controller.select_objects(&[output]).unwrap();
        controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, expected);
        controller.submit("Cancel").unwrap();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 3);
    }
}

#[test]
#[cfg(feature = "occt-brep")]
fn object_curve_prongs_verify_nested_brep_gem_and_instance_metadata() { nested_brep_prongs_in_session(); }

#[test]
#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[ignore = "requires packaged BRep worker fingerprints and workers"]
fn object_curve_prongs_nested_brep_save_reopen() {
    for metadata_on_instance in [false, true] {
        let row = line("row", [0., 10., 0.], [8., 10., 0.]);
        let row_id = row.id;
        let mut controller = controller_with(vec![row]);
        controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
        controller.submit("Size=2").unwrap();
        controller.gem_loader_point([0., 0., 0.]).unwrap();
        controller.submit("").unwrap();
        let direct_id = gem_ids(&controller)[0];
        let mut leaf = controller.document().entities[&direct_id].clone();
        leaf.id = ObjectId::new();
        let record = leaf.extensions.get(GEM_EXTENSION_SLOT).unwrap().clone();
        if metadata_on_instance { leaf.extensions.remove(GEM_EXTENSION_SLOT); }
        let inner = lamynus_core::model::Definition::new("loader gem", vec![leaf]);
        let child = Entity::new("child", Geometry::Instance(inner.id), None);
        let outer = lamynus_core::model::Definition::new("outer", vec![child]);
        let mut root = Entity::new("gem block", Geometry::Instance(outer.id), None);
        if metadata_on_instance { root.extensions.insert(GEM_EXTENSION_SLOT.into(), record); }
        let root_id = root.id;
        controller.test_insert_metal_definitions(vec![inner, outer], vec![root]).unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[root_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        controller.submit("ShowProngs=On").unwrap();
        let expected = controller.gem_placement_session().unwrap().curve_prongs.clone();
        assert!(!expected.is_empty());
        controller.submit("").unwrap();
        let output = controller.document().entities.values().find(|entity| entity.id != root_id && entity.id != row_id
            && entity.id != direct_id && matches!(entity.geometry, Geometry::Instance(_))).unwrap().id;
        let file = std::env::temp_dir().join(format!("lamynus-nested-prongs-roundtrip-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&file).unwrap();
        let mut reopened = Controller::from_file(&file, Limits::default()).unwrap();
        std::fs::remove_file(file).unwrap();
        reopened.select_objects(&[output]).unwrap();
        reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
        assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
        let before = reopened.document().entities.clone();
        reopened.submit("ProngDiameter=1.2").unwrap();
        assert_ne!(reopened.gem_placement_session().unwrap().curve_prongs, expected);
        reopened.submit("").unwrap();
        reopened.undo().unwrap();
        assert_eq!(reopened.document().entities, before);
    }
}

#[test]
fn object_curve_prongs_instance_and_body_records_must_agree() {
    for mismatch in [false, true] {
        let row = line("row", [0., 10., 0.], [20., 10., 0.]);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut body = Entity::new("body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let body_spec = if mismatch { GemSpec::round(3., 1.95).unwrap() } else { spec.clone() };
        body.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(body_spec).as_extension().unwrap());
        let definition = lamynus_core::model::Definition::new("body", vec![body]);
        let mut root = Entity::new("gem block", Geometry::Instance(definition.id), None);
        root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        let (row_id, root_id) = (row.id, root.id);
        let mut doc = Document::with_template_tolerance("duplicate gem records");
        doc.definitions.insert(definition.id, definition);
        doc.entities.insert(row_id, row); doc.entities.insert(root_id, root);
        let mut controller = Controller::new(doc, Limits::default()).unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[root_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        let before = controller.document().entities.clone();
        assert_eq!(controller.submit("ShowProngs=On").is_ok(), !mismatch);
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn object_curve_prongs_reject_invalid_instance_gem_bodies() {
    for extra_body in [false, true] {
        let row = line("row", [0., 10., 0.], [20., 10., 0.]);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut mesh = build_mesh(&spec).unwrap().mesh;
        if !extra_body { mesh.vertices[0][0] += 0.01; }
        let body = Entity::new("body", Geometry::Mesh(mesh), None);
        let mut members = vec![body.clone()];
        if extra_body { let mut other = body; other.id = ObjectId::new(); members.push(other); }
        let definition = lamynus_core::model::Definition::new("gem body", members);
        let mut root = Entity::new("gem block", Geometry::Instance(definition.id), None);
        root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        let (row_id, root_id) = (row.id, root.id);
        let mut doc = Document::with_template_tolerance("invalid instance gem");
        doc.definitions.insert(definition.id, definition);
        doc.entities.insert(row_id, row); doc.entities.insert(root_id, root);
        let mut controller = Controller::new(doc, Limits::default()).unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[root_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        let before = controller.document().entities.clone();
        assert!(controller.submit("ShowProngs=On").is_err());
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn object_curve_prong_cache_checks_metadata_for_each_instance_path() {
    let row = line("row", [0., 10., 0.], [30., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let leaf = Entity::new("shared body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let leaf_id = leaf.id;
    let inner = lamynus_core::model::Definition::new("shared body", vec![leaf]);
    let mut valid = Entity::new("valid gem", Geometry::Instance(inner.id), None);
    valid.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let mut invalid = Entity::new("wrong gem", Geometry::Instance(inner.id), None);
    invalid.placement = Transform::translation([3., 0., 0.]);
    invalid.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(GemSpec::round(3., 1.95).unwrap()).as_extension().unwrap());
    let (valid_id, invalid_id) = (valid.id, invalid.id);
    let outer = lamynus_core::model::Definition::new("two records", vec![valid, invalid]);
    let root = Entity::new("pattern", Geometry::Instance(outer.id), None);
    let (row_id, root_id) = (row.id, root.id);
    let mut doc = Document::with_template_tolerance("per-occurrence prong validation");
    doc.definitions.insert(inner.id, inner); doc.definitions.insert(outer.id, outer);
    doc.entities.insert(row_id, row); doc.entities.insert(root_id, root);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[root_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit(&format!("ProngAnchor={root_id}/{valid_id}/{leaf_id}")).unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!preview.is_empty());
    let before = controller.document().entities.clone();
    assert!(controller.submit(&format!("ProngAnchor={root_id}/{invalid_id}/{leaf_id}")).is_err());
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    assert_eq!(controller.document().entities, before);
}

#[test]
fn object_curve_prongs_reject_ambiguous_nested_gems_and_allow_root_anchor() {
    let row = line("row", [0., 10., 0.], [30., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let gem_id = gem.id;
    let inner = lamynus_core::model::Definition::new("gem definition", vec![gem]);
    let first = Entity::new("first member", Geometry::Instance(inner.id), None);
    let mut second = Entity::new("second member", Geometry::Instance(inner.id), None);
    second.placement = Transform::translation([3., 0., 0.]);
    let (first_id, second_id) = (first.id, second.id);
    let multi = lamynus_core::model::Definition::new("two gems", vec![first, second]);
    let root = Entity::new("ambiguous block", Geometry::Instance(multi.id), None);
    let mut left = Entity::new("left block", Geometry::Instance(inner.id), None);
    left.placement = Transform::translation([-2., 0., 0.]);
    let mut right = Entity::new("right block", Geometry::Instance(inner.id), None);
    right.placement = Transform::translation([2., 0., 0.]);
    let (row_id, root_id, left_id, right_id) = (row.id, root.id, left.id, right.id);
    let mut doc = Document::with_template_tolerance("ambiguous nested prongs");
    doc.definitions.insert(inner.id, inner);
    doc.definitions.insert(multi.id, multi);
    for entity in [row, root, left, right] { doc.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[root_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let before = controller.document().entities.clone();
    assert!(controller.submit("ShowProngs=On").is_err());
    assert!(controller.gem_placement_session().unwrap().curve_prongs.is_empty());
    assert_eq!(controller.document().entities, before);
    controller.submit(&format!("ProngAnchor={root_id}/{first_id}/{gem_id}")).unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let first_preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    controller.submit(&format!("ProngAnchor={root_id}/{second_id}/{gem_id}")).unwrap();
    let second_preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(second_preview, first_preview);
    assert!(controller.submit(&format!("ProngAnchor={root_id}/{}/{}", ObjectId::new(), gem_id)).is_err());
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, second_preview);
    controller.submit("").unwrap();
    let output = controller.document().entities.values().find(|entity| !before.contains_key(&entity.id)
        && matches!(entity.geometry, Geometry::Instance(_))).unwrap().id;
    let file = std::env::temp_dir().join(format!("lamynus-nested-anchor-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let mut reopened = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    reopened.select_objects(&[output]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, second_preview);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[left_id, right_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    assert!(controller.submit("ShowProngs=On").is_err());
    controller.submit(&format!("ProngAnchor={left_id}")).unwrap();
    controller.submit("ShowProngs=On").unwrap();
    assert!(!controller.gem_placement_session().unwrap().curve_prongs.is_empty());
    controller.submit("Cancel").unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn object_curve_gpu_snapshot_reuses_wires_and_matches_committed_instances() {
    use lamynus_app::session::gem_curve_gpu::{object_curve_wire_key, object_curve_wire_snapshot};
    let row = line("row", [0., 10., 0.], [40., 10., 0.]);
    let leaf = line("shared", [-0.5, 0., 0.], [0.5, 0., 0.]);
    let definition = lamynus_core::model::Definition::new("shared pattern", vec![leaf]);
    let first = Entity::new("first", Geometry::Instance(definition.id), None);
    let mut second = Entity::new("second", Geometry::Instance(definition.id), None);
    second.placement = Transform::translation([3., 0., 0.]);
    let ids = [row.id, first.id, second.id];
    let mut doc = Document::with_template_tolerance("GPU object snapshot");
    doc.definitions.insert(definition.id, definition);
    for entity in [row, first, second] { doc.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let reserved_before = controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache);
    let key_before = object_curve_wire_key(&controller).unwrap().unwrap();
    assert_eq!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache), reserved_before);
    let initial = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    assert_eq!(initial.key, key_before);
    assert!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache) >= reserved_before + initial.gpu_bytes);
    let initial_key = initial.key;
    drop(initial);
    assert_eq!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache), reserved_before);
    controller.submit("Size=6").unwrap();
    let snapshot = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    assert_ne!(snapshot.key, initial_key);
    assert_eq!(snapshot.groups.len(), 1, "shared source geometry should be uploaded once");
    let group = &snapshot.groups[0];
    assert_eq!(group.points, vec![[-0.5, 0., 0.], [0.5, 0., 0.]]);
    assert_eq!(group.models.len(), controller.gem_placement_session().unwrap().preview_count() * 2);
    assert_eq!(snapshot.gpu_bytes, 24 + group.models.len() as u64 * 64);
    controller.submit("").unwrap();
    assert!(object_curve_wire_key(&controller).unwrap().is_none());
    for model in &group.models {
        assert!(controller.document().entities.values().any(|entity| !ids.contains(&entity.id)
            && entity.placement.0.iter().flatten().zip(model.iter().flatten()).all(|(a, b)| (*a - f64::from(*b)).abs() < 1e-5)));
    }
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(object_curve_wire_snapshot(&controller).is_err(), "stale input must not create a GPU snapshot");
}

#[test]
fn object_curve_gpu_snapshot_renders_on_gpu_offscreen() {
    use eframe::wgpu;
    use lamynus_app::session::gem_curve_gpu::{object_curve_wire_snapshot, ObjectCurveGpuBatches};
    let row = line("row", [-3., 0., 0.], [3., 0., 0.]);
    let source = line("pattern", [-0.4, -0.2, 0.], [0.4, 0.2, 0.]);
    let ids = [row.id, source.id];
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let snapshot = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    assert_eq!(snapshot.groups.len(), 1);
    assert!(snapshot.groups[0].models.len() > 3);
    let gpu = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::all(), flags: Default::default(),
        memory_budget_thresholds: Default::default(), backend_options: Default::default(), display: Default::default() });
    let Ok(adapter) = pollster::block_on(gpu.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false,
        compatible_surface: None, apply_limit_buckets: false,
    })) else { eprintln!("SKIP: no GPU adapter"); return };
    eprintln!("adapter: {:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("object GPU snapshot"), required_features: wgpu::Features::empty(), required_limits: adapter.limits(),
        memory_hints: Default::default(), experimental_features: Default::default(), trace: wgpu::Trace::Off,
    })).unwrap();
    let format = wgpu::TextureFormat::Bgra8Unorm;
    let models = snapshot.groups[0].models.clone();
    let bytes = snapshot.gpu_bytes;
    assert!(matches!(ObjectCurveGpuBatches::upload(&controller, device.clone(), format, snapshot, bytes - 1),
        Err(lamynus_core::Error::Budget(_))));
    let mut invalid = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    invalid.gpu_bytes = 0;
    assert!(matches!(ObjectCurveGpuBatches::upload(&controller, device.clone(), format, invalid, u64::MAX),
        Err(lamynus_core::Error::Invalid(_))));
    let snapshot = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    let uploaded = ObjectCurveGpuBatches::upload(&controller, device.clone(), format, snapshot, bytes).unwrap();
    assert_eq!(uploaded.gpu_bytes, bytes);
    assert_eq!(uploaded.batches.len(), 1);
    let batch = &uploaded.batches[0];
    assert_eq!(batch.gpu_buffer_bytes(), bytes);
    let texture = device.create_texture(&wgpu::TextureDescriptor { label: Some("object preview pixels"),
        size: wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 }, mip_level_count: 1,
        sample_count: 1, dimension: wgpu::TextureDimension::D2, format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
    let texture_view = texture.create_view(&Default::default());
    let camera = lamynus_render::Camera::orthographic([0., 0., 10.], [0.; 3], [0., 1., 0.], 8.);
    let view = batch.prepare_view(camera, 128, 128, [0., 1., 0., 1.]).unwrap();
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("object preview"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &texture_view, depth_slice: None,
                resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
        assert!(batch.paint(&mut pass, &view));
    }
    let readback = device.create_buffer(&wgpu::BufferDescriptor { label: Some("object preview readback"), size: 128 * 128 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All }, wgpu::TexelCopyBufferInfo { buffer: &readback,
        layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(512), rows_per_image: Some(128) } },
        wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 });
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let pixels = slice.get_mapped_range().unwrap();
    for model in &models {
        let x = (64. + 16. * model[0][3]).round() as i32;
        let y = (64. - 16. * model[1][3]).round() as i32;
        assert!((-3..=3).any(|dy| (-3..=3).any(|dx| {
            let (px, py) = (x + dx, y + dy);
            (0..128).contains(&px) && (0..128).contains(&py) && pixels[((py * 128 + px) * 4 + 1) as usize] > 100
        })), "missing GPU wire at instance ({x}, {y})");
    }
    drop(pixels); readback.unmap();
    let stale = object_curve_wire_snapshot(&controller).unwrap().unwrap();
    controller.submit("Size=6").unwrap();
    assert!(matches!(ObjectCurveGpuBatches::upload(&controller, device, format, stale, u64::MAX),
        Err(lamynus_core::Error::Stale(_))));
    assert_eq!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::Upload), 0);
}

#[test]
fn object_curve_gpu_snapshot_refuses_point_sources_without_mutation() {
    use lamynus_app::session::gem_curve_gpu::object_curve_wire_snapshot;
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let pattern = line("pattern", [-1., 0., 0.], [1., 0., 0.]);
    let point = Entity::new("point", Geometry::Point([0., 0., 0.]), None);
    let ids = [row.id, pattern.id, point.id];
    let mut controller = controller_with(vec![row, pattern, point]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let before = controller.document().entities.clone();
    let reserved_before = controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache);
    assert!(object_curve_wire_snapshot(&controller).is_err());
    assert_eq!(controller.coordinator().external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache), reserved_before);
    assert_eq!(controller.document().entities, before);
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0);
}

#[test]
fn object_curve_large_simple_preview_shows_each_occurrence_and_hides_when_stale() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let row = line("row", [-75., 0., 0.], [75., 0., 0.]);
    let source = line("pattern", [-0.5, 0., 0.], [0.5, 0., 0.]);
    let (row_id, source_id) = (row.id, source.id);
    let mut doc = Document::with_template_tolerance("large object preview");
    doc.entities.insert(row_id, row); doc.entities.insert(source_id, source);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[row_id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.select_objects(&[source_id]).unwrap();
    app.controller.submit("ObjectType=Object").unwrap();
    app.controller.submit("Spacing=0").unwrap();
    let count = app.controller.gem_placement_session().unwrap().preview_count();
    assert!(count > 128);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1500., 1000.))), focused: true, ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| app.show(ui));
        let lines = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
        output.textures_delta.clear();
        lines
    };
    for _ in 0..3 { frame(&mut app); }
    let before = frame(&mut app);
    assert!(before >= count, "simple object stations must show full line geometry");
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(frame(&mut app) < before, "stale object geometry must disappear");
}

#[test]
fn object_curve_dense_source_uses_visible_fallback_markers() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let row = line("row", [-75., 0., 0.], [75., 0., 0.]);
    let points: Vec<_> = (0..=400).map(|index| [-0.5 + index as f64 / 400.,
        if index % 2 == 0 { 0. } else { 0.01 }, 0.]).collect();
    let segments = points.windows(2).map(|pair| Curve::Line { start: pair[0], end: pair[1], domain: [0., 1.] }).collect();
    let source = Entity::new("detailed pattern", Geometry::Curve(Curve::Polycurve { segments, reversed: false }), None);
    let (row_id, source_id) = (row.id, source.id);
    let mut doc = Document::with_template_tolerance("dense object preview");
    doc.entities.insert(row_id, row); doc.entities.insert(source_id, source);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[row_id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.select_objects(&[source_id]).unwrap();
    app.controller.submit("ObjectType=Object").unwrap();
    app.controller.submit("Spacing=0").unwrap();
    assert!(app.controller.gem_placement_session().unwrap().preview_count() > 128);
    let ctx = egui::Context::default();
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1500., 1000.))), focused: true, ..Default::default() };
    let mut output = ctx.run_ui(input, |ui| app.show(ui));
    let markers = output.shapes.iter().filter(|item| matches!(&item.shape,
        egui::Shape::Circle(circle) if circle.radius == 2. && circle.fill == egui::Color32::from_rgb(110, 235, 170))).count();
    output.textures_delta.clear();
    assert!(markers > 0, "dense patterns must retain markers beyond the detail budget");
}

#[test]
fn object_curve_prong_preview_disappears_when_source_changes() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let row = line("row", [-10., 0., 0.], [10., 0., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut source = Entity::new("source", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let (row_id, source_id) = (row.id, source.id);
    let mut doc = Document::with_template_tolerance("stale prong preview");
    doc.entities.insert(row_id, row); doc.entities.insert(source_id, source);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[row_id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.select_objects(&[source_id]).unwrap();
    app.controller.submit("ObjectType=Object").unwrap();
    app.controller.submit("ShowProngs=On").unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1500., 1000.))), focused: true, ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| app.show(ui));
        let blue = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::LIGHT_BLUE)).count();
        output.textures_delta.clear();
        blue
    };
    for _ in 0..3 { frame(&mut app); }
    let before = frame(&mut app);
    assert!(before > 0, "visible prong preview");
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let after = frame(&mut app);
    assert!(after < before, "stale prong preview must disappear: {before} -> {after}");
    app.controller.numeric_move([-1., 0., 0.]).unwrap();
    assert!(!app.controller.gem_placement_session().unwrap().curve_preview_is_current(&app.controller));
    assert!(frame(&mut app) < before, "returning to the old coordinates must not revive a stale preview");
}

#[cfg(feature = "occt-brep")]
fn object_curve_prongs_loader_brep(archive: bool) {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let row_id = row.id;
    let mut controller = controller_with(vec![row]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.gem_loader_point([0., 0., 0.]).unwrap();
    controller.submit("").unwrap();
    let source_id = gem_ids(&controller)[0];
    assert!(matches!(controller.document().entities[&source_id].geometry, Geometry::Brep(_)));
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[source_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!preview.is_empty());
    controller.submit("").unwrap();
    let gem = gem_ids(&controller).into_iter().find(|id| *id != source_id).unwrap();
    if !archive {
        controller.select_objects(&[gem]).unwrap();
        controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
        return;
    }
    let file = std::env::temp_dir().join(format!("lamynus-object-brep-prongs-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&[gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, preview);
}

#[test]
#[cfg(feature = "occt-brep")]
fn object_curve_prongs_accept_verified_loader_brep() { object_curve_prongs_loader_brep(false); }

#[test]
#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[ignore = "requires packaged BRep worker fingerprints and workers"]
fn object_curve_prongs_accept_verified_loader_brep_after_reopen() { object_curve_prongs_loader_brep(true); }

#[test]
fn object_curve_prongs_use_single_gem_among_multiple_sources() {
    let row = line("row", [0., 10., 0.], [30., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem source", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    gem.placement = Transform::translation([0., 0.5, 0.]);
    let accessory = line("decoration", [-1.5, 0., 0.], [1.5, 0., 0.]);
    let ids = [row.id, gem.id, accessory.id];
    let mut controller = controller_with(vec![row, gem, accessory]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let session = controller.gem_placement_session().unwrap();
    let station_count = session.plans[0].stations.len();
    let preview = session.curve_prongs.clone();
    assert!(!preview.is_empty());
    controller.submit("").unwrap();
    let copies = controller.document().entities.values().filter(|entity| !ids.contains(&entity.id)
        && entity.label != "Gem on Curve prong").count();
    assert_eq!(copies, station_count * 2);
    let copied_gem = gem_ids(&controller).into_iter().find(|id| *id != ids[1]).unwrap();
    let file = std::env::temp_dir().join(format!("lamynus-multi-object-prongs-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&[copied_gem]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, preview);
    controller.select_objects(&[copied_gem]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().curve_prongs, preview);
    controller.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), ids.len());

    let mut second = Entity::new("other gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    second.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    second.placement = Transform::translation([0., 2., 0.]);
    let second_id = second.id;
    controller.insert_jobbag_entities(vec![second]).unwrap();
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1], second_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    assert!(controller.submit("ShowProngs=On").is_err());
    assert!(controller.gem_placement_session().unwrap().curve_prongs.is_empty());
    assert!(controller.submit(&format!("ProngAnchor={}", ids[2])).is_err());
    controller.submit(&format!("ProngAnchor={}", ids[1])).unwrap();
    controller.submit("ShowProngs=On").unwrap();
    let first_preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    controller.submit(&format!("ProngAnchor={second_id}")).unwrap();
    let second_preview = controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert_ne!(first_preview, second_preview);
    controller.submit("").unwrap();
    let copied = gem_ids(&controller).into_iter().find(|id| *id != ids[1] && *id != second_id).unwrap();
    let file = std::env::temp_dir().join(format!("lamynus-anchor-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    let mut reopened = reopened.unwrap();
    reopened.select_objects(&[copied]).unwrap();
    reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().curve_prongs, second_preview);
}

#[test]
fn object_curve_anchor_thumbnail_selects_a_gem() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::gem_placement::GemPlacementTool,
        tool_panel::ToolPanel, ui::MatrixApp};
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut first = Entity::new("first anchor", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    first.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    let mut second = Entity::new("second anchor", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    second.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    second.placement = Transform::translation([0., 2., 0.]);
    let mut third = second.clone();
    third.id = ObjectId::new();
    third.placement = Transform::translation([0., 4., 0.]);
    let second_definition = lamynus_core::model::Definition::new("second anchor block", vec![second, third]);
    let second = Entity::new("second anchor", Geometry::Instance(second_definition.id), None);
    let ids = [row.id, first.id, second.id];
    let mut doc = Document::with_template_tolerance("anchor picker");
    doc.definitions.insert(second_definition.id, second_definition);
    for entity in [row, first, second] { doc.entities.insert(entity.id, entity); }
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[ids[0]]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.select_objects(&ids[1..]).unwrap();
    app.controller.submit("ObjectType=Object").unwrap();
    let ctx = egui::Context::default();
    let input = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1500., 1050.))), focused: true, events, ..Default::default() };
    for _ in 0..4 { let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui)); out.textures_delta.clear(); }
    let section = SectionId::Tool(ToolPanel::Placement(GemPlacementTool::OnCurve));
    assert!(app.dock_menu_section(section, DockSide::Right));
    assert!(app.float_menu_section(section, FloatRect { x: 400., y: 100., width: 450., height: 850. }));
    for _ in 0..4 { let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui)); out.textures_delta.clear(); }
    let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let combo = out.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Choose gem" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("anchor selector");
    out.textures_delta.clear();
    let click = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut out = ctx.run_ui(input(vec![egui::Event::PointerMoved(combo), click(combo, true)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![click(combo, false)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let picture = out.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text.starts_with("second anchor ·") && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(-20., 5.)),
        _ => None,
    }).expect("second anchor picture");
    out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![egui::Event::PointerMoved(picture), click(picture, true)]), |ui| app.show(ui)); out.textures_delta.clear();
    let mut out = ctx.run_ui(input(vec![click(picture, false)]), |ui| app.show(ui)); out.textures_delta.clear();
    app.controller.submit("ShowProngs=On").unwrap();
    let selected = app.controller.gem_placement_session().unwrap().curve_prongs.clone();
    assert!(!selected.is_empty());
    app.controller.submit(&format!("ProngAnchor={}", ids[1])).unwrap();
    assert_ne!(app.controller.gem_placement_session().unwrap().curve_prongs, selected);
}

#[test]
#[cfg(feature = "occt-brep")]
fn object_curve_prongs_reject_brep_that_does_not_match_gem_record() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let row_id = row.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut controller = controller_with(vec![row]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=3").unwrap();
    controller.submit("").unwrap();
    let original = gem_ids(&controller)[0];
    let mut source = controller.document().entities[&original].clone();
    source.id = ObjectId::new();
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let source_id = source.id;
    controller.insert_jobbag_entities(vec![source]).unwrap();
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[source_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let before = controller.document().entities.clone();
    assert!(controller.submit("ShowProngs=On").is_err());
    assert_eq!(controller.document().entities, before);
    assert!(controller.gem_placement_session().unwrap().curve_prongs.is_empty());
}

#[test]
fn object_curve_prongs_reject_nonuniform_or_modified_gem_sources() {
    for modified in [false, true] {
        let row = line("row", [0., 10., 0.], [20., 10., 0.]);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut mesh = build_mesh(&spec).unwrap().mesh;
        if modified { mesh.vertices[0][0] += 0.01; }
        let mut source = Entity::new("source", Geometry::Mesh(mesh), None);
        source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        if !modified { source.placement = Transform::scale([2., 1., 1.]).unwrap(); }
        let (row_id, source_id) = (row.id, source.id);
        let mut controller = controller_with(vec![row, source]);
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[source_id]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        let before = controller.document().entities.clone();
        assert!(controller.submit("ShowProngs=On").is_err());
        assert!(controller.gem_placement_session().unwrap().curve_prongs.is_empty());
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn object_on_curve_gem_metadata_stays_local_and_gets_unique_identity() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut source = Entity::new("gem object", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    source.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec.clone()).as_extension().unwrap());
    let frame = lamynus_core::gem_pave::PaveGemFrame { surface: ObjectId::new(), local: Transform::identity(), recorded: source.placement };
    source.extensions.insert(lamynus_core::model::GEM_PAVE_FRAME_SLOT.to_owned(), frame.to_extension().unwrap());
    let ids = [row.id, source.id];
    let mut controller = controller_with(vec![row, source]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("Size=4").unwrap();
    controller.submit("").unwrap();
    assert!(controller.events().events().iter().any(|event|
        event.kind == lamynus_app::command_events::EventKind::Warn && event.detail.contains("Pavé link")));
    let copies: Vec<_> = controller.document().entities.values().filter(|entity| !ids.contains(&entity.id)).collect();
    assert!(!copies.is_empty());
    for entity in copies {
        let record = gem_record(entity).unwrap();
        assert_eq!(record.gem_id, GemId(entity.id));
        assert_eq!(record.spec, spec);
        assert!(!entity.extensions.contains_key(lamynus_core::model::GEM_PAVE_FRAME_SLOT));
        let scale = (0..3).map(|i| entity.placement.0[i][0].powi(2)).sum::<f64>().sqrt();
        assert!((scale - 2.).abs() < 0.02);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn object_on_curve_measures_and_copies_brep_source() {
    let row = line("row", [0., 10., 0.], [20., 10., 0.]);
    let row_id = row.id;
    let mut controller = controller_with(vec![row]);
    controller.solid_sphere_points([0., 0., 0.], 1.).unwrap();
    let source_id = controller.document().entities.keys().copied().find(|id| *id != row_id).unwrap();
    assert!(matches!(controller.document().entities[&source_id].geometry, Geometry::Brep(_)));
    controller.select_objects(&[row_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[source_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 2.).abs() < 1e-4);
    let count = session.plans[0].stations.len();
    controller.submit("").unwrap();
    let copies: Vec<_> = controller.document().entities.values().filter(|entity| entity.id != row_id && entity.id != source_id).collect();
    assert_eq!(copies.len(), count);
    assert!(copies.iter().all(|entity| matches!(entity.geometry, Geometry::Brep(_))));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

fn line(name: &str, start: [f64; 3], end: [f64; 3]) -> Entity {
    let curve = Curve::Line {
        start,
        end,
        domain: [0.0, 1.0],
    };
    Entity::new(name, Geometry::Curve(curve), None)
}

fn plane(name: &str, z: f64) -> Entity {
    let limits = Limits::default();
    let surface: NurbsSurface = lamynus_core::surface_kernel::plane(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        100.0,
        100.0,
        &limits,
    )
    .expect("plane");
    Entity::new(name, Geometry::Surface(surface), None)
}

fn gem_ids(controller: &Controller) -> Vec<ObjectId> {
    controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record(entity).is_some())
        .map(|entity| entity.id)
        .collect()
}

fn record(controller: &Controller, id: ObjectId) -> GemRecord {
    gem_record(&controller.document().entities[&id]).expect("a gem record")
}

fn link(controller: &Controller, id: ObjectId) -> PlacementLink {
    let extension = controller.document().entities[&id]
        .extensions
        .get(GEM_PLACEMENT_EXTENSION_SLOT)
        .expect("a placement link");
    PlacementLink::from_extension(extension).expect("a readable link")
}

fn axis_z(transform: Transform) -> [f64; 3] {
    [transform.0[2][0], transform.0[2][1], transform.0[2][2]]
}

/// Place three round gems on a 100 mm line at a chosen spacing.
fn place_on_line(controller: &mut Controller, line_id: ObjectId, spacing: &str) -> Vec<ObjectId> {
    controller.select_objects(&[line_id]).expect("select line");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    controller.submit(&spacing.replace("Spacing=", "Step=")).expect("spacing");
    controller.submit("").expect("apply");
    gem_ids(controller)
}

#[test]
fn gem_links_reports_recorded_state_and_current_source_revision() {
    let curve = line("row", [0., 0., 0.], [30., 0., 0.]);
    let curve_id = curve.id;
    let mut controller = controller_with(vec![curve]);
    let gems = place_on_line(&mut controller, curve_id, "Spacing=10");
    controller.select_objects(&[gems[0]]).unwrap();
    let before = controller.document().entities.clone();
    let report = controller.gem_placement_links_report().unwrap();
    assert!(report.contains("recorded ACTIVE") && report.contains("source revision matches"), "{report}");
    assert_eq!(controller.document().entities, before);
    let path = std::env::temp_dir().join(format!("lamynus-stale-links-{}.txt", ObjectId::new()));
    controller.submit("_GemLinks").unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.select_objects(&[curve_id]).unwrap();
    controller.numeric_move([0., 3., 0.]).unwrap();
    assert!(controller.submit("").is_err(), "stale report must not export");
    assert!(!path.exists());
    controller.gem_edits_cancel();
    controller.select_objects(&[gems[0]]).unwrap();
    let report = controller.gem_placement_links_report().unwrap();
    assert!(report.contains("recorded ACTIVE") && report.contains("source changed"), "{report}");
    controller.select_objects(&[curve_id]).unwrap();
    controller.delete_objects(&[curve_id]).unwrap();
    controller.select_objects(&[gems[0]]).unwrap();
    let report = controller.gem_placement_links_report().unwrap();
    assert!(report.contains("source missing"), "{report}");
}

#[test]
fn gem_links_detects_wrong_identity_and_changed_source_kind() {
    let curve = line("row", [0., 0., 0.], [30., 0., 0.]);
    let curve_id = curve.id;
    let mut controller = controller_with(vec![curve]);
    let gems = place_on_line(&mut controller, curve_id, "Spacing=10");
    let mut wrong_kind = controller.document().clone();
    wrong_kind.entities.get_mut(&curve_id).unwrap().geometry = Geometry::Point([0.; 3]);
    let mut changed = Controller::new(wrong_kind, Limits::default()).unwrap();
    changed.select_objects(&[gems[0]]).unwrap();
    assert!(changed.gem_placement_links_report().unwrap().contains("source geometry type changed"));
    let mut wrong_id = controller.document().clone();
    let mut recorded = link(&controller, gems[0]);
    recorded.gem = GemId::new();
    wrong_id.entities.get_mut(&gems[0]).unwrap().extensions.insert(
        GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), recorded.to_extension().unwrap());
    let mut changed = Controller::new(wrong_id, Limits::default()).unwrap();
    changed.select_objects(&[gems[0]]).unwrap();
    assert!(changed.gem_placement_links_report().unwrap().contains("different gem"));
    changed.dispatch(lamynus_app::session::gem_edits::HISTORY, InvocationOrigin::Cmd).unwrap();
    assert!(changed.gem_edits_session().unwrap().lines.iter().any(|line| line.contains("different gem")));
    let mut unreadable = controller.document().clone();
    unreadable.entities.get_mut(&gems[0]).unwrap().extensions.insert(
        GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), lamynus_core::model::Extension::new(1, "{\"invalid\":true}".to_owned()).unwrap());
    let mut changed = Controller::new(unreadable, Limits::default()).unwrap();
    changed.select_objects(&[gems[0]]).unwrap();
    changed.dispatch(lamynus_app::session::gem_edits::HISTORY, InvocationOrigin::Cmd).unwrap();
    assert!(changed.gem_edits_session().unwrap().lines.iter().any(|line| line.contains("not readable")));
}

#[test]
fn gem_links_opens_dockable_report_and_exports_selected_link() {
    use eframe::egui;
    use lamynus_app::{tool_panel::ToolPanel, ui::MatrixApp};
    let curve = line("row", [0., 0., 0.], [30., 0., 0.]);
    let curve_id = curve.id;
    let mut document = Document::with_template_tolerance("gem links panel");
    document.entities.insert(curve_id, curve);
    let mut app = MatrixApp::new(document).unwrap();
    let gems = place_on_line(&mut app.controller, curve_id, "Spacing=10");
    assert!(gems.len() > 1);
    app.controller.select_objects(&[gems[0]]).unwrap();
    let before = app.controller.document().entities.clone();
    app.controller.submit("_GemLinks").unwrap();
    let report = app.controller.gem_edits_report_text().unwrap();
    assert_eq!(report.lines().count(), 1);
    assert!(report.contains(&curve_id.to_string()) && report.contains("curve"));
    assert_eq!(ToolPanel::from_key("lamynus-gem-placement-links"), Some(ToolPanel::GemLinks));
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, ..Default::default() };
    let mut warm = ctx.run_ui(input(), |ui| app.show(ui));
    warm.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    assert!(output.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text.contains("Gem Placement Links"))));
    output.textures_delta.clear();
    let path = std::env::temp_dir().join(format!("lamynus-gem-links-{}.txt", ObjectId::new()));
    app.controller.select_objects(&[gems[1]]).unwrap();
    app.controller.submit(&format!("File={}", path.display())).unwrap();
    app.controller.submit("").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), report);
    std::fs::remove_file(path).unwrap();
    assert!(app.controller.gem_edits_session().is_none());
    assert_eq!(app.controller.document().entities, before);
    app.controller.select_objects(&[gems[0]]).unwrap();
    app.controller.submit("_GemLinks").unwrap();
    app.controller.select_objects(&[curve_id]).unwrap();
    app.controller.numeric_move([0., 1., 0.]).unwrap();
    let mut stale = ctx.run_ui(input(), |ui| app.show(ui));
    assert!(stale.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text.contains("Document changed; reopen"))));
    stale.textures_delta.clear();
    app.controller.gem_edits_cancel();
}

#[test]
fn authored_lamynus_style_updates_curve_preview_and_undoes() {
    for (name, shape, length, width) in [
        ("Lamynus Oval 3 x 2", GemShape::Oval, 3., 2.),
        ("Lamynus Emerald 4 x 3", GemShape::Emerald, 4., 3.),
        ("Lamynus Pear 4 x 3", GemShape::Pear, 4., 3.),
        ("Lamynus Marquise 4 x 2", GemShape::Marquise, 4., 2.),
        ("Lamynus Heart 3 x 3", GemShape::Heart, 3., 3.),
    ] {
    let curve = line("row", [0., 0., 0.], [12., 0., 0.]);
    let curve_id = curve.id;
    let mut controller = controller_with(vec![curve]);
    controller.select_objects(&[curve_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("Style={name}")).unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    assert_eq!(preview.spec.shape, shape);
    assert!((preview.spec.length_mm - length).abs() < 1e-9);
    assert!((preview.spec.width_mm - width).abs() < 1e-9);
    assert_eq!(controller.document().entities.len(), 1);
    controller.submit("").unwrap();
    assert!(gem_ids(&controller).iter().all(|id| record(&controller, *id).spec.shape == shape));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    }
}

#[test]
fn the_row_previews_without_an_object_and_applies_in_one_transaction() {
    let line = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    assert!(controller.is_running());
    controller.submit("Size=6").unwrap();
    controller.submit("Step=8").unwrap();
    let preview = controller.gem_placement_session().expect("session").preview_count();
    assert_eq!(preview, 13, "explicit 8 mm centre step starts at 0 and ends at 96");
    assert_eq!(
        controller.document().entities.len(),
        1,
        "a preview never inserts an object"
    );
    controller.submit("Step=10").expect("spacing");
    assert_eq!(
        controller.gem_placement_session().expect("session").preview_count(),
        11
    );
    controller.submit("").expect("apply");
    assert!(!controller.is_running());
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 11);
    for id in &gems {
        let entity = &controller.document().entities[id];
        assert!(matches!(entity.geometry, Geometry::Mesh(_)));
        let link = link(&controller, *id);
        assert_eq!(link.source, PlacementSource::Curve { id: line_id });
        assert_eq!(link.state, lamynus_core::gem_placement::LinkState::Active);
        assert!(link.arc_length_mm >= 0.0 && link.arc_length_mm <= 100.0);
    }
    // One transaction: a single Undo removes the whole row and a single Redo restores it.
    controller.undo().expect("undo");
    assert!(gem_ids(&controller).is_empty());
    assert_eq!(controller.document().entities.len(), 1);
    controller.redo().expect("redo");
    assert_eq!(gem_ids(&controller).len(), 11);
}

#[test]
fn the_advanced_tool_tapers_the_row_from_the_start_size_to_the_end_size() {
    let line = line("path", [0.0, 0.0, 0.0], [90.0, 0.0, 0.0]);
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    controller
        .dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd)
        .expect("advanced");
    controller.submit("Start=0").unwrap();
    controller.submit("End=100").unwrap();
    controller.submit("Step=30").expect("centre step");
    controller.submit("Size=6").expect("start size");
    controller.submit("EndSize=2").expect("end size");
    controller.submit("").expect("apply");
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 4, "0/30/60/90 mm");
    let mut row: Vec<(f64, f64)> = gems
        .iter()
        .map(|id| {
            (
                link(&controller, *id).arc_length_mm,
                record(&controller, *id).spec.length_mm,
            )
        })
        .collect();
    row.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert!((row[0].1 - 6.0).abs() < 1.0e-9, "the first stone keeps the start size");
    assert!((row[3].1 - 2.0).abs() < 1.0e-9, "the last stone reaches the end size");
    assert!(
        row.windows(2).all(|pair| pair[0].1 >= pair[1].1 - 1.0e-9),
        "the taper is monotonic: {row:?}"
    );
}

#[test]
fn cancel_drops_the_session_and_leaves_no_phantom() {
    let line = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    controller.submit("Cancel").expect("cancel");
    assert!(!controller.is_running());
    assert_eq!(controller.document().entities.len(), 1);
    assert_eq!(controller.prompt(), "Command: ");
}

#[test]
fn the_command_can_pick_a_curve_after_starting() {
    let path = line("a", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    assert!(controller.submit("").is_err());
    controller.gem_placement_pick_target(path_id).unwrap();
    assert!(controller.gem_placement_needs_target().is_none());
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0);
}

#[test]
fn gem_count_surface_pull_preserves_offsets_and_tracks_the_guide() {
    let path = line("path", [10.0, 20.0, 5.0], [90.0, 20.0, 5.0]);
    let target = line("target", [10.0, 30.0, 9.0], [90.0, 30.0, 9.0]);
    let guide = plane("guide", 0.0);
    let (path_id, target_id, guide_id) = (path.id, target.id, guide.id);
    let mut controller = controller_with(vec![path, target, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| (s.point[2] - 5.0).abs() < 1e-8));
    controller.submit("Pull=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.point[2].abs() < 1e-8));
    controller.submit("ZOffset=2").unwrap();
    controller.submit("Flip=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| (s.point[2] + 2.0).abs() < 1e-8));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 5);
    assert!(gems.iter().all(|id| link(&controller, *id).surface_pull));
    let file = std::env::temp_dir().join(format!("lamynus-count-pull-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    controller = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("MoveZ 3").unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in &gems { assert!((controller.document().entities[id].placement.0[2][3] - 1.0).abs() < 1e-8); }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        assert!((controller.document().entities[&id].placement.0[2][3] - 1.0).abs() < 1e-8);
        assert!(link(&controller, id).surface_pull);
    }
}

#[test]
fn gem_count_surface_guide_changed_after_preview_refuses_apply() {
    let path = line("path", [10.0, 20.0, 5.0], [90.0, 20.0, 5.0]);
    let surface = plane("guide", 0.0);
    let (path_id, guide_id) = (path.id, surface.id);
    let mut controller = controller_with(vec![path, surface]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    controller.delete_objects(&[guide_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_surface_guide_uses_normal_and_survives_save_follow_flow() {
    let path = line("path", [0.0, 0.0, 10.0], [100.0, 0.0, 10.0]);
    let target = line("target", [0.0, -5.0, 10.0], [100.0, -5.0, 10.0]);
    let surface = lamynus_core::surface_kernel::plane([0.0, 10.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 100.0, 100.0, &Limits::default()).unwrap();
    let guide = Entity::new("surface", Geometry::Surface(surface), None);
    let (path_id, target_id, guide_id) = (path.id, target.id, guide.id);
    let mut controller = controller_with(vec![path, target, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    controller.submit("Count=3").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[1] < -0.999));
    controller.submit("Flip=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[1] > 0.999));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let file = std::env::temp_dir().join(format!("lamynus-count-surface-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    controller = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        assert!(controller.document().entities[&id].placement.0[1][2] > 0.999);
        let saved = link(&controller, id);
        assert_eq!(saved.orientation_guide, Some(guide_id));
        assert!(saved.orientation_guide_is_surface);
    }
}

#[test]
fn gem_count_surface_guide_uses_trim_boundary_for_projection_in_hole() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut guide = plane("trimmed guide", 0.0);
    let Geometry::Surface(surface) = &guide.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let uv = |x: f64, y: f64| [u[0] + x * (u[1] - u[0]), v[0] + y * (v[1] - v[0])];
    let trim = TrimmedSurface { underlying: surface.clone(),
        outer: vec![uv(0., 0.), uv(1., 0.), uv(1., 1.), uv(0., 1.)],
        inners: vec![vec![uv(0.4, 0.4), uv(0.4, 0.6), uv(0.6, 0.6), uv(0.6, 0.4)]], reversed: false };
    set_trimmed_surface(&mut guide, &trim, &Limits::default()).unwrap();
    let path = line("path", [45.0, 50.0, 10.0], [55.0, 50.0, 10.0]);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    controller.submit("Count=1").unwrap();
    controller.submit("Pull=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[2] > 0.999));
    let point = controller.gem_placement_session().unwrap().plans[0].stations[0].point;
    assert!(point[2].abs() < 1e-8);
    assert!([point[0], point[1]].iter().any(|value| (value - 40.0).abs() < 1e-5 || (value - 60.0).abs() < 1e-5));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert!(!gems.is_empty());
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    assert!(gems.iter().all(|id| controller.document().entities[id].placement.0[2][2] > 0.999));
    let after = controller.document().entities[&gems[0]].placement.point([0.0; 3]).unwrap();
    assert!(after.iter().zip(point).all(|(a,b)| (a-b).abs() < 1e-6));
}

#[test]
fn gem_count_curve_guide_varies_direction_at_each_station() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let guide = line("diagonal", [0.0, 10.0, 0.0], [100.0, 10.0, 100.0]);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Curve").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(stations.len(), 5);
    for station in stations {
        let x = station.point[0];
        let length = (100.0 + x * x / 4.0).sqrt();
        assert!((station.axis[1] + 10.0 / length).abs() < 1e-7);
        assert!((station.axis[2] + x / 2.0 / length).abs() < 1e-7);
    }
    assert!((stations[0].axis[2] - stations[4].axis[2]).abs() > 0.01);
}

#[test]
fn gem_count_curve_guide_deleted_after_preview_refuses_apply() {
    let path = line("path", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let guide = line("guide", [0.0, 10.0, 0.0], [40.0, 10.0, 0.0]);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Curve").unwrap();
    controller.delete_objects(&[guide_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_curve_guide_is_recomputed_for_follow_and_flow() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let guide = line("guide", [0.0, 10.0, 0.0], [100.0, 10.0, 0.0]);
    let target = line("target", [0.0, 20.0, 0.0], [100.0, 20.0, 0.0]);
    let (path_id, guide_id, target_id) = (path.id, guide.id, target.id);
    let mut controller = controller_with(vec![path, guide, target]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Curve").unwrap();
    controller.submit("Count=3").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().all(|station| station.axis[1] < -0.999));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    for id in &gems {
        let saved = link(&controller, *id);
        assert_eq!(saved.orientation_guide, Some(guide_id));
        assert!(saved.orientation_guide_is_curve);
    }
    let file = std::env::temp_dir().join(format!("lamynus-count-guide-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    controller = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("MoveY -20").unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in &gems { assert!(controller.document().entities[id].placement.0[1][2] > 0.999); }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        assert!(controller.document().entities[&id].placement.0[1][2] > 0.999);
        assert_eq!(link(&controller, id).orientation_guide, Some(guide_id));
        assert!(link(&controller, id).orientation_guide_is_curve);
    }
}

#[test]
fn gem_count_tilt_and_roll_use_independent_axes_and_survive_follow_flow() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let target = line("target", [0.0, 20.0, 0.0], [100.0, 20.0, 0.0]);
    let (path_id, target_id) = (path.id, target.id);
    let mut controller = controller_with(vec![path, target]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Position=20", "Count=3", "Tilt=90", "Roll=90"] { controller.submit(option).unwrap(); }
    let station = &controller.gem_placement_session().unwrap().plans[0].stations[0];
    let m = station.transform.0;
    let expected = [[0.0, -1.0, 0.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]];
    for row in 0..3 { for col in 0..3 { assert!((m[row][col] - expected[row][col]).abs() < 1e-8); } }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    for id in &gems { assert_eq!(link(&controller, *id).tilt_deg, 90.0); }
    let file = std::env::temp_dir().join(format!("lamynus-count-tilt-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    controller = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        let actual = controller.document().entities[&id].placement.0;
        for row in 0..3 { for col in 0..3 { assert!((actual[row][col] - expected[row][col]).abs() < 1e-8); } }
        assert_eq!(link(&controller, id).tilt_deg, 90.0);
    }
}

#[test]
fn gem_count_explicit_selected_stone_overrides_remembered_shape() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let oval = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 8.0, 4.0, 3.0).unwrap();
    let mut gem = Entity::new("oval", Geometry::Mesh(build_mesh(&oval).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(oval).as_extension().unwrap());
    let gem_id = gem.id;
    let mut controller = controller_with(vec![path, gem]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("TaperGems=On").unwrap();
    controller.submit("EndSize=1").unwrap();
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[path_id, gem_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.spec.shape, GemShape::Oval);
    assert_eq!(session.spec.length_mm, 8.0);
    assert_eq!(session.end_spec.as_ref().unwrap().shape, GemShape::Oval);
    assert!((session.end_spec.as_ref().unwrap().length_mm - 1.0).abs() < 1e-9);
}

#[test]
fn gem_count_remembers_parameters_between_invocations_without_reusing_source() {
    let first = line("first", [10.0, 0.0, 0.0], [10.0, 100.0, 0.0]);
    let second = line("second", [20.0, 0.0, 0.0], [20.0, 100.0, 0.0]);
    let (first_id, second_id) = (first.id, second.id);
    let mut controller = controller_with(vec![first, second]);
    controller.select_objects(&[first_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Size=4", "Count=3", "Position=20", "Spacing=0.7", "CuletDir=Down", "TaperGems=On", "EndSize=2", "Tilt=20", "Roll=30"] {
        controller.submit(option).unwrap();
    }
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[second_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.plans[0].curve, Some(second_id));
    assert_eq!(session.count, Some(3));
    assert_eq!(session.count_position, 20.0);
    assert!((session.gap_mm - 0.7).abs() < 1e-9);
    assert!((session.spec.length_mm - 4.0).abs() < 1e-9);
    assert!((session.end_spec.as_ref().unwrap().length_mm - 2.0).abs() < 1e-9);
    assert_eq!(session.count_tilt_deg, 20.0);
    assert_eq!(session.params.rotation_deg, 30.0);
    assert!(session.plans[0].stations.iter().all(|station| station.axis[0] > 0.9), "orientation resets to Y axis before tilt");
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.select_objects(&[first_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().count, Some(3));
    controller.submit("Reset").unwrap();
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[second_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.count, Some(5));
    assert_eq!(session.spec.length_mm, 2.0);
    assert_eq!(session.count_position, 50.0);
    assert_eq!(session.count_tilt_deg, 0.0);
    assert_eq!(session.params.rotation_deg, 0.0);
}

#[test]
fn gem_count_shape_choice_preserves_tapered_diameters_and_updates_preview() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "Size=6", "Count=3", "TaperGems=On", "EndSize=3"] {
        controller.submit(option).unwrap();
    }
    let oval = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 8.0, 4.0, 3.0).unwrap();
    controller.gem_count_set_shape(oval).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.spec.shape, GemShape::Oval);
    assert!((session.spec.length_mm - 6.0).abs() < 1e-9);
    assert!((session.spec.width_mm - 3.0).abs() < 1e-9);
    assert!((session.end_spec.as_ref().unwrap().length_mm - 3.0).abs() < 1e-9);
    assert!(session.plans[0].stations.iter().all(|station| station.spec.shape == GemShape::Oval));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    assert!(gems.iter().all(|id| record(&controller, *id).spec.shape == GemShape::Oval));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_copy_keeps_builder_open_and_undoes_each_row() {
    let path = line("path", [0.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Count=3", "Position=10"] { controller.submit(option).unwrap(); }
    let first: Vec<_> = controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.point).collect();
    controller.submit("Copy").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    assert!(controller.is_running());
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 3);
    controller.submit("YOffset=3").unwrap();
    let second: Vec<_> = controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.point).collect();
    assert!(first.iter().zip(&second).all(|(a,b)| (b[1] - a[1] - 3.0).abs() < 1e-8));
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 6);
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.redo().unwrap();
    controller.redo().unwrap();
    assert_eq!(gem_ids(&controller).len(), 6);
}

#[test]
fn gem_count_reset_restores_defaults_without_losing_curve() {
    let path = line("path", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Count=3", "Position=20", "Size=4", "Spacing=1", "CuletDir=Down", "Flip=On", "YOffset=2", "TaperGems=On", "EndSize=2"] {
        controller.submit(option).unwrap();
    }
    controller.submit("Reset").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.count, Some(5));
    assert_eq!(session.count_position, 50.0);
    assert_eq!(session.spec.length_mm, 2.0);
    assert_eq!(session.gap_mm, 0.2);
    assert!(session.end_spec.is_none());
    assert_eq!(session.count_start_y, 0.0);
    assert!(!session.count_flip);
    assert_eq!(session.plans[0].curve, Some(path_id));
    assert_eq!(session.preview_count(), 5);
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_closed_curve_stops_before_overlapping_the_first_stone() {
    let path = Entity::new("circle", Geometry::Curve(Curve::Circle {
        center: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], radius: 2.0,
        domain: [0.0, std::f64::consts::TAU], angle_domain: None,
    }), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("CuletDir=Down").unwrap();
    controller.submit("Count=15").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!((3..15).contains(&stations.len()));
    let a = stations.first().unwrap().point;
    let b = stations.last().unwrap().point;
    let distance = a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt();
    assert!(distance >= 2.2 - 1e-8);
}

#[test]
fn gem_count_partial_tapered_offsets_survive_follow() {
    let path = line("short path", [0.0, 0.0, 0.0], [7.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "CuletDir=Down", "TaperYOffset=On", "EndYOffset=4"] {
        controller.submit(option).unwrap();
    }
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(stations.len(), 4);
    let preview: Vec<_> = stations.iter().map(|s| s.point).collect();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let mut after: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement.point([0.0; 3]).unwrap()).collect();
    after.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (a, b) in after.iter().zip(preview) {
        assert!(a.iter().zip(b).all(|(x, y)| (*x - y).abs() < 1e-6));
    }
}

#[test]
fn gem_count_y_axis_orientation_and_flip_survive_follow() {
    let path = line("path", [10.0, 0.0, 0.0], [10.0, 40.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().all(|station| station.axis[0] > 0.999));
    controller.submit("Flip=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|station| station.axis[0] < -0.999));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 5);
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        assert!(controller.document().entities[&id].placement.0[0][2] < -0.999);
        assert_eq!(link(&controller, id).curve_orientation, Some(lamynus_core::gem_placement::Orientation::TowardYAxis { flipped: true }));
    }
}

#[test]
fn gem_count_defaults_preview_and_keep_partial_rows_on_short_curves() {
    let path = line("path", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.count, Some(5));
    assert_eq!(session.count_position, 50.0);
    assert_eq!(session.spec.length_mm, 2.0);
    assert_eq!(session.gap_mm, 0.2);
    assert_eq!(session.preview_count(), 3);
    let arcs: Vec<_> = session.plans[0].stations.iter().map(|s| s.arc_length_mm).collect();
    for (actual, expected) in arcs.iter().zip([5.0, 7.2, 9.4]) {
        assert!((actual - expected).abs() < 1e-5);
    }
    controller.submit("Direction=Start").unwrap();
    let session = controller.gem_placement_session().unwrap();
    let arcs: Vec<_> = session.plans[0].stations.iter().map(|s| s.arc_length_mm).collect();
    for (actual, expected) in arcs.iter().zip([5.0, 2.8, 0.6]) {
        assert!((actual - expected).abs() < 1e-5);
    }
    assert_eq!(arcs.len(), 3);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn the_count_tool_fits_the_row_between_the_curve_ends() {
    let line = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    controller
        .dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd)
        .expect("count on curve");
    controller.submit("Count=Auto").unwrap();
    controller.submit("Size=6").expect("size");
    controller.submit("Gap=2").expect("gap");
    controller.submit("").expect("apply");
    assert_eq!(gem_ids(&controller).len(), 12, "6 mm stones with a 2 mm gap fit 12");
    let mut arcs: Vec<f64> = gem_ids(&controller)
        .iter()
        .map(|id| link(&controller, *id).arc_length_mm)
        .collect();
    arcs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((arcs[0] - 3.0).abs() < 1.0e-6, "the first stone clears the end");
    assert!((arcs[11] - 91.0).abs() < 1.0e-6, "the last stone clears the end");
}

#[test]
fn gem_count_places_requested_number_from_position_in_either_direction() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("Size=6").unwrap();
    controller.submit("Spacing=2").unwrap();
    controller.submit("Count=3").unwrap();
    controller.submit("Position=20").unwrap();
    let arcs = |controller: &Controller| controller.gem_placement_session().unwrap().plans[0]
        .stations.iter().map(|s| s.arc_length_mm).collect::<Vec<_>>();
    let forward = arcs(&controller);
    for (actual, expected) in forward.iter().zip([20.0,28.0,36.0]) { assert!((actual - expected).abs() < 1e-5); }
    controller.submit("Position=80").unwrap();
    controller.submit("Direction=Start").unwrap();
    let backward = arcs(&controller);
    for (actual, expected) in backward.iter().zip([80.0,72.0,64.0]) { assert!((actual - expected).abs() < 1e-5); }
    controller.submit("Count=1000").unwrap();
    assert!((10..=11).contains(&arcs(&controller).len()));
    controller.submit("Count=3").unwrap();
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller).len(), 0);
}

#[test]
fn gem_count_preserves_selected_oval_shape_when_resized() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let spec = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap();
    let mut gem = Entity::new("oval", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let gem_id = gem.id;
    let mut controller = controller_with(vec![path, gem]);
    controller.select_objects(&[path_id, gem_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=9").unwrap();
    let spec = &controller.gem_placement_session().unwrap().spec;
    assert_eq!(spec.shape, GemShape::Oval);
    assert!((spec.length_mm - 9.0).abs() < 1e-9);
    assert!((spec.width_mm - 6.0).abs() < 1e-9);
}

#[test]
fn gem_count_taper_keeps_count_and_clearance_in_preview_and_commit() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Position=0").unwrap();
    controller.submit("CuletDir=Down").unwrap();
    controller.submit("Size=6").unwrap();
    controller.submit("Spacing=1").unwrap();
    controller.submit("Count=3").unwrap();
    controller.submit("TaperGems=On").unwrap();
    controller.submit("EndSize=2").unwrap();
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert_eq!(plan.stations.len(), 3);
    for (station, (diameter, arc)) in plan.stations.iter().zip([(6.0,0.0),(4.0,6.0),(2.0,10.0)]) {
        assert!((station.spec.length_mm - diameter).abs() < 1e-9);
        assert!((station.arc_length_mm - arc).abs() < 1e-5);
    }
    assert!(controller.submit("Count=Auto").is_err());
    controller.submit("").unwrap();
    let mut sizes: Vec<_> = gem_ids(&controller).iter().map(|id| record(&controller, *id).spec.length_mm).collect();
    sizes.sort_by(f64::total_cmp);
    assert_eq!(sizes, [2.0, 4.0, 6.0]);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_taper_spacing_scales_the_gap_between_neighbors() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "CuletDir=Down", "Size=6", "Spacing=1", "Count=3", "TaperGems=On", "EndSize=2", "TaperSpacing=On"] {
        controller.submit(option).unwrap();
    }
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    let arcs: Vec<_> = plan.stations.iter().map(|s| s.arc_length_mm).collect();
    for (actual, expected) in arcs.iter().zip([0.0, 6.25, 10.0]) { assert!((actual - expected).abs() < 1e-5); }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_taper_z_preserves_clearance_preview_and_committed_offsets() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "CuletDir=Down", "Size=6", "Spacing=1", "Count=3", "TaperZOffset=On", "EndZOffset=6"] {
        controller.submit(option).unwrap();
    }
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    let expected_x = 40.0_f64.sqrt();
    for (index, station) in plan.stations.iter().enumerate() {
        assert!((station.point[0] - expected_x * index as f64).abs() < 1e-5);
        assert!((station.point[2] - 3.0 * index as f64).abs() < 1e-9);
        assert!((station.z_offset_mm - 3.0 * index as f64).abs() < 1e-9);
    }
    controller.submit("").unwrap();
    let mut points: Vec<_> = gem_ids(&controller).iter().map(|id|
        controller.document().entities[id].placement.point([0.0; 3]).unwrap()).collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (index, point) in points.iter().enumerate() {
        assert!((point[0] - expected_x * index as f64).abs() < 1e-5);
        assert!((point[2] - 3.0 * index as f64).abs() < 1e-9);
    }
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_taper_y_is_persisted_and_follow_keeps_it() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let target = line("target", [0.0, 50.0, 0.0], [100.0, 50.0, 0.0]);
    let target_id = target.id;
    let mut controller = controller_with(vec![path, target]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "CuletDir=Down", "Size=6", "Spacing=1", "Count=3", "TaperYOffset=On", "EndYOffset=4"] {
        controller.submit(option).unwrap();
    }
    let preview = &controller.gem_placement_session().unwrap().plans[0].stations;
    for (index, station) in preview.iter().enumerate() {
        assert!((station.point[0] - 45.0_f64.sqrt() * index as f64).abs() < 1e-5);
        assert!((station.point[1] - 2.0 * index as f64).abs() < 1e-9);
    }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let mut originals: Vec<_> = gems.iter().map(|id| {
        let entity = &controller.document().entities[id];
        let point = entity.placement.point([0.0; 3]).unwrap();
        let persisted = link(&controller, *id);
        assert!((persisted.y_offset_mm - point[1]).abs() < 1e-9);
        assert_eq!(PlacementLink::from_json(&persisted.to_json().unwrap()).unwrap(), persisted);
        (*id, point)
    }).collect();
    originals.sort_by(|a,b| a.0.cmp(&b.0));
    let filename = std::env::temp_dir().join(format!("lamynus-gem-y-offset-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    controller = reopened.unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, point) in &originals {
        let after = controller.document().entities[id].placement.point([0.0; 3]).unwrap();
        assert!(after.iter().zip(point).all(|(a,b)| (*a - *b).abs() < 1e-5));
    }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, point) in &originals {
        let after = controller.document().entities[id].placement.point([0.0; 3]).unwrap();
        assert!((after[1] - point[1] - 50.0).abs() < 1e-5);
        assert!((link(&controller, *id).y_offset_mm - point[1]).abs() < 1e-9);
    }
}

#[test]
fn gem_count_places_table_or_culet_on_curve_with_tapered_stones() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "CuletDir=Down", "Size=6", "Count=3", "TaperGems=On", "EndSize=2", "ZOffset=1", "Placement=Table"] {
        controller.submit(option).unwrap();
    }
    for station in &controller.gem_placement_session().unwrap().plans[0].stations {
        let height = station.spec.girdle_mm * 0.5 + station.spec.crown_height_mm;
        let table = station.transform.point([0.0, 0.0, height]).unwrap();
        assert!((table[2] - 1.0).abs() < 1e-9);
    }
    controller.submit("Placement=Culet").unwrap();
    for station in &controller.gem_placement_session().unwrap().plans[0].stations {
        let height = -station.spec.girdle_mm * 0.5 - station.spec.pavilion_depth_mm;
        let culet = station.transform.point([0.0, 0.0, height]).unwrap();
        assert!((culet[2] - 1.0).abs() < 1e-9);
    }
    controller.submit("").unwrap();
    for id in gem_ids(&controller) {
        let entity = &controller.document().entities[&id];
        let spec = record(&controller, id).spec;
        let height = -spec.girdle_mm * 0.5 - spec.pavilion_depth_mm;
        let culet = entity.placement.point([0.0, 0.0, height]).unwrap();
        assert!((culet[2] - 1.0).abs() < 1e-9);
        assert!((link(&controller, id).z_offset_mm - entity.placement.point([0.0; 3]).unwrap()[2]).abs() < 1e-9);
    }
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_refuses_to_apply_when_culet_point_is_deleted_after_preview() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let point = Entity::new("culet point", Geometry::Point([0.0, 10.0, 0.0]), None);
    let (path_id, point_id) = (path.id, point.id);
    let mut controller = controller_with(vec![path, point]);
    controller.select_objects(&[path_id, point_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Size=2", "Count=3", "CuletDir=Point"] { controller.submit(option).unwrap(); }
    controller.delete_objects(&[point_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_count_point_direction_survives_save_follow_and_flow() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let target = line("target", [0.0, 20.0, 0.0], [100.0, 20.0, 0.0]);
    let point = Entity::new("culet point", Geometry::Point([0.0, 10.0, 0.0]), None);
    let (path_id, target_id, point_id) = (path.id, target.id, point.id);
    let mut controller = controller_with(vec![path, target, point]);
    controller.select_objects(&[path_id, point_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Size=2", "Count=3", "CuletDir=Point"] { controller.submit(option).unwrap(); }
    let preview = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(preview.iter().all(|station| station.axis[1] < -0.999));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    for id in &gems { assert_eq!(link(&controller, *id).orientation_guide, Some(point_id)); }
    let file = std::env::temp_dir().join(format!("lamynus-gem-point-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    controller = Controller::from_file(&file, Limits::default()).unwrap();
    std::fs::remove_file(file).unwrap();
    controller.select_objects(&[point_id]).unwrap();
    controller.submit("MoveY -20").unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in &gems {
        assert_eq!(link(&controller, *id).orientation_guide, Some(point_id));
        assert!(controller.document().entities[id].placement.0[1][2] > 0.999);
    }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        assert_eq!(link(&controller, id).orientation_guide, Some(point_id));
        assert!(controller.document().entities[&id].placement.0[1][2] > 0.999);
    }
}

#[test]
fn gem_count_f4_flip_and_roll_survive_follow_and_flow() {
    fn circle(x: f64) -> Entity {
        Entity::new("circle", Geometry::Curve(Curve::Circle {
            center: [x,0.0,0.0], x: [1.0,0.0,0.0], y: [0.0,1.0,0.0], radius: 10.0,
            domain: [0.0, std::f64::consts::TAU], angle_domain: None,
        }), None)
    }
    let source = circle(0.0);
    let target = circle(20.0);
    let (source_id, target_id) = (source.id, target.id);
    let mut controller = controller_with(vec![source, target]);
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=0", "Size=2", "Count=3", "CuletDir=F4", "Flip=On", "Rotate=25"] {
        controller.submit(option).unwrap();
    }
    let preview = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!((preview[0].axis[0] + 1.0).abs() < 1e-8);
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    for id in &gems {
        let saved = link(&controller, *id);
        assert_eq!(saved.curve_orientation, Some(lamynus_core::gem_placement::Orientation::TowardOrigin { flipped: true }));
        assert_eq!(saved.spin_deg, Some(25.0));
    }
    let before: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    let file = std::env::temp_dir().join(format!("lamynus-gem-frame-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&file).unwrap();
    let reopened = Controller::from_file(&file, Limits::default());
    std::fs::remove_file(file).unwrap();
    controller = reopened.unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in before {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-7); } }
    }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for id in gems {
        let link = link(&controller, id);
        assert_eq!(link.source, PlacementSource::Curve { id: target_id });
        assert_eq!(link.curve_orientation, Some(lamynus_core::gem_placement::Orientation::TowardOrigin { flipped: true }));
        assert_eq!(link.spin_deg, Some(25.0));
        let matrix = controller.document().entities[&id].placement.0;
        let dot = matrix[0][2] * matrix[0][3] + matrix[1][2] * matrix[1][3];
        assert!(dot < -1e-6, "flipped table axis points towards F4");
    }
}

#[test]
fn list_builder_offsets_rotation_copy_and_follow_preserve_the_row() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Position=10", "Sizes=4,3,2", "CuletDir=Down", "YOffset=1", "TaperYOffset=On", "EndYOffset=3", "ZOffset=1", "TaperZOffset=On", "EndZOffset=2", "Tilt=30", "Roll=20"] {
        controller.submit(option).unwrap();
    }
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(stations.len(), 3);
    for (index, station) in stations.iter().enumerate() {
        assert!((station.point[1] - (1.0 + index as f64)).abs() < 1e-8);
        assert!((station.point[2] - (1.0 + index as f64 * 0.5)).abs() < 1e-8);
    }
    controller.submit("Copy").unwrap();
    assert!(controller.is_running());
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    let before: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.submit("Reset").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
    controller.submit("Cancel").unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in before {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-7); } }
        assert_eq!(link(&controller, id).tilt_deg, 30.0);
    }
}

#[test]
fn list_builder_remembers_parameters_without_remembering_the_curve() {
    let first = line("first", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let second = line("second", [0.0, 20.0, 0.0], [100.0, 20.0, 0.0]);
    let (first_id, second_id) = (first.id, second.id);
    let mut controller = controller_with(vec![first, second]);
    controller.select_objects(&[first_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["Sizes=4,3,2", "Position=20", "Spacing=0.7", "Tilt=20", "CuletDir=Down", "Cancel"] {
        controller.submit(option).unwrap();
    }
    controller.select_objects(&[second_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.plans[0].stations.len(), 3);
    assert!((session.plans[0].stations[0].point[1] - 20.0).abs() < 1e-8);
    assert!((session.list_position - 20.0).abs() < 1e-8);
    assert!((session.gap_mm - 0.7).abs() < 1e-8);
    assert!((session.count_tilt_deg - 20.0).abs() < 1e-8);
    controller.submit("Reset").unwrap();
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[first_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
}

#[test]
fn list_picks_multiple_gems_in_viewport_order_then_reorders_and_removes() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};

    let path = line("path", [-8., 0., 0.], [8., 0., 0.]);
    let mut doc = Document::with_template_tolerance("list picks");
    let rail = path.id;
    doc.entities.insert(rail, path);
    for (x, diameter) in [(-5., 1.), (0., 2.), (5., 3.)] {
        let spec = GemSpec::round(diameter, diameter * 0.62).unwrap();
        let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.placement = Transform::translation([x, 4., 0.]);
        if x == 0. {
            for axis in 0..3 { gem.placement.0[axis][axis] = 1.25; }
        }
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem.id)).as_extension().unwrap());
        doc.entities.insert(gem.id, gem);
    }
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[rail]).unwrap();
    app.controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut out = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440., 960.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        out.textures_delta.clear();
        out.shapes
    };
    let click = |app: &mut MatrixApp, pos| {
        frame(app, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(app, vec![egui::Event::PointerButton { pos, pressed, button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE }]);
        }
    };
    let label = |app: &mut MatrixApp, prefix: &str| {
        let pos = frame(app, vec![]).iter().rev().find_map(|item| match &item.shape {
            egui::Shape::Text(t) if t.galley.job.text.starts_with(prefix) &&
                item.clip_rect.contains(t.visual_bounding_rect().center()) => Some(t.visual_bounding_rect().center()),
            _ => None,
        }).unwrap_or_else(|| panic!("missing {prefix}"));
        click(app, pos);
    };
    let wheel = |app: &mut MatrixApp, dy| {
        frame(app, vec![egui::Event::PointerMoved(egui::pos2(95., 876.)), egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0., dy),
            modifiers: egui::Modifiers::NONE, phase: egui::TouchPhase::Move,
        }]);
        for _ in 0..12 { frame(app, vec![]); }
    };
    let key = |app: &mut MatrixApp, key| {
        for pressed in [true, false] {
            frame(app, vec![egui::Event::Key { key, physical_key: None, pressed,
                repeat: false, modifiers: egui::Modifiers::NONE }]);
        }
    };
    let sizes = |app: &MatrixApp| app.controller.gem_placement_session().unwrap()
        .preview_stations().map(|station| station.spec.length_mm).collect::<Vec<_>>();
    for _ in 0..5 { frame(&mut app, vec![]); }
    let view = ViewId::LookingDown;
    let rect = app.view_rects[&view];
    let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
    let camera = app.controller.workspace.views[&view].camera.clone();
    let stone = |x| {
        let p = camera.project([x, 4., 0.], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    label(&mut app, "Add Gems from Selection");
    for x in [5., 0., 0., -5., 0.] { click(&mut app, stone(x)); }
    assert!(sizes(&app).is_empty());
    key(&mut app, egui::Key::Enter);
    assert_eq!(sizes(&app), [3., 1., 2.5]);
    wheel(&mut app, -115.);
    label(&mut app, "Diamond Cut Round\n1.00");
    wheel(&mut app, -48.);
    label(&mut app, "↑");
    assert_eq!(sizes(&app), [1., 3., 2.5]);
    label(&mut app, "↓");
    assert_eq!(sizes(&app), [3., 1., 2.5]);
    label(&mut app, "×");
    assert_eq!(sizes(&app), [3., 2.5]);
    wheel(&mut app, 250.);
    label(&mut app, "Add Gems from Selection");
    click(&mut app, stone(-5.));
    key(&mut app, egui::Key::Escape);
    assert_eq!(sizes(&app), [3., 2.5]);
    key(&mut app, egui::Key::Enter);
    assert_eq!(app.controller.document().entities.len(), 6);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 4);
}

#[test]
fn list_builder_new_selection_replaces_remembered_stones() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let spec = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap();
    let mut stone = Entity::new("source gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    stone.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).as_extension().unwrap());
    let stone_id = stone.id;
    let mut controller = controller_with(vec![path, stone]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Sizes=4,3,2").unwrap();
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[path_id, stone_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(stations.len(), 1);
    assert_eq!(stations[0].spec.shape, GemShape::Oval);
    assert_eq!(stations[0].spec.length_mm, 6.0);
}

#[test]
fn list_builder_rejects_invalid_hidden_entries_before_and_after_curve_selection() {
    let path = line("short", [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let valid = GemSpec::round(2.0, 1.3).unwrap();
    let mut invalid = valid.clone();
    invalid.width_mm = -1.0;
    assert!(controller.gem_list_set_specs(vec![valid.clone(), invalid.clone()]).is_err());
    assert!(controller.gem_placement_session().unwrap().list_specs.is_empty());
    controller.gem_list_set_specs(vec![valid.clone()]).unwrap();
    controller.submit("Cancel").unwrap();
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    assert!(controller.gem_list_set_specs(vec![valid, invalid]).is_err());
    assert_eq!(controller.gem_placement_session().unwrap().list_specs.len(), 1);
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
}

#[test]
fn list_builder_rejects_deleted_orientation_guide_after_preview() {
    let path = line("path", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let guide = line("guide", [0.0, 10.0, 0.0], [40.0, 10.0, 0.0]);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Sizes=4,3,2").unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Curve").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[1] < -0.999));
    controller.delete_objects(&[guide_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn list_builder_surface_pull_uses_the_same_source() {
    let path = line("path", [10.0, 20.0, 5.0], [90.0, 20.0, 5.0]);
    let guide = plane("guide", 0.0);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Sizes=4,3,2").unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    controller.submit("Pull=On").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.point[2].abs() < 1e-8));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    assert!(gems.iter().all(|id| link(&controller, *id).surface_pull));
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    assert!(gems.iter().all(|id| controller.document().entities[id].placement.0[2][3].abs() < 1e-8));
}

#[test]
fn the_list_tool_places_heterogeneous_stones_in_order() {
    let line = line("path", [0.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    controller
        .dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd)
        .expect("list on curve");
    controller.submit("Sizes=6,5,4").expect("sizes");
    controller.submit("").expect("apply");
    let mut diameters: Vec<f64> = gem_ids(&controller)
        .iter()
        .map(|id| record(&controller, *id).spec.length_mm)
        .collect();
    diameters.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(diameters, vec![4.0, 5.0, 6.0]);
}

#[test]
fn list_preserves_selected_shapes_and_uses_girdle_clearance() {
    let path = line("path", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let path_id = path.id;
    let specs = [
        GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap(),
        GemSpec::from_outer_dimensions(GemShape::Baguette, GemCut::Diamond, 4.0, 2.0, 1.5).unwrap(),
    ];
    let mut stones = Vec::new();
    for spec in &specs {
        let mut entity = Entity::new("source gem", Geometry::Mesh(build_mesh(spec).unwrap().mesh), None);
        entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec.clone()).as_extension().unwrap());
        stones.push(entity);
    }
    let ids: Vec<_> = stones.iter().map(|entity| entity.id).collect();
    let mut objects = vec![path];
    objects.extend(stones);
    let mut controller = controller_with(objects);
    controller.select_objects(&[path_id, ids[0], ids[1]]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Spacing=0.5").unwrap();
    let session = controller.gem_placement_session().unwrap();
    let stations = &session.plans[0].stations;
    assert_eq!(stations.len(), 2);
    assert_eq!(stations[0].spec.shape, GemShape::Oval);
    assert_eq!(stations[1].spec.shape, GemShape::Baguette);
    assert!((stations[1].arc_length_mm - stations[0].arc_length_mm - 5.5).abs() < 0.1);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 4);
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller).len(), 2);
}

#[test]
fn list_edits_are_transactional_and_empty_list_has_no_preview() {
    let path = line("path", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
    assert_eq!(controller.gem_placement_session().unwrap().gap_mm, 0.2);
    let first = GemSpec::round(4.0, 2.6).unwrap();
    let second = GemSpec::round(3.0, 1.95).unwrap();
    controller.gem_list_set_specs(vec![first.clone(), second.clone()]).unwrap();
    assert!((controller.gem_placement_session().unwrap().plans[0].stations[0].arc_length_mm - 10.0).abs() < 1.0e-8);
    controller.submit("Position=25").unwrap();
    assert!((controller.gem_placement_session().unwrap().plans[0].stations[0].arc_length_mm - 5.0).abs() < 1.0e-8);
    controller.submit("Direction=Start").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations[1].arc_length_mm < stations[0].arc_length_mm);
    controller.gem_list_set_specs(vec![second.clone(), first.clone()]).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().plans[0].stations[0].spec.length_mm, 3.0);
    controller.submit("Spacing=100").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().plans[0].stations.len(), 1);
    assert!(controller.submit("Spacing=-1").is_err());
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.plans[0].stations.len(), 1);
    assert_eq!(session.list_specs[0].length_mm, 3.0);
    controller.gem_list_set_specs(Vec::new()).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
    controller.submit("Cancel").unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn list_can_choose_its_curve_after_the_command_opens() {
    let path = line("path", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    controller.gem_placement_pick_target(path_id).unwrap();
    controller.submit("Sizes=3,4").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 2);
}

#[test]
fn the_multi_tool_places_one_run_per_curve_in_one_transaction() {
    let a = line("a", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let b = line("b", [0.0, 20.0, 0.0], [40.0, 20.0, 0.0]);
    let (a_id, b_id) = (a.id, b.id);
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&[a_id, b_id]).expect("select");
    controller
        .dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd)
        .expect("multi");
    controller.submit("Start=0").unwrap();
    controller.submit("End=100").unwrap();
    controller.submit("Step=10").expect("centre step");
    controller.submit("").expect("apply");
    let gems = gem_ids(&controller);
    assert!(gems.len() >= 8, "one run per curve: {}", gems.len());
    let sources: BTreeSet<ObjectId> = gems
        .iter()
        .map(|id| link(&controller, *id).source.object())
        .collect();
    assert_eq!(sources, BTreeSet::from([a_id, b_id]));
    controller.undo().expect("undo");
    assert!(gem_ids(&controller).is_empty(), "multi is atomic");
}

#[test]
fn multi_square_and_hex_align_secondary_rows_to_primary_sections() {
    let primary = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let far = line("far", [0., 10., 0.], [40., 10., 0.]);
    // A longer secondary proves its stations are tied to the primary, not its own start.
    let near = line("near", [-5., 5., 0.], [45., 5., 0.]);
    let other = line("other", [0., -5., 0.], [40., -5., 0.]);
    let ids = [primary.id, far.id, near.id, other.id];
    let mut controller = controller_with(vec![primary, far, near, other]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    controller.submit("Start=0").unwrap();
    controller.submit("End=100").unwrap();
    controller.submit("Step=10").unwrap();
    let plans = &controller.gem_placement_session().unwrap().plans;
    let row = |id| plans.iter().find(|plan| plan.curve == Some(id)).unwrap();
    assert_eq!(row(ids[0]).stations.len(), 5);
    assert_eq!(row(ids[2]).stations.len(), 4);
    assert!((row(ids[2]).stations[0].point[0] - 5.).abs() < 1e-6);
    assert_eq!(row(ids[1]).stations.len(), 5);
    assert!(row(ids[1]).stations[0].point[0].abs() < 1e-6);
    assert!((row(ids[3]).stations[0].point[0] - 5.).abs() < 1e-6);
    controller.submit("Pattern=Square").unwrap();
    let plans = &controller.gem_placement_session().unwrap().plans;
    assert!(plans.iter().all(|plan| plan.stations.len() == 5));
    assert!(plans.iter().all(|plan| plan.stations[0].point[0].abs() < 1e-6));
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 20);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_arrow_variants_align_opposite_ends_over_multiple_rows() {
    let entities: Vec<_> = [0., 5., 10., 15., 20.].iter()
        .map(|y| line("row", [0., *y, 0.], [40., *y, 0.])).collect();
    let ids: Vec<_> = entities.iter().map(|e| e.id).collect();
    let mut controller = controller_with(entities);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Start=0", "End=100", "Step=10"] { controller.submit(option).unwrap(); }
    for (pattern, starts) in [("ArrowPos", [5., 0., 5., 0.]), ("ArrowNeg", [5., 10., 15., 20.])] {
        controller.submit(&format!("Pattern={pattern}")).unwrap();
        let plans = &controller.gem_placement_session().unwrap().plans;
        for (depth, (count, expected_x)) in [4, 4, 3, 3].into_iter().zip(starts).enumerate() {
            let row = plans.iter().find(|plan| plan.curve == Some(ids[depth + 1])).unwrap();
            assert_eq!(row.stations.len(), count, "{pattern} row {depth}");
            assert!((row.stations[0].point[0] - expected_x).abs() < 1e-6, "{pattern} row {depth}");
        }
    }
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_primary_range_and_spacing_modes_use_girdle_gap() {
    let a = line("primary", [0., 0., 0.], [100., 0., 0.]);
    let b = line("secondary", [0., 10., 0.], [100., 10., 0.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    let initial = &controller.gem_placement_session().unwrap().plans[0];
    assert!((initial.range[0] - 20.).abs() < 1e-7 && (initial.range[1] - 80.).abs() < 1e-7);
    for option in ["Pattern=Square", "Size=4", "Spacing=2", "End=82"] { controller.submit(option).unwrap(); }
    for (mode, pitch, diameter, start) in [("Spacing", 6.2, 4.0, 20.0), ("Gem", 6.2, 4.2, 20.0), ("Fixed", 6.0, 4.0, 21.0)] {
        controller.submit(&format!("SpacingMethod={mode}")).unwrap();
        let primary = &controller.gem_placement_session().unwrap().plans[0];
        assert_eq!(primary.stations.len(), 11);
        assert!(primary.gaps_mm.iter().all(|gap| (*gap - pitch).abs() < 1e-7));
        assert!((primary.stations[0].spec.length_mm - diameter).abs() < 1e-7);
        assert!((primary.stations[0].arc_length_mm - start).abs() < 1e-7);
    }
    controller.submit("Spacing=-0.1").unwrap();
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert!(plan.gaps_mm.iter().all(|gap| (*gap - 3.9).abs() < 1e-7));
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_scales_secondary_gems_from_cross_section_spacing() {
    let primary = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let secondary = line("sloped", [0., 5., 0.], [40., 9., 0.]);
    let ids = [primary.id, secondary.id];
    let mut controller = controller_with(vec![primary, secondary]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Start=0", "End=100", "Step=4", "Size=2", "Pattern=Square"] {
        controller.submit(option).unwrap();
    }
    let row = controller.gem_placement_session().unwrap().plans.iter()
        .find(|plan| plan.curve == Some(ids[1])).unwrap();
    let expected_width = 4.0 * (1.0_f64 + 0.1_f64.powi(2)).sqrt() - 2.0;
    assert_eq!(row.stations.len(), 11);
    assert!(row.stations.iter().all(|station| (station.spec.width_mm - expected_width).abs() < 1e-6));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert!(gems.iter().any(|id| link(&controller, *id).x_offset_mm.abs() > 1e-4));
    let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in placements {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn flow_preserves_tangent_offset_through_refresh_and_undo() {
    let primary = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let secondary = line("sloped", [0., 5., 0.], [40., 9., 0.]);
    let target = line("target", [0., 20., 0.], [40., 24., 0.]);
    let ids = [primary.id, secondary.id, target.id];
    let mut controller = controller_with(vec![primary, secondary, target]);
    controller.select_objects(&ids[..2]).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Start=0", "End=100", "Step=4", "Size=2", "Pattern=Square"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let gem = gem_ids(&controller).into_iter().find(|id| link(&controller, *id).x_offset_mm.abs() > 1e-4).unwrap();
    let old = controller.document().entities[&gem].clone();
    let old_offset = link(&controller, gem).x_offset_mm;
    controller.select_objects(&[gem, ids[2]]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let flowed = controller.document().entities[&gem].placement;
    assert!((link(&controller, gem).x_offset_mm - old_offset).abs() < 1e-9);
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let refreshed = controller.document().entities[&gem].placement;
    for row in 0..3 { for col in 0..4 { assert!((refreshed.0[row][col] - flowed.0[row][col]).abs() < 1e-6); } }
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem], old);
}

#[test]
fn multi_hex_split_follows_concentric_curves_without_chord_sag() {
    let circle = |radius| Entity::new("circle", Geometry::Curve(Curve::Circle {
        center: [0.; 3], x: [1., 0., 0.], y: [0., 1., 0.], radius,
        domain: [0., std::f64::consts::TAU], angle_domain: None,
    }), None);
    let primary = circle(10.);
    let secondary = circle(13.);
    let ids = [primary.id, secondary.id];
    let mut controller = controller_with(vec![primary, secondary]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Start=10", "End=30", "Step=4", "Size=2", "Pattern=Hex", "ZOffset=1"] {
        controller.submit(option).unwrap();
    }
    let row = controller.gem_placement_session().unwrap().plans.iter()
        .find(|plan| plan.curve == Some(ids[1])).unwrap();
    assert!(row.stations.len() >= 2);
    for stone in &row.stations {
        let radius = (stone.point[0].powi(2) + stone.point[1].powi(2)).sqrt();
        let expected = 10.0 + (2.0 + stone.spec.width_mm) * 0.5 + 0.1;
        assert!((radius - expected).abs() < 1e-5, "radius {radius}, expected {expected}");
        assert!((stone.point[2] - 1.0).abs() < 1e-6);
    }
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_orientation_modes_and_flip_are_preserved_by_follow() {
    let a = line("primary", [4., 8., 4.], [44., 8., 4.]);
    let b = line("secondary", [4., 13., 4.], [44., 13., 4.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    let axis = |controller: &Controller| controller.gem_placement_session().unwrap().plans[0].stations[0].axis;
    let y_axis = axis(&controller);
    assert!(y_axis[2] > 0.99);
    controller.submit("CuletDir=F4").unwrap();
    let f4 = axis(&controller);
    assert!(f4[1] > 0.7 && f4[2] > 0.3);
    controller.submit("Flip=Yes").unwrap();
    let flipped = axis(&controller);
    assert!((0..3).all(|i| (flipped[i] + f4[i]).abs() < 1e-7));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in placements {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn multi_orientation_guides_apply_and_follow() {
    for mode in ["Point", "Curve", "Surface"] {
        let primary = line("primary", [0., 8., 0.], [40., 8., 0.]);
        let secondary = line("secondary", [0., 13., 0.], [40., 13., 0.]);
        let guide = match mode {
            "Point" => Entity::new("guide point", Geometry::Point([0., -10., 0.]), None),
            "Curve" => line("guide curve", [-10., -10., 0.], [50., -10., 0.]),
            _ => plane("guide surface", -10.),
        };
        let ids = [primary.id, secondary.id, guide.id];
        let mut controller = controller_with(vec![primary, secondary, guide]);
        controller.select_objects(&ids[..2]).unwrap();
        controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[ids[2]]).unwrap();
        controller.submit(&format!("CuletDir={mode}")).unwrap();
        for station in controller.gem_placement_session().unwrap().plans.iter().flat_map(|p| &p.stations) {
            if mode == "Surface" { assert!(station.axis[2] > 0.99); }
            else { assert!(station.axis[1] > 0.99); }
        }
        controller.submit("").unwrap();
        let gems = gem_ids(&controller);
        let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
        controller.select_objects(&gems).unwrap();
        controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
        controller.submit("").unwrap();
        for (id, expected) in placements {
            let actual = controller.document().entities[&id].placement;
            for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6, "{mode}"); } }
        }
    }
}

#[test]
fn multi_rejects_deleted_orientation_guide_before_apply() {
    let primary = line("primary", [0., 8., 0.], [40., 8., 0.]);
    let secondary = line("secondary", [0., 13., 0.], [40., 13., 0.]);
    let guide = Entity::new("guide", Geometry::Point([0., -10., 0.]), None);
    let ids = [primary.id, secondary.id, guide.id];
    let mut controller = controller_with(vec![primary, secondary, guide]);
    controller.select_objects(&ids[..2]).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[2]]).unwrap();
    controller.submit("CuletDir=Point").unwrap();
    controller.delete_objects(&[ids[2]]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_surface_pull_projects_and_follow_preserves_offsets() {
    let a = line("primary", [0., 8., 2.], [40., 8., 2.]);
    let b = line("secondary", [0., 13., 2.], [40., 13., 2.]);
    let guide = plane("guide", -5.);
    let ids = [a.id, b.id, guide.id];
    let mut controller = controller_with(vec![a, b, guide]);
    controller.select_objects(&ids[..2]).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    controller.submit("Pattern=Square").unwrap();
    controller.submit("ZOffset=0.5").unwrap();
    controller.select_objects(&[ids[2]]).unwrap();
    controller.submit("CuletDir=Surface").unwrap();
    controller.submit("Pull=Yes").unwrap();
    for station in controller.gem_placement_session().unwrap().plans.iter().flat_map(|plan| &plan.stations) {
        assert!((station.point[2] + 4.5).abs() < 1e-6);
    }
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert!(gems.iter().all(|id| link(&controller, *id).surface_pull));
    let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in placements {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn multi_taper_diameter_updates_primary_and_secondary_rows() {
    let a = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let b = line("secondary", [0., 8., 0.], [40., 8., 0.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Pattern=Square", "Start=0", "End=100", "Step=10", "Size=2", "TaperDiameter=Yes", "EndSize=4"] {
        controller.submit(option).unwrap();
    }
    let plans = &controller.gem_placement_session().unwrap().plans;
    let primary = plans.iter().find(|plan| plan.curve == Some(ids[0])).unwrap();
    let widths: Vec<_> = primary.stations.iter().map(|station| station.spec.width_mm).collect();
    assert_eq!(widths, vec![2., 2.5, 3., 3.5, 4.]);
    let secondary = plans.iter().find(|plan| plan.curve == Some(ids[1])).unwrap();
    assert!(secondary.stations.iter().all(|station| (station.spec.width_mm - 3.).abs() < 1e-6));
    controller.submit("Spacing=1").unwrap();
    controller.submit("TaperSpacing=Yes").unwrap();
    let primary = &controller.gem_placement_session().unwrap().plans[0];
    let clearance = |a: &lamynus_core::gem_placement::GemStation, b: &lamynus_core::gem_placement::GemStation|
        b.arc_length_mm - a.arc_length_mm - (a.spec.width_mm + b.spec.width_mm) * 0.5;
    let first = clearance(&primary.stations[0], &primary.stations[1]);
    let last = clearance(&primary.stations[primary.stations.len() - 2], primary.stations.last().unwrap());
    assert!(first > 0.0 && last > first);
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_mirror_retains_one_center_and_mirrors_taper() {
    let a = line("primary", [0., 0., 0.], [100., 0., 0.]);
    let b = line("secondary", [0., 8., 0.], [100., 8., 0.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Pattern=Square", "Start=0", "End=100", "Step=12", "Size=2", "TaperDiameter=Yes", "EndSize=4", "Mirror=Yes"] {
        controller.submit(option).unwrap();
    }
    let plans = &controller.gem_placement_session().unwrap().plans;
    for id in ids {
        let row = plans.iter().find(|plan| plan.curve == Some(id)).unwrap();
        assert_eq!(row.stations.len(), 9);
        for (index, station) in row.stations.iter().enumerate() {
            assert!((station.point[0] - index as f64 * 12.).abs() < 1e-6);
        }
    }
    let primary = plans.iter().find(|plan| plan.curve == Some(ids[0])).unwrap();
    let widths: Vec<_> = primary.stations.iter().map(|station| station.spec.width_mm).collect();
    assert_eq!(widths, vec![2., 2.5, 3., 3.5, 4., 3.5, 3., 2.5, 2.]);
    controller.submit("Mirror=No").unwrap();
    assert!((controller.gem_placement_session().unwrap().plans[0].range[1] - 100.).abs() < 1e-6);
    controller.submit("Mirror=Yes").unwrap();
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 18);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_close_fills_circle_and_hex_seam_without_duplicate() {
    let circle = |radius| Entity::new("circle", Geometry::Curve(Curve::Circle {
        center: [0.; 3], x: [1., 0., 0.], y: [0., 1., 0.], radius,
        domain: [0., std::f64::consts::TAU], angle_domain: None,
    }), None);
    let primary = circle(10.);
    let secondary = circle(15.);
    let ids = [primary.id, secondary.id];
    let mut controller = controller_with(vec![primary, secondary]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Start=25", "Step=5", "Size=2", "Pattern=Hex", "Close=Yes"] {
        controller.submit(option).unwrap();
    }
    let plans = &controller.gem_placement_session().unwrap().plans;
    let primary = plans.iter().find(|plan| plan.curve == Some(ids[0])).unwrap();
    let secondary = plans.iter().find(|plan| plan.curve == Some(ids[1])).unwrap();
    assert!(primary.stations.len() >= 10);
    assert_eq!(secondary.stations.len(), primary.stations.len());
    assert_eq!(secondary.gaps_mm.len(), secondary.stations.len());
    assert!((secondary.gaps_mm.iter().sum::<f64>() - secondary.total_length_mm).abs() < 1e-5);
    assert!((primary.stations[0].point[0]).abs() < 1e-5 && (primary.stations[0].point[1] - 10.).abs() < 1e-5);
    for row in [primary, secondary] {
        for i in 0..row.stations.len() {
            for j in i + 1..row.stations.len() {
                let distance = (0..3).map(|axis| (row.stations[i].point[axis] - row.stations[j].point[axis]).powi(2)).sum::<f64>().sqrt();
                assert!(distance > 0.1, "duplicate seam stone");
            }
        }
    }
    assert!(controller.submit("End=50").is_err());
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in placements {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-5); } }
    }
}

#[test]
fn multi_reset_restores_defaults_and_keeps_curve_sources() {
    let a = line("primary", [0., 8., 0.], [40., 8., 0.]);
    let b = line("secondary", [0., 13., 0.], [40., 13., 0.]);
    let guide = Entity::new("guide", Geometry::Point([0., -10., 0.]), None);
    let ids = [a.id, b.id, guide.id];
    let mut controller = controller_with(vec![a, b, guide]);
    controller.select_objects(&ids[..2]).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    let baseline = controller.gem_placement_session().unwrap().plans.clone();
    for option in ["Pattern=Square", "Size=2", "Start=10", "End=90", "RowSpacing=0.5", "TaperDiameter=Yes", "EndSize=3", "Mirror=Yes", "Flip=Yes", "Rotate=25"] {
        controller.submit(option).unwrap();
    }
    controller.select_objects(&[ids[2]]).unwrap();
    controller.submit("CuletDir=Point").unwrap();
    controller.delete_objects(&[ids[2]]).unwrap();
    controller.submit("Reset").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().plans, baseline);
    assert!(gem_ids(&controller).is_empty());
    controller.submit("").unwrap();
    assert!(!gem_ids(&controller).is_empty());
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_placement_anchors_follow_individual_gem_heights() {
    use lamynus_core::gem_placement::GemCurveAnchor;
    let primary = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let secondary = line("secondary", [0., 5., 0.], [40., 5., 0.]);
    let ids = [primary.id, secondary.id];
    let mut controller = controller_with(vec![primary, secondary]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Start=0", "End=100", "Step=4", "Size=2", "Pattern=Square", "ZOffset=0.4"] {
        controller.submit(option).unwrap();
    }
    for (label, anchor) in [("Culet", GemCurveAnchor::Culet), ("Table", GemCurveAnchor::Table), ("Girdle", GemCurveAnchor::Girdle)] {
        controller.submit(&format!("Placement={label}")).unwrap();
        for station in controller.gem_placement_session().unwrap().plans.iter().flat_map(|plan| &plan.stations) {
            let expected = 0.4 + anchor.girdle_shift(&station.spec);
            assert!((station.point[2] - expected).abs() < 1e-7, "{label}");
        }
    }
    controller.submit("Placement=Culet").unwrap();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let placements: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in placements {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn multi_square_pinched_trims_primary_and_offsets_end_stones() {
    let entities: Vec<_> = [0., 5., -5., 10., -10.].iter()
        .map(|y| line("row", [0., *y, 0.], [16., *y, 0.])).collect();
    let ids: Vec<_> = entities.iter().map(|e| e.id).collect();
    let mut controller = controller_with(entities);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Start=0", "End=100", "Step=4", "Size=2", "RowSpacing=0.5", "Pattern=SquarePinched"] {
        controller.submit(option).unwrap();
    }
    let plans = &controller.gem_placement_session().unwrap().plans;
    let row = |id| plans.iter().find(|p| p.curve == Some(id)).unwrap();
    assert_eq!(row(ids[0]).stations.len(), 3);
    assert_eq!(row(ids[0]).gaps_mm.len(), 2);
    assert!((row(ids[0]).stations[0].point[0] - 4.).abs() < 1e-6);
    for (id, expected) in [(ids[1], [0.5, 2.5, 1.25]), (ids[2], [-0.5, -2.5, -0.5]),
        (ids[3], [3., 5., 3.75]), (ids[4], [-3., -5., -3.])] {
        let stones = &row(id).stations;
        assert_eq!(stones.len(), 5);
        for (index, y) in [(0, expected[0]), (2, expected[1]), (4, expected[2])] {
            assert!((stones[index].point[1] - y).abs() < 1e-6, "row {id:?} stone {index}");
        }
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 23);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_arrow_tapers_symmetrically_over_both_sides() {
    let ys = [0., 15., -10., 5., -15., 10., -5.];
    let entities: Vec<_> = ys.iter().map(|y| line("row", [0., *y, 0.], [40., *y, 0.])).collect();
    let ids: Vec<_> = entities.iter().map(|e| e.id).collect();
    let mut controller = controller_with(entities);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Start=0", "End=100", "Step=10", "Pattern=Arrow"] { controller.submit(option).unwrap(); }
    let plans = &controller.gem_placement_session().unwrap().plans;
    let row = |id| plans.iter().find(|p| p.curve == Some(id)).unwrap();
    assert_eq!(row(ids[0]).stations.len(), 5);
    for (index, count, x) in [(3, 4, 5.), (6, 4, 5.), (5, 3, 10.), (2, 3, 10.), (1, 2, 15.), (4, 2, 15.)] {
        assert_eq!(row(ids[index]).stations.len(), count);
        assert!((row(ids[index]).stations[0].point[0] - x).abs() < 1e-6);
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 23);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_row_spacing_moves_secondary_and_follow_preserves_placement() {
    let a = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let b = line("secondary", [0., 8., 0.], [40., 8., 0.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Pattern=Square", "Size=2", "Spacing=8", "RowSpacing=0.5", "ZOffset=1"] {
        controller.submit(option).unwrap();
    }
    let plans = &controller.gem_placement_session().unwrap().plans;
    let row = plans.iter().find(|p| p.curve == Some(ids[1])).unwrap();
    assert!(row.stations.iter().all(|s| (s.point[1] - 2.5).abs() < 1e-7 && (s.point[2] - 1.0).abs() < 1e-7));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let expected: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in expected {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn multi_row_spacing_inclined_guides_preserves_frame_on_follow() {
    let a = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let b = line("secondary", [0., 8., 4.], [40., 8., 4.]);
    let ids = [a.id, b.id];
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&ids).unwrap();
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    for option in ["Pattern=Square", "Size=2", "RowSpacing=0.5"] { controller.submit(option).unwrap(); }
    let row = controller.gem_placement_session().unwrap().plans.iter().find(|p| p.curve == Some(ids[1])).unwrap();
    let length = 80.0_f64.sqrt();
    assert!(row.stations.iter().all(|s| (s.point[1] - 20.0 / length).abs() < 1e-7 && (s.point[2] - 10.0 / length).abs() < 1e-7));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let expected: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in expected {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn multi_accepts_primary_and_secondary_after_open_and_guards_both() {
    let a = line("primary", [0., 0., 0.], [40., 0., 0.]);
    let b = line("secondary", [0., 5., 0.], [40., 5., 0.]);
    let (a_id, b_id) = (a.id, b.id);
    let mut controller = controller_with(vec![a, b]);
    controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    controller.gem_placement_pick_target(a_id).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    assert!(controller.gem_placement_pick_target(a_id).is_err());
    controller.gem_placement_pick_target(b_id).unwrap();
    assert!(controller.gem_placement_needs_target().is_none());
    assert_eq!(controller.gem_placement_session().unwrap().plans.len(), 2);
    controller.delete_objects(&[b_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn multi_refuses_commit_or_parameter_change_after_any_source_is_deleted() {
    for remove_first in [true, false] {
        let a = line("a", [0., 0., 0.], [40., 0., 0.]);
        let b = line("b", [0., 20., 0.], [40., 20., 0.]);
        let (a_id, b_id) = (a.id, b.id);
        let mut controller = controller_with(vec![a, b]);
        controller.select_objects(&[a_id, b_id]).unwrap();
        controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
        assert!(controller.gem_placement_session().unwrap().preview_count() > 0);
        controller.delete_objects(&[if remove_first { a_id } else { b_id }]).unwrap();
        assert!(controller.submit("Spacing=5").is_err());
        assert!(controller.submit("").is_err());
        assert!(gem_ids(&controller).is_empty());
    }
}

#[test]
fn surface_viewport_shortcuts_apply_without_editor_focus() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let surface = plane("shortcut surface", 0.);
    let id = surface.id;
    let mut document = Document::with_template_tolerance("surface keyboard");
    document.entities.insert(id, surface);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    assert!(app.controller.gem_surface_manual());
    let ctx = egui::Context::default();
    let input = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 900.))), focused: true, events, ..Default::default() };
    for _ in 0..2 {
        let mut output = ctx.run_ui(input(vec![]), |ui| app.show(ui)); output.textures_delta.clear();
    }
    ctx.memory_mut(|memory| { if let Some(id) = memory.focused() { memory.surrender_focus(id); } });
    assert!(!app.command_focus_requested());
    let initial = app.controller.gem_placement_session().unwrap().spec.length_mm;
    for (key, letter) in [(egui::Key::A, "a"), (egui::Key::D, "d"), (egui::Key::W, "w"),
        (egui::Key::S, "s"), (egui::Key::Q, "q"), (egui::Key::E, "e")] {
        let key_event = egui::Event::Key { key, physical_key: Some(key), pressed: true,
            repeat: false, modifiers: egui::Modifiers::NONE };
        let mut output = ctx.run_ui(input(vec![key_event, egui::Event::Text(letter.to_owned())]), |ui| app.show(ui));
        output.textures_delta.clear();
        let session = app.controller.gem_placement_session().unwrap();
        match letter {
            "a" => assert!((session.surface_params.rotation_deg + 5.).abs() < 1e-9),
            "d" => assert!(session.surface_params.rotation_deg.abs() < 1e-9),
            "w" => assert!((session.surface_params.z_offset_mm - 0.1).abs() < 1e-9),
            "s" => assert!(session.surface_params.z_offset_mm.abs() < 1e-9),
            "q" => assert!((session.spec.length_mm - initial * 0.95).abs() < 1e-9),
            "e" => assert!((session.spec.length_mm - initial * 0.95 * 1.05).abs() < 1e-9),
            _ => unreachable!(),
        }
    }
    assert!(app.controller.gem_surface_manual());
    app.focus_command_editor();
    let mut output = ctx.run_ui(input(vec![]), |ui| app.show(ui)); output.textures_delta.clear();
    let key_event = egui::Event::Key { key: egui::Key::A, physical_key: Some(egui::Key::A), pressed: true,
        repeat: false, modifiers: egui::Modifiers::NONE };
    let mut output = ctx.run_ui(input(vec![key_event, egui::Event::Text("a".into())]), |ui| app.show(ui));
    output.textures_delta.clear();
    assert!(app.controller.gem_placement_session().unwrap().surface_params.rotation_deg.abs() < 1e-9,
        "typing into CMD must not rotate the preview");
}

#[test]
fn the_surface_tool_stands_the_gem_on_the_surface_normal() {
    let surface = plane("floor", 5.0);
    let surface_id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.select_objects(&[surface_id]).expect("select");
    controller
        .dispatch(ON_SURFACE, InvocationOrigin::Cmd)
        .expect("on surface");
    controller.submit("Size=6").expect("size");
    controller.submit("Grid=2").expect("grid");
    controller.submit("Angle=20").expect("rotation");
    controller.submit("").expect("apply");
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 4, "a 2x2 UV grid is four stations");
    for id in &gems {
        let entity = &controller.document().entities[id];
        let axis = axis_z(entity.placement);
        assert!(
            axis[0].abs() < 1.0e-9 && axis[1].abs() < 1.0e-9 && (axis[2] - 1.0).abs() < 1.0e-9,
            "the table axis follows +Z: {axis:?}"
        );
        let z = entity.placement.point([0.0, 0.0, 0.0]).expect("origin")[2];
        assert!((z - 5.0).abs() < 1.0e-9);
        let link = link(&controller, *id);
        assert!(matches!(link.source, PlacementSource::Surface { id } if id == surface_id));
        assert!(link.uv.is_some(), "a surface link keeps its UV");
        assert_eq!(link.surface_rotation_deg, Some(20.));
        assert!(!link.surface_flipped);
    }
    let filename = std::env::temp_dir().join(format!("lamynus-gem-surface-frame-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let reopened = reopened.unwrap();
    assert!(gems.iter().all(|id| link(&reopened, *id).surface_rotation_deg == Some(20.)));
}

#[test]
fn surface_grid_flip_preserves_offset_and_surface_frame_settings() {
    let surface = plane("floor", 5.0);
    let id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    for option in ["Grid=2", "Angle=30", "VerticalOffset=0.5", "Flip=On"] { controller.submit(option).unwrap(); }
    let preview: Vec<_> = controller.gem_placement_session().unwrap().preview_stations().cloned().collect();
    assert_eq!(preview.len(), 4);
    assert!(preview.iter().all(|station| (station.point[2]-5.5).abs() < 1e-9 && station.axis[2] < -0.999999 && station.surface_flipped));
    controller.submit("").unwrap();
    for gem in gem_ids(&controller) {
        let saved = link(&controller, gem);
        assert_eq!(saved.surface_rotation_deg, Some(30.));
        assert!(saved.surface_flipped);
        assert!((controller.document().entities[&gem].placement.point([0.; 3]).unwrap()[2]-5.5).abs() < 1e-9);
    }
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn surface_grid_respects_reversed_trim_normal() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut entity = plane("reversed trim", 5.);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let trim = TrimmedSurface { underlying: surface.clone(),
        outer: vec![[u[0],v[0]], [u[1],v[0]], [u[1],v[1]], [u[0],v[1]]], inners: vec![], reversed: true };
    set_trimmed_surface(&mut entity, &trim, &Limits::default()).unwrap();
    let id = entity.id;
    let mut controller = controller_with(vec![entity]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Grid=2").unwrap();
    controller.submit("VerticalOffset=0.5").unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    assert!((preview.point[2]-4.5).abs() < 1e-9 && preview.axis[2] < -0.999999);
    controller.submit("Flip=On").unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    assert!((preview.point[2]-4.5).abs() < 1e-9 && preview.axis[2] > 0.999999 && preview.surface_flipped);
}

#[test]
fn flow_carries_the_same_stones_onto_a_target_curve() {
    let source = line("source", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let target = line("target", [0.0, 50.0, 0.0], [100.0, 50.0, 0.0]);
    let (source_id, target_id) = (source.id, target.id);
    let mut controller = controller_with(vec![source, target]);
    let gems = place_on_line(&mut controller, source_id, "Spacing=25");
    assert_eq!(gems.len(), 5);
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).expect("select");
    controller
        .dispatch(FLOW, InvocationOrigin::Cmd)
        .expect("flow");
    controller.submit("").expect("apply");
    for id in &gems {
        let link = link(&controller, *id);
        assert_eq!(link.source, PlacementSource::Curve { id: target_id });
        let y = controller.document().entities[id]
            .placement
            .point([0.0, 0.0, 0.0])
            .expect("origin")[1];
        assert!((y - 50.0).abs() < 1.0e-6, "the stone moved to the target curve");
        assert_eq!(record(&controller, *id).gem_id, GemId(*id));
    }
}

#[test]
fn flow_picks_linked_gems_and_target_after_opening() {
    let source = line("source", [0., 0., 0.], [100., 0., 0.]);
    let target = line("target", [0., 50., 0.], [100., 50., 0.]);
    let (source_id, target_id) = (source.id, target.id);
    let mut controller = controller_with(vec![source, target]);
    let gems = place_on_line(&mut controller, source_id, "Spacing=25");
    let before = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    assert!(controller.submit("").is_err());
    controller.gem_placement_pick_target(gems[0]).unwrap();
    controller.gem_placement_pick_target(gems[1]).unwrap();
    controller.gem_placement_pick_target(gems[0]).unwrap();
    controller.gem_placement_pick_target(gems[0]).unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities, before);
    controller.gem_placement_pick_target(target_id).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 2);
    controller.submit("").unwrap();
    for id in &gems[..2] {
        assert_eq!(link(&controller, *id).source, PlacementSource::Curve { id: target_id });
        assert!((controller.document().entities[id].placement.0[1][3] - 50.).abs() < 1e-6);
    }
    for id in &gems[2..] { assert_eq!(controller.document().entities[id], before[id]); }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_copy_history_resizes_an_oval_setting_along_one_axis() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE};
    use lamynus_core::transaction::{Mutation, TransactionRequest};
    let base = line("base", [0., 0., 0.], [30., 0., 0.]);
    let target = line("target", [0., 10., 0.], [30., 10., 0.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::oval(6., 4., 2.5).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([10., 0., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Oval Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap(); controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap(); controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap(); controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|other| *other != id).unwrap();
    let setting = linked_setting_styles(&controller, GemId(copy)).unwrap()[0].objects[0];
    let before = controller.document().entities.clone();
    let source = controller.document().stamp(id).unwrap();
    let mut resized = record(&controller, id);
    resized.spec.length_mm *= 1.25;
    resized.spec.validate().unwrap();
    let mut extensions = before[&id].extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.into(), resized.as_extension().unwrap());
    let geometry = Geometry::Mesh(build_mesh(&resized.spec).unwrap().mesh);
    controller.request_join_history_edit_worker(TransactionRequest::new("resize oval", vec![
        Mutation::Geometry { source, geometry }, Mutation::Extensions { source, extensions },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(record(&controller, copy).spec, resized.spec);
    let frame = controller.document().entities[&setting].placement.0;
    let x = (0..3).map(|i| frame[i][0] * frame[i][0]).sum::<f64>().sqrt();
    let y = (0..3).map(|i| frame[i][1] * frame[i][1]).sum::<f64>().sqrt();
    assert!((x - 1.25).abs() < 1e-8 && (y - 1.).abs() < 1e-8);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_copy_history_rejects_replay_into_a_trim_hole() {
    use lamynus_core::{rhino_semantics::{TrimmedSurface, set_trimmed_surface}, transaction::{Mutation, TransactionRequest}};
    let base = plane("base", 0.);
    let mut target = plane("target", 10.);
    let Geometry::Surface(surface) = &target.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
        inners: vec![vec![[0.4,0.4],[0.4,0.6],[0.6,0.6],[0.6,0.4]]], reversed: false };
    set_trimmed_surface(&mut target, &trim, &Limits::default()).unwrap();
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([20., 20., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|other| *other != id).unwrap();
    assert!(controller.document().history.owner(copy).is_some());
    let before = controller.document().entities.clone();
    let source = controller.document().stamp(id).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move into trim hole", vec![Mutation::Placement {
        source, placement: Transform::translation([50., 50., 0.]),
    }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { assert!(result.is_err()); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_copy_history_updates_when_gem_control_resizes_the_source() {
    use lamynus_app::{session::gem_edits::CONTROL, ui::MatrixApp};
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([5., 0., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut document = Document::with_template_tolerance("flow UI History");
    for entity in [base, target, gem] { document.entities.insert(entity.id, entity); }
    let mut app = MatrixApp::new(document).unwrap();
    let controller = &mut app.controller;
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(controller).into_iter().find(|other| *other != id).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=3").unwrap();
    controller.submit("").unwrap();
    assert!(controller.join_history_worker_pending());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!((record(controller, copy).spec.length_mm - 3.).abs() < 1e-8);
}

#[test]
fn flow_moves_controlled_gem_and_bezel_when_guide_allows_it() {
    use lamynus_app::session::gem_edits::{CONTROL, LOAD_STYLE, GemControlGuide, linked_setting_styles};
    use lamynus_core::{gem_placement::{GemControlDirection, GemNorthAxis}, transaction::{Mutation, TransactionRequest}};
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let guide = line("guide", [5., -20., -10.], [5., 20., -10.]);
    let point_guide = Entity::new("point guide", Geometry::Point([5., 0., -10.]), None);
    let point_guide_id = point_guide.id;
    let (base_id, target_id, guide_id) = (base.id, target.id, guide.id);
    let spec = GemSpec::round(4., 2.48).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.placement = Transform::translation([5., 0., 0.]);
    let id = gem.id;
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, guide, point_guide, gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let setting = linked_setting_styles(&controller, GemId(id)).unwrap()[0].objects[0];
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: false }),
        None, GemNorthAxis::XPositive).unwrap();
    controller.gem_edits_apply().unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    assert!(controller.gem_placement_session().unwrap().conflicts.is_empty());
    controller.submit("").unwrap();
    assert!((controller.document().entities[&id].placement.0[1][3] - 10.).abs() < 1e-7);
    let after = controller.document().entities.clone();
    let local = lamynus_core::top11::inverse_affine(after[&id].placement).unwrap().compose(after[&setting].placement).unwrap();
    let source = controller.document().stamp(guide_id).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move guide", vec![Mutation::Placement {
        source, placement: Transform::translation([2., 0., 0.]),
    }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(controller.document().entities[&id].placement, after[&id].placement);
    let expected = controller.document().entities[&id].placement.compose(local).unwrap();
    let actual = controller.document().entities[&setting].placement;
    for i in 0..4 { for j in 0..4 { assert!((actual.0[i][j] - expected.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, after);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: point_guide_id, mode: GemControlDirection::Toward, away: false }),
        None, GemNorthAxis::XPositive).unwrap();
    controller.gem_edits_apply().unwrap();
    let before_conflict = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    assert!(controller.gem_placement_session().unwrap().conflicts.iter().any(|text| text.contains("conflicts with Gem Control guide")));
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before_conflict);
}

#[test]
fn flow_copies_controlled_gem_and_bezel_with_live_history() {
    use lamynus_app::session::gem_edits::{CONTROL, LOAD_STYLE, GemControlGuide, linked_setting_styles};
    use lamynus_core::{gem_placement::{GemControlDirection, GemNorthAxis}, transaction::{Mutation, TransactionRequest}};
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let guide = Entity::new("guide", Geometry::Point([5., 0., -10.]), None);
    let (base_id, target_id, guide_id) = (base.id, target.id, guide.id);
    let spec = GemSpec::round(4., 2.48).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.placement = Transform::translation([5., 0., 0.]);
    let id = gem.id;
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, guide, gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: false }),
        None, GemNorthAxis::XPositive).unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|other| *other != id).unwrap();
    let setting = linked_setting_styles(&controller, GemId(copy)).unwrap()[0].objects[0];
    let before = controller.document().entities.clone();
    let source = controller.document().stamp(guide_id).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move guide", vec![Mutation::Placement {
        source, placement: Transform::translation([0., 3., 0.]),
    }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(controller.document().entities[&id].placement, before[&id].placement);
    assert_ne!(controller.document().entities[&copy].placement, before[&copy].placement);
    assert_ne!(controller.document().entities[&setting].placement, before[&setting].placement);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    // Desktop sessions update dependent history asynchronously when a
    // builder changes the source and its own recipes together.
    let mut app = lamynus_app::ui::MatrixApp::new(controller.document().clone()).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: true }),
        None, GemNorthAxis::XPositive).unwrap();
    app.controller.gem_edits_apply().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while app.controller.join_history_worker_pending() {
        if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "dependent History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(app.controller.document().entities[&copy].placement, before[&copy].placement);
    assert_ne!(app.controller.document().entities[&setting].placement, before[&setting].placement);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn flow_copy_history_moves_setting_with_the_copied_gem() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE};
    use lamynus_core::transaction::{Mutation, TransactionRequest};
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(4., 2.48).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([5., 0., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|other| *other != id).unwrap();
    let setting = linked_setting_styles(&controller, GemId(copy)).unwrap()[0].objects[0];
    assert!(controller.document().history.owner(copy).is_some());
    assert!(controller.document().history.owner(setting).is_some());
    let before = controller.document().entities.clone();
    let source = controller.document().stamp(id).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move source", vec![Mutation::Placement {
        source, placement: Transform::translation([8., 0., 0.]),
    }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!((controller.document().entities[&copy].placement.0[0][3] - 8.).abs() < 1e-6);
    assert!((controller.document().entities[&setting].placement.0[0][3] - before[&setting].placement.0[0][3] - 3.).abs() < 1e-6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    let original_setting = linked_setting_styles(&controller, GemId(id)).unwrap()[0].objects[0];
    let source = controller.document().stamp(id).unwrap();
    let body = controller.document().stamp(original_setting).unwrap();
    let moved_body = Transform::translation([3., 0., 0.]).compose(before[&original_setting].placement).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move gem and setting", vec![
        Mutation::Placement { source, placement: Transform::translation([8., 0., 0.]) },
        Mutation::Placement { source: body, placement: moved_body },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!((controller.document().entities[&setting].placement.0[0][3] - before[&setting].placement.0[0][3] - 3.).abs() < 1e-6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    let source = controller.document().stamp(id).unwrap();
    let mut resized = record(&controller, id);
    resized.spec = lamynus_core::gem_placement::scale_gem_spec(&resized.spec, 1.25).unwrap();
    let mut extensions = controller.document().entities[&id].extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.into(), resized.as_extension().unwrap());
    let geometry = Geometry::Mesh(build_mesh(&resized.spec).unwrap().mesh);
    controller.request_join_history_edit_worker(TransactionRequest::new("resize source", vec![
        Mutation::Geometry { source, geometry }, Mutation::Extensions { source, extensions },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(record(&controller, copy).spec, resized.spec);
    let frame = controller.document().entities[&setting].placement.0;
    let scale = (0..3).map(|i| frame[i][0] * frame[i][0]).sum::<f64>().sqrt();
    assert!((scale - 1.25).abs() < 1e-8);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_copy_history_replays_after_source_move() {
    use lamynus_core::transaction::{Mutation, TransactionRequest};
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([5., 0., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|other| *other != id).unwrap();
    let owner = controller.document().history.owner(copy).expect("flow History");
    assert_eq!(controller.document().history.recipes[&owner].command, lamynus_core::producers::GEM_FLOW_HISTORY_COMMAND);
    let before = controller.document().entities.clone();
    let source = controller.document().stamp(id).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move source", vec![Mutation::Placement {
        source, placement: Transform::translation([8., 0., 0.]),
    }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!((controller.document().entities[&copy].placement.0[0][3] - 8.).abs() < 1e-6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    let source = controller.document().stamp(id).unwrap();
    let mut updated = record(&controller, id);
    updated.spec = GemSpec::round(3., 1.95).unwrap();
    updated.asset = updated.spec.asset_key();
    let mut extensions = controller.document().entities[&id].extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.into(), updated.as_extension().unwrap());
    let geometry = Geometry::Mesh(build_mesh(&updated.spec).unwrap().mesh);
    controller.request_join_history_edit_worker(TransactionRequest::new("resize source", vec![
        Mutation::Geometry { source, geometry }, Mutation::Extensions { source, extensions },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(record(&controller, copy).spec, updated.spec);
    assert_eq!(record(&controller, copy).gem_id, GemId(copy));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    let source = controller.document().stamp(id).unwrap();
    let scaled = Transform::translation([5., 0., 0.]).compose(Transform::scale([1.5; 3]).unwrap()).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("scale source", vec![
        Mutation::Placement { source, placement: scaled },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let placement = controller.document().entities[&copy].placement.0;
    let length = (0..3).map(|i| placement[i][0] * placement[i][0]).sum::<f64>().sqrt();
    assert!((length - 1.5).abs() < 1e-8);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_unlinked_gem_carries_attached_prongs_and_copies_links() {
    use lamynus_app::session::{gem_edits::linked_setting_styles, settings_commands::ProngPayload};
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    for copy in [false, true] {
        let base = line("base", [0., 0., 0.], [20., 0., 0.]);
        let target = line("target", [0., 10., 0.], [20., 10., 0.]);
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let id = gem.id;
        let gem_id = GemId(id);
        gem.placement = Transform::translation([10., 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(gem_id).as_extension().unwrap());
        let row = GemRow::open(vec![GemStone::round(gem_id.to_string(), [10.,0.,0.], 2., [0.,0.,1.]).unwrap(),
            GemStone::round("other", [16.,0.,0.], 2., [0.,0.,1.]).unwrap()]).unwrap();
        let mut params = ProngParams::default();
        params.mode = ProngMode::GEM_NORTH_DEFAULT;
        let sites: Vec<_> = prong::place_prongs(&row, &params).unwrap().into_iter()
            .filter(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).collect();
        assert!(!sites.is_empty());
        let mut entities = vec![base, target, gem];
        for site in &sites {
            let mut body = Entity::new("prong", Geometry::Mesh(prong::build_prong(site, &params).unwrap()), None);
            body.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("fixture-prongs", site, &params).extension().unwrap());
            entities.push(body);
        }
        let mut controller = controller_with(entities);
        let before = controller.document().entities.clone();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        if !copy {
            use eframe::egui;
            use lamynus_app::ui::MatrixApp;
            let count_preview = |with_prongs: bool| {
                let mut document = controller.document().clone();
                if !with_prongs { document.entities.retain(|_, entity| entity.extension(SETTINGS_PRONG_SLOT).is_none()); }
                let mut app = MatrixApp::new(document).unwrap();
                app.controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
                app.controller.gem_placement_pick_target(id).unwrap();
                app.controller.submit("").unwrap();
                app.controller.gem_placement_pick_target(base_id).unwrap();
                app.controller.gem_placement_pick_target(target_id).unwrap();
                let ctx = egui::Context::default();
                let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                    egui::vec2(1280., 800.))), focused: true, ..Default::default() };
                let mut first = ctx.run_ui(input(), |ui| app.show(ui));
                first.textures_delta.clear();
                let mut frame = ctx.run_ui(input(), |ui| app.show(ui));
                let count = frame.shapes.iter().filter(|item| matches!(&item.shape,
                    egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
                frame.textures_delta.clear();
                count
            };
            let with_prongs = count_preview(true);
            let gem_only = count_preview(false);
            assert!(with_prongs > gem_only, "prong preview lines: {with_prongs}, gem only: {gem_only}");
        }
        controller.submit("").unwrap();
        let output_id = if copy { gem_ids(&controller).into_iter().find(|other| *other != id).unwrap() } else { id };
        let output_gem = record(&controller, output_id).gem_id;
        let styles = linked_setting_styles(&controller, output_gem).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].objects.len(), sites.len());
        for prong_id in &styles[0].objects {
            let prong = &controller.document().entities[prong_id];
            let payload = ProngPayload::from_extension(prong.extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
            assert_eq!(payload.site.anchor_id, output_gem.to_string());
            let center = prong.placement.point(payload.site.anchor_center).unwrap();
            assert!((center[0] - 10.).abs() < 1e-6 && (center[1] - 10.).abs() < 1e-6);
        }
        if copy { assert_eq!(controller.document().entities[&id], before[&id]); }
        let path = std::env::temp_dir().join(format!("lamynus-flow-prongs-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&path).unwrap();
        let reopened = Controller::from_file(&path, Limits::default()).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(linked_setting_styles(&reopened, output_gem).unwrap()[0].objects.len(), sites.len());
        assert_eq!(reopened.document().entities[&output_id].placement, controller.document().entities[&output_id].placement);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
        controller.redo().unwrap();
        assert_eq!(linked_setting_styles(&controller, output_gem).unwrap()[0].objects.len(), sites.len());
        controller.undo().unwrap();
        let source_prong = linked_setting_styles(&controller, gem_id).unwrap()[0].objects[0];
        controller.select_objects(&[]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.select_objects(&[source_prong]).unwrap();
        controller.numeric_move([0., 0., 1.]).unwrap();
        let changed = controller.document().entities.clone();
        assert!(controller.submit("").is_err(), "changed prong must invalidate the flow");
        assert_eq!(controller.document().entities, changed);
        controller.gem_placement_cancel();
        controller.undo().unwrap();
        controller.select_objects(&[]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        let original = &before[&source_prong];
        let mut extra = Entity::new("extra prong", original.geometry.clone(), original.attributes.layer);
        extra.placement = original.placement;
        extra.extensions = original.extensions.clone();
        controller.insert_jobbag_entities(vec![extra]).unwrap();
        let changed = controller.document().entities.clone();
        assert!(controller.submit("").is_err(), "new prong must invalidate the flow");
        assert_eq!(controller.document().entities, changed);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn flow_carries_brep_prong_without_changing_its_source() {
    use lamynus_app::session::{gem_edits::linked_setting_styles, settings_commands::ProngPayload};
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    let gem_id = GemId(id);
    gem.placement = Transform::translation([10., 0., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(gem_id).as_extension().unwrap());
    let row = GemRow::open(vec![GemStone::round(gem_id.to_string(), [10., 0., 0.], 2., [0., 0., 1.]).unwrap(),
        GemStone::round("other", [16., 0., 0.], 2., [0., 0., 1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default();
    params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let site = prong::place_prongs(&row, &params).unwrap().into_iter()
        .find(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).unwrap();
    let mesh = prong::build_prong(&site, &params).unwrap();
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("target", [0., 10., 0.], [20., 10., 0.]);
    let (base_id, target_id) = (base.id, target.id);
    for copy in [false, true] {
        let mut controller = controller_with(vec![base.clone(), target.clone(), gem.clone()]);
        let body = lamynus_kernel::brep::from_mesh(&mesh, 0.01, &Limits::default()).unwrap();
        let source = controller.coordinator().register_brep_candidate(body).unwrap();
        let mut prong = Entity::new("brep prong", Geometry::Brep(source), None);
        prong.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("brep-fixture", &site, &params).extension().unwrap());
        controller.insert_jobbag_entities(vec![prong.clone()]).unwrap();
        let before = controller.document().entities.clone();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let result_gem = if copy { gem_ids(&controller).into_iter().find(|other| *other != id).unwrap() } else { id };
        let styles = linked_setting_styles(&controller, record(&controller, result_gem).gem_id).unwrap();
        assert_eq!(styles.len(), 1);
        let flowed = &controller.document().entities[&styles[0].objects[0]];
        assert_eq!(flowed.geometry, prong.geometry);
        let payload = ProngPayload::from_extension(flowed.extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
        let center = flowed.placement.point(payload.site.anchor_center).unwrap();
        assert!((center[1] - 10.).abs() < 1e-6);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
    {
        use eframe::egui;
        use lamynus_app::ui::MatrixApp;
        let count = |with_prong: bool| {
            let mut document = Document::with_template_tolerance("brep prong preview");
            for entity in [base.clone(), target.clone(), gem.clone()] { document.entities.insert(entity.id, entity); }
            let mut app = MatrixApp::new(document).unwrap();
            if with_prong {
                let body = lamynus_kernel::brep::from_mesh(&mesh, 0.01, &Limits::default()).unwrap();
                let source = app.controller.coordinator().register_brep_candidate(body).unwrap();
                let mut prong = Entity::new("brep prong", Geometry::Brep(source), None);
                prong.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("brep-fixture", &site, &params).extension().unwrap());
                app.controller.insert_jobbag_entities(vec![prong]).unwrap();
            }
            app.controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
            app.controller.gem_placement_pick_target(id).unwrap();
            app.controller.submit("").unwrap();
            app.controller.gem_placement_pick_target(base_id).unwrap();
            app.controller.gem_placement_pick_target(target_id).unwrap();
            let ctx = egui::Context::default();
            let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280., 800.))), focused: true, ..Default::default() };
            let mut first = ctx.run_ui(input(), |ui| app.show(ui)); first.textures_delta.clear();
            let mut frame = ctx.run_ui(input(), |ui| app.show(ui));
            let lines = frame.shapes.iter().filter(|item| matches!(&item.shape,
                egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
            frame.textures_delta.clear();
            lines
        };
        assert!(count(true) > count(false), "B-rep prong must contribute preview lines");
    }
}

#[test]
fn flow_carries_imported_prong_style_and_remaps_copy() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE, SAVE_STYLE};
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let real = |name: &str, value: f64| StyleEntry { name: name.into(), value_type: 3, value: value.to_le_bytes().to_vec() };
    let integer = |name: &str, value: i32| StyleEntry { name: name.into(), value_type: 2, value: value.to_le_bytes().to_vec() };
    let style = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1, 0, 0, 0, 0, 0] },
        integer("ProngType", 1), integer("ProngMiddleOption", 4), integer("ProngEndOption", 2),
        real("ProngbaseRadiusLarge", 0.4), real("ProngbaseRadiusSmall", 0.29),
        real("ProngbaseGemLarge", 5.), real("ProngbaseGemSmall", 2.), real("ProngDrop", 1.5),
        real("ProngTaper", 10.), real("Prongnudge", 60.), real("ProngRotate", -10.),
        real("ProngHeightLarge", 0.4), real("ProngHeightSmall", 0.8), real("ProngFillet", 68.),
    ] }.write(&Limits::default()).unwrap();
    let path = std::env::temp_dir().join(format!("lamynus-flow-imported-prongs-{}.mss", ObjectId::new()));
    std::fs::write(&path, style).unwrap();
    for copy in [false, true] {
        let base = line("base", [0., 0., 0.], [20., 0., 0.]);
        let target = line("target", [0., 10., 0.], [0., 30., 0.]);
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(4., 2.48).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation([10., 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let mut controller = controller_with(vec![base, target, gem]);
        controller.select_objects(&[gem_id]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_inspect_matrix_style(path.clone()).unwrap();
        assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 4);
        controller.gem_edits_apply().unwrap();
        let before = controller.document().entities.clone();
        controller.select_objects(&[]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(gem_id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let result = if copy { gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap() } else { gem_id };
        let styles = linked_setting_styles(&controller, record(&controller, result).gem_id).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].kind, "Imported Prong");
        assert_eq!(styles[0].objects.len(), 4);
        if copy {
            use lamynus_core::transaction::{Mutation, TransactionRequest};
            let body = styles[0].objects[0];
            assert!(controller.document().history.owner(body).is_some());
            let original = controller.document().entities.clone();
            let source = controller.document().stamp(gem_id).unwrap();
            controller.request_join_history_edit_worker(TransactionRequest::new("move flow source", vec![Mutation::Placement {
                source, placement: Transform::translation([12., 0., 0.]),
            }])).unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            loop {
                if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
                assert!(std::time::Instant::now() < deadline, "History worker timed out");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert!((controller.document().entities[&body].placement.0[1][3] - original[&body].placement.0[1][3] - 2.).abs() < 1e-6);
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, original);
            let source = controller.document().stamp(gem_id).unwrap();
            let mut resized = record(&controller, gem_id);
            resized.spec = lamynus_core::gem_placement::scale_gem_spec(&resized.spec, 1.25).unwrap();
            let mut extensions = original[&gem_id].extensions.clone();
            extensions.insert(GEM_EXTENSION_SLOT.into(), resized.as_extension().unwrap());
            let geometry = Geometry::Mesh(build_mesh(&resized.spec).unwrap().mesh);
            controller.request_join_history_edit_worker(TransactionRequest::new("resize flow source", vec![
                Mutation::Geometry { source, geometry }, Mutation::Extensions { source, extensions },
            ])).unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            loop {
                if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
                assert!(std::time::Instant::now() < deadline, "History worker timed out");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(record(&controller, result).spec, resized.spec);
            let frame = controller.document().entities[&body].placement.0;
            let scale = (0..3).map(|i| frame[i][0] * frame[i][0]).sum::<f64>().sqrt();
            assert!((scale - 1.25).abs() < 1e-8);
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, original);
        }
        // Re-saving exercises the exact imported-style replay checks after transport.
        controller.select_objects(&[result]).unwrap();
        controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_save_select_style(Some(&styles[0].key())).unwrap();
        controller.gem_edits_cancel();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires local Matrix 9 style for comparison"]
fn flow_carries_imported_bezel_and_remaps_copy() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE, SAVE_STYLE};
    let path = std::path::PathBuf::from(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\Bezels\Flat Small.mss");
    for copy in [false, true] {
        let base = line("base", [0., 0., 0.], [20., 0., 0.]);
        let target = line("target", [0., 10., 0.], [0., 30., 0.]);
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(4., 2.48).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation([10., 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let mut controller = controller_with(vec![base, target, gem]);
        controller.select_objects(&[gem_id]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_inspect_matrix_style(path.clone()).unwrap();
        assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 1);
        controller.gem_edits_apply().unwrap();
        let before = controller.document().entities.clone();
        controller.select_objects(&[]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(gem_id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let result = if copy { gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap() } else { gem_id };
        let styles = linked_setting_styles(&controller, record(&controller, result).gem_id).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].kind, "Imported Bezel");
        assert_eq!(styles[0].objects.len(), 1);
        controller.select_objects(&[result]).unwrap();
        controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_save_select_style(Some(&styles[0].key())).unwrap();
        controller.gem_edits_cancel();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn flow_carries_lamynus_bezel_scallop_and_head_presets() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE, SAVE_STYLE};
    for (name, kind, oval) in [
        ("Lamynus Round Bezel", "Bezel", false), ("Lamynus Round Scallop", "Scallop", false),
        ("Lamynus Round Head", "Head", false), ("Lamynus Oval Bezel", "Bezel", true),
        ("Lamynus Oval Scallop", "Scallop", true), ("Lamynus Oval Head", "Head", true),
    ] {
        for copy in [false, true] {
            let base = line("base", [0., 0., 0.], [20., 0., 0.]);
            let target = line("target", [0., 10., 0.], [0., 30., 0.]);
            let (base_id, target_id) = (base.id, target.id);
            let spec = if oval { GemSpec::oval(6., 4., 2.5).unwrap() } else { GemSpec::round(4., 2.48).unwrap() };
            let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
            let id = gem.id;
            gem.placement = Transform::translation([10., 0., 0.]);
            gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
            let mut controller = controller_with(vec![base, target, gem]);
            controller.select_objects(&[id]).unwrap();
            controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
            controller.gem_load_builtin_setting(name).unwrap();
            controller.gem_edits_apply().unwrap();
            let original_style = linked_setting_styles(&controller, GemId(id)).unwrap().remove(0);
            let before = controller.document().entities.clone();
            controller.select_objects(&[]).unwrap();
            controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
            controller.gem_placement_pick_target(id).unwrap();
            controller.submit("").unwrap();
            controller.gem_placement_pick_target(base_id).unwrap();
            controller.gem_placement_pick_target(target_id).unwrap();
            controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
            assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1, "{name}");
            controller.submit("").unwrap();
            let output = if copy { gem_ids(&controller).into_iter().find(|other| *other != id).unwrap() } else { id };
            let result = linked_setting_styles(&controller, record(&controller, output).gem_id).unwrap();
            assert_eq!(result.len(), 1, "{name}");
            assert_eq!(result[0].kind, kind);
            assert_eq!(result[0].objects.len(), original_style.objects.len());
            if copy { assert_ne!(result[0].feature_id, original_style.feature_id); }
            controller.select_objects(&[output]).unwrap();
            controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
            controller.gem_save_select_style(Some(&result[0].key())).unwrap();
            controller.gem_edits_cancel();
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, before);
        }
    }
}

#[test]
fn flow_copies_head_seat_association_with_the_gem() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, MATCH}, head_commands::HeadPayload};
    use lamynus_core::{model::{SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT}, settings::head::{HeadLevel, HeadParams, SeatParams}};
    for copy in [false, true] {
        let base = line("base", [0., 0., 0.], [20., 0., 0.]);
        let target_curve = line("target", [0., 10., 0.], [0., 30., 0.]);
        let (base_id, target_id) = (base.id, target_curve.id);
        let spec = GemSpec::round(6., 3.72).unwrap();
        let mut original = Entity::new("source", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let original_id = original.id;
        original.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(original_id)).as_extension().unwrap());
        let mut gem = Entity::new("seated", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation([10., 0., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let mut payload = HeadPayload::new("seat-source", &format!("gem:{original_id}"), &HeadParams::basket(4), HeadLevel::Overall);
        payload.seat_count = 4;
        payload.seat_params = Some(SeatParams { depth_mm: 0.25, ..SeatParams::default() });
        let mut head = Entity::new("source head", Geometry::Point([0.; 3]), None);
        head.extensions.insert(SETTINGS_HEAD_SLOT.into(), payload.extension().unwrap());
        let mut controller = controller_with(vec![base, target_curve, original, gem, head]);
        controller.select_objects(&[gem_id, original_id]).unwrap();
        controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_edits_session().unwrap().setting_seat_edits.len(), 1);
        controller.gem_edits_apply().unwrap();
        let before = controller.document().entities.clone();
        let original_seat = HeadPayload::from_extension(before[&gem_id].extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
        controller.select_objects(&[]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(gem_id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let result = if copy { gem_ids(&controller).into_iter().find(|id| !before.contains_key(id)).unwrap() } else { gem_id };
        let result_gem = &controller.document().entities[&result];
        assert_eq!(result_gem.geometry, before[&gem_id].geometry);
        let seat = HeadPayload::from_extension(result_gem.extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
        assert_eq!(seat.gem_id, format!("gem:{result}"));
        assert_eq!(seat.seat_count, original_seat.seat_count);
        let styles = linked_setting_styles(&controller, GemId(result)).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].feature_id, seat.feature_id);
        if copy { assert_ne!(seat.feature_id, original_seat.feature_id); }
        for id in &styles[0].objects {
            let head = &controller.document().entities[id];
            assert_eq!(HeadPayload::from_extension(head.extension(SETTINGS_HEAD_SLOT).unwrap()).unwrap(), seat);
        }
        let path = std::env::temp_dir().join(format!("lamynus-flow-seated-head-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&path).unwrap();
        let reopened = Controller::from_file(&path, Limits::default()).unwrap();
        std::fs::remove_file(path).unwrap();
        let restored = HeadPayload::from_extension(reopened.document().entities[&result].extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
        assert_eq!(restored, seat);
        assert_eq!(linked_setting_styles(&reopened, GemId(result)).unwrap()[0].feature_id, seat.feature_id);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn flow_unlinked_gem_uses_picked_base_and_target() {
    for surfaces in [false, true] {
        let base = if surfaces { plane("base", 0.) } else { line("base", [0., 0., 0.], [100., 0., 0.]) };
        let target = if surfaces { plane("target", 10.) } else { line("target", [0., 50., 0.], [100., 50., 0.]) };
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut gem = Entity::new("free gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation(if surfaces { [50.,50.,1.] } else { [25.,2.,1.] });
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let mut controller = controller_with(vec![base, target, gem]);
        let before = controller.document().entities.clone();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(gem_id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let after = &controller.document().entities[&gem_id];
        let expected = if surfaces { [50.,50.,11.] } else { [25.,52.,1.] };
        for (actual, expected) in after.placement.point([0.;3]).unwrap().into_iter().zip(expected) { assert!((actual - expected).abs() < 1e-6); }
        assert!(after.extension(GEM_PLACEMENT_EXTENSION_SLOT).is_none());
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
        controller.redo().unwrap();
    }
}

#[test]
fn flow_unlinked_gem_follows_a_curved_3d_target_without_deforming() {
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = Entity::new("vertical arc", Geometry::Curve(Curve::Circle {
        center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 0., 1.], radius: 10.,
        domain: [0., std::f64::consts::FRAC_PI_2], angle_domain: None,
    }), None);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([10., 2., 1.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    let before = controller.document().entities.clone();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    let station = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let expected = [[-s,0.,-s,9.*s],[0.,1.,0.,2.],[s,0.,-s,9.*s],[0.,0.,0.,1.]];
    for row in 0..4 { for col in 0..4 {
        assert!((station.transform.0[row][col] - expected[row][col]).abs() < 1e-5,
            "preview {:?}", station.transform.0);
    } }
    let preview = station.transform;
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&id].placement, preview);
    assert_eq!(controller.document().entities[&id].geometry, before[&id].geometry);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&id].placement, preview);
}

#[test]
fn flow_unlinked_gem_turns_with_a_vertical_3d_target() {
    let base = line("base", [0., 0., 0.], [20., 0., 0.]);
    let target = line("vertical target", [10., 0., 0.], [10., 0., 20.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let id = gem.id;
    gem.placement = Transform::translation([10., 2., 1.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    let before = controller.document().entities.clone();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    let station = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    let expected = [[0.,0.,-1.,9.],[0.,1.,0.,2.],[1.,0.,0.,10.],[0.,0.,0.,1.]];
    for row in 0..4 { for col in 0..4 {
        assert!((station.transform.0[row][col] - expected[row][col]).abs() < 1e-6,
            "preview {:?}", station.transform.0);
    } }
    let preview = station.transform;
    controller.submit("").unwrap();
    let after = &controller.document().entities[&id];
    assert_eq!(after.placement, preview);
    assert_eq!(after.geometry, before[&id].geometry);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&id].placement, preview);
}

#[test]
fn flow_unlinked_refuses_changed_base_or_target_after_preview() {
    let base = line("base", [0.,0.,0.], [20.,0.,0.]);
    let target = line("target", [0.,10.,0.], [20.,10.,0.]);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([10.,0.,0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let document = controller_with(vec![base, target, gem]).document().clone();
    for changed in [base_id, target_id, gem_id] {
        let mut controller = Controller::new(document.clone(), Limits::default()).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(gem_id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(target_id).unwrap();
        controller.select_objects(&[changed]).unwrap();
        controller.numeric_move([0.,0.,2.]).unwrap();
        let before = controller.document().entities.clone();
        assert!(controller.submit("").is_err());
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn flow_copy_keeps_sources_and_assigns_new_gem_ids() {
    let source = line("source", [0.,0.,0.], [20.,0.,0.]);
    let target = line("target", [0.,10.,0.], [20.,10.,0.]);
    let (source_id, target_id) = (source.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut free = Entity::new("free", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let free_id = free.id;
    free.placement = Transform::translation([5.,2.,0.]);
    free.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(free_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![source, target, free]);
    let linked = place_on_line(&mut controller, source_id, "Spacing=10").into_iter().find(|id| *id != free_id).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(free_id).unwrap();
    controller.gem_placement_pick_target(linked).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(source_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&free_id], before[&free_id]);
    assert_eq!(controller.document().entities[&linked], before[&linked]);
    let created: Vec<_> = gem_ids(&controller).into_iter().filter(|id| !before.contains_key(id)).collect();
    assert_eq!(created.len(), 2);
    for id in &created { assert_eq!(record(&controller, *id).gem_id, GemId(*id)); }
    let copied_linked = created.iter().find(|id| controller.document().entities[id].extension(GEM_PLACEMENT_EXTENSION_SLOT).is_some()).unwrap();
    assert_eq!(link(&controller, *copied_linked).source, PlacementSource::Curve { id: target_id });
    assert_eq!(link(&controller, *copied_linked).gem, GemId(*copied_linked));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert!(created.iter().all(|id| controller.document().entities.contains_key(id)));
}

#[cfg(feature = "occt-brep")]
#[test]
fn flow_copy_loader_brep_preserves_source_and_scene_through_undo_redo() {
    let base = line("base", [0.,0.,0.], [20.,0.,0.]);
    let target = line("target", [0.,10.,0.], [20.,10.,0.]);
    let (base_id, target_id) = (base.id, target.id);
    let mut controller = controller_with(vec![base, target]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.submit("").unwrap();
    let source_id = gem_ids(&controller)[0];
    assert!(matches!(controller.document().entities[&source_id].geometry, Geometry::Brep(_)));
    let before = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(source_id).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let copy_id = gem_ids(&controller).into_iter().find(|id| *id != source_id).unwrap();
    let source = &controller.document().entities[&source_id];
    let copy = &controller.document().entities[&copy_id];
    assert_eq!(*source, before[&source_id]);
    let (Geometry::Brep(a), Geometry::Brep(b)) = (&source.geometry, &copy.geometry) else { panic!("expected B-reps") };
    assert_eq!(a.source(), b.source());
    assert_eq!(a.topology(), b.topology());
    assert_eq!(record(&controller, copy_id).gem_id, GemId(copy_id));
    assert!((copy.placement.0[1][3] - 10.).abs() < 1e-6);
    assert!(controller.scene().unwrap().objects.iter().any(|object| object.root == copy_id));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert!(controller.scene().unwrap().objects.iter().any(|object| object.root == copy_id));
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn flow_copy_loader_brep_survives_archive_roundtrip() {
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let filename = Temp(std::env::temp_dir().join(format!("lamynus-flow-brep-{}.lamx", ObjectId::new())));
    let base = line("base", [0.,0.,0.], [20.,0.,0.]);
    let target = line("target", [0.,10.,0.], [20.,10.,0.]);
    let (base_id, target_id) = (base.id, target.id);
    let mut controller = controller_with(vec![base, target]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap(); controller.submit("").unwrap();
    let source_id = gem_ids(&controller)[0];
    controller.select_objects(&[]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(source_id).unwrap(); controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap(); controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap(); controller.submit("").unwrap();
    let copy_id = gem_ids(&controller).into_iter().find(|id| *id != source_id).unwrap();
    let expected = controller.document().entities[&copy_id].clone();
    controller.save_archive_for_batch(&filename.0).unwrap();
    let reopened = Controller::from_file(&filename.0, Limits::default()).unwrap();
    let actual = &reopened.document().entities[&copy_id];
    let (Geometry::Brep(a), Geometry::Brep(b)) = (&expected.geometry, &actual.geometry) else { panic!("expected B-reps") };
    assert_eq!(a.source(), b.source()); assert_eq!(a.topology(), b.topology());
    assert_eq!(actual.placement, expected.placement);
    assert_eq!(record(&reopened, copy_id).gem_id, GemId(copy_id));
    assert!(reopened.scene().unwrap().objects.iter().any(|object| object.root == copy_id));
}

#[test]
fn flow_rejects_mixed_sources_without_committing_partial_preview() {
    let source = line("source", [0., 0., 0.], [100., 0., 0.]);
    let target = line("target", [0., 50., 0.], [100., 50., 0.]);
    let surface = plane("surface", 0.);
    let (source_id, target_id, surface_id) = (source.id, target.id, surface.id);
    let mut controller = controller_with(vec![source, target, surface]);
    let curve_gems = place_on_line(&mut controller, source_id, "Spacing=25");
    controller.select_objects(&[surface_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Grid=1").unwrap();
    controller.submit("").unwrap();
    let surface_gem = gem_ids(&controller).into_iter().find(|id| !curve_gems.contains(id)).unwrap();
    controller.select_objects(&[curve_gems[0], surface_gem, target_id]).unwrap();
    let before = controller.document().entities.clone();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    assert!(!controller.gem_placement_session().unwrap().conflicts.is_empty());
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    assert!(controller.gem_placement_session().is_some());
}

#[test]
fn count_places_an_exact_number_of_stones_between_the_range_ends() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).expect("select");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    controller.submit("Count=5").expect("count");
    assert_eq!(
        controller.gem_placement_session().expect("session").preview_count(),
        5,
        "Count= is an exact station count, not a spacing suggestion"
    );
    controller.submit("").expect("apply");
    let mut arcs: Vec<f64> = gem_ids(&controller)
        .iter()
        .map(|id| link(&controller, *id).arc_length_mm)
        .collect();
    arcs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(arcs.len(), 5);
    for (index, arc) in arcs.iter().enumerate() {
        let expected = 25.0 * index as f64;
        assert!((arc - expected).abs() < 1.0e-6, "{arcs:?} vs {expected}");
    }
}

#[test]
fn an_option_the_tool_does_not_use_is_a_typed_refusal() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).expect("select");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    assert_eq!(
        controller.submit("Sizes=6,5").expect_err("sizes is the list tool"),
        lamynus_core::Error::Invalid("gem placement option")
    );
    assert!(controller.is_running(), "a refusal keeps the session editable");
    controller.submit("Count=3").expect("count still works");
    assert_eq!(
        controller.gem_placement_session().expect("session").preview_count(),
        3
    );
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn flow_carries_surface_stones_onto_another_surface() {
    let base = plane("base", 0.0);
    let target = plane("target", 10.0);
    let (base_id, target_id) = (base.id, target.id);
    let mut controller = controller_with(vec![base, target]);
    controller.select_objects(&[base_id]).expect("select base");
    controller
        .dispatch(ON_SURFACE, InvocationOrigin::Cmd)
        .expect("gem on surface");
    controller.submit("Grid=2").expect("grid");
    controller.submit("").expect("apply");
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 4);
    for id in &gems {
        let z = controller.document().entities[id]
            .placement
            .point([0.0, 0.0, 0.0])
            .expect("origin")[2];
        assert!(z.abs() < 1.0e-9);
    }
    let mut selection = gems.clone();
    selection.push(target_id);
    controller.select_objects(&selection).expect("select");
    controller
        .dispatch(FLOW, InvocationOrigin::Cmd)
        .expect("flow to a surface target");
    controller.submit("").expect("apply");
    for id in &gems {
        let entity = &controller.document().entities[id];
        let z = entity.placement.point([0.0, 0.0, 0.0]).expect("origin")[2];
        assert!((z - 10.0).abs() < 1.0e-6, "the stone landed on the target surface");
        let link = link(&controller, *id);
        assert_eq!(link.source, PlacementSource::Surface { id: target_id });
        assert!(link.uv.is_some(), "a surface flow keeps a usable UV link");
        assert!(link.surface_rotation_deg.is_some(), "a surface flow records its replayable frame");
    }
    let flowed: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    controller.select_objects(&[target_id]).unwrap();
    controller.numeric_move([0., 0., 3.]).unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), gems.len());
    controller.submit("").unwrap();
    for (id, before) in gems.iter().zip(flowed) {
        let after = controller.document().entities[id].placement;
        assert!((after.0[2][3] - before.0[2][3] - 3.).abs() < 1e-6);
        for row in 0..3 { for column in 0..3 {
            assert!((after.0[row][column] - before.0[row][column]).abs() < 1e-8);
        }}
    }
    controller.undo().expect("undo refresh");
    controller.undo().expect("undo target move");
    controller.undo().expect("undo");
    for id in &gems {
        assert_eq!(
            link(&controller, *id).source,
            PlacementSource::Surface { id: base_id }
        );
    }
}

#[test]
fn flow_surface_carries_gem_orientation_with_rotated_uv_frame() {
    let base = plane("base", 0.);
    let target = Entity::new("rotated target", Geometry::Surface(lamynus_core::surface_kernel::plane(
        [100., 0., 10.], [0., 1., 0.], [-1., 0., 0.], 100., 100., &Limits::default()).unwrap()), None);
    let (base_id, target_id) = (base.id, target.id);
    let mut controller = controller_with(vec![base, target]);
    controller.select_objects(&[base_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Grid=1").unwrap();
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let before = controller.document().entities[&gem].clone();
    controller.select_objects(&[gem, target_id]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let after = controller.document().entities[&gem].placement;
    let old = before.placement;
    for column in 0..2 {
        assert!((after.0[0][column] + old.0[1][column]).abs() < 1e-6);
        assert!((after.0[1][column] - old.0[0][column]).abs() < 1e-6);
    }
    assert!((after.0[2][3] - old.0[2][3] - 10.).abs() < 1e-6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem], before);
}

#[test]
fn flow_surface_does_not_preview_or_commit_a_trim_hole() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    for source_has_hole in [false, true] {
        let mut base = plane("base", 0.);
        let mut target = plane("target", 10.);
        let host = if source_has_hole { &mut base } else { &mut target };
        let Geometry::Surface(surface) = &host.geometry else { unreachable!() };
        let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
            inners: vec![vec![[0.4,0.4],[0.4,0.6],[0.6,0.6],[0.6,0.4]]], reversed: false };
        set_trimmed_surface(host, &trim, &Limits::default()).unwrap();
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation([50., 50., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let link = PlacementLink::new(GemId(gem_id), PlacementSource::Surface { id: base_id }, 0., 0.,
            base.geometry_revision, 2., 0.).unwrap().with_uv([0.5,0.5]).unwrap().with_surface_frame(0., false).unwrap();
        gem.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), link.to_extension().unwrap());
        let mut controller = controller_with(vec![base, target, gem]);
        controller.select_objects(&[gem_id, target_id]).unwrap();
        let before = controller.document().entities.clone();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.preview_count(), 0, "source_has_hole={source_has_hole}");
        assert!(!session.conflicts.is_empty());
        assert!(controller.submit("").is_err());
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn rigid_surface_flow_checks_girdle_across_planar_trim_for_free_and_linked_gems() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    for linked in [false, true] {
        for (u, valid) in [(0.25, true), (0.355, false)] {
            let surface = |z| lamynus_core::surface_kernel::plane([0.,0.,z], [1.,0.,0.], [0.,1.,0.], 20., 20., &limits).unwrap();
            let base = Entity::new("base", Geometry::Surface(surface(0.)), None);
            let shape = surface(10.);
            let trim = TrimmedSurface { underlying: shape.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
                inners: vec![vec![[0.4,0.4],[0.4,0.6],[0.6,0.6],[0.6,0.4]]], reversed: false };
            let mut target = Entity::new("target", Geometry::Surface(shape), None);
            set_trimmed_surface(&mut target, &trim, &limits).unwrap();
            let (base_id, target_id) = (base.id, target.id);
            let spec = GemSpec::round(2., 1.3).unwrap();
            let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
            let id = gem.id;
            gem.placement = Transform::translation([u*20.,10.,0.]);
            gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
            if linked {
                let link = PlacementLink::new(GemId(id), PlacementSource::Surface { id: base_id }, 0., 0., base.geometry_revision, 2., 0.)
                    .unwrap().with_uv([u,0.5]).unwrap().with_surface_frame(0., false).unwrap();
                gem.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), link.to_extension().unwrap());
            }
            let mut controller = controller_with(vec![base, target, gem]);
            let before = controller.document().entities.clone();
            controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
            controller.gem_placement_pick_target(id).unwrap(); controller.submit("").unwrap();
            if !linked { controller.gem_placement_pick_target(base_id).unwrap(); }
            controller.gem_placement_pick_target(target_id).unwrap();
            let session = controller.gem_placement_session().unwrap();
            assert_eq!(session.preview_count(), usize::from(valid), "linked={linked} u={u}");
            if valid {
                controller.submit("").unwrap();
                controller.undo().unwrap();
            } else {
                assert!(!session.conflicts.is_empty());
                assert!(controller.submit("").is_err());
            }
            assert_eq!(controller.document().entities, before);
        }
    }
}

#[test]
fn rigid_surface_flow_checks_a_curved_trim_hole_under_the_girdle() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    for linked in [false, true] {
      for center_u in [0.4, 0.99] {
        for hole in [false, true] {
            let surface = |z| lamynus_core::surface_kernel::cylinder([0.,0.,z], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
            let source_surface = surface(0.);
            let base = Entity::new("base cylinder", Geometry::Surface(source_surface.clone()), None);
            let target_surface = surface(10.);
            assert_eq!(lamynus_core::rhino_semantics::classify_surface(&target_surface, 1e-9, &limits).unwrap().seam, [Some(0.), None]);
            let hole_u = if center_u == 0.99 { 0.005 } else { center_u };
            let trim = TrimmedSurface { underlying: target_surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
                inners: if hole { vec![vec![[hole_u-0.001,0.51],[hole_u+0.001,0.51],[hole_u+0.001,0.514],[hole_u-0.001,0.514]]] } else { vec![] }, reversed: false };
            let mut target = Entity::new("trimmed cylinder", Geometry::Surface(target_surface), None);
            set_trimmed_surface(&mut target, &trim, &limits).unwrap();
            let (base_id, target_id) = (base.id, target.id);
            let spec = GemSpec::round(2., 1.3).unwrap();
            let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
            let id = gem.id;
            gem.placement = lamynus_core::gem_pave::pave_surface_frame(&source_surface, [center_u,0.5], false, &limits).unwrap();
            let projected = lamynus_core::curve_surface_ops::closest_point_on_surface(&source_surface, gem.placement.point([0.; 3]).unwrap(), &limits).unwrap();
            assert!((projected.parameters[0] - center_u).abs() < 1e-5, "source projection: {:?}", projected.parameters);
            gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
            if linked {
                let link = PlacementLink::new(GemId(id), PlacementSource::Surface { id: base_id }, 0., 0., base.geometry_revision, 2., 0.)
                    .unwrap().with_uv([center_u,0.5]).unwrap().with_surface_frame(0., false).unwrap();
                gem.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), link.to_extension().unwrap());
            }
            let mut controller = controller_with(vec![base, target, gem]);
            let before = controller.document().entities.clone();
            controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
            controller.gem_placement_pick_target(id).unwrap(); controller.submit("").unwrap();
            if !linked { controller.gem_placement_pick_target(base_id).unwrap(); }
            controller.gem_placement_pick_target(target_id).unwrap();
            let session = controller.gem_placement_session().unwrap();
            assert_eq!(session.preview_count(), usize::from(!hole), "linked={linked} hole={hole} u={center_u} conflicts={:?}", session.conflicts);
            if hole { assert!(!session.conflicts.is_empty()); assert!(controller.submit("").is_err()); }
            else { controller.submit("").unwrap(); controller.undo().unwrap(); }
            assert_eq!(controller.document().entities, before);
        }
      }
    }
}

#[test]
fn flow_and_splop_refuse_inputs_changed_after_preview() {
    let base = plane("base", 0.);
    let target = plane("target", 10.);
    let (base_id, target_id) = (base.id, target.id);
    let mut controller = controller_with(vec![base, target]);
    controller.select_objects(&[base_id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Grid=1").unwrap();
    controller.submit("").unwrap();
    let gem = gem_ids(&controller)[0];
    let document = controller.document().clone();
    for (command, changed) in [(FLOW, target_id), (FLOW, base_id), (FLOW, gem), (SPLOP, target_id), (SPLOP, gem)] {
        let mut run = Controller::new(document.clone(), Limits::default()).unwrap();
        run.select_objects(&[gem, target_id]).unwrap();
        run.dispatch(command, InvocationOrigin::Cmd).unwrap();
        run.select_objects(&[changed]).unwrap();
        run.numeric_move([0., 0., 2.]).unwrap();
        let before = run.document().clone();
        assert!(run.submit("").is_err(), "{command} must reject a changed input");
        assert_eq!(run.document(), &before);
    }
}

#[test]
fn splop_accepts_a_standalone_gem_without_a_placement_link() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("standalone gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    let mut post_select = Controller::new(controller.document().clone(), Limits::default()).unwrap();
    post_select.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    post_select.gem_placement_pick_target(gem_id).unwrap();
    post_select.gem_placement_pick_target(surface_id).unwrap();
    assert_eq!(post_select.gem_placement_session().unwrap().preview_count(), 1);
    post_select.submit("Copy=No").unwrap();
    post_select.submit("").unwrap();
    assert_eq!(link(&post_select, gem_id).source, PlacementSource::Surface { id: surface_id });
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("Copy=No").unwrap();
    controller.submit("").unwrap();
    assert!((controller.document().entities[&gem_id].placement.0[2][3] - 5.).abs() < 1e-6);
    assert_eq!(link(&controller, gem_id).source, PlacementSource::Surface { id: surface_id });
    controller.undo().unwrap();
    assert!(controller.document().entities[&gem_id].extension(GEM_PLACEMENT_EXTENSION_SLOT).is_none());
    assert_eq!(controller.document().entities[&gem_id].placement, Transform::translation([30., 30., 0.]));
}

#[cfg(feature = "occt-brep")]
#[test]
fn splop_click_uses_the_picked_surface_point() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Copy=No").unwrap();
    let ray = lamynus_scene::camera::Ray { origin: [60., 40., 20.], direction: [0., 0., -1.] };
    controller.gem_splop_hover(Some(ray));
    controller.gem_splop_click(ray).unwrap();
    controller.submit("").unwrap();
    let origin = controller.document().entities[&gem_id].placement.point([0.; 3]).unwrap();
    assert!((origin[0] - 60.).abs() < 1e-5 && (origin[1] - 40.).abs() < 1e-5 && (origin[2] - 5.).abs() < 1e-5);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem_id].placement, Transform::translation([30., 30., 0.]));
}

#[test]
fn splop_copy_keeps_original_and_assigns_new_gem_identity() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let new_id = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    assert_eq!(controller.document().entities[&gem_id].placement, Transform::translation([30., 30., 0.]));
    assert_eq!(record(&controller, new_id).gem_id, GemId(new_id));
    assert_eq!(link(&controller, new_id).gem, GemId(new_id));
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&new_id));
    assert!(controller.document().entities.contains_key(&gem_id));
}

#[test]
fn splop_uses_the_selected_gem_reference_direction() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform([[0., -1., 0., 30.], [1., 0., 0., 30.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    let placement = controller.document().entities[&copy].placement;
    assert!(placement.0[0][0].abs() < 1e-7 && (placement.0[1][0] - 1.).abs() < 1e-7);
}

#[test]
fn splop_radius_ratio_scales_copy_geometry_and_record() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("ReferenceRadius=1").unwrap();
    controller.submit("TargetRadius=2").unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    assert!((record(&controller, copy).spec.length_mm - 4.).abs() < 1e-9);
    let Geometry::Mesh(original) = &controller.document().entities[&gem_id].geometry else { unreachable!() };
    let Geometry::Mesh(scaled) = &controller.document().entities[&copy].geometry else { unreachable!() };
    assert!(original.vertices.iter().zip(&scaled.vertices).all(|(a, b)| (0..3).all(|i| (b[i] - 2. * a[i]).abs() < 1e-9)));
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&copy));
}

#[cfg(feature = "occt-brep")]
#[test]
fn splop_scales_brep_gem_source_for_copy_and_move_with_undo() {
    use lamynus_app::session::gem::LOADER;
    let limits = Limits::default();
    for copy in [true, false] {
        let surface = plane("surface", 5.);
        let surface_id = surface.id;
        let mut controller = controller_with(vec![surface]);
        controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
        controller.submit("Size=2").unwrap();
        controller.submit("").unwrap();
        let original_id = gem_ids(&controller)[0];
        let Geometry::Brep(original) = &controller.document().entities[&original_id].geometry else { panic!("expected B-rep gem") };
        let original_bounds = lamynus_kernel::brep::world_x_bounds(original, &Transform::identity(), &limits).unwrap();
        let before = controller.document().entities[&original_id].geometry.clone();
        controller.select_objects(&[original_id, surface_id]).unwrap();
        controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        controller.submit("ReferenceRadius=1").unwrap();
        controller.submit("TargetRadius=2").unwrap();
        let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
        assert!((preview.spec.length_mm - 4.).abs() < 1e-8);
        controller.submit("").unwrap();
        let output_id = if copy { gem_ids(&controller).into_iter().find(|id| *id != original_id).unwrap() } else { original_id };
        let Geometry::Brep(output) = &controller.document().entities[&output_id].geometry else { panic!("scaled result must remain B-rep") };
        let output_bounds = lamynus_kernel::brep::world_x_bounds(output, &Transform::identity(), &limits).unwrap();
        assert!(((output_bounds[1] - output_bounds[0]) - 2. * (original_bounds[1] - original_bounds[0])).abs() < 1e-6);
        assert!((record(&controller, output_id).spec.length_mm - 4.).abs() < 1e-8);
        assert_eq!(link(&controller, output_id).state, lamynus_core::gem_placement::LinkState::Active);
        controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities[&original_id].geometry, before);
        if copy { assert!(!controller.document().entities.contains_key(&output_id)); }
        controller.redo().unwrap();
        assert!(controller.document().entities.contains_key(&output_id));
        controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn splop_brep_preview_projects_the_source_edges() {
    use eframe::egui;
    use lamynus_app::{session::gem::LOADER, ui::MatrixApp, ui_replay::replay_app};
    use lamynus_scene::{camera::Viewport, scene::RenderBuffers, workspace::ViewId};
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let mut document = Document::with_template_tolerance("splop source preview");
    document.entities.insert(surface_id, surface);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Size=2").unwrap();
    app.controller.submit("").unwrap();
    let gem_id = gem_ids(&app.controller)[0];
    app.controller.select_objects(&[gem_id, surface_id]).unwrap();
    app.controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("ReferenceRadius=1").unwrap();
    app.controller.submit("TargetRadius=2").unwrap();
    let probe = replay_app(&mut app, [1280., 800.], 1., &[]).unwrap();
    let view = probe["steps"][0]["views"].as_array().unwrap().iter()
        .find(|view| view["view"] == ViewId::LookingDown.title()).unwrap();
    let rect: [f64; 4] = serde_json::from_value(view["rect"].clone()).unwrap();
    let viewport = Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let station = app.controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    let object = app.controller.scene().unwrap().objects.iter().find(|object| object.root == gem_id).unwrap();
    let RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else { panic!("expected B-rep mesh") };
    let entity = &app.controller.document().entities[&gem_id];
    let transform = station.transform.compose(Transform::scale([2.; 3]).unwrap()).unwrap()
        .compose(lamynus_core::top11::inverse_affine(entity.placement).unwrap()).unwrap()
        .compose(object.transform).unwrap();
    let camera = &app.controller.workspace.views[&ViewId::LookingDown].camera;
    let expected: Vec<_> = edges.iter().filter_map(|edge| {
        let point = |index| camera.project(transform.point(vertices[index]).ok()?, viewport).ok().flatten()
            .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
        Some([point(edge[0] as usize)?, point(edge[1] as usize)?])
    }).collect();
    assert!(!expected.is_empty());
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.));
    for frame in 0..3 {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| app.show(ui));
        let lines: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == egui::Color32::from_rgb(110, 235, 170) => Some(*points),
            _ => None,
        }).collect();
        output.textures_delta.clear();
        if frame == 2 {
            // A fresh egui context can place the dock differently from the replay context.
            // Compare the projected geometry after accounting for that viewport translation.
            let delta = lines.first().expect("preview edges")[0] - expected[0][0];
            let matched = expected.iter().filter(|edge| lines.iter().any(|line|
                (line[0] - (edge[0] + delta)).length() < 0.02 &&
                (line[1] - (edge[1] + delta)).length() < 0.02)).count();
            assert_eq!(matched, expected.len(), "preview source edges matched {matched}/{}", expected.len());
            return;
        }
    }
    panic!("no gem preview edges drawn");
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn loader_brep_can_be_saved_and_reopened() {
    for options in [vec!["Size=2"], vec!["Shape=Oval", "Size=3x2"],
        vec!["Cut=Simple", "Size=2"], vec!["Cut=Cabochon", "Size=2"]] {
        let mut controller = controller_with(vec![]);
        controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
        for option in options { controller.submit(option).unwrap(); }
        controller.submit("").unwrap();
        let id = gem_ids(&controller)[0];
        let Geometry::Brep(original) = &controller.document().entities[&id].geometry else { panic!("expected B-rep") };
        let source = original.source().to_owned();
        let topology = original.topology().clone();
        let filename = std::env::temp_dir().join(format!("lamynus-loader-brep-save-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&filename).unwrap();
        let reopened = Controller::from_file(&filename, Limits::default());
        std::fs::remove_file(filename).unwrap();
        let reopened = reopened.unwrap();
        let Geometry::Brep(restored) = &reopened.document().entities[&id].geometry else { panic!("expected restored B-rep") };
        assert_eq!(restored.source(), source);
        assert_eq!(restored.topology(), &topology);
        assert_eq!(record(&reopened, id).spec, record(&controller, id).spec);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn scaled_splop_brep_and_link_survive_archive_roundtrip() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let mut controller = controller_with(vec![surface]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.submit("").unwrap();
    let original = gem_ids(&controller)[0];
    controller.select_objects(&[original, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("ReferenceRadius=1").unwrap();
    controller.submit("TargetRadius=2").unwrap();
    controller.submit("").unwrap();
    let output = gem_ids(&controller).into_iter().find(|id| *id != original).unwrap();
    controller.undo().unwrap();
    controller.redo().unwrap();
    let Geometry::Brep(stone) = &controller.document().entities[&output].geometry else { panic!("expected B-rep") };
    let topology = stone.topology().clone();
    let source = stone.source().to_owned();
    let expected_link = link(&controller, output);
    let filename = std::env::temp_dir().join(format!("lamynus-splop-brep-save-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let reopened = reopened.unwrap();
    let Geometry::Brep(restored) = &reopened.document().entities[&output].geometry else { panic!("expected restored B-rep") };
    assert_eq!(restored.source(), source);
    assert_eq!(restored.topology(), &topology);
    assert_eq!(link(&reopened, output), expected_link);
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn reopened_loader_brep_can_be_edited_undone_and_saved_again() {
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let first = Temp(std::env::temp_dir().join(format!("lamynus-gem-first-{}.lamx", ObjectId::new())));
    let second = Temp(std::env::temp_dir().join(format!("lamynus-gem-second-{}.lamx", ObjectId::new())));
    let mut original = controller_with(vec![]);
    original.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    original.submit("Shape=Oval").unwrap();
    original.submit("Size=3x2").unwrap();
    original.submit("").unwrap();
    let id = gem_ids(&original)[0];
    let Geometry::Brep(stone) = &original.document().entities[&id].geometry else { panic!("expected B-rep") };
    let topology = stone.topology().clone();
    let source = stone.source().to_owned();
    original.save_archive_for_batch(&first.0).unwrap();

    let mut reopened = Controller::from_file(&first.0, Limits::default()).unwrap();
    assert!(reopened.scene().unwrap().objects.iter().any(|object| object.root == id));
    reopened.select_objects(&[id]).unwrap();
    reopened.numeric_move([3., -2., 1.]).unwrap();
    let moved = reopened.document().entities[&id].placement;
    assert_eq!(moved.point([0.; 3]).unwrap(), [3., -2., 1.]);
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities[&id].placement.point([0.; 3]).unwrap(), [0.; 3]);
    reopened.redo().unwrap();
    assert_eq!(reopened.document().entities[&id].placement, moved);
    reopened.save_archive_for_batch(&second.0).unwrap();

    let final_document = Controller::from_file(&second.0, Limits::default()).unwrap();
    let entity = &final_document.document().entities[&id];
    let Geometry::Brep(stone) = &entity.geometry else { panic!("expected restored B-rep") };
    assert_eq!(stone.source(), source);
    assert_eq!(stone.topology(), &topology);
    assert_eq!(entity.placement, moved);
    assert!(final_document.scene().unwrap().objects.iter().any(|object| object.root == id));
}

#[test]
fn splop_reference_center_offsets_survive_surface_refresh() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    for option in ["Copy=No", "CenterX=1", "CenterY=2", "CenterZ=0.5"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let point = controller.document().entities[&gem_id].placement.point([0.; 3]).unwrap();
    for (got, expected) in point.into_iter().zip([29., 28., 4.5]) { assert!((got - expected).abs() < 1e-6); }
    controller.select_objects(&[surface_id]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let after = controller.document().entities[&gem_id].placement.point([0.; 3]).unwrap();
    for (got, expected) in after.into_iter().zip([29., 28., 6.5]) { assert!((got - expected).abs() < 1e-6); }
}

#[test]
fn splop_uses_reversed_trim_orientation_for_both_rigid_modes() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut surface = plane("reversed trim", 5.);
    let Geometry::Surface(geometry) = &surface.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: geometry.clone(), outer: vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        inners: vec![], reversed: true };
    set_trimmed_surface(&mut surface, &trim, &Limits::default()).unwrap();
    let surface_id = surface.id;
    let mut gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    let base = controller_with(vec![surface, gem]).document().clone();
    for rigid in ["Rigid=Yes", "Rigid=No"] {
        let mut controller = Controller::new(base.clone(), Limits::default()).unwrap();
        controller.select_objects(&[gem_id, surface_id]).unwrap();
        controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        controller.submit("Copy=No").unwrap();
        controller.submit("ZOffset=0.5").unwrap();
        controller.submit(rigid).unwrap();
        let station = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
        assert!(station.axis[2] < -0.999999 && (station.point[2] - 4.5).abs() < 1e-7);
        controller.submit("").unwrap();
        assert!(controller.document().entities[&gem_id].placement.0[2][2] < -0.999999);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities[&gem_id].placement, Transform::translation([30., 30., 0.]));
    }
}

#[test]
fn splop_scaled_instance_preserves_shared_definition() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut member = GemRecord::new(spec).entity(None).unwrap();
    member.placement = Transform::translation([1., 2., 0.]);
    let definition = lamynus_core::model::Definition::new("shared gem", vec![member]);
    let definition_id = definition.id;
    let mut source = Entity::new("instance", Geometry::Instance(definition_id), None);
    source.placement = Transform::translation([30., 30., 0.]);
    let source_id = source.id;
    let mut document = Document::with_template_tolerance("scaled instance");
    document.definitions.insert(definition_id, definition.clone());
    document.entities.insert(surface_id, surface);
    document.entities.insert(source_id, source);
    let mut no_copy = Controller::new(document.clone(), Limits::default()).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[source_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("ReferenceRadius=1").unwrap();
    controller.submit("TargetRadius=2").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().definitions[&definition_id], definition);
    let copy = controller.document().entities.values().find(|entity| entity.id != source_id
        && matches!(entity.geometry, Geometry::Instance(id) if id != definition_id)).unwrap();
    let copy_id = copy.id;
    let Geometry::Instance(new_definition) = &copy.geometry else { unreachable!() };
    let new_definition = *new_definition;
    assert!((record(&controller, copy_id).spec.length_mm - 4.).abs() < 1e-9);
    assert!(controller.document().definitions.contains_key(&new_definition));
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&copy_id));
    assert!(!controller.document().definitions.contains_key(&new_definition));
    assert_eq!(controller.document().definitions[&definition_id], definition);
    no_copy.select_objects(&[source_id, surface_id]).unwrap();
    no_copy.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    for option in ["Copy=No", "ReferenceRadius=1", "TargetRadius=2"] { no_copy.submit(option).unwrap(); }
    no_copy.submit("").unwrap();
    assert_eq!(record(&no_copy, source_id).gem_id, GemId(source_id));
    assert_eq!(link(&no_copy, source_id).gem, GemId(source_id));
    assert_eq!(no_copy.document().definitions[&definition_id], definition);
}

#[cfg(feature = "occt-brep")]
#[test]
fn splop_copy_places_multiple_points_in_one_undo() {
    let surface = plane("surface", 5.);
    let surface_id = surface.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    for x in [40., 60.] {
        controller.gem_splop_click(lamynus_scene::camera::Ray { origin: [x, 40., 20.], direction: [0., 0., -1.] }).unwrap();
    }
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 2);
    controller.submit("").unwrap();
    let copies: Vec<_> = gem_ids(&controller).into_iter().filter(|id| *id != gem_id).collect();
    assert_eq!(copies.len(), 2);
    let mut x: Vec<_> = copies.iter().map(|id| controller.document().entities[id].placement.0[0][3]).collect();
    x.sort_by(f64::total_cmp);
    assert!((x[0] - 40.).abs() < 1e-5 && (x[1] - 60.).abs() < 1e-5);
    controller.undo().unwrap();
    assert!(copies.iter().all(|id| !controller.document().entities.contains_key(id)));
    assert!(controller.document().entities.contains_key(&gem_id));
}

#[cfg(feature = "occt-brep")]
#[test]
fn splop_picks_a_brep_face_and_retains_face_identity() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let mut controller = controller_with(vec![]);
    controller.solid_box_dimensions([5., 5., 0.], 10., 10., 10., lamynus_scene::camera::CPlane::world_xy()).unwrap();
    let source = *controller.document().entities.keys().next().unwrap();
    let path = line("path", [2., 2., 15.], [8., 2., 15.]);
    let path_id = path.id;
    // Insert into the existing controller so the box retains its display representation.
    controller.insert_jobbag_entities(vec![path]).unwrap();
    let gem = place_on_line(&mut controller, path_id, "Spacing=10")[0];
    let camera = Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 15.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let screen = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface
        && candidate.root == Some(source) && (candidate.world[2] - 10.).abs() < 1e-7).unwrap();
    let face_source = hit.surface_source.as_ref().unwrap();
    let face = face_source.face.unwrap();
    let witness = face_source.face_witness.unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_brep_face(source, face, witness, ray).unwrap();
    controller.gem_splop_click(ray).unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem).unwrap();
    assert_eq!(link(&controller, copy).surface_face, Some(face));
    assert!((controller.document().entities[&copy].placement.0[2][3] - 10.).abs() < 1e-6);
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&copy));
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.gem_placement_pick_brep_face(source, face, witness, ray).unwrap();
    controller.gem_splop_hover(Some(ray));
    controller.gem_splop_click(ray).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let warped = gem_ids(&controller).into_iter().find(|id| *id != gem).unwrap();
    assert!(matches!(controller.document().entities[&warped].geometry, Geometry::Mesh(_)));
    assert_eq!(link(&controller, warped).surface_face, Some(face));
    assert_eq!(link(&controller, warped).state, lamynus_core::gem_placement::LinkState::Active);
    assert!(link(&controller, warped).surface_deformed);
    let original_geometry = controller.document().entities[&warped].geometry.clone();
    controller.select_objects(&[warped]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, warped).state, lamynus_core::gem_placement::LinkState::Active);
    assert_eq!(link(&controller, warped).surface_face, Some(face));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&warped].geometry, original_geometry);
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&warped));
}

#[test]
fn splop_projects_a_gem_onto_a_surface_and_records_the_uv_link() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let floor = plane("floor", 5.0);
    let floor_id = floor.id;
    let mut controller = controller_with(vec![path, floor]);
    let gems = place_on_line(&mut controller, path_id, "Spacing=50");
    assert_eq!(gems.len(), 3);
    let mut selection = gems.clone();
    selection.push(floor_id);
    controller.select_objects(&selection).expect("select");
    controller
        .dispatch(SPLOP, InvocationOrigin::Cmd)
        .expect("splop");
    controller.submit("Copy=No").unwrap();
    controller.submit("ZOffset=1").expect("offset");
    controller.submit("").expect("apply");
    for id in &gems {
        let entity = &controller.document().entities[id];
        let origin = entity.placement.point([0.0, 0.0, 0.0]).expect("origin");
        assert!((origin[2] - 6.0).abs() < 1.0e-6, "surface plus offset");
        let axis = axis_z(entity.placement);
        assert!((axis[2] - 1.0).abs() < 1.0e-9);
        let link = link(&controller, *id);
        assert!(matches!(link.source, PlacementSource::Surface { id } if id == floor_id));
        assert!(link.uv.is_some());
        assert!(link.surface_rotation_deg.is_some(), "Splop saves its surface-relative frame");
    }
    let before: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    controller.select_objects(&[floor_id]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), gems.len());
    controller.submit("").unwrap();
    for (id, old) in gems.iter().zip(before) {
        let placement = controller.document().entities[id].placement;
        assert!((placement.0[2][3] - old.0[2][3] - 2.).abs() < 1e-6);
        for row in 0..3 { for column in 0..3 {
            assert!((placement.0[row][column] - old.0[row][column]).abs() < 1e-8);
        }}
    }
}

#[test]
fn follow_marks_gems_whose_source_is_gone_as_conflicts_instead_of_moving_them() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    let gems = place_on_line(&mut controller, path_id, "Spacing=30");
    assert_eq!(gems.len(), 4);
    let before: Vec<[f64; 3]> = gems
        .iter()
        .map(|id| {
            controller.document().entities[id]
                .placement
                .point([0.0, 0.0, 0.0])
                .expect("origin")
        })
        .collect();
    controller.delete_objects(&[path_id]).expect("delete source");
    controller.select_objects(&gems).expect("select gems");
    controller
        .dispatch(REFRESH_LINKS, InvocationOrigin::Cmd)
        .expect("follow");
    controller.submit("").expect("apply");
    for (index, id) in gems.iter().enumerate() {
        let link = link(&controller, *id);
        assert_eq!(
            link.state,
            lamynus_core::gem_placement::LinkState::Conflict,
            "a missing source is a visible conflict"
        );
        let after = controller.document().entities[id]
            .placement
            .point([0.0, 0.0, 0.0])
            .expect("origin");
        assert_eq!(before[index], after, "a conflict keeps the last place");
        let _ = record(&controller, *id);
    }
    // The conflict is one transaction too, so Undo restores the ACTIVE links.
    controller.undo().expect("undo");
    for id in &gems {
        assert_eq!(link(&controller, *id).state, lamynus_core::gem_placement::LinkState::Active);
    }
}

#[test]
fn profile_and_guides_insert_construction_curves() {
    let path = line("path", [0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    let gems = place_on_line(&mut controller, path_id, "Spacing=30");
    assert_eq!(gems.len(), 4);
    controller.select_objects(&gems).expect("select gems");
    controller
        .dispatch(PROFILE, InvocationOrigin::Cmd)
        .expect("profile");
    assert_eq!(
        controller.gem_placement_session().expect("session").preview_count(),
        1,
        "one girdle profile for the first selected stone"
    );
    controller.submit("").expect("apply");
    let labels: Vec<String> = controller
        .document()
        .entities
        .values()
        .map(|entity| entity.label.clone())
        .collect();
    assert!(labels.iter().any(|label| label == "Gem profile"));
    controller.select_objects(&gems).expect("select gems");
    controller
        .dispatch(GUIDES, InvocationOrigin::Cmd)
        .expect("guides");
    assert!(controller.gem_placement_session().expect("session").preview_count() > 0);
    controller.submit("").expect("apply guides");
    let guides = controller
        .document()
        .entities
        .values()
        .filter(|entity| entity.label.starts_with("Gem guide"))
        .count();
    assert!(guides > 0, "at least one guide curve");
}

#[test]
fn gem_profile_illustrated_fields_remain_selected_when_docked() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::gem_placement::GemPlacementTool,
        tool_panel::ToolPanel, ui::MatrixApp};
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut document = Document::with_template_tolerance("profile illustrated panel");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    let section = SectionId::Tool(ToolPanel::Placement(GemPlacementTool::Profile));
    let floating = FloatRect { x: 500., y: 150., width: 340., height: 600. };
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1500., 950.))), events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.show(ui));
        let texts: Vec<_> = output.shapes.iter().filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if clipped.clip_rect.contains(text.visual_bounding_rect().center()) =>
                Some((text.galley.job.text.clone(), text.visual_bounding_rect().center())),
            _ => None,
        }).collect();
        output.textures_delta.clear();
        texts
    };
    frame(&mut app, vec![]);
    assert!(app.float_menu_section(section, floating));
    frame(&mut app, vec![]);
    let before_pick = frame(&mut app, vec![]);
    let before_width = before_pick.iter().find(|(text, _)| text == "Width").unwrap().1;
    app.controller.gem_placement_pick_target(id).unwrap();
    let labels = frame(&mut app, vec![]);
    let after_width = labels.iter().find(|(text, _)| text == "Width").unwrap().1;
    assert!((before_width.y - after_width.y).abs() < 0.5, "source thumbnail must not move the controls");
    for label in ["Width", "Height", "Twist", "Tilt"] {
        assert!(labels.iter().any(|(text, _)| text == label), "missing {label}");
    }
    let height = labels.iter().find(|(text, _)| text == "Height").unwrap().1;
    frame(&mut app, vec![egui::Event::PointerMoved(height), egui::Event::PointerButton {
        pos: height, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
    }]);
    let selected = frame(&mut app, vec![egui::Event::PointerButton {
        pos: height, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
    }]);
    assert!(selected.iter().filter(|(text, _)| text == "Height").count() >= 2, "Height slider is selected");
    assert!(app.dock_menu_section(section, DockSide::Right));
    frame(&mut app, vec![]);
    assert!(app.float_menu_section(section, floating));
    let moved = frame(&mut app, vec![]);
    assert!(moved.iter().filter(|(text, _)| text == "Height").count() >= 2, "selection survives moving docks");
    assert_eq!(app.controller.gem_placement_session().unwrap().preview_count(), 1);
    assert!(app.dock_menu_section(section, DockSide::Left));
    frame(&mut app, vec![]);
    assert!(app.float_menu_section(section, floating));
    let moved = frame(&mut app, vec![]);
    assert!(moved.iter().filter(|(text, _)| text == "Height").count() >= 2, "selection survives the left dock");
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 2);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn gem_profile_select_rail_keeps_edits_and_commits_one_transaction() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let gem_id = gem.id;
    let mut rail = Entity::new("rail", Geometry::Curve(Curve::Line {
        start: [0., 0., 0.], end: [0., 10., 0.], domain: [0., 1.],
    }), None);
    rail.placement = lamynus_core::geometry::Transform::translation([10., 20., 30.]);
    let rail_id = rail.id;
    let mut controller = controller_with(vec![gem, rail]);
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Menu).unwrap();
    controller.submit("Edit").unwrap();
    let curve = &controller.gem_placement_session().unwrap().guide_curves[0].1;
    let point = lamynus_core::curve_ops::curve_grips(curve, 1e-9, &Limits::default()).unwrap().edit_points[0];
    controller.gem_profile_move_edit_point(0, [point[0] + 0.3, point[1], point[2]]).unwrap();
    controller.submit("SelectRail").unwrap();
    controller.gem_placement_pick_target(rail_id).unwrap();
    assert!(controller.gem_placement_session().is_none());
    let builder = controller.builder().unwrap();
    let source = builder.pending_profile().unwrap().id;
    let output = builder.output();
    let preview = builder.preview().unwrap().geometry.clone();
    assert!(!controller.document().entities.contains_key(&source));
    let bounds = lamynus_core::utilities::bounds(&preview).unwrap();
    assert!((bounds.center()[1] - 20.).abs() < 1e-8);
    controller.builder_apply().unwrap();
    assert_eq!(controller.document().entities[&output].geometry, preview);
    assert!(controller.document().entities[&source].attributes.hidden);
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&source));
    assert!(!controller.document().entities.contains_key(&output));
    assert!(controller.document().entities.contains_key(&gem_id));
    assert!(controller.document().entities.contains_key(&rail_id));
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&output].geometry, preview);
    let filename = std::env::temp_dir().join(format!("lamynus-profile-select-rail-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let reopened = reopened.unwrap();
    #[cfg(feature = "test-fixtures")]
    {
    let mut app = lamynus_app::ui::MatrixApp::test_from_controller(reopened).unwrap();
    let reopened = &mut app.controller;
    reopened.select_objects(&[rail_id]).unwrap();
    reopened.numeric_move([2., 0., 0.]).unwrap();
    if reopened.join_history_worker_pending() {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = reopened.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "profile history timed out");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    let moved = lamynus_core::utilities::bounds(&reopened.document().entities[&output].geometry).unwrap();
    assert!((moved.center()[0] - bounds.center()[0] - 2.).abs() < 1e-8,
        "before={:?}, after={:?}, rail={:?}, history={:?}", bounds.center(), moved.center(),
        reopened.document().entities[&rail_id].placement, reopened.document().history.recipes.values().map(|r| (&r.command, &r.state)).collect::<Vec<_>>());
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities[&output].geometry, preview);
    }
    #[cfg(not(feature = "test-fixtures"))]
    assert_eq!(reopened.document().entities[&output].geometry, preview);
}

#[test]
#[cfg(feature = "test-fixtures")]
fn gem_profile_edit_drag_changes_preview() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let gem = GemRecord::new(GemSpec::round(4., 2.6).unwrap()).entity(None).unwrap();
    let id = gem.id;
    let mut document = Document::with_template_tolerance("profile handle");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Edit").unwrap();
    let before = app.controller.gem_placement_session().unwrap().guide_curves[0].1.clone();
    let point = lamynus_core::curve_ops::curve_grips(&before, 1e-9, &Limits::default()).unwrap().edit_points[0];
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let screen = view.camera.project(point, viewport).unwrap().unwrap().screen;
    let start = egui::pos2(screen[0] as f32, screen[1] as f32);
    let target = start + egui::vec2(45., -20.);
    let app = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events, allow_start| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(rect), events, ..Default::default() }, |ui| {
            let response = ui.interact(rect, ui.id().with("viewport"), egui::Sense::click_and_drag());
            app.borrow_mut().test_gem_profile_handles_ui(ui, &response, &view, viewport, rect, allow_start);
        });
        output.textures_delta.clear();
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![], true);
    frame(vec![egui::Event::PointerMoved(start), button(start, true)], true);
    frame(vec![egui::Event::PointerMoved(target)], true);
    let during = app.borrow().controller.gem_placement_session().unwrap().guide_curves[0].1.clone();
    frame(vec![egui::Event::PointerMoved(target + egui::vec2(8., 0.))], false);
    frame(vec![button(target + egui::vec2(8., 0.), false)], false);
    assert_ne!(app.borrow().controller.gem_placement_session().unwrap().guide_curves[0].1, before);
    assert_ne!(app.borrow().controller.gem_placement_session().unwrap().guide_curves[0].1, during);
}

#[test]
fn gem_profile_edit_point_survives_resize_and_add() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Menu).unwrap();
    controller.submit("Edit").unwrap();
    let curve = &controller.gem_placement_session().unwrap().guide_curves[0].1;
    let original = lamynus_core::curve_ops::curve_grips(curve, 1e-9, &Limits::default()).unwrap().edit_points[0];
    let target = [original[0] + 0.3, original[1] + 0.2, 0.];
    controller.gem_profile_move_edit_point(0, target).unwrap();
    controller.submit("Width=8").unwrap();
    let curve = controller.gem_placement_session().unwrap().guide_curves[0].1.clone();
    let points = lamynus_core::curve_ops::curve_grips(&curve, 1e-9, &Limits::default()).unwrap().edit_points;
    assert!((points[0][0] - target[0] * 2.).abs() < 1e-8);
    assert!((points[0][1] - target[1]).abs() < 1e-8);
    assert_eq!(points[0], *points.last().unwrap());
    controller.submit("Move").unwrap();
    controller.submit("Add").unwrap();
    assert!(controller.document().entities.values().any(|entity| entity.geometry == Geometry::Curve(curve.clone())));
    controller.gem_placement_cancel();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn gem_profile_add_keeps_builder_open_and_adds_separate_undo_steps() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Menu).unwrap();
    controller.submit("Add").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    assert!(controller.gem_placement_session().is_some());
    controller.submit("Width=6").unwrap();
    controller.submit("Add").unwrap();
    assert_eq!(controller.document().entities.len(), 3);
    controller.gem_placement_cancel();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn gem_profile_uses_one_independent_rotated_gem_and_commits_one_curve() {
    let spec = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap();
    let mut gem = Entity::new("oval", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    gem.placement = Transform([
        [0.0, -1.0, 0.0, 10.0],
        [1.0, 0.0, 0.0, 20.0],
        [0.0, 0.0, 1.0, 30.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Width=8").unwrap();
    controller.submit("Height=2").unwrap();
    controller.submit("XOffset=1").unwrap();
    assert!(controller.submit("Width=0").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().profile_size, [8.0, 2.0]);
    let session = controller.gem_placement_session().unwrap();
    let Curve::Polycurve { segments, .. } = &session.guide_curves[0].1 else { panic!("profile polycurve") };
    let points: Vec<_> = segments.iter().map(|segment| match segment {
        Curve::Line { start, .. } => *start,
        _ => panic!("profile segment"),
    }).collect();
    let bounds = |axis| {
        let low = points.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
        let high = points.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
        (low, high)
    };
    let (xmin, xmax) = bounds(0);
    let (ymin, ymax) = bounds(1);
    assert!((xmax - xmin - 2.0).abs() < 0.1);
    assert!((ymax - ymin - 8.0).abs() < 0.1);
    assert!(((ymin + ymax) / 2.0 - 21.0).abs() < 0.1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn gem_guides_view_aligns_to_gem_and_resets_default_cameras() {
    use lamynus_scene::workspace::{ViewId, Workspace};
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    gem.placement = Transform([[0., 0., 1., 10.], [1., 0., 0., 20.], [0., 1., 0., 30.], [0., 0., 0., 1.]]);
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.workspace.views.get_mut(&ViewId::LookingDown).unwrap().camera =
        lamynus_scene::camera::Camera::orthographic([10., 0., 100.], [10., 0., 0.], [0., 1., 0.], 20.).unwrap();
    let before_document = controller.document().clone();
    let before = controller.workspace.views.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Menu).unwrap();
    controller.gem_guides_view_gem().unwrap();
    let top = &controller.workspace.views[&ViewId::LookingDown].camera;
    assert_eq!(top.target, [10., 20., 30.]);
    assert!(top.eye[0] > top.target[0]);
    assert_eq!(top.up, [0., 0., 1.]);
    controller.gem_guides_view_reset().unwrap();
    for (id, old) in before {
        let mut restored = controller.workspace.views[&id].camera.clone();
        assert!(restored.revision > old.camera.revision);
        let default = Workspace::default_camera(id);
        restored.revision = default.revision;
        assert_eq!(restored, default);
    }
    assert_eq!(controller.document(), &before_document);
}

#[test]
fn gem_guides_resolve_root_record_over_single_nested_unrecorded_body() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut body = Entity::new("body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    body.placement = Transform::translation([1., 2., 3.]);
    let inner = lamynus_core::model::Definition::new("inner", vec![body]);
    let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    nested.placement = Transform::translation([4., 5., 6.]);
    let outer = lamynus_core::model::Definition::new("outer", vec![nested]);
    let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
    root.placement = Transform::translation([10., 20., 30.]);
    root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = root.id;
    let mut document = Document::with_template_tolerance("root metadata guide");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [15., 27., 39.]);
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("North=On").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_guide_overlays().next().unwrap().1.point([0.; 3]).unwrap(), [15., 27., 39.]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [15., 27., 39.]);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);

    let spec = GemSpec::round(4., 2.6).unwrap();
    let body = || Entity::new("body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let inner = lamynus_core::model::Definition::new("two bodies", vec![body(), body()]);
    let outer = lamynus_core::model::Definition::new("outer", vec![Entity::new("nested", Geometry::Instance(inner.id), None)]);
    let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
    root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = root.id;
    let mut document = Document::with_template_tolerance("ambiguous root metadata guide");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    assert!(controller.dispatch(GUIDES, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities.len(), 1);
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_guides_accept_native_brep_gem_in_nested_definition() {
    use sha2::{Digest, Sha256};
    let spec = GemSpec::round(4., 2.6).unwrap();
    let brep = lamynus_kernel::brep::sphere_brep(2., 0.1, &Limits::default()).unwrap();
    let native = lamynus_kernel::brep::to_3dm(&brep, 1e-6, &Limits::default()).unwrap();
    for record_on_root in [false, true] {
        let mut body = Entity::new("body", Geometry::NativeBrep(native.canonical_source()), None);
        let body_id = body.id;
        body.placement = Transform::translation([1., 2., 3.]);
        if !record_on_root { body.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap()); }
        let inner = lamynus_core::model::Definition::new("inner", vec![body]);
        let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
        nested.placement = Transform::translation([4., 5., 6.]);
        let outer = lamynus_core::model::Definition::new("outer", vec![nested]);
        let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
        root.placement = Transform::translation([10., 20., 30.]);
        if record_on_root { root.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap()); }
        let id = root.id;
        let mut document = Document::with_template_tolerance("native gem guide");
        document.definitions.insert(inner.id, inner);
        document.definitions.insert(outer.id, outer);
        document.entities.insert(id, root);
        fn attach_legacy(value: &mut serde_json::Value, id: &str, legacy: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Object(map) if map.get("id").and_then(|v| v.as_str()) == Some(id)
                    && map.get("geometry").is_some_and(|g| g.get("NativeBrep").is_some()) => {
                        map.get_mut("geometry").unwrap()["NativeBrep"] = legacy.clone(); true
                    }
                serde_json::Value::Object(map) => map.values_mut().any(|v| attach_legacy(v, id, legacy)),
                serde_json::Value::Array(items) => items.iter_mut().any(|v| attach_legacy(v, id, legacy)),
                _ => false,
            }
        }
        let mut metadata = serde_json::to_value(document).unwrap();
        assert!(attach_legacy(&mut metadata, &body_id.to_string(), &serde_json::to_value(&native).unwrap()));
        let metadata = serde_json::to_vec(&metadata).unwrap();
        let template = include_bytes!("../../lamynus-archive/tests/fixtures/Boolean2-D-after.lamx");
        let start = u64::from_le_bytes(template[40..48].try_into().unwrap()) as usize;
        let mut fixture = template[..start].to_vec();
        fixture[48..56].copy_from_slice(&(metadata.len() as u64).to_le_bytes());
        fixture[56..88].copy_from_slice(&Sha256::digest(&metadata));
        fixture.extend_from_slice(&metadata);
        let path = std::env::temp_dir().join(format!("lamynus-guide-native-{}.lamx", uuid::Uuid::new_v4()));
        std::fs::write(&path, fixture).unwrap();
        let controller = Controller::from_file(&path, Limits::default());
        std::fs::remove_file(path).unwrap();
        let mut controller = controller.unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [15., 27., 39.]);
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("North=On").unwrap();
        controller.submit("").unwrap();
        assert_eq!(controller.gem_guide_overlays().next().unwrap().1.point([0.; 3]).unwrap(), [15., 27., 39.]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [15., 27., 39.]);
        controller.submit("").unwrap();
        assert_eq!(controller.document().entities.len(), 2);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1);
    }
}

#[test]
fn gem_guides_resolve_one_nested_member_and_reject_two() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    gem.placement = Transform::translation([1., 2., 0.]);
    let inner = lamynus_core::model::Definition::new("inner", vec![gem]);
    let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    nested.placement = Transform::translation([3., 4., 0.]);
    let outer = lamynus_core::model::Definition::new("outer", vec![nested]);
    let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
    root.placement = Transform::translation([10., 20., 0.]);
    let id = root.id;
    let mut document = Document::with_template_tolerance("nested guide");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [14., 26., 0.]);
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("North=On").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_guide_overlays().next().unwrap().1.point([0.; 3]).unwrap(), [14., 26., 0.]);
    controller.clear_selection();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(id).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_sources.len(), 1);
    controller.gem_placement_cancel();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    let Curve::Polycurve { segments, .. } = &controller.gem_placement_session().unwrap().guide_curves[0].1 else { panic!("profile curve") };
    let Curve::Line { start, .. } = segments[0] else { panic!("profile segment") };
    assert!(((start[0] - 14.).hypot(start[1] - 26.) - 2.).abs() < 0.02 && start[2].abs() < 1e-9);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);

    let mut a = Entity::new("a", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    a.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    let mut b = Entity::new("b", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    b.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let inner = lamynus_core::model::Definition::new("two", vec![a, b]);
    let outer = lamynus_core::model::Definition::new("outer", vec![Entity::new("nested", Geometry::Instance(inner.id), None)]);
    let root = Entity::new("root", Geometry::Instance(outer.id), None);
    let id = root.id;
    let mut document = Document::with_template_tolerance("ambiguous nested guide");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    assert!(controller.dispatch(GUIDES, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn gem_guides_resolve_single_instance_body_and_refuse_ambiguous_members() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let record = GemRecord::new(spec.clone());
    let body = || Entity::new("body", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let mut member = body();
    member.placement = Transform::translation([3., 4., 0.]);
    let definition = lamynus_core::model::Definition::new("single", vec![member]);
    let mut instance = Entity::new("instance", Geometry::Instance(definition.id), None);
    instance.placement = Transform::translation([10., 20., 0.]);
    instance.extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let id = instance.id;
    let mut document = Document::with_template_tolerance("guide instance");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(id, instance);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_sources[0].2.point([0.; 3]).unwrap(), [13., 24., 0.]);
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("North=On").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_guide_overlays().next().unwrap().1.point([0.; 3]).unwrap(), [13., 24., 0.]);

    let mut first = body();
    first.extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let mut second = body();
    second.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
    let definition = lamynus_core::model::Definition::new("ambiguous", vec![first, second]);
    let instance = Entity::new("ambiguous", Geometry::Instance(definition.id), None);
    let id = instance.id;
    let mut document = Document::with_template_tolerance("ambiguous guide instance");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(id, instance);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    assert!(controller.dispatch(GUIDES, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities.len(), 1);
    assert!(!controller.is_running());

    let mut member = body();
    member.extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let definition = lamynus_core::model::Definition::new("conflicting", vec![member]);
    let mut instance = Entity::new("conflicting", Geometry::Instance(definition.id), None);
    instance.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(GemSpec::round(6., 3.9).unwrap()).as_extension().unwrap());
    let id = instance.id;
    let mut document = Document::with_template_tolerance("conflicting guide instance");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(id, instance);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    assert!(controller.dispatch(GUIDES, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn gem_guides_accept_a_single_stone_and_toggle_the_profile() {
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch("gvGemGemGuides", InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().guide_curves.len(), 1);
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("Culet=On").unwrap();
    controller.submit("North=On").unwrap();
    controller.submit("Information=On").unwrap();
    controller.submit("InfoY=Off").unwrap();
    controller.submit("InfoWeight=On").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!(session.guide_curves.is_empty());
    assert!(session.guide_culet && session.guide_north && session.guide_information);
    controller.submit("").unwrap();
    assert!(controller.gem_guide_flags(id).information);
    assert!(controller.gem_guide_flags(id).culet && controller.gem_guide_flags(id).north);
    assert_eq!(controller.gem_guide_flags(id).axes, [true, false, true]);
    assert!(controller.gem_guide_flags(id).weight);
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_session().unwrap().guide_information);
    assert_eq!(controller.gem_placement_session().unwrap().guide_info_axes, [true, false, true]);
    assert!(controller.gem_placement_session().unwrap().guide_info_weight);
    controller.submit("BezelProfile=On").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    let slot = lamynus_core::layers::PresetSlot::new(5).unwrap();
    let sources = controller.collect_object_sources(std::iter::once(id)).unwrap();
    controller.assign_layer(slot, sources).unwrap();
    assert_eq!(controller.gem_guide_overlays().count(), 1);
    controller.set_layer_property(slot, lamynus_app::layer_command::LayerProperty::Visible(false)).unwrap();
    assert_eq!(controller.gem_guide_overlays().count(), 0);
    assert!(controller.gem_guide_flags(id).information);
    controller.set_layer_property(slot, lamynus_app::layer_command::LayerProperty::Visible(true)).unwrap();
    assert_eq!(controller.gem_guide_overlays().count(), 1);
}

#[test]
fn gem_guides_pick_after_open_and_preserve_mixed_settings() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let make_gem = |label: &str| {
        let mut gem = Entity::new(label, Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).as_extension().unwrap());
        gem
    };
    let a = make_gem("first"); let b = make_gem("second");
    let (a_id, b_id) = (a.id, b.id);
    let mut controller = controller_with(vec![a, b]);
    controller.select_objects(&[a_id]).unwrap();
    controller.submit("_gvGemGuides _Information=_On _InfoY=_Off _InfoWeight=_On _Enter").unwrap();
    controller.select_objects(&[b_id]).unwrap();
    controller.submit("_gvGemGuides _BezelProfile=_Off _North=_On _Enter").unwrap();
    let before_a = controller.gem_guide_flags(a_id);
    let before_b = controller.gem_guide_flags(b_id);
    assert!(before_a.information && before_a.weight && !before_a.axes[1]);
    assert!(before_b.north && !before_b.information);

    controller.clear_selection();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.gem_placement_pick_target(a_id).unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!(session.guide_information && session.guide_info_weight && !session.guide_info_axes[1]);
    controller.gem_placement_cancel();

    controller.select_objects(&[a_id, b_id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("Culet=On").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_guide_flags(a_id), lamynus_app::session::gem_placement::GemGuideFlags { culet: true, ..before_a });
    assert_eq!(controller.gem_guide_flags(b_id), lamynus_app::session::gem_placement::GemGuideFlags { culet: true, ..before_b });
}

#[test]
fn gem_guide_information_respects_dimensions_weight_and_occurrence_scale() {
    use lamynus_app::session::gem_placement::{GemGuideFlags, gem_guide_base_carat, gem_guide_information};
    let mut record = GemRecord::new(GemSpec::round(4., 2.6).unwrap());
    record.carat = Some(0.5);
    let placement = Transform([[2.,0.,0.,10.], [0.,3.,0.,20.], [0.,0.,4.,30.], [0.,0.,0.,1.]]);
    let flags = GemGuideFlags { information: true, axes: [true, false, true], weight: true, ..Default::default() };
    let text = gem_guide_information(&record, &placement, flags, gem_guide_base_carat(&record));
    assert!(text.contains("12.000 ct"));
    assert!(text.contains("X 8.00") && text.contains("Z 10.40"));
    assert!(!text.contains("Y "));
    record.carat = None;
    record.material = "unknown material".to_owned();
    assert_eq!(gem_guide_base_carat(&record), None);
    assert!(gem_guide_information(&record, &placement, flags, None).contains("Weight unavailable"));
}

#[test]
fn matrix_guides_f6_macro_and_advanced_cmd_options_use_shared_sessions() {
    let spec = GemSpec::round(4., 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.submit("_gvGemGuides _Information=_On").unwrap();
    assert!(controller.gem_placement_session().unwrap().guide_information);
    controller.gem_placement_cancel();
    controller.submit("_gvGemGuides _Information=_On _Enter").unwrap();
    assert!(!controller.is_running());
    assert_eq!(controller.document().entities.len(), 1);
    assert!(controller.gem_guide_flags(id).information);
    controller.submit("_gvGemGuides _Information=_Off _Enter").unwrap();
    assert!(!controller.gem_guide_flags(id).information);
    assert_eq!(controller.document().entities.len(), 1);
    controller.submit("_gvGemGuides _BezelProfile=_On _Enter").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    let before = controller.document().clone();
    assert!(controller.submit("_gvGemGuides _Enter _Information=_On").is_err());
    assert_eq!(controller.document(), &before);
    assert!(!controller.is_running());

    let path = line("path", [0.,0.,0.], [40.,0.,0.]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.submit("_gvGemOnCrvAdvanced _Start=0 _End=100 _Size=3").unwrap();
    assert!((controller.gem_placement_session().unwrap().spec.length_mm - 3.).abs() < 1e-9);
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0);
    controller.submit("").unwrap();
    assert!(gem_ids(&controller).len() > 1);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.select_objects(&[path_id]).unwrap();
    controller.submit("Gem on Curve Advanced").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().tool, lamynus_app::session::gem_placement::GemPlacementTool::OnCurveAdvanced);
    controller.gem_placement_cancel();
    controller.submit("BuilderGemOnCrvAdvanced _Size=2").unwrap();
    assert!((controller.gem_placement_session().unwrap().spec.length_mm - 2.).abs() < 1e-9);
}

#[test]
fn gem_guides_offset_scale_preview_commit_and_undo() {
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    let width = |controller: &Controller| {
        let Curve::Polycurve { segments, .. } = &controller.gem_placement_session().unwrap().guide_curves[0].1 else { panic!("guide") };
        let xs: Vec<_> = segments.iter().map(|s| match s { Curve::Line { start, .. } => start[0], _ => panic!("line") }).collect();
        xs.iter().copied().fold(f64::NEG_INFINITY, f64::max) - xs.iter().copied().fold(f64::INFINITY, f64::min)
    };
    let original = width(&controller);
    controller.submit("GuideAmount=0.5").unwrap();
    assert!((width(&controller) - original - 1.0).abs() < 0.02);
    assert!(controller.submit("GuideAmount=-3").is_err());
    assert!((width(&controller) - original - 1.0).abs() < 0.02);
    controller.submit("GuideMode=Scale").unwrap();
    controller.submit("GuideAmount=150").unwrap();
    assert!((width(&controller) - original * 1.5).abs() < 1e-9);
    assert!(controller.submit("GuideAmount=0").is_err());
    assert!(controller.submit("Spacing=5").is_err());
    controller.submit("Reset").unwrap();
    assert!((width(&controller) - original).abs() < 1e-9);
    controller.submit("GuideMode=Scale").unwrap();
    controller.submit("GuideAmount=150").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn round_diamond_prong_points_preview_as_a_group_and_undo() {
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    gem.placement = Transform([
        [0.0, -1.0, 0.0, 10.0], [1.0, 0.0, 0.0, 20.0],
        [0.0, 0.0, 1.0, 30.0], [0.0, 0.0, 0.0, 1.0],
    ]);
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("ProngPoints=On").unwrap();
    controller.submit("GuideAmount=0.5").unwrap();
    assert!((controller.gem_placement_session().unwrap().guide_points[0][1] - 22.5).abs() < 0.02);
    controller.submit("GuideAmount=0").unwrap();
    let points = &controller.gem_placement_session().unwrap().guide_points;
    assert_eq!(points.len(), 12);
    assert!((points[0][0] - 10.0).abs() < 1e-9 && (points[0][1] - 22.0).abs() < 1e-9);
    assert!(points.iter().all(|point| (point[2] - 30.0).abs() < 1e-9));
    let preview = points.clone();
    controller.submit("").unwrap();
    let actual: Vec<_> = controller.document().entities.values().filter_map(|entity| {
        if let Geometry::Point(point) = entity.geometry { Some(point) } else { None }
    }).collect();
    assert_eq!(actual.len(), 12);
    for point in &preview { assert!(actual.contains(point)); }
    assert_eq!(controller.document().groups.len(), 1);
    assert_eq!(controller.document().groups.values().next().unwrap().members.len(), 12);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    assert!(controller.document().groups.is_empty());
    controller.redo().unwrap();
    assert_eq!(controller.document().groups.len(), 1);
}

#[test]
fn round_prong_guides_support_all_loader_cuts() {
    for cut in GemCut::ALL {
        let spec = GemSpec::from_outer_dimensions(GemShape::Round, cut, 4., 4., 2.6).unwrap();
        let outline = lamynus_core::gem::girdle_outline(&spec).unwrap();
        let mut gem = Entity::new("round", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 12, "{cut:?}");
        assert!(session.guide_points.iter().all(|p| (0..outline.len()).any(|i| {
            let a = outline[i]; let b = outline[(i + 1) % outline.len()];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let cross = (p[0] - a[0]) * dy - (p[1] - a[1]) * dx;
            let dot = (p[0] - a[0]) * dx + (p[1] - a[1]) * dy;
            cross.abs() < 1e-8 && dot >= -1e-8 && dot <= dx * dx + dy * dy + 1e-8
        })), "{cut:?}");
        controller.submit("").unwrap();
        assert_eq!(controller.document().groups.len(), 3, "{cut:?}");
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1, "{cut:?}");
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn gem_on_curve_custom_profile_taper_matches_preview_and_committed_mesh() {
    use lamynus_core::gem::{CustomGemParams, girdle_outline};
    let custom = GemSpec::from_profile(&[[0., 0.], [6., 0.], [6., 4.], [0., 4.]],
        GemCut::Gem, &CustomGemParams::default()).unwrap();
    let mut source = Entity::new("custom gem", Geometry::Mesh(build_mesh(&custom).unwrap().mesh), None);
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(custom).as_extension().unwrap());
    let path = line("path", [0., 0., 0.], [24., 0., 0.]);
    let (source_id, path_id) = (source.id, path.id);
    let mut controller = controller_with(vec![source, path]);
    controller.select_objects(&[source_id, path_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("TaperGems=On").unwrap();
    controller.submit("EndSize=3").unwrap();
    let stations: Vec<_> = controller.gem_placement_session().unwrap().plans.iter()
        .flat_map(|plan| plan.stations.iter()).map(|station| station.spec.clone()).collect();
    assert!(stations.len() > 1);
    assert!(stations.last().unwrap().length_mm < stations[0].length_mm);
    for spec in &stations {
        let points = girdle_outline(spec).unwrap();
        let (min, max) = points.iter().map(|p| p[0]).fold((f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!((max - min - spec.length_mm).abs() < 1e-8);
    }
    controller.submit("").unwrap();
    let committed: Vec<_> = gem_ids(&controller).into_iter().filter(|id| *id != source_id).collect();
    assert_eq!(committed.len(), stations.len());
    for id in committed {
        let entity = &controller.document().entities[&id];
        let spec = gem_record(entity).unwrap().spec;
        let Geometry::Mesh(mesh) = &entity.geometry else { panic!("expected mesh") };
        let (min, max) = mesh.vertices.iter().map(|p| p[0]).fold((f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!((max - min - spec.length_mm).abs() < 1e-8);
    }
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller), vec![source_id]);
}

#[test]
fn heart_gem_guide_offset_previews_and_commits_as_one_undo() {
    let spec = GemSpec::from_outer_dimensions(GemShape::Heart, GemCut::Diamond, 6.0, 6.0, 3.6).unwrap();
    let mut gem = Entity::new("heart", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    let original = controller.gem_placement_session().unwrap().guide_curves.clone();
    controller.submit("GuideAmount=0.02").unwrap();
    let preview = controller.gem_placement_session().unwrap().guide_curves.clone();
    assert_eq!(preview.len(), 1);
    assert_ne!(preview, original);
    assert!(controller.submit("GuideAmount=-10").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().guide_curves, preview);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    assert!(controller.document().entities.values().any(|entity| matches!(&entity.geometry, Geometry::Curve(curve) if *curve == preview[0].1)));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn prong_points_refuse_unverified_shapes_without_changing_the_session() {
    let spec = GemSpec::from_outer_dimensions(GemShape::Heart, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap();
    let mut gem = Entity::new("heart", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    assert!(controller.submit("ProngPoints=On").is_err());
    assert!(!controller.gem_placement_session().unwrap().guide_prong_points);
    assert!(controller.gem_placement_session().unwrap().guide_points.is_empty());
}

#[test]
fn angular_prong_guides_follow_girdle_across_shapes_and_cuts() {
    for (shape, cut) in [
        (GemShape::Emerald, GemCut::Diamond), (GemShape::Emerald, GemCut::Simple),
        (GemShape::Emerald, GemCut::Gem), (GemShape::Emerald, GemCut::Cabochon),
        (GemShape::EmeraldSquare, GemCut::Diamond), (GemShape::EmeraldSquare, GemCut::Simple),
        (GemShape::CushionSquare, GemCut::Diamond), (GemShape::Octagon, GemCut::Diamond),
    ] {
        let width = if shape == GemShape::Emerald { 4. } else { 6. };
        let spec = GemSpec::from_outer_dimensions(shape, cut, 6., width, 2.5).unwrap();
        let outline = lamynus_core::gem::girdle_outline(&spec).unwrap();
        let mut gem = Entity::new("emerald", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        gem.placement = Transform([[0.,-1.,0.,4.],[1.,0.,0.,5.],[0.,0.,1.,6.],[0.,0.,0.,1.]]);
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 16, "{shape:?} {cut:?}");
        assert_eq!(session.guide_curves.len(), 32, "{shape:?} {cut:?}");
        let expected_first_angle: f64 = match (shape, cut) {
            (GemShape::Octagon, _) => 15.,
            (GemShape::CushionSquare, _) => 30.,
            (GemShape::EmeraldSquare, GemCut::Diamond) => 35.,
            (GemShape::EmeraldSquare, _) => 37.5,
            (GemShape::Emerald, GemCut::Diamond) => 37.5,
            _ => 40.,
        };
        let sample = session.guide_points[1];
        let local = [(sample[1] - 5.) / 6., (4. - sample[0]) / width];
        assert!((local[1].atan2(local[0]).to_degrees() - expected_first_angle).abs() < 1e-8);
        for world in &session.guide_points {
            let p = [world[1] - 5., 4. - world[0]];
            assert!((world[2] - 6.).abs() < 1e-9);
            let on_edge = (0..outline.len()).any(|i| {
                let a = outline[i]; let b = outline[(i + 1) % outline.len()];
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy);
                (-1e-8..=1. + 1e-8).contains(&t)
                    && ((p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)) < 1e-8
            });
            assert!(on_edge, "{shape:?} {cut:?}: {p:?}");
        }
        let preview = session.guide_points.clone();
        controller.submit("").unwrap();
        let actual: Vec<_> = controller.document().entities.values().filter_map(|entity| {
            if let Geometry::Point(point) = entity.geometry { Some(point) } else { None }
        }).collect();
        assert_eq!(actual.len(), preview.len());
        assert!(preview.iter().all(|point| actual.contains(point)));
        assert_eq!(controller.document().groups.len(), 3);
        controller.undo().unwrap();
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn pear_prong_guides_follow_tip_and_rotated_girdle() {
    for cut in [GemCut::Diamond, GemCut::Simple, GemCut::Gem, GemCut::Cabochon] {
        let spec = GemSpec::from_outer_dimensions(GemShape::Pear, cut, 6., 4., 2.5).unwrap();
        let outline = lamynus_core::gem::girdle_outline(&spec).unwrap();
        let mut gem = Entity::new("pear", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        gem.placement = Transform([[0.,-1.,0.,4.],[1.,0.,0.,5.],[0.,0.,1.,6.],[0.,0.,0.,1.]]);
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 12, "{cut:?}");
        assert_eq!(session.guide_curves.len(), 24, "{cut:?}");
        let tip = session.guide_points[6];
        assert!((tip[0] - 4.).abs() < 1e-8 && (tip[1] - 2.).abs() < 1e-8 && (tip[2] - 6.).abs() < 1e-8);
        for world in &session.guide_points {
            let p = [world[1] - 5., 4. - world[0]];
            let on_edge = (0..outline.len()).any(|i| {
                let a = outline[i]; let b = outline[(i + 1) % outline.len()];
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy);
                (-1e-8..=1. + 1e-8).contains(&t)
                    && (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy) < 1e-8
            });
            assert!(on_edge, "{cut:?}: {p:?}");
        }
        controller.submit("").unwrap();
        assert_eq!(controller.document().groups.len(), 3);
        controller.undo().unwrap();
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn oval_diamond_prong_points_follow_the_actual_aspect_ratio() {
    let spec = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6.0, 4.0, 2.5).unwrap();
    let mut gem = Entity::new("oval", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("ProngPoints=On").unwrap();
    let points = &controller.gem_placement_session().unwrap().guide_points;
    assert_eq!(points.len(), 12);
    assert!((points[0][0] - 3.0).abs() < 0.01 && points[0][1].abs() < 1e-9);
    let diagonal = points[2];
    assert!((diagonal[1] / diagonal[0] - 2.0 / 3.0).abs() < 1e-9);
    let thirty = points[1];
    assert!((thirty[1] / thirty[0] - (2.0 / 3.0) / 3.0_f64.sqrt()).abs() < 1e-9);
    controller.submit("").unwrap();
    assert_eq!(controller.document().groups.values().next().unwrap().members.len(), 12);
}

#[test]
fn oval_prong_guides_support_all_available_cuts() {
    for cut in [GemCut::Diamond, GemCut::Simple, GemCut::Gem, GemCut::Cabochon] {
        let spec = GemSpec::from_outer_dimensions(GemShape::Oval, cut, 6., 4., 2.5).unwrap();
        let mut gem = Entity::new("oval", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 12, "{cut:?}");
        let point = session.guide_points[1];
        let angle = if cut == GemCut::Diamond { 30.0_f64 } else { 22.5_f64 };
        assert!((point[1] / point[0] - (2. / 3.) * angle.to_radians().tan()).abs() < 1e-9, "{cut:?}");
        controller.submit("").unwrap();
        assert_eq!(controller.document().groups.len(), 3, "{cut:?}");
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1, "{cut:?}");
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn marquise_prong_guides_support_all_available_cuts() {
    for cut in [GemCut::Diamond, GemCut::Simple, GemCut::Gem, GemCut::Cabochon] {
        let spec = GemSpec::from_outer_dimensions(GemShape::Marquise, cut, 6., 3., 2.5).unwrap();
        let mut gem = Entity::new("marquise", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 12, "{cut:?}");
        assert_eq!(session.guide_curves.len(), 24, "{cut:?}");
        let point = session.guide_points[1];
        let angle = if cut == GemCut::Diamond { 18.0_f64 } else { 30.0_f64 };
        assert!((point[1] / point[0] - 0.5 * angle.to_radians().tan()).abs() < 1e-9, "{cut:?}");
        controller.submit("").unwrap();
        assert_eq!(controller.document().groups.len(), 3, "{cut:?}");
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1, "{cut:?}");
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn princess_prong_guides_follow_girdle_transform_and_commit() {
    for cut in [GemCut::Diamond, GemCut::Simple] {
        let spec = GemSpec::from_outer_dimensions(GemShape::Princess, cut, 4., 4., 2.5).unwrap();
        let mut gem = Entity::new("princess", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
        gem.placement = Transform([[0.,-1.,0.,4.],[1.,0.,0.,5.],[0.,0.,1.,6.],[0.,0.,0.,1.]]);
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
        controller.submit("BezelProfile=Off").unwrap();
        controller.submit("ProngPoints=On").unwrap();
        controller.submit("HorizontalLines=On").unwrap();
        controller.submit("VerticalLines=On").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.guide_points.len(), 16);
        assert_eq!(session.guide_curves.len(), 32);
        let point = session.guide_points[0];
        assert!((point[0] - 4.).abs() < 1e-8 && (point[1] - 7.).abs() < 1e-8 && (point[2] - 6.).abs() < 1e-8);
        controller.submit("GuideMode=Scale").unwrap();
        controller.submit("GuideAmount=110").unwrap();
        assert!((controller.gem_placement_session().unwrap().guide_points[0][1] - 7.2).abs() < 1e-8);
        controller.submit("GuideMode=Offset").unwrap();
        controller.submit("GuideAmount=0.2").unwrap();
        assert!((controller.gem_placement_session().unwrap().guide_points[0][1] - 7.2).abs() < 1e-8);
        controller.submit("").unwrap();
        assert_eq!(controller.document().groups.len(), 3);
        assert!(controller.document().groups.values().all(|group| group.members.len() == 16));
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1);
        assert!(controller.document().groups.is_empty());
    }
}

#[test]
fn prong_lines_follow_rotated_gem_axes_and_commit_as_groups() {
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    // Rotate local +Z onto world -Y and local +Y onto world +Z.
    gem.placement = Transform([[1.0,0.0,0.0,4.0], [0.0,0.0,-1.0,5.0],
        [0.0,1.0,0.0,6.0], [0.0,0.0,0.0,1.0]]);
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    controller.submit("BezelProfile=Off").unwrap();
    controller.submit("HorizontalLength=2").unwrap();
    controller.submit("VerticalLength=3").unwrap();
    controller.submit("HorizontalLines=On").unwrap();
    controller.submit("VerticalLines=On").unwrap();
    assert!(controller.submit("VerticalLength=0").is_err());
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.guide_curves.len(), 24);
    let Curve::Line { start, end, .. } = &session.guide_curves[0].1 else { panic!("horizontal line") };
    assert!(((end[0] - start[0]).abs() - 2.0).abs() < 1e-9);
    assert!((end[1] - start[1]).abs() < 1e-9 && (end[2] - start[2]).abs() < 1e-9);
    let Curve::Line { start, end, .. } = &session.guide_curves[1].1 else { panic!("vertical line") };
    assert!(((end[1] - start[1]).abs() - 3.0).abs() < 1e-9);
    assert!((end[0] - start[0]).abs() < 1e-9 && (end[2] - start[2]).abs() < 1e-9);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 25);
    assert_eq!(controller.document().groups.len(), 2);
    assert!(controller.document().groups.values().all(|group| group.members.len() == 12));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    assert!(controller.document().groups.is_empty());
    controller.redo().unwrap();
    assert_eq!(controller.document().groups.len(), 2);
}

#[test]
fn gem_guides_keep_preview_and_selection_across_dock_hosts() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::gem_placement::GemPlacementTool,
        tool_panel::ToolPanel, ui::MatrixApp};
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut doc = Document::with_template_tolerance("guides dock");
    doc.entities.insert(id, gem);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(GUIDES, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("ProngPoints=On").unwrap();
    app.controller.submit("HorizontalLines=On").unwrap();
    let before = app.controller.gem_placement_session().unwrap().guide_points.clone();
    assert_eq!(before.len(), 12);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1500., 950.))), ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    frame(&mut app);
    let section = SectionId::Tool(ToolPanel::Placement(GemPlacementTool::Guides));
    assert!(app.dock_menu_section(section, DockSide::Right));
    frame(&mut app);
    assert!(app.section_rect(section.key()).is_some());
    assert_eq!(app.controller.gem_placement_session().unwrap().guide_points, before);
    assert!(app.float_menu_section(section, FloatRect { x: 400., y: 120., width: 360., height: 600. }));
    frame(&mut app);
    assert_eq!(app.controller.gem_placement_session().unwrap().guide_points, before);
    assert!(app.dock_menu_section(section, DockSide::Left));
    frame(&mut app);
    assert_eq!(app.controller.gem_placement_session().unwrap().guide_points, before);
    assert_eq!(app.controller.selected_ordered(), vec![id]);
    assert_eq!(app.controller.document().entities.len(), 1);
    app.controller.gem_placement_cancel();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn all_new_gem_placement_panels_have_persistable_dock_keys() {
    use lamynus_app::{session::gem_placement::GemPlacementTool, tool_panel::ToolPanel};
    for tool in [GemPlacementTool::CountOnCurve, GemPlacementTool::ListOnCurve, GemPlacementTool::Profile, GemPlacementTool::Guides] {
        let panel = ToolPanel::Placement(tool);
        assert_eq!(ToolPanel::from_key(panel.key()), Some(panel));
    }
}

#[test]
fn gem_profile_can_select_a_gem_after_opening() {
    let spec = GemSpec::round(4.0, 2.6).unwrap();
    let mut gem = Entity::new("stone", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.dispatch(PROFILE, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    controller.gem_placement_pick_target(id).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
}

#[test]
fn the_links_report_and_the_typed_command_reach_the_same_service() {
    let path = line("path", [0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).expect("select");
    // The typed Matrix command opens the same tool as the palette icon.
    controller.submit("gvGemOnCrv").expect("typed command");
    assert!(controller.is_running());
    controller.submit("Step=20").expect("spacing");
    controller.submit("").expect("apply");
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), 3);
    controller.select_objects(&gems).expect("select gems");
    let report = controller.gem_placement_links_report().expect("report");
    assert_eq!(report.lines().count(), 3);
    assert!(report.contains("curve"));
    assert!(report.contains("arc"));
    // The typed names of the whole family resolve to the same commands.
    assert_eq!(command_name("gvGemFlow"), Some(FLOW));
    assert_eq!(command_name("gvGemOnSurface"), Some(ON_SURFACE));
    assert!(lamynus_core::model::extension_slot_known(
        lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT
    ));
}


#[test]
fn rolled_object_curve_uses_projected_width_without_rescaling_the_source() {
    let path = line("row", [0., 0., 0.], [20., 0., 0.]);
    let object = line("pattern", [-2., -1., 0.], [2., 1., 0.]);
    let (path_id, object_id) = (path.id, object.id);
    let mut controller = controller_with(vec![path, object]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[object_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("Spacing=0.2").unwrap();
    controller.submit("SpacingMethod=Fixed").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().plans[0].stations.len(), 5);
    controller.submit("Roll=90").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(stations.len(), 10);
    assert!(stations.windows(2).all(|pair| (pair[1].arc_length_mm - pair[0].arc_length_mm - 2.2).abs() < 1e-8));
    assert!(stations.iter().all(|station| (station.spec.length_mm - 4.).abs() < 1e-8));
    let bounds: Vec<_> = stations.iter().map(|station| {
        let a = station.transform.point([-2., -1., 0.]).unwrap()[0];
        let b = station.transform.point([2., 1., 0.]).unwrap()[0];
        (a.min(b), a.max(b))
    }).collect();
    assert!(bounds.windows(2).all(|pair| (pair[1].0 - pair[0].1 - 0.2).abs() < 1e-8));
    let count = stations.len();
    controller.submit("").unwrap();
    let outputs: Vec<_> = controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::GEM_CURVE_ROW_SLOT).is_some()).map(|entity| entity.id).collect();
    assert_eq!(outputs.len(), count);
    controller.select_objects(&[outputs[0]]).unwrap();
    controller.dispatch("EditGemOnCurve", InvocationOrigin::F6).unwrap();
    let reopened = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert_eq!(reopened.len(), count);
    assert!(reopened.iter().all(|station| (station.spec.length_mm - 4.).abs() < 1e-8));
    controller.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[test]
fn snap_to_open_corner_reflows_object_pattern_by_measured_width() {
    let segment = |start, end| Curve::Line { start, end, domain: [0., 1.] };
    let path = Entity::new("corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [4.2, 0., 0.]), segment([4.2, 0., 0.], [4.2, 15.8, 0.])],
        reversed: false,
    }), None);
    let object = line("pattern", [-1., 0., 0.], [1., 0., 0.]);
    let (path_id, object_id) = (path.id, object.id);
    let mut controller = controller_with(vec![path, object]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[object_id]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    controller.submit("Step=3").unwrap();
    controller.submit("SnapToCorners=On").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().any(|station| (station.arc_length_mm - 4.2).abs() < 1e-8));
    assert!(stations.windows(2).all(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm >= 2. - 1e-8));
    let count = stations.len();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::GEM_CURVE_ROW_SLOT).is_some()).count(), count);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[test]
fn snap_to_open_corner_reflows_neighbours_to_keep_arc_clearance() {
    let segment = |start, end| Curve::Line { start, end, domain: [0., 1.] };
    let path = Entity::new("corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [4.2, 0., 0.]), segment([4.2, 0., 0.], [4.2, 15.8, 0.])],
        reversed: false,
    }), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.submit("Step=3").unwrap();
    controller.submit("SnapToCorners=On").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().any(|station| (station.arc_length_mm - 4.2).abs() < 1e-8));
    assert!(stations.windows(2).all(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm >= 2. - 1e-8));
    assert!(stations.iter().any(|station| (station.arc_length_mm - 6.2).abs() < 1e-8));
    let preview: Vec<_> = stations.iter().map(|station| station.point).collect();
    controller.submit("").unwrap();
    for point in preview {
        assert!(gem_ids(&controller).into_iter().any(|id| controller.document().entities[&id]
            .placement.point([0.; 3]).unwrap().iter().zip(point).all(|(a, b)| (*a - b).abs() < 1e-8)));
    }
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());

    let corner = 40. / 9.;
    let path = Entity::new("fitted corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [corner, 0., 0.]), segment([corner, 0., 0.], [corner, 20. - corner, 0.])],
        reversed: false,
    }), None);
    let id = path.id;
    let mut fitted = controller_with(vec![path]);
    fitted.select_objects(&[id]).unwrap();
    fitted.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    fitted.submit("Size=2").unwrap();
    fitted.submit("Spacing=0.2").unwrap();
    fitted.submit("SnapToCorners=On").unwrap();
    let stations = &fitted.gem_placement_session().unwrap().plans[0].stations;
    assert!((stations.first().unwrap().arc_length_mm - 0.).abs() < 1e-8);
    assert!((stations.last().unwrap().arc_length_mm - 20.).abs() < 1e-8);
    assert!(stations.iter().any(|station| (station.arc_length_mm - corner).abs() < 1e-8));
    assert!(stations.windows(2).all(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm >= 2.2 - 1e-8));
    assert!(stations.windows(2).all(|pair| (pair[1].arc_length_mm - pair[0].arc_length_mm - 20. / 9.).abs() < 1e-8));

    let path = Entity::new("uneven fitted corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [4.5, 0., 0.]), segment([4.5, 0., 0.], [4.5, 15.5, 0.])],
        reversed: false,
    }), None);
    let id = path.id;
    let mut uneven = controller_with(vec![path]);
    uneven.select_objects(&[id]).unwrap();
    uneven.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    uneven.submit("Size=2").unwrap();
    uneven.submit("Spacing=0.2").unwrap();
    let before = uneven.gem_placement_session().unwrap().plans.clone();
    assert!(uneven.submit("SnapToCorners=On").is_err());
    assert_eq!(uneven.gem_placement_session().unwrap().plans, before);

    let path = Entity::new("fixed corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [4.55, 0., 0.]), segment([4.55, 0., 0.], [4.55, 15.45, 0.])],
        reversed: false,
    }), None);
    let id = path.id;
    let mut fixed = controller_with(vec![path]);
    fixed.select_objects(&[id]).unwrap();
    fixed.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    fixed.submit("Size=2").unwrap();
    fixed.submit("Spacing=0.2").unwrap();
    fixed.submit("SpacingMethod=Fixed").unwrap();
    fixed.submit("SnapToCorners=On").unwrap();
    let stations = &fixed.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().any(|station| (station.arc_length_mm - 4.55).abs() < 1e-8));
    assert!(stations.windows(2).all(|pair| (pair[1].arc_length_mm - pair[0].arc_length_mm - 2.2).abs() < 1e-8));

    let path = Entity::new("infeasible corner", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [1., 0., 0.]), segment([1., 0., 0.], [1., 19., 0.])],
        reversed: false,
    }), None);
    let id = path.id;
    let mut infeasible = controller_with(vec![path]);
    infeasible.select_objects(&[id]).unwrap();
    infeasible.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    infeasible.submit("Size=2").unwrap();
    infeasible.submit("Spacing=0.2").unwrap();
    let before = infeasible.gem_placement_session().unwrap().plans.clone();
    assert!(infeasible.submit("SnapToCorners=On").is_err());
    assert_eq!(infeasible.gem_placement_session().unwrap().plans, before);
    assert!(gem_ids(&infeasible).is_empty());
}

#[test]
fn snap_to_corners_ignores_smooth_joins_and_finds_nested_corners() {
    let segment = |start, end| Curve::Line { start, end, domain: [0.0, 1.0] };
    let smooth = Entity::new("smooth", Geometry::Curve(Curve::Polycurve {
        segments: vec![segment([0., 0., 0.], [10., 0., 0.]), segment([10., 0., 0.], [30., 0., 0.])],
        reversed: false,
    }), None);
    let nested = Entity::new("nested", Geometry::Curve(Curve::Polycurve {
        segments: vec![Curve::Polycurve { segments: vec![segment([0., 0., 0.], [10., 0., 0.]),
            segment([10., 0., 0.], [10., 10., 0.])], reversed: false },
            segment([10., 10., 0.], [20., 10., 0.])], reversed: false,
    }), None);
    let Geometry::Curve(Curve::Polycurve { segments, .. }) = &nested.geometry else { unreachable!() };
    let reversed = Entity::new("reversed", Geometry::Curve(Curve::Polycurve {
        segments: segments.clone(), reversed: true,
    }), None);
    let (smooth_id, nested_id, reversed_id) = (smooth.id, nested.id, reversed.id);
    let mut controller = controller_with(vec![smooth, nested, reversed]);
    controller.select_objects(&[smooth_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Step=7").unwrap();
    let arcs = |controller: &Controller| -> Vec<f64> {
        controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.arc_length_mm).collect()
    };
    let before = arcs(&controller);
    controller.submit("SnapToCorners=On").unwrap();
    assert_eq!(arcs(&controller), before);
    controller.submit("Cancel").unwrap();
    for id in [nested_id, reversed_id] {
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.submit("Step=7").unwrap();
        controller.submit("SnapToCorners=On").unwrap();
        let plan = &controller.gem_placement_session().unwrap().plans[0];
        assert_eq!(plan.gaps_mm.len(), plan.stations.len() - 1);
        for (gap, pair) in plan.gaps_mm.iter().zip(plan.stations.windows(2)) {
            assert!((*gap - (pair[1].arc_length_mm - pair[0].arc_length_mm)).abs() < 1e-9);
        }
        let points: Vec<_> = plan.stations.iter().map(|s| s.point).collect();
        for expected in [[10., 0., 0.], [10., 10., 0.]] {
            assert!(points.iter().any(|point| (0..3).all(|i| (point[i] - expected[i]).abs() < 1e-6)));
        }
        controller.submit("").unwrap();
        assert!(!gem_ids(&controller).is_empty());
        controller.undo().unwrap();
        assert!(gem_ids(&controller).is_empty());
    }
}

#[test]
fn snap_to_corners_handles_nurbs_knots_and_reversed_parameterization() {
    use lamynus_core::geometry::NurbsCurve;
    let nurbs = |name: &str, last: [f64; 3], reversed: bool| Entity::new(name,
        Geometry::Curve(Curve::Nurbs(NurbsCurve { degree: 1, poles: vec![[0., 0., 0.], [10., 0., 0.], last],
            weights: vec![1.; 3], knots: vec![2., 2., 5., 8., 8.], domain: [2., 8.],
            periodic: false, reversed, seam: None })), None);
    let forward = nurbs("corner", [10., 10., 0.], false);
    let reversed = nurbs("corner reversed", [10., 10., 0.], true);
    let smooth = nurbs("smooth", [20., 0., 0.], false);
    let ids = [forward.id, reversed.id, smooth.id];
    let mut controller = controller_with(vec![forward, reversed, smooth]);
    for (index, id) in ids.into_iter().enumerate() {
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.submit("Step=7").unwrap();
        let before: Vec<_> = controller.gem_placement_session().unwrap().plans[0].stations.iter()
            .map(|station| station.point).collect();
        controller.submit("SnapToCorners=On").unwrap();
        let after: Vec<_> = controller.gem_placement_session().unwrap().plans[0].stations.iter()
            .map(|station| station.point).collect();
        if index == 2 { assert_eq!(after, before); }
        else { assert!(after.iter().any(|p| (p[0] - 10.0).abs() < 1e-6 && p[1].abs() < 1e-6)); }
        controller.submit("").unwrap();
        if index != 2 {
            assert!(gem_ids(&controller).iter().any(|id| {
                let placement = controller.document().entities[id].placement;
                (placement.0[0][3] - 10.0).abs() < 1e-6 && placement.0[1][3].abs() < 1e-6
            }));
        }
        controller.undo().unwrap();
    }
}

#[test]
fn curve_step_on_closed_source_keeps_partial_endpoint_and_refuses_seam_overlap() {
    let segment = |start, end| Curve::Line { start, end, domain: [0., 1.] };
    let points = [[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.], [0., 0., 0.]];
    let path = Entity::new("closed", Geometry::Curve(Curve::Polycurve {
        segments: points.windows(2).map(|pair| segment(pair[0], pair[1])).collect(), reversed: false,
    }), None);
    let source = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[source]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Start=25%").unwrap();
    controller.submit("Step=10").unwrap();
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert_eq!(plan.stations.len(), 4);
    assert!((plan.stations.last().unwrap().arc_length_mm - 40.).abs() < 1e-6);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 4);
    assert!(gem_ids(&controller).iter().all(|id| link(&controller, *id).source == PlacementSource::Curve { id: source }));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());

    controller.select_objects(&[source]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=2").unwrap();
    controller.submit("Step=10").unwrap();
    let before = controller.gem_placement_session().unwrap().preview_count();
    assert!(controller.submit("Step=13").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), before);
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn snap_to_corners_detects_closed_seam_at_the_end_of_a_partial_range() {
    let segment = |start, end| Curve::Line { start, end, domain: [0.0, 1.0] };
    let points = [[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.], [0., 0., 0.]];
    let path = Entity::new("closed", Geometry::Curve(Curve::Polycurve {
        segments: points.windows(2).map(|pair| segment(pair[0], pair[1])).collect(), reversed: false,
    }), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Start=10%").unwrap();
    controller.submit("Step=7").unwrap();
    controller.submit("SnapToCorners=On").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().any(|station| (station.arc_length_mm - 40.0).abs() < 1e-6
        && station.point.iter().all(|value| value.abs() < 1e-6)));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert!(gems.iter().any(|id| {
        let placement = controller.document().entities[id].placement;
        (0..3).all(|axis| placement.0[axis][3].abs() < 1e-6)
    }));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Step=7").unwrap();
    controller.submit("SnapToCorners=On").unwrap();
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert_eq!(plan.gaps_mm.len(), plan.stations.len());
    assert!((plan.gaps_mm.iter().sum::<f64>() - 40.0).abs() < 1e-6);
}

#[test]
fn snap_to_corners_does_not_snap_a_smooth_closed_seam() {
    let circle = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 10., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let path = Entity::new("smooth closed", Geometry::Curve(Curve::Polycurve {
        segments: vec![circle], reversed: false,
    }), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Start=10%").unwrap();
    controller.submit("Step=7").unwrap();
    let arcs = |controller: &Controller| -> Vec<f64> {
        controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.arc_length_mm).collect()
    };
    let before = arcs(&controller);
    controller.submit("SnapToCorners=On").unwrap();
    assert_eq!(arcs(&controller), before);
}

#[test]
fn basic_closed_circle_preview_and_commit_keep_round_gem_clearance() {
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let path = Entity::new("closed circle", Geometry::Curve(curve), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=3", "Spacing=0.1"] {
        controller.submit(option).unwrap();
    }
    for mode in ["Spacing", "Gem", "Fixed"] {
        controller.submit(&format!("SpacingMethod={mode}")).unwrap();
        let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
        assert_eq!(stations.len(), 5, "{mode}");
        for (a, b) in stations.iter().zip(stations.iter().cycle().skip(1)) {
            let distance = (0..3).map(|axis| (a.point[axis] - b.point[axis]).powi(2)).sum::<f64>().sqrt();
            assert!(distance - (a.spec.length_mm + b.spec.length_mm) * 0.5 >= 0.1 - 1e-7, "{mode}");
        }
    }
    controller.submit("").unwrap();
    let original = gem_ids(&controller);
    assert_eq!(original.len(), 5);
    let filename = std::env::temp_dir().join(format!("lamynus-circle-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut controller = reopened.unwrap();
    controller.select_objects(&[original[0]]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    controller.submit("Spacing=0.6").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().plans[0].stations.len(), 4);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 4);
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller), original);
    controller.redo().unwrap();
    assert_eq!(gem_ids(&controller).len(), 4);
    let after = gem_ids(&controller);
    let placements: Vec<_> = after.iter().map(|id| controller.document().entities[id].placement).collect();
    controller.select_objects(&after).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in after.iter().zip(placements) {
        let actual = controller.document().entities[id].placement.0;
        for row in 0..3 { for col in 0..4 { assert!((actual[row][col] - expected.0[row][col]).abs() < 1e-7); } }
    }
}

#[test]
fn partial_circle_row_preview_and_commit_keep_round_clearance() {
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let path = Entity::new("circle", Geometry::Curve(curve), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=3", "Spacing=0.1", "Start=10"] {
        controller.submit(option).unwrap();
    }
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    controller.submit("End=60").unwrap();
    for mode in ["Spacing", "Gem", "Fixed"] {
        controller.submit(&format!("SpacingMethod={mode}")).unwrap();
        let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
        assert_eq!(stations.len(), 3, "{mode}");
        for pair in stations.windows(2) {
            let distance = (0..3).map(|i| (pair[0].point[i] - pair[1].point[i]).powi(2)).sum::<f64>().sqrt();
            assert!(distance - (pair[0].spec.length_mm + pair[1].spec.length_mm) * 0.5 >= 0.1 - 1e-7, "{mode}");
        }
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn circular_arc_row_preview_and_commit_keep_round_clearance() {
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [10., 11.], angle_domain: Some([0.4, 0.4 + std::f64::consts::PI]) };
    let path = Entity::new("arc", Geometry::Curve(curve), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=3", "Spacing=0.1"] { controller.submit(option).unwrap(); }
    for mode in ["Spacing", "Gem", "Fixed"] {
        controller.submit(&format!("SpacingMethod={mode}")).unwrap();
        let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
        assert_eq!(stations.len(), 3, "{mode}");
        for pair in stations.windows(2) {
            let distance = (0..3).map(|i| (pair[0].point[i] - pair[1].point[i]).powi(2)).sum::<f64>().sqrt();
            assert!(distance - (pair[0].spec.length_mm + pair[1].spec.length_mm) * 0.5 >= 0.1 - 1e-7, "{mode}");
        }
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 3);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn long_circle_row_refuses_impossible_spacing_and_commits_fixed() {
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let path = Entity::new("circle", Geometry::Curve(curve), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=3", "Spacing=0.1", "SpacingMethod=Fixed", "End=90"] {
        controller.submit(option).unwrap();
    }
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    let original_count = stations.len();
    assert!(original_count > 2);
    assert!(controller.submit("SpacingMethod=Spacing").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().plans[0].stations.len(), original_count);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), original_count);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn advanced_builder_uses_percent_range_and_clearance_modes() {
    let path = line("advanced", [0., 0., 0.], [100., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    let initial = &controller.gem_placement_session().unwrap().plans[0];
    assert!((initial.range[0] - 20.0).abs() < 1e-8 && (initial.range[1] - 80.0).abs() < 1e-8);
    assert!(initial.stations.iter().all(|station| (station.spec.length_mm - 2.0).abs() < 1e-8));
    controller.submit("Size=4").unwrap();
    controller.submit("Spacing=2").unwrap();
    controller.submit("End=82").unwrap();
    for mode in ["Spacing", "Gem", "Fixed"] {
        controller.submit(&format!("SpacingMethod={mode}")).unwrap();
        let plan = &controller.gem_placement_session().unwrap().plans[0];
        assert_eq!(plan.stations.len(), 11);
        let (pitch, diameter, start) = match mode {
            "Spacing" => (6.2, 4.0, 20.0),
            "Gem" => (6.2, 4.2, 20.0),
            _ => (6.0, 4.0, 21.0),
        };
        assert!(plan.gaps_mm.iter().all(|gap| (*gap - pitch).abs() < 1e-7));
        assert!((plan.stations[0].spec.length_mm - diameter).abs() < 1e-7);
        assert!((plan.stations[0].arc_length_mm - start).abs() < 1e-7);
    }
    controller.submit("TaperDiameter=On").unwrap();
    controller.submit("EndSize=2").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!((stations.first().unwrap().spec.length_mm - 4.0).abs() < 1e-8);
    assert!((stations.last().unwrap().spec.length_mm - 2.0).abs() < 1e-8);
    controller.submit("").unwrap();
    assert!(!gem_ids(&controller).is_empty());
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn advanced_mirror_reflects_taper_and_offsets_and_round_trips_follow() {
    let path = line("path", [0., 0., 0.], [100., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=4", "Spacing=2", "TaperDiameter=On", "EndSize=2",
        "YOffset=1", "TaperYOffset=On", "EndYOffset=3", "Mirror=On"] {
        controller.submit(option).unwrap();
    }
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    let stations = &plan.stations;
    assert!(stations.len() > 3);
    for (a, b) in stations.iter().zip(stations.iter().rev()) {
        assert!((a.arc_length_mm + b.arc_length_mm - 100.0).abs() < 1e-7);
        assert!((a.spec.length_mm - b.spec.length_mm).abs() < 1e-7);
        assert!((a.point[1] - b.point[1]).abs() < 1e-7);
    }
    let expected: Vec<_> = stations.iter().map(|s| s.transform).collect();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let mut actual: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    actual.sort_by(|a, b| a.0[0][3].total_cmp(&b.0[0][3]));
    for (actual, expected) in actual.iter().zip(expected) {
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn advanced_mirror_fixed_retains_one_center_stone_without_overlap() {
    let path = line("path", [0., 0., 0.], [100., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Size=4", "Spacing=2", "End=82", "SpacingMethod=Fixed", "Mirror=On"] {
        controller.submit(option).unwrap();
    }
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert!(plan.stations.len() > 3);
    assert!(plan.gaps_mm.iter().all(|gap| *gap >= 6.0 - 1e-7));
    controller.submit("Mirror=Off").unwrap();
    assert!((controller.gem_placement_session().unwrap().plans[0].range[1] - 82.0).abs() < 1e-8);
}

#[test]
fn advanced_close_starts_at_selected_arc_without_duplicate_and_follows_after_reopen() {
    let path = Entity::new("closed", Geometry::Curve(Curve::Circle {
        center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.], radius: 10.,
        domain: [0., std::f64::consts::TAU], angle_domain: None,
    }), None);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Start=25", "Size=3", "Spacing=1", "Close=On"] { controller.submit(option).unwrap(); }
    assert!(controller.submit("End=50").is_err());
    let plan = &controller.gem_placement_session().unwrap().plans[0];
    assert!(plan.closed && plan.stations.len() > 3);
    assert!((plan.stations[0].point[0]).abs() < 1e-6 && (plan.stations[0].point[1] - 10.0).abs() < 1e-6);
    assert_eq!(plan.gaps_mm.len(), plan.stations.len());
    assert!((plan.gaps_mm.iter().sum::<f64>() - 20.0 * std::f64::consts::PI).abs() < 1e-6);
    assert!(plan.stations.iter().all(|s| s.arc_length_mm < plan.total_length_mm));
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    let expected: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
    let filename = std::env::temp_dir().join(format!("lamynus-advanced-close-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut controller = reopened.unwrap();
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    for (id, expected) in expected {
        let actual = controller.document().entities[&id].placement;
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn advanced_catalog_shape_survives_size_taper_preview_and_commit() {
    let path = line("path", [0., 0., 0.], [100., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    controller.submit("CuletDir=Down").unwrap();
    controller.submit("Size=4").unwrap();
    controller.submit("TaperDiameter=On").unwrap();
    controller.submit("EndSize=2").unwrap();
    let oval = GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Diamond, 6., 4., 2.5).unwrap();
    controller.gem_count_set_shape(oval).unwrap();
    controller.submit("Size=6").unwrap();
    controller.submit("EndSize=3").unwrap();
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.iter().all(|s| s.spec.shape == GemShape::Oval));
    assert!((stations.first().unwrap().spec.length_mm - 6.).abs() < 1e-8);
    assert!((stations.first().unwrap().spec.width_mm - 4.).abs() < 1e-8);
    assert!((stations.last().unwrap().spec.length_mm - 3.).abs() < 1e-8);
    assert!((stations.last().unwrap().spec.width_mm - 2.).abs() < 1e-8);
    let count = stations.len();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), count);
    assert!(gems.iter().all(|id| record(&controller, *id).spec.shape == GemShape::Oval));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn advanced_copy_and_reset_keep_source_and_undo_rows_separately() {
    let path = line("path", [0., 0., 0.], [100., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    for option in ["CuletDir=Down", "Start=10", "End=90", "Size=4", "Spacing=2", "YOffset=3", "TaperDiameter=On", "EndSize=2", "Mirror=On"] {
        controller.submit(option).unwrap();
    }
    let first_count = controller.gem_placement_session().unwrap().preview_count();
    controller.submit("Copy").unwrap();
    assert!(controller.is_running());
    assert_eq!(gem_ids(&controller).len(), first_count);
    controller.submit("Reset").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.plans[0].curve, Some(id));
    assert!((session.plans[0].range[0] - 20.).abs() < 1e-8);
    assert!((session.plans[0].range[1] - 80.).abs() < 1e-8);
    assert!(session.end_spec.is_none());
    assert!(session.plans[0].stations.iter().all(|s| (s.spec.length_mm - 2.).abs() < 1e-8));
    let second_count = session.preview_count();
    assert_eq!(gem_ids(&controller).len(), first_count);
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), first_count + second_count);
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller).len(), first_count);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.redo().unwrap(); controller.redo().unwrap();
    assert_eq!(gem_ids(&controller).len(), first_count + second_count);
}

#[test]
fn advanced_close_follows_original_polycurve_and_nurbs_after_reseaming() {
    use lamynus_core::{curve_ops::{arc_length, parameter_at_length, point_at}, geometry::NurbsCurve};
    let points = [[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.], [0., 0., 0.]];
    let polycurve = Curve::Polycurve { segments: points.windows(2).map(|p| Curve::Line {
        start: p[0], end: p[1], domain: [0., 1.],
    }).collect(), reversed: false };
    let nurbs = Curve::Nurbs(NurbsCurve { degree: 1, poles: points.to_vec(), weights: vec![1.; 5],
        knots: vec![0., 0., 1., 2., 3., 4., 4.], domain: [0., 4.],
        periodic: false, reversed: true, seam: None });
    for curve in [polycurve, nurbs] {
        let limits = Limits::default();
        let total = arc_length(&curve, &limits).unwrap();
        let start = point_at(&curve, parameter_at_length(&curve, total * 0.125, &limits).unwrap(), &limits).unwrap();
        let path = Entity::new("closed", Geometry::Curve(curve), None);
        let id = path.id;
        let mut controller = controller_with(vec![path]);
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
        for option in ["CuletDir=Down", "Start=12.5", "Size=2", "Spacing=0.5", "Close=On"] { controller.submit(option).unwrap(); }
        let plan = &controller.gem_placement_session().unwrap().plans[0];
        assert!(plan.closed && plan.stations.len() > 3);
        assert!((0..3).all(|i| (plan.stations[0].point[i] - start[i]).abs() < 1e-6));
        assert_eq!(plan.gaps_mm.len(), plan.stations.len());
        controller.submit("").unwrap();
        let gems = gem_ids(&controller);
        let expected: Vec<_> = gems.iter().map(|id| (*id, controller.document().entities[id].placement)).collect();
        let filename = std::env::temp_dir().join(format!("lamynus-advanced-reseam-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&filename).unwrap();
        let reopened = Controller::from_file(&filename, Limits::default());
        std::fs::remove_file(filename).unwrap();
        let mut controller = reopened.unwrap();
        controller.select_objects(&gems).unwrap();
        controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
        controller.submit("").unwrap();
        for (id, expected) in expected {
            let actual = controller.document().entities[&id].placement;
            for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
        }
    }
}

#[test]
fn advanced_close_rejects_open_curve_and_keeps_preview() {
    let path = line("open", [0., 0., 0.], [30., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    let before = controller.gem_placement_session().unwrap().preview_count();
    assert!(controller.submit("Close=On").is_err());
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), before);
}

#[test]
fn advanced_surface_guide_pull_offsets_and_follow_use_the_same_frames() {
    let path = line("path", [10., 20., 5.], [90., 20., 5.]);
    let guide = plane("guide", 0.0);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    for option in ["CuletDir=Surface", "Pull=On", "YOffset=1", "TaperYOffset=On", "EndYOffset=3",
        "ZOffset=1", "TaperZOffset=On", "EndZOffset=2", "Tilt=15", "Roll=20"] {
        controller.submit(option).unwrap();
    }
    let stations = &controller.gem_placement_session().unwrap().plans[0].stations;
    assert!(stations.len() > 2);
    assert!((stations.first().unwrap().point[2] - 1.0).abs() < 1e-7);
    assert!((stations.last().unwrap().point[2] - 2.0).abs() < 1e-7);
    let expected: Vec<_> = stations.iter().map(|s| s.transform).collect();
    controller.submit("").unwrap();
    let gems = gem_ids(&controller);
    assert_eq!(gems.len(), expected.len());
    controller.select_objects(&gems).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let mut actual: Vec<_> = gems.iter().map(|id| controller.document().entities[id].placement).collect();
    actual.sort_by(|a, b| a.0[0][3].total_cmp(&b.0[0][3]));
    for (actual, expected) in actual.iter().zip(expected) {
        for row in 0..3 { for col in 0..4 { assert!((actual.0[row][col] - expected.0[row][col]).abs() < 1e-6); } }
    }
}

#[test]
fn advanced_builder_refuses_deleted_orientation_guide() {
    let path = line("path", [0., 0., 0.], [100., 0., 0.]);
    let guide = line("guide", [0., 10., 0.], [100., 10., 0.]);
    let (path_id, guide_id) = (path.id, guide.id);
    let mut controller = controller_with(vec![path, guide]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("CuletDir=Curve").unwrap();
    assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[1] < -0.999));
    controller.delete_objects(&[guide_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn advanced_builder_accepts_curve_after_open_and_guards_preview_source() {
    let path = line("advanced", [0., 0., 0.], [40., 0., 0.]);
    let id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_placement_needs_target().is_some());
    controller.gem_placement_pick_target(id).unwrap();
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0);
    controller.submit("Size=2").unwrap();
    controller.submit("EndSize=1").unwrap();
    controller.delete_objects(&[id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn sphere_row_can_be_reopened_edited_and_undone() {
    use lamynus_app::session::gem_placement::CURVE_ROW_SLOT;
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller.select_objects(&[path_id]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    for option in ["ObjectType=Sphere", "SpacingMethod=Fixed", "Size=4", "Spacing=2"] {
        controller.submit(option).unwrap();
    }
    assert!(controller.gem_placement_session().unwrap().previews_spheres());
    controller.submit("").unwrap();
    let rows = |controller: &Controller| -> Vec<ObjectId> {
        controller.document().entities.values().filter(|entity| entity.extension(CURVE_ROW_SLOT).is_some())
            .map(|entity| entity.id).collect()
    };
    let before = rows(&controller);
    assert_eq!(before.len(), 6);
    assert!(gem_ids(&controller).is_empty());
    let filename = std::env::temp_dir().join(format!("lamynus-sphere-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut controller = reopened.unwrap();
    controller.select_objects(&[before[0]]).unwrap();
    controller.dispatch("EditGemOnCurve", InvocationOrigin::F6).unwrap();
    assert!(controller.gem_placement_session().unwrap().previews_spheres());
    controller.submit("End=60%").unwrap();
    controller.submit("").unwrap();
    assert_eq!(rows(&controller).len(), 4);
    assert!(gem_ids(&controller).is_empty());
    controller.undo().unwrap();
    assert_eq!(rows(&controller), before);
}

#[test]
fn matrix_macro_fits_clearance_and_f6_edits_the_same_row() {
    let path = line("row", [0., 0., 0.], [30., 0., 0.]);
    let path_id = path.id;
    let mut controller = controller_with(vec![path]);
    controller
        .submit("_gvGemOnCrv _SpacingMethod=_Fixed _Size=4 _Spacing=2")
        .unwrap();
    controller.gem_placement_pick_target(path_id).unwrap();
    let first = controller.gem_placement_session().unwrap().plans[0].stations.as_slice();
    assert_eq!(first.len(), 6);
    assert!((first[1].arc_length_mm - first[0].arc_length_mm - 6.0).abs() < 1e-8);
    controller.submit("").unwrap();
    let before = gem_ids(&controller);
    let filename = std::env::temp_dir().join(format!("lamynus-gem-row-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let reopened = Controller::from_file(&filename, Limits::default());
    std::fs::remove_file(filename).unwrap();
    let mut controller = reopened.unwrap();
    controller.select_objects(&[before[0]]).unwrap();
    controller.dispatch("EditGemOnCurve", InvocationOrigin::F6).unwrap();
    controller.submit("End=60%").unwrap();
    controller.submit("").unwrap();
    let after = gem_ids(&controller);
    assert_eq!(after.len(), 4);
    assert!(after.iter().all(|id| before.contains(id)));
    controller.undo().unwrap();
    assert_eq!(gem_ids(&controller), before);
}

#[test]
fn gem_on_surface_rejects_overlapping_trim_holes_when_selecting_source() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    let mut entity = plane("overlapping trim holes", 8.0);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let uv = |a: f64, b: f64| [u[0] + a * (u[1] - u[0]), v[0] + b * (v[1] - v[0])];
    let trim = TrimmedSurface {
        underlying: surface.clone(),
        outer: vec![uv(0., 0.), uv(1., 0.), uv(1., 1.), uv(0., 1.)],
        inners: vec![
            vec![uv(0.2, 0.2), uv(0.2, 0.6), uv(0.6, 0.6), uv(0.6, 0.2)],
            vec![uv(0.4, 0.4), uv(0.4, 0.8), uv(0.8, 0.8), uv(0.8, 0.4)],
        ],
        reversed: false,
    };
    set_trimmed_surface(&mut entity, &trim, &limits).unwrap();
    let id = entity.id;
    let mut preselected = controller_with(vec![entity.clone()]);
    preselected.select_objects(&[id]).unwrap();
    let before = preselected.document().clone();
    assert!(preselected.dispatch(ON_SURFACE, InvocationOrigin::Cmd).is_err());
    assert_eq!(preselected.document(), &before);
    let mut picked = controller_with(vec![entity]);
    picked.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    let before = picked.document().clone();
    assert!(picked.gem_placement_pick_target(id).is_err());
    assert_eq!(picked.document(), &before);
    assert!(!picked.gem_surface_manual());
}

#[test]
fn surface_reset_before_picking_a_target_restores_placement_controls() {
    let mut controller = controller_with(Vec::new());
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    for option in ["Angle=35", "Spacing=0.4", "VerticalOffset=0.3"] {
        controller.submit(option).unwrap();
    }
    assert_eq!(controller.gem_placement_session().unwrap().surface_params.rotation_deg, 35.);
    controller.submit("Reset").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert_eq!(session.surface_params.rotation_deg, 0.);
    assert_eq!(session.surface_params.z_offset_mm, 0.);
    assert_eq!(session.surface_spacing, 0.15);
    assert!(!controller.gem_surface_manual());
    assert!(controller.document().entities.is_empty());
    assert_eq!(controller.coordinator().undo_len(), 0);
}

#[cfg(feature = "occt-brep")]
#[test]
fn manual_surface_stations_survive_uv_grid_options() {
    use lamynus_scene::camera::Ray;
    let entity = plane("surface", 0.0);
    let id = entity.id;
    let mut controller = controller_with(vec![entity]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.gem_surface_click(Ray { origin: [10., 10., 10.], direction: [0., 0., -1.] }, None).unwrap();
    let before: Vec<_> = controller.gem_placement_session().unwrap().preview_stations().cloned().collect();
    assert_eq!(before.len(), 1);
    for option in ["U=0.5", "V=0.5", "Grid=2"] {
        assert!(controller.submit(option).is_err(), "{option} must not discard manual placements");
        let after: Vec<_> = controller.gem_placement_session().unwrap().preview_stations().cloned().collect();
        assert_eq!(after, before);
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 1);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_on_surface_preserves_material_at_each_click_and_undo_point() {
    use lamynus_scene::camera::Ray;
    let entity = plane("surface", 0.0);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let point = |fraction: f64| lamynus_core::surface_kernel::evaluate(surface,
        u[0] + fraction * (u[1] - u[0]), (v[0] + v[1]) * 0.5, &Limits::default()).unwrap();
    let a = point(0.25);
    let b = point(0.75);
    let id = entity.id;
    let mut controller = controller_with(vec![entity]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    let ray = |p: [f64; 3]| Ray { origin: [p[0], p[1], p[2] + 10.], direction: [0., 0., -1.] };
    controller.submit("Material=Ruby").unwrap();
    controller.gem_surface_click(ray(a), None).unwrap();
    controller.submit("Material=Sapphire").unwrap();
    controller.gem_surface_click(ray(b), None).unwrap();
    controller.submit("Undo").unwrap();
    controller.submit("Material=Emerald").unwrap();
    controller.gem_surface_click(ray(b), None).unwrap();
    controller.submit("").unwrap();
    let gems: Vec<_> = gem_ids(&controller).into_iter().map(|id| {
        let entity = &controller.document().entities[&id];
        (entity.placement.point([0.; 3]).unwrap(), gem_record(entity).unwrap().material)
    }).collect();
    assert_eq!(gems.len(), 2);
    assert!(gems.iter().any(|(point, material)| (point[0] - a[0]).abs() < 1e-6 && material == "ruby"));
    assert!(gems.iter().any(|(point, material)| (point[0] - b[0]).abs() < 1e-6 && material == "emerald"));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[test]
fn stale_placement_preview_surface_keeps_click_materials() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::{Ray, Viewport}, workspace::ViewId};
    let entity = plane("surface", 0.0);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let point = |fraction: f64| lamynus_core::surface_kernel::evaluate(surface,
        u[0] + fraction * (u[1] - u[0]), (v[0] + v[1]) * 0.5, &Limits::default()).unwrap();
    let (a, b, hover) = (point(0.25), point(0.75), point(0.5));
    let id = entity.id;
    let mut document = Document::with_template_tolerance("surface colors");
    document.entities.insert(id, entity);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    let ray = |p: [f64; 3]| Ray { origin: [p[0], p[1], p[2] + 10.], direction: [0., 0., -1.] };
    app.controller.submit("Material=Ruby").unwrap();
    app.controller.gem_surface_click(ray(a), None).unwrap();
    app.controller.submit("Shape=Oval").unwrap();
    app.controller.submit("Material=Emerald").unwrap();
    app.controller.gem_surface_click(ray(b), None).unwrap();
    app.controller.submit("Shape=Round").unwrap();
    app.controller.submit("Material=Sapphire").unwrap();
    app.controller.gem_surface_hover(Some(ray(hover)), None);
    let shapes: Vec<_> = app.controller.gem_placement_session().unwrap().preview_stations().map(|station| station.spec.shape).collect();
    assert_eq!(shapes, vec![GemShape::Round, GemShape::Oval, GemShape::Round]);
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let context = egui::Context::default();
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_placement_preview_ui(ui, &view, viewport, rect));
    for color in [egui::Color32::from_rgb(190, 30, 45), egui::Color32::from_rgb(20, 130, 70),
                  egui::Color32::from_rgb(30, 60, 160)] {
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == color)));
    }
    output.textures_delta.clear();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let before_apply = app.controller.document().entities.clone();
    let stale = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_placement_preview_ui(ui, &view, viewport, rect));
    for color in [egui::Color32::from_rgb(190, 30, 45), egui::Color32::from_rgb(20, 130, 70),
                  egui::Color32::from_rgb(30, 60, 160)] {
        assert!(!stale.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == color)));
    }
    assert!(matches!(app.controller.submit(""), Err(lamynus_core::Error::Stale(_))));
    assert_eq!(app.controller.document().entities, before_apply);
}

#[cfg(feature = "test-fixtures")]
#[test]
fn stale_placement_preview_curve_count_and_list() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    for command in [COUNT_ON_CURVE, LIST_ON_CURVE] {
        let source = line("source", [-10., 0., 0.], [10., 0., 0.]);
        let id = source.id;
        let mut document = Document::with_template_tolerance("curve preview freshness");
        document.entities.insert(id, source);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        if command == LIST_ON_CURVE { app.controller.submit("Sizes=2,2,2").unwrap(); }
        assert!(app.controller.gem_placement_session().unwrap().preview_count() > 0);
        let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
        let context = egui::Context::default();
        let render = |app: &mut MatrixApp| {
            let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
                |ui| app.test_gem_placement_preview_ui(ui, &view, viewport, rect));
            let count = output.shapes.iter().filter(|shape| matches!(&shape.shape,
                egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
            output.textures_delta.clear();
            count
        };
        assert!(render(&mut app) > 0, "{command}");
        app.controller.select_objects(&[id]).unwrap();
        app.controller.numeric_move([0., 1., 0.]).unwrap();
        let before_apply = app.controller.document().entities.clone();
        assert_eq!(render(&mut app), 0, "{command}");
        assert!(matches!(app.controller.submit(""), Err(lamynus_core::Error::Stale(_))));
        assert_eq!(app.controller.document().entities, before_apply);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_on_surface_uses_forward_source_ray_and_trim_and_commits_one_batch() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    use lamynus_scene::camera::Ray;
    let limits = Limits::default();
    let mut entity = plane("source with a hole", 8.0);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let [u, v] = surface.domain;
    let uv = |a: f64, b: f64| [u[0] + a * (u[1] - u[0]), v[0] + b * (v[1] - v[0])];
    let trim = TrimmedSurface {
        underlying: surface.clone(),
        outer: vec![uv(0., 0.), uv(1., 0.), uv(1., 1.), uv(0., 1.)],
        inners: vec![vec![uv(0.4, 0.4), uv(0.4, 0.6), uv(0.6, 0.6), uv(0.6, 0.4)]],
        reversed: false,
    };
    let hole = lamynus_core::surface_kernel::evaluate(surface, uv(0.5, 0.5)[0], uv(0.5, 0.5)[1], &limits).unwrap();
    let target = lamynus_core::surface_kernel::evaluate(surface, uv(0.25, 0.75)[0], uv(0.25, 0.75)[1], &limits).unwrap();
    set_trimmed_surface(&mut entity, &trim, &limits).unwrap();
    let source = entity.id;
    let mut controller = controller_with(vec![entity]);
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_target(source).unwrap();
    assert!(controller.gem_surface_manual());
    let ray = |point: [f64; 3], direction: [f64; 3]| Ray {
        origin: std::array::from_fn(|axis| point[axis] - 20.0 * direction[axis]),
        direction,
    };
    assert!(controller.gem_surface_click(ray(hole, [0.,0.,-1.]), None).is_err());
    for direction in [[0.,0.,-1.], [0.6,0.,-0.8]] {
        controller.gem_surface_click(ray(target, direction), None).unwrap();
    }
    assert!(gem_ids(&controller).is_empty());
    controller.submit("").unwrap();
    let ids = gem_ids(&controller);
    assert_eq!(ids.len(), 2);
    for id in ids {
        let point = controller.document().entities[&id].placement.point([0.;3]).unwrap();
        assert!(point.iter().zip(target).all(|(actual, expected)| (*actual - expected).abs() < 1e-6));
        assert_eq!(link(&controller, id).source, PlacementSource::Surface { id: source });
    }
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn gem_on_surface_reference_spacing_ring_changes_in_viewport() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let source = plane("surface", 0.);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut reference = Entity::new("reference", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    reference.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    reference.placement = Transform::scale([2., 2., 2.]).unwrap();
    let ids = [source.id, reference.id];
    let mut document = Document::with_template_tolerance("surface reference viewport");
    document.entities.insert(source.id, source);
    document.entities.insert(reference.id, reference);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[ids[0]]).unwrap();
    app.controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    app.controller.select_objects(&[ids[1]]).unwrap();
    app.controller.submit("Gems=On").unwrap();
    app.controller.submit("Spacing=0").unwrap();
    let context = egui::Context::default();
    let ring_width = |app: &mut MatrixApp| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1500., 950.))), ..Default::default() };
        let mut output = context.run_ui(input, |ui| app.show(ui));
        let widths: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Path(path) if path.points.len() == 25 => {
                let min = path.points.iter().map(|point| point.x).fold(f32::INFINITY, f32::min);
                let max = path.points.iter().map(|point| point.x).fold(f32::NEG_INFINITY, f32::max);
                Some(max - min)
            }
            _ => None,
        }).filter(|width| *width > 1.).collect();
        output.textures_delta.clear();
        widths
    };
    let _ = ring_width(&mut app);
    let before = ring_width(&mut app);
    assert!(!before.is_empty(), "reference ring is visible");
    app.controller.submit("Spacing=1").unwrap();
    let after = ring_width(&mut app);
    assert_eq!(before.len(), after.len());
    assert!(before.iter().zip(after.iter()).any(|(a, b)| (b / a - 1.25).abs() < 0.02),
        "expected diameter 4 mm to grow to 5 mm: {before:?} -> {after:?}");
}

#[test]
fn gem_on_surface_reference_spacing_is_in_world_units_for_scaled_and_sheared_instances() {
    use lamynus_app::session::gem_placement::surface_reference_spacing_ring;
    let transforms = [
        Transform([[2.,0.,0.,10.], [0.,2.,0.,20.], [0.,0.,2.,30.], [0.,0.,0.,1.]]),
        Transform([[2.,1.,0.,10.], [0.,3.,0.,20.], [0.,0.,1.,30.], [0.,0.,0.,1.]]),
        Transform([[-2.,0.,0.,10.], [0.,1.,0.,20.], [0.,0.,1.,30.], [0.,0.,0.,1.]]),
    ];
    for transform in transforms {
        let base = surface_reference_spacing_ring(transform, 2., 0.).unwrap();
        let spaced = surface_reference_spacing_ring(transform, 2., 1.).unwrap();
        assert_eq!(base.len(), 25);
        for index in 0..24 {
            let delta: [f64; 3] = std::array::from_fn(|axis| spaced[index][axis] - base[index][axis]);
            let length = delta.iter().map(|v| v*v).sum::<f64>().sqrt();
            assert!((length - 0.5).abs() < 1e-10);
            let angle = std::f64::consts::TAU * index as f64 / 24.;
            let (sin, cos) = angle.sin_cos();
            let tangent: [f64; 3] = std::array::from_fn(|axis| -sin * transform.0[axis][0] + cos * transform.0[axis][1]);
            assert!(delta.iter().zip(tangent).map(|(a,b)| a*b).sum::<f64>().abs() < 1e-10);
            let center = transform.point([0.; 3]).unwrap();
            assert!((0..3).map(|axis| delta[axis] * (base[index][axis] - center[axis])).sum::<f64>() > 0.);
        }
    }
    assert!(surface_reference_spacing_ring(Transform::identity(), 2., -1.).is_err());
}

#[test]
fn gem_on_surface_reference_guides_resolve_nested_gem_placement() {
    let source = plane("surface", 0.);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut member = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    member.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).as_extension().unwrap());
    member.placement = Transform::translation([1., 2., 3.]);
    let inner = lamynus_core::model::Definition::new("inner", vec![member]);
    let inner_id = inner.id;
    let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    nested.placement = Transform::translation([4., 5., 6.]);
    let outer = lamynus_core::model::Definition::new("outer", vec![nested]);
    let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
    root.placement = Transform::translation([10., 20., 30.]);
    let ids = [source.id, root.id];
    let mut document = Document::with_template_tolerance("surface nested references");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(source.id, source);
    document.entities.insert(root.id, root);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("Gems=On").unwrap();
    let session = controller.gem_placement_session().unwrap();
    let guides: Vec<_> = session.surface_reference_guides(&controller).collect();
    assert_eq!(guides.len(), 1);
    assert_eq!(guides[0].0.point([0.; 3]).unwrap(), [15., 27., 39.]);
    assert_eq!(guides[0].1, 2.);
    let mut document = controller.document().clone();
    document.definitions.get_mut(&inner_id).unwrap().members[0].placement = Transform::translation([7., 8., 9.]);
    let changed = Controller::new(document.clone(), Limits::default()).unwrap();
    assert_eq!(session.surface_reference_guides(&changed).next().unwrap().0.point([0.; 3]).unwrap(), [21., 33., 45.]);
    let mut second = document.definitions[&inner_id].members[0].clone();
    second.id = ObjectId::new();
    second.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(GemSpec::round(2., 1.3).unwrap()).as_extension().unwrap());
    document.definitions.get_mut(&inner_id).unwrap().members.push(second);
    let mut ambiguous = Controller::new(document, Limits::default()).unwrap();
    assert_eq!(session.surface_reference_guides(&ambiguous).count(), 0);
    ambiguous.select_objects(&[ids[0]]).unwrap();
    ambiguous.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    ambiguous.select_objects(&[ids[1]]).unwrap();
    assert!(ambiguous.submit("Gems=On").is_err());
    assert_eq!(ambiguous.gem_placement_session().unwrap().surface_reference_guides(&ambiguous).count(), 0);
}

#[test]
fn gem_on_surface_reference_guides_follow_current_document() {
    let source = plane("surface", 8.);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut reference = Entity::new("reference", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    reference.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).as_extension().unwrap());
    let mut second = reference.clone();
    second.id = ObjectId::new();
    second.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(GemSpec::round(2., 1.3).unwrap()).as_extension().unwrap());
    let ids = [source.id, reference.id, second.id];
    let mut controller = controller_with(vec![source, reference, second]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_SURFACE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&ids[1..]).unwrap();
    controller.submit("Gems=On").unwrap();
    let session = controller.gem_placement_session().unwrap();
    let mut document = controller.document().clone();
    let guides: Vec<_> = session.surface_reference_guides(&controller).collect();
    assert_eq!(guides.len(), 2);
    assert_eq!(guides[0].1, 2.);
    document.entities.get_mut(&ids[1]).unwrap().placement = Transform::translation([3., 4., 5.]);
    let moved = Controller::new(document.clone(), Limits::default()).unwrap();
    assert!(session.surface_reference_guides(&moved).any(|guide| guide.0.point([0.; 3]).unwrap() == [3., 4., 5.]));
    document.entities.remove(&ids[1]);
    let removed = Controller::new(document, Limits::default()).unwrap();
    assert_eq!(session.surface_reference_guides(&removed).count(), 1);
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_on_surface_curved_trim_two_rays_respects_normal_and_offset() {
    use lamynus_core::geometry::NurbsSurface;
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    use lamynus_scene::camera::Ray;
    let limits = Limits::default();
    let surface = NurbsSurface {
        degree: [2, 2], size: [3, 3],
        poles: (0..3).flat_map(|u| (0..3).map(move |v| [4. * u as f64 - 4., 4. * v as f64 - 4., if u == 1 && v == 1 { 2. } else { 0. }])).collect(),
        weights: vec![1.; 9], knots: [vec![0., 0., 0., 1., 1., 1.], vec![0., 0., 0., 1., 1., 1.]],
        domain: [[0., 1.], [0., 1.]], periodic: [false, false], reversed: false,
    };
    let trim = TrimmedSurface { underlying: surface.clone(),
        outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![vec![[0.4,0.4], [0.4,0.6], [0.6,0.6], [0.6,0.4]]], reversed: false };
    let mut source = Entity::new("curved trim", Geometry::Surface(surface.clone()), None);
    set_trimmed_surface(&mut source, &trim, &limits).unwrap();
    let source_id = source.id;
    let mut controller = controller_with(vec![source]);
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_target(source_id).unwrap();
    controller.submit("VerticalOffset=0.4").unwrap();
    let point = |uv: [f64; 2]| lamynus_core::surface_kernel::evaluate(&surface, uv[0], uv[1], &limits).unwrap();
    let ray = |point: [f64; 3], direction: [f64; 3]| Ray {
        origin: std::array::from_fn(|i| point[i] - 4. * direction[i]), direction,
    };
    assert!(controller.gem_surface_click(ray(point([0.5, 0.5]), [0., 0., -1.]), None).is_err());
    let target = point([0.25, 0.3]);
    let normal = lamynus_core::surface_kernel::normal(&surface, 0.25, 0.3, &limits).unwrap();
    for direction in [[0., 0., -1.], [0.2, 0., -0.9797958971132712]] {
        controller.gem_surface_click(ray(target, direction), None).unwrap();
    }
    let stations = &controller.gem_placement_session().unwrap().surface_stations;
    assert_eq!(stations.len(), 2);
    for station in stations {
        assert!((station.uv.unwrap()[0] - 0.25).abs() < 1e-6);
        assert!((station.uv.unwrap()[1] - 0.3).abs() < 1e-6);
        let displacement: [f64; 3] = std::array::from_fn(|i| station.point[i] - target[i]);
        for i in 0..3 {
            assert!((station.axis[i] - normal[i]).abs() < 1e-6);
            assert!((displacement[i] - 0.4 * normal[i]).abs() < 1e-6);
        }
    }
    controller.submit("").unwrap();
    assert_eq!(gem_ids(&controller).len(), 2);
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_on_surface_brep_face_preview_commit_and_undo() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let guide = line("guide", [0., 5., 10.], [10., 5., 10.]);
    let guide_id = guide.id;
    let mut controller = controller_with(vec![guide]);
    controller.solid_box_dimensions([5., 5., 0.], 10., 10., 10., lamynus_scene::camera::CPlane::world_xy()).unwrap();
    let source_id = *controller.document().entities.keys().find(|id| **id != guide_id).unwrap();
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("_gvOrientGems").unwrap();
    let camera = Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 15.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(cursor, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
    let front = candidates.iter().find(|c| c.kind == SnapKind::Surface && c.root == Some(source_id) && (c.world[2] - 10.).abs() < 1e-7).unwrap();
    let face_source = front.surface_source.as_ref().unwrap();
    let face = face_source.face.unwrap();
    let witness = face_source.face_witness.unwrap();
    let invalid_witness = ([[100.,100.,100.], [101.,100.,100.], [100.,101.,100.]], 0.1);
    assert!(controller.gem_placement_pick_brep_face(source_id, face, invalid_witness, ray).is_err());
    controller.gem_placement_pick_brep_face(source_id, face, witness, ray).unwrap();
    assert!(controller.gem_surface_manual());
    controller.submit("VerticalOffset=0.4").unwrap();
    controller.submit("Grid=2").unwrap();
    let grid: Vec<_> = controller.gem_placement_session().unwrap().preview_stations().cloned().collect();
    assert_eq!(grid.len(), 4);
    assert!(grid.iter().all(|station| (station.point[2] - 10.4).abs() < 1e-7 && station.axis[2] > 0.999999));
    controller.submit("").unwrap();
    let grid_ids = gem_ids(&controller);
    assert_eq!(grid_ids.len(), 4);
    assert!(grid_ids.iter().all(|id| link(&controller, *id).surface_face == Some(face)));
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.select_objects(&[guide_id]).unwrap();
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_brep_face(source_id, face, witness, ray).unwrap();
    controller.submit("VerticalOffset=0.4").unwrap();
    assert!(controller.gem_surface_manual());
    controller.submit("Snap=On").unwrap();
    assert!(controller.gem_surface_click(ray, Some([3., 4., 11.])).is_err());
    controller.gem_surface_click(ray, Some([3., 4., 10.])).unwrap();
    let snapped = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    assert!((snapped.point[0] - 3.).abs() < 1e-7 && (snapped.point[1] - 4.).abs() < 1e-7);
    controller.submit("Undo").unwrap();
    controller.submit("Snap=Off").unwrap();
    controller.submit("Curve=On").unwrap();
    controller.gem_surface_click(ray, None).unwrap();
    let constrained = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    assert!((constrained.point[1] - 5.).abs() < 1e-6);
    controller.submit("Undo").unwrap();
    controller.submit("Curve=Off").unwrap();
    controller.gem_surface_hover(Some(ray), None);
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap().clone();
    assert!((preview.point[2] - 10.4).abs() < 1e-7);
    assert!(preview.axis[2] > 0.999999);
    controller.gem_surface_click(ray, None).unwrap();
    controller.submit("Angle=30").unwrap();
    controller.submit("Flip=On").unwrap();
    let screen2 = camera.project([7., 4., 10.], viewport).unwrap().unwrap().screen;
    controller.gem_surface_click(camera.visible_ray(screen2, viewport).unwrap(), None).unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.submit("").unwrap();
    let ids = gem_ids(&controller);
    assert_eq!(ids.len(), 2);
    let id = *ids.iter().find(|id| link(&controller, **id).surface_rotation_deg == Some(0.)).unwrap();
    let flipped = *ids.iter().find(|id| link(&controller, **id).surface_rotation_deg == Some(30.)).unwrap();
    assert!(!link(&controller, id).surface_flipped && link(&controller, flipped).surface_flipped);
    assert!(controller.document().entities[&flipped].placement.0[2][2] < -0.999999);
    let actual = controller.document().entities[&id].placement.point([0.; 3]).unwrap();
    assert!(actual.iter().zip(preview.point).all(|(a, b)| (a-b).abs() < 1e-7));
    let placed = link(&controller, id);
    assert_eq!(placed.source, PlacementSource::Surface { id: source_id });
    assert_eq!(placed.surface_face, Some(face));
    assert_eq!(placed.uv, preview.uv);
    assert_eq!(PlacementLink::from_extension(&placed.to_extension().unwrap()).unwrap().surface_face, Some(face));
    controller.select_objects(&ids).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("NorthAxis=YNegative").unwrap();
    controller.submit("").unwrap();
    let revised: Vec<_> = ids.iter().map(|id| link(&controller, *id)).collect();
    assert!(revised.iter().all(|link| link.surface_face == Some(face) && link.surface_rotation_deg.is_some()));
    assert!(revised.iter().any(|link| link.surface_rotation_deg != Some(0.) && link.surface_rotation_deg != Some(30.)));
    let Geometry::Brep(brep) = &controller.document().entities[&source_id].geometry else { unreachable!() };
    for (id, link) in ids.iter().zip(&revised) {
        let frame = lamynus_kernel::measurement::try_brep_face_uv_frame(brep, face, Transform::identity(), link.uv.unwrap(), 0.001, &Limits::default()).unwrap().unwrap();
        let rebuilt = lamynus_core::gem_placement::station_on_surface_frame(frame.point, frame.u_tangent, frame.normal,
            frame.uv, &record(&controller, *id).spec, link.z_offset_mm, link.surface_rotation_deg.unwrap(), link.surface_flipped).unwrap();
        let actual = controller.document().entities[id].placement.0;
        for i in 0..3 { for j in 0..4 { assert!((actual[i][j] - rebuilt.transform.0[i][j]).abs() < 1e-7); } }
    }
    controller.undo().unwrap();
    controller.redo().unwrap();
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert!(gem_ids(&controller).is_empty());
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_brep_face(source_id, face, witness, ray).unwrap();
    controller.gem_surface_click(ray, None).unwrap();
    controller.delete_objects(&[source_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(gem_ids(&controller).is_empty());
}

#[test]
fn loader_uses_world_f4_and_placement_points_across_aliases() {
    let mut controller = controller_with(Vec::new());
    controller.set_cplane_origin_rotation([10.,15.,20.], 0.5).unwrap();
    controller.submit("_gvBuilderGemLoader _BRep=No _Cut=oval _Width=0 _Percentage=125").unwrap();
    controller.submit("").unwrap();
    let id = gem_ids(&controller)[0];
    assert_eq!(controller.document().entities[&id].placement.point([0.;3]).unwrap(), [0.;3]);
    controller.undo().unwrap();
    controller.dispatch("BuilderGemLoader", InvocationOrigin::F6).unwrap();
    controller.submit("BRep=No").unwrap();
    controller.gem_loader_point([2.,4.,6.]).unwrap();
    controller.gem_loader_point([3.,5.,7.]).unwrap();
    controller.submit("U").unwrap();
    controller.submit("").unwrap();
    let ids = gem_ids(&controller);
    assert_eq!(ids.len(), 1);
    assert_eq!(controller.document().entities[&ids[0]].placement.point([0.;3]).unwrap(), [2.,4.,6.]);
}


#[cfg(feature = "occt-brep")]
#[test]
fn viewport_click_selects_and_places_on_the_nurbs_source() {
    use lamynus_app::{ui::MatrixApp, ui_replay::replay_app};
    use serde_json::json;
    let mut document = Document::with_template_tolerance("gem viewport placement");
    let surface = lamynus_core::surface_kernel::plane(
        [-20., -20., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        40.,
        40.,
        &Limits::default(),
    ).unwrap();
    let entity = Entity::new("pick plane", Geometry::Surface(surface), None);
    let source = entity.id;
    document.entities.insert(source, entity);
    let mut app = MatrixApp::new(document).unwrap();
    let size = [1280., 800.];
    let probe = replay_app(&mut app, size, 1.0, &[]).unwrap();
    let view = probe["steps"][0]["views"].as_array().unwrap().iter()
        .find(|view| view["view"] == lamynus_scene::workspace::ViewId::LookingDown.title())
        .unwrap();
    let rect: [f64; 4] = serde_json::from_value(view["rect"].clone()).unwrap();
    let viewport = lamynus_scene::camera::Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let camera = &app.controller.workspace.views[&lamynus_scene::workspace::ViewId::LookingDown].camera;
    let target = [1.0, 2.0, 0.0];
    let screen = camera.project(target, viewport).unwrap().unwrap().screen;
    app.controller.dispatch(ON_SURFACE, InvocationOrigin::F6).unwrap();
    let replay = replay_app(&mut app, size, 1.0, &[json!({"click": screen}), json!({"click": screen})]).unwrap();
    let final_frame = &replay["steps"][2];
    let final_view = final_frame["views"].as_array().unwrap().iter()
        .find(|view| view["view"] == final_frame["active_view"]).unwrap();
    let rect: [f64; 4] = serde_json::from_value(final_view["rect"].clone()).unwrap();
    let viewport = lamynus_scene::camera::Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let camera = app.controller.workspace.views
        .values().find(|view| view.id.title() == final_frame["active_view"].as_str().unwrap()).unwrap().camera.clone();
    let ray = camera.ray(screen, viewport).unwrap();
    let t = -ray.origin[2] / ray.direction[2];
    let expected: [f64; 3] = std::array::from_fn(|axis| ray.origin[axis] + t * ray.direction[axis]);
    assert_eq!(app.controller.gem_placement_session().unwrap().preview_count(), 1);
    assert!(gem_ids(&app.controller).is_empty());
    app.controller.submit("").unwrap();
    let gem = gem_ids(&app.controller)[0];
    let entity = &app.controller.document().entities[&gem];
    let point = entity.placement.point([0.; 3]).unwrap();
    assert!(point.iter().zip(expected).all(|(actual, expected)| (*actual - expected).abs() < 1e-4),
        "placement {point:?} differs from camera ray {expected:?}");
    assert_eq!(link(&app.controller, gem).source, PlacementSource::Surface { id: source });
}

#[cfg(feature = "occt-brep")]
#[test]
fn viewport_click_selects_brep_face_and_places_gem() {
    use lamynus_app::{ui::MatrixApp, ui_replay::replay_app};
    use serde_json::json;
    let document = Document::with_template_tolerance("gem B-rep viewport");
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.solid_box_dimensions([5., 5., 0.], 10., 10., 10., lamynus_scene::camera::CPlane::world_xy()).unwrap();
    let source = *app.controller.document().entities.keys().next().unwrap();
    app.controller.workspace.views.get_mut(&lamynus_scene::workspace::ViewId::LookingDown).unwrap().camera =
        lamynus_scene::camera::Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 30.).unwrap();
    let size = [1280., 800.];
    app.controller.dispatch(ON_SURFACE, InvocationOrigin::F6).unwrap();
    replay_app(&mut app, size, 1., &[]).unwrap();
    let probe = replay_app(&mut app, size, 1., &[]).unwrap();
    let view = probe["steps"][0]["views"].as_array().unwrap().iter()
        .find(|v| v["view"] == lamynus_scene::workspace::ViewId::LookingDown.title()).unwrap();
    let rect: [f64; 4] = serde_json::from_value(view["rect"].clone()).unwrap();
    let viewport = lamynus_scene::camera::Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let camera = &app.controller.workspace.views[&lamynus_scene::workspace::ViewId::LookingDown].camera;
    let _ = camera;
    let warm = replay_app(&mut app, size, 1., &[json!({"click": [viewport.origin[0] + 5., viewport.origin[1] + 5.]})]).unwrap();
    let view = warm["steps"][1]["views"].as_array().unwrap().iter()
        .find(|v| v["view"] == lamynus_scene::workspace::ViewId::LookingDown.title()).unwrap();
    let rect: [f64; 4] = serde_json::from_value(view["rect"].clone()).unwrap();
    let viewport = lamynus_scene::camera::Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let camera = &app.controller.workspace.views[&lamynus_scene::workspace::ViewId::LookingDown].camera;
    let screen = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let replay = replay_app(&mut app, size, 1., &[json!({"click": screen}), json!({"key": "A"}),
        json!({"click": screen}), json!({"key": "W"})]).unwrap();
    assert_eq!(app.controller.gem_placement_session().unwrap().preview_count(), 1, "{replay}");
    let session = app.controller.gem_placement_session().unwrap();
    assert!((session.surface_params.rotation_deg + 5.).abs() < 1e-9, "shortcut after face pick");
    assert!((session.surface_params.z_offset_mm - 0.1).abs() < 1e-9, "shortcut after point pick");
    app.controller.submit("").unwrap();
    let id = gem_ids(&app.controller)[0];
    assert_eq!(link(&app.controller, id).source, PlacementSource::Surface { id: source });
    assert!(link(&app.controller, id).surface_face.is_some());
    assert!((app.controller.document().entities[&id].placement.point([0.; 3]).unwrap()[2] - 10.).abs() < 1e-6,
        "offset changed after the click affects the next stone, not the already staged stone");
}

#[cfg(feature = "occt-brep")]
#[test]
fn gem_builders_keep_source_ids_and_stations_across_hosts_at_three_scales() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::gem_placement::GemPlacementTool,
        tool_panel::ToolPanel, ui::MatrixApp};
    for scale in [1., 1.25, 1.5] {
        for (tool, source) in [
            (GemPlacementTool::OnCurve, line("path", [0.; 3], [30., 0., 0.])),
            (GemPlacementTool::OnSurface, plane("mount", 8.)),
        ] {
            let id = source.id;
            let mut doc = Document::with_template_tolerance("placement and dock");
            doc.entities.insert(id, source);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.select_objects(&[id]).unwrap();
            app.controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
            if tool == GemPlacementTool::OnSurface {
                app.controller.gem_surface_click(lamynus_scene::camera::Ray {
                    origin: [12., 12., 50.], direction: [0., 0., -1.],
                }, None).unwrap();
            }
            let ctx = egui::Context::default();
            let frame = |app: &mut MatrixApp, width| {
                let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO, egui::vec2(width, 850.))), ..Default::default() };
                raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
                ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
            };
            let section = SectionId::Tool(ToolPanel::Placement(tool));
            let preview = |app: &MatrixApp| {
                let session = app.controller.gem_placement_session().unwrap();
                if tool == GemPlacementTool::OnSurface { assert_eq!(session.surface.as_ref().unwrap().0, id); }
                else { assert_eq!(session.curves[0].0, id); }
                session.preview_stations().cloned().collect::<Vec<_>>()
            };
            let before = preview(&app);
            assert!(!before.is_empty());
            frame(&mut app, 1500.);
            assert!(app.dock_menu_section(section, DockSide::Right));
            for width in [1500., 1199., 1200.] {
                frame(&mut app, width);
                assert!(app.section_rect(section.key()).is_some());
                assert_eq!(preview(&app), before);
            }
            assert!(app.float_menu_section(section, FloatRect {x: 420., y: 110., width: 390., height: 400.}));
            frame(&mut app, 1500.);
            assert_eq!(preview(&app), before);
            assert!(app.dock_menu_section(section, DockSide::Left));
            frame(&mut app, 1500.);
            assert_eq!(preview(&app), before);
            assert_eq!(app.controller.document().entities.len(), 1);
            app.controller.submit("").unwrap();
            assert_eq!(gem_ids(&app.controller).len(), before.len());
            assert_eq!(app.controller.coordinator().undo_len(), 1);
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document().entities.len(), 1);
            app.controller.select_objects(&[id]).unwrap();
            app.controller.dispatch(tool.command(), InvocationOrigin::Menu).unwrap();
            app.controller.gem_placement_cancel();
            assert!(app.controller.gem_placement_session().is_none());
            assert_eq!(app.controller.document().entities.len(), 1);
        }
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn nonrigid_splop_replays_refresh_and_flow_and_detects_edited_output() {
    let surface = plane("source", 5.);
    let target = plane("target", 10.);
    let (surface_id, target_id) = (surface.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![surface, target, gem]);
    controller.select_objects(&[gem_id, surface_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    let ray = lamynus_scene::camera::Ray { origin: [40., 40., 20.], direction: [0., 0., -1.] };
    controller.gem_splop_click(ray).unwrap();
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    assert!(link(&controller, copy).surface_deformed);
    let original = controller.document().entities[&copy].placement;
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, copy).state, lamynus_core::gem_placement::LinkState::Active);
    controller.select_objects(&[copy, target_id]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, copy).source, PlacementSource::Surface { id: target_id });
    assert!(link(&controller, copy).surface_deformed);
    assert!((controller.document().entities[&copy].placement.0[2][3] - 10.).abs() < 1e-6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&copy].placement, original);
    controller.select_objects(&[copy]).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    let edited = controller.document().entities[&copy].placement;
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&copy].placement, edited);
    assert_eq!(link(&controller, copy).state, lamynus_core::gem_placement::LinkState::Conflict);
    controller.undo().unwrap();
    controller.undo().unwrap();
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&copy));
}

#[test]
fn flow_copy_of_nonrigid_splop_keeps_source_and_replays_copy() {
    let base = plane("base", 5.);
    let target = plane("target", 10.);
    let (base_id, target_id) = (base.id, target.id);
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, target, gem]);
    controller.select_objects(&[gem_id, base_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.submit("").unwrap();
    let source_id = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[source_id, target_id]).unwrap();
    controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("Copy=Yes").unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let copy_id = gem_ids(&controller).into_iter().find(|id| !before.contains_key(id)).unwrap();
    assert_eq!(controller.document().entities[&source_id], before[&source_id]);
    assert_eq!(record(&controller, copy_id).gem_id, GemId(copy_id));
    assert_eq!(link(&controller, copy_id).source, PlacementSource::Surface { id: target_id });
    assert!(link(&controller, copy_id).surface_deformed);
    let copy = controller.document().entities[&copy_id].clone();
    controller.select_objects(&[copy_id]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&copy_id].geometry, copy.geometry);
    assert_eq!(controller.document().entities[&copy_id].placement, copy.placement);
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&copy_id], copy);
}

#[test]
fn gem_update_replays_nonrigid_splop_and_rejects_stale_source() {
    use lamynus_app::session::gem_edits::UPDATE;
    let base = plane("base", 5.);
    let base_id = base.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30.,30.,0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, gem]);
    controller.select_objects(&[gem_id, base_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap(); controller.submit("").unwrap();
    let deformed = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    controller.select_objects(&[base_id]).unwrap();
    controller.numeric_move([0.,0.,2.]).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[deformed]).unwrap();
    controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert!((controller.document().entities[&deformed].placement.0[2][3] - 7.).abs() < 1e-6);
    assert_eq!(link(&controller, deformed).state, lamynus_core::gem_placement::LinkState::Active);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[]).unwrap();
    controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().update_skipped, 0);
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    controller.undo().unwrap();
    controller.select_objects(&[deformed]).unwrap();
    controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[base_id]).unwrap();
    controller.numeric_move([0.,0.,1.]).unwrap();
    let stale = controller.document().entities.clone();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, stale);
    controller.gem_edits_cancel();
    controller.select_objects(&[deformed]).unwrap();
    controller.numeric_move([1.,0.,0.]).unwrap();
    let edited = controller.document().entities.clone();
    assert!(controller.dispatch(UPDATE, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities, edited);
    controller.select_objects(&[]).unwrap();
    controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().update_skipped, 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities, edited);
}

#[test]
fn gem_update_nonrigid_preview_is_drawn_in_workbench() {
    use eframe::egui;
    use lamynus_app::{session::gem_edits::UPDATE, ui::MatrixApp};
    let base = plane("base", 5.);
    let base_id = base.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut document = Document::with_template_tolerance("update preview");
    document.entities.insert(base_id, base);
    document.entities.insert(gem_id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem_id, base_id]).unwrap();
    app.controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Rigid=No").unwrap();
    app.controller.submit("").unwrap();
    let deformed = gem_ids(&app.controller).into_iter().find(|id| *id != gem_id).unwrap();
    app.controller.select_objects(&[base_id]).unwrap();
    app.controller.numeric_move([0., 0., 2.]).unwrap();
    app.controller.select_objects(&[deformed]).unwrap();
    app.controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(app.controller.gem_edits_session().unwrap().preview_count(), 1);
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.));
    let count_lines = |app: &mut MatrixApp| {
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), focused: true, ..Default::default() }, |ui| app.show(ui));
        let count = output.shapes.iter().filter(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
        output.textures_delta.clear();
        count
    };
    count_lines(&mut app);
    let preview_lines = count_lines(&mut app);
    app.controller.select_objects(&[base_id]).unwrap();
    app.controller.numeric_move([0., 0., 1.]).unwrap();
    let changed = app.controller.document().entities.clone();
    let stale = count_lines(&mut app);
    assert!(preview_lines > stale, "stale preview must disappear: {preview_lines} vs {stale}");
    assert!(app.controller.submit("").is_err());
    assert_eq!(app.controller.document().entities, changed);
    app.controller.gem_edits_cancel();
    let after_cancel = count_lines(&mut app);
    assert!(preview_lines > after_cancel, "preview lines: {preview_lines}, after cancel: {after_cancel}");
}

#[test]
fn gem_update_replays_nonrigid_splop_after_save_and_reopen() {
    use lamynus_app::session::gem_edits::UPDATE;
    let base = plane("base", 5.);
    let base_id = base.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.placement = Transform::translation([30., 30., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, gem]);
    controller.select_objects(&[gem_id, base_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.submit("").unwrap();
    let deformed = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    let filename = std::env::temp_dir().join(format!("lamynus-update-splop-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&filename).unwrap();
    let mut reopened = Controller::from_file(&filename, Limits::default()).unwrap();
    reopened.select_objects(&[base_id]).unwrap();
    reopened.numeric_move([0., 0., 2.]).unwrap();
    let before = reopened.document().entities[&deformed].clone();
    reopened.select_objects(&[deformed]).unwrap();
    reopened.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(reopened.gem_edits_session().unwrap().preview_count(), 1);
    reopened.submit("").unwrap();
    let updated = reopened.document().entities[&deformed].clone();
    assert!((updated.placement.0[2][3] - 7.).abs() < 1e-6);
    assert_eq!(link(&reopened, deformed).state, lamynus_core::gem_placement::LinkState::Active);
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities[&deformed], before);
    reopened.redo().unwrap();
    assert_eq!(reopened.document().entities[&deformed], updated);
    reopened.save_archive_for_batch(&filename).unwrap();
    let mut reopened = Controller::from_file(&filename, Limits::default()).unwrap();
    std::fs::remove_file(filename).unwrap();
    reopened.select_objects(&[deformed]).unwrap();
    reopened.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(reopened.gem_placement_session().unwrap().preview_count(), 1);
    reopened.submit("").unwrap();
    assert_eq!(reopened.document().entities[&deformed].geometry, updated.geometry);
    assert_eq!(reopened.document().entities[&deformed].placement, updated.placement);
}

#[test]
fn gem_update_batches_regular_rebuild_and_nonrigid_replay_in_one_undo() {
    use lamynus_app::session::gem_edits::UPDATE;
    let base = plane("base", 5.);
    let base_id = base.id;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let mut source = Entity::new("source", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let source_id = source.id;
    source.placement = Transform::translation([30.,30.,0.]);
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(source_id)).as_extension().unwrap());
    let mut stale = Entity::new("stale", Geometry::Mesh(build_mesh(&GemSpec::round(1., 0.65).unwrap()).unwrap().mesh), None);
    let stale_id = stale.id;
    stale.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(stale_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![base, source, stale]);
    controller.select_objects(&[source_id, base_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap(); controller.submit("").unwrap();
    let deformed = gem_ids(&controller).into_iter().find(|id| *id != source_id && *id != stale_id).unwrap();
    controller.select_objects(&[base_id]).unwrap(); controller.numeric_move([0.,0.,2.]).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[]).unwrap();
    controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 2);
    controller.submit("").unwrap();
    assert!((controller.document().entities[&deformed].placement.0[2][3] - 7.).abs() < 1e-6);
    assert_ne!(controller.document().entities[&stale_id].geometry, before[&stale_id].geometry);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn flow_copy_nonrigid_splop_checks_curved_trim_and_replays() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    for (uv, valid) in [([0.2, 0.2], true), ([0.36, 0.5], false)] {
        let base = Entity::new("base", Geometry::Surface(lamynus_core::surface_kernel::plane(
            [0.,0.,0.], [1.,0.,0.], [0.,1.,0.], 8., 8., &limits).unwrap()), None);
        let surface = NurbsSurface { degree: [2,2], size: [3,3],
            poles: (0..3).flat_map(|u| (0..3).map(move |v| [4.*u as f64-4., 4.*v as f64-4., if u==1 && v==1 {2.} else {0.}])).collect(),
            weights: vec![1.;9], knots: [vec![0.,0.,0.,1.,1.,1.],vec![0.,0.,0.,1.,1.,1.]],
            domain: [[0.,1.],[0.,1.]], periodic: [false,false], reversed: false };
        let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
            inners: vec![vec![[0.4,0.4],[0.4,0.6],[0.6,0.6],[0.6,0.4]]], reversed: false };
        let mut target = Entity::new("curved trim", Geometry::Surface(surface), None);
        set_trimmed_surface(&mut target, &trim, &limits).unwrap();
        let (base_id, target_id) = (base.id, target.id);
        let spec = GemSpec::round(1., 0.65).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let gem_id = gem.id;
        gem.placement = Transform::translation([uv[0]*8., uv[1]*8., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
        let mut controller = controller_with(vec![base, target, gem]);
        controller.select_objects(&[gem_id, base_id]).unwrap();
        controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        controller.submit("Rigid=No").unwrap();
        controller.submit("").unwrap();
        let source_id = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
        let before = controller.document().entities.clone();
        controller.select_objects(&[source_id, target_id]).unwrap();
        controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        controller.submit("Copy=Yes").unwrap();
        if !valid {
            assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
            assert!(!controller.gem_placement_session().unwrap().conflicts.is_empty());
            assert!(controller.submit("").is_err());
            assert_eq!(controller.document().entities, before);
            continue;
        }
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let copy = gem_ids(&controller).into_iter().find(|id| !before.contains_key(id)).unwrap();
        let flowed = controller.document().entities[&copy].clone();
        assert_eq!(controller.document().entities[&source_id], before[&source_id]);
        controller.select_objects(&[copy]).unwrap();
        controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        assert_eq!(controller.document().entities[&copy].geometry, flowed.geometry);
        assert_eq!(controller.document().entities[&copy].placement, flowed.placement);
        controller.undo().unwrap(); controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn object_on_curve_uses_quadratic_source_extrema_for_pattern_width() {
    let row = line("row", [0.,10.,0.], [50.,10.,0.]);
    let curve = lamynus_core::geometry::NurbsCurve { degree: 2, poles: vec![[0.,0.,0.],[5.,1.,0.],[-2.,2.,0.]],
        weights: vec![1.,1.,1.], knots: vec![0.,0.,0.,1.,1.,1.], domain: [0.,1.],
        periodic: false, reversed: false, seam: None };
    let mut pattern = Entity::new("quadratic pattern", Geometry::Curve(Curve::Nurbs(curve)), None);
    pattern.placement = Transform([[2.,0.,0.,1.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
    let ids = [row.id, pattern.id];
    let mut controller = controller_with(vec![row, pattern]);
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 49./6.).abs() < 1e-5, "{}", session.spec.length_mm);
    let count = session.plans[0].stations.len();
    assert!(count > 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2 + count);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[cfg(feature = "occt-brep")]
#[test]
fn object_on_curve_measures_nested_instance_source_curve() {
    let row = line("row", [0.,10.,0.], [50.,10.,0.]);
    let curve = lamynus_core::geometry::NurbsCurve { degree: 2, poles: vec![[0.,0.,0.],[5.,1.,0.],[-2.,2.,0.]],
        weights: vec![1.,1.,1.], knots: vec![0.,0.,0.,1.,1.,1.], domain: [0.,1.],
        periodic: false, reversed: false, seam: None };
    let leaf = Entity::new("curve", Geometry::Curve(Curve::Nurbs(curve)), None);
    let inner = lamynus_core::model::Definition::new("inner", vec![leaf]);
    let mut member = Entity::new("nested", Geometry::Instance(inner.id), None);
    member.placement = Transform::translation([3.,0.,0.]);
    let outer = lamynus_core::model::Definition::new("outer", vec![member]);
    let mut pattern = Entity::new("pattern", Geometry::Instance(outer.id), None);
    pattern.placement = Transform([[2.,0.,0.,1.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
    let ids = [row.id, pattern.id];
    let mut document = Document::with_template_tolerance("nested pattern");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(row.id, row);
    document.entities.insert(pattern.id, pattern);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[ids[0]]).unwrap();
    controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.submit("ObjectType=Object").unwrap();
    let session = controller.gem_placement_session().unwrap();
    assert!((session.spec.length_mm - 49./6.).abs() < 1e-5, "{}", session.spec.length_mm);
    let count = session.plans[0].stations.len();
    assert!(count > 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2 + count);
    let created = *controller.document().entities.keys().find(|id| !ids.contains(id)).unwrap();
    controller.select_objects(&[ids[1]]).unwrap();
    controller.numeric_scale(None, 2.).unwrap();
    let source_placement = controller.document().entities[&ids[1]].placement;
    controller.select_objects(&[created]).unwrap();
    controller.dispatch(EDIT_CURVE_ROW, InvocationOrigin::F6).unwrap();
    let session = controller.gem_placement_session().unwrap();
    let expected: Vec<_> = session.plans[0].stations.iter().map(|station| station.transform
        .compose(Transform::scale([0.5; 3]).unwrap()).unwrap().compose(source_placement).unwrap()).collect();
    controller.submit("").unwrap();
    for placement in expected {
        assert!(controller.document().entities.values().any(|entity| !ids.contains(&entity.id)
            && entity.placement.0.iter().flatten().zip(placement.0.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-6)));
    }
    controller.undo().unwrap();
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[cfg(feature = "occt-brep")]
#[test]
fn object_on_curve_measures_nested_instance_brep_source() {
    for (deflection, x_row, expected, native) in [
        (0.02, [2.,0.,0.,1.], 4., false),
        (0.8, [1.,2.,0.,1.], 2. * 5_f64.sqrt(), false),
        (0.8, [1.,2.,0.,1.], 2. * 5_f64.sqrt(), true),
    ] {
        let row = line("row", [0.,10.,0.], [30.,10.,0.]);
        let sphere = lamynus_kernel::brep::sphere_brep(1., deflection, &Limits::default()).unwrap();
        let (geometry, tag, legacy) = if native {
            let native = lamynus_kernel::brep::to_3dm(&sphere, 1e-6, &Limits::default()).unwrap();
            (Geometry::NativeBrep(native.canonical_source()), "NativeBrep", serde_json::to_value(native).unwrap())
        } else {
            let (source, _) = sphere.clone().into_canonical_and_representation();
            (Geometry::Brep(source), "Brep", serde_json::to_value(sphere).unwrap())
        };
        let mut leaf = Entity::new("sphere", geometry, None);
        leaf.placement = Transform::translation([3.,0.,0.]);
        let leaf_id = leaf.id;
        let inner = lamynus_core::model::Definition::new("sphere block", vec![leaf]);
        let member = Entity::new("nested", Geometry::Instance(inner.id), None);
        let outer = lamynus_core::model::Definition::new("outer", vec![member]);
        let mut pattern = Entity::new("pattern", Geometry::Instance(outer.id), None);
        pattern.placement = Transform([x_row,[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
        let ids = [row.id, pattern.id];
        let mut document = Document::with_template_tolerance("nested B-rep pattern");
        document.definitions.insert(inner.id, inner);
        document.definitions.insert(outer.id, outer);
        document.entities.insert(row.id, row);
        document.entities.insert(pattern.id, pattern);
        // Exercise the normal archive migration that admits a B-rep display
        // representation for a definition member, not only for root objects.
        use sha2::{Digest, Sha256};
        let mut metadata = serde_json::to_value(document).unwrap();
        fn replace(value: &mut serde_json::Value, id: &str, tag: &str, legacy: &serde_json::Value) -> bool {
            match value {
                serde_json::Value::Object(map) if map.get("id").and_then(|value| value.as_str()) == Some(id)
                    && map.get("geometry").is_some_and(|geometry| geometry.get(tag).is_some()) => {
                        map.get_mut("geometry").unwrap()[tag] = legacy.clone(); true
                    }
                serde_json::Value::Object(map) => map.values_mut().any(|child| replace(child, id, tag, legacy)),
                serde_json::Value::Array(items) => items.iter_mut().any(|child| replace(child, id, tag, legacy)),
                _ => false,
            }
        }
        assert!(replace(&mut metadata, &leaf_id.to_string(), tag, &legacy));
        let metadata = serde_json::to_vec(&metadata).unwrap();
        let template = include_bytes!("../../lamynus-archive/tests/fixtures/Boolean2-D-after.lamx");
        let start = u64::from_le_bytes(template[40..48].try_into().unwrap()) as usize;
        let mut fixture = template[..start].to_vec();
        fixture[48..56].copy_from_slice(&(metadata.len() as u64).to_le_bytes());
        fixture[56..88].copy_from_slice(&Sha256::digest(&metadata));
        fixture.extend_from_slice(&metadata);
        let path = std::env::temp_dir().join(format!("lamynus-pattern-brep-{}.lamx", uuid::Uuid::new_v4()));
        std::fs::write(&path, fixture).unwrap();
        let result = Controller::from_file(&path, Limits::default());
        std::fs::remove_file(path).unwrap();
        let mut controller = result.unwrap();
        controller.select_objects(&[ids[0]]).unwrap();
        controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        controller.select_objects(&[ids[1]]).unwrap();
        controller.submit("ObjectType=Object").unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert!((session.spec.length_mm - expected).abs() < 1e-4, "{}", session.spec.length_mm);
        let count = session.plans[0].stations.len();
        assert!(count > 1);
        controller.submit("").unwrap();
        assert_eq!(controller.document().entities.len(), 2 + count);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 2);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn nonrigid_splop_on_cylinder_crosses_seam_and_rejects_cap_trim() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let mut controller = controller_with(vec![]);
    controller.submit("Cylinder 5 10").unwrap();
    let cylinder = *controller.document().entities.keys().next().unwrap();
    let path = line("gem path", [-3., -8., 15.], [3., -8., 15.]);
    let path_id = path.id;
    controller.insert_jobbag_entities(vec![path]).unwrap();
    let gem = place_on_line(&mut controller, path_id, "Spacing=10")[0];
    let camera = Camera::orthographic([20., 0., 5.], [0., 0., 5.], [0., 0., 1.], 18.).unwrap();
    let viewport = Viewport { origin: [0.,0.], size: [700.,700.] };
    let screen = camera.project([5.,0.,5.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface && candidate.root == Some(cylinder)
        && (candidate.world[0]-5.).abs() < 1e-5).expect("cylinder side hit");
    let source = hit.surface_source.as_ref().unwrap();
    let (face,witness) = (source.face.unwrap(),source.face_witness.unwrap());
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.gem_placement_pick_brep_face(cylinder, face, witness, ray).unwrap();
    controller.gem_splop_click(ray).unwrap();
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0, "conflicts: {:?}", controller.gem_placement_session().unwrap().conflicts);
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem).unwrap();
    let entity = &controller.document().entities[&copy];
    assert!(link(&controller,copy).surface_deformed);
    assert_eq!(link(&controller,copy).surface_face, Some(face));
    let Geometry::Mesh(mesh) = &entity.geometry else { panic!("expected deformed mesh") };
    let positions: Vec<_> = mesh.vertices.iter().map(|p| entity.placement.point(*p).unwrap()).collect();
    assert!(positions.iter().any(|p| p[1] > 0.05) && positions.iter().any(|p| p[1] < -0.05), "must span seam");
    assert!(positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
    let geometry = entity.geometry.clone();
    let placement = entity.placement;
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, copy).state, lamynus_core::gem_placement::LinkState::Active);
    assert_eq!(controller.document().entities[&copy].geometry, geometry);
    assert_eq!(controller.document().entities[&copy].placement, placement);
    controller.undo().unwrap();
    controller.undo().unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    let high_screen = camera.project([5.,0.,9.9], viewport).unwrap().unwrap().screen;
    let high_ray = camera.visible_ray(high_screen, viewport).unwrap();
    controller.gem_placement_pick_brep_face(cylinder, face, witness, high_ray).unwrap();
    let before = controller.document().entities.clone();
    assert!(controller.gem_splop_click(high_ray).is_err());
    assert_eq!(controller.document().entities, before);
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires built, SHA-256-pinned isolated B-rep workers"]
fn nonrigid_splop_cylinder_seam_survives_save_reopen_and_refresh() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let mut controller = controller_with(vec![]);
    controller.submit("Cylinder 5 10").unwrap();
    let cylinder = *controller.document().entities.keys().next().unwrap();
    let path = line("gem path", [-3., -8., 15.], [3., -8., 15.]);
    let path_id = path.id;
    controller.insert_jobbag_entities(vec![path]).unwrap();
    let gem = place_on_line(&mut controller, path_id, "Spacing=10")[0];
    let camera = Camera::orthographic([20., 0., 5.], [0., 0., 5.], [0., 0., 1.], 18.).unwrap();
    let viewport = Viewport { origin: [0.,0.], size: [700.,700.] };
    let screen = camera.project([5.,0.,5.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface && candidate.root == Some(cylinder)
        && (candidate.world[0]-5.).abs() < 1e-5).expect("cylinder side hit");
    let source = hit.surface_source.as_ref().unwrap();
    let (face,witness) = (source.face.unwrap(),source.face_witness.unwrap());
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.gem_placement_pick_brep_face(cylinder, face, witness, ray).unwrap();
    controller.gem_splop_click(ray).unwrap();
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0, "conflicts: {:?}", controller.gem_placement_session().unwrap().conflicts);
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem).unwrap();
    let entity = &controller.document().entities[&copy];
    assert!(link(&controller,copy).surface_deformed);
    assert_eq!(link(&controller,copy).surface_face, Some(face));
    assert!(matches!(entity.geometry, Geometry::Mesh(_)), "expected deformed mesh");
    let geometry = entity.geometry.clone();
    let placement = entity.placement;
    let filename = std::env::temp_dir().join(format!("lamynus-splop-seam-{}.lamx", uuid::Uuid::new_v4()));
    controller.save_archive_for_batch(&filename).unwrap();
    let mut controller = Controller::from_file(&filename, Limits::default()).unwrap();
    std::fs::remove_file(&filename).unwrap();
    assert_eq!(controller.document().entities[&copy].geometry, geometry);
    assert_eq!(controller.document().entities[&copy].placement, placement);
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, copy).state, lamynus_core::gem_placement::LinkState::Active);
    assert_eq!(controller.document().entities[&copy].geometry, geometry);
    assert_eq!(controller.document().entities[&copy].placement, placement);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&copy].geometry, geometry);
}

#[cfg(feature = "occt-brep")]
#[test]
fn nonrigid_splop_on_sphere_crosses_seam_and_rejects_pole() {
    use lamynus_scene::{camera::{Camera, Viewport}, osnap::{self, SnapKind}};
    let mut controller = controller_with(vec![]);
    controller.solid_sphere_points([0.,0.,0.], 5.).unwrap();
    let sphere = *controller.document().entities.keys().next().unwrap();
    let path = line("gem path", [-3., -8., 15.], [3., -8., 15.]);
    let path_id = path.id;
    controller.insert_jobbag_entities(vec![path]).unwrap();
    let gem = place_on_line(&mut controller, path_id, "Spacing=10")[0];
    let camera = Camera::orthographic([20., 0., 0.], [0., 0., 0.], [0., 0., 1.], 18.).unwrap();
    let viewport = Viewport { origin: [0.,0.], size: [700.,700.] };
    let screen = camera.project([5.,0.,0.], viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let hit = candidates.iter().find(|candidate| candidate.kind == SnapKind::Surface && candidate.root == Some(sphere)
        && (candidate.world[0]-5.).abs() < 0.2).unwrap_or_else(|| panic!("sphere side hit: {:?}", candidates.iter().map(|c| (c.kind, c.root, c.world)).collect::<Vec<_>>()));
    let source = hit.surface_source.as_ref().unwrap();
    let (face,witness) = (source.face.unwrap(),source.face_witness.unwrap());
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    controller.gem_placement_pick_brep_face(sphere, face, witness, ray).unwrap();
    controller.gem_splop_click(ray).unwrap();
    assert!(controller.gem_placement_session().unwrap().preview_count() > 0, "conflicts: {:?}", controller.gem_placement_session().unwrap().conflicts);
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem).unwrap();
    let entity = &controller.document().entities[&copy];
    assert!(link(&controller,copy).surface_deformed);
    assert_eq!(link(&controller,copy).surface_face, Some(face));
    let Geometry::Mesh(mesh) = &entity.geometry else { panic!("expected deformed mesh") };
    let positions: Vec<_> = mesh.vertices.iter().map(|p| entity.placement.point(*p).unwrap()).collect();
    assert!(positions.iter().any(|p| p[1] > 0.05) && positions.iter().any(|p| p[1] < -0.05), "must span seam");
    assert!(positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
    let Geometry::Mesh(original) = &controller.document().entities[&gem].geometry else { panic!("source mesh") };
    assert_eq!(positions.len(), original.vertices.len());
    for (position, original) in positions.iter().zip(&original.vertices) {
        let radius = position.iter().map(|v| v*v).sum::<f64>().sqrt();
        assert!((radius - (5. + original[2])).abs() < 1e-6, "radial height must follow source");
    }
    let geometry = entity.geometry.clone();
    let placement = entity.placement;
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(link(&controller, copy).state, lamynus_core::gem_placement::LinkState::Active);
    assert_eq!(controller.document().entities[&copy].geometry, geometry);
    assert_eq!(controller.document().entities[&copy].placement, placement);
    controller.undo().unwrap();
    controller.undo().unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    let high_screen = camera.project([(25.0_f64 - 4.99_f64.powi(2)).sqrt(),0.,4.99], viewport).unwrap().unwrap().screen;
    let high_ray = camera.visible_ray(high_screen, viewport).unwrap();
    controller.gem_placement_pick_brep_face(sphere, face, witness, high_ray).unwrap();
    let before = controller.document().entities.clone();
    assert!(controller.gem_splop_click(high_ray).is_err());
    assert_eq!(controller.document().entities, before);
}

#[cfg(feature = "occt-brep")]
#[test]
fn nonrigid_splop_curved_trim_hole_keeps_valid_result_and_rejects_crossing() {
    use lamynus_core::{geometry::NurbsSurface, rhino_semantics::{TrimmedSurface, set_trimmed_surface}};
    use lamynus_scene::camera::Ray;
    let limits = Limits::default();
    let surface = NurbsSurface {
        degree: [2,2], size: [3,3],
        poles: (0..3).flat_map(|u| (0..3).map(move |v| [4.*u as f64-4., 4.*v as f64-4., if u==1 && v==1 {2.} else {0.}])).collect(),
        weights: vec![1.;9], knots: [vec![0.,0.,0.,1.,1.,1.],vec![0.,0.,0.,1.,1.,1.]],
        domain: [[0.,1.],[0.,1.]], periodic: [false,false], reversed: false,
    };
    let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
        inners: vec![vec![[0.4,0.4],[0.4,0.6],[0.6,0.6],[0.6,0.4]]], reversed: false };
    let mut target = Entity::new("curved trim", Geometry::Surface(surface.clone()), None);
    set_trimmed_surface(&mut target, &trim, &limits).unwrap();
    let target_id = target.id;
    let spec = GemSpec::round(1., 0.65).unwrap();
    let mut gem = Entity::new("source gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    let gem_id = gem.id;
    gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).with_id(GemId(gem_id)).as_extension().unwrap());
    let mut controller = controller_with(vec![target, gem]);
    controller.select_objects(&[gem_id, target_id]).unwrap();
    controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    let ray = |uv: [f64;2]| { let p=lamynus_core::surface_kernel::evaluate(&surface, uv[0], uv[1], &limits).unwrap();
        Ray { origin: [p[0],p[1],p[2]+5.], direction: [0.,0.,-1.] } };
    controller.gem_splop_click(ray([0.2,0.2])).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let copy = gem_ids(&controller).into_iter().find(|id| *id != gem_id).unwrap();
    assert!(link(&controller,copy).surface_deformed);
    let geometry = controller.document().entities[&copy].geometry.clone();
    let placement = controller.document().entities[&copy].placement;
    controller.select_objects(&[copy]).unwrap(); controller.dispatch(REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let (Geometry::Mesh(actual), Geometry::Mesh(expected)) =
        (&controller.document().entities[&copy].geometry, &geometry) else { panic!("expected mesh geometry") };
    assert_eq!(actual.faces, expected.faces);
    assert_eq!(actual.normals, expected.normals);
    assert_eq!(actual.colors, expected.colors);
    assert_eq!(actual.corner_uvs, expected.corner_uvs);
    assert_eq!(actual.vertices.len(), expected.vertices.len());
    assert!(actual.vertices.iter().zip(&expected.vertices).all(|(a, b)|
        (0..3).all(|axis| (a[axis] - b[axis]).abs() < 1e-10)));
    let actual_placement = controller.document().entities[&copy].placement;
    assert!((0..4).all(|row| (0..4).all(|col|
        (actual_placement.0[row][col] - placement.0[row][col]).abs() < 1e-10)));
    controller.undo().unwrap(); controller.undo().unwrap();
    controller.select_objects(&[gem_id, target_id]).unwrap(); controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
    controller.submit("Rigid=No").unwrap();
    let before = controller.document().entities.clone();
    assert!(controller.gem_splop_click(ray([0.36,0.5])).is_err());
    assert_eq!(controller.document().entities, before);
}

#[cfg(feature = "test-fixtures")]
#[path = "gem_placement/viewport_drag.rs"]
mod viewport_drag;
