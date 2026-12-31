// SPDX-License-Identifier: LGPL-2.1-or-later
//! File > Print, Book 1 PDF pp.93–96. Native confirmation follows raster preparation.
use super::*;
use crate::viewport_capture::{PrintArea, Stage};
#[cfg(all(test, windows))]
mod tests;

impl MatrixApp {
    pub(super) fn print_active(&self) -> bool {
        self.controller
            .view_capture
            .as_ref()
            .is_some_and(|s| s.print && !s.gem_map)
    }
    pub(super) fn print_setup_open(&self) -> bool {
        self.controller
            .view_capture
            .as_ref()
            .is_some_and(|s| s.stage == Stage::PrintSetup)
    }

    pub(super) fn print_setup_ui(&mut self, ctx: &egui::Context) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let tr = |en: &'static str, local: &'static str| if vi { local } else { en };
        let Some(s) = self.controller.view_capture.as_mut() else {
            return;
        };
        let mut command = None;
        let modal = theme::modal(ctx, egui::Id::new("file-print")).show(ctx, |ui| {
            let hit = |_key: &str, response: egui::Response| {
                #[cfg(test)]
                ctx.data_mut(|m| m.insert_temp(egui::Id::new(("print", _key)), response.rect));
                response.clicked()
            };
            ui.heading(tr("Print Setup", "Thiết lập in"));
            ui.weak(tr(
                "Raster image • Fit to printable area",
                "Ảnh raster • Căn vừa vùng in",
            ));
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for id in ViewId::ALL {
                    if !self.view_rects.contains_key(&id) {
                        continue;
                    }
                    if hit(id.title(), ui.selectable_label(s.view_id == id, id.title()))
                        && id != s.view_id
                        && let Some(view) = self.controller.workspace.views.get(&id)
                    {
                        s.view_id = id;
                        s.view = view.clone();
                        s.print_options.area = PrintArea::Viewport;
                    }
                }
            });
            ui.horizontal(|ui| {
                let area = s.print_options.area;
                for (key, label, selected) in [
                    (
                        "Viewport",
                        tr("Viewport", "Toàn khung nhìn"),
                        area == PrintArea::Viewport,
                    ),
                    (
                        "Extents",
                        tr("Extents", "Vừa mô hình"),
                        area == PrintArea::Extents,
                    ),
                    (
                        "Window",
                        tr("Window…", "Kéo khung…"),
                        matches!(area, PrintArea::Window(_)),
                    ),
                ] {
                    if hit(key, ui.radio(selected, label)) {
                        command = Some(key);
                    }
                }
            });
            if let PrintArea::Window([a, b, c, d]) = s.print_options.area {
                ui.weak(format!(
                    "{:.1}% × {:.1}%  ({})",
                    100. * (c - a),
                    100. * (d - b),
                    s.view_id.title()
                ));
            }
            ui.separator();
            hit(
                "gray",
                ui.checkbox(
                    &mut s.print_options.grayscale,
                    tr("Black and White", "Thang xám"),
                ),
            );
            let mut background = !s.settings.transparent;
            ui.checkbox(&mut background, tr("Background color", "Màu nền"));
            s.settings.transparent = !background;
            ui.horizontal(|ui| {
                ui.checkbox(&mut s.settings.grid, tr("Grid", "Lưới"));
                ui.checkbox(&mut s.settings.cplane_axes, tr("Grid axes", "Trục lưới"));
            });
            ui.separator();
            ui.horizontal(|ui| {
                if hit("print", ui.add(theme::apply_button(tr("Print…", "In…")))) {
                    command = Some("Print");
                }
                if hit("cancel", ui.button(tr("Cancel", "Hủy"))) {
                    command = Some("Cancel");
                }
            });
        });
        if modal.should_close() {
            command = Some("Cancel");
        }
        if let Some(cmd) = command {
            let result = self.controller.submit(cmd);
            self.feedback(result);
            self.transcript.set_prompt(&self.live_command_prompt());
            ctx.request_repaint();
        }
    }

    pub(super) fn print_window_ui(
        &mut self,
        painter: &egui::Painter,
        id: ViewId,
        rect: Rect,
        press: Option<Pos2>,
    ) {
        let Some(s) = self
            .controller
            .view_capture
            .as_mut()
            .filter(|s| s.stage == Stage::PrintWindow && s.view_id == id)
        else {
            return;
        };
        let stroke = Stroke::new(1.5, theme::ACCENT);
        painter.rect_stroke(rect, 0, stroke, egui::StrokeKind::Inside);
        let (focused, down, released, pos) = painter.ctx().input(|i| {
            (
                i.focused,
                i.pointer.primary_down(),
                i.pointer.button_released(egui::PointerButton::Primary),
                i.pointer.interact_pos(),
            )
        });
        let opt = &mut s.print_options;
        if !focused || (!down && !released) {
            opt.anchor = None;
            return;
        }
        let normalized = |p: Pos2| {
            let v = (rect.clamp(p) - rect.min) / rect.size();
            [v.x, v.y]
        };
        if let Some(p) = press {
            opt.anchor = Some(normalized(p));
        }
        let (Some([u, v]), Some(pos)) = (opt.anchor, pos) else {
            return;
        };
        let window = Rect::from_two_pos(rect.lerp_inside(egui::vec2(u, v)), rect.clamp(pos));
        painter.rect_stroke(window, 0, stroke, egui::StrokeKind::Inside);
        if released {
            opt.anchor = None;
            if window.width() < 2. || window.height() < 2. {
                return;
            }
            let [a, b] = normalized(window.min);
            let [c, d] = normalized(window.max);
            opt.area = PrintArea::Window([a, b, c, d]);
            s.stage = Stage::PrintSetup;
            self.transcript.set_prompt(&self.live_command_prompt());
            painter.ctx().request_repaint();
        }
    }
}
