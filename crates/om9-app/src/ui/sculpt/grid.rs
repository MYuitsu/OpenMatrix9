// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::session::sculpt::GridCheck;
pub(super) struct GridControls {
    tolerance: f64,
    report: Option<GridCheck>,
}
impl Default for GridControls {
    fn default() -> Self {
        Self {
            tolerance: 0.01,
            report: None,
        }
    }
}
impl GridControls {
    pub(super) fn show(&mut self, ui: &mut egui::Ui, controller: &mut Controller) -> Result<bool> {
        if self
            .report
            .is_some_and(|check| !controller.grid_current(check))
        {
            self.report = None;
        }
        let mut created = false;
        let mut check = false;
        let mut create = None;
        ui.collapsing("Grid to NURBS", |ui| {
            ui.small("One open rectangular grid. Creates a degree 1 surface and hides the mesh.");
            ui.horizontal_wrapped(|ui| {
                for v in [0.05, 0.01, 0.005, 0.001] {
                    ui.selectable_value(&mut self.tolerance, v, v.to_string());
                }
            });
            shelf_value(
                ui,
                "Tolerance",
                egui::DragValue::new(&mut self.tolerance)
                    .range(0.000001..=1000.)
                    .speed(0.001)
                    .max_decimals(6)
                    .suffix(" mm"),
            );
            if let Some(report) = self.report {
                let [u, v] = report.size;
                let [i, j] = report.worst_cell;
                ui.label(format!("{u} × {v} poles · cell {}, {}", i + 1, j + 1));
                ui.label(format!(
                    "Bound ≤ {:.6} mm",
                    (report.bound_mm * 1e6).ceil() * 1e-6
                ));
                if report.bound_mm <= self.tolerance {
                    if shelf_button(ui, "Create NURBS copy").clicked() {
                        create = Some(report);
                    }
                } else {
                    ui.label("Exceeds tolerance");
                }
                if shelf_button(ui, "Cancel check").clicked() {
                    self.report = None;
                }
            } else {
                check = shelf_button(ui, "Check grid").clicked();
            }
        });
        if check {
            self.report = Some(controller.check_sculpt_grid()?);
        }
        if let Some(report) = create {
            controller.create_sculpt_surface(report, self.tolerance)?;
            self.report = None;
            created = true;
        }
        Ok(created)
    }
}
