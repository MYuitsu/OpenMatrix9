// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for gem instance edits and reports (`LAMYNUS-L2-04-13`).
//!
//! The core oracle lives in `crates/lamynus-core/tests/gem_edits.rs`; this file proves the session
//! wiring of the nine Matrix commands: one-transaction Control edits, Match Attributes, the
//! Save/Load style store, Gem Update geometry regeneration, the read-only Map and Reporter, and
//! the attribute history that proves ids and the placement link survive an edit.

use lamynus_app::session::{
    Controller, InvocationOrigin,
    gem_edits::{CONTROL, HISTORY, LOAD_STYLE, MAP, MATCH, REPORTER, SAVE_STYLE},
    gem_placement::ON_CURVE,
};
use lamynus_core::{
    budget::Limits,
    gem::{GemRecord, GemShape, GemSpec, build_mesh, gem_record},
    gem_placement::PlacementLink,
    geometry::{Curve, Geometry},
    identity::ObjectId,
    model::{
        Document, Entity, GEM_EXTENSION_SLOT, GEM_PLACEMENT_EXTENSION_SLOT,
    },
};

#[test]
fn gem_reporter_material_override_is_local_to_one_shared_instance() {
    use lamynus_core::model::Definition;
    let definition = Definition::new("shared", vec![gem_entity(round(4.), "source")]);
    let first = Entity::new("first", Geometry::Instance(definition.id), None);
    let second = Entity::new("second", Geometry::Instance(definition.id), None);
    let first_id = first.id;
    let second_id = second.id;
    let mut document = Document::with_template_tolerance("instance materials");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(first_id, first);
    document.entities.insert(second_id, second);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Menu).unwrap();
    controller.select_objects(&[first_id]).unwrap();
    controller.gem_report_set_material("ruby").unwrap();
    let rows = controller.gem_report_data().unwrap().rows;
    assert!(rows.iter().any(|row| row.material == "ruby" && row.count == 1));
    assert!(rows.iter().any(|row| row.material == "diamond" && row.count == 1));
    assert!(gem_record(&controller.document().entities[&second_id]).is_none());
    controller.gem_edits_cancel();
    controller.undo().unwrap();
    assert!(gem_record(&controller.document().entities[&first_id]).is_none());
    controller.select_objects(&[]).unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Menu).unwrap();
    let rows = controller.gem_report_data().unwrap().rows;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].count, 2);
    assert_eq!(rows[0].material, "diamond");
}

#[test]
fn gem_map_capture_preserves_map_and_rejects_stale_data() {
    let gem = gem_entity(round(4.), "gem");
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(MAP, InvocationOrigin::Menu).unwrap();
    controller.start_gem_map_capture().unwrap();
    controller.accept_view_capture_file(None, false).unwrap();
    assert!(controller.gem_edits_session().is_some());
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(controller.start_gem_map_capture().is_err());
    controller.gem_map_refresh().unwrap();
    controller.start_gem_map_capture().unwrap();
    controller.accept_view_capture_file(None, false).unwrap();
}

#[test]
fn gem_reporter_selects_row_sets_material_and_refreshes_after_undo() {
    let first = gem_entity(round(4.), "first");
    let second = gem_entity(round(4.), "second");
    let third = gem_entity(round(3.), "third");
    let ids = [first.id, second.id, third.id];
    let mut controller = controller_with(vec![first, second, third]);
    controller.dispatch(REPORTER, InvocationOrigin::Menu).unwrap();
    let report = controller.gem_report_data().unwrap();
    let row = report.rows.iter().position(|row| (row.length_mm - 4.).abs() < 1e-8).unwrap();
    controller.gem_report_select_row(row).unwrap();
    assert_eq!(controller.selected().len(), 2);
    assert!(controller.selected().contains(&ids[0]) && controller.selected().contains(&ids[1]));
    controller.gem_report_set_material("ruby").unwrap();
    assert_eq!(record(&controller, ids[0]).material, "ruby");
    assert_eq!(record(&controller, ids[1]).material, "ruby");
    assert_ne!(record(&controller, ids[2]).material, "ruby");
    assert!(controller.gem_report_data().unwrap().rows.iter().any(|row| row.material == "ruby" && row.count == 2));
    controller.gem_report_refresh().unwrap();
    let path = std::env::temp_dir().join(format!("lamynus-gem-report-{}.txt", ObjectId::new()));
    controller.gem_report_export(path.clone()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(text.contains("ruby") && text.contains("TOTAL"));
    assert!(controller.gem_edits_session().is_some());
    controller.gem_edits_cancel();
    controller.undo().unwrap();
    assert_ne!(record(&controller, ids[0]).material, "ruby");
    controller.select_objects(&[]).unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Menu).unwrap();
    assert!(!controller.gem_report_data().unwrap().rows.iter().any(|row| row.material == "ruby"));
}

#[test]
fn gem_map_uses_custom_source_outline_for_its_thumbnail() {
    use lamynus_core::gem::{CustomGemParams, GemCut, girdle_outline};
    let spec = GemSpec::from_profile(&[[0., 0.], [6., 0.], [5., 3.], [1., 4.]],
        GemCut::Gem, &CustomGemParams::default()).unwrap();
    let gem = gem_entity(spec.clone(), "custom");
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(MAP, InvocationOrigin::Menu).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.map_rows.len(), 1);
    assert_eq!(session.map_specs.len(), 1);
    assert_eq!(girdle_outline(&session.map_specs[0]).unwrap(), girdle_outline(&spec).unwrap());
    controller.gem_edits_cancel();
    controller.dispatch(REPORTER, InvocationOrigin::Menu).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.report_specs.len(), 1);
    assert_eq!(girdle_outline(session.report_specs[0].as_ref().unwrap()).unwrap(), girdle_outline(&spec).unwrap());
}

#[test]
fn gem_control_rotates_linked_setting_with_history_and_undo() {
    use lamynus_app::session::gem_edits::{GemControlGuide, linked_setting_styles};
    use lamynus_core::{gem::GemId, gem_placement::{GemControlDirection, GemNorthAxis}, geometry::Transform};
    let mut gem = gem_entity(round(4.), "gem");
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(round(4.))
        .with_id(GemId(gem.id)).as_extension().unwrap());
    let gem_id = gem.id;
    let guide = Entity::new("guide", Geometry::Point([5., 1., 0.]), None);
    let guide_id = guide.id;
    let mut document = Document::with_template_tolerance("control setting");
    for entity in [gem, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let body = linked_setting_styles(&controller, GemId(gem_id)).unwrap()[0].objects[0];
    let before = controller.document().clone();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    let guide = Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: false });
    controller.gem_control_set_guides(guide, None, GemNorthAxis::YPositive).unwrap();
    let preview = controller.gem_edits_session().unwrap().control_prongs.iter()
        .find(|(source, _)| source.object == body).unwrap().1;
    assert_ne!(preview, Transform::identity());
    controller.gem_edits_apply().unwrap();
    assert_eq!(controller.document().entities[&body].placement, preview);
    let owner = controller.document().history.owner(body).unwrap();
    assert_eq!(controller.document().history.recipes[&owner].command, lamynus_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND);
    let controlled = controller.document().entities.clone();
    let local = lamynus_core::top11::inverse_affine(controlled[&gem_id].placement).unwrap().compose(preview).unwrap();
    let guide_stamp = controller.document().stamp(guide_id).unwrap();
    controller.request_join_history_edit_worker(lamynus_core::transaction::TransactionRequest::new("move guide", vec![
        lamynus_core::transaction::Mutation::Placement { source: guide_stamp, placement: Transform::translation([0., 4., 0.]) },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(controller.document().entities[&gem_id].placement, controlled[&gem_id].placement);
    assert_eq!(controller.document().entities[&body].placement,
        controller.document().entities[&gem_id].placement.compose(local).unwrap());
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, controlled);
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    let reversed = guide.map(|mut binding| { binding.away = true; binding });
    controller.gem_control_set_guides(reversed, None, GemNorthAxis::YPositive).unwrap();
    controller.gem_edits_apply().unwrap();
    assert_eq!(controller.document().history.owner(body), Some(owner));
    assert_ne!(controller.document().entities[&body].placement, controlled[&body].placement);
    let archive = std::env::temp_dir().join(format!("lamynus-control-setting-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&archive).unwrap();
    let mut reopened = Controller::from_file(&archive, Limits::default()).unwrap();
    std::fs::remove_file(archive).unwrap();
    assert_eq!(reopened.document().history.owner(body), Some(owner));
    let old_body = reopened.document().entities[&body].placement;
    let stamp = reopened.document().stamp(guide_id).unwrap();
    reopened.request_join_history_edit_worker(lamynus_core::transaction::TransactionRequest::new("move guide", vec![
        lamynus_core::transaction::Mutation::Placement { source: stamp, placement: Transform::translation([0., 4., 0.]) },
    ])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = reopened.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "reopened History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(reopened.document().entities[&body].placement, old_body);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, controlled);
    controller.undo().unwrap();
    assert_eq!(controller.document(), &before);
}

#[test]
fn gem_control_copy_paste_remaps_guide_and_history() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemControlRecipe, GemNorthAxis};
    let gem = GemRecord::new(round(4.)).entity(None).unwrap();
    let guide = Entity::new("guide", Geometry::Point([5., 1., 0.]), None);
    let (gem_id, guide_id) = (gem.id, guide.id);
    let mut document = Document::with_template_tolerance("copy control");
    for entity in [gem, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[gem_id, guide_id]).unwrap();
    let bytes = controller.copy_selected_lamynus().unwrap();
    let pasted = controller.paste_lamynus(&bytes).unwrap();
    let copied_gem = *pasted.iter().find(|id| matches!(controller.document().entities[id].geometry, Geometry::Mesh(_))).unwrap();
    let copied_guide = *pasted.iter().find(|id| matches!(controller.document().entities[id].geometry, Geometry::Point(_))).unwrap();
    assert_ne!(copied_guide, guide_id);
    let owner = controller.document().history.owner(copied_gem).unwrap();
    let recipe = &controller.document().history.recipes[&owner];
    let Some(lamynus_core::request::Value::Text(text)) = recipe.parameters.get("control") else { panic!("control recipe") };
    let control: GemControlRecipe = serde_json::from_str(text).unwrap();
    assert_eq!(control.culet.unwrap().object, copied_guide);
    assert_eq!(recipe.inputs[0].source.object, copied_guide);
    controller.select_objects(&[copied_gem]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().control_culet.unwrap().object, copied_guide);
    controller.gem_edits_cancel();
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&copied_gem));
    controller.redo().unwrap();
    assert!(controller.document().entities.contains_key(&copied_gem));
}

#[test]
fn gem_control_updates_pave_frame_and_checks_owner_stamp() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::{gem::gem_record, gem_pave::{PaveFeature, PaveParams},
        gem_placement::{GemControlDirection, GemNorthAxis}, model::GEM_PAVE_EXTENSION_SLOT};
    let mut gem = gem_entity(round(4.), "pavé child");
    gem.placement = lamynus_core::geometry::Transform::translation([10., 10., 0.]);
    let gem_id = gem.id;
    let mut host = Entity::new("pavé surface", Geometry::Surface(lamynus_core::surface_kernel::plane(
        [0.; 3], [1., 0., 0.], [0., 1., 0.], 20., 20., &Limits::default()).unwrap()), None);
    let mut feature = PaveFeature::new(host.id, PaveParams::new(round(4.)).unwrap());
    feature.gems.push(gem_record(&gem).unwrap().gem_id);
    feature.uvs.push([0.5, 0.5]);
    host.extensions.insert(GEM_PAVE_EXTENSION_SLOT.into(), feature.to_extension().unwrap());
    let host_id = host.id;
    let guide = Entity::new("guide", Geometry::Point([5., 1., 0.]), None);
    let guide_id = guide.id;
    let mut document = Document::with_template_tolerance("pavé owner");
    for entity in [gem, host, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().clone();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    let guide = Some(GemControlGuide { object: guide_id, mode: GemControlDirection::Toward, away: false });
    controller.gem_control_set_guides(guide, None, GemNorthAxis::YPositive).unwrap();
    controller.submit("").unwrap();
    let gem = &controller.document().entities[&gem_id];
    let frame = lamynus_core::gem_pave::PaveGemFrame::from_extension(&gem.extensions[lamynus_core::model::GEM_PAVE_FRAME_SLOT]).unwrap();
    assert_eq!(frame.surface, host_id);
    assert_eq!(frame.recorded, gem.placement);
    controller.undo().unwrap();
    assert_eq!(controller.document(), &before);
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(guide, None, GemNorthAxis::YPositive).unwrap();
    controller.select_objects(&[host_id]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    assert!(controller.submit("").is_err(), "a moved Pavé host invalidates the preview");
    assert_eq!(controller.document().entities[&gem_id].placement, before.entities[&gem_id].placement);
}

#[test]
fn gem_control_stale_guide_cannot_be_committed() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let gem = gem_entity(round(4.), "gem");
    let guide = Entity::new("guide", Geometry::Point([5., 0., 0.]), None);
    let (gem_id, guide_id) = (gem.id, guide.id);
    let mut document = Document::with_template_tolerance("stale control");
    for entity in [gem, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    let original = controller.document().entities[&gem_id].placement;
    controller.select_objects(&[guide_id]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities[&gem_id].placement, original);
}

#[test]
fn gem_control_accepts_gem_and_guide_after_opening() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlPick};
    let gem = gem_entity(round(4.), "controlled gem");
    let gem_id = gem.id;
    let guide = Entity::new("guide", Geometry::Point([5., 0., 0.]), None);
    let guide_id = guide.id;
    let mut document = Document::with_template_tolerance("control selection");
    for entity in [gem, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().control_pick, Some(GemControlPick::Gems));
    assert!(controller.gem_control_finish_gems().is_err());
    controller.gem_control_pick_object(gem_id).unwrap();
    controller.submit("").unwrap();
    controller.gem_control_request_pick(GemControlPick::Culet).unwrap();
    assert!(controller.gem_control_pick_object(gem_id).is_err());
    controller.gem_control_pick_object(guide_id).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().control_pick, None);
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert!((controller.document().entities[&gem_id].placement.0[0][2] + 1.).abs() < 1e-10);
}

#[test]
fn gem_control_can_clear_guides_without_changing_the_document() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let gem = gem_entity(round(4.), "controlled gem");
    let gem_id = gem.id;
    let culet = Entity::new("culet target", Geometry::Point([5., 0., 0.]), None);
    let north = Entity::new("north target", Geometry::Point([0., 5., 0.]), None);
    let guide = |object| Some(GemControlGuide { object, mode: GemControlDirection::Toward, away: false });
    let mut controller = controller_with(vec![gem, culet.clone(), north.clone()]);
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    let original = controller.document().entities[&gem_id].placement;
    controller.gem_control_set_guides(guide(culet.id), guide(north.id), GemNorthAxis::XPositive).unwrap();
    controller.gem_control_set_guides(None, guide(north.id), GemNorthAxis::XPositive).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.control_culet.is_none());
    assert_eq!(session.control_north.unwrap().object, north.id);
    assert_eq!(session.preview_count(), 1);
    controller.gem_control_set_guides(None, None, GemNorthAxis::XPositive).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.control_north.is_none());
    assert_eq!(session.preview_count(), 0);
    assert_eq!(controller.document().entities[&gem_id].placement, original);
}

#[test]
fn gem_control_viewport_z_x_toggle_only_their_guides_and_respect_command_focus() {
    use eframe::egui;
    use lamynus_app::{session::gem_edits::{CONTROL, GemControlGuide}, ui::MatrixApp};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};

    let gem = gem_entity(round(2.), "controlled gem");
    let culet = Entity::new("culet", Geometry::Point([5., 0., 0.]), None);
    let north = Entity::new("north", Geometry::Point([0., 5., 0.]), None);
    let (id, c, n) = (gem.id, culet.id, north.id);
    let mut doc = Document::with_template_tolerance("control keys");
    for entity in [gem, culet, north] { doc.entities.insert(entity.id, entity); }
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(CONTROL, InvocationOrigin::Menu).unwrap();
    let guide = |object| Some(GemControlGuide { object, mode: GemControlDirection::Toward, away: false });
    app.controller.gem_control_set_guides(guide(c), guide(n), GemNorthAxis::YPositive).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut out = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 850.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        out.textures_delta.clear();
    };
    for _ in 0..5 { frame(&mut app, vec![]); }
    let press = |app: &mut MatrixApp, key, text: &str| {
        let event = |pressed| egui::Event::Key { key, physical_key: Some(key), pressed,
            repeat: false, modifiers: egui::Modifiers::NONE };
        frame(app, vec![event(true), egui::Event::Text(text.into())]);
        frame(app, vec![event(false)]);
    };
    for (key, text, x, y) in [(egui::Key::Z, "z", 1., 1.), (egui::Key::X, "x", 1., -1.),
        (egui::Key::Z, "z", -1., -1.), (egui::Key::X, "x", -1., 1.)] {
        press(&mut app, key, text);
        let m = app.controller.gem_edits_session().unwrap().control_frames[0].1.0;
        assert!((m[0][2] - x).abs() < 1e-8 && (m[1][1] - y).abs() < 1e-8, "{text}: {m:?}");
        assert_eq!(app.transcript.draft(), "");
    }
    app.focus_command_editor();
    frame(&mut app, vec![]);
    press(&mut app, egui::Key::Z, "z");
    assert_eq!(app.transcript.draft(), "z");
    assert!(!app.controller.gem_edits_session().unwrap().control_culet.unwrap().away);
}

#[test]
fn gem_control_stages_point_and_curve_directions_and_undoes_together() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let gem = gem_entity(round(4.), "controlled gem");
    let gem_id = gem.id;
    let culet = Entity::new("culet target", Geometry::Point([5., 0., 0.]), None);
    let culet_id = culet.id;
    let north = Entity::new("north guide", Geometry::Curve(Curve::Line {
        start: [0., 5., 0.], end: [0., 10., 0.], domain: [0., 1.],
    }), None);
    let north_id = north.id;
    let mut document = Document::with_template_tolerance("control undo");
    for entity in [gem, culet, north] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    let guide = |object, mode| Some(GemControlGuide { object, mode, away: false });
    controller.gem_control_set_guides(guide(culet_id, GemControlDirection::Toward),
        guide(north_id, GemControlDirection::Tangent), GemNorthAxis::YPositive).unwrap();
    let original = controller.document().entities[&gem_id].placement;
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    assert_eq!(controller.document().entities[&gem_id].placement, original);
    controller.submit("").unwrap();
    let frame = controller.document().entities[&gem_id].placement.0;
    let owner = controller.document().history.owner(gem_id).expect("control recipe recorded");
    assert_eq!(controller.document().history.recipes[&owner].command, lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND);
    assert!((frame[0][2] + 1.).abs() < 1e-10);
    assert!((frame[1][1] - 1.).abs() < 1e-10);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem_id].placement, original);
    assert!(controller.document().history.owner(gem_id).is_none());
    controller.redo().unwrap();
    assert_eq!(controller.document().entities[&gem_id].placement.0, frame);
    assert_eq!(controller.document().history.owner(gem_id), Some(owner));
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().control_culet.unwrap().object, culet_id);
    let reversed = Some(GemControlGuide { object: culet_id, mode: GemControlDirection::Toward, away: true });
    controller.gem_control_set_guides(reversed, guide(north_id, GemControlDirection::Tangent), GemNorthAxis::YPositive).unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().history.owner(gem_id), Some(owner));
    assert_eq!(controller.document().history.recipes.len(), 1);
    assert!((controller.document().entities[&gem_id].placement.0[0][2] - 1.).abs() < 1e-10);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem_id].placement.0, frame);
    assert_eq!(controller.document().history.owner(gem_id), Some(owner));
    controller.redo().unwrap();
    assert!((controller.document().entities[&gem_id].placement.0[0][2] - 1.).abs() < 1e-10);
}

fn controller_with(entities: Vec<Entity>) -> Controller {
    let mut document = Document::new("gem-edits");
    for entity in entities {
        document.entities.insert(entity.id, entity);
    }
    Controller::new(document, Limits::default()).expect("controller")
}

#[test]
fn cmd_aliases_open_gem_edits_and_accept_macro_options() {
    use lamynus_app::session::gem_edits::GemEditsTool;
    for (alias, expected) in [
        ("_gvGemControl", GemEditsTool::Control),
        ("_gvMatchAttributes", GemEditsTool::Match),
        ("_gvSaveStyle", GemEditsTool::SaveStyle),
        ("_gvLoadStyle", GemEditsTool::LoadStyle),
        ("_gvGemUpdate", GemEditsTool::Update),
        ("_gvGemMap", GemEditsTool::Map),
        ("Gem Map", GemEditsTool::Map),
        ("_gvGemReport", GemEditsTool::Reporter),
        ("_gvGemHistory", GemEditsTool::History),
        ("_BuilderGemControl", GemEditsTool::Control),
        ("_OthersMatchAttributes", GemEditsTool::Match),
        ("_OthersSaveStyle", GemEditsTool::SaveStyle),
        ("_OthersLoadStyle", GemEditsTool::LoadStyle),
        ("_BuilderGemUpdate", GemEditsTool::Update),
        ("_BuilderGemMap", GemEditsTool::Map),
        ("_BuilderGemReporter", GemEditsTool::Reporter),
        ("_GemAttributeHistory", GemEditsTool::History),
    ] {
        let gem = gem_entity(round(4.), "gem");
        let id = gem.id;
        let mut controller = controller_with(vec![gem]);
        controller.select_objects(&[id]).unwrap();
        controller.submit(alias).unwrap_or_else(|error| panic!("{alias}: {error}"));
        assert_eq!(controller.gem_edits_session().unwrap().tool, expected, "{alias}");
    }
    let gem = gem_entity(round(4.), "gem"); let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.submit("_gvGemControl _Shape=_Oval _Length=6").unwrap();
    let plan = &controller.gem_edits_plans()[0];
    assert_eq!(plan.record.spec.shape, GemShape::Oval);
    assert!((plan.record.spec.length_mm - 6.).abs() < 1e-9);
    controller.gem_edits_cancel();
    controller.submit("_BuilderGemControl _Shape=_Oval _Length=6").unwrap();
    assert_eq!(controller.gem_edits_plans()[0].record.spec.shape, GemShape::Oval);
    controller.gem_edits_cancel();
    let file = std::env::temp_dir().join("_lamynus macro style.json");
    controller.submit(&format!("_gvSaveStyle _Name=\"my _style\" _File=\"{}\"", file.display())).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().style_name.as_deref(), Some("my _style"));
    assert_eq!(controller.gem_edits_session().unwrap().style_path, file);
    controller.gem_edits_cancel();
    assert!(controller.submit("_gvSaveStyle _Name=\"unfinished").is_err());
    assert!(!controller.is_running());
    assert!(controller.submit("_gvGemControl _Unknown=1").is_err());
    assert!(!controller.is_running());
}

#[test]
fn reporter_counts_stones_instead_of_report_lines() {
    let mut empty = controller_with(vec![]);
    empty.submit("_BuilderGemReporter").unwrap();
    let report = empty.gem_report_data().unwrap();
    assert_eq!(report.total_count, 0);
    assert_eq!(report.total_carat.to_bits(), 0.0_f64.to_bits());
    assert_eq!(report.total_grams.to_bits(), 0.0_f64.to_bits());
    assert_eq!(empty.gem_edits_session().unwrap().preview_count(), 0);

    let mut two = controller_with(vec![gem_entity(round(4.), "one"), gem_entity(round(4.), "two")]);
    two.submit("_BuilderGemReporter").unwrap();
    assert_eq!(two.gem_report_data().unwrap().total_count, 2);
    assert_eq!(two.gem_edits_session().unwrap().preview_count(), 2);
}

fn round(diameter: f64) -> GemSpec {
    GemSpec::round(diameter, diameter * 0.65).expect("round spec")
}

#[test]
fn changing_custom_gem_shape_replaces_its_outline_and_undo_restores_it() {
    use lamynus_core::gem::{CustomGemParams, GemCut, girdle_outline};
    let custom = GemSpec::from_profile(&[[0., 0.], [6., 0.], [6., 4.], [0., 4.]],
        GemCut::Gem, &CustomGemParams::default()).unwrap();
    let gem = gem_entity(custom.clone(), "custom");
    let id = gem.id;
    let mut controller = controller_with(vec![gem]);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.submit("Shape=Oval").unwrap();
    let preview = &controller.gem_edits_plans()[0];
    assert_eq!(preview.record.spec.shape, GemShape::Oval);
    assert!(preview.record.spec.profile.is_none());
    assert_ne!(girdle_outline(&preview.record.spec).unwrap(), girdle_outline(&custom).unwrap());
    controller.submit("").unwrap();
    assert!(gem_record(&controller.document().entities[&id]).unwrap().spec.profile.is_none());
    controller.undo().unwrap();
    assert_eq!(gem_record(&controller.document().entities[&id]).unwrap().spec, custom);
}

