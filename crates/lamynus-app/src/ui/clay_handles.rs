// SPDX-License-Identifier: LGPL-2.1-or-later
//! Viewport control handles of the TSClay primitives (Matrix 9 Clayoo, M9 addendum): red
//! arrows drag the sizes, the yellow disc drags the position on the construction plane, and a
//! double-click on a handle puts its option on the command line to type an exact value. The
//! handles edit the same panel values the BUILDERS panel shows, so the two never disagree.
use super::MatrixApp;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use lamynus_addons::settings::{Kind, SettingValue};
use lamynus_scene::camera::Viewport;

/// One size handle: the setting it edits, where its arrow starts (mm) and which way it
/// points, and how many millimetres of value one millimetre of drag makes.
#[derive(Debug, Clone, PartialEq)]
pub struct ClayHandle {
    pub key: String,
    pub anchor: [f64; 3],
    pub dir: [f64; 3],
    pub factor: f64,
}

/// What a press on the handles grabbed.
#[derive(Debug, Clone, PartialEq)]
pub enum ClayGrab {
    Size(String),
    Position,
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

impl MatrixApp {
    /// The open TSClay primitive's frame (origin `at` in mm, CPlane axes) and its handles.
    pub fn clay_primitive_handles(&self) -> Option<([f64; 3], [[f64; 3]; 3], Vec<ClayHandle>)> {
        let b = self.controller.addon_builder()?;
        let session = self.controller.addon_session()?;
        if session.code != b.code {
            return None;
        }
        // TSClayHub runs the primitive picked in its Tool row with the same settings.
        let code = if b.code == "TSClayHub" {
            match b.values.get("hub_tool") {
                Some(SettingValue::Str(tool)) => match tool.as_str() {
                    "box" => "TSClayBox",
                    "plane" => "TSClayPlane",
                    "sphere" => "TSClaySphere",
                    "cylinder" => "TSClayCylinder",
                    "cone" => "TSClayCone",
                    "torus" => "TSClayTorus",
                    _ => return None,
                },
                _ => return None,
            }
        } else {
            b.code.as_str()
        };
        let prefix = match code {
            "TSClayBox" => "cbx",
            "TSClayPlane" => "cpl",
            "TSClaySphere" => "csp",
            "TSClayCylinder" => "ccy",
            "TSClayCone" => "ccn",
            "TSClayTorus" => "cto",
            _ => return None,
        };
        let plane = self.controller.input_plane();
        let k = self.controller.document().page_unit.factor();
        let at = session
            .reply
            .state
            .get("at")
            .and_then(|v| serde_json::from_value::<[f64; 3]>(v.clone()).ok())
            .unwrap_or(mul(plane.origin, k));
        let x = plane.x;
        let z = [
            plane.x[1] * plane.y[2] - plane.x[2] * plane.y[1],
            plane.x[2] * plane.y[0] - plane.x[0] * plane.y[2],
            plane.x[0] * plane.y[1] - plane.x[1] * plane.y[0],
        ];
        let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
        let value = |name: &str| -> Option<f64> {
            match b.values.get(&format!("{prefix}_{name}"))? {
                SettingValue::Float(v) => Some(*v),
                SettingValue::Int(v) => Some(*v as f64),
                _ => None,
            }
        };
        let h = |name: &str, anchor: [f64; 3], dir: [f64; 3], factor: f64| ClayHandle {
            key: format!("{prefix}_{name}"),
            anchor,
            dir,
            factor,
        };
        let p = |u: f64, v: f64, w: f64| add(at, add(mul(x, u), add(mul(y, v), mul(z, w))));
        let mut out = Vec::new();
        match prefix {
            "cbx" => {
                let (sx, sy, sz) = (value("size_x")?, value("size_y")?, value("size_z")?);
                out.push(h("size_x", p(sx / 2.0, 0.0, sz / 2.0), x, 2.0));
                out.push(h("size_y", p(0.0, sy / 2.0, sz / 2.0), y, 2.0));
                out.push(h("size_z", p(0.0, 0.0, sz), z, 1.0));
            }
            "cpl" => {
                let (sx, sy) = (value("size_x")?, value("size_y")?);
                out.push(h("size_x", p(sx / 2.0, 0.0, 0.0), x, 2.0));
                out.push(h("size_y", p(0.0, sy / 2.0, 0.0), y, 2.0));
            }
            "csp" => {
                let r = value("radius")?;
                out.push(h("radius", p(r, 0.0, 0.0), x, 1.0));
            }
            "ccy" | "ccn" => {
                let (r, ht) = (value("radius")?, value("height")?);
                out.push(h("radius", p(r, 0.0, 0.0), x, 1.0));
                out.push(h("height", p(0.0, 0.0, ht), z, 1.0));
                if prefix == "ccn" && let Some(top) = value("top_radius").filter(|t| *t > 0.0) {
                    out.push(h("top_radius", p(top, 0.0, ht), x, 1.0));
                }
            }
            _ => {
                let (big, small) = (value("radius")?, value("tube_radius")?);
                out.push(h("radius", p(big, 0.0, 0.0), x, 1.0));
                out.push(h("tube_radius", p(big + small, 0.0, 0.0), x, 1.0));
            }
        }
        // Only handles the panel shows (a hidden or missing setting has no handle).
        out.retain(|handle| b.specs.iter().any(|s| s.key == handle.key));
        Some((at, [x, y, z], out))
    }

