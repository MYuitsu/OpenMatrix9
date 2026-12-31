// SPDX-License-Identifier: LGPL-2.1-or-later
use eframe::egui::{self, Event, Modifiers, Pos2, Rect, Vec2};
use lamynus_app::ui::MatrixApp;
use lamynus_app::{
    session::Controller,
    viewport_menu::{DisplayPreset, MenuAction},
};
use lamynus_core::model::Document;
use lamynus_core::{Error, budget::Limits};
use lamynus_scene::workspace::{DisplayMode, ViewId};

fn frame(app: &mut MatrixApp, ctx: &egui::Context, events: Vec<Event>) -> egui::FullOutput {
    frame_size(app, ctx, events, Vec2::new(1280., 900.))
}
fn frame_size(
    app: &mut MatrixApp,
    ctx: &egui::Context,
    events: Vec<Event>,
    size: Vec2,
) -> egui::FullOutput {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    out.textures_delta.clear();
    out
}
fn click(app: &mut MatrixApp, ctx: &egui::Context, pos: Pos2) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}
fn labels(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|shape| {
            if let egui::Shape::Text(t) = &shape.shape {
                Some(t.galley.job.text.clone())
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn title_popup_has_reference_actions_instead_of_the_old_three_entry_stub() {
    let mut app = MatrixApp::new(Document::new("title menu source fixture")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    let before = app.controller.coordinator().snapshot();
    let rect = app.view_rects[&ViewId::LookingDown];
    // Title text is about78logical pixels wide; its separate arrow is next.
    let title = frame(&mut app, &ctx, vec![])
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    // Let the native popup's fade reach full opacity before contrast checks.
    for _ in 0..20 {
        frame(&mut app, &ctx, vec![]);
    }
    let output = frame(&mut app, &ctx, vec![]);
    let menu = labels(&output);
    assert!(
        menu.iter().any(|s| s == "Maximize"),
        "S6 Maximize label missing: {menu:?}"
    );
    let first = menu.iter().position(|s| s == "Maximize").unwrap();
    assert_eq!(
        &menu[first..first + 11],
        &[
            "Maximize",
            "Wireframe",
            "Shaded",
            "Render View",
            "Ghosted",
            "X-Ray",
            "Technical",
            "Artistic",
            "Pen",
            "Art Color",
            "Art Color Wires",
        ]
    );
    assert_eq!(app.controller.workspace.active, ViewId::LookingDown);
    assert_eq!(app.controller.coordinator().snapshot(), before);
    let maximize = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "Maximize" => Some(text),
            _ => None,
        })
        .unwrap();
    let label_color = maximize
        .override_text_color
        .unwrap_or(maximize.fallback_color);
    let style = ctx.style_of(egui::Theme::Light);
    let visuals = &style.visuals;
    assert_eq!(label_color, visuals.text_color());
    assert!(label_color.r() > 180 && label_color.g() > 180 && label_color.b() > 180);
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    frame(&mut app, &ctx, vec![]);
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Key {
                key: egui::Key::E,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text("e".into()),
        ],
    );
    assert_eq!(app.snap_override(), Some(lamynus_scene::osnap::SnapKind::End));
    assert_eq!(app.transcript.draft(), "");
    fn themed_menu(shape: &egui::Shape, point: Pos2, fill: egui::Color32) -> bool {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| themed_menu(shape, point, fill)),
            egui::Shape::Rect(rect) => {
                rect.rect.contains(point)
                    && rect.rect.width() >= 230.
                    && rect.fill == fill
            }
            _ => false,
        }
    }
    assert!(
        output
            .shapes
            .iter()
            .any(|shape| themed_menu(&shape.shape, maximize.visual_bounding_rect().center(), visuals.window_fill)),
        "viewport menu must use the shared window background"
    );
}

#[test]
fn captured_maximize_preserves_model_redo_pending_point_and_all_camera_poses() {
    let mut c = Controller::new(Document::new("captured menu"), Limits::default()).unwrap();
    c.submit("Point").unwrap();
    c.submit("1,2,3").unwrap();
    c.undo().unwrap();
    c.submit("Line").unwrap();
    c.submit("2,3,4").unwrap();
    let before = c.coordinator().snapshot();
    let views = c.workspace.views.clone();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.apply_view_menu(&menu, MenuAction::Maximize).unwrap();
    assert_eq!(c.workspace.maximized, Some(ViewId::LookingDown));
    assert_eq!(c.workspace.active, ViewId::LookingDown);
    for (id, view) in &views {
        assert_eq!(c.workspace.views[id].camera, view.camera);
        assert_eq!(c.workspace.views[id].cplane, view.cplane);
        assert_eq!(c.workspace.views[id].mode, view.mode);
    }
    assert_eq!(c.coordinator().snapshot(), before);
    assert!(c.is_running());
    assert_eq!(
        c.preview([6., 7., 8.]).unwrap(),
        Some(([2., 3., 4.], [6., 7., 8.]))
    );
    let fresh = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.apply_view_menu(&fresh, MenuAction::Maximize).unwrap();
    assert_eq!(c.workspace.maximized, None);
    assert_eq!(c.coordinator().snapshot(), before);
    c.cancel();
    c.redo().unwrap();
    assert_eq!(c.document().entities.len(), 1);
}