#[test]
fn matching_and_style_roundtrip_preserve_custom_gem_outline() {
    use lamynus_core::gem::{CustomGemParams, GemCut};
    let custom = GemSpec::from_profile(&[[0., 0.], [6., 0.], [6., 4.], [0., 4.]],
        GemCut::Gem, &CustomGemParams::default()).unwrap();
    let source = gem_entity(custom.clone(), "custom source");
    let target = gem_entity(round(4.), "target");
    let (source_id, target_id) = (source.id, target.id);
    let mut controller = controller_with(vec![source, target]);
    controller.select_objects(&[source_id, target_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    controller.submit("Mask=geometry").unwrap();
    assert_eq!(controller.gem_edits_plans()[0].record.spec.profile, custom.profile);
    controller.submit("").unwrap();
    assert_eq!(record(&controller, target_id).spec.profile, custom.profile);
    controller.undo().unwrap();
    assert!(record(&controller, target_id).spec.profile.is_none());
    let path = style_file("custom-profile-roundtrip").with_extension("lamstyle");
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Name=Custom").unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Custom").unwrap();
    assert_eq!(controller.gem_edits_plans()[0].record.spec.profile, custom.profile);
    controller.submit("").unwrap();
    assert_eq!(record(&controller, target_id).spec.profile, custom.profile);
    controller.undo().unwrap();
    assert!(record(&controller, target_id).spec.profile.is_none());
    std::fs::remove_file(path).unwrap();
}

fn gem_entity(spec: GemSpec, label: &str) -> Entity {
    gem_entity_with_material(spec, label, "diamond")
}

fn gem_entity_with_material(spec: GemSpec, label: &str, material: &str) -> Entity {
    let mesh = build_mesh(&spec).expect("gem mesh");
    let mut record = GemRecord::new(spec);
    record.material = material.to_owned();
    let mut entity = Entity::new(label, Geometry::Mesh(mesh.mesh), None);
    entity.extensions.insert(
        GEM_EXTENSION_SLOT.to_owned(),
        record.as_extension().expect("gem extension"),
    );
    entity
}

fn gems(sizes: &[f64]) -> Vec<Entity> {
    sizes
        .iter()
        .enumerate()
        .map(|(index, size)| gem_entity(round(*size), &format!("Gem {}", index + 1)))
        .collect()
}

fn ids(controller: &Controller) -> Vec<ObjectId> {
    controller.document().entities.keys().copied().collect()
}

fn record(controller: &Controller, id: ObjectId) -> GemRecord {
    gem_record(&controller.document().entities[&id]).expect("a gem record")
}

fn mesh_span_x(controller: &Controller, id: ObjectId) -> f64 {
    match &controller.document().entities[&id].geometry {
        Geometry::Mesh(mesh) => {
            let min = mesh
                .vertices
                .iter()
                .map(|point| point[0])
                .fold(f64::INFINITY, f64::min);
            let max = mesh
                .vertices
                .iter()
                .map(|point| point[0])
                .fold(f64::NEG_INFINITY, f64::max);
            max - min
        }
        other => panic!("expected a mesh, got {other:?}"),
    }
}

fn style_file(name: &str) -> std::path::PathBuf {
    // The cargo target tree is writable in every sandbox this suite runs under; the OS temp
    // directory is not, and a style round-trip test must not depend on it.
    std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("lamynus-gem-edit-{}-{name}", std::process::id()))
        .join("gem-styles.json")
}

#[test]
fn report_exports_only_write_on_apply_and_cancel_preserves_existing_files() {
    for (command, name) in [(MAP, "map-export"), (REPORTER, "report-export"), (HISTORY, "history-export")] {
        let path = style_file(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "keep existing file").unwrap();
        let mut controller = controller_with(gems(&[4.0]));
        controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        controller.submit(&format!("File={}", path.display())).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep existing file");
        controller.gem_edits_cancel();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep existing file");
        controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        controller.submit(&format!("File={}", path.display())).unwrap();
        controller.submit("").unwrap();
        let output = std::fs::read_to_string(&path).unwrap();
        assert!(!output.is_empty() && output != "keep existing file");
        if command == REPORTER {
            let report: serde_json::Value = serde_json::from_str(&output).unwrap();
            assert_eq!(report["total_count"], 1);
        } else if command == HISTORY {
            assert!(output.contains("gem "));
        }
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn report_export_rejects_document_changes_after_preview() {
    for (command, name) in [(MAP, "map-stale"), (REPORTER, "report-stale"), (HISTORY, "history-stale")] {
        let path = style_file(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "keep existing file").unwrap();
        let mut controller = controller_with(gems(&[4.0]));
        controller.select_objects(&ids(&controller)).unwrap();
        controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        controller.submit(&format!("File={}", path.display())).unwrap();
        controller.numeric_move([1.0, 0.0, 0.0]).unwrap();
        assert!(controller.gem_edits_apply().is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep existing file");
        assert!(controller.gem_edits_session().is_some());
        controller.gem_edits_cancel();
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn gem_map_separates_captions_for_nearby_stones() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let mut document = Document::with_template_tolerance("dense map");
    for name in ["first", "second"] {
        let gem = gem_entity(round(4.), name);
        document.entities.insert(gem.id, gem);
    }
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(MAP, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let mut draw = || ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, ..Default::default() }, |ui| app.show(ui));
    draw().textures_delta.clear();
    let mut output = draw();
    let positions: Vec<_> = output.shapes.iter().filter_map(|item| match &item.shape {
        egui::Shape::Text(text) if (text.galley.job.text == "#1  4.00 × 4.00"
            || text.galley.job.text == "#2  4.00 × 4.00")
            && text.pos.x > 300. && text.pos.x < 800. && text.pos.y > 115. && text.pos.y < 450. => Some(text.pos),
        _ => None,
    }).collect();
    assert_eq!(positions.len(), 2);
    assert!((positions[0].y - positions[1].y).abs() >= 15.);
    output.textures_delta.clear();
}

#[test]
fn stale_map_hides_viewport_markers_and_reports_warn() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    for (command, warning) in [(MAP, "Document changed; update Gem Map for current data."),
        (REPORTER, "Document changed; update Gem Reporter for current data.")] {
        let gem = gem_entity(round(4.), "gem");
        let id = gem.id;
        let mut document = Document::with_template_tolerance("stale report");
        document.entities.insert(id, gem);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp| {
            ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(1280., 800.))), focused: true, ..Default::default() }, |ui| app.show(ui))
        };
        let mut output = frame(&mut app);
        output.textures_delta.clear();
        let mut before = frame(&mut app);
        if command == MAP {
            assert!(before.shapes.iter().any(|item| matches!(&item.shape,
                egui::Shape::Text(text) if text.galley.job.text == "#1  4.00 × 4.00")));
        }
        before.textures_delta.clear();
        app.controller.numeric_move([1., 0., 0.]).unwrap();
        let mut after = frame(&mut app);
        assert!(after.shapes.iter().any(|item| matches!(&item.shape,
            egui::Shape::Text(text) if text.galley.job.text == warning)), "{command}");
        if command == MAP {
            assert!(!after.shapes.iter().any(|item| matches!(&item.shape,
                egui::Shape::Text(text) if text.galley.job.text == "#1  4.00 × 4.00")));
            app.controller.gem_map_refresh().unwrap();
            assert!((app.controller.gem_map_rows()[0].point[0] - 1.).abs() < 1e-8);
            let refreshed = frame(&mut app);
            assert!(refreshed.shapes.iter().any(|item| matches!(&item.shape,
                egui::Shape::Text(text) if text.galley.job.text == "#1  4.00 × 4.00")));
        }
        after.textures_delta.clear();
    }
}

#[test]
fn control_edits_every_selected_stone_in_one_transaction_and_undo_restores_it() {
    let mut controller = controller_with(gems(&[6.0, 4.0]));
    let ids = ids(&controller);
    let sizes: Vec<f64> = ids
        .iter()
        .map(|id| record(&controller, *id).spec.length_mm)
        .collect();
    let identities: Vec<_> = ids
        .iter()
        .map(|id| record(&controller, *id).gem_id)
        .collect();
    controller.select_objects(&ids).expect("select");
    let revision = controller.document().revision;
    controller
        .dispatch(CONTROL, InvocationOrigin::Cmd)
        .expect("gem control");
    assert!(controller.prompt().contains("Gem Control"));
    controller.submit("Size=8").expect("size");
    assert_eq!(controller.gem_edits_plans().len(), 2);
    controller.submit("").expect("apply");
    assert_eq!(controller.document().revision, revision + 1, "one transaction");
    for (id, identity) in ids.iter().zip(&identities) {
        let edited = record(&controller, *id);
        assert_eq!(edited.spec.length_mm, 8.0);
        assert_eq!(edited.gem_id, *identity, "the edit never renumbers a stone");
    }
    controller.undo().expect("undo");
    for (id, size) in ids.iter().zip(&sizes) {
        assert_eq!(record(&controller, *id).spec.length_mm, *size);
    }
    controller.redo().expect("redo");
    for id in &ids {
        assert_eq!(record(&controller, *id).spec.length_mm, 8.0);
    }
}

#[test]
fn control_refuses_a_non_gem_selection_and_an_unknown_option() {
    let line = Entity::new(
        "line",
        Geometry::Curve(Curve::Line {
            start: [0.0, 0.0, 0.0],
            end: [10.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select");
    assert_eq!(
        controller
            .dispatch(CONTROL, InvocationOrigin::Cmd)
            .expect_err("not a gem"),
        lamynus_core::Error::Invalid("gem edit needs gems")
    );

    let mut controller = controller_with(gems(&[6.0]));
    controller.select_objects(&ids(&controller)).expect("select");
    controller
        .dispatch(CONTROL, InvocationOrigin::Cmd)
        .expect("control");
    assert_eq!(
        controller.submit("Mask=all").expect_err("mask is not a control option"),
        lamynus_core::Error::Invalid("gem edit option")
    );
    assert!(controller.is_running(), "a refusal keeps the tool open");
    controller.submit("Cancel").expect("cancel");
    assert!(!controller.is_running());
}

#[test]
fn gem_control_attribute_preview_tracks_its_source() {
    for stale in [false, true] {
        let target = gem_entity(round(4.), "target");
        let id = target.id;
        let mut controller = controller_with(vec![target]);
        let original = controller.document().entities.clone();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
        controller.submit("Size=6").unwrap();
        let session = controller.gem_edits_session().unwrap();
        assert_eq!(session.attribute_previews.len(), 1);
        let preview = session.attribute_previews[0].mesh.clone();
        if stale {
            controller.numeric_move([1., 0., 0.]).unwrap();
            let before_apply = controller.document().entities.clone();
            assert!(matches!(controller.submit(""), Err(lamynus_core::Error::Stale(_))));
            assert_eq!(controller.document().entities, before_apply);
        } else {
            controller.submit("").unwrap();
            assert_eq!(controller.document().entities[&id].geometry, Geometry::Mesh(preview));
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, original);
        }
    }
}

#[test]
fn match_attributes_copies_geometry_from_the_first_selected_stone() {
    let mut controller = controller_with(gems(&[6.0, 4.0, 5.0]));
    let order = ids(&controller);
    let source = *order
        .iter()
        .find(|id| record(&controller, **id).spec.length_mm == 6.0)
        .expect("the 6 mm source");
    let mut selection = vec![source];
    selection.extend(order.iter().copied().filter(|id| *id != source));
    let original_sizes: Vec<f64> = selection
        .iter()
        .map(|id| record(&controller, *id).spec.length_mm)
        .collect();
    controller.select_objects(&selection).expect("select");
    controller
        .dispatch(MATCH, InvocationOrigin::Cmd)
        .expect("match");
    controller.submit("Mask=geometry").expect("mask");
    controller.submit("").expect("apply");
    assert_eq!(record(&controller, source).spec.length_mm, 6.0);
    for id in &selection[1..] {
        assert_eq!(record(&controller, *id).spec.length_mm, 6.0);
    }
    controller.undo().expect("undo");
    for (id, size) in selection.iter().zip(&original_sizes) {
        assert_eq!(record(&controller, *id).spec.length_mm, *size);
    }
}

#[test]
fn match_attribute_preview_rejects_changed_source_or_target() {
    for changed in [None, Some(0), Some(1)] {
        let source = gem_entity(round(6.), "source");
        let target = gem_entity(round(4.), "target");
        let ids = [source.id, target.id];
        let mut controller = controller_with(vec![source, target]);
        let original = controller.document().entities.clone();
        controller.select_objects(&ids).unwrap();
        controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
        controller.submit("Mask=geometry").unwrap();
        let session = controller.gem_edits_session().unwrap();
        assert!(session.matching_gem_attributes());
        assert_eq!(session.attribute_previews.len(), 1);
        let preview = session.attribute_previews[0].mesh.clone();
        if let Some(index) = changed {
            controller.select_objects(&[ids[index]]).unwrap();
            controller.numeric_move([1., 0., 0.]).unwrap();
            let before_apply = controller.document().entities.clone();
            assert!(matches!(controller.submit(""), Err(lamynus_core::Error::Stale(_))));
            assert_eq!(controller.document().entities, before_apply);
        } else {
            controller.submit("").unwrap();
            assert_eq!(controller.document().entities[&ids[1]].geometry, Geometry::Mesh(preview));
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, original);
        }
    }
}

#[test]
fn load_style_can_pick_a_gem_before_choosing_a_file() {
    let target = gem_entity(round(4.), "target");
    let target_id = target.id;
    let mut load = controller_with(vec![target]);
    load.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    assert!(load.gem_style_needs_pick());
    load.gem_style_pick_gem(target_id).unwrap();
    assert!(!load.gem_style_needs_pick());
    assert_eq!(record(&load, target_id).spec.length_mm, 4.);
    assert!(load.submit("").is_err(), "nothing can be applied before choosing a style");

    let missing = style_file("explicit-missing-load-style").with_extension("lamstyle");
    let mut explicit = controller_with(vec![gem_entity(round(4.), "other")]);
    let id = ids(&explicit)[0];
    explicit.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    explicit.submit(&format!("File={}", missing.display())).unwrap();
    assert!(explicit.gem_style_pick_gem(id).is_err(), "an explicitly selected missing file is reported");
    assert!(explicit.gem_style_needs_pick());
}

#[test]
fn load_legacy_style_lists_choices_when_file_precedes_gem_pick() {
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    let path = style_file("legacy-before-pick");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Six", &GemRecord::new(round(6.)))).unwrap();
    store.save_to(&path).unwrap();
    let target = gem_entity(round(4.), "target");
    let id = target.id;
    let mut controller = controller_with(vec![target]);
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.gem_style_pick_gem(id).unwrap();
    assert!(controller.gem_edits_session().unwrap().style_choices.iter().any(|style| style.name == "Six"));
    controller.gem_load_select_style("Six").unwrap();
    controller.gem_edits_apply().unwrap();
    assert_eq!(record(&controller, id).spec.length_mm, 6.);
    controller.undo().unwrap();
    assert_eq!(record(&controller, id).spec.length_mm, 4.);

    let target = gem_entity(round(3.), "picker target");
    let target_id = target.id;
    let mut picked = controller_with(vec![target]);
    picked.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    picked.gem_style_pick_gem(target_id).unwrap();
    picked.gem_inspect_matrix_style(path.clone()).unwrap();
    assert!(picked.gem_edits_session().unwrap().style_choices.iter().any(|style| style.name == "Six"));
    let invalid = path.with_file_name("invalid.json");
    std::fs::write(&invalid, "{}").unwrap();
    assert!(picked.gem_inspect_matrix_style(invalid.clone()).is_err());
    assert_eq!(picked.gem_edits_session().unwrap().style_path, path);
    std::fs::remove_file(invalid).unwrap();
    picked.gem_load_select_style("Six").unwrap();
    picked.gem_edits_apply().unwrap();
    assert_eq!(record(&picked, target_id).spec.length_mm, 6.);
    picked.undo().unwrap();
    assert_eq!(record(&picked, target_id).spec.length_mm, 3.);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn style_commands_pick_a_gem_after_opening() {
    let path = style_file("post-pick");
    let _ = std::fs::remove_file(&path);
    let source = gem_entity(round(6.), "source");
    let source_id = source.id;
    let mut save = controller_with(vec![source]);
    save.dispatch(SAVE_STYLE, InvocationOrigin::Menu).unwrap();
    assert!(save.gem_style_needs_pick());
    assert!(save.submit("").is_err());
    save.submit("Name=Six").unwrap();
    save.submit(&format!("File={}", path.display())).unwrap();
    save.gem_style_pick_gem(source_id).unwrap();
    assert!(!save.gem_style_needs_pick());
    assert!(!path.exists());
    assert!(save.gem_edits_report_text().unwrap().contains("will save on Apply"));
    save.submit("").unwrap();

    let target = gem_entity(round(4.), "target");
    let target_id = target.id;
    let mut load = controller_with(vec![target]);
    load.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    assert!(load.gem_style_needs_pick());
    load.submit("Name=Six").unwrap();
    load.submit(&format!("File={}", path.display())).unwrap();
    load.gem_style_pick_gem(target_id).unwrap();
    load.submit("").unwrap();
    assert_eq!(record(&load, target_id).spec.length_mm, 6.);
    load.undo().unwrap();
    assert_eq!(record(&load, target_id).spec.length_mm, 4.);
    let _ = std::fs::remove_file(path);
}

#[test]
#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[ignore = "requires built, SHA-256-pinned isolated B-rep workers"]
fn load_style_on_multiple_breps_undoes_and_reopens_as_one_transaction() {
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let style_path = Temp(std::env::temp_dir().join(format!("lamynus-batch-style-{}.lamstyle", ObjectId::new())));
    let archive_path = Temp(std::env::temp_dir().join(format!("lamynus-batch-style-{}.lamx", ObjectId::new())));
    let mut spec = round(6.);
    spec.shape = GemShape::Oval;
    spec.width_mm = 4.;
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Oval", &GemRecord::new(spec))).unwrap();
    store.save_to(&style_path.0).unwrap();
    let mut controller = controller_with(vec![]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=3").unwrap();
    controller.gem_loader_point([0., 0., 0.]).unwrap();
    controller.gem_loader_point([10., 0., 0.]).unwrap();
    controller.submit("").unwrap();
    let targets = ids(&controller);
    assert_eq!(targets.len(), 2);
    let before = controller.document().entities.clone();
    controller.select_objects(&targets).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(style_path.0.clone()).unwrap();
    controller.gem_load_select_style("Oval").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().attribute_previews.len(), 2);
    controller.submit("").unwrap();
    let after = controller.document().entities.clone();
    assert!(targets.iter().all(|id| record(&controller, *id).spec.shape == GemShape::Oval));
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    assert_eq!(controller.document().entities, after);
    controller.save_archive_for_batch(&archive_path.0).unwrap();
    let reopened = Controller::from_file(&archive_path.0, Limits::default()).unwrap();
    for id in targets {
        let actual = &reopened.document().entities[&id];
        let expected = &after[&id];
        let (Geometry::Brep(a), Geometry::Brep(b)) = (&expected.geometry, &actual.geometry) else { panic!("expected B-reps") };
        assert_eq!(a.source(), b.source());
        assert_eq!(a.topology(), b.topology());
        assert_eq!(actual.placement, expected.placement);
        assert_eq!(record(&reopened, id).spec.shape, GemShape::Oval);
        assert!(reopened.scene().unwrap().objects.iter().any(|object| object.root == id));
    }
}

#[test]
#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[ignore = "requires built, SHA-256-pinned isolated B-rep workers"]
fn load_oval_style_brep_survives_archive_roundtrip() {
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let style_path = Temp(std::env::temp_dir().join(format!("lamynus-oval-style-{}.lamstyle", ObjectId::new())));
    let archive_path = Temp(std::env::temp_dir().join(format!("lamynus-oval-style-{}.lamx", ObjectId::new())));
    let mut oval = round(6.);
    oval.shape = GemShape::Oval;
    oval.width_mm = 4.;
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Oval", &GemRecord::new(oval))).unwrap();
    store.save_to(&style_path.0).unwrap();
    let mut controller = controller_with(vec![]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=3").unwrap();
    controller.submit("").unwrap();
    let id = ids(&controller)[0];
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(style_path.0.clone()).unwrap();
    controller.gem_load_select_style("Oval").unwrap();
    controller.submit("").unwrap();
    let expected = controller.document().entities[&id].clone();
    controller.save_archive_for_batch(&archive_path.0).unwrap();
    let reopened = Controller::from_file(&archive_path.0, Limits::default()).unwrap();
    let actual = &reopened.document().entities[&id];
    let (Geometry::Brep(a), Geometry::Brep(b)) = (&expected.geometry, &actual.geometry) else { panic!("expected B-reps") };
    assert_eq!(a.source(), b.source());
    assert_eq!(a.topology(), b.topology());
    assert_eq!(actual.placement, expected.placement);
    assert_eq!(record(&reopened, id).spec, record(&controller, id).spec);
    assert!(reopened.scene().unwrap().objects.iter().any(|object| object.root == id));
}

#[test]
#[cfg(feature = "occt-brep")]
fn load_oval_style_previews_and_rebuilds_loader_brep_with_undo() {
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    let path = style_file("brep-oval-style").with_extension("lamstyle");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut oval = round(6.);
    oval.shape = GemShape::Oval;
    oval.width_mm = 4.;
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Oval", &GemRecord::new(oval))).unwrap();
    store.save_to(&path).unwrap();
    let mut controller = controller_with(vec![]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=3").unwrap();
    controller.submit("").unwrap();
    let id = ids(&controller)[0];
    let before = controller.document().entities[&id].clone();
    assert!(matches!(before.geometry, Geometry::Brep(_)));
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    controller.gem_load_select_style("Oval").unwrap();
    let preview = &controller.gem_edits_session().unwrap().attribute_previews[0].mesh;
    let min = preview.vertices.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
    let max = preview.vertices.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    controller.submit("").unwrap();
    let entity = &controller.document().entities[&id];
    let Geometry::Brep(source) = &entity.geometry else { panic!("expected B-rep result") };
    let bounds = lamynus_kernel::brep::world_x_bounds(source, &lamynus_core::geometry::Transform::identity(), &Limits::default()).unwrap();
    assert!((bounds[0] - min).abs() < 1e-5 && (bounds[1] - max).abs() < 1e-5, "{bounds:?} vs {min}..{max}");
    assert_eq!(record(&controller, id).spec.shape, GemShape::Oval);
    assert!(controller.scene().unwrap().objects.iter().any(|object| object.root == id));
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&id], before);
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    controller.redo().unwrap();
    assert_eq!(record(&controller, id).spec.shape, GemShape::Oval);
    assert!(controller.scene().unwrap().objects.iter().any(|object| object.root == id));
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_style_short_panel_exposes_actions_and_applies_selected_preset() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    let gem = gem_entity(round(4.), "target");
    let id = gem.id;
    let mut document = Document::with_template_tolerance("load style short panel");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 900.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    frame(&mut app, vec![]).textures_delta.clear();
    let section = SectionId::Tool(ToolPanel::GemStyle);
    if app.dock.section(section).dock == DockSide::Floating { assert!(app.dock_menu_section(section, DockSide::Left)); }
    assert!(app.float_menu_section(section, FloatRect { x: 450., y: 100., width: 360., height: 320. }));
    for _ in 0..3 { frame(&mut app, vec![]).textures_delta.clear(); }
    let output = frame(&mut app, vec![]);
    let label_pos = |label: &str| output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == label
            && item.clip_rect.contains(text.visual_bounding_rect().center())
            && (450. .. 810.).contains(&text.visual_bounding_rect().center().x)
            && (100. .. 420.).contains(&text.visual_bounding_rect().center().y) => Some(text.visual_bounding_rect().center()),
        _ => None,
    }).unwrap_or_else(|| panic!("{label} is clipped"));
    let apply = label_pos("Apply");
    label_pos("Cancel");
    label_pos("Browse style files…");
    let click = |app: &mut MatrixApp, pos: egui::Pos2| {
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(app, vec![egui::Event::PointerMoved(pos), button(true)]).textures_delta.clear();
        frame(app, vec![button(false)]).textures_delta.clear();
    };
    click(&mut app, apply);
    assert!(app.controller.gem_edits_session().is_some(), "Apply stays disabled without a style");
    app.controller.gem_load_builtin_bezel().unwrap();
    frame(&mut app, vec![]).textures_delta.clear();
    let before = app.controller.document().entities.len();
    click(&mut app, apply);
    assert!(app.controller.gem_edits_session().is_none());
    assert!(app.controller.document().entities.len() > before);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), before);
}

