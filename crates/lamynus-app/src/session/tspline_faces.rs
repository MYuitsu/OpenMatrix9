// SPDX-License-Identifier: LGPL-2.1-or-later
//! The planar, box-mode T-Spline control cage stores its actual source polygons in the document.
use super::Controller;
use lamynus_addon_abi::session::{Event, Geo, Input, OptionToken, Plane, Reply, Vec3};
use lamynus_core::{
    Error, Result,
    budget::{Limits, Usage},
    geometry::{Geometry, Mesh},
    identity::ObjectId,
    model::{Entity, Extension, MESH_UV_EXTENSION_SLOT, TSPLINE_BOX_CAGE_SLOT},
    transaction::{Mutation, TransactionRequest},
};
use lamynus_scene::scene::Subelement;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use lamynus_addon_geom::subd::selection::{Component, Operation};

/// The cage after a T-Splines delete of picked faces, points and edges; None when no face
/// is left. Points remove their faces (a round hole in the smooth surface); edges remove
/// the faces along them (edges closing one square remove just that square). Unused points go.
pub(crate) fn cage_delete_parts(
    mesh: &Mesh,
    faces: &BTreeSet<u32>,
    verts: &BTreeSet<u32>,
    edges: &BTreeSet<(u32, u32)>,
) -> Option<(Mesh, BTreeMap<u32, u32>)> {
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    let face_edges = |f: &[u32]| (0..f.len()).map(|k| key(f[k], f[(k + 1) % f.len()])).collect::<Vec<_>>();
    let mut work: Vec<Option<Vec<u32>>> = mesh.faces.iter().cloned().map(Some).collect();
    let mut gone = BTreeSet::<usize>::new();
    for (i, f) in mesh.faces.iter().enumerate() {
        if faces.contains(&(i as u32))
            || f.iter().any(|v| verts.contains(v))
            || (!edges.is_empty() && face_edges(f).iter().all(|e| edges.contains(e)))
        {
            gone.insert(i);
        }
    }
    for &i in &gone {
        work[i] = None;
    }
    // Edges already used up by a square they close stay with that square.
    let closed: BTreeSet<(u32, u32)> = gone
        .iter()
        .filter(|&&i| face_edges(&mesh.faces[i]).iter().all(|e| edges.contains(e)))
        .flat_map(|&i| face_edges(&mesh.faces[i]))
        .collect();
    for &(a, b) in edges.iter().filter(|e| !closed.contains(e)) {
        let around: Vec<usize> = (0..work.len())
            .filter(|&i| work[i].as_ref().is_some_and(|f| face_edges(f).contains(&(a, b))))
            .collect();
        // The cage holds only 3- and 4-sided faces, so an edge cannot be dissolved into an
        // n-gon: the faces along it go, opening the square(s) there.
        for i in around {
            work[i] = None;
        }
    }
    let kept: Vec<Vec<u32>> = work.into_iter().flatten().filter(|f| f.len() >= 3).collect();
    if kept.is_empty() {
        return None;
    }
    let mut map = BTreeMap::<u32, u32>::new();
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let faces = kept
        .iter()
        .map(|f| {
            f.iter()
                .map(|&v| {
                    *map.entry(v).or_insert_with(|| {
                        vertices.push(mesh.vertices[v as usize]);
                        if let Some(n) = mesh.normals.get(v as usize) { normals.push(*n); }
                        if let Some(c) = mesh.colors.get(v as usize) { colors.push(*c); }
                        (vertices.len() - 1) as u32
                    })
                })
                .collect()
        })
        .collect();
    if normals.len() != vertices.len() { normals.clear(); }
    if colors.len() != vertices.len() { colors.clear(); }
    Some((Mesh { vertices, faces, normals, colors, corner_uvs: Vec::new() }, map))
}

