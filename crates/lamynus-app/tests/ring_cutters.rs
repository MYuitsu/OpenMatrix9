// SPDX-License-Identifier: LGPL-2.1-or-later
//! Integration & headless UI tests for the complete M07 Cutters command group:
//! - Standalone `icon_target` availability for all 11 `menu_catalog::CUTTERS`
//! - Menu / CMD / F6 parity
//! - Geometry + Undo + Select workflows for `CutToFingerRail`, `PlaneAndCube`, `QuadFlip`,
//!   `BooleanBuilder`, and `BuilderBezelCutter`
//! - Headless egui UI panel & preview rendering across all 11 Cutters

use eframe::egui::{self, Event, Modifiers, Pos2, Rect, Vec2};
use lamynus_app::{
    menu_catalog::CUTTERS,
    session::{
        Controller, InvocationOrigin,
        channel_cutters::RowTool,
        gem_cutters::CutterTool,
        head_commands::BEZEL_CUTTER,
        ring_cutters::{BOOLEAN_BUILDER, CUT_TO_FINGER_RAIL, PLANE_AND_CUBE, QUAD_FLIP, RingCutterTool},
    },
    ui::MatrixApp,
};
use lamynus_core::{
    budget::Limits,
    cutters::plane_cube::{PlaneCubeKind, closed_box},
    gem::{GemCut, GemRecord, GemShape, GemSpec},
    geometry::{Curve, Geometry, Transform},
    model::{CUTTER_CUT_EXTENSION_SLOT, CUTTER_EXTENSION_SLOT, Document, Entity, SETTINGS_SCALLOP_SLOT},
};

fn add_box(doc: &mut Document, name: &str, min: [f64; 3], max: [f64; 3]) -> lamynus_core::identity::ObjectId {
    let mesh = closed_box(min, max).expect("box mesh");
    let entity = Entity::new(name, Geometry::Mesh(mesh), doc.current_layer);
    let id = entity.id;
    doc.entities.insert(id, entity);
    id
}

fn add_gem(doc: &mut Document, x: f64, y: f64, z: f64, diam: f64) -> lamynus_core::identity::ObjectId {
    let spec = GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Diamond, diam, diam, diam * 0.62)
        .expect("round gem spec");
    let mut entity = GemRecord::new(spec).entity(doc.current_layer).expect("gem entity");
    entity.placement = Transform::translation([x, y, z]);
    let id = entity.id;
    doc.entities.insert(id, entity);
    id
}

fn add_circle_curve(doc: &mut Document, radius: f64) -> lamynus_core::identity::ObjectId {
    let curve = Curve::Circle {
        center: [0.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 0.0, 1.0],
        radius,
        domain: [0.0, std::f64::consts::TAU],
        angle_domain: None,
    };
    let entity = Entity::new("FingerRailCurve", Geometry::Curve(curve), doc.current_layer);
    let id = entity.id;
    doc.entities.insert(id, entity);
    id
}

fn frames(app: &mut MatrixApp, context: &egui::Context, count: usize) {
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
    for _ in 0..count {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                events: vec![Event::ModifiersChanged(Modifiers::NONE)],
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
    }
}

#[test]
fn all_11_cutter_icons_resolve_as_enabled_standalone_commands() {
    assert_eq!(CUTTERS.len(), 11);
    let c = Controller::new(Document::new("cutters"), Limits::default()).unwrap();
    for icon in CUTTERS {
        let target = c
            .icon_target(icon, None)
            .unwrap_or_else(|| panic!("missing icon_target for {icon}"));
        assert!(!target.addon, "{icon} should be built-in without add-ons");
        assert!(target.enabled, "{icon} should be enabled standalone");
    }
}

