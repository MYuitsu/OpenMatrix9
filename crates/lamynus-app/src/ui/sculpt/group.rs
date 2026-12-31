// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::identity::ObjectId;
use lamynus_scene::sculpt::GroupMapping;

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Free,
    Sync,
    Radial,
}

pub(super) struct GroupControls {
    ids: Vec<ObjectId>,
    skipped: usize,
    pub(super) enabled: bool,
    mode: Mode,
    proportional: bool,
    axis: usize,
    sectors: usize,
    center: [f64; 3],
}
impl GroupControls {
    pub(super) fn new(controller: &Controller) -> Self {
        let ids = controller.sculpt_group_ids();
        Self {
            skipped: controller.selected().len() - ids.len(),
            sectors: ids.len().clamp(2, 360),
            ids,
            enabled: false,
            mode: Mode::Free,
            proportional: true,
            axis: 2,
            center: [0.; 3],
        }
    }

    pub(super) fn has_extension(&self, controller: &Controller, slot: &str) -> bool {
        self.enabled
            && self.ids.iter().any(|id| {
                controller
                    .document()
                    .entities
                    .get(id)
                    .is_some_and(|e| e.extension(slot).is_some())
            })
    }

    pub(super) fn settings(&self) -> Option<(GroupMapping, &[ObjectId])> {
        self.enabled.then_some((
            match self.mode {
                Mode::Free => GroupMapping::Free,
                Mode::Sync => GroupMapping::Sync {
                    proportional: self.proportional,
                },
                Mode::Radial => GroupMapping::Radial {
                    axis: self.axis,
                    center: self.center,
                    sectors: self.sectors,
                },
            },
            &self.ids,
        ))
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui) -> bool {
        if self.ids.len() + self.skipped < 2 {
            return false;
        }
        let previous = self.enabled;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.enabled, false, "Single");
            ui.add_enabled_ui(self.ids.len() >= 2, |ui| {
                ui.selectable_value(
                    &mut self.enabled,
                    true,
                    format!("Group ({})", self.ids.len()),
                )
                .on_hover_text(
                    "Use the editable fixed-topology meshes selected before entering Sculpt",
                );
            });
        });
        if self.skipped > 0 {
            ui.small(format!("{} skipped · fixed meshes only", self.skipped));
        }
        if self.enabled {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.mode, Mode::Free, "Free");
                ui.selectable_value(&mut self.mode, Mode::Sync, "Sync");
                ui.selectable_value(&mut self.mode, Mode::Radial, "Radial");
            });
            match self.mode {
                Mode::Free => {
                    ui.small("Follow the front mesh under the cursor.");
                }
                Mode::Sync => {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.proportional, true, "Proportional");
                        ui.selectable_value(&mut self.proportional, false, "Same mm");
                    });
                    ui.small("Align local axes at mesh centers.");
                }
                Mode::Radial => {
                    ui.horizontal(|ui| {
                        ui.label("Axis");
                        for (i, label) in ["X", "Y", "Z"].into_iter().enumerate() {
                            ui.selectable_value(&mut self.axis, i, label);
                        }
                    });
                    shelf_value(
                        ui,
                        "Sectors",
                        egui::DragValue::new(&mut self.sectors).range(2..=360),
                    );
                    ui.label("World center");
                    for (i, label) in ["X", "Y", "Z"].into_iter().enumerate() {
                        if self.axis != i {
                            shelf_value(
                                ui,
                                label,
                                egui::DragValue::new(&mut self.center[i])
                                    .speed(0.1)
                                    .suffix(" mm"),
                            );
                        }
                    }
                }
            }
            ui.small("Highest level · one Undo per stroke");
        }
        ui.separator();
        previous != self.enabled
    }
}
