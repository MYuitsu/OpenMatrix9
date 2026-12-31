// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 1 pp. 108–109. Classify source topology, draw the existing display segments.
use super::{CommandContext, Controller};
use lamynus_core::{
    Error, Result,
    geometry::{Geometry, Point3},
    identity::ObjectId,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Edge {
    faces: usize,
    pub lines: Vec<[Point3; 2]>,
}

pub(crate) struct Analysis {
    pub context: CommandContext,
    ids: BTreeSet<ObjectId>,
    edges: Vec<Edge>,
    pub mode: &'static str,
    pub rgb: [u8; 3],
    index: usize,
}

impl Analysis {
    pub fn visible(&self) -> impl Iterator<Item = &Edge> {
        self.edges.iter().filter(|e| match self.mode {
            "Naked" => e.faces == 1,
            "NonManifold" => e.faces > 2,
            _ => true,
        })
    }
}

impl Controller {
    pub(super) fn inspect_edges(&mut self, ids: BTreeSet<ObjectId>) -> Result<()> {
        if ids.is_empty() {
            self.edge_analysis = None;
            return Ok(());
        }
        let mut edges = Vec::new();
        // Bound temporary adjacency, retained display data and per-frame projection work.
        let mut remaining = 100_000usize;
        let mut charge = |count: usize| -> Result<()> {
            remaining = remaining
                .checked_sub(count)
                .ok_or(Error::Budget("edge analysis display"))?;
            Ok(())
        };
        for id in &ids {
            let entity = self
                .document()
                .entities
                .get(id)
                .ok_or(Error::Stale("edge source"))?;
            let t = entity.placement;
            match &entity.geometry {
                Geometry::Brep(_) => {
                    let scene = self.scene.as_ref().filter(|s| s.epoch == self.coordinator.epoch())
                        .ok_or(Error::Stale("edge analysis scene"))?;
                    let object = scene.objects.iter().find(|obj| obj.root == *id && obj.leaf == *id)
                        .ok_or(Error::Missing("edge analysis display"))?;
                    let display = object.pick_brep_display(entity)?.ok_or(Error::Stale("edge analysis display"))?;
                    charge(display.segments.len())?;
                    charge(display.topology.edges.len())?;
                    let mut group: Vec<_> = display
                        .topology
                        .edges
                        .iter()
                        .map(|_| Edge {
                            faces: 0,
                            lines: vec![],
                        })
                        .collect();
                    for &[_, i] in &display.topology.face_edges {
                        group
                            .get_mut(i as usize)
                            .ok_or(Error::Invalid("face edge"))?
                            .faces += 1;
                    }
                    for &[a, b, i] in &display.segments {
                        let point = |j: u32| {
                            t.point(
                                *display
                                    .points
                                    .get(j as usize)
                                    .ok_or(Error::Invalid("edge point"))?,
                            )
                        };
                        group
                            .get_mut(i as usize)
                            .ok_or(Error::Invalid("edge index"))?
                            .lines
                            .push([point(a)?, point(b)?]);
                    }
                    edges.extend(group.into_iter().filter(|e| !e.lines.is_empty()));
                }
                Geometry::Mesh(mesh) => {
                    let mut uses = BTreeMap::new();
                    for face in &mesh.faces {
                        charge(face.len())?;
                        for i in 0..face.len() {
                            let (a, b) = (face[i], face[(i + 1) % face.len()]);
                            *uses.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                        }
                    }
                    for ((a, b), faces) in uses {
                        edges.push(Edge {
                            faces,
                            lines: vec![[
                                t.point(mesh.vertices[a as usize])?,
                                t.point(mesh.vertices[b as usize])?,
                            ]],
                        });
                    }
                }
                Geometry::Surface(_) => {
                    for span in super::surface_edge::spans(entity, self.coordinator.limits(), &mut charge)? {
                        let lines = span.points.windows(2).map(|p|[p[0],p[1]]).collect();
                        edges.push(Edge { faces: 1, lines });
                    }
                }
                _ => return Err(Error::Unsupported("select a surface, BRep or mesh")),
            }
        }
        let old = self.edge_analysis.as_ref();
        self.edge_analysis = Some(Analysis {
            context: self.context(),
            ids,
            edges,
            index: 0,
            mode: old.map_or("AllEdges", |s| s.mode),
            rgb: old.map_or([255, 45, 180], |s| s.rgb),
        });
        Ok(())
    }

    pub(crate) fn edge_option(&mut self, name: &str) -> Result<()> {
        if name.eq_ignore_ascii_case("Close") {
            self.edge_analysis = None;
            return Ok(());
        }
        let state = self
            .edge_analysis
            .as_ref()
            .ok_or(Error::Missing("Edge Analysis"))?;
        self.validate_context(&state.context)?;
        let key = name.to_ascii_lowercase();
        if matches!(key.as_str(), "add" | "remove") {
            if self.selection.is_empty() {
                return Err(Error::Missing("select objects first"));
            }
            let ids = if key == "add" {
                &state.ids | &self.selection
            } else {
                &state.ids - &self.selection
            };
            return self.inspect_edges(ids);
        }
        if let Some(mode) = ["Naked", "NonManifold", "AllEdges"]
            .into_iter()
            .find(|s| s.eq_ignore_ascii_case(name))
        {
            let state = self.edge_analysis.as_mut().unwrap();
            state.mode = mode;
            state.index = 0;
            return Ok(());
        }
        let n = state.visible().count();
        if n == 0 {
            return Err(Error::Missing("matching edges"));
        }
        if key == "mark" {
            let points = state
                .visible()
                .map(|e| ("Edge mark", Geometry::Point(e.lines[0][0])))
                .collect();
            self.commit_geometries("ShowEdges", "Mark edges", points)?;
            self.edge_analysis = None;
            return Ok(());
        }
        let index = match key.as_str() {
            "all" | "current" => state.index,
            "next" => (state.index + 1) % n,
            "previous" => (state.index + n - 1) % n,
            _ => return Err(Error::Invalid("Edge Analysis option")),
        };
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for (_, edge) in state
            .visible()
            .enumerate()
            .filter(|(i, _)| key == "all" || *i == index)
        {
            for p in edge.lines.iter().flatten() {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        let center = std::array::from_fn(|i| (hi[i] + lo[i]) * 0.5);
        let radius = (0..3)
            .map(|i| (hi[i] - center[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        let view = self
            .workspace
            .views
            .get_mut(&self.workspace.active)
            .ok_or(Error::Missing("active view"))?;
        view.camera.fit_bounds(center, radius.max(0.01), 1., 1.2)?;
        self.edge_analysis.as_mut().unwrap().index = index;
        Ok(())
    }
}
