// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_face_sets::Visibility;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PickSet {
    Hide,
    Isolate,
}

impl Studio {
    pub(super) fn visibility_controls(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        let rows = controller.sculpt_set_rows();
        let mut action = None;
        if rows.is_empty() && !self.group.enabled {
            return;
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("Visibility");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("Show all")
                    .on_hover_text("Reveal all groups, including unassigned faces")
                    .clicked()
                {
                    action = Some(Visibility::ShowAll);
                }
            });
        });
        ui.columns(2, |cols| {
            for (col, (pick, text)) in cols.iter_mut().zip([
                (PickSet::Hide, "Hide picked"),
                (PickSet::Isolate, "Isolate"),
            ]) {
                let active = self.set_pick == Some(pick);
                if col
                    .add_sized(
                        [col.available_width(), 24.],
                        egui::Button::new(text).selected(active),
                    )
                    .clicked()
                {
                    self.set_pick = (!active).then_some(pick);
                    self.pick_target = false;
                    self.hint = if active {
                        "Selection cancelled."
                    } else {
                        "Click a visible face. Esc cancels."
                    }
                    .into();
                }
            }
        });
        if self.group.enabled {
            ui.small("Applies to matching IDs in the group.");
        }
        if !rows.is_empty() {
            egui::ScrollArea::vertical()
                .id_salt("face-set-list")
                .max_height(102.)
                .show_rows(ui, 24., rows.len(), |ui, range| {
                    for &(id, count, hidden) in &rows[range] {
                        ui.push_id(id, |ui| {
                            ui.horizontal(|ui| {
                                let mut visible = !hidden;
                                let label = if id == 0 {
                                    "Unassigned".to_string()
                                } else {
                                    format!("Set {id}")
                                };
                                if ui
                                    .checkbox(&mut visible, label)
                                    .on_hover_text("Show or hide this group")
                                    .changed()
                                {
                                    action = Some(if visible {
                                        Visibility::Show(id)
                                    } else {
                                        Visibility::Hide(id)
                                    });
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("Solo")
                                            .on_hover_text("Show only this group")
                                            .clicked()
                                        {
                                            action = Some(Visibility::Isolate(id));
                                        }
                                        ui.small(count.to_string())
                                            .on_hover_text("Source polygons");
                                    },
                                );
                            });
                        });
                    }
                });
        }
        if let Some(action) = action {
            self.set_pick = None;
            self.hint = match controller
                .change_face_visibility(action, self.group.settings().map(|(_, ids)| ids))
            {
                Ok(true) => "Visibility updated.".into(),
                Ok(false) => "Visibility unchanged.".into(),
                Err(e) => e.to_string(),
            };
            ui.ctx().request_repaint();
        }
    }
}
