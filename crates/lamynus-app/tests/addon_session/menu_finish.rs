// SPDX-License-Identifier: LGPL-2.1-or-later
//! Replay menu pages, mouse presses and viewport completion with Matrix loaded.
use super::*;
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use lamynus_app::ui::MatrixApp;
use lamynus_core::geometry::Point3;
use lamynus_scene::{camera::Viewport, workspace::ViewId};
fn replay_host(tmp: &Path) -> Arc<Mutex<Host>> {
    #[cfg(all(windows, feature = "occt-brep"))]
    if std::env::var_os("LAMYNUS_TEST_MATRIX_DLL").is_some() {
        eprintln!("Replaying with installed Matrix DLL");
        return native_matrix_host(tmp);
    }
    host(tmp)
}

struct Window {
    app: MatrixApp,
    ctx: egui::Context,
}
impl Window {
    fn new(mut app: MatrixApp) -> Self {
        app.controller.workspace.active = ViewId::LookingDown;
        let mut w = Self {
            app,
            ctx: egui::Context::default(),
        };
        w.rest();
        w
    }
    fn frame(&mut self, events: Vec<Event>) {
        self.frame_with(events, Modifiers::NONE);
    }
    fn frame_with(&mut self, mut events: Vec<Event>, modifiers: Modifiers) {
        events.insert(0, Event::ModifiersChanged(modifiers));
        let mut raw = lamynus_app::ui::menu_test_input(events);
        let dpi = raw.viewports[&egui::ViewportId::ROOT].native_pixels_per_point;
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        self.ctx
            .run_ui(raw, |ui| self.app.show(ui))
            .textures_delta
            .clear();
        if let Some(scale) = dpi {
            assert!((self.ctx.pixels_per_point() - scale).abs() < 1e-5);
        }
    }
    fn rest(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }
    fn click(&mut self, pos: Pos2, button: PointerButton) {
        self.click_with(pos, button, Modifiers::NONE);
    }
    fn click_with(&mut self, pos: Pos2, button: PointerButton, modifiers: Modifiers) {
        self.frame_with(vec![Event::PointerMoved(pos)], modifiers);
        for pressed in [true, false] {
            self.frame_with(
                vec![Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                }],
                modifiers,
            );
        }
        self.rest();
    }
    fn icon(&mut self, tab: usize, category: &str, slot: usize) {
        self.icon_button(tab, category, slot, PointerButton::Primary);
    }
    fn icon_button(&mut self, tab: usize, category: &str, slot: usize, button: PointerButton) {
        self.click(
            self.app.main_category_rect(tab).unwrap().center(),
            PointerButton::Primary,
        );
        let id = egui::Id::new(("main-menu-page", category));
        if let Some(rect) = self.ctx.data(|d| d.get_temp::<Rect>(id.with(slot / 20))) {
            self.click(rect.center(), PointerButton::Primary);
        }
        let i = self.app.controller.recent().len() + 2 + slot % 20;
        self.click(self.app.rail_icon_rects[i].center(), button);
    }
    fn pos(&self, point: Point3) -> Pos2 {
        self.view_point(ViewId::LookingDown, point)
    }
    fn view_point(&self, id: ViewId, point: Point3) -> Pos2 {
        let r = self.app.view_rects[&id];
        let vp = Viewport {
            origin: [r.min.x as f64, r.min.y as f64],
            size: [r.width() as f64, r.height() as f64],
        };
        let v = self.app.controller.workspace.views[&id]
            .camera
            .project(point, vp)
            .unwrap()
            .unwrap();
        let pos = egui::pos2(v.screen[0] as f32, v.screen[1] as f32);
        assert!(r.contains(pos));
        pos
    }
    fn confirm(&mut self) {
        self.click(self.pos([6., -5., 0.]), PointerButton::Secondary);
    }
    fn note(&self) -> String {
        format!(
            "{} / {} / {}",
            self.app.controller.prompt_text(),
            self.app.status_line(),
            self.app.transcript.history()
        )
    }
}
fn sample(c: &Controller) -> Result<Vec<Point3>, String> {
    if c.is_running() || c.document().entities.len() != 1 || c.coordinator().undo_len() != 1 {
        return Err(format!(
            "{} objects, {} undo, {}",
            c.document().entities.len(),
            c.coordinator().undo_len(),
            c.prompt_text()
        ));
    }
    let e = c.document().entities.values().next().unwrap();
    let pts = match &e.geometry {
        Geometry::Point(p) => vec![*p],
        Geometry::Curve(curve) => lamynus_core::curve_ops::sample_curve(curve, 65, &Limits::default())
            .map_err(|e| e.to_string())?,
        _ => return Err("wrong geometry".into()),
    };
    pts.into_iter()
        .map(|p| e.placement.point(p).map_err(|e| e.to_string()))
        .collect()
}
#[test]
#[ignore = "replays three Curve pages with Matrix loaded"]
fn menu_finish_curve_point_inputs() {
    let tmp = std::env::temp_dir().join(format!("lamynus-curve-finish-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let make = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Curve")).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app.controller.workspace.active = ViewId::LookingDown;
        app
    };
    let poly: &[[i32; 2]] = &[[-6, -3], [-3, 3], [1, 1], [5, 4]];
    let mut failed = vec![];
    for (slot, points, confirm) in [
        (0, poly, true),
        (1, &poly[..2], false),
        (2, poly, true),
        (3, &[[-5, -3], [4, 2]], false),
        (4, &[[0, 0], [4, 0]], false),
        (5, &[[0, 0], [5, 0], [0, 3]], false),
        (6, &[[0, 0], [4, 0], [0, 4]], false),
        (7, &[[-4, 0], [4, 0], [-4, 4]], false),
        (27, &[[0, 0], [4, 0]], false),
        (28, &[[-4, 0], [4, 0], [-4, 2], [4, 3]], false),
        (29, &[[-4, 0], [4, 0], [-4, 2]], false),
        (30, &[[2, 3]], false),
        (40, poly, true),
    ] {
        let key = lamynus_app::menu_catalog::CURVE[slot];
        let mut window = Window::new(make());
        let mut direct = make();
        let code = window
            .app
            .controller
            .icon_addon(key)
            .unwrap_or_else(|| key.to_owned());
        let result = (|| -> Result<(), String> {
            window.icon(0, "Curve", slot);
            direct.controller.submit(&code).map_err(|e| e.to_string())?;
            for &[x, y] in points {
                if !direct.controller.document().entities.is_empty()
                    || !window.app.controller.document().entities.is_empty()
                {
                    return Err("premature commit".into());
                }
                let pos = window.pos([x as f64, y as f64, 0.]);
                window.click(pos, PointerButton::Primary);
                direct
                    .controller
                    .submit(&format!("{x},{y},0"))
                    .map_err(|e| e.to_string())?;
            }
            if confirm {
                window.confirm();
                direct.controller.submit("").map_err(|e| e.to_string())?;
            }
            let expected = sample(&direct.controller).map_err(|s| format!("CMD {s}"))?;
            let actual = sample(&window.app.controller)?;
            if actual.len() != expected.len() {
                return Err("sample count".into());
            }
            let error = actual
                .iter()
                .zip(&expected)
                .map(|(a, b)| {
                    a.iter()
                        .zip(b)
                        .map(|(x, y)| (x - y) * (x - y))
                        .sum::<f64>()
                        .sqrt()
                })
                .fold(0f64, f64::max);
            if error > 0.0001 {
                return Err(format!(
                    "deviation {error}, {:?} vs {:?}",
                    actual[0], expected[0]
                ));
            }
            if actual.len() > 1 && actual.iter().all(|p| *p == actual[0]) {
                return Err("degenerate curve".into());
            }
            window.app.controller.undo().map_err(|e| e.to_string())?;
            if !window.app.controller.document().entities.is_empty() {
                return Err("Undo retained geometry".into());
            }
            window.app.controller.redo().map_err(|e| e.to_string())?;
            if sample(&window.app.controller)? != actual {
                return Err("Redo changed geometry".into());
            }
            // A completed command must be accessible through the very first
            // History button. Neither Undo nor Redo should replace it.
            window.rest();
            for c in [&window.app.controller, &direct.controller] {
                if c.recent().len() != 1 || c.recent().back() != Some(&code) {
                    return Err(format!("expected a single History entry, got {:?}", c.recent()));
                }
            }
            // The second construction overlaps the first. Keep the exact
            // same free CPlane input instead of snapping to the first curve.
            window.app.set_object_snaps_enabled(false);
            window.click(window.app.rail_icon_rects[0].center(), PointerButton::Primary);
            if window.app.controller.addon_session().map(|s| &s.code) != Some(&code) {
                return Err("History started another command".into());
            }
            for &[x, y] in points {
                window.click(window.pos([x as f64, y as f64, 0.]), PointerButton::Primary);
            }
            if confirm {
                window.confirm();
            }
            let c = &mut window.app.controller;
            if c.document().entities.len() != 2 || c.coordinator().undo_len() != 2
                || c.recent().len() != 2 || c.recent().back() != Some(&code)
            {
                return Err("History did not commit exactly once".into());
            }
            let mut objects = c.document().entities.values();
            let a = objects.next().unwrap();
            let b = objects.next().unwrap();
            if a.geometry != b.geometry || a.placement != b.placement {
                return Err("History geometry differs".into());
            }
            c.undo().map_err(|e| e.to_string())?;
            if sample(c)? != actual {
                return Err("Undo of History removed original".into());
            }
            eprintln!("verified {code} {} points, deviation {error}", actual.len());
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!(
                "FAILED {code} {e} {} CMD {}",
                window.note(),
                direct.controller.prompt_text()
            );
            failed.push(code);
        }
    }
    for (input, radius) in [("2,5", 2.5), ("@3,4", 5.), ("w4,6,0", 5.)] {
        let mut app = make();
        let c = &mut app.controller;
        c.submit("Circle").unwrap();
        c.submit("1,2,0").unwrap();
        c.submit(input).unwrap();
        let Geometry::Curve(Curve::Circle { radius: actual, .. }) =
            &c.document().entities.values().next().unwrap().geometry
        else {
            panic!("circle")
        };
        assert!((actual - radius).abs() < 1e-9, "{input}");
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn mixed_history_repeats_the_latest_successful_command() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("Mixed commands")).unwrap();
    let c = &mut app.controller;
    // Local interactive session, followed by a built-in feature on the same document.
    for t in ["InterpCrv", "0,0,0", "1,2,0", "4,1,0", "5,0,0", ""] {
        c.submit(t).unwrap();
    }
    let interp = c.addon_repeatable().unwrap().to_owned();
    for t in ["Line", "0,0,0", "3,4,0", ""] {
        c.submit(t).unwrap();
    }
    assert!(c.addon_session().is_none(), "old InterpCrv won over Line");
    c.submit("2,0,0").unwrap();
    c.submit("2,6,0").unwrap();
    let line = lamynus_app::session::LINE;
    assert_eq!(c.recent().iter().map(String::as_str).collect::<Vec<_>>(), [interp.as_str(), line, line]);
    assert_eq!(c.coordinator().undo_len(), 3);
    c.submit("InterpCrv").unwrap();
    c.cancel();
    assert_eq!(c.recent().len(), 3);
    assert_eq!(c.repeat_slot(), Some(line));
    assert!(c.addon_repeatable().is_none());
}

