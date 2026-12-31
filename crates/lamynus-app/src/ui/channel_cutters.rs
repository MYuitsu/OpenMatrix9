// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating panels and viewport previews/VCH handles for Channel Builder, Micro Prong Cutter,
//! Bright Cut Channel, and Bright Cutter (`LAMYNUS-L2-04-17`, manual book 2 pp. 280–286).

use eframe::egui;
use lamynus_core::cutters::{
    boolean::{BooleanMode, CutterKeep},
    brightcut::BrightMode,
    channel::{ChannelEnd, ChannelExtType, ChannelMiddle},
    microprong::MicroProngMode,
};
use lamynus_core::geometry::Transform;
use lamynus_scene::camera::Viewport;

use super::MatrixApp;
use crate::session::channel_cutters::RowTool;

const WIRE: egui::Color32 = egui::Color32::from_rgb(122, 224, 152);
const CUT_WIRE: egui::Color32 = egui::Color32::from_rgb(245, 194, 118);

fn number_row(ui: &mut egui::Ui, label: &str, value: &mut f64, suffix: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::DragValue::new(value)
                    .speed(0.25)
                    .suffix(suffix)
                    .max_decimals(2),
            )
            .changed()
        })
        .inner
    })
    .inner
}

fn toggle_row(ui: &mut egui::Ui, label: &str, value: &mut bool) -> bool {
    ui.checkbox(value, label).changed()
}

impl MatrixApp {
    /// Draw live wireframe previews for the active Channel / Micro Prong / Bright Cut session.
    pub(super) fn row_cutters_preview_ui(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.row_cutter_session() else {
            return;
        };
        let Ok(projector) = view.camera.projector(viewport) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let identity = Transform::identity();
        let cutter_stroke = egui::Stroke::new(1.25, WIRE);
        for mesh in &session.cutters {
            let edges = super::gem::gem_preview_edges(mesh);
            for [a, b] in
                super::gem::gem_preview_segments_with_edges(mesh, &identity, &projector, &edges)
            {
                painter.line_segment([a, b], cutter_stroke);
            }
        }
        for cut in &session.cuts {
            let cut_stroke = egui::Stroke::new(1.1, CUT_WIRE);
            let edges = super::gem::gem_preview_edges(&cut.result);
            for [a, b] in
                super::gem::gem_preview_segments_with_edges(&cut.result, &identity, &projector, &edges)
            {
                painter.line_segment([a, b], cut_stroke);
            }
        }
        let hud_text = if session.pick_gems {
            "Pick Gem(s) in viewport".to_owned()
        } else if session.pick_surface {
            "Pick Target Surface(s) in viewport".to_owned()
        } else {
            format!(
                "{} · {} stone(s) · {:.2} mm³",
                session.tool.label(),
                session.stones.len(),
                session.total_volume_mm3()
            )
        };
        let hud_pos = egui::pos2(rect.right() - 12.0, rect.top() + 10.0);
        let galley = ui.fonts_mut(|f| {
            f.layout_no_wrap(hud_text, egui::FontId::proportional(11.5), WIRE)
        });
        let bg = egui::Rect::from_min_size(
            egui::pos2(hud_pos.x - galley.size().x - 14.0, hud_pos.y),
            galley.size() + egui::vec2(14.0, 8.0),
        );
        painter.rect_filled(bg, 4.0, egui::Color32::from_rgba_unmultiplied(18, 26, 22, 200));
        painter.rect_stroke(
            bg,
            4.0,
            egui::Stroke::new(1.0, WIRE.gamma_multiply(0.45)),
            egui::StrokeKind::Inside,
        );
        painter.galley(bg.min + egui::vec2(7.0, 4.0), galley, WIRE);
    }

