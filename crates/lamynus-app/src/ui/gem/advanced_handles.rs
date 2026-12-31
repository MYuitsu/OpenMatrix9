// SPDX-License-Identifier: LGPL-2.1-or-later
//! Viewport controls for Gem on Curve Advanced, Count and List, manual pp. 182–194.
use super::{Camera, GemPlacementTool, GemPlacementSession, Viewport, egui};
use lamynus_core::{gem::girdle_outline, gem_placement::{CurvePlacement, GemStation}, geometry::Point3, settings::cross};
use lamynus_scene::{camera::{CPlane, Projection}, workspace::ViewId};

fn offset(p: Point3, v: Point3, d: f64) -> Point3 {
    std::array::from_fn(|i| p[i] + v[i] * d)
}

fn component(p: Point3, origin: Point3, axis: Point3) -> f64 {
    (0..3).map(|i| (p[i] - origin[i]) * axis[i]).sum()
}

struct Handles<'a> {
    ui: &'a mut egui::Ui,
    camera: &'a Camera,
    view: ViewId,
    viewport: Viewport,
    rect: egui::Rect,
    option: Option<String>,
}

impl Handles<'_> {
    fn screen(&self, p: Point3) -> Option<egui::Pos2> {
        let q = self.camera.project(p, self.viewport).ok()??;
        Some(egui::pos2(q.screen[0] as f32, q.screen[1] as f32))
    }

    // The control is lifted 40 display units away from its attachment on the stone.
    // Keeping the lift in model space preserves foreshortening in side and perspective views.
    fn tip(&self, anchor: Point3, lift: Point3) -> Option<Point3> {
        let span = match self.camera.projection {
            Projection::Orthographic { vertical_span_mm } => vertical_span_mm,
            Projection::Perspective { vertical_fov_rad } =>
                2.0 * self.camera.project(anchor, self.viewport).ok()??.depth * (vertical_fov_rad * 0.5).tan(),
        };
        Some(offset(anchor, lift, 40.0 * span / self.viewport.size[1]))
    }

    fn ray(&self, p: egui::Pos2) -> Option<lamynus_scene::camera::Ray> {
        self.camera.ray([p.x.into(), p.y.into()], self.viewport).ok()
    }

    fn response(&mut self, key: &'static str, center: egui::Pos2, angular: bool, pick: bool) -> egui::Response {
        let size = if angular { 20. } else { 10. };
        let rect = egui::Rect::from_center_size(center, egui::Vec2::splat(size));
        let id = self.ui.id().with(("advanced-gem-control", self.view as u8, key));
        let response = self.ui.interact(rect, id, if pick { egui::Sense::drag() } else { egui::Sense::hover() })
            .on_hover_text(key);
        #[cfg(any(test, feature = "test-fixtures"))]
        self.ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new((
            if angular { "gem-count-angle-rect" } else { "gem-count-linear-rect" }, self.view as u8, key,
        )), rect));
        response
    }

    fn value(&mut self, key: &'static str, value: f64, angular: bool) {
        let shift = self.ui.input(|i| i.modifiers.shift);
        let step = match (angular, shift) { (true, true) => 5., (false, true) => 0.2, _ => 0.1 };
        // Screen coordinates arrive as f32. A drag to a tick can land a few microns below it.
        let ticks = value / step;
        let snapped = if (ticks - ticks.round()).abs() < 1e-4 { ticks.round() } else { ticks.trunc() } * step;
        let snapped = if matches!(key, "Size" | "EndSize") { snapped.max(0.1) }
            else if key == "Spacing" { snapped.max(0.) } else { snapped };
        self.option = Some(format!("{key}={snapped:.3}"));
    }

    fn linear(&mut self, key: &'static str, anchor: Point3, axis: Point3, lift: Point3,
        value: f64, scale: f64, color: egui::Color32) {
        let Some(tip) = self.tip(anchor, lift) else { return };
        let (Some(root), Some(p)) = (self.screen(anchor), self.screen(tip)) else { return };
        if !self.rect.contains(p) { return; }
        let Some(ray) = self.ray(p) else { return };
        let pick = component(ray.direction, [0.;3], axis).abs() <= 0.9;
        let response = self.response(key, p, false, pick);
        let painter = self.ui.painter().with_clip_rect(self.rect);
        let ink = egui::Stroke::new(1., egui::Color32::BLACK);
        painter.line_segment([root, p], egui::Stroke::new(1., color));
        if matches!(key, "Size" | "EndSize" | "Spacing") {
            let direction = self.screen(offset(tip, axis, 1.)).map_or(egui::Vec2::X, |q| (q - p).normalized());
            let normal = egui::vec2(-direction.y, direction.x);
            painter.add(egui::Shape::convex_polygon(vec![p + direction * 5., p - direction * 4. + normal * 4.,
                p - direction * 4. - normal * 4.], color, ink));
        } else {
            let marker = egui::Rect::from_center_size(p, egui::Vec2::splat(9.));
            painter.rect_filled(marker, 1., color);
            painter.rect_stroke(marker, 1., ink, egui::StrokeKind::Inside);
        }
        let id = response.id.with("linear-baseline");
        if response.drag_started() && let Some(start) = self.ui.input(|i| i.pointer.press_origin())
            && let Some(ray) = self.ray(start) {
            let across = if component(ray.direction, [0.;3], lift).abs() >= 0.5 {
                cross(lift, axis)
            } else { lift };
            let plane = CPlane { origin: tip, x: axis, y: across, revision: 1 };
            if let Ok(Some(hit)) = ray.intersect_plane(plane) {
                self.ui.data_mut(|d| d.insert_temp(id, (plane, hit, value)));
            }
        }
        if response.dragged() && let Some(p) = response.interact_pointer_pos()
            && let Some((plane, start, initial)) = self.ui.data(|d| d.get_temp::<(CPlane, Point3, f64)>(id))
            && let Some(ray) = self.ray(p) && let Ok(Some(hit)) = ray.intersect_plane(plane) {
            self.value(key, initial + scale * component(hit, start, plane.x), false);
        }
        if response.drag_stopped() { self.ui.data_mut(|d| d.remove::<(CPlane, Point3, f64)>(id)); }
    }

    fn angle(&mut self, key: &'static str, center: Point3, radial: Point3, normal: Point3, radius: f64, value: f64) {
        let anchor = offset(center, radial, radius);
        let Some(tip) = self.tip(anchor, radial) else { return };
        let (Some(root), Some(p)) = (self.screen(anchor), self.screen(tip)) else { return };
        if !self.rect.contains(p) { return; }
        let tangent = cross(normal, radial);
        let plane = CPlane { origin: center, x: radial, y: tangent, revision: 1 };
        let ray = self.ray(p);
        let pick = ray.is_some_and(|r| component(r.direction, [0.; 3], normal).abs() > 1e-6)
            && self.screen(center).is_some_and(|c| c.distance(p) > 8.);
        let response = self.response(key, p, true, pick);
        let painter = self.ui.painter().with_clip_rect(self.rect);
        let ink = egui::Stroke::new(1.25, egui::Color32::WHITE);
        painter.line_segment([root, p], ink);
        let ring_radius = component(tip, center, radial);
        let arc: Vec<_> = (-8..=8).filter_map(|i| {
            let (s, c) = (i as f64 * 0.035).sin_cos();
            self.screen(offset(offset(center, radial, c * ring_radius), tangent, s * ring_radius))
        }).collect();
        painter.add(egui::Shape::line(arc, ink));
        painter.circle_filled(p, 4.5, egui::Color32::WHITE);
        painter.circle_stroke(p, 5.5, egui::Stroke::new(1., egui::Color32::BLACK));
        if !pick && !response.dragged() { return; }
        let id = response.id.with("angular-baseline");
        let polar = |plane: CPlane, hit| component(hit, plane.origin, plane.y)
            .atan2(component(hit, plane.origin, plane.x));
        if response.drag_started() && let Some(start) = self.ui.input(|i| i.pointer.press_origin())
            && let Some(ray) = self.ray(start) && let Ok(Some(hit)) = ray.intersect_plane(plane) {
            self.ui.data_mut(|d| d.insert_temp(id, (plane, polar(plane, hit), value)));
        }
        if response.dragged() && let Some(p) = response.interact_pointer_pos()
            && let Some((plane, start, initial)) = self.ui.data(|d| d.get_temp::<(CPlane, f64, f64)>(id))
            && let Some(ray) = self.ray(p) && let Ok(Some(hit)) = ray.intersect_plane(plane) {
            let next = initial + (polar(plane, hit) - start).to_degrees();
            self.value(key, (next + 180.).rem_euclid(360.) - 180., true);
        }
        if response.drag_stopped() { self.ui.data_mut(|d| d.remove::<(CPlane, f64, f64)>(id)); }
    }

    fn station(&mut self, station: &GemStation, end: bool, count: usize, session: &GemPlacementSession) {
        let m = station.transform.0;
        let axis = |n: usize| [m[0][n], m[1][n], m[2][n]];
        let (east, north, up) = (axis(0), axis(1), axis(2));
        let south = north.map(|n| -n);
        let Ok(outline) = girdle_outline(&station.spec) else { return };
        let [right, top, bottom] = outline.iter().fold([0.0_f64; 3], |[r, t, b], p| {
            [r.max(p[0]), t.max(p[1]), b.min(p[1])]
        });
        let center = station.point;
        let east_edge = offset(center, east, right);
        // The last visible station can precede the requested end on a short rail.
        let requested = match session.tool {
            GemPlacementTool::CountOnCurve => session.count.unwrap_or(count),
            GemPlacementTool::ListOnCurve => session.list_specs.len(),
            _ => count,
        };
        let gain = if end && requested > count { (requested - 1) as f64 / (count - 1) as f64 } else { 1. };
        if let Some(value) = if end { session.count_end_y } else { Some(session.count_start_y) } {
            self.linear(if end { "EndYOffset" } else { "YOffset" }, offset(center, north, top),
                north, up, value, gain, egui::Color32::YELLOW);
        }
        if let Some(value) = if end { session.count_end_z } else { Some(session.params.z_offset_mm) } {
            self.linear(if end { "EndZOffset" } else { "ZOffset" }, offset(center, north, bottom),
                up, south, value, gain, egui::Color32::from_rgb(255, 100, 100));
        }
        if !end {
            if count > 1 {
                let gap = if session.tool == GemPlacementTool::OnCurveAdvanced { session.curve_row.gap } else { session.gap_mm };
                self.linear("Spacing", offset(east_edge, east, gap), east, south,
                    gap, 1., egui::Color32::from_rgb(200, 140, 255));
            }
            self.angle("Tilt", center, up, east, station.spec.crown_height_mm + station.spec.girdle_mm * 0.5,
                session.count_tilt_deg);
            self.angle("Roll", center, north, up, top, session.params.rotation_deg);
        }
        // The broad Roll hit area can cover the diameter arrow when zoomed out.
        if session.tool != GemPlacementTool::ListOnCurve
            && let Some(spec) = if end { session.end_spec.as_ref() } else { Some(&session.spec) }
        {
            self.linear(if end { "EndSize" } else { "Size" }, east_edge, east, north, spec.length_mm, 2. * gain,
                egui::Color32::from_rgb(80, 165, 255));
        }
    }
}

pub(super) fn draw(ui: &mut egui::Ui, view: ViewId, camera: &Camera, viewport: Viewport, rect: egui::Rect,
    session: &GemPlacementSession, plan: &CurvePlacement) -> Option<String> {
    let mut handles = Handles { ui, camera, view, viewport, rect, option: None };
    let count = plan.stations.len();
    handles.station(plan.stations.first()?, false, count, session);
    if count > 1 {
        let index = if session.tool == GemPlacementTool::OnCurveAdvanced && session.curve_row.mirror { (count - 1) / 2 } else { count - 1 };
        handles.station(&plan.stations[index], true, count, session);
    }
    handles.option
}
