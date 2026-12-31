// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating panels and viewport previews/VCH handles for Gem Cutter & Gem Cutter Library
//! (`BuilderGemCutter` / `BuilderGemCutterLibrary`, manual book 2 pp. 272–280).

use eframe::egui;
use lamynus_core::cutters::{
    EdgeKind, EdgeShape,
    boolean::{BooleanMode, CutterKeep},
    gem::{BottomDirection, CutterMode},
    library::CutterPreset,
};
use lamynus_core::geometry::Transform;
use lamynus_scene::camera::Viewport;

use super::MatrixApp;
use crate::session::gem_cutters::CutterTool;

const WIRE: egui::Color32 = egui::Color32::from_rgb(95, 224, 214);
const CUT_WIRE: egui::Color32 = egui::Color32::from_rgb(245, 194, 118);

fn number_row(ui: &mut egui::Ui, label: &str, value: &mut f64, suffix: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::DragValue::new(value)
                    .speed(0.5)
                    .suffix(suffix)
                    .max_decimals(2),
            )
            .changed()
        })
        .inner
    })
    .inner
}

fn draw_preset_silhouette(painter: &egui::Painter, rect: egui::Rect, preset: CutterPreset, stroke: egui::Stroke) {
    let cx = rect.center().x;
    let t = rect.top() + 3.0;
    let b = rect.bottom() - 3.0;
    let mid = rect.center().y;
    let hw = rect.width() * 0.34;
    let pts: Vec<egui::Pos2> = match preset {
        CutterPreset::SettingAzure | CutterPreset::Setting => vec![
            egui::pos2(cx - hw * 0.7, t),
            egui::pos2(cx + hw * 0.7, t),
            egui::pos2(cx + hw, mid - 1.0),
            egui::pos2(cx + hw * 0.45, b),
            egui::pos2(cx - hw * 0.45, b),
            egui::pos2(cx - hw, mid - 1.0),
            egui::pos2(cx - hw * 0.7, t),
        ],
        CutterPreset::Straight => vec![
            egui::pos2(cx - hw * 0.75, t),
            egui::pos2(cx + hw * 0.75, t),
            egui::pos2(cx + hw * 0.75, b),
            egui::pos2(cx - hw * 0.75, b),
            egui::pos2(cx - hw * 0.75, t),
        ],
        CutterPreset::Cone => vec![
            egui::pos2(cx - hw * 0.85, t),
            egui::pos2(cx + hw * 0.85, t),
            egui::pos2(cx, b),
            egui::pos2(cx - hw * 0.85, t),
        ],
        CutterPreset::Brite => vec![
            egui::pos2(cx - hw * 0.6, t),
            egui::pos2(cx + hw * 0.6, t),
            egui::pos2(cx + hw * 0.85, t + 4.0),
            egui::pos2(cx + hw * 0.85, b - 4.0),
            egui::pos2(cx + hw * 0.5, b),
            egui::pos2(cx - hw * 0.5, b),
            egui::pos2(cx - hw * 0.85, b - 4.0),
            egui::pos2(cx - hw * 0.85, t + 4.0),
            egui::pos2(cx - hw * 0.6, t),
        ],
        CutterPreset::Grooves => vec![
            egui::pos2(cx - hw * 0.8, t),
            egui::pos2(cx + hw * 0.8, t),
            egui::pos2(cx + hw, mid),
            egui::pos2(cx + hw * 0.45, b),
            egui::pos2(cx - hw * 0.45, b),
            egui::pos2(cx - hw, mid),
            egui::pos2(cx - hw * 0.8, t),
        ],
        CutterPreset::ChannelBur => vec![
            egui::pos2(cx - hw * 0.55, t),
            egui::pos2(cx + hw * 0.55, t),
            egui::pos2(cx + hw, b - 3.0),
            egui::pos2(cx + hw * 0.7, b),
            egui::pos2(cx - hw * 0.7, b),
            egui::pos2(cx - hw, b - 3.0),
            egui::pos2(cx - hw * 0.55, t),
        ],
        CutterPreset::HeartAzure | CutterPreset::Hart => vec![
            egui::pos2(cx, t + 4.0),
            egui::pos2(cx + hw * 0.65, t),
            egui::pos2(cx + hw, mid - 2.0),
            egui::pos2(cx, b),
            egui::pos2(cx - hw, mid - 2.0),
            egui::pos2(cx - hw * 0.65, t),
            egui::pos2(cx, t + 4.0),
        ],
        CutterPreset::TruncatedCone => vec![
            egui::pos2(cx - hw, t),
            egui::pos2(cx + hw, t),
            egui::pos2(cx + hw * 0.35, b),
            egui::pos2(cx - hw * 0.35, b),
            egui::pos2(cx - hw, t),
        ],
    };
    painter.add(egui::Shape::line(pts, stroke));
}

