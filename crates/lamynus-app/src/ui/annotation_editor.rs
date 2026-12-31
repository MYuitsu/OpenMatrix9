// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix Book 1, PDF pp. 125–128. Edit a local draft until OK.
use super::*;
use lamynus_core::annotation::Style;

pub(super) struct Editor {
    run: u64,
    text: String,
    style: Style,
    expanded: bool,
}

impl MatrixApp {
    pub(super) fn center_options_ui(&mut self, ctx: &egui::Context) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let Some(options) = self.controller.center_options.as_mut() else {
            return;
        };
        let mut action = None;
        let modal = theme::modal(ctx, egui::Id::new("center-objects")).show(ctx, |ui| {
            ui.heading(if vi {
                "Đưa vật về tâm"
            } else {
                "Center Objects"
            });
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut options.local,
                    false,
                    if vi { "Thế giới" } else { "World" },
                );
                ui.radio_value(&mut options.local, true, "CPlane");
            });
            ui.horizontal(|ui| {
                for (name, axis) in ["X", "Y", "Z"].into_iter().zip(&mut options.axes) {
                    let checkbox = ui.checkbox(axis, name);
                    #[cfg(test)]
                    remember(ctx, name, checkbox.rect);
                    let _ = checkbox;
                }
            });
            let zero = ui.add_enabled(
                options.axes.iter().any(|&v| v),
                theme::apply_button(if vi { "Đưa về 0" } else { "Move to 0" }),
            );
            #[cfg(test)]
            remember(ctx, "zero", zero.rect);
            if zero.clicked() {
                action = Some("MoveToZero");
            }
            if ui
                .button(if vi {
                    "Di chuyển từ tâm"
                } else {
                    "Move at Center"
                })
                .clicked()
            {
                action = Some("Move");
            }
            if ui
                .button(if vi {
                    "Đặt điểm tại tâm"
                } else {
                    "Put Point at Center"
                })
                .clicked()
            {
                action = Some("Point");
            }
            if ui.button(if vi { "Hủy" } else { "Cancel" }).clicked() {
                action = Some("Cancel");
            }
        });
        if modal.should_close() {
            action = Some("Cancel");
        }
        if let Some(command) = action {
            let result = self.controller.submit(command);
            self.feedback(result);
            self.focus_cmd = true;
        }
    }

    pub(super) fn annotation_editor_ui(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.controller.annotation_editor() else {
            return;
        };
        let run = self.controller.command_run_id();
        let text_mode = pending.feature != crate::session::annotation::FEATURES[11];
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let mut editor = self
            .annotation_editor
            .take()
            .filter(|e| e.run == run)
            .unwrap_or_else(|| Editor {
                run,
                text: pending.record.text.clone().unwrap_or_default(),
                style: pending.record.style.clone(),
                expanded: false,
            });
        let mut ok = false;
        let mut cancel = false;
        let popup = egui::Popup::is_any_open(ctx);
        let modal = theme::modal(ctx, egui::Id::new("measure-annotation-editor")).show(ctx, |ui| {
            ui.set_width(330.);
            ui.heading(match (text_mode, vi) {
                (true, true) => "Nội dung chú thích",
                (true, false) => "Annotation text",
                (false, true) => "Tùy chọn kích thước",
                (false, false) => "Dimension Options",
            });
            if text_mode {
                let field = ui.add(
                    egui::TextEdit::multiline(&mut editor.text)
                        .desired_width(f32::INFINITY)
                        .desired_rows(4)
                        .id_salt(("annotation-text", run)),
                );
                #[cfg(test)]
                remember(ctx, "text", field.rect);
                if !popup && !editor.expanded {
                    field.request_focus();
                }
                field.context_menu(|ui| {
                    use egui::ViewportCommand;
                    for (name, label, action) in [
                        ("Cut", "Cắt", ViewportCommand::RequestCut),
                        ("Copy", "Sao chép", ViewportCommand::RequestCopy),
                        ("Paste", "Dán", ViewportCommand::RequestPaste),
                    ] {
                        let button = ui.button(if vi { label } else { name });
                        #[cfg(test)]
                        remember(ctx, name, button.rect);
                        if button.clicked() {
                            ui.close();
                            field.request_focus();
                            ctx.send_viewport_cmd(action);
                        }
                    }
                });
            }
            let label = if vi {
                "Kiểu hiện tại"
            } else {
                "Current style"
            };
            let toggle = ui.selectable_label(
                editor.expanded,
                format!(
                    "{label}   ·   {} mm   ·   ×{}",
                    editor.style.height_mm, editor.style.scale
                ),
            );
            #[cfg(test)]
            remember(ctx, "style", toggle.rect);
            if toggle.double_clicked() {
                editor.expanded = !editor.expanded;
            }
            if editor.expanded {
                egui::Grid::new("dimension-defaults").show(ui, |ui| {
                    for (name, label, field) in [
                        (
                            "Text height (mm)",
                            "Cao chữ (mm)",
                            &mut editor.style.height_mm,
                        ),
                        ("Arrow (mm)", "Mũi tên (mm)", &mut editor.style.arrow_mm),
                        ("Scale", "Tỉ lệ", &mut editor.style.scale),
                    ] {
                        ui.label(if vi { label } else { name });
                        let response = ui.add(
                            egui::DragValue::new(field)
                                .speed(0.05)
                                .range(0.001..=f64::MAX),
                        );
                        #[cfg(test)]
                        remember(ctx, name, response.rect);
                        response.on_hover_text(if vi {
                            "Kéo hoặc nhập số"
                        } else {
                            "Drag or type a value"
                        });
                        ui.end_row();
                    }
                    ui.label(if vi {
                        "Số chữ số thập phân"
                    } else {
                        "Decimal places"
                    });
                    ui.add(egui::DragValue::new(&mut editor.style.precision).range(0..=8));
                    ui.end_row();
                });
            } else {
                ui.small(if vi {
                    "Nhấp đúp vào kiểu để chỉnh."
                } else {
                    "Double-click the style to edit it."
                });
            }
            ui.horizontal(|ui| {
                let enabled = !text_mode || !editor.text.trim().is_empty();
                let button = ui.add_enabled(enabled, theme::apply_button("OK"));
                #[cfg(test)]
                remember(ctx, "ok", button.rect);
                ok = button.clicked();
                cancel = ui.button(if vi { "Hủy" } else { "Cancel" }).clicked();
            });
        });
        if cancel || (!popup && modal.should_close()) {
            self.controller.cancel();
            self.focus_cmd = true;
        } else if ok {
            let result = self
                .controller
                .apply_annotation_editor(&editor.text, &editor.style);
            if result.is_err() {
                self.annotation_editor = Some(editor);
            }
            self.feedback(result);
            self.focus_cmd = true;
        } else {
            self.annotation_editor = Some(editor);
        }
    }
}

