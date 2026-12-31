// SPDX-License-Identifier: LGPL-2.1-or-later
//! Integration tests covering all 16 Matrix Builder menu commands:
//! - menu icon and typed Matrix manual alias parity,
//! - UI/UX builder panel controls (`Kind::Str`, Gem List, Knot grid, Award steps, `can_accept` gating),
//! - Viewport Control Handle (VCH) pointer drags, double-click numeric popups, Ring Rail detection, and Undo.

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use lamynus_addon_abi::session::Vec3;
use lamynus_addons::host::{Host, HostConfig, InstallOptions, Startup, build_package};
use lamynus_addons::manifest::RuntimeKind;
use lamynus_addons::runtime::{LoadRequest, Runtime};
use lamynus_addons::settings::SettingValue;
use lamynus_app::menu_catalog;
use lamynus_app::session::Controller;
use lamynus_app::ui::MatrixApp;
use lamynus_core::budget::Limits;
use lamynus_core::geometry::{Curve, Geometry, Mesh};
use lamynus_core::model::{Document, Entity};
use lamynus_scene::camera::{Projection, Viewport};
use lamynus_scene::workspace::ViewId;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct InProcess;

impl Runtime for InProcess {
    fn load(&mut self, req: &LoadRequest) -> Result<Vec<String>, String> {
        Ok(req.manifest.commands.iter().map(|c| c.id.clone()).collect())
    }
    fn unload(&mut self, _id: &str) {}
    fn session(&mut self, _id: &str, event: &[u8]) -> Result<Vec<u8>, String> {
        let (code, out) = lamynus_addon_abi::session::session_json::<lamynus_matrix::Matrix>(event);
        if code == 0 {
            Ok(out)
        } else {
            Err(String::from_utf8_lossy(&out).into_owned())
        }
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn host(tmp: &Path, lang: &str) -> Arc<Mutex<Host>> {
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut h = Host::new(HostConfig::new(
        lamynus_app::addons::lamynus_version(),
        catalog.clone(),
        tmp.join("config"),
    ));
    h.register_runtime(RuntimeKind::Python, Box::new(InProcess));
    h.startup(&Startup::default());

    let stage = tmp.join("stage-matrix");
    fs::create_dir_all(stage.join("icons")).unwrap();
    fs::create_dir_all(stage.join("lang")).unwrap();
    let addon = repo().join("addons/matrix/addon");
    let manifest = fs::read_to_string(addon.join("lamynus_addon.toml"))
        .unwrap()
        .replace("@PLATFORM@", "any")
        .replace("runtime = \"native\"", "runtime = \"python\"")
        .replace("@ENTRY@", "entry.bin");
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::write(stage.join("entry.bin"), b"in-process").unwrap();
    for dir in ["icons", "lang"] {
        for e in fs::read_dir(addon.join(dir)).unwrap() {
            let e = e.unwrap().path();
            fs::copy(&e, stage.join(dir).join(e.file_name().unwrap())).unwrap();
        }
    }
    let (_, zip) = build_package(&stage, Some(&catalog)).unwrap_or_else(|e| panic!("{e:?}"));
    let path = tmp.join("matrix.zip");
    fs::write(&path, zip).unwrap();
    let r = h
        .install_zip(
            &path,
            &InstallOptions {
                enable: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(r.enabled, "{:?}", r.warnings);
    h.set_setting("lamynus_matrix", "language", lang).unwrap();
    Arc::new(Mutex::new(h))
}

fn closed_circle(radius: f64, in_xz: bool) -> Curve {
    Curve::Circle {
        center: [0.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y: if in_xz {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        },
        radius,
        domain: [0.0, std::f64::consts::TAU],
        angle_domain: None,
    }
}

fn tetra_mesh() -> Mesh {
    Mesh {
        vertices: vec![
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [0.0, 1.0, -1.0],
            [0.0, 0.0, 1.0],
        ],
        faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    }
}

fn frame(app: &mut MatrixApp, ctx: &egui::Context, events: Vec<Event>) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 960.0))),
            events,
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    output.textures_delta.clear();
    output
}

fn click(app: &mut MatrixApp, ctx: &egui::Context, pos: Pos2) {
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

fn right_click(app: &mut MatrixApp, ctx: &egui::Context, pos: Pos2) {
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

fn find_text(app: &mut MatrixApp, ctx: &egui::Context, label: &str) -> Pos2 {
    frame(app, ctx, vec![])
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing UI label {label:?}"))
}

fn find_text_opt(app: &mut MatrixApp, ctx: &egui::Context, label: &str) -> Option<Pos2> {
    frame(app, ctx, vec![])
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
}

fn key_event(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn all_16_builder_menu_icons_and_manual_cmd_aliases_match_implementation() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-routes-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let h = host(&tmp, "en");
    let mut c = Controller::new(Document::with_template_tolerance("builder routes"), Limits::default()).unwrap();
    c.attach_addons(h, &[]);

    assert_eq!(menu_catalog::BUILDER.len(), 16);

    let pairs: &[(&str, &[&str])] = &[
        ("BuilderEternity", &["Eternity", "gvEternity", "EternityBand", "EternityRing"]),
        ("BuilderSignet", &["Signet", "gvSignet", "SignetRing"]),
        ("ClayooCreationSignetRing", &["ClaySignetRing", "ClayooSignet", "SubDSignet"]),
        ("ClayooCreationRing", &["ClayRing", "ClayooRing", "SubDRing"]),
        ("TextOnCurve", &["TextOnCurve", "ClayEmbossTextOnCurve"]),
        ("BuilderRaised", &["RaisedBand", "gvBuilderRaisedBand"]),
        ("BuilderAwardRingBuilder", &["AwardRing", "gvAwardRing", "AwardRingBuilder"]),
        ("Builder_Rope", &["Rope", "gvRopeBuilder", "RopeBuilder"]),
        ("BuilderJump", &["JumpRing", "JumpRingBuilder"]),
        ("BuilderFreeFormKnot", &["FreeformKnot", "FreeformKnotBuilder"]),
        ("BuilderKnot", &["KnotBuilder", "Knot"]),
        ("BuilderPatternBuilder", &["PatternBuilder", "Pattern"]),
        ("BuilderNautilusBuilder", &["Nautilus", "gvNatBuiler", "gvNatBuilder", "NautilusBuilder"]),
        ("BuilderMillWork", &["MillWork", "ToolpathBuilder"]),
        ("BuilderMillArea", &["MillArea", "MillLargeFixtureArea"]),
        ("BuilderMillWorkC", &["MillWorkC", "ToolpathBuilderC"]),
    ];

    for (code, aliases) in pairs {
        assert!(menu_catalog::BUILDER.contains(code), "missing from catalog: {code}");
        let target = c.icon_target(code, None).unwrap();
        assert!(target.addon && target.enabled, "icon target invalid for {code}: {target:?}");
        let expected = match *code {
            "ClayooCreationRing" => "TSClayRing",
            "ClayooCreationSignetRing" => "TSClaySignetRing",
            other => other,
        };
        c.run_addon_command(&target.command).unwrap();
        assert_eq!(c.addon_session().map(|s| s.code.as_str()), Some(expected));
        assert_eq!(c.addon_builder().map(|b| b.code.as_str()), Some(expected));
        c.cancel();

        for alias in *aliases {
            c.submit(alias).unwrap_or_else(|e| panic!("alias {alias} for {code} failed: {e}"));
            assert_eq!(
                c.addon_session().map(|s| s.code.as_str()),
                Some(expected),
                "alias {alias} routed to wrong session"
            );
            assert_eq!(
                c.addon_builder().map(|b| b.code.as_str()),
                Some(expected),
                "alias {alias} routed to wrong builder"
            );
            c.cancel();
        }
    }

    // F6 RingRail macros use a leading `_` (`_gvEternity`, `_gvSignet`, `_gvBuilderRaisedBand`).
    for (macro_cmd, expected) in [
        ("_gvEternity", "BuilderEternity"),
        ("_gvSignet", "BuilderSignet"),
        ("_gvBuilderRaisedBand", "BuilderRaised"),
    ] {
        c.submit(macro_cmd).unwrap_or_else(|e| panic!("F6 macro {macro_cmd} failed: {e}"));
        assert_eq!(
            c.addon_session().map(|s| s.code.as_str()),
            Some(expected),
            "F6 macro {macro_cmd} must route to {expected}"
        );
        c.cancel();
    }

    // Icon feature mappings match Matrix catalog (`ClayRing`, `RingSelect`, `TextOnCurve`, `Rope`).
    assert_eq!(lamynus_app::icons::feature_for("ClayooCreationRing"), Some("LAMYNUS-SUBD-017"));
    assert_eq!(lamynus_app::icons::feature_for("ClayooSelectionSelectRing"), Some("LAMYNUS-TSPLINE-005"));
    assert_eq!(lamynus_app::icons::feature_for("TextOnCurve"), Some("LAMYNUS-MATRIXTOOLS-004"));
    assert_eq!(lamynus_app::icons::feature_for("Builder_Rope"), Some("LAMYNUS-MATRIXTOOLS-003"));

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn subd_ring_diameter_survives_idle_builder_frames() {
    let tmp = std::env::temp_dir().join(format!("lamynus-ring-precision-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app = MatrixApp::new(Document::with_template_tolerance("Ring precision")).unwrap();
    app.controller.attach_addons(host(&tmp, "en"), &[]);
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    for input in ["ClayRing", "SizeSystem=diameter", "RingSize=16.92", "Profile=comfort"] {
        app.controller.submit(input).unwrap();
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
    }
    let builder = app.controller.addon_builder().unwrap();
    assert_eq!(builder.value("clr_diameter"), Some(&SettingValue::Float(16.92)));
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn builder_panel_ui_ux_controls_work_end_to_end() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-ui-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let h = host(&tmp, "en");
    let mut doc = Document::with_template_tolerance("builder ui");
    let rail = Entity::new("rail", Geometry::Curve(closed_circle(10.0, false)), None);
    let rail_id = rail.id;
    let body = Entity::new("body", Geometry::Mesh(tetra_mesh()), None);
    let body_id = body.id;
    doc.entities.insert(rail_id, rail);
    doc.entities.insert(body_id, body);

    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(h, &[]);
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);

    // 1) Pattern Builder: Accept disabled until an object is selected, then commits & single Undo rolls back.
    app.controller.submit("PatternBuilder").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.controller.addon_builder().unwrap().preview.count, 0);
    assert_eq!(
        app.controller.addon_session().unwrap().reply.state["can_accept"].as_bool(),
        Some(false)
    );
    let accept_pos = find_text(&mut app, &ctx, "✔ Apply");
    click(&mut app, &ctx, accept_pos);
    assert!(app.controller.addon_builder().is_some(), "disabled Apply must not commit");

    app.controller.select_objects(&[body_id]).unwrap();
    app.controller.refresh_builder_preview();
    frame(&mut app, &ctx, vec![]);
    assert!(app.controller.addon_builder().unwrap().preview.count > 0);
    assert_eq!(
        app.controller.addon_session().unwrap().reply.state["can_accept"].as_bool(),
        Some(true)
    );
    let count_before = app.controller.document().entities.len();
    click(&mut app, &ctx, accept_pos);
    assert!(app.controller.addon_builder().is_none(), "enabled Apply must commit PatternBuilder");
    assert!(app.controller.document().entities.len() > count_before);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), count_before);

    // 2) TextOnCurve: Kind::Str TextEdit edits text without float parsing failure
    app.controller.select_objects(&[rail_id]).unwrap();
    app.controller.submit("TextOnCurve").unwrap();
    frame(&mut app, &ctx, vec![]);
    let text_field_pos = find_text(&mut app, &ctx, "Lamynus");
    click(&mut app, &ctx, text_field_pos);
    frame(&mut app, &ctx, vec![Event::Text("99".into())]);
    let toc_val = app.controller.addon_builder().unwrap().value("toc_text").cloned();
    assert!(
        matches!(toc_val, Some(SettingValue::Str(ref s)) if s.contains("99")),
        "Kind::Str TextEdit should update toc_text: {toc_val:?}"
    );
    app.controller.cancel();

    // 3) Eternity Band: Gem List Add / Reorder / Delete + SizeSystem conversion
    app.controller.select_objects(&[]).unwrap();
    app.controller.submit("gvEternity").unwrap();
    frame(&mut app, &ctx, vec![]);
    let initial_gem_count = match app.controller.addon_builder().unwrap().value("et_sizes") {
        Some(SettingValue::Str(s)) => s.split(',').filter(|p| !p.trim().is_empty()).count(),
        other => panic!("unexpected initial et_sizes: {other:?}"),
    };
    let gem_header = find_text(&mut app, &ctx, "Gem List (mm)");
    let add_btn = find_text(&mut app, &ctx, "+ Add Gem");
    click(&mut app, &ctx, add_btn);
    let sizes_after_add = match app.controller.addon_builder().unwrap().value("et_sizes") {
        Some(SettingValue::Str(s)) => s.clone(),
        other => panic!("unexpected et_sizes: {other:?}"),
    };
    assert_eq!(sizes_after_add.split(',').count(), initial_gem_count + 1);
    let add_btn_after = find_text(&mut app, &ctx, "+ Add Gem");
    // Delete first stone button "×" inside the Gem List group
    let del_pos = frame(&mut app, &ctx, vec![])
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text)
                if text.galley.job.text == "×"
                    && text.pos.y > gem_header.y
                    && text.pos.y < add_btn_after.y =>
            {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .expect("missing Gem List delete × button");
    click(&mut app, &ctx, del_pos);
    let sizes_after_del = match app.controller.addon_builder().unwrap().value("et_sizes") {
        Some(SettingValue::Str(s)) => s.clone(),
        other => panic!("unexpected et_sizes after delete: {other:?}"),
    };
    assert_eq!(sizes_after_del.split(',').count(), initial_gem_count);
    app.controller.set_builder_value("et_ring_size", SettingValue::Float(10.0)).unwrap();
    app.controller.set_builder_value("et_size_system", SettingValue::Str("iso".into())).unwrap();
    let ring_size_iso = match app.controller.addon_builder().unwrap().value("et_ring_size") {
        Some(SettingValue::Float(v)) => *v,
        _ => 0.0,
    };
    assert!(ring_size_iso > 55.0, "ISO circumference of US 10 must be > 55 mm: {ring_size_iso}");
    app.controller.cancel();

    // 4) Knot Builder: interactive grid click (Left -> '.', Right -> 'L') & Accept & Undo
    app.controller.submit("BuilderKnot").unwrap();
    frame(&mut app, &ctx, vec![]);
    let cell_x = find_text(&mut app, &ctx, "X");
    click(&mut app, &ctx, cell_x);
    let grid1 = match app.controller.addon_builder().unwrap().value("knot_grid") {
        Some(SettingValue::Str(s)) => s.clone(),
        other => panic!("unexpected knot_grid: {other:?}"),
    };
    assert!(grid1.contains('.'), "left click should toggle X to '.': {grid1}");
    let cell_dot = find_text(&mut app, &ctx, ".");
    right_click(&mut app, &ctx, cell_dot);
    let grid2 = match app.controller.addon_builder().unwrap().value("knot_grid") {
        Some(SettingValue::Str(s)) => s.clone(),
        other => panic!("unexpected knot_grid right-click: {other:?}"),
    };
    assert!(grid2.contains('L'), "right click should set 'L': {grid2}");
    let undo_before = app.controller.coordinator().undo_len();
    let apply_pos = find_text(&mut app, &ctx, "✔ Apply");
    click(&mut app, &ctx, apply_pos);
    assert!(app.controller.addon_builder().is_none());
    assert_eq!(app.controller.coordinator().undo_len(), undo_before + 1);
    assert!(app.controller.has_last_addon_created("BuilderKnot"));

    // Re-open Knot Builder and use "Select" button to re-select the just-created knot,
    // plus verify Save/Open pattern preset controls are available.
    app.controller.submit("BuilderKnot").unwrap();
    app.controller.select_objects(&[]).unwrap();
    frame(&mut app, &ctx, vec![]);
    let save_pos = find_text(&mut app, &ctx, "Save");
    click(&mut app, &ctx, save_pos);
    let open_pos = find_text(&mut app, &ctx, "Open");
    click(&mut app, &ctx, open_pos);
    let preset_item = frame(&mut app, &ctx, vec![])
        .shapes
        .iter()
        .rev()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "knot-1" => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .expect("Open ComboBox must list saved knot-1 preset");
    click(&mut app, &ctx, preset_item);
    let select_pos = find_text(&mut app, &ctx, "Select");
    click(&mut app, &ctx, select_pos);
    assert!(!app.controller.selected().is_empty(), "Knot Select button must select last created knot");
    app.controller.cancel();

    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 2);

    app.controller.submit("gvSignet").unwrap();
    frame(&mut app, &ctx, vec![]);
    let shown = |app: &MatrixApp, key: &str| app.controller.addon_builder().unwrap()
        .tokens_tr(app.controller.tr()).iter().any(|(k,_)| k == key);
    assert!(!shown(&app, "sg_middle_profile"));
    assert!(shown(&app, "sg_bottom_cut_angle"));
    app.controller.submit("SignetType=2 Shape").unwrap();
    app.controller.submit("CutBottom=false").unwrap();
    assert!(shown(&app, "sg_middle_profile"));
    assert!(!shown(&app, "sg_bottom_width_scale"));
    assert!(!shown(&app, "sg_bottom_cut_angle"));
    assert!(!shown(&app, "sg_bottom_length_scale"));
    app.controller.cancel();

    // 5) Award Ring Builder: 3-step tabs show/hide step-specific settings (English mode translates labels)
    app.controller.select_objects(&[body_id]).unwrap();
    app.controller.submit("gvAwardRing").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Outer Rail").is_some());
    assert!(find_text_opt(&mut app, &ctx, "Viền ngoài").is_none());
    assert!(find_text_opt(&mut app, &ctx, "Starburst Count").is_none());
    let tab2 = find_text(&mut app, &ctx, "2. Profile, Starburst & Bezel");
    click(&mut app, &ctx, tab2);
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Starburst Count").is_none());
    app.controller.submit("TopMode=starburst").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Starburst Count").is_some());
    assert!(find_text_opt(&mut app, &ctx, "Award Text").is_none());
    let tab3 = find_text(&mut app, &ctx, "3. Text and Artwork");
    click(&mut app, &ctx, tab3);
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Award Text").is_some());
    assert!(find_text_opt(&mut app, &ctx, "Mirror Angle").is_some());
    assert!(!shown(&app, "aw_outer_rail"));
    assert!(shown(&app, "aw_end_angle"));
    app.controller.submit("MirrorAngle=true").unwrap();
    assert!(!shown(&app, "aw_end_angle"));
    app.controller.submit("TextAngleMirrored=-40").unwrap();
    assert_eq!(app.controller.addon_builder().unwrap().value("aw_start_angle"), Some(&SettingValue::Float(-40.)));
    assert!(find_text_opt(&mut app, &ctx, "Font").is_some());
    app.controller.submit("ArtworkMode=true").unwrap();
    assert!(!shown(&app, "aw_font"));
    assert!(!shown(&app, "aw_text"));
    assert!(shown(&app, "aw_text_height"));
    app.controller.select_objects(&[rail_id]).unwrap();
    frame(&mut app, &ctx, vec![]);
    let preview = &app.controller.addon_session().unwrap().reply.preview;
    assert!(preview.iter().any(|geo| matches!(geo,
        lamynus_addon_abi::session::Geo::Mesh { name, vertices, .. }
        if name == "Award artwork" && vertices.iter().all(|p| p[2] < 8.))));
    app.controller.cancel();

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn goi_b_panel_ui_ux_controls() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-goib-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let h = host(&tmp, "en");
    let mut doc = Document::with_template_tolerance("builder goi b");
    let rail = Entity::new("rail", Geometry::Curve(closed_circle(10.0, false)), None);
    let rail_id = rail.id;
    let body = Entity::new("body", Geometry::Mesh(tetra_mesh()), None);
    let body_id = body.id;
    let cross1 = Entity::new(
        "cross1",
        Geometry::Curve(Curve::Line {
            start: [-6.0, -6.0, 0.0],
            end: [6.0, 6.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let cross2 = Entity::new(
        "cross2",
        Geometry::Curve(Curve::Line {
            start: [-6.0, 6.0, 0.0],
            end: [6.0, -6.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let c1_id = cross1.id;
    let c2_id = cross2.id;
    doc.entities.insert(rail_id, rail);
    doc.entities.insert(body_id, body);
    doc.entities.insert(c1_id, cross1);
    doc.entities.insert(c2_id, cross2);

    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(h, &[]);
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);

    // 6) Pattern Builder UI: Two Guide Triangles Assign Selected
    app.controller.select_objects(&[body_id]).unwrap();
    app.controller.submit("PatternBuilder").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Two Guide Triangles (Set 1 & Set 2)").is_some());
    let assign_pos = find_text(&mut app, &ctx, "+ Assign");
    click(&mut app, &ctx, assign_pos);
    let assigned1 = app.controller.addon_builder().unwrap().value("pat_set1_ids").cloned();
    assert_eq!(
        assigned1,
        Some(lamynus_addons::settings::SettingValue::Str(body_id.to_string())),
        "Assign button should populate pat_set1_ids with selected entity id"
    );
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.controller.addon_builder().unwrap().preview.count, 0);
    app.controller.select_objects(&[rail_id]).unwrap();
    frame(&mut app, &ctx, vec![]);
    let second = frame(&mut app, &ctx, vec![]).shapes.iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.job.text == "+ Assign" =>
                Some(t.pos + t.galley.size()/2.0),
            _ => None,
        }).last().unwrap();
    click(&mut app, &ctx, second);
    app.controller.select_objects(&[]).unwrap();
    frame(&mut app, &ctx, vec![]);
    let state = &app.controller.addon_session().unwrap().reply.state;
    assert_eq!(state["pat_set1_count"], 1);
    assert_eq!(state["pat_set2_count"], 1);
    assert_eq!(state["can_accept"], true);
    assert!(!app.controller.addon_session().unwrap().reply.preview_transforms.is_empty());
    let before = app.controller.document().entities.len();
    app.controller.submit("").unwrap();
    let created = app.controller.document().entities.values()
        .filter(|item| ![rail_id, body_id, c1_id, c2_id].contains(&item.id))
        .collect::<Vec<_>>();
    assert!(created.iter().any(|item| matches!(item.geometry, Geometry::Curve(_))));
    assert!(created.iter().any(|item| matches!(item.geometry, Geometry::Mesh(_))));
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), before);
    app.controller.submit("PatternBuilder").unwrap();
    for key in ["pat_set1_ids", "pat_set2_ids"] {
        assert_eq!(app.controller.addon_builder().unwrap().value(key), Some(&SettingValue::Str(String::new())));
    }
    app.controller.cancel();

    // 7) Freeform Knot UI: Split crossing group panel + Select button after commit
    app.controller.select_objects(&[c1_id, c2_id]).unwrap();
    app.controller.submit("FreeformKnot").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert!(find_text_opt(&mut app, &ctx, "Split Curves (4 segs, 1 crossings)").is_some());
    let apply_ffk = find_text(&mut app, &ctx, "✔ Apply");
    click(&mut app, &ctx, apply_ffk);
    assert!(app.controller.addon_builder().is_none());
    app.controller.select_objects(&[c1_id, c2_id]).unwrap();
    app.controller.submit("FreeformKnot").unwrap();
    frame(&mut app, &ctx, vec![]);
    let select_ffk = find_text(&mut app, &ctx, "Select");
    click(&mut app, &ctx, select_ffk);
    assert!(!app.controller.selected().is_empty(), "FreeformKnot Select should select last knot");
    app.controller.cancel();
    app.controller.undo().unwrap();

    // 8) MillWork Toolpath CAM & MillArea Fixture CAM end-to-end commit + Undo
    app.controller.select_objects(&[rail_id]).unwrap();
    app.controller.submit("BuilderMillWork").unwrap();
    app.controller
        .set_builder_value(
            "mw_mode",
            lamynus_addons::settings::SettingValue::Str("toolpath".into()),
        )
        .unwrap();
    frame(&mut app, &ctx, vec![]);
    let before_cam = app.controller.document().entities.len();
    let apply_mw = find_text(&mut app, &ctx, "✔ Apply");
    click(&mut app, &ctx, apply_mw);
    assert!(app.controller.document().entities.len() > before_cam);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), before_cam);

    app.controller.submit("BuilderMillArea").unwrap();
    app.controller
        .set_builder_value(
            "mla_mode",
            lamynus_addons::settings::SettingValue::Str("fixture_cam".into()),
        )
        .unwrap();
    frame(&mut app, &ctx, vec![]);
    let apply_mla = find_text(&mut app, &ctx, "✔ Apply");
    click(&mut app, &ctx, apply_mla);
    assert!(app.controller.document().entities.len() > before_cam);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), before_cam);

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn viewport_control_handles_drag_double_click_and_ring_rail_autodetect() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-vch-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let h = host(&tmp, "en");
    let mut doc = Document::with_template_tolerance("builder vch");
    let rail_xz = Entity::new("ring_rail_xz", Geometry::Curve(closed_circle(10.0, true)), None);
    let rail_xz_id = rail_xz.id;
    let rail_xy = Entity::new("curve_xy", Geometry::Curve(closed_circle(8.0, false)), None);
    let rail_xy_id = rail_xy.id;
    let line_xy = Entity::new(
        "line_xy",
        Geometry::Curve(Curve::Line {
            start: [-10.0, 0.0, 0.0],
            end: [10.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let line_xy_id = line_xy.id;
    let body = Entity::new("body", Geometry::Mesh(tetra_mesh()), None);
    let body_id = body.id;
    doc.entities.insert(rail_xz_id, rail_xz);
    doc.entities.insert(rail_xy_id, rail_xy);
    doc.entities.insert(line_xy_id, line_xy);
    doc.entities.insert(body_id, body);

    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(h, &[]);
    for view_id in [ViewId::LookingDown, ViewId::ThroughFinger] {
        app.controller
            .workspace
            .views
            .get_mut(&view_id)
            .unwrap()
            .camera
            .projection = Projection::Orthographic {
            vertical_span_mm: 50.0,
        };
    }

    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    let units = app.controller.document().page_unit.factor();

    let project_handle = |app: &MatrixApp, view_id: ViewId, id: &str| -> (Rect, Pos2, Vec2, String, f64) {
        let rect = app.view_rects[&view_id];
        let viewport = Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let s = app.controller.addon_session().unwrap();
        let arr = s.reply.state["builder_handles"].as_array().unwrap();
        let h = arr.iter().find(|v| v["id"] == id).unwrap_or_else(|| {
            panic!("missing handle {id:?} in {arr:?}");
        });
        let pos: Vec3 = serde_json::from_value(h["pos"].clone()).unwrap();
        let axis: Vec3 = serde_json::from_value(h["axis"].clone()).unwrap();
        let key = h["key"].as_str().unwrap().to_owned();
        let val = h["value"].as_f64().unwrap();
        let cam = &app.controller.workspace.views[&view_id].camera;
        let p0 = cam
            .project([pos[0] / units, pos[1] / units, pos[2] / units], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let p1 = cam
            .project(
                [(pos[0] + axis[0] * 3.0) / units, (pos[1] + axis[1] * 3.0) / units, (pos[2] + axis[2] * 3.0) / units],
                viewport,
            )
            .unwrap()
            .unwrap()
            .screen;
        (
            rect,
            Pos2::new(p0[0] as f32, p0[1] as f32),
            Vec2::new((p1[0] - p0[0]) as f32, (p1[1] - p0[1]) as f32),
            key,
            val,
        )
    };

    // A) Pre-selected 20mm Ring Rail -> gvEternity expands to match rail (~20mm) and VCH drag updates width
    app.controller.select_objects(&[rail_xz_id]).unwrap();
    app.controller.submit("gvEternity").unwrap();
    frame(&mut app, &ctx, vec![]);
    assert!(app.controller.addon_builder().is_some());
    assert!(
        !app.controller
            .addon_session()
            .unwrap()
            .reply
            .state["builder_handles"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let (rect_top, hpos, hdir, hkey, before_val) = project_handle(&app, ViewId::LookingDown, "et_width");
    assert!(rect_top.contains(hpos), "handle pos {hpos:?} outside viewport {rect_top:?}");
    let drag_delta = if hdir.length_sq() > 1.0 {
        hdir.normalized() * 24.0
    } else {
        Vec2::new(24.0, 0.0)
    };
    let end_pos = hpos + drag_delta;
    frame(&mut app, &ctx, vec![Event::PointerMoved(hpos)]);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerButton {
            pos: hpos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(&mut app, &ctx, vec![Event::PointerMoved(end_pos)]);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerButton {
            pos: end_pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let after_drag = match app.controller.addon_builder().unwrap().value(&hkey) {
        Some(SettingValue::Float(v)) => *v,
        _ => before_val,
    };
    assert!(
        (after_drag - before_val).abs() > 0.01,
        "dragging et_width VCH must update setting value (before={before_val}, after={after_drag})"
    );

    // Double-click VCH handle -> numeric popup -> Enter new number
    let (rect_front, hpos2, _, _, val_before_dbl) =
        project_handle(&app, ViewId::ThroughFinger, "et_extra_height");
    assert!(rect_front.contains(hpos2), "front handle {hpos2:?} outside {rect_front:?}");
    frame(&mut app, &ctx, vec![Event::PointerMoved(hpos2)]);
    for pressed in [true, false, true, false] {
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos: hpos2,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert!(egui::Popup::is_any_open(&ctx), "double-click should open VCH numeric popup");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Event::Text("2.25".into())]);
    frame(&mut app, &ctx, vec![key_event(Key::Enter)]);
    let val_after_dbl = match app.controller.addon_builder().unwrap().value("et_extra_height") {
        Some(SettingValue::Float(v)) => *v,
        _ => val_before_dbl,
    };
    assert!(
        (val_after_dbl - 2.25).abs() < 0.05,
        "double-click numeric VCH popup should set 2.25, got {val_after_dbl}"
    );
    app.controller.cancel();

    // B) Verify TextOnCurve exposes 2 red Start/End dot handles when a curve is selected and dragging updates toc_end_frac
    app.controller.select_objects(&[line_xy_id]).unwrap();
    app.controller.submit("TextOnCurve").unwrap();
    frame(&mut app, &ctx, vec![]);
    let (_, dot_pos, dot_dir, _, end_before) = project_handle(&app, ViewId::LookingDown, "toc_end_frac");
    let dot_dest = dot_pos - dot_dir.normalized() * 24.0;
    frame(&mut app, &ctx, vec![Event::PointerMoved(dot_pos)]);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerButton {
            pos: dot_pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(&mut app, &ctx, vec![Event::PointerMoved(dot_dest)]);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerButton {
            pos: dot_dest,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let end_after = match app.controller.addon_builder().unwrap().value("toc_end_frac") {
        Some(SettingValue::Float(v)) => *v,
        _ => end_before,
    };
    assert!(
        (end_after - end_before).abs() > 0.005,
        "dragging TextOnCurve dot handle must change toc_end_frac ({end_before} -> {end_after})"
    );
    app.controller.cancel();

    // C) Verify Signet, ClayooSignet, ClayooRing, Nautilus, MillWork, MillArea all emit draggable handles
    for (cmd, sel, expected_handle) in [
        ("BuilderSignet", Some(rail_xz_id), "sg_top_width"),
        ("ClayooCreationSignetRing", None, "sds_seal_width"),
        ("ClayooCreationRing", None, "sdr_top_width"),
        ("BuilderNautilusBuilder", Some(body_id), "nau_radius"),
        ("BuilderMillWork", Some(rail_xy_id), "mw_size"),
        ("BuilderMillArea", Some(rail_xy_id), "mla_spacing"),
    ] {
        if let Some(id) = sel {
            app.controller.select_objects(&[id]).unwrap();
        } else {
            app.controller.select_objects(&[]).unwrap();
        }
        app.controller.submit(cmd).unwrap();
        frame(&mut app, &ctx, vec![]);
        let handles = app.controller.addon_session().unwrap().reply.state["builder_handles"]
            .as_array()
            .unwrap();
        assert!(
            handles.iter().any(|v| v["id"] == expected_handle),
            "{cmd} missing expected VCH {expected_handle}"
        );
        app.controller.cancel();
    }

    // D) Verify Signet 2-Shape + CutBottom exposes both Middle Width and Bottom Length Scale VCHs
    app.controller.select_objects(&[rail_xz_id]).unwrap();
    app.controller.submit("BuilderSignet").unwrap();
    app.controller
        .set_builder_value("sg_mode", SettingValue::Str("two_shape".into()))
        .unwrap();
    app.controller
        .set_builder_value("sg_cut_bottom", SettingValue::Bool(true))
        .unwrap();
    app.controller.refresh_builder_preview();
    frame(&mut app, &ctx, vec![]);
    let sig_handles = app.controller.addon_session().unwrap().reply.state["builder_handles"]
        .as_array()
        .unwrap();
    assert!(sig_handles.iter().any(|v| v["id"] == "sg_middle_width"));
    assert!(sig_handles.iter().any(|v| v["id"] == "sg_bottom_length_scale"));
    app.controller.cancel();

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn app_menu_extension_i18n_auto_ring_rail_join_profile_and_object_checker() {
    // Item 1: New add-on commands (`new = true, group = "Builder"`) appear in host.extra_menu_commands
    // and can be invoked alongside the built-in 16 Builder icons.
    let tmp = std::env::temp_dir().join(format!("lamynus-app-7fixes-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let extra_dir = tmp.join("extra_builder");
    fs::create_dir_all(&extra_dir).unwrap();
    fs::write(extra_dir.join("entry.bin"), b"in-process").unwrap();
    fs::write(
        extra_dir.join("lamynus_addon.toml"),
        r#"schema_version = "1.0.0"
id = "extra_builder"
version = "0.1.0"
name = "Extra Builder Test"
type = "add-on"
license = ["SPDX:LGPL-2.1-or-later"]
lamynus_version_min = "0.1.0"
platforms = ["any"]
runtime = "python"
entry = "entry.bin"

[[commands]]
id = "BuilderMeshPattern"
label = "Mesh Pattern"
handler = "mesh_pattern"
new = true
group = "Builder"
"#,
    )
    .unwrap();

    let h = host(&tmp, "vi");
    {
        let mut guard = h.lock().unwrap();
        let (_, extra_zip) =
            build_package(&extra_dir, Some(&lamynus_app::addons::catalog().unwrap()))
                .unwrap_or_else(|e| panic!("{e:?}"));
        let extra_zip_path = tmp.join("extra_builder.zip");
        fs::write(&extra_zip_path, extra_zip).unwrap();
        let res = guard
            .install_zip(
                &extra_zip_path,
                &InstallOptions {
                    enable: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(res.enabled, "{:?}", res.warnings);
        assert_eq!(
            guard.extra_menu_commands("Builder"),
            vec![("BuilderMeshPattern".to_owned(), "Mesh Pattern".to_owned()),
                  ("BuilderBailCreator".to_owned(), "Bail Creator".to_owned()),
                  ("BuilderGallery".to_owned(), "Gallery".to_owned())]
        );
    }

    // Build a document with an XZ Ring Rail, two touching lines, and a closed Mesh box
    let mut doc = Document::with_template_tolerance("7fixes");
    let ring_rail = Entity::new("Ring Rail", Geometry::Curve(closed_circle(10.0, true)), None);
    let rail_id = ring_rail.id;
    let line1 = Entity::new(
        "L1",
        Geometry::Curve(Curve::Line {
            start: [0.0, 0.0, 0.0],
            end: [5.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let line2 = Entity::new(
        "L2",
        Geometry::Curve(Curve::Line {
            start: [5.0, 0.0, 0.0],
            end: [5.0, 5.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let (l1_id, l2_id) = (line1.id, line2.id);
    let closed_box = Entity::new(
        "ClosedBox",
        Geometry::Mesh(lamynus_core::geometry::Mesh {
            vertices: vec![[0., 0., 0.], [4., 0., 0.], [0., 4., 0.], [0., 0., 4.]],
            faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
        None,
    );
    let box_id = closed_box.id;
    doc.entities.insert(rail_id, ring_rail);
    doc.entities.insert(l1_id, line1);
    doc.entities.insert(l2_id, line2);
    doc.entities.insert(box_id, closed_box);

    // Item 2 (Vietnamese mode): check Vi labels appear on Award Ring tabs & fields, and extra Builder monogram renders
    let mut app_vi = MatrixApp::new(doc.clone()).unwrap();
    app_vi.controller.attach_addons(h.clone(), &[]);
    assert_eq!(
        app_vi.controller.extra_menu_commands("Builder"),
        vec!["BuilderMeshPattern".to_owned(), "BuilderBailCreator".to_owned(), "BuilderGallery".to_owned()]
    );
    let ctx_vi = egui::Context::default();
    frame(&mut app_vi, &ctx_vi, vec![]);
    let builder_tab = app_vi.controller.tr().menu("Builder");
    let tab_pos = find_text(&mut app_vi, &ctx_vi, &builder_tab);
    click(&mut app_vi, &ctx_vi, tab_pos);
    frame(&mut app_vi, &ctx_vi, vec![]);
    assert!(
        find_text_opt(&mut app_vi, &ctx_vi, "MP").is_some(),
        "Appended extra Builder command should render a monogram icon in Builder palette"
    );
    app_vi.controller.submit("gvAwardRing").unwrap();
    frame(&mut app_vi, &ctx_vi, vec![]);
    assert!(find_text_opt(&mut app_vi, &ctx_vi, "Viền ngoài").is_some());
    app_vi.controller.cancel();

    // Item 3: Auto-supply existing document Ring Rail when NO selection is active
    app_vi.controller.select_objects(&[]).unwrap();
    for cmd in ["BuilderEternity", "BuilderSignet", "BuilderRaised", "Builder_Rope"] {
        app_vi.controller.submit(cmd).unwrap();
        frame(&mut app_vi, &ctx_vi, vec![]);
        let s = app_vi.controller.addon_session().unwrap();
        let prompt = s.reply.prompt.clone();
        let max_xz_r = s
            .reply
            .preview
            .iter()
            .filter_map(|g| match g {
                lamynus_addon_abi::session::Geo::Mesh { vertices, .. } => Some(vertices),
                _ => None,
            })
            .flatten()
            .map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt())
            .fold(0.0_f64, f64::max);
        assert!(
            max_xz_r >= 9.5 && !prompt.is_empty(),
            "{cmd} should auto-adopt 20 mm (r=10) Ring Rail even with empty selection: max_xz_r={max_xz_r}, prompt={prompt:?}"
        );
        app_vi.controller.cancel();
    }

    // Item 4: Join History is enabled and joins touching curves with a JoinHistory recipe
    assert!(app_vi.controller.is_available("gvJoinHistory"));
    app_vi.controller.select_objects(&[l1_id, l2_id]).unwrap();
    let count_before_join = app_vi.controller.document().entities.len();
    app_vi.controller.submit("gvJoinHistory").unwrap();
    assert_eq!(app_vi.controller.document().entities.len(), count_before_join + 1);
    app_vi.controller.undo().unwrap();

    // Item 5: gvProfile opens BuilderProfile (NOT BuilderFourProfile!)
    assert_eq!(app_vi.controller.addon_code("gvProfile").as_deref(), Some("BuilderProfile"));
    app_vi.controller.submit("gvProfile").unwrap();
    assert_eq!(
        app_vi.controller.addon_session().map(|s| s.code.as_str()),
        Some("BuilderProfile")
    );
    app_vi.controller.cancel();

    // Item 6: Object Checker reports closed mesh as 0 open edges & 0 objects needing repair
    app_vi.controller.select_objects(&[box_id]).unwrap();
    app_vi.controller.submit("BuilderObjectChecker").unwrap();
    let prompt = app_vi.controller.addon_session().unwrap().reply.prompt.clone();
    assert!(
        prompt.contains("0") || prompt.contains("Enter") || prompt.contains("ObjectChecker"),
        "Closed mesh should not falsely report naked edges: {prompt:?}"
    );
    app_vi.controller.submit("").unwrap();
    assert!(app_vi.controller.addon_session().is_none());
    let msgs = app_vi.controller.take_addon_messages().join(" ");
    assert!(
        (msgs.contains("OK") || msgs.contains("Đạt")) && !msgs.contains("PROBLEM") && !msgs.contains("Lỗi") && msgs.contains('0'),
        "Object Checker should report closed mesh OK (0 objects need repair): {msgs:?}"
    );

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn strict_vietnamese_and_english_ui_separation() {
    use lamynus_app::session::{
        is_vietnamese_text, localize_choice_label, localize_command_title, localize_field_label,
    };

    let tmp = std::env::temp_dir().join(format!("lamynus-i18n-strict-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let h = host(&tmp, "en");

    // Exhaustive manifest check in English mode: zero Vietnamese text leaks across all commands/settings/choices.
    {
        let guard = h.lock().unwrap();
        let tr_en = lamynus_addons::i18n::Tr::english();
        assert_eq!(
            localize_command_title(&tr_en, "BuilderPaveDialog", "Auto Pavé"),
            "Auto Pavé"
        );
        for (code, _, label) in guard.bound_commands() {
            let shown = localize_command_title(&tr_en, &code, &label);
            assert!(
                !is_vietnamese_text(&shown),
                "En command title leaked Vietnamese for {code}: {shown:?}"
            );
            if let Some(info) = guard.command_info(&code) {
                for (spec, _) in &info.settings {
                    let fl = localize_field_label(&tr_en, spec);
                    assert!(
                        !is_vietnamese_text(&fl),
                        "En field label leaked Vietnamese for {code}/{}: {fl:?}",
                        spec.key
                    );
                    if let lamynus_addons::settings::Kind::Enum { choices } = &spec.kind {
                        for (idx, ch) in choices.iter().enumerate() {
                            if spec.key == "language" {
                                continue;
                            }
                            let cl = localize_choice_label(&tr_en, spec, idx, ch);
                            assert!(
                                !is_vietnamese_text(&cl),
                                "En choice label leaked Vietnamese for {code}/{}/{ch}: {cl:?}",
                                spec.key
                            );
                        }
                    }
                }
            }
        }
    }

    let mut doc = Document::with_template_tolerance("i18n");
    let rail = Entity::new("Ring Rail", Geometry::Curve(closed_circle(10.0, true)), None);
    let cross1 = Entity::new(
        "Cross1",
        Geometry::Curve(Curve::Line {
            start: [-4.0, 0.0, 0.0],
            end: [4.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let cross2 = Entity::new(
        "Cross2",
        Geometry::Curve(Curve::Line {
            start: [0.0, -4.0, 0.0],
            end: [0.0, 4.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let (rail_id, c1_id, c2_id) = (rail.id, cross1.id, cross2.id);
    doc.entities.insert(rail_id, rail);
    doc.entities.insert(c1_id, cross1);
    doc.entities.insert(c2_id, cross2);

    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(h.clone(), &[]);
    let ctx = egui::Context::default();

    let rendered_texts = |app: &mut MatrixApp| -> Vec<String> {
        frame(app, &ctx, vec![])
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(t) => Some(t.galley.job.text.clone()),
                _ => None,
            })
            .collect()
    };

    let assert_no_vi_ui = |texts: &[String], context: &str| {
        for t in texts {
            if t == "Tiếng Việt" {
                continue;
            }
            assert!(
                !is_vietnamese_text(t),
                "English UI in {context} leaked Vietnamese text: {t:?}"
            );
            assert!(
                !t.contains("khe ") && !t.contains(" viên") && !t.contains("vật"),
                "English UI in {context} leaked Vietnamese snippet: {t:?}"
            );
        }
    };

    // --- 1. English mode checks ---
    let main_en = rendered_texts(&mut app);
    assert!(main_en.iter().any(|t| t == "File"));
    assert!(main_en.iter().any(|t| t == "Builder"));
    assert_no_vi_ui(&main_en, "main chrome");

    // Open Tools -> Add-ons… in English
    let tools_pos = find_text(&mut app, &ctx, "Tools");
    click(&mut app, &ctx, tools_pos);
    let addons_btn = find_text(&mut app, &ctx, "Add-ons…");
    click(&mut app, &ctx, addons_btn);
    let addons_en = rendered_texts(&mut app);
    assert!(addons_en.iter().any(|t| t == "Search:"));
    assert!(addons_en.iter().any(|t| t == "Install from Disk…"));
    assert!(addons_en.iter().any(|t| t == "Language"));
    assert_no_vi_ui(&addons_en, "Add-ons window");

    // Check key complex builders in English mode (including Award Ring all 3 steps, Eternity, Signet, Knot, FreeFormKnot, Pattern)
    app.controller.select_objects(&[c1_id, c2_id]).unwrap();
    for cmd in [
        "BuilderEternity",
        "BuilderSignet",
        "BuilderKnot",
        "BuilderFreeFormKnot",
        "BuilderPatternBuilder",
        "BuilderAwardRingBuilder",
    ] {
        app.controller.submit(cmd).unwrap();
        let t0 = rendered_texts(&mut app);
        assert_no_vi_ui(&t0, cmd);
        if cmd == "BuilderAwardRingBuilder" {
            for step in ["2. Profile, Starburst & Bezel", "3. Text and Artwork"] {
                let p = find_text(&mut app, &ctx, step);
                click(&mut app, &ctx, p);
                let ts = rendered_texts(&mut app);
                assert_no_vi_ui(&ts, step);
            }
        }
        app.controller.cancel();
    }

    // --- 2. Switch runtime setting to Vietnamese and verify Vi chrome + panels ---
    {
        let mut guard = h.lock().unwrap();
        guard.set_setting("lamynus_matrix", "language", "vi").unwrap();
    }
    app.controller.refresh_addon_names(&[]);

    let main_vi = rendered_texts(&mut app);
    for expected in ["Tệp", "Xem", "Công cụ", "Trợ giúp", "Dựng mẫu", "Tìm:", "Cài từ máy…", "Ngôn ngữ"] {
        assert!(
            main_vi.iter().any(|t| t == expected),
            "Vietnamese mode missing expected label {expected:?}"
        );
    }
    for forbidden in ["Search:", "Install from Disk…", "Lamynus language", "Applies immediately"] {
        assert!(
            !main_vi.iter().any(|t| t == forbidden),
            "Vietnamese mode leaked English label {forbidden:?}"
        );
    }

    for cmd in [
        "BuilderEternity",
        "BuilderSignet",
        "BuilderKnot",
        "BuilderFreeFormKnot",
        "BuilderAwardRingBuilder",
    ] {
        app.controller.submit(cmd).unwrap();
        let texts = rendered_texts(&mut app);
        assert!(texts.iter().any(|t| t == "✔ Tạo"), "{cmd} missing Vi ✔ Tạo");
        assert!(texts.iter().any(|t| t == "✖ Huỷ"), "{cmd} missing Vi ✖ Huỷ");
        for forbidden in ["✔ Apply", "✖ Cancel", "Gem List (mm)", "Outer Rail", "Knot Grid (Left: X, Right: L)"] {
            assert!(
                !texts.iter().any(|t| t == forbidden),
                "Vietnamese {cmd} leaked English label {forbidden:?}"
            );
        }
        app.controller.cancel();
    }

    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn all_builder_menu_outputs_commit_and_undo_from_icon_and_cmd() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-results-{}", uuid::Uuid::new_v4()));
    let h = host(&tmp, "en");
    let mut doc = Document::with_template_tolerance("builder results");
    let circle = Entity::new("circle", Geometry::Curve(closed_circle(6., false)), None);
    let line = |y: f64| {
        Entity::new(
            "cross",
            Geometry::Curve(Curve::Line {
                start: [-6., -y, 0.],
                end: [6., y, 0.],
                domain: [0., 1.],
            }),
            None,
        )
    };
    let (a, b) = (line(6.), line(-6.));
    let (cid, aid, bid) = (circle.id, a.id, b.id);
    for item in [circle, a, b] {
        doc.entities.insert(item.id, item);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.attach_addons(h, &[]);
    for &code in menu_catalog::BUILDER.iter().chain(["BuilderBailCreator", "BuilderGallery"].iter()) {
        let picks: &[_] = match code {
            "Builder_Rope" | "TextOnCurve" | "BuilderMillWork" | "BuilderMillWorkC" => &[aid],
            "BuilderFreeFormKnot" => &[aid, bid],
            "BuilderPatternBuilder" | "BuilderNautilusBuilder" | "BuilderGallery" => &[cid],
            _ => &[],
        };
        let mut previous = None;
        for icon in [true, false] {
            c.select_objects(picks).unwrap();
            if icon {
                let target = c.icon_target(code, None).unwrap();
                c.run_addon_command(&target.command).unwrap();
            } else {
                c.submit(code).unwrap();
            }
            if matches!(code, "BuilderSignet" | "BuilderEternity") {
                assert_eq!(
                    c.addon_session().unwrap().reply.state["awaiting_start"],
                    true
                );
                if code == "BuilderEternity" {
                    c.submit("RingWidth=4").unwrap();
                }
                c.submit("Start").unwrap();
            }
            c.refresh_builder_preview();
            let s = c.addon_session().unwrap();
            assert!(
                !s.reply.preview.is_empty() || !s.reply.preview_transforms.is_empty(),
                "{code} {}",
                s.reply.prompt
            );
            let before = c.coordinator().undo_len();
            c.submit("").unwrap_or_else(|e| panic!("{code}: {e}"));
            assert!(c.addon_session().is_none(), "{code}");
            let count = c.document().entities.len() - 3;
            assert!(count > 0, "{code}");
            if code == "BuilderMillArea" {
                assert_eq!(count, 1);
                assert!(
                    c.document()
                        .entities
                        .values()
                        .all(|e| matches!(e.geometry, Geometry::Curve(_)))
                );
            }
            if let Some(first) = previous {
                assert_eq!(count, first, "{code}");
            }
            previous = Some(count);
            assert_eq!(c.coordinator().undo_len(), before + 1, "{code}");
            c.undo().unwrap();
            assert_eq!(c.document().entities.len(), 3, "{code}");
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn start_profile_preview_and_reopen_knot_across_windows() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-styles-{}", uuid::Uuid::new_v4()));
    let h = host(&tmp, "en");
    let open = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("styles")).unwrap();
        app.set_dock_layout_path(Some(tmp.join("dock.json")));
        app.controller.attach_addons(h.clone(), &[]);
        let ctx = egui::Context::default();
        frame(&mut app, &ctx, vec![]);
        (app, ctx)
    };
    let (mut app, ctx) = open();
    app.controller.submit("gvSignet").unwrap();
    let start = find_text(&mut app, &ctx, "Start");
    assert!(
        app.controller
            .addon_session()
            .unwrap()
            .reply
            .preview
            .is_empty()
    );
    click(&mut app, &ctx, start);
    frame(&mut app, &ctx, vec![]);
    let preview = |app: &MatrixApp| {
        serde_json::to_vec(&app.controller.addon_session().unwrap().reply.preview).unwrap()
    };
    let original = preview(&app);
    assert!(
        !app.controller
            .addon_session()
            .unwrap()
            .reply
            .preview
            .is_empty()
    );
    let oval = find_text(&mut app, &ctx, "Oval");
    click(&mut app, &ctx, oval);
    let square = find_text(&mut app, &ctx, "Square");
    frame(&mut app, &ctx, vec![Event::PointerMoved(square)]);
    frame(&mut app, &ctx, vec![]);
    assert!(preview(&app) != original);
    assert_eq!(
        app.controller
            .addon_builder()
            .unwrap()
            .value("sg_top_profile"),
        Some(&SettingValue::Str("oval".into()))
    );
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(Pos2::new(800., 250.))],
    );
    frame(&mut app, &ctx, vec![]);
    assert!(preview(&app) == original);
    app.controller.cancel();
    assert!(app.controller.document().entities.is_empty());

    app.controller.submit("Knot").unwrap();
    app.controller.submit("SizeX=23").unwrap();
    let regular = preview(&app);
    app.controller.submit("Grid=XLX/XXL").unwrap();
    let edited = preview(&app);
    assert!(edited != regular);
    frame(&mut app, &ctx, vec![]);
    let save = find_text(&mut app, &ctx, "Save");
    click(&mut app, &ctx, save);
    assert!(tmp.join("BuilderKnot-styles.json").exists());
    drop(app);
    let (mut app, ctx) = open();
    app.controller.submit("Knot").unwrap();
    frame(&mut app, &ctx, vec![]);
    let menu = find_text(&mut app, &ctx, "Open");
    click(&mut app, &ctx, menu);
    let item = find_text(&mut app, &ctx, "knot-1");
    click(&mut app, &ctx, item);
    let b = app.controller.addon_builder().unwrap();
    assert_eq!(
        b.value("knot_grid"),
        Some(&SettingValue::Str("XLX/XXL".into()))
    );
    assert_eq!(b.value("knot_size_x"), Some(&SettingValue::Float(23.)));
    assert!(preview(&app) == edited);
    let reset = find_text(&mut app, &ctx, "Reset Grid");
    click(&mut app, &ctx, reset);
    let b = app.controller.addon_builder().unwrap();
    assert_eq!(b.value("knot_grid"), Some(&SettingValue::Str(String::new())));
    assert_eq!(b.value("knot_size_x"), Some(&SettingValue::Float(23.)));
    assert!(preview(&app) == regular, "Reset must restore the regular strand");
    app.controller.submit("Style=knot-1").unwrap();
    assert!(preview(&app) == edited);
    app.controller.submit("Grid=").unwrap();
    assert!(preview(&app) == regular, "CMD and Reset Grid should agree");
    assert!(app.controller.document().entities.is_empty());
    assert_eq!(app.controller.coordinator().undo_len(), 0);
    app.controller.cancel();
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn raised_band_update_text_then_ring_uses_picked_surface() {
    let tmp = std::env::temp_dir().join(format!("lamynus-raised-{}", uuid::Uuid::new_v4()));
    let mut doc = Document::with_template_tolerance("picked surface");
    let surface = lamynus_core::geometry::NurbsSurface {
        degree: [1, 1],
        size: [2, 2],
        poles: vec![[-20.,-5.,30.],[-20.,5.,30.],[20.,-5.,30.],[20.,5.,30.]],
        weights: vec![1.; 4],
        knots: [vec![0.,0.,1.,1.], vec![0.,0.,1.,1.]],
        domain: [[0.,1.], [0.,1.]],
        periodic: [false,false],
        reversed: false,
    };
    let s = Entity::new("surface", Geometry::Surface(surface), None);
    let id = s.id;
    doc.entities.insert(id, s);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(host(&tmp, "en"), &[]);
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("gvBuilderRaisedBand").unwrap();
    app.controller.submit("PickSurface=true").unwrap();
    app.controller.submit("Text=AB").unwrap();
    assert!(app.controller.submit("UpdateRing").is_err());
    frame(&mut app, &ctx, vec![]);
    let text = find_text(&mut app, &ctx, "Update Text");
    click(&mut app, &ctx, text);
    let flat = &app.controller.addon_session().unwrap().reply;
    assert_eq!(flat.state["can_accept"], false);
    assert!(!flat.preview.is_empty());
    let ring = find_text(&mut app, &ctx, "Update Ring");
    click(&mut app, &ctx, ring);
    assert!(app.controller.addon_session().unwrap().reply.preview.is_empty());
    app.controller.select_objects(&[id]).unwrap();
    frame(&mut app, &ctx, vec![]);
    let result = &app.controller.addon_session().unwrap().reply;
    assert_eq!(result.state["can_accept"], true);
    assert!(result.preview.iter().any(|g| matches!(g, lamynus_addon_abi::session::Geo::Mesh {vertices,..}
        if vertices.iter().all(|p| p[2] > 29.) && vertices.iter().any(|p| p[2] > 30.))));
    app.controller.submit("").unwrap();
    assert!(app.controller.document().entities.len() > 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
    assert!(app.controller.document().entities.contains_key(&id));
    fs::remove_dir_all(tmp).unwrap();
}