/// Deletion compacts the control points. Keep crease indices bound to the
/// surviving points and edges, including coincident but topologically distinct ones.
fn remap_cage_sharpness(ext: &mut Extension, indices: &BTreeMap<u32, u32>, mesh: &Mesh) -> Result<()> {
    use lamynus_addon_geom::subd::{Poly, sharp};
    let mut payload: serde_json::Value = serde_json::from_str(&ext.payload)
        .map_err(|_| Error::Invalid("T-Spline cage payload"))?;
    let Some(data) = payload.get_mut("sharpness") else { return Ok(()); };
    for (key, count) in [("verts", 1), ("edges", 2)] {
        if let Some(rows) = data[key].as_array_mut() {
            rows.retain_mut(|row| {
                for k in 0..count {
                    let Some(next) = row[k].as_u64().and_then(|n| u32::try_from(n).ok())
                        .and_then(|n| indices.get(&n)) else { return false; };
                    row[k] = (*next).into();
                }
                true
            });
        }
    }
    let poly = Poly { verts: mesh.vertices.clone(), faces: mesh.faces.clone() };
    *data = sharp::sharp_json(&sharp::sharp_from_json(data, &poly));
    ext.payload = payload.to_string();
    Ok(())
}

fn cage_component(subset: &Subelement) -> Option<Component> {
    match *subset {
        Subelement::MeshFace(f) => Some(Component::Face(f as usize)),
        Subelement::MeshEdge { a, b } => Some(Component::Edge((a, b))),
        Subelement::MeshVertex(v) => Some(Component::Vertex(v)),
        _ => None,
    }
}

#[derive(Serialize, Deserialize)]
struct PlaneInput {
    plane: Plane,
    first: Option<Vec3>,
    opposite: Option<Vec3>,
    center: bool,
    x_faces: usize,
    y_faces: usize,
}

impl PlaneInput {
    fn admit(&self, limits: &Limits) -> Result<()> {
        let count = self
            .x_faces
            .checked_add(1)
            .and_then(|u| self.y_faces.checked_add(1).and_then(|v| u.checked_mul(v)))
            .ok_or(Error::Overflow("T-Spline plane grid"))?;
        if self.x_faces == 0 || self.y_faces == 0 || count > u32::MAX as usize {
            return Err(Error::Invalid("T-Spline face counts"));
        }
        let mut usage = Usage::array::<[u8; 128]>(count)?;
        usage.points = count as u64;
        usage.nodes = (self.x_faces * self.y_faces) as u64;
        usage.check(limits)
    }

    fn corners(&self, opposite: Vec3) -> Result<(Plane, f64, f64, f64, f64)> {
        let plane = self
            .plane
            .moved(self.first.ok_or(Error::Missing("first corner"))?);
        let [u, v, _] = plane.local(opposite);
        if !u.is_finite() || !v.is_finite() || u == 0. || v == 0. {
            return Err(Error::Invalid(
                "pick two different corners with nonzero width and height",
            ));
        }
        let (x, y) = if self.center { (-u, -v) } else { (0., 0.) };
        Ok((plane, x.min(u), x.max(u), y.min(v), y.max(v)))
    }
}

pub(super) fn plane_step(event: &Event, limits: &Limits) -> Result<Reply> {
    let mut state = if matches!(event.input, Input::Start) {
        PlaneInput {
            plane: event.plane.clone(),
            first: None,
            opposite: None,
            center: false,
            x_faces: 2,
            y_faces: 2,
        }
    } else {
        serde_json::from_value(event.state.clone())
            .map_err(|_| Error::Invalid("T-Spline plane session"))?
    };
    let mut reply = Reply::default();
    match &event.input {
        Input::Point { point } if state.first.is_none() => {
            state.first = Some(*point);
            state.plane = event.plane.clone();
        }
        Input::Point { point } => {
            state.corners(*point)?;
            state.opposite = Some(*point);
            reply.done = true;
        }
        Input::Hover { point } if state.first.is_some() => {
            if let Ok((plane, x0, x1, y0, y1)) = state.corners(*point) {
                let corners = [
                    plane.at(x0, y0, 0.),
                    plane.at(x1, y0, 0.),
                    plane.at(x1, y1, 0.),
                    plane.at(x0, y1, 0.),
                ];
                for i in 0..4 {
                    reply.preview.push(Geo::Line {
                        start: corners[i],
                        end: corners[(i + 1) % 4],
                    });
                }
            }
        }
        Input::Option { name, value } => match name.as_str() {
            "Center" if state.first.is_none() => state.center = true,
            "2Point" if state.first.is_none() => state.center = false,
            "XFaces" | "YFaces" => {
                let n = value
                    .as_deref()
                    .and_then(|v| v.parse().ok())
                    .ok_or(Error::Invalid("enter a positive face count"))?;
                if name == "XFaces" {
                    state.x_faces = n;
                } else {
                    state.y_faces = n;
                }
                state.admit(limits)?;
            }
            "OutputType"
                if value
                    .as_deref()
                    .is_some_and(|v| v.eq_ignore_ascii_case("Box")) => {}
            _ => {
                return Err(Error::Unsupported(
                    "T-Spline plane supports Box control cages",
                ));
            }
        },
        Input::Undo => state.first = None,
        Input::Start | Input::Hover { .. } | Input::Selection => {}
        _ => {
            return Err(Error::Invalid(
                "pick a plane corner or choose a plane option",
            ));
        }
    }
    reply.prompt = match (state.first, state.center) {
        (Some(_), _) => "Opposite corner of T-Spline plane",
        (None, true) => "Center of T-Spline plane",
        _ => "First corner of T-Spline plane",
    }
    .into();
    reply.options = vec![
        OptionToken::choice("OutputType", "Box", &["Box"]),
        OptionToken::number("XFaces", Some(state.x_faces as f64)),
        OptionToken::number("YFaces", Some(state.y_faces as f64)),
    ];
    if state.first.is_none() {
        reply.options.push(OptionToken::action(if state.center {
            "2Point"
        } else {
            "Center"
        }));
    }
    reply.state =
        serde_json::to_value(state).map_err(|_| Error::Invalid("T-Spline plane state"))?;
    Ok(reply)
}