#[cfg(test)]
fn remember(ctx: &egui::Context, name: &'static str, rect: Rect) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(("annotation", name)), rect.center()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};
    use lamynus_core::annotation::Annotation;

    #[test]
    fn center_objects_dialog_respects_unchecked_axis() {
        use lamynus_core::{geometry::Geometry, model::Entity};
        let mut doc = lamynus_core::model::Document::with_template_tolerance("Center");
        let p = [2., 4., 6.];
        let entity = Entity::new("point", Geometry::Point(p), None);
        let id = entity.id;
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            };
            ctx.run_ui(raw, |ui| app.show(ui)).textures_delta.clear();
        };
        let click = |app: &mut MatrixApp, key: &'static str| {
            let pos = ctx
                .data_mut(|d| d.get_temp::<Pos2>(egui::Id::new(("annotation", key))))
                .unwrap();
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
            frame(app, vec![]);
        };
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("gvCenterObjects").unwrap();
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        click(&mut app, "Y");
        assert_eq!(app.controller.coordinator().undo_len(), 0);
        click(&mut app, "zero");
        assert_eq!(
            app.controller.document().entities[&id]
                .placement
                .point(p)
                .unwrap(),
            [0., 4., 0.]
        );
        app.controller.undo().unwrap();
        assert_eq!(
            app.controller.document().entities[&id]
                .placement
                .point(p)
                .unwrap(),
            p
        );
    }

    #[test]
    fn measure_text_context_and_style_double_click_commit_and_undo() {
        let mut app = MatrixApp::new(lamynus_core::model::Document::with_template_tolerance(
            "Measure",
        ))
        .unwrap();
        let ctx = egui::Context::default();
        let time = std::cell::Cell::new(0.);
        let frame = |app: &mut MatrixApp, events| {
            time.set(time.get() + 1. / 60.);
            let raw = egui::RawInput {
                time: Some(time.get()),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| app.show(ui));
            out.textures_delta.clear();
            out
        };
        let draw = |app: &mut MatrixApp| {
            let _ = frame(app, vec![]);
        };
        let button = |pos, button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let click = |app: &mut MatrixApp, pos, b| {
            let _ = frame(app, vec![Event::PointerMoved(pos), button(pos, b, true)]);
            let out = frame(app, vec![button(pos, b, false)]);
            draw(app);
            out
        };
        let at = |key: &'static str| {
            ctx.data_mut(|d| d.get_temp::<Pos2>(egui::Id::new(("annotation", key))))
                .unwrap_or_else(|| panic!("missing {key}"))
        };
        draw(&mut app);
        draw(&mut app);
        let measure = app.top_menu_rect(3).unwrap().center();
        click(&mut app, measure, PointerButton::Primary);
        let text = app.rail_icon_rects[2 + 12].center();
        click(&mut app, text, PointerButton::Primary);
        let point = app.view_rects[&ViewId::LookingDown].center();
        click(&mut app, point, PointerButton::Primary);
        draw(&mut app);
        assert!(
            app.annotation_editor.is_some(),
            "{}",
            app.controller.prompt_text()
        );
        click(&mut app, at("text"), PointerButton::Secondary);
        draw(&mut app);
        let request = click(&mut app, at("Paste"), PointerButton::Primary);
        assert!(
            request
                .viewport_output
                .values()
                .flat_map(|o| &o.commands)
                .any(|cmd| matches!(cmd, egui::ViewportCommand::RequestPaste))
        );
        let _ = frame(&mut app, vec![Event::Paste("Đá chủ 0.75 ct".into())]);
        draw(&mut app);
        assert!(app.controller.document().entities.is_empty());
        click(&mut app, at("ok"), PointerButton::Primary);
        let entity = app
            .controller
            .document()
            .entities
            .values()
            .next()
            .expect("text committed");
        let id = entity.id;
        let original = Annotation::read(entity).unwrap();
        assert_eq!(original.text.as_deref(), Some("Đá chủ 0.75 ct"));
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("DimOptions").unwrap();
        time.set(time.get() + 1.);
        draw(&mut app);
        draw(&mut app);
        draw(&mut app);
        for _ in 0..2 {
            click(&mut app, at("style"), PointerButton::Primary);
        }
        draw(&mut app);
        draw(&mut app);
        let p = at("Text height (mm)");
        let _ = frame(
            &mut app,
            vec![
                Event::PointerMoved(p),
                button(p, PointerButton::Primary, true),
            ],
        );
        let end = p + Vec2::new(20., 0.);
        let _ = frame(&mut app, vec![Event::PointerMoved(end)]);
        let _ = frame(&mut app, vec![button(end, PointerButton::Primary, false)]);
        draw(&mut app);
        assert_eq!(
            Annotation::read(&app.controller.document().entities[&id]).unwrap(),
            original
        );
        click(&mut app, at("ok"), PointerButton::Primary);
        let edited = Annotation::read(&app.controller.document().entities[&id]).unwrap();
        assert!(edited.style.height_mm > original.style.height_mm);
        app.controller.undo().unwrap();
        assert_eq!(
            Annotation::read(&app.controller.document().entities[&id]).unwrap(),
            original
        );
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
}
