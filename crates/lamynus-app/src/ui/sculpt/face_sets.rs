// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

impl Studio {
    pub(super) fn face_controls(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        let paint = self.brush == "Sculpt Face Set Paint";
        let has_sets = controller.sculpt_has_sets()
            || self
                .group
                .has_extension(controller, lamynus_core::sculpt_face_sets::SLOT);
        if !paint {
            if ui
                .button("Paint face sets")
                .on_hover_text("Group polygons without changing their material")
                .clicked()
            {
                self.select_preset("Sculpt Face Set Paint");
                controller.show_face_sets(true);
                return;
            }
            if !has_sets {
                return;
            }
        } else {
            for row in [
                [(FaceMode::New, "New"), (FaceMode::Extend, "Extend")],
                [
                    (FaceMode::Smooth, "Smooth edge"),
                    (FaceMode::Erase, "Erase"),
                ],
            ] {
                ui.columns(2, |cols| {
                    for (col, (mode, name)) in cols.iter_mut().zip(row) {
                        if col
                            .add_sized(
                                [col.available_width(), 24.],
                                egui::Button::new(name).selected(self.face_mode == mode),
                            )
                            .clicked()
                        {
                            self.face_mode = mode;
                            if mode == FaceMode::Extend {
                                self.mask_shape = MaskShape::Brush;
                            }
                        }
                    }
                });
            }
            ui.small(match self.face_mode {
                FaceMode::New => "One new set per stroke.",
                FaceMode::Extend => "Start on a coloured face, then drag to extend its group.",
                FaceMode::Smooth => {
                    "Use the majority group of neighbouring faces. Ties stay unchanged."
                }
                FaceMode::Erase => "Remove group labels without deleting faces.",
            });
            if self.face_mode != FaceMode::Extend {
                ui.horizontal_wrapped(|ui| {
                    for (shape, name) in [
                        (MaskShape::Brush, "Freehand"),
                        (MaskShape::Box, "Box"),
                        (MaskShape::Lasso, "Lasso"),
                        (MaskShape::Line, "Line"),
                        (MaskShape::Polyline, "Polyline"),
                    ] {
                        ui.selectable_value(&mut self.mask_shape, shape, name);
                    }
                });
                if self.mask_shape != MaskShape::Brush {
                    ui.checkbox(&mut self.mask_through, "Through mesh");
                    ui.small(match self.mask_shape {
                        MaskShape::Polyline => {
                            "Click corners. Enter closes, Backspace undoes a corner, Esc cancels."
                        }
                        MaskShape::Line => "Select whole faces on the left of the arrow.",
                        _ => "Only faces fully inside the outline are included.",
                    });
                }
            }
        }
        if paint {
            self.create_set_controls(ui, controller);
        }
        ui.horizontal_wrapped(|ui| {
            let mut show = controller.face_sets_visible();
            if ui
                .checkbox(&mut show, "Show face sets")
                .on_hover_text("Painting shows the colours again")
                .changed()
            {
                controller.show_face_sets(show);
            }
            if paint && self.has_target_mask(controller) {
                let mut show_mask = controller.sculpt_mask_visible();
                if ui
                    .checkbox(&mut show_mask, "Show mask")
                    .on_hover_text("Hidden masks still protect the surface")
                    .changed()
                {
                    controller.show_sculpt_mask(show_mask);
                }
            }
        });
        if has_sets {
            self.visibility_controls(ui, controller);
            let mut action = None;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button("Mask borders")
                    .on_hover_text("Replace mask with internal boundaries between groups")
                    .clicked()
                {
                    action = Some(true);
                }
                if ui
                    .button("Clear sets")
                    .on_hover_text("Remove all face labels on the target meshes")
                    .clicked()
                {
                    action = Some(false);
                }
            });
            if let Some(boundary) = action {
                self.set_pick = None;
                self.hint = match controller
                    .face_set_action(self.group.settings().map(|(_, ids)| ids), boundary)
                {
                    Ok(true) if boundary => {
                        controller.show_sculpt_mask(true);
                        "Mask replaced by Face Set borders.".into()
                    }
                    Ok(true) => "Face Sets cleared.".into(),
                    Ok(false) => "No changes.".into(),
                    Err(e) => e.to_string(),
                };
                ui.ctx().request_repaint();
            }
        }
        ui.separator();
    }
}
