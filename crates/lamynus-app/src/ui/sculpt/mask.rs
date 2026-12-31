// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_mask::Filter;

impl Studio {
    pub(super) fn select_preset(&mut self, name: &'static str) {
        self.set_pick = None;
        if !matches!(self.brush, "Sculpt Mask" | "Sculpt Face Set Paint") {
            self.last_shaping_brush = self.brush;
        }
        if name != self.brush
            && (name == "Sculpt Face Set Paint" || self.brush == "Sculpt Face Set Paint")
        {
            self.mask_shape = MaskShape::Brush;
        }
        if name == "Sculpt Mask" && self.brush != name {
            self.before_mask = (self.brush, self.subtract);
            self.mask_smooth = false;
            self.subtract = false;
        } else if self.brush == "Sculpt Mask" && name != self.brush {
            self.subtract = self.before_mask.1;
            self.mask_smooth = false;
        }
        self.brush = name;
    }

    pub(super) fn mask_controls(&mut self, ui: &mut egui::Ui, controller: &mut Controller) {
        let painting = self.brush == "Sculpt Mask";
        let mut action = None;
        let mut visible = controller.sculpt_mask_visible();
        if painting {
            if shelf_button(
                ui,
                &format!(
                    "Back to {}",
                    self.before_mask.0.trim_start_matches("Sculpt ")
                ),
            )
            .clicked()
            {
                self.select_preset(self.before_mask.0);
                return;
            }
            ui.small("Dark areas are protected. Paint or erase with the top buttons.");
            ui.horizontal_wrapped(|ui| {
                for (mode, name) in [
                    (MaskShape::Brush, "Freehand"),
                    (MaskShape::Box, "Box"),
                    (MaskShape::Lasso, "Lasso"),
                    (MaskShape::Line, "Line"),
                    (MaskShape::Polyline, "Polyline"),
                ] {
                    if ui
                        .selectable_value(&mut self.mask_shape, mode, name)
                        .changed()
                    {
                        self.mask_smooth = false;
                    }
                }
            });
            if self.mask_shape == MaskShape::Brush {
                ui.checkbox(&mut self.mask_smooth, "Smooth with brush");
            } else {
                ui.checkbox(&mut self.mask_through, "Through mesh");
                ui.small(if self.mask_shape == MaskShape::Line {
                    "Full strength on the left of the arrow."
                } else if self.mask_shape == MaskShape::Polyline {
                    "Click corners. Enter or click the first point to close. Backspace removes a point. Esc cancels."
                } else {
                    "Full strength inside the outline."
                });
            }
        } else if ui
            .button("Paint mask")
            .on_hover_text("Protect part of the mesh")
            .clicked()
        {
            self.select_preset("Sculpt Mask");
            controller.show_sculpt_mask(true);
            return;
        }
        if !(painting || controller.sculpt_has_mask()) {
            return;
        }
        if self.brush != "Sculpt Face Set Paint" {
            ui.checkbox(&mut visible, "Show mask")
                .on_hover_text("Visibility does not affect protection");
            controller.show_sculpt_mask(visible);
        }
        let mut buttons = |ui: &mut egui::Ui, items: &[Filter]| {
            ui.horizontal_wrapped(|ui| {
                for &op in items {
                    if ui.button(op.label()).clicked() {
                        action = Some(op);
                    }
                }
            });
        };
        buttons(ui, &[Filter::Clear, Filter::Invert, Filter::Fill]);
        ui.collapsing("Mask filters", |ui| {
            buttons(
                ui,
                &[
                    Filter::Grow,
                    Filter::Shrink,
                    Filter::Smooth,
                    Filter::Sharpen,
                    Filter::ContrastUp,
                    Filter::ContrastDown,
                ],
            );
            ui.small("Replace mask from mesh");
            buttons(ui, &[Filter::Boundary, Filter::Cavities, Filter::Ridges]);
        });
        if let Some(op) = action {
            let group = self.group.settings().map(|(_, ids)| ids);
            self.hint = match controller.filter_sculpt_mask(op, group) {
                Ok(true) => format!("{} applied.", op.label()),
                Ok(false) => "Mask unchanged.".into(),
                Err(e) => e.to_string(),
            };
            ui.ctx().request_repaint();
        }
        if painting {
            self.create_set_controls(ui, controller);
        }
        ui.separator();
    }
}