#[test]
fn render_plugin_and_unimplemented_modes_refuse_without_changing_any_view_or_model() {
    let mut c = Controller::new(Document::new("mode gate"), Limits::default()).unwrap();
    let before = c.coordinator().snapshot();
    let workspace = c.workspace.clone();
    let menu = c.capture_view_menu(ViewId::SideView).unwrap();
    for mode in [DisplayPreset::Technical, DisplayPreset::ClayooSculpt] {
        assert!(matches!(
            c.apply_view_menu(&menu, MenuAction::Preset(mode)),
            Err(Error::Unsupported(_))
        ));
        assert_eq!(c.workspace, workspace);
        assert_eq!(c.coordinator().snapshot(), before);
    }
}

#[test]
fn foreign_closed_and_replaced_view_capture_rejects_even_with_equal_visible_state() {
    let d = Document::new("view owner");
    let mut first = Controller::new(d.clone(), Limits::default()).unwrap();
    let menu = first.capture_view_menu(ViewId::SideView).unwrap();
    let mut second = Controller::new(d, Limits::default()).unwrap();
    assert!(second.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    let old = first.workspace.views.remove(&ViewId::SideView).unwrap();
    assert!(first.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    first.workspace.views.insert(
        ViewId::SideView,
        lamynus_scene::workspace::ViewState::new(old.id, old.camera, old.cplane),
    );
    let before = first.workspace.clone();
    assert!(first.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    assert_eq!(first.workspace, before);
}

#[test]
fn changed_document_or_target_view_invalidates_popup_without_resetting_prior_state() {
    let mut c = Controller::new(Document::new("menu stale"), Limits::default()).unwrap();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.submit("Point").unwrap();
    c.submit("1,2,3").unwrap();
    let before = c.coordinator().snapshot();
    assert!(c.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    assert_eq!(c.coordinator().snapshot(), before);
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.workspace
        .views
        .get_mut(&ViewId::LookingDown)
        .unwrap()
        .camera
        .zoom(1.5)
        .unwrap();
    let views = c.workspace.clone();
    assert!(c.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    assert_eq!(c.workspace, views);
}

#[test]
fn wireframe_changes_only_captured_view_and_no_op_preserves_revision() {
    use lamynus_scene::workspace::DisplayMode;
    let mut c =
        Controller::new(Document::new("independent view modes"), Limits::default()).unwrap();
    c.workspace
        .views
        .get_mut(&ViewId::LookingDown)
        .unwrap()
        .mode = DisplayMode::Shaded;
    c.workspace
        .views
        .get_mut(&ViewId::Perspective)
        .unwrap()
        .mode = DisplayMode::Shaded;
    let before = c.coordinator().snapshot();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    let neighbor = c.workspace.views[&ViewId::Perspective].clone();
    c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe))
        .unwrap();
    assert_eq!(
        c.workspace.views[&ViewId::LookingDown].mode,
        DisplayMode::Wireframe
    );
    assert_eq!(c.workspace.views[&ViewId::Perspective], neighbor);
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    let workspace = c.workspace.clone();
    c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe))
        .unwrap();
    assert_eq!(c.workspace, workspace);
    assert_eq!(c.coordinator().snapshot(), before);
}

#[test]
fn wireframe_with_exhausted_revision_refuses_before_any_layout_or_camera_change() {
    let mut c =
        Controller::new(Document::new("view revision boundary"), Limits::default()).unwrap();
    c.workspace
        .views
        .get_mut(&ViewId::LookingDown)
        .unwrap()
        .revision = u64::MAX;
    c.workspace
        .views
        .get_mut(&ViewId::LookingDown)
        .unwrap()
        .mode = lamynus_scene::workspace::DisplayMode::Shaded;
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    let before = c.workspace.clone();
    assert!(matches!(
        c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe)),
        Err(Error::Overflow(_))
    ));
    assert_eq!(c.workspace, before);
}