#[test]
fn load_setting_style_draws_staged_geometry_and_cancel_removes_preview() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let target = gem_entity(round(3.), "target");
    let id = target.id;
    let mut document = Document::with_template_tolerance("setting style preview");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    let before = app.controller.document().entities.clone();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_load_builtin_bezel().unwrap();
    assert_eq!(app.controller.gem_edits_session().unwrap().preview_count(), 1);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1280., 800.))), focused: true, ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| app.show(ui));
        let lines = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
        output.textures_delta.clear();
        lines
    };
    frame(&mut app);
    let preview = frame(&mut app);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, ..Default::default() };
    let mut output = ctx.run_ui(input, |ui| app.show(ui));
    assert!(output.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Selected setting preview")));
    assert!(output.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(155, 218, 187)
            || stroke.color == egui::Color32::from_rgba_premultiplied(77, 109, 93, 127))),
        "selected setting thumbnail must contain mesh edges");
    output.textures_delta.clear();
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let changed = app.controller.document().entities.clone();
    let stale = frame(&mut app);
    assert!(preview > stale, "stale preview must disappear: {preview} vs {stale}");
    assert!(app.controller.submit("").is_err());
    assert_eq!(app.controller.document().entities, changed);
    app.controller.gem_edits_cancel();
    let cancelled = frame(&mut app);
    assert_eq!(stale, cancelled);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn load_style_panel_disables_incompatible_preset() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    let mut spec = round(3.);
    spec.shape = GemShape::Oval;
    spec.length_mm = 4.;
    let target = gem_entity(spec, "oval target");
    let id = target.id;
    let mut document = Document::with_template_tolerance("style error feedback");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    let before = app.controller.document().entities.clone();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500., 1000.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    for _ in 0..8 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    assert!(app.dock_menu_section(SectionId::Tool(ToolPanel::GemStyle), DockSide::Left));
    assert!(app.float_menu_section(SectionId::Tool(ToolPanel::GemStyle), FloatRect { x: 400., y: 100., width: 420., height: 700. }));
    for _ in 0..8 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    let mut output = frame(&mut app, vec![]);
    let pos = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Lamynus Round Bezel" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("preset visible");
    output.textures_delta.clear();
    let status = app.status_line().to_owned();
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut output = frame(&mut app, vec![egui::Event::PointerMoved(pos), button(true)]); output.textures_delta.clear();
    let mut output = frame(&mut app, vec![button(false)]); output.textures_delta.clear();
    assert_eq!(app.status_line(), status);
    assert!(app.controller.gem_load_builtin_setting("Lamynus Round Bezel").is_err());
    assert_eq!(app.controller.document().entities, before);
    assert_eq!(app.controller.gem_edits_session().unwrap().preview_count(), 0);
}

#[test]
fn load_style_panel_can_choose_preset_before_picking_a_gem() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    let target = gem_entity(round(4.), "target");
    let id = target.id;
    let mut document = Document::with_template_tolerance("style before target");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500., 1000.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    for _ in 0..4 { frame(&mut app, vec![]).textures_delta.clear(); }
    assert!(app.dock_menu_section(SectionId::Tool(ToolPanel::GemStyle), DockSide::Left));
    assert!(app.float_menu_section(SectionId::Tool(ToolPanel::GemStyle), FloatRect { x: 400., y: 100., width: 420., height: 700. }));
    for _ in 0..4 { frame(&mut app, vec![]).textures_delta.clear(); }
    let mut output = frame(&mut app, vec![]);
    let gem_label = |name: &str| output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == name && item.clip_rect.contains(text.pos) => Some(text.pos),
        _ => None,
    }).unwrap_or_else(|| panic!("{name} preset is clipped"));
    let round = gem_label("Lamynus Round 2.4");
    let oval = gem_label("Lamynus Oval 3 x 2");
    assert!(oval.x > round.x && (oval.y - round.y).abs() < 2., "gem presets should occupy two columns");
    let pos = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Lamynus Round Bezel" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("preset is visible before target selection");
    assert!(output.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Browse style files…")));
    output.textures_delta.clear();
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    frame(&mut app, vec![egui::Event::PointerMoved(pos), button(true)]).textures_delta.clear();
    frame(&mut app, vec![button(false)]).textures_delta.clear();
    assert_eq!(app.controller.gem_edits_session().unwrap().builtin_setting_style.as_ref().unwrap().name, "Lamynus Round Bezel");
    assert!(app.controller.gem_edits_apply().is_err());
    app.controller.gem_style_pick_gem(id).unwrap();
    assert!(!app.controller.gem_edits_session().unwrap().setting_plans.is_empty());
    app.controller.gem_edits_apply().unwrap();
    assert!(app.controller.document().entities.len() > 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn saved_bezel_style_shows_type_symbol_and_selects_from_image() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::gem_edits::{GemSettingStyle, GemStyle, GemStyleStore, GEM_SETTING_STYLE_VERSION};
    let path = style_file("setting-type-image").with_extension("lamstyle");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let target = gem_entity(round(3.), "target");
    let id = target.id;
    let mut style = GemStyle::from_record("Saved Bezel", &gem_record(&target).unwrap());
    style.version = GEM_SETTING_STYLE_VERSION;
    style.edit = Default::default();
    style.setting = Some(GemSettingStyle::Bezel {
        shape: lamynus_core::gem::GemShape::Round,
        params: Default::default(),
    });
    let mut store = GemStyleStore::new();
    store.insert(style).unwrap();
    store.save_to(&path).unwrap();
    let mut document = Document::with_template_tolerance("setting type image");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let ctx = egui::Context::default();
    let raw = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 1000.))), focused: true, events, ..Default::default() };
    let mut first = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    first.textures_delta.clear();
    let mut frame = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    let label = frame.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Saved Bezel" && item.clip_rect.contains(text.pos) => Some(text.pos),
        _ => None,
    }).expect("saved setting visible");
    assert!(frame.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Circle(circle) if (circle.radius - 19.).abs() < 0.01 && (circle.center.x - label.x).abs() < 70.)),
        "saved bezel has a type symbol");
    frame.textures_delta.clear();
    let pos = label + egui::vec2(-20., 5.);
    let pointer = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut press = ctx.run_ui(raw(vec![egui::Event::PointerMoved(pos), pointer(true)]), |ui| app.show(ui));
    press.textures_delta.clear();
    let mut release = ctx.run_ui(raw(vec![pointer(false)]), |ui| app.show(ui));
    release.textures_delta.clear();
    assert_eq!(app.controller.gem_edits_session().unwrap().style_name.as_deref(), Some("Saved Bezel"));
    assert!(!app.controller.gem_edits_session().unwrap().setting_plans.is_empty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_lamynus_style_choices_selects_and_applies_from_panel() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    let path = style_file("graphical-choices").with_extension("lamstyle");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let target = gem_entity(round(3.), "target");
    let id = target.id;
    let source = gem_record(&gem_entity(round(6.), "source")).unwrap();
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Large", &source)).unwrap();
    store.save_to(&path).unwrap();
    let mut document = Document::with_template_tolerance("style choices");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(path.clone()).unwrap();
    assert_eq!(app.controller.gem_edits_session().unwrap().style_choices.len(), 1);
    let ctx = egui::Context::default();
    let raw = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 1000.))), focused: true, events, ..Default::default() };
    let mut first = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    first.textures_delta.clear();
    let mut second = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    let pos = second.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Large" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(-20., 5.)),
        _ => None,
    }).unwrap_or_else(|| panic!("saved style is visible: {:?}", second.shapes.iter().filter_map(|item| match &item.shape {
        egui::Shape::Text(text) => Some((&text.galley.job.text, text.pos, item.clip_rect)), _ => None,
    }).filter(|(text, _, _)| text.contains("Large") || text.contains("style")).collect::<Vec<_>>()));
    second.textures_delta.clear();
    let pointer = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    let mut press = ctx.run_ui(raw(vec![egui::Event::PointerMoved(pos), pointer(true)]), |ui| app.show(ui));
    press.textures_delta.clear();
    let mut release = ctx.run_ui(raw(vec![pointer(false)]), |ui| app.show(ui));
    release.textures_delta.clear();
    assert_eq!(app.controller.gem_edits_session().unwrap().style_name.as_deref(), Some("Large"));
    assert_eq!(app.controller.gem_edits_session().unwrap().preview_count(), 1);
    let mesh = app.controller.gem_edits_session().unwrap().attribute_previews[0].mesh.clone();
    let mut painted = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    assert!(painted.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))), "attribute preview is drawn");
    painted.textures_delta.clear();
    app.controller.submit("").unwrap();
    assert_eq!(record(&app.controller, id).spec.length_mm, 6.);
    assert_eq!(app.controller.document().entities[&id].geometry, Geometry::Mesh(mesh));
    app.controller.undo().unwrap();
    assert_eq!(record(&app.controller, id).spec.length_mm, 3.);
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(path.clone()).unwrap();
    app.controller.gem_load_select_style("Large").unwrap();
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let changed = app.controller.document().entities.clone();
    assert!(app.controller.submit("").is_err(), "stale preview must not commit");
    assert_eq!(app.controller.document().entities, changed);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn save_and_load_style_roundtrip_through_the_style_file() {
    let path = style_file("roundtrip").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let mut controller = controller_with(gems(&[6.0, 4.0]));
    let order = ids(&controller);
    let six = *order
        .iter()
        .find(|id| record(&controller, **id).spec.length_mm == 6.0)
        .expect("the 6 mm source");
    let four = *order
        .iter()
        .find(|id| record(&controller, **id).spec.length_mm == 4.0)
        .expect("the 4 mm target");
    controller.select_objects(&[six]).expect("select source");
    controller
        .dispatch(SAVE_STYLE, InvocationOrigin::Cmd)
        .expect("save style");
    controller.submit("Name=Round Six").expect("name");
    controller.submit(&format!("File={}", path.display())).expect("file");
    controller.submit("").expect("apply");
    assert!(path.is_file(), "the style file is written");
    let text = std::fs::read_to_string(&path).expect("style text");
    assert!(text.contains("lamynus.gem_style_file.v1"), "versioned store");
    assert!(text.contains("Round Six"));

    controller.select_objects(&[four]).expect("select target");
    controller
        .dispatch(LOAD_STYLE, InvocationOrigin::Cmd)
        .expect("load style");
    controller.gem_inspect_matrix_style(path.clone()).expect("choose native Lamynus style file");
    controller.submit("Name=Round Six").expect("name");
    let before = controller.document().entities.clone();
    std::fs::write(&path, b"changed after preview").unwrap();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    std::fs::write(&path, &text).unwrap();
    controller.submit("").expect("apply");
    assert_eq!(record(&controller, four).spec.length_mm, 6.0);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn save_style_accepts_a_relative_lamynuss_path() {
    let path = std::path::PathBuf::from(format!("lamynus-style-test-{}.lamstyle", ObjectId::new()));
    let mut controller = controller_with(gems(&[4.]));
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Relative").unwrap();
    controller.submit("").unwrap();
    assert!(path.is_file());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn save_style_native_path_keeps_unicode_and_writes_only_on_apply() {
    let path = style_file("native-save-picker").with_file_name("Đá mẫu.lamstyle");
    let _ = std::fs::remove_file(&path);
    let mut controller = controller_with(gems(&[4.]));
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_save_choose_path(path.clone()).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().style_path, path);
    assert!(!path.exists());
    assert!(controller.gem_save_choose_path(path.with_extension("mss")).is_err());
    assert_eq!(controller.gem_edits_session().unwrap().style_path, path);
    controller.submit("Name=Viên mẫu").unwrap();
    controller.submit("").unwrap();
    let store = lamynus_core::gem_edits::GemStyleStore::load_or_empty(&path).unwrap();
    assert!(store.get("Viên mẫu").is_some());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn save_style_panel_offers_a_destination_picker() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    let gem = gems(&[4.]).pop().unwrap();
    let id = gem.id;
    let mut document = Document::new("save style picker");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("lamynus-save-style-long-floating-panel-{}.lamstyle", std::process::id()));
    app.controller.gem_save_choose_path(path.clone()).unwrap();
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 900.))), ..Default::default() };
    let mut first = ctx.run_ui(input(), |ui| app.show(ui));
    first.textures_delta.clear();
    let section = SectionId::Tool(ToolPanel::GemStyle);
    let session_id = app.controller.gem_edits_session().unwrap().id;
    if app.dock.section(section).dock == DockSide::Floating {
        assert!(app.dock_menu_section(section, DockSide::Left));
    }
    assert!(app.float_menu_section(section,
        FloatRect { x: 450., y: 100., width: 360., height: 320. }), "{:?}", app.last_panel_op);
    assert_eq!(app.controller.gem_edits_session().unwrap().id, session_id);
    let mut second = ctx.run_ui(input(), |ui| app.show(ui));
    second.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Choose .lamstyle destination…"
            && shape.clip_rect.contains(text.visual_bounding_rect().center()))));
    for label in ["Apply", "Cancel"] {
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.job.text == label
                && text.visual_bounding_rect().center().x > 450.
                && text.visual_bounding_rect().center().x < 810.
                && text.visual_bounding_rect().center().y > 100.
                && text.visual_bounding_rect().center().y < 420.
                && shape.clip_rect.contains(text.visual_bounding_rect().center()))), "{label} is clipped");
    }
    let apply = output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Apply"
            && text.visual_bounding_rect().center().x > 450. => Some(text.visual_bounding_rect().center()),
        _ => None,
    }).unwrap();
    output.textures_delta.clear();
    let button = |pressed| egui::Event::PointerButton { pos: apply, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut press = input(); press.events = vec![egui::Event::PointerMoved(apply), button(true)];
    ctx.run_ui(press, |ui| app.show(ui)).textures_delta.clear();
    let mut release = input(); release.events = vec![button(false)];
    ctx.run_ui(release, |ui| app.show(ui)).textures_delta.clear();
    assert!(path.is_file(), "clicking Apply should save the style");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn style_panel_drafts_do_not_leak_into_a_new_session() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let gem = gems(&[4.]).pop().unwrap();
    let id = gem.id;
    let mut document = Document::new("style draft lifetime");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 900.))), ..Default::default() };
    ctx.run_ui(input(), |ui| app.show(ui)).textures_delta.clear();
    let old_id = app.controller.gem_edits_session().unwrap().id;
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new(("lamynus-gem-style-path", old_id)), "stale-path.lamstyle".to_owned());
        data.insert_temp(egui::Id::new(("lamynus-gem-style-name", old_id)), "stale-style-name".to_owned());
    });
    app.controller.gem_edits_cancel();
    app.controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    assert_ne!(app.controller.gem_edits_session().unwrap().id, old_id);
    ctx.run_ui(input(), |ui| app.show(ui)).textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    for shape in &output.shapes {
        if let egui::Shape::Text(text) = &shape.shape {
            assert!(!text.galley.job.text.contains("stale-path.lamstyle"));
            assert!(!text.galley.job.text.contains("stale-style-name"));
        }
    }
    output.textures_delta.clear();
}

#[test]
fn save_style_refuses_store_changed_after_preview() {
    let path = style_file("save-stale-store").with_extension("lamstyle");
    let _ = std::fs::remove_file(&path);
    let mut first = controller_with(gems(&[4.]));
    first.select_objects(&ids(&first)).unwrap();
    first.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    first.submit(&format!("File={}", path.display())).unwrap();
    first.submit("Name=Shared").unwrap();

    let mut second = controller_with(gems(&[6.]));
    second.select_objects(&ids(&second)).unwrap();
    second.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    second.submit(&format!("File={}", path.display())).unwrap();
    second.submit("Name=Shared").unwrap();
    second.submit("").unwrap();
    let other_bytes = std::fs::read(&path).unwrap();
    assert!(matches!(first.submit(""), Err(lamynus_core::Error::Stale(_))));
    assert_eq!(std::fs::read(&path).unwrap(), other_bytes);
    assert!(first.is_running());
    first.submit("Name=Shared").unwrap();
    assert!(first.gem_edits_session().unwrap().status.as_deref().unwrap().contains("replace"));
    first.submit("").unwrap();
    assert_ne!(std::fs::read(&path).unwrap(), other_bytes);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn save_style_refuses_a_source_changed_after_preview() {
    let path = style_file("save-stale-source").with_extension("lamstyle");
    let _ = std::fs::remove_file(&path);
    let mut controller = controller_with(gems(&[4.]));
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Source").unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    let moved = controller.document().entities.clone();
    assert!(matches!(controller.submit(""), Err(lamynus_core::Error::Stale(_))));
    assert!(!path.exists(), "a stale preview must not create a style");
    assert_eq!(controller.document().entities, moved);
    assert!(controller.is_running());
}

#[test]
fn save_style_refuses_a_name_the_shared_store_would_reject() {
    let mut controller = controller_with(gems(&[6.0]));
    controller.select_objects(&ids(&controller)).expect("select");
    controller
        .dispatch(SAVE_STYLE, InvocationOrigin::Cmd)
        .expect("save style");
    assert_eq!(
        controller.submit("Name=bad/name").expect_err("bad name"),
        lamynus_core::Error::Invalid("style name")
    );
    assert!(controller.is_running());
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn gem_attribute_store_does_not_overwrite_a_matrix_style_archive() {
    let path = style_file("matrix-style-protection").with_extension("MSS");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"existing Matrix archive").unwrap();
    let mut controller = controller_with(gems(&[6.0]));
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    let error = controller.submit(&format!("File={}", path.display())).unwrap_err();
    assert_eq!(error, lamynus_core::Error::Unsupported("Matrix style builder mapping"));
    assert_eq!(std::fs::read(&path).unwrap(), b"existing Matrix archive");
    controller.submit("Cancel").unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn gem_style_commands_refuse_oversized_store_without_modifying_it() {
    let path = style_file("oversized-store").with_extension("json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bytes = vec![b' '; 1_048_577];
    std::fs::write(&path, &bytes).unwrap();
    for command in [SAVE_STYLE, LOAD_STYLE] {
        let mut document = Document::new("bounded style");
        let gem = gems(&[4.]).pop().unwrap();
        let id = gem.id;
        document.entities.insert(id, gem);
        let mut limits = Limits::default();
        limits.max_bytes = 1_048_576;
        let mut controller = Controller::new(document, limits).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(command, InvocationOrigin::Cmd).unwrap();
        let result = controller.submit(&format!("File={}", path.display()));
        assert!(matches!(result, Err(lamynus_core::Error::Budget(_))), "unexpected result: {result:?}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn update_regular_gem_previews_the_mesh_it_commits_and_rejects_stale_source() {
    use eframe::egui;
    use lamynus_app::{session::gem_edits::UPDATE, ui::MatrixApp};
    let mut entity = Entity::new("stale gem", Geometry::Mesh(build_mesh(&round(4.)).unwrap().mesh), None);
    entity.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(round(6.)).as_extension().unwrap());
    let id = entity.id;
    let mut document = Document::with_template_tolerance("gem update preview");
    document.entities.insert(id, entity);
    let mut app = MatrixApp::new(document).unwrap();
    let before = app.controller.document().entities.clone();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    let preview = app.controller.gem_edits_session().unwrap().attribute_previews[0].mesh.clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1280., 800.))), focused: true, ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| app.show(ui));
        let count = output.shapes.iter().filter(|item| matches!(&item.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
        output.textures_delta.clear();
        count
    };
    frame(&mut app);
    let visible = frame(&mut app);
    assert!(visible > 0);
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities[&id].geometry, Geometry::Mesh(preview));
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let changed = app.controller.document().entities.clone();
    assert!(frame(&mut app) < visible, "stale preview must disappear");
    assert!(app.controller.submit("").is_err());
    assert_eq!(app.controller.document().entities, changed);
}

#[test]
fn update_rebuilds_the_geometry_from_the_stored_record() {
    let spec = round(6.0);
    let stored = GemRecord::new(spec.clone());
    // A stale body: the mesh is the 4 mm stone while the record says 6 mm.
    let stale = build_mesh(&round(4.0)).expect("stale mesh");
    let mut entity = Entity::new("stale gem", Geometry::Mesh(stale.mesh), None);
    entity.extensions.insert(
        GEM_EXTENSION_SLOT.to_owned(),
        stored.as_extension().expect("record"),
    );
    let id = entity.id;
    let mut controller = controller_with(vec![entity]);
    assert!((mesh_span_x(&controller, id) - 4.0).abs() < 0.2);
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch("gvGemUpdater", InvocationOrigin::Cmd)
        .expect("update");
    controller.submit("").expect("apply");
    assert!(
        (mesh_span_x(&controller, id) - 6.0).abs() < 0.2,
        "Gem Update rebuilds the 6 mm body"
    );
    assert_eq!(record(&controller, id).spec.length_mm, 6.0);
    assert_eq!(record(&controller, id).gem_id, stored.gem_id);
}

#[test]
fn update_scans_without_selection_and_skips_healthy_or_unreadable_stones() {
    let stored = GemRecord::new(round(6.0));
    let mut stale = Entity::new("stale", Geometry::Mesh(build_mesh(&round(4.0)).unwrap().mesh), None);
    stale.extensions.insert(GEM_EXTENSION_SLOT.into(), stored.as_extension().unwrap());
    let stale_id = stale.id;
    let healthy = gems(&[3.0]).remove(0);
    let healthy_id = healthy.id;
    let mut broken = Entity::new("unreadable", Geometry::Mesh(build_mesh(&round(2.0)).unwrap().mesh), None);
    broken.extensions.insert(GEM_EXTENSION_SLOT.into(), lamynus_core::model::Extension::new(1, r#"{"unknown":1}"#).unwrap());
    let broken_id = broken.id;
    let mut bad_link = gems(&[2.5]).remove(0);
    let bad_link_id = bad_link.id;
    bad_link.extensions.insert(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT.into(),
        lamynus_core::model::Extension::new(1, r#"{"unknown":1}"#).unwrap());
    let mut controller = controller_with(vec![stale, healthy, broken, bad_link]);
    controller.dispatch("gvGemUpdater", InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.plans.len(), 1);
    assert_eq!(session.plans[0].target, stale_id);
    assert_eq!(session.update_skipped, 2);
    assert!(session.report_text().contains("1 unchanged"));
    controller.submit("").unwrap();
    assert!((mesh_span_x(&controller, stale_id) - 6.0).abs() < 0.2);
    assert!((mesh_span_x(&controller, healthy_id) - 3.0).abs() < 0.2);
    assert!((mesh_span_x(&controller, broken_id) - 2.0).abs() < 0.2);
    assert!((mesh_span_x(&controller, bad_link_id) - 2.5).abs() < 0.2);
    controller.undo().unwrap();
    assert!((mesh_span_x(&controller, stale_id) - 4.0).abs() < 0.2);
    controller.redo().unwrap();
    controller.dispatch("gvGemUpdater", InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_edits_session().unwrap().plans.is_empty());
    controller.submit("").unwrap();
    controller.undo().unwrap();
    assert!((mesh_span_x(&controller, stale_id) - 4.0).abs() < 0.2);
}

#[test]
fn update_rejects_outdated_whole_document_scan_but_not_unrelated_selected_edit() {
    for scan in [true, false] {
        let mut stale = Entity::new("stale", Geometry::Mesh(build_mesh(&round(4.)).unwrap().mesh), None);
        stale.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(round(6.)).as_extension().unwrap());
        let stale_id = stale.id;
        let other = Entity::new("other", Geometry::Point([3., 0., 0.]), None);
        let other_id = other.id;
        let mut controller = controller_with(vec![stale, other]);
        if !scan { controller.select_objects(&[stale_id]).unwrap(); }
        controller.dispatch("gvGemUpdater", InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_edits_session().unwrap().update_scanned, scan);
        controller.select_objects(&[other_id]).unwrap();
        controller.numeric_move([1., 0., 0.]).unwrap();
        let before_apply = controller.document().entities.clone();
        if scan {
            assert!(matches!(controller.submit(""), Err(lamynus_core::Error::Stale(_))));
            assert_eq!(controller.document().entities, before_apply);
            assert!(controller.gem_edits_session().is_some());
        } else {
            controller.submit("").unwrap();
            assert!((mesh_span_x(&controller, stale_id) - 6.).abs() < 0.2);
        }
    }
}

#[test]
fn the_map_numbers_the_selected_stones_without_touching_the_document() {
    let mut controller = controller_with(gems(&[6.0, 4.0, 5.0]));
    let order = ids(&controller);
    controller.select_objects(&order).expect("select");
    let revision = controller.document().revision;
    controller
        .dispatch(MAP, InvocationOrigin::Cmd)
        .expect("map");
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 3, "the overlay receives one marker per stone");
    assert_eq!(
        rows.iter().map(|row| row.number).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    let text = controller.gem_edits_report_text().expect("report");
    assert!(text.contains("#1 ·"), "first row numbered: {text}");
    assert!(text.contains("#3 ·"), "last row numbered: {text}");
    assert_eq!(controller.document().revision, revision, "a report is read-only");
    controller.submit("").expect("close");
    assert!(!controller.is_running());
}

#[test]
fn reporter_measures_modified_mesh_volume_instead_of_rebuilding_spec() {
    let original = gem_entity(round(4.), "original");
    let mut stretched = gem_entity(round(4.), "stretched");
    let Geometry::Mesh(mesh) = &mut stretched.geometry else { unreachable!() };
    for point in &mut mesh.vertices { point[2] *= 2.; }
    let original_id = original.id;
    let stretched_id = stretched.id;
    let mut controller = controller_with(vec![original, stretched]);
    let mut weights = Vec::new();
    for id in [original_id, stretched_id] {
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
        weights.push(controller.gem_report_data().unwrap().total_carat);
        controller.submit("").unwrap();
    }
    assert!((weights[1] / weights[0] - 2.).abs() < 1e-7, "{weights:?}");
}

#[test]
fn reporter_distinguishes_distinct_meshes_from_shared_occurrences() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let source = gem_entity(round(4.), "shared source");
    let mut deep = source.clone();
    deep.id = lamynus_core::identity::ObjectId::new();
    let Geometry::Mesh(mesh) = &mut deep.geometry else { unreachable!() };
    for point in &mut mesh.vertices { point[2] *= 2.; }
    let first_definition = Definition::new("shared", vec![source]);
    let second_definition = Definition::new("deep", vec![deep]);
    let first = Entity::new("first", Geometry::Instance(first_definition.id), None);
    let mut second = Entity::new("scaled", Geometry::Instance(first_definition.id), None);
    second.placement = Transform::scale([2., 2., 2.]).unwrap();
    let third = Entity::new("deep", Geometry::Instance(second_definition.id), None);
    let mut document = Document::new("shared meshes");
    for definition in [first_definition, second_definition] { document.definitions.insert(definition.id, definition); }
    for entity in [first, second, third] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    let unscaled = report.rows.iter().find(|row| (row.width_mm - 4.).abs() < 1e-8).unwrap();
    let scaled = report.rows.iter().find(|row| (row.width_mm - 8.).abs() < 1e-8).unwrap();
    assert_eq!(unscaled.count, 2);
    // The unscaled row has one normal volume plus one double-depth volume;
    // the shared occurrence at double scale has eight times normal volume.
    assert!((scaled.carat / unscaled.carat - 8. / 3.).abs() < 1e-8);
}

#[test]
fn reporter_measures_independent_depth_scale_for_mesh_instances() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let member = gem_entity(round(4.), "source");
    let base_depth = gem_record(&member).unwrap().spec.depth_mm();
    let definition = Definition::new("shared stone", vec![member]);
    let first = Entity::new("original", Geometry::Instance(definition.id), None);
    let mut second = Entity::new("scaled", Geometry::Instance(definition.id), None);
    second.placement = Transform::scale([2., 2., 3.]).unwrap();
    let mut document = Document::new("scaled gems");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(first.id, first);
    document.entities.insert(second.id, second);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    let original = report.rows.iter().find(|row| (row.width_mm - 4.).abs() < 1e-8).unwrap();
    let scaled = report.rows.iter().find(|row| (row.width_mm - 8.).abs() < 1e-8).unwrap();
    assert!((scaled.depth_mm - 3. * base_depth).abs() < 1e-8);
    assert!((scaled.carat / original.carat - 12.).abs() < 1e-8);
    assert_eq!(controller.document().entities, before);
}

#[test]
fn reporter_measures_independent_girdle_scales_without_a_trade_formula() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let member = gem_entity(round(4.), "source");
    let base_depth = gem_record(&member).unwrap().spec.depth_mm();
    let definition = Definition::new("shared stone", vec![member]);
    let original = Entity::new("original", Geometry::Instance(definition.id), None);
    let mut stretched = Entity::new("stretched", Geometry::Instance(definition.id), None);
    stretched.placement = Transform::scale([2., 1., 3.]).unwrap();
    let stretched_id = stretched.id;
    let mut document = Document::new("scaled gems");
    document.definitions.insert(definition.id, definition);
    document.entities.insert(original.id, original);
    document.entities.insert(stretched.id, stretched);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    let original = report.rows.iter().find(|row| (row.length_mm - 4.).abs() < 1e-8).unwrap();
    let stretched = report.rows.iter().find(|row| (row.length_mm - 8.).abs() < 1e-8).unwrap();
    assert!((stretched.width_mm - 4.).abs() < 1e-8);
    assert!((stretched.depth_mm - 3. * base_depth).abs() < 1e-8);
    assert!((stretched.carat / original.carat - 6.).abs() < 1e-8);
    assert!(stretched.carat_formula.is_none());
    assert!(original.carat_formula.is_some());
    assert_eq!(controller.document().entities, before);
    controller.submit("").unwrap();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    let stretched = rows.iter().find(|row| row.gem.0 == stretched_id).unwrap();
    assert!((stretched.length_mm - 8.).abs() < 1e-8);
    assert!((stretched.width_mm - 4.).abs() < 1e-8);
    assert_eq!(stretched.point, [0.; 3]);
    assert_eq!(stretched.member_path.len(), 1);
    assert_eq!(controller.document().entities, before);
}

