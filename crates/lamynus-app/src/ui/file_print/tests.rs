// SPDX-License-Identifier: LGPL-2.1-or-later
use super::super::test_mouse::{click, render, settle};
use super::*;
use crate::viewport_capture::PrintOptions;
use egui::{Event, PointerButton};
#[test]
fn file_print_in_place_crop_keeps_top_down_rgba_and_gray_alpha() {
    let opts = PrintOptions {
        area: PrintArea::Window([0.25, 0.25, 1., 0.75]),
        ..Default::default()
    };
    let mut pixels: Vec<u8> = (0..16).flat_map(|v| [v, 0, 0, 192]).collect();
    assert_eq!(opts.prepare([4, 4], &mut pixels).unwrap(), [3, 2]);
    assert_eq!(
        pixels.chunks_exact(4).map(|p| p[0]).collect::<Vec<_>>(),
        [5, 6, 7, 9, 10, 11]
    );
    let mut gray = PrintOptions {
        grayscale: true,
        ..Default::default()
    };
    gray.prepare([3, 2], &mut pixels).unwrap();
    assert_eq!(pixels[20..], [3, 3, 3, 192]);
    gray.area = PrintArea::Window([0.1, 0., 0.1, 1.]);
    assert!(gray.prepare([3, 2], &mut pixels).is_err());
}
#[test]
fn file_print_menu_reverse_window_drag_cancel_cmd_and_shortcut() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("Print")).unwrap();
    let ctx = egui::Context::default();
    settle(&mut app, &ctx);
    let before = app.controller.document().clone();
    let tab = app.top_menu_rect(0).unwrap().center();
    click(&mut app, &ctx, tab);
    let at = app.rail_icon_rects[app.controller.recent().len() + 2 + 12].center();
    click(&mut app, &ctx, at);
    assert!(app.print_setup_open(), "{}", app.transcript.history());
    let hit = |app: &mut MatrixApp, key: &str| {
        let p = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new(("print", key))))
            .unwrap()
            .center();
        click(app, &ctx, p);
    };
    hit(&mut app, "Looking Down");
    hit(&mut app, "gray");
    hit(&mut app, "Window");
    assert!(!app.print_setup_open() && app.print_active());
    let r = app.view_rects[&ViewId::LookingDown];
    let a = r.lerp_inside(Vec2::splat(0.75));
    let b = r.lerp_inside(Vec2::splat(0.25));
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    render(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(a), button(a, true)],
    );
    render(&mut app, &ctx, vec![Event::PointerMoved(b)]);
    render(&mut app, &ctx, vec![button(b, false)]);
    settle(&mut app, &ctx);
    assert!(app.print_setup_open());
    let opts = &app.controller.view_capture.as_ref().unwrap().print_options;
    assert!(opts.grayscale);
    let PrintArea::Window(f) = opts.area else {
        panic!()
    };
    for (a, b) in f.into_iter().zip([0.25, 0.25, 0.75, 0.75]) {
        assert!((a - b).abs() < 1e-5);
    }
    hit(&mut app, "cancel");
    assert!(!app.print_active());
    app.transcript.set_draft("_Print");
    app.submit_draft();
    assert!(app.print_setup_open());
    app.controller.submit("Extents").unwrap();
    assert_eq!(
        app.controller
            .view_capture
            .as_ref()
            .unwrap()
            .print_options
            .area,
        PrintArea::Extents
    );
    app.controller.submit("Cancel").unwrap();
    settle(&mut app, &ctx);
    render(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::P,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                command: true,
                ..Modifiers::NONE
            },
        }],
    );
    assert!(app.print_setup_open());
    assert_eq!(*app.controller.document(), before);
    assert!(app.controller.selected().is_empty());
}
