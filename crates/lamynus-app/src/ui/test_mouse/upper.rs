// SPDX-License-Identifier: LGPL-2.1-or-later
//! Compare upper palettes in an isolated shell. A seeded history entry
//! tests dispatch only. Never confirm a save, print, upload or file dialog.
use super::*;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Route {
    Cmd,
    Menu,
    History,
}

fn state(app: &MatrixApp) -> String {
    let c = &app.controller;
    format!(
        "{:?}",
        (
            (
                c.phase(),
                c.prompt_text(),
                c.is_running(),
                c.file_operation().map(|f| (f.kind(), f.phase()))
            ),
            (
                app.project_notes.is_some(),
                app.print_setup_open(),
                app.picture_picker,
                app.three_dm_request,
                c.view_manager.is_some()
            ),
            (
                c.document().entities.len(),
                c.coordinator().undo_len(),
                c.selected().len()
            ),
            c.crosshairs,
            &c.z_buffer_views,
            c.workspace
                .views
                .values()
                .map(|v| (v.camera.target, v.camera.revision))
                .collect::<Vec<_>>(),
            app.status_line(),
        )
    )
}

#[test]
#[ignore = "compares individual upper palette clicks with CMD and seeded History"]
fn upper_palette_routes() {
    let mut failures = vec![];
    for (tab, category) in ["File", "View", "Utilities", "Measure"]
        .into_iter()
        .enumerate()
    {
        for (i, &key) in crate::menu_catalog::category(category)
            .unwrap()
            .iter()
            .enumerate()
        {
            // Both User Library actions use their own isolated directory in
            // user_library::tests::upper_palette_routes_user_library.
            if matches!(
                key,
                "ClayooCreationBlueprint"
                    | "OthersSystem6HD3View"
                    | "FileUserLibrary"
                    | "FileUserLibraryAdd"
            ) {
                continue;
            }
            let mut results = vec![];
            for route in [Route::Cmd, Route::Menu, Route::History] {
                let mut app = MatrixApp::new(Document::with_template_tolerance("upper")).unwrap();
                let ctx = egui::Context::default();
                if category == "View" {
                    let ws = &mut app.controller.workspace;
                    ws.active = lamynus_scene::workspace::ViewId::LookingDown;
                    ws.views
                        .get_mut(&ws.active)
                        .unwrap()
                        .camera
                        .center_at([4., 3., 0.])
                        .unwrap();
                }
                let target = app
                    .controller
                    .icon_target(key, None)
                    .unwrap_or_else(|| panic!("missing {key}"));
                assert!(target.enabled, "disabled {key}");
                if route == Route::History {
                    app.controller.test_seed_recent_session(key);
                    assert_eq!(
                        app.controller.recent().back().map(String::as_str),
                        Some(key)
                    );
                }
                for _ in 0..2 {
                    render(&mut app, &ctx, vec![]);
                }
                let original = app.controller.document().id;
                let initial = state(&app);
                match route {
                    Route::Cmd => {
                        app.transcript.set_draft(key);
                        app.submit_draft();
                    }
                    Route::Menu => {
                        let tab_pos = app.top_menu_rect(tab).unwrap().center();
                        click(&mut app, &ctx, tab_pos);
                        assert_eq!(app.top_menu_selected(), Some(tab));
                        let page = egui::Id::new(("main-menu-page", category));
                        if let Some(rect) = ctx.data(|d| d.get_temp::<Rect>(page.with(i / 20))) {
                            click(&mut app, &ctx, rect.center());
                        }
                        let pos = app.rail_icon_rects[2 + i % 20].center();
                        click(&mut app, &ctx, pos);
                    }
                    Route::History => {
                        let pos = app.rail_icon_rects[0].center();
                        click(&mut app, &ctx, pos);
                    }
                }
                render(&mut app, &ctx, vec![]);
                let result = state(&app);
                if key == "FileNew" {
                    assert_ne!(app.controller.document().id, original);
                } else if result == initial || app.status_line().contains("unknown command:") {
                    eprintln!("NO TARGET {key} {route:?} {}", app.status_line());
                    failures.push(key);
                }
                results.push(result);
            }
            if results[0] != results[1] || results[1] != results[2] {
                eprintln!("MISMATCH {key} {results:?}");
                failures.push(key);
            } else {
                eprintln!("matched {category} {key}");
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
