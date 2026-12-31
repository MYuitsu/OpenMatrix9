// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating windows of the halo/cluster/baguette builders (`LAMYNUS-L2-04-11`).
//!
//! The window is a view of the session only: every control edits the preview and the single
//! Apply button commits one transaction through `Controller::gem_cluster_apply`. Cancel drops
//! the session, so no phantom gem ever exists.
use eframe::egui;

use super::MatrixApp;
use crate::session::gem_cluster::{ClusterTool, LayoutKind};
use lamynus_core::gem_cluster::ClusterStart;
use lamynus_scene::camera::Viewport;

impl MatrixApp {
    /// A live wireframe of every preview accent, painted after the committed scene.
    pub(super) fn gem_cluster_preview_ui(
        &self,
        ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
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
                    let Ok(placement) = lamynus_core::gem_cluster::orient_to_gem(gem, &entity.placement, &session.orient_options) else { continue; };
                    if let lamynus_core::geometry::Geometry::Mesh(mesh) = &entity.geometry {
                        for [a, b] in super::gem::gem_preview_segments(mesh, &placement, &view.camera, viewport) {
                            painter.line_segment([a, b], egui::Stroke::new(1.1, color));
                        }
                    } else if let Ok(inverse) = lamynus_core::top11::inverse_affine(entity.placement)
                        && let Some(scene) = self.controller.scene() {
                        for object in scene.objects.iter().filter(|object| object.root == stamp.object && object.visible) {
                            if scene.entity_for(self.controller.document(), object).is_err() { continue; }
                            let Ok(transform) = placement.compose(inverse).and_then(|delta| delta.compose(object.transform)) else { continue; };
                            super::gem::draw_pattern_occurrence(&painter, scene, object, transform, &project, color);
                        }
                    }
                }
            }
        }
        if let Some(session) = self.controller.gem_cluster_session()
            && matches!(session.tool, ClusterTool::Channel | ClusterTool::Between)
            && session.layout_sources_current(self.controller.document())
        {
            let project = |p| view.camera.project(p, viewport).ok().flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
            for (i, gem) in session.accents.iter().enumerate() {
                let (Ok(center), Ok(tip)) = (gem.placement.point([0.; 3]),
                    gem.placement.point([0., 0., gem.spec.depth_mm()])) else { continue; };
                let (Some(from), Some(to)) = (project(center), project(tip)) else { continue; };
                painter.line_segment([from, to], egui::Stroke::new(1.5, egui::Color32::WHITE));
                if i == 0 && session.tool == ClusterTool::Between {
                    painter.text(from + egui::vec2(4., -4.), egui::Align2::LEFT_BOTTOM, "Start",
                        egui::FontId::proportional(12.), egui::Color32::WHITE);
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
            && !session.stage_preview_clean
            && !session.metal_previews.is_empty()
        {
            let metal_color = egui::Color32::from_rgb(175, 225, 200);
            let identity = lamynus_core::geometry::Transform::identity();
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
        view_id: lamynus_scene::workspace::ViewId,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(session) = self.controller.gem_cluster_session() else {
            return;
        };
        if session.layout_pick || !session.layout_sources_current(self.controller.document()) {
            return;
        }
        if session.tool == ClusterTool::Channel {
            let Some(point) = session.channel_start_point else { return; };
            let project = |world| view.camera.project(world, viewport).ok().flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
            let Some(at) = project(point).filter(|p| rect.contains(*p)) else { return; };
            let painter = ui.painter().with_clip_rect(rect);
            painter.circle_filled(at, 4.5, super::theme::ACCENT);
            painter.text(at + egui::vec2(6., -4.), egui::Align2::LEFT_BOTTOM, "Start",
                egui::FontId::proportional(12.), egui::Color32::WHITE);
            if !session.picking_channel_start {
                let handle = ui.interact(egui::Rect::from_center_size(at, egui::Vec2::splat(14.)),
                    ui.id().with(("baguette-channel-start", view_id as u8)), egui::Sense::drag())
                    .on_hover_text("Drag to change the channel start");
                let limits = self.controller.coordinator().limits();
                if handle.dragged() && let Some(pointer) = handle.interact_pointer_pos()
                    && let Some((_, rail)) = session.curves.first()
                    && let Ok(length) = lamynus_core::curve_ops::arc_length(rail, limits)
                    && let Some(next) = super::gem::pointer_curve_fraction(rail, limits, length, &project, pointer) {
                    let result = self.controller.submit(&format!("ChangeStart={}", next * 100.0));
                    self.feedback(result);
                    ui.ctx().request_repaint();
                }
            }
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
            LayoutKind::Channel(params) if session.tool == ClusterTool::Tapered => {
                let limits = self.controller.coordinator().limits();
                let pink = egui::Color32::from_rgb(255, 140, 195);
                let ends = [
                    ("PointA", params.point_a, "WidthBottom", params.section.width_mm),
                    ("PointB", params.point_b, "WidthTop", params.section.width_mm * params.taper),
                ];
                for ((_, curve), (key, fraction, width_key, width)) in session.curves.iter().zip(ends) {
                    use lamynus_core::curve_ops::{arc_length, parameter_at_length, point_at};
                    let Ok(length) = arc_length(curve, limits) else { continue; };
                    let Ok(point) = parameter_at_length(curve, fraction * length, limits)
                        .and_then(|parameter| point_at(curve, parameter, limits)) else { continue; };
                    if !params.straight || width_key == "WidthBottom" {
                        let girdle = if params.gem_top {
                            std::array::from_fn(|i| point[i] - up[i] * (params.section.girdle_mm * 0.5 + params.section.crown_height_mm))
                        } else { point };
                        if let Some(value) = super::gem::count_linear_handle_pub(ui, view_id, width_key,
                            girdle, tangent, width * 0.5, width, 2.0, pink, &project, rect) {
                            option = Some(value);
                        }
                    }
                    let Some(pos) = project(point).filter(|p| rect.contains(*p)) else { continue; };
                    let response = ui.interact(egui::Rect::from_center_size(pos, egui::Vec2::splat(14.0)),
                        ui.id().with(("baguette-wall-point", view_id as u8, key)), egui::Sense::drag())
                        .on_hover_text(key);
                    let painter = ui.painter().with_clip_rect(rect);
                    painter.circle_filled(pos, 5.0, pink);
                    painter.circle_stroke(pos, 5.5, egui::Stroke::new(1.0, egui::Color32::BLACK));
                    if response.dragged() && let Some(pointer) = response.interact_pointer_pos()
                        && let Some(next) = super::gem::pointer_curve_fraction(curve, limits, length, &project, pointer) {
                        option = Some(format!("{key}={next}"));
                    }
                }
                for (key, value, side) in [
                    ("Depth", params.section.depth_mm(), 0.0),
                    ("Girdle", params.section.girdle_mm, 0.35),
                ] {
                    let base = std::array::from_fn(|i| origin[i] + radial[i] * first.spec.length_mm * side);
                    let height = if key == "Depth" { params.section.crown_height_mm + params.section.girdle_mm * 0.5 }
                        else { params.section.girdle_mm * 0.5 };
                    if let Some(value) = super::gem::count_linear_handle_pub(ui, view_id, key, base, up,
                        height, value, 1.0, pink, &project, rect) { option = Some(value); }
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

        let mut stage_action = None;
        let mut apply = false;
        let mut cancel = false;
        let mut dirty = false;
        let mut orient_pick = None;
        let mut select_center = false;
        let mut change_start = false;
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
                    if session.tool == ClusterTool::Cluster {
                        use crate::session::gem_cluster::{ClusterStageAction, ClusterStep};
                        let step = session.cluster_step;
                        let current = !session.layout_pick && session.status.is_none()
                            && session.layout_sources_current(self.controller.document());
                        ui.horizontal_wrapped(|ui| {
                            let can_add = current && (step == ClusterStep::Gems
                                || session.edit.as_ref().is_some_and(|f| !f.accents.is_empty()));
                            if ui.add_enabled(can_add, super::theme::primary_button(step.add_label())).clicked() {
                                stage_action = Some(ClusterStageAction::Add);
                            }
                            if step != ClusterStep::Prongs {
                                let has_outputs = current && session.has_cluster_stage_objects(step);
                                if ui.add_enabled(has_outputs, egui::Button::new("Select")).clicked() {
                                    stage_action = Some(ClusterStageAction::Select);
                                }
                                if ui.add_enabled(has_outputs, egui::Button::new("Undo")).clicked() {
                                    stage_action = Some(ClusterStageAction::Undo);
                                }
                            }
                            if session.stages_used && ui.button("Done").clicked() {
                                apply = true;
                            }
                        });
                    }
                    if matches!(session.tool, ClusterTool::Halo | ClusterTool::Cluster) {
                        ui.horizontal(|ui| {
                            if let Some(gem) = &session.center_instance {
                                super::gem::paint_gem_thumbnail(ui, &gem.spec, 48.);
                            } else if let Some(boundary) = &session.construction {
                                let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
                                let outline = boundary.outline();
                                let bounds = |axis: usize| outline.iter().fold([f64::INFINITY, f64::NEG_INFINITY],
                                    |[lo,hi], p| [lo.min(p[axis]),hi.max(p[axis])]);
                                let [left,right] = bounds(0);
                                let [bottom,top] = bounds(1);
                                let scale = 42. / (right-left).max(top-bottom);
                                let points = outline.iter().map(|p| rect.center() + egui::vec2(
                                    ((p[0]-(left+right)*0.5)*scale) as f32, (((top+bottom)*0.5-p[1])*scale) as f32)).collect();
                                ui.painter().add(egui::Shape::closed_line(points, egui::Stroke::new(1.5, super::theme::ACCENT)));
                            } else {
                                let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
                                ui.painter().circle_stroke(rect.center(), 18., egui::Stroke::new(1.5, super::theme::INK));
                            }
                            ui.vertical(|ui| {
                                ui.label(if session.construction.is_some() { "Construction curve" } else { "Center gem" });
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
                        if session.tool == ClusterTool::Cluster { ui.label("Select a center gem or a closed construction curve."); }
                        else if session.tool.uses_center() { ui.label("Select the center gem in the viewport."); }
                        else { ui.label(format!("Select curve {} of 2 in the viewport.", session.curves.len() + 1)); }
                    }
                    if session.tool == ClusterTool::Channel {
                        if session.picking_channel_start {
                            ui.label("Pick a point on either wall.");
                        } else if let LayoutKind::Channel(params) = &session.kind {
                            ui.horizontal(|ui| {
                                change_start = ui.add_enabled(!session.layout_pick, egui::Button::new("Change Start")).clicked();
                                ui.label(format!("{:.1}%", params.start_fraction.unwrap_or(params.point_a) * 100.0));
                            });
                        }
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
                                    dirty |= cluster_ui(ui, params, &mut session.cluster_step, session.stages_used);
                                }
                                LayoutKind::Channel(params) => {
                                    dirty |= ui.push_id(self.controller.command_run_id(), |ui| channel_ui(ui, params, session.tool)).inner;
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
                if session.edit.is_some() && !session.stages_used {
                    ui.label("Apply edits the existing layout and keeps the child GemIds.");
                }
                if !session.stages_used {
                    ui.horizontal(|ui| {
                        let apply_label = if session.tool == ClusterTool::Orient { "Set to Gems" } else { "Apply" };
                        let current = if session.tool == ClusterTool::Orient {
                            session.orient_pick.is_none() && session.orient_sources_current(self.controller.document())
                                && session.orient_guide_current(self.controller.document())
                                && session.orient_objects.iter().all(|stamp| self.controller.document().resolve(stamp)
                                    .is_ok_and(|entity| entity.extensions.is_empty()))
                        } else { !session.picking_channel_start && !session.layout_pick && session.status.is_none() && session.layout_sources_current(self.controller.document()) };
                        if ui.add_enabled(current, super::theme::primary_button(apply_label)).clicked() {
                            apply = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                }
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
            return;
        }
        if let Some(action) = stage_action {
            let result = self.controller.cluster_stage_action(session.cluster_step, action);
            self.feedback(result);
        }
        if change_start {
            let result = self.controller.submit("ChangeStart");
            self.feedback(result);
        }
        if show_guide {
            match self.controller.gem_orient_show_guide() {
                Ok(_) => { self.status.info("Locked guide gem created at F4"); },
                Err(error) => { self.status.error(&error.to_string()); },
            }
        }
        if apply {
            if !session.stages_used && let Err(error) = self.controller.gem_cluster_set(session) {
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

fn accent_ui(ui: &mut egui::Ui, accent: &mut lamynus_core::gem::GemSpec) -> bool {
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
    params: &mut lamynus_core::gem_cluster::HaloParams,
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

fn edge_profile_tile(
    ui: &mut egui::Ui,
    profile: &lamynus_core::settings::head::Profile,
    selected: bool,
) -> egui::Response {
    let (bounds, response) = ui.allocate_exact_size(egui::vec2(70., 52.), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(
        egui::WidgetType::Button, ui.is_enabled(), selected, &profile.name,
    ));
    let style = ui.style().interact_selectable(&response, selected);
    let painter = ui.painter().with_clip_rect(bounds.intersect(ui.clip_rect()));
    painter.rect(bounds, style.corner_radius, style.bg_fill, style.bg_stroke, egui::StrokeKind::Inside);
    let origin = bounds.center_top() + egui::vec2(-12., 29.);
    let points = profile.points.iter().map(|&(x, y)| {
        origin + egui::vec2(x as f32 * 24., -y as f32 * 24.)
    }).collect();
    painter.add(egui::Shape::closed_line(points, egui::Stroke::new(1.8, super::theme::TITLE)));
    painter.text(bounds.center_bottom() - egui::vec2(0., 4.), egui::Align2::CENTER_BOTTOM,
        &profile.name, egui::FontId::proportional(12.), super::theme::INK);
    response
}

fn cluster_bezel_controls(ui: &mut egui::Ui, params: &mut lamynus_core::gem_cluster::ClusterParams) -> bool {
    use lamynus_core::gem_cluster::ClusterBezelSection;
    let mut dirty = false;
    if params.bezel_section.is_none() {
        dirty |= ui.add(egui::Slider::new(&mut params.bezel_wall_mm, 0.1..=10.).text("Wall thickness").suffix(" mm")).changed();
        dirty |= ui.add(egui::Slider::new(&mut params.bezel_height_mm, 0.2..=20.).text("Bezel height").suffix(" mm")).changed();
        if ui.button("Choose Edge Profile").clicked() {
            params.bezel_section = Some(ClusterBezelSection::default());
            dirty = true;
        }
    }
    if let Some(section) = &mut params.bezel_section {
        let profiles = ClusterBezelSection::profiles();
        if let Some(current) = profiles.iter().find(|p| p.name.eq_ignore_ascii_case(&section.profile)) {
            ui.label("Edge Profile");
            let response = edge_profile_tile(ui, current, true);
            super::theme::menu(&response).show(|ui| {
                ui.set_max_width(240.);
                ui.horizontal_wrapped(|ui| {
                    for profile in &profiles {
                        if edge_profile_tile(ui, profile, current.name == profile.name).clicked() {
                            section.profile.clone_from(&profile.name);
                            dirty = true;
                            ui.close();
                        }
                    }
                });
            });
        }
        dirty |= ui.add(egui::Slider::new(&mut section.height_percent, 1.0..=200.0)
            .text("Height").suffix(" %")).changed();
        dirty |= ui.add(egui::Slider::new(&mut section.diameter_percent, 1.0..=200.0)
            .text("Diameter").suffix(" %")).changed();
        ui.horizontal(|ui| {
            ui.label("Distance from girdle");
            dirty |= ui.add(egui::DragValue::new(&mut section.girdle_distance_mm)
                .speed(0.01).suffix(" mm")).changed();
        });
    }
    dirty
}

fn cluster_ui(
    ui: &mut egui::Ui,
    params: &mut lamynus_core::gem_cluster::ClusterParams,
    step: &mut crate::session::gem_cluster::ClusterStep,
    staged: bool,
) -> bool {
    use crate::session::gem_cluster::ClusterStep;
    let mut dirty = false;
    let previous = *step;
    ui.horizontal(|ui| {
        ui.selectable_value(step, ClusterStep::Gems, "1. Gems");
        ui.selectable_value(step, ClusterStep::UnderBezels, "2. Bezels");
        ui.selectable_value(step, ClusterStep::Prongs, "3. Prongs");
    });
    ui.horizontal(|ui| {
        if ui.add_enabled(*step != ClusterStep::Gems, egui::Button::new("Back")).clicked() {
            *step = if *step == ClusterStep::Prongs { ClusterStep::UnderBezels } else { ClusterStep::Gems };
        }
        if ui.add_enabled(*step != ClusterStep::Prongs, egui::Button::new("Next")).clicked() {
            *step = if *step == ClusterStep::Gems { ClusterStep::UnderBezels } else { ClusterStep::Prongs };
        }
    });
    dirty |= previous != *step;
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
            if !staged { dirty |= ui.checkbox(&mut params.build_under_bezels, "Build under bezels").changed(); }
            dirty |= cluster_bezel_controls(ui, params);
        }
        ClusterStep::Prongs => {
            if !staged { dirty |= ui.checkbox(&mut params.build_prongs, "Build cluster prongs").changed(); }
            ui.add_enabled_ui(staged || params.build_prongs, |ui| {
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

/// The three Matrix lists have independent entries and selections. Drafts belong to the panel
/// instance; only Add and Remove change the persisted layout or rebuild its preview.
fn channel_catalog_ui(ui: &mut egui::Ui, params: &mut lamynus_core::gem_cluster::ChannelParams) -> bool {
    let mut changed = false;
    ui.columns(3, |columns| {
        changed |= channel_catalog_list(&mut columns[0], "Size", "mm", &mut params.lengths_mm,
            params.section.length_mm, lamynus_core::gem::MIN_DIMENSION_MM..=lamynus_core::gem::MAX_DIMENSION_MM);
        columns[1].add_enabled_ui(!params.straight, |ui| {
            changed |= channel_catalog_list(ui, "Aspect", "%", &mut params.aspects_pct,
                params.taper * 100., 5.0..=100.0);
        });
        changed |= channel_catalog_list(&mut columns[2], "Banking", "°", &mut params.angles_deg,
            params.banking_deg, 0.0..=90.0);
    });
    changed
}

fn channel_catalog_list(
    ui: &mut egui::Ui, label: &str, units: &str, list: &mut Option<Vec<f64>>,
    scalar: f64, range: std::ops::RangeInclusive<f64>,
) -> bool {
    let id = ui.id().with(label);
    let mut draft = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let values = list.as_deref().unwrap_or(std::slice::from_ref(&scalar));
    let mut selected = ui.data(|d| d.get_temp::<f64>(id)).filter(|v| values.contains(v));
    ui.strong(label);
    egui::Frame::group(ui.style()).inner_margin(2.0).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt(id.with("list")).max_height(92.0)
            .auto_shrink([false, false]).show(ui, |ui| {
                for &value in values {
                    if ui.selectable_label(selected == Some(value), format!("{value} {units}")).clicked() {
                        selected = Some(value);
                    }
                }
            });
    });
    let mut add = None;
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 29.).max(20.);
        ui.add(egui::TextEdit::singleline(&mut draft).id(id.with("input")).hint_text(units).desired_width(width));
        let parsed = draft.trim().parse::<f64>().ok().filter(|v| range.contains(v));
        let valid = parsed.is_some_and(|v| !values.contains(&v)) && values.len() < lamynus_core::gem_cluster::MAX_ACCENTS;
        if ui.add_enabled(valid, super::theme::primary_button("▶").min_size(egui::vec2(19., 20.))).on_hover_text(format!("Add {label}")).clicked() {
            add = parsed;
        }
    });
    let remove = ui.add_enabled(selected.is_some(), egui::Button::new("Remove")).clicked();
    if let Some(value) = add {
        list.get_or_insert_with(|| vec![scalar]).push(value);
        selected = Some(value);
        draft.clear();
    } else if remove {
        list.get_or_insert_with(|| vec![scalar]).retain(|v| Some(*v) != selected);
        selected = None;
    }
    ui.data_mut(|d| {
        d.insert_temp(id, draft);
        if let Some(value) = selected { d.insert_temp(id, value); } else { d.remove::<f64>(id); }
    });
    add.is_some() || remove
}

fn channel_ui(
    ui: &mut egui::Ui,
    params: &mut lamynus_core::gem_cluster::ChannelParams,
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
            for (label, fraction) in [("Point A", &mut params.point_a), ("Point B", &mut params.point_b)] {
                let mut percent = *fraction * 100.0;
                if ui.add(egui::Slider::new(&mut percent, 0.0..=100.0).text(label).suffix(" %")).changed() {
                    *fraction = percent / 100.0;
                    dirty = true;
                }
            }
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
            dirty |= channel_catalog_ui(ui, params);
            ui.collapsing("Stone dimensions", |ui| { dirty |= accent_ui(ui, &mut params.section); });
            dirty |= ui
                .add(
                    egui::Slider::new(&mut params.spacing_mm, 0.0..=2.0)
                        .text("Spacing")
                        .suffix(" mm"),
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
