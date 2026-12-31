// SPDX-License-Identifier: LGPL-2.1-or-later
//! T-Splines manipulator on authored polygon cages. Gestures edit unique source vertices.
use super::Controller;
use lamynus_addon_abi::session::{Event, Input, OptionToken, Reply, Vec3, Want};
use lamynus_core::{
    Error, Result,
    budget::Usage,
    geometry::Geometry,
    gumball::{Axis, Drag, Handle, Session},
    identity::ObjectId,
    transaction::{Mutation, TransactionRequest},
};
use lamynus_scene::{gumball_view::Mode, scene::Subelement};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn numeric_axis(code: &str) -> Option<Axis> {
    match code {
        "tsManipHandleX" => Some(Axis::X),
        "tsManipHandleY" => Some(Axis::Y),
        "tsManipHandleZ" => Some(Axis::Z),
        _ => None,
    }
}

/// Picks the gumball axes: a point for X (Enter = the longest side) and a
/// point for Y (Enter = the next side); Z follows.
pub(crate) const GUMBALL_AXIS: &str = "TSClayGumballAxis";

impl Controller {
    pub(super) fn start_gumball_axis(&mut self) -> Result<()> {
        if self.gumball_pivot().is_none() {
            return Err(Error::Invalid("Select something to aim the gumball at"));
        }
        self.start_interactive_session(GUMBALL_AXIS, "Gumball Axis", "lamynus".into(), false, false)
    }

    pub(super) fn gumball_axis_step(&self, event: &Event, k: f64) -> Result<Reply> {
        let guard = serde_json::json!([self.document, self.selection_revision(), self.sub_revision()]);
        let mut points: Vec<[f64; 3]> = if event.input == Input::Start {
            Vec::new()
        } else {
            if event.state.get("guard") != Some(&guard) {
                return Err(Error::Stale("gumball axis selection changed"));
            }
            serde_json::from_value(event.state.get("points").cloned().unwrap_or_default()).unwrap_or_default()
        };
        let done = match &event.input {
            Input::Point { point } if point.iter().all(|v| v.is_finite()) => {
                points.push(point.map(|v| v / k));
                points.len() >= 2
            }
            Input::Enter => true,
            Input::Start | Input::Hover { .. } | Input::Selection => false,
            _ => return Err(Error::Invalid("Pick a point for the gumball axis")),
        };
        let prompt = if points.is_empty() {
            "Point for the X axis (Enter = longest side)"
        } else {
            "Point for the Y axis (Enter = automatic)"
        };
        Ok(Reply {
            prompt: prompt.into(),
            state: serde_json::json!({"guard": guard, "points": points}),
            want: Want::Point,
            done,
            ..Default::default()
        })
    }

