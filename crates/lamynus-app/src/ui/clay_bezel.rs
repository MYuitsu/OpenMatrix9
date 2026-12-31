// SPDX-License-Identifier: LGPL-2.1-or-later
use super::MatrixApp;
use eframe::egui;
use lamynus_addon_abi::session::{Vec3, add, scale};
use lamynus_addons::settings::SettingValue;
use lamynus_scene::{camera::Viewport, workspace::ViewState};

#[derive(serde::Deserialize)]
struct Handles {
    origin: Vec3,
    outward: Vec3,
    up: Vec3,
    shoulder: Vec3,
    length: f64,
    angle: f64,
    dome: f64,
    dimensions: Option<Dimensions>,
}

#[derive(serde::Deserialize)]
struct Dimensions {
    seat_height_tip: Vec3,
    top_tip: (Vec3, Vec3),
    base_tip: (Vec3, Vec3),
    bottom_disc: Vec3,
    height: f64,
    lean_angle: f64,
    lip: f64,
    top: f64,
    base: f64,
}

// Resolve screen motion into the two axes of the local section. In an edge-on view
// only the component along the visible axis can be determined.
fn section_delta(x: egui::Vec2, y: egui::Vec2, d: egui::Vec2) -> [f64; 2] {
    let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
    let det = cross(x, y);
    if det.abs() > 0.03 * x.length() * y.length() && det.abs() > 1e-5 {
        [f64::from(cross(d, y) / det), f64::from(cross(x, d) / det)]
    } else if x.length_sq() > y.length_sq() && x.length_sq() > 1e-5 {
        [f64::from(d.dot(x) / x.length_sq()), 0.]
    } else if y.length_sq() > 1e-5 {
        [0., f64::from(d.dot(y) / y.length_sq())]
    } else {
        [0., 0.]
    }
}

impl MatrixApp {
    pub(super) fn clay_bezel_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.addon_session() else {
            return;
        };
        if !matches!(session.code.as_str(), "TSClayBezel" | "ClayooCreationClayooBezel")
            || !matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_setting_tools")
        {
            return;
        }
        let Some(data) = session.reply.state.get("clay_bezel_handles") else {
            return;
        };
        let Ok(h) = serde_json::from_value::<Handles>(data.clone()) else {
            return;
        };
        let id = ui.id().with((session.prompt_token().0, view.id as u8));
        let units = self.controller.document().page_unit.factor();
        let project = |p: Vec3| {
            view.camera
                .project(scale(p, 1. / units), viewport)
                .ok()
                .flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32))
        };
        let edits = handle_edits(ui, id, &h, project, rect);
        if edits.is_empty() {
            return;
        }
        let previous: Vec<_> = edits
            .iter()
            .filter_map(|(key, _)| {
                self.controller
                    .addon_builder()?
                    .value(key)
                    .cloned()
                    .map(|v| (*key, v))
            })
            .collect();
        for (key, value) in edits {
            if let Err(e) = self
                .controller
                .set_builder_value(key, SettingValue::Float(value))
            {
                self.status.error(&e.to_string());
            }
        }
        self.controller.refresh_builder_preview();
        // Keep the handle captured and recoverable when dragged past a valid section.
        if let Some(session) = self.controller.addon_session()
            && session.reply.preview.is_empty()
        {
            self.status.error(&session.reply.prompt);
            for (key, value) in previous {
                let _ = self.controller.set_builder_value(key, value);
            }
            self.controller.refresh_builder_preview();
        }
    }
}