    /// Draws the handles over one view and runs their drags. Returns true while a handle
    /// owns the pointer, so the view does not also start a selection band or take a click.
    pub(super) fn clay_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        response: &egui::Response,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: Rect,
    ) -> bool {
        let Some((at, axes, handles)) = self.clay_primitive_handles() else {
            self.clay_grab = None;
            return false;
        };
        let k = self.controller.document().page_unit.factor();
        let to_screen = |mm: [f64; 3]| -> Option<Pos2> {
            let p = view.camera.project(mul(mm, 1.0 / k), viewport).ok()??;
            Some(Pos2::new(p.screen[0] as f32, p.screen[1] as f32))
        };
        let Some(centre) = to_screen(at) else { return false };
        // Pixels per millimetre along a direction, at a point.
        let pixels = |from: [f64; 3], dir: [f64; 3]| -> Option<Vec2> {
            let a = to_screen(from)?;
            let b = to_screen(add(from, dir))?;
            Some(b - a)
        };
        const ARROW: f32 = 42.0;
        let mut arrows = Vec::new();
        for handle in &handles {
            let (Some(base), Some(step)) = (to_screen(handle.anchor), pixels(handle.anchor, handle.dir)) else { continue };
            // An axis pointing at the camera has no arrow to grab in this view.
            if step.length() < 1e-3 {
                continue;
            }
            let tip = base + step.normalized() * ARROW;
            arrows.push((handle.clone(), base, tip, step));
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let near_segment = |p: Pos2, a: Pos2, b: Pos2| {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
            (a + ab * t).distance(p)
        };
        let hovered: Option<ClayGrab> = pointer.and_then(|p| {
            if p.distance(centre) <= 9.0 {
                return Some(ClayGrab::Position);
            }
            arrows
                .iter()
                .map(|(h, base, tip, _)| (h, near_segment(p, *base, *tip)))
                .filter(|(_, d)| *d <= 7.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(h, _)| ClayGrab::Size(h.key.clone()))
        });
        let press = ui.input(|i| i.pointer.press_origin());
        let pressed_on = press.and_then(|p| {
            if p.distance(centre) <= 9.0 {
                return Some(ClayGrab::Position);
            }
            arrows
                .iter()
                .map(|(h, base, tip, _)| (h, near_segment(p, *base, *tip)))
                .filter(|(_, d)| *d <= 7.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(h, _)| ClayGrab::Size(h.key.clone()))
        });
        if response.drag_started_by(egui::PointerButton::Primary) {
            self.clay_grab = pressed_on.clone();
        }
        // Double-click: type the exact value on the command line (Option=…).
        if response.double_clicked()
            && let Some(ClayGrab::Size(key)) = &hovered
            && let Some(option) = self.controller.addon_builder()
                .and_then(|b| b.specs.iter().find(|s| &s.key == key).map(|s| s.option.clone()))
        {
            self.transcript.set_draft(&format!("{option}="));
            self.focus_cmd = true;
        }
        let mut result: Option<lamynus_core::Result<()>> = None;
        match self.clay_grab.clone() {
            Some(ClayGrab::Size(key)) if response.dragged_by(egui::PointerButton::Primary) => {
                if let Some((handle, _, _, step)) = arrows.iter().find(|(h, ..)| h.key == key) {
                    let delta = ui.input(|i| i.pointer.delta());
                    let along = (delta.x * step.x + delta.y * step.y) as f64 / step.length_sq().max(1e-9) as f64;
                    if along.abs() > 0.0 {
                        result = Some(self.clay_handle_adjust(&key, along * handle.factor));
                    }
                }
            }
            Some(ClayGrab::Position) if response.dragged_by(egui::PointerButton::Primary) => {
                if let Some(pos) = response.interact_pointer_pos()
                    && let Ok(ray) = view.camera.ray([pos.x as f64, pos.y as f64], viewport)
                {
                    // The disc slides on the plane through its own centre.
                    let normal = axes[2];
                    let origin = mul(at, 1.0 / k);
                    let dn = ray.direction[0] * normal[0] + ray.direction[1] * normal[1] + ray.direction[2] * normal[2];
                    if dn.abs() > 1e-9 {
                        let t = ((origin[0] - ray.origin[0]) * normal[0] + (origin[1] - ray.origin[1]) * normal[1]
                            + (origin[2] - ray.origin[2]) * normal[2]) / dn;
                        let hit = add(ray.origin, mul(ray.direction, t));
                        if hit.iter().all(|v| v.is_finite()) {
                            result = Some(self.controller.session_point(hit));
                        }
                    }
                }
            }
            _ => {}
        }
        let owned = self.clay_grab.is_some();
        if response.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            self.clay_grab = None;
        }
        if let Some(result) = result {
            self.feedback(result);
        }
        // Paint: red arrows, the yellow disc, the value next to the active or hovered handle.
        let painter = ui.painter().with_clip_rect(rect);
        let active = self.clay_grab.clone().or(hovered);
        let values = self.controller.addon_builder().map(|b| b.values.clone()).unwrap_or_default();
        for (handle, base, tip, _) in &arrows {
            let lit = active == Some(ClayGrab::Size(handle.key.clone()));
            let colour = if lit { Color32::from_rgb(255, 120, 110) } else { Color32::from_rgb(225, 40, 40) };
            painter.line_segment([*base, *tip], Stroke::new(if lit { 3.0 } else { 2.2 }, colour));
            let unit = (*tip - *base).normalized();
            let side = Vec2::new(-unit.y, unit.x) * 5.5;
            painter.add(egui::Shape::convex_polygon(vec![*tip + unit * 4.0, *tip - unit * 9.0 + side, *tip - unit * 9.0 - side], colour, Stroke::NONE));
            painter.circle_filled(*base, 2.5, colour);
            if lit && let Some(SettingValue::Float(v)) = values.get(&handle.key) {
                painter.text(*tip + Vec2::new(8.0, -6.0), egui::Align2::LEFT_BOTTOM, format!("{v:.2}"),
                    egui::FontId::proportional(12.0), Color32::WHITE);
            }
        }
        let lit = active == Some(ClayGrab::Position);
        let disc = if lit { Color32::from_rgb(255, 236, 120) } else { Color32::from_rgb(250, 205, 30) };
        painter.circle_filled(centre, if lit { 8.0 } else { 7.0 }, disc);
        painter.circle_stroke(centre, 7.5, Stroke::new(1.2, Color32::from_rgb(120, 90, 0)));
        owned
    }

