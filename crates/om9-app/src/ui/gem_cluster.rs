// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating windows of the halo/cluster/baguette builders (`OM9-L2-04-11`).
//!
//! The window is a view of the session only: every control edits the preview and the single
//! Apply button commits one transaction through `Controller::gem_cluster_apply`. Cancel drops
//! the session, so no phantom gem ever exists.
use eframe::egui;

use super::MatrixApp;
use crate::session::gem_cluster::{ClusterTool, LayoutKind};
use om9_core::gem_cluster::ClusterStart;
use om9_scene::camera::Viewport;

impl MatrixApp {
    /// A live wireframe of every preview accent, painted after the committed scene.
    pub(super) fn gem_cluster_preview_ui(
        &self,
        ui: &mut egui::Ui,
        view: &om9_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let preview = self.controller.gem_cluster_world_preview();
        let painter = ui.painter().with_clip_rect(rect);
        let color = egui::Color32::from_rgb(255, 205, 105);
        if let Some((guide, placement)) = self.controller.gem_orient_guide_preview() {
            for [a, b] in super::gem::gem_preview_segments(&guide.mesh, &placement, &view.camera, viewport) {
                painter.line_segment([a, b], egui::Stroke::new(1.0, super::theme::ACCENT));
            }
        }
        if let Some(session) = self.controller.gem_cluster_session()
            && session.tool == ClusterTool::Orient
            && session.orient_sources_current(self.controller.document())
        {
            let project = |point| view.camera.project(point, viewport).ok().flatten()
                .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32));
            let mut shown = 0;
            for stamp in &session.orient_objects {
                let Ok(entity) = self.controller.document().resolve(stamp) else { continue; };
                for (_, gem) in &session.orient_gems {
                    if shown >= 128 { break; }
                    shown += 1;
                    let Ok(placement) = om9_core::gem_cluster::orient_to_gem(gem, &entity.placement, &session.orient_options) else { continue; };
                    if let om9_core::geometry::Geometry::Mesh(mesh) = &entity.geometry {
                        for [a, b] in super::gem::gem_preview_segments(mesh, &placement, &view.camera, viewport) {
                            painter.line_segment([a, b], egui::Stroke::new(1.1, color));
                        }
                    } else if let Ok(inverse) = om9_core::top11::inverse_affine(entity.placement)
                        && let Some(scene) = self.controller.scene() {
                        for object in scene.objects.iter().filter(|object| object.root == stamp.object && object.visible) {
                            if scene.entity_for(self.controller.document(), object).is_err() { continue; }
                            let Ok(transform) = placement.compose(inverse).and_then(|delta| delta.compose(object.transform)) else { continue; };
                            super::gem::draw_pattern_occurrence(&painter, object, transform, &project, color);
                        }
                    }
                }
            }
        }
        for (mesh, placement) in &preview {
            for [a, b] in
                super::gem::gem_preview_segments(&mesh.mesh, placement, &view.camera, viewport)
            {
                painter.line_segment([a, b], egui::Stroke::new(1.1, color));
            }
            if let Ok(world) = placement.point([0.0, 0.0, 0.0])
                && let Ok(Some(point)) = view.camera.project(world, viewport)
            {
                painter.circle_filled(
                    egui::pos2(point.screen[0] as f32, point.screen[1] as f32),
                    1.6,
                    color,
                );
            }
        }
        if let Some(session) = self.controller.gem_cluster_session()
            && !session.metal_previews.is_empty()
        {
            let metal_color = egui::Color32::from_rgb(175, 225, 200);
            let identity = om9_core::geometry::Transform::identity();
            for (_, mesh) in &session.metal_previews {
                for [a, b] in
                    super::gem::gem_preview_segments(mesh, &identity, &view.camera, viewport)
                {
                    painter.line_segment([a, b], egui::Stroke::new(0.85, metal_color));
                }
            }
        }
        if let Some(session) = self.controller.gem_cluster_session()
            && !session.accents.is_empty()
        {
            let total_cts: f64 = session
                .accents
                .iter()
                .map(|g| super::gem::estimate_carats(&g.spec))
                .sum();
            let mut lines = Vec::new();
            match &session.kind {
                LayoutKind::Halo(params) => {
                    lines.push(format!(
                        "Halo · {} accents ({:.2} mm) · {total_cts:.2} Cts",
                        session.accents.len(),
                        params.accent.length_mm
                    ));
                    lines.push(format!(
                        "Gap {:.2} mm · Center {:.2} mm · Angle {:.1}°",
                        params.spacing_mm, params.spacing_from_center_mm, params.angle_deg
                    ));
                }
                LayoutKind::Cluster(params) => {
                    lines.push(format!(
                        "Cluster · {} accents ({:.2} mm) · {total_cts:.2} Cts",
                        session.accents.len(),
                        params.accent.length_mm
                    ));
                    lines.push(format!(
                        "XY {:.2} · Z {:.2} mm · Degree {:.1}°",
                        params.xy_offset_mm, params.z_offset_mm, params.degree_deg
                    ));
                }
                LayoutKind::Channel(params) => {
                    lines.push(format!(
                        "{} · {} gem(s) · {total_cts:.2} Cts",
                        session.tool.title(),
                        session.accents.len()
                    ));
                    lines.push(format!("Spacing {:.2} mm", params.spacing_mm));
                }
            }
            super::gem::paint_viewport_hud(ui, rect, &lines);
        }
    }

    /// 3D Viewport Control Handles (VCH) for Halo & Cluster builders.
    pub(super) fn gem_cluster_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.gem_cluster_session().cloned() else {
            return;
        };
        if session.layout_pick || session.accents.is_empty() {
            return;
        }
        let Some(first) = session.accents.first() else {
            return;
        };
        let Ok(origin) = first.placement.point([0.0, 0.0, 0.0]) else {
            return;
        };
        let m = first.placement.0;
        let radial = [m[0][0], m[1][0], m[2][0]];
        let tangent = [m[0][1], m[1][1], m[2][1]];
        let up = [m[0][2], m[1][2], m[2][2]];
        let project = |point| {
            view.camera
                .project(point, viewport)
                .ok()
                .flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32))
        };
        let radius = first.spec.length_mm.max(1.2);
        let mut option = None;
        match &session.kind {
            LayoutKind::Halo(params) => {
                if let Some(val) = super::gem::count_linear_handle_pub(
                    ui, view_id, "FromCenter", origin, radial, radius * 0.75,
                    params.spacing_from_center_mm, 1.0,
                    egui::Color32::from_rgb(255, 130, 190), &project, rect,
                ) {
                    option = Some(val);
                }
                if let Some(val) = super::gem::count_linear_handle_pub(
                    ui, view_id, "Height", origin, up, radius * 0.75,
                    params.height_offset_mm, 1.0,
                    egui::Color32::from_rgb(110, 165, 255), &project, rect,
                ) {
                    option = Some(val);
                }
                if let Some(val) = super::gem::count_angular_handle_pub(
                    ui, view_id, "Angle", origin, radial, up, radius * 1.4,
                    params.angle_deg, 0.4, &project, rect,
                ) {
                    option = Some(val);
                }
                let _ = tangent;
            }
            LayoutKind::Cluster(params) => {
                if let Some(val) = super::gem::count_linear_handle_pub(
                    ui, view_id, "XY", origin, radial, radius * 0.75,
                    params.xy_offset_mm, 1.0,
                    egui::Color32::from_rgb(255, 130, 190), &project, rect,
                ) {
                    option = Some(val);
                }
                if let Some(val) = super::gem::count_angular_handle_pub(
                    ui, view_id, "Degree", origin, radial, up, radius * 1.4,
                    params.degree_deg, 0.4, &project, rect,
                ) {
                    option = Some(val);
                }
            }
            LayoutKind::Channel(_) => {}
        }
        if let Some(option) = option {
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
    }

    /// The builder window. Apply writes back the edited session first, so the transaction uses
    /// exactly the parameters the window shows.
    pub(super) fn gem_cluster_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_cluster_session().cloned() else {
            return;
        };
        let mut session = session;

        let mut apply = false;
        let mut cancel = false;
        let mut dirty = false;
        let mut orient_pick = None;
        let mut select_center = false;
        let mut orient_done = false;
        let mut orient_back = false;
        let mut show_guide = false;
        ui.scope(|ui| {
                if session.tool == ClusterTool::Orient {
                    ui.horizontal(|ui| {
                        if let Some(gem) = &session.center_instance {
                            super::gem::paint_gem_thumbnail(ui, &gem.spec, 54.0);
                        }
                        ui.vertical(|ui| {
                            ui.label("Gem");
                            let name = session.center.and_then(|id| self.controller.document().entities.get(&id))
                                .map(|entity| entity.label.as_str()).unwrap_or("Not selected");
                            ui.strong(name);
                            if ui.button("Select gems…").clicked() {
                                orient_pick = Some(crate::session::gem_cluster::OrientPick::Gems);
                            }
                        });
                    });
                    ui.separator();
                    ui.label("Object");
                    let name = session.orient_object.and_then(|id| self.controller.document().entities.get(&id))
                        .map(|entity| entity.label.as_str()).unwrap_or("Not selected");
                    ui.strong(name);
                    if ui.button("Select objects…").clicked() {
                        orient_pick = Some(crate::session::gem_cluster::OrientPick::Objects);
                    }
                    ui.small(format!("{} gem(s) × {} object(s) · {} copies", session.orient_gems.len(), session.orient_objects.len(), session.preview_count()));
                    if session.preview_count() > 128 { ui.small("Showing the first 128 copies in preview."); }
                    if session.orient_objects.iter().any(|stamp| self.controller.document().resolve(stamp)
                        .is_ok_and(|entity| !entity.extensions.is_empty())) {
                        ui.colored_label(super::theme::TITLE, "Objects with dependent data cannot be copied yet.");
                    }
                    if let Some(pick) = session.orient_pick {
                        ui.label(match pick { crate::session::gem_cluster::OrientPick::Gems => "Click gems in the viewport.",
                            crate::session::gem_cluster::OrientPick::Objects => "Click objects in the viewport." });
                        if ui.button("Done selecting").clicked() { orient_done = true; }
                        if !session.orient_gems.is_empty() && !session.orient_objects.is_empty()
                            && ui.button("Back").clicked() { orient_back = true; }
                    }
                    dirty |= ui.checkbox(&mut session.orient_options.scale_to_gem, "Scale to Gem")
                        .on_hover_text("Scale objects modeled for a 10 mm reference to each gem's length.").changed();
                    if session.center_instance.is_some() {
                        ui.small(if session.orient_options.scale_to_gem { "F4 guide: 10 mm" } else { "F4 guide: original size" });
                    }
                    if !session.orient_guide_current(self.controller.document()) {
                        ui.colored_label(super::theme::TITLE, "Reference gem differs. Restore its original gem/scale or unlock and remove it before creating another.");
                    }
                    if ui.add_enabled(self.controller.gem_orient_guide_preview().is_some(), egui::Button::new("Show Guide"))
                        .on_hover_text("Create a locked reference gem at the world origin.").clicked() { show_guide = true; }
                } else {
                    if matches!(session.tool, ClusterTool::Halo | ClusterTool::Cluster) {
                        ui.horizontal(|ui| {
                            if let Some(gem) = &session.center_instance {
                                super::gem::paint_gem_thumbnail(ui, &gem.spec, 48.);
                            } else {
                                let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
                                ui.painter().circle_stroke(rect.center(), 18., egui::Stroke::new(1.5, super::theme::INK));
                            }
                            ui.vertical(|ui| {
                                ui.label("Center gem");
                                if ui.button("Select center…").clicked() { select_center = true; }
                            });
                        });
                    }
                    if matches!(&session.kind, LayoutKind::Channel(_)) {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(70., 42.), egui::Sense::hover());
                            let painter = ui.painter_at(rect);
                            let center = rect.center();
                            for y in [-13., 13.] {
                                painter.line_segment([center + egui::vec2(-29., y), center + egui::vec2(29., y)],
                                    egui::Stroke::new(1.5, super::theme::INK));
                            }
                            for x in [-20., -10., 0., 10., 20.] {
                                painter.circle_stroke(center + egui::vec2(x, 0.), 4.,
                                    egui::Stroke::new(1.2, super::theme::ACCENT));
                            }
                            ui.label(format!("Curves: {}/2", session.curves.len()));
                        });
                    }
                    if session.layout_pick {
                        if session.tool.uses_center() { ui.label("Select the center gem in the viewport."); }
                        else { ui.label(format!("Select curve {} of 2 in the viewport.", session.curves.len() + 1)); }
                    }
                    egui::ScrollArea::vertical()
                        .id_salt(("gem-cluster-params", session.tool.command()))
                        .max_height(300.0)
                        .show(ui, |ui| {
                            match &mut session.kind {
                                LayoutKind::Halo(params) => {
                                    dirty |= halo_ui(ui, params, session.tool);
                                }
                                LayoutKind::Cluster(params) => {
                                    dirty |= cluster_ui(ui, params, &mut session.cluster_step);
                                }
                                LayoutKind::Channel(params) => {
                                    dirty |= channel_ui(ui, params, session.tool);
                                }
                            }
                        });
                }
                ui.separator();
                if session.tool != ClusterTool::Orient {
                    ui.add(egui::Label::new(session.summary()).wrap());
                }
                if let Some(error) = &session.status {
                    ui.colored_label(super::theme::TITLE, error);
                }
                if session.edit.is_some() {
                    ui.label("Apply edits the existing layout and keeps the child GemIds.");
                }
                ui.horizontal(|ui| {
                    let apply_label = if session.tool == ClusterTool::Orient { "Set to Gems" } else { "Apply" };
                    let current = if session.tool == ClusterTool::Orient {
                        session.orient_pick.is_none() && session.orient_sources_current(self.controller.document())
                            && session.orient_guide_current(self.controller.document())
                            && session.orient_objects.iter().all(|stamp| self.controller.document().resolve(stamp)
                                .is_ok_and(|entity| entity.extensions.is_empty()))
                    } else { !session.layout_pick && session.status.is_none() && session.layout_sources_current(self.controller.document()) };
                    if ui.add_enabled(current, super::theme::primary_button(apply_label)).clicked() {
                        apply = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
                if session.tool == ClusterTool::Orient && session.orient_pick.is_none() && !session.orient_sources_current(self.controller.document()) {
                    ui.colored_label(super::theme::TITLE, "Source changed; reopen Orient to Gem.");
                }
                if session.tool != ClusterTool::Orient && !session.layout_sources_current(self.controller.document()) {
                    ui.colored_label(super::theme::TITLE, "Source changed; reopen the builder.");
                }
            });
        if let Some(pick) = orient_pick && let Err(error) = self.controller.gem_orient_request_pick(pick) {
            self.status.error(&error.to_string());
        }
        if select_center && let Err(error) = self.controller.gem_cluster_request_center() {
            self.status.error(&error.to_string());
        }
        if orient_done && let Err(error) = self.controller.gem_orient_finish_pick() {
            self.status.error(&error.to_string());
        }
        if orient_back && let Err(error) = self.controller.gem_orient_cancel_pick() {
            self.status.error(&error.to_string());
        }
        if cancel {
            self.controller.gem_cluster_cancel();
            self.status.info("Gem layout canceled");
            return;
        }
        if dirty && let Err(error) = self.controller.gem_cluster_set(session.clone()) {
            self.status.error(&error.to_string());
        }
        if show_guide {
            match self.controller.gem_orient_show_guide() {
                Ok(_) => { self.status.info("Locked guide gem created at F4"); },
                Err(error) => { self.status.error(&error.to_string()); },
            }
        }
        if apply {
            if let Err(error) = self.controller.gem_cluster_set(session) {
                self.status.error(&error.to_string());
                return;
            }
            match self.controller.gem_cluster_apply() {
                Ok(()) => {
                    self.status.info("Gem layout committed");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
        }
    }
}

fn accent_ui(ui: &mut egui::Ui, accent: &mut om9_core::gem::GemSpec) -> bool {
    let mut dirty = false;
    let mut length = accent.length_mm;
    let mut width = accent.width_mm;
    let mut depth = accent.depth_mm();
    let mut girdle = accent.girdle_mm;
    egui::Grid::new("gem-cluster-accent")
        .num_columns(4)
        .spacing([4.0, 4.0])
        .show(ui, |ui| {
            ui.label("Accent L");
            if ui
                .add(egui::DragValue::new(&mut length).speed(0.05).suffix(" mm"))
                .changed()
            {
                dirty = true;
            }
            ui.label("W");
            if ui
                .add(egui::DragValue::new(&mut width).speed(0.05).suffix(" mm"))
                .changed()
            {
                dirty = true;
            }
            ui.end_row();
            ui.label("Depth");
            if ui
                .add(egui::DragValue::new(&mut depth).speed(0.05).suffix(" mm"))
                .changed()
            {
                dirty = true;
            }
            ui.label("Girdle");
            if ui
                .add(egui::DragValue::new(&mut girdle).speed(0.01).suffix(" mm"))
                .changed()
            {
                dirty = true;
            }
            ui.end_row();
        });
    if dirty {
        let length = length.max(0.3);
        let width = width.clamp(0.2, length);
        if let Ok(spec) = accent.clone().set_girdle_mm(length, width)
            && let Ok(spec) = spec.set_girdle_mm_thickness(girdle.max(0.01))
            && let Ok(spec) = spec.set_depth_mm(depth.max(girdle + 0.05))
        {
            *accent = spec;
        }
    }
    dirty
}

fn halo_ui(
    ui: &mut egui::Ui,
    params: &mut om9_core::gem_cluster::HaloParams,
    tool: ClusterTool,
) -> bool {
    let mut dirty = accent_ui(ui, &mut params.accent);
    dirty |= ui
        .checkbox(&mut params.build_metal, "Build halo rail & prongs")
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.spacing_mm, 0.0..=3.0)
                .text("Spacing")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.spacing_from_center_mm, 0.0..=5.0)
                .text("Center gap")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.angle_deg, -60.0..=60.0)
                .text("Angle")
                .suffix("°"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.rotation_deg, -180.0..=180.0)
                .text("Rotation")
                .suffix("°"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.height_offset_mm, -3.0..=3.0)
                .text("Gem Z offset")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.placement_mm, -3.0..=3.0)
                .text("Placement")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.inner_wall_mm, 0.0..=2.0)
                .text("Inner wall")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.outer_wall_mm, 0.0..=2.0)
                .text("Outer wall")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.profile_width_mm, 0.0..=4.0)
                .text("Profile width")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.profile_height_mm, 0.0..=4.0)
                .text("Profile height")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.channel_spacing_mm, 0.0..=2.0)
                .text("Channel spacing")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.channel_wall_height_mm, 0.0..=4.0)
                .text("Channel wall H")
                .suffix(" mm"),
        )
        .changed();
    dirty |= ui
        .add(
            egui::Slider::new(&mut params.channel_blend_mm, 0.0..=2.0)
                .text("Channel blend")
                .suffix(" mm"),
        )
        .changed();
    ui.collapsing("Prongs (metal owner)", |ui| {
        dirty |= ui
            .add(
                egui::Slider::new(&mut params.prong_height_offset_mm, 0.0..=3.0)
                    .text("Height offset")
                    .suffix(" mm"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut params.prong_dome, 0.0..=1.0).text("Dome amount"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut params.edge_nudge_mm, 0.0..=2.0)
                    .text("Edge nudge")
                    .suffix(" mm"),
            )
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut params.gem_nudge_mm, 0.0..=2.0)
                    .text("Gem nudge")
                    .suffix(" mm"),
            )
            .changed();
        dirty |= ui
            .add(egui::Slider::new(&mut params.prong_taper, -1.0..=1.0).text("Prong taper"))
            .changed();
        dirty |= ui
            .add(
                egui::Slider::new(&mut params.prong_vertical_mm, 0.0..=3.0)
                    .text("Prong vertical")
                    .suffix(" mm"),
            )
            .changed();
        if ui
            .checkbox(&mut params.prongs_meshed, "Prong meshed")
            .changed()
        {
            dirty = true;
        }
    });
    ui.horizontal(|ui| {
        if ui.checkbox(&mut params.even, "Even").changed() {
            dirty = true;
        }
        if ui
            .checkbox(&mut params.fix_position, "Fix position")
            .changed()
        {
            dirty = true;
        }
        if ui
            .checkbox(&mut params.match_shape, "Match shape")
            .changed()
        {
            dirty = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label("Count");
        let mut explicit = params.count.is_some();
        if ui.checkbox(&mut explicit, "explicit").changed() {
            params.count = explicit.then_some(12);
            dirty = true;
        }
        if let Some(count) = &mut params.count
            && ui.add(egui::DragValue::new(count).range(3..=120)).changed()
        {
            dirty = true;
        }
    });
    ui.label(format!("{} loaded accents", tool.title()));
    dirty
}

