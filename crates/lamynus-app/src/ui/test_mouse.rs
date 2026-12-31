// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
#[cfg(all(windows, feature = "occt-brep", feature = "test-fixtures"))]
mod upper;
use egui::{Event, PointerButton};
pub(super) fn render(app: &mut MatrixApp, ctx: &egui::Context, events: Vec<Event>) {
    let raw = menu_test_input(events);
    let dpi = raw.viewports[&egui::ViewportId::ROOT].native_pixels_per_point;
    ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
    if let Some(scale) = dpi {
        assert!((ctx.pixels_per_point() - scale).abs() < 1e-5);
    }
}
pub(super) fn settle(app: &mut MatrixApp, ctx: &egui::Context) {
    for _ in 0..5 {
        render(app, ctx, vec![]);
    }
}
pub(super) fn click(app: &mut MatrixApp, ctx: &egui::Context, pos: Pos2) {
    press(app, ctx, pos, PointerButton::Primary);
}
pub(super) fn press(app: &mut MatrixApp, ctx: &egui::Context, pos: Pos2, button: PointerButton) {
    render(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        render(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    settle(app, ctx);
}

pub(super) fn utility(app: &mut MatrixApp, ctx: &egui::Context, index: usize) {
    settle(app, ctx);
    let tab = app.top_menu_rect(2).unwrap().center();
    click(app, ctx, tab);
    let key = egui::Id::new(("main-menu-page", "Utilities")).with(index / 20);
    let page = ctx.data(|d| d.get_temp::<Rect>(key)).unwrap().center();
    click(app, ctx, page);
    let at = app.rail_icon_rects[app.controller.recent().len() + 2 + index % 20].center();
    click(app, ctx, at);
}

#[test]
fn transform_pick_later_viewport_click_and_right_confirm_create_linked_cage() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("Cage Edit")).unwrap();
    let ctx = egui::Context::default();
    for cmd in ["Line", "-4,-3,-1", "4,3,1"] {
        app.controller.submit(cmd).unwrap();
    }
    let before = app.controller.document().entities.clone();
    let id = *before.keys().next().unwrap();
    app.controller.select_objects(&[]).unwrap();
    app.controller.submit("CageEdit BoundingBox").unwrap();
    settle(&mut app, &ctx);
    let p = app.view_rects[&ViewId::LookingDown].center();
    click(&mut app, &ctx, p);
    assert!(
        app.controller.selected().contains(&id),
        "{}",
        app.transcript.history()
    );
    press(&mut app, &ctx, p, PointerButton::Secondary);
    assert_eq!(app.controller.top11_grip_handles().unwrap().len(), 8);
    assert_eq!(app.controller.document().entities.len(), 2);
    app.controller.undo().unwrap();
    assert_eq!(
        app.controller.document().entities[&id].geometry,
        before[&id].geometry
    );
    assert_eq!(app.controller.document().entities.len(), 1);
}

/// Launch the catalog key, then its button, then the actual item just recorded.
/// Every route starts with the same model and selection, even for replacement edits.
pub(super) fn utility_routes(
    app: &mut MatrixApp,
    ctx: &egui::Context,
    slot: usize,
    prepare: impl Fn(&mut MatrixApp),
    complete: impl Fn(&mut MatrixApp),
    verify: impl Fn(&MatrixApp),
) {
    let key = crate::menu_catalog::UTILITIES[slot];
    let before = app.controller.document().entities.clone();
    let undo = app.undo_len();
    for route in ["CMD", "Menu", "History"] {
        app.controller.clear_selection();
        prepare(app);
        settle(app, ctx);
        let n = app.controller.recent().len();
        match route {
            "CMD" => app
                .controller
                .submit(key)
                .unwrap_or_else(|e| panic!("{key}: {e}")),
            "Menu" => utility(app, ctx, slot),
            _ => repeat_utility(app, ctx, slot),
        }
        complete(app);
        assert!(
            !app.controller.is_running(),
            "{key} {route}: {}",
            app.controller.prompt_text()
        );
        assert_eq!(
            app.controller.recent().len(),
            (n + 1).min(9),
            "{key} {route}"
        );
        assert_eq!(
            app.controller.recent().back().unwrap(),
            key,
            "{key} {route}"
        );
        verify(app);
        assert_eq!(app.undo_len(), undo + 1, "{key} {route}");
        let result = app.controller.document().entities.clone();
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities, before);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document().entities, result);
        app.controller.undo().unwrap();
        eprintln!("checked {key} {route}");
    }
}

pub(super) fn repeat_utility(app: &mut MatrixApp, ctx: &egui::Context, slot: usize) {
    settle(app, ctx);
    let recent = app.controller.recent();
    assert_eq!(
        recent.back().map(String::as_str),
        Some(crate::menu_catalog::UTILITIES[slot])
    );
    let pos = app.rail_icon_rects[recent.len() - 1].center();
    click(app, ctx, pos);
}