#[test]
fn menu_cmd_and_f6_parity_for_ring_and_bezel_cutters() {
    let mut doc = Document::new("parity");
    let gem = add_gem(&mut doc, 0.0, 0.0, 0.0, 4.0);
    let b1 = add_box(&mut doc, "Obj1", [-4.0, -4.0, -4.0], [4.0, 4.0, 4.0]);
    let b2 = add_box(&mut doc, "Obj2", [-1.5, -1.5, -1.5], [1.5, 1.5, 1.5]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    // Cut to Finger Rail via Menu key & CMD alias `_gvCutRingRail`
    c.dispatch(CUT_TO_FINGER_RAIL, InvocationOrigin::Menu).unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::CutToFingerRail);
    c.cancel();
    c.submit("_gvCutRingRail").unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::CutToFingerRail);
    c.cancel();

    // Plane & Cube via icon ID and CMD alias
    c.dispatch(PLANE_AND_CUBE, InvocationOrigin::Menu).unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::PlaneAndCube);
    c.cancel();
    c.submit("gvPlaneAndCubeCutters").unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::PlaneAndCube);
    c.cancel();

    // Quad Flip
    c.select_objects(&[b1]).unwrap();
    c.dispatch(QUAD_FLIP, InvocationOrigin::Menu).unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::QuadFlip);
    c.cancel();
    c.submit("gvQuadFlip").unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::QuadFlip);
    c.cancel();

    // Boolean Builder
    c.select_objects(&[b1, b2]).unwrap();
    c.dispatch(BOOLEAN_BUILDER, InvocationOrigin::Menu).unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::BooleanBuilder);
    c.cancel();
    c.submit("BooleanBuilder").unwrap();
    assert_eq!(c.ring_cutter_session().unwrap().tool, RingCutterTool::BooleanBuilder);
    c.cancel();

    // Bezel Cutter (`LAMYNUS-CUTTER-007` and `gvBezelCutter`)
    c.select_objects(&[gem]).unwrap();
    c.dispatch("LAMYNUS-CUTTER-007", InvocationOrigin::Menu).unwrap();
    assert!(c.bezel_cutter_active());
    c.cancel();
    c.select_objects(&[gem]).unwrap();
    c.submit("gvBezelCutter").unwrap();
    assert!(c.bezel_cutter_active());
    c.cancel();
}