#[test]
fn reporter_refuses_inconsistent_mesh_winding() {
    let mut reversed = gem_entity(round(4.), "globally reversed");
    let Geometry::Mesh(mesh) = &mut reversed.geometry else { unreachable!() };
    for face in &mut mesh.faces { face.reverse(); }
    let mut valid = controller_with(vec![reversed]);
    valid.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(valid.gem_report_data().unwrap().total_count, 1);
    let mut gem = gem_entity(round(4.), "flipped face");
    let Geometry::Mesh(mesh) = &mut gem.geometry else { unreachable!() };
    mesh.faces[0].reverse();
    let mut controller = controller_with(vec![gem]);
    let before = controller.document().entities.clone();
    assert!(controller.dispatch(REPORTER, InvocationOrigin::Cmd).is_err());
    assert_eq!(controller.document().entities, before);
}

#[test]
#[cfg(feature = "occt-brep")]
fn reporter_measures_brep_source_volume_instead_of_record_estimate() {
    let mut controller = controller_with(vec![]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=4").unwrap();
    controller.submit("").unwrap();
    let gem = &controller.document().entities[&ids(&controller)[0]];
    let Geometry::Brep(body) = &gem.geometry else { panic!("expected loader B-rep") };
    let measured = lamynus_kernel::creation::measure_canonical_cancellable_admitted(body, &Limits::default(),
        &Default::default(), &mut |_, _| Ok(())).unwrap();
    assert!(measured.closed && measured.solids > 0);
    let before = controller.document().entities.clone();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    assert_eq!(report.total_count, 1);
    assert!((report.rows[0].grams - measured.volume_mm3.abs() * report.rows[0].density_g_cm3 / 1000.).abs() < 1e-8);
    assert!(report.basis.contains("measured source volume"));
    assert_eq!(controller.document().entities, before);
}

#[test]
fn reporter_displays_distinct_depths_for_same_girdle_size() {
    let shallow = gem_entity(round(4.).set_depth_mm(2.).unwrap(), "shallow");
    let deep = gem_entity(round(4.).set_depth_mm(3.).unwrap(), "deep");
    let mut controller = controller_with(vec![shallow, deep]);
    let before = controller.document().revision;
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    assert_eq!(report.total_count, 2);
    assert_eq!(report.rows.len(), 2);
    assert!(report.rows.iter().any(|row| (row.depth_mm - 2.).abs() < 1e-9));
    assert!(report.rows.iter().any(|row| (row.depth_mm - 3.).abs() < 1e-9));
    let text = controller.gem_edits_report_text().unwrap();
    assert!(text.contains("4.00 × 4.00 × 2.00 mm"));
    assert!(text.contains("4.00 × 4.00 × 3.00 mm"));
    assert_eq!(controller.document().revision, before);
    let path = std::env::temp_dir().join(format!("lamynus-gem-depth-report-{}.json", ObjectId::new()));
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("").unwrap();
    let exported: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    let rows = exported["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|row| (row["depth_mm"].as_f64().unwrap() - 2.).abs() < 1e-9));
    assert!(rows.iter().any(|row| (row["depth_mm"].as_f64().unwrap() - 3.).abs() < 1e-9));
}

#[test]
fn the_reporter_aggregates_count_and_calculated_mass() {
    let mut controller = controller_with(gems(&[6.0, 6.0, 4.0]));
    controller.select_objects(&ids(&controller)).expect("select");
    let revision = controller.document().revision;
    controller
        .dispatch(REPORTER, InvocationOrigin::Cmd)
        .expect("reporter");
    let text = controller.gem_edits_report_text().expect("report");
    assert!(text.contains("2 stone(s)"), "6 mm pair aggregated: {text}");
    assert!(text.contains("TOTAL · 3 stone(s)"));
    assert!(text.contains("ct"));
    assert!(text.contains("worst Δ"), "the trade cross-check is printed: {text}");
    assert!(
        text.contains("NOT A CERTIFICATE"),
        "the report never calls itself a certificate: {text}"
    );
    let report = controller.gem_report_data().expect("typed report");
    assert_eq!(report.total_count, 3);
    assert!(report.total_carat_formula.is_some());
    assert_eq!(report.outside_tolerance, 0);
    assert_eq!(report.assumed_density, 0);
    assert_eq!(controller.document().revision, revision);
    assert_eq!(
        controller.submit("Density=0").expect_err("density"),
        lamynus_core::Error::Invalid("gem density")
    );
    assert!(controller.is_running(), "a refusal keeps the report open");
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn reports_count_and_locate_shared_gem_instances() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let mut member = gem_entity(round(4.), "member");
    member.placement = Transform::translation([1., 2., 0.]);
    let definition = Definition::new("shared stone", vec![member]);
    let mut a = Entity::new("first", Geometry::Instance(definition.id), None);
    a.placement = Transform::translation([10., 0., 0.]);
    let mut b = Entity::new("second", Geometry::Instance(definition.id), None);
    b.placement = Transform([[0.,-1.,0.,20.],[1.,0.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
    let (a_id, b_id) = (a.id, b.id);
    let mut doc = Document::new("instance reports");
    doc.definitions.insert(definition.id, definition);
    doc.entities.insert(a.id, a);
    doc.entities.insert(b.id, b);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    let revision = controller.document().revision;
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().find(|row| row.gem.0 == a_id).unwrap().point, [11., 2., 0.]);
    assert_eq!(rows.iter().find(|row| row.gem.0 == b_id).unwrap().point, [18., 1., 0.]);
    controller.submit("").unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_report_data().unwrap().total_count, 2);
    controller.submit("").unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let text = controller.gem_edits_report_text().unwrap();
    assert!(text.contains(&a_id.to_string()) && text.contains(&b_id.to_string()));
    assert_eq!(controller.document().revision, revision);
    controller.submit("").unwrap();
    let mut scaled_doc = controller.document().clone();
    scaled_doc.entities.get_mut(&a_id).unwrap().placement = Transform::scale([2., 2., 2.]).unwrap();
    let mut uniform = Controller::new(scaled_doc.clone(), Limits::default()).unwrap();
    uniform.select_objects(&[a_id, b_id]).unwrap();
    uniform.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = uniform.gem_report_data().unwrap();
    let small = report.rows.iter().find(|row| (row.width_mm - 4.).abs() < 1e-8).unwrap();
    let large = report.rows.iter().find(|row| (row.width_mm - 8.).abs() < 1e-8).unwrap();
    assert!((large.carat / small.carat - 8.).abs() < 1e-8);
    uniform.submit("").unwrap();
    uniform.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let scaled_row = uniform.gem_map_rows().into_iter().find(|row| row.gem.0 == a_id).unwrap();
    assert_eq!(scaled_row.point, [2., 4., 0.]);
    assert!((scaled_row.width_mm - 8.).abs() < 1e-8);
    scaled_doc.entities.get_mut(&a_id).unwrap().placement = Transform::scale([2., 1., 1.]).unwrap();
    let mut scaled = Controller::new(scaled_doc, Limits::default()).unwrap();
    scaled.select_objects(&[a_id]).unwrap();
    scaled.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let scaled_report = scaled.gem_report_data().unwrap();
    assert_eq!(scaled_report.rows.iter().map(|row| row.count).sum::<usize>(), 1);
}

#[test]
fn reports_locate_one_gem_in_an_instance_with_other_members() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let mut member = gem_entity(round(4.), "member");
    member.placement = Transform::translation([1., 2., 0.]);
    let mut accessory = Entity::new("accessory", Geometry::Point([40., 50., 0.]), None);
    accessory.placement = Transform::translation([30., 0., 0.]);
    let definition = Definition::new("stone and accessory", vec![accessory, member]);
    let mut instance = Entity::new("occurrence", Geometry::Instance(definition.id), None);
    instance.placement = Transform::translation([10., 0., 0.]);
    let id = instance.id;
    let definition_id = definition.id;
    let mut doc = Document::new("gem with accessory");
    doc.definitions.insert(definition_id, definition);
    doc.entities.insert(id, instance);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    let before = controller.document().clone();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].gem.0, id);
    assert_eq!(rows[0].point, [11., 2., 0.]);
    controller.submit("").unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_report_data().unwrap().total_count, 1);
    controller.submit("").unwrap();
    assert_eq!(controller.document().revision, before.revision);
    let mut ambiguous = before;
    ambiguous.definitions.get_mut(&definition_id).unwrap().members.push(gem_entity(round(3.), "second gem"));
    let mut controller = Controller::new(ambiguous, Limits::default()).unwrap();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.gem.0 == id && row.member_path.len() == 1));
    assert_ne!(rows[0].member_path, rows[1].member_path);
}

#[test]
fn reports_discover_nested_gem_instances_with_composed_transform() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let mut gem = gem_entity(round(4.), "nested gem");
    gem.placement = Transform::translation([1., 2., 0.]);
    let inner = Definition::new("inner", vec![gem, Entity::new("guide", Geometry::Point([0.; 3]), None)]);
    let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    nested.placement = Transform::scale([2., 2., 2.]).unwrap();
    let outer = Definition::new("outer", vec![nested]);
    let mut instance = Entity::new("occurrence", Geometry::Instance(outer.id), None);
    instance.placement = Transform::translation([10., 0., 0.]);
    let id = instance.id;
    let mut doc = Document::new("nested report");
    doc.definitions.insert(inner.id, inner);
    doc.definitions.insert(outer.id, outer);
    doc.entities.insert(id, instance);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].gem.0, id);
    assert_eq!(rows[0].point, [12., 4., 0.]);
    assert!((rows[0].width_mm - 8.).abs() < 1e-8);
    controller.submit("").unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_report_data().unwrap().total_count, 1);
    assert!((controller.gem_report_data().unwrap().rows[0].width_mm - 8.).abs() < 1e-8);
}

#[test]
fn gem_map_shows_each_unequally_scaled_nested_occurrence() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let mut gem = gem_entity(round(4.), "nested gem");
    gem.placement = Transform::translation([1., 2., 0.]);
    let inner = Definition::new("inner", vec![gem]);
    let nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    let outer = Definition::new("outer", vec![nested]);
    let mut instance = Entity::new("occurrence", Geometry::Instance(outer.id), None);
    instance.placement = Transform([[0., -1., 0., 10.], [2., 0., 0., 0.],
        [0., 0., 3., 0.], [0., 0., 0., 1.]]);
    let id = instance.id;
    let mut document = Document::new("nested anisotropic gem map");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, instance);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let revision = controller.document().revision;
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].gem.0, id);
    assert_eq!(rows[0].member_path.len(), 2);
    assert_eq!(rows[0].point, [8., 2., 0.]);
    assert!((rows[0].length_mm - 8.).abs() < 1e-8);
    assert!((rows[0].width_mm - 4.).abs() < 1e-8);
    assert_eq!(controller.document().revision, revision);
    controller.submit("").unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let history = controller.gem_edits_report_text().unwrap();
    assert!(history.contains("8.00 × 4.00 mm"), "{history}");
    assert!(history.contains("definition gem"));
    assert_eq!(controller.document().revision, revision);
}

#[test]
fn reporter_counts_multiple_gems_in_shared_and_nested_blocks() {
    use lamynus_core::{geometry::Transform, model::Definition};
    let inner = Definition::new("pair", vec![gem_entity(round(3.), "small"), gem_entity(round(4.), "large")]);
    let mut nested = Entity::new("nested pair", Geometry::Instance(inner.id), None);
    nested.placement = Transform::scale([2., 2., 2.]).unwrap();
    let outer = Definition::new("scaled pair", vec![nested]);
    let a = Entity::new("pair 1", Geometry::Instance(inner.id), None);
    let b = Entity::new("pair 2", Geometry::Instance(outer.id), None);
    let selected = b.id;
    let mut doc = Document::new("multiple block gems");
    doc.definitions.insert(inner.id, inner);
    doc.definitions.insert(outer.id, outer);
    doc.entities.insert(a.id, a);
    doc.entities.insert(b.id, b);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    let revision = controller.document().revision;
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    assert_eq!(report.total_count, 4);
    for size in [3., 4., 6., 8.] {
        assert!(report.rows.iter().any(|row| (row.width_mm - size).abs() < 1e-8 && row.count == 1));
    }
    controller.submit("").unwrap();
    controller.select_objects(&[selected]).unwrap();
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_report_data().unwrap().total_count, 2);
    assert_eq!(controller.document().revision, revision);
    controller.submit("").unwrap();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let rows = controller.gem_map_rows();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.gem.0 == selected && row.member_path.len() == 2));
    assert_ne!(rows[0].member_path, rows[1].member_path);
    assert!((rows[0].width_mm - rows[1].width_mm).abs() > 1.);
    let paths: Vec<_> = rows.iter().map(|row| row.member_path.iter().map(ToString::to_string).collect::<Vec<_>>().join(" / ")).collect();
    controller.submit("").unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let history = controller.gem_edits_report_text().unwrap();
    assert_eq!(history.lines().filter(|line| line.contains("definition gem")).count(), 2);
    assert!(paths.iter().all(|path| history.contains(path)));
    assert!(history.contains("6.00 × 6.00") && history.contains("8.00 × 8.00"));
    assert!(history.contains("settings outside this definition are not checked"));
}

#[test]
fn history_reports_definition_member_links_and_only_its_own_settings() {
    use lamynus_app::session::head_commands::BezelPayload;
    use lamynus_core::{gem_placement::{PlacementLink, PlacementSource}, model::{Definition, SETTINGS_BEZEL_SLOT}};
    use lamynus_core::settings::bezel::BezelParams;
    let mut first = gem_entity(round(3.), "first");
    let second = gem_entity(round(4.), "second");
    let first_gem = gem_record(&first).unwrap().gem_id;
    let source = Entity::new("guide", Geometry::Curve(lamynus_core::geometry::Curve::Line {
        start: [0.; 3], end: [4., 0., 0.], domain: [0., 1.],
    }), None);
    let source_id = source.id;
    let link = PlacementLink::new(first_gem, PlacementSource::Curve { id: source.id }, 0., 0., 1, 0.1, 0.).unwrap();
    first.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), link.to_extension().unwrap());
    let mut bezel = Entity::new("bezel", Geometry::Point([0.; 3]), None);
    bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("first-bezel", &format!("gem:{}", first_gem.object()), &BezelParams::default()).extension().unwrap());
    let definition = Definition::new("pair", vec![first, second, bezel, source]);
    let occurrence = Entity::new("pair occurrence", Geometry::Instance(definition.id), None);
    let id = occurrence.id;
    let mut doc = Document::new("definition history");
    let definition_id = definition.id;
    doc.definitions.insert(definition_id, definition);
    doc.entities.insert(id, occurrence);
    let mut controller = Controller::new(doc.clone(), Limits::default()).unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let text = controller.gem_edits_report_text().unwrap();
    assert_eq!(text.matches("definition gem").count(), 2);
    assert_eq!(text.matches("stored member link ACTIVE curve").count(), 1);
    assert!(text.contains("source geometry revision matches"));
    assert_eq!(text.matches("definition Bezel · first-bezel · 1 object(s)").count(), 1);
    assert_eq!(text.matches("settings outside this definition are not checked").count(), 2);
    controller.gem_edits_cancel();
    controller.submit("_GemLinks").unwrap();
    let links = controller.gem_edits_report_text().unwrap();
    assert!(links.contains("definition member") && links.contains("recorded ACTIVE")
        && links.contains("source geometry revision matches") && links.contains("no placement link"), "{links}");
    let source = doc.definitions.get_mut(&definition_id).unwrap().members.iter_mut().find(|member| member.id == source_id).unwrap();
    source.geometry_revision += 1;
    let mut changed = Controller::new(doc.clone(), Limits::default()).unwrap();
    changed.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    assert!(changed.gem_edits_report_text().unwrap().contains("source geometry revision changed"));
    changed.gem_edits_cancel();
    changed.submit("_GemLinks").unwrap();
    assert!(changed.gem_edits_report_text().unwrap().contains("source geometry revision changed"));
    doc.definitions.get_mut(&definition_id).unwrap().members.retain(|member| member.id != source_id);
    let mut missing = Controller::new(doc, Limits::default()).unwrap();
    missing.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    assert!(missing.gem_edits_report_text().unwrap().contains("source not found in definition or document"));
}

#[test]
fn gem_links_reports_both_instance_and_member_links() {
    use lamynus_core::{gem::{GemId, GemRecord}, gem_placement::{PlacementLink, PlacementSource}, model::Definition};
    let mut member = gem_entity(round(3.), "member");
    let member_id = gem_record(&member).unwrap().gem_id;
    let source = Entity::new("guide", Geometry::Curve(Curve::Line {
        start: [0.; 3], end: [4., 0., 0.], domain: [0., 1.],
    }), None);
    let source_id = source.id;
    let member_link = PlacementLink::new(member_id, PlacementSource::Curve { id: source_id }, 0., 0., 1, 0.1, 0.).unwrap();
    member.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), member_link.to_extension().unwrap());
    let definition = Definition::new("gem", vec![member]);
    let mut root = Entity::new("instance", Geometry::Instance(definition.id), None);
    let mut root_record = GemRecord::new(round(3.));
    root_record.gem_id = GemId(root.id);
    let root_link = PlacementLink::new(root_record.gem_id, PlacementSource::Curve { id: source_id }, 0., 0., 1, 0.1, 0.).unwrap();
    root.extensions.insert(GEM_EXTENSION_SLOT.into(), root_record.as_extension().unwrap());
    root.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.into(), root_link.to_extension().unwrap());
    let root_id = root.id;
    let mut document = Document::new("instance links");
    document.definitions.insert(definition.id, definition);
    for entity in [root, source] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[root_id]).unwrap();
    controller.submit("_GemLinks").unwrap();
    let report = controller.gem_edits_report_text().unwrap();
    assert!(report.contains("definition member") && report.contains("source geometry revision matches"), "{report}");
    assert_eq!(report.matches("recorded ACTIVE").count(), 2, "{report}");
}

#[test]
fn reporter_accounts_for_uniform_scale_on_plain_gem() {
    let mut gem = gem_entity(round(4.), "scaled gem");
    gem.placement = lamynus_core::geometry::Transform::scale([2., 2., 2.]).unwrap();
    let mut controller = controller_with(vec![gem]);
    controller.dispatch(REPORTER, InvocationOrigin::Cmd).unwrap();
    let report = controller.gem_report_data().unwrap();
    assert_eq!(report.total_count, 1);
    assert!((report.rows[0].width_mm - 8.).abs() < 1e-8);
}

