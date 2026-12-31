// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix Book 1 pp. 103–104. Geometry and camera spans are in millimeters.
use super::*;

const BAR_POINTS: f32 = 280.;

impl MatrixApp {
    pub(super) fn update_screen_scale(&mut self, ctx: &egui::Context) {
        let ppp = ctx.pixels_per_point();
        let scale = &mut self.controller.screen_scale;
        scale.bar_pixels = (BAR_POINTS * ppp).round() as f64;
        scale
            .heights
            .retain(|id, _| self.view_rects.contains_key(id));
        for (id, rect) in &self.view_rects {
            scale
                .heights
                .insert(*id, (rect.height() * ppp).round() as f64);
        }
    }

    pub(super) fn calibration_ui(&mut self, ctx: &egui::Context) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let Some(draft) = self.controller.screen_scale.draft.as_mut() else {
            return;
        };
        let mut ok = false;
        let mut cancel = false;
        let modal = theme::modal(ctx, egui::Id::new("zoom-one-to-one")).show(ctx, |ui| {
            ui.heading(if vi {
                "Hiệu chuẩn Zoom 1:1"
            } else {
                "Zoom 1:1 Calibrate"
            });
            ui.label(if vi {
                "Đo chiều dài thanh này trên màn hình."
            } else {
                "Measure this bar on your screen."
            });
            let (rect, _) = ui.allocate_exact_size(Vec2::new(BAR_POINTS, 26.), Sense::hover());
            ui.painter()
                .rect_filled(rect.shrink2(Vec2::new(0., 8.)), 0, theme::ACCENT);
            ui.horizontal(|ui| {
                ui.label(if vi {
                    "Chiều dài (mm)"
                } else {
                    "Length (mm)"
                });
                ui.add(egui::TextEdit::singleline(draft).desired_width(112.))
                    .request_focus();
            });
            let valid = draft
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .is_ok_and(|mm| mm.is_finite() && mm > 0.);
            ui.horizontal(|ui| {
                let confirm = ui.add_enabled(valid, theme::apply_button("OK"));
                #[cfg(test)]
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::new("calibrate-ok"), confirm.rect.center())
                });
                ok = confirm.clicked() || (valid && ui.input(|i| i.key_pressed(Key::Enter)));
                cancel = ui.button(if vi { "Hủy" } else { "Cancel" }).clicked();
            });
        });
        if cancel || modal.should_close() {
            self.controller.cancel();
            self.focus_cmd = true;
        } else if ok {
            let value = draft.clone();
            let result = self.controller.submit(&value);
            self.feedback(result);
            self.focus_cmd = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};

    #[test]
    fn zoom_calibration_modal_and_cmd_use_target_plane_and_leave_geometry_alone() {
        for menu in [true, false] {
            let mut app = MatrixApp::new(lamynus_core::model::Document::new("scale")).unwrap();
            let ctx = egui::Context::default();
            let frame = |app: &mut MatrixApp, events| {
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                        events,
                        ..Default::default()
                    },
                    |ui| app.show(ui),
                )
                .textures_delta
                .clear();
            };
            let click = |app: &mut MatrixApp, pos| {
                for pressed in [true, false] {
                    frame(
                        app,
                        vec![
                            Event::PointerMoved(pos),
                            Event::PointerButton {
                                pos,
                                pressed,
                                button: PointerButton::Primary,
                                modifiers: Modifiers::NONE,
                            },
                        ],
                    );
                }
                frame(app, vec![]);
            };
            frame(&mut app, vec![]);
            frame(&mut app, vec![]);
            let tab = app.top_menu_rect(1).unwrap().center();
            click(&mut app, tab);
            let invoke = |app: &mut MatrixApp, slot: usize, cmd: &str| {
                if menu {
                    let pos = app.rail_icon_rects[2 + slot].center();
                    click(app, pos);
                } else {
                    app.transcript.set_draft(cmd);
                    app.submit_draft();
                    frame(app, vec![]);
                }
            };
            let original = app.controller.workspace.views.clone();
            assert!(app.controller.submit("Zoom1To1").is_err());
            assert_eq!(original, app.controller.workspace.views);
            invoke(&mut app, 9, "Crosshairs");
            assert!(app.controller.crosshairs);
            invoke(&mut app, 9, "Crosshairs");
            assert!(!app.controller.crosshairs);
            invoke(&mut app, 11, "Zoom 1:1 Calibrate");
            assert!(app.controller.screen_scale.draft.is_some());
            assert!(app.controller.submit("-1").is_err());
            assert!(app.controller.submit("NaN").is_err());
            frame(&mut app, vec![]);
            frame(&mut app, vec![Event::Text("70".into())]);
            frame(&mut app, vec![]);
            let ok = ctx
                .data_mut(|d| d.get_temp::<Pos2>(egui::Id::new("calibrate-ok")))
                .unwrap();
            click(&mut app, ok);
            assert_eq!(app.controller.screen_scale.mm_per_pixel, Some(0.25));
            assert!(!app.controller.is_running());
            assert_eq!(original, app.controller.workspace.views);
            for id in [ViewId::LookingDown, ViewId::Perspective] {
                app.controller.workspace.active = id;
                invoke(&mut app, 10, "Zoom 1:1");
                let camera = &app.controller.workspace.views[&id].camera;
                let span = crate::navigation::target_span(camera).unwrap();
                assert!((span - app.view_rects[&id].height().round() as f64 * 0.25).abs() < 1e-6);
                assert_eq!(camera.target, original[&id].camera.target);
            }
            invoke(&mut app, 11, "Zoom 1:1 Calibrate");
            frame(
                &mut app,
                vec![Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                    repeat: false,
                }],
            );
            assert!(!app.controller.is_running());
            assert_eq!(app.controller.screen_scale.mm_per_pixel, Some(0.25));
            assert_eq!(app.controller.coordinator().undo_len(), 0);
        }
    }
}
