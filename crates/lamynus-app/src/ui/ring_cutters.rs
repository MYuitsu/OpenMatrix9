// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating panels, previews, and VCH handles for:
//! - Scallop / Bezel Cutter Builder (`BuilderBezelCutter`, manual book 2 pp. 286–288)
//! - Cut to Finger Rail (`OthersCuttoFingerRail`, manual p. 288)
//! - Plane & Cube Cutters (`BuilderPlaneandCubeCutters`, manual pp. 288–290)
//! - Quad Flip Routines (`BuilderQuadFlip`, manual p. 290)
//! - Boolean Builder (`BuilderBooleanBuilder`, manual pp. 290–292)

use eframe::egui;
use lamynus_core::{
    cutters::{
        bezel::{BezelCutterDims, CutterPosition},
        boolean::{BooleanMode, CutterKeep},
        boolean_builder::{AutoAdjust, BooleanBuilderOp},
        plane_cube::{CutterQuad, PlaneCubeKind},
    },
    geometry::Transform,
    settings::head::{ProfileKind, ProfileLibrary},
};
use lamynus_scene::camera::Viewport;

use super::MatrixApp;
use crate::session::{
    head_commands::HeadDraft,
    ring_cutters::{RingCutterPickMode, RingCutterTool},
};

const WIRE_BEZEL: egui::Color32 = egui::Color32::from_rgb(245, 198, 102);
const WIRE_RING: egui::Color32 = egui::Color32::from_rgb(108, 214, 248);
const CUT_WIRE: egui::Color32 = egui::Color32::from_rgb(245, 152, 118);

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

/// Interactive procedural Looking-Down 2×2 F4 quadrant selector (`Q1..Q4`).
fn draw_quadrant_picker(ui: &mut egui::Ui, selected: &mut CutterQuad, _id_salt: &str) -> bool {
    let mut changed = false;
    let size = egui::vec2(108.0, 108.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter_at(rect);
    let bg = egui::Color32::from_rgb(24, 28, 34);
    painter.rect_filled(rect, 6.0, bg);

    let cx = rect.center().x;
    let cy = rect.center().y;
    let quads = [
        (
            CutterQuad::Q2,
            egui::Rect::from_min_max(rect.min, egui::pos2(cx, cy)),
            "Q2",
        ),
        (
            CutterQuad::Q1,
            egui::Rect::from_min_max(egui::pos2(cx, rect.top()), egui::pos2(rect.right(), cy)),
            "Q1",
        ),
        (
            CutterQuad::Q3,
            egui::Rect::from_min_max(egui::pos2(rect.left(), cy), egui::pos2(cx, rect.bottom())),
            "Q3",
        ),
        (
            CutterQuad::Q4,
            egui::Rect::from_min_max(egui::pos2(cx, cy), rect.max),
            "Q4",
        ),
    ];

    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    for (q, qrect, text) in quads {
        let active = *selected == q;
        let hovered = ui.rect_contains_pointer(qrect);
        let fill = if active {
            egui::Color32::from_rgba_unmultiplied(84, 198, 240, 110)
        } else if hovered {
            egui::Color32::from_rgba_unmultiplied(180, 200, 220, 35)
        } else {
            egui::Color32::TRANSPARENT
        };
        if fill != egui::Color32::TRANSPARENT {
            painter.rect_filled(qrect.shrink(2.0), 3.0, fill);
        }
        painter.text(
            qrect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(11.5),
            if active {
                egui::Color32::WHITE
            } else {
                egui::Color32::GRAY
            },
        );
        if let Some(pos) = click_pos
            && qrect.contains(pos)
            && *selected != q
        {
            *selected = q;
            changed = true;
        }
    }

    // F4 axes crosshairs
    painter.line_segment(
        [egui::pos2(rect.left(), cy), egui::pos2(rect.right(), cy)],
        egui::Stroke::new(1.2, egui::Color32::from_rgb(230, 96, 96)),
    );
    painter.line_segment(
        [egui::pos2(cx, rect.top()), egui::pos2(cx, rect.bottom())],
        egui::Stroke::new(1.2, egui::Color32::from_rgb(96, 212, 128)),
    );
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0, egui::Color32::from_gray(85)),
        egui::StrokeKind::Inside,
    );
    changed
}