fn cluster_ui(
    ui: &mut egui::Ui,
    params: &mut om9_core::gem_cluster::ClusterParams,
    step: &mut crate::session::gem_cluster::ClusterStep,
) -> bool {
    use crate::session::gem_cluster::ClusterStep;
    let mut dirty = false;
    ui.horizontal(|ui| {
        ui.selectable_value(step, ClusterStep::Gems, "1. Gems");
        ui.selectable_value(step, ClusterStep::UnderBezels, "2. Bezels");
        ui.selectable_value(step, ClusterStep::Prongs, "3. Prongs");
    });
    ui.separator();
    match *step {
        ClusterStep::Gems => {
            dirty |= accent_ui(ui, &mut params.accent);
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.xy_offset_mm, 0.0..=5.0)
                        .text("XY offset")
                        .suffix(" mm"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.z_offset_mm, -3.0..=3.0)
                        .text("Z offset")
                        .suffix(" mm"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.degree_deg, -180.0..=180.0)
                        .text("Degree")
                        .suffix("°"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.ring_spacing_mm, 0.0..=3.0)
                        .text("Ring spacing")
                        .suffix(" mm"),
                )
                .changed();
            ui.horizontal(|ui| {
                ui.label("Start");
                for (label, start) in [
                    ("Bottom", ClusterStart::Bottom),
                    ("Top", ClusterStart::Top),
                    ("Left", ClusterStart::Left),
                    ("Right", ClusterStart::Right),
                ] {
                    if ui.selectable_label(params.start == start, label).clicked() {
                        params.start = start;
                        dirty = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Rings");
                if ui
                    .add(egui::DragValue::new(&mut params.rings).range(1..=2))
                    .changed()
                {
                    dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Count");
                let mut explicit = params.count.is_some();
                if ui.checkbox(&mut explicit, "explicit").changed() {
                    params.count = explicit.then_some(12);
                    dirty = true;
                }
                if let Some(count) = &mut params.count
                    && ui.add(egui::DragValue::new(count).range(3..=120)).changed()
                {
                    dirty = true;
                }
            });
        }
        ClusterStep::UnderBezels => {
            dirty |= ui
                .checkbox(&mut params.build_under_bezels, "Build under bezels")
                .changed();
            ui.add_enabled_ui(params.build_under_bezels, |ui| {
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut params.bezel_wall_mm, 0.2..=2.5)
                            .text("Wall thickness")
                            .suffix(" mm"),
                    )
                    .changed();
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut params.bezel_height_mm, 0.5..=6.0)
                            .text("Bezel height")
                            .suffix(" mm"),
                    )
                    .changed();
            });
        }
        ClusterStep::Prongs => {
            dirty |= ui
                .checkbox(&mut params.build_prongs, "Build cluster prongs")
                .changed();
            ui.add_enabled_ui(params.build_prongs, |ui| {
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut params.prong_diameter_mm, 0.3..=2.5)
                            .text("Prong diameter")
                            .suffix(" mm"),
                    )
                    .changed();
                dirty |= ui
                    .add(
                        egui::Slider::new(&mut params.prong_height_mm, 0.6..=6.0)
                            .text("Prong height")
                            .suffix(" mm"),
                    )
                    .changed();
            });
        }
    }
    dirty
}

