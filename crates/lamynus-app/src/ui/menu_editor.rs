// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 1, PDF pp. 17 and 98. Store icon keys only. The normal menu resolves
//! the provider and availability again every time it paints a slot.
use super::*;
use egui::FontId;

pub(super) struct MenuEditor {
    menu: &'static str,
    name: String,
    filter: String,
}

impl MenuEditor {
    pub(super) fn new(menu: &'static str) -> Self {
        Self {
            menu,
            name: String::new(),
            filter: String::new(),
        }
    }
}

#[derive(Clone)]
struct IconDrag(String);

fn place(icons: &mut Vec<String>, key: String, index: usize) {
    if let Some(from) = icons.iter().position(|s| s == &key) {
        icons.remove(from);
    }
    if icons.len() < 100 {
        icons.insert(index.min(icons.len()), key);
    }
}

impl MatrixApp {
    fn edit_slot(&mut self, ui: &mut egui::Ui, key: Option<&str>) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.), Sense::click_and_drag());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let hover = response.hovered() || response.dnd_hover_payload::<IconDrag>().is_some();
        ui.painter()
            .rect_filled(rect, 4, if hover { theme::HOVER } else { theme::BODY });
        ui.painter().rect_stroke(
            rect,
            4,
            Stroke::new(1., theme::EDGE),
            egui::StrokeKind::Inside,
        );
        if let Some(key) = key {
            self.icons.paint(ui, rect.shrink(2.), key);
            response.dnd_set_drag_payload(IconDrag(key.to_owned()));
            let label = self.editor_icon_name(key);
            response.on_hover_text(label)
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                FontId::proportional(18.),
                theme::ACCENT,
            );
            response
        }
    }

    fn editor_icon_name(&self, key: &str) -> String {
        let feature = crate::icons::feature_for(key);
        let name = self
            .features
            .iter()
            .find(|f| Some(f.id.as_str()) == feature)
            .map(|f| f.name.as_str())
            .unwrap_or(key);
        self.controller.tr().command(key, name).to_string()
    }

    pub(super) fn menu_editor_ui(&mut self, ctx: &egui::Context) {
        let Some(mut editor) = self.menu_editor.take() else {
            return;
        };
        let menu = editor.menu;
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let mut icons = self.dock.menu_icons.get(menu).cloned().unwrap_or_else(|| {
            crate::menu_catalog::category(menu)
                .unwrap_or_default()
                .iter()
                .map(|s| s.to_string())
                .collect()
        });
        let before = icons.clone();
        let title = self.controller.tr().menu(menu);
        let mut open = true;
        let mut done = false;
        theme::editor_window(
            ctx,
            "matrix-menu-editor",
            format!(
                "{title} · {}",
                if vi {
                    "Sắp xếp biểu tượng"
                } else {
                    "Menu Editor"
                }
            ),
        )
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_width(436.);
            ui.spacing_mut().item_spacing = Vec2::new(5., 6.);
            ui.label(if vi {
                "Kéo để sắp xếp. Nhấp phải để gỡ biểu tượng."
            } else {
                "Drag to reorder. Right-click to remove an icon."
            });
            let mut drop = None;
            let mut remove = None;
            egui::ScrollArea::vertical()
                .max_height(120.)
                .show(ui, |ui| {
                    egui::Grid::new("menu-targets")
                        .num_columns(10)
                        .show(ui, |ui| {
                            for i in 0..(icons.len() + 1).div_ceil(10).min(10) * 10 {
                                let response = self.edit_slot(ui, icons.get(i).map(String::as_str));
                                #[cfg(test)]
                                ctx.data_mut(|d| {
                                    d.insert_temp(egui::Id::new(("menu-target", i)), response.rect)
                                });
                                if response.secondary_clicked() && i < icons.len() {
                                    remove = Some(i);
                                }
                                if let Some(payload) = response.dnd_release_payload::<IconDrag>() {
                                    drop = Some((payload.0.clone(), i));
                                }
                                if i % 10 == 9 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            if let Some(i) = remove {
                icons.remove(i);
            }
            if let Some((key, i)) = drop {
                place(&mut icons, key, i);
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(if vi { "Tìm lệnh" } else { "Find command" });
                ui.text_edit_singleline(&mut editor.filter);
            });
            let filter = editor.filter.trim().to_lowercase();
            ui.label(if vi {
                "Bấm để thêm hoặc kéo lên ô phía trên."
            } else {
                "Click to add or drag to a slot above."
            });
            egui::ScrollArea::horizontal()
                .id_salt("menu-sources")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for key in crate::menu_catalog::editor_icons() {
                            if !filter.is_empty()
                                && !key.to_lowercase().contains(&filter)
                                && !self.editor_icon_name(key).to_lowercase().contains(&filter)
                            {
                                continue;
                            }
                            let response = self.edit_slot(ui, Some(key));
                            #[cfg(test)]
                            ctx.data_mut(|d| {
                                d.insert_temp(egui::Id::new(("menu-source", key)), response.rect)
                            });
                            if response.clicked() && !icons.iter().any(|s| s == key) {
                                let end = icons.len();
                                place(&mut icons, key.to_owned(), end);
                            }
                        }
                    });
                });
            ui.separator();
            if menu == "Custom" {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut editor.name)
                            .desired_width(138.)
                            .hint_text(if vi { "Tên bộ lệnh" } else { "Menu name" }),
                    );
                    let name = editor.name.trim();
                    let can_save = !name.is_empty()
                        && name.len() <= 96
                        && self.dock.custom_menus.len() < 32
                        && !self.dock.custom_menus.contains_key(name);
                    let save = ui
                        .add_enabled(can_save, egui::Button::new(if vi { "Lưu" } else { "Save" }));
                    #[cfg(test)]
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("custom-save"), save.rect));
                    if save.clicked() {
                        self.dock.custom_menus.insert(name.into(), icons.clone());
                        self.dock_dirty = true;
                    }
                    let load = ui.menu_button(if vi { "Nạp" } else { "Load" }, |ui| {
                        for (name, saved) in &self.dock.custom_menus {
                            let entry = ui.button(name);
                            #[cfg(test)]
                            ctx.data_mut(|d| {
                                d.insert_temp(egui::Id::new(("custom-preset", name)), entry.rect)
                            });
                            if entry.clicked() {
                                editor.name = name.clone();
                                icons = saved.clone();
                                ui.close();
                            }
                        }
                    });
                    #[cfg(test)]
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new("custom-load"), load.response.rect)
                    });
                    let _ = load;
                });
            }
            ui.horizontal(|ui| {
                if ui
                    .button(if vi {
                        "Mặc định"
                    } else {
                        "Restore defaults"
                    })
                    .clicked()
                {
                    icons = crate::menu_catalog::category(menu)
                        .unwrap_or_default()
                        .iter()
                        .map(|s| s.to_string())
                        .collect();
                }
                done = ui.button(if vi { "Xong" } else { "Done" }).clicked();
            });
        });
        if icons != before {
            self.dock.menu_icons.insert(menu.into(), icons);
            self.dock_dirty = true;
            ctx.data_mut(|data| data.insert_temp(egui::Id::new(("main-menu-page", menu)), 0usize));
        }
        if open && !done && !ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.menu_editor = Some(editor);
        } else {
            self.focus_cmd = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};

    #[test]
    fn custom_drag_reorder_reload_and_launch() {
        let mut app = MatrixApp::new(lamynus_core::model::Document::new("Custom")).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            };
            ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
        };
        let button = |pos, pressed, button| Event::PointerButton {
            pos,
            pressed,
            button,
            modifiers: Modifiers::NONE,
        };
        let click = |app: &mut MatrixApp, p, b| {
            frame(app, vec![Event::PointerMoved(p)]);
            frame(app, vec![button(p, true, b)]);
            frame(app, vec![button(p, false, b)]);
            frame(app, vec![]);
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let custom = app.top_menu_rect(4).unwrap().center();
        click(&mut app, custom, PointerButton::Secondary);
        app.menu_editor.as_mut().expect("Custom editor").filter = "CurveLine".into();
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id).unwrap()).center();
        let from = rect(egui::Id::new(("menu-source", lamynus_curves::LINE)));
        let to = rect(egui::Id::new(("menu-target", 0usize)));
        frame(&mut app, vec![Event::PointerMoved(from)]);
        frame(&mut app, vec![button(from, true, PointerButton::Primary)]);
        frame(&mut app, vec![Event::PointerMoved(from.lerp(to, 0.45))]);
        frame(&mut app, vec![Event::PointerMoved(to)]);
        frame(&mut app, vec![button(to, false, PointerButton::Primary)]);
        assert_eq!(app.dock.menu_icons["Custom"], [lamynus_curves::LINE]);
        let editor = app.menu_editor.as_mut().unwrap();
        editor.name = "Bench".into();
        editor.filter = lamynus_curves::POINT.into();
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        click(
            &mut app,
            rect(egui::Id::new("custom-save")),
            PointerButton::Primary,
        );
        assert_eq!(app.dock.custom_menus["Bench"], [lamynus_curves::LINE]);
        click(
            &mut app,
            rect(egui::Id::new(("menu-source", lamynus_curves::POINT))),
            PointerButton::Primary,
        );
        assert_eq!(
            app.dock.menu_icons["Custom"],
            [lamynus_curves::LINE, lamynus_curves::POINT]
        );
        let first = rect(egui::Id::new(("menu-target", 0usize)));
        let second = rect(egui::Id::new(("menu-target", 1usize)));
        frame(&mut app, vec![Event::PointerMoved(second)]);
        frame(&mut app, vec![button(second, true, PointerButton::Primary)]);
        frame(&mut app, vec![Event::PointerMoved(second.lerp(first, 0.5))]);
        frame(&mut app, vec![Event::PointerMoved(first)]);
        frame(&mut app, vec![button(first, false, PointerButton::Primary)]);
        assert_eq!(
            app.dock.menu_icons["Custom"],
            [lamynus_curves::POINT, lamynus_curves::LINE]
        );
        click(&mut app, second, PointerButton::Secondary);
        assert_eq!(app.dock.menu_icons["Custom"], [lamynus_curves::POINT]);
        click(
            &mut app,
            rect(egui::Id::new("custom-load")),
            PointerButton::Primary,
        );
        click(
            &mut app,
            rect(egui::Id::new(("custom-preset", "Bench"))),
            PointerButton::Primary,
        );
        assert_eq!(app.dock.menu_icons["Custom"], [lamynus_curves::LINE]);
        let json = app.dock.to_json().unwrap();
        app.dock = crate::dock_layout::DockLayout::from_bytes(json.as_bytes())
            .unwrap()
            .0;
        app.menu_editor = None;
        frame(&mut app, vec![]);
        click(&mut app, custom, PointerButton::Primary);
        let icon = app.rail_icon_rects[2].center();
        click(&mut app, icon, PointerButton::Primary);
        assert!(app.controller.is_running() || app.controller.addon_session().is_some());
        app.controller.submit("1,2,3").unwrap();
        app.controller.submit("4,5,6").unwrap();
        assert!(matches!(
            app.controller
                .document()
                .entities
                .values()
                .next()
                .unwrap()
                .geometry,
            lamynus_core::geometry::Geometry::Curve(lamynus_core::geometry::Curve::Line {
                start: [1., 2., 3.],
                end: [4., 5., 6.],
                ..
            })
        ));
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
}