    /// Interactive VCH handles for row cutters on the first stone.
    pub(super) fn row_cutters_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.row_cutter_session() else {
            return;
        };
        if session.pick_gems || session.pick_surface {
            return;
        }
        let Some(stone) = session.stones.first().cloned() else {
            return;
        };
        let r = stone.spec.width_mm.max(stone.spec.length_mm) * 0.5;
        let handles: Vec<(&'static str, &str, [f64; 3], egui::Color32)> = match session.tool {
            RowTool::ChannelBuilder => vec![
                ("ch_width", "Channel Width", [0.0, session.channel.width_mm * 0.5, 0.0], egui::Color32::from_rgb(76, 198, 245)),
                ("ch_depth", "Channel Depth", [0.0, 0.0, -session.channel.depth_mm], egui::Color32::from_rgb(90, 145, 255)),
                ("ch_z", "Z Offset", [-r, 0.0, session.channel.z_offset_mm], egui::Color32::from_rgb(245, 168, 76)),
            ],
            RowTool::MicroProng => {
                let half_mid = if session.microprong.middle_width_mm > 0.0 {
                    session.microprong.middle_width_mm * 0.5
                } else {
                    session.microprong.radius_mm
                };
                let start_w = if session.microprong.start_width_mm > 0.0 {
                    session.microprong.start_width_mm * 0.5
                } else {
                    half_mid
                };
                let end_w = if session.microprong.end_width_mm > 0.0 {
                    session.microprong.end_width_mm * 0.5
                } else {
                    half_mid
                };
                vec![
                    ("mp_len", "Prong Cut Length", [0.0, r * 0.5 + session.microprong.length_mm * 0.5, 0.0], egui::Color32::from_rgb(245, 224, 72)),
                    ("mp_drop", "Drop", [0.0, 0.0, -session.microprong.drop_mm], egui::Color32::from_rgb(245, 224, 72)),
                    ("mp_height", "Height", [0.0, 0.0, session.microprong.height_mm], egui::Color32::from_rgb(245, 224, 72)),
                    ("mp_mid_w", "Middle Width", [half_mid, 0.0, 0.0], egui::Color32::from_rgb(245, 168, 76)),
                    ("mp_w_adj", "Width Adjustment", [-half_mid - session.microprong.width_adjustment_mm, 0.0, 0.0], egui::Color32::from_rgb(245, 224, 72)),
                    ("mp_bend", "Bend", [0.0, -r * 0.5, session.microprong.bend], egui::Color32::from_rgb(245, 168, 76)),
                    ("mp_start", "Start Width", [start_w, -r * 0.75, 0.0], egui::Color32::from_rgb(176, 108, 245)),
                    ("mp_end", "End Width", [end_w, r * 0.75, 0.0], egui::Color32::from_rgb(176, 108, 245)),
                ]
            }
            RowTool::BrightCutChannel | RowTool::BrightCutter => vec![
                ("br_depth", "Depth", [0.0, 0.0, -session.bright.depth_mm], egui::Color32::from_rgb(90, 145, 255)),
                ("br_height", "Height", [r, 0.0, session.bright.height_mm], egui::Color32::from_rgb(106, 224, 134)),
            ],
        };

