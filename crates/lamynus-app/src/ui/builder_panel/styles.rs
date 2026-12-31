// SPDX-License-Identifier: LGPL-2.1-or-later
//! The session owns the library for both the panel and CMD.
use super::{AddonBuilder, egui};
use crate::session::{Controller, addon_styles::Action};

pub(super) fn show(ui: &mut egui::Ui, controller: &mut Controller, b: &AddonBuilder, vi: bool) {
    let code = &b.code;
    let Some(library) = controller.addon_styles.get(code) else {
        return;
    };
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        let name_field = ui.add(egui::TextEdit::singleline(&mut library.name).desired_width(72.));
        if name_field.changed() {
            library.saved_revision = None;
        }
        if !library.name.is_empty() {
            name_field.on_hover_text(&library.name);
        }
        let save = ui
            .add_enabled(
                !library.name.trim().is_empty(),
                egui::Button::new(if vi { "Lưu mẫu" } else { "Save" }),
            )
            .on_hover_text("StyleSave=…");
        if save.clicked() {
            action = Some(Action::Save(library.name.clone()));
        }
        egui::ComboBox::from_id_salt(("builder-style", code))
            .selected_text(if vi { "Mở mẫu" } else { "Open" })
            .width(70.)
            .show_ui(ui, |ui| {
                if library.entries.is_empty() {
                    return;
                }
                // ComboBox extends rows by default. Keep the suffix of a long
                // style visible at high zoom without stretching across the views.
                ui.set_max_width((ui.ctx().content_rect().width() - 32.).clamp(70., 288.));
                // Allow for fractional pixel rounding at both scroll boundaries.
                ui.add_space(1.);
                for name in library.entries.keys() {
                    if ui
                        .add(egui::Button::selectable(false, name).wrap())
                        .clicked()
                    {
                        action = Some(Action::Open(name.clone()));
                    }
                }
                ui.add_space(1.);
            })
            .response
            .on_hover_text("Style=…");
        if library.saved_revision == Some(b.revision) {
            ui.small(if vi { "Đã lưu" } else { "Saved" });
        }
    });
    if let Some(err) = &library.error {
        ui.colored_label(ui.visuals().error_fg_color, err);
    }
    if let Some(action) = action {
        // The session retains the error for the panel on the following frame.
        let _ = controller.addon_style(action);
        ui.ctx().request_repaint();
    }
}
