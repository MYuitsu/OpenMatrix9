// SPDX-License-Identifier: LGPL-2.1-or-later
use super::super::test_mouse::{click, render, settle};
use super::*;
use crate::file_lifecycle::FilePhase;
use egui::Event;
use lamynus_core::{
    gem::{GemSpec, gem_entity, gem_record_in},
    geometry::Transform,
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("lamynus-library-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }
    fn app(&self) -> MatrixApp {
        let mut doc = Document::with_template_tolerance("Test");
        let mut stone = gem_entity(
            "Round",
            &GemSpec::round(6.5, 3.95).unwrap(),
            doc.current_layer,
        )
        .unwrap();
        stone.placement = Transform::translation([4., 5., 6.]);
        doc.entities.insert(stone.id, stone);
        let mut app = MatrixApp::new(doc).unwrap();
        app.user_library.root = self.0.clone();
        app.user_library.folder = self.0.clone();
        app.user_library.size = 90.;
        app
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(feature = "test-fixtures")]
#[test]
fn upper_palette_routes_user_library() {
    let fixture = Fixture::new();
    for (slot, key, add) in [(8, "FileUserLibrary", false), (9, "FileUserLibraryAdd", true)] {
        for route in ["CMD", "Menu", "History"] {
            let mut app = fixture.app();
            let ctx = egui::Context::default();
            if route == "History" {
                app.controller.test_seed_recent_session(key);
            }
            settle(&mut app, &ctx);
            let before = app.controller.document().entities.clone();
            if route == "CMD" {
                app.transcript.set_draft(key);
                app.submit_draft();
            } else {
                let index = if route == "Menu" {
                    let tab = app.top_menu_rect(0).unwrap().center();
                    click(&mut app, &ctx, tab);
                    2 + slot
                } else {
                    assert_eq!(app.controller.recent().back().map(String::as_str), Some(key));
                    0
                };
                let at = app.rail_icon_rects[index].center();
                click(&mut app, &ctx, at);
            }
            assert!(app.user_library.open, "{key} on {route}");
            assert_eq!(app.user_library.add, add);
            assert_eq!(app.user_library.folder, fixture.0);
            assert_eq!(app.controller.document().entities, before);
        }
    }
}

fn hit(app: &mut MatrixApp, ctx: &egui::Context, key: &str) {
    let at = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new(("user-library", key))))
        .unwrap_or_else(|| panic!("missing {key}, error {:?}", app.user_library.error))
        .center();
    click(app, ctx, at);
}
fn enter(app: &mut MatrixApp, ctx: &egui::Context, key: &str, text: &str) {
    hit(app, ctx, key);
    render(app, ctx, vec![Event::Paste(text.into())]);
    settle(app, ctx);
}
fn await_preview(app: &mut MatrixApp, ctx: &egui::Context) {
    let start = std::time::Instant::now();
    while app.user_library.worker.is_some() {
        assert!(start.elapsed().as_secs() < 40);
        render(app, ctx, vec![]);
    }
    settle(app, ctx);
}