        let painter = ui.painter_at(rect);
        let mut active_drag: Option<(&'static str, f64, f64)> = None;
        for (tag, tip, local_pt, color) in handles {
            let Ok(world) = stone.placement.point(local_pt) else {
                continue;
            };
            let Ok(Some(proj)) = view.camera.project(world, viewport) else {
                continue;
            };
            let pos = egui::pos2(proj.screen[0] as f32, proj.screen[1] as f32);
            if !rect.contains(pos) {
                continue;
            }
            let resp = ui.interact(
                egui::Rect::from_center_size(pos, egui::vec2(14.0, 14.0)),
                egui::Id::new(("row_cutter_vch", view.id.title(), tag)),
                egui::Sense::drag(),
            );
            painter.circle_filled(
                pos,
                5.0,
                if resp.hovered() || resp.dragged() { egui::Color32::WHITE } else { color },
            );
            painter.circle_stroke(pos, 5.5, egui::Stroke::new(1.5, egui::Color32::from_rgb(20, 24, 28)));
            if resp.dragged() {
                let d = resp.drag_delta();
                active_drag = Some((tag, d.x as f64, d.y as f64));
            }
            resp.on_hover_text(tip);
        }

        if let Some((tag, dx, dy)) = active_drag
            && let Some(s) = self.controller.row_cutter_session_mut()
        {
            match tag {
                "ch_width" => s.channel.width_mm = (s.channel.width_mm + dx * 0.02).clamp(0.4, 20.0),
                "ch_depth" => s.channel.depth_mm = (s.channel.depth_mm + dy * 0.02).clamp(0.1, 10.0),
                "ch_z" => s.channel.z_offset_mm = (s.channel.z_offset_mm - dy * 0.02).clamp(-5.0, 5.0),
                "mp_len" => s.microprong.length_mm = (s.microprong.length_mm + dx * 0.02).clamp(0.0, 6.0),
                "mp_drop" => s.microprong.drop_mm = (s.microprong.drop_mm + dy * 0.02).clamp(-5.0, 5.0),
                "mp_height" => s.microprong.height_mm = (s.microprong.height_mm - dy * 0.02).clamp(0.0, 6.0),
                "mp_mid_w" => s.microprong.middle_width_mm = (s.microprong.middle_width_mm + dx * 0.02).clamp(0.0, 6.0),
                "mp_w_adj" => s.microprong.width_adjustment_mm = (s.microprong.width_adjustment_mm - dx * 0.02).clamp(0.0, 3.0),
                "mp_bend" => s.microprong.bend = (s.microprong.bend - dy * 0.01).clamp(-1.0, 1.0),
                "mp_start" => s.microprong.start_width_mm = (s.microprong.start_width_mm + dx * 0.02).clamp(0.0, 6.0),
                "mp_end" => s.microprong.end_width_mm = (s.microprong.end_width_mm + dx * 0.02).clamp(0.0, 6.0),
                "br_depth" => s.bright.depth_mm = (s.bright.depth_mm + dy * 0.02).clamp(-4.0, 5.0),
                "br_height" => s.bright.height_mm = (s.bright.height_mm - dy * 0.02).clamp(0.1, 6.0),
                _ => {}
            }
            let _ = s.recompute();
        }
    }

    pub(super) fn row_cutters_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = self.controller.row_cutter_session().cloned() else {
            return;
        };
        let mut channel = snapshot.channel;
        let mut microprong = snapshot.microprong;
        let mut bright = snapshot.bright;
        let mut boolean = snapshot.boolean;
        let mut keep = snapshot.keep;
        let mut pick_gems = snapshot.pick_gems;
        let mut pick_surface = snapshot.pick_surface;
        let mut dirty = false;
        let mut do_reset = false;
        let mut do_apply = false;
        let mut do_cancel = false;
        let mut do_load_gems = false;
        let mut do_load_targets = false;

