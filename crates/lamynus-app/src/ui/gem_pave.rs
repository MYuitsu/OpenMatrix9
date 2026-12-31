// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating windows of the pavé/azure/prong/sphere/springs builders (`LAMYNUS-L2-04-12`).
//!
//! The window edits the preview session only. Apply commits one transaction through
//! `Controller::gem_pave_apply`; Cancel drops the session.

use eframe::egui;

use super::MatrixApp;
use crate::session::gem_pave::{PaveKind, PaveTool};
use lamynus_core::gem_pave::{PaveCorrection, PavePattern, PavePreview, PaveStart, RemovalPattern};
use lamynus_scene::camera::Viewport;

/// Compact, keyboard-accessible parameter tiles shared by floating and docked builders.
fn pave_parameter_picker(ui: &mut egui::Ui, azure: bool, labels: &[&str]) -> usize {
    let key = egui::Id::new(("pave-illustrated-parameter", azure));
    let mut selected = ui.ctx().data(|data| data.get_temp::<usize>(key)).unwrap_or(0).min(labels.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (index, label) in labels.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(60., 58.), egui::Sense::click());
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected == index, *label));
            if response.clicked() { selected = index; }
            if ui.is_rect_visible(rect) {
                let state = ui.style().interact_selectable(&response, selected == index);
                let border = if response.has_focus() { egui::Stroke::new(1.5, super::theme::TITLE) }
                    else if selected == index { egui::Stroke::new(1.5, super::theme::ACCENT) } else { state.bg_stroke };
                let p = ui.painter().with_clip_rect(rect);
                p.rect(rect, state.corner_radius, state.bg_fill, border, egui::StrokeKind::Inside);
                let c = rect.center_top() + egui::vec2(0., 20.);
                let pt = |x, y| c + egui::vec2(x, y);
                let ink = egui::Stroke::new(1.1, super::theme::INK);
                let mark = egui::Stroke::new(1.8, super::theme::TITLE);
                p.add(egui::Shape::convex_polygon(vec![pt(-18., -7.), pt(18., -7.), pt(11., 0.), pt(0., 12.), pt(-11., 0.)],
                    super::theme::ACCENT.gamma_multiply(0.35), ink));
                p.line_segment([pt(-18., -7.), pt(0., 12.)], ink);
                p.line_segment([pt(18., -7.), pt(0., 12.)], ink);
                p.line_segment([pt(-11., 0.), pt(11., 0.)], ink);
                if azure {
                    p.line_segment([pt(-14., 16.), pt(14., 16.)], ink);
                } else {
                    for x in [-21., 21.] {
                        p.line_segment([pt(x, -13.), pt(x, 13.)], ink);
                        p.circle_stroke(pt(x, -13.), 3., ink);
                    }
                }
                let (a, b) = match (azure, index) {
                    (false, 3) => (pt(-13., -14.), pt(13., -10.)),
                    (true, 0) | (false, 1) => (pt(24., -9.), pt(24., 14.)),
                    (false, 2) => (pt(24., 1.), pt(24., 17.)),
                    (true, 1) | (false, 4) => (pt(-19., 17.), pt(19., 17.)),
                    (true, 2) => (pt(-7., 10.), pt(7., 10.)),
                    (true, 3) => (pt(9., -1.), pt(17., 9.)),
                    (false, 0) => (pt(-25., -15.), pt(-17., -15.)),
                    (false, 5) => (pt(-4., -11.), pt(4., -11.)),
                    (false, 6) => (pt(-25., 5.), pt(-17., 5.)),
                    (false, 7) => (pt(-5., 13.), pt(5., 13.)),
                    (false, 8) => (pt(-11., 13.), pt(11., 13.)),
                    _ => (pt(-22., 13.), pt(22., 13.)),
                };
                p.line_segment([a, b], mark);
                let direction = (b - a).normalized();
                let normal = egui::vec2(-direction.y, direction.x);
                for (point, sign) in [(a, 1.), (b, -1.)] {
                    p.line_segment([point, point + direction * (4. * sign) + normal * 2.5], mark);
                    p.line_segment([point, point + direction * (4. * sign) - normal * 2.5], mark);
                }
                p.text(rect.center_bottom() - egui::vec2(0., 8.), egui::Align2::CENTER_CENTER,
                    *label, egui::TextStyle::Small.resolve(ui.style()), super::theme::INK);
            }
        }
    });
    ui.ctx().data_mut(|data| data.insert_temp(key, selected));
    selected
}

impl MatrixApp {
    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_pave_preview_ui(&self, ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        self.gem_pave_preview_ui(ui, view, viewport, rect);
    }