#[test]
fn menu_finish_history_snap_to_polyline_endpoint() {
    history_endpoint(true);
    history_endpoint(false);
}

fn history_endpoint(one_shot: bool) {
    use lamynus_scene::osnap::SnapKind;
    let tmp = std::env::temp_dir().join(format!("lamynus-history-snap-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features.iter().map(|(id, c)| FeatureName {
        id, command: c.as_deref()
    }).collect();
    let mut app = MatrixApp::new(Document::with_template_tolerance("History snap")).unwrap();
    app.controller.attach_addons(replay_host(&tmp), &names);
    for text in ["Polyline", "-6,-3,0", "-3,3,0", "1,1,0", "5,4,0", ""] {
        app.controller.submit(text).unwrap();
    }
    let first = *app.controller.document().entities.keys().next().unwrap();
    let mut w = Window::new(app);
    w.click(w.app.rail_icon_rects[0].center(), PointerButton::Primary);
    assert_eq!(w.app.controller.addon_session().unwrap().code, lamynus_curves::POLYLINE);
    w.app.set_object_snaps_enabled(true);
    if one_shot {
        w.app.set_snap_override(Some(SnapKind::End));
    }
    let end = [5., 4., 0.];
    let near = w.pos(end) + Vec2::new(2., 1.);
    w.frame(vec![Event::PointerMoved(near)]);
    let start = std::time::Instant::now();
    while !w.app.snap_candidate().is_some_and(|s| s.kind == SnapKind::End) {
        assert!(start.elapsed().as_secs() < 10, "one_shot={one_shot} {}", w.note());
        std::thread::sleep(std::time::Duration::from_millis(5));
        w.frame(vec![]);
    }
    w.click(near, PointerButton::Primary);
    assert_eq!(w.app.snap_override(), None, "{}", w.note());
    w.app.controller.submit("7,6,0").unwrap();
    w.confirm();
    let c = &mut w.app.controller;
    assert_eq!(c.coordinator().undo_len(), 2);
    let copy = c.document().entities.values().find(|e| e.id != first).unwrap();
    let Geometry::Curve(curve) = &copy.geometry else { panic!("polyline") };
    let ends = lamynus_core::curve_ops::curve_endpoints(curve, &Limits::default()).unwrap();
    assert_eq!(ends, [end, [7., 6., 0.]]);
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(), 1);
    assert!(c.document().entities.contains_key(&first));
    drop(w);
    fs::remove_dir_all(tmp).unwrap();
}