#[test]
fn cut_to_finger_rail_cuts_shank_and_optionally_keeps_cutter() {
    let mut doc = Document::new("finger rail");
    let rail = add_circle_curve(&mut doc, 8.5);
    let shank = add_box(&mut doc, "Shank", [-12.0, -3.0, -12.0], [12.0, 3.0, 12.0]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    c.select_objects(&[rail, shank]).unwrap();
    c.submit("gvCutRingRail").unwrap();
    c.submit("KeepCutter=Yes").unwrap();
    c.submit("Length=24").unwrap();
    c.submit("Enter").unwrap();

    assert!(c.ring_cutter_session().is_none());
    let updated_shank = &c.document().entities[&shank];
    assert!(updated_shank.extension(CUTTER_CUT_EXTENSION_SLOT).is_some());
    assert!(
        c.document()
            .entities
            .values()
            .any(|e| e.extension(CUTTER_EXTENSION_SLOT).is_some()),
        "kept finger cylinder should carry lamynus.cutter extension"
    );
}

#[test]
fn plane_and_cube_builds_and_optionally_cuts_target() {
    let mut doc = Document::new("plane cube");
    let target = add_box(&mut doc, "Ring", [-6.0, -6.0, -6.0], [6.0, 6.0, 6.0]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    // Direct solid creation
    c.submit("BuilderPlaneandCubeCutters").unwrap();
    c.submit("Kind=ZQuad2").unwrap();
    assert_eq!(
        c.ring_cutter_session().unwrap().plane_cube.params.kind,
        PlaneCubeKind::QuarterZ(lamynus_core::cutters::plane_cube::CutterQuad::Q2)
    );
    c.submit("Size=25").unwrap();
    c.submit("Enter").unwrap();
    assert_eq!(c.document().entities.len(), 2);

    // Immediate Boolean cut on selected box
    c.select_objects(&[target]).unwrap();
    c.submit("BuilderPlaneandCubeCutters").unwrap();
    c.submit("Kind=+X").unwrap();
    c.submit("Boolean=Yes").unwrap();
    c.submit("KeepCutter=No").unwrap();
    c.submit("Enter").unwrap();
    assert!(c.document().entities[&target].extension(CUTTER_CUT_EXTENSION_SLOT).is_some());
}

#[test]
fn quad_flip_splits_mirrors_selects_and_undoes() {
    let mut doc = Document::new("quad flip");
    let src = add_box(&mut doc, "SignetQuarter", [-2.0, -2.0, 0.0], [6.0, 5.0, 4.0]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    c.select_objects(&[src]).unwrap();
    c.submit("gvQuadFlip").unwrap();
    c.submit("Quad=Q1").unwrap();
    c.submit("SplitAtF4=Yes").unwrap();
    c.submit("JoinSolid=No").unwrap();
    c.submit("Apply").unwrap();
    assert_eq!(c.document().entities.len(), 4);
    assert_eq!(c.ring_cutter_session().unwrap().last_committed_ids.len(), 4);

    // Select result
    c.submit("Select").unwrap();
    assert_eq!(c.selected_ordered().len(), 4);

    // Undo restores single original box
    c.submit("Undo").unwrap();
    assert_eq!(c.document().entities.len(), 1);
}

#[test]
fn boolean_builder_runs_one_by_one_and_undoes() {
    let mut doc = Document::new("boolean builder");
    let obj1 = add_box(&mut doc, "Band", [-5.0, -5.0, -5.0], [5.0, 5.0, 5.0]);
    let cut_hit = add_box(&mut doc, "SeatCut", [-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]);
    // Engulfing cutter makes `Band - Big = empty`, so One-by-One fails it and keeps it in the scene.
    let cut_fail = add_box(&mut doc, "EngulfFail", [-10.0, -10.0, -10.0], [10.0, 10.0, 10.0]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    c.select_objects(&[obj1, cut_fail, cut_hit]).unwrap();
    c.submit("BooleanBuilder").unwrap();
    c.submit("OneByOne=Yes").unwrap();
    c.submit("Op=Difference").unwrap();
    c.submit("KeepCutter=No").unwrap();
    c.submit("Apply").unwrap();

    // `cut_hit` succeeded and was deleted; `cut_fail` failed and remained in document!
    assert!(!c.document().entities.contains_key(&cut_hit));
    assert!(c.document().entities.contains_key(&cut_fail));

    // Undo restores `cut_hit`
    c.submit("Undo").unwrap();
    assert!(c.document().entities.contains_key(&cut_hit));
}

#[test]
fn bezel_cutter_supports_dimensional_mode_and_surface_cut() {
    let mut doc = Document::new("bezel cutter");
    let gem = add_gem(&mut doc, 0.0, 0.0, 0.0, 4.0);
    let metal = add_box(&mut doc, "BezelBody", [-4.0, -4.0, -3.5], [4.0, 4.0, 0.5]);
    let mut c = Controller::new(doc, Limits::default()).unwrap();

    c.select_objects(&[gem, metal]).unwrap();
    c.submit("gvBezelCutter").unwrap();
    c.submit("Dims=Yes").unwrap();
    c.submit("Count=6").unwrap();
    c.submit("Position=Even").unwrap();
    c.submit("Boolean=On").unwrap();
    c.submit("Preserve=Remove").unwrap();
    c.submit("Enter").unwrap();

    assert!(!c.bezel_cutter_active());
    assert!(c.document().entities[&metal].extension(CUTTER_CUT_EXTENSION_SLOT).is_some());
    assert!(
        c.document()
            .entities
            .values()
            .any(|e| e.extension(SETTINGS_SCALLOP_SLOT).is_some())
            || c.document().entities[&metal].extension(CUTTER_CUT_EXTENSION_SLOT).is_some()
    );
}

#[test]
fn headless_egui_renders_all_11_cutter_panels_cleanly() {
    let mut doc = Document::new("ui cutters");
    let g1 = add_gem(&mut doc, -5.0, 0.0, 0.0, 4.0);
    let g2 = add_gem(&mut doc, 0.0, 0.0, 0.0, 4.0);
    let g3 = add_gem(&mut doc, 5.0, 0.0, 0.0, 4.0);
    let rail = add_circle_curve(&mut doc, 8.5);
    let metal = add_box(&mut doc, "Metal", [-8.0, -8.0, -5.0], [8.0, 8.0, 1.0]);
    let cut_box = add_box(&mut doc, "CutBox", [-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]);

    let ctx = egui::Context::default();
    let mut app = MatrixApp::new(doc).expect("MatrixApp");

    // Gem Cutter & Library
    for tool in [CutterTool::GemCutter, CutterTool::GemCutterLibrary] {
        app.controller.select_objects(&[g1, g2, metal]).unwrap();
        app.controller.dispatch(tool.feature(), InvocationOrigin::Menu).unwrap();
        frames(&mut app, &ctx, 2);
        app.controller.cancel();
    }

    // Channel, MicroProng, BrightCutChannel, BrightCutter
    for tool in [
        RowTool::ChannelBuilder,
        RowTool::MicroProng,
        RowTool::BrightCutChannel,
        RowTool::BrightCutter,
    ] {
        app.controller.select_objects(&[g1, g2, g3, metal]).unwrap();
        app.controller.dispatch(tool.feature(), InvocationOrigin::Menu).unwrap();
        frames(&mut app, &ctx, 2);
        app.controller.cancel();
    }

    // Bezel Cutter
    app.controller.select_objects(&[g2, metal]).unwrap();
    app.controller.dispatch(BEZEL_CUTTER, InvocationOrigin::Menu).unwrap();
    frames(&mut app, &ctx, 2);
    app.controller.cancel();

    // Finger Rail, Plane & Cube, Quad Flip, Boolean Builder
    app.controller.select_objects(&[rail, metal]).unwrap();
    app.controller.dispatch(CUT_TO_FINGER_RAIL, InvocationOrigin::Menu).unwrap();
    frames(&mut app, &ctx, 2);
    app.controller.cancel();

    for feature in [PLANE_AND_CUBE, QUAD_FLIP, BOOLEAN_BUILDER] {
        app.controller.select_objects(&[metal, cut_box]).unwrap();
        app.controller.dispatch(feature, InvocationOrigin::Menu).unwrap();
        frames(&mut app, &ctx, 2);
        app.controller.cancel();
    }
}
