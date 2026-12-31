// SPDX-License-Identifier: LGPL-2.1-or-later
//! `LAMYNUS-L3-03-02-001/002/004`: right-drag ownership and orbit/pan semantics.
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use lamynus_app::session::InvocationOrigin;
use lamynus_app::ui::MatrixApp;
use lamynus_core::{
    geometry::{Curve, Geometry},
    model::{Document, Entity},
};
use lamynus_scene::camera::{Camera, Projection};
use lamynus_scene::workspace::ViewId;

struct Harness {
    app: MatrixApp,
    ctx: egui::Context,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let mut document = Document::new("navigation drag");
        let line = Entity::new(
            "line",
            Geometry::Curve(Curve::Line {
                start: [0., 0., 0.],
                end: [10., 0., 0.],
                domain: [0., 10.],
            }),
            None,
        );
        let id = line.id;
        document.entities.insert(id, line);
        Self::from_document(document)
    }
    fn from_document(document: Document) -> Self {
        let mut h = Self {
            app: paired::app(document).unwrap(),
            ctx: Default::default(),
            time: 0.,
        };
        h.frame(vec![]);
        h.frame(vec![]);
        h
    }
    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1. / 30.;
        let mut output = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 800.))),
                events,
                time: Some(self.time),
                ..Default::default()
            },
            |ui| self.app.show(ui),
        );
        output.textures_delta.clear();
    }
    fn drag(&mut self, view: ViewId, delta: Vec2, shift: bool) {
        self.app.controller.workspace.active = view;
        let start = self.app.view_rects[&view].center();
        let modifiers = Modifiers {
            shift,
            ..Modifiers::NONE
        };
        self.frame(vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers,
            },
        ]);
        self.frame(vec![Event::PointerMoved(start + delta)]);
        self.frame(vec![Event::PointerMoved(start + delta)]);
        self.frame(vec![Event::PointerButton {
            pos: start + delta,
            button: PointerButton::Secondary,
            pressed: false,
            modifiers,
        }]);
    }
}

fn direction(camera: &Camera) -> [f64; 3] {
    [
        camera.eye[0] - camera.target[0],
        camera.eye[1] - camera.target[1],
        camera.eye[2] - camera.target[2],
    ]
}

fn same(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9)
}

#[test]
fn perspective_right_drag_orbits_without_moving_target_or_model() {
    let mut h = Harness::new();
    let before = h.app.controller.workspace.views[&ViewId::Perspective]
        .camera
        .clone();
    let entity = h
        .app
        .controller
        .document()
        .entities
        .values()
        .next()
        .unwrap()
        .clone();
    h.drag(ViewId::Perspective, Vec2::new(100., 20.), false);
    let after = &h.app.controller.workspace.views[&ViewId::Perspective].camera;
    assert_eq!(after.target, before.target);
    assert!(!same(direction(after), direction(&before)));
    assert_eq!(after.projection, before.projection);
    assert_eq!(
        h.app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap(),
        &entity
    );
}

#[test]
fn horizontal_orbit_uses_thirty_degrees_per_hundred_points() {
    let mut h = Harness::new();
    let before = h.app.controller.workspace.views[&ViewId::Perspective]
        .camera
        .clone();
    h.drag(ViewId::Perspective, Vec2::new(100., 0.), false);
    let after = &h.app.controller.workspace.views[&ViewId::Perspective].camera;
    let a = direction(&before);
    let b = direction(after);
    let dot = a[0] * b[0] + a[1] * b[1];
    let cross = a[0] * b[1] - a[1] * b[0];
    assert!((cross.atan2(dot).abs() - std::f64::consts::PI / 6.).abs() < 1e-5);
}

