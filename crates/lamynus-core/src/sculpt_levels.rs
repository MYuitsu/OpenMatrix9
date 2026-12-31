// SPDX-License-Identifier: LGPL-2.1-or-later
//! Polygon subdivision and transport of sculpt detail between working levels.
use crate::{
    Error, Result,
    budget::Limits,
    geometry::{Mesh, Point3, quad_diagonal_ac},
    model::Extension,
    transaction::Cancellation,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const SLOT: &str = "lamynus.sculpt.levels";
pub const DYNAMIC_SLOT: &str = "lamynus.sculpt.dynamic";
mod coarse;
pub use coarse::coarse_level;
mod dynamic;
#[cfg(test)]
mod tests;
pub use dynamic::{dynamic_triangles, remesh_mirrored_patch, remesh_owned_patch, remesh_patch};

pub fn add(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn sub(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn mul(a: Point3, k: f64) -> Point3 {
    a.map(|v| v * k)
}
pub fn dot(a: Point3, b: Point3) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
pub fn cross(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalized(a: Point3) -> Option<Point3> {
    let len = dot(a, a).sqrt();
    (len.is_finite() && len > 1e-15).then(|| mul(a, 1. / len))
}
pub fn edge(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}
fn center<const N: usize>(points: impl Iterator<Item = [f64; N]>, n: usize) -> [f64; N] {
    let mut sum = [0.; N];
    for p in points {
        for (v, x) in sum.iter_mut().zip(p) {
            *v += x / n as f64
        }
    }
    sum
}
fn face_frame(mesh: &Mesh, index: usize) -> Result<[Point3; 3]> {
    let f = mesh
        .faces
        .get(index)
        .ok_or(Error::Invalid("sculpt parent face"))?;
    let p = mesh.vertices[f[0] as usize];
    let x = normalized(sub(mesh.vertices[f[1] as usize], p))
        .ok_or(Error::Invalid("collapsed sculpt parent edge"))?;
    let z = normalized(cross(x, sub(mesh.vertices[*f.last().unwrap() as usize], p)))
        .ok_or(Error::Invalid("collapsed sculpt parent face"))?;
    Ok([x, cross(z, x), z])
}
pub fn refresh_normals(mesh: &mut Mesh) {
    if mesh.normals.is_empty() {
        return;
    }
    let mut normals = vec![[0.; 3]; mesh.vertices.len()];
    for f in &mesh.faces {
        for i in 1..f.len() - 1 {
            let ids = [f[0], f[i], f[i + 1]];
            let [a, b, c] = ids.map(|v| mesh.vertices[v as usize]);
            let n = cross(sub(b, a), sub(c, a));
            for id in ids {
                normals[id as usize] = add(normals[id as usize], n)
            }
        }
    }
    for (i, n) in normals.into_iter().enumerate() {
        mesh.normals[i] = normalized(n).unwrap_or([0., 0., 1.])
    }
}

pub fn triangles(mesh: &Mesh) -> Result<Vec<([u32; 3], u32)>> {
    let mut out = Vec::with_capacity(crate::mesh_repair::reduction::triangle_count(mesh));
    for (i, f) in mesh.faces.iter().enumerate() {
        let mut put = |tri| out.push((tri, i as u32));
        match *f.as_slice() {
            [a, b, c] => put([a, b, c]),
            [a, b, c, d] => {
                if quad_diagonal_ac([a, b, c, d].map(|v| mesh.vertices[v as usize]))? {
                    put([a, b, c]);
                    put([a, c, d])
                } else {
                    put([a, b, d]);
                    put([b, c, d])
                }
            }
            _ => return Err(Error::Invalid("sculpt polygon")),
        }
    }
    Ok(out)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub mesh: Mesh,
    pub rounded: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imported: Vec<Binding>,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Binding {
    pub face: u32,
    pub ids: [u32; 3],
    pub weights: [f64; 3],
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Levels {
    pub lower: Vec<Level>,
}
impl Levels {
    pub fn decode(ext: Option<&Extension>, limits: &Limits) -> Result<Self> {
        let Some(e) = ext else {
            return Ok(Self::default());
        };
        if e.version != 1 || e.payload.len() as u64 > limits.max_bytes {
            return Err(Error::Invalid("sculpt level version or size"));
        }
        let levels: Self =
            serde_json::from_str(&e.payload).map_err(|_| Error::Invalid("sculpt levels"))?;
        if levels.lower.len() > limits.max_depth {
            return Err(Error::Budget("sculpt levels"));
        }
        let mut usage = crate::budget::Usage::default();
        for l in &levels.lower {
            usage.add(l.mesh.validate(limits)?, limits)?;
            usage.add(
                crate::budget::Usage::array::<Binding>(l.imported.len())?,
                limits,
            )?;
            for b in &l.imported {
                if b.face as usize >= l.mesh.faces.len()
                    || b.ids
                        .iter()
                        .any(|&i| !l.mesh.faces[b.face as usize].contains(&i))
                    || b.ids[0] == b.ids[1]
                    || b.ids[0] == b.ids[2]
                    || b.ids[1] == b.ids[2]
                    || b.weights
                        .iter()
                        .any(|x| !x.is_finite() || *x < -1e-12 || *x > 1. + 1e-12)
                    || (b.weights.iter().sum::<f64>() - 1.).abs() > 1e-9
                {
                    return Err(Error::Invalid("sculpt coarse binding"));
                }
            }
        }
        Ok(levels)
    }
    pub fn encode(&self) -> Result<Extension> {
        Ok(Extension {
            version: 1,
            payload: serde_json::to_string(self)
                .map_err(|_| Error::Invalid("sculpt level encoding"))?,
        })
    }
    pub fn mesh<'a>(&'a self, high: &'a Mesh, index: usize) -> Result<&'a Mesh> {
        if index == self.lower.len() {
            Ok(high)
        } else {
            self.lower
                .get(index)
                .map(|l| &l.mesh)
                .ok_or(Error::Invalid("sculpt level index"))
        }
    }
    pub fn propagate(
        &mut self,
        high: &Mesh,
        index: usize,
        mut edited: Mesh,
        limits: &Limits,
    ) -> Result<Mesh> {
        if index > self.lower.len() {
            return Err(Error::Invalid("sculpt level index"));
        }
        for i in index..self.lower.len() {
            let parent = &self.lower[i];
            if parent.mesh.faces != edited.faces
                || parent.mesh.vertices.len() != edited.vertices.len()
            {
                return Err(Error::Invalid("sculpt parent topology changed"));
            }
            let fine = self.mesh(high, i + 1)?;
            let (old_base, new_base, owners) = if parent.imported.is_empty() {
                let (old, owners) = subdivide(
                    &parent.mesh,
                    parent.rounded,
                    limits,
                    &Cancellation::default(),
                )?;
                let (new, _) =
                    subdivide(&edited, parent.rounded, limits, &Cancellation::default())?;
                (old.vertices, new.vertices, owners)
            } else {
                let eval = |m: &Mesh| {
                    parent
                        .imported
                        .iter()
                        .map(|b| {
                            (0..3).fold([0.; 3], |p, k| {
                                add(p, mul(m.vertices[b.ids[k] as usize], b.weights[k]))
                            })
                        })
                        .collect::<Vec<_>>()
                };
                (
                    eval(&parent.mesh),
                    eval(&edited),
                    parent.imported.iter().map(|b| b.face).collect(),
                )
            };
            if fine.vertices.len() != owners.len() {
                return Err(Error::Stale("sculpt level topology changed"));
            }
            let mut next = fine.clone();
            for (j, &owner) in owners.iter().enumerate() {
                if owner == u32::MAX {
                    continue;
                }
                let owner = owner as usize;
                let residual = sub(fine.vertices[j], old_base[j]);
                if parent.mesh.faces[owner]
                    .iter()
                    .all(|&v| parent.mesh.vertices[v as usize] == edited.vertices[v as usize])
                    && old_base[j] == new_base[j]
                {
                    continue;
                }
                if dot(residual, residual) < 1e-28 {
                    next.vertices[j] = new_base[j];
                    continue;
                }
                let old = face_frame(&parent.mesh, owner)?;
                let new = face_frame(&edited, owner)?;
                next.vertices[j] = (0..3).fold(new_base[j], |p, k| {
                    add(p, mul(new[k], dot(residual, old[k])))
                });
            }
            refresh_normals(&mut next);
            self.lower[i].mesh = edited;
            edited = next;
        }
        edited.validate(limits)?;
        Ok(edited)
    }
}

/// Shared edge points, per-face UV interpolation, optional smooth subdivision.
/// Owners identify a parent tangent frame for transporting high frequency detail.
pub fn subdivide(
    mesh: &Mesh,
    rounded: bool,
    limits: &Limits,
    cancel: &Cancellation,
) -> Result<(Mesh, Vec<u32>)> {
    mesh.validate(limits)?;
    let corners = mesh.faces.iter().map(Vec::len).sum::<usize>();
    let face_count = mesh
        .faces
        .len()
        .checked_mul(4)
        .ok_or(Error::Overflow("sculpt subdivision"))?;
    if face_count as u64 > limits.max_nodes
        || (corners as u64).saturating_mul(144) > limits.max_bytes
    {
        return Err(Error::Budget("sculpt subdivision"));
    }
    let mut out = Mesh {
        vertices: mesh.vertices.clone(),
        faces: Vec::with_capacity(face_count),
        normals: mesh.normals.clone(),
        colors: mesh.colors.clone(),
        corner_uvs: Vec::new(),
    };
    let mut owners = vec![u32::MAX; mesh.vertices.len()];
    let mut edges = HashMap::<(u32, u32), (u32, usize, usize)>::new();
    let mut rings = if rounded {
        vec![Vec::<u32>::new(); mesh.vertices.len()]
    } else {
        Vec::new()
    };
    let mut offset = 0usize;
    let append = |out: &mut Mesh, owners: &mut Vec<u32>, ids: &[u32], owner: u32| {
        let id = out.vertices.len() as u32;
        out.vertices.push(center(
            ids.iter().map(|&v| mesh.vertices[v as usize]),
            ids.len(),
        ));
        if !mesh.colors.is_empty() {
            out.colors.push(
                center(
                    ids.iter().map(|&v| mesh.colors[v as usize].map(f64::from)),
                    ids.len(),
                )
                .map(|v| v.round() as u8),
            )
        }
        if !mesh.normals.is_empty() {
            out.normals.push([0.; 3])
        }
        owners.push(owner);
        id
    };
    for (fi, face) in mesh.faces.iter().enumerate() {
        if fi % 1024 == 0 && cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        let n = face.len();
        let mut mids = [0; 4];
        let mut uv = [[0.; 2]; 9];
        for k in 0..n {
            let (a, b) = (face[k], face[(k + 1) % n]);
            if owners[a as usize] == u32::MAX {
                owners[a as usize] = fi as u32
            }
            let e = edges.entry(edge(a, b)).or_insert_with(|| {
                if rounded {
                    rings[a as usize].push(b);
                    rings[b as usize].push(a)
                }
                (append(&mut out, &mut owners, &[a, b], fi as u32), fi, 0)
            });
            e.2 += 1;
            mids[k] = e.0;
            if !mesh.corner_uvs.is_empty() {
                uv[k] = mesh.corner_uvs[offset + k];
                let v = mesh.corner_uvs[offset + (k + 1) % n];
                uv[4 + k] = std::array::from_fn(|j| (uv[k][j] + v[j]) * 0.5);
            }
        }
        let mut ids = [0u32; 9];
        ids[..n].copy_from_slice(face);
        ids[4..4 + n].copy_from_slice(&mids[..n]);
        let polys: &[&[usize]] = if n == 3 {
            &[&[0, 4, 6], &[4, 1, 5], &[6, 5, 2], &[4, 5, 6]]
        } else {
            ids[8] = append(&mut out, &mut owners, face, fi as u32);
            uv[8] = center(uv[..n].iter().copied(), n);
            &[&[0, 4, 8, 7], &[4, 1, 5, 8], &[8, 5, 2, 6], &[7, 8, 6, 3]]
        };
        for poly in polys {
            out.faces.push(poly.iter().map(|&k| ids[k]).collect());
            if !mesh.corner_uvs.is_empty() {
                out.corner_uvs.extend(poly.iter().map(|&k| uv[k]));
            }
        }
        offset += n;
    }
    if rounded {
        let mut protected = vec![false; mesh.vertices.len()];
        let mut face_normals = Vec::with_capacity(mesh.faces.len());
        for f in &mesh.faces {
            let [a, b, c] = [f[0], f[1], *f.last().unwrap()].map(|i| mesh.vertices[i as usize]);
            face_normals.push(normalized(cross(sub(b, a), sub(c, a))).unwrap_or([0.; 3]));
        }
        for (fi, f) in mesh.faces.iter().enumerate() {
            for k in 0..f.len() {
                let (a, b) = (f[k], f[(k + 1) % f.len()]);
                let (_, first, count) = edges[&edge(a, b)];
                if count != 2 || dot(face_normals[first], face_normals[fi]) < 0.7071067811865476 {
                    protected[a as usize] = true;
                    protected[b as usize] = true;
                }
            }
        }
        for (i, r) in rings.iter().enumerate() {
            if !protected[i] && !r.is_empty() {
                let mean = center(r.iter().map(|&v| mesh.vertices[v as usize]), r.len());
                out.vertices[i] = add(mul(mesh.vertices[i], 0.625), mul(mean, 0.375));
            }
        }
    }
    refresh_normals(&mut out);
    out.validate(limits)?;
    Ok((out, owners))
}