    /// Adds `delta` mm to a size, clamped to the setting's range.
    fn clay_handle_adjust(&mut self, key: &str, delta: f64) -> lamynus_core::Result<()> {
        let Some(b) = self.controller.addon_builder() else { return Ok(()) };
        let Some(spec) = b.specs.iter().find(|s| s.key == key) else { return Ok(()) };
        let current = match b.values.get(key) {
            Some(SettingValue::Float(v)) => *v,
            Some(SettingValue::Int(v)) => *v as f64,
            _ => return Ok(()),
        };
        let (min, max) = match &spec.kind {
            Kind::Float { min, max, .. } => (min.unwrap_or(0.0), max.unwrap_or(f64::MAX)),
            _ => (0.0, f64::MAX),
        };
        let next = (current + delta).clamp(min, max);
        if (next - current).abs() < 1e-12 {
            return Ok(());
        }
        self.controller.set_builder_value(key, SettingValue::Float(next))
    }
}

impl MatrixApp {
    /// The Hub picks cage points: they show as dots (on the surface with Points on Surface).
    fn clay_points_on_surface_active(&self) -> bool {
        self.clay_toolbar.open
            && self.clay_toolbar.hub_on
            && self.controller.addon_session().is_none()
            && self.controller.cage_pick_kind() == Some(lamynus_scene::scene::PickKind::Vertex)
    }