fn handle_edits(
    ui: &mut egui::Ui,
    id: egui::Id,
    h: &Handles,
    project: impl Fn(Vec3) -> Option<egui::Pos2>,
    rect: egui::Rect,
) -> Vec<(&'static str, f64)> {
    let (sin, cos) = h.angle.to_radians().sin_cos();
    let foot = add(
        h.origin,
        add(
            scale(h.outward, -h.length * cos),
            scale(h.up, -h.length * sin),
        ),
    );
    let crest = add(h.shoulder, scale(h.up, h.dome));
    let mut edits = Vec::new();
    let length = ("sdb_seat_length", "Seat Length (mm)", h.length, 0., f64::MAX);
    let angle = ("sdb_seat_angle", "Seat Angle (°)", h.angle, -360., 360.);
    let dome = ("sdb_dome_height", "Dome Height (mm)", h.dome, 0., f64::MAX);
    let mut controls=vec![(foot,h.outward,vec![length,angle]),(crest,h.up,vec![dome])];
    if let Some(d)=&h.dimensions {
        controls.extend([
            (d.seat_height_tip,h.up,vec![("sdb_lip","Seat Height (mm)",d.lip,0.,3.)]),
            (d.top_tip.0,d.top_tip.1,vec![("sdb_top","Top Thickness (mm)",d.top,0.1,5.)]),
            (d.base_tip.0,d.base_tip.1,vec![("sdb_base","Bottom Thickness (mm)",d.base,0.1,5.)]),
            (d.bottom_disc,h.outward,vec![("sdb_height","Global Height (mm)",d.height,0.2,20.),("sdb_angle","Bezel Angle (°)",d.lean_angle,-45.,45.)]),
        ]);
    }
    for (tip, axis, fields) in controls {
        let (Some(pos), Some(px), Some(py)) = (
            project(tip),
            project(add(tip, axis)),
            project(add(tip, h.up)),
        ) else {
            continue;
        };
        if !rect.contains(pos) {
            continue;
        }
        let (key, label, value, min, max) = fields[0];
        let widget = id.with(key);
        let response = ui.interact(
            egui::Rect::from_center_size(pos, egui::Vec2::splat(13.)),
            widget,
            egui::Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        if fields.len() == 2 {
            painter.circle_filled(pos, 5., egui::Color32::from_rgb(225, 199, 157));
            painter.circle_stroke(pos, 5., egui::Stroke::new(1., egui::Color32::BLACK));
        } else {
            let dir = (px - pos).normalized();
            painter.arrow(
                pos - 11. * dir,
                11. * dir,
                egui::Stroke::new(2., egui::Color32::from_rgb(242, 84, 76)),
            );
        }
        if response.dragged() {
            let (dx, dy) = (px - pos, py - pos);
            let delta = ui.input(|i| i.pointer.delta());
            if key == length.0 {
                let [du, dv] = section_delta(dx, dy, delta);
                let (u, v) = (h.length * cos - du, h.length * sin - dv);
                let angle = if u.hypot(v) < 1e-9 {
                    h.angle
                } else {
                    let a = v.atan2(u).to_degrees();
                    (a + 360. * ((h.angle - a) / 360.).round()).clamp(-360., 360.)
                };
                edits.extend([("sdb_seat_length", u.hypot(v)), ("sdb_seat_angle", angle)]);
            } else if key == "sdb_height" {
                let height=fields[0];
                let lean=fields[1];
                let [du, dv] = section_delta(dx, dy, delta);
                let next_height = (height.2 - dv).clamp(height.3, height.4);
                let radial = height.2 * lean.2.to_radians().tan() + du;
                edits.extend([(height.0, next_height), (lean.0,
                    radial.atan2(next_height).to_degrees().clamp(lean.3, lean.4))]);
            } else if dx.length_sq() > 1e-5 {
                edits.push((key, (value + f64::from(delta.dot(dx) / dx.length_sq())).clamp(min, max)));
            }
        }
        let opening_editor = response.double_clicked();
        let popup_id = widget.with("values");
        let focus_id = popup_id.with("initial focus");
        if opening_editor {
            ui.data_mut(|data| data.insert_temp(focus_id, true));
            egui::Popup::open_id(ui.ctx(), popup_id);
        }
        egui::Popup::from_response(&response)
            .id(popup_id)
            .open_memory(None)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                super::theme::readable_tool_style(ui);
                for &(key, label, mut value, min, max) in &fields {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        let range = min..=max;
                        if key != "sdb_seat_angle" && !ui.is_sizing_pass() && ui.is_enabled()
                            && ui.data_mut(|data| data.remove_temp::<bool>(focus_id)).is_some()
                        {
                            let edit_id = ui.next_auto_id();
                            ui.memory_mut(|memory| memory.request_focus(edit_id));
                        }
                        let field =
                            ui.add(egui::DragValue::new(&mut value).range(range).speed(0.01));
                        if field.changed() {
                            edits.push((key, value));
                        }
                    });
                }
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                    ui.close();
                }
            });
        response.on_hover_text(if key == length.0 {
            "Seat Length / Seat Angle"
        } else if key == "sdb_height" {
            "Global Height / Bezel Angle"
        } else {
            label
        });
    }
    edits
}