impl Controller {
    pub(super) fn start_tspline_plane(&mut self) -> Result<()> {
        self.start_interactive_session("tsPlane", "T-Spline Plane", "lamynus".to_owned(), false, false)
    }

    pub(super) fn commit_tspline_plane(&mut self, reply: &Reply) -> Result<()> {
        let state: PlaneInput = serde_json::from_value(reply.state.clone())
            .map_err(|_| Error::Invalid("T-Spline plane result"))?;
        let limits = self.coordinator.limits();
        state.admit(limits)?;
        let (plane, x0, x1, y0, y1) =
            state.corners(state.opposite.ok_or(Error::Missing("opposite corner"))?)?;
        let k = self.document().page_unit.factor();
        let rows = (0..=state.x_faces)
            .map(|i| {
                let u = x0 + (x1 - x0) * i as f64 / state.x_faces as f64;
                (0..=state.y_faces)
                    .map(|j| {
                        let v = y0 + (y1 - y0) * j as f64 / state.y_faces as f64;
                        plane.at(u, v, 0.).map(|x| x / k)
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let grid = lamynus_addon_geom::subd::grid(&rows, false, false);
        let mesh = Mesh {
            vertices: grid.verts,
            faces: grid.faces,
            normals: Vec::new(),
            colors: Vec::new(),
            corner_uvs: Vec::new(),
        };
        mesh.validate(limits)?;
        let mut entity = Entity::new(
            "T-Spline Plane",
            Geometry::Mesh(mesh),
            self.document().current_layer,
        );
        if entity.attributes.layer.is_some() {
            entity.attributes.color = None;
        }
        entity.extensions.insert(
            TSPLINE_BOX_CAGE_SLOT.into(),
            Extension::new(1, lamynus_core::model::TSPLINE_BOX_METADATA)?,
        );
        let id = entity.id;
        self.publish_request_with_selection(
            TransactionRequest::new(
                "T-Spline Plane",
                vec![Mutation::Insert {
                    document: self.document,
                    entity,
                }],
            ),
            Some(&[id]),
        )
    }

    pub(crate) fn tspline_component_kind(&self) -> Option<lamynus_scene::scene::PickKind> {
        use lamynus_scene::scene::PickKind;
        let epoch = self.coordinator.epoch();
        let kind = |p: &super::SelectedSubobject| {
            if !p.path.is_empty()
                || p.world_epoch != epoch
                || !self
                    .document()
                    .entities
                    .get(&p.root)
                    .is_some_and(lamynus_core::model::is_tspline_box_cage)
            {
                return None;
            }
            match p.subset {
                Subelement::MeshVertex(_) => Some(PickKind::Vertex),
                Subelement::MeshEdge { .. } => Some(PickKind::Edge),
                Subelement::MeshFace(_) => Some(PickKind::Face),
                _ => None,
            }
        };
        let (first, rest) = self.subselection().split_first()?;
        let first = kind(first)?;
        rest.iter().all(|p| kind(p) == Some(first)).then_some(first)
    }

    pub fn tspline_faces_selected(&self) -> bool {
        self.tspline_component_kind() == Some(lamynus_scene::scene::PickKind::Face)
            || self.from_lines_faces_selected()
    }

    pub(crate) fn from_lines_faces_selected(&self)->bool {
        !self.subselection().is_empty() && self.subselection().iter().all(|p|{
            p.path.is_empty() && p.world_epoch==self.coordinator.epoch() && matches!(p.subset,Subelement::MeshFace(_))
                && self.document().entities.get(&p.root).is_some_and(|e|e.extension(lamynus_core::model::TSPLINE_FROM_LINES_SLOT).is_some() || lamynus_core::model::is_tspline_box_cage(e))
        })
    }

    pub fn cage_paint_mode(&self) -> Option<lamynus_scene::scene::PickKind> {
        self.cage_paint_mode
            .filter(|(doc, _)| *doc == self.document)
            .map(|(_, kind)| kind)
    }

    pub(super) fn toggle_cage_paint(&mut self) -> Result<()> {
        if self.cage_paint_mode().is_some() {
            self.cage_paint_mode = None;
            self.addon_messages.push("Paint Selection off".into());
        } else {
            let kind = self
                .tspline_component_kind()
                .ok_or(Error::Invalid("Select T-Spline components to paint"))?;
            self.cage_paint_mode = Some((self.document, kind));
            self.addon_messages.push(
                "Paint Selection on. Drag across components to add them. Esc finishes.".into(),
            );
        }
        Ok(())
    }

    pub(super) fn cage_selection_reason(&self, op: Operation) -> Option<&'static str> {
        use lamynus_scene::scene::PickKind;
        match (op, self.tspline_component_kind()) {
            (Operation::Ring, Some(PickKind::Edge)) => None,
            (Operation::Ring, _) => Some("Select T-Spline edges"),
            (Operation::Loop, Some(PickKind::Face | PickKind::Vertex))
                if self.subselection().len() < 2 =>
            {
                Some("Select two adjacent T-Spline faces or vertices")
            }
            (_, Some(_)) => None,
            _ => Some("Select T-Spline components"),
        }
    }

    pub(crate) fn select_cage_components(&mut self, operation: Operation) -> Result<()> {
        if let Some(reason) = self.cage_selection_reason(operation) {
            return Err(Error::Invalid(reason));
        }
        let scene = self
            .scene
            .as_ref()
            .ok_or(Error::Missing("T-Spline scene"))?;
        let mut owners = BTreeMap::new();
        for pick in self.subselection() {
            let key = cage_component(&pick.subset).ok_or(Error::Invalid("T-Spline component"))?;
            // All keys were validated on entry. For the same immutable source publication
            // a second visibility/path lookup or linear search of display edges is redundant.
            match owners.entry(pick.root) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    pick.validate(scene, self.coordinator.epoch())?;
                    entry.insert((pick.clone(), BTreeSet::from([key])));
                }
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    let (seed, selected) = entry.get_mut();
                    if seed.source != pick.source || seed.world_epoch != pick.world_epoch {
                        return Err(Error::Stale("T-Spline selection"));
                    }
                    selected.insert(key);
                }
            }
        }
        let mut additions = Vec::new();
        let mut results = BTreeMap::new();
        for (id, (seed, original)) in owners {
            let Geometry::Mesh(mesh) = &self.document().entities[&id].geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let corners = mesh
                .faces
                .len()
                .checked_mul(4)
                .ok_or(Error::Overflow("cage adjacency"))?;
            Usage::array::<[u8; 192]>(corners)?.check(self.coordinator.limits())?;
            let selected =
                lamynus_addon_geom::subd::selection::select(&mesh.faces, &original, operation)
                    .map_err(Error::Invalid)?;
            additions
                .try_reserve(selected.difference(&original).count())
                .map_err(|_| Error::Budget("cage selection"))?;
            for key in selected.difference(&original) {
                let subset = match *key {
                    Component::Face(f) => Subelement::MeshFace(
                        u32::try_from(f).map_err(|_| Error::Overflow("face index"))?,
                    ),
                    Component::Vertex(v) => Subelement::MeshVertex(v),
                    Component::Edge((a, b)) => Subelement::MeshEdge { a, b },
                };
                additions.push(super::SelectedSubobject {
                    subset,
                    ..seed.clone()
                });
            }
            results.insert(id, selected);
        }
        self.update_cage_subselection(additions, |pick| {
            cage_component(&pick.subset).is_some_and(|key| {
                results
                    .get(&pick.root)
                    .is_some_and(|set| set.contains(&key))
            })
        })
    }