    pub(super) fn gem_springs_handles_ui(&mut self, ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        let Some(session) = self.controller.gem_pave_session().cloned() else { return };
        if session.tool != PaveTool::Springs || session.surface_pick || session.gem_pick { return; }
        let Some(gems) = &session.springs else { return };
        let mut action = None;
        let shift = ui.input(|input| input.modifiers.shift);
        for (id, gem) in session.gems.iter().zip(gems) {
            let Ok(center) = gem.placement.point([0., 0., 0.]) else { continue };
            let Ok(Some(projected)) = view.camera.project(center, viewport) else { continue };
            let screen = egui::pos2(projected.screen[0] as f32, projected.screen[1] as f32);
            if !rect.contains(screen) { continue; }
            let response = ui.interact(egui::Rect::from_center_size(screen, egui::Vec2::splat(14.)),
                ui.id().with(("gem-springs-center", view.id as u8, *id)),
                if shift { egui::Sense::hover() } else { egui::Sense::click_and_drag() });
            let locked = session.spring_locked.contains(id);
            let painter = ui.painter().with_clip_rect(rect);
            painter.circle_filled(screen, 4., if locked { egui::Color32::YELLOW } else { super::theme::ACCENT });
            if locked && let Ok(outline) = lamynus_core::gem::girdle_outline(&gem.spec) {
                for i in 0..outline.len() {
                    let project = |point| gem.placement.point(point).ok()
                        .and_then(|point| view.camera.project(point, viewport).ok().flatten())
                        .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32));
                    if let (Some(a), Some(b)) = (project(outline[i]), project(outline[(i + 1) % outline.len()])) {
                        painter.line_segment([a, b], egui::Stroke::new(1.5, egui::Color32::YELLOW));
                    }
                }
            }
            if shift && let Some(pointer) = ui.input(|input| input.pointer.latest_pos())
                && let Ok(outline) = lamynus_core::gem::girdle_outline(&gem.spec) {
                let projected: Vec<_> = outline.iter().map(|point| gem.placement.point(*point).ok()
                    .and_then(|point| view.camera.project(point, viewport).ok().flatten())
                    .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32))).collect();
                let edge = (0..projected.len()).filter_map(|index| {
                    let (Some(a), Some(b)) = (projected[index], projected[(index + 1) % projected.len()]) else { return None };
                    let direction = b - a;
                    let t = if direction.length_sq() > 0. { ((pointer - a).dot(direction) / direction.length_sq()).clamp(0., 1.) } else { 0. };
                    Some(a + direction * t)
                }).min_by(|a, b| a.distance_sq(pointer).total_cmp(&b.distance_sq(pointer)));
                if let Some(edge) = edge {
                    let key = ui.id().with(("gem-springs-resize", view.id as u8, *id));
                    let response = ui.interact(egui::Rect::from_center_size(edge, egui::Vec2::splat(10.)), key, egui::Sense::drag());
                    if response.drag_started() && let Some(start) = ui.input(|input| input.pointer.press_origin()) {
                        ui.data_mut(|data| data.insert_temp(key, (gem.spec.length_mm, start.distance(screen).max(1.))));
                    }
                    if response.dragged() && let Some(pointer) = response.interact_pointer_pos()
                        && let Some((length, radius)) = ui.data(|data| data.get_temp::<(f64, f32)>(key)) {
                        let size = length * f64::from(pointer.distance(screen) / radius);
                        action = Some(self.controller.gem_springs_resize_length(*id, size));
                    }
                    if response.drag_stopped() { ui.data_mut(|data| data.remove::<(f64, f32)>(key)); }
                }
            }
            if response.clicked() && ui.input(|input| input.modifiers.alt) {
                action = Some(self.controller.gem_springs_remove(*id));
            } else if response.clicked() && ui.input(|input| input.modifiers.ctrl) {
                action = Some(self.controller.gem_springs_toggle_lock(*id));
            } else if response.dragged() && let Some(pointer) = response.interact_pointer_pos()
                && let Ok(ray) = view.camera.visible_ray([pointer.x.into(), pointer.y.into()], viewport) {
                let normal = gem.basis()[2];
                let denom: f64 = (0..3).map(|i| ray.direction[i] * normal[i]).sum();
                if denom.abs() > 1e-10 {
                    let distance: f64 = (0..3).map(|i| (center[i] - ray.origin[i]) * normal[i]).sum::<f64>() / denom;
                    if distance >= 0.0 {
                        let target = std::array::from_fn(|i| ray.origin[i] + distance * ray.direction[i]);
                        action = Some(self.controller.gem_springs_move_to(*id, target));
                    }
                }
            }
        }
        if let Some(result) = action { self.feedback(result); ui.ctx().request_repaint(); }
        // Live Gem Springs HUD: per-stone size tags + nearest neighbor clearance in mm.
        let painter = ui.painter().with_clip_rect(rect);
        let font = egui::FontId::monospace(10.0);
        let mut centers = Vec::with_capacity(gems.len());
        for gem in gems {
            let Ok(c) = gem.placement.point([0., 0., 0.]) else { continue };
            let screen = view
                .camera
                .project(c, viewport)
                .ok()
                .flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
            if let Some(pos) = screen
                && rect.contains(pos)
                && gems.len() <= 64
            {
                painter.text(
                    pos + egui::vec2(6.0, -10.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{:.2}", gem.spec.length_mm),
                    font.clone(),
                    egui::Color32::from_rgb(230, 245, 255),
                );
            }
            centers.push((c, gem.spec.length_mm * 0.5, screen));
        }
        let mut drawn_pairs = 0usize;
        for a in 0..centers.len() {
            let mut best: Option<(usize, f64)> = None;
            for b in (a + 1)..centers.len() {
                let dx = centers[b].0[0] - centers[a].0[0];
                let dy = centers[b].0[1] - centers[a].0[1];
                let dz = centers[b].0[2] - centers[a].0[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                let gap = dist - (centers[a].1 + centers[b].1);
                if gap <= (centers[a].1 + centers[b].1) * 1.5
                    && best.is_none_or(|(_, bg)| gap < bg)
                {
                    best = Some((b, gap));
                }
            }
            if let Some((b, gap)) = best
                && drawn_pairs < 32
                && let (Some(pa), Some(pb)) = (centers[a].2, centers[b].2)
            {
                let mid = egui::pos2((pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5);
                if rect.contains(mid) {
                    let color = if gap < 0.0 {
                        egui::Color32::from_rgb(255, 110, 110)
                    } else {
                        egui::Color32::from_rgb(150, 240, 185)
                    };
                    painter.line_segment([pa, pb], egui::Stroke::new(0.8, color.gamma_multiply(0.55)));
                    painter.text(
                        mid,
                        egui::Align2::CENTER_CENTER,
                        format!("{gap:.2}mm"),
                        font.clone(),
                        color,
                    );
                    drawn_pairs += 1;
                }
            }
        }
    }

    /// The live preview: stone wireframes plus azure/prong polylines.
    pub(super) fn pave_pointer_uv(&self, ui: &egui::Ui, view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport, pos: egui::Pos2) -> lamynus_core::Result<[f64; 2]> {
        let screen = [pos.x.into(), pos.y.into()];
        let ray = view.camera.visible_ray(screen, viewport)?;
        #[cfg(feature = "occt-brep")]
        let witness = { let _ = ui; ray.origin };
        #[cfg(not(feature = "occt-brep"))]
        let witness = {
            use lamynus_scene::scene::{PickIntent, PickKind};
            use lamynus_core::Error;
            let surface = self.controller.gem_pave_session().and_then(|s| s.surface).ok_or(Error::Missing("pavé surface"))?;
            let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
            let hits = scene.pick_kind_all(screen, &view.camera, viewport, super::pick_tolerance(ui),
                PickIntent::Select, PickKind::Face)?;
            let hit = hits.iter().find(|hit| hit.path.is_empty() && hit.root == surface)
                .ok_or(Error::Missing("click on the selected pavé surface"))?;
            hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
            hit.world_point
        };
        self.controller.pave_surface_hit(ray, witness).map(|(_, uv)| uv)
    }

    fn pave_start_guide(&self, ui: &egui::Ui, view: &lamynus_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        let Some(session) = self.controller.gem_pave_session() else { return };
        let (Some(surface), PaveKind::Stone(params)) = (&session.surface_geometry, &session.kind) else { return };
        let limits = self.controller.coordinator().limits();
        let hover = ui.input(|i| i.pointer.hover_pos()).filter(|pos| rect.contains(*pos))
            .and_then(|pos| self.pave_pointer_uv(ui, view, viewport, pos).ok());
        let Some(origin) = session.direction_origin.or(hover) else { return };
        let Ok(d) = lamynus_core::surface_kernel::derivatives(surface, origin[0], origin[1], limits) else { return };
        let norm = |v: [f64; 3]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
        let (du, dv) = (norm(d.du), norm(d.dv));
        if du.min(dv) <= 1e-9 { return; }
        let mut centres = vec![origin];
        if session.direction_origin.is_some() && let Some(cursor) = hover
            && let Ok(angle) = crate::session::gem_pave::pave_direction_angle(origin, cursor)
        {
            let (sin, cos) = angle.to_radians().sin_cos();
            let square = params.pattern == PavePattern::Square;
            let row = if square { 1. } else { 0.866_025_4 };
            let stagger = if square { 0. } else { 0.5 };
            for [i, j] in [[1., 0.], [-1., 0.], [stagger, 1.], [stagger, -1.], [-0.5, 1.], [-0.5, -1.]]
                .into_iter().take(if square { 4 } else { 6 })
            {
                let (x, y) = (i * params.spacing_mm / du, j * row * params.spacing_mm / dv);
                centres.push([origin[0] + x * cos - y * sin, origin[1] + x * sin + y * cos]);
            }
        }
        let painter = ui.painter_at(rect);
        for (index, uv) in centres.into_iter().enumerate() {
            if !session.pave_guide_inside(uv) { continue; }
            let Ok(frame) = lamynus_core::gem_pave::pave_surface_frame(surface, uv, false, limits) else { continue };
            let radius = params.base_size_mm * 0.5;
            let ring: Vec<_> = (0..32).filter_map(|step| {
                let (sin, cos) = (std::f64::consts::TAU * step as f64 / 32.).sin_cos();
                let point = frame.point([radius * cos, radius * sin, 0.]).ok()?;
                let p = view.camera.project(point, viewport).ok()??;
                Some(egui::pos2(p.screen[0] as f32, p.screen[1] as f32))
            }).collect();
            if ring.len() == 32 {
                let color = if index == 0 { egui::Color32::YELLOW } else { egui::Color32::LIGHT_BLUE };
                painter.add(egui::Shape::closed_line(ring, egui::Stroke::new(1.6, color)));
            }
        }
    }

    pub(super) fn gem_pave_preview_ui(
        &self,
        ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        if self.controller.gem_pave_needs_surface() { return; }
        if let Some((_, inputs)) = self.controller.gem_pave_session().and_then(|s| s.start_inputs.as_ref()) {
            if !inputs.is_empty() && let Some(scene) = self.controller.scene() {
                let selected = inputs.iter().map(|s| s.object).collect::<std::collections::HashSet<_>>();
                let project = |p| view.camera.project(p, viewport).ok().flatten()
                    .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
                for object in scene.objects.iter().filter(|object| selected.contains(&object.root)) {
                    super::gem::draw_pattern_occurrence(&painter, scene, object, object.transform, &project, super::theme::TITLE);
                }
            }
            return;
        }
        if self.controller.gem_pave_needs_start_point() {
            self.pave_start_guide(ui, view, viewport, rect);
            return;
        }
        let color = egui::Color32::from_rgb(255, 196, 92);
        if let Ok(projector) = view.camera.projector(viewport) {
            // Equal stones share one mesh. Extract its visible facet edges once per
            // viewport, rather than rebuilding the set for every occurrence.
            let mut edges = std::collections::HashMap::new();
            let mut shapes = Vec::new();
            let spring = self.controller.gem_pave_session().filter(|session| session.tool == PaveTool::Springs);
            if let Some(session) = spring
                && let Some(gems) = &session.springs
                && let Some(scene) = self.controller.scene()
            {
                let project = |point| view.camera.project(point, viewport).ok().flatten()
                    .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32));
                for (id, gem) in session.gems.iter().zip(gems) {
                    if session.spring_added.contains(id) { continue; }
                    if let Ok(delta) = self.controller.gem_springs_preview_delta(*id, gem) {
                        for object in scene.objects.iter().filter(|object| object.root == *id) {
                            if let Ok(transform) = delta.compose(object.transform) {
                                super::gem::draw_pattern_occurrence(&painter, scene, object, transform, &project, color);
                            }
                        }
                    }
                }
                for (stamp, placement, mesh) in &session.spring_prong_preview {
                    let Ok(entity) = self.controller.document().resolve(stamp) else { continue };
                    if let Some(mesh) = mesh {
                        for segment in super::gem::gem_preview_segments(mesh, placement, &view.camera, viewport) {
                            painter.line_segment(segment, egui::Stroke::new(1., color));
                        }
                    } else if let Ok(inverse) = lamynus_core::top11::inverse_affine(entity.placement)
                        && let Ok(delta) = placement.compose(inverse) {
                        for object in scene.objects.iter().filter(|object| object.root == stamp.object) {
                            if let Ok(transform) = delta.compose(object.transform) {
                                super::gem::draw_pattern_occurrence(&painter, scene, object, transform, &project, color);
                            }
                        }
                    }
                }
                for (_, stamp, placement) in &session.spring_setting_preview {
                    if let Ok(entity) = self.controller.document().resolve(stamp)
                        && let Ok(inverse) = lamynus_core::top11::inverse_affine(entity.placement)
                        && let Ok(delta) = placement.compose(inverse) {
                        for object in scene.objects.iter().filter(|object| object.root == stamp.object) {
                            if let Ok(transform) = delta.compose(object.transform) {
                                super::gem::draw_pattern_occurrence(&painter, scene, object, transform, &project, color);
                            }
                        }
                    }
                }
            }
            for (index, (mesh, placement)) in self.controller.gem_pave_shared_world_preview().iter().enumerate() {
                if let Some(session) = spring
                    && !session.gems.get(index).is_some_and(|id| session.spring_added.contains(id)) { continue; }
                let key = std::sync::Arc::as_ptr(mesh);
                let edges = edges.entry(key).or_insert_with(|| super::gem::gem_preview_edges(&mesh.mesh));
                for segment in super::gem::gem_preview_segments_with_edges(&mesh.mesh, placement, &projector, edges) {
                    shapes.push(egui::Shape::line_segment(segment, egui::Stroke::new(1.0, color)));
                }
            }
            painter.extend(shapes);
        }
        for points in self.controller.gem_pave_world_curves() {
            for pair in points.windows(2) {
                if let (Ok(Some(a)), Ok(Some(b))) = (
                    view.camera.project(pair[0], viewport),
                    view.camera.project(pair[1], viewport),
                ) {
                    painter.line_segment(
                        [
                            egui::pos2(a.screen[0] as f32, a.screen[1] as f32),
                            egui::pos2(b.screen[0] as f32, b.screen[1] as f32),
                        ],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 205, 255)),
                    );
                }
            }
        }
        if let Some(session) = self.controller.gem_pave_session() {
            let placement = lamynus_core::geometry::Transform::identity();
            for body in session.prong_bodies.iter().take(128) {
                for [a, b] in super::gem::gem_preview_segments(body, &placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                }
            }
            for body in session.azure_bodies.iter().take(128) {
                for [a, b] in super::gem::gem_preview_segments(body, &placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                }
            }
            if let Some(plan) = &session.prongs {
                for prong in plan.prongs.iter().skip(128) {
                    if let Ok(Some(point)) = view.camera.project(prong.position, viewport) {
                        painter.circle_filled(egui::pos2(point.screen[0] as f32, point.screen[1] as f32), 2., color);
                    }
                }
            }
        }
        if let Some(session) = self.controller.gem_pave_session()
            && session.preview == PavePreview::Framework
        {
            for [a, b] in self.controller.gem_pave_world_framework() {
                if let (Ok(Some(a)), Ok(Some(b))) = (
                    view.camera.project(a, viewport),
                    view.camera.project(b, viewport),
                ) {
                    painter.line_segment(
                        [
                            egui::pos2(a.screen[0] as f32, a.screen[1] as f32),
                            egui::pos2(b.screen[0] as f32, b.screen[1] as f32),
                        ],
                        egui::Stroke::new(0.7, egui::Color32::from_rgb(90, 130, 220)),
                    );
                }
            }
        }
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_pave_panel_ui(&mut self, ui: &mut egui::Ui) { self.gem_pave_panel_ui(ui); }

    pub(super) fn gem_pave_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_pave_session().cloned() else {
            return;
        };
        let mut session = session;

        let mut apply = false;
        let mut cancel = false;
        let mut refresh = false;
        let mut spring_undo_last = false;
        let mut pick_surface = false;
        let mut pick_start_point = false;
        let mut start_mode_pick = None;
        let mut finish_inputs = false;
        let mut back = false;
        let mut pick_bottom = false;
        let mut pick_gems = false;
        let mut finish_gems = false;
        let mut dirty = false;
        let limits = *self.controller.coordinator().limits();
        let mut reset_error = None;
        let style_names = self.controller.gem_pave_style_names();
        let style_error = self.controller.gem_pave_style_error().map(str::to_owned);
        let mut style_name = session.style_name.clone();
        let mut apply_style = false;
        let mut save_style = false;
        ui.scope(|ui| {
                if matches!(session.tool, PaveTool::Auto | PaveTool::Manual | PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) {
                    ui.horizontal(|ui| {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(68.0, 48.0), egui::Sense::click());
                        let corners = [
                            rect.left_top() + egui::vec2(6.0, 12.0),
                            rect.left_top() + egui::vec2(32.0, 7.0),
                            rect.right_bottom() - egui::vec2(6.0, 12.0),
                            rect.right_bottom() - egui::vec2(32.0, 7.0),
                        ];
                        ui.painter().add(egui::Shape::convex_polygon(corners.to_vec(),
                            super::theme::ACCENT.gamma_multiply(0.35),
                            egui::Stroke::new(1.0, super::theme::INK)));
                        if response.on_hover_text("Pick a surface").clicked() { pick_surface = true; }
                        ui.label(if session.surface_pick { "Pick a surface in the viewport" } else if session.tool == PaveTool::Azure { "Top surface" } else { "Surface" });
                        if ui.button("Pick…").clicked() { pick_surface = true; }
                    });
                }
                if session.start_inputs.is_some() || session.start_point_pick {
                    ui.label(session.prompt());
                    ui.horizontal(|ui| {
                        if let Some((_, inputs)) = &session.start_inputs {
                            finish_inputs = ui.add_enabled(!inputs.is_empty(), super::theme::primary_button("Done")).clicked();
                        }
                        back = ui.button("Back").clicked();
                    });
                }
                if session.tool == PaveTool::Azure {
                    ui.horizontal(|ui| {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(68., 48.), egui::Sense::click());
                        let c = rect.center();
                        let p = ui.painter();
                        p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-25., 1.), c + egui::vec2(-7., -9.),
                            c + egui::vec2(25., -1.), c + egui::vec2(7., 9.)],
                            super::theme::ACCENT.gamma_multiply(0.35), egui::Stroke::new(1., super::theme::INK)));
                        p.line_segment([c + egui::vec2(-25., 9.), c + egui::vec2(7., 17.)], egui::Stroke::new(1., super::theme::TITLE));
                        if response.on_hover_text("Pick the bottom surface").clicked() { pick_bottom = true; }
                        ui.label(if session.bottom_pick { "Pick bottom surface in viewport" } else if session.bottom_surface.is_some() { "Bottom surface selected" } else { "Bottom surface" });
                        if ui.button("Pick…").clicked() { pick_bottom = true; }
                    });
                }
                if matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) {
                    ui.horizontal(|ui| {
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(68.0, 48.0), egui::Sense::click());
                        let c = rect.center();
                        let points = vec![c + egui::vec2(-20., -8.), c + egui::vec2(20., -8.),
                            c + egui::vec2(0., 15.)];
                        ui.painter().add(egui::Shape::convex_polygon(points, super::theme::ACCENT.gamma_multiply(0.35),
                            egui::Stroke::new(1., super::theme::INK)));
                        ui.painter().line_segment([c + egui::vec2(-20., -8.), c + egui::vec2(0., -3.)], egui::Stroke::new(1., super::theme::INK));
                        ui.painter().line_segment([c + egui::vec2(20., -8.), c + egui::vec2(0., -3.)], egui::Stroke::new(1., super::theme::INK));
                        ui.painter().line_segment([c + egui::vec2(0., -3.), c + egui::vec2(0., 15.)], egui::Stroke::new(1., super::theme::INK));
                        if response.on_hover_text("Select gems in the viewport").clicked() { pick_gems = true; }
                        ui.label(format!("Gems: {}", session.gems.len()));
                        if session.gem_pick {
                            finish_gems = ui.add_enabled(!session.surface_pick && !session.gems.is_empty(), egui::Button::new("Done")).clicked();
                        } else if ui.button("Pick…").clicked() { pick_gems = true; }
                    });
                    if session.tool == PaveTool::Springs && !session.surface_pick && !session.gem_pick {
                        ui.label("Drag center to move · Ctrl-click to lock · Shift-drag girdle to resize · Alt-click to add/remove");
                    }
                }
                match &mut session.kind {
                    PaveKind::Stone(params) => {
                        egui::ScrollArea::vertical()
                            .id_salt(("gem-pave-stone-params", session.tool.command()))
                            .max_height(300.0)
                            .show(ui, |ui| {
                                if session.tool == PaveTool::Manual {
                                    dirty |= manual_stone_ui(
                                        ui,
                                        params,
                                        &mut session.quantity,
                                        &mut session.manual_sizes,
                                        session.start_point_pick,
                                        session.surface_geometry.is_some(),
                                        &mut pick_start_point,
                                    );
                                } else {
                                    dirty |= stone_ui(ui, params, session.tool, &mut session.quantity, &mut start_mode_pick);
                                    if session.surface_geometry.is_some() {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .selectable_label(session.start_point_pick, "Get Start Point")
                                                .clicked()
                                            {
                                                pick_start_point = true;
                                            }
                                            if session.direction_origin.is_some() {
                                                ui.small("Move to rotate, click to set");
                                            } else {
                                                ui.small(format!("UV ({:.2}, {:.2})", params.start_uv[0], params.start_uv[1]));
                                            }
                                        });
                                    }
                                }
                                ui.horizontal(|ui| {
                                    let label = if style_name.is_empty() {
                                        "Choose style".to_owned()
                                    } else {
                                        style_name.clone()
                                    };
                                    egui::ComboBox::from_id_salt("pave-style")
                                        .selected_text(label)
                                        .show_ui(ui, |ui| {
                                            for name in &style_names {
                                                ui.selectable_value(&mut style_name, name.clone(), name);
                                            }
                                        });
                                    apply_style = ui.button("Apply style").clicked();
                                });
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut style_name)
                                            .hint_text("Style name")
                                            .desired_width(150.0),
                                    );
                                    save_style = ui.button("Save style").clicked();
                                });
                                if let Some(error) = &style_error {
                                    ui.colored_label(egui::Color32::from_rgb(255, 140, 120), error);
                                }
                                let mut preview = session.preview;
                                egui::ComboBox::from_label("Preview")
                                    .selected_text(match preview {
                                        PavePreview::Stones => "Stones",
                                        PavePreview::Framework => "Framework",
                                    })
                                    .show_ui(ui, |ui| {
                                        dirty |= ui
                                            .selectable_value(&mut preview, PavePreview::Stones, "Stones")
                                            .clicked();
                                        dirty |= ui
                                            .selectable_value(&mut preview, PavePreview::Framework, "Framework")
                                            .clicked();
                                    });
                                session.preview = preview;
                            });
                    }
                    PaveKind::Azure(params) => {
                        dirty |= ui
                            .checkbox(&mut params.hexagonal, "Hexagonal azure")
                            .changed();
                        let selected = pave_parameter_picker(ui, true, &["Depth", "Size", "Hole", "Seat"]);
                        dirty |= match selected {
                            0 => slider(ui, &mut params.azure_depth_mm, 0.0..=3.0, "Azure depth", " mm"),
                            1 => slider(ui, &mut params.azure_size_percent, 0.0..=100.0, "Azure size", " %"),
                            2 => slider(ui, &mut params.through_hole_percent, 0.0..=100.0, "Through hole", " %"),
                            _ => slider(ui, &mut params.seat_angle_deg, 0.0..=45.0, "Seat angle", "°"),
                        };
                    }
                    PaveKind::Prong(params) => {
                        let selected = pave_parameter_picker(ui, false,
                            &["Fillet", "Height", "Drop", "Taper", "Scale", "Shared", "Outer", "Min", "Max", "Touch"]);
                        dirty |= match selected {
                            0 => slider(ui, &mut params.fillet, 0.0..=1.0, "Fillet", ""),
                            1 => slider(ui, &mut params.height_mm, 0.1..=5.0, "Height", " mm"),
                            2 => slider(ui, &mut params.drop_mm, -2.0..=2.0, "Drop", " mm"),
                            3 => slider(ui, &mut params.taper, 0.2..=2.0, "Taper", "×"),
                            4 => slider(ui, &mut params.scale, 0.2..=3.0, "Scale", "×"),
                            5 => slider(ui, &mut params.shared_size_mm, 0.1..=2.0, "Shared size", " mm"),
                            6 => slider(ui, &mut params.unshared_size_mm, 0.1..=2.0, "Unshared size", " mm"),
                            7 => slider(ui, &mut params.center_min_mm, 0.1..=2.0, "Center min", " mm"),
                            8 => slider(ui, &mut params.center_max_mm, 0.1..=4.0, "Center max", " mm"),
                            _ => slider(ui, &mut params.touch_fraction, 1.0..=1.5, "Touch", "×"),
                        };
                    }
                    PaveKind::Sphere(params) => {
                        ui.horizontal(|ui| {
                            pick_surface = ui.selectable_label(session.surface_pick, "Select Srf").clicked();
                            if session.surface_pick {
                                ui.label("Pick a sphere");
                                back = ui.button("Back").clicked();
                            } else if session.surface.is_some() {
                                ui.label(format!("R {:.3} mm", params.radius_mm));
                            }
                        });
                        if session.surface.is_none() {
                            dirty |= slider(ui, &mut params.radius_mm, 1.0..=100.0, "Sphere radius", " mm");
                        }
                        let mut explicit = params.count.is_some();
                        if ui.checkbox(&mut explicit, "Use explicit count").changed() {
                            params.count = if explicit {
                                Some((params.x * (params.t + 1)).clamp(4, 1024) as usize)
                            } else {
                                None
                            };
                            dirty = true;
                        }
                        if let Some(count) = &mut params.count {
                            let mut value = *count as i32;
                            if ui
                                .add(egui::Slider::new(&mut value, 4..=1024).text("Count"))
                                .changed()
                            {
                                *count = value.clamp(4, 1024) as usize;
                                dirty = true;
                            }
                        } else {
                            ui.horizontal(|ui| {
                                let mut x = params.x as i32;
                                if ui
                                    .add(egui::DragValue::new(&mut x).range(2..=128).prefix("X "))
                                    .changed()
                                {
                                    params.x = x.max(2) as u32;
                                    if params.x * (params.t + 1) < 4 {
                                        params.t = 1;
                                    }
                                    dirty = true;
                                }
                                let mut t = params.t as i32;
                                if ui
                                    .add(egui::DragValue::new(&mut t).range(0..=128).prefix("T "))
                                    .changed()
                                {
                                    params.t = t.max(0) as u32;
                                    if params.x * (params.t + 1) < 4 {
                                        params.x = 4;
                                    }
                                    dirty = true;
                                }
                            });
                        }
                        let mut removal = params.removal;
                        egui::ComboBox::from_label("Removal")
                            .selected_text(match removal {
                                RemovalPattern::None => "None",
                                RemovalPattern::PatternA => "Pattern A",
                                RemovalPattern::PatternB => "Pattern B",
                            })
                            .show_ui(ui, |ui| {
                                for (candidate, label) in [
                                    (RemovalPattern::None, "None"),
                                    (RemovalPattern::PatternA, "Pattern A"),
                                    (RemovalPattern::PatternB, "Pattern B"),
                                ] {
                                    if ui.selectable_value(&mut removal, candidate, label).clicked() {
                                        dirty = true;
                                    }
                                }
                            });
                        params.removal = removal;
                        let mut gem_size = params.spec.length_mm;
                        if slider(ui, &mut gem_size, 0.4..=10.0, "Gem size", " mm") {
                            let ratio = if params.spec.length_mm > 0.0 {
                                params.spec.depth_mm() / params.spec.length_mm
                            } else {
                                0.62
                            };
                            if let Ok(spec) =
                                lamynus_core::gem::GemSpec::round(gem_size, (gem_size * ratio).max(0.1))
                            {
                                params.spec = spec;
                                params.min_size_mm = params.min_size_mm.min(gem_size);
                                dirty = true;
                            }
                        }
                        let min_upper = params.spec.length_mm.max(0.2);
                        params.min_size_mm = params.min_size_mm.min(min_upper);
                        dirty |= slider(
                            ui,
                            &mut params.min_size_mm,
                            0.1..=min_upper,
                            "Minimum size",
                            " mm",
                        );
                        let mut amount = params.relax_amount as i32;
                        if ui
                            .add(egui::Slider::new(&mut amount, 0..=64).text("Relax amount"))
                            .changed()
                        {
                            params.relax_amount = amount.max(0) as u32;
                            dirty = true;
                        }
                        dirty |= slider(
                            ui,
                            &mut params.relax_strength,
                            0.0..=1.0,
                            "Relax strength",
                            "",
                        );
                    }
                    PaveKind::Spring(params) => {
                        dirty |= slider(ui, &mut params.spacing_mm, 0.2..=10.0, "Spacing", " mm");
                        dirty |= slider(
                            ui,
                            &mut params.min_spacing_mm,
                            0.0..=2.0,
                            "Minimum spacing",
                            " mm",
                        );
                        let mut iterations = params.iterations as i32;
                        if ui
                            .add(egui::Slider::new(&mut iterations, 0..=64).text("Iterations"))
                            .changed()
                        {
                            params.iterations = iterations as u32;
                            dirty = true;
                        }
                        dirty |= slider(ui, &mut params.strength, 0.0..=1.0, "Strength", "");
                        dirty |= slider(ui, &mut params.resize, 0.5..=2.0, "Resize", "×");
                    }
                }
                ui.separator();
                ui.add(egui::Label::new(session.summary()).wrap());
                ui.horizontal(|ui| {
                    apply = ui.add_enabled((session.preview_count() > 0 || !session.spring_removed.is_empty()) && !session.surface_pick && !session.bottom_pick && !session.gem_pick
                        && !session.start_point_pick && session.start_inputs.is_none(),
                        super::theme::primary_button("Apply")).clicked();
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                    if session.edit.is_some() && ui.button("Refresh").clicked() {
                        refresh = true;
                    }
                    if session.tool == PaveTool::Springs
                        && ui
                            .add_enabled(session.spring_can_undo(), egui::Button::new("Undo Last"))
                            .clicked()
                    {
                        spring_undo_last = true;
                    }
                    if ui.button("Reset").clicked() {
                        match crate::session::gem_pave::reset_session(&session, &limits) {
                            Ok(reset) => { session = reset; dirty = true; }
                            Err(error) => reset_error = Some(error),
                        }
                    }
                });
            });
        if let Some(error) = reset_error {
            self.status.error(&error.to_string());
            return;
        }
        if pick_surface {
            if let Err(error) = self.controller.gem_pave_request_surface() {
                self.status.error(&error.to_string());
            }
            return;
        }
        if back {
            self.controller.cancel_pave_start();
            return;
        }
        if finish_inputs {
            if let Err(error) = self.controller.pave_finish_inputs() { self.status.error(&error.to_string()); }
            return;
        }
        if let Some(mode) = start_mode_pick {
            if mode != PaveStart::BaseDirection {
                if let Err(error) = self.controller.pave_request_inputs(mode) { self.status.error(&error.to_string()); }
                return;
            }
            pick_start_point = true;
        }
        if pick_start_point {
            if let Err(error) = self.controller.gem_pave_request_start_point() {
                self.status.error(&error.to_string());
            } else {
                self.status.info("Click on the surface to set the pavé start point");
            }
            return;
        }
        if pick_bottom {
            if let Err(error) = self.controller.gem_pave_request_bottom() { self.status.error(&error.to_string()); }
            return;
        }
        if pick_gems {
            if let Err(error) = self.controller.gem_springs_request_gems() { self.status.error(&error.to_string()); }
            return;
        }
        if finish_gems {
            if let Err(error) = self.controller.gem_springs_finish_gems() { self.status.error(&error.to_string()); }
            return;
        }
        if spring_undo_last {
            match self.controller.gem_springs_undo_last() {
                Ok(()) => {
                    self.status.info("Undid last Gem Springs edit");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
            return;
        }
        if cancel {
            self.controller.gem_pave_cancel();
            self.status.info("Pavé builder canceled");
            return;
        }
        session.style_name = style_name;
        if apply_style {
            match self.controller.gem_pave_apply_style(&session.style_name) {
                Ok(()) => {
                    self.status.info("Pavé style applied");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
            return;
        }
        if save_style {
            match self.controller.gem_pave_save_style(&session.style_name) {
                Ok(()) => {
                    self.status.info("Pavé style saved");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
            return;
        }
        if refresh {
            match self.controller.gem_pave_refresh() {
                Ok(()) => {
                    self.status.info("Pavé stations refreshed");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
            return;
        }
        if dirty && let Err(error) = self.controller.gem_pave_set(session.clone()) {
            self.status.error(&error.to_string());
            return;
        }
        if apply {
            let event_sequence = self.controller.events().last().map_or(0, |event| event.sequence);
            if let Err(error) = self.controller.gem_pave_set(session) {
                self.status.error(&error.to_string());
                return;
            }
            match self.controller.gem_pave_apply() {
                Ok(()) => {
                    if let Some(warning) = self.controller.events().events().iter().rev()
                        .find(|event| event.sequence > event_sequence && event.kind == crate::command_events::EventKind::Warn)
                        .map(|event| event.detail.clone()) {
                        self.status.warning(&warning);
                    } else { self.status.info("Pavé layout committed"); }
                    self.controller.gem_pave_cancel();
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
        }
    }
}

fn slider(
    ui: &mut egui::Ui,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    label: &str,
    suffix: &str,
) -> bool {
    ui.add(egui::Slider::new(value, range).text(label).suffix(suffix))
        .changed()
}

fn manual_pave_tile_picker(ui: &mut egui::Ui) -> usize {
    let key = egui::Id::new("manual-pave-param-tile");
    let mut selected = ui.ctx().data(|data| data.get_temp::<usize>(key)).unwrap_or(2).min(2);
    let labels = ["Angle", "Min Space", "Spacing"];
    ui.horizontal(|ui| {
        for (index, label) in labels.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(78., 54.), egui::Sense::click());
            if response.clicked() {
                selected = index;
            }
            if ui.is_rect_visible(rect) {
                let state = ui.style().interact_selectable(&response, selected == index);
                let border = if selected == index {
                    egui::Stroke::new(1.5, super::theme::ACCENT)
                } else {
                    state.bg_stroke
                };
                let p = ui.painter().with_clip_rect(rect);
                p.rect(rect, state.corner_radius, state.bg_fill, border, egui::StrokeKind::Inside);
                let c = rect.center_top() + egui::vec2(0., 20.);
                let ink = egui::Stroke::new(1.1, super::theme::INK);
                let mark = egui::Stroke::new(1.6, super::theme::TITLE);
                match index {
                    0 => {
                        p.circle_stroke(c, 10., ink);
                        p.line_segment([c - egui::vec2(14., 0.), c + egui::vec2(14., 0.)], ink);
                        p.line_segment([c, c + egui::vec2(10., -10.)], mark);
                    }
                    1 => {
                        p.circle_stroke(c - egui::vec2(11., 0.), 7., ink);
                        p.circle_stroke(c + egui::vec2(11., 0.), 7., ink);
                        p.line_segment([c - egui::vec2(4., 0.), c + egui::vec2(4., 0.)], mark);
                    }
                    _ => {
                        p.circle_stroke(c - egui::vec2(14., 0.), 7., ink);
                        p.circle_stroke(c + egui::vec2(14., 0.), 7., ink);
                        p.line_segment([c - egui::vec2(7., 0.), c + egui::vec2(7., 0.)], mark);
                    }
                }
                p.text(
                    rect.center_bottom() - egui::vec2(0., 7.),
                    egui::Align2::CENTER_CENTER,
                    *label,
                    egui::TextStyle::Small.resolve(ui.style()),
                    super::theme::INK,
                );
            }
        }
    });
    ui.ctx().data_mut(|data| data.insert_temp(key, selected));
    selected
}

fn manual_stone_ui(
    ui: &mut egui::Ui,
    params: &mut lamynus_core::gem_pave::PaveParams,
    quantity: &mut Option<usize>,
    manual_sizes: &mut Vec<crate::session::gem_pave::ManualPaveSizeEntry>,
    start_point_pick: bool,
    has_surface: bool,
    pick_start_point: &mut bool,
) -> bool {
    let mut dirty = false;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                has_surface,
                egui::Button::selectable(start_point_pick, "Get Start Point"),
            )
            .clicked()
        {
            *pick_start_point = true;
        }
        if start_point_pick {
            ui.colored_label(super::theme::TITLE, "Click surface…");
        } else {
            ui.small(format!("UV ({:.2}, {:.2})", params.start_uv[0], params.start_uv[1]));
        }
    });
    let selected = manual_pave_tile_picker(ui);
    dirty |= match selected {
        0 => slider(ui, &mut params.angle_deg, -180.0..=180.0, "Angle", "°"),
        1 => slider(ui, &mut params.min_spacing_mm, 0.0..=2.0, "Min spacing", " mm"),
        _ => slider(ui, &mut params.spacing_mm, 0.2..=10.0, "Spacing", " mm"),
    };
    ui.separator();
    ui.horizontal(|ui| {
        ui.strong("Gem Sizes");
        let button = ui.button("Add Gems");
        #[cfg(any(test, feature = "test-fixtures"))]
        ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("pave-add-gems-hit"), button.rect));
        super::theme::menu(&button)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                use lamynus_core::gem::{GemCut, GemShape};
                let Some(asset) = crate::session::gem::gem_library().asset(GemShape::Round, GemCut::Diamond) else { return; };
                ui.set_width(224.0);
                super::theme::readable_tool_style(ui);
                let id = ui.id().with("manual-pave-size-page");
                let mut page = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(1);
                ui.horizontal(|ui| {
                    ui.strong("Gem Loader · Round");
                    for tab in 1..=asset.size_page_count() {
                        ui.selectable_value(&mut page, tab, tab.to_string());
                    }
                    if ui.button("×").on_hover_text("Close Gem Loader").clicked() { ui.close(); }
                });
                ui.data_mut(|d| d.insert_temp(id, page));
                let selected = manual_sizes.last().and_then(|entry| asset.sizes.iter()
                    .find(|size| (size.length_mm - entry.size_mm).abs() < 1.0e-8));
                let dims = selected.map_or([0.; 3], |s| [s.length_mm, s.width_mm, s.depth_mm]);
                let (pick, _) = super::gem::catalog_size_dial(ui, asset, page, false, dims,
                    selected.and_then(|size| asset.spec_for(size).ok()), false, "Diamond");
                if let Some(index) = pick {
                    let size_mm = asset.sizes[index].length_mm;
                    if manual_sizes.len() == 1 && manual_sizes[0].quantity.is_none() && quantity.is_none() {
                        manual_sizes.clear();
                    }
                    let insert = manual_sizes.iter().position(|entry| entry.quantity.is_none()).unwrap_or(manual_sizes.len());
                    manual_sizes.insert(insert, crate::session::gem_pave::ManualPaveSizeEntry { size_mm, quantity: Some(1) });
                    if manual_sizes.iter().all(|e| e.quantity.is_some()) {
                        *quantity = Some(manual_sizes.iter().filter_map(|e| e.quantity).sum());
                    }
                    dirty = true;
                }
            });
    });
    let mut remove_idx = None;
    let total_entries = manual_sizes.len();
    let mut quantities_changed = false;
    for (idx, entry) in manual_sizes.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.small(format!("#{}", idx + 1));
            if ui
                .add(
                    egui::DragValue::new(&mut entry.size_mm)
                        .speed(0.05)
                        .range(0.4..=10.0)
                        .suffix(" mm"),
                )
                .changed()
            {
                if idx == 0 {
                    params.base_size_mm = entry.size_mm;
                }
                dirty = true;
            }
            let mut qty = entry.quantity.unwrap_or(0);
            if ui
                .add(
                    egui::DragValue::new(&mut qty)
                        .speed(1.0)
                        .range(0..=512)
                        .prefix("Qty "),
                )
                .on_hover_text("0 = fill remaining room")
                .changed()
            {
                entry.quantity = (qty > 0).then_some(qty);
                quantities_changed = true;
                dirty = true;
            }
            if total_entries > 1 && ui.small_button("×").clicked() {
                remove_idx = Some(idx);
            }
        });
    }
    if let Some(idx) = remove_idx {
        manual_sizes.remove(idx);
        quantities_changed = true;
        dirty = true;
    }
    if quantities_changed {
        *quantity = manual_sizes.iter().map(|entry| entry.quantity).sum();
    }
    ui.horizontal(|ui| {
        let mut count = quantity.unwrap_or(0);
        if ui
            .add(
                egui::DragValue::new(&mut count)
                    .speed(1.0)
                    .range(0..=1024)
                    .prefix("Exact count "),
            )
            .changed()
        {
            *quantity = (count > 0).then_some(count);
            dirty = true;
        }
        dirty |= ui.checkbox(&mut params.flip, "Flip").changed();
    });
    let mut pattern = params.pattern;
    egui::ComboBox::from_label("Pattern")
        .selected_text(pattern.label())
        .show_ui(ui, |ui| {
            for candidate in [
                PavePattern::Hex,
                PavePattern::Square,
                PavePattern::Tri,
                PavePattern::HexPent,
                PavePattern::AllDirections,
                PavePattern::HexReverse,
            ] {
                if ui
                    .selectable_value(&mut pattern, candidate, candidate.label())
                    .clicked()
                {
                    dirty = true;
                }
            }
        });
    params.pattern = pattern;
    dirty
}

