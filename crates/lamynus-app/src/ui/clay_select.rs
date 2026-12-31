// SPDX-License-Identifier: LGPL-2.1-or-later
//! Region selection of TSClay cage parts from the Hub (T-Splines / Clayoo / Blender style):
//! a box (left to right: wholly inside; right to left: touching, as Rhino's window and
//! crossing), a lasso or a round brush. Points are always picked only when inside. The
//! selected cages are the ones edited; with none selected, the region picks the cages it
//! touches first, so a drag works straight away (one cage or several).
use super::MatrixApp;
use super::clay_toolbar::{CLAY_BRUSH_RADIUS, ClaySelectTool};
use crate::session::GripPick;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use lamynus_core::identity::ObjectId;
use lamynus_scene::scene::{PickKind, Subelement};

/// A region on screen.
pub(super) enum Region<'a> {
    Rect(Rect),
    Lasso(&'a [Pos2]),
    Brush(&'a [Pos2], f32),
}

fn cross(o: Pos2, a: Pos2, b: Pos2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// Do segments ab and cd cross?
fn segments_cross(a: Pos2, b: Pos2, c: Pos2, d: Pos2) -> bool {
    let (d1, d2) = (cross(c, d, a), cross(c, d, b));
    let (d3, d4) = (cross(a, b, c), cross(a, b, d));
    (d1 > 0.0) != (d2 > 0.0) && (d3 > 0.0) != (d4 > 0.0)
}

fn distance_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len = ab.length_sq();
    let t = if len <= f32::EPSILON { 0.0 } else { ((p - a).dot(ab) / len).clamp(0.0, 1.0) };
    p.distance(a + ab * t)
}

/// Is `p` inside the closed polygon?
pub(super) fn in_polygon(p: Pos2, poly: &[Pos2]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

impl Region<'_> {
    pub(super) fn contains(&self, p: Pos2) -> bool {
        match self {
            Region::Rect(r) => r.contains(p),
            Region::Lasso(poly) => in_polygon(p, poly),
            Region::Brush(path, radius) => {
                if path.len() == 1 {
                    return p.distance(path[0]) <= *radius;
                }
                path.windows(2).any(|w| distance_to_segment(p, w[0], w[1]) <= *radius)
            }
        }
    }

    /// Does the segment ab touch the region (an end inside, or it crosses the border)?
    pub(super) fn touches(&self, a: Pos2, b: Pos2) -> bool {
        if self.contains(a) || self.contains(b) {
            return true;
        }
        match self {
            Region::Rect(r) => {
                let c = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
                (0..4).any(|k| segments_cross(a, b, c[k], c[(k + 1) % 4]))
            }
            Region::Lasso(poly) => {
                let n = poly.len();
                n >= 3 && (0..n).any(|k| segments_cross(a, b, poly[k], poly[(k + 1) % n]))
            }
            Region::Brush(path, radius) => path.iter().any(|&q| distance_to_segment(q, a, b) <= *radius)
                || path.windows(2).any(|w| segments_cross(a, b, w[0], w[1])),
        }
    }

    /// A point of the region, to find a region drawn wholly inside one face.
    fn probe(&self) -> Option<Pos2> {
        match self {
            Region::Rect(r) => Some(r.center()),
            Region::Lasso(poly) => poly.first().copied(),
            Region::Brush(path, _) => path.first().copied(),
        }
    }
}

/// The parts of one cage (its points on screen and its faces) a region picks. `window`: an
/// edge or face is picked only when wholly inside; otherwise when touched. Points: inside.
pub(super) fn parts_in_region(
    screen: &[Option<Pos2>],
    faces: &[Vec<u32>],
    kind: PickKind,
    region: &Region,
    window: bool,
) -> Vec<Subelement> {
    let at = |v: u32| screen.get(v as usize).copied().flatten();
    let mut out = Vec::new();
    match kind {
        PickKind::Vertex => {
            let mut used = std::collections::BTreeSet::new();
            for face in faces {
                used.extend(face.iter().copied());
            }
            for v in used {
                if at(v).is_some_and(|p| region.contains(p)) {
                    out.push(Subelement::MeshVertex(v));
                }
            }
        }
        PickKind::Edge => {
            let mut edges = std::collections::BTreeSet::new();
            for face in faces {
                for k in 0..face.len() {
                    let (a, b) = (face[k], face[(k + 1) % face.len()]);
                    edges.insert((a.min(b), a.max(b)));
                }
            }
            for (a, b) in edges {
                let (Some(pa), Some(pb)) = (at(a), at(b)) else { continue };
                let hit = if window { region.contains(pa) && region.contains(pb) } else { region.touches(pa, pb) };
                if hit {
                    out.push(Subelement::MeshEdge { a, b });
                }
            }
        }
        PickKind::Face => {
            let probe = region.probe();
            for (i, face) in faces.iter().enumerate() {
                let points: Vec<Pos2> = face.iter().filter_map(|&v| at(v)).collect();
                if points.len() != face.len() || points.len() < 3 {
                    continue;
                }
                let hit = if window {
                    points.iter().all(|&p| region.contains(p))
                } else {
                    (0..points.len()).any(|k| region.touches(points[k], points[(k + 1) % points.len()]))
                        || probe.is_some_and(|q| in_polygon(q, &points))
                };
                if hit {
                    out.push(Subelement::MeshFace(i as u32));
                }
            }
        }
        _ => {}
    }
    out
}

/// The drag in progress: the view and the pointer's path (box: its two corners).
#[derive(Clone, Default)]
struct RegionDrag {
    view: Option<super::ViewId>,
    path: Vec<Pos2>,
}

fn drag_id() -> egui::Id {
    egui::Id::new("tsclay-region-drag")
}

impl MatrixApp {
    /// The Hub picks cage parts by region: Hub on, in a point / edge / face mode, nothing else
    /// running.
    pub(super) fn clay_region_kind(&self) -> Option<PickKind> {
        let bar = self.clay_toolbar();
        let kind = bar.want.map(|(_, k)| k)?;
        (bar.open && bar.hub_on && kind != PickKind::Object && !self.controller.is_running()
            && self.controller.addon_session().is_none() && self.controller.top11_grip_mode().is_none())
            .then_some(kind)
    }

    /// The Hub's region drag in a view: draws the box, lasso or brush while dragging and picks
    /// the cage parts on release. Returns false when the drag is not the Hub's (no cage
    /// under or selected), so the ordinary object band can run.
    pub(super) fn clay_region_band(
        &mut self,
        ui: &mut egui::Ui,
        response: &egui::Response,
        view: &lamynus_scene::workspace::ViewState,
        viewport: super::Viewport,
        rect: Rect,
    ) -> bool {
        let Some(kind) = self.clay_region_kind() else {
            ui.ctx().data_mut(|d| d.remove::<RegionDrag>(drag_id()));
            return false;
        };
        let tool = self.clay_toolbar().select_tool;
        let ctx = ui.ctx().clone();
        let mut drag: RegionDrag = ctx.data(|d| d.get_temp(drag_id())).unwrap_or_default();
        let painter = ui.painter().with_clip_rect(rect);
        let pointer = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
        if response.drag_started_by(egui::PointerButton::Primary) {
            let origin = ui.input(|i| i.pointer.press_origin()).or(pointer);
            drag = RegionDrag { view: Some(view.id), path: origin.into_iter().collect() };
        } else if drag.view != Some(view.id) {
            return false;
        }
        let brush = CLAY_BRUSH_RADIUS;
        if response.dragged_by(egui::PointerButton::Primary) || response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(p) = pointer {
                match tool {
                    ClaySelectTool::Box => {
                        drag.path.truncate(1);
                        drag.path.push(p);
                    }
                    _ => {
                        if drag.path.last().is_none_or(|q| q.distance(p) > 2.0) {
                            drag.path.push(p);
                        }
                    }
                }
            }
            let white = Stroke::new(1.0, Color32::WHITE);
            match tool {
                ClaySelectTool::Box => {
                    if let [a, b] = drag.path[..] {
                        // Rhino: a solid box picks what is inside, a dashed one what it touches.
                        let r = Rect::from_two_pos(a, b);
                        if b.x >= a.x {
                            painter.rect_stroke(r, 0.0, white, egui::StrokeKind::Inside);
                        } else {
                            let c = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
                            for k in 0..4 {
                                painter.add(egui::Shape::dashed_line(&[c[k], c[(k + 1) % 4]], white, 5.0, 4.0));
                            }
                        }
                    }
                }
                ClaySelectTool::Lasso => {
                    if drag.path.len() > 1 {
                        let mut closed = drag.path.clone();
                        closed.push(drag.path[0]);
                        painter.add(egui::Shape::line(drag.path.clone(), white));
                        painter.add(egui::Shape::dashed_line(&[*drag.path.last().unwrap(), drag.path[0]], Stroke::new(1.0, Color32::from_gray(150)), 4.0, 4.0));
                    }
                }
                ClaySelectTool::Paint => {
                    let fill = Color32::from_rgba_unmultiplied(255, 196, 40, 28);
                    for w in drag.path.windows(2) {
                        painter.line_segment([w[0], w[1]], Stroke::new(brush * 2.0, fill));
                    }
                    if let Some(&p) = drag.path.last() {
                        painter.circle_stroke(p, brush, Stroke::new(1.2, Color32::from_rgb(255, 196, 40)));
                    }
                }
            }
            ctx.data_mut(|d| d.insert_temp(drag_id(), drag));
            return true;
        }
        if response.drag_stopped_by(egui::PointerButton::Primary) {
            ctx.data_mut(|d| d.remove::<RegionDrag>(drag_id()));
            if let Some(p) = pointer
                && tool == ClaySelectTool::Box
            {
                drag.path.truncate(1);
                drag.path.push(p);
            }
            let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.ctrl || i.modifiers.command));
            let change = if shift { GripPick::Add } else if ctrl { GripPick::Remove } else { GripPick::Replace };
            return self.clay_region_pick(view, viewport, kind, tool, &drag.path, change);
        }
        // Not dragging: the brush shows where it would paint.
        if tool == ClaySelectTool::Paint
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
            && rect.contains(p)
        {
            painter.circle_stroke(p, brush, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 196, 40, 140)));
        }
        false
    }

    /// Picks the parts inside a finished region. Returns false when no cage is involved.
    fn clay_region_pick(
        &mut self,
        view: &lamynus_scene::workspace::ViewState,
        viewport: super::Viewport,
        kind: PickKind,
        tool: ClaySelectTool,
        path: &[Pos2],
        change: GripPick,
    ) -> bool {
        let (region, window) = match tool {
            ClaySelectTool::Box => {
                let [a, b] = path[..] else { return false };
                let r = Rect::from_two_pos(a, b);
                if r.width() <= 3.0 && r.height() <= 3.0 {
                    return false;
                }
                (Region::Rect(r), b.x >= a.x)
            }
            ClaySelectTool::Lasso => {
                if path.len() < 3 {
                    return false;
                }
                (Region::Lasso(path), true)
            }
            ClaySelectTool::Paint => {
                if path.is_empty() {
                    return false;
                }
                (Region::Brush(path, CLAY_BRUSH_RADIUS), false)
            }
        };
        let is_cage = |app: &Self, id: &ObjectId| {
            app.controller.document().entities.get(id).is_some_and(lamynus_core::model::is_tspline_box_cage)
        };
        // The cages edited: the selected ones; with none selected, those the region touches.
        let mut cages: Vec<ObjectId> = self.controller.selected().iter().copied().filter(|id| is_cage(self, id)).collect();
        if cages.is_empty() {
            let bounds = path.iter().fold(Rect::NOTHING, |r, p| r.union(Rect::from_center_size(*p, egui::Vec2::splat(
                if tool == ClaySelectTool::Paint { CLAY_BRUSH_RADIUS * 2.0 } else { 0.0 }))));
            let touched = self.objects_in_band(&view.camera, viewport, bounds, false);
            cages = touched.into_iter().filter(|id| is_cage(self, id)).collect();
            if cages.is_empty() {
                // No cage there: an ordinary object band (Rhino's window / crossing).
                let picked = self.objects_in_band(&view.camera, viewport, bounds, window);
                let result = match change {
                    GripPick::Add => self.controller.add_objects(&picked),
                    GripPick::Remove => self.controller.remove_objects(&picked),
                    GripPick::Replace => self.controller.select_objects(&picked),
                };
                self.feedback(result);
                return true;
            }
            let picked = if matches!(change, GripPick::Add) {
                self.controller.add_objects(&cages)
            } else {
                self.controller.select_objects(&cages)
            };
            if let Err(error) = picked {
                self.feedback(Err(error));
                return true;
            }
            // The Hub's mode on the cages now selected, so the parts show and can be moved.
            let mode = self.clay_toolbar().want.map(|(m, _)| m);
            let _ = self.controller.clay_hud_set(mode, Some(kind));
        }
        let mut parts = Vec::new();
        if let Some(scene) = self.controller.scene() {
            for id in &cages {
                let Some(object) = scene.objects.iter().find(|o| o.root == *id && o.path.is_empty()) else { continue };
                let Some(entity) = self.controller.document().entities.get(id) else { continue };
                let lamynus_core::geometry::Geometry::Mesh(mesh) = &entity.geometry else { continue };
                let lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } = object.buffers.as_ref() else { continue };
                let Ok(transform) = object.display_transform() else { continue };
                let screen: Vec<Option<Pos2>> = vertices
                    .iter()
                    .map(|v| {
                        let world = transform.point(*v).ok()?;
                        let p = view.camera.project(world, viewport).ok()??;
                        Some(Pos2::new(p.screen[0] as f32, p.screen[1] as f32))
                    })
                    .collect();
                for subset in parts_in_region(&screen, &mesh.faces, kind, &region, window) {
                    parts.push((*id, subset));
                }
            }
        }
        if parts.is_empty() && matches!(change, GripPick::Add | GripPick::Remove) {
            return true;
        }
        let result = self.controller.set_cage_parts(&parts, change);
        self.feedback(result);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> (Vec<Option<Pos2>>, Vec<Vec<u32>>) {
        // 0 1 2 / 3 4 5 / 6 7 8, 10 points apart, four quads.
        let screen = (0..9).map(|i| Some(Pos2::new((i % 3) as f32 * 10.0, (i / 3) as f32 * 10.0))).collect();
        let faces = vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4], vec![3, 4, 7, 6], vec![4, 5, 8, 7]];
        (screen, faces)
    }

    #[test]
    fn window_takes_whole_parts_and_crossing_takes_touched_ones() {
        let (s, f) = square();
        // Around points 0, 1, 3, 4.
        let r = Region::Rect(Rect::from_min_max(Pos2::new(-2.0, -2.0), Pos2::new(12.0, 12.0)));
        let v = parts_in_region(&s, &f, PickKind::Vertex, &r, true);
        assert_eq!(v.len(), 4);
        assert_eq!(parts_in_region(&s, &f, PickKind::Vertex, &r, false).len(), 4, "points: inside either way");
        assert_eq!(parts_in_region(&s, &f, PickKind::Edge, &r, true).len(), 4, "the four edges of face 0");
        assert_eq!(parts_in_region(&s, &f, PickKind::Edge, &r, false).len(), 8, "and the four sticking out");
        assert_eq!(parts_in_region(&s, &f, PickKind::Face, &r, true), vec![Subelement::MeshFace(0)]);
        assert_eq!(parts_in_region(&s, &f, PickKind::Face, &r, false).len(), 4);
        // A small box inside face 3 with no point in it: crossing still picks that face.
        let inner = Region::Rect(Rect::from_min_max(Pos2::new(13.0, 13.0), Pos2::new(17.0, 17.0)));
        assert_eq!(parts_in_region(&s, &f, PickKind::Face, &inner, false), vec![Subelement::MeshFace(3)]);
        assert!(parts_in_region(&s, &f, PickKind::Face, &inner, true).is_empty());
    }

    #[test]
    fn lasso_and_brush() {
        let (s, f) = square();
        let tri = [Pos2::new(-5.0, -5.0), Pos2::new(30.0, -5.0), Pos2::new(-5.0, 30.0)];
        let v = parts_in_region(&s, &f, PickKind::Vertex, &Region::Lasso(&tri), true);
        assert_eq!(v, vec![Subelement::MeshVertex(0), Subelement::MeshVertex(1), Subelement::MeshVertex(2), Subelement::MeshVertex(3), Subelement::MeshVertex(4), Subelement::MeshVertex(6)]);
        // A brush stroke along the middle row touches points 3, 4, 5 and every face.
        let stroke = [Pos2::new(0.0, 10.0), Pos2::new(20.0, 10.0)];
        let b = Region::Brush(&stroke, 3.0);
        assert_eq!(parts_in_region(&s, &f, PickKind::Vertex, &b, false).len(), 3);
        assert_eq!(parts_in_region(&s, &f, PickKind::Face, &b, false).len(), 4);
    }
}