#[test]
fn pan_distance_tracks_visible_span_at_target_depth() {
    for view in [ViewId::LookingDown, ViewId::Perspective] {
        let mut h = Harness::new();
        let before = h.app.controller.workspace.views[&view].camera.clone();
        let height = h.app.view_rects[&view].height() as f64;
        let span = match before.projection {
            Projection::Orthographic { vertical_span_mm } => vertical_span_mm,
            Projection::Perspective { vertical_fov_rad } => {
                let d = direction(&before);
                2. * (d.iter().map(|x| x * x).sum::<f64>()).sqrt()
                    * (vertical_fov_rad / 2.).tan()
            }
        };
        h.drag(view, Vec2::new(80., 0.), true);
        let after = &h.app.controller.workspace.views[&view].camera;
        let distance = (0..3)
            .map(|i| (after.target[i] - before.target[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((distance - 80. * span / height).abs() < 1e-6, "{view:?}: {distance}");
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn orbit_keeps_the_published_brep_display_buffers() {
    use lamynus_core::budget::Limits;
    use lamynus_kernel::creation::{self, Primitive, DEFAULT_DEFLECTION_MM};
    let brep = creation::primitive(
        Primitive::Box { x_mm: 4., y_mm: 6., z_mm: 8. },
        DEFAULT_DEFLECTION_MM,
        &Limits::default(),
    ).unwrap();
    let entity = Entity::new("box", paired::body(brep), None);
    let mut document = Document::new("camera-only BRep");
    document.entities.insert(entity.id, entity);
    let mut h = Harness::from_document(document);
    let before = h.app.controller.scene().unwrap();
    let epoch = before.epoch;
    let buffers = before.objects[0].buffers.clone();
    h.drag(ViewId::Perspective, Vec2::new(100., 20.), false);
    let after = h.app.controller.scene().unwrap();
    assert_eq!(after.epoch, epoch);
    assert!(buffers.ptr_eq(&after.objects[0].buffers));
}

#[test]
fn orthographic_right_drag_pans_without_changing_zoom_or_model() {
    let mut h = Harness::new();
    let before = h.app.controller.workspace.views[&ViewId::LookingDown]
        .camera
        .clone();
    assert!(matches!(before.projection, Projection::Orthographic { .. }));
    let entity = h
        .app
        .controller
        .document()
        .entities
        .values()
        .next()
        .unwrap()
        .clone();
    h.drag(ViewId::LookingDown, Vec2::new(80., 30.), false);
    let after = &h.app.controller.workspace.views[&ViewId::LookingDown].camera;
    assert!(!same(after.target, before.target));
    assert!(same(direction(after), direction(&before)));
    let Projection::Orthographic {
        vertical_span_mm: before_span,
    } = before.projection
    else {
        panic!("ortho");
    };
    let Projection::Orthographic {
        vertical_span_mm: after_span,
    } = after.projection
    else {
        panic!("ortho");
    };
    assert_eq!(after_span, before_span);
    assert_eq!(
        h.app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap(),
        &entity
    );
}

#[test]
fn shift_right_drag_pans_perspective_without_rotating_it() {
    let mut h = Harness::new();
    let before = h.app.controller.workspace.views[&ViewId::Perspective]
        .camera
        .clone();
    h.drag(ViewId::Perspective, Vec2::new(-70., 40.), true);
    let after = &h.app.controller.workspace.views[&ViewId::Perspective].camera;
    assert!(!same(after.target, before.target));
    assert!(same(direction(after), direction(&before)));
    assert_eq!(after.projection, before.projection);
}

#[test]
fn right_click_finishes_polyline_but_right_drag_does_not() {
    let mut h = Harness::new();
    h.app
        .controller
        .dispatch("LAMYNUS-CURVE-001", InvocationOrigin::Menu)
        .unwrap();
    h.app.controller.submit_effect("0,0,0").unwrap();
    h.app.controller.submit_effect("10,0,0").unwrap();
    assert!(h.app.controller.is_running());
    h.drag(ViewId::Perspective, Vec2::new(80., 20.), false);
    assert!(h.app.controller.is_running());
    let pos = h.app.view_rects[&ViewId::Perspective].center();
    h.frame(vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.frame(vec![Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!h.app.controller.is_running());
    assert_eq!(h.app.controller.document().entities.len(), 2);
}

#[test]
fn typed_curve_right_click_rejects_insufficient_points_then_commits() {
    let mut h = Harness::new();
    h.app.controller.submit_effect("Curve").unwrap();
    assert_eq!(h.app.controller.running_feature(), Some("LAMYNUS-CURVE-042"));
    let pos = h.app.view_rects[&ViewId::Perspective].center();
    let click = |h: &mut Harness| {
        h.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ]);
        h.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    };
    click(&mut h);
    assert!(h.app.controller.is_running());
    assert_eq!(h.app.controller.document().entities.len(), 1);
    for point in [[0., 0., 0.], [5., 5., 0.], [10., 0., 0.], [15., 5., 0.]] {
        h.app.controller.accept_control_curve_point(point).unwrap();
    }
    click(&mut h);
    assert!(!h.app.controller.is_running());
    assert_eq!(h.app.controller.document().entities.len(), 2);
}

#[cfg(feature = "occt-brep")]
#[test]
fn curve_menu_pending_commands_route_right_click_like_empty_enter() {
    use lamynus_app::{curve_menu, session::Controller};
    use lamynus_core::budget::Limits;
    let mut doc = Document::new("curve finish equivalence");
    let mut ids = Vec::new();
    for y in [0., 5., 10.] {
        let curve = lamynus_core::curve_build::polyline(&[[0., y, 0.], [10., y, 0.]]).unwrap();
        let entity = Entity::new("curve", Geometry::Curve(curve), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    for point in [[0., 0., 1.], [5., 5., 1.], [10., 0., 1.], [15., 5., 1.]] {
        let entity = Entity::new("point", Geometry::Point(point), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let surface = lamynus_core::surface_kernel::plane(
        [-20., -20., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        40.,
        40.,
        &Limits::default(),
    )
    .unwrap();
    let entity = Entity::new("surface", Geometry::Surface(surface), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    let selections: &[&[usize]] = &[
        &[],
        &[0],
        &[0, 1],
        &[0, 1, 2],
        &[3, 4],
        &[3, 4, 5, 6],
        &[7],
        &[0, 7],
        &[0, 1, 7],
    ];
    let mut checked = Vec::new();
    for binding in curve_menu::BINDINGS {
        let selected = selections.iter().find_map(|selection| {
            let selected: Vec<_> = selection.iter().map(|&i| ids[i]).collect();
            let mut probe = Controller::new(doc.clone(), Limits::default()).unwrap();
            probe.select_objects(&selected).unwrap();
            (probe
                .dispatch(binding.feature, InvocationOrigin::Menu)
                .is_ok()
                && probe.is_running())
            .then_some(selected)
        });
        let Some(selected) = selected else { continue };
        let mut enter = Harness::from_document(doc.clone());
        let mut click = Harness::from_document(doc.clone());
        for h in [&mut enter, &mut click] {
            h.app.controller.select_objects(&selected).unwrap();
            h.app
                .controller
                .dispatch(binding.feature, InvocationOrigin::Menu)
                .unwrap();
        }
        let _ = enter.app.controller.submit_effect("");
        let pos = click.app.view_rects[&ViewId::Perspective].center();
        click.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ]);
        click.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        assert_eq!(
            click.app.controller.is_running(),
            enter.app.controller.is_running(),
            "{}",
            binding.label
        );
        assert_eq!(
            click.app.controller.prompt(),
            enter.app.controller.prompt(),
            "{}",
            binding.label
        );
        assert_eq!(
            click
                .app
                .controller
                .addon_session()
                .map(|s| (&s.reply.prompt, &s.reply.state)),
            enter
                .app
                .controller
                .addon_session()
                .map(|s| (&s.reply.prompt, &s.reply.state)),
            "{}",
            binding.label
        );
        let geometries = |h: &Harness| {
            let mut values: Vec<_> = h
                .app
                .controller
                .document()
                .entities
                .values()
                .map(|entity| format!("{}:{:?}", entity.label, entity.geometry))
                .collect();
            values.sort();
            values
        };
        assert_eq!(geometries(&click), geometries(&enter), "{}", binding.label);
        checked.push(binding.label);
    }
    eprintln!("checked {}: {checked:?}", checked.len());
    assert!(checked.len() >= 40);
}

#[path = "common/paired.rs"]
mod paired;

impl Harness {
    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
}

#[test]
fn curve_sketch_press_move_release_creates_one_undoable_stroke() {
    let mut h = Harness::from_document(Document::new("stroke"));
    h.app.controller.submit("Sketch").unwrap();
    h.frame(vec![]);
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    h.frame(vec![Event::PointerMoved(p)]);
    h.button(p, PointerButton::Primary, true);
    assert!(
        h.app
            .controller
            .addon_session()
            .unwrap()
            .last_point
            .is_some(),
        "press in {p:?} should place a point"
    );
    for i in 1..8 {
        h.frame(vec![Event::PointerMoved(
            p + Vec2::new(i as f32 * 8., i as f32 * 3.),
        )]);
    }
    h.button(p + Vec2::new(64., 24.), PointerButton::Primary, false);
    assert!(
        h.app.controller.addon_session().is_none(),
        "{}",
        h.app.controller.prompt_text()
    );
    assert_eq!(h.app.controller.document().entities.len(), 1);
    h.app.controller.undo().unwrap();
    assert!(h.app.controller.document().entities.is_empty());
}

#[test]
fn view_zoom_window_dynamic_and_ctrl_drag_preserve_sources() {
    for menu in [true, false] {
        let mut h = Harness::new();
        let id = ViewId::LookingDown;
        let source = *h.app.controller.document().entities.keys().next().unwrap();
        h.app.controller.select_objects(&[source]).unwrap();
        let span = |h: &Harness| match h.app.controller.workspace.views[&id].camera.projection {
            Projection::Orthographic { vertical_span_mm } => vertical_span_mm,
            _ => panic!("Looking Down must be planar"),
        };
        let invoke = |h: &mut Harness, index: usize, command: &str| {
            if menu {
                let tab = h.app.top_menu_rect(1).unwrap().center();
                h.button(tab, PointerButton::Primary, true);
                h.button(tab, PointerButton::Primary, false);
                h.frame(vec![]);
                let icon = h.app.rail_icon_rects[2 + index].center();
                h.button(icon, PointerButton::Primary, true);
                h.button(icon, PointerButton::Primary, false);
            } else {
                h.app.controller.submit(command).unwrap();
            }
            assert!(h.app.controller.is_running(), "{command}");
        };
        let before = span(&h);
        let r = h.app.view_rects[&id];
        let p = r.center();
        invoke(&mut h, 6, "Zoom_Window");
        let end = p + r.size() * 0.25;
        let start = p - r.size() * 0.25;
        h.button(start, PointerButton::Primary, true);
        h.frame(vec![Event::PointerMoved(end)]);
        assert_eq!(span(&h), before, "window must wait for release");
        h.button(end, PointerButton::Primary, false);
        assert!(!h.app.controller.is_running());
        assert!((span(&h) / before - 0.5).abs() < 1e-5, "span {}", span(&h));
        invoke(&mut h, 3, "Zoom_Dynamic");
        h.button(p, PointerButton::Primary, true);
        let up = p - Vec2::new(0., 50.);
        h.frame(vec![Event::PointerMoved(up)]);
        h.button(up, PointerButton::Primary, false);
        h.frame(vec![]);
        assert!(!h.app.controller.is_running());
        assert!(span(&h) < 0.5 * before, "up zooms in");
        let down = |pos, pressed| Event::PointerButton {
            pos, pressed, button: PointerButton::Secondary, modifiers: Modifiers::CTRL,
        };
        h.frame(vec![Event::PointerMoved(up), down(up, true)]);
        h.frame(vec![Event::PointerMoved(p)]);
        h.frame(vec![down(p, false)]);
        h.frame(vec![]);
        assert!((span(&h) / before - 0.5).abs() < 1e-5, "down zooms out");
        assert_eq!(h.app.controller.selected().len(), 1);
        assert!(h.app.controller.selected().contains(&source));
        assert_eq!(h.app.controller.coordinator().undo_len(), 0);
        invoke(&mut h, 6, "ZoomWindow");
        h.app.controller.cancel();
        assert!(!h.app.controller.is_running());
    }
}

#[test]
fn secondary_confirms_native_transform_once_and_ignores_drag_and_stale_press() {
    let mut h = Harness::new();
    let id = *h.app.controller.document().entities.keys().next().unwrap();
    h.app.controller.select_objects(&[id]).unwrap();
    h.app.controller.submit("Scale").unwrap();
    h.frame(vec![]);
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    h.app.transcript.set_draft("0,0,0");
    h.button(p, PointerButton::Secondary, true);
    h.frame(vec![Event::PointerMoved(p + Vec2::new(30., 0.))]);
    h.button(p, PointerButton::Secondary, false);
    assert_eq!(h.app.transcript.draft(), "0,0,0");
    h.button(p, PointerButton::Secondary, true);
    h.app.controller.cancel();
    h.app.controller.select_objects(&[id]).unwrap();
    h.app.controller.submit("Scale").unwrap();
    h.button(p, PointerButton::Secondary, false);
    assert_eq!(h.app.controller.prompt(), "Base point for scale: ");
    for text in ["0,0,0", "2"] {
        h.app.transcript.set_draft(text);
        h.button(p, PointerButton::Secondary, true);
        h.button(p, PointerButton::Secondary, false);
        assert_eq!(h.app.transcript.draft(), "");
    }
    assert!(!h.app.controller.is_running());
    assert_eq!(h.app.controller.coordinator().undo_len(), 1);
    let tip = |h: &Harness| h.app.controller.document().entities[&id].placement.point([10., 0., 0.]).unwrap();
    assert_eq!(tip(&h), [20., 0., 0.]);
    h.app.controller.undo().unwrap();
    assert_eq!(tip(&h), [10., 0., 0.]);
}

#[test]
fn curve_secondary_submits_current_width_and_does_not_repeat() {
    let mut h = Harness::from_document(Document::new("curve draft"));
    h.app.controller.submit("Rectangle").unwrap();
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    for text in ["20,20", "10", "6"] {
        h.app.transcript.set_draft(text);
        h.button(p, PointerButton::Secondary, true);
        h.button(p, PointerButton::Secondary, false);
        assert_eq!(h.app.transcript.draft(), "");
    }
    assert!(!h.app.controller.is_running());
    assert_eq!(h.app.controller.document().entities.len(), 1);
}

#[test]
fn surface_secondary_submits_current_width_and_does_not_repeat() {
    let mut h = Harness::from_document(Document::new("surface draft"));
    h.app.controller.submit("Plane").unwrap();
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    for text in ["20,20", "10", "6"] {
        h.app.transcript.set_draft(text);
        h.button(p, PointerButton::Secondary, true);
        h.button(p, PointerButton::Secondary, false);
        assert_eq!(h.app.transcript.draft(), "");
    }
    assert!(!h.app.controller.is_running());
    assert_eq!(h.app.controller.document().entities.len(), 1);
}

#[test]
fn tools_native_ring_rail_secondary_submits_diameter_then_applies_once() {
    let mut h = Harness::from_document(Document::new("native rail input"));
    h.app.controller.begin_builder(lamynus_core::builder::BuilderKind::RingRail).unwrap();
    h.frame(vec![]);
    let p = h.app.view_rects[&ViewId::Perspective].center();
    h.app.transcript.set_draft("Diameter=19");
    h.button(p, PointerButton::Secondary, true);
    h.button(p, PointerButton::Secondary, false);
    assert_eq!(h.app.transcript.draft(), "");
    assert!(h.app.controller.document().entities.is_empty());
    h.button(p, PointerButton::Secondary, true);
    h.button(p, PointerButton::Secondary, false);
    assert_eq!(h.app.controller.document().entities.len(),1);
    assert_eq!(h.app.controller.coordinator().undo_len(),1);
    let Geometry::Curve(Curve::Circle {radius,..}) = &h.app.controller.document().entities.values().next().unwrap().geometry else {panic!("rail")};
    assert!((*radius - 9.5).abs()<1e-8);
}

#[test]
fn surface_sweep_history_right_click_continues_after_rail_selection() {
    let mut document = Document::new("Sweep History");
    let mut ids = Vec::new();
    for end in [[10., 0., 0.], [0., 10., 0.]] {
        let line = Entity::new(
            "curve",
            Geometry::Curve(Curve::Line {
                start: [0., 0., 0.],
                end,
                domain: [0., 10.],
            }),
            None,
        );
        ids.push(line.id);
        document.entities.insert(line.id, line);
    }
    let mut h = Harness::from_document(document);
    h.app.controller.dispatch("LAMYNUS-SURFACE-102", InvocationOrigin::Menu).unwrap();
    h.app.controller.select_objects(&ids).unwrap();
    h.app.controller.refresh_addon_session();
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    h.button(p, PointerButton::Secondary, true);
    h.button(p, PointerButton::Secondary, false);
    assert!(h.app.controller.prompt_text().contains("Flip"), "{}", h.app.controller.prompt_text());
    h.app.transcript.set_draft("F");
    h.button(p, PointerButton::Secondary, true);
    h.button(p, PointerButton::Secondary, false);
    assert!(h.app.controller.prompt_text().contains("Flip=Yes"), "{}", h.app.controller.prompt_text());
    assert_eq!(h.app.transcript.draft(), "");
    h.app.controller.cancel();
    assert_eq!(h.app.controller.document().entities.len(), 2);
}

#[test]
fn surface_every_native_menu_row_can_start_before_picking() {
    let mut h = Harness::from_document(Document::new("Surface menu"));
    let mut failures = Vec::new();
    for binding in lamynus_app::surface_menu::BINDINGS {
        if let Err(why)=h.app.controller.dispatch(binding.feature, InvocationOrigin::Menu) {
            failures.push(format!("{}: {why}",binding.label));
        } else if !h.app.controller.is_running() && h.app.controller.addon_session().is_none() {
            failures.push(binding.label.to_string());
        }
        h.app.controller.cancel();
        h.app.controller.cancel_addon_session();
    }
    assert!(failures.is_empty(),"{failures:?}");
    assert!(h.app.controller.document().entities.is_empty());
}

#[test]
fn surface_right_drag_preserves_draft_and_plane_shortcut() {
    let mut h = Harness::from_document(Document::new("Surface draft"));
    h.app.controller.submit("Plane").unwrap();
    let p = h.app.view_rects[&ViewId::LookingDown].center();
    h.app.transcript.set_draft("C");
    h.button(p,PointerButton::Secondary,true);
    let q=p+Vec2::new(40.,30.);
    h.frame(vec![Event::PointerMoved(q)]);
    h.button(q,PointerButton::Secondary,false);
    assert_eq!(h.app.transcript.draft(),"C");
    h.button(q,PointerButton::Secondary,true);
    h.button(q,PointerButton::Secondary,false);
    assert!(h.app.controller.prompt_text().to_lowercase().contains("center"));
    h.app.controller.cancel();
    assert!(h.app.controller.document().entities.is_empty());
}

#[test]
fn surface_variable_offset_drag_changes_grip_before_commit() {
    use lamynus_scene::camera::Viewport;
    let mut h = Harness::from_document(Document::new("Variable offset"));
    for text in ["Plane", "-5,-5", "10", "10"] {
        h.app.controller.submit(text).unwrap();
    }
    let source = *h.app.controller.document().entities.keys().next().unwrap();
    h.app.controller.select_objects(&[source]).unwrap();
    h.app.controller.submit("VariableOffsetSrf").unwrap();
    h.frame(vec![]);
    let state = &h.app.controller.addon_session().unwrap().reply.state;
    let tip: [f64; 3] = serde_json::from_value(state["_handles"][1].clone()).unwrap();
    let before = state["handles"][0][1].clone();
    let view = ViewId::ThroughFinger;
    let rect = h.app.view_rects[&view];
    let viewport = Viewport {
        origin: [rect.left() as f64, rect.top() as f64],
        size: [rect.width() as f64, rect.height() as f64],
    };
    let camera = &h.app.controller.workspace.views[&view].camera;
    let [x, y] = camera.project(tip, viewport).unwrap().unwrap().screen;
    let p = Pos2::new(x as f32, y as f32);
    let q = p - Vec2::new(0., 24.);
    h.frame(vec![Event::PointerMoved(p)]);
    h.button(p, PointerButton::Primary, true);
    h.frame(vec![Event::PointerMoved(q)]);
    h.button(q, PointerButton::Primary, false);
    let state = &h.app.controller.addon_session().unwrap().reply.state;
    assert!(state["handles"][0][1].is_number(), "{state}");
    assert_ne!(state["handles"][0][1], before, "{state}");
    assert_eq!(h.app.controller.document().entities.len(), 1);
    h.button(q, PointerButton::Secondary, true);
    h.button(q, PointerButton::Secondary, false);
    assert!(h.app.controller.addon_session().is_none(), "{}", h.app.controller.prompt_text());
    h.app.controller.undo().unwrap();
    assert_eq!(h.app.controller.document().entities.len(), 1);
}

#[test]
fn surface_drape_drag_over_visible_scene_is_one_undo() {
    let mut h=Harness::from_document(Document::new("Drape"));
    for text in ["Plane","-10,-10","20","20"] {h.app.controller.submit(text).unwrap();}
    h.app.controller.clear_selection();
    for _ in 0..4 { h.frame(vec![]); }
    h.app.controller.submit("Drape").unwrap();
    h.frame(vec![]);
    let center=h.app.view_rects[&ViewId::LookingDown].center();
    let p=center-Vec2::new(36.,26.);
    let q=center+Vec2::new(36.,26.);
    h.frame(vec![Event::PointerMoved(p)]);
    h.button(p,PointerButton::Primary,true);
    h.frame(vec![Event::PointerMoved(center)]);
    h.frame(vec![Event::PointerMoved(q)]);
    h.button(q,PointerButton::Primary,false);
    assert_eq!(h.app.controller.document().entities.len(),2,"{}",h.app.controller.prompt_text());
    h.app.controller.undo().unwrap();
    assert_eq!(h.app.controller.document().entities.len(),1);
}