    pub(super) fn commit_gumball_axis(&mut self, reply: &Reply) -> Result<()> {
        let points: Vec<[f64; 3]> = serde_json::from_value(reply.state.get("points").cloned().unwrap_or_default())
            .map_err(|_| Error::Invalid("gumball axis points"))?;
        let frame = self.gumball_pivot().ok_or(Error::Missing("gumball"))?;
        let shape = self.shape_axes().unwrap_or(frame);
        let o = frame.origin;
        let towards = |p: [f64; 3]| [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
        let x = points.first().map(|p| towards(*p)).unwrap_or(shape.x);
        let y = match points.get(1) {
            Some(p) => towards(*p),
            // Y follows the next shape side, or any side square to a picked X.
            None => {
                let candidates = [shape.y, shape.z, shape.x, [0., 0., 1.], [0., 1., 0.], [1., 0., 0.]];
                candidates.into_iter().find(|c| super::gumball::axes_from(x, *c).is_some()).unwrap_or(shape.y)
            }
        };
        self.set_gumball_custom_axes(x, y)
    }

    pub(super) fn start_cage_pivot(&mut self) -> Result<()> {
        if !self.cage_object_manipulator_ready() {
            return Err(Error::Invalid("Select a T-Spline cage or its components"));
        }
        self.start_interactive_session("tsManipSetPivot", "Set Pivot", "lamynus".into(), false, false)
    }

    pub(super) fn cage_pivot_step(&self, event: &Event) -> Result<Reply> {
        let state = serde_json::json!([
            self.document,
            self.coordinator.epoch(),
            self.selection_revision(),
            self.sub_revision()
        ]);
        if event.input != Input::Start && state != event.state {
            return Err(Error::Stale("T-Spline pivot selection changed"));
        }
        let done = match &event.input {
            Input::Point { point } if point.iter().all(|v| v.is_finite()) => true,
            Input::Start | Input::Hover { .. } | Input::Selection => false,
            _ => return Err(Error::Invalid("Pick a pivot point")),
        };
        Ok(Reply {
            prompt: "Pick a point for the manipulator pivot".into(),
            state,
            done,
            ..Default::default()
        })
    }

    pub(super) fn set_cage_pivot(&mut self, point: Vec3) -> Result<()> {
        if self.cage_manipulator_mode().is_none() {
            let kind = self
                .tspline_component_kind()
                .unwrap_or(lamynus_scene::scene::PickKind::Object);
            self.start_cage_manipulator(lamynus_scene::gumball_view::Mode::Move, kind)?;
        }
        self.relocate_gumball(Some(point));
        Ok(())
    }

    /// Only T-Spline cages are selected (whole objects): Tab toggles them box / smooth.
    pub(crate) fn tspline_cages_selected(&self) -> bool {
        self.whole_cages_selected()
    }

    fn whole_cages_selected(&self) -> bool {
        !self.selected().is_empty()
            && self.selected().iter().all(|id| {
                self.document()
                    .entities
                    .get(id)
                    .is_some_and(lamynus_core::model::is_tspline_box_cage)
            })
    }

    pub(super) fn cage_object_manipulator_ready(&self) -> bool {
        if self.subselection().is_empty() {
            self.whole_cages_selected()
        } else {
            self.tspline_component_kind().is_some()
        }
    }

    pub(super) fn start_cage_manipulator(
        &mut self,
        mode: lamynus_scene::gumball_view::Mode,
        kind: lamynus_scene::scene::PickKind,
    ) -> Result<()> {
        if !self.cage_object_manipulator_ready() {
            return Err(Error::Invalid("Select a T-Spline cage or its components"));
        }
        if !self.subselection().is_empty() {
            let ids: BTreeSet<_> = self.subselection().iter().map(|p| p.root).collect();
            self.select_objects(&ids.into_iter().collect::<Vec<_>>())?;
            if self.tspline_component_kind() != Some(kind) {
                self.clear_subselection();
            }
        }
        self.clear_gumball_preview();
        self.cage_paint_mode = None;
        if self.grips_selected() {
            self.select_grips(&[], super::GripPick::Replace);
        }
        self.cage_manipulator = Some((self.document, mode, kind));
        Ok(())
    }

    /// AutoCheckMenu ran since the last call.
    pub fn take_autocheck_request(&mut self) -> bool {
        std::mem::take(&mut self.autocheck_request)
    }

    /// TSClayHub ran since the last call: the window opens the Hub panel.
    pub fn take_clay_hub_request(&mut self) -> bool {
        std::mem::take(&mut self.clay_hub_request)
    }

    /// The Hub's gumball and pick modes as stored, whether or not a cage is selected now.
    pub(crate) fn cage_manipulator_setting(&self) -> Option<(lamynus_scene::gumball_view::Mode, lamynus_scene::scene::PickKind)> {
        self.cage_manipulator.filter(|(doc, _, _)| *doc == self.document).map(|(_, m, k)| (m, k))
    }

    /// A T-Spline cage (or parts of one) is selected, so the Hub can edit it.
    pub(crate) fn clay_cages_selected(&self) -> bool {
        self.clay_hud_visible()
    }

    /// The Clayoo HUD shows while TSClay cages or their parts are selected.
    pub(crate) fn clay_hud_visible(&self) -> bool {
        self.whole_cages_selected() || self.tspline_component_kind().is_some()
    }

    /// The HUD's current gumball mode and selection mode (Object when it has none yet).
    pub(crate) fn clay_hud_state(&self) -> (lamynus_scene::gumball_view::Mode, lamynus_scene::scene::PickKind) {
        match self.cage_manipulator {
            Some((doc, mode, kind)) if doc == self.document => (mode, kind),
            _ => (
                lamynus_scene::gumball_view::Mode::Move,
                self.tspline_component_kind().unwrap_or(lamynus_scene::scene::PickKind::Object),
            ),
        }
    }

    /// A HUD button or hot key (Matrix 9 Clayoo: A/S/D/F selection modes, W/E/R gumballs):
    /// the gumball on the selection in that mode, clicks picking that kind of part.
    pub(crate) fn clay_hud_set(
        &mut self,
        mode: Option<lamynus_scene::gumball_view::Mode>,
        kind: Option<lamynus_scene::scene::PickKind>,
    ) -> Result<()> {
        let (m, k) = self.clay_hud_state();
        self.start_cage_manipulator(mode.unwrap_or(m), kind.unwrap_or(k))
    }

    pub(crate) fn cage_manipulator_mode(&self) -> Option<lamynus_scene::gumball_view::Mode> {
        let (doc, mode, kind) = self.cage_manipulator?;
        if doc != self.document {
            return None;
        }
        let active = if self.subselection().is_empty() {
            self.whole_cages_selected()
        } else {
            self.tspline_component_kind() == Some(kind)
        };
        active.then_some(mode)
    }

    /// The one gumball shown on selected TSClay cages or their parts: the Hub's mode, also
    /// when the picked parts are not of the Hub's stored pick kind.
    pub(crate) fn cage_gumball_display_mode(&self) -> Option<lamynus_scene::gumball_view::Mode> {
        self.cage_manipulator_mode().or_else(|| {
            let (doc, mode, _) = self.cage_manipulator?;
            (doc == self.document && self.clay_hud_visible()).then_some(mode)
        })
    }

    pub fn cage_pick_kind(&self) -> Option<lamynus_scene::scene::PickKind> {
        self.cage_manipulator.and_then(|(doc, _, kind)| {
            (doc == self.document && kind != lamynus_scene::scene::PickKind::Object).then_some(kind)
        })
    }

    pub(crate) fn cage_component_mode(&self) -> Option<lamynus_scene::scene::PickKind> {
        let (doc, _, kind) = self.cage_manipulator?;
        // Parts mode with no part picked yet: the gumball moves the whole cage.
        (doc == self.document
            && kind != lamynus_scene::scene::PickKind::Object
            && !self.subselection().is_empty()
            && self.cage_manipulator_mode().is_some())
        .then_some(kind)
    }

    pub fn clear_cage_manipulator(&mut self) {
        self.cage_manipulator = None;
        self.clear_gumball_preview();
    }

    fn cage_vertex_indices(&self) -> Result<BTreeMap<ObjectId, BTreeSet<u32>>> {
        let scene = self.scene().ok_or(Error::Missing("T-Spline scene"))?;
        let mut owners = BTreeMap::<_, BTreeSet<_>>::new();
        for pick in self.subselection() {
            use std::collections::btree_map::Entry;
            let vertices = match owners.entry(pick.root) {
                Entry::Vacant(entry) => {
                    if !pick.validate(scene, self.coordinator.epoch())?.editable {
                        return Err(Error::Permission("T-Spline cage"));
                    }
                    entry.insert(BTreeSet::new())
                }
                Entry::Occupied(entry) => {
                    // Every component was validated when picked. A matching stamp keeps
                    // its indices valid without searching the same edge buffer again.
                    if pick.world_epoch != scene.epoch
                        || !pick.path.is_empty()
                        || pick.source != scene.document.stamp(pick.root)?
                    {
                        return Err(Error::Stale("T-Spline component"));
                    }
                    entry.into_mut()
                }
            };
            let Geometry::Mesh(mesh) = &scene.document.entities[&pick.root].geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            match pick.subset {
                Subelement::MeshVertex(v) => {
                    vertices.insert(v);
                }
                Subelement::MeshEdge { a, b } => {
                    vertices.extend([a, b]);
                }
                Subelement::MeshFace(f) => {
                    vertices.extend(&mesh.faces[f as usize]);
                }
                _ => return Err(Error::Invalid("T-Spline component")),
            }
        }
        if owners.is_empty() {
            return Err(Error::Missing("T-Spline components"));
        }
        Ok(owners)
    }

    /// The picked parts one by one, in pick order: each part's cage and its points.
    fn cage_pick_groups(&self) -> Result<Vec<(ObjectId, Vec<u32>)>> {
        self.cage_vertex_indices()?;
        let mut groups = Vec::new();
        for pick in self.subselection() {
            let Geometry::Mesh(mesh) = &self.document().entities[&pick.root].geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let vertices = match pick.subset {
                Subelement::MeshVertex(v) => vec![v],
                Subelement::MeshEdge { a, b } => vec![a, b],
                Subelement::MeshFace(f) => mesh.faces[f as usize].clone(),
                _ => return Err(Error::Invalid("T-Spline component")),
            };
            groups.push((pick.root, vertices));
        }
        Ok(groups)
    }

    fn world_points(&self, id: ObjectId, vertices: &[u32]) -> Vec<[f64; 3]> {
        let e = &self.document().entities[&id];
        let Geometry::Mesh(mesh) = &e.geometry else { return Vec::new() };
        vertices
            .iter()
            .filter_map(|v| mesh.vertices.get(*v as usize))
            .filter_map(|p| e.placement.point(*p).ok())
            .collect()
    }

    /// The gumball's place on the picked parts for the chosen pivot.
    pub(super) fn cage_component_center(&self) -> Option<[f64; 3]> {
        use super::gumball::GumballPivot;
        let bounds = |points: &[[f64; 3]]| {
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for p in points {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            lo.iter().chain(&hi).all(|v| v.is_finite()).then(|| std::array::from_fn(|i| lo[i] * 0.5 + hi[i] * 0.5))
        };
        match self.gumball_pivot_mode {
            GumballPivot::Median => {
                let points = self.cage_component_points();
                (!points.is_empty()).then(|| {
                    let n = points.len() as f64;
                    std::array::from_fn(|i| points.iter().map(|p| p[i]).sum::<f64>() / n)
                })
            }
            GumballPivot::Active => {
                let groups = self.cage_pick_groups().ok()?;
                let (id, vertices) = groups.last()?;
                bounds(&self.world_points(*id, vertices))
            }
            GumballPivot::Bounds | GumballPivot::Individual => bounds(&self.cage_component_points()),
        }
    }

    /// With the Multiple Gumball each picked point turns and scales about its own part's
    /// middle: the offset from the gumball to that middle, per cage and point. A point
    /// shared by two parts follows the part picked first.
    fn cage_individual_offsets(&self) -> Option<BTreeMap<(ObjectId, u32), [f64; 3]>> {
        if self.gumball_pivot_mode != super::gumball::GumballPivot::Individual {
            return None;
        }
        let origin = self.gumball_pivot()?.origin;
        let mut out = BTreeMap::new();
        for (id, vertices) in self.cage_pick_groups().ok()? {
            let points = self.world_points(id, &vertices);
            if points.is_empty() {
                continue;
            }
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for p in &points {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            let offset = std::array::from_fn(|i| lo[i] * 0.5 + hi[i] * 0.5 - origin[i]);
            for v in vertices {
                out.entry((id, v)).or_insert(offset);
            }
        }
        Some(out)
    }

    /// Z along the picked parts' normal, X along their longest spread.
    pub(super) fn cage_normal_axes(&self) -> Option<lamynus_core::gumball::Frame> {
        if self.cage_component_mode().is_none() {
            return None;
        }
        let groups = self.cage_pick_groups().ok()?;
        let mut normal = [0.0f64; 3];
        for pick in self.subselection() {
            let e = &self.document().entities[&pick.root];
            let Geometry::Mesh(mesh) = &e.geometry else { continue };
            let touches = |face: &Vec<u32>| match pick.subset {
                Subelement::MeshFace(_) => false,
                Subelement::MeshVertex(v) => face.contains(&v),
                Subelement::MeshEdge { a, b } => face.contains(&a) && face.contains(&b),
                _ => false,
            };
            let faces: Vec<&Vec<u32>> = match pick.subset {
                Subelement::MeshFace(f) => mesh.faces.get(f as usize).into_iter().collect(),
                _ => mesh.faces.iter().filter(|f| touches(f)).collect(),
            };
            for face in faces {
                let pts: Vec<[f64; 3]> = face
                    .iter()
                    .filter_map(|v| mesh.vertices.get(*v as usize))
                    .filter_map(|p| e.placement.point(*p).ok())
                    .collect();
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
                    normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
                    normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
                }
            }
        }
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if !(length > 1e-12) {
            return None;
        }
        let z = normal.map(|v| v / length);
        let points: Vec<[f64; 3]> = groups.iter().flat_map(|(id, v)| self.world_points(*id, v)).collect();
        let spread = super::gumball::principal_axes(&points).map(|f| f.x);
        let flat = |d: [f64; 3]| {
            let k = d[0] * z[0] + d[1] * z[1] + d[2] * z[2];
            let v = [d[0] - k * z[0], d[1] - k * z[1], d[2] - k * z[2]];
            ((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() > 1e-6).then_some(v)
        };
        let x = spread
            .and_then(flat)
            .or_else(|| flat([1.0, 0.0, 0.0]))
            .or_else(|| flat([0.0, 1.0, 0.0]))?;
        let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
        super::gumball::axes_from(x, y)
    }

    /// The mean outward normal of the picked cage parts, in world space.
    pub fn cage_face_normal(&self) -> Option<[f64; 3]> {
        self.cage_normal_axes().map(|frame| frame.z)
    }

    /// Ctrl+drag on the gumball with cage faces picked (T-Splines): the picked faces are
    /// extruded by `distance` along their normals, as TSClay Extrude does, as one step.
    pub fn extrude_cage_faces(&mut self, distance: f64) -> Result<()> {
        if !distance.is_finite() || distance == 0.0 {
            return Ok(());
        }
        if self.cage_component_mode() != Some(lamynus_scene::scene::PickKind::Face)
            || self.subselection().is_empty()
        {
            return Err(Error::Missing("picked cage faces"));
        }
        self.run_addon_command("TSClayExtrude")?;
        self.refresh_addon_session();
        self.submit(&format!("{distance}"))?;
        if self.addon_session().is_some() {
            self.cancel();
            return Err(Error::Invalid("TSClay Extrude did not finish"));
        }
        Ok(())
    }

    /// Alt+drag on the gumball with cage faces picked (T-Splines): the faces are extruded and
    /// the new end faces follow the drag, in whatever direction it went.
    pub fn extrude_cage_faces_along(&mut self, moved: [f64; 3]) -> Result<()> {
        let length = moved.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !length.is_finite() || length < 1e-9 {
            return Ok(());
        }
        if self.cage_component_mode() != Some(lamynus_scene::scene::PickKind::Face)
            || self.subselection().is_empty()
        {
            return Err(Error::Missing("picked cage faces"));
        }
        // Submit the full displacement to the topology edit. There is no intermediate
        // short extrusion to publish or undo if the final position is invalid.
        self.run_addon_command("TSClayExtrude")?;
        self.refresh_addon_session();
        let result = self.session_step_with_drag(Input::Enter, Some(moved));
        if self.addon_session().is_some() {
            self.cancel();
            result?;
            return Err(Error::Invalid("TSClay Extrude did not finish"));
        }
        result
    }

    /// Points on Surface: for each cage being edited (the selection, or the cages of the
    /// picked parts), where each cage point lands on its smooth surface, in world space and
    /// in cage point order. Box-mode cages give their own points.
    pub fn cage_surface_points(&self) -> Vec<(ObjectId, std::sync::Arc<Vec<[f64; 3]>>)> {
        self.cage_hub_points(true)
    }

    /// The points the Hub shows in point mode: each edited cage's own points, or where they
    /// sit on its smooth surface (Points on Surface).
    pub fn cage_hub_points(&self, on_surface: bool) -> Vec<(ObjectId, std::sync::Arc<Vec<[f64; 3]>>)> {
        let mut ids: BTreeSet<ObjectId> = self.selected().iter().copied().collect();
        ids.extend(self.subselection().iter().map(|p| p.root));
        let mut cache = self.cage_surface_cache.borrow_mut();
        let mut out = Vec::new();
        for id in ids {
            let Some(e) = self.document().entities.get(&id) else { continue };
            if !lamynus_core::model::is_tspline_box_cage(e) {
                continue;
            }
            if !on_surface {
                let Geometry::Mesh(mesh) = &e.geometry else { continue };
                let world: Vec<[f64; 3]> = mesh.vertices.iter().map(|p| e.placement.point(*p).unwrap_or(*p)).collect();
                out.push((id, std::sync::Arc::new(world)));
                continue;
            }
            let Ok(stamp) = self.document().stamp(id) else { continue };
            if let Some((_, _, points)) = cache.iter().find(|(i, s, _)| *i == id && *s == stamp) {
                out.push((id, points.clone()));
                continue;
            }
            let Geometry::Mesh(mesh) = &e.geometry else { continue };
            let n = mesh.vertices.len();
            let local = e
                .extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT)
                .and_then(|ext| super::addon_session::cage_smooth_view(mesh, &ext.payload))
                .map(|(fine, _)| fine)
                .filter(|fine| fine.len() >= n)
                .map(|fine| fine[..n].to_vec())
                .unwrap_or_else(|| mesh.vertices.clone());
            let world: Vec<[f64; 3]> = local.iter().map(|p| e.placement.point(*p).unwrap_or(*p)).collect();
            let points = std::sync::Arc::new(world);
            cache.retain(|(i, _, _)| *i != id);
            cache.push((id, stamp, points.clone()));
            out.push((id, points));
        }
        cache.truncate(16);
        out
    }

    /// World points of the picked cage parts.
    pub(super) fn cage_component_points(&self) -> Vec<[f64; 3]> {
        let mut out = Vec::new();
        let Ok(parts) = self.cage_vertex_indices() else { return out };
        for (id, selected) in parts {
            let e = &self.document().entities[&id];
            let Geometry::Mesh(mesh) = &e.geometry else { continue };
            out.extend(selected.into_iter().filter_map(|v| mesh.vertices.get(v as usize)).filter_map(|p| e.placement.point(*p).ok()));
        }
        out
    }

    /// Cages a live part drag stands in for.
    pub fn cage_preview_hidden(&self) -> &[ObjectId] {
        &self.cage_preview_hidden
    }

    /// The dragged cages' surface for the live drag preview (world triangles).
    pub fn cage_preview_tris(&self) -> &[[Vec3; 3]] {
        &self.cage_preview_tris
    }

    /// Every edge of the dragged cages and their smooth surface (or the box faces when shown
    /// as a box), with the picked points moved by `delta`; and the cages it covers.
    pub(super) fn preview_cage_surface(
        &self,
        delta: lamynus_core::geometry::Transform,
    ) -> Result<(Vec<[Vec3; 2]>, Vec<[Vec3; 3]>, Vec<ObjectId>)> {
        let mut lines = Vec::new();
        let mut tris = Vec::new();
        let mut owners = Vec::new();
        let offsets = self.cage_individual_offsets();
        for (id, selected) in self.cage_vertex_indices()? {
            let entity = &self.document().entities[&id];
            let Geometry::Mesh(mesh) = &entity.geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            Usage::array::<[Vec3; 3]>(mesh.faces.len().saturating_mul(64))?.check(self.coordinator.limits())?;
            let inverse = lamynus_core::top11::inverse_affine(entity.placement)?;
            let mut moved = mesh.clone();
            for &v in &selected {
                let Some(p) = moved.vertices.get_mut(v as usize) else { continue };
                *p = inverse.point(moved_point(delta, entity.placement.point(*p)?, offsets.as_ref().and_then(|o| o.get(&(id, v))))?)?;
            }
            let world = |p: Vec3| entity.placement.point(p);
            let edges = moved.faces.iter()
                .flat_map(|face| face.iter().copied().zip(face.iter().copied().cycle().skip(1)))
                .map(|(a, b)| lamynus_addon_geom::subd::edge(a, b))
                .collect::<BTreeSet<_>>();
            for (a, b) in edges {
                lines.push([world(moved.vertices[a as usize])?, world(moved.vertices[b as usize])?]);
            }
            let smooth = entity.extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT)
                .and_then(|ext| super::addon_session::cage_smooth_view(&moved, &ext.payload));
            match smooth {
                Some((points, triangles)) => {
                    let n = moved.vertices.len();
                    let at = |i: u32| points.get((i as usize).wrapping_sub(n)).copied();
                    for ([a, b, c], _) in triangles {
                        if let (Some(a), Some(b), Some(c)) = (at(a), at(b), at(c)) {
                            tris.push([world(a)?, world(b)?, world(c)?]);
                        }
                    }
                }
                None => {
                    for face in &moved.faces {
                        for i in 1..face.len().saturating_sub(1) {
                            let p = |k: u32| world(moved.vertices[k as usize]);
                            tris.push([p(face[0])?, p(face[i])?, p(face[i + 1])?]);
                        }
                    }
                }
            }
            owners.push(id);
        }
        Ok((lines, tris, owners))
    }

    pub fn cage_preview_edges(&self) -> &[[Vec3; 2]] {
        &self.cage_preview_edges
    }

    pub(super) fn preview_cage_vertices(
        &self,
        delta: lamynus_core::geometry::Transform,
    ) -> Result<Vec<[Vec3; 2]>> {
        let mut lines = Vec::new();
        for (id, selected) in self.cage_vertex_indices()? {
            let entity = &self.document().entities[&id];
            let Geometry::Mesh(mesh) = &entity.geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let count = mesh.faces.iter().try_fold(0usize, |n, f| {
                n.checked_add(f.len())
                    .ok_or(Error::Overflow("cage corners"))
            })?;
            Usage::array::<[u8; 64]>(count)?.check(self.coordinator.limits())?;
            let edges = mesh
                .faces
                .iter()
                .flat_map(|face| {
                    face.iter()
                        .copied()
                        .zip(face.iter().copied().cycle().skip(1))
                })
                .filter(|(a, b)| selected.contains(a) || selected.contains(b))
                .map(|(a, b)| lamynus_addon_geom::subd::edge(a, b))
                .collect::<BTreeSet<_>>();
            let total = lines
                .len()
                .checked_add(edges.len())
                .ok_or(Error::Overflow("cage preview"))?;
            Usage::array::<[Vec3; 2]>(total)?.check(self.coordinator.limits())?;
            lines
                .try_reserve(edges.len())
                .map_err(|_| Error::Budget("cage preview"))?;
            let world = |v: u32| {
                let p = entity.placement.point(mesh.vertices[v as usize])?;
                if selected.contains(&v) {
                    delta.point(p)
                } else {
                    Ok(p)
                }
            };
            for (a, b) in edges {
                lines.push([world(a)?, world(b)?]);
            }
        }
        Ok(lines)
    }

    pub(super) fn commit_cage_vertices(
        &mut self,
        delta: lamynus_core::geometry::Transform,
        name: &str,
    ) -> Result<()> {
        let mut mutations = Vec::new();
        let offsets = self.cage_individual_offsets();
        for (id, selected) in self.cage_vertex_indices()? {
            let entity = &self.document().entities[&id];
            let Geometry::Mesh(source) = &entity.geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let inverse = lamynus_core::top11::inverse_affine(entity.placement)?;
            let mut mesh = source.clone();
            let mut changed = false;
            for v in selected {
                let point = &mut mesh.vertices[v as usize];
                let world = entity.placement.point(*point)?;
                let moved = moved_point(delta, world, offsets.as_ref().and_then(|o| o.get(&(id, v))))?;
                if moved != world {
                    *point = inverse.point(moved)?;
                    changed = true;
                }
            }
            if !changed {
                continue;
            }
            mesh.normals.clear();
            mesh.validate(self.coordinator.limits())?;
            mutations.push(Mutation::Geometry {
                source: self.document().stamp(id)?,
                geometry: Geometry::Mesh(mesh),
            });
        }
        if mutations.is_empty() {
            self.clear_gumball_preview();
            return Ok(());
        }
        let held = self.scene_cache_usage()?;
        let prepared = self
            .coordinator
            .prepare_with_held_usage(TransactionRequest::new(name, mutations), held)?;
        if self.commit_with_candidate_scene(prepared, held)?.published {
            // Connectivity is unchanged by a vertex-only edit. Restamp the same
            // components before normal publication prunes stale references.
            let scene = self.scene.as_ref().expect("published cage scene");
            for pick in &mut self.subselection {
                if let Ok(stamp) = scene.document.stamp(pick.root) {
                    pick.source = stamp;
                    pick.world_epoch = scene.epoch;
                }
            }
            self.sync_published(lamynus_core::changes::ChangeCause::Edit);
        }
        self.clear_gumball_preview();
        Ok(())
    }

    pub(crate) fn start_cage_handle_entry(&mut self, axis: Axis) -> Result<()> {
        if self.cage_manipulator_mode().is_none() || self.gumball_pivot().is_none() {
            return Err(Error::Missing("T-Spline manipulator selection"));
        }
        let code = match axis {
            Axis::X => "tsManipHandleX",
            Axis::Y => "tsManipHandleY",
            Axis::Z => "tsManipHandleZ",
        };
        self.start_interactive_session(code, "T-Spline manipulator", "lamynus".into(), false, false)
    }

    pub(super) fn cage_number_step(&self, axis: Axis, event: &Event) -> Result<Reply> {
        let basis = serde_json::json!([
            self.document,
            self.coordinator.epoch(),
            self.selection_revision(),
            self.sub_revision(),
            self.gumball_origin()
        ]);
        let mut state = if matches!(event.input, Input::Start) {
            let style = match self
                .cage_manipulator_mode()
                .ok_or(Error::Missing("T-Spline manipulator"))?
            {
                Mode::Move => "Translate",
                Mode::Rotate => "Rotate",
                Mode::Scale => "Scale",
            };
            serde_json::json!({"basis":basis,"Handle":match axis {Axis::X=>"X",Axis::Y=>"Y",Axis::Z=>"Z"},"Style":style})
        } else {
            if event.state["basis"] != basis {
                return Err(Error::Stale("T-Spline manipulator selection changed"));
            }
            event.state.clone()
        };
        if let Input::Option { name, value } = &event.input {
            let choices: &[&str] = match name.as_str() {
                "Style" => &["Translate", "Rotate", "Scale"],
                "Handle" => &["X", "Y", "Z"],
                _ => return Err(Error::Invalid("manipulator option")),
            };
            let choice = choices
                .iter()
                .find(|v| {
                    value
                        .as_deref()
                        .is_some_and(|value| v.eq_ignore_ascii_case(value))
                })
                .ok_or(Error::Invalid("manipulator choice"))?;
            state[name.as_str()] = serde_json::Value::from(*choice);
        }
        let axis = state["Handle"]
            .as_str()
            .ok_or(Error::Invalid("manipulator axis"))?;
        let style = state["Style"]
            .as_str()
            .ok_or(Error::Invalid("manipulator style"))?;
        let prompt = match style {
            "Translate" => "Distance",
            "Rotate" => "Angle in degrees",
            "Scale" => "Scale factor",
            _ => return Err(Error::Invalid("manipulator style")),
        };
        let options = vec![
            OptionToken::choice("Handle", axis, &["X", "Y", "Z"]),
            OptionToken::choice("Style", style, &["Translate", "Rotate", "Scale"]),
        ];
        let done = match &event.input {
            Input::Text { text } => {
                let n = text
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite() && (style != "Scale" || *n > 0.))
                    .ok_or(Error::Invalid("Enter a valid manipulator value"))?;
                state["value"] = serde_json::Value::from(n);
                true
            }
            Input::Start | Input::Hover { .. } | Input::Selection | Input::Option { .. } => false,
            _ => return Err(Error::Invalid("Type a distance, angle or scale factor")),
        };
        Ok(Reply {
            prompt: prompt.into(),
            options,
            state,
            want: Want::Number,
            done,
            ..Default::default()
        })
    }

