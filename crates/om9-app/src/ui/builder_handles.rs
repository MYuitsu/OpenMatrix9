// SPDX-License-Identifier: LGPL-2.1-or-later
//! Interactive Viewport Control Handles (VCH) emitted by add-on builders via
//! `reply.state["builder_handles"]` (`BuilderEternity`, `BuilderSignet`,
//! `ClayooCreationSignetRing`, `ClayooCreationRing`, `TextOnCurve`, `BuilderRaised`,
//! `BuilderAwardRingBuilder`, `BuilderNautilusBuilder`, `BuilderMillWork`, `BuilderMillArea`).
use super::MatrixApp;
use crate::session::localize_field_label;
use eframe::egui;
use om9_addon_abi::session::{Vec3, add, scale};
use om9_addons::settings::{Kind, SettingValue};
use om9_scene::{camera::Viewport, workspace::ViewState};

#[derive(serde::Deserialize)]
struct AddonHandle {
    id: String,
    key: String,
    label: String,
    pos: Vec3,
    axis: Vec3,
    value: f64,
    min: f64,
    max: f64,
    scale: f64,
    color: [u8; 3],
    kind: String,
}

impl MatrixApp {
    pub(super) fn addon_builder_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.addon_session() else {
            return;
        };
        let Some(raw) = session.reply.state.get("builder_handles") else {
            return;
        };
        let Ok(handles) = serde_json::from_value::<Vec<AddonHandle>>(raw.clone()) else {
            return;
        };
        if handles.is_empty() {
            return;
        }
        let units = self.controller.document().page_unit.factor();
        let project = |p: Vec3| {
            view.camera
                .project(scale(p, 1.0 / units), viewport)
                .ok()
                .flatten()
                .map(|q| egui::pos2(q.screen[0] as f32, q.screen[1] as f32))
        };

        let mut edits: Vec<(String, f64)> = Vec::new();
        let painter = ui.painter_at(rect);

        for h in &handles {
            let Some(pos) = project(h.pos) else {
                continue;
            };
            if !rect.contains(pos) {
                continue;
            }
            let px = project(add(h.pos, h.axis));
            let axis_2d = px.map(|q| q - pos);
            let axis_len_sq = axis_2d.map_or(0.0, |v| v.length_sq());
            if h.kind != "dot" && axis_len_sq < 0.25 {
                continue;
            }

            let widget = egui::Id::new(("addon_builder_handle", view.id as u8, &h.id));
            let response = ui.interact(
                egui::Rect::from_center_size(pos, egui::Vec2::splat(14.0)),
                widget,
                egui::Sense::click_and_drag(),
            );
            let color = egui::Color32::from_rgb(h.color[0], h.color[1], h.color[2]);

            match h.kind.as_str() {
                "dot" => {
                    painter.circle_filled(pos, 5.5, color);
                    painter.circle_stroke(pos, 5.5, egui::Stroke::new(1.2, egui::Color32::BLACK));
                }
                "disc" => {
                    painter.circle_filled(pos, 5.0, color);
                    painter.circle_stroke(pos, 5.0, egui::Stroke::new(1.0, egui::Color32::BLACK));
                }
                _ => {
                    if let Some(v) = axis_2d.filter(|v| v.length_sq() > 1e-4) {
                        let dir = v.normalized();
                        painter.arrow(pos - 11.0 * dir, 11.0 * dir, egui::Stroke::new(2.0, color));
                    }
                    painter.circle_filled(pos, 3.0, color);
                    painter.circle_stroke(pos, 3.0, egui::Stroke::new(0.8, egui::Color32::BLACK));
                }
            }

            if response.dragged() && axis_len_sq > 1e-5 {
                if let Some(dx) = axis_2d {
                    let delta = ui.input(|i| i.pointer.delta());
                    let delta_world = f64::from(delta.dot(dx) / axis_len_sq);
                    let next = (h.value + delta_world * h.scale).clamp(h.min, h.max);
                    if (next - h.value).abs() > 1e-9 {
                        edits.push((h.key.clone(), next));
                    }
                }
            }

            let opening_editor = response.double_clicked();
            let tr = self.controller.tr();
            let shown_label = self
                .controller
                .addon_builder()
                .and_then(|b| b.specs.iter().find(|s| s.key == h.key))
                .map(|spec| localize_field_label(tr, spec))
                .unwrap_or_else(|| tr.text(&h.label));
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
                    ui.horizontal(|ui| {
                        ui.label(&shown_label);
                        let mut value = h.value;
                        if !ui.is_sizing_pass()
                            && ui.is_enabled()
                            && ui.data_mut(|data| data.remove_temp::<bool>(focus_id)).is_some()
                        {
                            let edit_id = ui.next_auto_id();
                            ui.memory_mut(|memory| memory.request_focus(edit_id));
                        }
                        let field = ui.add(
                            egui::DragValue::new(&mut value)
                                .range(h.min..=h.max)
                                .speed(0.05),
                        );
                        if field.changed() {
                            edits.push((h.key.clone(), value));
                        }
                    });
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                        ui.close();
                    }
                });

            response.on_hover_text(shown_label);
        }

        if edits.is_empty() {
            return;
        }
        let previous: Vec<(String, SettingValue)> = edits
            .iter()
            .filter_map(|(key, _)| {
                self.controller
                    .addon_builder()?
                    .value(key)
                    .cloned()
                    .map(|v| (key.clone(), v))
            })
            .collect();
        for (key, value) in edits {
            let typed = self
                .controller
                .addon_builder()
                .and_then(|b| b.specs.iter().find(|s| s.key == key))
                .map(|s| match s.kind {
                    Kind::Int { .. } => SettingValue::Int(value.round() as i64),
                    _ => SettingValue::Float(value),
                })
                .unwrap_or(SettingValue::Float(value));
            if let Err(e) = self.controller.set_builder_value(&key, typed) {
                self.status.error(&e.to_string());
            }
        }
        self.controller.refresh_builder_preview();
        if let Some(session) = self.controller.addon_session()
            && session.reply.preview.is_empty()
            && session.reply.preview_transforms.is_empty()
        {
            self.status.error(&session.reply.prompt);
            for (key, value) in previous {
                let _ = self.controller.set_builder_value(&key, value);
            }
            self.controller.refresh_builder_preview();
        }
    }
}