#[test]
fn the_reporter_uses_the_material_density_instead_of_one_diamond_basis() {
    let mut controller = controller_with(vec![
        gem_entity_with_material(round(6.0), "Diamond", "diamond"),
        gem_entity_with_material(round(6.0), "Ruby", "ruby"),
    ]);
    controller.select_objects(&ids(&controller)).expect("select");
    controller
        .dispatch(REPORTER, InvocationOrigin::Cmd)
        .expect("reporter");
    let report = controller.gem_report_data().expect("typed report");
    assert_eq!(report.rows.len(), 2, "materials never merge into one row");
    let ruby = report
        .rows
        .iter()
        .find(|row| row.material == "ruby")
        .expect("ruby row");
    let diamond = report
        .rows
        .iter()
        .find(|row| row.material == "diamond")
        .expect("diamond row");
    assert!((ruby.density_g_cm3 - 4.00).abs() < 1.0e-12);
    assert!(ruby.carat > diamond.carat * 1.1, "corundum outweighs diamond");
    assert_eq!(report.assumed_density, 0);
    let text = controller.gem_edits_report_text().expect("report");
    assert!(text.contains("ruby"));
    assert!(text.contains("4.00 g/cm³"));
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn an_edit_keeps_the_placement_link_and_the_attribute_history_shows_it() {
    let line = Entity::new(
        "rail",
        Geometry::Curve(Curve::Line {
            start: [0.0, 0.0, 0.0],
            end: [30.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let line_id = line.id;
    let mut controller = controller_with(vec![line]);
    controller.select_objects(&[line_id]).expect("select line");
    controller
        .dispatch(ON_CURVE, InvocationOrigin::Cmd)
        .expect("gem on curve");
    controller.submit("Start=2").expect("start");
    controller.submit("End=28").expect("end");
    controller.submit("Spacing=6").expect("spacing");
    controller.submit("").expect("apply");
    let gem = ids(&controller)
        .into_iter()
        .find(|id| gem_record(&controller.document().entities[id]).is_some())
        .expect("a placed gem");
    let before = PlacementLink::from_extension(
        controller.document().entities[&gem]
            .extensions
            .get(GEM_PLACEMENT_EXTENSION_SLOT)
            .expect("a placement link"),
    )
    .expect("readable link");
    let gem_id = record(&controller, gem).gem_id;

    controller.select_objects(&[gem]).expect("select gem");
    controller
        .dispatch(CONTROL, InvocationOrigin::Cmd)
        .expect("control");
    controller.submit("Size=4").expect("size");
    controller.submit("").expect("apply");

    let after = PlacementLink::from_extension(
        controller.document().entities[&gem]
            .extensions
            .get(GEM_PLACEMENT_EXTENSION_SLOT)
            .expect("the link survives the edit"),
    )
    .expect("readable link");
    assert_eq!(after.source.tag(), before.source.tag());
    assert_eq!(after.source.object(), before.source.object());
    assert_eq!(record(&controller, gem).gem_id, gem_id);
    assert_eq!(record(&controller, gem).spec.length_mm, 4.0);

    controller
        .dispatch(HISTORY, InvocationOrigin::Cmd)
        .expect("history");
    let text = controller.gem_edits_report_text().expect("history report");
    assert!(text.contains("link curve"), "history names the live link: {text}");
    controller.submit("").expect("close");
}

#[test]
fn the_palette_icon_and_the_typed_command_reach_the_same_service() {
    let mut controller = controller_with(gems(&[6.0]));
    controller.select_objects(&ids(&controller)).expect("select");
    controller
        .dispatch("gvGemControl", InvocationOrigin::Cmd)
        .expect("typed gem control");
    assert!(controller.gem_edits_session().is_some());
    controller.submit("Shape=Oval").expect("shape");
    controller.submit("").expect("apply");
    assert_eq!(record(&controller, ids(&controller)[0]).spec.shape, GemShape::Oval);
}

#[test]
fn gem_history_panel_renders_report_and_closes_without_mutating_document() {
    use eframe::egui;
    use lamynus_app::{tool_panel::ToolPanel, ui::MatrixApp};
    let gem = gem_entity(round(2.), "history gem");
    let id = gem.id;
    let mut document = Document::with_template_tolerance("history panel");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    let before = app.controller.document().entities.clone();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    assert_eq!(ToolPanel::from_key("lamynus-gem-attribute-history"), Some(ToolPanel::GemHistory));
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 800.))), focused: true, ..Default::default() };
    let mut first = ctx.run_ui(input(), |ui| app.show(ui));
    first.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    let text: Vec<_> = output.shapes.iter().filter_map(|item| match &item.shape {
        egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
        _ => None,
    }).collect();
    assert!(text.iter().any(|line| line.contains("Gem Attribute History")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("no placement link")), "{text:?}");
    output.textures_delta.clear();
    app.controller.submit("").unwrap();
    assert!(app.controller.gem_edits_session().is_none());
    assert_eq!(app.controller.document().entities, before);
}

#[test]
fn gem_history_reports_recorded_recipe_and_its_sources() {
    use lamynus_app::session::gem_edits::GemControlGuide;
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis, GEM_CONTROL_HISTORY_COMMAND};
    let gem = gem_entity(round(4.), "gem");
    let guide = Entity::new("guide", Geometry::Point([5., 1., 0.]), None);
    let (gem_id, guide_id) = (gem.id, guide.id);
    let mut document = Document::with_template_tolerance("history report");
    for entity in [gem, guide] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    controller.submit("").unwrap();
    let owner = controller.document().history.owner(gem_id).unwrap();
    let before = controller.document().clone();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.preview_count(), 1);
    assert!(session.lines.iter().any(|line| line.contains("History output")
        && line.contains(GEM_CONTROL_HISTORY_COMMAND) && line.contains(&owner.to_string()) && line.contains("Clean")));
    assert!(session.lines.iter().any(|line| line.contains(&guide_id.to_string()) && line.contains("current")));
    controller.submit("").unwrap();
    assert_eq!(controller.document(), &before);
}

#[test]
fn history_lists_only_settings_bound_to_the_gem_and_groups_one_feature() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, HISTORY};
    use lamynus_app::session::head_commands::{BezelPayload, HeadPayload};
    use lamynus_core::model::{SETTINGS_BEZEL_SLOT, SETTINGS_HEAD_SLOT};
    use lamynus_core::settings::bezel::BezelParams;
    use lamynus_core::settings::head::{HeadLevel, HeadParams};
    let gem = gem_entity(round(2.), "gem");
    let id = gem.id;
    let gem_id = gem_record(&gem).unwrap().gem_id;
    let source = format!("gem:{}", gem_id.object());
    let mut bodies = Vec::new();
    for name in ["bezel", "rail"] {
        let mut body = Entity::new(name, Geometry::Point([0.,0.,0.]), None);
        body.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("bezel-feature", &source, &BezelParams::default()).extension().unwrap());
        bodies.push(body);
    }
    let mut other = Entity::new("other head", Geometry::Point([0.,0.,0.]), None);
    other.extensions.insert(SETTINGS_HEAD_SLOT.into(), HeadPayload::new("other-feature", "gem:other", &HeadParams::basket(4), HeadLevel::Overall).extension().unwrap());
    bodies.push(other);
    bodies.push(gem);
    let mut controller = controller_with(bodies);
    let styles = linked_setting_styles(&controller, gem_id).unwrap();
    assert_eq!(styles.len(), 1);
    assert_eq!(styles[0].kind, "Bezel");
    assert_eq!(styles[0].feature_id, "bezel-feature");
    assert_eq!(styles[0].objects.len(), 2);
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(HISTORY, InvocationOrigin::Cmd).unwrap();
    let history = controller.gem_edits_report_text().unwrap();
    assert!(history.contains("Bezel · bezel-feature · 2 object(s)"), "{history}");
    assert!(!history.contains("other-feature"));
}

#[test]
fn match_attributes_rebuilds_a_linked_bezel_on_the_target_and_undoes() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::head_commands::BezelPayload;
    use lamynus_core::model::SETTINGS_BEZEL_SLOT;
    use lamynus_core::settings::bezel::BezelParams;
    let mut target = gem_entity(round(3.), "target");
    target.placement = lamynus_core::geometry::Transform::translation([10.,0.,0.]);
    let source = gem_entity(round(4.), "source");
    let target_id = target.id;
    let target_record = gem_record(&target).unwrap();
    let source_id = source.id;
    let source_record = gem_record(&source).unwrap();
    let mut params = BezelParams::default();
    params.boolean = false;
    let mut original_bezel = Entity::new("source bezel", Geometry::Point([0.,0.,0.]), None);
    let bezel_id = original_bezel.id;
    let payload = BezelPayload::new("source-bezel", &format!("gem:{}", source_record.gem_id.object()), &params);
    original_bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), payload.extension().unwrap());
    let mut controller = controller_with(vec![target, source, original_bezel]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    assert_eq!(controller.document().entities, before);
    controller.submit("").unwrap();
    assert_eq!(record(&controller, target_id), target_record);
    let matched = linked_setting_styles(&controller, target_record.gem_id).unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].kind, "Bezel");
    let result = &controller.document().entities[&matched[0].objects[0]];
    let rebuilt = BezelPayload::from_extension(result.extension(SETTINGS_BEZEL_SLOT).unwrap()).unwrap();
    assert_eq!(rebuilt.params, params);
    assert!(matches!(result.geometry, Geometry::Mesh(_)));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    controller.delete_objects(&[bezel_id]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(linked_setting_styles(&controller, target_record.gem_id).unwrap().is_empty());
}

#[test]
fn native_lamynuss_saves_and_rebuilds_a_linked_bezel() {
    use lamynus_app::session::{gem_edits::linked_setting_styles, head_commands::BezelPayload};
    use lamynus_core::{model::SETTINGS_BEZEL_SLOT, settings::bezel::BezelParams};
    let path = style_file("native-bezel").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let source = gem_entity(round(4.), "source");
    let mut target = gem_entity(round(3.), "target");
    target.placement = lamynus_core::geometry::Transform::translation([10., 0., 0.]);
    let (source_id, target_id) = (source.id, target.id);
    let source_record = gem_record(&source).unwrap();
    let target_record = gem_record(&target).unwrap();
    let mut params = BezelParams::default();
    params.boolean = false;
    params.height_mm = 1.35;
    let mut bezel = Entity::new("source bezel", Geometry::Point([0., 0., 0.]), None);
    bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("bezel-style-source",
        &format!("gem:{}", source_record.gem_id.object()), &params).extension().unwrap());
    let mut controller = controller_with(vec![source, target, bezel]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Lamynus Bezel").unwrap();
    controller.submit("Feature=Attributes").unwrap();
    controller.submit("Feature=Bezel").unwrap();
    assert!(!path.exists());
    controller.submit("").unwrap();
    assert!(path.is_file());
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Lamynus Bezel Copy").unwrap();
    controller.submit("").unwrap();
    let store = lamynus_core::gem_edits::GemStyleStore::load_or_empty(&path).unwrap();
    assert!(store.get("Lamynus Bezel").is_some() && store.get("Lamynus Bezel Copy").is_some());

    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    controller.submit("Name=Lamynus Bezel").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    assert_eq!(controller.document().entities, before);
    controller.submit("").unwrap();
    assert_eq!(record(&controller, target_id), target_record);
    let styles = linked_setting_styles(&controller, target_record.gem_id).unwrap();
    assert_eq!(styles.len(), 1);
    let result = &controller.document().entities[&styles[0].objects[0]];
    assert_eq!(BezelPayload::from_extension(result.extension(SETTINGS_BEZEL_SLOT).unwrap()).unwrap().params, params);
    assert!(matches!(result.geometry, Geometry::Mesh(_)));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    controller.submit("Name=Lamynus Bezel").unwrap();
    controller.numeric_move([0., 0., 1.]).unwrap();
    let changed = controller.document().entities.clone();
    assert!(controller.submit("").is_err(), "stale style preview must not commit");
    assert_eq!(controller.document().entities, changed);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn native_lamynuss_saves_and_rebuilds_scallop_and_head() {
    use lamynus_app::session::{gem_edits::linked_setting_styles, head_commands::{ScallopPayload, HeadPayload}};
    use lamynus_core::{model::{SETTINGS_SCALLOP_SLOT, SETTINGS_HEAD_SLOT}, settings::{bezel::ScallopParams, head::{HeadParams, HeadLevel}}};
    let path = style_file("native-settings").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let source = gem_entity(round(4.), "source");
    let target = gem_entity(round(3.), "target");
    let (source_id, target_id) = (source.id, target.id);
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let target_gem = gem_record(&target).unwrap().gem_id;
    let mut scallop_params = ScallopParams::default(); scallop_params.count = 3;
    let head_params = HeadParams::basket(4);
    let mut scallop = Entity::new("scallop", Geometry::Point([0.; 3]), None);
    scallop.extensions.insert(SETTINGS_SCALLOP_SLOT.into(), ScallopPayload::new("source-scallop", &source_gem, &scallop_params).extension().unwrap());
    let mut head = Entity::new("head", Geometry::Point([0.; 3]), None);
    head.extensions.insert(SETTINGS_HEAD_SLOT.into(), HeadPayload::new("source-head", &source_gem, &head_params, HeadLevel::Overall).extension().unwrap());
    let mut controller = controller_with(vec![source, target, scallop, head]);
    let before = controller.document().entities.clone();
    for feature in ["Scallop", "Head"] {
        controller.select_objects(&[source_id]).unwrap();
        controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.submit(&format!("File={}", path.display())).unwrap();
        controller.submit(&format!("Name={feature}")).unwrap();
        controller.submit(&format!("Feature={feature}")).unwrap();
        controller.submit("").unwrap();
        assert_eq!(controller.document().entities, before);
    }
    for feature in ["Scallop", "Head"] {
        controller.select_objects(&[target_id]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_inspect_matrix_style(path.clone()).unwrap();
        controller.submit(&format!("Name={feature}")).unwrap();
        assert!(controller.gem_edits_session().unwrap().preview_count() > 0);
        assert_eq!(controller.document().entities, before);
        controller.submit("").unwrap();
        let styles = linked_setting_styles(&controller, target_gem).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].kind, feature);
        let body = &controller.document().entities[&styles[0].objects[0]];
        if feature == "Scallop" {
            assert_eq!(ScallopPayload::from_extension(body.extension(SETTINGS_SCALLOP_SLOT).unwrap()).unwrap().params, scallop_params);
            assert_eq!(styles[0].objects.len(), 3);
        } else {
            assert_eq!(HeadPayload::from_extension(body.extension(SETTINGS_HEAD_SLOT).unwrap()).unwrap().params, head_params);
        }
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn native_lamynuss_head_seats_rebuild_on_rotated_target_and_undo() {
    use lamynus_app::session::head_commands::HeadPayload;
    use lamynus_core::{model::{SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT}, settings::head::{HeadParams, HeadLevel, SeatParams}};
    let path = style_file("native-head-seats").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let source = gem_entity(round(6.), "source");
    let mut target = gem_entity(round(6.), "target");
    target.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,10.],[1.,0.,0.,5.],[0.,0.,1.,2.],[0.,0.,0.,1.]]);
    let (source_id, target_id) = (source.id, target.id);
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let mut body = Entity::new("source head", Geometry::Point([0.;3]), None);
    let mut payload = HeadPayload::new("head-seats", &source_gem, &HeadParams::basket(4), HeadLevel::Overall);
    payload.seat_count = 4;
    payload.seat_params = Some(SeatParams { depth_mm: 0.25, ..SeatParams::default() });
    body.extensions.insert(SETTINGS_HEAD_SLOT.into(), payload.extension().unwrap());
    let mut controller = controller_with(vec![source, target, body]);
    let before = controller.document().entities[&target_id].clone();
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Head Seats").unwrap();
    controller.submit("Feature=Head").unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    controller.submit("Name=Head Seats").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().setting_seat_edits.len(), 1);
    controller.submit("").unwrap();
    let after = &controller.document().entities[&target_id];
    assert_eq!(after.placement, before.placement);
    assert_ne!(after.geometry, before.geometry);
    let seat = HeadPayload::from_extension(after.extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
    assert_eq!(seat.seat_params, payload.seat_params);
    assert_eq!(seat.seat_count, 4);
    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let changed = controller.document().entities.clone();
    assert!(controller.submit("Name=Head Seats").is_err());
    assert_eq!(controller.document().entities, changed);
    controller.submit("Cancel").unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&target_id].geometry, before.geometry);
    assert!(controller.document().entities[&target_id].extension(SETTINGS_HEAD_SEAT_SLOT).is_none());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn authored_gem_presets_can_be_chosen_before_or_after_target() {
    use lamynus_core::geometry::Transform;
    use lamynus_core::gem::GemCut;
    for (name, shape, length, width) in [
        ("Lamynus Round 2.4", GemShape::Round, 2.4, 2.4),
        ("Lamynus Oval 3 x 2", GemShape::Oval, 3.0, 2.0),
        ("Lamynus Emerald 4 x 3", GemShape::Emerald, 4.0, 3.0),
        ("Lamynus Pear 4 x 3", GemShape::Pear, 4.0, 3.0),
        ("Lamynus Marquise 4 x 2", GemShape::Marquise, 4.0, 2.0),
        ("Lamynus Heart 3 x 3", GemShape::Heart, 3.0, 3.0),
    ] {
        for pick_first in [false, true] {
            let simple = GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Simple, 4., 4., 2.6).unwrap();
            let mut target = gem_entity(simple, "target");
            let mut ruby = gem_record(&target).unwrap();
            ruby.material = "ruby".to_owned();
            ruby.color = [190, 30, 45, 255];
            target.extensions.insert(GEM_EXTENSION_SLOT.into(), ruby.as_extension().unwrap());
            target.placement = Transform::translation([5., 2., 1.]);
            let id = target.id;
            let original_id = gem_record(&target).unwrap().gem_id;
            let mut controller = controller_with(vec![target]);
            let before = controller.document().entities.clone();
            if pick_first { controller.select_objects(&[id]).unwrap(); }
            controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
            controller.gem_load_builtin_setting(name).unwrap();
            if !pick_first { controller.gem_style_pick_gem(id).unwrap(); }
            let session = controller.gem_edits_session().unwrap();
            assert_eq!(session.attribute_previews.len(), 1);
            assert_eq!(controller.document().entities, before);
            controller.submit("").unwrap();
            let result = &controller.document().entities[&id];
            let record = gem_record(result).unwrap();
            assert_eq!(record.gem_id, original_id);
            assert_eq!(record.spec.shape, shape);
            assert_eq!(record.spec.cut, GemCut::Diamond);
            assert_eq!(record.spec.facet_count, GemCut::Diamond.default_facet_count());
            assert!((record.spec.girdle_mm - 0.06).abs() < 1e-9);
            assert!((record.spec.crown_angle_deg - 34.5).abs() < 1e-9);
            assert_eq!(record.color, [180, 180, 180, 255]);
            assert!((record.spec.length_mm - length).abs() < 1e-9);
            assert!((record.spec.width_mm - width).abs() < 1e-9);
            assert_eq!(result.placement, Transform::translation([5., 2., 1.]));
            controller.undo().unwrap();
            assert_eq!(controller.document().entities, before);
        }
    }
}

#[test]
fn authored_round_bezel_preset_previews_applies_and_undoes() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    let target = gem_entity(round(4.), "target");
    let id = target.id;
    let gem = gem_record(&target).unwrap().gem_id;
    let mut controller = controller_with(vec![target]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_bezel().unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    assert_eq!(controller.document().entities, before);
    controller.submit("").unwrap();
    assert_eq!(linked_setting_styles(&controller, gem).unwrap()[0].kind, "Bezel");
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);

    let oval = gem_entity(GemSpec::oval(4., 3., 1.8).unwrap(), "oval");
    let oval_id = oval.id;
    let mut controller = controller_with(vec![oval]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[oval_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_load_builtin_bezel().is_err());
    assert_eq!(controller.document().entities, before);
}

#[test]
fn authored_setting_presets_preview_apply_and_undo() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    for (name, kind) in [("Lamynus Round Scallop", "Scallop"), ("Lamynus Round Head", "Head"), ("Lamynus Round Prong", "Prong")] {
        let target = gem_entity(round(4.), "target");
        let id = target.id;
        let gem = gem_record(&target).unwrap().gem_id;
        let mut controller = controller_with(vec![target]);
        let before = controller.document().entities.clone();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_load_builtin_setting(name).unwrap();
        assert!(controller.gem_edits_session().unwrap().preview_count() > 0);
        assert_eq!(controller.document().entities, before);
        controller.submit("").unwrap();
        let styles = linked_setting_styles(&controller, gem).unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].kind, kind);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn authored_oval_setting_presets_preview_apply_and_undo() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    for (name, kind) in [("Lamynus Oval Bezel", "Bezel"), ("Lamynus Oval Scallop", "Scallop"), ("Lamynus Oval Head", "Head")] {
        let target = gem_entity(GemSpec::oval(6., 4., 2.5).unwrap(), "oval target");
        let id = target.id;
        let gem = gem_record(&target).unwrap().gem_id;
        let mut controller = controller_with(vec![target]);
        let before = controller.document().entities.clone();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        controller.gem_load_builtin_setting(name).unwrap();
        let staged = controller.gem_edits_session().unwrap().setting_plans.clone();
        assert!(!staged.is_empty());
        assert_eq!(controller.document().entities, before);
        controller.submit("").unwrap();
        assert_eq!(linked_setting_styles(&controller, gem).unwrap()[0].kind, kind);
        assert!(staged.iter().all(|entity| controller.document().entities[&entity.id].geometry == entity.geometry));
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
}

#[test]
fn choosing_another_lamynuss_clears_the_previous_setting_preview() {
    use lamynus_core::gem_edits::{GemStyle, GemStyleStore};
    let path = style_file("switch-store").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let target = gem_entity(round(4.), "target");
    let id = target.id;
    let record = gem_record(&target).unwrap();
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Other", &record)).unwrap();
    store.save_to(&path).unwrap();
    let mut controller = controller_with(vec![target]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_bezel().unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 0);
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    controller.submit("Name=Other").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn match_without_linked_settings_does_not_replace_the_target_gem() {
    let mut controller = controller_with(gems(&[3., 5.]));
    let selection = ids(&controller);
    let before = controller.document().entities.clone();
    controller.select_objects(&selection).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 0);
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
}

#[test]
fn match_style_picker_selects_scallop_and_leaves_other_features_untouched() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::head_commands::{BezelPayload, ScallopPayload};
    use lamynus_core::model::{SETTINGS_BEZEL_SLOT, SETTINGS_SCALLOP_SLOT};
    use lamynus_core::settings::bezel::{BezelParams, ScallopParams};
    let target = gem_entity(round(3.), "target");
    let source = gem_entity(round(4.), "source");
    let (target_id, source_id) = (target.id, source.id);
    let target_gem = gem_record(&target).unwrap().gem_id;
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let mut bezel = Entity::new("source bezel", Geometry::Point([0.;3]), None);
    let mut bezel_params = BezelParams::default(); bezel_params.boolean = false;
    bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("bezel", &source_gem, &bezel_params).extension().unwrap());
    let mut scallop = Entity::new("source scallop", Geometry::Point([0.;3]), None);
    let mut params = ScallopParams::default(); params.count = 3;
    scallop.extensions.insert(SETTINGS_SCALLOP_SLOT.into(), ScallopPayload::new("scallop", &source_gem, &params).extension().unwrap());
    let mut controller = controller_with(vec![source, target, bezel, scallop]);
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let options = controller.gem_edits_session().unwrap().setting_choices.clone();
    assert_eq!(options.len(), 2);
    let bezel_key = options.iter().find(|style| style.kind == "Bezel").unwrap().key();
    controller.gem_match_select_style(&bezel_key, false).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 3);
    controller.submit("").unwrap();
    let result = linked_setting_styles(&controller, target_gem).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].kind, "Scallop");
    assert_eq!(result[0].objects.len(), 3);
    for id in &result[0].objects {
        let entity = &controller.document().entities[id];
        assert_eq!(ScallopPayload::from_extension(entity.extension(SETTINGS_SCALLOP_SLOT).unwrap()).unwrap().params, params);
    }
    controller.undo().unwrap();
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
}

#[test]
fn match_can_pick_targets_then_source_after_opening_and_undo() {
    use lamynus_app::session::gem_edits::{GemMatchStage, linked_setting_styles};
    use lamynus_app::session::head_commands::BezelPayload;
    use lamynus_core::model::SETTINGS_BEZEL_SLOT;
    use lamynus_core::settings::bezel::BezelParams;
    let target = gem_entity(round(3.), "target");
    let source = gem_entity(round(4.), "source");
    let (target_id, source_id) = (target.id, source.id);
    let target_gem = gem_record(&target).unwrap().gem_id;
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let mut bezel = Entity::new("source bezel", Geometry::Point([0.;3]), None);
    let mut params = BezelParams::default(); params.boolean = false;
    bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("bezel", &source_gem, &params).extension().unwrap());
    let mut controller = controller_with(vec![source, target, bezel]);
    controller.dispatch(MATCH, InvocationOrigin::Menu).unwrap();
    assert!(controller.gem_match_needs_pick());
    assert_eq!(controller.gem_edits_session().unwrap().match_stage, GemMatchStage::Targets);
    assert!(controller.submit("").is_err());
    controller.gem_match_pick_gem(target_id).unwrap();
    controller.gem_match_pick_gem(target_id).unwrap();
    assert!(controller.gem_edits_session().unwrap().targets.is_empty());
    controller.gem_match_pick_gem(target_id).unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().match_stage, GemMatchStage::Source);
    assert!(controller.gem_match_pick_gem(target_id).is_err());
    controller.gem_match_pick_gem(source_id).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().match_stage, GemMatchStage::Styles);
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    assert_eq!(linked_setting_styles(&controller, target_gem).unwrap().len(), 1);
    controller.undo().unwrap();
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
}

#[test]
fn match_rebuilds_head_without_seats_and_disables_unreplayable_seats() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::head_commands::HeadPayload;
    use lamynus_core::model::SETTINGS_HEAD_SLOT;
    use lamynus_core::settings::head::{HeadLevel, HeadParams};
    let target = gem_entity(round(6.), "target");
    let source = gem_entity(round(6.), "source");
    let (target_id, source_id) = (target.id, source.id);
    let target_gem = gem_record(&target).unwrap().gem_id;
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let params = HeadParams::basket(4);
    let mut plain = Entity::new("source head", Geometry::Point([0.;3]), None);
    plain.extensions.insert(SETTINGS_HEAD_SLOT.into(), HeadPayload::new("plain-head", &source_gem, &params, HeadLevel::Overall).extension().unwrap());
    let mut seated = Entity::new("source seated head", Geometry::Point([0.;3]), None);
    let mut seated_payload = HeadPayload::new("seated-head", &source_gem, &params, HeadLevel::Overall);
    seated_payload.seat_count = 4;
    seated.extensions.insert(SETTINGS_HEAD_SLOT.into(), seated_payload.extension().unwrap());
    let mut controller = controller_with(vec![source, target, plain, seated]);
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let choices = &controller.gem_edits_session().unwrap().setting_choices;
    assert!(choices.iter().find(|item| item.feature_id == "plain-head").unwrap().supported());
    assert!(!choices.iter().find(|item| item.feature_id == "seated-head").unwrap().supported());
    assert!(controller.gem_edits_session().unwrap().preview_count() >= 4);
    controller.submit("").unwrap();
    let result = linked_setting_styles(&controller, target_gem).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].kind, "Head");
    let payload = HeadPayload::from_extension(controller.document().entities[&result[0].objects[0]].extension(SETTINGS_HEAD_SLOT).unwrap()).unwrap();
    assert_eq!(payload.params, params);
    assert_eq!(payload.seat_count, 0);
    controller.undo().unwrap();
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
}