    /// The Hub's region selection (box, lasso, brush): `parts` are cage points, edges or faces
    /// of root cages, found by the window from what is drawn. `Add` keeps the picks there are,
    /// `Remove` takes these away, `Replace` leaves only these.
    pub(crate) fn set_cage_parts(&mut self, parts: &[(ObjectId, Subelement)], change: super::GripPick) -> Result<()> {
        let scene = self.scene.as_ref().ok_or(Error::Missing("T-Spline scene"))?;
        let mut refs = Vec::new();
        refs.try_reserve_exact(parts.len()).map_err(|_| Error::Budget("cage selection"))?;
        for (root, subset) in parts {
            let Some(object) = scene.objects.iter().find(|o| o.root == *root && o.path.is_empty()) else {
                continue;
            };
            if !self.document().entities.get(root).is_some_and(lamynus_core::model::is_tspline_box_cage) {
                continue;
            }
            let reference = super::SelectedSubobject {
                root: *root,
                path: Vec::new(),
                subset: subset.clone(),
                source: object.source,
                world_epoch: scene.epoch,
            };
            if reference.validate(scene, self.coordinator.epoch()).is_ok() {
                refs.push(reference);
            }
        }
        let same = |a: &super::SelectedSubobject, b: &super::SelectedSubobject| {
            a.root == b.root && a.path == b.path && a.subset == b.subset
        };
        match change {
            super::GripPick::Add => {
                let fresh: Vec<_> = refs.into_iter().filter(|r| !self.subselection().iter().any(|o| same(o, r))).collect();
                self.update_cage_subselection(fresh, |_| true)
            }
            super::GripPick::Remove => self.update_cage_subselection(Vec::new(), |p| !refs.iter().any(|r| same(p, r))),
            super::GripPick::Replace => {
                let keep = refs.clone();
                let fresh: Vec<_> = refs.into_iter().filter(|r| !self.subselection().iter().any(|o| same(o, r))).collect();
                self.update_cage_subselection(fresh, |p| keep.iter().any(|r| same(p, r)))
            }
        }
    }

