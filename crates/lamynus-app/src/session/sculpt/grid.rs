// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_grid::{self, GridSurface};

pub(super) fn sample_surface(
    surface: &lamynus_core::geometry::NurbsSurface,
    limits: &lamynus_core::budget::Limits,
) -> Result<Option<Mesh>> {
    let evaluate = lamynus_core::surface_kernel::point_evaluator(surface, limits)?;
    let [nu, nv] = surface.size.map(|n| n.clamp(33, 129));
    let param = |axis: usize, k: usize, n: usize| {
        let [a, b] = surface.domain[axis];
        if k + 1 == n {
            b
        } else {
            (a + (b - a) * (k as f64 / (n - 1) as f64)).clamp(a, b)
        }
    };
    let mut vertices = Vec::with_capacity(nu * nv);
    let mut faces = Vec::with_capacity((nu - 1) * (nv - 1));
    let mut distinct = std::collections::BTreeSet::new();
    for i in 0..nu {
        for j in 0..nv {
            let v = if surface.reversed { nv - 1 - j } else { j };
            let p = evaluate(param(0, i, nu), param(1, v, nv))?;
            if !distinct.insert(p.map(|v| if v == 0. { 0 } else { v.to_bits() })) {
                // Closed seam or collapsed pole. Keep the welded CAD path.
                return Ok(None);
            }
            vertices.push(p);
            if i + 1 < nu && j + 1 < nv {
                let a = i * nv + j;
                faces.push(vec![
                    a as u32,
                    (a + nv) as u32,
                    (a + nv + 1) as u32,
                    (a + 1) as u32,
                ]);
            }
        }
    }
    let mesh = Mesh {
        vertices,
        faces,
        colors: vec![],
        normals: vec![],
        corner_uvs: vec![],
    };
    Ok(mesh.validate(limits).ok().map(|_| mesh))
}

#[derive(Clone, Copy)]
pub(crate) struct GridCheck {
    source: SourceStamp,
    pub size: [usize; 2],
    pub bound_mm: f64,
    pub worst_cell: [usize; 2],
}

impl Controller {
    fn with_sculpt_grid<T>(
        &self,
        f: impl FnOnce(SourceStamp, GridSurface) -> Result<T>,
    ) -> Result<T> {
        if self.is_running() || self.sculpt_finishing() || self.sculpt_preview.is_some() {
            return Err(Error::Busy);
        }
        let w = self
            .sculpt_work
            .as_ref()
            .ok_or(Error::Missing("active mesh"))?;
        if w.index != w.levels.lower.len()
            || self
                .sculpt_density_info()
                .is_none_or(|info| info.4 || info.6)
        {
            return Err(Error::Invalid("Requires the highest fixed mesh level"));
        }
        let object = self.sculpt_object(&w.source)?;
        let Geometry::Mesh(mesh) = &self.document().resolve(&w.source)?.geometry else {
            return Err(Error::Invalid("NURBS source mesh"));
        };
        if mesh.vertices.len() > sculpt_grid::MAX_GRID_POLES {
            return Err(Error::Budget("NURBS grid size"));
        }
        let _memory = self.sculpt_memory(4096 + mesh.vertices.len() as u64 * 1024)?;
        let grid = sculpt_grid::reconstruct(mesh, object.transform, self.coordinator.limits())?;
        f(w.source, grid)
    }
    pub(crate) fn check_sculpt_grid(&self) -> Result<GridCheck> {
        self.with_sculpt_grid(|source, grid| {
            Ok(GridCheck {
                source,
                size: grid.surface.size,
                bound_mm: grid.bound_mm,
                worst_cell: grid.worst_cell,
            })
        })
    }
    pub(crate) fn grid_current(&self, check: GridCheck) -> bool {
        self.sculpt_work
            .as_ref()
            .is_some_and(|w| w.source == check.source)
            && self.sculpt_object(&check.source).is_ok()
    }
    pub(crate) fn create_sculpt_surface(&mut self, check: GridCheck, tolerance: f64) -> Result<()> {
        if !self.grid_current(check) {
            return Err(Error::Stale("NURBS grid check"));
        }
        if !tolerance.is_finite() || tolerance <= 0. {
            return Err(Error::Invalid("NURBS tolerance"));
        }
        let edits = self.with_sculpt_grid(|source, grid| {
            if grid.bound_mm > tolerance {
                return Err(Error::Invalid("grid deviation exceeds tolerance"));
            }
            let original = self.document().resolve(&source)?;
            let mut copy = Entity::new(
                format!("{} · Grid NURBS", original.label),
                Geometry::Surface(grid.surface),
                original.attributes.layer,
            );
            copy.placement = original.placement;
            copy.attributes = original.attributes.clone();
            let mut hidden = original.attributes.clone();
            hidden.hidden = true;
            Ok(vec![
                Mutation::Insert {
                    document: self.document().id,
                    entity: copy,
                },
                Mutation::Attributes {
                    source,
                    attributes: hidden,
                },
            ])
        })?;
        self.commit_utility_mutations("Sculpt grid to NURBS", edits)?;
        self.end_sculpt_work();
        Ok(())
    }
}
