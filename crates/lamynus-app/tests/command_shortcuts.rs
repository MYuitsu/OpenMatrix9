// SPDX-License-Identifier: LGPL-2.1-or-later
//! Enter/Space repeat rules for LAMYNUS-L3-03-10-006.
use eframe::egui::{self, Event, Key, Modifiers, Pos2, Rect, Vec2};
use lamynus_app::session::CmdPhase;
use lamynus_app::ui::MatrixApp;
use lamynus_core::model::Document;

fn screen_rect() -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 720.))
}

fn frames(app: &mut MatrixApp, context: &egui::Context, count: usize) {
    for _ in 0..count {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(screen_rect()),
                events: vec![Event::ModifiersChanged(Modifiers::NONE)],
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
    }
}

fn press(app: &mut MatrixApp, context: &egui::Context, key: Key) {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(screen_rect()),
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    output.textures_delta.clear();
    frames(app, context, 2);
}

fn app_with_a_repeatable_command() -> (MatrixApp, egui::Context) {
    let context = egui::Context::default();
    let mut app = MatrixApp::new(Document::new("shortcuts")).expect("app");
    frames(&mut app, &context, 4);
    app.controller.submit("Point").expect("Point");
    app.controller.submit("0,0,0").expect("point");
    assert!(!app.controller.is_running());
    (app, context)
}

#[test]
fn space_repeats_the_allowlisted_command_when_the_editor_is_idle() {
    let (mut app, context) = app_with_a_repeatable_command();
    // The command line is not editing, so Space is a repeat key, not text.
    context.memory_mut(|m| m.surrender_focus(egui::Id::new("matrix-command-transcript")));
    frames(&mut app, &context, 2);
    press(&mut app, &context, Key::Space);
    assert!(
        app.controller.is_running(),
        "Space restarted the repeatable Point command"
    );
    assert_eq!(app.controller.phase(), CmdPhase::AwaitPoint);
    assert!(app.controller.prompt().starts_with("Location of point"));
    assert!(context.memory(|memory| memory.has_focus(egui::Id::new("matrix-command-transcript"))));
}

#[test]
fn space_while_editing_the_command_line_does_not_repeat() {
    let (mut app, context) = app_with_a_repeatable_command();
    context.memory_mut(|m| m.request_focus(egui::Id::new("matrix-command-transcript")));
    frames(&mut app, &context, 2);
    press(&mut app, &context, Key::Space);
    assert!(
        !app.controller.is_running(),
        "editing Space types a space, it never repeats"
    );
    assert_eq!(app.controller.phase(), CmdPhase::Idle);
}

#[test]
fn escape_aborts_the_running_command_and_keeps_the_document() {
    let context = egui::Context::default();
    let mut app = MatrixApp::new(Document::new("abort")).expect("app");
    frames(&mut app, &context, 4);
    app.controller.submit("Line").expect("Line");
    app.focus_command_editor();
    frames(&mut app, &context, 2);
    assert!(context.memory(|memory| memory.has_focus(egui::Id::new("matrix-command-transcript"))));
    press(&mut app, &context, Key::Escape);
    assert!(!app.controller.is_running(), "Escape aborts the prompt");
    assert_eq!(app.controller.phase(), CmdPhase::Idle);
    assert_eq!(app.controller.prompt(), "Command: ");
    assert!(!context.memory(|memory| memory.has_focus(egui::Id::new("matrix-command-transcript"))));
    assert!(
        app.controller.document().entities.is_empty(),
        "aborting writes no geometry"
    );
    assert_eq!(
        app.controller.coordinator().undo_len(),
        0,
        "and no history entry"
    );
}

fn input_frame(app: &mut MatrixApp, ctx: &egui::Context, events: Vec<Event>) {
    let mut raw = egui::RawInput { screen_rect: Some(screen_rect()), events, ..Default::default() };
    eframe::App::raw_input_hook(app, ctx, &mut raw);
    ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
}