fn stone_ui(
    ui: &mut egui::Ui,
    params: &mut lamynus_core::gem_pave::PaveParams,
    tool: PaveTool,
    quantity: &mut Option<usize>,
    start_mode_pick: &mut Option<PaveStart>,
) -> bool {
    let mut dirty = false;
    if tool == PaveTool::Manual {
        let mut count = quantity.unwrap_or(0);
        if ui
            .add(
                egui::DragValue::new(&mut count)
                    .speed(1.0)
                    .range(0..=1024)
                    .prefix("Exact count "),
            )
            .changed()
        {
            *quantity = (count > 0).then_some(count);
            dirty = true;
        }
    }
    let mut pattern = params.pattern;
    egui::ComboBox::from_label("Pattern")
        .selected_text(pattern.label())
        .show_ui(ui, |ui| {
            for candidate in [
                PavePattern::Hex,
                PavePattern::Square,
                PavePattern::Tri,
                PavePattern::HexPent,
                PavePattern::AllDirections,
                PavePattern::HexReverse,
            ] {
                if ui
                    .selectable_value(&mut pattern, candidate, candidate.label())
                    .clicked()
                {
                    dirty = true;
                }
            }
        });
    params.pattern = pattern;
    let mut start = params.start;
    egui::ComboBox::from_label("Start")
        .selected_text(match start {
            PaveStart::BaseDirection => "Base Direction",
            PaveStart::Curve => "Curve",
            PaveStart::Edges => "Edges",
            PaveStart::SeedGems => "Seed Gems",
        })
        .show_ui(ui, |ui| {
            for candidate in [
                PaveStart::BaseDirection,
                PaveStart::Curve,
                PaveStart::Edges,
                PaveStart::SeedGems,
            ] {
                let label = match candidate {
                    PaveStart::BaseDirection => "Base Direction",
                    PaveStart::Curve => "Curve",
                    PaveStart::Edges => "Edges",
                    PaveStart::SeedGems => "Seed Gems",
                };
                if ui.selectable_value(&mut start, candidate, label).clicked() {
                    *start_mode_pick = Some(candidate);
                    dirty = true;
                }
            }
        });
    params.start = start;
    dirty |= slider(ui, &mut params.spacing_mm, 0.2..=10.0, "Spacing", " mm");
    dirty |= slider(
        ui,
        &mut params.min_spacing_mm,
        0.0..=2.0,
        "Minimum spacing",
        " mm",
    );
    dirty |= slider(ui, &mut params.base_size_mm, 0.3..=10.0, "Base size", " mm");
    dirty |= slider(ui, &mut params.min_size_mm, 0.2..=5.0, "Min size", " mm");
    dirty |= slider(ui, &mut params.max_size_mm, 0.3..=15.0, "Max size", " mm");
    dirty |= slider(ui, &mut params.angle_deg, -180.0..=180.0, "Angle", "°");
    dirty |= ui.checkbox(&mut params.flip, "Flip").changed();
    dirty |= slider(ui, &mut params.margin_mm, 0.0..=5.0, "Margin", " mm");
    dirty |= slider(ui, &mut params.border_mm, 0.0..=5.0, "Border", " mm");
    dirty |= slider(ui, &mut params.taper, 0.0..=1.0, "Taper", "");
    dirty |= slider(ui, &mut params.equalize, 0.0..=1.0, "Equalize", "");
    dirty |= slider(ui, &mut params.perturb, 0.0..=1.0, "Perturb", "");
    dirty |= slider(
        ui,
        &mut params.relax_strength,
        0.0..=1.0,
        "Relax strength",
        "",
    );
    let mut iterations = params.relax_iterations as i32;
    if ui
        .add(egui::Slider::new(&mut iterations, 0..=32).text("Relax iterations"))
        .changed()
    {
        params.relax_iterations = iterations as u32;
        dirty = true;
    }
    let mut pre = params.pre;
    egui::ComboBox::from_label("Pre-sizing")
        .selected_text(correction_label(pre))
        .show_ui(ui, |ui| {
            for candidate in [
                PaveCorrection::Normal,
                PaveCorrection::Basic,
                PaveCorrection::Grow,
                PaveCorrection::Shrink,
            ] {
                if ui
                    .selectable_value(&mut pre, candidate, correction_label(candidate))
                    .clicked()
                {
                    dirty = true;
                }
            }
        });
    params.pre = pre;
    let mut post = params.post;
    egui::ComboBox::from_label("Post-sizing")
        .selected_text(correction_label(post))
        .show_ui(ui, |ui| {
            for candidate in [
                PaveCorrection::Normal,
                PaveCorrection::Basic,
                PaveCorrection::Grow,
                PaveCorrection::Shrink,
            ] {
                if ui
                    .selectable_value(&mut post, candidate, correction_label(candidate))
                    .clicked()
                {
                    dirty = true;
                }
            }
        });
    params.post = post;
    dirty
}

fn correction_label(value: PaveCorrection) -> &'static str {
    match value {
        PaveCorrection::Normal => "Normal",
        PaveCorrection::Basic => "Basic",
        PaveCorrection::Grow => "Grow",
        PaveCorrection::Shrink => "Shrink",
    }
}