#[test]
fn escape_closes_title_popup_and_preserves_numeric_draft_and_pending_command() {
    use eframe::egui::Key;
    let mut app = MatrixApp::new(Document::new("popup escape")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("Line").unwrap();
    app.transcript.set_draft("0,0,");
    let output = frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    frame(&mut app, &ctx, vec![]);
    assert!(egui::Popup::is_any_open(&ctx));
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.controller.is_running());
    assert_eq!(app.transcript.draft(), "0,0,");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Event::Text("0".into())]);
    assert_eq!(app.transcript.draft(), "0,0,0");
}

#[test]
fn long_title_menu_scrolls_to_last_reference_item_in_a_short_window() {
    let size = Vec2::new(1280., 500.);
    let mut app = MatrixApp::new(Document::new("small viewport menu")).unwrap();
    let ctx = egui::Context::default();
    frame_size(&mut app, &ctx, vec![], size);
    let output = frame_size(&mut app, &ctx, vec![], size);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    let point = Pos2::new(title.right() + 8., rect.top() + 9.);
    for pressed in [true, false] {
        frame_size(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            size,
        );
    }
    let opened = frame_size(&mut app, &ctx, vec![], size);
    let maximum = opened
        .shapes
        .iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = &s.shape {
                (t.galley.job.text == "Maximize").then(|| t.visual_bounding_rect().center())
            } else {
                None
            }
        })
        .unwrap();
    for _ in 0..4 {
        frame_size(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(maximum),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -2000.),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                },
            ],
            size,
        );
    }
    let end = frame_size(&mut app, &ctx, vec![], size);
    let last = end
        .shapes
        .iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = &s.shape {
                (t.galley.job.text == "Viewport Properties..."
                    && s.clip_rect.intersects(t.visual_bounding_rect()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .expect("last S6 menu action clipped/unreachable");
    assert!(last.top() >= 0. && last.bottom() <= size.y);
    assert!(app.controller.document().entities.is_empty());
}

#[test]
fn mismatched_view_key_cannot_redirect_menu_to_a_neighbor() {
    let mut c = Controller::new(Document::new("view table alias"), Limits::default()).unwrap();
    let neighbor = c.workspace.views[&ViewId::LookingDown].clone();
    c.workspace.views.insert(ViewId::SideView, neighbor);
    let before = c.workspace.clone();
    assert!(c.capture_view_menu(ViewId::SideView).is_err());
    assert_eq!(c.workspace, before);
    assert!(c.workspace.toggle_maximize(ViewId::SideView).is_err());
    assert_eq!(c.workspace, before);
}

#[test]
fn layout_roundtrip_keeps_views_exact_but_does_not_revive_a_previous_capture() {
    let mut c = Controller::new(Document::new("layout sequence"), Limits::default()).unwrap();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    let views = c.workspace.views.clone();
    c.workspace.toggle_maximize(ViewId::LookingDown).unwrap();
    c.workspace.toggle_maximize(ViewId::LookingDown).unwrap();
    assert_eq!(c.workspace.views, views);
    assert_eq!(c.workspace.maximized, None);
    let before = c.workspace.clone();
    assert!(c.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    assert_eq!(c.workspace, before);
}

#[test]
fn workspace_snapshot_restore_cannot_revive_a_used_menu() {
    let mut c = Controller::new(Document::new("snapshot rollback"), Limits::default()).unwrap();
    let old = c.workspace.clone();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.workspace.toggle_maximize(ViewId::LookingDown).unwrap();
    c.workspace = old;
    assert!(c.apply_view_menu(&menu, MenuAction::Maximize).is_err());
    c.workspace
        .views
        .get_mut(&ViewId::LookingDown)
        .unwrap()
        .mode = lamynus_scene::workspace::DisplayMode::Shaded;
    let old = c.workspace.clone();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe))
        .unwrap();
    c.workspace = old;
    assert!(
        c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe))
            .is_err()
    );
}

#[test]
fn fresh_layout_clock_with_copied_view_states_cannot_reset_menu_authority() {
    let mut c = Controller::new(Document::new("new layout owner"), Limits::default()).unwrap();
    let old = c.workspace.clone();
    let menu = c.capture_view_menu(ViewId::LookingDown).unwrap();
    c.workspace.toggle_maximize(ViewId::LookingDown).unwrap();
    let mut fresh = lamynus_scene::workspace::Workspace::new();
    fresh.views = old.views;
    fresh.active = old.active;
    fresh.maximized = old.maximized;
    c.workspace = fresh;
    assert!(c.apply_view_menu(&menu, MenuAction::Maximize).is_err());
}

