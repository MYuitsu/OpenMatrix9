// SPDX-License-Identifier: LGPL-2.1-or-later
//! Interactive Viewport Control Handles (VCH) emitted by add-on builders via
//! `reply.state["builder_handles"]` (`BuilderEternity`, `BuilderSignet`,
//! `ClayooCreationSignetRing`, `ClayooCreationRing`, `TextOnCurve`, `BuilderRaised`,
//! `BuilderAwardRingBuilder`, `BuilderNautilusBuilder`, `BuilderMillWork`, `BuilderMillArea`).
use super::MatrixApp;
use crate::session::localize_field_label;
use eframe::egui;
use lamynus_addon_abi::session::{Vec3, add, scale};
use lamynus_addons::settings::{Kind, SettingValue};
use lamynus_scene::{camera::Viewport, workspace::ViewState};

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
        let session_id = session.prompt_token().0;
        let capture_id = egui::Id::new(("addon_handle_press", session_id, view.id as u8));
        type Press = (egui::Id, f64, egui::Pos2, egui::Vec2);
        let (press, release, down, focused, pointer_pos) = ui.input(|i| {
            let mut press = None;
            let mut release = None;
            for event in &i.events {
                if let egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, .. } = event {
                    if *pressed { press = Some(*pos); release = None; }
                    else { release = Some(*pos); }
                }
            }
            (press, release, i.pointer.primary_down(), i.focused, i.pointer.interact_pos())
        });
        let shift = super::selection_modifiers(ui).0;
        let enabled = focused && ui.is_enabled() && !egui::Popup::is_any_open(ui.ctx());
        if press.is_some() || !enabled || (!down && release.is_none()) {
            ui.data_mut(|data| data.remove::<Press>(capture_id));
        }
        let mut capture = ui.data(|data| data.get_temp::<Press>(capture_id));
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
            let hit_rect = egui::Rect::from_center_size(pos, egui::Vec2::splat(14.0));
            let response = ui.interact(
                hit_rect,
                widget,
                egui::Sense::click_and_drag(),
            );
            let color = egui::Color32::from_rgb(h.color[0], h.color[1], h.color[2]);

            match h.kind.as_str() {
                "cube" => {
                    let square = egui::Rect::from_center_size(pos, egui::Vec2::splat(10.));
                    painter.rect_filled(square, 1., color);
                    painter.rect_stroke(square, 1., egui::Stroke::new(1., egui::Color32::BLACK), egui::StrokeKind::Inside);
                }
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

            // egui hit-tests at the last position in the frame. A fast move
            // batched with button-down can already be outside the widget.
            // Keep normal widget arbitration when still inside its bounds.
            if enabled && capture.is_none()
                && let Some(start) = press
                && hit_rect.contains(start) && rect.contains(start)
                && ui.ctx().layer_id_at(start) == Some(ui.layer_id())
                && (response.is_pointer_button_down_on() || release.is_some()
                    || pointer_pos.is_some_and(|p| !hit_rect.contains(p)))
                && let Some(axis) = axis_2d.filter(|v| v.length_sq() > 1e-5)
            {
                capture = Some((widget, h.value, start, axis));
            }
            if let Some((owner, value, origin, axis)) = capture
                && owner == widget
                && let Some(pointer) = release.or(pointer_pos)
                && (response.dragged() || response.drag_stopped() || origin.distance(pointer) > 3.)
            {
                let delta_world = f64::from((pointer - origin).dot(axis) / axis.length_sq());
                let mut next = value + delta_world * h.scale;
                if h.key == "pec_amount" && shift {
                    next = (next * 10.).round() / 10.;
                }
                let next = next.clamp(h.min, h.max);
                if (next - h.value).abs() > 1e-9 {
                    edits.push((h.key.clone(), next));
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

        if let Some(captured) = capture {
            ui.data_mut(|data| {
                if down { data.insert_temp(capture_id, captured); }
                else { data.remove::<Press>(capture_id); }
            });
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
