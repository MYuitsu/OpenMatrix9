// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

impl MatrixApp {
    pub(super) fn named_views_ui(&mut self, ctx: &egui::Context) {
        let Some(m) = self.controller.view_manager.as_ref() else {
            return;
        };
        if self.controller.validate_context(&m.context).is_err() {
            self.controller.view_manager = None;
            return;
        }
        let mut open = true;
        let mut action = None;
        let enabled = !self.controller.is_running()
            && self.controller.file_operation().is_none()
            && self.controller.addon_session().is_none();
        let m = self.controller.view_manager.as_mut().unwrap();
        theme::editor_window(ctx, "view-manager", "View Manager")
            .open(&mut open)
            .default_width(295.)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut m.draft)
                            .hint_text("View name")
                            .char_limit(128),
                    );
                    ui.horizontal(|ui| {
                        for name in ["AddCurrentView", "LoadView", "DeleteView"] {
                            let button = ui.add_enabled(
                                name != "DeleteView" || m.selected.is_some(),
                                egui::Button::new(name),
                            );
                            #[cfg(test)]
                            ctx.data_mut(|d| {
                                d.insert_temp(egui::Id::new(("named-view", name)), button.rect)
                            });
                            if button.clicked() {
                                action = Some(name);
                            }
                        }
                    });
                    if m.loading {
                        ui.label("Select a view and click OK");
                    }
                    egui::ScrollArea::vertical()
                        .max_height(210.)
                        .show(ui, |ui| {
                            for (name, camera) in &m.cameras {
                                let item =
                                    ui.selectable_label(m.selected.as_ref() == Some(name), name);
                                #[cfg(test)]
                                ctx.data_mut(|d| {
                                    d.insert_temp(egui::Id::new(("named-view", name)), item.rect)
                                });
                                if item.clicked() {
                                    m.selected = Some(name.clone());
                                }
                                item.on_hover_text(format!(
                                    "Eye {:?}\nTarget {:?}",
                                    camera.eye, camera.target
                                ));
                            }
                        });
                    ui.horizontal(|ui| {
                        let ok = ui.add_enabled(m.selected.is_some(), theme::apply_button("OK"));
                        #[cfg(test)]
                        ctx.data_mut(|d| {
                            d.insert_temp(egui::Id::new(("named-view", "OK")), ok.rect)
                        });
                        if ok.clicked() {
                            action = Some("OK");
                        }
                        if ui
                            .add_enabled(
                                m.selected.is_some() && !m.draft.trim().is_empty(),
                                egui::Button::new("Rename"),
                            )
                            .clicked()
                        {
                            action = Some("RenameView");
                        }
                        if ui.button("Cancel").clicked() {
                            action = Some("Cancel");
                        }
                    });
                });
            });
        if !open || action == Some("Cancel") {
            self.controller.view_manager = None;
        } else if let Some(key) = action {
            let result = self.controller.named_view_action(key);
            self.feedback(result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    #[test]
    fn view_manager_menu_and_cmd_restore_saved_zoom_without_changing_the_model() {
        let mut app = MatrixApp::new(Document::with_template_tolerance("Views")).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                    focused: true,
                    events,
                    ..Default::default()
                },
                |ui| app.show(ui),
            )
            .textures_delta
            .clear();
        };
        let click = |app: &mut MatrixApp, pos| {
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            for _ in 0..6 {
                frame(app, vec![]);
            }
        };
        let at = |s: &str| {
            ctx.data(|d| d.get_temp::<Rect>(egui::Id::new(("named-view", s))))
                .unwrap()
                .center()
        };
        for _ in 0..4 {
            frame(&mut app, vec![]);
        }
        let tab = app.top_menu_rect(1).unwrap().center();
        click(&mut app, tab);
        let icon = app.rail_icon_rects[2 + 7].center();
        click(&mut app, icon);
        let id = app.controller.workspace.active;
        let camera = |app: &MatrixApp| app.controller.workspace.views[&id].camera.clone();
        let saved = camera(&app);
        click(&mut app, at("AddCurrentView"));
        assert_eq!(
            app.controller.view_manager.as_ref().unwrap().cameras.len(),
            1
        );
        let bytes = lamynus_archive::Archive::encode(
            app.controller.document(),
            app.controller.coordinator().limits(),
        )
        .unwrap();
        let restored =
            lamynus_archive::Archive::decode(&bytes, app.controller.coordinator().limits()).unwrap();
        let mut app = MatrixApp::new(restored).unwrap();
        app.controller
            .workspace
            .views
            .get_mut(&id)
            .unwrap()
            .camera
            .fit_bounds([8., 4., 6.], 2., 1., 1.2)
            .unwrap();
        let changed = camera(&app);
        assert_ne!(saved.target, changed.target);
        app.controller.submit("gvViewManager").unwrap();
        for _ in 0..6 {
            frame(&mut app, vec![]);
        }
        click(&mut app, at("LoadView"));
        click(&mut app, at("View 1"));
        assert_eq!(camera(&app), changed);
        click(&mut app, at("OK"));
        let after = camera(&app);
        assert_eq!(after.target, saved.target);
        assert_eq!(after.projection, saved.projection);
        assert!(after.revision > changed.revision);
        app.controller
            .submit("gvViewManager DeleteView=View 1")
            .unwrap();
        assert!(
            app.controller
                .view_manager
                .as_ref()
                .unwrap()
                .cameras
                .is_empty()
        );
        app.controller.undo().unwrap();
        app.controller
            .submit("gvViewManager LoadView=View 1")
            .unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
}