#[test]
fn popup_keyboard_cannot_commit_command_after_tab_reaches_editor() {
    let mut app = MatrixApp::new(Document::new("popup keyboard ownership")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("Point").unwrap();
    app.transcript.set_draft("1,2,3");
    let output = frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    let before = app.controller.coordinator().snapshot();
    for _ in 0..80 {
        frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        if ctx.memory(|m| m.has_focus(egui::Id::new("matrix-command-transcript"))) {
            frame(
                &mut app,
                &ctx,
                vec![Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        assert_eq!(app.controller.coordinator().snapshot(), before);
        assert_eq!(app.transcript.draft(), "1,2,3");
        assert!(app.controller.is_running());
    }
}

#[test]
fn replacing_target_view_dismisses_popup_before_command_input_resumes() {
    let mut app = MatrixApp::new(Document::new("popup target closed")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("Line").unwrap();
    app.transcript.set_draft("0,0,");
    let output = frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    assert!(egui::Popup::is_any_open(&ctx));
    let old = app
        .controller
        .workspace
        .views
        .remove(&ViewId::LookingDown)
        .unwrap();
    app.controller.workspace.views.insert(
        ViewId::LookingDown,
        lamynus_scene::workspace::ViewState::new(old.id, old.camera, old.cplane),
    );
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.controller.document().entities.is_empty());
    assert!(app.controller.is_running());
    assert_eq!(app.transcript.draft(), "0,0,");
}

#[test]
fn keyboard_enter_activates_focused_menu_item_and_returns_to_command_draft() {
    let mut app = MatrixApp::new(Document::new("keyboard menu activation")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("Point").unwrap();
    app.transcript.set_draft("1,2,");
    let output = frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    frame(&mut app, &ctx, vec![]);
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(
        app.controller.workspace.maximized,
        Some(ViewId::LookingDown)
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.controller.is_running());
    assert_eq!(app.transcript.draft(), "1,2,");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Event::Text("3".into())]);
    assert_eq!(app.transcript.draft(), "1,2,3");
    assert!(app.controller.document().entities.is_empty());
}

#[test]
fn outside_canvas_click_only_dismisses_popup_and_preserves_pending_point() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("popup dismissal click")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    app.controller.submit("Point").unwrap();
    app.transcript.set_draft("1,2,3");
    let output = frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let title = output
        .shapes
        .into_iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == "Looking Down"
                    && rect.contains(t.visual_bounding_rect().center()))
                .then(|| t.visual_bounding_rect())
            } else {
                None
            }
        })
        .unwrap();
    click(
        &mut app,
        &ctx,
        Pos2::new(title.right() + 8., rect.top() + 9.),
    );
    let before = app.controller.coordinator().snapshot();
    let outside = app.view_rects[&ViewId::Perspective].center();
    click(&mut app, &ctx, outside);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(app.controller.coordinator().snapshot(), before);
    assert!(app.controller.is_running());
    assert_eq!(app.transcript.draft(), "1,2,3");
    click(&mut app, &ctx, outside);
    assert_eq!(app.controller.document().entities.len(), 1, "{}", app.status_line());
    assert!(!app.controller.is_running());
}

#[test]
fn shaded_switches_only_the_view_mode_and_keeps_the_model_and_journal() {
    let mut c = Controller::new(Document::new("shaded mode"), Limits::default()).unwrap();
    let menu = c.capture_view_menu(ViewId::Perspective).unwrap();
    let before = c.coordinator().snapshot();
    let entities = c.document().entities.clone();
    c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Shaded))
        .unwrap();
    assert_eq!(
        c.workspace.views[&ViewId::Perspective].mode,
        DisplayMode::Shaded
    );
    assert_eq!(c.document().entities, entities);
    assert_eq!(c.coordinator().snapshot(), before);
    let menu = c.capture_view_menu(ViewId::Perspective).unwrap();
    c.apply_view_menu(&menu, MenuAction::Preset(DisplayPreset::Wireframe))
        .unwrap();
    assert_eq!(
        c.workspace.views[&ViewId::Perspective].mode,
        DisplayMode::Wireframe
    );
}