impl MatrixApp {
    /// Draw live wireframe previews for the active Gem Cutter / Library session.
    pub(super) fn gem_cutters_preview_ui(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.gem_cutter_session() else {
            return;
        };
        let Ok(projector) = view.camera.projector(viewport) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let identity = Transform::identity();
        let cutter_stroke = egui::Stroke::new(1.25, WIRE);
        for mesh in session.body_meshes() {
            let edges = super::gem::gem_preview_edges(&mesh);
            for [a, b] in super::gem::gem_preview_segments_with_edges(&mesh, &identity, &projector, &edges) {
                painter.line_segment([a, b], cutter_stroke);
            }
        }
        if let Some(cut) = &session.cut {
            let cut_stroke = egui::Stroke::new(1.1, CUT_WIRE);
            let edges = super::gem::gem_preview_edges(&cut.result);
            for [a, b] in
                super::gem::gem_preview_segments_with_edges(&cut.result, &identity, &projector, &edges)
            {
                painter.line_segment([a, b], cut_stroke);
            }
        }
        // Compact viewport HUD in top-right corner of the viewport.
        let hud_text = if session.pick_gems {
            "Pick Gem in viewport (Esc/toggle to stop)".to_owned()
        } else if session.pick_surface {
            "Pick Target Surface in viewport".to_owned()
        } else {
            format!(
                "{} · {} stone(s) · {:.2} mm³",
                session.seat_label(),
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
        painter.rect_filled(bg, 4.0, egui::Color32::from_rgba_unmultiplied(18, 24, 30, 200));
        painter.rect_stroke(
            bg,
            4.0,
            egui::Stroke::new(1.0, WIRE.gamma_multiply(0.45)),
            egui::StrokeKind::Inside,
        );
        painter.galley(bg.min + egui::vec2(7.0, 4.0), galley, WIRE);
    }

    /// Interactive VCH (Viewport Control Handles) for Gem Cutter / Library on the primary stone.
    pub(super) fn gem_cutters_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.gem_cutter_session() else {
            return;
        };
        if session.pick_gems || session.pick_surface {
            return;
        }
        let Some(stone) = session.stones.first().cloned() else {
            return;
        };
        let r = stone.spec.width_mm.max(stone.spec.length_mm) * 0.5;
        let depth = stone.spec.pavilion_depth_mm;
        let gem_h = stone.spec.depth_mm();
        let handles: Vec<(&'static str, &str, [f64; 3], egui::Color32)> = match session.tool {
            CutterTool::GemCutter => vec![
                ("girdle_w", "Girdle Width", [r * (session.params.girdle_width_percent / 100.0), 0.0, 0.0], egui::Color32::from_rgb(76, 198, 245)),
                ("lower_d", "Lower Depth", [0.0, 0.0, -depth * (session.params.lower_seat_depth_percent / 100.0)], egui::Color32::from_rgb(90, 145, 255)),
                ("upper_h", "Upper Height", [0.0, 0.0, r * (session.params.upper_height_percent / 100.0)], egui::Color32::from_rgb(106, 224, 134)),
                ("z_off", "Z Offset", [-r * 0.85, 0.0, gem_h * (session.params.z_offset_percent / 100.0)], egui::Color32::from_rgb(245, 168, 76)),
            ],
            CutterTool::GemCutterLibrary => vec![
                ("lib_sx", "Scale X", [r * (session.library.scale_x_percent / 100.0), 0.0, session.library.z_offset_mm], egui::Color32::from_rgb(76, 198, 245)),
                ("lib_zs", "Z Scale", [0.0, 0.0, -depth * (session.library.z_scale_percent / 100.0) + session.library.z_offset_mm], egui::Color32::from_rgb(90, 145, 255)),
                ("lib_zo", "Z Offset", [0.0, 0.0, session.library.z_offset_mm + r * 0.35], egui::Color32::from_rgb(245, 168, 76)),
            ],
        };

        let painter = ui.painter_at(rect);
        let mut edited = false;
        let mut new_vals = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        let mut kind = "";
        for (id_tag, tip, local_pt, color) in handles {
            let Ok(world_pt) = stone.placement.point(local_pt) else {
                continue;
            };
            let Ok(Some(proj)) = view.camera.project(world_pt, viewport) else {
                continue;
            };
            let pos = egui::pos2(proj.screen[0] as f32, proj.screen[1] as f32);
            if !rect.contains(pos) {
                continue;
            }
            let hit_rect = egui::Rect::from_center_size(pos, egui::vec2(14.0, 14.0));
            let resp = ui.interact(hit_rect, egui::Id::new(("gem_cutter_vch", id_tag)), egui::Sense::drag());
            let fill = if resp.hovered() || resp.dragged() {
                egui::Color32::WHITE
            } else {
                color
            };
            painter.circle_filled(pos, 5.0, fill);
            painter.circle_stroke(pos, 5.5, egui::Stroke::new(1.5, egui::Color32::from_rgb(20, 24, 28)));
            if resp.dragged() {
                let d = resp.drag_delta();
                new_vals = (d.x as f64, d.y as f64, 0.0, 0.0);
                kind = id_tag;
                edited = true;
            }
            resp.on_hover_text(tip);
        }

        if edited && let Some(s) = self.controller.gem_cutter_session_mut() {
            let (dx, dy, _, _) = new_vals;
            match kind {
                "girdle_w" => s.params.girdle_width_percent = (s.params.girdle_width_percent + dx * 0.5).clamp(20.0, 250.0),
                "lower_d" => s.params.lower_seat_depth_percent = (s.params.lower_seat_depth_percent + dy * 0.6).clamp(10.0, 300.0),
                "upper_h" => s.params.upper_height_percent = (s.params.upper_height_percent - dy * 0.6).clamp(10.0, 300.0),
                "z_off" => s.params.z_offset_percent = (s.params.z_offset_percent - dy * 0.5).clamp(-150.0, 150.0),
                "lib_sx" => {
                    s.library.scale_x_percent = (s.library.scale_x_percent + dx * 0.5).clamp(20.0, 250.0);
                    s.library.scale_y_percent = s.library.scale_x_percent;
                }
                "lib_zs" => s.library.z_scale_percent = (s.library.z_scale_percent + dy * 0.6).clamp(20.0, 250.0),
                "lib_zo" => s.library.z_offset_mm = (s.library.z_offset_mm - dy * 0.02).clamp(-10.0, 10.0),
                _ => {}
            }
            let _ = s.recompute();
        }
    }

    pub(super) fn gem_cutters_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = self.controller.gem_cutter_session() else {
            return;
        };
        let mut tool = snapshot.tool;
        let mut params = snapshot.params.clone();
        let mut library = snapshot.library.clone();
        let mut boolean = snapshot.boolean;
        let mut keep = snapshot.keep;
        let mut pick_gems = snapshot.pick_gems;
        let mut pick_surface = snapshot.pick_surface;
        let mut dirty = false;
        let mut do_reset = false;
        let mut do_apply = false;
        let mut do_cancel = false;
        let mut do_load_gems = false;
        let mut do_load_surface = false;
        let mut apply_style: Option<&'static str> = None;

        let link_id = egui::Id::new("gem_cutter_lib_link_xy");
        let mut link_xy = ui.ctx().memory_mut(|m| *m.data.get_temp_mut_or(link_id, true));

        ui.horizontal(|ui| {
            for candidate in [CutterTool::GemCutter, CutterTool::GemCutterLibrary] {
                if ui.selectable_label(tool == candidate, candidate.label()).clicked()
                    && tool != candidate
                {
                    tool = candidate;
                    dirty = true;
                }
            }
        });
        ui.separator();

        // Selection & Picking controls (gems + Boolean surface).
        ui.horizontal(|ui| {
            ui.label(format!("Gems: {}", snapshot.stones.len()));
            if ui.button("Load Sel").clicked() {
                do_load_gems = true;
            }
            if ui.selectable_label(pick_gems, if pick_gems { "Picking…" } else { "Pick Gem" }).clicked() {
                pick_gems = !pick_gems;
                if pick_gems {
                    pick_surface = false;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(format!(
                "Surface: {}",
                if snapshot.target.is_some() { "Selected" } else { "None" }
            ));
            if ui.button("Use Sel").clicked() {
                do_load_surface = true;
            }
            if ui.selectable_label(pick_surface, if pick_surface { "Picking…" } else { "Pick Srf" }).clicked() {
                pick_surface = !pick_surface;
                if pick_surface {
                    pick_gems = false;
                }
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| match tool {
            CutterTool::GemCutter => {
                ui.horizontal(|ui| {
                    for mode in CutterMode::ALL {
                        if ui.selectable_label(params.mode == mode, mode.label()).clicked()
                            && params.mode != mode
                        {
                            params.mode = mode;
                            dirty = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Style:");
                    for (tag, label) in [
                        ("classic", "Classic"),
                        ("deep", "Deep"),
                        ("low", "Low"),
                        ("azure", "Azure"),
                    ] {
                        if ui.selectable_label(snapshot.style_name == label, label).clicked() {
                            apply_style = Some(tag);
                        }
                    }
                });
                ui.add_space(4.0);

                // Common controls across Gem/Azure/Advanced
                if params.mode == CutterMode::Gem || params.mode == CutterMode::Advanced {
                    dirty |= number_row(ui, "Girdle Width", &mut params.girdle_width_percent, "%");
                }
                dirty |= number_row(ui, "Lower Seat Size", &mut params.lower_seat_size_percent, "%");
                dirty |= number_row(ui, "Lower Seat Depth", &mut params.lower_seat_depth_percent, "%");
                dirty |= number_row(ui, "Lower Taper", &mut params.lower_taper_percent, "%");
                if params.mode == CutterMode::Azure || params.mode == CutterMode::Advanced {
                    dirty |= number_row(ui, "Upper Seat Size", &mut params.upper_seat_size_percent, "%");
                    dirty |= number_row(ui, "Upper Seat Height", &mut params.upper_seat_height_percent, "%");
                    dirty |= number_row(ui, "Upper Taper", &mut params.upper_taper_percent, "%");
                }
                dirty |= number_row(ui, "Upper Height", &mut params.upper_height_percent, "%");
                dirty |= number_row(ui, "Z Offset", &mut params.z_offset_percent, "%");
                dirty |= number_row(ui, "Clearance", &mut params.clearance_mm, " mm");

                ui.horizontal(|ui| {
                    ui.label("Edge Profile");
                    egui::ComboBox::from_id_salt("gem_cutter_edge")
                        .selected_text(params.edge.kind.label())
                        .show_ui(ui, |ui| {
                            for kind in EdgeKind::ALL {
                                if ui.selectable_label(params.edge.kind == kind, kind.label()).clicked() {
                                    params.edge = EdgeShape::new(kind);
                                    dirty = true;
                                }
                            }
                        });
                });
                if matches!(params.edge.kind, EdgeKind::Brite | EdgeKind::Grooves) {
                    let mut g = params.edge.grooves as i32;
                    ui.horizontal(|ui| {
                        ui.label("Grooves");
                        if ui.add(egui::DragValue::new(&mut g).range(2..=24)).changed() {
                            params.edge.grooves = g.clamp(2, 24) as u8;
                            dirty = true;
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.label("Bottom Dir");
                    for dir in [BottomDirection::Down, BottomDirection::Up] {
                        if ui.selectable_label(params.bottom == dir, dir.label()).clicked()
                            && params.bottom != dir
                        {
                            params.bottom = dir;
                            dirty = true;
                        }
                    }
                });
                let mut seg = params.segments as i32;
                ui.horizontal(|ui| {
                    ui.label("Segments");
                    if ui.add(egui::DragValue::new(&mut seg).range(6..=128)).changed() {
                        params.segments = seg.clamp(6, 128) as usize;
                        dirty = true;
                    }
                    if ui.checkbox(&mut params.rebuild, "Rebuild").changed() {
                        dirty = true;
                    }
                });
                if params.mode == CutterMode::Advanced {
                    ui.separator();
                    ui.label("Ring Profiles (Rot° / Y-Scale%)");
                    for i in 0..5 {
                        ui.horizontal(|ui| {
                            ui.label(format!("R{}", i + 1));
                            if ui.add(egui::DragValue::new(&mut params.rotations_deg[i]).speed(1.0).suffix("°")).changed() {
                                dirty = true;
                            }
                            if ui.add(egui::DragValue::new(&mut params.y_scales_percent[i]).speed(1.0).suffix("%")).changed() {
                                dirty = true;
                            }
                        });
                    }
                }
            }
            CutterTool::GemCutterLibrary => {
                ui.label("Cutter Library Presets");
                egui::Grid::new("gem_cutter_library_grid")
                    .num_columns(2)
                    .spacing([6.0, 6.0])
                    .show(ui, |ui| {
                        for (idx, preset) in CutterPreset::ALL.iter().enumerate() {
                            let selected = library.preset == *preset;
                            let resp = ui.add_sized(
                                [118.0, 34.0],
                                egui::Button::new("")
                                    .selected(selected)
                                    .frame(true),
                            );
                            let r = resp.rect;
                            let icon_rect = egui::Rect::from_min_size(
                                r.min + egui::vec2(4.0, 3.0),
                                egui::vec2(26.0, 28.0),
                            );
                            let stroke = egui::Stroke::new(
                                1.3,
                                if selected { WIRE } else { egui::Color32::LIGHT_GRAY },
                            );
                            draw_preset_silhouette(ui.painter(), icon_rect, *preset, stroke);
                            ui.painter().text(
                                egui::pos2(icon_rect.right() + 4.0, r.center().y),
                                egui::Align2::LEFT_CENTER,
                                preset.label(),
                                egui::FontId::proportional(11.0),
                                if selected { egui::Color32::WHITE } else { egui::Color32::LIGHT_GRAY },
                            );
                            if resp.clicked() && library.preset != *preset {
                                library.preset = *preset;
                                dirty = true;
                            }
                            if idx % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(4.0);
                if ui.checkbox(&mut link_xy, "Link X/Y Scale").changed() {
                    ui.ctx().memory_mut(|m| m.data.insert_temp(link_id, link_xy));
                }
                if number_row(ui, "Scale X", &mut library.scale_x_percent, "%") {
                    if link_xy {
                        library.scale_y_percent = library.scale_x_percent;
                    }
                    dirty = true;
                }
                if number_row(ui, "Scale Y", &mut library.scale_y_percent, "%") {
                    if link_xy {
                        library.scale_x_percent = library.scale_y_percent;
                    }
                    dirty = true;
                }
                dirty |= number_row(ui, "Z Scale", &mut library.z_scale_percent, "%");
                dirty |= number_row(ui, "Z Offset", &mut library.z_offset_mm, " mm");
                dirty |= number_row(ui, "Clearance", &mut params.clearance_mm, " mm");
                if ui.checkbox(&mut library.draw_all, "Draw All Stones").changed() {
                    dirty = true;
                }
            }
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Boolean");
            egui::ComboBox::from_id_salt("gem_cutter_boolean")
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
            egui::ComboBox::from_id_salt("gem_cutter_keep")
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

        if let Some(session) = self.controller.gem_cutter_session_mut() {
            session.pick_gems = pick_gems;
            session.pick_surface = pick_surface;
        }
        if do_cancel {
            self.controller.gem_cutter_cancel();
            return;
        }
        if do_reset {
            if let Some(session) = self.controller.gem_cutter_session_mut() {
                let _ = session.reset();
            }
            return;
        }
        if let Some(style) = apply_style {
            if let Some(session) = self.controller.gem_cutter_session_mut() {
                let _ = session.apply_style_preset(style);
            }
            return;
        }
        if do_load_gems {
            let _ = self.controller.gem_cutter_load_selected_gems();
        }
        if do_load_surface {
            let _ = self.controller.gem_cutter_load_selected_surface();
        }
        if dirty {
            if let Some(session) = self.controller.gem_cutter_session_mut() {
                if !do_load_gems && !do_load_surface && session.cut.is_some()
                    && session.tool == tool && session.params == params
                    && session.library == library && session.boolean == boolean
                {
                    session.set_keep(keep);
                } else {
                    session.tool = tool;
                    session.params = params;
                    session.library = library;
                    session.boolean = boolean;
                    session.keep = keep;
                    let _ = session.recompute();
                }
            }
        }
        if do_apply {
            let _ = self.controller.gem_cutter_commit();
        }
    }
}