fn draw_viewport_hud(ui: &egui::Ui, rect: egui::Rect, text: String, color: egui::Color32) {
    let painter = ui.painter_at(rect);
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(text, egui::FontId::proportional(11.5), color));
    let bg = egui::Rect::from_min_size(
        egui::pos2(rect.right() - galley.size().x - 26.0, rect.top() + 10.0),
        galley.size() + egui::vec2(14.0, 8.0),
    );
    painter.rect_filled(bg, 4.0, egui::Color32::from_rgba_unmultiplied(18, 22, 28, 200));
    painter.rect_stroke(
        bg,
        4.0,
        egui::Stroke::new(1.0, color.gamma_multiply(0.45)),
        egui::StrokeKind::Inside,
    );
    painter.galley(bg.min + egui::vec2(7.0, 4.0), galley, color);
}

impl MatrixApp {
    /// Draw wireframe preview for `BuilderBezelCutter`.
    pub(super) fn bezel_cutter_preview_ui(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(pending) = self.controller.head_pending() else {
            return;
        };
        let HeadDraft::Scallop {
            scallop,
            cut,
            pick_gem,
            pick_surface,
            params,
            ..
        } = &pending.draft
        else {
            return;
        };
        let Ok(projector) = view.camera.projector(viewport) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let identity = Transform::identity();
        if let Some(sc) = scallop {
            let stroke = egui::Stroke::new(1.25, WIRE_BEZEL);
            for mesh in &sc.cutters {
                let edges = super::gem::gem_preview_edges(mesh);
                for [a, b] in
                    super::gem::gem_preview_segments_with_edges(mesh, &identity, &projector, &edges)
                {
                    painter.line_segment([a, b], stroke);
                }
            }
        }
        if let Some(c) = cut {
            let stroke = egui::Stroke::new(1.1, CUT_WIRE);
            let edges = super::gem::gem_preview_edges(&c.result);
            for [a, b] in
                super::gem::gem_preview_segments_with_edges(&c.result, &identity, &projector, &edges)
            {
                painter.line_segment([a, b], stroke);
            }
        }
        let hud = if *pick_gem {
            "Bezel Cutter: Pick Gem or Bezel in viewport".to_owned()
        } else if *pick_surface {
            "Bezel Cutter: Pick Target Surface in viewport".to_owned()
        } else {
            let vol = scallop.as_ref().map(|s| s.total_volume_mm3).unwrap_or(0.0);
            format!(
                "Bezel Cutter · {}× · {:.2} mm³",
                params.count, vol
            )
        };
        draw_viewport_hud(ui, rect, hud, WIRE_BEZEL);
    }

    /// Floating panel for `BuilderBezelCutter` (`gvBezelCutter`, Scallop Bezel Cutter).
    pub(super) fn bezel_cutter_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(pending_snap) = self.controller.head_pending().cloned() else {
            return;
        };
        let HeadDraft::Scallop {
            girdle,
            mut params,
            scallop,
            mut boolean,
            mut keep,
            target,
            mut pick_gem,
            mut pick_surface,
            ..
        } = pending_snap.draft
        else {
            return;
        };

        let mut dirty = false;
        let mut do_reset = false;
        let mut do_apply = false;
        let mut do_cancel = false;
        let mut do_load_surface = false;

        ui.horizontal(|ui| {
            ui.strong("Bezel Cutter Builder");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(if girdle.is_some() { "Gem ready" } else { "No gem" });
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            if ui.selectable_label(pick_gem, if pick_gem { "Picking Gem…" } else { "Pick Gem / Bezel" }).clicked() {
                pick_gem = !pick_gem;
                if pick_gem {
                    pick_surface = false;
                }
            }
            if ui.button("Use Sel Srf").clicked() {
                do_load_surface = true;
            }
            if ui.selectable_label(pick_surface, if pick_surface { "Picking Srf…" } else { "Pick Srf" }).clicked() {
                pick_surface = !pick_surface;
                if pick_surface {
                    pick_gem = false;
                }
            }
        });
        if target.is_some() {
            ui.small("Boolean target: bound");
        }
        ui.separator();

