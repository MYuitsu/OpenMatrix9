// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{
    edges::{Kind, Marks},
    polygon_edges,
};
use crate::{
    Error, Result,
    geometry::{Mesh, Point3, Transform},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitBy {
    Islands,
    Angle { degrees: u16 },
    Existing,
    Uv,
    Material,
    Marked { kind: Kind, cutoff: u8 },
}

impl SplitBy {
    /// One local, one-based region per selected polygon. Only real edges
    /// connect faces. The caller supplies visible faces in source order.
    pub fn regions(
        self,
        mesh: &Mesh,
        placement: Transform,
        selected: &[usize],
    ) -> Result<Vec<u32>> {
        self.regions_with_labels(mesh, placement, selected, &[])
    }

    /// Labels are indexed by original face, including unselected faces.
    pub fn regions_with_labels(
        self,
        mesh: &Mesh,
        placement: Transform,
        selected: &[usize],
        labels: &[u32],
    ) -> Result<Vec<u32>> {
        self.partition(mesh, placement, selected, labels, None)
    }

    pub fn regions_with_marks(
        self,
        mesh: &Mesh,
        selected: &[usize],
        marks: &Marks,
    ) -> Result<Vec<u32>> {
        if !matches!(self, Self::Marked { .. }) {
            return Err(Error::Invalid("edge split mode"));
        }
        self.partition(mesh, Transform::identity(), selected, &[], Some(marks))
    }

    fn partition(
        self,
        mesh: &Mesh,
        placement: Transform,
        selected: &[usize],
        labels: &[u32],
        marks: Option<&Marks>,
    ) -> Result<Vec<u32>> {
        let barriers = if let Self::Marked { kind, cutoff } = self {
            let marks = marks.ok_or(Error::Missing("edge marks"))?;
            if !marks.has(kind) {
                return Err(Error::Missing("edge channel"));
            }
            if !(1..=100).contains(&cutoff) {
                return Err(Error::Invalid("edge cutoff"));
            }
            Some((marks, kind, cutoff))
        } else {
            None
        };
        let labelled = matches!(self, Self::Existing | Self::Material);
        if labelled && labels.len() != mesh.faces.len() {
            return Err(Error::Invalid("Missing face labels"));
        }
        let mut offsets = Vec::new();
        if self == Self::Uv {
            let mut n = 0usize;
            for f in &mesh.faces {
                offsets.push(n);
                n = n
                    .checked_add(f.len())
                    .ok_or(Error::Overflow("UV corner count"))?;
            }
            if mesh.corner_uvs.is_empty()
                || n != mesh.corner_uvs.len()
                || !mesh.corner_uvs.iter().flatten().all(|x| x.is_finite())
            {
                return Err(Error::Invalid("Missing or invalid UV coordinates"));
            }
        }
        let limit = match self {
            Self::Islands | Self::Existing | Self::Material | Self::Uv | Self::Marked { .. } => {
                None
            }
            Self::Angle { degrees } if degrees <= 180 => {
                placement.validate()?;
                Some(f64::from(degrees).to_radians().cos())
            }
            _ => return Err(Error::Invalid("Face angle must be 0 to 180 degrees")),
        };
        let mut parent = vec![usize::MAX; mesh.faces.len()];
        let mut normals = if limit.is_some() {
            vec![None; mesh.faces.len()]
        } else {
            Vec::new()
        };
        for &i in selected {
            let face = mesh.faces.get(i).ok_or(Error::Invalid("Face Set face"))?;
            if parent[i] != usize::MAX
                || !matches!(face.len(), 3 | 4)
                || face
                    .iter()
                    .enumerate()
                    .any(|(k, &v)| v as usize >= mesh.vertices.len() || face[..k].contains(&v))
            {
                return Err(Error::Invalid("Face Set polygon"));
            }
            parent[i] = i;
            if limit.is_some() {
                normals[i] = polygon_normal(mesh, face, placement)?;
            }
        }

        let mut rank = vec![0u8; parent.len()];
        let edges = polygon_edges(mesh);
        let mut by_label = std::collections::BTreeMap::new();
        for incident in edges.chunk_by(|a, b| a.0 == b.0) {
            if let Some((marks, kind, cutoff)) = barriers
                && marks.weight(incident[0].0, kind) >= cutoff
            {
                continue;
            }
            // An edge with three or more incident faces connects a loose part
            // but does not define a unique dihedral angle.
            if incident.len() < 2 || ((limit.is_some() || self == Self::Uv) && incident.len() != 2)
            {
                continue;
            }
            by_label.clear();
            let mut first = None;
            for &(edge, b) in incident {
                if parent[b] == usize::MAX {
                    continue;
                }
                // For a non-manifold edge, join all incident faces with
                // the same label even if other labels occur between them.
                let a = if labelled && incident.len() > 2 {
                    *by_label.entry(labels[b]).or_insert(b)
                } else {
                    *first.get_or_insert(b)
                };
                if a == b {
                    continue;
                }
                if labelled && labels[a] != labels[b] {
                    continue;
                }
                if self == Self::Uv
                    && !edge.iter().all(|v| {
                        let uv = |i: usize| {
                            let corner = mesh.faces[i]
                                .iter()
                                .position(|x| x == v)
                                .expect("incident vertex");
                            mesh.corner_uvs[offsets[i] + corner]
                        };
                        let (p, q) = (uv(a), uv(b));
                        (p[0] - q[0]).abs() <= 1e-6 && (p[1] - q[1]).abs() <= 1e-6
                    })
                {
                    continue;
                }
                if let Some(min_dot) = limit {
                    let (Some(x), Some(y)) = (normals[a], normals[b]) else {
                        continue;
                    };
                    let dot = x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
                    if dot + 16. * f64::EPSILON < min_dot {
                        continue;
                    }
                }
                let (mut x, mut y) = (root(&mut parent, a), root(&mut parent, b));
                if x == y {
                    continue;
                }
                if rank[x] < rank[y] {
                    std::mem::swap(&mut x, &mut y);
                }
                parent[y] = x;
                if rank[x] == rank[y] {
                    rank[x] += 1;
                }
            }
        }
        drop(edges);
        let mut ids = vec![0; parent.len()];
        let mut count = 0u32;
        selected
            .iter()
            .map(|&i| {
                let id = &mut ids[root(&mut parent, i)];
                if *id == 0 {
                    count = count
                        .checked_add(1)
                        .ok_or(Error::Overflow("Face Set count"))?;
                    *id = count;
                }
                Ok(*id)
            })
            .collect()
    }
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

// Cross the diagonals for a quad (area-weighted polygon normal), or two
// edges for a triangle. Transform vectors without adding world translation.
fn polygon_normal(mesh: &Mesh, face: &[u32], placement: Transform) -> Result<Option<Point3>> {
    let p = |i: usize| mesh.vertices[face[i] as usize];
    let vector = |a: Point3, b: Point3| -> Point3 {
        std::array::from_fn(|i| (0..3).map(|j| placement.0[i][j] * (a[j] - b[j])).sum())
    };
    let a = vector(p(2), p(0));
    let b = vector(p(3 % face.len()), p(1));
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let len = n[0].hypot(n[1]).hypot(n[2]);
    if !len.is_finite() {
        return Err(Error::Invalid("Face Set normal"));
    }
    Ok((len > 0.).then(|| n.map(|v| v / len)))
}