fn channel_ui(
    ui: &mut egui::Ui,
    params: &mut om9_core::gem_cluster::ChannelParams,
    tool: ClusterTool,
) -> bool {
    let mut dirty = false;
    match tool {
        ClusterTool::Tapered => {
            let mut width_bottom = params.section.width_mm;
            let mut width_top = (params.section.width_mm * params.taper).max(0.1);
            let mut depth = params.section.depth_mm();
            let mut girdle = params.section.girdle_mm;
            let mut dims_dirty = false;
            egui::Grid::new("gem-tapered-dims")
                .num_columns(4)
                .spacing([4.0, 4.0])
                .show(ui, |ui| {
                    ui.label("W bottom");
                    if ui
                        .add(
                            egui::DragValue::new(&mut width_bottom)
                                .speed(0.05)
                                .range(0.2..=20.0)
                                .suffix(" mm"),
                        )
                        .changed()
                    {
                        dims_dirty = true;
                    }
                    ui.label("W top");
                    if ui
                        .add(
                            egui::DragValue::new(&mut width_top)
                                .speed(0.05)
                                .range(0.1..=width_bottom.max(0.2))
                                .suffix(" mm"),
                        )
                        .changed()
                    {
                        params.taper = (width_top / width_bottom.max(0.2)).clamp(0.05, 1.0);
                        dirty = true;
                    }
                    ui.end_row();
                    ui.label("Depth");
                    if ui
                        .add(egui::DragValue::new(&mut depth).speed(0.05).suffix(" mm"))
                        .changed()
                    {
                        dims_dirty = true;
                    }
                    ui.label("Girdle");
                    if ui
                        .add(egui::DragValue::new(&mut girdle).speed(0.01).suffix(" mm"))
                        .changed()
                    {
                        dims_dirty = true;
                    }
                    ui.end_row();
                });
            if dims_dirty {
                let wb = width_bottom.max(0.2);
                let len = params.section.length_mm.max(wb);
                if let Ok(spec) = params.section.clone().set_girdle_mm(len, wb)
                    && let Ok(spec) = spec.set_girdle_mm_thickness(girdle.max(0.01))
                    && let Ok(spec) = spec.set_depth_mm(depth.max(girdle + 0.05))
                {
                    params.section = spec;
                }
                dirty = true;
            }
            dirty |= ui
                .add(egui::Slider::new(&mut params.point_a, 0.0..=1.0).text("Point A"))
                .changed();
            dirty |= ui
                .add(egui::Slider::new(&mut params.point_b, 0.0..=1.0).text("Point B"))
                .changed();
            ui.horizontal(|ui| {
                if ui.checkbox(&mut params.flip, "Flip").changed() {
                    dirty = true;
                }
                if ui.checkbox(&mut params.straight, "Straight").changed() {
                    dirty = true;
                }
            });
        }
        ClusterTool::Between => {
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.spacing_mm, 0.0..=2.0)
                        .text("Spacing")
                        .suffix(" mm"),
                )
                .changed();
            ui.horizontal(|ui| {
                ui.label("Mode");
                if ui.selectable_label(!params.auto_spacing, "Spacing").clicked() {
                    params.auto_spacing = false;
                    dirty = true;
                }
                if ui.selectable_label(params.auto_spacing, "Shape").clicked() {
                    params.auto_spacing = true;
                    dirty = true;
                }
            });
            ui.horizontal(|ui| {
                if ui.checkbox(&mut params.flip, "Flip").changed() {
                    dirty = true;
                }
                if ui.checkbox(&mut params.gem_top, "Gem top").changed() {
                    dirty = true;
                }
            });
        }
        _ => {
            dirty |= accent_ui(ui, &mut params.section);
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.spacing_mm, 0.0..=2.0)
                        .text("Spacing")
                        .suffix(" mm"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.taper, 0.05..=1.0)
                        .text("Taper")
                        .suffix(" ×"),
                )
                .changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.banking_deg, 0.0..=90.0)
                        .text("Banking")
                        .suffix("°"),
                )
                .changed();
            ui.horizontal(|ui| {
                if ui.checkbox(&mut params.flip, "Flip").changed() {
                    dirty = true;
                }
                if ui.checkbox(&mut params.middle, "Middle").changed() {
                    dirty = true;
                }
                if ui.checkbox(&mut params.straight, "Straight").changed() {
                    dirty = true;
                }
            });
        }
    }
    dirty
}