#[cfg(feature = "occt-brep")]
fn volume(c: &Controller) -> Result<f64, String> {
    if c.is_running() || c.document().entities.len() != 1 || c.coordinator().undo_len() != 1 {
        return Err(format!(
            "{} objects, {} undo, {}",
            c.document().entities.len(),
            c.coordinator().undo_len(),
            c.prompt_text()
        ));
    }
    let e = c.document().entities.values().next().unwrap();
    let Geometry::Brep(body) = &e.geometry else {
        return Err(format!("Expected BRep, got {:?}", e.geometry.kind()));
    };
    let m = lamynus_kernel::creation::measure(body, &Limits::default()).map_err(|e| e.to_string())?;
    if !m.closed || m.naked_edges != 0 || m.solids != 1 {
        return Err(format!("shape: {m:?}"));
    }
    Ok(m.volume_mm3)
}
#[test]
#[cfg(feature = "occt-brep")]
#[ignore = "replays Solid page in two viewports with Matrix loaded"]
fn menu_finish_solid_primitives() {
    use std::f64::consts::PI;
    let tmp = std::env::temp_dir().join(format!("lamynus-solid-finish-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let make = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Solid")).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app.controller.workspace.active = ViewId::LookingDown;
        app
    };
    let mut failed = vec![];
    let start = [0., 0., 0.];
    let x = [4., 0., 0.];
    let z = [0., 0., 5.];
    let box_points: &[Point3] = &[start, [4., 3., 0.], z];
    for (slot, points, cmd, expected) in [
        (11, box_points, "Box 4 3 5", 60.),
        (12, &[start, x], "Sphere 4", 256. * PI / 3.),
        (
            13,
            &[start, x, [0., 3., 0.], z],
            "Ellipsoid 4 3 5",
            80. * PI,
        ),
        (14, &[start, x, [5., 0., 0.]], "Torus 4 1", 8. * PI * PI),
        (15, &[start, x, z], "Cylinder 4 5", 80. * PI),
        (16, &[start, x, [3., 0., 0.], z], "Tube 4 3 5", 35. * PI),
        (17, &[start, x, z], "Pyramid 4 4 5", 160. / 3.),
        (18, &[start, x, z], "Cone 4 5", 80. * PI / 3.),
        (
            19,
            &[start, x, z, [2., 0., 0.]],
            "TCone 4 2 5",
            140. * PI / 3.,
        ),
    ] {
        let mut w = Window::new(make());
        let mut direct = make();
        let result = (|| -> Result<(), String> {
            w.icon(2, "Solid", slot);
            for &point in points {
                if !w.app.controller.document().entities.is_empty() {
                    return Err("early commit".into());
                }
                let view = if point[2] != 0. {
                    ViewId::ThroughFinger
                } else {
                    ViewId::LookingDown
                };
                let pos = w.view_point(view, point);
                w.click(pos, PointerButton::Primary);
            }
            let actual = volume(&w.app.controller)?;
            direct.controller.submit(cmd).map_err(|e| e.to_string())?;
            let reference = volume(&direct.controller)?;
            if (actual - expected).abs() > expected * 1e-4
                || (reference - expected).abs() > expected * 1e-4
            {
                return Err(format!(
                    "mouse {actual} CMD {reference} expected {expected}"
                ));
            }
            w.app.controller.undo().map_err(|e| e.to_string())?;
            if !w.app.controller.document().entities.is_empty() {
                return Err("Undo retained body".into());
            }
            w.app.controller.redo().map_err(|e| e.to_string())?;
            if (volume(&w.app.controller)? - actual).abs() > 1e-6 {
                return Err("Redo changed volume".into());
            }
            // Repeat from History on an empty scene, without the existing
            // body's edges intercepting point input.
            w.app.controller.undo().map_err(|e| e.to_string())?;
            w.rest();
            if w.app.controller.recent().len() != 1 {
                return Err(format!("History {:?}", w.app.controller.recent()));
            }
            w.click(w.app.rail_icon_rects[0].center(), PointerButton::Primary);
            for &point in points {
                let view = if point[2] != 0. { ViewId::ThroughFinger } else { ViewId::LookingDown };
                w.click(w.view_point(view, point), PointerButton::Primary);
            }
            if (volume(&w.app.controller)? - actual).abs() > 1e-6
                || w.app.controller.recent().len() != 2
            {
                return Err("History did not reproduce the measured body".into());
            }
            eprintln!("verified {cmd} volume {actual} vs {reference}");
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!(
                "FAILED {cmd} {e} {} CMD {}",
                w.note(),
                direct.controller.prompt_text()
            );
            failed.push(cmd);
        }
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
    assert!(failed.is_empty(), "{failed:?}");
}

fn check_corners(c: &Controller, min: [f64; 2], max: [f64; 2]) {
    assert!(!c.is_running(), "{}", c.prompt_text());
    assert_eq!(c.coordinator().undo_len(), 1);
    let corners = c
        .document()
        .entities
        .values()
        .filter_map(|e| {
            let Geometry::Surface(s) = &e.geometry else {
                return None;
            };
            s.validate(&Limits::default()).unwrap();
            let [u, v] = s.size;
            Some([0, v - 1, (u - 1) * v, u * v - 1].map(|i| e.placement.point(s.poles[i]).unwrap()))
        })
        .collect::<Vec<_>>();
    assert_eq!(corners.len(), 1);
    for x in [min[0], max[0]] {
        for y in [min[1], max[1]] {
            assert!(
                corners[0].iter().any(|p| (p[0] - x).abs() < 1e-4
                    && (p[1] - y).abs() < 1e-4
                    && p[2].abs() < 1e-5),
                "{x} {y} {corners:?}"
            );
        }
    }
}

#[test]
#[ignore = "replays Plane and Plane From Center on the Surface menu"]
fn menu_finish_surface_plane() {
    let tmp = std::env::temp_dir().join(format!("lamynus-plane-finish-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let make = || {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Plane")).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app.controller.workspace.active = ViewId::LookingDown;
        app
    };
    for (center, shift, min, max) in [
        (false, false, [1., -1.], [5., 2.]),
        (true, false, [-3., -4.], [5., 2.]),
        (false, true, [1., -1.], [5., 3.]),
        (true, true, [-3., -5.], [5., 3.]),
    ] {
        let mut w = Window::new(make());
        w.icon_button(
            1,
            "Surface",
            4,
            if center {
                PointerButton::Secondary
            } else {
                PointerButton::Primary
            },
        );
        w.click(w.pos([1., -1., 0.]), PointerButton::Primary);
        assert!(w.app.controller.document().entities.is_empty());
        w.click_with(
            w.pos([5., 2., 0.]),
            PointerButton::Primary,
            Modifiers {
                shift,
                ..Default::default()
            },
        );
        eprintln!("Plane center={center} shift={shift} {}", w.note());
        let mut direct = make();
        direct.controller.submit("Plane").unwrap();
        if center {
            direct.controller.submit("Center").unwrap();
        }
        direct.controller.submit("1,-1,0").unwrap();
        direct
            .controller
            .submit(if shift { "5,3,0" } else { "5,2,0" })
            .unwrap();
        for c in [&mut w.app.controller, &mut direct.controller] {
            check_corners(c, min, max);
            c.undo().unwrap();
            assert!(c.document().entities.is_empty());
            c.redo().unwrap();
            check_corners(c, min, max);
        }
    }
    for (last, y) in [("6", 26.), ("", 30.)] {
        let mut direct = make();
        for cmd in ["Plane", "20,20", "10", last] {
            direct.controller.submit(cmd).unwrap();
        }
        check_corners(&direct.controller, [20., 20.], [30., y]);
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "postselect boundary curves, check preview, confirm, measure, undo and redo"]
fn menu_finish_surface_boundaries() {
    use lamynus_core::model::Entity;
    let tmp = std::env::temp_dir().join(format!("lamynus-boundaries-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    for (slot, command) in [(3, "PlanarSrf"), (12, "EdgeSrf")] {
        let planar = slot == 3;
        let mut doc = Document::with_template_tolerance(command);
        let mut points = vec![];
        let mut ids = vec![];
        for i in 0..2 {
            let curve = if planar {
                let x = if i == 0 { 4. } else { 2. };
                let y = x - 1.;
                points.push([0., y, 0.]);
                lamynus_core::curve_build::rectangle(
                    [-x, -y, 0.],
                    [1., 0., 0.],
                    [0., 1., 0.],
                    2. * x,
                    2. * y,
                )
                .unwrap()
            } else {
                let y = if i == 0 { -3. } else { 3. };
                points.push([0., y, 0.]);
                Curve::Line {
                    start: [-4., y, 0.],
                    end: [4., y, 0.],
                    domain: [0., 1.],
                }
            };
            let e = Entity::new("source", Geometry::Curve(curve), doc.current_layer);
            ids.push(e.id);
            doc.entities.insert(e.id, e);
        }
        let make = || {
            let mut app = MatrixApp::new(doc.clone()).unwrap();
            app.controller.attach_addons(host.clone(), &names);
            app
        };
        if planar {
            let mut reject = Window::new(make());
            reject.icon(1, "Surface", 12);
            for &point in &points {
                reject.click(reject.pos(point), PointerButton::Primary);
            }
            assert!(
                reject
                    .app
                    .controller
                    .addon_session()
                    .unwrap()
                    .reply
                    .preview
                    .is_empty()
            );
            reject.confirm();
            assert_eq!(reject.app.controller.coordinator().undo_len(), 0);
            assert_eq!(reject.app.controller.document().entities, doc.entities);
            reject.app.controller.cancel();
        } else {
            // An open joined polycurve also travels as sampled geometry.
            let mut joined = doc.clone();
            joined.entities.get_mut(&ids[0]).unwrap().geometry = Geometry::Curve(
                lamynus_core::curve_build::polyline(&[[-4., -3., 0.], [0., -2., 0.], [4., -3., 0.]])
                    .unwrap(),
            );
            let mut reject = MatrixApp::new(joined.clone()).unwrap();
            reject.controller.attach_addons(host.clone(), &names);
            reject.controller.submit("EdgeSrf").unwrap();
            reject.controller.select_objects(&ids).unwrap();
            assert!(reject.controller.submit("").is_err());
            assert_eq!(reject.controller.coordinator().undo_len(), 0);
            assert_eq!(reject.controller.document().entities, joined.entities);
        }
        let mut w = Window::new(make());
        let mut direct = make();
        w.icon(1, "Surface", slot);
        direct.controller.submit(command).unwrap();
        for point in points {
            w.click(w.pos(point), PointerButton::Primary);
        }
        eprintln!("mouse {}", w.note());
        assert_eq!(w.app.controller.document().entities.len(), 2);
        assert!(
            !w.app
                .controller
                .addon_session()
                .unwrap()
                .reply
                .preview
                .is_empty()
        );
        direct.controller.select_objects(&ids).unwrap();
        w.confirm();
        direct.controller.submit("").unwrap();
        eprintln!(
            "confirmed {} direct {}",
            w.note(),
            direct.controller.prompt_text()
        );
        for c in [&mut w.app.controller, &mut direct.controller] {
            let check = |c: &Controller| {
                assert!(!c.is_running(), "{}", c.prompt_text());
                assert_eq!(c.document().entities.len(), 3);
                assert_eq!(c.coordinator().undo_len(), 1);
                for id in &ids {
                    assert_eq!(c.document().entities[id], doc.entities[id]);
                }
                if planar {
                    let e = c
                        .document()
                        .entities
                        .values()
                        .find(|e| !ids.contains(&e.id))
                        .unwrap();
                    let Geometry::Brep(b) = &e.geometry else {
                        panic!("trimmed face expected, got {:?}", e.geometry.kind())
                    };
                    let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
                    eprintln!("planar {m:?}");
                    assert_eq!(m.faces, 1);
                    assert!((m.area_mm2 - 40.).abs() < 1e-5);
                } else {
                    check_corners(c, [-4., -3.], [4., 3.]);
                }
            };
            check(c);
            c.undo().unwrap();
            assert_eq!(c.document().entities, doc.entities);
            c.redo().unwrap();
            check(c);
        }
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}

impl Window {
    fn dialog_click(&mut self, name: &str) {
        let pos = self
            .app
            .session_dialog_control_rect(&format!("Dialog:{name}"))
            .unwrap_or_else(|| panic!("missing {name}: {}", self.note()))
            .center();
        assert!(self.ctx.content_rect().contains(pos), "{name} outside window at {pos:?}");
        self.click(pos, PointerButton::Primary);
    }
    fn dialog_number(&mut self, name: &str, n: &str) {
        self.dialog_click(name);
        let ctrl = Modifiers {
            command: true,
            ctrl: true,
            ..Default::default()
        };
        let key = |key, pressed, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame_with(
            vec![
                key(egui::Key::A, true, ctrl),
                key(egui::Key::A, false, ctrl),
            ],
            ctrl,
        );
        self.frame(vec![Event::Text(n.into())]);
        self.frame(vec![key(egui::Key::Enter, true, Modifiers::NONE)]);
        self.frame(vec![key(egui::Key::Enter, false, Modifiers::NONE)]);
        self.rest();
        let dialog = self
            .app
            .controller
            .addon_dialog()
            .unwrap_or_else(|| panic!("{} {}", name, self.note()));
        assert_eq!(
            dialog.rows.iter().find(|r| r.name == name).unwrap().value,
            n,
            "{}",
            self.note()
        );
    }
}

#[test]
#[ignore = "Rebuild fields, deviation marker, preview toggle, Cancel and OK"]
fn menu_finish_rebuild() {
    use lamynus_addon_abi::session::Geo;
    let tmp = std::env::temp_dir().join(format!("lamynus-rebuild-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let mut doc = Document::with_template_tolerance("Rebuild");
    let curve =
        lamynus_core::curve_build::polyline(&[[-5., 0., 0.], [0., 5., 0.], [5., 0., 0.]]).unwrap();
    let e = lamynus_core::model::Entity::new("bent", Geometry::Curve(curve), doc.current_layer);
    let id = e.id;
    doc.entities.insert(id, e);
    let make = || {
        let mut app = MatrixApp::new(doc.clone()).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app
    };
    let mut w = Window::new(make());
    for finish in ["Cancel", "OK"] {
        w.icon(0, "Curve", 8);
        w.click(w.pos([-3., 2., 0.]), PointerButton::Primary);
        if w.app.controller.addon_dialog().is_none() {
            w.confirm();
        }
        w.dialog_number("Degree", "1");
        w.dialog_number("PointCount", "2");
        let marker = |app: &MatrixApp| {
            let s = app.controller.addon_session().unwrap();
            assert!(
                matches!(s.reply.preview.as_slice(),[Geo::Line{..},Geo::Point{point}] if (point[1]-5.).abs()<1e-6),
                "{:?}",
                s.reply.preview
            );
            assert!(
                app.controller
                    .addon_dialog()
                    .unwrap()
                    .footer
                    .iter()
                    .any(|t| t.contains("5"))
            );
        };
        marker(&w.app);
        w.dialog_click("Preview");
        assert!(
            w.app
                .controller
                .addon_session()
                .unwrap()
                .reply
                .preview
                .is_empty()
        );
        w.dialog_click("Preview");
        marker(&w.app);
        assert_eq!(w.app.controller.document().entities, doc.entities);
        w.dialog_click(finish);
        if finish == "Cancel" {
            assert_eq!(w.app.controller.document().entities, doc.entities);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
        }
    }
    let mut direct = make();
    direct.controller.select_objects(&[id]).unwrap();
    for input in ["Rebuild", "Degree=1", "PointCount=2", ""] {
        direct.controller.submit(input).unwrap();
    }
    let expected = sample(&direct.controller).unwrap();
    assert_eq!(sample(&w.app.controller).unwrap(), expected);
    assert!(expected.iter().all(|p| p[1].abs() < 1e-8));
    w.app.controller.undo().unwrap();
    assert_eq!(w.app.controller.document().entities, doc.entities);
    w.app.controller.redo().unwrap();
    assert_eq!(sample(&w.app.controller).unwrap(), expected);
    drop((direct, w, host));
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
#[ignore = "FitCrv selection, tolerance entry, source and current layer"]
fn menu_finish_refit() {
    use lamynus_core::model::{Entity, Layer};
    let tmp = std::env::temp_dir().join(format!("lamynus-refit-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let mut doc = Document::with_template_tolerance("FitCrv");
    let src = Layer::new("Source", [170, 190, 190, 255]);
    let input = Some(src.id);
    doc.layer_order.push(src.id);
    doc.layers.insert(src.id, src);
    let layer = Layer::new("Destination", [180, 180, 180, 255]);
    doc.current_layer = Some(layer.id);
    doc.layer_order.push(layer.id);
    doc.layers.insert(layer.id, layer);
    let e = Entity::new(
        "line",
        Geometry::Curve(Curve::Line {
            start: [-5., 1., 0.],
            end: [5., 1., 0.],
            domain: [0., 1.],
        }),
        input,
    );
    let id = e.id;
    doc.entities.insert(id, e);
    let make = || {
        let mut app = MatrixApp::new(doc.clone()).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app
    };
    for (command, current, delete) in [
        ("FitCrv", false, false),
        ("FitCrv", true, true),
        ("Rebuild", false, false),
        ("Rebuild", true, false),
    ] {
        let mut w = Window::new(make());
        let mut direct = make();
        let fit = command == "FitCrv";
        w.icon(0, "Curve", if fit { 9 } else { 8 });
        w.click(w.pos([0., 1., 0.]), PointerButton::Primary);
        if w.app.controller.addon_session().unwrap().reply.want
            == lamynus_addon_abi::session::Want::Objects
        {
            w.confirm();
        }
        direct.controller.select_objects(&[id]).unwrap();
        direct.controller.submit(command).unwrap();
        for c in [&mut w.app.controller, &mut direct.controller] {
            if !delete {
                c.submit("DeleteInput=No").unwrap();
            }
            let layer = match (fit, current) {
                (true, false) => "OutputLayer=Input",
                (true, true) => "OutputLayer=Current",
                (false, false) => "CurrentLayer=No",
                (false, true) => "CurrentLayer=Yes",
            };
            c.submit(layer).unwrap();
            assert_eq!(c.document().entities, doc.entities);
        }
        if fit {
            direct.controller.submit("FittingTolerance=0.01").unwrap();
            w.app.controller.submit("0.01").unwrap();
        } else {
            w.rest();
            // The floating Rebuild dialog can cover the center of Looking Down.
            let pos = w.app.view_rects[&ViewId::ThroughFinger].center();
            w.click(pos, PointerButton::Secondary);
        }
        direct.controller.submit("").unwrap();
        eprintln!("{command} current={current} delete={delete} {}", w.note());
        let mut previous = None;
        for c in [&mut w.app.controller, &mut direct.controller] {
            assert!(
                !c.is_running() && c.addon_session().is_none(),
                "{}",
                c.prompt_text()
            );
            assert_eq!(c.coordinator().undo_len(), 1);
            let out = c.document().entities.values().find(|e| e.id != id).unwrap();
            assert_eq!(
                out.attributes.layer,
                if current { doc.current_layer } else { input }
            );
            assert_eq!(c.document().entities.contains_key(&id), !delete);
            let Geometry::Curve(curve) = &out.geometry else {
                panic!("curve expected")
            };
            let points = lamynus_core::curve_ops::sample_curve(curve, 65, &Limits::default()).unwrap();
            assert!((points[0][0] + 5.).abs() < 1e-6 && (points[64][0] - 5.).abs() < 1e-6);
            assert!(
                points
                    .iter()
                    .all(|p| (p[1] - 1.).abs() < 1e-6 && p[2].abs() < 1e-6)
            );
            if let Some(ref reference) = previous {
                assert_eq!(&points, reference);
            }
            previous = Some(points);
            let result = c.document().entities.clone();
            c.undo().unwrap();
            assert_eq!(c.document().entities, doc.entities);
            c.redo().unwrap();
            assert_eq!(c.document().entities, result);
        }
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}

#[path = "menu_finish/blend.rs"]
mod blend;
#[path = "menu_finish/two_views.rs"]
mod two_views;
#[path = "menu_finish/three_routes.rs"]
mod three_routes;