#[test]
fn match_head_replays_recorded_seats_on_a_transformed_target_and_undoes() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::head_commands::HeadPayload;
    use lamynus_core::model::{SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT};
    use lamynus_core::settings::head::{HeadLevel, HeadParams, SeatParams};
    let mut target = gem_entity(round(6.), "target");
    target.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,10.],[1.,0.,0.,5.],[0.,0.,1.,2.],[0.,0.,0.,1.]]);
    let source = gem_entity(round(6.), "source");
    let (target_id, source_id) = (target.id, source.id);
    let target_gem = gem_record(&target).unwrap().gem_id;
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let mut body = Entity::new("source head", Geometry::Point([0.;3]), None);
    let mut payload = HeadPayload::new("head-with-seats", &source_gem, &HeadParams::basket(4), HeadLevel::Overall);
    payload.seat_count = 4;
    payload.seat_params = Some(SeatParams { depth_mm: 0.25, ..SeatParams::default() });
    body.extensions.insert(SETTINGS_HEAD_SLOT.into(), payload.extension().unwrap());
    let mut controller = controller_with(vec![source, target, body]);
    let before = controller.document().entities[&target_id].clone();
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().setting_seat_edits.len(), 1);
    controller.submit("").unwrap();
    let after = &controller.document().entities[&target_id];
    assert_eq!(after.placement, before.placement);
    assert_ne!(after.geometry, before.geometry);
    let seat = HeadPayload::from_extension(after.extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
    assert_eq!(seat.seat_params, payload.seat_params);
    assert_eq!(seat.seat_count, 4);
    assert!(seat.seat_cut_removed_mm3 > 0.);
    assert_eq!(linked_setting_styles(&controller, target_gem).unwrap().len(), 1);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&target_id].geometry, before.geometry);
    assert!(controller.document().entities[&target_id].extension(SETTINGS_HEAD_SEAT_SLOT).is_none());
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
}

#[test]
fn match_head_does_not_overwrite_existing_seat_history() {
    use lamynus_app::session::head_commands::HeadPayload;
    use lamynus_core::model::{SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT};
    use lamynus_core::settings::head::{HeadLevel, HeadParams, SeatParams};
    let mut target = gem_entity(round(6.), "target");
    let source = gem_entity(round(6.), "source");
    let (target_id, source_id) = (target.id, source.id);
    let mut previous = HeadPayload::new("existing", "gem:previous", &HeadParams::basket(4), HeadLevel::Overall);
    previous.seat_count = 4;
    target.extensions.insert(SETTINGS_HEAD_SEAT_SLOT.into(), previous.extension().unwrap());
    let mut incoming = HeadPayload::new("incoming", &format!("gem:{}", gem_record(&source).unwrap().gem_id.object()), &HeadParams::basket(4), HeadLevel::Overall);
    incoming.seat_count = 4;
    incoming.seat_params = Some(SeatParams::default());
    let mut body = Entity::new("source head", Geometry::Point([0.;3]), None);
    body.extensions.insert(SETTINGS_HEAD_SLOT.into(), incoming.extension().unwrap());
    let mut controller = controller_with(vec![source, target, body]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_edits_session().unwrap().setting_plans.is_empty());
    assert!(controller.gem_edits_session().unwrap().status.as_deref().unwrap().contains("existing seat history"));
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
}

#[test]
fn match_prongs_preserves_individual_edits_and_follows_rotated_target() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let mut source = gem_entity(round(4.), "source");
    source.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,3.],[1.,0.,0.,-2.],[0.,0.,1.,5.],[0.,0.,0.,1.]]);
    let source_placement = source.placement;
    let mut target = gem_entity(round(6.), "target");
    target.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,10.],[1.,0.,0.,10.],[0.,0.,1.,2.],[0.,0.,0.,1.]]);
    let (source_id, target_id) = (source.id, target.id);
    let source_gem = gem_record(&source).unwrap().gem_id;
    let target_gem = gem_record(&target).unwrap().gem_id;
    let row = GemRow::open(vec![GemStone::round(source_gem.to_string(), [0.;3], 4., [0.,0.,1.]).unwrap(),
        GemStone::round("other", [10.,0.,0.], 4., [0.,0.,1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default(); params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let sites: Vec<_> = prong::place_prongs(&row, &params).unwrap().into_iter()
        .filter(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).collect();
    assert_eq!(sites.len(), 4);
    let mut entities = vec![source, target];
    for (i, site) in sites.iter().enumerate() {
        let mut individual = params.clone(); if i == 0 { individual.fillet = 0.5; }
        let mut entity = Entity::new("prong", Geometry::Mesh(prong::build_prong(site, &individual).unwrap()), None);
        entity.placement = source_placement;
        entity.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("source-prongs", site, &individual).extension().unwrap());
        entities.push(entity);
    }
    let mut controller = controller_with(entities);
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 4);
    controller.submit("").unwrap();
    let styles = linked_setting_styles(&controller, target_gem).unwrap();
    assert_eq!(styles.len(), 1); assert_eq!(styles[0].objects.len(), 4);
    let mut edited = 0;
    for id in &styles[0].objects {
        let payload = ProngPayload::from_extension(controller.document().entities[id].extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
        let old = sites.iter().find(|site| site.slot == payload.site.slot).unwrap();
        assert!((payload.site.placement_radius_mm - old.placement_radius_mm - 1.).abs() < 1e-8);
        let relative = [old.frame.origin[0], old.frame.origin[1]];
        let factor = payload.site.placement_radius_mm / old.placement_radius_mm;
        assert!((payload.site.frame.origin[0] - (10. - relative[1]*factor)).abs() < 1e-8);
        assert!((payload.site.frame.origin[1] - (10. + relative[0]*factor)).abs() < 1e-8);
        assert!((payload.site.frame.origin[2] - 2.).abs() < 1e-8);
        if payload.params.fillet == 0.5 { edited += 1; }
    }
    assert_eq!(edited, 1);
    controller.undo().unwrap();
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
}

#[test]
fn match_prong_refuses_body_moved_away_from_its_gem() {
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let source = gem_entity(round(4.), "source");
    let target = gem_entity(round(4.), "target");
    let (source_id, target_id) = (source.id, target.id);
    let gem = gem_record(&source).unwrap().gem_id;
    let row = GemRow::open(vec![GemStone::round(gem.to_string(), [0.;3], 4., [0.,0.,1.]).unwrap(),
        GemStone::round("other", [10.,0.,0.], 4., [0.,0.,1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default(); params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let site = prong::place_prongs(&row, &params).unwrap().into_iter()
        .find(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).unwrap();
    let mut body = Entity::new("prong", Geometry::Mesh(prong::build_prong(&site, &params).unwrap()), None);
    body.placement = lamynus_core::geometry::Transform::translation([1., 0., 0.]);
    body.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("prong", &site, &params).extension().unwrap());
    let mut controller = controller_with(vec![source, target, body]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.setting_plans.is_empty());
    assert!(session.status.as_deref().unwrap().contains("prong anchor"));
    assert_eq!(controller.document().entities, before);
}

#[test]
fn native_lamynuss_prongs_preserve_individual_edits_on_rotated_target() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let path = style_file("native-prongs").with_extension("lamstyle");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let mut source = gem_entity(round(4.), "source");
    source.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,3.],[1.,0.,0.,-2.],[0.,0.,1.,5.],[0.,0.,0.,1.]]);
    let source_placement = source.placement;
    let mut target = gem_entity(round(6.), "target");
    target.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,10.],[1.,0.,0.,10.],[0.,0.,1.,2.],[0.,0.,0.,1.]]);
    let (source_id, target_id) = (source.id, target.id);
    let source_gem = gem_record(&source).unwrap().gem_id;
    let target_gem = gem_record(&target).unwrap().gem_id;
    let row = GemRow::open(vec![GemStone::round(source_gem.to_string(), [0.;3], 4., [0.,0.,1.]).unwrap(),
        GemStone::round("other", [10.,0.,0.], 4., [0.,0.,1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default(); params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let sites: Vec<_> = prong::place_prongs(&row, &params).unwrap().into_iter()
        .filter(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).collect();
    assert_eq!(sites.len(), 4);
    let mut entities = vec![source, target];
    for (i, site) in sites.iter().enumerate() {
        let mut individual = params.clone(); if i == 0 { individual.fillet = 0.5; }
        let mut entity = Entity::new("prong", Geometry::Mesh(prong::build_prong(site, &individual).unwrap()), None);
        entity.placement = source_placement;
        entity.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("source-prongs", site, &individual).extension().unwrap());
        entities.push(entity);
    }
    let mut controller = controller_with(entities);
    let before = controller.document().entities.clone();
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Prong").unwrap();
    controller.submit("Feature=Prong").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities, before);
    controller.select_objects(&[target_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    controller.submit("Name=Prong").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 4);
    controller.submit("").unwrap();
    let styles = linked_setting_styles(&controller, target_gem).unwrap();
    assert_eq!(styles.len(), 1); assert_eq!(styles[0].objects.len(), 4);
    let mut edited = 0;
    for id in &styles[0].objects {
        let payload = ProngPayload::from_extension(controller.document().entities[id].extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
        let old = sites.iter().find(|site| site.slot == payload.site.slot).unwrap();
        assert!((payload.site.placement_radius_mm - old.placement_radius_mm - 1.).abs() < 1e-8);
        let relative = [old.frame.origin[0], old.frame.origin[1]];
        let factor = payload.site.placement_radius_mm / old.placement_radius_mm;
        assert!((payload.site.frame.origin[0] - (10. - relative[1]*factor)).abs() < 1e-8);
        assert!((payload.site.frame.origin[1] - (10. + relative[0]*factor)).abs() < 1e-8);
        assert!((payload.site.frame.origin[2] - 2.).abs() < 1e-8);
        if payload.params.fillet == 0.5 { edited += 1; }
    }
    assert_eq!(edited, 1);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}


#[test]
fn match_prongs_transforms_identical_fancy_gems_and_refuses_different_sizes() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let mut spec = round(4.);
    spec.shape = GemShape::Oval;
    spec.length_mm = 6.;
    let source = gem_entity(spec.clone(), "source");
    let mut target = gem_entity(spec.clone(), "target");
    target.placement = lamynus_core::geometry::Transform([[0.,-1.,0.,10.],[1.,0.,0.,10.],[0.,0.,1.,2.],[0.,0.,0.,1.]]);
    let mut different = spec;
    different.length_mm = 7.;
    let other = gem_entity(different, "different size");
    let (source_id, target_id, other_id) = (source.id, target.id, other.id);
    let source_gem = gem_record(&source).unwrap().gem_id;
    let target_gem = gem_record(&target).unwrap().gem_id;
    let row = GemRow::open(vec![GemStone::round(source_gem.to_string(), [0.;3], 4., [0.,0.,1.]).unwrap(),
        GemStone::round("other", [10.,0.,0.], 4., [0.,0.,1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default(); params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let sites: Vec<_> = prong::place_prongs(&row, &params).unwrap().into_iter()
        .filter(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).collect();
    let mut entities = vec![source, target, other];
    for site in &sites {
        let mut entity = Entity::new("prong", Geometry::Mesh(prong::build_prong(site, &params).unwrap()), None);
        entity.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("oval-prongs", site, &params).extension().unwrap());
        entities.push(entity);
    }
    let mut controller = controller_with(entities);
    assert!(linked_setting_styles(&controller, source_gem).unwrap()[0].can_apply);
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), sites.len());
    controller.submit("").unwrap();
    let styles = linked_setting_styles(&controller, target_gem).unwrap();
    for id in &styles[0].objects {
        let payload = ProngPayload::from_extension(controller.document().entities[id].extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
        let old = sites.iter().find(|site| site.slot == payload.site.slot).unwrap();
        assert!((payload.site.frame.origin[0] - (10. - old.frame.origin[1])).abs() < 1e-8);
        assert!((payload.site.frame.origin[1] - (10. + old.frame.origin[0])).abs() < 1e-8);
        assert!((payload.site.frame.origin[2] - 2.).abs() < 1e-8);
    }
    controller.undo().unwrap();
    assert!(linked_setting_styles(&controller, target_gem).unwrap().is_empty());
    controller.select_objects(&[other_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 0);
    assert!(controller.submit("").is_err());
}

#[test]
fn matrix_style_profile_thumbnail_preserves_xz_curve_shape() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let mut curve = vec![0x10];
    for value in [3_u32, 1, 3, 3, 0, 0] { curve.extend_from_slice(&value.to_le_bytes()); }
    curve.extend_from_slice(&[0; 48]);
    curve.extend_from_slice(&4_u32.to_le_bytes());
    for knot in [0.0_f64, 0., 1., 1.] { curve.extend_from_slice(&knot.to_le_bytes()); }
    curve.extend_from_slice(&3_u32.to_le_bytes());
    let w = std::f64::consts::FRAC_1_SQRT_2;
    for point in [[1., 0., 0., 1.], [w, 0., w, w], [0., 0., 1., 1.]] {
        for value in point { curve.extend_from_slice(&value.to_le_bytes()); }
    }
    let mut other_curve = curve.clone();
    other_curve[113..121].copy_from_slice(&(-1.0_f64).to_le_bytes());
    other_curve[145..153].copy_from_slice(&(-w).to_le_bytes());
    let style = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "Profile".into(), value_type: 15, value: curve },
        StyleEntry { name: "OtherProfile".into(), value_type: 15, value: other_curve },
    ] }.write(&Limits::default()).unwrap();
    let path = style_file("xz-profile").with_extension("mss");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &style).unwrap();
    let gem = gem_entity(round(3.), "target");
    let id = gem.id;
    let mut document = Document::with_template_tolerance("style profile");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let profiles = &app.controller.gem_edits_session().unwrap().matrix_style_inspection.as_ref().unwrap().curves;
    assert_eq!(profiles.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["Profile", "OtherProfile"]);
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1500., 1000.))), focused: true, ..Default::default() };
    for _ in 0..3 {
        let mut first = ctx.run_ui(input(), |ui| app.show(ui));
        first.textures_delta.clear();
    }
    let section = SectionId::Tool(ToolPanel::GemStyle);
    assert!(app.dock_menu_section(section, DockSide::Left));
    assert!(app.float_menu_section(section, FloatRect { x: 400., y: 110., width: 420., height: 700. }));
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    let path_shape = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Path(path) if path.points.len() == 65 => Some(path), _ => None,
    }).expect("profile path shown");
    let bounds = egui::Rect::from_points(&path_shape.points);
    assert!(bounds.width() > 70. && bounds.height() > 70., "profile flattened: {bounds:?}");
    let first_points = path_shape.points.clone();
    let combo = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "Profile" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("profile selector visible");
    output.textures_delta.clear();
    let click = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    let mut press = input(); press.events = vec![egui::Event::PointerMoved(combo), click(combo, true)];
    let mut output = ctx.run_ui(press, |ui| app.show(ui)); output.textures_delta.clear();
    let mut release = input(); release.events = vec![click(combo, false)];
    let mut output = ctx.run_ui(release, |ui| app.show(ui)); output.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    let option = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.job.text == "OtherProfile" && item.clip_rect.contains(text.pos) => Some(text.pos + egui::vec2(8., 5.)),
        _ => None,
    }).expect("second profile option visible");
    output.textures_delta.clear();
    let mut press = input(); press.events = vec![egui::Event::PointerMoved(option), click(option, true)];
    let mut output = ctx.run_ui(press, |ui| app.show(ui)); output.textures_delta.clear();
    let mut release = input(); release.events = vec![click(option, false)];
    let mut output = ctx.run_ui(release, |ui| app.show(ui)); output.textures_delta.clear();
    let mut output = ctx.run_ui(input(), |ui| app.show(ui));
    assert!(output.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text == "OtherProfile")), "selected profile label");
    let second_points = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Path(path) if path.points.len() == 65 => Some(&path.points), _ => None,
    }).expect("selected profile preview");
    assert_ne!(&first_points, second_points, "selecting the other profile changes the preview");
    output.textures_delta.clear();
    assert!(app.dock_menu_section(section, DockSide::Right));
    let mut output = ctx.run_ui(input(), |ui| app.show(ui)); output.textures_delta.clear();
    assert_eq!(ctx.data(|data| data.get_temp::<usize>(egui::Id::new(("matrix-style-profile", &path)))), Some(1));
    assert_eq!(std::fs::read(&path).unwrap(), style);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn load_matrix_bezel_inspects_archive_without_applying_or_overwriting() {
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry, MatrixBezelMode};
    let mut entries = vec![
        StyleEntry { name: "StyleSheet_Bezel".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "BezelType".into(), value_type: 2, value: 1_i32.to_le_bytes().to_vec() },
        StyleEntry { name: "BezelDoBoolean".into(), value_type: 2, value: 0_i32.to_le_bytes().to_vec() },
    ];
    for (name, value) in [("BezelGemSize",6.),("BezelHeight",1.1),("BezelAngle",0.),("BezelTopThickness",0.6),
        ("BezelBaseThickness",0.75),("BezelChamfferX",0.1),("BezelChamfferZ",0.1),("BezelDomeHeight",0.),
        ("BezelSeatDepth",0.15),("BezelSeatLength",0.12),("BezelSeatAngle",15.),("BezelPlacement",0.),("BezelScale",100.)] {
        entries.push(StyleEntry { name: name.into(), value_type: 3, value: f64::to_le_bytes(value).to_vec() });
    }
    let archive = MatrixStyle { entries }.write(&Limits::default()).unwrap();
    let path = style_file("matrix-inspect").with_extension("mss");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &archive).unwrap();
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    assert!(controller.gem_inspect_matrix_style(path.with_extension("json")).is_err());
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.style_path, path);
    assert_eq!(session.matrix_bezel_preview.as_ref().unwrap().mode().unwrap(), MatrixBezelMode::UnderBezel);
    assert_eq!(session.preview_count(), 0);
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    assert_eq!(std::fs::read(&path).unwrap(), archive);
    controller.submit("Cancel").unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn incomplete_matrix_bezel_remains_inspectable_without_applying() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, tool_panel::ToolPanel, ui::MatrixApp};
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let limits = Limits::default();
    let archive = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Bezel".into(), value_type: 9, value: vec![1, 0, 0, 0, 0, 0] },
        StyleEntry { name: "BezelHeight".into(), value_type: 3, value: f64::NAN.to_le_bytes().to_vec() },
        StyleEntry { name: "BezelType".into(), value_type: 2, value: 99_i32.to_le_bytes().to_vec() },
    ] }.write(&limits).unwrap();
    let paths = [style_file("incomplete-matrix").with_extension("mss"), style_file("incomplete-converted").with_extension("lamstyle")];
    for path in &paths { std::fs::create_dir_all(path.parent().unwrap()).unwrap(); }
    std::fs::write(&paths[0], &archive).unwrap();
    std::fs::write(&paths[1], lamynus_exchange::lamynus_style::convert_matrix_style(&archive, &limits).unwrap()).unwrap();
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    for path in &paths {
        controller.gem_inspect_matrix_style(path.clone()).unwrap();
        let session = controller.gem_edits_session().unwrap();
        assert!(session.matrix_bezel_preview.is_none());
        let inspection = session.matrix_style_inspection.as_ref().unwrap();
        assert!(inspection.fields.contains(&("BezelHeight".into(), "unset / non-finite".into())));
        assert!(session.status.as_ref().unwrap().contains("incomplete or unsupported"));
        assert!(controller.submit("").is_err());
        assert_eq!(controller.document().entities, before);
    }
    let mut app = MatrixApp::new(controller.document().clone()).unwrap();
    let app_ids = ids(&app.controller);
    app.controller.select_objects(&app_ids).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(paths[0].clone()).unwrap();
    let ctx = egui::Context::default();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 900.))), focused: true, ..Default::default() };
    for _ in 0..3 { let mut output = ctx.run_ui(input(), |ui| app.show(ui)); output.textures_delta.clear(); }
    assert!(app.dock_menu_section(SectionId::Tool(ToolPanel::GemStyle), DockSide::Left));
    assert!(app.float_menu_section(SectionId::Tool(ToolPanel::GemStyle), FloatRect { x: 400., y: 50., width: 420., height: 700. }));
    let mut found = false;
    for _ in 0..4 {
        let mut output = ctx.run_ui(input(), |ui| app.show(ui));
        found |= output.shapes.iter().any(|item| matches!(&item.shape, egui::Shape::Text(text)
            if text.galley.job.text.contains("incomplete or unsupported") && item.clip_rect.contains(text.pos)));
        output.textures_delta.clear();
    }
    assert!(found, "the panel must explain why Bezel application is unavailable");
    for path in paths { std::fs::remove_file(path).unwrap(); }
}