        let is_dims = params.dims.is_some();
        ui.horizontal(|ui| {
            if ui.selectable_label(!is_dims, "Profile").clicked() && is_dims {
                params.dims = None;
                dirty = true;
            }
            if ui.selectable_label(is_dims, "Dimensional").clicked() && !is_dims {
                let mut d = BezelCutterDims::default();
                d.count = params.count.max(1);
                params.dims = Some(d);
                dirty = true;
            }
        });
        ui.add_space(4.0);

        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Profile");
                egui::ComboBox::from_id_salt("bezel_cutter_profile")
                    .selected_text(&params.profile)
                    .show_ui(ui, |ui| {
                        for profile in ProfileLibrary::builtin(ProfileKind::Edge) {
                            let name = profile.name;
                            if ui.selectable_label(params.profile == name, &name).clicked()
                                && params.profile != name
                            {
                                params.profile = name;
                                params.section_points = None;
                                dirty = true;
                            }
                        }
                    });
            });
            if let Some(dims) = &mut params.dims {
                let mut cnt = dims.count as i32;
                ui.horizontal(|ui| {
                    ui.label("Count");
                    if ui.add(egui::DragValue::new(&mut cnt).range(1..=64)).changed() {
                        dims.count = cnt.clamp(1, 64) as u8;
                        params.count = dims.count;
                        dirty = true;
                    }
                    ui.label("Pos");
                    for pos in CutterPosition::ALL {
                        if ui.selectable_label(dims.position == pos, pos.label()).clicked()
                            && dims.position != pos
                        {
                            dims.position = pos;
                            dirty = true;
                        }
                    }
                });
                dirty |= number_row(ui, "Height", &mut dims.height_mm, " mm");
                dirty |= number_row(ui, "Length", &mut dims.length_mm, " mm");
                dirty |= number_row(ui, "2D Scale", &mut dims.scale_2d_percent, "%");
                dirty |= number_row(ui, "Cutter Length", &mut dims.cutter_length_mm, " mm");
                dirty |= number_row(ui, "X Inside", &mut dims.x_inside_mm, " mm");
                dirty |= number_row(ui, "X Outside", &mut dims.x_outside_mm, " mm");
                dirty |= number_row(ui, "Y Inside", &mut dims.y_inside_mm, " mm");
                dirty |= number_row(ui, "Y Outside", &mut dims.y_outside_mm, " mm");
                dirty |= number_row(ui, "Cutter Angle", &mut dims.cutter_angle_deg, "°");
                dirty |= number_row(ui, "X Offset", &mut dims.x_offset_mm, " mm");
                dirty |= number_row(ui, "Y Offset", &mut dims.y_offset_mm, " mm");
                dirty |= number_row(ui, "Z Offset", &mut dims.z_offset_mm, " mm");
            } else {
                let mut cnt = params.count as i32;
                ui.horizontal(|ui| {
                    ui.label("Count");
                    if ui.add(egui::DragValue::new(&mut cnt).range(1..=64)).changed() {
                        params.count = cnt.clamp(1, 64) as u8;
                        dirty = true;
                    }
                });
                dirty |= number_row(ui, "Angle", &mut params.angle_deg, "°");
                dirty |= number_row(ui, "Offset", &mut params.offset_mm, " mm");
                dirty |= number_row(ui, "Depth", &mut params.depth_mm, " mm");
            }
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Boolean");
            egui::ComboBox::from_id_salt("bezel_cutter_boolean")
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
            egui::ComboBox::from_id_salt("bezel_cutter_keep")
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

        let summary = scallop
            .as_ref()
            .map(|s| format!("{} cutter(s) · {:.2} mm³", s.cutters.len(), s.total_volume_mm3))
            .unwrap_or_else(|| pending_snap.message.clone());
        ui.small(summary);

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

        if let Some(pending) = self.controller.head_pending_mut()
            && let HeadDraft::Scallop {
                pick_gem: pg,
                pick_surface: ps,
                ..
            } = &mut pending.draft
        {
            *pg = pick_gem;
            *ps = pick_surface;
        }

        if do_cancel {
            self.controller.bezel_cutter_cancel();
            return;
        }
        if do_reset {
            let _ = self.controller.bezel_cutter_reset();
            return;
        }
        if do_load_surface {
            let _ = self.controller.bezel_cutter_load_selected_surface();
        }
        if dirty {
            if let Some(pending) = self.controller.head_pending_mut()
                && let HeadDraft::Scallop {
                    params: p,
                    boolean: b,
                    keep: k,
                    ..
                } = &mut pending.draft
            {
                *p = params;
                *b = boolean;
                *k = keep;
            }
            let _ = self.controller.bezel_cutter_recompute();
        }
        if do_apply {
            let _ = self.controller.bezel_cutter_commit();
        }
    }

    /// Draw wireframe preview for `CutToFingerRail`, `PlaneAndCube`, `QuadFlip`, and `BooleanBuilder`.
    pub(super) fn ring_cutters_preview_ui(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.ring_cutter_session() else {
            return;
        };
        let Ok(projector) = view.camera.projector(viewport) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let identity = Transform::identity();
        let wire_stroke = egui::Stroke::new(1.25, WIRE_RING);
        for mesh in session.preview_meshes() {
            let edges = super::gem::gem_preview_edges(&mesh);
            for [a, b] in
                super::gem::gem_preview_segments_with_edges(&mesh, &identity, &projector, &edges)
            {
                painter.line_segment([a, b], wire_stroke);
            }
        }
        if let Some(err) = &session.last_error {
            draw_viewport_hud(ui, rect, err.clone(), CUT_WIRE);
        } else {
            draw_viewport_hud(ui, rect, session.message.clone(), WIRE_RING);
        }
    }

    /// Floating panel for `CutToFingerRail`, `PlaneAndCube`, `QuadFlip`, and `BooleanBuilder`.
    pub(super) fn ring_cutters_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.controller.ring_cutter_session().cloned() else {
            return;
        };
        let mut dirty = false;
        let mut do_reset = false;
        let mut do_cancel = false;
        let mut do_apply_close = false;
        let mut do_apply_stay = false;
        let mut do_undo = false;
        let mut do_select = false;
        let mut do_load_rail = false;
        let mut do_load_targets = false;
        let mut do_load_obj1 = false;
        let mut do_load_obj2 = false;
        let mut clear_obj1 = false;
        let mut clear_obj2 = false;
        let mut clear_targets = false;
        let mut next_pick = snap.pick_mode;

        let mut finger = snap.finger.params;
        let mut pc = snap.plane_cube.params;
        let mut pc_bool = snap.plane_cube.boolean_cut;
        let mut pc_keep = snap.plane_cube.keep_cutter;
        let mut qf = snap.quad_flip.params;
        let mut qf_replace = snap.quad_flip.replace_source;
        let mut bb = snap.boolean_builder.params;

        ui.horizontal(|ui| {
            ui.strong(snap.tool.label());
            if snap.needs_pick() {
                ui.colored_label(WIRE_RING, "Picking…");
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().max_height(355.0).show(ui, |ui| match snap.tool {
            RingCutterTool::CutToFingerRail => {
                ui.label(format!("Rail: {}", snap.finger.rail_label));
                ui.horizontal(|ui| {
                    if ui.button("Use Sel Rail").clicked() {
                        do_load_rail = true;
                    }
                    let picking = next_pick == RingCutterPickMode::FingerRailCurve;
                    if ui.selectable_label(picking, "Pick Rail Curve").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::FingerRailCurve
                        };
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(format!("Targets: {}", snap.finger.targets.len()));
                    if ui.button("Load Sel").clicked() {
                        do_load_targets = true;
                    }
                    let picking = next_pick == RingCutterPickMode::FingerRailTarget;
                    if ui.selectable_label(picking, "Pick Target").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::FingerRailTarget
                        };
                    }
                    if ui.button("Clear").clicked() {
                        clear_targets = true;
                    }
                });
                ui.separator();
                dirty |= number_row(ui, "Extrude Length", &mut finger.extrude_length_mm, " mm");
                dirty |= number_row(ui, "Clearance", &mut finger.clearance_mm, " mm");
                let mut seg = finger.segments as i32;
                ui.horizontal(|ui| {
                    ui.label("Segments");
                    if ui.add(egui::DragValue::new(&mut seg).range(12..=256)).changed() {
                        finger.segments = seg.clamp(12, 256) as usize;
                        dirty = true;
                    }
                });
                dirty |= ui.checkbox(&mut finger.keep_cutter, "Keep Cutter").changed();
            }

            RingCutterTool::PlaneAndCube => {
                let axis_tab_id = egui::Id::new("plane_cube_axis_tab");
                let mut q_axis = ui
                    .ctx()
                    .memory_mut(|m| *m.data.get_temp_mut_or(axis_tab_id, 'X'));

                ui.label("F4 Planes");
                ui.horizontal(|ui| {
                    for kind in PlaneCubeKind::PLANES {
                        if ui.selectable_label(pc.kind == kind, kind.label()).clicked()
                            && pc.kind != kind
                        {
                            pc.kind = kind;
                            dirty = true;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label("Half Cube Cutters");
                egui::Grid::new("half_cube_grid").num_columns(3).show(ui, |ui| {
                    for (idx, kind) in PlaneCubeKind::HALF_CUBES.iter().enumerate() {
                        if ui.selectable_label(pc.kind == *kind, kind.label()).clicked()
                            && pc.kind != *kind
                        {
                            pc.kind = *kind;
                            dirty = true;
                        }
                        if idx == 2 {
                            ui.end_row();
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label("Quarter Cutters");
                ui.horizontal(|ui| {
                    for axis in ['X', 'Y', 'Z'] {
                        if ui.selectable_label(q_axis == axis, format!("{axis} Axis")).clicked() {
                            q_axis = axis;
                            ui.ctx().memory_mut(|m| m.data.insert_temp(axis_tab_id, q_axis));
                            let cur_q = pc.kind.axis_quad().map(|(_, q)| q).unwrap_or(CutterQuad::Q1);
                            pc.kind = match axis {
                                'X' => PlaneCubeKind::QuarterX(cur_q),
                                'Y' => PlaneCubeKind::QuarterY(cur_q),
                                _ => PlaneCubeKind::QuarterZ(cur_q),
                            };
                            dirty = true;
                        }
                    }
                });
                let mut active_q = pc.kind.axis_quad().map(|(_, q)| q).unwrap_or(CutterQuad::Q1);
                ui.horizontal(|ui| {
                    if draw_quadrant_picker(ui, &mut active_q, "pc_quad_pick") {
                        pc.kind = match q_axis {
                            'X' => PlaneCubeKind::QuarterX(active_q),
                            'Y' => PlaneCubeKind::QuarterY(active_q),
                            _ => PlaneCubeKind::QuarterZ(active_q),
                        };
                        dirty = true;
                    }
                    ui.vertical(|ui| {
                        for q in CutterQuad::ALL {
                            let target = match q_axis {
                                'X' => PlaneCubeKind::QuarterX(q),
                                'Y' => PlaneCubeKind::QuarterY(q),
                                _ => PlaneCubeKind::QuarterZ(q),
                            };
                            if ui.selectable_label(pc.kind == target, target.label()).clicked()
                                && pc.kind != target
                            {
                                pc.kind = target;
                                dirty = true;
                            }
                        }
                    });
                });
                ui.separator();
                dirty |= number_row(ui, "Size", &mut pc.size_mm, " mm");
                if pc.kind.is_plane() {
                    dirty |= number_row(ui, "Cut Thickness", &mut pc.plane_thickness_mm, " mm");
                }
                dirty |= number_row(ui, "Offset X", &mut pc.offset_mm[0], " mm");
                dirty |= number_row(ui, "Offset Y", &mut pc.offset_mm[1], " mm");
                dirty |= number_row(ui, "Offset Z", &mut pc.offset_mm[2], " mm");
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(format!("Targets: {}", snap.plane_cube.targets.len()));
                    if ui.button("Load Sel").clicked() {
                        do_load_targets = true;
                    }
                    let picking = next_pick == RingCutterPickMode::PlaneCubeTarget;
                    if ui.selectable_label(picking, "Pick").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::PlaneCubeTarget
                        };
                    }
                });
                dirty |= ui.checkbox(&mut pc_bool, "Immediate Boolean Difference").changed();
                if pc_bool {
                    dirty |= ui.checkbox(&mut pc_keep, "Keep Cutter").changed();
                }
            }

            RingCutterTool::QuadFlip => {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "Source: {}",
                        if snap.quad_flip.source.is_some() {
                            snap.quad_flip.source_label.as_str()
                        } else {
                            "None"
                        }
                    ));
                    if ui.button("Use Sel").clicked() {
                        do_load_targets = true;
                    }
                    let picking = next_pick == RingCutterPickMode::QuadFlipSource;
                    if ui.selectable_label(picking, "Pick").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::QuadFlipSource
                        };
                    }
                });
                ui.separator();
                ui.label("Looking-Down F4 Quadrant to Keep:");
                ui.horizontal(|ui| {
                    dirty |= draw_quadrant_picker(ui, &mut qf.quadrant, "qf_quad_pick");
                    ui.vertical(|ui| {
                        for q in CutterQuad::ALL {
                            if ui.selectable_label(qf.quadrant == q, q.short_label()).clicked()
                                && qf.quadrant != q
                            {
                                qf.quadrant = q;
                                dirty = true;
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                dirty |= ui.checkbox(&mut qf.split_at_f4, "Split at F4 Planes").changed();
                dirty |= ui.checkbox(&mut qf.join_solid, "Join Solid").changed();
                dirty |= ui.checkbox(&mut qf_replace, "Replace Source Object").changed();
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        do_apply_stay = true;
                    }
                    if ui
                        .add_enabled(
                            !snap.last_committed_ids.is_empty(),
                            egui::Button::new("Select Result"),
                        )
                        .clicked()
                    {
                        do_select = true;
                    }
                    if ui
                        .add_enabled(snap.undo_len_at_commit.is_some(), egui::Button::new("Undo"))
                        .clicked()
                    {
                        do_undo = true;
                    }
                });
            }

            RingCutterTool::BooleanBuilder => {
                ui.horizontal(|ui| {
                    for op in BooleanBuilderOp::ALL {
                        if ui.selectable_label(bb.op == op, op.label()).clicked() && bb.op != op {
                            bb.op = op;
                            dirty = true;
                        }
                    }
                });
                ui.separator();

                // Object 1 list + watertight badges
                ui.horizontal(|ui| {
                    ui.strong(format!("Object 1 ({})", snap.boolean_builder.obj1.len()));
                    if ui.button("Load Sel").clicked() {
                        do_load_obj1 = true;
                    }
                    let picking = next_pick == RingCutterPickMode::BooleanObj1;
                    if ui.selectable_label(picking, "Pick").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::BooleanObj1
                        };
                    }
                    if ui.button("Clear").clicked() {
                        clear_obj1 = true;
                    }
                });
                for (_, check) in &snap.boolean_builder.obj1_checks {
                    let color = if check.watertight {
                        egui::Color32::from_rgb(106, 224, 134)
                    } else {
                        egui::Color32::from_rgb(245, 98, 98)
                    };
                    let badge = if check.watertight { "✓" } else { "✗" };
                    ui.colored_label(color, format!("{badge} {} — {}", check.label, check.diagnostic));
                }
                ui.add_space(4.0);

                // Object 2 list + watertight badges
                ui.horizontal(|ui| {
                    ui.strong(format!("Object 2 Cutters ({})", snap.boolean_builder.obj2.len()));
                    if ui.button("Load Sel").clicked() {
                        do_load_obj2 = true;
                    }
                    let picking = next_pick == RingCutterPickMode::BooleanObj2;
                    if ui.selectable_label(picking, "Pick").clicked() {
                        next_pick = if picking {
                            RingCutterPickMode::None
                        } else {
                            RingCutterPickMode::BooleanObj2
                        };
                    }
                    if ui.button("Clear").clicked() {
                        clear_obj2 = true;
                    }
                });
                for (_, check) in &snap.boolean_builder.obj2_checks {
                    let color = if check.watertight {
                        egui::Color32::from_rgb(106, 224, 134)
                    } else {
                        egui::Color32::from_rgb(245, 98, 98)
                    };
                    let badge = if check.watertight { "✓" } else { "✗" };
                    ui.colored_label(color, format!("{badge} {} — {}", check.label, check.diagnostic));
                }
                ui.separator();

                dirty |= ui.checkbox(&mut bb.keep_cutter, "Keep Cutter").changed();
                dirty |= ui.checkbox(&mut bb.one_by_one, "One by One").changed();
                dirty |= ui.checkbox(&mut bb.force_boolean, "Force Boolean").changed();

                ui.collapsing("Coplanar Auto Scale / Move", |ui| {
                    for (title, adj) in [
                        ("Object 1", &mut bb.auto_obj1),
                        ("Object 2", &mut bb.auto_obj2),
                    ] {
                        ui.label(title);
                        dirty |= auto_adjust_ui(ui, adj);
                    }
                });

                if let Some(res) = &snap.boolean_builder.result
                    && !res.failed_cutters.is_empty()
                {
                    ui.colored_label(
                        CUT_WIRE,
                        format!("{} cutter(s) skipped/failed and kept in scene", res.failed_cutters.len()),
                    );
                }

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Do Boolean").clicked() {
                        do_apply_stay = true;
                    }
                    if ui
                        .add_enabled(
                            snap.undo_len_at_commit.is_some(),
                            egui::Button::new("Undo Boolean"),
                        )
                        .clicked()
                    {
                        do_undo = true;
                    }
                });
            }
        });

        ui.separator();
        if let Some(err) = &snap.last_error {
            ui.colored_label(CUT_WIRE, err);
        } else {
            ui.small(&snap.message);
        }

        ui.horizontal(|ui| {
            if ui.button("Reset").clicked() {
                do_reset = true;
            }
            if ui.button("Cancel").clicked() {
                do_cancel = true;
            }
            if !matches!(snap.tool, RingCutterTool::QuadFlip | RingCutterTool::BooleanBuilder)
                || snap.last_committed_ids.is_empty()
            {
                if ui.button("Apply").clicked() {
                    do_apply_close = true;
                }
            } else if ui.button("Done").clicked() {
                do_cancel = true;
            }
        });

        if let Some(session) = self.controller.ring_cutter_session_mut() {
            session.pick_mode = next_pick;
            if clear_obj1 {
                session.boolean_builder.obj1.clear();
                dirty = true;
            }
            if clear_obj2 {
                session.boolean_builder.obj2.clear();
                dirty = true;
            }
            if clear_targets {
                session.finger.targets.clear();
                dirty = true;
            }
        }

        if do_cancel {
            self.controller.ring_cutter_cancel();
            return;
        }
        if do_reset {
            let _ = self.controller.ring_cutter_reset();
            return;
        }
        if do_undo {
            let _ = self.controller.ring_cutter_undo_last();
            return;
        }
        if do_select {
            let _ = self.controller.ring_cutter_select_last();
            return;
        }
        if do_load_rail {
            let _ = self.controller.ring_cutter_load_selected_rail();
        }
        if do_load_targets {
            let _ = self.controller.ring_cutter_load_selected_targets();
        }
        if do_load_obj1 {
            let _ = self.controller.ring_cutter_load_selected_obj1();
        }
        if do_load_obj2 {
            let _ = self.controller.ring_cutter_load_selected_obj2();
        }
        if dirty {
            if let Some(session) = self.controller.ring_cutter_session_mut() {
                session.finger.params = finger;
                session.plane_cube.params = pc;
                session.plane_cube.boolean_cut = pc_bool;
                session.plane_cube.keep_cutter = pc_keep;
                session.quad_flip.params = qf;
                session.quad_flip.replace_source = qf_replace;
                session.boolean_builder.params = bb;
            }
            let _ = self.controller.ring_cutter_recompute();
        }
        if do_apply_stay {
            let _ = self.controller.ring_cutter_apply_in_session();
        }
        if do_apply_close {
            let _ = self.controller.ring_cutter_commit();
        }
    }
}

fn auto_adjust_ui(ui: &mut egui::Ui, adj: &mut AutoAdjust) -> bool {
    let mut dirty = false;
    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut adj.scale_enabled, "Auto Scale").changed();
        if adj.scale_enabled {
            dirty |= ui
                .add(egui::DragValue::new(&mut adj.scale_factor).speed(0.001).max_decimals(4))
                .changed();
        }
    });
    ui.horizontal(|ui| {
        dirty |= ui.checkbox(&mut adj.move_enabled, "Auto Move").changed();
        if adj.move_enabled {
            for axis in 0..3 {
                dirty |= ui
                    .add(egui::DragValue::new(&mut adj.move_mm[axis]).speed(0.005).max_decimals(3))
                    .changed();
            }
        }
    });
    dirty
}