    /// Draws every cage point where it sits on the smooth surface (picked ones yellow),
    /// with a faint tie back to the cage point, as T-Splines' Points on Surface.
    pub(super) fn clay_points_on_surface_overlay(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: Rect,
    ) {
        if !self.clay_points_on_surface_active() || !self.controller.cage_preview_edges().is_empty() {
            return;
        }
        let painter = ui.painter().with_clip_rect(rect);
        let project = |p: [f64; 3]| {
            view.camera
                .project(p, viewport)
                .ok()
                .flatten()
                .map(|q| Pos2::new(q.screen[0] as f32, q.screen[1] as f32))
        };
        let picked: std::collections::BTreeSet<(lamynus_core::identity::ObjectId, u32)> = self
            .controller
            .subselection()
            .iter()
            .filter_map(|p| match p.subset {
                lamynus_scene::scene::Subelement::MeshVertex(v) => Some((p.root, v)),
                _ => None,
            })
            .collect();
        let tie = Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 200, 210, 70));
        let on_surface = self.clay_toolbar.points_on_surface;
        for (id, points) in self.controller.cage_hub_points(on_surface) {
            let Some(entity) = self.controller.document().entities.get(&id) else { continue };
            let lamynus_core::geometry::Geometry::Mesh(mesh) = &entity.geometry else { continue };
            for (v, surface) in points.iter().enumerate() {
                let Some(at) = project(*surface) else { continue };
                if on_surface
                    && let Some(cage) = mesh.vertices.get(v).and_then(|p| entity.placement.point(*p).ok()).and_then(project)
                {
                    painter.line_segment([cage, at], tie);
                }
                if picked.contains(&(id, v as u32)) {
                    painter.circle_filled(at, 4.5, Color32::from_rgb(255, 210, 40));
                } else {
                    painter.circle_filled(at, 3.2, Color32::from_rgb(235, 238, 242));
                    painter.circle_stroke(at, 3.2, Stroke::new(1.0, Color32::from_rgb(40, 44, 50)));
                }
            }
        }
    }

    /// A click near a surface point picks that cage point (Shift adds, Ctrl removes).
    /// Returns true when the click was taken.
    pub(super) fn clay_points_on_surface_click(
        &mut self,
        pos: Pos2,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        shift: bool,
        ctrl: bool,
    ) -> bool {
        if !self.clay_points_on_surface_active() {
            return false;
        }
        // Points within two pixels of each other overlap on screen: the one nearer the
        // camera wins, never a point on the far side of the cage.
        const SAME_SPOT: f32 = 2.0;
        let mut best: Option<(f32, f64, lamynus_core::identity::ObjectId, u32)> = None;
        for (id, points) in self.controller.cage_hub_points(self.clay_toolbar.points_on_surface) {
            for (v, surface) in points.iter().enumerate() {
                let Some(q) = view.camera.project(*surface, viewport).ok().flatten() else { continue };
                let d = Pos2::new(q.screen[0] as f32, q.screen[1] as f32).distance(pos);
                if d <= 9.0 && best.is_none_or(|(b, depth, _, _)| d < b - SAME_SPOT || ((d - b).abs() <= SAME_SPOT && q.depth < depth)) {
                    best = Some((d, q.depth, id, v as u32));
                }
            }
        }
        let Some((_, _, id, v)) = best else { return false };
        let subset = lamynus_scene::scene::Subelement::MeshVertex(v);
        if !shift && !ctrl {
            self.controller.clear_subselection();
        }
        let result = if ctrl {
            let present = self.controller.subselection().iter().any(|p| p.root == id && p.subset == subset);
            if present { self.controller.toggle_subobject(id, subset) } else { Ok(()) }
        } else {
            self.controller.select_subobject(id, subset)
        };
        self.feedback(result);
        true
    }
}