#[test]
fn load_style_can_add_and_remove_targets_after_opening() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    let a = gem_entity(round(4.), "first");
    let mut b = gem_entity(round(4.), "second");
    b.placement = lamynus_core::geometry::Transform::translation([8., 0., 0.]);
    let (a_id, b_id) = (a.id, b.id);
    let (a_gem, b_gem) = (gem_record(&a).unwrap().gem_id, gem_record(&b).unwrap().gem_id);
    let mut controller = controller_with(vec![a, b]);
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_style_pick_gem(a_id).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 1);
    controller.gem_style_request_more_targets().unwrap();
    controller.gem_style_pick_gem(b_id).unwrap();
    assert_eq!(controller.selected_ordered(), vec![a_id, b_id]);
    assert!(controller.gem_edits_session().unwrap().setting_plans.is_empty());
    controller.gem_load_builtin_setting("Lamynus Round Scallop").unwrap();
    assert!(controller.gem_edits_session().unwrap().setting_plans.is_empty());
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    assert!(controller.gem_edits_session().unwrap().setting_plans.is_empty());
    assert!(controller.gem_edits_apply().is_err());
    controller.gem_style_pick_gem(b_id).unwrap();
    assert_eq!(controller.selected_ordered(), vec![a_id]);
    assert!(controller.gem_edits_session().unwrap().setting_plans.is_empty());
    controller.gem_style_pick_gem(b_id).unwrap();
    controller.submit("").unwrap();
    assert!(!controller.gem_style_needs_pick());
    assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 2);
    assert_eq!(controller.document().entities.len(), 2);
    controller.submit("").unwrap();
    for gem in [a_gem, b_gem] {
        assert_eq!(linked_setting_styles(&controller, gem).unwrap().len(), 1);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[test]
fn load_matrix_prong_inspects_fields_without_interpreting_them_as_bezel() {
    for (middle, end, expected) in [
        (4_i32, 2_i32, vec![45., 135., 225., 315.]),
        (2, 0, vec![90., 270.]),
        (7, 0, vec![90., 225., 315.]),
        (10, 8, vec![45., 135., 225., 315.]),
        (10, 12, vec![0., 60., 120., 180., 240., 300.]),
        (10, 13, vec![30., 90., 150., 210., 270., 330.]),
    ] {
        check_imported_prong_layout(middle, end, expected);
    }
}

fn check_imported_prong_layout(middle: i32, end: i32, expected: Vec<f64>) {
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let archive = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "ProngType".into(), value_type: 2, value: 1_i32.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngHeight".into(), value_type: 3, value: f64::NAN.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngGemSize".into(), value_type: 3, value: f64::from_bits(32).to_le_bytes().to_vec() },
        StyleEntry { name: "ProngRotate".into(), value_type: 3, value: (-10_f64).to_le_bytes().to_vec() },
        StyleEntry { name: "ProngbaseRadiusLarge".into(), value_type: 3, value: 0.4_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngbaseRadiusSmall".into(), value_type: 3, value: 0.29_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngbaseGemLarge".into(), value_type: 3, value: 5_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngbaseGemSmall".into(), value_type: 3, value: 2_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngDrop".into(), value_type: 3, value: 1.5_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngTaper".into(), value_type: 3, value: 10_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngMiddleOption".into(), value_type: 2, value: middle.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngEndOption".into(), value_type: 2, value: end.to_le_bytes().to_vec() },
        StyleEntry { name: "Prongnudge".into(), value_type: 3, value: 60_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngHeightLarge".into(), value_type: 3, value: 0.4_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngHeightSmall".into(), value_type: 3, value: 0.8_f64.to_le_bytes().to_vec() },
        StyleEntry { name: "ProngFillet".into(), value_type: 3, value: 68_f64.to_le_bytes().to_vec() },
    ] }.write(&Limits::default()).unwrap();
    let path = style_file("matrix-prong-inspect").with_extension("mss");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &archive).unwrap();
    if middle == 4 {
        let target = gem_entity(round(4.), "target picked after style");
        let id = target.id;
        let mut first_style = controller_with(vec![target]);
        first_style.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        first_style.gem_inspect_matrix_style(path.clone()).unwrap();
        assert!(first_style.gem_edits_session().unwrap().matrix_style_inspection.is_some());
        assert!(first_style.gem_edits_apply().is_err());
        first_style.gem_style_pick_gem(id).unwrap();
        assert_eq!(first_style.gem_edits_session().unwrap().setting_plans.len(), 4);
        first_style.gem_edits_apply().unwrap();
        assert_eq!(first_style.document().entities.len(), 5);
        first_style.undo().unwrap();
        assert_eq!(first_style.document().entities.len(), 1);

        // A complete prong section must not hide another unsupported section.
        // Applying such an archive would silently insert only part of the style.
        for marker in ["StyleSheet_Bezel", "StyleSheet_UnknownBuilder"] {
            let mut mixed = MatrixStyle::read(&archive, &Limits::default()).unwrap();
            mixed.entries.push(StyleEntry { name: marker.into(), value_type: 9, value: vec![1,0,0,0,0,0] });
            let mixed_path = style_file("matrix-prong-mixed").with_extension("mss");
            std::fs::create_dir_all(mixed_path.parent().unwrap()).unwrap();
            std::fs::write(&mixed_path, mixed.write(&Limits::default()).unwrap()).unwrap();
            let target = gem_entity(round(4.), "mixed style target");
            let id = target.id;
            let mut mixed_controller = controller_with(vec![target]);
            mixed_controller.select_objects(&[id]).unwrap();
            mixed_controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
            mixed_controller.gem_inspect_matrix_style(mixed_path).unwrap();
            let session = mixed_controller.gem_edits_session().unwrap();
            assert!(session.matrix_style_inspection.is_some());
            assert!(session.setting_plans.is_empty(), "{marker}");
            assert!(mixed_controller.gem_edits_apply().is_err());
            assert_eq!(mixed_controller.document().entities.len(), 1);
        }

        let first = gem_entity(round(4.), "first");
        let second = gem_entity(round(6.), "second");
        let ids = [first.id, second.id];
        let mut shared = controller_with(vec![first, second]);
        shared.select_objects(&ids).unwrap();
        shared.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        shared.gem_inspect_matrix_style(path.clone()).unwrap();
        let session = shared.gem_edits_session().unwrap();
        assert!(session.setting_plans.is_empty());
        assert!(session.status.as_deref().unwrap().contains("shared-prong multi-gem"));
    }
    if middle == 10 && end == 8 {
        let near_a = gem_entity(round(4.), "near A");
        let near_b = gem_entity(round(4.0015), "near B");
        let near_ids = [near_a.id, near_b.id];
        let mut near = controller_with(vec![near_a, near_b]);
        near.select_objects(&near_ids).unwrap();
        near.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        near.gem_inspect_matrix_style(path.clone()).unwrap();
        for plan in &near.gem_edits_session().unwrap().setting_plans {
            let ext = &plan.extensions[lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT];
            let data: serde_json::Value = serde_json::from_str(&ext.payload).unwrap();
            assert!((data["section"]["top_radius_mm"].as_f64().unwrap() - 0.4).abs() < 1e-9);
        }
        assert_eq!(near.gem_edits_session().unwrap().setting_plans.len(), expected.len() * 2);
        let mut incomplete = MatrixStyle::read(&archive, &Limits::default()).unwrap();
        incomplete.entries.retain(|entry| entry.name != "ProngHeightSmall");
        let incomplete_path = style_file("matrix-prong-incomplete").with_extension("mss");
        std::fs::create_dir_all(incomplete_path.parent().unwrap()).unwrap();
        std::fs::write(&incomplete_path, incomplete.write(&Limits::default()).unwrap()).unwrap();
        let x = gem_entity(round(4.), "missing-small");
        let y = gem_entity(round(6.), "missing-large");
        let ids = [x.id, y.id];
        let mut rejected = controller_with(vec![x, y]);
        let original = rejected.document().entities.clone();
        rejected.select_objects(&ids).unwrap();
        rejected.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        rejected.gem_inspect_matrix_style(incomplete_path.clone()).unwrap();
        let session = rejected.gem_edits_session().unwrap();
        assert!(session.setting_plans.is_empty());
        assert!(session.status.as_deref().unwrap().contains("Matrix prong section field"));
        assert!(rejected.gem_edits_apply().is_err());
        assert_eq!(rejected.document().entities, original);
        std::fs::remove_file(incomplete_path).unwrap();
        let small = gem_entity(round(4.), "small");
        let mut mid = gem_entity(round(5.), "middle");
        let mut large = gem_entity(round(6.), "large");
        mid.placement = lamynus_core::geometry::Transform::translation([10., 0., 0.]);
        large.placement = lamynus_core::geometry::Transform::translation([20., 0., 0.]);
        let ids = [small.id, mid.id, large.id];
        let mut different = controller_with(vec![small, mid, large]);
        different.select_objects(&ids).unwrap();
        different.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        different.gem_inspect_matrix_style(path.clone()).unwrap();
        let plans = &different.gem_edits_session().unwrap().setting_plans;
        assert_eq!(plans.len(), expected.len() * 3);
        for (group, (radius, height)) in plans.chunks(expected.len()).zip([(0.29, 0.8), (0.345, 0.6), (0.4, 0.4)]) {
            let extension = &group[0].extensions[lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT];
            let data: serde_json::Value = serde_json::from_str(&extension.payload).unwrap();
            assert!((data["section"]["top_radius_mm"].as_f64().unwrap() - radius).abs() < 1e-9);
            assert!((data["section"]["height_above_girdle_mm"].as_f64().unwrap() - height).abs() < 1e-9);
        }
        different.submit("").unwrap();
        assert_eq!(different.document().entities.len(), 3 + expected.len() * 3);
        different.undo().unwrap();
        assert_eq!(different.document().entities.len(), 3);
        let a = gem_entity(round(6.), "same A");
        let mut b = gem_entity(round(6.), "same B");
        b.placement = lamynus_core::geometry::Transform::translation([10., 0., 0.]);
        let (a_id, b_id) = (a.id, b.id);
        let (a_gem, b_gem) = (gem_record(&a).unwrap().gem_id, gem_record(&b).unwrap().gem_id);
        let mut multiple = controller_with(vec![a, b]);
        multiple.select_objects(&[a_id, b_id]).unwrap();
        multiple.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
        multiple.gem_inspect_matrix_style(path.clone()).unwrap();
        assert_eq!(multiple.gem_edits_session().unwrap().setting_plans.len(), expected.len() * 2);
        multiple.submit("").unwrap();
        for gem in [a_gem, b_gem] {
            let features = lamynus_app::session::gem_edits::linked_setting_styles(&multiple, gem).unwrap();
            assert_eq!(features.len(), 1);
            assert_eq!(features[0].objects.len(), expected.len());
        }
        multiple.undo().unwrap();
        assert_eq!(multiple.document().entities.len(), 2);
    }
    let source = gem_entity(round(6.), "source");
    let target = gem_entity(round(4.), "target");
    let (source_id, target_id) = (source.id, target.id);
    let gem = gem_record(&source).unwrap().gem_id;
    let target_gem = gem_record(&target).unwrap().gem_id;
    let mut controller = controller_with(vec![source, target]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.matrix_bezel_preview.is_none());
    let inspection = session.matrix_style_inspection.as_ref().unwrap();
    assert_eq!(inspection.kinds, ["Prongs"]);
    assert!(inspection.fields.contains(&("ProngType".into(), "1".into())));
    assert!(inspection.fields.contains(&("ProngHeight".into(), "unset / non-finite".into())));
    assert!(inspection.fields.contains(&("ProngGemSize".into(), "1.5810e-322 (subnormal)".into())));
    assert!(inspection.fields.contains(&("ProngRotate".into(), "-10.0000".into())));
    assert!(inspection.prong_summary.contains(&("Large top diameter (traced)".into(), "0.80 mm".into())));
    assert!(inspection.prong_summary.contains(&("Drop".into(), "1.50 mm".into())));
    assert!(inspection.prong_summary.contains(&("Taper (stored)".into(), "10.00 %".into())));
    assert_eq!(inspection.prong_single_layout.as_ref(), Some(&expected));
    assert!(inspection.prong_summary.contains(&("Stored nudge".into(), "60.00 %".into())));
    assert_eq!(inspection.prong_surface_grid.as_ref().unwrap().len(), 9 * 33);
    assert_eq!(session.setting_plans.len(), expected.len());
    assert_eq!(session.preview_count(), expected.len());
    for preview in &session.setting_plans {
        let origin = preview.placement.point([0.; 3]).unwrap();
        assert!((origin[0].hypot(origin[1]) - (3.0 + 0.4 * 0.4)).abs() < 1e-8);
        let radius = origin[0].hypot(origin[1]);
        let radial_axis = (origin[0] * preview.placement.0[0][2] + origin[1] * preview.placement.0[1][2]) / radius;
        assert!((radial_axis - (-10_f64).to_radians().sin()).abs() < 1e-8);
    }
    assert_eq!(controller.document().entities, before);
    assert_eq!(std::fs::read(&path).unwrap(), archive);
    std::fs::write(&path, b"changed").unwrap();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    std::fs::write(&path, &archive).unwrap();
    controller.submit("").unwrap();
    let features = lamynus_app::session::gem_edits::linked_setting_styles(&controller, gem).unwrap();
    assert_eq!(features.len(), 1);
    assert_eq!(features[0].kind, "Imported Prong");
    assert_eq!(features[0].objects.len(), expected.len());
    if middle == 4 {
        // Archives written before variable layouts have no angles array.
        let mut legacy = controller.document().clone();
        for id in &features[0].objects {
            let extension = legacy.entities.get_mut(id).unwrap().extensions
                .get_mut(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT).unwrap();
            let mut json: serde_json::Value = serde_json::from_str(&extension.payload).unwrap();
            json.as_object_mut().unwrap().remove("angles");
            extension.payload = serde_json::to_string(&json).unwrap();
        }
        let mut reopened_legacy = Controller::new(legacy, Limits::default()).unwrap();
        reopened_legacy.select_objects(&[target_id, source_id]).unwrap();
        reopened_legacy.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
        assert_eq!(reopened_legacy.gem_edits_session().unwrap().preview_count(), 4);
    }
    let saved = std::env::temp_dir().join(format!("lamynus-imported-prongs-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&saved).unwrap();
    let mut reopened = Controller::from_file(&saved, Limits::default()).unwrap();
    std::fs::remove_file(saved).unwrap();
    let restored = lamynus_app::session::gem_edits::linked_setting_styles(&reopened, gem).unwrap();
    assert_eq!(restored[0].objects.len(), expected.len());
    assert!(restored[0].supported());
    let mut altered = reopened.document().clone();
    altered.entities.get_mut(&restored[0].objects[0]).unwrap().placement = lamynus_core::geometry::Transform::translation([50., 0., 0.]);
    let mut rejected = Controller::new(altered, Limits::default()).unwrap();
    rejected.select_objects(&[target_id, source_id]).unwrap();
    rejected.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(rejected.gem_edits_session().unwrap().preview_count(), 0);
    assert!(rejected.gem_edits_session().unwrap().status.as_deref().unwrap().contains("modified imported prong"));
    reopened.select_objects(&[target_id, source_id]).unwrap();
    reopened.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(reopened.gem_edits_session().unwrap().preview_count(), expected.len());
    reopened.submit("").unwrap();
    let matched = lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].objects.len(), expected.len());
    for id in &matched[0].objects {
        let matrix = reopened.document().entities[id].placement.0;
        let radius = matrix[0][3].hypot(matrix[1][3]);
        let radial_axis = (matrix[0][3] * matrix[0][2] + matrix[1][3] * matrix[1][2]) / radius;
        assert!((radial_axis - (-10_f64).to_radians().sin()).abs() < 1e-8);
    }
    reopened.undo().unwrap();
    assert!(lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap().is_empty());
    let saved_style = style_file("saved-imported-prong").with_extension("lamstyle");
    std::fs::create_dir_all(saved_style.parent().unwrap()).unwrap();
    reopened.select_objects(&[source_id]).unwrap();
    reopened.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    reopened.submit(&format!("File={}", saved_style.display())).unwrap();
    reopened.submit("Name=Imported Prong").unwrap();
    reopened.submit("Feature=Imported Prong").unwrap();
    reopened.submit("").unwrap();
    reopened.select_objects(&[target_id]).unwrap();
    reopened.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    reopened.gem_inspect_matrix_style(saved_style.clone()).unwrap();
    reopened.submit("Name=Imported Prong").unwrap();
    assert_eq!(reopened.gem_edits_session().unwrap().preview_count(), expected.len());
    assert!(reopened.gem_edits_session().unwrap().status.as_deref().unwrap().contains("sampled approximation"));
    let bytes = std::fs::read(&saved_style).unwrap();
    let before_load = reopened.document().entities.clone();
    std::fs::write(&saved_style, b"changed").unwrap();
    assert!(reopened.submit("").is_err());
    assert_eq!(reopened.document().entities, before_load);
    std::fs::write(&saved_style, bytes).unwrap();
    reopened.submit("").unwrap();
    let loaded = lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap();
    assert_eq!(loaded[0].objects.len(), expected.len());
    let mut actual_angles: Vec<f64> = loaded[0].objects.iter().map(|id| {
        let matrix = reopened.document().entities[id].placement.0;
        matrix[1][3].atan2(matrix[0][3]).to_degrees().rem_euclid(360.)
    }).collect();
    actual_angles.sort_by(f64::total_cmp);
    let mut expected_angles = expected.clone();
    expected_angles.sort_by(f64::total_cmp);
    for (actual, expected) in actual_angles.iter().zip(expected_angles) {
        assert!((actual - expected).abs() < 1e-8);
    }
    for id in &loaded[0].objects {
        let matrix = reopened.document().entities[id].placement.0;
        let radius = matrix[0][3].hypot(matrix[1][3]);
        let radial_axis = (matrix[0][3] * matrix[0][2] + matrix[1][3] * matrix[1][2]) / radius;
        assert!((radial_axis - (-10_f64).to_radians().sin()).abs() < 1e-8);
    }
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities, before_load);
    std::fs::remove_file(saved_style).unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[cfg(feature = "occt-brep")]
fn matrix_prong_style_applies_to_verified_loader_brep_in_one_undo() {
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let real = |name: &str, value: f64| StyleEntry { name: name.into(), value_type: 3, value: value.to_le_bytes().to_vec() };
    let style = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "ProngMiddleOption".into(), value_type: 2, value: 4_i32.to_le_bytes().to_vec() },
        real("ProngbaseRadiusLarge", 0.4), real("ProngDrop", 1.0), real("ProngHeightLarge", 0.4),
        real("ProngFillet", 68.0), real("ProngTaper", 10.0), real("Prongnudge", 60.0),
        real("ProngRotate", 0.0),
    ] };
    let path = style_file("prong-brep-preview").with_extension("mss");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, style.write(&Limits::default()).unwrap()).unwrap();
    let mut controller = controller_with(vec![]);
    controller.dispatch(lamynus_app::session::gem::LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Size=4").unwrap();
    controller.submit("").unwrap();
    let id = ids(&controller)[0];
    assert!(matches!(controller.document().entities[&id].geometry, Geometry::Brep(_)));
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.setting_plans.len(), 4);
    assert_eq!(session.preview_count(), 4);
    assert!(session.status.as_deref().unwrap().contains("sampled approximation"));
    assert_eq!(controller.document().entities, before);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), before.len() + 4);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn converted_lamynuss_inspects_without_changing_gem_or_source() {
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let limits = Limits::default();
    let original = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "ProngType".into(), value_type: 2, value: 1_i32.to_le_bytes().to_vec() },
    ] }.write(&limits).unwrap();
    let converted = lamynus_exchange::lamynus_style::convert_matrix_style(&original, &limits).unwrap();
    let path = style_file("converted-style").with_extension("lamstyle");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &converted).unwrap();
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let inspection = controller.gem_edits_session().unwrap().matrix_style_inspection.as_ref().unwrap();
    assert_eq!(inspection.kinds, ["Prongs"]);
    assert!(inspection.fields.contains(&("ProngType".into(), "1".into())));
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    assert_eq!(std::fs::read(&path).unwrap(), converted);
    controller.submit("Cancel").unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn inspected_matrix_style_converts_without_overwrite_or_stale_input() {
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let limits = Limits::default();
    let archive = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "ProngType".into(), value_type: 2, value: 1_i32.to_le_bytes().to_vec() },
    ] }.write(&limits).unwrap();
    let source = style_file("matrix-convert-ui").with_extension("mss");
    let output = source.with_extension("lamstyle");
    let stale_output = source.with_extension("stale.lamstyle");
    std::fs::create_dir_all(source.parent().unwrap()).unwrap();
    std::fs::write(&source, &archive).unwrap();
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(source.clone()).unwrap();
    controller.gem_convert_matrix_style(&output).unwrap();
    let converted = std::fs::read(&output).unwrap();
    assert_eq!(lamynus_exchange::lamynus_style::read_converted_style(&converted, &limits).unwrap().write(&limits).unwrap(), archive);
    assert!(controller.gem_convert_matrix_style(&output).is_err());
    assert_eq!(std::fs::read(&output).unwrap(), converted);
    assert!(controller.gem_convert_matrix_style(&source).is_err());
    let changed = MatrixStyle { entries: vec![StyleEntry { name: "ProngType".into(), value_type: 2,
        value: 2_i32.to_le_bytes().to_vec() }] }.write(&limits).unwrap();
    std::fs::write(&source, &changed).unwrap();
    assert!(controller.gem_convert_matrix_style(&stale_output).is_err());
    assert!(!stale_output.exists());
    assert!(!std::fs::read_dir(source.parent().unwrap()).unwrap().any(|entry| entry.unwrap().path()
        .extension().is_some_and(|ext| ext.eq_ignore_ascii_case("tmp"))), "no staging file may remain");
    assert_eq!(controller.document().entities, before);
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(output).unwrap();
}

#[test]
fn matrix_style_inspection_has_no_conversion_ui() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    let archive = MatrixStyle { entries: vec![StyleEntry { name: "ProngType".into(), value_type: 2,
        value: 1_i32.to_le_bytes().to_vec() }] }.write(&Limits::default()).unwrap();
    let source = style_file("convert-button").with_extension("mss");
    std::fs::create_dir_all(source.parent().unwrap()).unwrap();
    std::fs::write(&source, &archive).unwrap();
    let target = gem_entity(round(3.), "target"); let id = target.id;
    let mut document = Document::with_template_tolerance("convert button");
    document.entities.insert(id, target);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    app.controller.gem_inspect_matrix_style(source.clone()).unwrap();
    let ctx = egui::Context::default();
    let raw = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
        egui::vec2(1280., 1000.))), focused: true, events, ..Default::default() };
    for _ in 0..16 { let mut frame = ctx.run_ui(raw(vec![]), |ui| app.show(ui)); frame.textures_delta.clear(); }
    let mut frame = ctx.run_ui(raw(vec![]), |ui| app.show(ui));
    assert!(!frame.shapes.iter().any(|item| matches!(&item.shape,
        egui::Shape::Text(text) if text.galley.job.text == "Create converted file" || text.galley.job.text == "Convert to .lamstyle")));
    frame.textures_delta.clear();
    assert!(app.controller.gem_edits_session().unwrap().matrix_style_inspection.is_some());
    assert_eq!(std::fs::read(&source).unwrap(), archive);
    assert_eq!(app.controller.document().entities.len(), 1);
    std::fs::remove_file(source).unwrap();
}