        ui.horizontal(|ui| {
            ui.strong(snapshot.tool.label());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{} stone(s)", snapshot.stones.len()));
            });
        });
        ui.separator();

        // Gem & Surface picking strip.
        ui.horizontal(|ui| {
            if ui.button("Load Gems").clicked() {
                do_load_gems = true;
            }
            if ui.selectable_label(pick_gems, if pick_gems { "Picking…" } else { "Pick Gem" }).clicked() {
                pick_gems = !pick_gems;
                if pick_gems {
                    pick_surface = false;
                }
            }
            if ui.button("Load Target").clicked() {
                do_load_targets = true;
            }
            if ui.selectable_label(pick_surface, if pick_surface { "Picking…" } else { "Pick Srf" }).clicked() {
                pick_surface = !pick_surface;
                if pick_surface {
                    pick_gems = false;
                }
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().max_height(335.0).show(ui, |ui| match snapshot.tool {
            RowTool::ChannelBuilder => {
                dirty |= number_row(ui, "Width", &mut channel.width_mm, " mm");
                dirty |= number_row(ui, "Depth", &mut channel.depth_mm, " mm");
                dirty |= number_row(ui, "Height", &mut channel.height_mm, " mm");
                dirty |= number_row(ui, "Wall", &mut channel.wall_mm, " mm");
                dirty |= number_row(ui, "Spacing", &mut channel.spacing_mm, " mm");
                dirty |= number_row(ui, "Z Offset", &mut channel.z_offset_mm, " mm");
                ui.separator();
                for (label, value, id) in [
                    ("End A", &mut channel.start, "channel_cap_a"),
                    ("End B", &mut channel.end, "channel_cap_b"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        egui::ComboBox::from_id_salt(id)
                            .selected_text(value.label())
                            .show_ui(ui, |ui| {
                                for end in ChannelEnd::ALL {
                                    if ui.selectable_label(*value == end, end.label()).clicked() {
                                        *value = end;
                                        dirty = true;
                                    }
                                }
                            });
                    });
                }
                dirty |= number_row(ui, "End Depth A", &mut channel.start_depth_mm, " mm");
                dirty |= number_row(ui, "End Depth B", &mut channel.end_depth_mm, " mm");
                for (label, value, id) in [
                    ("Ext Type A", &mut channel.ext_type_a, "channel_ext_a"),
                    ("Ext Type B", &mut channel.ext_type_b, "channel_ext_b"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        egui::ComboBox::from_id_salt(id)
                            .selected_text(value.label())
                            .show_ui(ui, |ui| {
                                for kind in ChannelExtType::ALL {
                                    if ui.selectable_label(*value == kind, kind.label()).clicked() {
                                        *value = kind;
                                        dirty = true;
                                    }
                                }
                            });
                    });
                }
                dirty |= number_row(ui, "Extension A", &mut channel.extension_a_mm, " mm");
                dirty |= number_row(ui, "Extension B", &mut channel.extension_b_mm, " mm");
                dirty |= number_row(ui, "Cap Length A", &mut channel.cap_length_a_mm, " mm");
                dirty |= number_row(ui, "Cap Length B", &mut channel.cap_length_b_mm, " mm");
                dirty |= number_row(ui, "Cap Scale A", &mut channel.cap_scale_a_percent, "%");
                dirty |= number_row(ui, "Cap Scale B", &mut channel.cap_scale_b_percent, "%");
                ui.horizontal(|ui| {
                    ui.label("Middle");
                    egui::ComboBox::from_id_salt("channel_middle")
                        .selected_text(channel.middle.label())
                        .show_ui(ui, |ui| {
                            for middle in ChannelMiddle::ALL {
                                if ui.selectable_label(channel.middle == middle, middle.label()).clicked() {
                                    channel.middle = middle;
                                    dirty = true;
                                }
                            }
                        });
                });
                dirty |= number_row(ui, "Corner Angle", &mut channel.corner_angle, "");
                dirty |= toggle_row(ui, "Tweak Corners", &mut channel.tweak_corners);
                dirty |= toggle_row(ui, "Closed Loop", &mut channel.closed);
                ui.horizontal(|ui| {
                    dirty |= toggle_row(ui, "Mirror", &mut channel.mirror);
                    dirty |= toggle_row(ui, "Flip AB", &mut channel.flip);
                });
            }
            RowTool::MicroProng => {
                ui.horizontal(|ui| {
                    ui.label("Mode");
                    for mode in MicroProngMode::ALL {
                        if ui.selectable_label(microprong.mode == mode, mode.label()).clicked()
                            && microprong.mode != mode
                        {
                            microprong.mode = mode;
                            dirty = true;
                        }
                    }
                });
                ui.separator();
                dirty |= number_row(ui, "Drop", &mut microprong.drop_mm, " mm");
                dirty |= number_row(ui, "Depth", &mut microprong.depth_mm, " mm");
                dirty |= number_row(ui, "Height", &mut microprong.height_mm, " mm");
                dirty |= number_row(ui, "Middle Width", &mut microprong.middle_width_mm, " mm");
                dirty |= number_row(ui, "Width Adj", &mut microprong.width_adjustment_mm, " mm");
                dirty |= number_row(ui, "Length", &mut microprong.length_mm, " mm");
                dirty |= number_row(ui, "Start Width", &mut microprong.start_width_mm, " mm");
                dirty |= number_row(ui, "End Width", &mut microprong.end_width_mm, " mm");
                dirty |= number_row(ui, "Bend", &mut microprong.bend, "");
                dirty |= number_row(ui, "Spacing", &mut microprong.spacing_mm, " mm");
                ui.horizontal(|ui| {
                    dirty |= toggle_row(ui, "Mirror", &mut microprong.mirror);
                    dirty |= toggle_row(ui, "Flip AB", &mut microprong.flip);
                });
            }
            RowTool::BrightCutChannel => {
                ui.label(BrightMode::Channel.label());
                dirty |= number_row(ui, "Depth", &mut bright.depth_mm, " mm");
                dirty |= number_row(ui, "Height", &mut bright.height_mm, " mm");
                dirty |= number_row(ui, "Outside", &mut bright.outside_mm, " mm");
                dirty |= number_row(ui, "Spacing", &mut bright.spacing_mm, " mm");
                dirty |= number_row(ui, "Taper", &mut bright.taper_mm, " mm");
                dirty |= number_row(ui, "Start Ext", &mut bright.start_mm, " mm");
                dirty |= number_row(ui, "End Ext", &mut bright.end_mm, " mm");
                dirty |= number_row(ui, "Cut Angle", &mut bright.angle_deg, "°");
                ui.horizontal(|ui| {
                    dirty |= toggle_row(ui, "Mirror", &mut bright.mirror);
                    dirty |= toggle_row(ui, "Flip AB", &mut bright.flip);
                });
            }
            RowTool::BrightCutter => {
                ui.label(BrightMode::Single.label());
                dirty |= number_row(ui, "Angle (Rot)", &mut bright.rotation_deg, "°");
                dirty |= number_row(ui, "Cut Angle", &mut bright.angle_deg, "°");
                dirty |= number_row(ui, "Depth", &mut bright.depth_mm, " mm");
                dirty |= number_row(ui, "Height", &mut bright.height_mm, " mm");
                dirty |= number_row(ui, "Length", &mut bright.length_mm, " mm");
                dirty |= number_row(ui, "2D Scale", &mut bright.scale_2d_percent, "%");
            }
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Boolean");
            egui::ComboBox::from_id_salt("row_cutter_boolean")
                .selected_text(boolean.label())
                .show_ui(ui, |ui| {
                    for mode in BooleanMode::ALL {
                        if ui.selectable_label(boolean == mode, mode.label()).clicked()
                            && boolean != mode
                        {
                            boolean = mode;
                            dirty = true;
                        }
                    }
                });
            ui.label("Preserve");
            egui::ComboBox::from_id_salt("row_cutter_keep")
                .selected_text(keep.label())
                .show_ui(ui, |ui| {
                    for choice in [CutterKeep::Preserve, CutterKeep::Remove] {
                        if ui.selectable_label(keep == choice, choice.label()).clicked()
                            && keep != choice
                        {
                            keep = choice;
                            dirty = true;
                        }
                    }
                });
        });

        if !snapshot.message.is_empty() {
            ui.small(&snapshot.message);
        }

        ui.horizontal(|ui| {
            if ui.button("Reset").clicked() {
                do_reset = true;
            }
            if ui.button("Cancel").clicked() {
                do_cancel = true;
            }
            if ui.button("Apply").clicked() {
                do_apply = true;
            }
        });

        if let Some(session) = self.controller.row_cutter_session_mut() {
            session.pick_gems = pick_gems;
            session.pick_surface = pick_surface;
        }
        if do_cancel {
            self.controller.row_cutter_cancel();
            return;
        }
        if do_reset {
            if let Some(session) = self.controller.row_cutter_session_mut() {
                let _ = session.reset();
            }
            return;
        }
        if do_load_gems {
            let _ = self.controller.row_cutter_load_selected_gems();
        }
        if do_load_targets {
            let _ = self.controller.row_cutter_load_selected_targets();
        }
        if dirty {
            if let Some(session) = self.controller.row_cutter_session_mut() {
                session.channel = channel;
                session.microprong = microprong;
                session.bright = bright;
                session.boolean = boolean;
                session.keep = keep;
                let _ = session.recompute();
            }
        }
        if do_apply {
            let _ = self.controller.row_cutter_commit();
        }
    }
}