pub(super) fn outline(painter: &egui::Painter, region: &MaskRegion) {
    let to_pos = |p: &[f64; 2]| egui::pos2(p[0] as f32, p[1] as f32);
    let stroke = Stroke::new(1.6, theme::ACCENT);
    if region.shape == MaskShape::Polyline {
        let Some(start) = region.path.first().map(to_pos) else {
            return;
        };
        let mut points: Vec<_> = region.path.iter().map(to_pos).collect();
        for &point in &points {
            painter.circle_filled(point, 2.5, theme::ACCENT);
        }
        let mut closing = false;
        if let Some(cursor) = painter
            .ctx()
            .pointer_hover_pos()
            .filter(|p| painter.clip_rect().contains(*p))
        {
            closing = points.len() >= 3 && cursor.distance(start) <= CLOSE_RADIUS;
            points.push(if closing { start } else { cursor });
            if points.len() >= 3 {
                painter.line_segment([cursor, start], Stroke::new(1., theme::MUTED));
            }
        }
        if points.len() > 1 {
            painter.add(egui::Shape::line(points, stroke));
        }
        painter.circle_stroke(
            start,
            CLOSE_RADIUS,
            Stroke::new(if closing { 3. } else { 1. }, theme::ACCENT),
        );
        return;
    }
    let [a, b, ..] = region.path.as_slice() else {
        return;
    };
    let (a, b) = (to_pos(a), to_pos(b));
    match region.shape {
        MaskShape::Box => {
            painter.rect_stroke(
                Rect::from_two_pos(a, b),
                0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        MaskShape::Line => {
            if a.distance(b) > 1. {
                let direction = (b - a).normalized();
                let extent = painter.clip_rect().size().length();
                painter.line_segment(
                    [a - direction * extent, b + direction * extent],
                    Stroke::new(1., theme::MUTED),
                );
                painter.arrow(a, b - a, stroke);
                painter.line_segment([a, a + Vec2::new(direction.y, -direction.x) * 12.], stroke);
            }
        }
        MaskShape::Lasso => {
            painter.add(egui::Shape::closed_line(
                region.path.iter().map(to_pos).collect(),
                stroke,
            ));
        }
        MaskShape::Brush | MaskShape::Polyline => {}
    }
}

const CLOSE_RADIUS: f32 = 7.;

impl Studio {
    pub(super) fn polyline(&mut self) -> Option<&mut MaskRegion> {
        self.active
            .as_mut()?
            .region
            .as_mut()
            .filter(|r| r.shape == MaskShape::Polyline)
    }

    pub(super) fn polyline_click(
        &mut self,
        controller: &mut Controller,
        point: Option<[f64; 2]>,
    ) -> Result<()> {
        let Some(region) = self.polyline() else {
            return Ok(());
        };
        if let Some(p) = point {
            let first = region.path[0];
            if region.path.len() < 3
                || (p[0] - first[0]).hypot(p[1] - first[1]) > f64::from(CLOSE_RADIUS)
            {
                region.extend(p);
                self.hint = format!("{} points · Enter closes · Esc cancels", region.path.len());
                return Ok(());
            }
        }
        if region.path.len() < 3 {
            self.hint = "Pick at least three corners.".into();
            return Ok(());
        }
        // Reuse the final region sample without adding the hovering cursor as a corner.
        let last = *region.path.last().expect("three or more corners");
        let mut active = self.active.take().expect("active polyline");
        active.sample(crate::session::sculpt::Sample::Move(last, true))?;
        let sets = active.stroke.paints_sets();
        self.hint = if controller.release_sculpt(active)? == Some(true) {
            if sets {
                "Face Sets updated."
            } else {
                "Mask updated."
            }
            .into()
        } else {
            if sets {
                "Face Sets unchanged."
            } else {
                "Mask unchanged."
            }
            .into()
        };
        Ok(())
    }
}