#[test]
#[ignore = "requires locally converted Matrix styles"]
fn local_converted_bezel_style_opens_in_gem_style_inspector() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../Resources/user-converted-styles/Bezels/Bezels/Straight.lamstyle");
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.matrix_bezel_preview.is_some());
    assert!(session.matrix_style_inspection.as_ref().unwrap().kinds.iter().any(|kind| kind == "Bezel"));
    assert_eq!(controller.document().entities, before);
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn inspect_all_installed_matrix_style_archives() {
    fn collect(dir: &std::path::Path, paths: &mut Vec<std::path::PathBuf>) {
        for item in std::fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() { collect(&path, paths); }
            else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mss")) { paths.push(path); }
        }
    }
    let mut paths = Vec::new();
    collect(std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles"), &mut paths);
    assert!(!paths.is_empty(), "no local Matrix styles");
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    let mut failures = Vec::new();
    for path in &paths {
        if let Err(error) = controller.gem_inspect_matrix_style(path.clone()) {
            failures.push(format!("{}: {error:?}", path.display()));
        }
    }
    assert!(failures.is_empty(), "{} of {} styles failed inspection:\n{}", failures.len(), paths.len(), failures.join("\n"));
    assert_eq!(controller.document().entities, before);
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn matrix_under_bezel_inspection_previews_archived_outer_face() {
    use lamynus_exchange::matrix_style::MatrixStyle;
    let path = std::path::PathBuf::from(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\UnderBezels\Simple Low.mss");
    let target = gem_entity(round(4.), "target");
    let id = target.id;
    let destination = gem_entity(round(5.), "destination");
    let destination_id = destination.id;
    let mut controller = controller_with(vec![target, destination]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(path.clone()).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert_eq!(session.matrix_style_inspection.as_ref().unwrap().bezel_outer_grid.as_ref().unwrap().len(), 9 * 33);
    assert!(session.setting_plans.is_empty());
    assert!(session.status.as_ref().unwrap().contains("Inspection only"));
    assert!(controller.gem_edits_apply().is_err());
    assert_eq!(controller.document().entities, before);

    // Make a temporary non-Boolean input; never alter the installed archive.
    let limits = Limits::default();
    let mut style = MatrixStyle::read_file(&path, &limits).unwrap();
    style.set_integer("BezelDoBoolean", 0).unwrap();
    let bytes = style.write(&limits).unwrap();
    let local = style_file("under-bezel-without-boolean").with_extension("mss");
    let converted = local.with_extension("lamstyle");
    std::fs::create_dir_all(local.parent().unwrap()).unwrap();
    std::fs::write(&local, &bytes).unwrap();
    std::fs::write(&converted, lamynus_exchange::lamynus_style::convert_matrix_style(&bytes, &limits).unwrap()).unwrap();
    for input in [&local, &converted] {
        controller.gem_inspect_matrix_style(input.clone()).unwrap();
        let session = controller.gem_edits_session().unwrap();
        assert_eq!(session.setting_plans.len(), 1);
        assert!(session.status.as_ref().unwrap().contains("Under Bezel preview"));
    }
    let preview = controller.gem_edits_session().unwrap().setting_plans[0].clone();
    controller.gem_edits_apply().unwrap();
    assert_eq!(controller.document().entities[&preview.id].geometry, preview.geometry);
    controller.select_objects(&[destination_id, id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 1);
    controller.gem_edits_apply().unwrap();
    controller.undo().unwrap();
    let saved = style_file("saved-under-bezel").with_extension("lamstyle");
    std::fs::create_dir_all(saved.parent().unwrap()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", saved.display())).unwrap();
    controller.submit("Name=Imported Under Bezel").unwrap();
    controller.submit("Feature=Imported Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[destination_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(saved.clone()).unwrap();
    controller.submit("Name=Imported Under Bezel").unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().setting_plans.len(), 1);
    controller.gem_edits_apply().unwrap();
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    std::fs::remove_file(local).unwrap();
    std::fs::remove_file(converted).unwrap();
    std::fs::remove_file(saved).unwrap();
}

#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[test]
#[ignore = "requires the local Matrix 9 installation and native B-rep workers"]
fn matrix_boolean_bezel_previews_applies_and_undoes() {
    use lamynus_core::{builder::BuilderKind, geometry::{Curve, Geometry}};
    use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};
    // Keep the cut bodies, Undo, proof data and staged archive under the
    // same memory budget as File Save in the desktop app.
    let limits = lamynus_app::document_limits();
    let original = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\Bezels\Flat Small.mss");
    let mut style = MatrixStyle::read_file(original, &limits).unwrap();
    style.set_integer("BezelDoBoolean", 1).unwrap();
    style.entries.push(StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] });
    for (name, value) in [("ProngType", 1_i32), ("ProngMiddleOption", 10), ("ProngEndOption", 8)] {
        style.entries.push(StyleEntry { name: name.into(), value_type: 2, value: value.to_le_bytes().to_vec() });
    }
    for (name, value) in [("ProngRotate", 0_f64), ("ProngbaseRadiusLarge", 0.4), ("ProngbaseRadiusSmall", 0.3),
        ("ProngDrop", 1.5), ("ProngTaper", 10.), ("Prongnudge", 60.), ("ProngHeightLarge", 0.4),
        ("ProngHeightSmall", 0.8), ("ProngFillet", 68.)] {
        style.entries.push(StyleEntry { name: name.into(), value_type: 3, value: value.to_le_bytes().to_vec() });
    }
    let local = style_file("boolean-bezel-worker").with_extension("mss");
    std::fs::create_dir_all(local.parent().unwrap()).unwrap();
    std::fs::write(&local, style.write(&limits).unwrap()).unwrap();
    let target = gem_entity(round(4.), "target");
    let mut second = gem_entity(round(4.), "second target");
    second.placement = lamynus_core::geometry::Transform::translation([1., 0., 0.]);
    let base = Entity::new("flow base", Geometry::Curve(Curve::Line {
        start: [-10., 0., 0.], end: [10., 0., 0.], domain: [0., 1.],
    }), None);
    let destination = Entity::new("flow destination", Geometry::Curve(Curve::Line {
        start: [-10., 15., 0.], end: [10., 15., 0.], domain: [0., 1.],
    }), None);
    let (base_id, destination_id) = (base.id, destination.id);
    let (id, second_id) = (target.id, second.id);
    // Flow projects the linked BRep using the drawing's modeling tolerance.
    let mut document = Document::with_template_tolerance("Boolean bezel flow");
    for entity in [target, second, base, destination] {
        document.entities.insert(entity.id, entity);
    }
    let mut controller = Controller::new(document, limits).unwrap();
    controller.begin_builder(BuilderKind::RingRail).unwrap();
    controller.builder_apply().unwrap();
    let (_, radius) = controller.finger_cylinder_ring_rail().unwrap().unwrap();
    controller.select_objects(&[id, second_id]).unwrap();
    controller.numeric_move([0., 0., radius + 0.5]).unwrap();
    let before = controller.document().entities.clone();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(local.clone()).unwrap();
    controller.test_start_finger_cut().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        if let Some(result) = controller.test_poll_finger_cut() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "finger cut preview timed out");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!controller.test_finger_cut_display().unwrap().segments.is_empty());
    assert_eq!(controller.test_finger_cut_extra_count(), 8);
    assert_eq!(controller.document().entities, before);
    let original_bytes = std::fs::read(&local).unwrap();
    let mut changed = original_bytes.clone();
    changed.push(0);
    std::fs::write(&local, changed).unwrap();
    assert!(controller.gem_edits_apply().is_err(), "a changed style cannot publish the preview");
    assert_eq!(controller.document().entities, before);
    std::fs::write(&local, original_bytes).unwrap();
    controller.test_start_finger_cut().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        if let Some(result) = controller.test_poll_finger_cut() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "finger cut retry timed out");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    controller.gem_edits_apply().unwrap();
    let inserted: Vec<_> = controller.document().entities.values()
        .filter(|entity| entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some()).collect();
    assert_eq!(inserted.len(), 2);
    assert!(inserted.iter().all(|entity| matches!(entity.geometry, Geometry::Brep(_))));
    for entity in &inserted {
        let payload = entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).unwrap();
        let json: serde_json::Value = serde_json::from_str(&payload.payload).unwrap();
        assert!(json["finger_cut"]["capture"]["gem_geometry_revision"].is_u64());
        assert_eq!(json["finger_cut"]["capture"]["body_source_sha256"].as_array().unwrap().len(), 32);
        assert_eq!(json["finger_cut"]["capture"]["body_topology_sha256"].as_array().unwrap().len(), 32);
    }
    assert_eq!(controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT).is_some()).count(), 8);
    for id in [id, second_id] {
        let gem = gem_record(&controller.document().entities[&id]).unwrap().gem_id;
        let styles = lamynus_app::session::gem_edits::linked_setting_styles(&controller, gem).unwrap();
        assert!(styles.iter().any(|style| style.kind == "Imported Bezel" && style.supported() && style.savable()));
    }
    let body_id = inserted.iter().map(|entity| entity.id)
        .find(|body| controller.test_check_finger_cut_capture(id, *body).is_ok()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.numeric_move([0., 0., 1.]).unwrap();
    assert!(controller.test_check_finger_cut_capture(id, body_id).is_err());
    controller.undo().unwrap();
    controller.test_check_finger_cut_capture(id, body_id).unwrap();
    controller.select_objects(&[body_id]).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(controller.test_check_finger_cut_capture(id, body_id).is_err());
    controller.undo().unwrap();
    controller.test_check_finger_cut_capture(id, body_id).unwrap();
    let saved = style_file("boolean-bezel-saved").with_extension("lamstyle");
    std::fs::create_dir_all(saved.parent().unwrap()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", saved.display())).unwrap();
    controller.submit("Name=Saved Boolean Bezel").unwrap();
    controller.submit("Feature=Imported Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_inspect_matrix_style(saved.clone()).unwrap();
    controller.submit("Name=Saved Boolean Bezel").unwrap();
    controller.test_start_finger_cut().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        if let Some(result) = controller.test_poll_finger_cut() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "saved finger cut timed out");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    controller.gem_edits_apply().unwrap();
    assert_eq!(controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some()).count(), 3);
    controller.undo().unwrap();
    controller.select_objects(&[second_id, id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let before_match = controller.document().entities.clone();
    assert!(controller.gem_edits_apply().is_err(), "Match cannot commit prongs before the Boolean preview");
    assert_eq!(controller.document().entities, before_match);
    controller.test_start_finger_cut().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        if let Some(result) = controller.test_poll_finger_cut() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "matched finger cut timed out");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    controller.gem_edits_apply().unwrap();
    assert_eq!(controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some()).count(), 3);
    assert_eq!(controller.document().entities.values().filter(|entity|
        entity.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT).is_some()).count(), 12);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before_match);
    for copy in [true, false] {
        controller.select_objects(&[]).unwrap();
        controller.dispatch(lamynus_app::session::gem_placement::FLOW, InvocationOrigin::Cmd).unwrap();
        controller.gem_placement_pick_target(id).unwrap();
        controller.submit("").unwrap();
        controller.gem_placement_pick_target(base_id).unwrap();
        controller.gem_placement_pick_target(destination_id).unwrap();
        controller.submit(if copy { "Copy=Yes" } else { "Copy=No" }).unwrap();
        controller.submit("").unwrap();
        let flowed = if copy {
            controller.document().entities.values().filter(|entity| gem_record(entity).is_some())
                .map(|entity| entity.id).find(|object| *object != id && *object != second_id).unwrap()
        } else { id };
        let flowed_body = controller.document().entities.values().filter(|entity|
            entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some())
            .map(|entity| entity.id).find(|body| controller.test_check_finger_cut_capture(flowed, *body).is_ok()).unwrap();
        assert!(controller.document().entities[&flowed_body].placement.0[1][3] > 14.);
        let archive = local.with_file_name(if copy { "boolean-flow-copy.lamx" } else { "boolean-flow-move.lamx" });
        controller.save_archive_for_batch(&archive).unwrap();
        let reopened = Controller::open_archive_for_batch(&archive, limits).unwrap();
        reopened.test_check_finger_cut_capture(flowed, flowed_body).unwrap();
        assert_eq!(reopened.document().entities[&flowed_body].placement, controller.document().entities[&flowed_body].placement);
        std::fs::remove_file(archive).unwrap();
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before_match);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    std::fs::remove_file(saved).unwrap();
    std::fs::remove_file(local).unwrap();
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn matrix_bezel_archive_and_converted_style_build_cached_outer_preview() {
    let limits = Limits::default();
    let path = std::path::PathBuf::from(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\Bezels\Flat Small.mss");
    let input = std::fs::read(&path).unwrap();
    let converted = style_file("bezel-preview").with_extension("lamstyle");
    std::fs::create_dir_all(converted.parent().unwrap()).unwrap();
    std::fs::write(&converted, lamynus_exchange::lamynus_style::convert_matrix_style(&input, &limits).unwrap()).unwrap();
    let source = gem_entity(round(6.), "source");
    let target = gem_entity(round(4.), "target");
    let (source_id, target_id) = (source.id, target.id);
    let target_gem = gem_record(&target).unwrap().gem_id;
    let mut controller = controller_with(vec![source, target]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[source_id]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    let mut preview = None;
    for input_path in [path, converted.clone()] {
        controller.gem_inspect_matrix_style(input_path).unwrap();
        let session = controller.gem_edits_session().unwrap();
        let grid = session.matrix_style_inspection.as_ref().unwrap().bezel_outer_grid.as_ref().unwrap();
        assert_eq!(grid.len(), 9 * 33);
        if let Some(previous) = &preview { assert_eq!(previous, grid); } else { preview = Some(grid.clone()); }
        assert_eq!(session.preview_count(), 1, "round non-Boolean style has an applicable preview");
    }
    assert_eq!(controller.document().entities, before);
    let preview = controller.gem_edits_session().unwrap().setting_plans[0].clone();
    let bytes = std::fs::read(&converted).unwrap();
    std::fs::write(&converted, b"changed after preview").unwrap();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities, before);
    std::fs::write(&converted, &bytes).unwrap();
    controller.submit("").unwrap();
    let actual = &controller.document().entities[&preview.id];
    assert_eq!(actual.geometry, preview.geometry);
    assert_eq!(actual.placement, preview.placement);
    assert!(actual.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some());
    let archive = std::env::temp_dir().join(format!("lamynus-import-bezel-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&archive).unwrap();
    let reopened = Controller::from_file(&archive, limits).unwrap();
    std::fs::remove_file(archive).unwrap();
    assert!(reopened.document().entities[&preview.id].extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some());
    let mut reopened = reopened;
    reopened.select_objects(&[target_id, source_id]).unwrap();
    reopened.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let session = reopened.gem_edits_session().unwrap();
    assert!(session.setting_choices.iter().any(|choice| choice.kind == "Imported Bezel" && choice.supported()));
    assert_eq!(session.preview_count(), 1, "the imported recipe can be matched after reopening");
    reopened.submit("").unwrap();
    let matches = lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap();
    assert!(matches.iter().any(|choice| choice.kind == "Imported Bezel"));
    let matched_geometry = reopened.document().entities[&matches[0].objects[0]].geometry.clone();
    reopened.undo().unwrap();
    assert!(lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap().is_empty());
    let saved = style_file("saved-imported-bezel").with_extension("lamstyle");
    std::fs::create_dir_all(saved.parent().unwrap()).unwrap();
    reopened.select_objects(&[source_id]).unwrap();
    reopened.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    reopened.submit(&format!("File={}", saved.display())).unwrap();
    reopened.submit("Name=Imported Round").unwrap();
    reopened.submit("Feature=Imported Bezel").unwrap();
    reopened.submit("").unwrap();
    let store = lamynus_core::gem_edits::GemStyleStore::from_json(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    let Some(lamynus_core::gem_edits::GemSettingStyle::ImportedRoundBezel { recipe, .. }) = &store.get("Imported Round").unwrap().setting
        else { panic!("saved imported recipe") };
    let saved_recipe: lamynus_exchange::matrix_style::MatrixBezelParameters = serde_json::from_str(recipe).unwrap();
    let edge = saved_recipe.edge_curve.unwrap();
    assert_eq!(edge.degree, 1);
    assert_eq!(edge.poles.len(), 17);
    assert!(saved_recipe.top_outer_curve.is_none() && saved_recipe.bottom_outer_curve.is_none());
    reopened.select_objects(&[target_id]).unwrap();
    reopened.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    reopened.gem_inspect_matrix_style(saved.clone()).unwrap();
    reopened.submit("Name=Imported Round").unwrap();
    assert_eq!(reopened.gem_edits_session().unwrap().preview_count(), 1);
    let saved_bytes = std::fs::read(&saved).unwrap();
    let before_load = reopened.document().entities.clone();
    std::fs::write(&saved, b"changed after preview").unwrap();
    assert!(reopened.submit("").is_err());
    assert_eq!(reopened.document().entities, before_load);
    std::fs::write(&saved, saved_bytes).unwrap();
    reopened.submit("").unwrap();
    let loaded = lamynus_app::session::gem_edits::linked_setting_styles(&reopened, target_gem).unwrap();
    assert!(loaded.iter().any(|choice| choice.kind == "Imported Bezel"));
    let Geometry::Mesh(reference) = &matched_geometry else { panic!("matched bezel mesh") };
    let Geometry::Mesh(rebuilt) = &reopened.document().entities[&loaded[0].objects[0]].geometry else { panic!("loaded bezel mesh") };
    assert_eq!(reference.faces, rebuilt.faces);
    assert_eq!(reference.vertices.len(), rebuilt.vertices.len());
    for (a, b) in reference.vertices.iter().zip(&rebuilt.vertices) {
        assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-8), "sampled recipe changed geometry: {a:?} / {b:?}");
    }
    reopened.undo().unwrap();
    std::fs::remove_file(saved).unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    // Repeated specifications share the local preview mesh even when a
    // differently sized gem appears between them; placement remains per gem.
    let a = gem_entity(round(6.), "first");
    let mut b = gem_entity(round(4.), "middle");
    let mut c = gem_entity(round(6.), "last");
    b.placement = lamynus_core::geometry::Transform::translation([10., 0., 0.]);
    c.placement = lamynus_core::geometry::Transform::translation([20., 0., 0.]);
    let selected = [a.id, b.id, c.id];
    let mut multi = controller_with(vec![a, b, c]);
    multi.select_objects(&selected).unwrap();
    multi.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    multi.gem_inspect_matrix_style(converted.clone()).unwrap();
    let plans = &multi.gem_edits_session().unwrap().setting_plans;
    assert_eq!(plans.len(), 3);
    let at = |x| plans.iter().find(|body| body.placement.0[0][3] == x).unwrap();
    assert_eq!(at(0.).geometry, at(20.).geometry);
    assert_ne!(at(0.).geometry, at(10.).geometry);
    let before_multi = multi.document().entities.clone();
    multi.submit("").unwrap();
    assert_eq!(multi.document().entities.len(), before_multi.len() + 3);
    multi.undo().unwrap();
    assert_eq!(multi.document().entities, before_multi);
    std::fs::remove_file(converted).unwrap();
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn inspect_installed_matrix_bezel_head_and_prong_styles() {
    let root = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles");
    let cases = [(r"Bezels\Bezels\Straight.mss", "Bezel"),
        (r"Heads\Baguette\Prongs2\Bar End 01.mss", "Head"),
        (r"Prongs\Four Prongs 01.mss", "Prongs")];
    let mut controller = controller_with(gems(&[6.]));
    let before = controller.document().entities.clone();
    controller.select_objects(&ids(&controller)).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    for (path, kind) in cases {
        controller.gem_inspect_matrix_style(root.join(path)).unwrap();
        let session = controller.gem_edits_session().unwrap();
        assert!(session.matrix_style_inspection.as_ref().unwrap().kinds.iter().any(|entry| entry == kind));
        assert_eq!(session.matrix_bezel_preview.is_some(), kind == "Bezel");
        if kind == "Prongs" {
            assert!(session.matrix_style_inspection.as_ref().unwrap().fields.iter()
                .any(|(name, value)| name == "ProngGemSize" && value.ends_with("(subnormal)")));
        }
        assert_eq!(session.preview_count(), if kind == "Prongs" { 4 } else { 0 });
    }
    assert_eq!(controller.document().entities, before);
    controller.submit("Cancel").unwrap();
}

#[test]
fn match_picker_can_deselect_an_incompatible_style_and_apply_the_rest() {
    use lamynus_app::session::gem_edits::linked_setting_styles;
    use lamynus_app::session::head_commands::{BezelPayload, HeadPayload};
    use lamynus_core::model::{SETTINGS_BEZEL_SLOT, SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT};
    use lamynus_core::settings::{bezel::BezelParams, head::{HeadLevel, HeadParams, SeatParams}};
    let mut target = gem_entity(round(6.), "target");
    let source = gem_entity(round(6.), "source");
    let target_gem = gem_record(&target).unwrap().gem_id;
    let source_gem = format!("gem:{}", gem_record(&source).unwrap().gem_id.object());
    let (target_id, source_id) = (target.id, source.id);
    let previous = HeadPayload::new("existing", "gem:previous", &HeadParams::basket(4), HeadLevel::Overall);
    target.extensions.insert(SETTINGS_HEAD_SEAT_SLOT.into(), previous.extension().unwrap());
    let mut incoming = HeadPayload::new("incoming", &source_gem, &HeadParams::basket(4), HeadLevel::Overall);
    incoming.seat_count = 4; incoming.seat_params = Some(SeatParams::default());
    let mut head = Entity::new("head", Geometry::Point([0.;3]), None);
    head.extensions.insert(SETTINGS_HEAD_SLOT.into(), incoming.extension().unwrap());
    let mut params = BezelParams::default(); params.boolean = false;
    let mut bezel = Entity::new("bezel", Geometry::Point([0.;3]), None);
    bezel.extensions.insert(SETTINGS_BEZEL_SLOT.into(), BezelPayload::new("bezel", &source_gem, &params).extension().unwrap());
    let mut controller = controller_with(vec![target, source, head, bezel]);
    let before = controller.document().entities.clone();
    controller.select_objects(&[target_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_edits_session().unwrap();
    assert!(session.setting_plans.is_empty());
    assert!(session.status.as_deref().unwrap().contains("existing seat history"));
    let head_key = session.setting_choices.iter().find(|style| style.kind == "Head").unwrap().key();
    assert_eq!(controller.document().entities, before);
    controller.gem_match_select_style(&head_key, false).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().preview_count(), 1);
    controller.submit("").unwrap();
    let styles = linked_setting_styles(&controller, target_gem).unwrap();
    assert_eq!(styles.len(), 1); assert_eq!(styles[0].kind, "Bezel");
    assert_eq!(controller.document().entities[&target_id], before[&target_id]);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn gem_map_page_opens_from_panel_switches_model_and_survives_save_reopen() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::geometry::Transform;

    let mut oval = round(8.);
    oval.shape = GemShape::Oval;
    oval.width_mm = 4.;
    let expected_carats = 12.0 * 4.0 * oval.depth_mm() * 0.0061;
    let mut stone = gem_entity(oval, "rotated oval");
    stone.placement = Transform([[0., -1., 0., 12.], [1.5, 0., 0., 7.],
        [0., 0., 1., 0.], [0., 0., 0., 1.]]);
    let mut document = Document::with_template_tolerance("Gem Map layout");
    document.entities.insert(stone.id, stone);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(MAP, InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 900.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
        output
    };
    let click_text = |app: &mut MatrixApp, label: &str| {
        frame(app, vec![]);
        let output = frame(app, vec![]);
        let pos = output.shapes.iter().find_map(|item| match &item.shape {
            egui::Shape::Text(text) if text.galley.job.text == label
                && item.clip_rect.contains(text.visual_bounding_rect().center()) => Some(text.visual_bounding_rect().center()),
            _ => None,
        }).unwrap_or_else(|| panic!("visible {label}"));
        for pressed in [true, false] {
            frame(app, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            }]);
        }
        frame(app, vec![]);
    };
    click_text(&mut app, "Create Layout");
    assert!(app.view_rects.is_empty(), "new paper page has focus");
    assert_eq!(app.controller.document().entities.len(), 1);
    let resource = app.controller.document().resources.values().find(|r| r.name == "lamynus.gem-map.layout.v1.1").unwrap();
    let page = resource.id;
    let snapshot: serde_json::Value = serde_json::from_slice(resource.payload().unwrap()).unwrap();
    assert!((snapshot["estimated_carats"][0].as_f64().unwrap() - expected_carats).abs() < 1e-9);
    let outline = snapshot["outlines"][0].as_array().unwrap();
    let span = |axis: usize| {
        let values = || outline.iter().map(|p| p[axis].as_f64().unwrap());
        values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
    };
    assert!((span(1) - 12.).abs() < 0.1 && (span(0) - 4.).abs() < 0.1);
    app.controller.gem_edits_cancel();
    click_text(&mut app, "Model");
    assert_eq!(app.view_rects.len(), 4);
    click_text(&mut app, "Gem Map");
    assert!(app.view_rects.is_empty());
    app.controller.undo().unwrap();
    frame(&mut app, vec![]);
    assert_eq!(app.view_rects.len(), 4, "undo removes the active page");
    app.controller.redo().unwrap();
    let path = std::env::temp_dir().join(format!("lamynus-gem-map-page-{}.lamx", ObjectId::new()));
    app.controller.save_archive_for_batch(&path).unwrap();
    let mut reopened = MatrixApp::from_file(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(reopened.controller.document().resources.contains_key(&page));
    click_text(&mut reopened, "Gem Map");
    assert!(reopened.view_rects.is_empty());
    let output = frame(&mut reopened, vec![]);
    assert!(output.shapes.iter().any(|item| matches!(&item.shape, egui::Shape::Text(t)
        if t.galley.job.text.starts_with("Legend · 1 stone(s)"))));
    if let Some(folder) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        let path = std::path::PathBuf::from(folder).join("gem-map-layout.png");
        lamynus_app::ui_replay::screenshot(&mut reopened, [1280., 900.], 1., 3, &path).unwrap();
    }
}

#[test]
fn gem_map_create_layout_style_metadata_and_flow_options_work() {
    // 1. Create Layout stores a separate page and leaves model space intact.
    let g1 = gem_entity(round(6.0), "center");
    let mut g2 = gem_entity(round(2.0), "accent");
    g2.placement = lamynus_core::geometry::Transform::translation([5.0, 0.0, 0.0]);
    let base = Entity::new(
        "base",
        Geometry::Curve(lamynus_core::geometry::Curve::Line {
            start: [0.0, 0.0, 0.0],
            end: [10.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let target = Entity::new(
        "target",
        Geometry::Curve(lamynus_core::geometry::Curve::Line {
            start: [0.0, 10.0, 0.0],
            end: [20.0, 10.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let (id1, id2, base_id, target_id) = (g1.id, g2.id, base.id, target.id);
    let mut doc = Document::with_template_tolerance("nhom3 map style flow");
    for entity in [g1, g2, base, target] {
        doc.entities.insert(entity.id, entity);
    }
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    let before_count = controller.document().entities.len();
    controller.dispatch(MAP, InvocationOrigin::Cmd).unwrap();
    let created = controller.gem_map_create_layout().unwrap();
    assert_eq!(created, 2);
    assert_eq!(controller.document().entities.len(), before_count);
    let page = controller.document().resources.values().find(|r| r.name == "lamynus.gem-map.layout.v1.1").unwrap().id;
    controller.gem_edits_cancel();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before_count);

    assert!(!controller.document().resources.contains_key(&page));
    controller.redo().unwrap();
    assert!(controller.document().resources.contains_key(&page));

    // 2. SaveStyle persists Matrix 9 Category & Description in .lamstyle.
    let path = style_file("m9-category-desc").with_extension("lamstyle");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    controller.select_objects(&[id1]).unwrap();
    controller.dispatch(SAVE_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.submit(&format!("File={}", path.display())).unwrap();
    controller.submit("Name=Solitaire6").unwrap();
    controller.submit("Category=Solitaires").unwrap();
    controller.submit("Description=Classic6mmRound").unwrap();
    controller.submit("").unwrap();
    let store = lamynus_core::gem_edits::GemStyleStore::load_or_empty(&path).unwrap();
    let saved = store
        .styles
        .iter()
        .find(|s| s.name == "Solitaire6")
        .expect("saved style");
    assert_eq!(saved.category.as_deref(), Some("Solitaires"));
    assert_eq!(saved.description.as_deref(), Some("Classic6mmRound"));
    let _ = std::fs::remove_file(&path);

    // 3. Gem Flow accepts Rigid/Stretch/Local/Line/Plane options and stretches proportionally.
    controller.clear_selection();
    controller
        .dispatch(lamynus_app::session::gem_placement::FLOW, InvocationOrigin::Cmd)
        .unwrap();
    controller.gem_placement_pick_target(id2).unwrap();
    controller.submit("").unwrap();
    controller.gem_placement_pick_target(base_id).unwrap();
    controller.gem_placement_pick_target(target_id).unwrap();
    controller.submit("Copy=Yes").unwrap();
    controller.submit("Stretch=Yes").unwrap();
    controller.submit("Rigid=Yes").unwrap();
    controller.submit("Local=No").unwrap();
    controller.submit("Line=Yes").unwrap();
    controller.submit("Plane=Yes").unwrap();
    controller.submit("").unwrap();
    // g2 was at x=5 on [0..10] (fraction 0.5) -> stretched onto [0..20] at y=10 => x=10, y=10!
    let flowed = controller
        .document()
        .entities
        .values()
        .find(|e| gem_record(e).is_some() && e.id != id1 && e.id != id2)
        .expect("copied flowed gem");
    let pos = flowed.placement.point([0.0, 0.0, 0.0]).unwrap();
    assert!((pos[0] - 10.0).abs() < 1e-4 && (pos[1] - 10.0).abs() < 1e-4, "got {pos:?}");
    controller.undo().unwrap();
}