    pub(super) fn edit_tspline_faces(&mut self, side: lamynus_core::top11::MeshFaceSide) -> Result<()> {
        use lamynus_core::top11::{MeshFaceSide, mesh_face_subset};
        if !self.tspline_faces_selected() {
            return Err(Error::Invalid("select T-Spline control faces"));
        }
        let scene = self
            .scene
            .as_ref()
            .ok_or(Error::Missing("T-Spline scene"))?;
        let mut by_owner = BTreeMap::<ObjectId, BTreeSet<u32>>::new();
        for pick in self.subselection() {
            pick.validate(scene, self.coordinator.epoch())?;
            let Subelement::MeshFace(face) = pick.subset else {
                return Err(Error::Invalid("T-Spline face"));
            };
            by_owner.entry(pick.root).or_default().insert(face);
        }
        let mut mutations = Vec::new();
        let mut selected = Vec::new();
        for (id, faces) in by_owner {
            let entity = &self.document().entities[&id];
            if !self
                .document()
                .permissions_for_entity(entity, false)?
                .editable
            {
                return Err(Error::Permission("T-Spline cage"));
            }
            let Geometry::Mesh(mesh) = &entity.geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let limits = self.coordinator.limits();
            let source = self.document().stamp(id)?;
            let mut extensions = entity.extensions.clone();
            let new_mesh=if entity.extension(lamynus_core::model::TSPLINE_FROM_LINES_SLOT).is_some() {
                super::from_lines::face_subset(entity,&faces,side,limits)?.map(|(mesh,ext)|{
                    extensions.insert(lamynus_core::model::TSPLINE_FROM_LINES_SLOT.into(),ext);
                    mesh
                })
            } else {
                let texture = lamynus_core::rhino_semantics::mesh_uv_of(entity, limits)?;
                mesh_face_subset(mesh,&faces,side,texture,limits)?.map(|part|->Result<Mesh>{
                    if let Some(uv)=part.uv {extensions.insert(MESH_UV_EXTENSION_SLOT.into(),uv.to_extension()?);}
                    Ok(part.mesh)
                }).transpose()?
            };
            let Some(new_mesh)=new_mesh else {
                mutations.push(Mutation::Delete { source });
                continue;
            };
            let geometry = Geometry::Mesh(new_mesh);
            match side {
                MeshFaceSide::Remaining => {
                    if extensions != entity.extensions {
                        mutations.push(Mutation::Extensions { source, extensions });
                    }
                    mutations.push(Mutation::Geometry { source, geometry });
                }
                MeshFaceSide::Selected => {
                    let mut copy = Entity::new(&entity.label, geometry, entity.attributes.layer);
                    copy.placement = entity.placement;
                    copy.attributes = entity.attributes.clone();
                    copy.extensions = extensions;
                    selected.push(copy.id);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity: copy,
                    });
                }
            }
        }
        let label = match side {
            MeshFaceSide::Selected => "Duplicate Face(s)",
            MeshFaceSide::Remaining => "Delete Face(s)",
        };
        self.publish_request_with_selection(
            TransactionRequest::new(label, mutations),
            Some(&selected),
        )?;
        self.clear_subselection();
        Ok(())
    }

    /// Delete on picked cage points or edges (T-Splines): a point takes every face around it
    /// (the smooth surface opens a round hole); edges that close a face take that face, and
    /// any other picked edge takes the faces along it.
    fn delete_cage_points_edges(&mut self) -> Result<bool> {
        let picks: Vec<_> = self.subselection().to_vec();
        if picks.iter().all(|p| matches!(p.subset, Subelement::MeshFace(_)))
            || picks.iter().any(|p| !matches!(p.subset,
                Subelement::MeshFace(_) | Subelement::MeshVertex(_) | Subelement::MeshEdge { .. }))
        {
            return Ok(false);
        }
        let scene = self.scene.as_ref().ok_or(Error::Missing("T-Spline scene"))?;
        for pick in &picks {
            pick.validate(scene, self.coordinator.epoch())?;
        }
        let mut owners = BTreeMap::<ObjectId, (BTreeSet<u32>, BTreeSet<u32>, BTreeSet<(u32, u32)>)>::new();
        for pick in &picks {
            let e = owners.entry(pick.root).or_default();
            match pick.subset {
                Subelement::MeshFace(f) => { e.0.insert(f); }
                Subelement::MeshVertex(v) => { e.1.insert(v); }
                Subelement::MeshEdge { a, b } => { e.2.insert((a.min(b), a.max(b))); }
                _ => {}
            }
        }
        let mut mutations = Vec::new();
        for (id, (faces, verts, edges)) in owners {
            let entity = &self.document().entities[&id];
            if !lamynus_core::model::is_tspline_box_cage(entity) {
                return Ok(false);
            }
            if !self.document().permissions_for_entity(entity, false)?.editable {
                return Err(Error::Permission("T-Spline cage"));
            }
            let Geometry::Mesh(mesh) = &entity.geometry else {
                return Err(Error::Invalid("T-Spline cage"));
            };
            let source = self.document().stamp(id)?;
            match cage_delete_parts(mesh, &faces, &verts, &edges) {
                None => mutations.push(Mutation::Delete { source }),
                Some((new_mesh, remap)) => {
                    // The point / face layout changed: an old texture mapping no longer fits.
                    let mut extensions = entity.extensions.clone();
                    extensions.remove(MESH_UV_EXTENSION_SLOT);
                    if let Some(ext) = extensions.get_mut(TSPLINE_BOX_CAGE_SLOT) {
                        remap_cage_sharpness(ext, &remap, &new_mesh)?;
                    }
                    if extensions != entity.extensions {
                        mutations.push(Mutation::Extensions { source, extensions });
                    }
                    mutations.push(Mutation::Geometry { source, geometry: Geometry::Mesh(new_mesh) });
                }
            }
        }
        self.publish_request_with_selection(TransactionRequest::new("Delete", mutations), None)?;
        self.clear_subselection();
        Ok(true)
    }

    pub(crate) fn delete_current_selection(&mut self) -> Result<()> {
        if self.delete_cage_points_edges()? {
            return Ok(());
        }
        if self.subselection().iter().any(|pick| {
            self.document()
                .entities
                .get(&pick.root)
                .is_some_and(|e|lamynus_core::model::is_tspline_box_cage(e) || e.extension(lamynus_core::model::TSPLINE_FROM_LINES_SLOT).is_some())
        }) {
            return self.edit_tspline_faces(lamynus_core::top11::MeshFaceSide::Remaining);
        }
        self.delete_objects(&self.selected_ordered()).map(|_| ())
    }
}
