// SPDX-License-Identifier: LGPL-2.1-or-later
//! Utilities, Book 1 p.105. Capture only editable top-level meshes.
use super::{CommandContext, Controller, Mutation, measure::MeasurementLabel};
use lamynus_core::{
    Error, Result,
    geometry::{Geometry, Point3},
    identity::ObjectId,
    mesh_repair::boundaries,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mode {
    Hole,
    Vertices,
    Naked,
    Distance,
}
pub(crate) struct Target {
    pub id: ObjectId,
    pub points: Vec<Point3>,
    pub edges: Vec<[u32; 2]>,
}
pub(crate) struct MeshEdit {
    pub context: CommandContext,
    pub targets: Vec<Target>,
    pub mode: Mode,
    pub picks: BTreeSet<(ObjectId, u32)>,
}
impl MeshEdit {
    pub fn prompt(&self) -> String {
        match self.mode {
            Mode::Hole => "FillMeshHole — Select a mesh hole boundary".into(),
            Mode::Distance => {
                "AlignMeshVertices — Distance to adjust in mm (move to group mean)".into()
            }
            Mode::Vertices | Mode::Naked => format!(
                "AlignMeshVertices — {} selected. Pick {} then Enter (Vertices NakedEdges)",
                self.picks.len(),
                if self.mode == Mode::Vertices {
                    "vertices"
                } else {
                    "naked edges"
                }
            ),
        }
    }
}
impl Controller {
    pub(super) fn begin_mesh_edit(&mut self, hole: bool) -> Result<()> {
        let scene = self
            .scene()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("mesh display"))?;
        let mut targets = vec![];
        let mut remaining = 200_000usize;
        for obj in &scene.objects {
            if !obj.visible
                || !obj.editable
                || obj.root != obj.leaf
                || (!self.selection.is_empty() && !self.selection.contains(&obj.root))
            {
                continue;
            }
            let Some(entity) = self.document().entities.get(&obj.root) else {
                continue;
            };
            let Geometry::Mesh(m) = &entity.geometry else {
                continue;
            };
            remaining = remaining
                .checked_sub(m.vertices.len() + 4 * m.faces.len())
                .ok_or(Error::Budget("mesh picking"))?;
            let mut edges = vec![];
            for ring in boundaries::rings(m, self.coordinator.limits())? {
                for i in 0..ring.len() {
                    edges.push([ring[i].0, ring[(i + 1) % ring.len()].0]);
                }
            }
            if hole && edges.is_empty() {
                continue;
            }
            let points = m
                .vertices
                .iter()
                .map(|&p| entity.placement.point(p))
                .collect::<Result<_>>()?;
            targets.push(Target {
                id: obj.root,
                points,
                edges,
            });
        }
        if targets.is_empty() {
            return Err(Error::Missing("editable mesh with eligible components"));
        }
        self.mesh_edit = Some(MeshEdit {
            context: self.context(),
            targets,
            mode: if hole { Mode::Hole } else { Mode::Vertices },
            picks: BTreeSet::new(),
        });
        Ok(())
    }
    pub(crate) fn pick_mesh_component(&mut self, id: ObjectId, pair: [u32; 2]) -> Result<()> {
        let edit = self
            .mesh_edit
            .as_ref()
            .ok_or(Error::Missing("mesh command"))?;
        self.validate_context(&edit.context)?;
        let target = edit
            .targets
            .iter()
            .find(|o| o.id == id)
            .ok_or(Error::Missing("mesh"))?;
        let vertex = pair[0] == pair[1] && (pair[0] as usize) < target.points.len();
        if !(match edit.mode {
            Mode::Vertices => vertex,
            Mode::Hole | Mode::Naked => target.edges.contains(&pair),
            Mode::Distance => false,
        }) {
            return Err(Error::Invalid("mesh component"));
        }
        if edit.mode == Mode::Hole {
            return self.fill_mesh_holes(Some((id, pair)));
        }
        let edit = self.mesh_edit.as_mut().unwrap();
        let remove = pair.iter().all(|&i| edit.picks.contains(&(id, i)));
        for i in pair {
            if remove {
                edit.picks.remove(&(id, i));
            } else {
                edit.picks.insert((id, i));
            }
        }
        Ok(())
    }
    pub(super) fn submit_mesh_edit(&mut self, text: &str) -> Result<()> {
        let edit = self
            .mesh_edit
            .as_ref()
            .ok_or(Error::Missing("mesh command"))?;
        self.validate_context(&edit.context)?;
        let key = text.trim_start_matches('_').to_ascii_lowercase();
        if matches!(key.as_str(), "cancel" | "esc") {
            self.mesh_edit = None;
            return Ok(());
        }
        if edit.mode == Mode::Hole {
            return Err(Error::Missing("pick a mesh hole boundary"));
        }
        if edit.mode != Mode::Distance {
            let mode = match key.as_str() {
                "vertices" | "selectvertices" => Mode::Vertices,
                "nakededges" | "selectnakededges" => Mode::Naked,
                "" if edit.picks.len() >= 2 => Mode::Distance,
                _ => return Err(Error::Missing("pick at least two mesh vertices")),
            };
            self.mesh_edit.as_mut().unwrap().mode = mode;
            return Ok(());
        }
        let distance = key
            .strip_prefix("distance=")
            .unwrap_or(&key)
            .parse::<f64>()
            .map_err(|_| Error::Invalid("distance to adjust"))?;
        let selected: Vec<_> = edit
            .picks
            .iter()
            .map(|&(id, index)| {
                let object = edit.targets.iter().find(|t| t.id == id).unwrap();
                object.points[index as usize]
            })
            .collect();
        let moved = boundaries::aligned(&selected, distance)?;
        let mut edits = std::collections::BTreeMap::new();
        for ((&(id, i), old), p) in edit.picks.iter().zip(selected).zip(moved) {
            if old == p {
                continue;
            }
            edits.entry(id).or_insert_with(Vec::new).push((i, p));
        }
        let mut mutations = vec![];
        let mut count = 0;
        for (id, changes) in edits {
            let e = &self.document().entities[&id];
            let Geometry::Mesh(m) = &e.geometry else {
                return Err(Error::Invalid("mesh"));
            };
            let inverse = lamynus_core::top11::inverse_affine(e.placement)?;
            let mut out = m.clone();
            for (idx, p) in changes {
                out.vertices[idx as usize] = inverse.point(p)?;
                count += 1;
            }
            boundaries::check_alignment(m, &out)?;
            lamynus_core::sculpt_levels::refresh_normals(&mut out);
            mutations.push(Mutation::Geometry {
                source: self.document().stamp(id)?,
                geometry: Geometry::Mesh(out),
            });
        }
        if count == 0 {
            return Err(Error::Missing("no vertices within adjustment distance"));
        }
        self.commit_utility_mutations("AlignMeshVertices", mutations)?;
        self.remember_feature("MeshMeshRepairToolsAlignMeshVertices");
        self.mesh_report(format!("{count} vertices aligned"));
        Ok(())
    }
    fn mesh_report(&mut self, text: String) {
        self.mesh_edit = None;
        self.last_measurement = Some(MeasurementLabel {
            text,
            selection_revision: self.selection_revision,
        });
    }
    pub(super) fn fill_mesh_holes(&mut self, single: Option<(ObjectId, [u32; 2])>) -> Result<()> {
        let limits = self.coordinator.limits();
        let tol = self.document().effective_tolerance()?.absolute_mm;
        let ids = single
            .map(|(id, _)| vec![id])
            .unwrap_or_else(|| self.selection.iter().copied().collect());
        let (mut filled, mut skipped, mut work) = (0, 0, 0);
        let mut mutations = Vec::new();
        let mut budget = lamynus_core::budget::Usage::default();
        for id in ids {
            let entity = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Stale("mesh"))?;
            let Geometry::Mesh(m) = &entity.geometry else {
                continue;
            };
            if !self.document().permissions(id, false)?.editable {
                return Err(Error::Invalid("locked mesh"));
            }
            budget.add(m.validate(limits)?, limits)?;
            let out = boundaries::cap(
                m,
                entity.placement,
                single.map(|p| p.1),
                tol,
                limits,
                &mut work,
            )?;
            skipped += out.skipped;
            if out.filled == 0 {
                continue;
            }
            filled += out.filled;
            let source = self.document().stamp(id)?;
            if let Some(mut uv) = lamynus_core::rhino_semantics::mesh_uv_of(entity, limits)?
                && !uv.corners.is_empty()
            {
                let existing = uv.corners.len();
                if existing != m.faces.iter().map(Vec::len).sum::<usize>() {
                    return Err(Error::Invalid("mesh UV corner count"));
                }
                for i in out.source_corners {
                    uv.corners.push(uv.corners[i]);
                }
                let mut extensions = entity.extensions.clone();
                extensions.insert(
                    lamynus_core::model::MESH_UV_EXTENSION_SLOT.to_string(),
                    uv.to_extension()?,
                );
                mutations.push(Mutation::Extensions {
                    source: source.clone(),
                    extensions,
                });
            }
            mutations.push(Mutation::Geometry {
                source,
                geometry: Geometry::Mesh(out.mesh),
            });
        }
        if filled == 0 {
            return Err(Error::Missing("no simple planar mesh holes to fill"));
        }
        self.commit_utility_mutations(
            if single.is_some() {
                "FillMeshHole"
            } else {
                "FillMeshHoles"
            },
            mutations,
        )?;
        self.remember_feature(if single.is_some() {
            "MeshMeshRepairToolsFillHole"
        } else {
            "MeshMeshRepairToolsFillHoles"
        });
        self.mesh_report(format!(
            "{filled} mesh holes filled, {skipped} boundaries skipped"
        ));
        Ok(())
    }
}