#[test]
fn f7_toggles_only_active_grid_preserving_snap_draft_and_line() {
    let mut app = MatrixApp::new(Document::new("grid")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    let id = ViewId::LookingDown;
    let at = app.view_rects[&id].center();
    click(&mut app, &ctx, at);
    assert_eq!(app.controller.workspace.active, id);
    app.controller.submit("Line").unwrap();
    app.controller.submit("2,3,4").unwrap();
    app.transcript.set_draft("6,7");
    app.focus_command_editor();
    frame(&mut app, &ctx, vec![]);
    let before = app.controller.coordinator().snapshot();
    let views = app.controller.workspace.views.clone();
    let snap = app.controller.grid_snap();
    let key = |pressed, repeat, modifiers| Event::Key {
        key: egui::Key::F7, physical_key: None, pressed, repeat, modifiers,
    };
    frame(&mut app, &ctx, vec![key(true, false, Modifiers::NONE)]);
    frame(&mut app, &ctx, vec![key(true, true, Modifiers::NONE)]);
    frame(&mut app, &ctx, vec![key(false, false, Modifiers::NONE)]);
    for (other, view) in &views {
        let updated = &app.controller.workspace.views[other];
        if *other == id {
            assert!(updated.grid_hidden);
            assert_eq!(updated.camera, view.camera);
            assert_eq!(updated.cplane, view.cplane);
        } else {
            assert_eq!(updated, view);
        }
    }
    frame(&mut app, &ctx, vec![key(true, false, Modifiers::SHIFT), key(false, false, Modifiers::SHIFT)]);
    assert!(app.controller.workspace.views[&id].grid_hidden);
    frame(&mut app, &ctx, vec![key(true, false, Modifiers::NONE)]);
    assert!(!app.controller.workspace.views[&id].grid_hidden);
    assert_eq!(app.controller.grid_snap(), snap);
    assert_eq!(app.transcript.draft(), "6,7");
    assert_eq!(app.controller.coordinator().snapshot(), before);
    assert_eq!(app.controller.preview([6., 7., 8.]).unwrap(), Some(([2., 3., 4.], [6., 7., 8.])));
}

#[test]
fn ghosted_title_click_and_cmd_share_active_view_without_document_edits() {
    let mut app = MatrixApp::new(Document::new("ghosted")).unwrap();
    let ctx = egui::Context::default();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    let rect = app.view_rects[&ViewId::LookingDown];
    let label = |app: &mut MatrixApp, name: &str| {
        frame(app, &ctx, vec![]).shapes.into_iter().find_map(|s| {
            if let egui::Shape::Text(t) = s.shape {
                (t.galley.job.text == name && rect.contains(t.visual_bounding_rect().center()))
                    .then(|| t.visual_bounding_rect())
            } else { None }
        }).unwrap()
    };
    let before = app.controller.coordinator().snapshot();
    let title = label(&mut app, "Looking Down");
    click(&mut app, &ctx, Pos2::new(title.right() + 8., rect.top() + 9.));
    for _ in 0..10 { frame(&mut app, &ctx, vec![]); }
    let ghosted = label(&mut app, "Ghosted");
    click(&mut app, &ctx, ghosted.center());
    let c = &mut app.controller;
    assert_eq!(c.workspace.views[&ViewId::LookingDown].mode, DisplayMode::Ghosted);
    assert_eq!(c.workspace.views[&ViewId::Perspective].mode, DisplayMode::Wireframe);
    c.submit("Shaded").unwrap();
    c.submit("gHoStEd").unwrap();
    let mode = c.workspace.views[&c.workspace.active].mode;
    assert!(MenuAction::Preset(DisplayPreset::Ghosted).is_checked(mode));
    c.submit("Wireframe").unwrap();
    assert_eq!(c.workspace.views[&c.workspace.active].mode, DisplayMode::Wireframe);
    c.submit("ShowGrid").unwrap();
    assert!(c.workspace.views.values().all(|v| v.grid_hidden));
    assert_eq!(c.coordinator().snapshot(), before);
}

#[test]
fn display_sidebar_grid_dial_dropdown_and_typed_mode() {
    let mut app = MatrixApp::new(Document::new("display controls")).unwrap();
    let ctx = egui::Context::default();
    let label = |app: &mut MatrixApp, name: &str| {
        for _ in 0..5 { frame(app, &ctx, vec![]); }
        frame(app, &ctx, vec![]).shapes.into_iter().find_map(|s| match s.shape {
            egui::Shape::Text(t) if t.galley.job.text == name => Some(t.visual_bounding_rect().center()),
            _ => None,
        }).unwrap_or_else(|| panic!("missing {name}"))
    };
    let mode = label(&mut app, "Wireframe");
    let mut row: Vec<_> = app.rail_icon_rects.iter()
        .filter(|r| r.center().y < mode.y && r.center().y > mode.y - 32.)
        .map(|r| r.center()).collect();
    row.sort_by(|a,b| a.x.total_cmp(&b.x));
    assert_eq!(row.len(), 11);
    let id = app.controller.workspace.active;
    click(&mut app, &ctx, row[0]);
    assert!(app.controller.workspace.views.values().all(|v| v.grid_hidden));
    click(&mut app, &ctx, row[8]);
    assert_eq!(app.controller.workspace.views[&id].mode, DisplayMode::Ghosted);
    let mode = label(&mut app, "Ghosted");
    click(&mut app, &ctx, mode);
    let render = label(&mut app, "Render View");
    click(&mut app, &ctx, render);
    assert_eq!(app.controller.workspace.views[&id].mode, DisplayMode::Rendered);
    let mode = label(&mut app, "Render View");
    click(&mut app, &ctx, mode);
    let shaded = label(&mut app, "Shaded");
    click(&mut app, &ctx, shaded);
    assert_eq!(app.controller.workspace.views[&id].mode, DisplayMode::Shaded);
    click(&mut app, &ctx, row[0]);
    assert!(app.controller.workspace.views.values().all(|v| !v.grid_hidden));
    let editor = app.command_input_rect().unwrap().center();
    click(&mut app, &ctx, editor);
    frame(&mut app, &ctx, vec![Event::Text("Ghosted".into())]);
    frame(&mut app, &ctx, vec![Event::Key {
        key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(app.controller.workspace.views[&id].mode, DisplayMode::Ghosted);
    assert_eq!(app.controller.coordinator().undo_len(), 0);
}

#[test]
fn ghosted_gpu_reveals_rear_box_and_f7_removes_only_the_target_grid() {
    use lamynus_core::{geometry::{Geometry, Mesh}, model::Entity};
    use lamynus_scene::camera::{Camera, Viewport};

    let mut doc = Document::new("Ghosted GPU");
    for (label, x, y, z, w, h) in [
        ("rear", 0., 1.234, 0., 4., 5.),
        ("front", -1., -2., 8., 6., 4.),
    ] {
        let mesh = Mesh {
            vertices: [z, z + 2.].into_iter().flat_map(|z| [
                [x, y, z], [x + w, y, z], [x + w, y + h, z], [x, y + h, z],
            ]).collect(),
            faces: vec![
                vec![3,2,1,0], vec![4,5,6,7], vec![0,1,5,4],
                vec![1,2,6,5], vec![2,3,7,6], vec![3,0,4,7],
            ],
            normals: vec![], colors: vec![], corner_uvs: vec![],
        };
        let entity = Entity::new(label, Geometry::Mesh(mesh), doc.current_layer);
        doc.entities.insert(entity.id, entity);
    }
    let mut app = MatrixApp::new(doc).unwrap();
    let before = app.controller.coordinator().snapshot();
    let id = ViewId::Perspective;
    let view = app.controller.workspace.views.get_mut(&id).unwrap();
    view.camera = Camera::orthographic([2., 1.234, 50.], [2., 1.234, 5.], [0., 1., 0.], 14.).unwrap();
    let camera = view.camera.clone();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/logs");
    std::fs::create_dir_all(&dir).unwrap();
    let capture = |app: &mut MatrixApp, name: &str| {
        let path = dir.join(format!("viewport-{name}.png"));
        lamynus_app::ui_replay::screenshot(app, [1280., 900.], 1., 12, &path).unwrap();
        image::open(path).unwrap().to_rgb8()
    };
    let ctx = egui::Context::default();
    // Initialize the dock layout before comparing screenshots.
    for _ in 0..4 { frame(&mut app, &ctx, vec![]); }
    let with_grid = capture(&mut app, "grid");
    let initial_rect = app.view_rects[&id];
    let keys = [true, false].map(|pressed| Event::Key {
        key: egui::Key::F7, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE,
    });
    frame(&mut app, &ctx, keys.to_vec());
    let wire = capture(&mut app, "wire");
    let changes = |rect: Rect, a: &image::RgbImage, b: &image::RgbImage| {
        let r = rect.shrink(32.);
        (r.top() as u32..r.bottom() as u32).flat_map(|y| {
            (r.left() as u32..r.right() as u32).map(move |x| (x, y))
        }).filter(|&(x,y)| a.get_pixel(x,y) != b.get_pixel(x,y)).count()
    };
    let rect = app.view_rects[&id];
    assert_eq!(rect, initial_rect);
    let count = changes(rect, &with_grid, &wire);
    assert!(count > 100, "F7 should hide the grid, {count} pixels changed");
    assert_eq!(changes(app.view_rects[&ViewId::LookingDown], &with_grid, &wire), 0);
    app.controller.submit("Shaded").unwrap();
    let shaded = capture(&mut app, "shaded");
    app.controller.submit("Ghosted").unwrap();
    let ghost = capture(&mut app, "ghosted");
    let sample = |img: &image::RgbImage, p| {
        let vp = Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let [x,y] = camera.project(p, vp).unwrap().unwrap().screen;
        img.get_pixel(x as u32, y as u32).0.iter().map(|v| u16::from(*v)).sum::<u16>()
    };
    let face = [1.1, 0.3, 10.];
    let edge = [1.731, 1.234, 2.];
    let intensities = [&wire, &ghost, &shaded].map(|img| sample(img, face));
    eprintln!("F7 changed {count} pixels, wire/ghost/shaded face sums {intensities:?}");
    assert!(intensities[0] < intensities[1] && intensities[1] < intensities[2]);
    assert_eq!(sample(&shaded, edge), sample(&shaded, face));
    // Compare the edge with the interior of the same overlapping surfaces.
    let inside = [1.731, 1.55, 2.];
    assert_ne!(sample(&ghost, edge), sample(&ghost, inside));
    let mut images = vec![shaded, ghost];
    for command in ["XRay", "Plastic", "ShinyPlastic", "Ice", "Artistic", "FalseObject", "RenderView"] {
        app.controller.submit(command).unwrap();
        let image = capture(&mut app, command);
        for previous in &images {
            assert!(changes(rect, previous, &image) > 500, "no distinct shading for {command}");
        }
        assert_eq!(changes(app.view_rects[&ViewId::LookingDown], &wire, &image), 0);
        images.push(image);
    }
    assert_eq!(app.controller.coordinator().snapshot(), before);
}

#[test]
fn display_aliases_and_menu_share_active_view_only() {
    use DisplayPreset as P;
    let mut c = Controller::new(Document::new("display aliases"), Limits::default()).unwrap();
    let before = c.coordinator().snapshot();
    let active = c.workspace.active;
    let views = c.workspace.views.clone();
    for (command, preset, mode) in [
        ("Ghost", P::Ghosted, DisplayMode::Ghosted),
        ("X-Ray", P::XRay, DisplayMode::XRay),
        ("Plastic", P::Plastic, DisplayMode::Plastic),
        ("ShinyPlastic", P::ShinyPlastic, DisplayMode::ShinyPlastic),
        ("Ice", P::Ice, DisplayMode::Ice),
        ("Aristic", P::Artistic, DisplayMode::Artistic),
        ("FalseObject", P::FalseObject, DisplayMode::FalseObject),
        ("RenderView", P::Rendered, DisplayMode::Rendered),
    ] {
        c.submit(command).unwrap();
        assert_eq!(c.workspace.views[&active].mode, mode);
        let action = MenuAction::Preset(preset);
        assert!(action.is_checked(mode));
        c.submit("Wireframe").unwrap();
        let menu = c.capture_view_menu(active).unwrap();
        c.apply_view_menu(&menu, action).unwrap();
        assert_eq!(c.workspace.views[&active].mode, mode);
        for (id, old) in &views {
            if *id != active { assert_eq!(c.workspace.views[id], *old); }
        }
        assert_eq!(c.coordinator().snapshot(), before);
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn false_object_marks_surface_and_unsealed_mesh_beside_closed_brep() {
    use lamynus_core::{geometry::{Geometry, Mesh, NurbsSurface}, model::Entity};
    use lamynus_scene::camera::Camera;
    let mut doc = Document::with_template_tolerance("diagnostic");
    let surface = NurbsSurface {
        degree: [1,1], size: [2,2],
        poles: vec![[-7.,-1.,0.],[-7.,1.,0.],[-5.,-1.,0.],[-5.,1.,0.]],
        weights: vec![1.;4], knots: [vec![0.,0.,1.,1.],vec![0.,0.,1.,1.]],
        domain: [[0.,1.];2], periodic: [false;2], reversed: false,
    };
    let mesh = Mesh { vertices: vec![[-1.,-1.,0.],[1.,-1.,0.],[0.,1.,0.]],
        faces: vec![vec![0,1,2]], normals: vec![], colors: vec![], corner_uvs: vec![] };
    for geometry in [Geometry::Surface(surface), Geometry::Mesh(mesh)] {
        let entity = Entity::new("open",geometry,doc.current_layer);
        doc.entities.insert(entity.id,entity);
    }
    let mut app = MatrixApp::new(doc).unwrap();
    use lamynus_core::budget::{Usage, memory::MemoryClass};
    use lamynus_kernel::creation;
    let limits = Limits::default();
    let shell = creation::pipe_miter_polyline(
        &[[-4.1,0.,-0.45],[-1.9,0.,0.45]], 0.9, false, creation::DEFAULT_DEFLECTION_MM, &limits,
    ).unwrap();
    let health = creation::measure(&shell, &limits).unwrap();
    assert!(!health.closed && health.naked_edges > 0);
    let bytes = shell.storage_usage(&limits).unwrap().bytes;
    let mut memory = app.controller.coordinator().reserve_external_memory(MemoryClass::Kernel, bytes, None).unwrap();
    memory.set_allocated_bytes(bytes).unwrap();
    let source = app.controller.coordinator().register_reserved_brep_candidate(shell, &mut memory, Usage::default()).unwrap();
    let entity = Entity::new("uncapped pipe", Geometry::Brep(source), None);
    app.controller.commit_entity_reserved_brep("test", "open shell", entity, &mut memory).unwrap();
    app.controller.solid_sphere_points([6.,0.,0.],1.5).unwrap();
    let id = app.controller.workspace.active;
    let view = app.controller.workspace.views.get_mut(&id).unwrap();
    view.camera = Camera::orthographic([0.,0.,50.],[0.;3],[0.,1.,0.],16.).unwrap();
    view.grid_hidden = true;
    let before = app.controller.coordinator().snapshot();
    app.controller.submit("FalseObject").unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/logs/viewport-open-closed.png");
    lamynus_app::ui_replay::screenshot(&mut app,[1280.,900.],1.,16,&path).unwrap();
    let image = image::open(path).unwrap().to_rgb8();
    let rect = app.view_rects[&id];
    for (x, closed) in [(-6.,false),(-3.,false),(0.,false),(6.,true)] {
        let point = rect.center() + Vec2::new(x,0.) * (rect.height()/16.);
        let mut pixels = 0;
        for dx in -11..=11 {
            for dy in -11..=11 {
                let [r,g,b] = image.get_pixel((point.x as i32+dx) as u32,(point.y as i32+dy) as u32).0;
                if if closed { g > r && b > r && r > 10 } else { r > 50 && g < r/3 && b < r/3 } { pixels += 1; }
            }
        }
        assert!(pixels>160, "diagnostic at x={x}: {pixels} pixels");
    }
    assert_eq!(app.controller.coordinator().snapshot(),before);
}

#[cfg(feature = "occt-brep")]
#[test]
fn material_views_on_curved_solids_keep_independent_grid_and_camera() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("Materials")).unwrap();
    app.controller.solid_sphere_points([-3., 0., 0.], 4.).unwrap();
    app.controller.solid_sphere_points([3., 0., -1.], 3.5).unwrap();
    let before = app.controller.coordinator().snapshot();
    let camera = app.controller.workspace.views[&ViewId::Perspective].camera.clone();
    use DisplayPreset as P;
    for (file, presets) in [
        ("viewport-materials.png", [P::Plastic, P::Rendered, P::Ice, P::ShinyPlastic]),
        ("viewport-inspection.png", [P::Ghosted, P::XRay, P::Artistic, P::FalseObject]),
    ] {
        let threshold = if presets[0] == P::Ghosted { 40 } else { 100 };
        let views = [ViewId::LookingDown, ViewId::Perspective, ViewId::ThroughFinger, ViewId::SideView];
        for (id, preset) in views.into_iter().zip(presets) {
            let view = app.controller.workspace.views.get_mut(&id).unwrap();
            view.camera = camera.clone();
            view.camera.fit_bounds([0.;3], 7.5, 1.2, 1.05).unwrap();
            view.grid_hidden = id != ViewId::Perspective;
            let capture = app.controller.capture_view_menu(id).unwrap();
            app.controller.apply_view_menu(&capture, MenuAction::Preset(preset)).unwrap();
        }
        let views = app.controller.workspace.views.clone();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/logs").join(file);
        lamynus_app::ui_replay::screenshot(&mut app,[1440.,960.],1.,18,&path).unwrap();
        let image = image::open(path).unwrap().to_rgb8();
        for id in ViewId::ALL {
            let rect = app.view_rects[&id];
            let p = rect.center();
            let colored = (-60..60).flat_map(|dy| (-110..110).map(move |dx| (dx,dy)))
                .filter(|(dx,dy)| image.get_pixel((p.x as i32+dx) as u32,(p.y as i32+dy) as u32).0[1] > threshold)
                .count();
            assert!(colored > 1000, "missing faces in {id:?}");
            assert_eq!(app.controller.workspace.views[&id], views[&id]);
        }
    }
    assert_eq!(app.controller.coordinator().snapshot(),before);
}
