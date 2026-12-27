// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

fn choice(ui: &mut egui::Ui, label: &str, selected: bool, width: f32) -> egui::Response {
    let mut button = egui::Button::new(label).selected(selected);
    if selected {
        button = button
            .fill(theme::SELECTED)
            .stroke(Stroke::new(1.5, theme::ACCENT));
    }
    ui.add_sized([width, 25.], button)
}

fn parameter(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
    track: f32,
) {
    let caption = ui.label(egui::RichText::new(label).color(theme::MUTED)).id;
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = track;
        let response = ui
            .add(
                egui::Slider::new(value, range.clone())
                    .show_value(false)
                    .trailing_fill(true),
            )
            .labelled_by(caption);
        #[cfg(feature = "test-fixtures")]
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::new(("sculpt-film-slider", label)), response.rect)
        });
        let _ = response;
    });
    ui.add_sized(
        [58., 25.],
        egui::DragValue::new(value)
            .range(range)
            .speed(1.)
            .max_decimals(0)
            .suffix(suffix),
    )
    .labelled_by(caption);
}

impl Studio {
    fn mode_buttons(&mut self, ui: &mut egui::Ui) {
        if self.brush == "Sculpt Face Set Paint" {
            if ui
                .add_enabled(self.active.is_none(), egui::Button::new("Back to brush"))
                .on_hover_text(self.last_shaping_brush)
                .clicked()
            {
                self.select_preset(self.last_shaping_brush);
            }
            return;
        }
        let mask = self.brush == "Sculpt Mask";
        let labels = if mask {
            ["Paint", "Erase"]
        } else {
            ["ZAdd", "ZSub"]
        };
        for (label, subtract) in [(labels[0], false), (labels[1], true)] {
            if choice(
                ui,
                label,
                self.subtract == subtract && !(mask && self.mask_smooth),
                52.,
            )
            .clicked()
            {
                self.mask_smooth = false;
                self.subtract = subtract;
            }
        }
    }

    fn mirror_buttons(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Mirror").color(theme::MUTED))
            .on_hover_text("Reflect across the mesh's local coordinate planes");
        for (enabled, axis) in self.mirror_axes.iter_mut().zip(["X", "Y", "Z"]) {
            let response = choice(ui, axis, *enabled, 29.)
                .on_hover_text(format!("Reflect across the mesh plane {axis} = 0"));
            if response.clicked() {
                *enabled = !*enabled;
            }
            #[cfg(feature = "test-fixtures")]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::new(("sculpt-film", axis)), response.rect.center())
            });
        }
    }

    fn parameters(&mut self, ui: &mut egui::Ui, track: f32) {
        parameter(
            ui,
            "Draw Size",
            &mut self.diameter,
            4.0..=250.0,
            " px",
            track,
        );
        ui.separator();
        parameter(
            ui,
            if self.brush == "Sculpt Face Set Paint" {
                "Strength"
            } else {
                "Z Intensity"
            },
            &mut self.intensity,
            1.0..=100.0,
            "%",
            track,
        );
    }

    pub(super) fn toolbar(
        &mut self,
        ui: &mut egui::Ui,
        controller: &Controller,
        finishing: bool,
    ) -> (bool, Option<DensityAction>) {
        let mut exit = false;
        let mut action = None;
        let info = controller.sculpt_density_info();
        let compact = ui.available_width() < 860.;
        egui::Panel::top("sculpt-top")
            // Reserve both bands on the first frame and immediately after a resize.
            .exact_size(if compact { 143. } else { 72. })
            .frame(egui::Frame::new().fill(theme::BODY))
            .show(ui, |ui| {
                theme::readable_tool_style(ui);
                let band = egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 4));
                band.fill(theme::HEADER).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Sculpt")
                                .strong()
                                .size(17.)
                                .color(theme::TITLE),
                        );
                        if let Some((name, ..)) = info {
                            ui.separator();
                            ui.add_sized(
                                [ui.available_width().min(155.), 25.],
                                egui::Label::new(egui::RichText::new(name).strong())
                                    .halign(egui::Align::Min)
                                    .truncate(),
                            )
                            .on_hover_text(name);
                        }
                        if !compact {
                            ui.separator();
                            action = self.density_row(ui, controller, finishing);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            exit = ui
                                .add_sized([91., 25.], egui::Button::new("Exit Sculpt"))
                                .clicked();
                        });
                    });
                });
                band.fill(theme::BODY).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let width = ui.available_width();
                    if compact {
                        ui.horizontal(|ui| {
                            ui.set_min_height(25.);
                            action = self.density_row(ui, controller, finishing);
                        });
                        ui.separator();
                    }
                    ui.horizontal(|ui| {
                        self.mode_buttons(ui);
                        if !compact {
                            let track = ((width - 640.) * 0.5).clamp(76., 180.);
                            // Center the two parameters between the direction and mirror groups.
                            ui.add_space(((width - 564. - 2. * track) * 0.5).max(4.));
                            self.parameters(ui, track);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(148., 25.),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| self.mirror_buttons(ui),
                            );
                        });
                    });
                    if compact {
                        ui.horizontal(|ui| {
                            self.parameters(ui, ((width - 295.) * 0.5).clamp(36., 145.))
                        });
                    }
                });
            });
        (exit, action)
    }

    fn density_row(
        &self,
        ui: &mut egui::Ui,
        controller: &Controller,
        finishing: bool,
    ) -> Option<DensityAction> {
        let (_, level, max, tris, dynamic, _, busy, _) = controller.sculpt_density_info()?;
        let mut action = None;
        if dynamic {
            ui.strong("Dyntopo");
        } else {
            ui.label(format!("Sculpt level {level}/{max}"));
            let idle = self.active.is_none()
                && !busy
                && !finishing
                && !self.group.enabled
                && !controller.sculpt_has_mask()
                && !controller.sculpt_has_sets();
            for (label, enabled, help, change) in [
                (
                    "−",
                    idle && level > 0,
                    "Lower working level",
                    DensityAction::Lower,
                ),
                (
                    "+",
                    idle,
                    "Raise working level",
                    DensityAction::Raise(self.rounded),
                ),
            ] {
                if ui
                    .add_enabled(
                        enabled,
                        egui::Button::new(label).min_size(egui::vec2(26., 24.)),
                    )
                    .on_hover_text(help)
                    .clicked()
                {
                    action = Some(change);
                }
            }
        }
        ui.separator();
        let count = self
            .active
            .as_ref()
            .map_or(tris, |active| active.stroke.triangle_count());
        ui.label(egui::RichText::new(format!("{count} triangles")).color(theme::MUTED));
        action
    }
}