fn enter(pressed: bool) -> Event {
    Event::Key {
        key: Key::Enter, physical_key: Some(Key::Enter), pressed, repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn default_enter_recovers_unpaired_release_and_newline_without_repeating() {
    for echo in [None, Some("\r"), Some("\n"), Some("\r\n")] {
        let ctx = egui::Context::default();
        let mut app = MatrixApp::new(Document::new("Enter")).unwrap();
        frames(&mut app, &ctx, 2);
        app.controller.submit("Line").unwrap();
        app.transcript.set_draft("0,0");
        if let Some(echo) = echo {
            input_frame(&mut app, &ctx, vec![enter(true), Event::Text(echo.into())]);
        }
        input_frame(&mut app, &ctx, vec![enter(false)]);
        assert!(app.transcript.draft().is_empty(), "{echo:?}: {}", app.status_line());
        assert!(app.controller.is_running());
        assert!(app.controller.document().entities.is_empty());
        app.focus_command_editor();
        frames(&mut app, &ctx, 1);
        app.transcript.set_draft("10,5");
        input_frame(&mut app, &ctx, vec![enter(false)]);
        assert_eq!(app.controller.document().entities.len(), 1, "{echo:?}: {}", app.status_line());
        assert!(!app.controller.is_running());
        input_frame(&mut app, &ctx, vec![enter(false)]);
        assert!(!app.controller.is_running(), "stray release must not repeat");
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
}

#[test]
fn default_enter_uses_idle_repeat_only_on_a_new_press() {
    let (mut app, ctx) = app_with_a_repeatable_command();
    ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("matrix-command-transcript")));
    input_frame(&mut app, &ctx, vec![enter(true)]);
    assert_eq!(app.controller.phase(), CmdPhase::AwaitPoint);
    app.transcript.set_draft("10,5");
    input_frame(&mut app, &ctx, vec![enter(true)]);
    input_frame(&mut app, &ctx, vec![enter(false)]);
    assert_eq!(app.transcript.draft(), "10,5");
    input_frame(&mut app, &ctx, vec![enter(true)]);
    input_frame(&mut app, &ctx, vec![enter(false)]);
    assert_eq!(app.controller.document().entities.len(), 2);
    assert!(!app.controller.is_running());
}

#[test]
fn default_enter_does_not_commit_on_focus_ime_or_paste() {
    let ctx = egui::Context::default();
    let mut app = MatrixApp::new(Document::new("Enter guards")).unwrap();
    frames(&mut app, &ctx, 2);
    app.controller.submit("Point").unwrap();
    app.transcript.set_draft("5,6");
    for event in [
        Event::WindowFocused(true),
        Event::Ime(egui::ImeEvent::Commit(String::new())),
        Event::Paste(String::new()),
    ] {
        input_frame(&mut app, &ctx, vec![event, enter(false)]);
        assert!(app.controller.document().entities.is_empty());
        assert_eq!(app.transcript.draft(), "5,6");
    }
    input_frame(&mut app, &ctx, vec![enter(true), enter(false)]);
    assert_eq!(app.controller.document().entities.len(), 1);
    assert!(!app.controller.is_running());
}

#[test]
fn default_enter_submits_the_last_typed_character_in_the_same_frame() {
    for focused in [false, true] {
        let mut app = MatrixApp::new(Document::new("Fast input")).unwrap();
        let ctx = egui::Context::default();
        frames(&mut app, &ctx, 2);
        app.controller.submit("Point").unwrap();
        if focused {
            app.focus_command_editor();
            frames(&mut app, &ctx, 1);
        }
        input_frame(&mut app, &ctx, vec![
            Event::Text("5,6".into()), enter(true), Event::Text("\r".into()), enter(false),
        ]);
        assert_eq!(app.controller.document().entities.len(), 1, "focused {focused}");
        assert!(app.transcript.draft().is_empty());
        assert!(!app.controller.is_running());
    }
}
