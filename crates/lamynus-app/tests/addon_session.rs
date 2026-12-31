// SPDX-License-Identifier: LGPL-2.1-or-later
//! Interactive add-on commands through the real controller: start from CMD, menu code and
//! typed alias; command-line sub-options; clicked and typed points; preview without document
//! objects; one transaction on finish; Esc cancels; another command closes the session.
use lamynus_addon_abi::session::{Interactive, session_json};
use lamynus_addons::host::{Host, HostConfig, InstallOptions, Startup, build_package};
use lamynus_addons::manifest::RuntimeKind;
use lamynus_addons::runtime::{LoadRequest, Runtime};
use lamynus_app::addons::FeatureName;
use lamynus_app::session::{Controller, InvocationOrigin};
use lamynus_core::budget::Limits;
use lamynus_core::geometry::{Curve, Geometry};
use lamynus_core::model::Document;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
#[cfg(feature="test-fixtures")]
#[path="addon_session/menu_finish.rs"]
mod menu_finish;

/// Runs the real add-on package code in-process through the same JSON boundary as the DLL.
struct InProcess;
impl Runtime for InProcess {
    fn load(&mut self, req: &LoadRequest) -> Result<Vec<String>, String> {
        Ok(req.manifest.commands.iter().map(|c| c.id.clone()).collect())
    }
    fn unload(&mut self, _id: &str) {}
    fn session(&mut self, _id: &str, event: &[u8]) -> Result<Vec<u8>, String> {
        let (code, out) = session_json::<lamynus_matrix::Matrix>(event);
        if code == 0 {
            Ok(out)
        } else {
            Err(String::from_utf8_lossy(&out).into())
        }
    }
}

struct RecordingRuntime(Arc<Mutex<Vec<lamynus_addon_abi::session::Event>>>);
impl Runtime for RecordingRuntime {
    fn load(&mut self, req: &LoadRequest) -> Result<Vec<String>, String> {
        Ok(req.manifest.commands.iter().map(|c| c.id.clone()).collect())
    }
    fn unload(&mut self, _id: &str) {}
    fn session(&mut self, _id: &str, event: &[u8]) -> Result<Vec<u8>, String> {
        self.0.lock().unwrap().push(serde_json::from_slice(event).map_err(|e| e.to_string())?);
        let (code, out) = session_json::<lamynus_matrix::Matrix>(event);
        if code == 0 { Ok(out) } else { Err(String::from_utf8_lossy(&out).into()) }
    }
}

struct MixedHistoryReply { delete_parent: bool }
impl Runtime for MixedHistoryReply {
    fn load(&mut self, req: &LoadRequest) -> Result<Vec<String>, String> {
        Ok(req.manifest.commands.iter().map(|c| c.id.clone()).collect())
    }
    fn unload(&mut self, _id: &str) {}
    fn session(&mut self, _id: &str, event: &[u8]) -> Result<Vec<u8>, String> {
        use lamynus_addon_abi::session::{Event, Geo, RecordUpdate, Reply, TransformOp};
        let event: Event = serde_json::from_slice(event).map_err(|e| e.to_string())?;
        let matrix = [1., 0., 0., 0., 0., 1., 0., 1., 0., 0., 1., 0., 0., 0., 0., 1.];
        let reply = Reply { done: true, create: vec![Geo::Point { point: [8., 2., 0.] }],
            transform: Some(TransformOp { matrices: vec![matrix], keep_original: false, per_object: vec![] }),
            records: vec![RecordUpdate { id: event.selection.first().ok_or("selection")?.id.clone(), record: serde_json::json!({"label": "fixture"}) }],
            delete: if self.delete_parent { vec![event.selection.first().ok_or("selection")?.id.clone()] } else { vec![] },
            ..Default::default() };
        serde_json::to_vec(&reply).map_err(|e| e.to_string())
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(feature = "occt-brep")]
fn calculate_gold(c: &mut Controller) -> lamynus_core::Result<()> {
    c.set_metal_panel_material(Some(lamynus_core::metal_weight::DEFAULT_MATERIAL_ID))?;
    c.submit("Calculate")
}

pub fn features() -> Vec<(String, Option<String>)> {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../assets/features.json")).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["id"].as_str().unwrap().to_owned(),
                f["command"].as_str().map(str::to_owned),
            )
        })
        .collect()
}

fn host(tmp: &Path) -> Arc<Mutex<Host>> {
    host_with(tmp, &[])
}

#[test]
fn settings_menu_and_matrix_command_names_resolve_with_and_without_the_package() {
    check_settings_menu(host);
}

#[cfg(all(feature = "occt-brep", windows))]
#[test]
#[ignore = "requires LAMYNUS_TEST_MATRIX_DLL pointing to the freshly built native add-on"]
fn settings_menu_with_installed_matrix_dll() {
    check_settings_menu(native_matrix_host);
}

#[test]
fn settings_menu_clay_bezel_viewport_disc_and_arrow_edit_the_builder() {
    use eframe::egui::{self, Event, Pos2};
    use lamynus_scene::{camera::{Camera, Viewport}, workspace::ViewId};
    let tmp = std::env::temp_dir().join(format!("lamynus-clay-vch-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::new("Clayoo handles");
    let gem = lamynus_core::gem::GemRecord::new(lamynus_core::gem::GemSpec::oval(5., 5., 2.).unwrap()).entity(None).unwrap();
    let gem_id = gem.id;
    doc.entities.insert(gem_id, gem);
    let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, c)| FeatureName {id, command: c.as_deref()}).collect();
    app.controller.attach_addons(host(&tmp), &names);
    app.controller.select_objects(&[gem_id]).unwrap();
    app.controller.submit("ClayBezel").unwrap();
    app.controller.submit("SeatLength=0.8").unwrap();
    app.controller.submit("SeatAngle=0").unwrap();
    app.controller.submit("DomeHeight=0.25").unwrap();
    let view = ViewId::ThroughFinger;
    app.controller.workspace.active = view;
    let camera = Camera::orthographic([0., -100., 0.], [0.;3], [0.,0.,1.], 6.).unwrap();
    app.controller.workspace.views.get_mut(&view).unwrap().camera = camera.clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO, egui::vec2(1440., 960.))), ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    let rect = app.view_rects[&view];
    let vp = Viewport { origin: [rect.min.x as f64, rect.min.y as f64],
        size: [rect.width() as f64, rect.height() as f64] };
    let project = |p| { let s = camera.project(p, vp).unwrap().unwrap().screen; Pos2::new(s[0] as f32, s[1] as f32) };
    for seat in [true, false] {
        let state = &app.controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
        let vector = |key: &str| serde_json::from_value::<[f64; 3]>(state[key].clone()).unwrap();
        let origin = vector("origin");
        let axis = vector("outward");
        let shoulder = vector("shoulder");
        let at = |r: f64, z: f64| std::array::from_fn(|i| origin[i] + r*axis[i] + if i==2 {z} else {0.});
        let (from, to) = if seat { (at(-0.8,0.), at(-0.6,-0.8)) } else {
            ([shoulder[0], shoulder[1], shoulder[2]+0.25], [shoulder[0], shoulder[1], shoulder[2]+0.75])
        };
        let (start, end) = (project(from), project(to));
        assert!(rect.contains(start) && rect.contains(end));
        let button = |pos, pressed| Event::PointerButton {pos, pressed, button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE};
        frame(&mut app, vec![Event::PointerMoved(start)]);
        frame(&mut app, vec![button(start, true)]);
        frame(&mut app, vec![Event::PointerMoved(end)]);
        frame(&mut app, vec![button(end, false)]);
        let s = &app.controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
        assert!((s["angle"].as_f64().unwrap() - 53.130102).abs() < 0.01, "{s}");
        assert!((s["length"].as_f64().unwrap() - 1.).abs() < 0.001);
        assert!((s["dome"].as_f64().unwrap() - if seat {0.25} else {0.75}).abs() < 0.001);
    }
    let state = &app.controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
    let mut crest: [f64; 3] = serde_json::from_value(state["shoulder"].clone()).unwrap();
    crest[2] += state["dome"].as_f64().unwrap();
    let pos = project(crest);
    frame(&mut app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false, true, false] {
        frame(&mut app, vec![Event::PointerButton {pos, pressed, button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE}]);
    }
    assert!(egui::Popup::is_any_open(&ctx), "double-click opens the handle editor");
    frame(&mut app, vec![]);
    frame(&mut app, vec![Event::Text("0.58".into())]);
    let editing = &app.controller.addon_session().expect("typing edits the field").reply.state;
    assert!((editing["clay_bezel_handles"]["dome"].as_f64().unwrap() - 0.58).abs() < 1e-6,
        "dome input did not reach the field: {editing}, draft {}", app.transcript.draft());
    frame(&mut app, vec![Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true,
        repeat: false, modifiers: egui::Modifiers::NONE }]);
    let state = &app.controller.addon_session().expect("editing a handle keeps the builder open").reply.state;
    assert!((state["clay_bezel_handles"]["dome"].as_f64().unwrap() - 0.58).abs() < 1e-6, "{state}");
    let oblique=Camera::orthographic([7.,-14.,8.],[0.;3],[0.,0.,1.],8.).unwrap();
    app.controller.workspace.views.get_mut(&view).unwrap().camera=oblique.clone();
    for (tip,name,other) in [("seat_height_tip","lip",None),("top_tip","top",None),
        ("base_tip","base",None),("bottom_disc","height",Some("lean_angle"))] {
        frame(&mut app,vec![]);frame(&mut app,vec![]);
        let h=&app.controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
        let d=&h["dimensions"];
        let point:[f64;3]=serde_json::from_value(if matches!(tip,"top_tip"|"base_tip"){d[tip][0].clone()}else{d[tip].clone()}).unwrap();
        let axis:[f64;3]=serde_json::from_value(if matches!(tip,"top_tip"|"base_tip"){d[tip][1].clone()}else{h["up"].clone()}).unwrap();
        let before=d[name].as_f64().unwrap();
        let other_before=other.map(|key|d[key].as_f64().unwrap());
        let screen=|p|{let s=oblique.project(p,vp).unwrap().unwrap().screen;Pos2::new(s[0] as f32,s[1] as f32)};
        let from=screen(point);
        let to=screen(std::array::from_fn(|i|point[i]+axis[i]*0.3));
        let button=|pos,pressed|Event::PointerButton{pos,pressed,button:egui::PointerButton::Primary,modifiers:egui::Modifiers::NONE};
        frame(&mut app,vec![Event::PointerMoved(from)]);frame(&mut app,vec![button(from,true)]);
        frame(&mut app,vec![Event::PointerMoved(to)]);frame(&mut app,vec![button(to,false)]);
        let next=&app.controller.addon_session().unwrap().reply.state["clay_bezel_handles"]["dimensions"];
        let expected=if name=="height"{before-0.3}else{before+0.3};
        assert!((next[name].as_f64().unwrap()-expected).abs()<0.004,"{name} {next}");
        if let Some(key)=other {assert_ne!(next[key].as_f64(),other_before);}
    }
    app.controller.cancel();
    assert_eq!(app.controller.document().entities.len(), 1);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

fn check_settings_menu(open: fn(&Path) -> Arc<Mutex<Host>>) {
    let tmp = std::env::temp_dir().join(format!("lamynus-settings-menu-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut document = Document::new("Settings");
    let mut gem = lamynus_core::gem::GemRecord::new(lamynus_core::gem::GemSpec::oval(6., 3., 2.).unwrap())
        .entity(None).unwrap();
    gem.placement = lamynus_core::geometry::Transform([
        [0., -1., 0., 20.], [1., 0., 0., 5.], [0., 0., 1., 2.], [0., 0., 0., 1.],
    ]);
    let gem_id = gem.id;
    document.entities.insert(gem_id, gem);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, command)| FeatureName {
        id, command: command.as_deref(),
    }).collect();
    let commands = [
        "gvHeadBuilder", "gvBezelBuilder", "ClayBezel", "gvPullToRail", "gvBezelCutter",
        "gvProngAdder", "gvProngEditor", "gvProngOnSurface", "gvOrientOnSurface",
        "gvMetalPiece", "gvBeadOnCrv", "gvChannelBorder",
    ];
    let menu = lamynus_app::menu_catalog::SETTING;
    assert_eq!(menu.len(), commands.len());
    for (&icon, name) in menu.iter().zip(commands) {
        let target = controller.icon_target(icon, None).unwrap();
        assert_eq!(target.enabled, name != "ClayBezel", "{icon}");
        if target.enabled {
            assert_eq!(Controller::resolve_alias(name), Some(icon), "{name}");
        }
    }
    controller.attach_addons(open(&tmp), &names);
    {
        let host = controller.addon_host().unwrap().lock().unwrap();
        assert!(host.command_info("TSClayBezel").is_some(), "installed commands: {:?}",
            host.list().iter().map(|row| (&row.id, &row.status, row.commands.len(), row.commands.first())).collect::<Vec<_>>());
    }
    let bezel = controller.icon_target("BuilderBezel", None).unwrap();
    assert!(bezel.enabled);
    if bezel.addon {
        assert_eq!(controller.addon_code("gvBezel").as_deref(), Some("BuilderBezel"));
    } else {
        assert_eq!(Controller::resolve_alias("gvBezel"), Some("BuilderBezel"));
    }
    for (&icon, name) in menu.iter().zip(commands) {
        let target = controller.icon_target(icon, None).unwrap();
        assert!(target.enabled, "{icon}: {:?}", controller.addon_host().unwrap().lock().unwrap().log);
        if target.addon {
            // The Clayoo Bezel icon runs the add-on's TSClay Bezel.
            let code = if icon == "ClayooCreationClayooBezel" { "TSClayBezel" } else { icon };
            assert_eq!(controller.addon_code(name).as_deref(), Some(code), "{name}");
        } else {
            assert_eq!(Controller::resolve_alias(name), Some(icon), "{name}");
        }
    }
    let before = controller.document().entities.clone();
    for origin in [InvocationOrigin::Menu, InvocationOrigin::Cmd] {
        controller.select_objects(&[gem_id]).unwrap();
        match origin {
            InvocationOrigin::Menu => {
                let icon = controller.icon_target("ClayooCreationClayooBezel", None).unwrap();
                controller.dispatch(&icon.command, origin).unwrap();
            }
            _ => { controller.submit("ClayBezel").unwrap(); }
        }
        let session = controller.addon_session().expect("Clayoo Bezel");
        assert!(!session.lines.is_empty(), "{}", session.reply.prompt);
        let state = &controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
        let scale = 6f64.hypot(3.) / 3.;
        if origin == InvocationOrigin::Menu {
            assert!((state["length"].as_f64().unwrap() - 0.4 * scale).abs() < 1e-7);
            assert!((state["dome"].as_f64().unwrap() - 0.25 * scale).abs() < 1e-7);
        }
        controller.submit("SeatLength=0.5").unwrap();
        controller.submit("SeatAngle=30").unwrap();
        controller.submit("DomeHeight=0.65").unwrap();
        let state = &controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
        assert_eq!((state["length"].as_f64(), state["angle"].as_f64(), state["dome"].as_f64()),
            (Some(0.5), Some(30.), Some(0.65)));
        assert_eq!(controller.document().entities, before);
        controller.submit("").unwrap();
        assert_eq!(controller.document().entities.len(), before.len() + 1);
        let bezel = controller.document().entities.values().find(|e| e.id != gem_id).unwrap();
        let Geometry::Mesh(mesh) = &bezel.geometry else { panic!("expected a bezel mesh") };
        let extent = |i: usize| mesh.vertices.iter().map(|p| p[i])
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let (xmin, xmax) = extent(0);
        let (ymin, ymax) = extent(1);
        assert!(((xmin + xmax) * 0.5 - 20.).abs() < 1e-6);
        assert!(((ymin + ymax) * 0.5 - 5.).abs() < 1e-6);
        assert!(ymax - ymin > xmax - xmin + 2.);
        assert!((extent(2).1 - (2. + 0.3 + 0.65)).abs() < 1e-7);
        assert_eq!(lamynus_core::gem::gem_record(&controller.document().entities[&gem_id]),
            lamynus_core::gem::gem_record(&before[&gem_id]));
        let style = controller.document().entities[&gem_id]
            .extension(lamynus_core::model::SETTING_STYLES_SLOT).unwrap();
        let styles: serde_json::Value = serde_json::from_str(&style.payload).unwrap();
        assert!(styles["TSClayBezel"].is_object());
        controller.undo().unwrap();
        assert_eq!(controller.document().entities, before);
    }
    controller.select_objects(&[]).unwrap();
    controller.submit("ClayBezel").unwrap();
    controller.submit("DomeHeight=0.42").unwrap();
    controller.select_objects(&[gem_id]).unwrap();
    controller.refresh_addon_session();
    let state = &controller.addon_session().unwrap().reply.state["clay_bezel_handles"];
    assert!((state["length"].as_f64().unwrap() - 0.5).abs() < 1e-7);
    assert_eq!(state["dome"].as_f64(), Some(0.42));
    controller.cancel();
    assert_eq!(controller.document().entities, before);
    drop(controller);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn matrix_addon_gem_menu_routes_to_host_builders() {
    use lamynus_app::session::{gem_cluster::ClusterTool, gem_edits::GemEditsTool,
        gem_pave::PaveTool, gem_placement::GemPlacementTool};
    let tmp = std::env::temp_dir().join(format!("lamynus-gem-routing-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut document = Document::with_template_tolerance("gem routing");
    let gem = lamynus_core::gem::GemRecord::new(lamynus_core::gem::GemSpec::round(4., 2.48).unwrap()).entity(None).unwrap();
    let gem_id = gem.id;
    document.entities.insert(gem_id, gem);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.attach_addons(host(&tmp), &names);
    controller.dispatch("BuilderGemCountOnCrv", InvocationOrigin::Menu).unwrap();
    assert_eq!(controller.gem_placement_session().unwrap().tool, GemPlacementTool::CountOnCurve);
    controller.gem_placement_cancel();
    controller.dispatch("BuilderHalo", InvocationOrigin::Menu).unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().tool, ClusterTool::Halo);
    controller.gem_cluster_cancel();
    controller.submit("_gvHaloBuilder _Spacing=_0.45").unwrap();
    let lamynus_app::session::gem_cluster::LayoutKind::Halo(params) = &controller.gem_cluster_session().unwrap().kind else { panic!("Halo panel") };
    assert!((params.spacing_mm - 0.45).abs() < 1e-9);
    assert!(controller.addon_session().is_none());
    controller.gem_cluster_cancel();
    controller.dispatch("_gvTaperBagChannel", InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_cluster_session().unwrap().tool, ClusterTool::Channel);
    assert!(controller.addon_session().is_none());
    controller.gem_cluster_cancel();
    controller.dispatch("BuilderPaveSphere", InvocationOrigin::Menu).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().tool, PaveTool::Sphere);
    controller.gem_pave_cancel();
    controller.dispatch("BuilderGemMap", InvocationOrigin::Menu).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().tool, GemEditsTool::Map);
    controller.gem_edits_cancel();
    let before = controller.document().entities.clone();
    controller.submit("_gvGemMap _Enter").unwrap();
    assert!(controller.gem_edits_session().is_none());
    assert_eq!(controller.document().entities, before);
    assert!(controller.submit("_gvGemMap _Enter _Density=3").is_err());
    assert!(controller.gem_edits_session().is_none());
    controller.dispatch("BuilderEmerald", InvocationOrigin::Menu).unwrap();
    assert!(controller.gem_session().is_some());
    controller.gem_cancel();
    controller.submit("_gvEmerald _Length=_8").unwrap();
    assert_eq!(controller.gem_session().unwrap().tool, lamynus_app::session::gem::GemTool::Emerald);
    assert!((controller.gem_session().unwrap().spec().unwrap().length_mm - 8.).abs() < 1e-9);
    controller.gem_cancel();
    controller.select_objects(&[gem_id]).unwrap();
    controller.dispatch("_gvGemPositioner", InvocationOrigin::F6).unwrap();
    assert_eq!(controller.gem_session().unwrap().tool, lamynus_app::session::gem::GemTool::Positioner);
    assert!(controller.addon_session().is_none());
    controller.gem_cancel();
    drop(controller);
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn ring_rail_addon_and_direct_share_sizes_front_placement_and_undo() {
    for (system, size, expected_diameter) in [("vnm", 18., 18.), ("vnm_circumference", 56.548667764616276, 18.), ("us", 7.25, 17.53), ("iso", 56.548667764616276, 18.),
        ("diameter", 18., 18.), ("diameter_inches", 0.75, 19.05), ("circumference_inches", 2.2, 2.2 * 25.4 / std::f64::consts::PI)] {
        let tmp = std::env::temp_dir().join(format!("lamynus-rail-parity-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut addon = Controller::new(Document::with_template_tolerance("rail addon"), Limits::default()).unwrap();
        let feats = features();
        let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
        addon.attach_addons(host(&tmp), &names);
        for icon in ["TopIconRingRail", "BuilderRingRail"] {
            let target = addon.icon_target(icon, None).unwrap();
            assert!(target.addon && target.enabled);
            assert_eq!(target.command, "BuilderRingRail");
            addon.run_addon_command(&target.command).unwrap();
            assert_eq!(addon.addon_session().unwrap().code, "BuilderRingRail");
            assert_eq!(addon.addon_builder().unwrap().value("rr_size_system"), Some(&lamynus_addons::settings::SettingValue::Str("vnm".into())));
            addon.cancel_addon_session();
            addon.cancel_addon_builder();
            assert!(addon.document().entities.is_empty());
            assert_eq!(addon.coordinator().undo_len(), 0);
        }
        addon.submit("gvRingRail").unwrap();
        assert!(addon.addon_session().is_some());
        assert_eq!(addon.addon_session().unwrap().code, "BuilderRingRail");
        addon.submit(&format!("SizeSystem={system}")).unwrap();
        if system == "diameter" {
            addon.submit("RingSize=16").unwrap();
            addon.submit(&format!("Diameter={size}mm")).unwrap();
        } else {
            addon.submit(&format!("RingSize={size}")).unwrap();
        }
        for command in ["CenterX=2", "CenterY=-3", "CenterZ=4"] { addon.submit(command).unwrap(); }
        assert!(addon.document().entities.is_empty());
        assert_eq!(addon.coordinator().undo_len(), 0);
        assert!(!addon.addon_session().unwrap().lines.is_empty());
        addon.submit("").unwrap();
        let addon_geometry = addon.document().entities.values().next().unwrap().geometry.clone();

        let mut direct = Controller::new(Document::with_template_tolerance("rail direct"), Limits::default()).unwrap();
        for icon in ["TopIconRingRail", "BuilderRingRail"] {
            let target = direct.icon_target(icon, None).unwrap();
            assert!(!target.addon && target.enabled);
            direct.dispatch(&target.command, InvocationOrigin::Menu).unwrap();
            assert_eq!(direct.builder().unwrap().kind(), lamynus_core::builder::BuilderKind::RingRail);
            direct.builder_cancel();
        }
        direct.submit("RingRail").unwrap();
        assert!(direct.builder_is_open());
        direct.submit(&format!("SizeSystem={system}")).unwrap();
        if system == "diameter" { direct.submit(&format!("Diameter={size}")).unwrap(); }
        else { direct.submit(&format!("RingSize={size}")).unwrap(); }
        for command in ["CenterX=2mm", "CenterY=-3mm", "CenterZ=4mm"] { direct.submit(command).unwrap(); }
        let preview = direct.builder().unwrap().preview().unwrap().geometry.clone();
        assert!(direct.document().entities.is_empty());
        assert_eq!(direct.coordinator().undo_len(), 0);
        direct.submit("").unwrap();
        let direct_geometry = &direct.document().entities.values().next().unwrap().geometry;
        assert_eq!(direct_geometry, &preview);
        assert_eq!(direct_geometry, &addon_geometry);
        let Geometry::Curve(Curve::Circle { center, x, y, radius, .. }) = direct_geometry else { panic!("circle") };
        assert_eq!((*center, *x, *y), ([2., -3., 4.], [0., 0., 1.], [1., 0., 0.]));
        assert!((2. * radius - expected_diameter).abs() < 1e-9, "{system} size {size}: got {}, expected {expected_diameter}", 2. * radius);
        for controller in [&mut direct, &mut addon] {
            assert_eq!(controller.coordinator().undo_len(), 1);
            controller.undo().unwrap();
            assert!(controller.document().entities.is_empty());
            controller.redo().unwrap();
            assert_eq!(controller.document().entities.values().next().unwrap().geometry, addon_geometry);
        }
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn ring_rail_both_routes_record_f6_history_and_reopen_in_mm_or_inches() {
    use lamynus_core::{geometry::Unit, transaction::Cancellation};
    for addon_route in [false, true] { for page_unit in [Unit::Millimeter, Unit::Inch] {
        let tmp = std::env::temp_dir().join(format!("lamynus-rail-edit-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut document = Document::with_template_tolerance("rail edit");
        document.page_unit = page_unit;
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        if addon_route {
            let feats = features();
            let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
            controller.attach_addons(host(&tmp), &names);
        }
        controller.submit("gvRingRail").unwrap();
        controller.submit(if addon_route { "CenterX=2" } else { "CenterX=2mm" }).unwrap();
        controller.submit("").unwrap();
        assert_eq!(controller.coordinator().undo_len(), 1);
        assert_eq!(controller.document().entities.len(), 1);
        let object = *controller.document().entities.keys().next().unwrap();
        let recipe = controller.document().history.owner(object).expect("both routes record Ring Rail");
        let source = controller.document().entities[&object].geometry.clone();
        let Geometry::Curve(Curve::Circle { center, radius, .. }) = &source else { panic!("circle") };
        assert!((center[0] * page_unit.factor() - 2.).abs() < 1e-10);
        assert!((radius * 2. * page_unit.factor() - 18.).abs() < 1e-10);

        let path = tmp.join("rail.lamx");
        lamynus_archive::Archive::save(&path, controller.document(), &Limits::default(), &Cancellation::default()).unwrap();
        let document = lamynus_archive::Archive::open(&path, &Limits::default()).unwrap();
        let mut reopened = Controller::new(document, Limits::default()).unwrap();
        reopened.select_objects(&[object]).unwrap();
        let context = lamynus_app::f6::context(reopened.document(), &std::collections::BTreeSet::from([object]),
            lamynus_app::f6::Providers { m04_builder: true, ..Default::default() });
        assert!(context.actions.iter().any(|action| action.id == "EditHistory" && action.availability.enabled()));
        reopened.dispatch("EditHistory", InvocationOrigin::Menu).unwrap();
        assert_eq!(reopened.builder().unwrap().preview().unwrap().geometry, source);
        reopened.submit("Diameter=20mm").unwrap();
        reopened.builder_reset().unwrap();
        assert_eq!(reopened.builder().unwrap().output(), object);
        assert_eq!(reopened.builder().unwrap().preview().unwrap().geometry, source);
        assert_eq!(reopened.coordinator().undo_len(), 0);
        reopened.submit("Diameter=20mm").unwrap();
        reopened.submit("").unwrap();
        assert_eq!(reopened.document().entities.len(), 1);
        assert_eq!(reopened.document().history.owner(object), Some(recipe));
        let Geometry::Curve(Curve::Circle { radius, .. }) = &reopened.document().entities[&object].geometry else { panic!("edited circle") };
        assert!((radius * 2. * page_unit.factor() - 20.).abs() < 1e-10);
        assert_eq!(reopened.coordinator().undo_len(), 1);
        reopened.undo().unwrap();
        assert_eq!(reopened.document().entities[&object].geometry, source);
        reopened.redo().unwrap();
        reopened.dispatch("EditHistory", InvocationOrigin::Menu).unwrap();
        let undo = reopened.coordinator().undo_len();
        reopened.submit("").expect("unchanged Apply keeps matching geometry revision");
        assert_eq!(reopened.document().entities.len(), 1);
        assert_eq!(reopened.coordinator().undo_len(), undo);
        fs::remove_dir_all(tmp).unwrap();
    }}
}

#[test]
fn finger_cylinder_uses_the_current_front_ring_rail_and_guards_its_source() {
    use lamynus_core::{builder::BuilderKind, geometry::{Curve, Geometry}};
    let mut controller = Controller::new(Document::with_template_tolerance("finger rail"), Limits::default()).unwrap();
    assert!(controller.finger_cylinder_ring_rail().unwrap().is_none());
    controller.begin_builder(BuilderKind::RingRail).unwrap();
    controller.builder_apply().unwrap();
    let (stamp, radius) = controller.finger_cylinder_ring_rail().unwrap().unwrap();
    let rail = &controller.document().entities[&stamp.object];
    let Geometry::Curve(Curve::Circle { radius: expected, .. }) = &rail.geometry else { panic!("round rail") };
    assert!((radius - expected).abs() < 1e-9);
    controller.select_objects(&[stamp.object]).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(controller.document().resolve(&stamp).is_err());
    assert!(controller.finger_cylinder_ring_rail().is_err());
    controller.undo().unwrap();
    assert!((controller.finger_cylinder_ring_rail().unwrap().unwrap().1 - radius).abs() < 1e-9);
}

#[test]
fn ring_rail_replace_rebuilds_two_dependents_on_one_guarded_worker() {
    use lamynus_app::command_options::CommandOptionInterface;
    use lamynus_core::{builder::BuilderKind, request::Value, units::LengthMm};
    for addon in [false, true] { for scenario in ["commit", "cancel", "stale", "locked"] {
        let tmp = std::env::temp_dir().join(format!("lamynus-rail-dependents-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(Document::with_template_tolerance("dependent rail"), Limits::default()).unwrap();
        c.begin_builder(BuilderKind::RingRail).unwrap(); c.builder_apply().unwrap();
        let rail = c.current_ring_rail().unwrap().unwrap();
        let mut outputs = vec![rail];
        for offset in [1., 2.] {
            c.select_objects(&[*outputs.last().unwrap()]).unwrap();
            c.begin_builder(BuilderKind::OutsideRail).unwrap();
            c.builder_set_field("offset_mm", Value::length(LengthMm::try_new(offset).unwrap())).unwrap();
            let output = c.builder().unwrap().output();
            c.builder_apply().unwrap(); outputs.push(output);
        }
        if scenario == "locked" {
            let mut doc = c.document().clone();
            let owner = doc.history.owner(outputs[2]).unwrap();
            doc.history.recipes.get_mut(&owner).unwrap().policy.lock = true;
            c = Controller::new(doc, Limits::default()).unwrap();
        }
        if addon {
            let feats = features(); let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
            c.attach_addons(host(&tmp), &names);
        }
        let before = c.document().clone();
        let undo = c.coordinator().undo_len();
        c.submit("gvRingRail").unwrap();
        c.submit(if addon { "RingSize=20" } else { "Diameter=20mm" }).unwrap();
        c.submit("").unwrap(); c.submit("Yes").unwrap();
        assert!(c.join_history_worker_pending());
        assert!(!c.builder_editable());
        assert!(c.prompt().contains("updating dependent features"));
        assert!(c.command_options().is_empty());
        assert!(c.builder_reset().is_err());
        assert!(c.switch_builder(BuilderKind::OutsideRail).is_err());
        assert!(c.builder_set_field("diameter_mm", Value::length(LengthMm::try_new(22.).unwrap())).is_err());
        assert_eq!(c.document(), &before);
        assert_eq!(c.coordinator().undo_len(), undo);
        if scenario == "cancel" {
            c.cancel();
            assert!(!c.join_history_worker_pending());
        } else {
            if scenario == "stale" { c.select_objects(&[rail]).unwrap(); }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            let result = loop {
                if let Some(result) = c.poll_join_history_worker() { break result; }
                assert!(std::time::Instant::now() < deadline, "Ring Rail worker timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            };
            if scenario == "commit" { result.unwrap(); } else { assert!(result.is_err(), "{scenario}"); }
        }
        if scenario == "commit" {
            let after = c.document().clone();
            for (id, expected) in outputs.iter().zip([10., 11., 13.]) {
                let Geometry::Curve(Curve::Circle { radius, .. }) = &after.entities[id].geometry else { panic!("dependent circle") };
                assert!((radius - expected).abs() < 1e-10, "{addon}/{id}: {radius}");
                assert_eq!(after.history.owner(*id), before.history.owner(*id));
                let object = c.scene().unwrap().objects.iter().find(|object| object.root == *id).unwrap();
                assert_eq!(object.source, after.stamp(*id).unwrap());
            }
            assert_eq!(c.coordinator().undo_len(), undo + 1);
            c.undo().unwrap(); assert_eq!(c.document(), &before);
            c.redo().unwrap(); assert_eq!(c.document(), &after);
            let path = tmp.join("dependent-rails.lamx");
            lamynus_archive::Archive::save(&path, &after, &Limits::default(), &lamynus_core::transaction::Cancellation::default()).unwrap();
            let reopened = lamynus_archive::Archive::open(&path, &Limits::default()).unwrap();
            assert_eq!(reopened.entities, after.entities);
            assert_eq!(reopened.history, after.history);
        } else {
            assert_eq!(c.document(), &before, "{addon}/{scenario}");
            assert_eq!(c.coordinator().undo_len(), undo);
        }
        fs::remove_dir_all(tmp).unwrap();
    }}
}

#[test]
fn ring_rail_replace_yes_no_cancel_are_shared_and_atomic() {
    use lamynus_app::{command_options::CommandOptionInterface, session::ring_rail::ReplaceChoice};
    for addon in [false, true] { for choice in [ReplaceChoice::Yes, ReplaceChoice::No, ReplaceChoice::Cancel] {
        let tmp = std::env::temp_dir().join(format!("lamynus-rail-replace-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(Document::with_template_tolerance("rail replace"), Limits::default()).unwrap();
        if addon {
            let feats = features();
            let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
            c.attach_addons(host(&tmp), &names);
        }
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        let first = c.current_ring_rail().unwrap().unwrap();
        let before = c.document().clone();
        let undo = c.coordinator().undo_len();
        c.submit("gvRingRail").unwrap();
        c.submit(if addon { "RingSize=20" } else { "Diameter=20mm" }).unwrap();
        c.submit("").unwrap();
        assert!(c.ring_rail_confirmation_pending());
        assert_eq!(c.document(), &before);
        assert_eq!(c.coordinator().undo_len(), undo);
        let options = c.command_options();
        assert_eq!(options.iter().map(|option| option.id.name()).collect::<Vec<_>>(), ["Yes", "No", "Cancel"]);
        assert_eq!((options[0].shortcut, options[1].shortcut), (Some('Y'), Some('N')));
        let old_yes = options[0].id;
        c.submit(match choice { ReplaceChoice::Yes => "Yes", ReplaceChoice::No => "No", ReplaceChoice::Cancel => "Cancel" }).unwrap();
        assert!(!c.ring_rail_confirmation_pending());
        assert!(c.activate_command_option(old_yes).is_err());
        if choice == ReplaceChoice::Cancel {
            assert_eq!(c.document(), &before);
            assert_eq!(c.coordinator().undo_len(), undo);
        } else {
            let current = c.current_ring_rail().unwrap().unwrap();
            assert_eq!(c.coordinator().undo_len(), undo + 1);
            assert_eq!(c.document().entities.len(), if choice == ReplaceChoice::Yes { 1 } else { 2 });
            let Geometry::Curve(Curve::Circle { radius, .. }) = c.document().entities[&current].geometry else { panic!("circle") };
            assert!((radius * 2. - 20.).abs() < 1e-10);
            if choice == ReplaceChoice::Yes {
                assert_eq!(current, first);
                assert_eq!(c.document().history.owner(current), before.history.owner(first));
                assert_eq!(c.document().entities[&current].attributes, before.entities[&first].attributes);
            } else {
                assert_ne!(current, first);
                assert_eq!(c.document().entities[&first], before.entities[&first]);
            }
            c.undo().unwrap();
            assert_eq!(c.current_ring_rail().unwrap(), Some(first));
            assert_eq!(c.document().entities, before.entities);
            assert_eq!(c.document().resources, before.resources);
            c.redo().unwrap();
            assert_eq!(c.current_ring_rail().unwrap(), Some(current));
            let path = tmp.join("multiple-rails.lamx");
            lamynus_archive::Archive::save(&path, c.document(), &Limits::default(), &lamynus_core::transaction::Cancellation::default()).unwrap();
            let cold = Controller::new(lamynus_archive::Archive::open(&path, &Limits::default()).unwrap(), Limits::default()).unwrap();
            assert_eq!(cold.current_ring_rail().unwrap(), Some(current));
        }
        fs::remove_dir_all(tmp).unwrap();
    }}
}

#[test]
fn ring_rail_confirmation_rejects_changed_parameters_document_and_old_options() {
    use lamynus_app::{command_options::CommandOptionInterface, session::ring_rail::ReplaceChoice};
    for addon in [false, true] {
        let tmp = std::env::temp_dir().join(format!("lamynus-rail-stale-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(Document::with_template_tolerance("rail stale"), Limits::default()).unwrap();
        if addon {
            let feats = features(); let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
            c.attach_addons(host(&tmp), &names);
        }
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        let before = c.document().clone();
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        let old_yes = c.command_options()[0].id;
        if addon { c.set_builder_text("rr_ring_size", "21").unwrap(); }
        else { c.builder_set_field("diameter_mm", lamynus_core::request::Value::length(lamynus_core::units::LengthMm::try_new(21.).unwrap())).unwrap(); }
        assert!(matches!(c.decide_ring_rail_replace(ReplaceChoice::Yes), Err(lamynus_core::Error::Stale(_))));
        assert_eq!(c.document(), &before);
        c.submit("").unwrap();
        assert!(c.ring_rail_confirmation_pending());
        assert!(c.activate_command_option(old_yes).is_err());
        c.submit("No").unwrap();
        assert_eq!(c.document().entities.len(), 2);
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        c.store_f6_state(b"{}").unwrap();
        let changed = c.document().clone();
        assert!(matches!(c.decide_ring_rail_replace(ReplaceChoice::Yes), Err(lamynus_core::Error::Stale(_))));
        assert_eq!(c.document(), &changed);
        c.cancel();
        c.submit("Line").unwrap();
        let active = (c.is_running(), c.addon_session().map(|session| session.code.clone()));
        assert!(active.0 || active.1.is_some());
        assert!(c.decide_ring_rail_replace(ReplaceChoice::Cancel).is_err());
        assert_eq!((c.is_running(), c.addon_session().map(|session| session.code.clone())), active, "a late Cancel must not cancel another command");
        c.cancel();
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn ring_rail_replacement_resets_pose_and_handles_unrecorded_or_locked_sources() {
    use lamynus_app::session::ring_rail::ReplaceChoice;
    for record in [false, true] {
        let mut c = Controller::new(Document::with_template_tolerance("rail without history"), Limits::default()).unwrap();
        c.set_history_record(false).unwrap();
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        let object = c.current_ring_rail().unwrap().unwrap();
        assert!(c.document().history.owner(object).is_none());
        let mut placed = c.document().clone();
        let entity = placed.entities.get_mut(&object).unwrap();
        entity.placement = lamynus_core::geometry::Transform::translation([10., 0., 0.]);
        entity.geometry_revision += 1;
        let mut c = Controller::new(placed, Limits::default()).unwrap();
        c.set_history_record(record).unwrap();
        let before = c.document().clone();
        c.submit("RingRail").unwrap(); c.submit("Diameter=20mm").unwrap(); c.submit("").unwrap();
        c.decide_ring_rail_replace(ReplaceChoice::Yes).unwrap();
        assert_eq!(c.document().entities.len(), 1);
        assert_eq!(c.document().entities[&object].placement, lamynus_core::geometry::Transform::identity());
        assert_eq!(c.document().history.owner(object).is_some(), record);
        assert_eq!(c.coordinator().undo_len(), 1);
        c.undo().unwrap();
        assert_eq!(c.document().entities, before.entities);
        c.redo().unwrap();
        let mut locked = c.document().clone();
        locked.entities.get_mut(&object).unwrap().attributes.locked = true;
        let mut c = Controller::new(locked, Limits::default()).unwrap();
        let before = c.document().clone();
        c.submit("RingRail").unwrap(); c.submit("").unwrap();
        assert!(c.ring_rail_replace_unavailable().is_some());
        assert!(c.decide_ring_rail_replace(ReplaceChoice::Yes).is_err());
        assert_eq!(c.document(), &before);
        c.decide_ring_rail_replace(ReplaceChoice::No).unwrap();
        assert_eq!(c.document().entities.len(), 2);
        assert_eq!(c.document().entities[&object], before.entities[&object]);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn metal_weights_addon_icon_and_alias_use_the_same_brep_measurement() {
    let tmp = std::env::temp_dir().join(format!("lamynus-metal-route-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let addon = host(&tmp);
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName {
        id, command: command.as_deref(),
    }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("metal route"), Limits::default()).unwrap();
    c.submit("Box 10 20 30").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    c.submit("Point").unwrap();
    c.submit("40,0,0").unwrap();
    let point = c.document().entities.values().find(|entity| matches!(entity.geometry, Geometry::Point(_))).unwrap().id;
    c.select_objects(&[id]).unwrap();
    let before = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.attach_addons(addon.clone(), &names);
    let target = c.icon_target("BuilderMetalWeights", None).unwrap();
    assert!(target.addon && target.enabled, "target={target:?}; binding={:?}", c.addon_code("BuilderMetalWeights"));
    c.run_addon_command(&target.command).unwrap();
    assert!(c.metal_report().is_none());
    calculate_gold(&mut c).unwrap();
    let icon_report = c.metal_report().expect("source-based report").clone();
    assert!((icon_report.volume_mm3 - 6000.0).abs() < 1e-6);
    assert!((icon_report.grams - 93.0).abs() < 1e-6);
    assert!((icon_report.dwt - 93.0 / 1.555_173_84).abs() < 1e-6);
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
    c.request_viewport_detail(lamynus_app::display::ViewportDetail::High).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while c.viewport_detail_pending() {
        if let Some(result) = c.poll_viewport_detail() { result.unwrap(); }
        assert!(std::time::Instant::now() < deadline, "viewport detail timed out");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    c.run_addon_command(&target.command).unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&icon_report));
    c.submit("gvMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&icon_report));
    c.submit("gvMetalWeights all").unwrap();
    assert_eq!(c.metal_catalog_report().unwrap().estimates.len(), c.metal_registry().len());
    c.submit("MetalWeights material=platinum_950").unwrap();
    assert!((c.metal_report().unwrap().grams - 124.8).abs() < 1e-6);
    c.submit("gvMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    c.select_objects(&[point]).unwrap();
    c.run_addon_command(&target.command).unwrap();
    assert!(calculate_gold(&mut c).is_err());
    assert_eq!(c.metal_report(), Some(&icon_report));
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
    c.select_objects(&[id]).unwrap();
    addon.lock().unwrap().disable("lamynus_matrix").unwrap();
    c.refresh_addon_names(&names);
    let fallback = c.icon_target("BuilderMetalWeights", None).unwrap();
    assert!(!fallback.addon && fallback.enabled);
    c.dispatch(&fallback.command, InvocationOrigin::Menu).unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&icon_report));
    c.submit("gvMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&icon_report));
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
}

#[cfg(feature = "occt-brep")]
#[test]
fn metal_weights_addon_route_refuses_open_brep_and_keeps_previous_report() {
    use lamynus_core::{budget::{Usage, memory::MemoryClass}, model::Entity};
    let tmp = std::env::temp_dir().join(format!("lamynus-metal-open-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName {
        id, command: command.as_deref(),
    }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("open metal"), Limits::default()).unwrap();
    c.submit("Box 10 20 30").unwrap();
    let box_id = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[box_id]).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.run_addon_command("BuilderMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    let prior = c.metal_report().unwrap().clone();
    let shell = lamynus_kernel::creation::extrude_wire(
        &[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 2.0, 0.0]],
        [0.0, 0.0, 2.0], lamynus_kernel::creation::DEFAULT_DEFLECTION_MM, &Limits::default(),
    ).unwrap();
    let bytes = shell.storage_usage(&Limits::default()).unwrap().bytes;
    let mut reservation = c.coordinator().reserve_external_memory(MemoryClass::Kernel, bytes, None).unwrap();
    reservation.set_allocated_bytes(bytes).unwrap();
    let source = c.coordinator().register_reserved_brep_candidate(shell, &mut reservation, Usage::default()).unwrap();
    let entity = Entity::new("open shell", Geometry::Brep(source), None);
    let open_id = entity.id;
    c.commit_entity_reserved_brep("test", "open shell", entity, &mut reservation).unwrap();
    c.select_objects(&[open_id]).unwrap();
    let before = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.run_addon_command("BuilderMetalWeights").unwrap();
    assert!(calculate_gold(&mut c).is_err());
    assert_eq!(c.metal_report(), Some(&prior));
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
}

#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
#[test]
fn metal_weights_enabled_addon_routes_a_selected_brep_instance_to_source() {
    use lamynus_core::model::{Definition, Entity};
    let tmp = std::env::temp_dir().join(format!("lamynus-metal-instance-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let addon = host(&tmp);
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName {
        id, command: command.as_deref(),
    }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("metal instance"), Limits::default()).unwrap();
    c.submit("Box 10 5 2").unwrap();
    let source = c.document().entities.values().next().unwrap().geometry.clone();
    let definition = Definition::new("solid", vec![Entity::new("member", source, None)]);
    let root = Entity::new("instance", Geometry::Instance(definition.id), None);
    let id = root.id;
    c.test_insert_metal_definitions(vec![definition], vec![root]).unwrap();
    c.select_objects(&[id]).unwrap();
    let before = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.attach_addons(addon, &names);
    let target = c.icon_target("BuilderMetalWeights", None).unwrap();
    assert!(target.addon && target.enabled);
    c.run_addon_command(&target.command).unwrap();
    assert!(c.metal_report().is_none());
    calculate_gold(&mut c).unwrap();
    let report = c.metal_report().unwrap().clone();
    assert!((report.volume_mm3 - 100.).abs() < 1e-6);
    c.submit("gvMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&report));
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
}

#[cfg(all(feature = "occt-brep", windows))]
fn native_matrix_host(tmp: &Path) -> Arc<Mutex<Host>> {
    let dll = PathBuf::from(std::env::var_os("LAMYNUS_TEST_MATRIX_DLL").expect("native Matrix DLL"));
    let stage = tmp.join("stage");
    fs::create_dir_all(stage.join("icons")).unwrap();
    fs::create_dir_all(stage.join("lang")).unwrap();
    let source = repo().join("addons/matrix/addon");
    let manifest = fs::read_to_string(source.join("lamynus_addon.toml")).unwrap()
        .replace("@PLATFORM@", "windows-x64").replace("@ENTRY@", "lamynus_matrix.dll");
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::copy(dll, stage.join("lamynus_matrix.dll")).unwrap();
    for dir in ["icons", "lang"] {
        for entry in fs::read_dir(source.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, stage.join(dir).join(path.file_name().unwrap())).unwrap();
        }
    }
    let catalog = lamynus_app::addons::catalog().unwrap();
    let (_, zip) = build_package(&stage, Some(&catalog)).unwrap();
    let package = tmp.join("matrix.zip");
    fs::write(&package, zip).unwrap();
    let mut native = lamynus_app::addons::new_host(HostConfig::new(
        lamynus_app::addons::lamynus_version(), catalog, tmp.join("config"),
    ));
    native.startup(&Startup::default());
    let installed = native.install_zip(&package, &InstallOptions {
        enable: true, grant_permissions: true, ..Default::default()
    }).unwrap();
    assert!(installed.enabled, "{:?}", installed.warnings);
    Arc::new(Mutex::new(native))
}

#[cfg(all(feature = "occt-brep", windows))]
#[test]
#[ignore = "requires LAMYNUS_TEST_MATRIX_DLL pointing to the freshly built native add-on"]
fn metal_weights_with_installed_native_matrix_package_uses_brep_source() {
    let tmp = std::env::temp_dir().join(format!("lamynus-metal-native-{}", uuid::Uuid::new_v4()));
    let native = native_matrix_host(&tmp);
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName {
        id, command: command.as_deref(),
    }).collect();
    let mut document = Document::with_template_tolerance("native metal");
    #[cfg(feature = "test-fixtures")]
    let render = {
        let id = lamynus_core::identity::MaterialId::new();
        document.exchange.materials.insert(id, lamynus_core::exchange::RenderMaterial {
            id, name: "native render".into(), diffuse: [128; 4],
        });
        id
    };
    let mut c = Controller::new(document, Limits::default()).unwrap();
    c.submit("Box 10 20 30").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[id]).unwrap();
    let before = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.attach_addons(native, &names);
    let target = c.icon_target("BuilderMetalWeights", None).unwrap();
    assert!(target.addon && target.enabled, "target={target:?}; binding={:?}; rows={:?}",
        c.addon_code("BuilderMetalWeights"), c.addon_host().unwrap().lock().unwrap().list().iter()
            .map(|row| (&row.id, &row.status, row.commands.len())).collect::<Vec<_>>());
    c.run_addon_command(&target.command).unwrap();
    assert!(c.metal_report().is_none());
    calculate_gold(&mut c).unwrap();
    let report = c.metal_report().unwrap().clone();
    assert!((report.volume_mm3 - 6000.0).abs() < 1e-6);
    assert!((report.grams - 93.0).abs() < 1e-6);
    c.submit("gvMetalWeights").unwrap();
    calculate_gold(&mut c).unwrap();
    assert_eq!(c.metal_report(), Some(&report));
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), undo);
    #[cfg(feature = "test-fixtures")]
    {
        use lamynus_core::model::{Definition, Entity};
        let source = c.document().entities[&id].geometry.clone();
        let mut member = Entity::new("member", source, None);
        member.attributes.material_source = 1;
        member.attributes.material = Some(render);
        let definition = Definition::new("native solid", vec![member]);
        let instance = Entity::new("instance", Geometry::Instance(definition.id), None);
        let instance_id = instance.id;
        c.test_insert_metal_definitions(vec![definition], vec![instance]).unwrap();
        c.select_objects(&[instance_id]).unwrap();
        let before_instance = c.document().clone();
        let undo_instance = c.coordinator().undo_len();
        c.run_addon_command(&target.command).unwrap();
        calculate_gold(&mut c).unwrap();
        let instance_report = c.metal_report().unwrap().clone();
        assert!((instance_report.volume_mm3 - 6000.0).abs() < 1e-6);
        c.submit("gvMetalWeights").unwrap();
        calculate_gold(&mut c).unwrap();
        assert_eq!(c.metal_report(), Some(&instance_report));
        c.bind_metal_material(render, Some("platinum_950")).unwrap();
        c.set_metal_panel_object_materials(true);
        c.submit("Calculate").unwrap();
        assert!((c.metal_report().unwrap().grams - 124.8).abs() < 1e-6);
        c.enable_background_metal_weights();
        c.submit("Calculate").unwrap();
        assert!(c.metal_worker_pending());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = c.poll_metal_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "native package metal worker timeout");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!((c.metal_report().unwrap().grams - 124.8).abs() < 1e-6);
        assert_eq!(c.document(), &before_instance);
        assert_eq!(c.coordinator().undo_len(), undo_instance);
    }
}

#[cfg(all(feature = "occt-brep", windows))]
#[test]
#[ignore = "requires LAMYNUS_TEST_MATRIX_DLL pointing to the freshly built native add-on"]
fn native_addon_polyline_commits_viewport_end_snap_preview() {
    use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::model::Entity;
    use lamynus_scene::{camera::Viewport, osnap::SnapKind, workspace::ViewId};

    let tmp = std::env::temp_dir().join(format!("lamynus-native-polyline-{}", uuid::Uuid::new_v4()));
    let host = native_matrix_host(&tmp);
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, command)| FeatureName {
        id,
        command: command.as_deref(),
    }).collect();
    let start = [-8., 0., 0.];
    let end = [8., 4., 0.];
    let elevated_end = [3., -5., 9.];
    let mut document = Document::with_template_tolerance("native add-on viewport End");
    for (a, b) in [
        (start, [-8., 8., 0.]),
        (end, [12., 8., 0.]),
        (elevated_end, [6., -6., 9.]),
    ] {
        let line = Entity::new("End reference", Geometry::Curve(Curve::Line {
            start: a,
            end: b,
            domain: [0., 1.],
        }), None);
        document.entities.insert(line.id, line);
    }
    let mut app = MatrixApp::new(document).unwrap();
    assert!(host.lock().unwrap().bound_commands().iter().any(|(code, _, _)| code == "CurvePolylinePolyline"));
    app.controller.attach_addons(host, &names);
    let before = app.controller.document().clone();
    let undo = app.controller.coordinator().undo_len();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
            events,
            ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    let click = |app: &mut MatrixApp, pos| {
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(app, vec![Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
            }]);
        }
    };
    let key = |key| Event::Key {
        key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE,
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    assert_eq!(app.controller.addon_code("CurvePolylinePolyline").as_deref(), Some("CurvePolylinePolyline"));
    let input = app.command_input_rect().unwrap().center();
    click(&mut app, input);
    frame(&mut app, vec![Event::Text("CurvePolylinePolyline".into())]);
    assert_eq!(app.transcript.draft(), "CurvePolylinePolyline");
    frame(&mut app, vec![key(Key::Enter)]);
    assert_eq!(app.controller.addon_session().map(|session| session.code.as_str()),
        Some("CurvePolylinePolyline"), "{}: {}", app.status_line(), app.transcript.draft());
    app.controller.workspace.active = ViewId::LookingDown;
    let rect = app.view_rects[&ViewId::LookingDown];
    let viewport = Viewport {
        origin: [rect.min.x as f64, rect.min.y as f64],
        size: [rect.width() as f64, rect.height() as f64],
    };
    let camera = app.controller.workspace.views[&ViewId::LookingDown].camera.clone();
    let hover_end = |app: &mut MatrixApp, expected: [f64; 3]| {
        let near = [expected[0] + 0.2, expected[1], expected[2]];
        let [x, y] = camera.project(near, viewport).unwrap().unwrap().screen;
        let at = Pos2::new(x as f32, y as f32);
        frame(app, vec![Event::PointerMoved(at)]);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(candidate) = app.snap_candidate().filter(|hit| hit.kind == SnapKind::End) {
                assert_eq!(candidate.world, expected);
                break;
            }
            assert!(std::time::Instant::now() < deadline, "{}", app.status_line());
            std::thread::sleep(std::time::Duration::from_millis(5));
            frame(app, vec![]);
        }
        at
    };

    let at = hover_end(&mut app, start);
    click(&mut app, at);
    assert_eq!(app.controller.addon_session().unwrap().last_point, Some(start));
    app.set_snap_enabled(SnapKind::End, false);
    frame(&mut app, vec![key(Key::E), Event::Text("e".into())]);
    assert_eq!(app.snap_override(), Some(SnapKind::End), "{}", app.transcript.draft());
    let at = hover_end(&mut app, end);
    assert!(app.controller.addon_session().unwrap().hover_lines.contains(&[start, end]));
    click(&mut app, at);
    assert_eq!(app.controller.addon_session().unwrap().last_point, Some(end));
    assert_eq!(app.snap_override(), None);
    assert_eq!(app.controller.document(), &before);
    assert_eq!(app.controller.coordinator().undo_len(), undo);

    click(&mut app, input);
    frame(&mut app, vec![key(Key::Enter)]);
    assert!(app.controller.addon_session().is_none());
    let committed = app.controller.document().clone();
    assert_eq!(committed.entities.len(), before.entities.len() + 1);
    let created = committed.entities.values().find(|entity| !before.entities.contains_key(&entity.id)).unwrap();
    let Geometry::Curve(Curve::Line { start: committed_start, end: committed_end, .. }) = &created.geometry else {
        panic!("expected the two-point polyline to commit a line");
    };
    assert_eq!([*committed_start, *committed_end], [start, end]);
    assert_eq!(app.controller.coordinator().undo_len(), undo + 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);
    app.controller.redo().unwrap();
    assert_eq!(app.controller.document(), &committed);

    app.controller.undo().unwrap();
    let submit = |app: &mut MatrixApp, text: &str| {
        app.focus_command_editor();
        frame(app, vec![]);
        frame(app, vec![Event::Text(text.into())]);
        assert_eq!(app.transcript.draft(), text);
        frame(app, vec![key(Key::Enter)]);
    };
    submit(&mut app, "CurvePolylinePolyline");
    app.set_snap_enabled(SnapKind::End, true);
    let at = hover_end(&mut app, start);
    click(&mut app, at);
    hover_end(&mut app, end);
    assert!(app.controller.addon_session().unwrap().hover_lines.contains(&[start, end]));
    submit(&mut app, "Between");
    assert!(app.transcript.prompt().starts_with("Between: first point"));
    assert!(app.controller.addon_session().unwrap().hover_lines.is_empty(),
        "Between must discard the previous endpoint preview");

    let first = [-8., 8., 0.];
    let midpoint = [0., 6., 0.];
    app.set_snap_enabled(SnapKind::End, false);
    submit(&mut app, "End");
    assert_eq!(app.snap_override(), Some(SnapKind::End), "{}: {}", app.status_line(), app.transcript.draft());
    let at = hover_end(&mut app, first);
    click(&mut app, at);
    assert!(app.transcript.prompt().starts_with("Between: second point"));
    assert_eq!(app.controller.addon_session().unwrap().last_point, Some(start));
    frame(&mut app, vec![key(Key::E), Event::Text("e".into())]);
    assert_eq!(app.snap_override(), Some(SnapKind::End));
    let at = hover_end(&mut app, end);
    let preview = &app.controller.addon_session().unwrap().hover_lines;
    assert!(preview.contains(&[start, midpoint]));
    assert!(!preview.contains(&[start, end]));
    click(&mut app, at);
    assert_eq!(app.controller.addon_session().unwrap().last_point, Some(midpoint));
    assert_eq!(app.snap_override(), None);
    assert_eq!(app.controller.document(), &before);
    assert_eq!(app.controller.coordinator().undo_len(), undo);

    click(&mut app, input);
    frame(&mut app, vec![key(Key::Enter)]);
    assert!(app.controller.addon_session().is_none());
    let document = app.controller.document();
    assert_eq!(document.entities.len(), before.entities.len() + 1);
    let created = document.entities.values().find(|entity| !before.entities.contains_key(&entity.id)).unwrap();
    assert!(matches!(&created.geometry, Geometry::Curve(Curve::Line { start: a, end: b, .. }) if *a == start && *b == midpoint));
    assert_eq!(app.controller.coordinator().undo_len(), undo + 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);

    let typed_start = [-4., -8., 3.];
    app.controller.set_project(true);
    app.set_snap_enabled(SnapKind::End, true);
    for (planar, expected_end) in [(false, [3., -5., 0.]), (true, [3., -5., 3.])] {
        app.controller.set_planar(planar);
        submit(&mut app, "CurvePolylinePolyline");
        submit(&mut app, "-4,-8,3");
        assert_eq!(app.controller.addon_session().unwrap().last_point, Some(typed_start));

        let at = hover_end(&mut app, elevated_end);
        let preview = &app.controller.addon_session().unwrap().hover_lines;
        assert!(preview.contains(&[typed_start, expected_end]), "Planar {planar}: {preview:?}");
        click(&mut app, at);
        assert_eq!(app.controller.addon_session().unwrap().last_point, Some(expected_end));
        assert_eq!(app.controller.document(), &before);
        assert_eq!(app.controller.coordinator().undo_len(), undo);

        click(&mut app, input);
        frame(&mut app, vec![key(Key::Enter)]);
        assert!(app.controller.addon_session().is_none());
        let document = app.controller.document();
        assert_eq!(document.entities.len(), before.entities.len() + 1);
        assert!(document.entities.values().any(|entity| {
            matches!(&entity.geometry, Geometry::Curve(Curve::Line { start, end, .. })
                if *start == typed_start && *end == expected_end)
        }));
        assert_eq!(app.controller.coordinator().undo_len(), undo + 1);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
    }
}

/// A host with the Lamynus Matrix package installed and enabled (all menus in one add-on), in
/// English: these tests check the command texts as written.
fn host_with(tmp: &Path, _menus: &[&str]) -> Arc<Mutex<Host>> {
    host_lang(tmp, "en")
}

/// The same host in the given interface language (`vi` is the package default).
fn host_lang(tmp: &Path, lang: &str) -> Arc<Mutex<Host>> {
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut h = Host::new(HostConfig::new(
        lamynus_app::addons::lamynus_version(),
        catalog.clone(),
        tmp.join("config"),
    ));
    h.register_runtime(RuntimeKind::Python, Box::new(InProcess));
    h.startup(&Startup::default());
    let zip = stage_zip(tmp, &catalog);
    let r = h
        .install_zip(
            &zip,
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

fn stage_zip(tmp: &Path, catalog: &lamynus_addons::catalog::Catalog) -> PathBuf {
    let stage = tmp.join("stage-matrix");
    fs::create_dir_all(stage.join("icons")).unwrap();
    let addon = repo().join("addons/matrix/addon");
    let manifest = fs::read_to_string(addon.join("lamynus_addon.toml"))
        .unwrap()
        .replace("@PLATFORM@", "any")
        .replace("runtime = \"native\"", "runtime = \"python\"")
        .replace("@ENTRY@", "entry.bin");
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::write(stage.join("entry.bin"), b"in-process").unwrap();
    for e in fs::read_dir(addon.join("icons")).unwrap() {
        let e = e.unwrap().path();
        fs::copy(&e, stage.join("icons").join(e.file_name().unwrap())).unwrap();
    }
    // The interface tables (lang/vi.toml) travel with the package.
    fs::create_dir_all(stage.join("lang")).unwrap();
    for e in fs::read_dir(addon.join("lang")).unwrap() {
        let e = e.unwrap().path();
        fs::copy(&e, stage.join("lang").join(e.file_name().unwrap())).unwrap();
    }
    let (_, zip) = build_package(&stage, Some(catalog)).unwrap_or_else(|e| panic!("{e:?}"));
    let path = tmp.join("matrix.zip");
    fs::write(&path, zip).unwrap();
    path
}

#[test]
fn tools_input_boolean_reverse_and_ordered_worker() {
    use lamynus_core::{geometry::{Mesh, Transform}, model::Entity};
    let tmp = std::env::temp_dir().join(format!("lamynus-reverse-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mesh = Mesh { vertices: vec![[0.,0.,0.],[4.,0.,0.],[0.,4.,0.],[0.,0.,4.]],
        faces: vec![vec![0,2,1],vec![0,1,3],vec![1,2,3],vec![2,0,3]], normals: vec![], colors: vec![], corner_uvs: vec![] };
    let mut doc = Document::with_template_tolerance("Reverse Boolean");
    let mut ids = Vec::new();
    for offset in [0., 1., 1.] {
        let mut e = Entity::new("mesh", Geometry::Mesh(mesh.clone()), None);
        e.placement = Transform::translation([offset, 0., 0.]);
        ids.push(e.id);
        doc.entities.insert(e.id, e);
    }
    let (target, first, second) = (ids[0], ids[1].max(ids[2]), ids[1].min(ids[2]));
    let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    let before = app.controller.document().clone();
    app.controller.select_objects(&[first]).unwrap();
    let ctx = app.f6_context();
    let actions: Vec<_> = ctx.actions.iter().filter(|a| a.id == "gvReverseInputBoolean").collect();
    assert_eq!(actions.len(), 1);
    assert!(actions[0].availability.enabled());
    app.controller.dispatch(&actions[0].id, InvocationOrigin::F6).unwrap();
    assert!(app.controller.selected().is_empty());
    assert!(app.controller.prompt_text().contains("objects to cut"));
    assert!(app.controller.addon_builder().is_none());
    app.controller.cancel();
    assert_eq!(app.controller.document(), &before);
    for reverse in [true, false] {
        if reverse {
            app.controller.select_objects(&[first]).unwrap();
            app.controller.submit("_gvReverseInputBoolean").unwrap();
            app.controller.select_objects(&[target]).unwrap();
        } else {
            app.controller.select_objects(&[target]).unwrap();
            app.controller.submit("BooleanBuilder").unwrap();
            app.controller.accept_addon_builder().unwrap();
            app.controller.reset_builder_defaults();
            assert!(app.controller.selected().is_empty());
            app.controller.select_objects(&[target]).unwrap();
            app.controller.submit("OneByOne=Yes").unwrap();
            app.controller.submit("KeepCutters=No").unwrap();
            app.controller.accept_addon_builder().unwrap();
            app.controller.select_objects(&[first, second]).unwrap();
        }
        app.controller.refresh_addon_session();
        assert!(app.controller.boolean_builder_worker_preview());
        if reverse { app.controller.submit("").unwrap(); } else { app.controller.accept_addon_builder().unwrap(); }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while app.controller.boolean_builder_worker_pending() {
            if let Some(result) = app.controller.poll_boolean_builder_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        let after = &app.controller.document().entities;
        assert_ne!(after[&target].geometry, before.entities[&target].geometry);
        if !reverse { assert!(!after.contains_key(&first)); }
        assert_eq!(after[&second], before.entities[&second]);
        assert_eq!(app.controller.coordinator().undo_len(), 1);
        assert!(app.controller.can_undo_boolean());
        if reverse {
            app.controller.submit("UndoBoolean").unwrap();
        } else {
            app.controller.submit("BooleanBuilder").unwrap();
            assert!(app.controller.prompt_text().contains("UndoBoolean"));
            app.controller.submit("U").unwrap();
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while app.controller.history_worker_pending() {
            if let Some(result) = app.controller.poll_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert!(!app.controller.can_undo_boolean());
        assert_eq!(app.controller.document(), &before);
        app.controller.submit("Point").unwrap();
        app.controller.submit("11,12,13").unwrap();
        assert_eq!(app.controller.coordinator().undo_len(), 1);
        assert!(app.controller.submit("UndoBoolean").is_err());
        assert_eq!(app.controller.document().entities.len(), before.entities.len()+1);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_resizer_system_change_converts_batch_atomically() {
    use lamynus_addons::settings::SettingValue as V;
    let tmp = std::env::temp_dir().join(format!("lamynus-resize-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut c = Controller::new(Document::with_template_tolerance("resize"), Limits::default()).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    c.submit("BuilderResize").unwrap();
    c.submit("SizeSystem=vnm").unwrap();
    let b = c.addon_builder().unwrap();
    assert_eq!(b.value("rs_ring_size"), Some(&V::Float(17.32)));
    assert_eq!(b.value("rs_sizes"), Some(&V::Str("16.51, 18.13".into())));
    c.set_builder_value("rs_size_system", V::Str("iso".into())).unwrap();
    c.submit("SizeSystem=us").unwrap();
    assert_eq!(c.addon_builder().unwrap().value("rs_sizes"), Some(&V::Str("6, 8".into())));
    c.set_builder_text("rs_sizes", "6; bad").unwrap();
    assert!(c.set_builder_text("rs_size_system", "vnm").is_err());
    let b = c.addon_builder().unwrap();
    assert_eq!(b.value("rs_size_system"), Some(&V::Str("us".into())));
    assert_eq!(b.value("rs_ring_size"), Some(&V::Float(7.)));
    assert_eq!(b.value("rs_sizes"), Some(&V::Str("6; bad".into())));
    assert_eq!(c.coordinator().undo_len(), 0);
    c.cancel();
    for cmd in ["RingRail","Diameter=18","", "BuilderResize"] { c.submit(cmd).unwrap(); }
    c.refresh_builder_preview();
    c.set_builder_text("rs_size_system", "vnm").unwrap();
    c.set_builder_text("rs_ring_size", "7").unwrap();
    c.set_builder_text("rs_sizes", "16.51,18.13").unwrap();
    c.set_builder_text("rs_size_system", "us").unwrap();
    let b = c.addon_builder().unwrap();
    assert_eq!(b.value("rs_sizes"), Some(&V::Str("6, 8".into())));
    assert_eq!(b.value("rs_ring_size"), Some(&V::Float(7.75)));
    c.set_builder_text("rs_size_system", "vnm").unwrap();
    assert_eq!(c.addon_builder().unwrap().value("rs_ring_size"), Some(&V::Float(18.)));
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_all_menu_entries_start_without_document_edits() {
    let tmp = std::env::temp_dir().join(format!("lamynus-tools-input-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let addon = host(&tmp);
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    for code in lamynus_app::menu_catalog::TOOLS {
        let mut c = Controller::new(Document::with_template_tolerance("tools input"), Limits::default()).unwrap();
        c.attach_addons(addon.clone(), &names);
        c.submit(code).unwrap_or_else(|e| panic!("{code}: {e}"));
        assert!(c.document().entities.is_empty(), "{code}");
        assert_eq!(c.coordinator().undo_len(), 0, "{code}");
        if let Some(builder) = c.addon_builder() {
            let prompt = c.prompt_text();
            if *code != "BuilderRingRail" {
                for (key, label) in builder.tokens_tr(c.tr()) {
                    let spec = builder.specs.iter().find(|s| s.key == key).unwrap();
                    if !builder.active(spec) || builder.hidden(spec) { continue; }
                    assert!(prompt.contains(&label), "{code}: missing {label}: {prompt}");
                }
            }
        }
        if c.is_running() || c.addon_session().is_some() || c.addon_builder().is_some()
            || *code == "BuilderMetalWeights" {
            c.submit("Cancel").unwrap_or_else(|e| panic!("{code}: Cancel: {e}; prompt={}", c.prompt_text()));
        }
        assert!(c.addon_session().is_none(), "{code}: session survived Cancel");
        assert!(c.addon_builder().is_none(), "{code}: builder survived Cancel");
        assert!(c.builder().is_none(), "{code}: core builder survived Cancel");
        assert_eq!(c.coordinator().undo_len(), 0, "{code}: Cancel added Undo");
    }
    drop(addon);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_windows_escape_release_after_accelerator_guards_drafts_and_focus() {
    use eframe::egui::{self, Event, Key, Modifiers};
    let tmp = std::env::temp_dir().join(format!("lamynus-esc-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("Escape")).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    app.controller.submit("gvProfilePlacer").unwrap();
    for arg in ["Mode=free_place", "Position=45", "Mirror=Yes"] { app.controller.submit(arg).unwrap(); }
    let ctx = egui::Context::default();
    let frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.,900.))),
            events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    let key = |key, pressed| Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: Modifiers::NONE };
    frame(&mut app, vec![]);
    frame(&mut app, vec![key(Key::B, true), Event::Text("b".into()), key(Key::B, false)]);
    assert!(!app.controller.prompt_text().contains("BreakMirror"));
    app.transcript.set_draft("Tilt=3");
    frame(&mut app, vec![key(Key::Escape, false)]);
    assert!(app.controller.addon_session().is_some());
    app.transcript.set_draft("");
    frame(&mut app, vec![Event::WindowFocused(true), key(Key::Escape, false)]);
    assert!(app.controller.addon_session().is_some());
    app.controller.cancel();
    app.controller.submit("gvProfilePlacer").unwrap();
    for arg in ["Mode=free_place", "Position=45", "Mirror=Yes"] { app.controller.submit(arg).unwrap(); }
    frame(&mut app, vec![key(Key::B, true), Event::Text("b".into()), key(Key::B, false)]);
    frame(&mut app, vec![key(Key::Backspace, true), key(Key::Backspace, false),
        Event::Text("b".into()), key(Key::Escape, false)]);
    assert_eq!(app.transcript.draft(), "");
    assert!(app.controller.addon_session().is_none());
    app.controller.submit("gvRPSupport").unwrap();
    for _ in 0..3 {
        frame(&mut app, vec![key(Key::L, true), Event::Text("l".into()), key(Key::L, false)]);
    }
    frame(&mut app, vec![key(Key::Backspace, true), key(Key::Backspace, false)]);
    frame(&mut app, vec![Event::Text("l".into()),Event::Text("l".into()),Event::Text("l".into()), key(Key::Escape, false)]);
    assert_eq!(app.transcript.draft(), "");
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.coordinator().undo_len(), 0);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_inline_actions_match_mouse_and_keyboard() {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    let tmp = std::env::temp_dir().join(format!("lamynus-tools-gestures-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let addon = host(&tmp);
    let feats = features();
    let names: Vec<_> = feats
        .iter()
        .map(|(id, cmd)| FeatureName {
            id,
            command: cmd.as_deref(),
        })
        .collect();
    let mut covered = Vec::new();
    let mut pairs = 0;
    for &code in lamynus_app::menu_catalog::TOOLS {
        // Dedicated Ring Rail and Metal Weights UI, plus four selection-only starters.
        if matches!(
            code,
            "BuilderRingRail"
                | "BuilderMetalWeights"
                | "gvSmartMSR"
                | "gvJoinHistory"
                | "BuilderObjectChecker"
                | "BuilderProfileMerge"
        ) {
            continue;
        }
        // Reuse the shell, but start each gesture in a new command and
        // egui context. Check the full prompt before sending the event.
        let mut app = lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("input")).unwrap();
        app.controller.attach_addons(addon.clone(), &names);
        let open = |app: &mut lamynus_app::ui::MatrixApp, free_place| {
            app.controller.cancel();
            app.transcript.set_draft("");
            app.controller.dispatch(code, InvocationOrigin::Menu).unwrap();
            if free_place {
                for cmd in ["Mode=free_place", "Position=45", "Mirror=Yes"] {
                    app.controller.submit(cmd).unwrap();
                }
            }
        };
        for free_place in [false, true] {
            if free_place && code != "BuilderProfilePlacer" {
                continue;
            }
            open(&mut app, free_place);
            let prompt = app.controller.prompt_text();
            let options = prompt
                .rsplit_once(" ( ")
                .unwrap_or_else(|| panic!("{code}: {prompt}"))
                .1;
            let mut seen = std::collections::BTreeSet::new();
            for label in options.split_whitespace().filter_map(|t| {
                t.split_once('=')
                    .map(|p| p.0)
                    .or_else(|| (t == "BreakMirror").then_some(t))
            }) {
                let name = label.rsplit(']').next().unwrap();
                let mut outcomes = Vec::new();
                for mouse in [false, true] {
                    open(&mut app, free_place);
                    let ctx = egui::Context::default();
                    let frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
                        let mut output = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    egui::vec2(1280., 900.),
                                )),
                                events,
                                ..Default::default()
                            },
                            |ui| app.show(ui),
                        );
                        output.textures_delta.clear();
                        output.shapes
                    };
                    let _ = frame(&mut app, vec![]);
                    let painted = frame(&mut app, vec![]);
                    let before = app.controller.prompt_text();
                    assert_eq!(before, prompt);
                    let pos = app
                        .command_option_token_rect(name)
                        .unwrap_or_else(|| panic!("{code}: {name}"))
                        .center();
                    if mouse {
                        for pressed in [true, false] {
                            let _ = frame(
                                &mut app,
                                vec![
                                    Event::PointerMoved(pos),
                                    Event::PointerButton {
                                        pos,
                                        button: PointerButton::Primary,
                                        pressed,
                                        modifiers: Modifiers::NONE,
                                    },
                                ],
                            );
                        }
                    } else {
                        // Read the actual underline, including explicit [key] labels.
                        let start = prompt
                            .rfind(&format!(" {label}="))
                            .or_else(|| prompt.rfind(&format!(" {label} ")))
                            .unwrap()
                            + 1;
                        let letter = painted
                            .iter()
                            .find_map(|shape| {
                                let egui::Shape::Text(t) = &shape.shape else {
                                    return None;
                                };
                                let job = &t.galley.job;
                                if job.text != prompt {
                                    return None;
                                }
                                job.sections.iter().find_map(|section| {
                                    let r = section.byte_range.start.0..section.byte_range.end.0;
                                    (r.start >= start
                                        && r.end <= start + label.len()
                                        && section.format.underline.width > 0.)
                                        .then(|| job.text[r].to_ascii_uppercase())
                                })
                            })
                            .unwrap_or_else(|| panic!("missing underline {code} {name}: {prompt}"));
                        assert!(seen.insert(letter.clone()), "{code} {name} repeats {letter}");
                        if free_place && name == "Mirror" {
                            assert_eq!(letter, "C");
                        }
                        let _ = frame(
                            &mut app,
                            vec![
                                Event::Key {
                                    key: egui::Key::from_name(&letter).unwrap(),
                                    physical_key: None,
                                    pressed: true,
                                    repeat: false,
                                    modifiers: Modifiers::NONE,
                                },
                                Event::Text(letter.to_ascii_lowercase()),
                            ],
                        );
                    }
                    let after = app.controller.prompt_text();
                    let draft = app.transcript.draft().to_owned();
                    assert!(
                        after != before || draft == format!("{name}="),
                        "{code} {name} mouse={mouse}: {draft:?}"
                    );
                    assert_eq!(app.controller.coordinator().undo_len(), 0, "{code}");
                    assert!(app.controller.document().entities.is_empty(), "{code}");
                    outcomes.push((after, draft));
                }
                assert_eq!(outcomes[0], outcomes[1], "{code} {name}");
                pairs += 1;
            }
            assert!(!seen.is_empty(), "{code}");
            println!("{code} free_place={free_place} checked {} options", seen.len());
        }
        covered.push(code);
    }
    assert_eq!(covered.len(), 25);
    println!("{pairs} paired mouse and keyboard checks across 25 Tools entries");
    drop(addon);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_end_cap_shortcuts_draft_right_click_and_undo() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_scene::workspace::ViewId;
    let tmp = std::env::temp_dir().join(format!("lamynus-tools-pointer-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("end cap input");
    let curve = lamynus_core::model::Entity::new("Profile", Geometry::Curve(Curve::Circle {
        center: [0.; 3], x: [1.,0.,0.], y: [0.,1.,0.], radius: 2., domain: [0., std::f64::consts::TAU], angle_domain: None,
    }), None);
    let source = curve.id;
    doc.entities.insert(source, curve);
    let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    app.controller.select_objects(&[source]).unwrap();
    app.controller.submit("gvProfileEndCap").unwrap();
    assert!(app.controller.addon_session().unwrap().reply.state["builder_handles"].is_array());
    app.controller.submit("2.5").unwrap();
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_amount"), Some(&lamynus_addons::settings::SettingValue::Float(2.5)));
    assert!(app.controller.submit("0").is_err());
    app.controller.submit("F").unwrap();
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_flip"), Some(&lamynus_addons::settings::SettingValue::Bool(true)));
    let ctx = egui::Context::default();
    let mut time = 0.;
    let mut frame = |app: &mut lamynus_app::ui::MatrixApp, events: Vec<Event>| {
        time += 1./30.;
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.,900.))), time:Some(time), events, ..Default::default() }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    frame(&mut app, vec![]); frame(&mut app, vec![]);
    assert!(app.command_option_token_rect("Amount").is_some());
    let flip = app.command_option_token_rect("Flip").expect("inline Flip").center();
    for pressed in [true,false] {
        frame(&mut app, vec![Event::PointerMoved(flip), Event::PointerButton { pos:flip, button:PointerButton::Primary, pressed, modifiers:Modifiers::NONE }]);
    }
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_flip"), Some(&lamynus_addons::settings::SettingValue::Bool(false)));
    frame(&mut app, vec![Event::Key { key:egui::Key::A, physical_key:None, pressed:true, repeat:false, modifiers:Modifiers::NONE }, Event::Text("a".into())]);
    assert_eq!(app.transcript.draft(), "Amount=");
    app.transcript.set_draft("");
    // The manual's Shift drag is measured in mm, independently of the viewport scale.
    let view = ViewId::ThroughFinger;
    let rect = app.view_rects[&view];
    let viewport = lamynus_scene::camera::Viewport { origin:[rect.left() as f64,rect.top() as f64], size:[rect.width() as f64,rect.height() as f64] };
    let camera = &app.controller.workspace.views[&view].camera;
    let project = |z| {
        let hit = camera.project([0.,0.,z],viewport).unwrap().unwrap();
        egui::pos2(hit.screen[0] as f32,hit.screen[1] as f32)
    };
    let (from,to,released,quick_from,quick_to) = (project(2.5),project(3.87),project(4.26),project(4.3),project(5.18));
    let modifiers = Modifiers { shift:true,..Modifiers::NONE };
    frame(&mut app, vec![Event::ModifiersChanged(modifiers), Event::PointerMoved(from), Event::PointerButton { pos:from, button:PointerButton::Primary, pressed:true, modifiers }]);
    frame(&mut app, vec![Event::PointerMoved(to)]);
    // A Shift release delivered later in the mouse-up frame must not undo the 0.10 mm step.
    frame(&mut app, vec![Event::PointerMoved(released),
        Event::PointerButton { pos:released,button:PointerButton::Primary,pressed:false,modifiers },
        Event::ModifiersChanged(Modifiers::NONE)]);
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_amount"),Some(&lamynus_addons::settings::SettingValue::Float(4.3)));
    frame(&mut app, vec![
        Event::PointerMoved(quick_from),
        Event::PointerButton { pos:quick_from,button:PointerButton::Primary,pressed:true,modifiers },
        Event::PointerMoved(quick_to),
        Event::PointerButton { pos:quick_to,button:PointerButton::Primary,pressed:false,modifiers },
        Event::ModifiersChanged(Modifiers::NONE),
    ]);
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_amount"),Some(&lamynus_addons::settings::SettingValue::Float(5.2)));
    frame(&mut app, vec![Event::ModifiersChanged(Modifiers::NONE)]);
    let p = app.view_rects[&ViewId::Perspective].center();
    let right = |pos, pressed| vec![Event::PointerMoved(pos), Event::PointerButton { pos, button:PointerButton::Secondary, pressed, modifiers:Modifiers::NONE }];
    // A pasted/full parameter name uses the same value-entry stage as its key and token.
    app.transcript.set_draft("Amount");
    frame(&mut app, right(p,true)); frame(&mut app, right(p,false));
    assert_eq!(app.transcript.draft(), "Amount=");
    assert_eq!(app.controller.coordinator().undo_len(),0);
    app.transcript.set_draft("Amount=3");
    frame(&mut app, right(p,true)); frame(&mut app, right(p,false));
    assert_eq!(app.transcript.draft(), "");
    assert_eq!(app.controller.addon_builder().unwrap().value("pec_amount"), Some(&lamynus_addons::settings::SettingValue::Float(3.)));
    assert_eq!(app.controller.coordinator().undo_len(), 0);
    // Orbit must keep both the draft and the uncommitted command.
    app.transcript.set_draft("Amount=4");
    frame(&mut app, right(p,true));
    let q = p + Vec2::new(35.,10.);
    frame(&mut app, vec![Event::PointerMoved(q)]); frame(&mut app, right(q,false));
    assert_eq!(app.transcript.draft(), "Amount=4");
    assert_eq!(app.controller.coordinator().undo_len(), 0);
    app.transcript.set_draft("");
    frame(&mut app, right(q,true)); frame(&mut app, right(q,false));
    assert_eq!(app.controller.document().entities.len(), 2);
    assert_eq!(app.controller.coordinator().undo_len(), 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
    assert!(app.controller.document().entities.contains_key(&source));
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_join_history_accepts_postselection_and_invalid_enter_keeps_stage() {
    let mut doc = Document::with_template_tolerance("join after start");
    let mut ids = vec![];
    for (start, end) in [([0.,0.,0.], [1.,0.,0.]), ([1.,0.,0.], [2.,0.,0.])] {
        let e = lamynus_core::model::Entity::new("source", Geometry::Curve(Curve::Line { start, end, domain:[0.,1.] }), None);
        ids.push(e.id); doc.entities.insert(e.id,e);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.submit("gvJoinHistory").unwrap();
    assert!(c.submit("").is_err());
    assert_eq!(c.addon_session().unwrap().code, "gvJoinHistory");
    assert_eq!(c.coordinator().undo_len(),0);
    c.select_objects(&ids).unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(),3);
    assert_eq!(c.coordinator().undo_len(),1);
    for id in &ids { assert!(c.document().entities.contains_key(id)); }
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(),2);
}

#[cfg(feature = "occt-brep")]
#[test]
fn tools_input_four_profile_folded_rails_sweep_the_selected_branch() {
    let tmp = std::env::temp_dir().join(format!("lamynus-folded-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("Folded rails");
    let mut rails = Vec::new();
    for (y,z) in [(3.,0.),(-3.,0.),(3.,3.),(-3.,3.)] {
        let rail = Curve::Nurbs(lamynus_core::geometry::NurbsCurve {
            degree: 2, poles: vec![[-8., y, z-8.], [24., y, z], [-8., y, z+8.]],
            weights: vec![1.;3], knots: vec![0.,0.,0.,1.,1.,1.],
            domain: [0.,1.], periodic: false, reversed: y < 0., seam: None,
        });
        let item = lamynus_core::model::Entity::new("Rail", Geometry::Curve(rail), None);
        rails.push(item.id);
        doc.entities.insert(item.id, item);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    c.set_cplane_from_three_points([0.;3], [1.,0.,0.], [0.,0.,1.]).unwrap();
    c.select_objects(&rails).unwrap();
    c.run_addon_command("BuilderFourProfile").unwrap();
    c.submit("Position=32").unwrap();
    c.submit("L").unwrap();
    c.session_point([-2.7,0.,-0.7]).unwrap();
    c.session_point([-2.7,0.,11.]).unwrap();
    c.submit("A").unwrap();
    c.submit("L").unwrap();
    c.session_point([2.7,0.,10.5]).unwrap();
    c.session_point([2.7,0.,-0.8]).unwrap();
    c.submit("").unwrap();
    let placed = c.document().clone();
    let profiles: Vec<_> = placed.entities.keys().filter(|id| !rails.contains(id)).copied().collect();
    assert_eq!(profiles.len(), 2);
    c.set_history_record(true).unwrap();
    c.select_objects(&profiles).unwrap();
    c.dispatch("LAMYNUS-SURFACE-119", InvocationOrigin::Menu).unwrap();
    let recipe = *c.document().history.recipes.keys().next().unwrap();
    assert_eq!(c.document().history.recipes[&recipe].inputs.len(), 6);
    let mut desktop = lamynus_app::ui::MatrixApp::from_controller(c).unwrap();
    let editor = &mut desktop.controller;
    editor.select_objects(&rails[..1]).unwrap();
    editor.submit("PointsOn").unwrap();
    let handle = editor.top11_grip_handles().unwrap().into_iter().find(|h| h.index == 1).unwrap();
    let baseline = editor.document().clone();
    let start_undo = editor.coordinator().undo_len();
    let output = baseline.history.recipes[&recipe].outputs[0];
    let wait = |c: &mut Controller| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(45);
        loop {
            if let Some(result) = c.poll_join_history_worker() { break result; }
            assert!(c.join_history_worker_pending() && std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    let mut dest = handle.point;
    dest[1] += 2.;
    editor.top11_move_grips(&[(handle, dest)]).unwrap();
    assert!(editor.join_history_worker_pending());
    wait(editor).unwrap();
    assert_eq!(editor.coordinator().undo_len(), start_undo + 1);
    for id in profiles.iter().chain([&output, &rails[0]]) {
        assert_ne!(baseline.entities[id].geometry, editor.document().entities[id].geometry);
    }
    for id in &rails[1..] { assert_eq!(baseline.entities[id], editor.document().entities[id]); }
    let updated = editor.document().clone();
    for input in &updated.history.recipes[&recipe].inputs {
        assert_eq!(updated.stamp(input.source.object).unwrap(), input.source);
    }
    editor.undo().unwrap();
    assert_eq!(editor.document(), &baseline);
    editor.redo().unwrap();
    assert_eq!(editor.document(), &updated);
    editor.undo().unwrap();
    editor.select_objects(&rails[..1]).unwrap();
    editor.top11_move_grip(handle, [-30., 3., 0.]).unwrap();
    assert!(wait(editor).is_err());
    assert_eq!(editor.document(), &baseline);
    assert_eq!(editor.coordinator().undo_len(), start_undo);
    editor.set_history_update(false).unwrap();
    editor.top11_move_grip(handle, dest).unwrap();
    assert!(!editor.join_history_worker_pending());
    assert_eq!(editor.document().entities[&output].geometry, baseline.entities[&output].geometry);
    editor.undo().unwrap();
    editor.set_history_update(true).unwrap();
    let c = editor;
    c.replay_history(recipe).unwrap();
    let surface = c.scene().unwrap().objects.iter().find(|o| !placed.entities.contains_key(&o.root)).unwrap();
    let lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } = surface.buffers.as_ref() else { panic!("Sweep mesh"); };
    let placement = surface.display_transform().unwrap();
    assert!(!vertices.is_empty());
    assert!(vertices.iter().all(|v| placement.point(*v).unwrap()[2] > 4.));
    c.undo().unwrap();
    c.undo().unwrap();
    assert_eq!(c.document(), &placed);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_four_profile_move_keeps_other_sections_and_sweep_sources() {
    let tmp = std::env::temp_dir().join(format!("lamynus-four-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("Four Rail");
    let mut rails = Vec::new();
    for (y,z) in [(3.,0.),(-3.,0.),(3.,3.),(-3.,3.)] {
        let e = lamynus_core::model::Entity::new("Rail", Geometry::Curve(Curve::Line {
            start: [-5.,y,z], end: [5.,y,z], domain: [0.,1.],
        }), None);
        rails.push(e.id);
        doc.entities.insert(e.id, e);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    c.select_objects(&rails).unwrap();
    c.run_addon_command("BuilderFourProfile").unwrap();
    for cmd in ["Position=32", "RotateZ=8", "RotateY=25", "Shape=knife", "A"] {
        c.submit(cmd).unwrap();
    }
    assert!(c.submit("").is_err());
    assert_eq!(c.coordinator().undo_len(), 0);
    c.submit("Position=72").unwrap();
    let moved_prompt = c.prompt_text();
    assert!(moved_prompt.contains("RotateZ=0") && moved_prompt.contains("RotateY=0"));
    c.submit("Shape=d").unwrap();
    c.submit("RotateY=-35").unwrap();
    c.submit("U").unwrap();
    let restored = c.prompt_text();
    for token in ["Shape=Knife", "Position=32", "RotateZ=8", "RotateY=25"] {
        assert!(restored.contains(token), "{restored}");
    }
    c.cancel();
    c.select_objects(&rails).unwrap();
    c.run_addon_command("BuilderFourProfile").unwrap();
    for x in [-2., 2.] {
        c.session_point([x,-4.,0.]).unwrap();
        c.session_point([x,4.,0.]).unwrap();
    }
    let preview = |c: &Controller| serde_json::to_value(&c.addon_session().unwrap().reply.preview).unwrap();
    let before = preview(&c);
    assert_eq!(before.as_array().unwrap().len(), 3);
    c.submit("L").unwrap();
    assert!(c.submit("").is_err());
    c.session_point([3.,4.,0.]).unwrap();
    c.submit("U").unwrap();
    c.submit("U").unwrap();
    assert_eq!(preview(&c), before);
    c.submit("SetPlane").unwrap();
    c.session_point([3.,4.,0.]).unwrap();
    c.session_point([3.,-4.,0.]).unwrap();
    let replaced = preview(&c);
    assert_eq!(replaced.as_array().unwrap().len(), 3);
    assert_eq!(replaced[0], before[0]);
    assert_ne!(replaced[1], before[1]);
    c.submit("U").unwrap();
    assert_eq!(preview(&c), before);
    c.submit("Position=75").unwrap();
    c.submit("RotateZ=8").unwrap();
    let moved = preview(&c);
    assert_eq!(moved.as_array().unwrap().len(), 3);
    assert_eq!(before[0], moved[0]);
    assert_ne!(before[1], moved[1]);
    c.submit("RotateZ=0").unwrap();
    c.submit("Position=30").unwrap();
    assert!(c.submit("").is_err());
    assert_eq!(c.document().entities.len(), 4);
    c.submit("Position=75").unwrap();
    c.submit("").unwrap();
    let placed = c.document().clone();
    let profiles: Vec<_> = placed.entities.keys().filter(|id| !rails.contains(id)).copied().collect();
    assert_eq!(profiles.len(), 2);
    for id in &profiles {
        let m = lamynus_core::rhino_semantics::four_rail_profile_of(&placed.entities[id], &Limits::default()).unwrap().unwrap();
        assert_eq!(m.rails.as_slice(), rails.as_slice());
    }
    c.set_history_record(true).unwrap();
    c.select_objects(&profiles).unwrap();
    c.dispatch("LAMYNUS-SURFACE-119", InvocationOrigin::Menu).unwrap();
    let result = c.document().entities.values().find(|e| !placed.entities.contains_key(&e.id)).unwrap();
    assert!(matches!(result.geometry, Geometry::Brep(_) | Geometry::NativeBrep(_)));
    let output = result.id;
    let recipe = *c.document().history.recipes.keys().next().unwrap();
    assert!(c.document().history.owner(output).is_some());
    assert_eq!(c.document().history.recipes[&recipe].inputs.len(), 6);
    let min_x = |c: &Controller| {
        let object = c.scene().unwrap().objects.iter().find(|o| o.root == output).unwrap();
        let lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } = object.buffers.as_ref() else { panic!("Sweep mesh"); };
        let placement = object.display_transform().unwrap();
        vertices.iter().map(|p| placement.point(*p).unwrap()[0]).reduce(f64::min).unwrap()
    };
    let initial = min_x(&c);
    let mut sources = rails.clone();
    sources.extend(profiles);
    c.select_objects(&sources).unwrap();
    c.numeric_move([10.,0.,0.]).unwrap();
    c.replay_history(recipe).unwrap();
    assert!((min_x(&c) - initial - 10.).abs() < 1e-4);
    c.undo().unwrap();
    c.undo().unwrap();
    c.undo().unwrap();
    assert_eq!(c.document(), &placed);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_profile_f6_msr_pairs_break_and_undo() {
    let tmp = std::env::temp_dir().join(format!("lamynus-msr-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("profile MSR")).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    for arg in ["RingRail", "Diameter=18", "", "gvProfilePlacer", "Mode=free_place",
                "Position=45", "Tilt=12", "Roll=10", "Mirror=Yes", ""] {
        app.controller.submit(arg).unwrap_or_else(|e|panic!("{arg}: {e}"));
    }
    let before = app.controller.document().clone();
    let profiles: Vec<_> = before.entities.values().filter(|v| v.extension(lamynus_core::model::PLACED_PROFILE_SLOT).is_some()).map(|v|v.id).collect();
    assert_eq!(profiles.len(), 2);
    let id = profiles[0];
    app.controller.select_objects(&[id]).unwrap();
    for apply in [false, true] {
        let menu = app.f6_context();
        let mut rows = menu.actions.iter().filter(|a| a.label == "MSR");
        let action = rows.next().expect("visible MSR row");
        assert_eq!(action.id, "ProfileMSR");
        assert!(action.availability.enabled());
        assert!(rows.next().is_none(), "duplicate MSR action");
        assert_eq!(app.resolve_f6_action("_gvProfile", "MSR").id, action.id);
        assert_eq!(app.resolve_f6_action("_gvProfile", "Profile").id, "BuilderProfile");
        app.controller.dispatch(&action.id, InvocationOrigin::F6).unwrap();
        let prompt = app.controller.prompt_text();
        assert!(prompt.starts_with("MSR") && !prompt.contains("Enter to create"), "{prompt}");
        let r = &app.controller.addon_session().unwrap().reply;
        assert_eq!(r.preview.len(), 2);
        assert!(r.state["builder_handles"].is_array());
        app.controller.submit("TopWidth=6").unwrap();
        app.controller.submit("Position=60").unwrap();
        app.controller.submit("Tilt=15").unwrap();
        app.controller.submit("Shape=flat").unwrap();
        assert_eq!(app.controller.document(), &before);
        app.controller.submit(if apply { "" } else { "Cancel" }).unwrap();
        if !apply { assert_eq!(app.controller.document(), &before); }
    }
    assert_ne!(app.controller.document().entities[&id].geometry, before.entities[&id].geometry);
    assert_ne!(app.controller.document().entities[&profiles[1]].geometry, before.entities[&profiles[1]].geometry);
    assert_eq!(app.controller.document().entities.len(), 3);
    let linked = app.controller.document().clone();
    app.controller.select_objects(&[profiles[1]]).unwrap();
    app.controller.dispatch("ProfileMSR", InvocationOrigin::F6).unwrap();
    let prompt = app.controller.prompt_text();
    for expected in ["TopWidth=6", "Position=300", "Tilt=-15", "MirrorRotate=Yes", "BreakMirror"] {
        assert!(prompt.contains(expected), "{prompt}");
    }
    app.controller.submit("Position=180").unwrap();
    assert!(app.controller.submit("").is_err());
    assert_eq!(app.controller.document(), &linked);
    app.controller.submit("Position=300").unwrap();
    app.controller.submit("BreakMirror").unwrap();
    assert!(!app.controller.prompt_text().contains("BreakMirror"));
    app.controller.cancel();
    assert_eq!(app.controller.document(), &linked);
    app.controller.select_objects(&[profiles[1]]).unwrap();
    app.controller.dispatch("ProfileMSR", InvocationOrigin::F6).unwrap();
    app.controller.submit("BreakMirror").unwrap();
    app.controller.submit("TopWidth=5").unwrap();
    app.controller.submit("").unwrap();
    let split = app.controller.document().clone();
    assert_eq!(split.entities[&id].geometry, linked.entities[&id].geometry);
    assert_ne!(split.entities[&profiles[1]].geometry, linked.entities[&profiles[1]].geometry);
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch("ProfileMSR", InvocationOrigin::F6).unwrap();
    assert_eq!(app.controller.addon_session().unwrap().reply.preview.len(), 1);
    app.controller.submit("TopWidth=7").unwrap();
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities[&profiles[1]], split.entities[&profiles[1]]);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &split);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &linked);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_profile_break_mirror_retains_transformed_section() {
    let tmp = std::env::temp_dir().join(format!("lamynus-placer-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut c = Controller::new(Document::with_template_tolerance("mirror"), Limits::default()).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    for arg in ["RingRail", "Diameter=18", "", "gvProfilePlacer", "Mode=free_place",
        "Position=45", "Tilt=12", "Roll=10", "Twist=4", "XOffset=1", "ZOffset=0.5", "Mirror=Yes"] {
        c.submit(arg).unwrap_or_else(|e| panic!("{arg}: {e}"));
    }
    let before = c.document().clone();
    let preview = |c: &Controller| serde_json::to_value(&c.addon_session().unwrap().reply.preview).unwrap();
    let linked = preview(&c);
    assert_eq!(linked.as_array().unwrap().len(), 2);
    assert!(c.prompt_text().contains("BreakMirror"));
    c.submit("MirrorRotate=No").unwrap();
    assert_ne!(preview(&c)[1], linked[1]);
    c.submit("MirrorRotate=Yes").unwrap();
    c.submit("BreakMirror").unwrap();
    assert!(!c.prompt_text().contains("BreakMirror"));
    assert_eq!(preview(&c), linked);
    c.submit("Position=72").unwrap();
    c.submit("Shape=flat").unwrap();
    assert_ne!(preview(&c)[0], linked[0]);
    assert_eq!(preview(&c)[1], linked[1]);
    assert_eq!(c.document(), &before);
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 3);
    assert_eq!(c.coordinator().undo_len(), 2);
    c.undo().unwrap();
    assert_eq!(c.document(), &before);
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_object_on_curve_f6_f4_and_gem_tops() {
    use eframe::egui::{self, Event, Key, Modifiers};
    use lamynus_core::gem::{GemRecord, GemSpec, gem_record};
    let tmp = std::env::temp_dir().join(format!("lamynus-ooc-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("F6 selected object");
    let guide = lamynus_core::model::Entity::new("guide", Geometry::Curve(Curve::Line {
        start: [3.,0.,4.], end: [3.,8.,4.], domain: [0.,1.],
    }), None);
    let spec = GemSpec::round(2., 1.24).unwrap();
    let table = [0., 0., spec.crown_height_mm + spec.girdle_mm * 0.5];
    let stone = GemRecord::new(spec).entity(None).unwrap();
    let ids = [guide.id, stone.id];
    doc.entities.insert(guide.id, guide);
    doc.entities.insert(stone.id, stone);
    let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&ids[..1]).unwrap();
    let script = "_gvGemOnCrv _ObjectType=_Object";
    assert!(!app.resolve_f6_action(script, "Object on Curve Sel").availability.enabled());
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    assert!(!app.resolve_f6_action("_gvGemOnCrv _ObjectType=_Browser", "Object on Curve Brw").availability.enabled());
    let context = app.f6_context();
    let action = context.actions.iter().find(|a| a.label == "Object on Curve Sel").unwrap();
    assert!(context.actions.windows(2).any(|pair| pair[0].id == "BuilderObjectOnCrv"
        && pair[1].label == "Object on Curve" && !pair[1].availability.enabled()));
    assert_eq!(action.id,"BuilderObjectOnCrv");
    assert!(action.availability.enabled());
    app.controller.dispatch(&action.id, InvocationOrigin::F6).unwrap();
    app.controller.select_objects(&ids).unwrap();
    app.controller.refresh_addon_session();
    for arg in ["Count=2", "GemTops=Yes","Down"] { app.controller.submit(arg).unwrap(); }
    let before = app.controller.document().clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.,1050.))),
            events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    let f4 = |pressed| Event::Key { key:Key::F4, physical_key:None, pressed, repeat:false, modifiers:Modifiers::NONE };
    frame(&mut app, vec![]);
    app.transcript.set_draft("Roll=30");
    frame(&mut app, vec![f4(true),f4(false)]);
    assert_eq!(app.transcript.draft(), "Roll=30");
    assert!(app.controller.prompt_text().to_lowercase().contains("direction=down"));
    app.transcript.set_draft("");
    frame(&mut app, vec![f4(true),f4(false)]);
    assert!(app.controller.prompt_text().to_lowercase().contains("direction=f4"),"{}",app.controller.prompt_text());
    assert_eq!(app.controller.document(), &before);
    assert_eq!(app.controller.addon_session().unwrap().reply.preview_transforms.len(), 2);
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 4);
    for copy in app.controller.document().entities.values().filter(|e| !ids.contains(&e.id)) {
        assert_eq!(gem_record(copy).unwrap().gem_id.0, copy.id);
        let p = copy.placement.point(table).unwrap();
        assert!((p[0]-3.).abs()<1e-8 && (p[2]-4.).abs()<1e-8);
        let length = (25.+p[1]*p[1]).sqrt();
        assert!((copy.placement.0[2][2]-4./length).abs()<1e-8);
    }
    assert_eq!(app.controller.coordinator().undo_len(), 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_outside_f6_edits_history_instead_of_adding_another_rail() {
    let tmp = std::env::temp_dir().join(format!("lamynus-rail-f6-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("edit outside")).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    for arg in ["RingRail","Diameter=18",""] { app.controller.submit(arg).unwrap(); }
    let inner = *app.controller.document().entities.keys().next().unwrap();
    app.controller.select_objects(&[inner]).unwrap();
    assert!(!app.resolve_f6_action("_gvOutsideRingRail","Edit Outside").availability.enabled());
    assert_eq!(app.resolve_f6_action("_gvProfilePlacer","Add Profiles").id, "BuilderProfilePlacer");
    for arg in ["gvOutsideRingRail","SideThickness=2.1",""] { app.controller.submit(arg).unwrap(); }
    let outer = *app.controller.document().entities.keys().find(|id| **id != inner).unwrap();
    let before = app.controller.document().clone();
    app.controller.select_objects(&[outer]).unwrap();
    let menu = app.f6_context();
    assert_eq!(menu.actions.iter().filter(|a| a.label=="Edit Outside").count(), 1);
    let edit = &menu.actions[0];
    assert_eq!(edit.label, "Edit Outside");
    assert!(edit.availability.enabled());
    assert_eq!(edit.id,"EditHistory");
    app.controller.dispatch(&edit.id, InvocationOrigin::F6).unwrap();
    assert_eq!(app.controller.builder().unwrap().field("side_mm").unwrap().numeric(),Some(2.1));
    for arg in ["SideThickness=2.5",""] { app.controller.submit(arg).unwrap(); }
    assert_eq!(app.controller.document().entities.len(),2);
    assert_ne!(app.controller.document().entities[&outer].geometry,before.entities[&outer].geometry);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);
    let mut locked = before;
    let owner = locked.history.owner(outer).unwrap();
    locked.history.recipes.get_mut(&owner).unwrap().policy.lock = true;
    let mut blocked = lamynus_app::ui::MatrixApp::new(locked).unwrap();
    blocked.controller.select_objects(&[outer]).unwrap();
    assert!(!blocked.resolve_f6_action("_gvOutsideRingRail","Edit Outside").availability.enabled());
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_outside_rail_drag_without_intermediate_frame() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_scene::workspace::ViewId;
    let tmp = std::env::temp_dir().join(format!("lamynus-outside-input-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("outside input")).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    app.controller.attach_addons(host(&tmp), &names);
    for arg in ["RingRail", "Diameter=18", "", "gvOutsideRingRail"] {
        app.controller.submit(arg).unwrap();
    }
    let before = app.controller.document().clone();
    let ctx = egui::Context::default();
    let mut time = 0.;
    let mut frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
        time += 1. / 30.;
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600., 1050.))),
            time: Some(time), events, ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    assert!(!app.controller.prompt_text().contains("RingSize="), "bound rail owns sizing");
    let view = ViewId::ThroughFinger;
    let rect = app.view_rects[&view];
    let viewport = lamynus_scene::camera::Viewport {
        origin: [rect.left() as f64, rect.top() as f64],
        size: [rect.width() as f64, rect.height() as f64],
    };
    for (key, start, end, expected) in [
        ("orr_bottom", [0.,0.,-10.5], [0.,0.,-12.], 3.),
        ("orr_side", [10.8,0.,0.], [12.4,0.,0.], 3.4),
        ("orr_top", [0.,0.,12.], [0.,0.,13.], 4.),
    ] {
        let project = |point| {
            let hit = app.controller.workspace.views[&view].camera.project(point, viewport).unwrap().unwrap();
            egui::pos2(hit.screen[0] as f32, hit.screen[1] as f32)
        };
        let (from, to) = (project(start), project(end));
        let button = |pos, pressed| Event::PointerButton {
            pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
        };
        let mut down = vec![Event::PointerMoved(from), button(from, true)];
        let mut up = vec![button(to, false)];
        // Windows can batch the first move with either the press or the release.
        match key {
            "orr_bottom" => down.push(Event::PointerMoved(to)),
            "orr_side" => {
                down.push(Event::PointerMoved(to));
                down.append(&mut up);
            }
            _ => up.insert(0, Event::PointerMoved(to)),
        }
        frame(&mut app, down);
        frame(&mut app, up);
        assert!(matches!(app.controller.addon_builder().unwrap().value(key),
            Some(lamynus_addons::settings::SettingValue::Float(v)) if (v-expected).abs()<1e-4),
            "{key} {from:?} -> {to:?}: {}", app.controller.prompt_text());
        assert_eq!(app.controller.document(), &before);
        assert_eq!(app.controller.coordinator().undo_len(), 1);
    }
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 2);
    assert_eq!(app.controller.coordinator().undo_len(), 2);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document(), &before);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_blend_chain_shared_start_and_quad_mirror() {
    use serde_json::json;
    let tmp=std::env::temp_dir().join(format!("lamynus-blend-{}",uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut c=Controller::new(Document::with_template_tolerance("blend"),Limits::default()).unwrap();
    let feats=features();
    let names:Vec<_>=feats.iter().map(|(id,command)|FeatureName{id,command:command.as_deref()}).collect();
    c.attach_addons(host(&tmp),&names);
    c.submit("gvRPSupport").unwrap();
    assert!(c.prompt_text().contains("Blend Supports"));
    for mode in ["Position", "Tangency", "Continuity"] {
        c.submit("L").unwrap();
        assert!(c.prompt_text().contains(&format!("BlendContinuity={mode}")));
        assert_eq!(c.prompt_text().contains("BlendTension="), mode != "Position");
    }
    c.session_point([1.,2.,3.]).unwrap();
    assert!(c.session_point([1.,2.,3.]).is_err());
    c.session_point([7.,2.,3.]).unwrap();
    assert_eq!(c.addon_session().unwrap().reply.state["tip"],json!([7.,2.,3.]));
    c.submit("C").unwrap();
    assert_eq!(c.addon_session().unwrap().reply.state["tip"],json!([1.,2.,3.]));
    for arg in ["ArmLength=1.5","BlendTension=1.2","BlendContinuity=tangency",
        "StartDiameter=1.2","EndDiameter=0.55","MirrorX=Yes","MirrorY=Yes"] {
        c.submit(arg).unwrap();
    }
    c.session_point([7.,8.,3.]).unwrap();
    assert_eq!(c.addon_session().unwrap().reply.state["branch_count"],8);
    c.submit("U").unwrap();
    assert_eq!(c.addon_session().unwrap().reply.state["branch_count"],4);
    assert!(c.document().entities.is_empty());
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(),4);
    assert_eq!(c.coordinator().undo_len(),1);
    c.undo().unwrap();
    assert!(c.document().entities.is_empty());
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_tapered_support_two_point_shared_tip_and_single_undo() {
    let tmp=std::env::temp_dir().join(format!("lamynus-tapered-input-{}",uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut c=Controller::new(Document::with_template_tolerance("tapered"),Limits::default()).unwrap();
    let feats=features();
    let names:Vec<_>=feats.iter().map(|(id,command)|FeatureName{id,command:command.as_deref()}).collect();
    c.attach_addons(host(&tmp),&names);
    c.submit("gvRPSupportLine").unwrap();
    c.session_point([1.,1.,2.]).unwrap();
    c.submit("AutoProject=No").unwrap();
    c.submit("SharedStartPoint=Yes").unwrap();
    c.submit("MirrorX=Yes").unwrap();
    c.submit("StartDiameter=0.8").unwrap();
    c.submit("EndDiameter=1.8").unwrap();
    assert!(c.session_point([1.,1.,2.]).is_err());
    c.session_point([2.,1.,0.]).unwrap();
    c.session_point([3.,1.,0.]).unwrap();
    c.submit("U").unwrap();
    assert!(c.prompt_text().contains("select end point"));
    assert_eq!(c.addon_session().unwrap().reply.state["groups"].as_array().unwrap().len(), 1);
    c.session_point([3.,1.,0.]).unwrap();
    assert!(c.document().entities.is_empty());
    assert_eq!(c.coordinator().undo_len(),0);
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(),4);
    assert_eq!(c.coordinator().undo_len(),1);
    c.undo().unwrap();
    assert!(c.document().entities.is_empty());
    c.submit("gvRPSupportLine").unwrap();
    c.session_point([1.,1.,2.]).unwrap();
    c.session_point([3.,1.,0.]).unwrap();
    c.cancel();
    assert!(c.document().entities.is_empty());
    assert_eq!(c.coordinator().undo_len(),0);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_cylinder_shift_clicks_remember_dimensions_repeat_and_undo() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_scene::workspace::ViewId;
    let tmp=std::env::temp_dir().join(format!("lamynus-cylinder-input-{}",uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut app=lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("cylinder input")).unwrap();
    let feats=features();
    let names:Vec<_>=feats.iter().map(|(id,command)|FeatureName{id,command:command.as_deref()}).collect();
    app.controller.attach_addons(host(&tmp),&names);
    app.controller.submit("gvRPSupportCylinder").unwrap();
    assert_eq!(app.controller.addon_session().unwrap().reply.state["cylinder_stage"],"base");
    app.controller.submit("DefineDimensions=Yes").unwrap();
    app.controller.session_point([0.,0.,0.]).unwrap();
    app.controller.session_point([1.,0.,0.]).unwrap();
    for stage in ["diameter", "base"] {
        app.controller.submit("U").unwrap();
        assert_eq!(app.controller.addon_session().unwrap().reply.state["cylinder_stage"], stage);
        assert_eq!(app.controller.addon_session().unwrap().last_point, (stage == "diameter").then_some([0.; 3]));
    }
    app.controller.submit("DefineDimensions=No").unwrap();
    let ctx=egui::Context::default();
    let mut time=0.;
    let mut frame=|app:&mut lamynus_app::ui::MatrixApp, mut events:Vec<Event>, modifiers:Modifiers| {
        time+=1./30.;
        events.insert(0,Event::ModifiersChanged(modifiers));
        let mut output=ctx.run_ui(egui::RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,Vec2::new(1280.,1000.))),time:Some(time),events,..Default::default()},|ui|app.show(ui));
        output.textures_delta.clear();
    };
    frame(&mut app,vec![],Modifiers::NONE); frame(&mut app,vec![],Modifiers::NONE);
    let rect=app.view_rects[&ViewId::ThroughFinger];
    let viewport=lamynus_scene::camera::Viewport{origin:[rect.left() as f64,rect.top() as f64],size:[rect.width() as f64,rect.height() as f64]};
    let camera=&app.controller.workspace.views[&ViewId::ThroughFinger].camera;
    let project=|point| {let p=camera.project(point,viewport).unwrap().unwrap();egui::pos2(p.screen[0] as f32,p.screen[1] as f32)};
    // Keep the gesture below the floating Builder window and parameter card.
    let points=[project([14.,0.,-6.]),project([15.,0.,-6.]),project([14.,0.,-1.])];
    let shift=Modifiers{shift:true,..Modifiers::NONE};
    for (index,point) in points.into_iter().enumerate() {
        frame(&mut app,vec![Event::PointerMoved(point)],shift);
        frame(&mut app,vec![],shift);
        for pressed in [true,false] {
            frame(&mut app,vec![Event::ModifiersChanged(shift),Event::PointerMoved(point),Event::PointerButton{pos:point,button:PointerButton::Primary,pressed,modifiers:shift}],shift);
        }
        if index<2 {
            assert!(app.controller.document().entities.is_empty());
            assert_eq!(app.controller.coordinator().undo_len(),0);
            assert_eq!(app.controller.addon_session().unwrap().reply.state["cylinder_stage"],if index==0{"diameter"}else{"height"}, "point={point:?}, rect={rect:?}, status={}, transcript={}", app.status_line(), app.transcript.text());
        }
    }
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.document().entities.len(),1);
    assert_eq!(app.controller.coordinator().undo_len(),1);
    frame(&mut app,vec![Event::Key{key:egui::Key::Enter,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}],Modifiers::NONE);
    assert!(app.controller.addon_session().is_some(),"Enter must repeat: last={:?}, focus={:?}, wants={}, status={}, transcript={}",app.controller.addon_repeatable(),ctx.memory(|m|m.focused()),ctx.egui_wants_keyboard_input(),app.status_line(),app.transcript.text());
    let builder=app.controller.addon_builder().unwrap();
    let number=|key|match builder.value(key){Some(lamynus_addons::settings::SettingValue::Float(value))=>*value,_=>panic!("missing {key}")};
    assert!((number("pr_diameter")-2.).abs()<1e-4);
    assert!((number("pr_cylinder_height")-5.).abs()<1e-4);
    assert_eq!(builder.value("pr_define_dimensions"),Some(&lamynus_addons::settings::SettingValue::Bool(false)));
    app.controller.session_point([8.,0.,2.]).unwrap();
    assert_eq!(app.controller.document().entities.len(),2);
    assert_eq!(app.controller.coordinator().undo_len(),2);
    app.controller.undo().unwrap(); app.controller.undo().unwrap();
    assert!(app.controller.document().entities.is_empty());
    app.controller.submit("gvRPSupportCylinder").unwrap();
    app.controller.submit("DefineDimensions=Yes").unwrap();
    app.controller.session_point([1.,1.,0.]).unwrap();
    app.controller.cancel();
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.coordinator().undo_len(),0);
    assert_eq!(app.controller.coordinator().redo_len(),2);
    drop(app);fs::remove_dir_all(tmp).unwrap();
}

fn tools_host(tmp: &Path) -> Arc<Mutex<Host>> {
    let catalog = lamynus_app::addons::catalog().unwrap();
    let stage = tmp.join("stage-tools");
    fs::create_dir_all(&stage).unwrap();
    let manifest = fs::read_to_string(repo().join("addons/tools/addon/lamynus_addon.toml")).unwrap()
        .replace("@PLATFORM@", "any").replace("runtime = \"native\"", "runtime = \"python\"")
        .replace("@ENTRY@", "entry.bin");
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::write(stage.join("entry.bin"), b"in-process").unwrap();
    let (_, bytes) = build_package(&stage, Some(&catalog)).unwrap();
    let package = tmp.join("tools.zip");
    fs::write(&package, bytes).unwrap();
    let mut host = Host::new(HostConfig::new(lamynus_app::addons::lamynus_version(), catalog, tmp.join("config")));
    host.register_runtime(RuntimeKind::Python, Box::new(InProcess));
    host.startup(&Startup::default());
    assert!(host.install_zip(&package, &InstallOptions { enable: true, ..Default::default() }).unwrap().enabled);
    Arc::new(Mutex::new(host))
}

fn boolean_host(tmp: &Path) -> Arc<Mutex<Host>> {
    let catalog = lamynus_app::addons::catalog().unwrap();
    let stage = tmp.join("stage-boolean");
    fs::create_dir_all(&stage).unwrap();
    let manifest = fs::read_to_string(repo().join("addons/setting_tools/boolean/addon/lamynus_addon.toml")).unwrap()
        .replace("@PLATFORM@", "any").replace("runtime = \"native\"", "runtime = \"python\"")
        .replace("@ENTRY@", "entry.bin");
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::write(stage.join("entry.bin"), b"in-process").unwrap();
    let (_, bytes) = build_package(&stage, Some(&catalog)).unwrap();
    let package = tmp.join("boolean.zip"); fs::write(&package, bytes).unwrap();
    let mut host = Host::new(HostConfig::new(lamynus_app::addons::lamynus_version(), catalog, tmp.join("config")));
    host.register_runtime(RuntimeKind::Python, Box::new(InProcess));
    host.startup(&Startup::default());
    assert!(host.install_zip(&package, &InstallOptions { enable: true, ..Default::default() }).unwrap().enabled);
    Arc::new(Mutex::new(host))
}

#[test]
fn tools_menu_route_snapshot_covers_all_icons_and_fallbacks() {
    use lamynus_app::menu_catalog::TOOLS;
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    assert_eq!(TOOLS.len(), 31);
    let mut rows = Vec::new();
    for matrix in [false, true] {
        let tmp = std::env::temp_dir().join(format!("lamynus-tools-routes-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let addon = if matrix { host(&tmp) } else { tools_host(&tmp) };
        let package = if matrix { "lamynus_matrix" } else { "lamynus_tools" };
        let mut c = Controller::new(Document::with_template_tolerance("tools routes"), Limits::default()).unwrap();
        c.attach_addons(addon.clone(), &names);
        for icon in TOOLS {
            let target = c.icon_target(icon, None);
            if matrix || *icon != "BuilderBooleanBuilder" {
                let target = target.as_ref().expect("provided Tools route");
                assert!(target.addon, "{package}: {icon}");
                assert_eq!(&target.command, icon, "{package}: {icon}");
                if *icon == "gvJoinHistory" { assert!(target.enabled); }
            }
            rows.push(serde_json::json!({"package":package,"state":"enabled","icon":icon,
                "route":target.as_ref().map(|t| &t.command),"addon":target.as_ref().map(|t| t.addon),"enabled":target.as_ref().map(|t| t.enabled)}));
        }
        addon.lock().unwrap().disable(package).unwrap();
        c.refresh_addon_names(&names);
        for icon in TOOLS {
            let target = c.icon_target(icon, None);
            if let Some(target) = &target { assert!(!target.addon, "disabled package: {icon}"); }
            if *icon == "BuilderProfile" {
                assert!(!target.as_ref().expect("Profile fallback").enabled);
            }
            rows.push(serde_json::json!({"package":package,"state":"disabled","icon":icon,
                "route":target.as_ref().map(|t| &t.command),"addon":target.as_ref().map(|t| t.addon),"enabled":target.as_ref().map(|t| t.enabled)}));
        }
        fs::remove_dir_all(tmp).unwrap();
    }
    let snapshot = serde_json::json!({"date":"2026-11-17", "scope":"headless icon_target resolution; no command completion claim", "rows":rows});
    if let Some(path) = std::env::var_os("LAMYNUS_TOOLS_ROUTE_SNAPSHOT") {
        fs::write(path, serde_json::to_vec_pretty(&snapshot).unwrap()).unwrap();
    }
}

#[test]
fn join_history_creation_is_visible_and_enabled() {
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    for matrix in [false, true] {
        let tmp = std::env::temp_dir().join(format!("lamynus-join-enabled-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let addon = if matrix { host(&tmp) } else { tools_host(&tmp) };
        let package = if matrix { "lamynus_matrix" } else { "lamynus_tools" };
        let mut doc = Document::with_template_tolerance("join enabled");
        let a = Entity::new("a", Geometry::Curve(Curve::Line { start: [0., 0., 0.], end: [5., 0., 0.], domain: [0., 1.] }), None);
        let b = Entity::new("b", Geometry::Curve(Curve::Line { start: [5., 0., 0.], end: [5., 5., 0.], domain: [0., 1.] }), None);
        let (a_id, b_id) = (a.id, b.id);
        doc.entities.insert(a_id, a);
        doc.entities.insert(b_id, b);
        let mut c = Controller::new(doc, Limits::default()).unwrap();
        c.attach_addons(addon.clone(), &names);
        let target = c.icon_target("gvJoinHistory", None).unwrap();
        assert!(target.addon && target.enabled);
        for name in ["gvJoinHistory", "JoinHistory", "LAMYNUS-TOOLS-017"] {
            assert!(c.is_available(name), "{name}");
        }
        c.select_objects(&[a_id, b_id]).unwrap();
        c.submit("gvJoinHistory").unwrap();
        assert_eq!(c.document().entities.len(), 3, "joined curve entity inserted");
        c.undo().unwrap();
        assert_eq!(c.document().entities.len(), 2);
        addon.lock().unwrap().disable(package).unwrap();
        c.refresh_addon_names(&names);
        let target = c.icon_target("gvJoinHistory", None).unwrap();
        assert!(!target.addon && target.enabled);
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn boolean_builder_refusal_through_host_preserves_document_and_undo() {
    use lamynus_core::{geometry::Mesh, model::{Definition, Entity}};
    let tmp = std::env::temp_dir().join(format!("lamynus-boolean-refusal-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("boolean refusal");
    let valid = Entity::new("closed", Geometry::Mesh(Mesh {
        vertices: vec![[0., 0., 0.], [4., 0., 0.], [0., 4., 0.], [0., 0., 4.]],
        faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
        normals: vec![], colors: vec![], corner_uvs: vec![],
    }), None);
    let invalid = Entity::new("open", Geometry::Mesh(Mesh {
        vertices: vec![[1., 1., 1.], [2., 1., 1.], [1., 2., 1.]],
        faces: vec![vec![0, 1, 2]], normals: vec![], colors: vec![], corner_uvs: vec![],
    }), None);
    let mut cutter = Entity::new("cutter", valid.geometry.clone(), None);
    cutter.placement = lamynus_core::geometry::Transform::translation([1., 0., 0.]);
    let definition = Definition::new("mesh definition", vec![Entity::new("member", valid.geometry.clone(), None)]);
    let mut instance = Entity::new("instance", Geometry::Instance(definition.id), None);
    instance.placement = lamynus_core::geometry::Transform::translation([-0.5, 0., 0.]);
    let instance_id = instance.id;
    doc.definitions.insert(definition.id, definition);
    doc.entities.insert(instance_id, instance);
    let (valid_id, invalid_id, cutter_id) = (valid.id, invalid.id, cutter.id);
    doc.entities.insert(valid_id, valid);
    doc.entities.insert(invalid_id, invalid);
    doc.entities.insert(cutter_id, cutter);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    let before = c.document().clone();
    c.select_objects(&[invalid_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    assert!(c.submit("").is_err());
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), 0);
    c.select_objects(&[valid_id]).unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    c.select_objects(&[invalid_id]).unwrap();
    c.refresh_addon_session();
    assert!(c.submit("").is_err());
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), 0);
    assert!(c.addon_session().is_some());
    c.cancel_addon_session();
    // A caller can edit a previously accepted source while the add-on is waiting for cutters.
    // The retained first-group snapshot must not be used after that edit.
    c.select_objects(&[valid_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[cutter_id]).unwrap();
    c.refresh_addon_session();
    assert!(!c.addon_session().unwrap().lines.is_empty(), "{:?}", c.addon_session().unwrap().reply.error);
    let old_preview = c.addon_session().unwrap().lines.clone();
    c.center_selected().unwrap();
    c.refresh_addon_session();
    assert_ne!(c.addon_session().unwrap().lines, old_preview, "a changed cutter refreshes the preview even without a selection change");
    c.select_objects(&[valid_id]).unwrap();
    c.center_selected().unwrap();
    let after_edit = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.refresh_addon_session();
    assert!(c.addon_session().unwrap().lines.is_empty(), "a stale object clears preview on refresh");
    assert!(matches!(c.submit(""), Err(lamynus_core::Error::Stale(_))));
    assert_eq!(c.document(), &after_edit);
    assert_eq!(c.coordinator().undo_len(), undo);
    assert!(c.addon_session().unwrap().lines.is_empty());
    c.cancel_addon_session();
    c.undo().unwrap();
    c.undo().unwrap();
    assert_eq!(c.document(), &before);
    c.select_objects(&[valid_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[cutter_id]).unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    assert_ne!(c.document(), &before);
    assert!(c.addon_session().is_none());
    c.undo().unwrap();
    assert_eq!(c.document(), &before);
    c.select_objects(&[instance_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[cutter_id]).unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    assert!(matches!(c.document().entities[&instance_id].geometry, Geometry::Mesh(_)));
    c.undo().unwrap();
    assert_eq!(c.document(), &before);
    c.select_objects(&[valid_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    c.submit("KeepCutters=Yes").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[instance_id]).unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    assert_eq!(c.document().entities[&instance_id], before.entities[&instance_id]);
    c.undo().unwrap();
    assert_eq!(c.document(), &before);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn boolean_builder_receives_source_mesh_in_world_units() {
    use lamynus_core::{geometry::{Mesh, Transform}, model::{Definition, Entity}};
    let tmp = std::env::temp_dir().join(format!("lamynus-boolean-source-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("Boolean source");
    doc.tolerance = Some(lamynus_core::history::Tolerance::try_new(0.02, 0.01, 0.1).unwrap());
    let mesh = Mesh { vertices: vec![[0., 0., 0.], [2., 0., 0.], [2., 2., 0.], [0., 2., 0.]],
        faces: vec![vec![0, 1, 2, 3]], normals: vec![], colors: vec![], corner_uvs: vec![] };
    let mut entity = Entity::new("quad", Geometry::Mesh(mesh), None);
    entity.placement = Transform::translation([3., 1., 0.]);
    let id = entity.id;
    let mut member = Entity::new("member", entity.geometry.clone(), None);
    member.placement = Transform::translation([0., 2., 0.]);
    let inner = Definition::new("inner", vec![member]);
    let mut nested = Entity::new("nested", Geometry::Instance(inner.id), None);
    nested.placement = Transform::translation([0., 0., 1.]);
    let outer = Definition::new("outer", vec![nested]);
    let mut instance = Entity::new("instance", Geometry::Instance(outer.id), None);
    instance.placement = Transform::translation([3., 1., 0.]);
    let instance_id = instance.id;
    doc.definitions.insert(inner.id, inner);
    doc.definitions.insert(outer.id, outer);
    doc.entities.insert(instance_id, instance);
    let multi = Definition::new("multiple", vec![Entity::new("a", entity.geometry.clone(), None), Entity::new("b", entity.geometry.clone(), None)]);
    let multi_instance = Entity::new("multi", Geometry::Instance(multi.id), None);
    let multi_id = multi_instance.id;
    doc.definitions.insert(multi.id, multi);
    doc.entities.insert(multi_id, multi_instance);
    doc.entities.insert(id, entity);
    let concave = Entity::new("concave", Geometry::Mesh(Mesh {
        vertices: vec![[0., 0., 0.], [2., 0., 0.], [0.5, 0.5, 0.], [0., 2., 0.]],
        faces: vec![vec![0, 1, 2, 3]], normals: vec![], colors: vec![], corner_uvs: vec![],
    }), None);
    let concave_id = concave.id;
    doc.entities.insert(concave_id, concave);
    let crossed = Entity::new("crossed", Geometry::Mesh(Mesh {
        vertices: vec![[0., 0., 0.], [2., 2., 0.], [0., 2., 0.], [2., 0., 0.]],
        faces: vec![vec![0, 1, 2, 3]], normals: vec![], colors: vec![], corner_uvs: vec![],
    }), None);
    let crossed_id = crossed.id;
    doc.entities.insert(crossed_id, crossed);
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut h = Host::new(HostConfig::new(lamynus_app::addons::lamynus_version(), catalog.clone(), tmp.join("config")));
    let recorded = Arc::new(Mutex::new(Vec::new()));
    h.register_runtime(RuntimeKind::Python, Box::new(RecordingRuntime(recorded.clone())));
    h.startup(&Startup::default());
    let zip = stage_zip(&tmp, &catalog);
    assert!(h.install_zip(&zip, &InstallOptions { enable: true, ..Default::default() }).unwrap().enabled);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.select_objects(&[id]).unwrap();
    c.attach_addons(Arc::new(Mutex::new(h)), &[]);
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    let events = recorded.lock().unwrap();
    assert_eq!(events.last().unwrap().settings["_lamynus_document_tolerance_mm"].as_f64(), Some(0.02));
    let selected = &events.last().unwrap().selection[0];
    let actual = selected.mesh.as_ref().unwrap();
    assert_eq!(actual.vertices, vec![[3., 1., 0.], [5., 1., 0.], [5., 3., 0.], [3., 3., 0.]]);
    assert_eq!(actual.triangles.len(), 2);
    assert_eq!(selected.bbox, [[3., 1., 0.], [5., 3., 0.]]);
    drop(events);
    c.cancel_addon_session();
    #[cfg(feature = "occt-brep")]
    {
    c.request_viewport_detail(lamynus_app::display::ViewportDetail::High).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while c.viewport_detail_pending() {
        if let Some(result) = c.poll_viewport_detail() { result.unwrap(); }
        assert!(std::time::Instant::now() < deadline, "viewport detail timeout");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    let events = recorded.lock().unwrap();
    assert_eq!(events.first().unwrap().selection[0].mesh, events.last().unwrap().selection[0].mesh);
    drop(events);
    c.cancel_addon_session();
    }
    c.select_objects(&[instance_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    let events = recorded.lock().unwrap();
    let selected = &events.last().unwrap().selection[0];
    assert_eq!(selected.kind, "mesh");
    assert_eq!(selected.mesh.as_ref().unwrap().vertices, vec![[3., 3., 1.], [5., 3., 1.], [5., 5., 1.], [3., 5., 1.]]);
    drop(events);
    c.cancel_addon_session();
    c.select_objects(&[multi_id]).unwrap();
    assert!(matches!(c.run_addon_command("BuilderBooleanBuilder"), Err(lamynus_core::Error::Unsupported(_))));
    c.select_objects(&[concave_id]).unwrap();
    c.run_addon_command("BuilderBooleanBuilder").unwrap();
    let events = recorded.lock().unwrap();
    let mesh = events.last().unwrap().selection[0].mesh.as_ref().unwrap();
    assert_eq!(mesh.triangles.len(), 2);
    let area: f64 = mesh.triangles.iter().map(|triangle| {
        let [a,b,c] = triangle.map(|i| mesh.vertices[i as usize]);
        ((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])) / 2.
    }).sum();
    assert!((area - 1.).abs() < 1e-10);
    drop(events);
    c.cancel_addon_session();
    c.select_objects(&[crossed_id]).unwrap();
    assert!(c.run_addon_command("BuilderBooleanBuilder").is_err());
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn boolean_builder_worker_commits_cancels_and_rejects_stale_selection() {
    use lamynus_core::{geometry::{Mesh, Transform}, model::Entity};
    for mode in 0..20 {
        let tmp = std::env::temp_dir().join(format!("lamynus-boolean-worker-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mesh = Mesh { vertices: vec![[0.,0.,0.],[4.,0.,0.],[0.,4.,0.],[0.,0.,4.]],
            faces: vec![vec![0,2,1],vec![0,1,3],vec![1,2,3],vec![2,0,3]], normals: vec![], colors: vec![], corner_uvs: vec![] };
        let object = Entity::new("object", Geometry::Mesh(mesh.clone()), None);
        let mut cutter = Entity::new("cutter", Geometry::Mesh(mesh.clone()), None);
        cutter.placement = Transform::translation([if mode == 4 { 20. } else { 1. },0.,0.]);
        let (a, b) = (object.id, cutter.id);
        let mut doc = Document::with_template_tolerance("Boolean worker");
        if mode == 19 {
            let definition = lamynus_core::model::Definition::new("cutter mesh", vec![Entity::new("member", Geometry::Mesh(mesh.clone()), None)]);
            cutter.geometry = Geometry::Instance(definition.id);
            doc.definitions.insert(definition.id, definition);
        }
        doc.entities.insert(a, object);
        doc.entities.insert(b, cutter);
        let extra = if mode == 7 || mode == 17 {
            let mut object = Entity::new("second object", Geometry::Mesh(mesh.clone()), None);
            object.placement = Transform::translation([0., 10., 0.]);
            let mut cutter = Entity::new("second cutter", Geometry::Mesh(mesh), None);
            cutter.placement = Transform::translation([1., 10., 0.]);
            let ids = (object.id, cutter.id);
            doc.entities.insert(object.id, object);
            doc.entities.insert(cutter.id, cutter);
            Some(ids)
        } else { None };
        let reopen_path = tmp.join("reopen.lamx");
        if mode == 11 {
            lamynus_archive::Archive::save(&reopen_path, &doc, &Limits::default(), &lamynus_core::transaction::Cancellation::default()).unwrap();
        }
        let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
        let feats = features();
        let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
        app.controller.attach_addons(if mode == 12 { boolean_host(&tmp) } else { host(&tmp) }, &names);
        if mode == 11 {
            app.controller.begin_file_operation(lamynus_app::file_lifecycle::FileKind::Open).unwrap();
            let token = app.controller.file_operation().unwrap().token();
            app.controller.accept_file_path(token, &reopen_path).unwrap();
        }
        let objects = extra.map_or_else(|| vec![a], |(object, _)| vec![a, object]);
        app.controller.select_objects(&objects).unwrap();
        if mode == 1 {
            app.controller.submit("BooleanBuilder").unwrap();
        } else {
            let target = app.controller.icon_target("BuilderBooleanBuilder", None).unwrap();
            assert!(target.addon && target.enabled);
            app.controller.run_addon_command(&target.command).unwrap();
        }
        if mode == 3 { app.controller.submit("KeepCutters=Yes").unwrap(); }
        if mode == 4 { app.controller.submit("Mode=Intersection").unwrap(); }
        if mode == 9 { app.controller.submit("Mode=Union").unwrap(); }
        if mode == 10 { app.controller.submit("Mode=Intersection").unwrap(); }
        app.controller.submit("").unwrap();
        let cutters = extra.map_or_else(|| vec![b], |(_, cutter)| vec![b, cutter]);
        app.controller.select_objects(&cutters).unwrap();
        app.controller.refresh_addon_session();
        assert!(app.controller.boolean_builder_worker_preview());
        if mode == 18 {
            let before = app.controller.document().clone();
            app.controller.submit("").unwrap();
            app.controller.select_objects(&[a]).unwrap();
            assert!(matches!(app.controller.poll_boolean_builder_worker(), Some(Err(lamynus_core::Error::Stale(_)))));
            assert_eq!(app.controller.document(), &before);
            assert_eq!(app.controller.coordinator().undo_len(), 0);
            fs::remove_dir_all(tmp).unwrap();
            continue;
        }
        if mode == 15 || mode == 16 || mode == 17 {
            let before = app.controller.document().clone();
            let ctx = eframe::egui::Context::default();
            if mode != 16 { app.controller.submit("").unwrap(); } else {
                let mut output = ctx.run_ui(eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::Vec2::new(1280., 900.))),
                    events: vec![eframe::egui::Event::Key { key: eframe::egui::Key::Enter, physical_key: None,
                        pressed: true, repeat: false, modifiers: eframe::egui::Modifiers::NONE }], ..Default::default()
                }, |ui| app.show(ui));
                output.textures_delta.clear();
            }
            assert!(app.controller.boolean_builder_worker_pending() || app.controller.document() != &before, "mode {mode}: Enter neither committed nor kept the worker");
            assert!(!app.controller.boolean_builder_worker_preview());
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while app.controller.boolean_builder_worker_pending() {
                if let Some(result) = app.controller.poll_boolean_builder_worker() { result.unwrap(); break; }
                assert!(std::time::Instant::now() < deadline, "promoted Boolean preview timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert_ne!(app.controller.document(), &before);
            if let Some((object, cutter)) = extra {
                assert_ne!(app.controller.document().entities[&object].geometry, before.entities[&object].geometry);
                assert!(!app.controller.document().entities.contains_key(&cutter));
            }
            assert_eq!(app.controller.coordinator().undo_len(), 1);
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document(), &before);
            fs::remove_dir_all(tmp).unwrap();
            continue;
        }
        if mode == 13 || mode == 14 {
            let before = app.controller.document().clone();
            if mode == 13 { app.controller.select_objects(&[a]).unwrap(); }
            else { app.controller.set_builder_text("bb_mode", "union").unwrap(); }
            assert!(matches!(app.controller.poll_boolean_builder_worker(), Some(Err(lamynus_core::Error::Stale(_)))));
            assert_eq!(app.controller.document(), &before);
            assert!(app.controller.addon_session().unwrap().lines.is_empty());
            if mode == 13 { app.controller.select_objects(&[b]).unwrap(); }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while !app.controller.boolean_builder_worker_pending() {
                app.controller.refresh_addon_session();
                assert!(std::time::Instant::now() < deadline, "stale preview retry timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            loop {
                if let Some(result) = app.controller.poll_boolean_builder_worker() { result.unwrap(); break; }
                assert!(std::time::Instant::now() < deadline, "retried preview timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(!app.controller.addon_session().unwrap().lines.is_empty());
            assert_eq!(app.controller.document(), &before);
            fs::remove_dir_all(tmp).unwrap();
            continue;
        }
        let preview_deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let preview_result = if mode == 0 {
            let ctx = eframe::egui::Context::default();
            while app.controller.boolean_builder_worker_pending() {
                let mut output = ctx.run_ui(eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::Vec2::new(1280., 900.))),
                    ..Default::default()
                }, |ui| app.show(ui));
                output.textures_delta.clear();
                assert!(std::time::Instant::now() < preview_deadline, "Boolean preview UI timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Ok(())
        } else { loop {
            if let Some(result) = app.controller.poll_boolean_builder_worker() { break result; }
            assert!(std::time::Instant::now() < preview_deadline, "Boolean preview timeout");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }};
        if mode == 4 { assert!(preview_result.is_err()); } else {
            preview_result.unwrap();
            assert!(!app.controller.addon_session().unwrap().lines.is_empty());
            assert_eq!(app.controller.addon_session().unwrap().lines.len(), app.controller.addon_session().unwrap().reply.preview.len());
        }
        let before = app.controller.document().clone();
        app.controller.submit("").unwrap();
        assert!(app.controller.boolean_builder_worker_pending());
        assert!(app.controller.prompt_text().contains("computing"));
        assert_eq!(app.controller.document(), &before);
        if mode == 1 || mode == 5 || mode == 8 {
            if mode == 5 || mode == 8 {
                let ctx = eframe::egui::Context::default();
                let event = if mode == 5 { eframe::egui::Event::Key { key: eframe::egui::Key::Escape, physical_key: None,
                    pressed: true, repeat: false, modifiers: eframe::egui::Modifiers::NONE } } else { eframe::egui::Event::Text("x".into()) };
                let mut output = ctx.run_ui(eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::Vec2::new(1280., 900.))),
                    events: vec![event], ..Default::default()
                }, |ui| app.show(ui));
                output.textures_delta.clear();
            } else { app.controller.cancel_boolean_builder_worker(); }
            assert!(!app.controller.boolean_builder_worker_pending());
            assert_eq!(app.controller.document(), &before);
            if mode == 1 {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
                loop {
                    match app.controller.submit("") {
                        Ok(()) => break,
                        Err(lamynus_core::Error::Busy) => {
                            assert!(std::time::Instant::now() < deadline, "canceled worker permit not released");
                            std::thread::sleep(std::time::Duration::from_millis(1));
                        }
                        Err(error) => panic!("retry after cancellation: {error}"),
                    }
                }
                assert!(app.controller.boolean_builder_worker_pending());
                app.controller.cancel_boolean_builder_worker();
                assert_eq!(app.controller.document(), &before);
            }
        } else {
            if mode == 2 { app.controller.select_objects(&[a]).unwrap(); }
            if mode == 6 { app.controller.set_builder_text("bb_mode", "union").unwrap(); }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let result = if mode == 0 {
                let ctx = eframe::egui::Context::default();
                while app.controller.boolean_builder_worker_pending() {
                    let mut output = ctx.run_ui(eframe::egui::RawInput {
                        screen_rect: Some(eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::Vec2::new(1280., 900.))),
                        ..Default::default()
                    }, |ui| app.show(ui));
                    output.textures_delta.clear();
                    assert!(std::time::Instant::now() < deadline, "Boolean UI worker timeout");
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                Ok(())
            } else { loop {
                if let Some(result) = app.controller.poll_boolean_builder_worker() { break result; }
                assert!(std::time::Instant::now() < deadline, "Boolean worker timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }};
            if mode == 2 || mode == 6 {
                assert!(matches!(result, Err(lamynus_core::Error::Stale(_))));
                assert_eq!(app.controller.document(), &before);
                assert_eq!(app.controller.coordinator().undo_len(), 0);
            } else if mode == 4 {
                assert!(result.is_err());
                assert_eq!(app.controller.document(), &before);
                assert_eq!(app.controller.coordinator().undo_len(), 0);
                assert!(app.controller.addon_session().is_some());
            } else {
                result.unwrap();
                assert_ne!(app.controller.document(), &before);
                assert_eq!(app.controller.document().entities.contains_key(&b), mode == 3);
                if [0, 3, 9, 10].contains(&mode) {
                    let Geometry::Mesh(mesh) = &app.controller.document().entities[&a].geometry else { panic!("mesh output") };
                    let volume: f64 = mesh.faces.iter().map(|face| {
                        let a = mesh.vertices[face[0] as usize];
                        let b = mesh.vertices[face[1] as usize];
                        let c = mesh.vertices[face[2] as usize];
                        lamynus_addon_abi::session::dot(a, lamynus_addon_abi::session::cross(b, c)) / 6.0
                    }).sum();
                    let expected = if mode == 9 { 101. / 6. } else if mode == 10 { 27. / 6. } else { 37. / 6. };
                    assert!((volume.abs() - expected).abs() < 1e-6, "mode {mode}: {volume}");
                }
                if let Some((object, cutter)) = extra {
                    assert_ne!(app.controller.document().entities[&object].geometry, before.entities[&object].geometry);
                    assert!(!app.controller.document().entities.contains_key(&cutter));
                }
                assert_eq!(app.controller.coordinator().undo_len(), 1);
                let after = app.controller.document().clone();
                app.controller.undo().unwrap();
                assert_eq!(app.controller.document(), &before);
                app.controller.redo().unwrap();
                assert_eq!(app.controller.document(), &after);
            }
        }
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn boolean_preview_keeps_viewport_object_selection_available() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_core::{geometry::{Mesh, Transform}, model::Entity};
    use lamynus_scene::{camera::{Projection, Viewport}, workspace::ViewId};
    let tmp = std::env::temp_dir().join(format!("lamynus-boolean-preview-pick-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mesh = Mesh { vertices: vec![[0.,0.,0.],[4.,0.,0.],[0.,4.,0.],[0.,0.,4.]],
        faces: vec![vec![0,2,1],vec![0,1,3],vec![1,2,3],vec![2,0,3]], normals: vec![], colors: vec![], corner_uvs: vec![] };
    let object = Entity::new("object", Geometry::Mesh(mesh.clone()), None);
    let mut cutter = Entity::new("cutter", Geometry::Mesh(mesh.clone()), None);
    cutter.placement = Transform::translation([1.,0.,0.]);
    let mut next = Entity::new("next cutter", Geometry::Mesh(mesh), None);
    next.placement = Transform::translation([7.,0.,0.]);
    let (a,b,c) = (object.id,cutter.id,next.id);
    let mut doc = Document::with_template_tolerance("Boolean preview picking");
    for entity in [object,cutter,next] { doc.entities.insert(entity.id, entity); }
    let mut app = lamynus_app::ui::MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(host(&tmp), &[]);
    let view = ViewId::LookingDown;
    app.controller.workspace.views.get_mut(&view).unwrap().camera.projection = Projection::Orthographic { vertical_span_mm: 20. };
    let ctx = egui::Context::default();
    let frame = |app: &mut lamynus_app::ui::MatrixApp, events| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.,900.))), events, ..Default::default() }, |ui| app.show(ui));
        out.textures_delta.clear();
    };
    frame(&mut app, vec![]);
    let rect = app.view_rects[&view];
    let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
    let point = app.controller.workspace.views[&view].camera.project([7.5,0.5,0.], viewport).unwrap().unwrap().screen;
    let point = Pos2::new(point[0] as f32, point[1] as f32);
    assert!(rect.contains(point));
    app.controller.select_objects(&[a]).unwrap();
    app.controller.run_addon_command("BuilderBooleanBuilder").unwrap();
    app.controller.submit("").unwrap();
    app.controller.select_objects(&[b]).unwrap();
    app.controller.refresh_addon_session();
    assert!(app.controller.boolean_builder_worker_preview());
    frame(&mut app, vec![Event::PointerMoved(point), Event::PointerButton { pos: point, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    frame(&mut app, vec![Event::PointerMoved(point), Event::PointerButton { pos: point, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert!(app.controller.selected().contains(&c), "viewport click must select the new cutter");
    app.controller.cancel_boolean_builder_worker();
    fs::remove_dir_all(tmp).unwrap();
}

#[cfg(feature = "test-fixtures")]
#[test]
fn boolean_builder_worker_refuses_unavailable_admission_without_mutation() {
    use lamynus_core::{geometry::{Mesh, Transform}, model::Entity};
    let tmp = std::env::temp_dir().join(format!("lamynus-boolean-quota-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mesh = Mesh { vertices: vec![[0.,0.,0.],[4.,0.,0.],[0.,4.,0.],[0.,0.,4.]],
        faces: vec![vec![0,2,1],vec![0,1,3],vec![1,2,3],vec![2,0,3]], normals: vec![], colors: vec![], corner_uvs: vec![] };
    let object = Entity::new("object", Geometry::Mesh(mesh.clone()), None);
    let mut cutter = Entity::new("cutter", Geometry::Mesh(mesh), None);
    cutter.placement = Transform::translation([1.,0.,0.]);
    let (a,b) = (object.id, cutter.id);
    let mut doc = Document::with_template_tolerance("Boolean quota");
    doc.entities.insert(a, object); doc.entities.insert(b, cutter);
    let mut limits = Limits::default(); limits.max_bytes = 16 * 1024 * 1024;
    let mut c = Controller::new(doc, limits).unwrap();
    c.test_enable_background_boolean_builder();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    c.attach_addons(host(&tmp), &names);
    c.select_objects(&[a]).unwrap(); c.run_addon_command("BuilderBooleanBuilder").unwrap(); c.submit("").unwrap();
    c.select_objects(&[b]).unwrap(); c.refresh_addon_session();
    let before = c.document().clone();
    assert!(matches!(c.submit(""), Err(lamynus_core::Error::Budget(_))));
    assert!(!c.boolean_builder_worker_pending());
    assert_eq!(c.document(), &before);
    assert_eq!(c.coordinator().undo_len(), 0);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn original_tools_aliases_match_menu_routes_and_geometry() {
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    for matrix in [false, true] {
        let tmp = std::env::temp_dir().join(format!("lamynus-tools-alias-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("trace.pgm");
        let mut image = b"P5\n20 20\n255\n".to_vec();
        for y in 0..20 { for x in 0..20 { image.push(if (5..15).contains(&x) && (5..15).contains(&y) { 0 } else { 255 }); } }
        fs::write(&file, image).unwrap();
        let addon = if matrix { host(&tmp) } else { tools_host(&tmp) };
        let package = if matrix { "lamynus_matrix" } else { "lamynus_tools" };
        addon.lock().unwrap().set_setting(package, "it_file", &file.to_string_lossy()).unwrap();
        addon.lock().unwrap().set_setting(package, "it_smooth", "false").unwrap();
        for (code, alias) in [("BuilderOutsideRingRail", "gvOutsideRingRail"), ("BuilderImageTrace", "gvImageTrace")] {
            let mut c = Controller::new(Document::with_template_tolerance("tools aliases"), Limits::default()).unwrap();
            // No feature-name fallback: the package manifest itself supplies the alias.
            c.attach_addons(addon.clone(), &[]);
            assert_eq!(c.addon_code(alias).as_deref(), Some(code));
            let menu = c.icon_target(code, None).unwrap();
            assert!(menu.addon && menu.enabled && menu.command == code);
            c.run_addon_command(&menu.command).unwrap();
            let start = c.addon_session().unwrap().reply.clone();
            if code == "BuilderImageTrace" { c.session_point([0., 0., 0.]).unwrap(); } else { c.submit("").unwrap(); }
            let geometry = c.document().entities.values().next().expect("menu geometry").geometry.clone();
            assert!(matches!(geometry, Geometry::Curve(_)));
            assert_eq!(c.coordinator().undo_len(), 1);
            c.undo().unwrap();
            assert!(c.document().entities.is_empty());
            c.submit(alias).unwrap();
            let session = c.addon_session().unwrap();
            assert_eq!(session.code, code);
            assert_eq!(session.reply, start);
            if code == "BuilderImageTrace" { c.session_point([0., 0., 0.]).unwrap(); } else { c.submit("").unwrap(); }
            assert_eq!(c.document().entities.values().next().unwrap().geometry, geometry);
            assert_eq!(c.coordinator().undo_len(), 1);
            c.undo().unwrap();
        }
        addon.lock().unwrap().disable(package).unwrap();
        let mut c = Controller::new(Document::with_template_tolerance("disabled tools"), Limits::default()).unwrap();
        c.attach_addons(addon.clone(), &names);
        for (code, alias, fallback, enabled) in [("BuilderOutsideRingRail", "gvOutsideRingRail", "LAMYNUS-TOOLS-003", true), ("BuilderImageTrace", "gvImageTrace", "LAMYNUS-TOOLS-016", false)] {
            assert!(c.addon_code(alias).is_none());
            let target = c.icon_target(code, None).expect("visible builtin fallback");
            assert!(!target.addon);
            assert_eq!(target.command, fallback);
            assert_eq!(target.enabled, enabled, "{code} fallback availability");
        }
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn interactive_addon_scale_rebuilds_join_history_atomically() {
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::model::Entity;
    let tmp = std::env::temp_dir().join(format!("lamynus-addon-history-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let addon = host(&tmp);
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    for mode in 0..3 {
        let mut doc = Document::with_template_tolerance("add-on History");
        let mut ids = Vec::new();
        for (a, b) in [(0., 1.), (1., 2.), (2., 3.)] {
            let entity = Entity::new("parent", Geometry::Curve(Curve::Line { start: [a, 0., 0.], end: [b, 0., 0.], domain: [0., 1.] }), None);
            ids.push(entity.id);
            doc.entities.insert(entity.id, entity);
        }
        let mut app = MatrixApp::new(doc).unwrap();
        let c = &mut app.controller;
        c.select_objects(&ids[..2]).unwrap();
        c.create_join_history().unwrap();
        let first = c.document().history.recipes.values().next().unwrap().outputs[0];
        c.select_objects(&[first, ids[2]]).unwrap();
        c.create_join_history().unwrap();
        let second = c.document().history.recipes.values().find(|r| r.outputs[0] != first).unwrap().outputs[0];
        if mode == 1 { c.select_objects(&ids[..1]).unwrap(); } else { c.select_objects(&ids).unwrap(); }
        c.attach_addons(addon.clone(), &names);
        let before = c.document().clone();
        c.run_addon_command("TransformScaleScale3D").unwrap();
        c.submit("0,0,0").unwrap();
        c.submit("2").unwrap();
        assert!(c.join_history_worker_pending());
        assert_eq!(c.document(), &before);
        let event = c.events().events().back().unwrap();
        assert_eq!(event.command, "TransformScaleScale3D");
        assert_eq!(event.kind, lamynus_app::command_events::EventKind::Progress);
        if mode == 2 { c.cancel_join_history_worker(); }
        else {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while c.join_history_worker_pending() {
                let _ = c.poll_join_history_worker();
                assert!(std::time::Instant::now() < deadline, "History worker timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        if mode == 0 {
            let after = c.document().clone();
            let Geometry::Curve(curve) = &after.entities[&second].geometry else { panic!("curve") };
            let ends = lamynus_core::curve_ops::curve_endpoints(curve, &Limits::default()).unwrap();
            assert!(ends.contains(&[0., 0., 0.]) && ends.contains(&[6., 0., 0.]), "{ends:?}");
            assert_eq!(c.events().events().back().unwrap().outcome, Some(lamynus_app::command_events::EventOutcome::Committed));
            c.undo().unwrap();
            assert_eq!(c.document(), &before);
            c.redo().unwrap();
            assert_eq!(c.document(), &after);
        } else {
            assert_eq!(c.document(), &before);
            assert_eq!(c.coordinator().undo_len(), 2);
            let outcome = if mode == 1 { lamynus_app::command_events::EventOutcome::Refused } else { lamynus_app::command_events::EventOutcome::Cancelled };
            assert_eq!(c.events().events().back().unwrap().outcome, Some(outcome));
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn addon_mixed_insert_and_parent_edit_is_atomic_and_delete_is_refused() {
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::model::Entity;
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    for mode in 0..3 {
        let tmp = std::env::temp_dir().join(format!("lamynus-addon-mixed-history-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let catalog = lamynus_app::addons::catalog().unwrap();
        let mut h = Host::new(HostConfig::new(lamynus_app::addons::lamynus_version(), catalog.clone(), tmp.join("config")));
        h.register_runtime(RuntimeKind::Python, Box::new(MixedHistoryReply { delete_parent: mode == 2 }));
        h.startup(&Startup::default());
        let zip = stage_zip(&tmp, &catalog);
        assert!(h.install_zip(&zip, &InstallOptions { enable: true, ..Default::default() }).unwrap().enabled);
        let mut doc = Document::with_template_tolerance("mixed add-on History");
        let mut ids = Vec::new();
        for (a, b) in [(0., 1.), (1., 2.), (2., 3.)] {
            let entity = Entity::new("parent", Geometry::Curve(Curve::Line { start: [a, 0., 0.], end: [b, 0., 0.], domain: [0., 1.] }), None);
            ids.push(entity.id);
            doc.entities.insert(entity.id, entity);
        }
        let mut app = MatrixApp::new(doc).unwrap();
        let c = &mut app.controller;
        c.select_objects(&ids[..2]).unwrap();
        c.create_join_history().unwrap();
        let first = c.document().history.recipes.values().next().unwrap().outputs[0];
        c.select_objects(&[first, ids[2]]).unwrap();
        c.create_join_history().unwrap();
        let second = c.document().history.recipes.values().find(|r| r.outputs[0] != first).unwrap().outputs[0];
        if mode == 1 { c.select_objects(&ids[..1]).unwrap(); } else { c.select_objects(&ids).unwrap(); }
        c.attach_addons(Arc::new(Mutex::new(h)), &names);
        let before = c.document().clone();
        let recent = c.recent().clone();
        let repeat = c.repeat_slot().map(str::to_owned);
        let result = c.run_addon_command("TransformScaleScale3D");
        assert_eq!(c.recent(), &recent);
        assert_eq!(c.repeat_slot(), repeat.as_deref());
        if mode == 2 {
            assert!(matches!(result, Err(lamynus_core::Error::Unsupported("add-on History edit includes unsupported mutations"))));
            assert!(!c.join_history_worker_pending());
        } else {
            result.unwrap();
            assert!(c.join_history_worker_pending());
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while c.join_history_worker_pending() {
                let _ = c.poll_join_history_worker();
                assert!(std::time::Instant::now() < deadline, "History worker timeout");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        if mode == 0 {
            assert_eq!(c.recent().len(), recent.len() + 1);
            assert_eq!(c.addon_repeatable(), Some("TransformScaleScale3D"));
            let after = c.document().clone();
            assert_eq!(after.entities.len(), before.entities.len() + 1);
            assert!(ids.iter().any(|id| after.entities[id].extensions.contains_key("lamynus.gem")));
            let Geometry::Curve(curve) = &after.entities[&second].geometry else { panic!("curve") };
            let ends = lamynus_core::curve_ops::curve_endpoints(curve, &Limits::default()).unwrap();
            assert!(ends.contains(&[0., 1., 0.]) && ends.contains(&[3., 1., 0.]), "{ends:?}");
            c.undo().unwrap();
            assert_eq!(c.document(), &before);
            c.redo().unwrap();
            assert_eq!(c.document(), &after);
        } else {
            assert_eq!(c.document(), &before);
            assert_eq!(c.coordinator().undo_len(), 2);
            assert_eq!(c.recent(), &recent);
            assert_eq!(c.repeat_slot(), repeat.as_deref());
        }
        fs::remove_dir_all(tmp).unwrap();
    }
}

/// Release-mode, headless command comparison. Run explicitly with `--ignored --nocapture`.
#[test]
#[ignore]
fn benchmark_builtin_vs_addon_curve_commands() {
    use std::time::Instant;

    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let tmp = std::env::temp_dir().join(format!("lamynus-curve-benchmark-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();
    let host = host(&tmp);
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut timings = vec![Vec::<u128>::new(); 4];

    // Alternate which implementation runs first to reduce systematic ordering bias.
    for iteration in 0..45 {
        for (case, addon) in (0..4).map(|x| (x / 2, (x % 2 == 1) ^ (iteration % 2 == 1))) {
            let mut c = Controller::new(Document::with_template_tolerance("curve-perf"), Limits::default()).unwrap();
            if addon { c.attach_addons(host.clone(), &names); }
            let started = Instant::now();
            if addon {
                c.run_addon_command(if case == 0 { "CurveLineSingleLine" } else { "CurveCircleCenterRadius" }).unwrap();
            } else {
                c.submit(if case == 0 { "LAMYNUS-CURVE-002" } else { "LAMYNUS-CURVE-005" }).unwrap();
            }
            if case == 0 {
                c.submit("0,0,0").unwrap();
                c.submit("10,0,0").unwrap();
            } else {
                if addon { c.session_point([0.0, 0.0, 0.0]).unwrap(); }
                else { c.accept_circle_point([0.0, 0.0, 0.0]).unwrap(); }
                c.submit("5").unwrap();
            }
            let elapsed = started.elapsed().as_nanos();
            assert_eq!(c.document().entities.len(), 1);
            assert_eq!(c.coordinator().undo_len(), 1);
            let Geometry::Curve(curve) = &c.document().entities.values().next().unwrap().geometry else { panic!("expected curve"); };
            if case == 0 {
                let p = lamynus_core::curve_ops::sample_curve(curve, 2, &Limits::default()).unwrap();
                assert_eq!(p.first().unwrap(), &[0.0, 0.0, 0.0]);
                assert_eq!(p.last().unwrap(), &[10.0, 0.0, 0.0]);
            } else {
                let Curve::Circle { center, radius, .. } = curve else { panic!("expected circle: {curve:?}") };
                assert_eq!(*center, [0.0, 0.0, 0.0]);
                assert!((*radius - 5.0).abs() < 1e-9);
            }
            if iteration >= 5 { timings[case * 2 + usize::from(addon)].push(elapsed); }
        }
    }
    for (i, samples) in timings.iter_mut().enumerate() {
        samples.sort_unstable();
        println!("PERF case={} impl={} n={} median_ns={} p95_ns={} min_ns={} max_ns={}",
            if i < 2 { "line" } else { "circle" }, if i % 2 == 0 { "builtin" } else { "addon" },
            samples.len(), (samples[19] + samples[20]) / 2, samples[37], samples[0], samples[39]);
    }
}

#[test]
fn curve_commands_run_interactively() {
    assert_eq!(
        <lamynus_curves::Curves as Interactive>::SESSION_COMMANDS.len(),
        13
    );
    let tmp = std::env::temp_dir().join(format!("lamynus-app-session-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("curves"), Limits::default()).unwrap();
    assert!(!c.is_available("CurveCircleCenterRadius"));
    c.attach_addons(host(&tmp), &names);
    for code in lamynus_curves::Curves::SESSION_COMMANDS {
        assert!(c.is_available(code), "{code} is enabled from its menu icon");
    }
    assert_eq!(
        c.addon_code("rectangle").as_deref(),
        Some("CurveRectangleCornertoCorner")
    );
    assert_eq!(
        c.addon_code("Polyline").as_deref(),
        Some("CurvePolylinePolyline")
    );

    // With the package enabled, its Polyline, Circle … take over Lamynus's own icon and name.
    assert!(
        c.icon_target("Polyline", None)
            .is_some_and(|t| t.addon && t.command == "CurvePolylinePolyline")
    );
    // Polyline: prompt + sub-options, clicks, a typed relative point, Enter.
    c.run_addon_command("CurvePolylinePolyline").unwrap();
    let s = c.addon_session().expect("session open");
    assert!(
        c.prompt_text().starts_with("Start of polyline"),
        "{}",
        c.prompt_text()
    );
    assert!(
        s.tokens(c.tr())
            .iter()
            .any(|(_, t)| t == "PersistentClose=No")
    );
    assert!(c.session_wants_point());
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([10.0, 0.0, 0.0]).unwrap();
    c.session_hover([10.0, 5.0, 0.0]);
    assert!(
        !c.addon_session().unwrap().hover_lines.is_empty(),
        "rubber segment preview"
    );
    assert!(
        c.document().entities.is_empty(),
        "preview is never a document object"
    );
    c.submit("@0,5").unwrap(); // relative to the last point
    c.submit("Undo").unwrap();
    c.submit("10,5").unwrap(); // absolute CPlane coordinates
    assert!(
        c.addon_session()
            .unwrap()
            .tokens(c.tr())
            .iter()
            .any(|(n, _)| n == "Close")
    );
    let undo = c.coordinator().undo_len();
    c.submit("Close").unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(), 1);
    assert_eq!(c.coordinator().undo_len(), undo + 1, "one transaction");
    let e = c.document().entities.values().next().unwrap();
    let Geometry::Curve(Curve::Nurbs(n)) = &e.geometry else {
        panic!("{:?}", e.geometry)
    };
    assert_eq!((n.degree, n.poles.len()), (1, 4), "closed: start repeated");
    assert_eq!(n.poles[2], [10.0, 5.0, 0.0]);
    assert!(c.take_addon_messages().iter().any(|m| m.contains("closed")));

    // Circle from its menu icon: the Diameter sub-option (as in Matrix), typed diameter.
    c.dispatch("CurveCircleCenterRadius", InvocationOrigin::Menu)
        .unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.submit("Diameter").unwrap();
    c.submit("17.35").unwrap();
    let circle = c
        .document()
        .entities
        .values()
        .find_map(|e| match &e.geometry {
            Geometry::Curve(Curve::Circle { radius, .. }) => Some(*radius),
            _ => None,
        })
        .unwrap();
    assert!((circle - 8.675).abs() < 1e-12);

    // Esc cancels; nothing is created. Another command closes the session and runs.
    let before = c.document().entities.len();
    c.run_addon_command("CurveRectangleCornertoCorner").unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.cancel();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(), before);
    c.run_addon_command("CurveRectangleCornertoCorner").unwrap();
    c.run_addon_command("CurveCircleCenterRadius").unwrap();
    assert_eq!(c.addon_session().unwrap().code, "CurveCircleCenterRadius");
    c.submit("Circle").unwrap();
    assert_eq!(
        c.addon_session().map(|s| s.code.as_str()),
        Some("CurveCircleCenterRadius"),
        "the typed name runs the add-on's Circle"
    );
    c.cancel();
    // A refused value keeps the session open with the reason.
    c.run_addon_command("CurvePolygonCenterRadius").unwrap();
    let err = c.submit("NumSides=2").unwrap_err().to_string();
    assert!(err.contains("NumSides"), "{err}");
    assert!(c.addon_session().is_some());
    c.submit("NumSides=6").unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.submit("3").unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(), before + 1);
    // Undo removes the polygon.
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(), before);
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn transform_commands_act_on_the_selection() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-transform-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("transform"), Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["curves", "transform"]), &names);
    assert!(c.is_available("LAMYNUS-TOP11-006"), "Top 11 Move icon");
    assert_eq!(c.addon_code("move").as_deref(), Some("TopIconMove"));
    // A circle to work on.
    c.run_addon_command("CurveCircleCenterRadius").unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.submit("2").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    let center = |c: &Controller, id| {
        let e = c.document().entities.get(&id).unwrap();
        e.placement.point([0.0; 3]).unwrap()
    };

    // Move with nothing selected asks for objects first; selecting advances the prompt.
    c.select_objects(&[]).unwrap();
    c.run_addon_command("TopIconMove").unwrap();
    assert!(
        c.prompt_text().starts_with("Select objects to move"),
        "{}",
        c.prompt_text()
    );
    c.select_objects(&[id]).unwrap();
    c.refresh_addon_session();
    assert!(
        c.prompt_text().starts_with("Point to move from"),
        "{}",
        c.prompt_text()
    );
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_hover([5.0, 0.0, 0.0]);
    assert!(
        !c.addon_session().unwrap().hover_lines.is_empty(),
        "moved selection previewed"
    );
    let undo = c.coordinator().undo_len();
    c.session_point([10.0, 5.0, 0.0]).unwrap();
    assert_eq!(center(&c, id), [10.0, 5.0, 0.0]);
    assert_eq!(c.coordinator().undo_len(), undo + 1);
    assert_eq!(c.document().entities.len(), 1, "Move does not copy");

    // Polar array: 6 items → 5 copies, one transaction, one Undo.
    c.run_addon_command("TransformArrayPolar").unwrap();
    c.submit("0,0").unwrap();
    c.submit("6").unwrap();
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 6);
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(), 1);

    // Mirror keeps the original (Copy=Yes) across the CPlane y axis.
    c.run_addon_command("TopIconMirror").unwrap();
    c.submit("YAxis").unwrap();
    assert_eq!(c.document().entities.len(), 2);
    let mirrored = c
        .document()
        .entities
        .values()
        .map(|e| e.placement.point([0.0; 3]).unwrap())
        .find(|p| p[0] < 0.0)
        .unwrap();
    assert!((mirrored[0] + 10.0).abs() < 1e-9 && (mirrored[1] - 5.0).abs() < 1e-9);

    // Scale 3D with a typed factor; Rotate with a typed angle.
    c.run_addon_command("TransformScaleScale3D").unwrap();
    c.submit("10,5").unwrap();
    c.submit("2").unwrap();
    let e = c.document().entities.get(&id).unwrap();
    assert!((e.placement.0[0][0] - 2.0).abs() < 1e-12);
    c.run_addon_command("TopIconRotate").unwrap();
    c.submit("10,5").unwrap();
    c.submit("90").unwrap();
    assert!(c.addon_session().is_none());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn gem_cutter_uses_its_panel_and_command_line() {
    use lamynus_core::geometry::Mesh;
    use lamynus_core::model::{Entity, Extension, GEM_EXTENSION_SLOT};
    let tmp = std::env::temp_dir().join(format!("lamynus-app-cutter-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut doc = Document::new("cutter");
    // A Ø2 gem at (5,0,0), then moved +1 in z by its placement: the cutter must follow.
    let mut gem = Entity::new(
        "Gem 2.00 mm",
        Geometry::Mesh(Mesh {
            vertices: vec![
                [4.0, 0.0, 0.0],
                [6.0, 0.0, 0.0],
                [5.0, 1.0, 0.0],
                [5.0, 0.0, -1.0],
            ],
            faces: vec![vec![0, 1, 2], vec![0, 3, 1], vec![1, 3, 2], vec![2, 3, 0]],
            normals: vec![],
            colors: vec![],
            corner_uvs: Vec::new(),
        }),
        doc.current_layer,
    );
    gem.placement = lamynus_core::geometry::Transform::translation([0.0, 0.0, 1.0]);
    gem.extensions.insert(
        GEM_EXTENSION_SLOT.to_owned(),
        Extension::new(
            1,
            r#"{"cut":"round","diameter_mm":2.0,"center":[5,0,0],"axis":[0,0,1],"x":[1,0,0]}"#,
        )
        .unwrap(),
    );
    let gid = gem.id;
    doc.entities.insert(gid, gem);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    let row = c.gem_row_from_ids(&[gid], false).unwrap();
    assert_eq!(row.stones[0].center, [5., 0., 1.]);
    c.attach_addons(host_with(&tmp, &["gem_cutter"]), &names);
    assert_eq!(
        c.addon_code("gvAzureCutter").as_deref(),
        Some("BuilderGemCutter")
    );
    c.submit("gvAzureCutter").unwrap();
    assert!(
        c.prompt_text().starts_with("Select gems"),
        "{}",
        c.prompt_text()
    );
    assert!(
        c.addon_builder().is_some_and(|b| b.interactive),
        "panel opens with the command"
    );
    c.select_objects(&[gid]).unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().contains("1 cutters"), "{}", c.prompt_text());
    assert!(
        !c.addon_session().unwrap().lines.is_empty(),
        "cutter preview"
    );
    // Command-line option sets the panel value; the preview follows.
    c.submit("GirdleScale=120").unwrap();
    assert_eq!(c.addon_builder().unwrap().tokens()[0].1, "GirdleScale=120");
    let before = c.document().entities.len();
    c.submit("").unwrap();
    assert!(
        c.addon_session().is_none() && c.addon_builder().is_none(),
        "{} / {:?}",
        c.prompt_text(),
        c.take_addon_messages()
    );
    assert_eq!(c.document().entities.len(), before + 1);
    let cutter = c
        .document()
        .entities
        .values()
        .find(|e| e.label.starts_with("Gem Cutter"))
        .unwrap();
    assert!(
        cutter.extension(GEM_EXTENSION_SLOT).is_none(),
        "a cutter is not a gem"
    );
    let Geometry::Mesh(m) = &cutter.geometry else {
        panic!()
    };
    let top = m.vertices.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
    assert!(
        (top - 2.0).abs() < 1e-9,
        "top 50 % of Ø2 above the moved girdle at z=1: {top}"
    );
    let widest = m
        .vertices
        .iter()
        .map(|v| ((v[0] - 5.0).powi(2) + v[1] * v[1]).sqrt())
        .fold(0.0, f64::max);
    assert!(
        (widest - 1.2).abs() < 1e-9,
        "GirdleScale 120 % of Ø2: {widest}"
    );
    // The values accepted become the panel defaults next time.
    c.submit("gvAzureCutter").unwrap();
    assert_eq!(c.addon_builder().unwrap().tokens()[0].1, "GirdleScale=120");
    c.cancel();
    fs::remove_dir_all(&tmp).unwrap();
}

/// Every command the bundled add-ons provide has an Lamynus icon whose catalog code calls it
/// once the add-on is installed (menu palettes, toolbars and icon history share this lookup).
#[test]
fn every_addon_command_has_an_icon_that_calls_it() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-icons-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("icons"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let text = fs::read_to_string(repo().join("addons/matrix/addon/lamynus_addon.toml")).unwrap();
    let blocks: Vec<&str> = text.split("[[commands]]").skip(1).collect();
    let id_of = |block: &str| -> String {
        block.lines().find_map(|l| l.trim().strip_prefix("id = ")).unwrap().trim_matches('"').to_owned()
    };
    assert_eq!(blocks.len(), lamynus_matrix::ALL.len());
    // A new command Lamynus has no icon for: reached through an old menu code kept as an alias
    // (renamed commands), or shown on its menu page with the icon its add-on ships.
    let mut addon_iconed = 0;
    for block in &blocks {
        let code = id_of(block);
        if lamynus_app::icons::icon_for_command(&code).is_some() {
            continue;
        }
        assert!(block.lines().any(|l| l.trim() == "new = true"), "{code}: no Lamynus icon and not a new command");
        let by_alias = block
            .lines()
            .find_map(|l| l.trim().strip_prefix("aliases = "))
            .into_iter()
            .flat_map(|a| a.trim_matches(['[', ']']).split(',').map(|x| x.trim().trim_matches('"').to_owned()).collect::<Vec<_>>())
            .filter_map(|a| lamynus_app::icons::icon_for_command(&a))
            .any(|icon| c.icon_target(icon, None).is_some_and(|t| t.addon && t.command == code));
        if by_alias {
            continue;
        }
        let group = block.lines().find_map(|l| l.trim().strip_prefix("group = ")).unwrap().trim_matches('"').to_owned();
        let page = if group == "Clayoo" { "SubD".to_owned() } else { group };
        let entry = c
            .addon_menu_commands(&page)
            .find(|e| e.code == code)
            .unwrap_or_else(|| panic!("{code}: not on the {page} menu"));
        assert!(lamynus_app::icons::addon_svg_renders(&entry.svg), "{code}: icon does not render");
        assert!(c.is_available(&code), "{code}");
        addon_iconed += 1;
    }
    // Every Builder command now is a Matrix 9 command with its own Lamynus icon.
    eprintln!("{addon_iconed} commands shown with their add-on icon");
    // A renamed command (new = true) is reached through its old menu code, kept as an alias;
    // a new command without one is typed only (Lamynus's menus are fixed) and has no icon.
    let catalog = lamynus_app::addons::catalog().unwrap();
    let icon_of = |block: &str| -> Option<(&'static str, String)> {
        let code = block.lines().find_map(|l| l.trim().strip_prefix("id = "))?.trim_matches('"').to_owned();
        if let Some(icon) = lamynus_app::icons::icon_for_command(&code) {
            return Some((icon, code));
        }
        if !block.lines().any(|l| l.trim() == "new = true") {
            panic!("no Lamynus icon for {code}");
        }
        let aliases = block.lines().find_map(|l| l.trim().strip_prefix("aliases = "))?;
        aliases
            .trim_matches(|c| c == '[' || c == ']')
            .split(',')
            .map(|a| a.trim().trim_matches('"'))
            .filter(|a| catalog.codes.contains(*a))
            .find_map(|a| lamynus_app::icons::icon_for_command(a))
            .map(|icon| (icon, code))
    };
    let iconed: Vec<(&'static str, String)> = blocks.iter().filter_map(|b| icon_of(b)).collect();
    // Lamynus draws a few commands with the same icon name (Ring Rail on the Top 11 bar and in
    // Tools): that icon runs one of them; both are the same Matrix command.
    let mut by_icon: std::collections::BTreeMap<&str, Vec<&str>> = Default::default();
    for (icon, code) in &iconed {
        by_icon.entry(icon).or_default().push(code);
    }
    for (icon, code) in iconed.iter().map(|(i, c)| (*i, c.as_str())) {
        let target = c
            .icon_target(icon, None)
            .unwrap_or_else(|| panic!("{icon}: no command"));
        if !target.addon {
            let host = c.addon_host().unwrap().lock().unwrap();
            assert!(lamynus_app::addons::defers_to_builtin(&host, code), "{code}");
            assert_eq!(Some(target.command.as_str()), lamynus_app::icons::feature_for(icon));
            assert!(target.enabled && c.is_available(&target.command));
            continue;
        }
        assert!(target.enabled, "{icon} → {target:?}");
        assert!(by_icon[icon].contains(&target.command.as_str()), "{icon}: {} is not one of {:?}", target.command, by_icon[icon]);
        if by_icon[icon].len() == 1 {
            assert_eq!(target.command, code, "{icon}");
        }
        assert!(c.is_available(code), "{code}");
    }
    fs::remove_dir_all(&tmp).unwrap();
}

fn gem_record(c: &Controller, id: lamynus_core::identity::ObjectId) -> serde_json::Value {
    let e = c.document().entities.get(&id).unwrap();
    serde_json::from_str(&e.extension(lamynus_core::model::GEM_EXTENSION_SLOT).unwrap().payload).unwrap()
}

/// Gem Loader → Halo → Gem Reporter (material) → replace by another cut → Gem Update →
/// prongs, each through the controller as from the icons, one Undo step each.
#[test]
fn jewelry_flow_through_the_controller() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-jewelry-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("ring"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);

    // Gem Loader: the panel opens with the command; the size is typed on the command line.
    c.run_addon_command("BuilderGemLoader").unwrap();
    assert!(c.addon_builder().is_some_and(|b| b.interactive));
    c.submit("Length=6.5").unwrap();
    assert!(c.prompt_text().contains("Round 6.50 mm"), "{}", c.prompt_text());
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    let undo = c.coordinator().undo_len();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none() && c.addon_builder().is_none());
    assert_eq!(c.coordinator().undo_len(), undo + 1);
    let center = *c.document().entities.keys().next().unwrap();
    assert_eq!(gem_record(&c, center)["diameter_mm"], 6.5);

    // Halo around it.
    c.select_objects(&[center]).unwrap();
    c.run_addon_command("BuilderHalo").unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().contains("22 accent stones"), "{}", c.prompt_text());
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 1 + 22 + 1);

    // Gem Reporter assigns ruby to the center stone.
    c.select_objects(&[center]).unwrap();
    c.run_addon_command("BuilderGemReporter").unwrap();
    c.submit("Material=ruby").unwrap();
    c.submit("").unwrap();
    assert_eq!(gem_record(&c, center)["material"], "ruby");
    assert!(c.take_addon_messages().iter().any(|m| m.contains("ruby")));

    // The loader replaces the selected stone by an oval in the same place.
    c.select_objects(&[center]).unwrap();
    c.run_addon_command("BuilderGemLoader").unwrap();
    c.submit("Cut=oval").unwrap();
    c.submit("Length=8").unwrap();
    c.submit("").unwrap();
    assert!(!c.document().entities.contains_key(&center), "old stone replaced");
    let oval = c
        .document()
        .entities
        .iter()
        .find(|(_, e)| e.label.starts_with("Gem Oval"))
        .map(|(id, _)| *id)
        .unwrap();
    assert_eq!(gem_record(&c, oval)["center"], serde_json::json!([0.0, 0.0, 0.0]));
    assert_eq!(c.document().entities.len(), 1 + 22 + 1);

    // Gem Update rebuilds the stone in place (same object).
    c.select_objects(&[oval]).unwrap();
    c.run_addon_command("BuilderGemUpdate").unwrap();
    c.submit("").unwrap();
    assert!(c.document().entities.contains_key(&oval));

    // Four prongs on the oval.
    c.select_objects(&[oval]).unwrap();
    c.run_addon_command("BuilderProngAdder").unwrap();
    c.refresh_addon_session();
    c.submit("").unwrap();
    let prongs = c
        .document()
        .entities
        .values()
        .filter(|e| e.label == "Prong")
        .count();
    assert_eq!(prongs, 4);
    // One Undo removes the prongs only.
    c.undo().unwrap();
    assert_eq!(
        c.document().entities.values().filter(|e| e.label == "Prong").count(),
        0
    );
    fs::remove_dir_all(&tmp).unwrap();
}

/// A stone remembers the prongs made on it; Match Attributes makes the same prongs on another
/// stone (two selection groups through the controller).
#[test]
fn styles_follow_stones_through_the_controller() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-styles-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("styles"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.run_addon_command("BuilderGemLoader").unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([20.0, 0.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let mut stones: Vec<_> = c.document().entities.keys().copied().collect();
    stones.sort_by(|a, b| {
        gem_record(&c, *a)["center"][0]
            .as_f64()
            .unwrap()
            .total_cmp(&gem_record(&c, *b)["center"][0].as_f64().unwrap())
    });
    let (a, b) = (stones[0], stones[1]);
    // Six prongs on stone a: a remembers them.
    c.select_objects(&[a]).unwrap();
    c.run_addon_command("BuilderProngAdder").unwrap();
    c.submit("Count=6").unwrap();
    c.submit("").unwrap();
    let prongs = |c: &Controller| c.document().entities.values().filter(|e| e.label == "Prong").count();
    assert_eq!(prongs(&c), 6);
    let style = &gem_record(&c, a)["styles"]["BuilderProngAdder"];
    assert_eq!(style["prong_count"], 6, "{style}");
    assert!(style.get("halo_size").is_none(), "only the prong builder's own values: {style}");
    // Match Attributes: first the stone that gets the style, then the stone that has it.
    c.select_objects(&[b]).unwrap();
    c.run_addon_command("OthersMatchAttributes").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[a]).unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().contains("BuilderProngAdder"), "{}", c.prompt_text());
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(prongs(&c), 12);
    assert_eq!(gem_record(&c, b)["styles"]["BuilderProngAdder"]["prong_count"], 6);
    fs::remove_dir_all(&tmp).unwrap();
}

/// Surface commands make NURBS surfaces in the document, and later commands see them (their
/// exact definition and their tessellation).
#[test]
fn surfaces_round_trip_through_the_document() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-surfaces-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("surfaces"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.run_addon_command("SurfacePlaneCornertoCorner").unwrap();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([4.0, 3.0, 0.0]).unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let plane = *c.document().entities.keys().next().unwrap();
    assert!(matches!(
        c.document().entities[&plane].geometry,
        Geometry::Surface(_)
    ));
    // Offset it 2 mm: the command reads the exact surface back.
    c.select_objects(&[plane]).unwrap();
    c.run_addon_command("SurfaceOffsetSurface").unwrap();
    // Rhino 5 OffsetSrf: the surface is already selected, so the next prompt is the distance.
    c.submit("2").unwrap();
    if c.addon_session().is_some() {
        c.submit("").unwrap();
    }
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), 2);
    // Extrude Normal to Surface (Rhino 5 Fin) reads the exact plane.
    c.select_objects(&[]).unwrap();
    c.run_addon_command("CurvePolylinePolyline").unwrap();
    c.session_point([1.0, 1.0, 0.0]).unwrap();
    c.session_point([3.0, 1.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let curve = *c
        .document()
        .entities
        .keys()
        .find(|id| matches!(c.document().entities[*id].geometry, Geometry::Curve(_)))
        .unwrap();
    c.select_objects(&[curve, plane]).unwrap();
    c.run_addon_command("SurfaceExtrudeCurveNormalToSurface").unwrap();
    c.refresh_addon_session();
    // Rhino 5 Fin: a place on the curve, its height, then Enter for a uniform height.
    assert!(c.prompt_text().contains("Pick a location on the curve"), "{}", c.prompt_text());
    c.session_point([2.0, 1.0, 0.0]).unwrap();
    assert!(c.prompt_text().starts_with("Height"), "{}", c.prompt_text());
    c.submit("1").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), 4);
    fs::remove_dir_all(&tmp).unwrap();
}

/// SubD: a cage from the add-on keeps its faces through the document, so a face selection
/// made by one command is used by the next (Paint Selection → Extrude → Subdivision Level).
#[test]
fn f6_mesh_booleans_use_ordered_sets_make_meshes_and_undo() {
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::{cage::box_mesh, model::Entity};

    fn finish(c: &mut Controller) -> lamynus_core::Result<()> {
        c.submit("")?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while c.boolean_builder_worker_pending() {
            if let Some(result) = c.poll_boolean_builder_worker() {
                return result;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "mesh Boolean worker stalled"
            );
            std::thread::yield_now();
        }
        Ok(())
    }

    let tmp = std::env::temp_dir().join(format!("lamynus-mesh-boolean-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let package = host(&tmp);
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, command)| FeatureName {
            id,
            command: command.as_deref(),
        })
        .collect();
    let box_at = |name: &str, lo: f64, hi: f64| {
        let corners = std::array::from_fn(|i| {
            std::array::from_fn(|axis| if i & (1 << axis) != 0 { hi } else { lo })
        });
        Entity::new(name, Geometry::Mesh(box_mesh(corners)), None)
    };
    let mut doc = Document::with_template_tolerance("mesh Boolean sets");
    let a = box_at("A", 0., 2.);
    let b = box_at("B", 1., 4.);
    let far = box_at("far", 10., 11.);
    let (a_id, b_id, far_id) = (a.id, b.id, far.id);
    for entity in [a, b, far] {
        doc.entities.insert(entity.id, entity);
    }
    let mut app = MatrixApp::new(doc).unwrap();
    app.f6_mode = lamynus_app::f6::catalog::Mode::Surface;
    let original = app.controller.document().clone();
    for installed in [false, true] {
        if installed {
            app.controller.attach_addons(package.clone(), &names);
        }
        for from_f6 in [true, false] {
            for (script, first, second, volume) in [
                ("_MeshBooleanUnion", a_id, b_id, 34.),
                ("_MeshBooleanDifference", a_id, b_id, 7.),
                ("_MeshBooleanDifference", b_id, a_id, 26.),
                ("_MeshBooleanIntersection", a_id, b_id, 1.),
            ] {
                let c = &mut app.controller;
                let picks = [first, second];
                c.select_objects(if script == "_MeshBooleanUnion" {
                    &picks
                } else {
                    &picks[..1]
                })
                .unwrap();
                if from_f6 {
                    let action = app
                        .f6_context()
                        .actions
                        .into_iter()
                        .find(|row| row.id.eq_ignore_ascii_case(script.trim_start_matches('_')))
                        .expect("Boolean row in the Surface mode for selected meshes");
                    assert!(
                        action.availability.enabled(),
                        "{script}: {:?}",
                        action.availability
                    );
                    app.controller
                        .dispatch(&action.id, InvocationOrigin::F6)
                        .unwrap();
                } else {
                    app.controller.submit(script).unwrap();
                }
                let c = &mut app.controller;
                if script != "_MeshBooleanUnion" {
                    c.submit("").unwrap();
                    assert_eq!(c.document(), &original);
                    c.select_objects(&[second]).unwrap();
                    c.refresh_addon_session();
                }
                finish(c).unwrap();
                assert_eq!(c.document().entities.len(), 2);
                let out = c
                    .document()
                    .entities
                    .values()
                    .find(|e| e.id != far_id)
                    .unwrap();
                let Geometry::Mesh(mesh) = &out.geometry else {
                    panic!("expected mesh")
                };
                let observed = lamynus_core::cutters::volume_mm3(mesh).expect("closed mesh");
                assert!(
                    (observed - volume).abs() < 1e-6,
                    "{script}: {observed} != {volume}"
                );
                c.undo().unwrap();
                assert_eq!(c.document(), &original);
            }
        }
    }
    let c = &mut app.controller;
    c.select_objects(&[a_id, b_id]).unwrap();
    c.submit("_MeshBooleanIntersection").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[far_id]).unwrap();
    c.refresh_addon_session();
    assert!(finish(c).is_err());
    assert_eq!(c.document(), &original);
    c.cancel();
    assert_eq!(c.coordinator().undo_len(), 0);
    c.select_objects(&[a_id]).unwrap();
    c.submit("_MeshBooleanDifference").unwrap();
    c.submit("DeleteInput=No").unwrap();
    c.submit("").unwrap();
    c.select_objects(&[b_id]).unwrap();
    finish(c).unwrap();
    for id in [a_id, b_id, far_id] {
        assert_eq!(c.document().entities[&id], original.entities[&id]);
    }
    assert_eq!(c.document().entities.len(), 4);
    c.undo().unwrap();
    assert_eq!(c.document(), &original);

    c.select_objects(&[a_id]).unwrap();
    c.submit("_MeshBooleanDifference").unwrap();
    c.submit("").unwrap();
    c.center_selected().unwrap();
    let edited = c.document().clone();
    c.select_objects(&[b_id]).unwrap();
    assert!(matches!(finish(c), Err(lamynus_core::Error::Stale(_))));
    assert_eq!(c.document(), &edited);
    c.cancel();
    c.undo().unwrap();
    assert_eq!(c.document(), &original);
    c.select_objects(&[a_id, b_id]).unwrap();
    c.submit("_MeshBooleanUnion").unwrap();
    c.submit("").unwrap();
    assert!(c.boolean_builder_worker_pending());
    c.cancel_boolean_builder_worker();
    c.cancel();
    assert_eq!(c.document(), &original);
    assert_eq!(c.coordinator().undo_len(), 0);
    #[cfg(feature = "occt-brep")]
    {
        for input in ["Box", "1,1,1", "3,3,1", "2"] {
            c.submit(input).unwrap();
        }
        let cad_id = *c
            .document()
            .entities
            .keys()
            .find(|id| !original.entities.contains_key(id))
            .expect("native BRep box");
        assert!(matches!(
            c.document().entities[&cad_id].geometry,
            Geometry::Brep(_)
        ));
        let with_box = c.document().clone();
        c.select_objects(&[a_id]).unwrap();
        c.submit("_MeshBooleanIntersection").unwrap();
        c.submit("").unwrap();
        c.select_objects(&[cad_id]).unwrap();
        finish(c).unwrap();
        let Geometry::Mesh(mesh) = &c.document().entities[&a_id].geometry else {
            panic!("mesh output")
        };
        assert!((lamynus_core::cutters::volume_mm3(mesh).unwrap() - 1.).abs() < 1e-6);
        c.undo().unwrap();
        assert_eq!(c.document(), &with_box);
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn f6_factory_clay_box_and_cmd_macro_build_the_same_mesh() {
    use lamynus_app::{f6::catalog::CATALOG, ui::MatrixApp};
    let tmp = std::env::temp_dir().join(format!("lamynus-f6-subd-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats
        .iter()
        .map(|(id, command)| FeatureName {
            id,
            command: command.as_deref(),
        })
        .collect();
    let mut app = MatrixApp::new(Document::with_template_tolerance("Clay Box")).unwrap();
    app.controller.attach_addons(host(&tmp), &names);
    if let Ok(path) = std::env::var("LAMYNUS_F6_MATRIX_AUDIT") {
        let plain = MatrixApp::new(Document::new("without add-on")).unwrap();
        let mut rows = std::collections::BTreeMap::new();
        for (label, script) in &CATALOG.actions {
            if script.is_empty() {
                continue;
            }
            let columns = [&plain, &app].map(|a| {
                let row = a.resolve_f6_action(script, label);
                let enabled = row.availability.enabled();
                let detail = row.availability.reason().unwrap_or(&row.id);
                format!("{enabled}\t{detail}")
            });
            rows.insert((script, label), columns.join("\t"));
        }
        let mut report = String::from(
            "Factory command\tMenu label\tBuilt-in enabled\tBuilt-in route or reason\tMatrix add-on enabled\tMatrix route or reason\n",
        );
        for ((script, label), cols) in rows {
            report.push_str(&format!("{script}\t{label}\t{cols}\n"));
        }
        fs::write(path, report).unwrap();
    }
    let script = "noecho !_ClayBox";
    let action = app.resolve_f6_action(script, "Clay Box");
    assert!(action.cancel_first && action.availability.enabled());
    assert_eq!(action.id, "TSClayBox");
    let mut results = Vec::new();
    for from_f6 in [true, false] {
        if from_f6 {
            app.controller
                .dispatch(&action.id, InvocationOrigin::F6)
                .unwrap();
        } else {
            app.controller.submit(script).unwrap();
        }
        // Matrix 9 Clay Box: its panel opens with the command, Enter adds it.
        app.controller.submit("").unwrap();
        let Geometry::Mesh(mesh) = &app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap()
            .geometry
        else {
            panic!("SubD box mesh")
        };
        assert_eq!(mesh.faces.len(), 24, "Lamynus keeps the cage's quads");
        results.push(mesh.clone());
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
    assert_eq!(results[0], results[1]);
    for s in ["Line","0,0,0","10,0,0"] { app.controller.submit(s).unwrap(); }
    let source=*app.controller.document().entities.keys().next().unwrap();
    app.controller.select_objects(&[source]).unwrap();
    let preset=app.resolve_f6_action("_Offset _b _t","Offset Both Sides Pt");
    assert!(preset.availability.enabled());
    app.controller.dispatch(&preset.id,InvocationOrigin::F6).unwrap();
    app.controller.session_point([5.,3.,0.]).unwrap();
    let doc=app.controller.document();
    assert_eq!(doc.entities.len(),3);
    let mut sides=Vec::new();
    for (id,entity) in &doc.entities {
        if *id==source {continue;}
        let Geometry::Curve(curve)=&entity.geometry else {panic!("offset curve")};
        let pts=lamynus_core::surface_kernel::sample_curve(curve,5,&Default::default()).unwrap();
        assert!(pts.iter().all(|p|(p[1]-pts[0][1]).abs()<1e-8));
        sides.push(pts[0][1]);
    }
    sides.sort_by(f64::total_cmp);
    assert!((sides[0]+3.).abs()<1e-8 && (sides[1]-3.).abs()<1e-8);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(),1);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn subd_face_selection_survives_the_document() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-subd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("subd"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.run_addon_command("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let cube = *c.document().entities.keys().next().unwrap();
    let tris = |c: &Controller| match &c.document().entities[&cube].geometry {
        Geometry::Mesh(m) => m.faces.len(),
        g => panic!("{g:?}"),
    };
    assert_eq!(tris(&c), 6 * 4, "a 2 × 2 cage of quads on every side");
    // Paint one top face, extrude it.
    c.select_objects(&[cube]).unwrap();
    c.run_addon_command("TSClayPaintSelection").unwrap();
    c.session_point([1.0, 1.0, 0.0]).unwrap();
    assert!(c.prompt_text().contains("1 faces selected"), "{}", c.prompt_text());
    c.submit("").unwrap();
    c.select_objects(&[cube]).unwrap();
    c.run_addon_command("TSClayExtrude").unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().contains("Distance"), "the selection is used: {}", c.prompt_text());
    c.submit("2").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(tris(&c), 24 + 4, "four side walls");
    // Smooth it.
    c.select_objects(&[cube]).unwrap();
    c.run_addon_command("TSClaySubdivisionLevel").unwrap();
    c.submit("2").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(tris(&c), 28 * 16, "two steps refine the cage, still quads");
    fs::remove_dir_all(&tmp).unwrap();
}

/// A deformation (Taper) rebuilds a moved mesh in place: the object keeps its id and
/// placement, its world shape follows the deformation.
#[test]
fn deformations_rebuild_objects_in_place() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-deform-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("deform"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    // A 10 × 2 × 2 box (Cube Cutter) at the origin, then moved +5 in x.
    c.run_addon_command("BuilderPlaneandCubeCutters").unwrap();
    c.submit("X=10").unwrap();
    c.submit("Y=2").unwrap();
    c.submit("Z=2").unwrap();
    c.submit("").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[id]).unwrap();
    c.run_addon_command("TopIconMove").unwrap();
    c.refresh_addon_session();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([5.0, 0.0, 0.0]).unwrap();
    let placement = c.document().entities[&id].placement;
    // Taper along x from 0 to 10 (world): the far end shrinks to half.
    c.select_objects(&[id]).unwrap();
    c.run_addon_command("TransformTaper").unwrap();
    c.refresh_addon_session();
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([10.0, 0.0, 0.0]).unwrap();
    c.submit("1").unwrap();
    c.submit("0.5").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let e = &c.document().entities[&id];
    assert_eq!(e.placement, placement, "the object keeps its placement");
    let Geometry::Mesh(m) = &e.geometry else { panic!() };
    let world: Vec<[f64; 3]> = m.vertices.iter().map(|v| e.placement.point(*v).unwrap()).collect();
    let at_end = world.iter().filter(|v| (v[0] - 10.0).abs() < 1e-6).map(|v| v[1].abs()).fold(0.0, f64::max);
    assert!((at_end - 0.5).abs() < 1e-6, "half width at x = 10: {at_end}");
    fs::remove_dir_all(&tmp).unwrap();
}

/// With Vietnamese selected, menu names, command names, sub-options and prompts are
/// shown in Vietnamese; English and Vietnamese option names both work when typed.
#[test]
fn vietnamese_interface_keeps_english_typing() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-session-vi-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("vi"), Limits::default()).unwrap();
    assert_eq!(c.tr().menu("Curve"), "Curve", "English without add-ons");
    let host = host_lang(&tmp, "vi");
    c.attach_addons(host.clone(), &names);
    assert_eq!(c.tr().menu("Curve"), "Đường cong");
    assert_eq!(
        c.tr().command("CurveLineSingleLine", "Single Line"),
        "Đoạn thẳng"
    );

    c.run_addon_command("CurvePolylinePolyline").unwrap();
    assert!(
        c.prompt_text().starts_with("Điểm đầu đường gấp khúc"),
        "{}",
        c.prompt_text()
    );
    let tokens = c.addon_session().unwrap().tokens(c.tr());
    assert!(
        tokens
            .iter()
            .any(|(n, t)| n == "PersistentClose" && t == "Luôn khép kín=Không"),
        "{tokens:?}"
    );
    // Typed in English, in Vietnamese with accents and without.
    c.submit("PersistentClose=Yes").unwrap();
    assert!(
        c.addon_session()
            .unwrap()
            .tokens(c.tr())
            .iter()
            .any(|(_, t)| t == "Luôn khép kín=Có")
    );
    c.submit("luon khep kin=khong").unwrap();
    assert!(
        c.addon_session()
            .unwrap()
            .tokens(c.tr())
            .iter()
            .any(|(_, t)| t == "Luôn khép kín=Không")
    );
    c.submit("Luôn khép kín=Có").unwrap();
    assert!(
        c.addon_session()
            .unwrap()
            .tokens(c.tr())
            .iter()
            .any(|(_, t)| t == "Luôn khép kín=Có")
    );
    c.session_point([0.0, 0.0, 0.0]).unwrap();
    c.session_point([10.0, 0.0, 0.0]).unwrap();
    c.session_point([10.0, 10.0, 0.0]).unwrap();
    assert!(
        c.prompt_text()
            .starts_with("Điểm tiếp theo của đường gấp khúc"),
        "{}",
        c.prompt_text()
    );
    c.submit("hoan tac").unwrap(); // Undo by its Vietnamese name
    c.submit("").unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(), 1);

    // English on request: every text as written.
    host.lock()
        .unwrap()
        .set_setting("lamynus_matrix", "language", "en")
        .unwrap();
    c.refresh_addon_names(&names);
    assert_eq!(c.tr().menu("Curve"), "Curve");
    c.run_addon_command("CurvePolylinePolyline").unwrap();
    assert!(
        c.prompt_text().starts_with("Start of polyline"),
        "{}",
        c.prompt_text()
    );
    c.cancel_addon_session();
}

#[test]
fn general_options_persist_matrix_language_and_change_line_summary() {
    use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;

    let tmp = std::env::temp_dir().join(format!("lamynus-options-language-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let host = host_lang(&tmp, "vi");
    let mut app = MatrixApp::new(Document::with_template_tolerance("Language options")).unwrap();
    app.controller.attach_addons(host.clone(), &[]);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
            events,
            ..Default::default()
        }, |ui| app.show(ui));
        output.textures_delta.clear();
        output
    };
    let click = |app: &mut MatrixApp, pos| {
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(app, vec![Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
            }]);
        }
    };
    let find_text = |app: &mut MatrixApp, label: &str| {
        frame(app, vec![]).shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.pos + text.galley.size() / 2.)
            }
            _ => None,
        }).unwrap_or_else(|| panic!("missing Options label {label:?}"))
    };
    let line_summary = |app: &mut MatrixApp| {
        app.controller.run_addon_command("CurveLineSingleLine").unwrap();
        app.controller.session_point([0., 0., 0.]).unwrap();
        app.controller.session_point([3., 0., 0.]).unwrap();
        app.controller.take_addon_messages()
    };
    assert!(line_summary(&mut app).iter().any(|line| line == "Đoạn thẳng: dài 3 mm"));
    frame(&mut app, vec![]);
    let cmd = app.command_input_rect().unwrap().center();
    click(&mut app, cmd);
    frame(&mut app, vec![Event::Text("Options".into())]);
    frame(&mut app, vec![Event::Key {
        key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE,
    }]);
    find_text(&mut app, "Single-click maximize");
    let general = find_text(&mut app, "General");
    click(&mut app, general);
    find_text(&mut app, "Ngôn ngữ Lamynus");
    let prefs = tmp.join("config/userprefs.toml");
    let blocked_save = prefs.with_extension("toml.tmp");
    fs::create_dir(&blocked_save).unwrap();
    for expected in ["Đường cong", "Curve"] {
        let vietnamese = find_text(&mut app, "Tiếng Việt");
        click(&mut app, vietnamese);
        let english = find_text(&mut app, "English");
        click(&mut app, english);
        assert_eq!(app.controller.tr().menu("Curve"), expected);
        if expected == "Đường cong" {
            assert!(app.status_line().contains("preferences"));
            fs::remove_dir(&blocked_save).unwrap();
        }
    }
    let (saved, warning) = lamynus_addons::prefs::Prefs::load(&prefs);
    assert!(warning.is_none());
    assert_eq!(saved.addons["lamynus_matrix"].settings["language"],
        lamynus_addons::settings::SettingValue::Str("en".into()));
    assert!(line_summary(&mut app).iter().any(|line| line == "Line: length 3 mm"));
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn curves_are_picked_by_clicking_and_sketch_follows_the_pointer() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-pick-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut c = Controller::new(Document::new("pick"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let line = |c: &mut Controller, a: [f64; 3], b: [f64; 3]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.run_addon_command("CurvePolylinePolyline").unwrap();
        c.session_point(a).unwrap();
        c.session_point(b).unwrap();
        c.submit("").unwrap();
        *c.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let a = line(&mut c, [-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let b = line(&mut c, [0.0, -10.0, 0.0], [0.0, 10.0, 0.0]);
    assert_ne!(a, b);
    // Fillet: click the first line on +x, the second on +y.
    c.clear_selection();
    c.run_addon_command("CurveFilletCurves").unwrap();
    assert!(c.prompt_text().starts_with("Select first curve to fillet"), "{}", c.prompt_text());
    c.note_session_pick(Some([5.0, 0.0, 0.0]));
    c.select_objects(&[a]).unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().starts_with("Select second curve to fillet"), "{}", c.prompt_text());
    c.note_session_pick(Some([0.0, 6.0, 0.0]));
    c.select_objects(&[a, b]).unwrap();
    c.refresh_addon_session();
    assert!(c.addon_session().is_none(), "the fillet is made on the second pick");
    assert_eq!(c.document().entities.len(), 3, "two trimmed lines and the arc");
    // The arc (an Lamynus circle with an angle domain): radius 1 around (1, 1).
    let arc = c.document().entities.values().find_map(|e| match &e.geometry {
        Geometry::Curve(Curve::Circle { center, radius, domain, .. }) => Some((*center, *radius, *domain)),
        _ => None,
    });
    let (center, radius, domain) = arc.expect("a fillet arc");
    assert!((center[0] - 1.0).abs() < 1e-6 && (center[1] - 1.0).abs() < 1e-6 && (radius - 1.0).abs() < 1e-9, "{center:?} {radius}");
    assert!((domain[1] - domain[0] - std::f64::consts::FRAC_PI_2).abs() < 1e-6, "a quarter: {domain:?}");
    // Sketch: click, move, click.
    let before = c.document().entities.len();
    c.clear_selection();
    c.run_addon_command("CurveFreeFormSketch").unwrap();
    c.session_point([0.0, 20.0, 0.0]).unwrap();
    for i in 1..60 {
        let x = i as f64 * 0.1;
        c.session_hover([x, 20.0 + (x * 0.8).sin(), 0.0]);
    }
    c.session_point([6.0, 20.0 + (4.8f64).sin(), 0.0]).unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(), before + 1, "the stroke became a curve");
    fs::remove_dir_all(&tmp).unwrap();
}

/// `brep_data`: a surface with Rhino trim loops reaches the add-on exactly (its surface and
/// its loops run along it). Untrim with KeepTrimObjects gives the whole surface back without
/// the trim record, and leaves the outer loop and the hole as curves on the surface.
#[test]
fn trimmed_surfaces_reach_brep_data_commands_exactly() {
    use lamynus_core::model::{Entity, TRIM_SURFACE_EXTENSION_SLOT};
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface, trimmed_surface_of};
    let tmp = std::env::temp_dir().join(format!("lamynus-app-untrim-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let limits = Limits::default();
    let surface = lamynus_core::surface_kernel::plane([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits).unwrap();
    let trim = TrimmedSurface {
        underlying: surface.clone(),
        outer: vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
        inners: vec![vec![[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]]],
        reversed: false,
    };
    let mut doc = Document::new("untrim");
    let mut patch = Entity::new("trimmed", Geometry::Surface(surface.clone()), doc.current_layer);
    set_trimmed_surface(&mut patch, &trim, &limits).unwrap();
    // A placement: the add-on works in world millimetres, the result goes back to the frame.
    patch.placement = lamynus_core::geometry::Transform::translation([0.0, 0.0, 2.0]);
    let id = patch.id;
    doc.entities.insert(id, patch);
    let mut c = Controller::new(doc, limits).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.select_objects(&[id]).unwrap();
    c.run_addon_command("SurfaceSurfaceEditToolsUntrim").unwrap();
    assert!(c.prompt_text().contains("1 surfaces"), "{}", c.prompt_text());
    c.submit("KeepTrimObjects").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let e = &c.document().entities[&id];
    assert_eq!(e.geometry, Geometry::Surface(surface), "the whole surface, in its own frame");
    assert!(!e.extensions.contains_key(TRIM_SURFACE_EXTENSION_SLOT), "no trims left");
    assert!(trimmed_surface_of(e, &limits).unwrap().is_none());
    // The two loops as closed curves at z 2: the outer square 1..9, the hole 4..6.
    let mut spans: Vec<(f64, f64)> = c
        .document()
        .entities
        .values()
        .filter(|x| x.id != id)
        .map(|x| {
            let Geometry::Curve(curve) = &x.geometry else { panic!("{:?}", x.geometry) };
            let pts: Vec<[f64; 3]> = match curve {
                Curve::Nurbs(n) if n.degree == 1 => n.poles.iter().map(|p| x.placement.point(*p).unwrap()).collect(),
                other => panic!("{other:?}"),
            };
            assert!(pts.iter().all(|p| (p[2] - 2.0).abs() < 1e-9), "{pts:?}");
            let lo = pts.iter().map(|p| p[0].min(p[1])).fold(f64::MAX, f64::min);
            let hi = pts.iter().map(|p| p[0].max(p[1])).fold(f64::MIN, f64::max);
            (lo, hi)
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(spans.len(), 2, "{spans:?}");
    assert!((spans[0].0 - 1.0).abs() < 1e-9 && (spans[0].1 - 9.0).abs() < 1e-9, "{spans:?}");
    assert!((spans[1].0 - 4.0).abs() < 1e-9 && (spans[1].1 - 6.0).abs() < 1e-9, "{spans:?}");
    fs::remove_dir_all(&tmp).unwrap();
}

/// An add-on solid (`Geo::Brep`, here ExtrudeCrv Solid=Yes on a circle): with the B-Rep kernel
/// its faces are sewn into one exact solid; a build without the kernel keeps the add-on's
/// display mesh, a closed prism of the right volume.
#[test]
fn addon_solids_arrive_as_one_object() {
    use lamynus_core::model::Entity;
    let tmp = std::env::temp_dir().join(format!("lamynus-app-addon-solid-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut doc = Document::new("solid");
    let circle = Entity::new(
        "circle",
        Geometry::Curve(Curve::Circle {
            center: [0.0; 3],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            radius: 2.0,
            domain: [0.0, std::f64::consts::TAU],
            angle_domain: None,
        }),
        doc.current_layer,
    );
    let id = circle.id;
    doc.entities.insert(id, circle);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.select_objects(&[id]).unwrap();
    c.run_addon_command("SurfaceGVDExtrudeAll").unwrap();
    c.submit("Solid").unwrap();
    c.submit("3").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let made: Vec<&Geometry> = c.document().entities.values().filter(|e| e.id != id).map(|e| &e.geometry).collect();
    assert_eq!(made.len(), 1, "one solid");
    match made[0] {
        #[cfg(feature = "occt-brep")]
        Geometry::Brep(brep) => {
            let m = lamynus_kernel::creation::measure(brep, &Limits::default()).unwrap();
            assert_eq!(m.solids, 1);
            assert!((m.volume_mm3 - std::f64::consts::PI * 12.0).abs() < 1e-6, "{}", m.volume_mm3);
        }
        Geometry::Mesh(mesh) => {
            // Signed volume of the closed triangle mesh (divergence theorem).
            // (Faces are fans: polygons split from their first corner.)
            let v: f64 = mesh
                .faces
                .iter()
                .flat_map(|f| (1..f.len() - 1).map(move |k| [f[0], f[k], f[k + 1]]))
                .map(|t| {
                    let [a, b, c] = t.map(|i| mesh.vertices[i as usize]);
                    (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
                })
                .sum();
            // The display samples the circle at 96 points: within 0.1 % of π r² h.
            let exact = std::f64::consts::PI * 4.0 * 3.0;
            assert!((v.abs() - exact).abs() < exact * 1e-3, "{v} vs {exact}");
        }
        other => panic!("{other:?}"),
    }
    fs::remove_dir_all(&tmp).unwrap();
}

/// What the user does in the viewport, through the controller: each click goes through the
/// same selection call as the viewport (a plain click; inside an add-on object prompt the
/// picks add up). Sweep 2 picked rail, rail, sections; Boolean Difference on two
/// window-selected solids; right-click repeats the last add-on command.
#[test]
fn clicks_build_up_picks_and_right_click_repeats() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-clicks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("clicks"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let new_id = |c: &Controller, before: &[lamynus_core::identity::ObjectId]| {
        *c.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let polyline = |c: &mut Controller, pts: &[[f64; 3]]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.run_addon_command("CurvePolylinePolyline").unwrap();
        for p in pts {
            c.session_point(*p).unwrap();
        }
        c.submit("").unwrap();
        new_id(c, &before)
    };
    let click = |c: &mut Controller, id| {
        let collecting = c.addon_collects_objects();
        c.select_root(Some(id), collecting).unwrap();
        c.refresh_addon_session();
    };
    let ra = polyline(&mut c, &[[-10.0, -20.0, 0.0], [-12.0, 0.0, 0.0], [-10.0, 20.0, 0.0]]);
    let rb = polyline(&mut c, &[[10.0, -20.0, 0.0], [12.0, 0.0, 0.0], [10.0, 20.0, 0.0]]);
    let p1 = polyline(&mut c, &[[-10.0, -20.0, 0.0], [0.0, -20.0, 5.0], [10.0, -20.0, 0.0]]);
    let p2 = polyline(&mut c, &[[-10.0, 20.0, 0.0], [0.0, 20.0, 3.0], [10.0, 20.0, 0.0]]);
    c.clear_selection();
    c.run_addon_command("SurfaceSweepSweep2Rails").unwrap();
    assert!(c.prompt_text().starts_with("Select first rail"), "{}", c.prompt_text());
    click(&mut c, ra);
    assert!(c.prompt_text().starts_with("Select second rail"), "{}", c.prompt_text());
    click(&mut c, rb);
    assert!(c.prompt_text().starts_with("Select cross section curves"), "{}", c.prompt_text());
    click(&mut c, p1);
    click(&mut c, p2);
    assert!(c.prompt_text().contains("2 selected"), "{}", c.prompt_text());
    c.submit("").unwrap();
    let before: Vec<_> = c.document().entities.keys().copied().collect();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), before.len() + 1, "the sweep surface");
    // Right-click with nothing running (and nothing selected): Sweep 2 again.
    c.clear_selection();
    assert!(c.repeat_addon_command().unwrap());
    assert!(c.prompt_text().starts_with("Select first rail"), "{}", c.prompt_text());
    assert!(c.cancel_addon_session());
    // Two boxes, window-selected, then Difference: cut at once, Enter.
    let boxed = |c: &mut Controller, a: [f64; 3], b: [f64; 3], h: &str| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.run_addon_command("SolidBoxCornertoCornerHeight").unwrap();
        c.session_point(a).unwrap();
        c.session_point(b).unwrap();
        c.submit(h).unwrap();
        assert!(c.addon_session().is_none(), "{}", c.prompt_text());
        new_id(c, &before)
    };
    let big = boxed(&mut c, [0.0, 0.0, 0.0], [4.0, 4.0, 0.0], "4");
    let small = boxed(&mut c, [3.0, 3.0, 0.0], [5.0, 5.0, 0.0], "5");
    c.select_objects(&[big, small]).unwrap();
    let count = c.document().entities.len();
    c.run_addon_command("SolidDifference").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), count - 1, "the cutter is gone");
    assert!(c.document().entities.contains_key(&big));
    fs::remove_dir_all(&tmp).unwrap();
}

/// The user's case: smooth curves drawn with Curve, the two rails picked before Sweep 2 is
/// typed or clicked, then the cross section; also `Sweep2` typed while Curve still waits.
#[test]
fn sweep2_from_drawn_curves_like_the_user() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-user-sweep2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("user-sweep2"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let new_id = |c: &Controller, before: &[lamynus_core::identity::ObjectId]| {
        *c.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let curve = |c: &mut Controller, pts: &[[f64; 3]]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.submit("Curve").unwrap();
        eprintln!("curve prompt: {}", c.prompt_text());
        for p in pts {
            c.session_point(*p).unwrap();
        }
        c.submit("").unwrap();
        assert!(c.addon_session().is_none(), "{}", c.prompt_text());
        new_id(c, &before)
    };
    let ra = curve(&mut c, &[[-15.0, -20.0, 0.0], [-5.0, -5.0, 0.0], [-12.0, 8.0, 0.0], [-6.0, 20.0, 0.0]]);
    let rb = curve(&mut c, &[[8.0, -22.0, 0.0], [18.0, -5.0, 0.0], [10.0, 8.0, 0.0], [16.0, 21.0, 0.0]]);
    // The profile touches both rails at their starts.
    let pa = c.document().entities[&ra].geometry.clone();
    eprintln!("rail geometry: {:?}", std::mem::discriminant(&pa));
    let p1 = curve(&mut c, &[[-15.0, -20.0, 0.0], [-3.0, -21.0, 6.0], [8.0, -22.0, 0.0]]);
    for how in ["typed", "icon"] {
        c.clear_selection();
        c.select_objects(&[ra, rb]).unwrap();
        match how {
            "typed" => c.submit("Sweep2").unwrap(),
            _ => {
                let t = c.icon_target("SurfaceSweepSweep2Rails", None).expect("icon target");
                eprintln!("icon runs {} (addon {})", t.command, t.addon);
                c.run_addon_command(&t.command).unwrap();
            }
        }
        c.refresh_addon_session();
        eprintln!("[{how}] after start: {}", c.prompt_text());
        assert!(c.addon_session().is_some(), "{how}: no add-on session: {}", c.prompt_text());
        c.select_root(Some(p1), c.addon_collects_objects()).unwrap();
        c.refresh_addon_session();
        eprintln!("[{how}] after profile: {}", c.prompt_text());
        let before = c.document().entities.len();
        for _ in 0..3 {
            if c.addon_session().is_none() {
                break;
            }
            c.submit("").unwrap();
            eprintln!("[{how}] after enter: {}", c.prompt_text());
        }
        for m in c.take_addon_messages() {
            eprintln!("[{how}] message: {m:?}");
        }
        assert!(c.addon_session().is_none(), "{how}: {}", c.prompt_text());
        assert_eq!(c.document().entities.len(), before + 1, "{how}: the sweep surface");
    }
    // Sweep2 typed while Curve still waits for its first point: Curve closes, Sweep 2 runs.
    c.clear_selection();
    c.submit("Curve").unwrap();
    c.submit("Sweep2").unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().starts_with("Select first rail"), "{}", c.prompt_text());
    fs::remove_dir_all(&tmp).unwrap();
}

/// The same through the real window code (`MatrixApp::show`): `Sweep2` typed on the command
/// line with the rails picked, the cross section picked, then right-clicks in the viewport.
#[test]
fn sweep2_through_the_window_with_right_clicks() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-ui-sweep2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("ui-sweep2")).unwrap();
    app.controller.attach_addons(host(&tmp), &names);
    let size = [1400.0f32, 900.0];
    let run = |app: &mut lamynus_app::ui::MatrixApp, steps: serde_json::Value| -> serde_json::Value {
        lamynus_app::ui_replay::replay_app(app, size, 1.0, steps.as_array().unwrap()).unwrap()
    };
    let r = run(&mut app, serde_json::json!([{"wait": 2}]));
    let views = r["steps"][0]["views"].clone();
    eprintln!("views: {views}");
    let curve = |app: &mut lamynus_app::ui::MatrixApp, pts: &[[f64; 3]]| {
        let before: Vec<_> = app.controller.document().entities.keys().copied().collect();
        app.controller.clear_selection();
        app.controller.submit("Curve").unwrap();
        for p in pts {
            app.controller.session_point(*p).unwrap();
        }
        app.controller.submit("").unwrap();
        *app.controller.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let ra = curve(&mut app, &[[-15.0, -20.0, 0.0], [-5.0, -5.0, 0.0], [-12.0, 8.0, 0.0], [-6.0, 20.0, 0.0]]);
    let rb = curve(&mut app, &[[8.0, -22.0, 0.0], [18.0, -5.0, 0.0], [10.0, 8.0, 0.0], [16.0, 21.0, 0.0]]);
    let p1 = curve(&mut app, &[[-15.0, -20.0, 0.0], [-3.0, -21.0, 6.0], [8.0, -22.0, 0.0]]);
    app.controller.clear_selection();
    app.controller.select_objects(&[ra, rb]).unwrap();
    app.focus_command_editor();
    let r = run(&mut app, serde_json::json!([{"text": "Sweep2"}, {"key": "Enter"}]));
    for s in r["steps"].as_array().unwrap() {
        eprintln!("step {}: prompt={} command={}", s["step"], s["prompt"], s["command"]);
    }
    eprintln!("history:\n{}", app.transcript.history());
    assert!(app.controller.addon_session().is_some(), "Sweep2 did not start: {}", app.controller.prompt_text());
    let collecting = app.controller.addon_collects_objects();
    app.controller.select_root(Some(p1), collecting).unwrap();
    app.controller.refresh_addon_session();
    let persp = views.as_array().unwrap().iter().find(|v| v["view"] == "Perspective").unwrap()["rect"].clone();
    // The bottom right of the view: the options window (top right) does not cover it.
    let at = [persp[0].as_f64().unwrap() + persp[2].as_f64().unwrap() - 40.0, persp[1].as_f64().unwrap() + persp[3].as_f64().unwrap() - 40.0];
    let before = app.controller.document().entities.len();
    let r = run(&mut app, serde_json::json!([{"click": at, "button": "right"}, {"click": at, "button": "right"}]));
    for s in r["steps"].as_array().unwrap() {
        eprintln!("step {}: prompt={}", s["step"], s["prompt"]);
    }
    eprintln!("history:\n{}", app.transcript.history());
    assert!(app.controller.addon_session().is_none(), "{}", app.controller.prompt_text());
    assert_eq!(app.controller.document().entities.len(), before + 1, "the sweep surface");
    fs::remove_dir_all(&tmp).unwrap();
}

/// Rhino 5 / Matrix 9: with the rails and a profile picked, Sweep 2 shows its options window
/// (MaintainHeight, Simplify …); a checkbox changes the option and OK creates the surface.
#[test]
fn sweep2_options_window_ok_creates_the_surface() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-ui-dialog-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("ui-dialog")).unwrap();
    // LAMYNUS_SHOT_LANG=vi: the same flow in Vietnamese (for the screenshot).
    let lang = std::env::var("LAMYNUS_SHOT_LANG").unwrap_or_else(|_| "en".into());
    app.controller.attach_addons(host_lang(&tmp, &lang), &names);
    let size = [1400.0f32, 900.0];
    let run = |app: &mut lamynus_app::ui::MatrixApp, steps: serde_json::Value| -> serde_json::Value {
        lamynus_app::ui_replay::replay_app(app, size, 1.0, steps.as_array().unwrap()).unwrap()
    };
    let curve = |app: &mut lamynus_app::ui::MatrixApp, pts: &[[f64; 3]]| {
        let before: Vec<_> = app.controller.document().entities.keys().copied().collect();
        app.controller.clear_selection();
        app.controller.submit("Curve").unwrap();
        for p in pts {
            app.controller.session_point(*p).unwrap();
        }
        app.controller.submit("").unwrap();
        *app.controller.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let ra = curve(&mut app, &[[-15.0, -20.0, 0.0], [-5.0, -5.0, 0.0], [-12.0, 8.0, 0.0], [-6.0, 20.0, 0.0]]);
    let rb = curve(&mut app, &[[8.0, -22.0, 0.0], [18.0, -5.0, 0.0], [10.0, 8.0, 0.0], [16.0, 21.0, 0.0]]);
    let p1 = curve(&mut app, &[[-15.0, -20.0, 0.0], [-3.0, -21.0, 6.0], [8.0, -22.0, 0.0]]);
    app.controller.clear_selection();
    app.controller.select_objects(&[ra, rb]).unwrap();
    app.focus_command_editor();
    let r = run(&mut app, serde_json::json!([{"text": "Sweep2"}, {"key": "Enter"}]));
    // Picking the cross section: no window yet.
    assert!(r["steps"][2]["dialog"].is_null(), "{}", r["steps"][2]);
    let collecting = app.controller.addon_collects_objects();
    app.controller.select_root(Some(p1), collecting).unwrap();
    app.controller.refresh_addon_session();
    // A right click (Enter) ends the selection: the options window opens with the preview.
    let views = r["steps"][0]["views"].clone();
    let persp = views.as_array().unwrap().iter().find(|v| v["view"] == "Perspective").unwrap()["rect"].clone();
    let spot = [persp[0].as_f64().unwrap() + 40.0, persp[1].as_f64().unwrap() + persp[3].as_f64().unwrap() - 40.0];
    let r = run(&mut app, serde_json::json!([{"click": spot, "button": "right"}, {"wait": 2}]));
    let last = &r["steps"][2];
    eprintln!("dialog: {}", last["dialog"]);
    let title = if lang == "vi" { "Tuỳ chọn Quét 2 ray" } else { "Sweep 2 Rails Options" };
    assert_eq!(last["dialog"]["title"], title, "{last}");
    let rows = last["dialog"]["rows"].as_array().unwrap();
    for name in ["MaintainHeight", "Simplify", "RebuildPoints", "RefitTolerance", "SweepTolerance"] {
        assert!(rows.iter().any(|r| r["name"] == name), "{name} missing: {rows:?}");
    }
    let at = |r: &serde_json::Value, k: &str| r["controls"][k].clone();
    // LAMYNUS_SHOT_DIR=<dir>: the whole window at this moment, for a look at the dialog.
    if let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        let out = Path::new(&dir).join("sweep2-options.png");
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 40, &out).unwrap();
        eprintln!("screenshot: {}", out.display());
    }
    // Move the running add-on editor through both columns without rebuilding its source selection.
    use lamynus_app::{dock_layout::{DockSide, SectionId}, tool_panel::ToolPanel};
    let section = SectionId::Tool(ToolPanel::SessionOptions);
    let selection = last["selection"].clone();
    for side in [DockSide::Left, DockSide::Right] {
        assert!(app.dock_menu_section(section, side));
        let moved = run(&mut app, serde_json::json!([{"wait": 2}]));
        assert_eq!(moved["steps"][1]["dialog"], last["dialog"]);
        assert_eq!(moved["steps"][1]["selection"], selection);
    }
    assert!(app.float_menu_section(section, lamynus_app::dock_layout::FloatRect { x: 350., y: 100., width: 410., height: 450. }));
    let moved = run(&mut app, serde_json::json!([{"wait": 2}]));
    let last = &moved["steps"][1];
    let check = at(last, "Dialog:MaintainHeight");
    assert!(check.is_array(), "no checkbox: {}", last["controls"]);
    let r = run(&mut app, serde_json::json!([{"click": check}, {"wait": 2}]));
    let after = &r["steps"][2];
    let row = after["dialog"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "MaintainHeight").unwrap().clone();
    assert_eq!(row["value"], "Yes", "{after}");
    let rebuild = at(after, "Dialog:Simplify=Rebuild");
    let r = run(&mut app, serde_json::json!([{"click": rebuild}, {"wait": 2}]));
    let after = &r["steps"][2];
    let row = after["dialog"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Simplify").unwrap().clone();
    assert_eq!(row["value"], "Rebuild", "{after}");
    let before = app.controller.document().entities.len();
    let ok = at(after, "Dialog:OK");
    let r = run(&mut app, serde_json::json!([{"click": ok}, {"wait": 2}]));
    eprintln!("history:\n{}", app.transcript.history());
    assert!(app.controller.addon_session().is_none(), "{}", app.controller.prompt_text());
    assert!(r["steps"][2]["dialog"].is_null());
    assert_eq!(app.controller.document().entities.len(), before + 1, "the sweep surface");
    fs::remove_dir_all(&tmp).unwrap();
}

/// The surface commands that have options show their options window once they have
/// something to make (Rhino 5: Surface From Curve Network, Patch Surface Options …).
/// Rhino's Rebuild window: "Point count: (2) [10]", "Degree: (1) [3]", Delete input, Create on
/// current layer, Preserve end tangents, Select Master Curve, the maximum deviation and a
/// Preview button; and the Sweep 2 Rails window in Rhino's groups, with Add Slash.
#[test]
fn rebuild_and_sweep2_windows_follow_rhino() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-rebuild-window-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("rebuild-window"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let add = |c: &mut Controller, cmd: &str, pts: &[[f64; 3]]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.submit(cmd).unwrap();
        for p in pts {
            c.session_point(*p).unwrap();
        }
        c.submit("").unwrap();
        *c.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    let line = add(&mut c, "Line", &[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    c.select_objects(&[line]).unwrap();
    c.submit("Rebuild").unwrap();
    c.refresh_addon_session();
    let d = c.addon_dialog().unwrap_or_else(|| panic!("no Rebuild window: {}", c.prompt_text()));
    let rows: Vec<&str> = d.rows.iter().map(|r| r.name.as_str()).collect();
    for name in ["PointCount", "Degree", "DeleteInput", "CurrentLayer", "PreserveTangents", "SelectMasterCurve", "Preview"] {
        assert!(rows.contains(&name), "{name} missing from {rows:?}");
    }
    assert_eq!(d.notes.get("PointCount").map(String::as_str), Some("(2)"), "{:?}", d.notes);
    assert_eq!(d.notes.get("Degree").map(String::as_str), Some("(1)"));
    assert!(d.footer.iter().any(|f| f.starts_with("Maximum deviation")), "{:?}", d.footer);
    // Preview off: nothing drawn until OK; on again: drawn.
    c.set_addon_dialog_value("Preview", "No").unwrap();
    assert!(c.addon_session().unwrap().reply.preview.is_empty());
    c.set_addon_dialog_value("Preview", "Yes").unwrap();
    assert!(!c.addon_session().unwrap().reply.preview.is_empty());
    c.cancel();

    // Sweep 2 Rails: two rails and two lines, all selected, then the command.
    let ra = add(&mut c, "Curve", &[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [6.0, 0.0, 0.0], [9.0, 0.0, 0.0], [12.0, 0.0, 0.0]]);
    let rb = add(&mut c, "Curve", &[[0.0, 5.0, 0.0], [1.0, 5.0, 0.0], [2.0, 5.0, 0.0], [7.0, 5.0, 1.0], [12.0, 5.0, 0.0]]);
    let s1 = add(&mut c, "Line", &[[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]]);
    let s2 = add(&mut c, "Line", &[[12.0, 0.0, 0.0], [12.0, 5.0, 0.0]]);
    c.select_objects(&[ra, rb, s1, s2]).unwrap();
    c.submit("Sweep2").unwrap();
    c.refresh_addon_session();
    let d = c.addon_dialog().unwrap_or_else(|| panic!("no Sweep2 window: {}", c.prompt_text()));
    let titles: Vec<&str> = d.groups.iter().map(|g| g.0.as_str()).collect();
    assert_eq!(titles, ["Rail curve options", "Cross-section curve options"]);
    assert!(d.groups[1].1.contains(&"MaintainHeight".to_owned()));
    assert!(!d.enabled("PreserveFirstShape"), "greyed until the sections are simplified");
    c.set_addon_dialog_value("Simplify", "Rebuild").unwrap();
    assert!(c.addon_dialog().unwrap().enabled("PreserveFirstShape"));
    assert!(c.addon_dialog().unwrap().rows.iter().any(|r| r.name == "AddSlash"));
    let before = c.document().entities.len();
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), before + 1, "{}", c.prompt_text());
}

#[test]
fn surface_commands_show_their_options_window() {
    let tmp = std::env::temp_dir().join(format!("lamynus-app-srf-dialogs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("srf-dialogs"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let curve = |c: &mut Controller, pts: &[[f64; 3]]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.submit("Curve").unwrap();
        for p in pts {
            c.session_point(*p).unwrap();
        }
        c.submit("").unwrap();
        *c.document().entities.keys().find(|k| !before.contains(k)).unwrap()
    };
    // A 2 × 2 network, slightly bent.
    let u0 = curve(&mut c, &[[0.0, 0.0, 0.0], [5.0, 0.0, 1.0], [10.0, 0.0, 0.0]]);
    let u1 = curve(&mut c, &[[0.0, 10.0, 0.0], [5.0, 10.0, 1.0], [10.0, 10.0, 0.0]]);
    let v0 = curve(&mut c, &[[0.0, 0.0, 0.0], [0.0, 5.0, 1.0], [0.0, 10.0, 0.0]]);
    let v1 = curve(&mut c, &[[10.0, 0.0, 0.0], [10.0, 5.0, 1.0], [10.0, 10.0, 0.0]]);
    let mut report = Vec::new();
    for (cmd, sel) in [("NetworkSrf", vec![u0, u1, v0, v1]), ("Patch", vec![u0, u1, v0, v1])] {
        c.clear_selection();
        c.select_objects(&sel).unwrap();
        c.submit(cmd).unwrap();
        c.refresh_addon_session();
        let d = c.addon_dialog();
        report.push(format!("{cmd}: {:?} {:?}", d.as_ref().map(|d| &d.title), d.as_ref().map(|d| d.rows.iter().map(|r| format!("{}={}", r.name, r.value)).collect::<Vec<_>>())));
        let d = d.unwrap_or_else(|| panic!("{cmd}: no options window ({})", c.prompt_text()));
        assert!(d.ready);
        // A setting changed in the window is used at once and remembered.
        if cmd == "NetworkSrf" {
            c.set_addon_dialog_value("EdgeTolerance", "0.002").unwrap();
            let d = c.addon_dialog().unwrap();
            let row = d.rows.iter().find(|r| r.name == "EdgeTolerance").unwrap();
            assert_eq!(row.value, "0.002");
        }
        let before = c.document().entities.len();
        c.submit("").unwrap();
        assert!(c.addon_session().is_none(), "{cmd}: {}", c.prompt_text());
        assert!(c.addon_dialog().is_none());
        assert!(c.document().entities.len() > before, "{cmd} made nothing");
    }
    // Curve Network the other way: the command first, then the curves one click at a time
    // (each click replaces the selection, as in the viewport), Enter, the window, OK.
    c.clear_selection();
    c.submit("NetworkSrf").unwrap();
    assert!(c.addon_dialog().is_none(), "no window before the curves");
    for id in [u0, u1, v0, v1] {
        let collecting = c.addon_collects_objects();
        c.select_root(Some(id), collecting).unwrap();
        c.refresh_addon_session();
    }
    let d = c.addon_dialog().unwrap_or_else(|| panic!("no window after picking: {}", c.prompt_text()));
    report.push(format!("NetworkSrf one by one: {}", d.title));
    let before = c.document().entities.len();
    c.submit("").unwrap();
    if c.addon_session().is_some() {
        // Enter ended the picking; the second Enter is OK.
        c.submit("").unwrap();
    }
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), before + 1, "network surface from picked curves");
    eprintln!("{}", report.join("\n"));
    fs::remove_dir_all(&tmp).unwrap();
}

/// Text with Create=Solids and FilletRadius through the real builder panel: the letters come
/// out rounded on top. LAMYNUS_SHOT_DIR=<dir> also writes a picture of the window.
#[test]
fn text_rounded_solids_in_the_window() {
    let font = if cfg!(windows) { "Arial" } else { "DejaVu Sans" };
    if !cfg!(windows) && !Path::new("/usr/share/fonts/truetype/dejavu").exists() {
        eprintln!("no test font installed; skipped");
        return;
    }
    let tmp = std::env::temp_dir().join(format!("lamynus-app-text-round-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("text-round")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let size = [1400.0f32, 900.0];
    // "Text" typed, as the menu names it, runs the add-on (Windows fonts, panel), not Lamynus's
    // older built-in Text.
    app.focus_command_editor();
    let r = lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "Text"}), serde_json::json!({"key": "Enter"})]).unwrap();
    eprintln!("after typing: {}", r["steps"][2]["command"]);
    assert!(app.controller.addon_builder().is_some(), "the Text panel: {}", r["steps"][2]["prompt"]);
    use lamynus_addons::settings::SettingValue as V;
    for (k, v) in [
        ("text_string", V::Str("Lamynus".into())),
        ("text_font_other", V::Str(font.into())),
        ("text_height", V::Float(5.0)),
        ("text_depth", V::Float(1.5)),
        ("text_fillet", V::Float(0.4)),
    ] {
        app.controller.set_builder_value(k, v).unwrap();
    }
    let before = app.controller.document().entities.len();
    app.controller.session_point([0.0, 0.0, 0.0]).unwrap();
    let after = app.controller.document().entities.len();
    eprintln!("history:\n{}", app.transcript.history());
    assert_eq!(after, before + 3, "three rounded letters");
    if let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        app.controller.zoom_extents(1.5).unwrap();
        let out = Path::new(&dir).join("text-rounded.png");
        let tris: usize = app.controller.document().entities.values().map(|e| format!("{:?}", e.geometry).matches("],").count()).sum();
        eprintln!("about {tris} triangles/points");
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 200, &out).unwrap();
        eprintln!("screenshot: {}", out.display());
    }
    fs::remove_dir_all(&tmp).unwrap();
}

/// The package as the user installs it: the built library loaded by the native runtime
/// (`LAMYNUS_NATIVE_ADDON=<path to liblamynus_matrix.so>`), then the window flow of Sweep 2.
#[test]
#[ignore = "needs LAMYNUS_NATIVE_ADDON pointing at a built lamynus_matrix library"]
fn sweep2_through_the_native_library() {
    let Some(lib) = std::env::var_os("LAMYNUS_NATIVE_ADDON") else { return };
    let tmp = std::env::temp_dir().join(format!("lamynus-app-native-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut h = Host::new(HostConfig::new(lamynus_app::addons::lamynus_version(), catalog.clone(), tmp.join("config")));
    h.register_runtime(RuntimeKind::Native, Box::new(lamynus_addons::native::NativeRuntime::new()));
    h.startup(&Startup::default());
    let stage = tmp.join("stage-native");
    fs::create_dir_all(stage.join("icons")).unwrap();
    let addon = repo().join("addons/matrix/addon");
    let entry = Path::new(&lib).file_name().unwrap().to_str().unwrap().to_owned();
    let manifest = fs::read_to_string(addon.join("lamynus_addon.toml")).unwrap().replace("@PLATFORM@", lamynus_addons::host::current_platform()).replace("@ENTRY@", &entry);
    fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
    fs::copy(&lib, stage.join(&entry)).unwrap();
    for dir in ["icons", "lang"] {
        fs::create_dir_all(stage.join(dir)).unwrap();
        for e in fs::read_dir(addon.join(dir)).unwrap() {
            let e = e.unwrap().path();
            fs::copy(&e, stage.join(dir).join(e.file_name().unwrap())).unwrap();
        }
    }
    let (_, zip) = build_package(&stage, Some(&catalog)).unwrap_or_else(|e| panic!("{e:?}"));
    fs::write(tmp.join("m.zip"), zip).unwrap();
    let r = h.install_zip(&tmp.join("m.zip"), &InstallOptions { enable: true, ..Default::default() }).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(r.enabled, "{:?}", r.warnings);
    h.set_setting("lamynus_matrix", "language", "en").unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("native"), Limits::default()).unwrap();
    c.attach_addons(Arc::new(Mutex::new(h)), &names);
    let new_id = |c: &Controller, before: &[lamynus_core::identity::ObjectId]| *c.document().entities.keys().find(|k| !before.contains(k)).unwrap();
    let curve = |c: &mut Controller, pts: &[[f64; 3]]| {
        let before: Vec<_> = c.document().entities.keys().copied().collect();
        c.clear_selection();
        c.submit("Curve").unwrap();
        for p in pts {
            assert!(c.addon_session().is_some(), "Expected the exported Matrix DLL to handle Curve");
            c.session_point(*p).unwrap();
        }
        c.submit("").unwrap();
        new_id(c, &before)
    };
    let ra = curve(&mut c, &[[-15.0, -20.0, 0.0], [-5.0, -5.0, 0.0], [-12.0, 8.0, 0.0], [-6.0, 20.0, 0.0]]);
    let rb = curve(&mut c, &[[8.0, -22.0, 0.0], [18.0, -5.0, 0.0], [10.0, 8.0, 0.0], [16.0, 21.0, 0.0]]);
    let p1 = curve(&mut c, &[[-15.0, -20.0, 0.0], [-3.0, -21.0, 6.0], [8.0, -22.0, 0.0]]);
    c.clear_selection();
    c.select_objects(&[ra, rb]).unwrap();
    c.submit("Sweep2").unwrap();
    eprintln!("native: {}", c.prompt_text());
    c.select_root(Some(p1), c.addon_collects_objects()).unwrap();
    c.refresh_addon_session();
    let before = c.document().entities.len();
    c.submit("").unwrap();
    eprintln!("native: {}", c.prompt_text());
    c.submit("").unwrap();
    for m in c.take_addon_messages() {
        eprintln!("native message: {m:?}");
    }
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), before + 1, "the sweep surface");
    drop(c); // Unload the native library before removing its directory on Windows.
    fs::remove_dir_all(&tmp).unwrap();
}

// ---- Surface and Solid menus end to end -----------------------------------------------

struct Scene {
    c: Controller,
    named: std::collections::BTreeMap<&'static str, lamynus_core::identity::ObjectId>,
    restore: bool,
}

impl Scene {
    fn new_ids(&self, before: &[lamynus_core::identity::ObjectId]) -> Vec<lamynus_core::identity::ObjectId> {
        self.c.document().entities.keys().copied().filter(|k| !before.contains(k)).collect()
    }
    fn keys(&self) -> Vec<lamynus_core::identity::ObjectId> {
        self.c.document().entities.keys().copied().collect()
    }
    /// Runs a command with `select` preselected, feeding `points`, then Enter until done.
    fn run(&mut self, cmd: &str, select: &[&str], points: &[[f64; 3]]) -> (String, usize, usize, Vec<String>) {
        let before = self.keys();
        let rev = self.c.document().revision;
        self.c.cancel();
        self.c.clear_selection();
        // "name" is selected first; "@name:x,y,z" is a click on that object at that point
        // when the command asks for objects (an edge or a face is found by where it lands).
        let ids: Vec<lamynus_core::identity::ObjectId> = select.iter().filter(|n| !n.starts_with('@')).map(|n| self.named[n]).collect();
        let mut picks = select.iter().filter_map(|n| n.strip_prefix('@')).map(|n| {
            let (name, at) = n.split_once(':').unwrap();
            let v: Vec<f64> = at.split(',').map(|x| x.parse().unwrap()).collect();
            (self.named[name], [v[0], v[1], v[2]])
        }).collect::<Vec<_>>().into_iter();
        let mut trail = Vec::new();
        for n in select {
            let name = n.trim_start_matches('@').split(':').next().unwrap();
            if !self.c.document().entities.contains_key(&self.named[name]) {
                return (format!("scene object {name} is gone"), 0, 0, trail);
            }
        }
        if !ids.is_empty()
            && let Err(e) = self.c.select_objects(&ids)
        {
            return (format!("select error: {e}"), 0, 0, trail);
        }
        let deferred = self.c.addon_host().is_some_and(|h| lamynus_app::addons::defers_to_builtin(&h.lock().unwrap(), cmd));
        let start = if deferred { self.c.run_addon_command(cmd) } else { self.c.submit(cmd) };
        if let Err(e) = start {
            return (format!("start error: {e}"), 0, 0, trail);
        }
        let mut pts = points.iter();
        while self.c.is_running() && self.c.addon_session().is_none() {
            let Some(point) = pts.next() else { break };
            if let Err(error) = self.c.accept_world_point(*point) {
                return (format!("point error: {error}"), 0, 0, trail);
            }
        }
        let mut saw_dialog = false;
        let mut saw_builder = false;
        for _ in 0..14 {
            let Some(s) = self.c.addon_session() else { break };
            let want = format!("{:?}", s.reply.want);
            let prompt = s.reply.prompt.clone();
            trail.push(format!("{want}:{prompt}"));
            saw_dialog |= self.c.addon_dialog().is_some();
            saw_builder |= self.c.addon_builder().is_some();
            let step = match want.as_str() {
                "Point" => match pts.next() {
                    Some(p) => self.c.session_point(*p),
                    // A click on an edge or a face asked as a point.
                    None => match picks.next() {
                        Some((_, p)) => self.c.session_point(p),
                        None => self.c.submit(""),
                    },
                },
                "Number" => self.c.submit("1"),
                "Objects" => match picks.next() {
                    Some((id, p)) => {
                        self.c.note_session_pick(Some(p));
                        let r = self.c.select_root(Some(id), true);
                        self.c.refresh_addon_session();
                        r
                    }
                    None => self.c.submit(""),
                },
                _ => self.c.submit(""),
            };
            if let Err(e) = step {
                trail.push(format!("error: {e}"));
                break;
            }
        }
        if self.c.addon_builder().is_some() {
            saw_builder = true;
            let r = self.c.accept_addon_builder();
            trail.push(format!("builder accept: {r:?}"));
        }
        let open = self.c.addon_session().map(|s| s.reply.prompt.clone());
        let made = self.new_ids(&before).len();
        let changed = (self.c.document().revision != rev) as usize;
        let mut status = if let Some(p) = open { format!("STILL OPEN: {p}") } else { "done".into() };
        if saw_dialog {
            status.push_str(" [window]");
        }
        if saw_builder {
            status.push_str(" [builder]");
        }
        self.c.cancel();
        // Back to the scene for the next command (a Boolean consumes its inputs …).
        if changed > 0 && self.restore {
            let _ = self.c.undo();
            if self.c.document().revision != rev && self.keys().len() != before.len() {
                let _ = self.c.undo();
            }
        }
        (status, made, changed, trail)
    }
    fn keep(&mut self, name: &'static str, cmd: &str, select: &[&str], points: &[[f64; 3]]) {
        let before = self.keys();
        let r = self.run(cmd, select, points);
        let new = self.new_ids(&before);
        // A command that changes its input in place (Make Hole) keeps the object's id.
        let id = match new.first() {
            Some(id) => *id,
            None if r.2 > 0 => self.named[select.last().unwrap()],
            None => panic!("scene {name} by {cmd}: {r:?}"),
        };
        self.named.insert(name, id);
    }
}

#[test]
fn surface_and_solid_menus_run_end_to_end() {
    let tmp = std::env::temp_dir().join(format!("lamynus-menu-survey-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("survey"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let mut s = Scene { c, named: Default::default(), restore: false };
    // ---- the scene ---------------------------------------------------------------------
    let curve = |s: &mut Scene, name: &'static str, pts: &[[f64; 3]]| s.keep(name, "Curve", &[], pts);
    curve(&mut s, "ra", &[[-15.0, -20.0, 0.0], [-5.0, -5.0, 0.0], [-12.0, 8.0, 0.0], [-6.0, 20.0, 0.0]]);
    curve(&mut s, "rb", &[[8.0, -22.0, 0.0], [18.0, -5.0, 0.0], [10.0, 8.0, 0.0], [16.0, 21.0, 0.0]]);
    curve(&mut s, "p1", &[[-15.0, -20.0, 0.0], [-3.0, -21.0, 6.0], [8.0, -22.0, 0.0]]);
    curve(&mut s, "u0", &[[100.0, 0.0, 0.0], [105.0, 0.0, 1.0], [110.0, 0.0, 0.0]]);
    curve(&mut s, "u1", &[[100.0, 10.0, 0.0], [105.0, 10.0, 1.0], [110.0, 10.0, 0.0]]);
    curve(&mut s, "v0", &[[100.0, 0.0, 0.0], [100.0, 5.0, 1.0], [100.0, 10.0, 0.0]]);
    curve(&mut s, "v1", &[[110.0, 0.0, 0.0], [110.0, 5.0, 1.0], [110.0, 10.0, 0.0]]);
    curve(&mut s, "low", &[[200.0, 35.0, 0.0], [210.0, 35.0, 0.0]]);
    curve(&mut s, "high", &[[200.0, 35.0, 10.0], [210.0, 35.0, 10.0]]);
    s.keep("circ", "Circle", &[], &[[50.0, 50.0, 0.0], [55.0, 50.0, 0.0]]);
    s.keep("hole", "Circle", &[], &[[80.0, 50.0, 0.0], [82.0, 50.0, 0.0]]);
    s.keep("flat", "Plane", &[], &[[200.0, 30.0, 0.0], [210.0, 40.0, 0.0]]);
    s.keep("flat2", "Plane", &[], &[[210.0, 30.0, 0.0], [220.0, 40.0, 0.0]]);
    s.keep("ring", "Circle", &[], &[[50.0, 80.0, 0.0], [55.0, 80.0, 0.0]]);
    s.keep("ringhole", "Circle", &[], &[[50.0, 80.0, 0.0], [52.0, 80.0, 0.0]]);
    s.keep("wall", "Loft", &["low", "high"], &[]);
    s.keep("net", "NetworkSrf", &["u0", "u1", "v0", "v1"], &[]);
    s.keep("disc", "PlanarSrf", &["circ"], &[]);
    s.keep("washer", "PlanarSrf", &["ring", "ringhole"], &[]);
    s.keep("box1", "Box", &[], &[[300.0, 0.0, 0.0], [310.0, 10.0, 0.0], [310.0, 10.0, 10.0]]);
    s.keep("box2", "Box", &[], &[[305.0, 5.0, 0.0], [315.0, 15.0, 0.0], [315.0, 15.0, 10.0]]);
    s.keep("ball", "Sphere", &[], &[[400.0, 0.0, 0.0], [405.0, 0.0, 0.0]]);
    // A ring rail (circle in XZ, as a ring) and four profiles across it.
    s.keep("rr", "Circle", &[], &[[0.0, -150.0, 0.0], [8.0, -150.0, 0.0]]);
    curve(&mut s, "q0", &[[7.0, -150.0, -1.0], [8.0, -150.0, 0.0], [9.0, -150.0, 1.0]]);
    curve(&mut s, "q1", &[[0.0, -143.0, -1.0], [0.0, -142.0, 0.0], [0.0, -141.0, 1.0]]);
    curve(&mut s, "q2", &[[-7.0, -150.0, -1.0], [-8.0, -150.0, 0.0], [-9.0, -150.0, 1.0]]);
    curve(&mut s, "q3", &[[0.0, -157.0, -1.0], [0.0, -158.0, 0.0], [0.0, -159.0, 1.0]]);
    s.keep("c0", "Circle", &[], &[[0.0, -80.0, 0.0], [3.0, -80.0, 0.0]]);
    s.keep("c1", "Circle", &[], &[[0.0, -80.0, 10.0], [3.0, -80.0, 10.0]]);
    s.keep("tube", "Loft", &["c0", "c1"], &[]);
    s.keep("hc", "Circle", &[], &[[355.0, 5.0, 0.0], [356.0, 5.0, 0.0]]);
    s.keep("hb", "Box", &[], &[[350.0, 0.0, 0.0], [360.0, 10.0, 0.0], [360.0, 10.0, 10.0]]);
    s.keep("holed", "SolidSolidEditToolsHolesMakeHole", &["hc", "hb"], &[]);
    // ---- the menus ---------------------------------------------------------------------
    s.restore = true;
    if !cfg!(windows) {
        let host = s.c.addon_host().unwrap().clone();
        host.lock().unwrap().set_setting("lamynus_matrix", "text_font_other", "DejaVu Sans").unwrap();
    }
    let axis = [[-15.0, -20.0, 0.0], [-15.0, 20.0, 0.0]];
    let plan: Vec<(&str, &str, Vec<&str>, Vec<[f64; 3]>)> = vec![
        ("Surface", "SurfaceSweepSweep1Rail", vec!["ra", "p1"], vec![]),
        ("Surface", "SurfaceSweepSweep2Rails", vec!["ra", "rb", "p1"], vec![]),
        ("Surface", "SurfaceSweepProfileSweep", vec!["ra", "p1"], vec![]),
        ("Surface", "SurfacePlanarCurves", vec!["circ"], vec![]),
        ("Surface", "SurfacePlaneCornertoCorner", vec![], vec![[0.0, 60.0, 0.0], [10.0, 70.0, 0.0]]),
        ("Surface", "OthersSurfaceRebuild", vec!["net"], vec![]),
        ("Surface", "SurfaceBlendSurface", vec!["@flat:205,40,0", "@wall:205,35,10"], vec![]),
        ("Surface", "SurfaceVariableFilletBlendChamferVariableBlendSurfaces", vec!["@flat:205,40,0", "@wall:205,35,10"], vec![]),
        ("Surface", "SurfaceLoft", vec!["u0", "u1"], vec![]),
        ("Surface", "SurfaceCurveNetwork", vec!["u0", "u1", "v0", "v1"], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsShrinkTrimmedSurface", vec!["washer"], vec![]),
        ("Surface", "SurfacePatch", vec!["u0", "u1", "v0", "v1"], vec![]),
        ("Surface", "SurfaceEdgeCurves", vec!["u0", "u1", "v0", "v1"], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsUntrim", vec!["washer"], vec![]),
        ("Surface", "SurfaceGVDExtrudeAll", vec!["circ"], vec![]),
        ("Surface", "SurfaceRevolve", vec!["p1"], axis.to_vec()),
        ("Surface", "SurfaceRailRevolve", vec!["p1", "ra"], vec![[-30.0, -20.0, 0.0], [-30.0, 20.0, 0.0]]),
        ("Surface", "BuilderFourProfileSweep", vec!["rr", "q0", "q1", "q2", "q3"], vec![]),
        ("Surface", "SurfaceSweepSweepMultiRail", vec!["ra", "rb", "p1"], vec![]),
        ("Surface", "SurfaceTweenSurfaces", vec!["net", "wall"], vec![]),
        ("Surface", "SurfaceFilletSurfaces", vec!["@flat:205,33,0", "@wall:205,35,5"], vec![]),
        ("Surface", "SurfaceVariableFilletBlendChamferVariableFilletSurfaces", vec!["@flat:205,33,0", "@wall:205,35,5"], vec![]),
        ("Surface", "SurfaceChamferSurfaces", vec!["@flat:205,33,0", "@wall:205,35,5"], vec![]),
        ("Surface", "SurfaceVariableFilletBlendChamferVariableChamferSurfaces", vec!["@flat:205,33,0", "@wall:205,35,5"], vec![]),
        ("Surface", "SurfaceOffsetSurface", vec!["net"], vec![]),
        ("Surface", "SurfaceVariableOffsetSurface", vec!["net"], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsMerge", vec!["flat", "flat2"], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsMatch", vec!["@wall:205,35,10", "@flat:205,40,0"], vec![]),
        ("Surface", "SurfaceDrape", vec!["net"], vec![[95.0, -5.0, 0.0], [115.0, 15.0, 0.0]]),
        ("Surface", "SurfaceHeightfieldfromImage", vec![], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsSplitatIsocurve", vec!["net"], vec![[105.0, 5.0, 0.8]]),
        ("Surface", "SurfaceExtendSurface", vec!["@flat:205,40,0"], vec![[205.0, 45.0, 0.0]]),
        ("Surface", "SurfaceExtrudeCurveNormalToSurface", vec!["@u0:105,0,1", "@net:105,5,0.8"], vec![[105.0, 0.0, 3.0]]),
        ("Surface", "SurfaceUnrollDevelopableSrf", vec!["wall"], vec![]),
        ("Surface", "SurfaceSmash", vec!["net"], vec![]),
        ("Surface", "SurfaceSurfaceEditToolsSoftEdit", vec!["net"], vec![[105.0, 5.0, 0.8], [105.0, 5.0, 3.0]]),
        ("Surface", "SurfacePlaneCuttingPlane", vec!["box1"], vec![[295.0, 5.0, 0.0], [320.0, 5.0, 0.0]]),
        ("Surface", "SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam", vec!["@tube:0,-80,5"], vec![[3.0, -80.0, 5.0]]),
        ("Surface", "SurfaceSurfaceEditToolsSetSurfaceTangent", vec!["@net:105,5,0.8"], vec![[105.0, 0.0, 1.0], [105.0, 0.0, 1.0], [105.0, -3.0, 2.0]]),
        ("Surface", "SurfaceSurfaceEditToolsRefittoTolerance", vec!["net"], vec![]),
        ("Solid", "SolidUnion", vec!["box1", "box2"], vec![]),
        ("Solid", "SolidDifference", vec!["box1", "box2"], vec![]),
        ("Solid", "SolidIntersection", vec!["box1", "box2"], vec![]),
        ("Solid", "SolidBooleanTwoObjects", vec!["box1", "box2"], vec![]),
        ("Solid", "SolidCapPlanarHoles", vec!["wall"], vec![]),
        ("Solid", "SolidExtractSurface", vec!["box1"], vec![[305.0, 5.0, 10.0]]),
        ("Solid", "SolidFilletEdgeFilletEdge", vec!["box1"], vec![]),
        ("Solid", "SolidText", vec![], vec![[0.0, -60.0, 0.0]]),
        ("Solid", "SolidExtrudePlanarCurveStraight", vec!["circ"], vec![]),
        ("Solid", "SolidGVDAllExtrude", vec!["circ"], vec![]),
        ("Solid", "SolidPipe", vec!["ra"], vec![]),
        ("Solid", "SolidBoxCornertoCornerHeight", vec![], vec![[0.0, 100.0, 0.0], [5.0, 105.0, 0.0], [5.0, 105.0, 5.0]]),
        ("Solid", "SolidSphereCenterRadius", vec![], vec![[20.0, 100.0, 0.0], [23.0, 100.0, 0.0]]),
        ("Solid", "SolidEllipsoidFromCenter", vec![], vec![[40.0, 100.0, 0.0], [44.0, 100.0, 0.0], [40.0, 102.0, 0.0], [40.0, 100.0, 3.0]]),
        ("Solid", "SolidTorus", vec![], vec![[60.0, 100.0, 0.0], [65.0, 100.0, 0.0], [66.0, 100.0, 0.0]]),
        ("Solid", "SolidCylinder", vec![], vec![[80.0, 100.0, 0.0], [83.0, 100.0, 0.0], [80.0, 100.0, 6.0]]),
        ("Solid", "SolidTube", vec![], vec![[100.0, 100.0, 0.0], [104.0, 100.0, 0.0], [103.0, 100.0, 0.0], [100.0, 100.0, 6.0]]),
        ("Solid", "SolidPyramid", vec![], vec![[120.0, 100.0, 0.0], [124.0, 100.0, 0.0], [120.0, 100.0, 6.0]]),
        ("Solid", "SolidCone", vec![], vec![[140.0, 100.0, 0.0], [143.0, 100.0, 0.0], [140.0, 100.0, 6.0]]),
        ("Solid", "SolidTruncatedCone", vec![], vec![[160.0, 100.0, 0.0], [163.0, 100.0, 0.0], [160.0, 100.0, 6.0], [161.0, 100.0, 6.0]]),
        ("Solid", "SolidBoss", vec!["hole", "box1"], vec![]),
        ("Solid", "SolidRib", vec!["@high:205,35,10", "@flat:205,32,0"], vec![]),
        ("Solid", "SolidSlab", vec!["circ"], vec![[50.0, 56.0, 0.0], [50.0, 56.0, 2.0]]),
        ("Solid", "SolidSolidEditToolsHolesMakeHole", vec!["hole", "box1"], vec![]),
        ("Solid", "SolidSolidEditToolsHolesArrayHole", vec!["hole", "box1"], vec![[302.0, 2.0, 10.0], [304.0, 2.0, 10.0], [302.0, 4.0, 10.0]]),
        ("Solid", "SolidSolidEditToolsHolesArrayHolePolar", vec!["hole", "box1"], vec![[305.0, 5.0, 10.0]]),
        ("Solid", "SolidSolidEditToolsHolesMoveHole", vec!["@holed:355,5,10"], vec![[356.0, 5.0, 10.0], [355.0, 5.0, 10.0], [357.0, 6.0, 10.0]]),
        ("Solid", "SolidSolidEditToolsFacesMoveFace", vec!["box1"], vec![[305.0, 5.0, 10.0], [305.0, 5.0, 10.0], [305.0, 5.0, 12.0]]),
        ("Solid", "SolidShell", vec!["box1"], vec![]),
        ("Solid", "SolidPtOn", vec!["ball"], vec![]),
    ];
    let mut rows = vec!["| Menu | Lệnh | Kết quả | Mới | Đổi | Các bước |".to_string(), "|---|---|---|---|---|---|".to_string()];
    let mut bad = Vec::new();
    for (menu, cmd, sel, pts) in &plan {
        let (status, made, changed, trail) = s.run(cmd, sel, pts);
        let label = trail.first().cloned().unwrap_or_default();
        let ok = status.starts_with("done") && (made > 0 || changed > 0);
        if !ok {
            bad.push(format!("{cmd}: {status} | {}", trail.join(" → ")));
        }
        rows.push(format!(
            "| {menu} | {cmd} | {}{status} | {made} | {changed} | {} |",
            if ok { "✅ " } else { "⚠️ " },
            trail.join(" → ").replace('|', "/")
        ));
        let _ = label;
    }
    let table = rows.join("\n");
    if let Some(out) = std::env::var_os("LAMYNUS_SURVEY") {
        fs::write(PathBuf::from(out), &table).unwrap();
    }
    eprintln!("{} of {} commands need a look:\n{}", bad.len(), plan.len(), bad.join("\n"));
    // Left out on purpose: Shrink/Untrim need a trimmed surface (stored exactly only with the
    // B-Rep kernel), Heightfield an image file, and the typed 1 makes Shell and Tube too thin
    // here (checked with real sizes elsewhere).
    let expected = ["ShrinkTrimmedSurface", "Untrim", "HeightfieldfromImage", "SolidShell", "SolidTube"];
    let surprising: Vec<&String> = bad.iter().filter(|b| !expected.iter().any(|x| b.contains(x))).collect();
    assert!(surprising.is_empty(), "{surprising:#?}");
    fs::remove_dir_all(&tmp).unwrap();
}

/// LAMYNUS_SHOT_DIR=<dir> (and LAMYNUS_SHOT_LANG=vi): pictures of the Rebuild window with a polyline
/// selected, for a look against Rhino's (Point count (2) [10], Degree (1) [3] …).
#[test]
fn rebuild_window_picture() {
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let tmp = std::env::temp_dir().join(format!("lamynus-app-rebuild-shot-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("rebuild-shot")).unwrap();
    let lang = std::env::var("LAMYNUS_SHOT_LANG").unwrap_or_else(|_| "en".into());
    app.controller.attach_addons(host_lang(&tmp, &lang), &names);
    let size = [1400.0f32, 900.0];
    app.controller.submit("Polyline").unwrap();
    for p in [[-10.0, -10.0, 0.0], [-2.0, 8.0, 0.0], [6.0, -4.0, 0.0], [12.0, 10.0, 0.0]] {
        app.controller.session_point(p).unwrap();
    }
    app.controller.submit("").unwrap();
    let id = *app.controller.document().entities.keys().last().unwrap();
    app.controller.select_objects(&[id]).unwrap();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"text": "Rebuild"}, {"key": "Enter"}, {"wait": 2}]).as_array().unwrap()).unwrap();
    let out = Path::new(&dir).join(format!("rebuild-window-{lang}.png"));
    lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 40, &out).unwrap();
    eprintln!("screenshot: {} ({})", out.display(), app.controller.prompt_text());
}

#[test]
fn gem_cutter_reads_native_placed_pave_stones_without_moving_them_twice() {
    use lamynus_core::{gem::{GemCut, GemShape, GemSpec, gem_entity}, geometry::Transform};
    let tmp = std::env::temp_dir().join(format!("lamynus-pave-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut doc = Document::with_template_tolerance("Pave");
    let spec = GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Diamond, 1.55, 1.55, 0.95).unwrap();
    let mut gem = gem_entity("Round Diamond Cut", &spec, doc.current_layer).unwrap();
    gem.placement = Transform::translation([5., 0., 10.21]);
    let id = gem.id;
    doc.entities.insert(id, gem);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["gem_cutter"]), &names);
    c.select_objects(&[id]).unwrap();
    c.submit("gvAzureCutter").unwrap();
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 2);
    let tool = c.document().entities.values().find(|e| e.id != id).unwrap();
    let Geometry::Mesh(mesh) = &tool.geometry else { panic!("cutter mesh") };
    assert!(mesh.vertices.iter().all(|v| (v[0] - 5.).abs() < 1.5 && (v[2] - 10.21).abs() < 3.));
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
#[ignore = "requires locally installed Matrix 3DM catalogs and the native exchange worker"]
fn tools_local_libraries_stage_add_and_undo() {
    use lamynus_app::object_library::{self, LibraryItem};
    use lamynus_core::{model::Document, transaction::Cancellation};
    use sha2::{Digest, Sha256};
    let exe = repo()
        .join("build/native-exchange/Release/lamynus-exchange-native.exe")
        .canonicalize()
        .unwrap();
    let digest: [u8; 32] = Sha256::digest(fs::read(&exe).unwrap()).into();
    let exchange = lamynus_app::three_dm_host::ThreeDmHost::admit(&exe, digest).unwrap();
    let root = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library");
    for (cmd, dir) in [
        ("BuilderBermarkLibrary", r"Bermark\Engagement"),
        ("BuilderStullerFindingsLibrary", r"StullerFindings\Bezels"),
    ] {
        let tmp = std::env::temp_dir().join(format!("lamynus-tools-browser-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(
            Document::with_template_tolerance("library"),
            lamynus_app::document_limits(),
        )
        .unwrap();
        c.attach_addons(host(&tmp), &[]);
        c.run_addon_command(cmd).unwrap();
        let mut item = object_library::list(&root.join(dir), c.coordinator().limits())
            .unwrap()
            .into_iter()
            .find(|i| matches!(i, LibraryItem::Object { .. }))
            .unwrap();
        let before = c.document().entities.len();
        eprintln!(
            "checking {cmd} with {} bytes",
            c.coordinator().limits().max_bytes
        );
        if cmd=="BuilderStullerFindingsLibrary" {
            // The installed bezels contain retained-only records. A refusal
            // must not insert a procedural substitute. Then exercise the
            // folder override with a supported local file in the same panel.
            let result=object_library::stage_object(&item,&exchange,c.coordinator(),c.document().id,&Cancellation::default());
            if matches!(result,Err(lamynus_core::Error::Missing("object library geometry"))) {
                assert_eq!(c.document().entities.len(),before);
                assert_eq!(c.coordinator().undo_len(),0);
                eprintln!("Stuller model retained-only, testing alternate local folder");
                item=object_library::list(&root.join("LinksEtc"),c.coordinator().limits()).unwrap()
                    .into_iter().find(|i|i.name()=="Box Link").unwrap();
            } else {
                result.unwrap();
            }
        }
        let preview = object_library::stage_object(
            &item,
            &exchange,
            c.coordinator(),
            c.document().id,
            &Cancellation::default(),
        )
        .unwrap()
        .into_catalog_preview(c.coordinator())
        .unwrap();
        let count = preview.staged.roots().len();
        assert!(count > 0);
        assert_eq!(c.document().entities.len(), before);
        c.insert_tool_library_preview(&item, preview).unwrap();
        assert_eq!(c.document().entities.len(), before + count);
        c.undo().unwrap();
        assert_eq!(c.document().entities.len(), before);
        drop(c);
        fs::remove_dir_all(tmp).unwrap();
    }
}

#[test]
fn tools_mesh_mapper_preserves_input_and_guide_order_via_menu_and_cmd() {
    check_tools_mapper(host);
}

#[test]
#[ignore = "requires LAMYNUS_TEST_MATRIX_DLL"]
fn tools_mesh_mapper_native_package() {
    check_tools_mapper(native_matrix_host);
}

fn check_tools_mapper(install:fn(&std::path::Path)->Arc<Mutex<Host>>) {
    use lamynus_core::{
        budget::Limits,
        geometry::{Curve, Geometry, Mesh},
        model::{Document, Entity},
    };
    let tmp = std::env::temp_dir().join(format!("lamynus-map-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("Mesh Mapper");
    let mesh = Entity::new(
        "source",
        Geometry::Mesh(Mesh {
            vertices: vec![[0.; 3], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
            faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
        None,
    );
    let line = |y| {
        Entity::new(
            "guide",
            Geometry::Curve(Curve::Line {
                start: [0., y, 0.],
                end: [8., y, 0.],
                domain: [0., 1.],
            }),
            None,
        )
    };
    let top = line(4.);
    let bottom = line(0.);
    let ids = [mesh.id, top.id, bottom.id];
    for entity in [bottom, mesh, top] {
        doc.entities.insert(entity.id, entity);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.attach_addons(install(&tmp), &[]);
    for by_name in [false, true] {
        c.select_objects(&ids).unwrap();
        if by_name {
            c.submit("MeshMapper").unwrap();
        } else {
            c.run_addon_command("BuilderMesh").unwrap();
        }
        assert_eq!(c.document().entities.len(), 3);
        c.submit("").unwrap();
        let entities = &c.document().entities;
        assert_eq!(entities.len(), 4);
        let result = entities.values().find(|e| !ids.contains(&e.id)).unwrap();
        let Geometry::Mesh(mapped) = &result.geometry else {
            panic!("mapped mesh required")
        };
        for (axis, want) in [8., 4., 1.].into_iter().enumerate() {
            let max = mapped
                .vertices
                .iter()
                .map(|p| p[axis])
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((max - want).abs() < 1e-7);
        }
        c.undo().unwrap();
        assert_eq!(c.document().entities.len(), 3);
    }
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_input_smart_blend_two_end_clicks_preserve_direction_on_reopen() {
    use lamynus_core::{model::{Entity,Extension},request::Value};
    let tmp=std::env::temp_dir().join(format!("lamynus-smart-picks-{}",uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc=Document::with_template_tolerance("picked ends");
    let ids=[0.,8.].map(|x| {
        let mut handle=Entity::new("handle",Geometry::Curve(Curve::Line{
            start:[x-1.,x,0.],end:[x+1.,x,0.],domain:[0.,1.]}),None);
        handle.extensions.insert("lamynus.smart_target".into(),
            Extension::new(1,serde_json::json!({"role":"handle"}).to_string()).unwrap());
        let id=handle.id;
        doc.entities.insert(id,handle);
        id
    });
    let mut c=Controller::new(doc,Limits::default()).unwrap();
    c.attach_addons(host(&tmp),&[]);
    c.set_history_record(true).unwrap();
    c.run_addon_command("gvSmartTargetAdd").unwrap();
    c.note_session_pick(Some([-1.,0.,0.]));
    c.select_objects(&ids[..1]).unwrap();
    c.refresh_addon_session();
    c.session_point([0.,2.,0.]).unwrap();
    assert_eq!(c.document().entities.len(),3);
    c.undo().unwrap();
    c.select_objects(&[]).unwrap();
    c.run_addon_command("gvSmartBlend").unwrap();
    for (i,hit) in [[-1.,0.,0.],[9.,8.,0.]].into_iter().enumerate() {
        assert_eq!(c.document().entities.len(),2);
        c.note_session_pick(Some(hit));
        c.select_objects(&ids[..=i]).unwrap();
        c.refresh_addon_session();
    }
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities.len(),3);
    let recipe=c.document().history.recipes.values().next().unwrap();
    let (history,id)=(recipe.id,recipe.outputs[0]);
    let check=|c:&Controller| {
        let Geometry::Curve(Curve::Nurbs(n))=&c.document().entities[&id].geometry else {panic!()};
        assert!(n.poles[1][0]<0. && n.poles[2][0]>8.,"{:?}",n.poles);
    };
    check(&c);
    let path=tmp.join("ends.lamx");
    c.save_archive_for_batch(&path).unwrap();
    let mut reopened=Controller::open_archive_for_batch(&path,Limits::default()).unwrap();
    reopened.set_history_parameter(history,"bulge",Value::ratio(1.5).unwrap()).unwrap();
    reopened.recompute_history(history).unwrap();
    check(&reopened);
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(),2);
    drop(reopened);
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tools_smart_blend_history_uses_tagged_lines_and_survives_reopen() {
    use lamynus_core::{
        budget::Limits,
        geometry::{Curve, Geometry},
        model::{Document, Entity, Extension},
    };
    let tmp = std::env::temp_dir().join(format!("lamynus-blend-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let mut doc = Document::with_template_tolerance("Smart Blend");
    let line = |start, end| {
        Entity::new(
            "line",
            Geometry::Curve(Curve::Line {
                start,
                end,
                domain: [0., 1.],
            }),
            None,
        )
    };
    let mut a = line([-1., 0., 0.], [1., 0., 0.]);
    let mut b = line([6., 3., 0.], [6., 5., 0.]);
    let other = line([4., 2., 0.], [4., 3., 0.]);
    for entity in [&mut a, &mut b] {
        entity.extensions.insert(
            "lamynus.smart_target".into(),
            Extension::new(1, serde_json::json!({"role":"handle"}).to_string()).unwrap(),
        );
    }
    let ids = [a.id, other.id, b.id];
    for entity in [a, other, b] {
        doc.entities.insert(entity.id, entity);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &[]);
    c.run_addon_command("gvSmartMSR").unwrap();
    c.select_objects(&ids).unwrap();
    assert_eq!(c.selected_ordered(),vec![ids[0],ids[2]]);
    c.run_addon_command("gvSmartMSR").unwrap();
    assert!(c.addon_session().is_none());
    c.submit("gvSmartMSR").unwrap();
    assert_eq!(c.addon_session().unwrap().code,"gvSmartMSR");
    c.submit("SmartMSR").unwrap();
    assert!(c.addon_session().is_none());
    assert_eq!(c.coordinator().undo_len(),0);
    c.set_history_record(true).unwrap();
    c.select_objects(&ids).unwrap();
    c.run_addon_command("gvSmartBlend").unwrap();
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 4);
    let recipe = c.document().history.recipes.values().next().unwrap();
    assert_eq!(recipe.command, "SmartBlend");
    assert_eq!(recipe.inputs.len(), 2);
    let id = recipe.outputs[0];
    let history = recipe.id;
    let path = tmp.join("blend.lamx");
    c.save_archive_for_batch(&path).unwrap();
    let mut c = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
    let before = c.document().entities[&id].geometry.clone();
    c.set_history_parameter(
        history,
        "bulge",
        lamynus_core::request::Value::ratio(1.5).unwrap(),
    )
    .unwrap();
    c.recompute_history(history).unwrap();
    assert_ne!(before, c.document().entities[&id].geometry);
    let blended = c.document().entities[&id].geometry.clone();
    let mut app = lamynus_app::ui::MatrixApp::new(c.document().clone()).unwrap();
    let controller = &mut app.controller;
    controller.set_history_update(true).unwrap();
    controller.select_objects(&[ids[2]]).unwrap();
    controller.top11_invoke(lamynus_core::top11::Top11Action::Move).unwrap();
    controller.accept_world_point([0., 0., 0.]).unwrap();
    controller.accept_world_point([1., 0., 0.5]).unwrap();
    assert!(controller.join_history_worker_pending());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while controller.join_history_worker_pending() {
        if let Some(result) = controller.poll_join_history_worker() {
            result.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let Geometry::Curve(curve) = &controller.document().entities[&id].geometry else {
        panic!("expected the same Smart Blend curve");
    };
    let ends = lamynus_core::curve_ops::curve_endpoints(curve, &Limits::default()).unwrap();
    assert!(ends.contains(&[0., 0., 0.]) && ends.contains(&[7., 4., 0.5]));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&id].geometry, blended);
    drop(app);
    drop(c);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn tsclay_menu_icons_reach_the_renamed_commands() {
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-icons-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay icons"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut ok = 0;
    let mut missing = Vec::new();
    for code in catalog.codes.iter().filter(|c| c.starts_with("Clayoo")) {
        match c.icon_target(code, None) {
            Some(t) if t.addon && t.command.starts_with("TSClay") => {
                assert!(t.enabled, "{code}");
                ok += 1;
            }
            other => missing.push(format!("{code}: {:?}", other.map(|t| t.command))),
        }
    }
    println!("resolved {ok}; not add-on: {missing:?}");
    assert!(ok >= 58, "{ok} {missing:?}");
    assert_eq!(c.addon_code("TSClayEditPoints").as_deref(), Some("TSClayEditItem"));
    assert_eq!(c.addon_code("ClayooEditShell").as_deref(), Some("TSClayThicken"));
    assert_eq!(c.addon_code("ClayooEditItem").as_deref(), Some("TSClayEditItem"));
    c.dispatch("ClayooPrimitivesBox", InvocationOrigin::Menu).unwrap();
    let s = c.addon_session().expect("TSClay Box session");
    assert_eq!(s.code, "TSClayBox");
}

#[test]
fn addon_commands_are_offered_by_their_typed_names() {
    let tmp = std::env::temp_dir().join(format!("lamynus-typeable-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::new("typeable"), Limits::default()).unwrap();
    assert!(c.addon_typeable_names().is_empty());
    c.attach_addons(host(&tmp), &names);
    let typeable = c.addon_typeable_names();
    // Aliases and new command codes are offered; Lamynus's menu codes (icon keys) are not.
    assert!(typeable.iter().any(|n| n == "Polyline"), "{typeable:?}");
    assert!(!typeable.iter().any(|n| n == "CurvePolylinePolyline"), "{typeable:?}");
    let catalog = lamynus_app::addons::catalog().unwrap();
    assert!(typeable.iter().all(|n| !catalog.codes.contains(n)));
    // Every offered name runs its command.
    for n in typeable {
        assert!(c.addon_code(n).is_some(), "{n}");
    }
    fs::remove_dir_all(&tmp).ok();
}

/// TSClay Hub through Lamynus's controller: typing it opens its BUILDERS panel, the Tool picked in
/// the panel runs at once, and a cage comes out.
#[test]
fn tsclay_hub_is_its_own_command() {
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-hub-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay hub"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    // TSClayHub is its own command (Clayoo's Clay Edit): it asks the window for the Hub
    // panel at once, with nothing selected, and builds nothing.
    for name in ["TSClayHub", "tsHub", "TSClay"] {
        c.submit(name).unwrap();
        assert!(c.addon_session().is_none() && !c.is_running(), "{name}: no tool runs");
        assert!(c.take_clay_hub_request(), "{name}: the Hub panel opens");
        assert!(!c.take_clay_hub_request());
    }
    assert!(c.document().entities.is_empty(), "nothing is built");
    fs::remove_dir_all(&tmp).ok();
}

/// Picture of the TSClay hub's panel (LAMYNUS_SHOT_DIR=<dir>), in Vietnamese.
#[test]
fn tsclay_hub_panel_picture() {
    use lamynus_addons::settings::SettingValue as V;
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let tmp = std::env::temp_dir().join(format!("lamynus-hub-shot-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("hub")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let size = [1400.0f32, 900.0];
    app.focus_command_editor();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "TSClayHub"}), serde_json::json!({"key": "Enter"})]).unwrap();
    app.controller.set_builder_value("hub_tool", V::Str("sphere".into())).unwrap();
    app.controller.refresh_builder_preview();
    app.controller.submit("").unwrap();
    app.controller.zoom_extents(1.5).unwrap();
    app.focus_command_editor();
    let r = lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "TSClayHub"}), serde_json::json!({"key": "Enter"})]).unwrap();
    eprintln!("prompt: {} builder: {}", r["steps"][2]["prompt"], app.controller.addon_builder().is_some());
    let out = Path::new(&dir).join("tsclay-hub.png");
    lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 60, &out).unwrap();
    eprintln!("history:\n{}", app.transcript.history());
    fs::remove_dir_all(&tmp).ok();
}

/// Matrix 9 Clayoo primitives and the SubD HUD: the panel opens with the command (sizes and
/// segments), Enter adds the cage, selecting it shows the HUD, hot key D picks faces.
#[test]
fn tsclay_primitive_panel_and_hud() {
    use lamynus_addons::settings::SettingValue as V;
    let tmp = std::env::temp_dir().join(format!("lamynus-prim-shot-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("prims")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let size = [1400.0f32, 900.0];
    // TSClayHub opens the Hub panel at once, nothing selected or built.
    app.focus_command_editor();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "TSClayHub"}), serde_json::json!({"key": "Enter"}), serde_json::json!({"wait": 1})]).unwrap();
    let bar = app.clay_toolbar();
    assert!(bar.open && bar.hub_on, "the Hub panel shows with the command: {bar:?}");
    assert!(app.controller.document().entities.is_empty() && app.controller.addon_session().is_none());
    for view in app.controller.workspace.views.values_mut() {
        view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
    }
    let dir = std::env::var_os("LAMYNUS_SHOT_DIR");
    let shot = |app: &mut lamynus_app::ui::MatrixApp, name: &str| {
        if let Some(d) = &dir {
            lamynus_app::ui_replay::screenshot(app, size, 1.0, 30, &Path::new(d).join(name)).unwrap();
        }
    };
    for (code, set) in [
        ("TSClayBox", vec![("cbx_seg_x", V::Int(3)), ("cbx_seg_y", V::Int(3)), ("cbx_seg_z", V::Int(2))]),
        ("TSClayCylinder", vec![("ccy_sides", V::Int(12)), ("ccy_seg_z", V::Int(3))]),
    ] {
        app.focus_command_editor();
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": code}), serde_json::json!({"key": "Enter"})]).unwrap();
        let b = app.controller.addon_builder().expect("the panel opens with the command");
        assert_eq!(b.code, code);
        for (k, v) in set {
            app.controller.set_builder_value(k, v).unwrap();
        }
        app.controller.refresh_builder_preview();
        app.controller.refresh_addon_session();
        let _ = app.controller.zoom_extents(1.6);
        shot(&mut app, &format!("{code}-panel.png"));
        let before = app.controller.document().entities.len();
        app.controller.accept_addon_builder().unwrap();
        assert_eq!(app.controller.document().entities.len(), before + 1, "{code}");
    }
    let ids: Vec<_> = app.controller.document().entities.keys().copied().collect();
    for id in &ids {
        let e = &app.controller.document().entities[id];
        assert!(lamynus_core::model::is_tspline_box_cage(e), "a TSClay cage, not a triangle mesh");
        let Geometry::Mesh(m) = &e.geometry else { panic!() };
        assert!(m.faces.iter().all(|f| f.len() == 4), "quads only");
    }
    // The box (42 cage faces) first: map order is random and the click below is sized to it.
    let mut ids = ids;
    ids.sort_by_key(|id| match &app.controller.document().entities[id].geometry {
        Geometry::Mesh(m) => (m.faces.len() != 42) as u8,
        _ => 1,
    });
    app.controller.select_objects(&ids[..1]).unwrap();
    let _ = app.controller.zoom_extents(1.4);
    shot(&mut app, "tsclay-hud.png");
    app.set_clay_hotkeys(true);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"key": "D"})]).unwrap();
    // Faces mode with nothing picked yet: the gumball stays on the whole cage.
    assert!(app.controller.gumball_pivot().is_some(), "the gumball shows on the cage");
    shot(&mut app, "tsclay-hud-faces.png");
    // Face mode, one gumball at a time (Move first).
    assert_eq!(app.controller.cage_pick_kind(), Some(lamynus_scene::scene::PickKind::Face));
    // The Hub panel docks under the views.
    app.set_clay_toolbar(true, true, lamynus_app::ui::clay_toolbar::ClayDock::Bottom);
    shot(&mut app, "tsclay-toolbar-bottom.png");
    app.set_clay_toolbar(true, true, lamynus_app::ui::clay_toolbar::ClayDock::Left);
    shot(&mut app, "tsclay-toolbar-left.png");
    app.set_clay_toolbar(true, true, lamynus_app::ui::clay_toolbar::ClayDock::Floating);
    // A click on the cage picks the face under it and the gumball moves to that face.
    // Top view, between the X arrow and the plane disc: the gumball has no handle there.
    let active = lamynus_scene::workspace::ViewId::LookingDown;
    app.controller.workspace.active = active;
    let _ = app.controller.zoom_extents(1.4);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"wait": 2})]).unwrap();
    let c = app.view_rects[&active].center();
    let whole = app.controller.gumball_pivot().unwrap().origin;
    lamynus_app::ui_replay::release_offscreen_gpu(&mut app);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"click": [c.x + 35.0, c.y + 35.0]}), serde_json::json!({"wait": 2})]).unwrap();
    assert!(!app.controller.subselection().is_empty(), "a face is picked");
    let part = app.controller.gumball_pivot().unwrap().origin;
    assert!(whole != part, "the gumball moved to the face: {whole:?} {part:?}");
    shot(&mut app, "tsclay-face-picked.png");
    // Hub off: the cage is an ordinary object again; on: back in face mode, picks still work.
    app.set_clay_toolbar(true, false, lamynus_app::ui::clay_toolbar::ClayDock::Floating);
    app.controller.clear_cage_manipulator();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"wait": 1})]).unwrap();
    assert_eq!(app.controller.cage_pick_kind(), None, "Hub off");
    app.set_clay_toolbar(true, true, lamynus_app::ui::clay_toolbar::ClayDock::Floating);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"wait": 1})]).unwrap();
    assert_eq!(app.controller.cage_pick_kind(), Some(lamynus_scene::scene::PickKind::Face), "Hub on again");
    app.controller.clear_subselection();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"click": [c.x + 35.0, c.y + 35.0]}), serde_json::json!({"wait": 2})]).unwrap();
    assert!(!app.controller.subselection().is_empty(), "a face is picked after the Hub came back");
    // Point mode (A): every cage point shows; a click near one picks it.
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"key": "A"}), serde_json::json!({"wait": 1})]).unwrap();
    assert_eq!(app.controller.cage_pick_kind(), Some(lamynus_scene::scene::PickKind::Vertex));
    let points = app.controller.cage_hub_points(false);
    assert_eq!(points.len(), 1);
    let r = app.view_rects[&active];
    let vp = lamynus_scene::camera::Viewport { origin: [r.min.x as f64, r.min.y as f64], size: [r.width() as f64, r.height() as f64] };
    let cam = app.controller.workspace.views[&active].camera.clone();
    let top = points[0].1.iter().copied().max_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
    let q = cam.project(top, vp).unwrap().unwrap();
    app.controller.clear_subselection();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"click": [q.screen[0] as f32 + 2.0, q.screen[1] as f32 + 1.0]}), serde_json::json!({"wait": 1})]).unwrap();
    assert!(app.controller.subselection().iter().any(|p| matches!(p.subset, lamynus_scene::scene::Subelement::MeshVertex(_))), "a point is picked: {:?}", app.controller.subselection());
    // E: the rotate gumball alone.
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"key": "E"}), serde_json::json!({"wait": 1})]).unwrap();
    assert_eq!(app.gumball_mode(), lamynus_scene::gumball_view::Mode::Rotate, "{:?} {:?} {:?}", app.clay_toolbar(), app.controller.subselection().len(), app.transcript.draft());
    // Live drag: the picked face pulled out, the surface follows before the release.
    app.controller.preview_gumball(lamynus_core::geometry::Transform::translation([0., 0., 4.])).unwrap();
    assert!(!app.controller.cage_preview_tris().is_empty());
    assert!(app.controller.display_hidden_sources().is_some());
    app.controller.clear_gumball_preview();
    assert!(app.controller.display_hidden_sources().is_none());
    // Shape axes: the box is 3 × 3 × 2 segments of a cube; the cylinder is taller than wide.
    app.controller.clear_subselection();
    app.controller.select_objects(&ids[1..2]).unwrap();
    app.controller.set_gumball_alignment(lamynus_app::session::GumballAlignment::Shape);
    let f = app.controller.gumball_pivot().unwrap();
    assert!(f.x.iter().chain(&f.y).chain(&f.z).all(|v| v.is_finite()));
    // Custom axes picked with two clicks: X towards +Y, Y towards +X, Z follows (−Z).
    app.controller.submit("TSClayGumballAxis").unwrap();
    let o = f.origin;
    app.controller.session_point([o[0], o[1] + 5.0, o[2]]).unwrap();
    app.controller.session_point([o[0] + 5.0, o[1], o[2]]).unwrap();
    assert!(!app.controller.is_running());
    assert_eq!(app.controller.gumball_alignment(), lamynus_app::session::GumballAlignment::Custom);
    let g = app.controller.gumball_pivot().unwrap();
    assert!((g.x[1] - 1.0).abs() < 1e-9 && (g.y[0] - 1.0).abs() < 1e-9 && (g.z[2] + 1.0).abs() < 1e-9, "{g:?}");
    fs::remove_dir_all(&tmp).ok();
}

/// TSClay primitive handles in the view: the red X arrow drags Size X, the yellow disc drags
/// the position on the CPlane, a double-click on an arrow puts its option on the command line.
#[test]
fn tsclay_primitive_view_handles() {
    use lamynus_addons::settings::SettingValue as V;
    let tmp = std::env::temp_dir().join(format!("lamynus-clay-handles-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("clay handles")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let size = [1400.0f32, 900.0];
    app.focus_command_editor();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "TSClayBox"}), serde_json::json!({"key": "Enter"})]).unwrap();
    let view = lamynus_scene::workspace::ViewId::Perspective;
    app.controller.workspace.active = view;
    let _ = app.controller.zoom_extents(3.0);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"wait": 3})]).unwrap();
    let screen = |app: &lamynus_app::ui::MatrixApp, p: [f64; 3]| {
        let r = app.view_rects[&view];
        let vp = lamynus_scene::camera::Viewport { origin: [r.min.x as f64, r.min.y as f64], size: [r.width() as f64, r.height() as f64] };
        let q = app.controller.workspace.views[&view].camera.project(p, vp).unwrap().unwrap();
        [q.screen[0] as f32, q.screen[1] as f32]
    };
    let (at, _, handles) = app.clay_primitive_handles().expect("box handles");
    assert_eq!(handles.iter().map(|h| h.key.as_str()).collect::<Vec<_>>(), ["cbx_size_x", "cbx_size_y", "cbx_size_z"]);
    let x = handles[0].clone();
    let base = screen(&app, x.anchor);
    let ahead = screen(&app, [x.anchor[0] + 1.0, x.anchor[1], x.anchor[2]]);
    let (dx, dy) = (ahead[0] - base[0], ahead[1] - base[1]);
    let len = (dx * dx + dy * dy).sqrt();
    let u = [dx / len, dy / len];
    let grab = [base[0] + u[0] * 25.0, base[1] + u[1] * 25.0];
    let to = [grab[0] + u[0] * 60.0, grab[1] + u[1] * 60.0];
    if let Some(d) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 20, &Path::new(&d).join("tsclay-box-handles.png")).unwrap();
        lamynus_app::ui_replay::release_offscreen_gpu(&mut app);
    }
    let before = app.controller.addon_builder().unwrap().values["cbx_size_x"].clone();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"drag": {"from": grab, "to": to, "steps": 8}}), serde_json::json!({"wait": 2})]).unwrap();
    let after = app.controller.addon_builder().unwrap().values["cbx_size_x"].clone();
    let (V::Float(a), V::Float(b)) = (before, after) else { panic!() };
    // 60 px along the arrow is 60 / len mm on one side, twice that on the size.
    let expected = a + 2.0 * 60.0 / len as f64;
    assert!((b - expected).abs() < 0.15 * (expected - a).abs().max(1.0), "size x {a} -> {b}, expected about {expected}");
    // The yellow disc moves the box on the CPlane.
    let c = screen(&app, at);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"drag": {"from": c, "to": [c[0] + 50.0, c[1] + 10.0], "steps": 6}}), serde_json::json!({"wait": 2})]).unwrap();
    let (moved, _, _) = app.clay_primitive_handles().unwrap();
    assert!((moved[0] - at[0]).abs() + (moved[1] - at[1]).abs() > 0.5 && moved[2].abs() < 1e-6, "{at:?} -> {moved:?}");
    // Double-click on the X arrow: type the exact value.
    let (_, _, handles) = app.clay_primitive_handles().unwrap();
    let base = screen(&app, handles[0].anchor);
    let ahead = screen(&app, [handles[0].anchor[0] + 1.0, handles[0].anchor[1], handles[0].anchor[2]]);
    let (dx, dy) = (ahead[0] - base[0], ahead[1] - base[1]);
    let len = (dx * dx + dy * dy).sqrt();
    let on = [base[0] + dx / len * 20.0, base[1] + dy / len * 20.0];
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"click": on}), serde_json::json!({"click": on})]).unwrap();
    let option = app.controller.addon_builder().unwrap().specs.iter().find(|s| s.key == "cbx_size_x").unwrap().option.clone();
    assert!(app.transcript.draft().starts_with(&format!("{option}=")), "{:?}", app.transcript.draft());
    fs::remove_dir_all(&tmp).ok();
}

/// Live part drag on a smooth TSClay box: the top face pulled up, the smooth surface and the
/// whole cage follow before the mouse is released (the stored object is left out meanwhile).
#[test]
fn tsclay_live_drag_picture() {
    use lamynus_addons::settings::SettingValue as V;
    let tmp = std::env::temp_dir().join(format!("lamynus-live-drag-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("live drag")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let size = [1400.0f32, 900.0];
    for view in app.controller.workspace.views.values_mut() {
        view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
    }
    app.focus_command_editor();
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": "TSClayBox"}), serde_json::json!({"key": "Enter"})]).unwrap();
    for (k, v) in [("cbx_seg_x", V::Int(3)), ("cbx_seg_y", V::Int(3)), ("cbx_seg_z", V::Int(2))] {
        app.controller.set_builder_value(k, v).unwrap();
    }
    app.controller.refresh_builder_preview();
    app.controller.refresh_addon_session();
    app.controller.accept_addon_builder().unwrap();
    let id = *app.controller.document().entities.keys().next().unwrap();
    let Geometry::Mesh(m) = app.controller.document().entities[&id].geometry.clone() else { panic!() };
    // The face whose corners sit highest: the middle of the top.
    let top = (0..m.faces.len()).max_by(|&a, &b| {
        let z = |f: usize| m.faces[f].iter().map(|&v| m.vertices[v as usize][2]).sum::<f64>()
            - m.faces[f].iter().map(|&v| m.vertices[v as usize][0].abs() + m.vertices[v as usize][1].abs()).sum::<f64>() * 1e-3;
        z(a).total_cmp(&z(b))
    }).unwrap() as u32;
    app.controller.select_objects(&[id]).unwrap();
    app.controller.submit("-_tsManip _Enabled=_On _Manipulator=_Translate _SelectionMode=_Face _Enter").unwrap();
    app.controller.select_subobject(id, lamynus_scene::scene::Subelement::MeshFace(top)).unwrap();
    app.controller.preview_gumball(lamynus_core::geometry::Transform::translation([0., 0., 5.])).unwrap();
    let tris = app.controller.cage_preview_tris();
    assert!(tris.len() > 4 * m.faces.len(), "a smooth surface, not the box faces: {}", tris.len());
    let zmax = tris.iter().flatten().map(|p| p[2]).fold(f64::MIN, f64::max);
    assert!(zmax > 6.0, "the surface rises with the face: {zmax}");
    app.controller.workspace.active = lamynus_scene::workspace::ViewId::Perspective;
    let _ = app.controller.zoom_extents(1.8);
    if let Some(d) = std::env::var_os("LAMYNUS_SHOT_DIR") {
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 30, &Path::new(&d).join("tsclay-live-drag.png")).unwrap();
    }
    fs::remove_dir_all(&tmp).ok();
}

/// Picture of TSClay cages as Lamynus shows them: the smooth surface with the cage wire over it.
#[test]
fn tsclay_smooth_cage_picture() {
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let tmp = std::env::temp_dir().join(format!("lamynus-cage-shot-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("cages")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let c = &mut app.controller;
    c.submit("TSClaySphere").unwrap();
    c.set_builder_value("csp_radius", lamynus_addons::settings::SettingValue::Float(4.0)).unwrap();
    c.submit("").unwrap();
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 8.0), ("cbx_size_y", 8.0), ("cbx_size_z", 8.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([12.0, 0.0, -4.0]).unwrap();
    c.submit("").unwrap();
    for (id, e) in c.document().entities.clone() {
        let payload = &e.extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).expect("a cage").payload;
        eprintln!("{id:?}: {payload}");
        if serde_json::from_str::<serde_json::Value>(payload).unwrap()["smooth"].as_bool() != Some(true) {
            c.select_objects(&[id]).unwrap();
            c.submit("TSClaySmoothToggle").unwrap();
        }
    }
    c.select_objects(&[]).unwrap();
    for o in &c.scene().unwrap().objects {
        if let lamynus_scene::scene::RenderBuffers::Mesh { vertices, triangles, edges } = o.buffers.as_ref() {
            eprintln!("shown {:?}: {} points {} triangles {} edges; {}", o.root, vertices.len(), triangles.len(), edges.len(),
                c.document().entities[&o.root].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap().payload);
        }
    }
    c.zoom_extents(1.3).unwrap();
    for view in c.workspace.views.values_mut() {
        view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
    }
    let out = Path::new(&dir).join("tsclay-smooth-cage.png");
    lamynus_app::ui_replay::screenshot(&mut app, [1400.0, 900.0], 1.0, 60, &out).unwrap();
    fs::remove_dir_all(&tmp).ok();
}

/// A TSClay cage made through Lamynus: stored as Lamynus's own T-Spline cage (quads, no diagonals),
/// its creases saved with it, and Lamynus's T-Splines manipulator takes it.
#[test]
fn tsclay_cage_is_an_lamynus_tspline_cage_the_manipulator_takes() {
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-cage-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay cage"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let (id, entity) = c.document().entities.iter().next().map(|(i, e)| (*i, e.clone())).expect("a cage");
    assert!(lamynus_core::model::is_tspline_box_cage(&entity), "{:?}", entity.extensions.keys().collect::<Vec<_>>());
    let Geometry::Mesh(mesh) = &entity.geometry else { panic!() };
    assert_eq!(mesh.faces.len(), 24);
    assert!(mesh.faces.iter().all(|f| f.len() == 4), "quads, no triangle pairs");
    // Lamynus shades the smooth surface and draws the cage over it.
    let smooth_of = |c: &Controller| -> bool {
        let payload = &c.document().entities[&id].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap().payload;
        serde_json::from_str::<serde_json::Value>(payload).unwrap()["smooth"].as_bool() == Some(true)
    };
    let shown = |c: &Controller| -> (usize, usize, usize, u32) {
        let object = c.scene().unwrap().objects.iter().find(|o| o.root == id).expect("cage in scene");
        let lamynus_scene::scene::RenderBuffers::Mesh { vertices, triangles, edges } = object.buffers.as_ref() else { panic!() };
        let max_face = triangles.iter().map(|(_, f)| *f).max().unwrap();
        (vertices.len(), triangles.len(), edges.len(), max_face)
    };
    if !smooth_of(&c) {
        c.select_objects(&[id]).unwrap();
        c.submit("TSClaySmoothToggle").unwrap();
    }
    assert!(smooth_of(&c), "the box cage is shown smooth: {} / {:?}", c.document().entities[&id].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap().payload, c.prompt());
    let (nv, nt, ne, max_face) = shown(&c);
    assert!(nv > mesh.vertices.len(), "smooth points follow the cage points: {nv}");
    assert_eq!(nt, 24 * 16 * 2, "two Catmull–Clark steps, two triangles a quad");
    assert_eq!(ne, 24 * 4, "the wire is the cage's own quad edges");
    assert!(max_face < 24, "each smooth triangle picks its cage face");
    // Point picking takes cage points only, never the smooth surface's display points.
    {
        use lamynus_scene::{camera::{Camera, Viewport}, scene::{PickIntent, PickKind, Subelement}};
        let camera = Camera::orthographic([2., 2., 100.], [2., 2., 0.], [0., 1., 0.], 10.).unwrap();
        let viewport = Viewport { origin: [0.; 2], size: [800., 600.] };
        let object = c.scene().unwrap().objects.iter().find(|o| o.root == id).unwrap();
        let lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } = object.buffers.as_ref() else { panic!() };
        let n = mesh.vertices.len();
        let mut cage_hits = 0;
        for (i, p) in vertices.iter().enumerate() {
            let at = object.transform.point(*p).unwrap();
            let Some(screen) = camera.project(at, viewport).unwrap() else { continue };
            let hit = c.scene().unwrap().pick_kind(screen.screen, &camera, viewport, 2.0, PickIntent::Select, PickKind::Vertex).unwrap();
            if let Some(h) = hit {
                let Subelement::MeshVertex(v) = h.subset else { panic!("{:?}", h.subset) };
                assert!((v as usize) < n, "picked display point {v} (of {n} cage points)");
                if i < n { cage_hits += 1; }
            }
        }
        assert!(cage_hits > 0, "cage points are picked");
    }
    // Crease an edge: the crease is saved in the object's cage record.
    c.select_objects(&[id]).unwrap();
    c.submit("TSClayCrease").unwrap();
    c.session_point([0.0, 2.0, 4.0]).unwrap();
    let payload = c.document().entities[&id].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap().payload.clone();
    let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert!(v["sharpness"]["edges"].as_array().is_some_and(|e| !e.is_empty()), "{payload}");
    assert!(lamynus_core::model::is_tspline_box_cage(&c.document().entities[&id]));
    // Lamynus's T-Splines manipulator takes the cage.
    c.select_objects(&[id]).unwrap();
    c.submit("-_tsManip _Enabled=_On _Manipulator=_Translate _SelectionMode=_Object _Enter").unwrap();
    fs::remove_dir_all(&tmp).ok();
}

/// TSClay commands work on Lamynus's own T-Spline selection: faces picked in Lamynus are extruded,
/// the new faces stay selected there, and the selection commands write Lamynus's selection.
#[test]
fn tsclay_commands_use_lamynus_tspline_selection() {
    use lamynus_scene::scene::Subelement;
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-sub-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay sub"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    let faces = |c: &Controller| match &c.document().entities[&id].geometry {
        Geometry::Mesh(m) => m.faces.clone(),
        g => panic!("{g:?}"),
    };
    let picked = |c: &Controller| -> Vec<Subelement> { c.subselection().iter().map(|r| r.subset.clone()).collect() };
    // A top face, picked in Lamynus's T-Spline selection.
    let top = {
        let Geometry::Mesh(m) = &c.document().entities[&id].geometry else { panic!() };
        m.faces.iter().position(|f| f.iter().all(|v| m.vertices[*v as usize][2] > 3.9)).unwrap()
    };
    c.select_objects(&[id]).unwrap();
    c.select_subobject(id, Subelement::MeshFace(top as u32)).unwrap();
    c.run_addon_command("TSClayExtrude").unwrap();
    c.refresh_addon_session();
    assert!(c.prompt_text().contains("Distance"), "{}", c.prompt_text());
    c.submit("2").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let f = faces(&c);
    assert_eq!(f.len(), 24 + 4, "four side walls");
    assert!(f.iter().all(|x| x.len() == 4), "still quads");
    let after = picked(&c);
    assert_eq!(after.len(), 1, "the moved top face stays selected in Lamynus: {after:?}");
    // Grow, then Select All / Invert / None, all in Lamynus's selection.
    c.run_addon_command("TSClayGrowSelection").unwrap();
    c.refresh_addon_session();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(picked(&c).len(), 5, "top + four walls: {:?}", picked(&c));
    c.run_addon_command("TSClayInvertSelection").unwrap();
    c.refresh_addon_session();
    assert_eq!(picked(&c).len(), 28 - 5);
    c.run_addon_command("TSClaySelectNone").unwrap();
    c.refresh_addon_session();
    assert!(picked(&c).is_empty());
    // Edges picked in Lamynus are creased at once, and saved with the cage.
    let [a, b] = [f[top][0], f[top][1]];
    c.select_objects(&[id]).unwrap();
    c.select_subobject(id, Subelement::MeshEdge { a: a.min(b), b: a.max(b) }).unwrap();
    c.run_addon_command("TSClayCrease").unwrap();
    c.refresh_addon_session();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let payload = c.document().entities[&id].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap().payload.clone();
    let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(v["sharpness"]["edges"].as_array().map(|e| e.len()), Some(1), "{payload}");
    c.undo().unwrap();
    c.select_objects(&[id]).unwrap();
    c.submit("TSClaySmoothToggle").unwrap();
    let ext = c.document().entities[&id].extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&ext.payload).unwrap();
    assert!(saved.get("sharpness").is_none(), "Undo must clear the add-on crease cache: {saved}");
    fs::remove_dir_all(&tmp).ok();
}

/// Edit Item / Edit Points on a TSClay cage turn on Lamynus's T-Spline manipulator.
#[test]
fn tsclay_edit_item_is_the_lamynus_tspline_manipulator() {
    use lamynus_scene::scene::Subelement;
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-edit-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay edit"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    c.select_objects(&[id]).unwrap();
    c.select_subobject(id, Subelement::MeshVertex(0)).unwrap();
    c.run_addon_command("TSClayEditItem").unwrap();
    assert!(c.addon_session().is_none(), "no add-on two-click edit on a cage");
    assert_eq!(c.subselection().len(), 1, "the picked point stays picked for the manipulator");
    fs::remove_dir_all(&tmp).ok();
}

/// Picture: a TSClay cage with a face picked in Lamynus's selection and the manipulator on it.
#[test]
fn tsclay_face_manipulator_picture() {
    use lamynus_scene::scene::Subelement;
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let tmp = std::env::temp_dir().join(format!("lamynus-manip-shot-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("manip")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
    let c = &mut app.controller;
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    let top = {
        let Geometry::Mesh(m) = &c.document().entities[&id].geometry else { panic!() };
        m.faces.iter().position(|f| f.iter().all(|v| m.vertices[*v as usize][2] > 3.9)).unwrap()
    };
    c.select_objects(&[id]).unwrap();
    c.select_subobject(id, Subelement::MeshFace(top as u32)).unwrap();
    c.run_addon_command("TSClayExtrude").unwrap();
    c.refresh_addon_session();
    c.submit("2").unwrap();
    c.run_addon_command("TSClayEditItem").unwrap();
    c.zoom_extents(1.4).unwrap();
    for view in c.workspace.views.values_mut() {
        view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
    }
    let out = Path::new(&dir).join("tsclay-face-manip.png");
    lamynus_app::ui_replay::screenshot(&mut app, [1400.0, 900.0], 1.0, 60, &out).unwrap();
    fs::remove_dir_all(&tmp).ok();
}

/// Clayoo Ring / Clayoo Signet Ring through Lamynus's controller: the panel opens with Clayoo's
/// values, Sizes and Diameter follow each other, Enter makes one cage.
#[test]
fn clayoo_rings_open_their_panel_and_make_a_cage() {
    use lamynus_addons::settings::SettingValue as V;
    let tmp = std::env::temp_dir().join(format!("lamynus-clayoo-rings-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("clayoo rings"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    for (code, p) in [("TSClayRing", "clr"), ("TSClaySignetRing", "cls")] {
        c.submit(code).unwrap();
        assert!(c.addon_builder().is_some(), "{code}: {}", c.prompt_text());
        c.set_builder_value(&format!("{p}_size"), V::Str("8".into())).unwrap();
        let d = c.addon_builder().unwrap().value(&format!("{p}_diameter")).cloned();
        assert_eq!(d, Some(V::Float(18.163)), "{code}");
        c.set_builder_value(&format!("{p}_diameter"), V::Float(18.0)).unwrap();
        let s = c.addon_builder().unwrap().value(&format!("{p}_size")).cloned();
        assert_eq!(s, Some(V::Str("custom".into())), "{code}");
        c.refresh_builder_preview();
        c.refresh_addon_session();
        assert!(c.addon_builder().unwrap().preview.count > 0, "{code}: {}", c.prompt_text());
        c.accept_addon_builder().unwrap();
    }
    let cages = c.document().entities.values().filter(|e| lamynus_core::model::is_tspline_box_cage(e)).count();
    assert_eq!(cages, 2, "{}", c.prompt_text());
    fs::remove_dir_all(&tmp).ok();
}

/// Pictures of the Clayoo Ring and Signet Ring panels with their previews, the smooth result
/// with its cage, and the box cage after Smooth Toggle (LAMYNUS_SHOT_DIR=<dir>).
#[test]
fn clayoo_ring_panel_pictures() {
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    for code in ["TSClayRing", "TSClaySignetRing"] {
        let tmp = std::env::temp_dir().join(format!("lamynus-clayoo-shot-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut app = lamynus_app::ui::MatrixApp::new(Document::new("clayoo")).unwrap();
        app.controller.attach_addons(host_lang(&tmp, "vi"), &names);
        let size = [1400.0f32, 900.0];
        for view in app.controller.workspace.views.values_mut() {
            view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
        }
        app.focus_command_editor();
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"text": code}), serde_json::json!({"key": "Enter"})]).unwrap();
        app.controller.refresh_builder_preview();
        app.controller.refresh_addon_session();
        let _ = app.controller.zoom_extents(1.3);
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 30, &Path::new(&dir).join(format!("{code}-panel.png"))).unwrap();
        app.controller.accept_addon_builder().unwrap();
        let _ = app.controller.zoom_extents(1.3);
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 30, &Path::new(&dir).join(format!("{code}-smooth.png"))).unwrap();
        let ids: Vec<_> = app.controller.document().entities.keys().copied().collect();
        app.controller.select_objects(&ids).unwrap();
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, &[serde_json::json!({"key": "Tab"})]).unwrap();
        app.controller.select_objects(&[]).unwrap();
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 30, &Path::new(&dir).join(format!("{code}-box.png"))).unwrap();
        fs::remove_dir_all(&tmp).ok();
    }
}

/// Builder stones are Lamynus gems: the Eternity builder's stones land as the Gem Loader's gems
/// (Lamynus's record, placed in the stone frame, Lamynus's procedural stone in local coordinates), the
/// host's own Gem Cutter accepts them, and add-ons read them back with their frame.
#[test]
fn builder_stones_are_lamynus_gems_the_gem_cutter_reads() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-gems-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("eternity"), Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["builders"]), &names);
    c.run_addon_command("BuilderEternity").unwrap();
    let before = c.document().entities.len();
    c.submit("Start").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{} / {:?}", c.prompt_text(), c.take_addon_messages());
    let doc = c.document();
    let gems: Vec<_> = doc.entities.values().filter(|e| lamynus_core::gem::gem_record(e).is_some()).collect();
    assert!(doc.entities.len() > before + 20, "band, stones and cutters");
    assert!(gems.len() > 20, "{} stones", gems.len());
    for g in &gems {
        let record = lamynus_core::gem::gem_record(g).unwrap();
        assert_eq!(record.gem_id.0, g.id, "the record is bound to its object");
        assert_eq!(record.spec.shape, lamynus_core::gem::GemShape::Round);
        // The stone sits on the ring: its placement moves the girdle centre off the origin.
        let m = g.placement.0;
        let r = (m[0][3] * m[0][3] + m[2][3] * m[2][3]).sqrt();
        assert!(r > 8.0 && r < 11.0, "girdle radius {r}");
        // Local geometry is Lamynus's own stone (girdle centre at the origin, table +Z).
        if let Geometry::Mesh(mesh) = &g.geometry {
            let zmax = mesh.vertices.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
            let half = record.spec.girdle_mm * 0.5;
            assert!((zmax - (half + record.spec.crown_height_mm)).abs() < 1e-6, "table {zmax}");
        }
    }
    // The band is an Lamynus solid (the kernel sewed its NURBS faces and checked it closes into
    // one solid), and with the kernel the stones are the Gem Loader's B-Rep stones.
    #[cfg(feature = "occt-brep")]
    {
        let bands = doc
            .entities
            .values()
            .filter(|e| lamynus_core::gem::gem_record(e).is_none() && matches!(e.geometry, Geometry::Brep(_)))
            .count();
        assert_eq!(bands, 1, "one solid band");
        let brep_gems = gems.iter().filter(|g| matches!(g.geometry, Geometry::Brep(_))).count();
        assert_eq!(brep_gems, gems.len(), "B-Rep stones");
    }
    // Lamynus's own Gem Cutter takes the Builder stones.
    let ids: Vec<_> = gems.iter().take(3).map(|g| g.id).collect();
    c.select_objects(&ids).unwrap();
    let opened = lamynus_app::session::gem_cutters::GemCutterSession::open(&c, lamynus_app::session::gem_cutters::CutterTool::GemCutter);
    assert!(opened.is_ok() || matches!(opened, Err(lamynus_core::Error::Invalid("cutter pavilion clearance"))), "{:?}", opened.err());
    fs::remove_dir_all(&tmp).unwrap();
}

/// Lamynus's Gem Cutter cuts a Builder ring that is a B-Rep solid: the kernel subtracts the
/// cutter bodies, and the ring stays one solid with seats in it.
#[cfg(feature = "occt-brep")]
#[test]
fn gem_cutter_boolean_cuts_a_solid_builder_ring() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-cut-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("eternity cut"), Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["builders"]), &names);
    c.run_addon_command("BuilderEternity").unwrap();
    // 3 mm stones: the Gem Cutter's default clearance builds for them.
    c.set_builder_text("et_width", "4").unwrap();
    c.set_builder_text("et_sizes", "3").unwrap();
    c.submit("Start").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let doc = c.document();
    let band = doc
        .entities
        .values()
        .find(|e| lamynus_core::gem::gem_record(e).is_none() && matches!(e.geometry, Geometry::Brep(_)))
        .map(|e| e.id)
        .expect("solid band");
    let gems: Vec<_> = doc.entities.values().filter(|e| lamynus_core::gem::gem_record(e).is_some()).map(|e| e.id).take(2).collect();
    let mut pick = vec![band];
    pick.extend(&gems);
    c.select_objects(&pick).unwrap();
    c.dispatch_gem_cutter("BuilderGemCutter").unwrap();
    let s = c.gem_cutter_session().unwrap();
    assert_eq!(s.target, Some(band));
    assert!(s.target_brep);
    c.gem_cutter_text("boolean=on").unwrap().unwrap();
    let rev = c.document().revision;
    c.gem_cutter_text("enter").unwrap().unwrap();
    assert_ne!(c.document().revision, rev);
    let cut = c.document().entities.get(&band).expect("the ring keeps its id");
    assert!(matches!(cut.geometry, Geometry::Brep(_)), "still a solid");
    assert!(cut.extension(lamynus_core::model::CUTTER_CUT_EXTENSION_SLOT).is_some());
    fs::remove_dir_all(&tmp).unwrap();
}

/// Raised Band with recessed text: the band and the engraved text are Lamynus solids, so Lamynus's
/// own Boolean Difference cuts the text into the band (one solid, smaller volume). The letters'
/// stroke solids overlap, so this also covers the one-cut path for overlapping cutters.
#[cfg(feature = "occt-brep")]
#[test]
fn raised_band_engraved_text_cuts_in_with_boolean_difference() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-text-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("engraved"), Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["builders"]), &names);
    c.run_addon_command("BuilderRaised").unwrap();
    c.set_builder_text("rb_text", "OM").unwrap();
    c.set_builder_text("rb_raised_height", "-0.5").unwrap();
    c.submit("UpdateText").unwrap();
    c.submit("UpdateRing").unwrap();
    c.submit("").unwrap();
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    let volume = |c: &Controller, id| {
        let Geometry::Brep(b) = &c.document().entities[&id].geometry else { panic!("not a solid") };
        lamynus_kernel::creation::measure(b, c.coordinator().limits()).unwrap()
    };
    // Every object is an Lamynus solid; the band is the biggest, the rest are the text cutters.
    let mut ids: Vec<_> = c.document().entities.keys().copied().collect();
    ids.sort_by(|a, b| volume(&c, *b).volume_mm3.total_cmp(&volume(&c, *a).volume_mm3));
    let (band, cutters) = (ids[0], ids[1..].to_vec());
    assert!(!cutters.is_empty());
    let before = volume(&c, band);
    c.select_objects(&[band]).unwrap();
    c.submit("BooleanDifference").unwrap();
    c.submit("").unwrap();
    c.select_objects(&cutters).unwrap();
    let started = std::time::Instant::now();
    c.submit("").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(900);
    // Without the background worker the Boolean runs inside the submit.
    while c.boolean_union_worker_pending() {
        if let Some(r) = c.poll_boolean_union_worker() {
            r.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline, "Boolean worker timeout");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    eprintln!("Boolean Difference took {:.1} s", started.elapsed().as_secs_f64());
    // Boolean Difference deletes the band (first set) and inserts the cut band; the cutters stay.
    let new: Vec<_> = c.document().entities.keys().copied().filter(|id| !ids.contains(id)).collect();
    assert_eq!(new.len(), 1, "one cut band");
    let after = volume(&c, new[0]);
    assert!(after.closed && after.solids == 1, "{after:?}");
    // An inside-out tool would leave a letter-shaped fragment of the band.
    let total_tool_volume: f64 = cutters.iter().map(|id| volume(&c, *id).volume_mm3).sum();
    assert!(after.volume_mm3 >= before.volume_mm3 - total_tool_volume - 0.01, "{after:?}");
    assert!(after.volume_mm3 < before.volume_mm3 - 0.5, "{} → {}", before.volume_mm3, after.volume_mm3);
    fs::remove_dir_all(&tmp).unwrap();
}

/// Probe (run with --ignored): what each Builder command commits, by object kind.
#[test]
#[ignore]
fn probe_builder_object_kinds() {
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let only = std::env::var("PROBE_ONLY").ok();
    for cmd in ["BuilderEternity", "BuilderSignet", "TSClaySignetRing", "TSClayRing", "BuilderRaised", "BuilderAwardRingBuilder", "BuilderJump", "BuilderKnot", "Builder_Rope", "BuilderBailCreator"] {
        if only.as_deref().is_some_and(|o| o != cmd) { continue; }
        let tmp = std::env::temp_dir().join(format!("lamynus-probe-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(Document::new("probe"), Limits::default()).unwrap();
        c.attach_addons(host_with(&tmp, &["builders"]), &names);
        let t = std::time::Instant::now();
        let started = c.run_addon_command(cmd);
        // PROBE_SET="key=value,…" (numbers or text) sets the builder's panel first.
        if let (Ok(_), Ok(set)) = (&started, std::env::var("PROBE_SET")) {
            use lamynus_addons::settings::SettingValue as V;
            for kv in set.split(',').filter(|kv| kv.contains('=')) {
                let (k, v) = kv.split_once('=').unwrap();
                let v = v.parse::<f64>().map(V::Float).unwrap_or_else(|_| V::Str(v.into()));
                let _ = c.set_builder_value(k, v);
            }
        }
        let res = started.and_then(|_| c.submit(""));
        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
        for e in c.document().entities.values() {
            let k = match &e.geometry { Geometry::Brep(_) => "Brep", Geometry::Mesh(_) => "Mesh", Geometry::Curve(_) => "Curve", _ => "Other" };
            *kinds.entry(format!("{}:{k}", e.label)).or_default() += 1;
        }
        eprintln!("PROBE {cmd}: {:?} in {:.1}s → {:?} | {} | {:?}", res.err(), t.elapsed().as_secs_f64(), kinds, c.prompt_text(), c.take_addon_messages());
        let _ = fs::remove_dir_all(&tmp);
    }
}

/// The Builder menu: Matrix 9's thirteen builders in Matrix order (the three Revo milling
/// commands are not on it), then the Matrix Gold commands the add-on adds (Bail Creator, Gallery).
#[test]
fn builder_menu_is_matrix_9s_builders_and_the_matrix_gold_bail() {
    let tmp = std::env::temp_dir().join(format!("lamynus-addon-menu-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("menu"), Limits::default()).unwrap();
    let host = host_with(&tmp, &["builders"]);
    c.attach_addons(host, &names);
    assert_eq!(lamynus_app::menu_catalog::BUILDER, &[
        "BuilderEternity", "BuilderSignet", "ClayooCreationSignetRing", "ClayooCreationRing", "TextOnCurve",
        "BuilderRaised", "BuilderAwardRingBuilder", "Builder_Rope", "BuilderJump", "BuilderFreeFormKnot",
        "BuilderKnot", "BuilderPatternBuilder", "BuilderNautilusBuilder",
        "BuilderMillWork", "BuilderMillArea", "BuilderMillWorkC",
    ]);
    let added: Vec<String> = c.addon_menu_commands("Builder").map(|e| e.code.clone()).collect();
    assert_eq!(added, ["BuilderBailCreator", "BuilderGallery"]);
    let entry = c.addon_menu_commands("Builder").next().unwrap().clone();
    assert!(lamynus_app::icons::addon_svg_renders(&entry.svg));
    c.run_addon_command(&entry.code).unwrap();
    c.cancel();
    fs::remove_dir_all(&tmp).unwrap();
}

/// A large woven knot (6 × 8, 55 × 40 mm) commits as one Lamynus solid within the document's
/// point budget.
#[cfg(feature = "occt-brep")]
#[test]
fn large_knot_commits_as_one_solid() {
    let tmp = std::env::temp_dir().join(format!("lamynus-builder-knot-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("knot"), Limits::default()).unwrap();
    c.attach_addons(host_with(&tmp, &["builders"]), &names);
    c.run_addon_command("BuilderKnot").unwrap();
    for (k, v) in [("knot_rows", "6"), ("knot_columns", "8"), ("knot_size_x", "55"), ("knot_size_y", "40")] {
        c.set_builder_text(k, v).unwrap();
    }
    // No curve selected: the knot is placed by a click on the CPlane.
    c.session_point([0.0; 3]).unwrap();
    if c.addon_session().is_some() {
        c.submit("").unwrap();
    }
    assert!(c.addon_session().is_none(), "{} {:?}", c.prompt_text(), c.take_addon_messages());
    let solids: Vec<_> = c.document().entities.values().filter(|e| matches!(e.geometry, Geometry::Brep(_))).collect();
    assert_eq!(solids.len(), 1);
    let Geometry::Brep(b) = &solids[0].geometry else { unreachable!() };
    let m = lamynus_kernel::creation::measure(b, c.coordinator().limits()).unwrap();
    assert!(m.closed && m.solids == 1, "{m:?}");
    fs::remove_dir_all(&tmp).unwrap();
}

/// LAMYNUS_SHOT_DIR=<dir> (and LAMYNUS_SHOT_LANG=vi): the BUILDERS panel of each Matrix 9 builder,
/// for a look against Matrix's layout (Input, Options, Editing Dimensions with one slider).
#[test]
fn builder_panel_pictures() {
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let lang = std::env::var("LAMYNUS_SHOT_LANG").unwrap_or_else(|_| "en".into());
    let only = std::env::var("LAMYNUS_SHOT_ONLY").ok();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    for cmd in ["BuilderEternity", "BuilderSignet", "BuilderRaised", "BuilderAwardRingBuilder", "Builder_Rope", "BuilderKnot", "BuilderJump", "BuilderBailCreator", "BuilderGallery"] {
        if only.as_deref().is_some_and(|o| o != cmd) { continue; }
        let tmp = std::env::temp_dir().join(format!("lamynus-builder-shot-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut app = lamynus_app::ui::MatrixApp::new(Document::new("builder-shot")).unwrap();
        app.controller.attach_addons(host_lang(&tmp, &lang), &names);
        if cmd == "BuilderGallery" {
            // The gallery's region: a closed curve drawn in Top over the ring, selected first.
            app.controller.submit("Polyline").unwrap();
            for i in 0..=48 {
                let t = i as f64 / 48.0 * std::f64::consts::TAU;
                if app.controller.session_point([5.0 * t.cos(), 3.5 * t.sin(), 0.0]).is_err() { break; }
            }
            let _ = app.controller.submit("");
            let id = *app.controller.document().entities.keys().last().unwrap();
            app.controller.select_objects(&[id]).unwrap();
        }
        app.controller.run_addon_command(cmd).unwrap();
        let size = [1400.0f32, 900.0];
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"wait": 2}]).as_array().unwrap()).unwrap();
        let out = Path::new(&dir).join(format!("builder-{cmd}-{lang}.png"));
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 40, &out).unwrap();
        eprintln!("screenshot: {} ({})", out.display(), app.controller.prompt_text());
        let _ = fs::remove_dir_all(&tmp);
    }
}

/// Probe (run with --ignored --nocapture, best in --release): each Builder command through the
/// controller: start, five value changes with their preview, Enter; times and what lands in
/// the document (kind, triangles of the display mesh).
#[test]
#[ignore]
fn probe_builder_speed() {
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let only = std::env::var("PROBE_ONLY").ok();
    let cmds = ["BuilderEternity", "BuilderSignet", "TSClaySignetRing", "TSClayRing", "TextOnCurve", "BuilderRaised",
        "BuilderAwardRingBuilder", "Builder_Rope", "BuilderJump", "BuilderFreeFormKnot", "BuilderKnot",
        "BuilderPatternBuilder", "BuilderNautilusBuilder", "BuilderBailCreator", "BuilderGallery"];
    for cmd in cmds {
        if only.as_deref().is_some_and(|o| o != cmd) { continue; }
        let tmp = std::env::temp_dir().join(format!("lamynus-probe-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut c = Controller::new(Document::new("probe"), Limits::default()).unwrap();
        c.attach_addons(host_with(&tmp, &["builders"]), &names);
        // Input the command needs: a curve (open, closed, self-crossing figure eight).
        let pts: Vec<[f64; 3]> = match cmd {
            "TextOnCurve" | "Builder_Rope" => (0..12).map(|i| [i as f64 * 3.0 - 18.0, 4.0 * (i as f64 * 0.6).sin(), 0.0]).collect(),
            "BuilderFreeFormKnot" => (0..=40).map(|i| { let t = i as f64 / 40.0 * std::f64::consts::TAU; [12.0 * t.sin(), 8.0 * (2.0 * t).sin(), 0.0] }).collect(),
            "BuilderNautilusBuilder" | "BuilderPatternBuilder" => (0..=24).map(|i| { let t = i as f64 / 24.0 * std::f64::consts::TAU; [1.0 * t.cos(), 1.0 * t.sin(), 0.0] }).collect(),
            "BuilderGallery" => (0..=48).map(|i| { let t = i as f64 / 48.0 * std::f64::consts::TAU; [5.0 * t.cos(), 3.5 * t.sin(), 0.0] }).collect(),
            _ => vec![],
        };
        if !pts.is_empty() {
            c.submit("Polyline").unwrap();
            // A polyline that comes back to its start closes and ends there.
            for p in &pts { if c.session_point(*p).is_err() { break; } }
            let _ = c.submit("");
            let id = *c.document().entities.keys().last().unwrap();
            c.select_objects(&[id]).unwrap();
        }
        let before: std::collections::BTreeSet<_> = c.document().entities.keys().copied().collect();
        let t = std::time::Instant::now();
        let started = c.run_addon_command(cmd);
        c.refresh_builder_preview();
        let t_start = t.elapsed().as_secs_f64();
        // Five slider moves on the first numeric dimension that is not the ring size.
        let mut t_moves = Vec::new();
        if let Some(b) = c.addon_builder().cloned() {
            let spec = b.specs.iter().find(|s| matches!(s.kind, lamynus_addons::settings::Kind::Float { .. }) && !s.key.ends_with("ring_size")).cloned();
            if let Some(spec) = spec {
                let base = match b.value(&spec.key).unwrap_or(&spec.default) { lamynus_addons::settings::SettingValue::Float(f) => *f, _ => 1.0 };
                for k in 1..=5 {
                    let v = base * (1.0 + 0.04 * k as f64);
                    let t = std::time::Instant::now();
                    let _ = c.set_builder_value(&spec.key, lamynus_addons::settings::SettingValue::Float(v));
                    c.refresh_builder_preview();
                    t_moves.push(t.elapsed().as_secs_f64());
                }
                let _ = c.set_builder_value(&spec.key, lamynus_addons::settings::SettingValue::Float(base));
                c.refresh_builder_preview();
            }
        }
        let preview_err = c.addon_builder().and_then(|b| b.preview.error.clone());
        let t = std::time::Instant::now();
        let res = started.and_then(|_| c.submit(""));
        let t_enter = t.elapsed().as_secs_f64();
        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
        let mut tris = 0usize;
        for (id, e) in &c.document().entities {
            if before.contains(id) { continue; }
            let k = match &e.geometry {
                Geometry::Brep(b) => { tris += b.topology().faces.len(); "Brep" }
                Geometry::Mesh(m) => { tris += m.faces.len(); "Mesh" }
                Geometry::Curve(_) => "Curve",
                _ => "Other",
            };
            *kinds.entry(format!("{}:{k}", e.label)).or_default() += 1;
        }
        let max_move = t_moves.iter().copied().fold(0.0, f64::max);
        eprintln!("PROBE {cmd}: start {t_start:.3}s, slider max {max_move:.3}s, enter {t_enter:.3}s, err={:?} preview_err={preview_err:?} → {kinds:?} faces+tris={tris} | {}",
            res.err(), c.prompt_text());
        let _ = fs::remove_dir_all(&tmp);
    }
}

/// LAMYNUS_SHOT_DIR=<dir>: Raised Band with its letters and Text on Curve on an arc, created and
/// shown shaded, to look at the letters' shape.
#[test]
fn text_builders_pictures() {
    let Some(dir) = std::env::var_os("LAMYNUS_SHOT_DIR") else { return };
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    for cmd in ["BuilderRaised", "TextOnCurve"] {
        let tmp = std::env::temp_dir().join(format!("lamynus-text-shot-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let mut app = lamynus_app::ui::MatrixApp::new(Document::new("text-shot")).unwrap();
        app.controller.attach_addons(host_lang(&tmp, "en"), &names);
        for view in app.controller.workspace.views.values_mut() {
            view.mode = lamynus_scene::workspace::DisplayMode::Shaded;
        }
        if cmd == "TextOnCurve" {
            app.controller.submit("Polyline").unwrap();
            for i in 0..=24 {
                let t = std::f64::consts::PI * (0.15 + 0.7 * i as f64 / 24.0);
                let _ = app.controller.session_point([20.0 * t.cos(), 20.0 * t.sin(), 0.0]);
            }
            let _ = app.controller.submit("");
            let id = *app.controller.document().entities.keys().last().unwrap();
            app.controller.select_objects(&[id]).unwrap();
        }
        app.controller.run_addon_command(cmd).unwrap();
        let key = if cmd == "TextOnCurve" { "toc_text" } else { "rb_text" };
        let _ = app.controller.set_builder_value(key, lamynus_addons::settings::SettingValue::Str("LOVE 2026".into()));
        app.controller.refresh_builder_preview();
        {
            let size = [1400.0f32, 900.0];
            let _ = app.controller.zoom_extents(1.2);
            lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"wait": 2}]).as_array().unwrap()).unwrap();
            lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 40, &Path::new(&dir).join(format!("text-{cmd}-preview.png"))).unwrap();
            lamynus_app::ui_replay::release_offscreen_gpu(&mut app);
        }
        let r = app.controller.accept_addon_builder();
        eprintln!("{cmd}: {r:?} {}", app.controller.prompt_text());
        let _ = app.controller.zoom_extents(1.2);
        let size = [1400.0f32, 900.0];
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"wait": 2}]).as_array().unwrap()).unwrap();
        let out = Path::new(&dir).join(format!("text-{cmd}.png"));
        lamynus_app::ui_replay::screenshot(&mut app, size, 1.0, 40, &out).unwrap();
        let _ = fs::remove_dir_all(&tmp);
    }
}

/// Text on Curve's Font list holds every installed font: a font outside the add-on's own
/// list is kept as the "other installed font" and the letters are made in it.
#[test]
fn text_on_curve_takes_any_installed_font() {
    let fams = lamynus_app::fonts::read_families();
    let Some(fam) = fams.iter().find(|f| f.starts_with("DejaVu Serif") || f.starts_with("Liberation Serif")).cloned() else {
        return;
    };
    let tmp = std::env::temp_dir().join(format!("lamynus-font-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut c = Controller::new(Document::new("font"), Limits::default()).unwrap();
    c.attach_addons(host_lang(&tmp, "en"), &names);
    c.submit("Line").unwrap();
    let _ = c.session_point([0.0, 0.0, 0.0]);
    let _ = c.session_point([60.0, 0.0, 0.0]);
    let id = *c.document().entities.keys().last().unwrap();
    c.select_objects(&[id]).unwrap();
    c.run_addon_command("TextOnCurve").unwrap();
    c.set_builder_value("toc_font", lamynus_addons::settings::SettingValue::Str(fam.clone())).unwrap();
    c.refresh_builder_preview();
    let b = c.addon_builder().unwrap();
    let msg = format!("{} {:?} count={} prompt={} ents={}", b.preview.messages.join(" "), b.preview.error, b.preview.count, c.prompt_text(), c.document().entities.len());
    assert!(msg.contains(&fam), "{msg}");
    c.set_builder_value("toc_font", lamynus_addons::settings::SettingValue::Str("Arial".into())).unwrap();
    c.refresh_builder_preview();
    assert!(!c.addon_builder().unwrap().preview.messages.join(" ").contains(&fam));
    let _ = fs::remove_dir_all(&tmp);
}

/// AutoCheckMenu's own runs of the commands whose inputs it builds (two curves, a cage
/// with an open border): they pass with the shipped add-ons.
#[test]
fn autocheck_builds_the_inputs_of_curve_and_border_commands() {
    let tmp = std::env::temp_dir().join(format!("lamynus-autocheck-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let host = host_lang(&tmp, "en");
    for code in ["TSClayFrom2Curves", "TSClayMatch", "TSClayLoft", "BuilderGallery", "TSClayRebuild", "TSClayToNurbs"] {
        let row = lamynus_app::autocheck::check_command(&host, &names, "TSClay", code);
        eprintln!("{code}: {:?} {}", row.outcome, row.detail);
        assert_eq!(row.outcome, lamynus_app::autocheck::Outcome::Pass, "{code}: {}", row.detail);
    }
    let _ = fs::remove_dir_all(&tmp);
}

/// AutoCheckMenu typed on the command line and Enter (as a user does) runs the check and
/// opens its window. LAMYNUS_AUTOCHECK_ONLY keeps the run short.
#[test]
fn autocheck_menu_typed_on_the_command_line_runs() {
    let tmp = std::env::temp_dir().join(format!("lamynus-autocheck-typed-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let mut app = lamynus_app::ui::MatrixApp::new(Document::new("typed")).unwrap();
    app.controller.attach_addons(host_lang(&tmp, "en"), &names);
    unsafe { std::env::set_var("LAMYNUS_AUTOCHECK_ONLY", "TSClayBox") };
    let size = [1400.0f32, 900.0];
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"wait": 2}]).as_array().unwrap()).unwrap();
    app.focus_command_editor();
    let steps = serde_json::json!([{"text": "AutoCheckMenu"}, {"key": "Enter"}, {"wait": 2}]);
    lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, steps.as_array().unwrap()).unwrap();
    // The check runs on its own thread; the window keeps drawing meanwhile.
    assert!(app.autocheck_running() || app.autocheck_rows().is_some(), "{}", app.transcript.text());
    for _ in 0..120 {
        if !app.autocheck_running() {
            break;
        }
        lamynus_app::ui_replay::replay_app(&mut app, size, 1.0, serde_json::json!([{"wait": 1}]).as_array().unwrap()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let rows = app.autocheck_rows().map(|r| r.len());
    let history = app.transcript.text();
    assert_eq!(rows, Some(1), "{history}");
    let _ = fs::remove_dir_all(&tmp);
}

/// Timing of the slow builders' Enter in a build without the B-Rep kernel (what the app
/// itself spends around the add-on). Run by hand: `-- --ignored --nocapture`.
#[test]
#[ignore]
fn autocheck_builder_timing() {
    let tmp = std::env::temp_dir().join(format!("lamynus-autocheck-time-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<FeatureName> = feats.iter().map(|(id, c)| FeatureName { id, command: c.as_deref() }).collect();
    let host = host_lang(&tmp, "en");
    for code in ["Builder_Rope", "BuilderKnot", "BuilderEternity", "BuilderRaised", "BuilderGallery"] {
        let row = lamynus_app::autocheck::check_command(&host, &names, "Builder", code);
        eprintln!("TIME {code}: {:?} start {:.0} preview {:.0} enter {:.0} {}", row.outcome, row.start_ms, row.preview_ms, row.finish_ms, row.detail);
    }
    let _ = fs::remove_dir_all(&tmp);
}

/// Typed Builder names reach the add-on's builders, as the menu icons do: `BuilderRaised`
/// and `gvBuilderRaisedBand` open the add-on's Raised Band panel (not Lamynus's old built-in one,
/// which failed with a BRep error and left the command line blocked), and
/// `ClayEmbossTextOnCurve` is Text on Curve (not rewritten to a TSClay… name that does not exist).
#[test]
fn typed_builder_names_run_the_addon_builders() {
    let tmp = std::env::temp_dir().join(format!("lamynus-typed-builders-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("typed builders"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    for (typed, code) in [("BuilderRaised", "BuilderRaised"), ("gvBuilderRaisedBand", "BuilderRaised"),
        ("TextOnCurve", "TextOnCurve"), ("ClayEmbossTextOnCurve", "TextOnCurve")] {
        c.submit(typed).unwrap_or_else(|e| panic!("{typed}: {e}"));
        assert!(c.builder().is_none(), "{typed} must not open Lamynus's built-in builder");
        assert_eq!(c.addon_session().map(|s| s.code.as_str()), Some(code), "{typed}");
        c.cancel();
        c.cancel_addon_builder();
        c.cancel_addon_session();
        assert!(!c.is_running() && c.addon_session().is_none(), "{typed} cancels cleanly");
    }
}

/// Ctrl held while dragging a gumball arrow on picked cage faces (T-Splines): the faces are
/// extruded along their normal by the dragged distance, in one step.
#[test]
fn ctrl_drag_on_picked_cage_faces_extrudes_them() {
    use lamynus_scene::scene::Subelement;
    let tmp = std::env::temp_dir().join(format!("lamynus-tsclay-ctrl-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let feats = features();
    let names: Vec<_> = feats.iter().map(|(id, command)| FeatureName { id, command: command.as_deref() }).collect();
    let mut c = Controller::new(Document::with_template_tolerance("tsclay ctrl"), Limits::default()).unwrap();
    c.attach_addons(host(&tmp), &names);
    c.submit("TSClayBox").unwrap();
    for (k, v) in [("cbx_size_x", 4.0), ("cbx_size_y", 4.0), ("cbx_size_z", 4.0)] {
        c.set_builder_value(k, lamynus_addons::settings::SettingValue::Float(v)).unwrap();
    }
    c.session_point([2.0, 2.0, 0.0]).unwrap();
    c.submit("").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    let mesh = |c: &Controller| match &c.document().entities[&id].geometry {
        Geometry::Mesh(m) => m.clone(),
        g => panic!("{g:?}"),
    };
    let top = {
        let m = mesh(&c);
        m.faces.iter().position(|f| f.iter().all(|v| m.vertices[*v as usize][2] > 3.9)).unwrap()
    };
    c.select_objects(&[id]).unwrap();
    c.submit("-_tsManip _Enabled=_On _Manipulator=_Translate _SelectionMode=_Face _Enter").unwrap();
    c.select_subobject(id, Subelement::MeshFace(top as u32)).unwrap();
    let normal = c.cage_face_normal().expect("normal of the picked face");
    assert!((normal[2] - 1.0).abs() < 1e-6, "{normal:?}");
    let original = mesh(&c);
    c.extrude_cage_faces_along([0.5, 0.0, 2.0]).unwrap();
    let m = mesh(&c);
    assert_eq!(m.faces.len(), 24 + 4, "four side walls");
    for (&old, &new) in original.faces[top].iter().zip(&m.faces[top]) {
        let [x,y,z] = original.vertices[old as usize];
        assert_eq!(m.vertices[new as usize], [x + 0.5, y, z + 2.0]);
    }
    c.undo().unwrap();
    assert_eq!(mesh(&c), original);
    c.redo().unwrap();
    assert_eq!(mesh(&c), m);
    assert!(m.vertices.iter().any(|p| (p[2] - 6.0).abs() < 1e-6), "the face left along +Z by 2");
    fs::remove_dir_all(&tmp).ok();
}

#[test]
fn curve_secondary_with_matrix_preserves_drag_and_submits_input_once() {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::workspace::ViewId;

    let tmp = std::env::temp_dir().join(format!("lamynus-curve-input-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let mut app = MatrixApp::new(Document::with_template_tolerance("Curve input")).unwrap();
    app.controller.attach_addons(host(&tmp), &names);
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    app.controller.submit("Rectangle").unwrap();
    assert!(app.controller.addon_session().is_some());
    let p = app.view_rects[&ViewId::LookingDown].center();
    let q = p + Vec2::new(35., 12.);
    app.transcript.set_draft("20,20");
    frame(&mut app, vec![Event::PointerMoved(p), button(p, true)]);
    frame(&mut app, vec![Event::PointerMoved(q)]);
    frame(&mut app, vec![button(q, false)]);
    assert_eq!(app.transcript.draft(), "20,20");
    for text in ["20,20", "10", "6"] {
        app.transcript.set_draft(text);
        frame(&mut app, vec![Event::PointerMoved(p), button(p, true)]);
        frame(&mut app, vec![button(p, false)]);
        assert_eq!(app.transcript.draft(), "");
    }
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.document().entities.len(), 1);
    let entity = app.controller.document().entities.values().next().unwrap();
    let Geometry::Curve(Curve::Nurbs(rectangle)) = &entity.geometry else {
        panic!("{:?}", entity.geometry);
    };
    assert_eq!(
        rectangle.poles,
        [
            [20., 20., 0.],
            [30., 20., 0.],
            [30., 26., 0.],
            [20., 26., 0.],
            [20., 20., 0.]
        ]
    );
    app.controller.undo().unwrap();
    assert!(app.controller.document().entities.is_empty());
    for text in ["InterpCrv", "0,0", "10,0", "10,10", "0,10", "C"] {
        app.controller.submit(text).unwrap();
    }
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.document().entities.len(), 1);
    for text in ["InterpCrv", "0,0", "10,0", "10,10", "0,10"] {
        app.controller.submit(text).unwrap();
    }
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    let sharp = app.command_option_token_rect("Sharp").expect("inline Sharp");
    assert!(sharp.is_positive() && app.transcript.prompt().contains("Sharp"));
    for pressed in [true, false] {
        frame(&mut app, vec![Event::PointerMoved(sharp.center()), Event::PointerButton {
            pos: sharp.center(), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
        }]);
    }
    assert!(app.controller.addon_session().is_none());
    assert_eq!(app.controller.document().entities.len(), 2);
    drop(app);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn curve_all_matrix_entries_right_click_matches_enter() {
    check_drawing_entries(lamynus_app::curve_menu::BINDINGS.iter().map(|b| b.icon)
        .chain([lamynus_curve_tools::MEAN]), 59);
}

#[test]
fn surface_all_matrix_entries_right_click_matches_enter() {
    use lamynus_addon_abi::session::Interactive;
    check_drawing_entries(lamynus_surfaces::Surfaces::SESSION_COMMANDS.iter().copied(), 40);
}

fn check_drawing_entries(codes: impl Iterator<Item = &'static str>, expected: usize) {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::workspace::ViewId;

    let tmp = std::env::temp_dir().join(format!("lamynus-all-curve-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let runtime = host(&tmp);
    let make = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("All Curve")).unwrap();
        app.controller.attach_addons(runtime.clone(), &names);
        app
    };
    let mut click = make();
    let mut enter = make();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        out.textures_delta.clear();
    };
    frame(&mut click, vec![]);
    frame(&mut click, vec![]);
    let mut checked = 0;
    for code in codes
    {
        for app in [&mut click, &mut enter] {
            app.controller
                .dispatch(code, InvocationOrigin::Menu)
                .unwrap_or_else(|e| panic!("{code}: {e}"));
            assert!(app.controller.addon_session().is_some(), "{code}");
        }
        let _ = enter.controller.submit_effect("");
        let p = click.view_rects[&ViewId::LookingDown].center();
        for pressed in [true, false] {
            frame(
                &mut click,
                vec![
                    Event::PointerMoved(p),
                    Event::PointerButton {
                        pos: p,
                        button: PointerButton::Secondary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        let state = |app: &MatrixApp| {
            app.controller.addon_session().map(|s| {
                (
                    s.reply.prompt.clone(),
                    s.reply.state.clone(),
                    s.reply.error.clone(),
                )
            })
        };
        assert_eq!(state(&click), state(&enter), "{code}");
        for app in [&mut click, &mut enter] {
            app.controller.cancel_addon_session();
            assert!(app.controller.document().entities.is_empty(), "{code}");
        }
        checked += 1;
    }
    assert_eq!(checked, expected);
    drop((enter, click, runtime));
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn polyline_enter_after_viewport_clicks() {
    check_polyline_enter(None);
    check_polyline_enter(Some(host));
}

#[cfg(all(feature = "occt-brep", windows))]
#[test]
#[ignore = "requires LAMYNUS_TEST_MATRIX_DLL pointing to the packaged Matrix DLL"]
fn native_polyline_enter_after_viewport_clicks() {
    check_polyline_enter(Some(native_matrix_host));
}

fn check_polyline_enter(make_host: Option<fn(&Path) -> Arc<Mutex<Host>>>) {
    use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::workspace::ViewId;

    let tmp = std::env::temp_dir().join(format!("lamynus-polyline-enter-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let runtime = make_host.map(|create| create(&tmp));
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, c)| FeatureName {
        id,
        command: c.as_deref(),
    }).collect();
    let enter = |pressed| Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for mode in ["normal", "release", "cr", "lf", "typed"] {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Polyline Enter")).unwrap();
        if let Some(host) = &runtime {
            app.controller.attach_addons(host.clone(), &names);
        }
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            let mut raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            };
            eframe::App::raw_input_hook(app, &ctx, &mut raw);
            let mut output = ctx.run_ui(raw, |ui| app.show(ui));
            output.textures_delta.clear();
        };
        let click = |app: &mut MatrixApp, pos| {
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(app, vec![Event::PointerButton {
                    pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE,
                }]);
            }
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let tab = app.main_category_rect(0).unwrap().center();
        click(&mut app, tab);
        frame(&mut app, vec![]);
        let index = lamynus_app::menu_catalog::CURVE.iter()
            .position(|s| *s == lamynus_curves::POLYLINE).unwrap();
        let icon = app.rail_icon_rects[2 + index].center();
        click(&mut app, icon);
        frame(&mut app, vec![]);
        assert_eq!(app.controller.addon_session().is_some(), runtime.is_some());
        let center = app.view_rects[&ViewId::LookingDown].center();
        click(&mut app, center - Vec2::new(58., 10.));
        if mode == "typed" {
            app.focus_command_editor();
            frame(&mut app, vec![]);
            frame(&mut app, vec![Event::Text("3,4".into())]);
            frame(&mut app, vec![enter(true)]);
            frame(&mut app, vec![enter(false)]);
        } else {
            click(&mut app, center + Vec2::new(10., 54.));
        }
        frame(&mut app, vec![Event::PointerMoved(center)]);
        assert!(app.controller.document().entities.is_empty());
        assert!(app.transcript.draft().is_empty());
        if mode == "release" {
            // Neither switching windows nor an IME commit should submit.
            frame(&mut app, vec![Event::WindowFocused(true), enter(false)]);
            frame(&mut app, vec![Event::Ime(egui::ImeEvent::Commit(String::new())), enter(false)]);
            assert!(app.controller.document().entities.is_empty());
        } else {
            let mut events = vec![enter(true)];
            if mode == "cr" || mode == "lf" {
                events.push(Event::Text(if mode == "cr" { "\r" } else { "\n" }.into()));
            }
            frame(&mut app, events);
        }
        frame(&mut app, vec![enter(false)]);
        assert!(!app.controller.is_running() && app.controller.addon_session().is_none(),
            "{mode}: {}", app.controller.prompt_text());
        let doc = app.controller.document();
        assert_eq!(doc.entities.len(), 1, "{mode}");
        let Geometry::Curve(curve) = &doc.entities.values().next().unwrap().geometry else {
            panic!("expected open polyline");
        };
        let line = match curve {
            Curve::Polycurve { segments, .. } if segments.len() == 1 => &segments[0],
            _ => curve,
        };
        assert!(matches!(line, Curve::Line { start, end, .. } if start != end), "{mode}: {line:?}");
        assert_eq!(app.controller.coordinator().undo_len(), 1);
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
    drop(runtime);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn default_enter_matches_direct_submit_for_matrix_sessions() {
    compare_first_prompt(false);
}

#[test]
fn transform_secondary_icons_commit_geometry_in_one_undo() {
    check_transform_icons(None);
    check_transform_icons(Some(host));
}

#[test]
#[ignore = "requires the matching lamynus_matrix.dll"]
fn transform_secondary_icons_native_package() {
    check_transform_icons(Some(native_matrix_host));
}

fn check_transform_icons(install: Option<fn(&Path) -> Arc<Mutex<Host>>>) {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::model::Entity;
    let tmp = std::env::temp_dir().join(format!("lamynus-transform-icons-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let runtime = install.map(|load| load(&tmp));
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, c)| FeatureName {
        id, command: c.as_deref(),
    }).collect();
    for (index, code, expected) in [
        (0, "TransformScaleScale3D", [4., 6., 8.]),
        (1, "TransformScaleScale2D", [4., 6., 4.]),
        (2, "TransformScaleScale1D", [4., 3., 4.]),
        (4, "TransformOrient2Points", [7., 3., 4.]),
        (5, "TransformOrient3Points", [7., 3., 4.]),
        (6, "TransformRotate3D", [-3., 2., 4.]),
        (7, "TransformBend", [-4. / std::f64::consts::PI, 0., 4. / std::f64::consts::PI]),
        (8, "TransformArrayPolar", [-2., -3., 4.]),
        (19, "TransformCageEditingCageEdit", [2., 3., 5.]),
        (28, "TransformSetPoints", [8., 3., 4.]),
        (31, "TransformTaper", [2., 9., 4.]),
    ] {
        let mut doc = Document::with_template_tolerance(code);
        let tip = if index == 7 { [-2., 0., 0.] } else { [2., 3., 4.] };
        let start = if index == 7 { [2., 0., 0.] } else { [0.; 3] };
        let line = Entity::new("source", Geometry::Curve(Curve::Line {
            start, end: tip, domain: [0., 1.],
        }), None);
        let id = line.id;
        doc.entities.insert(id, line);
        let mut app = MatrixApp::new(doc).unwrap();
        if let Some(runtime) = &runtime {
            app.controller.attach_addons(runtime.clone(), &names);
        }
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events, ..Default::default()
            };
            ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
        };
        let click = |app: &mut MatrixApp, pos, button| {
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(app, vec![Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE }]);
            }
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let tab = app.main_category_rect(3).unwrap().center();
        click(&mut app, tab, PointerButton::Primary);
        assert_eq!(lamynus_app::menu_catalog::TRANSFORM[index], code);
        ctx.data_mut(|d| d.insert_temp(egui::Id::new(("main-menu-page", "Transform")), index / 20));
        frame(&mut app, vec![]);
        let icon = app.rail_icon_rects[2 + index % 20].center();
        let pick_later = matches!(index, 0 | 4 | 8 | 19 | 31);
        if !pick_later { app.controller.select_objects(&[id]).unwrap(); }
        if index == 28 {
            click(&mut app, icon, PointerButton::Primary);
            frame(&mut app, vec![]);
            frame(&mut app, vec![]);
            let y = app.command_option_token_rect("Y").expect("Y checkbox").center();
            click(&mut app, y, PointerButton::Primary);
            frame(&mut app, vec![]);
            let x = app.command_option_token_rect("X").expect("X checkbox").center();
            click(&mut app, x, PointerButton::Secondary);
        } else {
            click(&mut app, icon, PointerButton::Secondary);
        }
        if index == 19 {
            assert!(app.controller.addon_collects_objects());
            app.controller.select_root(Some(id), false).unwrap();
            frame(&mut app, vec![]);
            let p = app.view_rects[&lamynus_scene::workspace::ViewId::LookingDown].center();
            click(&mut app, p, PointerButton::Secondary);
            let c = &mut app.controller;
            assert_eq!(c.coordinator().undo_len(), 1, "{}", c.prompt_text());
            assert_eq!(c.document().entities.len(), 2);
            let grips = c.top11_grip_handles().unwrap();
            assert_eq!(grips.len(), 8);
            let corner = grips.iter().find(|g| g.point == tip).unwrap();
            c.top11_move_grip(*corner, expected).unwrap();
            let Geometry::Curve(curve) = &c.document().entities[&id].geometry else { panic!("{code}") };
            let end = lamynus_core::curve_ops::point_at(curve, 1., &lamynus_core::budget::Limits::default()).unwrap();
            assert!(end.iter().zip(expected).all(|(a,b)| (a-b).abs() < 1e-8), "{end:?}");
            c.undo().unwrap();
            c.undo().unwrap();
            assert_eq!(c.document().entities.len(), 1);
            assert!(!c.document().entities[&id].extensions.contains_key("lamynus.cage"));
            c.select_objects(&[id]).unwrap();
            c.submit("CageEdit BoundingBox").unwrap();
            assert_eq!(c.top11_grip_handles().unwrap().len(), 8);
            c.undo().unwrap();
            continue;
        }
        let c = &mut app.controller;
        assert_eq!(c.addon_session().map(|s| s.code.as_str()), runtime.as_ref().map(|_| code), "{code}");
        if pick_later {
            c.select_root(Some(id), false).unwrap();
            c.refresh_addon_session();
            if c.addon_collects_objects() { c.submit("").unwrap(); }
        }
        assert_eq!(c.coordinator().undo_len(), 0);
        let inputs: &[&str] = match (index, runtime.is_some()) {
            (0..=2, _) => &["0,0,0", "2"],
            (4, false) => &["0,0,0", "5,0,0"],
            (5, false) => &["0,0,0", "5,0,0", "1,0,0", "6,0,0"],
            (4, true) => &["0,0,0", "1,0,0", "5,0,0", "6,0,0"],
            (5, true) => &["0,0,0", "1,0,0", "0,1,0", "5,0,0", "6,0,0", "5,1,0"],
            (6, false) => &["0,0,0", "90"],
            (6, true) => &["0,0,0", "0,0,1", "90"],
            (7, false) => &["0,0,0", "2,0,0", "0,0,1", "90"],
            (7, true) => &["0,0,0", "2,0,0", "90"],
            (8, _) => &["2", "360"],
            (28, _) => &["8,9,10"],
            (31, false) => &["0,0,0", "1,0,0", "2"],
            (31, true) => &["0,0,0", "1,0,0", "1", "2"],
            _ => unreachable!(),
        };
        for input in inputs {
            c.submit(input).unwrap_or_else(|err| panic!("{code} {input}: {err:?}"));
        }
        assert!(!c.is_running() && c.addon_session().is_none(), "{code}: {}", c.prompt_text());
        let copy = !matches!(index, 4 | 5 | 7 | 28 | 31);
        assert_eq!(c.document().entities.len(), if copy { 2 } else { 1 }, "{code}");
        let result = c.document().entities.values().find(|e| (e.id != id) == copy).unwrap();
        let Geometry::Curve(curve) = &result.geometry else { panic!("{code}") };
        let at = |t| result.placement.point(lamynus_core::curve_ops::point_at(curve, t,
            &lamynus_core::budget::Limits::default()).unwrap()).unwrap();
        let actual = at(1.);
        if index == 28 {
            assert_eq!(at(0.), [8., 0., 0.]);
        }
        if index == 7 {
            let other = at(0.);
            assert!((other[0] + actual[0]).abs() < 1e-8 && (other[2] - actual[2]).abs() < 1e-8);
        }
        assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-8), "{code}: {actual:?}");
        assert_eq!(c.coordinator().undo_len(), 1);
        c.undo().unwrap();
        assert_eq!(c.document().entities.len(), 1);
        let restored = &c.document().entities[&id];
        assert_eq!(restored.placement.point(tip).unwrap(), tip);
        assert!(matches!(&restored.geometry, Geometry::Curve(Curve::Line { end, .. }) if *end == tip));
    }
    drop(runtime);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn viewport_secondary_matches_direct_submit_for_matrix_menus() {
    compare_first_prompt(true);
}

/// Exercise the actual authored pages, including the extra commands registered
/// by Matrix. Use independent documents for every menu click and CMD input.
#[test]
fn top_menu_targets_and_mesh_provider_match_command_line() {
    let tmp = std::env::temp_dir().join(format!("lamynus-upper-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = host(&tmp);
    let make = || {
        let mut app =
            lamynus_app::ui::MatrixApp::new(Document::with_template_tolerance("utilities")).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app
    };
    let mut app = make();
    for category in ["File", "View", "Utilities", "Measure"] {
        let keys: Vec<_> = lamynus_app::menu_catalog::category(category).unwrap().iter()
            .copied().filter(|&key| key != "ClayooCreationBlueprint").collect();
        let mut disabled = vec![];
        for &key in &keys {
            let fallback = features
                .iter()
                .find(|(id, _)| lamynus_app::icons::icon_name(id) == Some(key));
            let target = app
                .controller
                .icon_target(key, fallback.map(|(id, _)| id.as_str()));
            if !target.is_some_and(|t| t.enabled) {
                disabled.push(key);
            }
        }
        eprintln!(
            "{category} {}/{} resolved, unresolved or disabled {disabled:?}",
            keys.len()-disabled.len(), keys.len()
        );
        for key in match category {
            "File" if cfg!(windows) => &["FileUserLibrary","FileUserLibraryAdd","FileStullerSubmit","FilePrint"][..],
            "File" => &["FileUserLibrary","FileUserLibraryAdd","FileStullerSubmit"][..],
            "Utilities" => &[
                #[cfg(feature="occt-brep")] "AnalyzeEdgeToolsJoin2NakedEdges",
                #[cfg(feature="occt-brep")] "AnalyzeEdgeToolsUnjoinEdge",
                #[cfg(feature="occt-brep")] "OthersExtractBadSurface",
                "AnalyzeEdgeToolsSplitEdge","AnalyzeEdgeToolsMergeEdge",
                "DimensionMake2DDrawing","ViewShowZBuffer","MeshMeshRepairToolsFillHole",
                "MeshMeshRepairToolsFillHoles","MeshMeshRepairToolsAlignMeshVertices",
                "MeshApplyMeshUVN","MeshMeshEditToolsExtractRenderMesh",
            ][..],
            _ => &[],
        } {
            assert!(keys.contains(key) && !disabled.contains(key), "{category} {key}");
        }
    }
    let code = "MeshFromNURBSObject";
    assert!(app.controller.icon_target(code, None).unwrap().addon);
    app.controller
        .dispatch(code, InvocationOrigin::Menu)
        .unwrap();
    let menu = app
        .controller
        .addon_session()
        .expect("Matrix mesh selection");
    assert_eq!(menu.code, code);
    for cmd in ["Mesh", code] {
        let mut direct = make();
        direct.controller.submit(cmd).unwrap();
        let session = direct.controller.addon_session().expect("Mesh via CMD");
        assert_eq!(session.code, menu.code);
        assert_eq!(session.reply.prompt, menu.reply.prompt);
    }
    drop(app);
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}

#[cfg(feature = "test-fixtures")]
#[test]
#[ignore = "replays each Matrix page through egui"]
fn matrix_primary_icons_reach_their_registered_session() {
    compare_matrix_icon_routes(false);
}

#[cfg(feature = "test-fixtures")]
fn visible_menu_page(controller: &Controller, category: &str) -> Vec<String> {
    let mut page: Vec<_> = lamynus_app::menu_catalog::category(category)
        .unwrap()
        .iter()
        .map(|code| code.to_string())
        .collect();
    for extra in controller.extra_menu_commands(category) {
        if !page.contains(&extra) {
            page.push(extra);
        }
    }
    page.extend(
        controller
            .addon_menu_commands(category)
            .map(|c| c.code.clone()),
    );
    page.retain(|k| {
        !matches!(
            k.as_str(),
            "BuilderBermarkLibrary" | "BuilderStullerFindingsLibrary"
        )
    });
    page
}

#[cfg(feature = "test-fixtures")]
#[test]
#[ignore = "replays seeded Icon History entries through egui"]
fn matrix_history_icons_reach_their_registered_session() {
    compare_matrix_icon_routes(true);
}

#[cfg(feature = "test-fixtures")]
fn compare_matrix_icon_routes(history: bool) {
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;
    let tmp = std::env::temp_dir().join(format!("lamynus-pages-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = host(&tmp);
    let mut failures = vec![];
    let mut reached = std::collections::BTreeSet::new();
    for (tab, category) in [
        (0, "Curve"),
        (1, "Surface"),
        (2, "Solid"),
        (3, "Transform"),
        (6, "Builder"),
        (7, "Tools"),
        (8, "Gems"),
        (9, "Setting"),
        (10, "Cutters"),
    ] {
        let make = || {
            let mut app = MatrixApp::new(Document::with_template_tolerance(category)).unwrap();
            app.controller.attach_addons(host.clone(), &names);
            app
        };
        let mut app = make();
        let page = visible_menu_page(&app.controller, category);
        let mut count = 0;
        for (slot, key) in page.iter().enumerate() {
            let code = app
                .controller
                .icon_addon(key)
                .unwrap_or_else(|| key.to_owned());
            let ctx = egui::Context::default();
            app = make();
            let frame = |app: &mut MatrixApp, events| {
                let mut raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                    events,
                    ..Default::default()
                };
                eframe::App::raw_input_hook(app, &ctx, &mut raw);
                ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
            };
            let click = |app: &mut MatrixApp, pos| {
                for pressed in [true, false] {
                    frame(
                        app,
                        vec![
                            Event::PointerMoved(pos),
                            Event::PointerButton {
                                pos,
                                pressed,
                                button: PointerButton::Primary,
                                modifiers: Modifiers::NONE,
                            },
                        ],
                    );
                }
            };
            let index = if history {
                // This probe checks only the route. menu_finish_* independently
                // verifies recording, geometry and Undo with real completions.
                app.controller.test_seed_recent_session(&code);
                if app.controller.recent().back() != Some(&code) {
                    eprintln!("MISSING {category} {slot} {code}");
                    failures.push(code);
                    continue;
                }
                frame(&mut app, vec![]);
                frame(&mut app, vec![]);
                0
            } else {
                frame(&mut app, vec![]);
                frame(&mut app, vec![]);
                let button = app.main_category_rect(tab).unwrap().center();
                click(&mut app, button);
                frame(&mut app, vec![]);
                let page_id = egui::Id::new(("main-menu-page", category));
                let page_button = ctx
                    .data(|d| d.get_temp::<Rect>(page_id.with(slot / 20)))
                    .unwrap();
                click(&mut app, page_button.center());
                assert_eq!(ctx.data(|d| d.get_temp::<usize>(page_id)), Some(slot / 20));
                frame(&mut app, vec![]);
                app.controller.recent().len() + 2 + slot % 20
            };
            let pos = app.rail_icon_rects[index].center();
            click(&mut app, pos);
            let mut direct = make();
            let result = direct.controller.submit(&code);
            let state = |app: &MatrixApp| {
                let c = &app.controller;
                let command = c
                    .addon_session()
                    .map(|s| (s.code.clone(), s.reply.prompt.clone()))
                    .or_else(|| c.addon_builder().map(|b| (b.code.clone(), String::new())));
                let native = command.is_none().then(|| c.prompt_text().to_owned());
                (
                    command,
                    native,
                    c.is_running(),
                    c.document().entities.len(),
                    c.metal_panel_open(),
                )
            };
            let immediate = code == "gvSmartFlowBreak"
                && app.transcript.history().contains("Smart Flow Break")
                && direct
                    .controller
                    .take_addon_messages()
                    .iter()
                    .any(|s| s.contains("Smart Flow Break"));
            if result.is_err()
                || state(&app) != state(&direct)
                || (state(&app).0.is_none()
                    && !app.controller.is_running()
                    && !app.controller.metal_panel_open()
                    && !immediate)
            {
                eprintln!(
                    "DIFF {category} {slot} {code} menu={:?} cmd={:?} {result:?}",
                    state(&app),
                    state(&direct)
                );
                failures.push(code);
            } else {
                if history {
                    eprintln!("history-route {category} {} {key} {code}", slot + 1);
                }
                reached.insert(code);
                count += 1;
            }
        }
        eprintln!("{category} reached {count}/{} slots", page.len());
    }
    let missing: Vec<_> = lamynus_matrix::SESSION
        .iter()
        .filter(|&&code| {
            !matches!(
                lamynus_matrix::category_of(code),
                Some("SubD" | "Art" | "Render" | "Top11")
            ) && !reached.contains(code)
        })
        .collect();
    eprintln!(
        "{} different sessions, not reached {missing:?}",
        reached.len()
    );
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
    assert!(failures.is_empty(), "{failures:?}");
}

fn compare_first_prompt(secondary: bool) {
    use eframe::egui::{self, Event, Key, Modifiers, Pos2, Rect, Vec2};
    use lamynus_app::ui::MatrixApp;

    let tmp = std::env::temp_dir().join(format!("lamynus-enter-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, c)| FeatureName {
        id, command: c.as_deref(),
    }).collect();
    let runtime = host(&tmp);
    let make = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Enter")).unwrap();
        app.controller.attach_addons(runtime.clone(), &names);
        app
    };
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
            events, ..Default::default()
        };
        eframe::App::raw_input_hook(app, &ctx, &mut raw);
        ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
    };
    let key = |pressed| Event::Key {
        key: Key::Enter, physical_key: Some(Key::Enter), pressed, repeat: false,
        modifiers: Modifiers::NONE,
    };
    let state = |app: &MatrixApp| {
        let session = app.controller.addon_session().map(|s| (
            s.reply.prompt.clone(), s.reply.state.clone(), s.reply.error.clone(),
        ));
        // A rendered builder filters hidden panel options from prompt_text().
        // Compare the owner's actual reply, or the native prompt for built-ins.
        let native = session.is_none().then(|| app.controller.prompt_text().to_owned());
        (session, app.controller.is_running(), native, app.controller.document().entities.len())
    };
    let mut actual = make();
    let mut direct = make();
    frame(&mut actual, vec![]);
    frame(&mut actual, vec![]);
    let mut skipped = Vec::new();
    let mut failures = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for &code in lamynus_matrix::SESSION.iter() {
        if secondary && matches!(lamynus_matrix::category_of(code), Some("SubD" | "Art" | "Render" | "Top11")) {
            continue;
        }
        for app in [&mut actual, &mut direct] {
            app.controller.run_addon_command(code).unwrap_or_else(|e| panic!("{code}: {e}"));
        }
        if actual.controller.addon_session().is_some() || actual.controller.is_running()
            || actual.controller.addon_builder().is_some()
        {
            ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("matrix-command-transcript")));
            let _ = direct.controller.submit_effect("");
            if secondary {
                // Let any floating builder open before choosing an unobstructed pane.
                frame(&mut actual, vec![]);
                let pos = actual.view_rects.values().flat_map(|r| [
                    r.right_bottom() - Vec2::splat(42.), r.center(), r.left_top() + Vec2::splat(48.),
                ]).find(|&p| ctx.layer_id_at(p).is_some_and(|l| l.order == egui::Order::Background))
                    .unwrap_or_else(|| panic!("no clear viewport for {code}"));
                for pressed in [true, false] {
                    frame(&mut actual, vec![Event::PointerMoved(pos), Event::PointerButton {
                        pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE,
                    }]);
                }
            } else {
                frame(&mut actual, vec![key(true), Event::Text("\r\n".into()), key(false)]);
            }
            if state(&actual) != state(&direct) {
                eprintln!("{code} actual {:?} direct {:?}", state(&actual), state(&direct));
                failures.push(code);
            }
            *counts.entry(lamynus_matrix::category_of(code).unwrap()).or_insert(0usize) += 1;
        } else {
            skipped.push(code);
        }
        for app in [&mut actual, &mut direct] {
            app.controller.cancel_addon_session();
            app.controller.cancel_addon_builder();
            app.controller.cancel();
            app.transcript.set_draft("");
            if !app.controller.document().entities.is_empty() {
                *app = make();
            }
        }
    }
    eprintln!("Matrix secondary={secondary} {counts:?}, no initial session {skipped:?}");
    assert!(failures.is_empty(), "{failures:?}");
    // An immediate operation and a standalone report panel have no CMD step.
    skipped.sort_unstable();
    assert_eq!(skipped, ["BuilderMetalWeights", "gvSmartFlowBreak"]);
    drop((actual, direct, runtime));
    fs::remove_dir_all(tmp).unwrap();
}
