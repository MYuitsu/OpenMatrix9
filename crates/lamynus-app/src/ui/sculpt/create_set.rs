// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_face_sets::{CreateFrom, SplitBy, edges::Kind};

pub(super) struct EdgePanel {
    open: bool,
    kind: Kind,
    weight: u8,
    cutoff: u8,
}

impl Default for EdgePanel {
    fn default() -> Self {
        Self {
            open: false,
            kind: Kind::Sharp,
            weight: 100,
            cutoff: 50,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum SetAction {
    Mask,
    Visible,
    Islands,
    Angle,
    Existing,
    Uv,
    Material,
    Edge(Kind),
}

pub(in crate::ui) const CREATE_COMMANDS: [(&str, SetAction); 10] = [
    ("SculptFaceSetFromMask", SetAction::Mask),
    ("SculptFaceSetFromVisible", SetAction::Visible),
    ("SculptFaceSetsByIslands", SetAction::Islands),
    ("SculptFaceSetsByAngle", SetAction::Angle),
    ("SculptFaceSetsByBoundaries", SetAction::Existing),
    ("SculptFaceSetsByUV", SetAction::Uv),
    ("SculptFaceSetsByMaterial", SetAction::Material),
    ("SculptFaceSetsBySharp", SetAction::Edge(Kind::Sharp)),
    ("SculptFaceSetsByCrease", SetAction::Edge(Kind::Crease)),
    ("SculptFaceSetsByBevel", SetAction::Edge(Kind::Bevel)),
];

pub(super) fn command(input: &str) -> Option<SetAction> {
    let input = input.trim().trim_start_matches('_');
    if !input.get(..6)?.eq_ignore_ascii_case("sculpt") {
        return None;
    }
    let key = input.replace(' ', "");
    CREATE_COMMANDS
        .iter()
        .find_map(|&(name, action)| name.eq_ignore_ascii_case(&key).then_some(action))
}

impl Studio {
    pub(in crate::ui) fn create_set(&mut self, controller: &mut Controller, action: SetAction) {
        if self.active.is_some() || self.pick_target || self.set_pick.is_some() {
            self.hint = "Finish the stroke or cancel the pick first.".into();
            return;
        }
        self.edge_panel.open = matches!(action, SetAction::Edge(_));
        let source = match action {
            SetAction::Edge(kind) => {
                self.edge_panel.kind = kind;
                CreateFrom::Split(SplitBy::Marked {
                    kind,
                    cutoff: if kind == Kind::Sharp {
                        1
                    } else {
                        self.edge_panel.cutoff
                    },
                })
            }
            SetAction::Mask => CreateFrom::Mask {
                cutoff: self.mask_cutoff,
            },
            SetAction::Visible => CreateFrom::Visible,
            SetAction::Existing => CreateFrom::Split(SplitBy::Existing),
            SetAction::Uv => CreateFrom::Split(SplitBy::Uv),
            SetAction::Material => CreateFrom::Split(SplitBy::Material),
            SetAction::Islands => CreateFrom::Split(SplitBy::Islands),
            SetAction::Angle => CreateFrom::Split(SplitBy::Angle {
                degrees: self.split_angle,
            }),
        };
        self.auto_split = matches!(source, CreateFrom::Split(_));
        match controller.create_face_set(source, self.group.settings().map(|(_, ids)| ids)) {
            Ok(result) => {
                self.select_preset("Sculpt Face Set Paint");
                controller.show_face_sets(true);
                let hid = action == SetAction::Mask && controller.sculpt_mask_visible();
                if hid {
                    controller.show_sculpt_mask(false);
                }
                let title = if result.regions > 1 {
                    format!("{} sets", result.regions)
                } else {
                    format!("Set {}", result.id)
                };
                self.hint = format!(
                    "{title} · {} faces · {} {}.{}",
                    result.faces,
                    result.meshes,
                    if result.meshes == 1 { "mesh" } else { "meshes" },
                    if hid {
                        " Mask hidden, still active."
                    } else {
                        ""
                    }
                );
                if result.skipped > 0 {
                    self.hint
                        .push_str(&format!(" {} skipped (missing data).", result.skipped));
                }
            }
            Err(e) => self.hint = e.to_string(),
        }
    }

    pub(super) fn has_target_mask(&self, controller: &Controller) -> bool {
        controller.sculpt_has_mask()
            || self
                .group
                .has_extension(controller, lamynus_core::sculpt_mask::SLOT)
    }

    pub(super) fn create_set_controls(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        ui.separator();
        let has_mask = self.has_target_mask(controller);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            ui.selectable_value(&mut self.auto_split, false, "Create set")
                .on_hover_text("Create one face set from the mask or visible faces");
            ui.selectable_value(&mut self.auto_split, true, "Auto split")
                .on_hover_text("Rebuild visible face sets using mesh boundaries");
            let size = [ui.available_width(), 24.];
            if self.auto_split && !self.edge_panel.open {
                ui.add_sized(size, egui::DragValue::new(&mut self.split_angle).range(0..=180).speed(1.).suffix("°"))
                    .on_hover_text("By angle joins adjacent faces up to this angle. A smaller angle creates finer groups.");
            } else if !self.auto_split && has_mask {
                ui.add_sized(size, egui::DragValue::new(&mut self.mask_cutoff).range(1..=100).speed(1.).suffix("%"))
                    .on_hover_text("From mask uses the minimum average mask weight across the corners of each visible polygon");
            }
        });
        if self.auto_split {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.edge_panel.open, false, "Faces");
                ui.selectable_value(&mut self.edge_panel.open, true, "Edges")
                    .on_hover_text("Use Sharp, Crease or Bevel Weight on original mesh edges");
            });
            if self.edge_panel.open {
                self.edge_controls(ui, controller);
                return;
            }
        }
        let actions = if self.auto_split {
            [
                (
                    SetAction::Islands,
                    "By islands",
                    "Group visible faces that share edges. Touching at a point does not connect islands.",
                ),
                (
                    SetAction::Angle,
                    "By angle",
                    "Split at sharper edges. Only edges with two incident faces can join regions.",
                ),
            ]
        } else {
            [
                (
                    SetAction::Mask,
                    "From mask",
                    "Use the cutoff on visible faces. The mask stays active but hidden.",
                ),
                (
                    SetAction::Visible,
                    "From visible",
                    "Merge unhidden faces, including the back. Hidden groups keep their labels.",
                ),
            ]
        };
        self.set_buttons(ui, controller, actions, has_mask);
        if self.auto_split {
            let boundaries = [
                (
                    SetAction::Existing,
                    "By sets",
                    "Keep old boundaries and split disconnected patches, including unassigned faces.",
                ),
                (
                    SetAction::Uv,
                    "By UV",
                    "Split at UV seams. Both endpoints must match on the two faces.",
                ),
            ];
            self.set_buttons(ui, controller, boundaries, has_mask);
            ui.columns(2, |cols| {
                let size = [cols[0].available_width(), 25.];
                if cols[0]
                    .add_sized(size, egui::Button::new("By material"))
                    .on_hover_text("Group connected faces by material. Unassigned faces inherit the mesh material.")
                    .clicked()
                {
                    self.create_set(controller, SetAction::Material);
                    cols[0].ctx().request_repaint();
                }
                self.material_menu(&mut cols[1], controller);
            });
        }
    }

    fn edge_controls(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        let panel = &mut self.edge_panel;
        ui.horizontal(|ui| {
            for (kind, label) in [
                (Kind::Sharp, "Sharp"),
                (Kind::Crease, "Crease"),
                (Kind::Bevel, "Bevel"),
            ] {
                ui.selectable_value(&mut panel.kind, kind, label);
            }
        });
        let kind = panel.kind;
        if kind != Kind::Sharp {
            shelf_value(
                ui,
                "Mark weight",
                egui::DragValue::new(&mut panel.weight)
                    .range(1..=100)
                    .suffix("%"),
            )
            .on_hover_text("Weight to write when marking borders");
        }
        let mut edit = None;
        ui.horizontal(|ui| {
            if ui.button("Mark borders").on_hover_text("Mark shared edges between different visible Face Sets. Other edges keep their marks.").clicked(){
                edit=Some(Some(panel.weight));
            }
            if ui.button("Clear marks").on_hover_text("Clear this edge type on the whole target, including hidden faces. Other types stay unchanged.").clicked(){
                edit=Some(None);
            }
        });
        if let Some(value) = edit {
            if self.set_pick.is_some() {
                self.hint = "Cancel the pick first.".into();
                return;
            }
            self.hint = match controller.edit_edge_marks(
                kind,
                value,
                self.group.settings().map(|(_, ids)| ids),
            ) {
                Ok(0) if value.is_some() => {
                    "No new borders. Paint two adjacent groups or change the weight.".into()
                }
                Ok(0) => "No marks of this type.".into(),
                Ok(count) => format!("{kind:?} · {count} edges changed."),
                Err(e) => e.to_string(),
            };
            ui.ctx().request_repaint();
        }
        if kind != Kind::Sharp {
            shelf_value(
                ui,
                "Split at ≥",
                egui::DragValue::new(&mut panel.cutoff)
                    .range(1..=100)
                    .suffix("%"),
            )
            .on_hover_text("Weights at or above this threshold block connections.");
        }
        let label = match kind {
            Kind::Sharp => "Split by Sharp",
            Kind::Crease => "Split by Crease",
            Kind::Bevel => "Split by Bevel",
        };
        if shelf_button(ui, label)
            .on_hover_text("Rebuild visible groups without crossing marked edges.")
            .clicked()
        {
            self.create_set(controller, SetAction::Edge(kind));
            ui.ctx().request_repaint();
        }
    }

    fn material_menu(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        let mut choice = None;
        ui.menu_button("Face slots", |ui| {
            ui.set_min_width(180.);
            ui.set_max_width(230.);
            ui.strong("Assign to visible faces");
            ui.small("For Sculpt grouping only. CAD appearance stays unchanged.");
            let materials = &controller.document().exchange.materials;
            if materials.is_empty() {
                ui.small("No render materials in this document.");
            }
            egui::ScrollArea::vertical()
                .max_height(175.)
                .show(ui, |ui| {
                    for (&id, mat) in materials {
                        ui.push_id(id, |ui| {
                            if ui.button(&mat.name).clicked() {
                                choice = Some(Some(id));
                                ui.close();
                            }
                        });
                    }
                });
            ui.separator();
            if ui
                .button("Use mesh on all")
                .on_hover_text("Remove all face overrides, including hidden faces.")
                .clicked()
            {
                choice = Some(None);
                ui.close();
            }
        });
        if let Some(material) = choice {
            if self.set_pick.is_some() {
                self.hint = "Cancel the pick first.".into();
                return;
            }
            self.hint = match controller
                .assign_face_material(material, self.group.settings().map(|(_, ids)| ids))
            {
                Ok(true) if material.is_some() => {
                    "Visible faces assigned. Use By material to split.".into()
                }
                Ok(true) => "All faces now use the mesh material.".into(),
                Ok(false) => "No face slots changed.".into(),
                Err(e) => e.to_string(),
            };
            ui.ctx().request_repaint();
        }
    }

    fn set_buttons(
        &mut self,
        ui: &mut egui::Ui,
        controller: &mut Controller,
        actions: [(SetAction, &str, &str); 2],
        has_mask: bool,
    ) {
        ui.columns(2, |cols| {
            for (col, (action, text, tip)) in cols.iter_mut().zip(actions) {
                let size = [col.available_width(), 25.];
                if col
                    .add_enabled_ui(action != SetAction::Mask || has_mask, |ui| {
                        ui.add_sized(size, egui::Button::new(text))
                    })
                    .inner
                    .on_hover_text(tip)
                    .on_disabled_hover_text("Paint a mask first")
                    .clicked()
                {
                    self.create_set(controller, action);
                    col.ctx().request_repaint();
                }
            }
        });
    }
}