#[test]
fn user_library_file_buttons_category_add_filter_import_undo_redo() {
    let tmp = Fixture::new();
    let mut app = tmp.app();
    let ctx = egui::Context::default();
    settle(&mut app, &ctx);
    let original = app.controller.document().clone();
    let tab = app.top_menu_rect(0).unwrap().center();
    click(&mut app, &ctx, tab);
    let add = app.rail_icon_rects[2 + 9].center();
    click(&mut app, &ctx, add);
    assert!(app.user_library.open && app.user_library.add);
    enter(&mut app, &ctx, "category", "Đá chủ");
    hit(&mut app, &ctx, "create");
    assert_eq!(app.user_library.folder, tmp.0.join("Đá chủ"));
    enter(&mut app, &ctx, "name", "Mẫu 6");
    hit(&mut app, &ctx, "save");
    let path = tmp.0.join("Đá chủ/Mẫu 6.lamx");
    assert!(path.is_file(), "{:?}", app.user_library.error);
    await_preview(&mut app, &ctx);
    assert_eq!(*app.controller.document(), original);
    assert!(app.controller.active_file_path().is_none());
    assert_eq!(app.controller.coordinator().undo_len(), 0);
    let preview = app.user_library.previews[&0].as_ref().unwrap();
    assert_eq!(preview.count, 1);
    assert!(preview.gems.contains("6.5") && !preview.lines.is_empty());
    app.user_library.open = false;
    app.user_library.folder = tmp.0.clone();
    settle(&mut app, &ctx);
    let library = app.rail_icon_rects[2 + 8].center();
    click(&mut app, &ctx, library);
    assert!(app.user_library.open && !app.user_library.add);
    hit(&mut app, &ctx, "Đá chủ");
    await_preview(&mut app, &ctx);
    let old = app.user_library.size;
    hit(&mut app, &ctx, "size");
    assert_ne!(old, app.user_library.size);
    enter(&mut app, &ctx, "gem", "9.999");
    hit(&mut app, &ctx, "import");
    assert!(app.user_library.open);
    assert_eq!(app.controller.document().entities, original.entities);
    app.user_library.gem.clear();
    settle(&mut app, &ctx);
    await_preview(&mut app, &ctx);
    enter(&mut app, &ctx, "search", "mẫu");
    enter(&mut app, &ctx, "gem", "6.5");
    assert_eq!(app.user_library.gem, "6.5");
    hit(&mut app, &ctx, "Mẫu 6");
    assert_eq!(app.user_library.selected, Some(0));
    hit(&mut app, &ctx, "import");
    assert_eq!(
        app.controller.document().entities.len(),
        2,
        "{:?}",
        app.user_library.error
    );
    let (&new, added) = app
        .controller
        .document()
        .entities
        .iter()
        .find(|(id, _)| !original.entities.contains_key(*id))
        .unwrap();
    assert_eq!(added.placement.point([0.; 3]).unwrap(), [4., 5., 6.]);
    assert_eq!(
        gem_record_in(app.controller.document(), new)
            .unwrap()
            .gem_id
            .0,
        new
    );
    assert_eq!(app.controller.coordinator().undo_len(), 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, original.entities);
    app.controller.redo().unwrap();
    assert!(app.controller.document().entities.contains_key(&new));
}

#[test]
fn user_library_cancel_then_immediate_file_open_does_not_reuse_path() {
    let tmp = Fixture::new();
    let mut app = tmp.app();
    let ctx = egui::Context::default();
    settle(&mut app, &ctx);
    save_copy(&app.controller, &tmp.0, "Ring").unwrap();
    app.open_user_library(false);
    app.user_library.selected = Some(0);
    app.library_action(&ctx, Action::Open).unwrap();
    let token = app.controller.file_operation().unwrap().token();
    app.controller.cancel_file_operation(token).unwrap();
    app.controller.begin_file_operation(FileKind::Open).unwrap();
    let _ = ctx.run_logic(&egui::RawInput::default(), |ctx| app.file_ui(ctx));
    assert!(app.pending_library_open.is_none());
    assert!(app.controller.active_file_path().is_none());
    assert!(!app.controller.file_open_worker_pending());
}

#[test]
fn user_library_cmd_open_cancel_then_discard_waits_for_permission() {
    let tmp = Fixture::new();
    let mut app = tmp.app();
    let ctx = egui::Context::default();
    settle(&mut app, &ctx);
    app.transcript.set_draft("_gvSaveCurrentModelLibraryFormat");
    app.submit_draft();
    assert!(app.user_library.open && app.user_library.add);
    app.user_library.name = "Ring".into();
    app.library_action(&ctx, Action::Save).unwrap();
    let saved = app.controller.document().entities.clone();
    app.user_library.open = false;
    app.controller.submit("Point").unwrap();
    app.controller.submit("8,9,10").unwrap();
    let dirty = app.controller.document().clone();
    assert!(app.controller.is_dirty().unwrap());
    for control in [FileControl::Cancel, FileControl::Discard] {
        app.transcript.set_draft("UserLibrary");
        app.submit_draft();
        settle(&mut app, &ctx);
        await_preview(&mut app, &ctx);
        hit(&mut app, &ctx, "Ring");
        hit(&mut app, &ctx, "open");
        assert_eq!(
            app.controller.file_operation().unwrap().phase(),
            FilePhase::Unsaved
        );
        assert_eq!(*app.controller.document(), dirty);
        let pos = app.file_control_rect(control).unwrap().center();
        click(&mut app, &ctx, pos);
        if control == FileControl::Cancel {
            assert_eq!(*app.controller.document(), dirty);
            assert!(
                app.pending_library_open.is_none() && app.controller.file_operation().is_none()
            );
        }
    }
    let start = std::time::Instant::now();
    while app.controller.file_open_worker_pending() {
        assert!(start.elapsed().as_secs() < 40);
        render(&mut app, &ctx, vec![]);
    }
    assert_eq!(
        app.controller.document().entities,
        saved,
        "{}",
        app.file_error
    );
    assert_eq!(
        app.controller.active_file_path(),
        Some(tmp.0.join("Ring.lamx").as_path())
    );
    assert_eq!(app.controller.coordinator().undo_len(), 0);
}