    pub(super) fn commit_cage_number(&mut self, reply: &Reply) -> Result<()> {
        let axis = match reply.state["Handle"].as_str() {
            Some("X") => Axis::X,
            Some("Y") => Axis::Y,
            Some("Z") => Axis::Z,
            _ => return Err(Error::Invalid("manipulator axis")),
        };
        let n = reply.state["value"]
            .as_f64()
            .ok_or(Error::Invalid("manipulator value"))?;
        let frame = self
            .gumball_pivot()
            .ok_or(Error::Missing("T-Spline pivot"))?;
        let (mode, handle, motion, name) = match reply.state["Style"].as_str() {
            Some("Translate") => (
                Mode::Move,
                Handle::MoveAxis(axis),
                Drag::WorldDelta(frame.axis(axis).map(|v| v * n)),
                "Translate",
            ),
            Some("Rotate") => (
                Mode::Rotate,
                Handle::Rotate(axis),
                Drag::Angle(n.to_radians()),
                "Rotate",
            ),
            Some("Scale") => (Mode::Scale, Handle::Scale(axis), Drag::Factor(n), "Scale"),
            _ => return Err(Error::Invalid("manipulator style")),
        };
        let mut session = Session::begin(frame, self.gumball_targets(), false)?;
        session.drag(handle, motion)?;
        self.commit_gumball(&session, name)?;
        if let Some((_, active, _)) = &mut self.cage_manipulator {
            *active = mode;
        }
        Ok(())
    }
}

/// A point under the gumball's transform; with an offset (Multiple Gumball) the
/// transform acts about that part's own middle instead of the gumball's.
fn moved_point(
    delta: lamynus_core::geometry::Transform,
    world: [f64; 3],
    offset: Option<&[f64; 3]>,
) -> Result<[f64; 3]> {
    match offset {
        None => delta.point(world),
        Some(o) => {
            let p = delta.point([world[0] - o[0], world[1] - o[1], world[2] - o[2]])?;
            Ok([p[0] + o[0], p[1] + o[1], p[2] + o[2]])
        }
    }
}