#[test]
fn utility_routes_selection_reports_and_edits() {
    use lamynus_core::{
        geometry::{Curve, Geometry},
        model::Entity,
        surface_kernel,
    };
    let mut d = Document::with_template_tolerance("Utility source");
    let edge = Entity::new(
        "line",
        Geometry::Curve(Curve::Line {
            start: [1., 2., 1.],
            end: [4., 6., 1.],
            domain: [0., 5.],
        }),
        d.current_layer,
    );
    let point = Entity::new("point", Geometry::Point([2., 4., 6.]), d.current_layer);
    let plane = Entity::new(
        "plane",
        Geometry::Surface(
            surface_kernel::plane(
                [0.; 3],
                [1., 0., 0.],
                [0., 1., 0.],
                8.,
                6.,
                &Limits::default(),
            )
            .unwrap(),
        ),
        d.current_layer,
    );
    let (line, p, s) = (edge.id, point.id, plane.id);
    for e in [edge, point, plane] {
        d.entities.insert(e.id, e);
    }
    let mut app = MatrixApp::new(d).unwrap();
    let ctx = egui::Context::default();
    let pick = |id| move |app: &mut MatrixApp| app.controller.select_objects(&[id]).unwrap();
    utility_routes(
        &mut app,
        &ctx,
        0,
        pick(line),
        |app| {
            app.controller.submit("Flip").unwrap();
            app.controller.submit("").unwrap();
        },
        |app| {
            let Geometry::Curve(c) = &app.controller.document().entities[&line].geometry else {
                panic!()
            };
            assert_eq!(
                lamynus_core::curve_ops::point_at(c, 0., &Limits::default()).unwrap(),
                [4., 6., 1.]
            );
        },
    );
    utility_routes(
        &mut app,
        &ctx,
        10,
        pick(p),
        |app| {
            app.controller.submit("Axes=XZ").unwrap();
            app.controller.submit("MoveToZero").unwrap();
        },
        |app| {
            assert_eq!(
                app.controller.document().entities[&p]
                    .placement
                    .point([2., 4., 6.])
                    .unwrap(),
                [0., 4., 0.]
            )
        },
    );
    utility_routes(
        &mut app,
        &ctx,
        11,
        |app| app.controller.select_objects(&[p, s]).unwrap(),
        |_| {},
        |app| assert_eq!(app.controller.document().groups.len(), 1),
    );
    app.controller.redo().unwrap();
    utility_routes(
        &mut app,
        &ctx,
        12,
        pick(p),
        |_| {},
        |app| assert!(app.controller.document().groups.is_empty()),
    );
    app.controller.undo().unwrap();
    utility_routes(
        &mut app,
        &ctx,
        18,
        pick(s),
        |_| {},
        |app| {
            let mesh = app
                .controller
                .document()
                .entities
                .values()
                .find_map(|e| {
                    if let Geometry::Mesh(m) = &e.geometry {
                        Some(m)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert!(!mesh.faces.is_empty());
            for i in 0..3 {
                let lo = mesh
                    .vertices
                    .iter()
                    .map(|p| p[i])
                    .fold(f64::INFINITY, f64::min);
                let hi = mesh
                    .vertices
                    .iter()
                    .map(|p| p[i])
                    .fold(f64::NEG_INFINITY, f64::max);
                assert!((hi - lo - [8., 6., 0.][i]).abs() < 1e-6);
            }
        },
    );
    for slot in [1, 2] {
        let key = crate::menu_catalog::UTILITIES[slot];
        for route in ["CMD", "Menu", "History"] {
            app.controller.select_objects(&[p]).unwrap();
            let n = app.transcript.history().len();
            match route {
                "CMD" => app.controller.submit(key).unwrap(),
                "Menu" => utility(&mut app, &ctx, slot),
                _ => repeat_utility(&mut app, &ctx, slot),
            }
            let text = app
                .controller
                .take_measurement_label()
                .unwrap_or_else(|| app.transcript.history()[n..].to_string());
            assert!(
                text.contains(if slot == 1 {
                    "0 bad objects"
                } else {
                    "0 invalid"
                }),
                "{key} {route}: {text}"
            );
            assert_eq!(app.controller.recent().back().unwrap(), key);
            assert_eq!(app.undo_len(), 0);
        }
    }
}

#[test]
fn utility_routes_reduce_mesh() {
    use lamynus_core::{geometry::Geometry, model::Entity};
    let mut doc = Document::with_template_tolerance("reduce mesh");
    let mesh = lamynus_core::settings::sphere([0.; 3], 6., 32).unwrap();
    let count = mesh.faces.len();
    let e = Entity::new("sphere", Geometry::Mesh(mesh), doc.current_layer);
    let id = e.id;
    doc.entities.insert(id, e);
    let mut app = MatrixApp::new(doc).unwrap();
    let ctx = egui::Context::default();
    utility_routes(
        &mut app,
        &ctx,
        19,
        |app| app.controller.select_objects(&[id]).unwrap(),
        |app| {
            app.controller.submit("Percent=50").unwrap();
            app.controller.submit("").unwrap();
            let start = std::time::Instant::now();
            while app.controller.reduce_mesh_worker_pending() {
                assert!(start.elapsed().as_secs() < 60);
                if let Some(r) = app.controller.poll_reduce_mesh() {
                    r.unwrap();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        },
        |app| {
            let Geometry::Mesh(mesh) = &app.controller.document().entities[&id].geometry else {
                panic!()
            };
            mesh.validate(&Limits::default()).unwrap();
            assert!(mesh.faces.len() < count && mesh.faces.len() > count / 4);
        },
    );
}