#[test]
fn user_library_refuses_overwrite_unsafe_names_and_stale_models() {
    let tmp = Fixture::new();
    let mut app = tmp.app();
    let path = save_copy(&app.controller, &tmp.0, "Test").unwrap();
    let bytes = fs::read(&path).unwrap();
    for name in ["Test", "../Other", "CON", "A:B", "foo/bar", "..", ""] {
        assert!(save_copy(&app.controller, &tmp.0, name).is_err());
    }
    assert_eq!(fs::read(&path).unwrap(), bytes);
    app.open_user_library(false);
    app.user_library.selected = Some(0);
    fs::write(path, b"changed").unwrap();
    let original = app.controller.document().clone();
    for action in [Action::Open, Action::Import] {
        assert!(matches!(
            app.library_action(&egui::Context::default(), action),
            Err(Error::Stale(_))
        ));
        assert_eq!(*app.controller.document(), original);
        assert!(app.controller.file_operation().is_none());
    }
}

#[test]
#[ignore = "requires the admitted 3DM exchange adapter"]
fn user_library_generated_3dm_preview_import_open() {
    use lamynus_core::geometry::Geometry;
    let tmp = Fixture::new();
    let mut source = Controller::new(
        Document::with_template_tolerance("Library line"),
        Limits::default(),
    )
    .unwrap();
    source.submit("Line").unwrap();
    source.submit("1,2,3").unwrap();
    source.submit("5,2,3").unwrap();
    source.export_3dm(&tmp.0.join("Band.3dm")).unwrap();
    let mut app = tmp.app();
    let ctx = egui::Context::default();
    let before = app.controller.document().entities.clone();
    let verify = |app: &MatrixApp| {
        let lines: Vec<_> = app
            .controller
            .document()
            .entities
            .values()
            .filter_map(|e| {
                if let Geometry::Curve(c) = &e.geometry {
                    Some((c, e.placement))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(lines.len(), 1, "{}", app.transcript.history());
        for (t, expected) in [(0., [1., 2., 3.]), (1., [5., 2., 3.])] {
            let p = lamynus_core::evaluation::evaluate_curve(
                lines[0].0,
                lamynus_core::evaluation::Parameter::Fraction(t),
                0,
                lines[0].1,
                app.controller.coordinator().limits(),
            )
            .unwrap()[0];
            assert!((0..3).all(|i| (p[i] - expected[i]).abs() < 1e-8));
        }
    };
    for button in ["import", "open"] {
        app.open_user_library(false);
        settle(&mut app, &ctx);
        await_preview(&mut app, &ctx);
        assert!(
            !app.user_library.previews[&0]
                .as_ref()
                .unwrap()
                .lines
                .is_empty()
        );
        assert_eq!(app.controller.document().entities, before);
        hit(&mut app, &ctx, "Band");
        hit(&mut app, &ctx, button);
        if button == "import" {
            verify(&app);
            assert_eq!(app.controller.document().entities.len(), 2);
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document().entities, before);
        } else {
            if let Some(pos) = app.file_control_rect(FileControl::Discard) {
                click(&mut app, &ctx, pos.center());
            }
            let start = std::time::Instant::now();
            while app.controller.file_open_worker_pending() {
                assert!(start.elapsed().as_secs() < 60);
                render(&mut app, &ctx, vec![]);
            }
            verify(&app);
            assert_eq!(app.controller.document().entities.len(), 1);
            assert!(app.controller.active_file_path().is_none());
        }
    }
}
