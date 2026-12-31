// SPDX-License-Identifier: LGPL-2.1-or-later
//! Indexed mesh boundaries for the interactive repair commands.
use super::*;
use crate::{budget::Limits, geometry::Transform};

/// Each ring is oriented opposite to its incident faces. The second index
/// points into the original face-corner channel for that vertex.
pub type Ring = Vec<(u32, usize)>;
pub fn rings(mesh: &Mesh, limits: &Limits) -> Result<Vec<Ring>> {
    mesh.validate(limits)?;
    let corners = mesh.faces.iter().map(Vec::len).sum::<usize>();
    if corners > 400_000 || corners as u64 * 192 > limits.max_bytes {
        return Err(Error::Budget("mesh boundary adjacency"));
    }
    let mut edges = BTreeMap::new();
    let mut offset = 0;
    for face in &mesh.faces {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            let pair = (a.min(b), a.max(b));
            match edges.entry(pair) {
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(Some((a, b, offset + i)));
                }
                std::collections::btree_map::Entry::Occupied(mut e) => {
                    if !matches!(e.get(),Some((x,y,_)) if *x==b && *y==a) {
                        return Err(Error::Invalid("inconsistent or non-manifold mesh edge"));
                    }
                    e.insert(None);
                }
            }
        }
        offset += face.len();
    }
    let mut next = BTreeMap::new();
    for (a, b, corner) in edges.into_values().flatten() {
        if next.insert(b, (a, corner)).is_some() {
            return Err(Error::Invalid("branching mesh boundary"));
        }
    }
    let mut result = Vec::new();
    while let Some(&start) = next.keys().next() {
        let mut v = start;
        let mut ring = Vec::new();
        loop {
            let step = next
                .remove(&v)
                .ok_or(Error::Invalid("broken mesh boundary"))?;
            ring.push(step);
            v = step.0;
            if v == start {
                break;
            }
        }
        if ring.len() < 3 {
            return Err(Error::Invalid("short mesh boundary"));
        }
        result.push(ring);
    }
    Ok(result)
}

pub struct Patch {
    pub mesh: Mesh,
    pub filled: usize,
    pub skipped: usize,
    /// One original corner for every newly generated corner.
    pub source_corners: Vec<usize>,
}

/// Triangulate in world space and test the new triangles against the mesh,
/// including earlier caps. Do not seal a planar exterior over existing faces.
pub fn cap(
    mesh: &Mesh,
    placement: Transform,
    edge: Option<[u32; 2]>,
    tol: f64,
    limits: &Limits,
    work: &mut usize,
) -> Result<Patch> {
    const LIMIT: usize = 2_000_000;
    let loops = rings(mesh, limits)?;
    if mesh.vertices.len() > 400_000 {
        return Err(Error::Budget("mesh repair vertices"));
    }
    let points = mesh
        .vertices
        .iter()
        .map(|&p| placement.point(p))
        .collect::<Result<Vec<_>>>()?;
    let mut out = Patch {
        mesh: mesh.clone(),
        filled: 0,
        skipped: 0,
        source_corners: vec![],
    };
    for ring in loops {
        if let Some([a, b]) = edge
            && !(0..ring.len()).any(|i| {
                let pair = [ring[i].0, ring[(i + 1) % ring.len()].0];
                pair == [a, b] || pair == [b, a]
            })
        {
            continue;
        }
        let ids = ring.iter().map(|v| v.0).collect::<Vec<_>>();
        let tris =
            match crate::mesh_triangulation::triangulate_face(&points, &ids, tol, work, LIMIT) {
                Ok(t) => t,
                Err(Error::Unsupported(_) | Error::Invalid(_)) if edge.is_none() => {
                    out.skipped += 1;
                    continue;
                }
                Err(e) => return Err(e),
            };
        let mut overlap = false;
        'check: for tri in &tris {
            let a = tri.map(|i| points[i as usize]);
            for face in &out.mesh.faces {
                for i in 1..face.len() - 1 {
                    *work = work.saturating_add(1);
                    if *work > LIMIT {
                        return Err(Error::Budget("mesh patch intersection checks"));
                    }
                    let ids = [face[0], face[i], face[i + 1]];
                    let b = ids.map(|j| points[j as usize]);
                    let mut shared = [[0.; 3]; 3];
                    let mut n = 0;
                    for j in ids {
                        if tri.contains(&j) {
                            shared[n] = points[j as usize];
                            n += 1;
                        }
                    }
                    if n == 3
                        || crate::mesh_csg::improper_intersection(a, b, &shared[..n], tol * 0.01)?
                    {
                        overlap = true;
                        break 'check;
                    }
                }
            }
        }
        if overlap {
            if edge.is_some() {
                return Err(Error::Invalid("mesh patch overlaps an existing face"));
            }
            out.skipped += 1;
            continue;
        }
        let corners: BTreeMap<_, _> = ring.into_iter().collect();
        for tri in tris {
            for v in tri {
                let offset = corners[&v];
                out.source_corners.push(offset);
                if !mesh.corner_uvs.is_empty() {
                    out.mesh.corner_uvs.push(mesh.corner_uvs[offset]);
                }
            }
            out.mesh.faces.push(tri.to_vec());
        }
        out.filled += 1;
    }
    if edge.is_some() && out.filled == 0 {
        return Err(Error::Missing("naked mesh edge"));
    }
    if out.filled > 0 {
        rings(&out.mesh, limits)?;
    }
    Ok(out)
}

/// Complete-link groups, independent of the order of clicks. Prevent a chain
/// of near neighbours spanning more than the requested adjustment distance.
pub fn aligned(points: &[Point3], distance: f64) -> Result<Vec<Point3>> {
    if !distance.is_finite() || distance <= 0. || points.iter().flatten().any(|n| !n.is_finite()) {
        return Err(Error::Invalid("alignment distance or point"));
    }
    if points.len() > 2048 {
        return Err(Error::Budget("mesh alignment candidates"));
    }
    let mut order = (0..points.len()).collect::<Vec<_>>();
    order.sort_by(|&a, &b| points[a].partial_cmp(&points[b]).unwrap());
    let mut groups: Vec<Vec<usize>> = vec![];
    for i in order {
        let p = points[i];
        if let Some(group) = groups.iter_mut().find(|g| {
            g.iter().all(|&j| {
                let q = points[j];
                (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]) <= distance
            })
        }) {
            group.push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    let mut out = points.to_vec();
    for g in groups.into_iter().filter(|g| g.len() > 1) {
        let p = points[g[0]];
        let center = std::array::from_fn(|k| {
            p[k] + g
                .iter()
                .map(|&j| (points[j][k] - p[k]) / g.len() as f64)
                .sum::<f64>()
        });
        for i in g {
            out[i] = center;
        }
    }
    Ok(out)
}

pub fn check_alignment(before: &Mesh, after: &Mesh) -> Result<()> {
    if before.vertices.len() != after.vertices.len() || before.faces != after.faces {
        return Err(Error::Invalid("mesh topology changed"));
    }
    for f in &before.faces {
        if f.iter()
            .all(|&i| before.vertices[i as usize] == after.vertices[i as usize])
        {
            continue;
        }
        for i in 1..f.len() - 1 {
            let tri = [f[0], f[i], f[i + 1]];
            let get =
                |m: &Mesh| normal(&m.vertices, &tri).ok_or(Error::Invalid("collapsed mesh face"));
            let (a, b) = (get(before)?.0, get(after)?.0);
            if (0..3).map(|k| a[k] * b[k]).sum::<f64>() <= 0. {
                return Err(Error::Invalid("flipped mesh face"));
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_mesh_mean_does_not_chain_or_collapse() {
        let p = [[0.; 3], [0.5, 0., 0.], [1., 0., 0.]];
        assert_eq!(
            aligned(&p, 0.6).unwrap(),
            [[0.25, 0., 0.], [0.25, 0., 0.], p[2]]
        );
        assert!(aligned(&p, f64::NAN).is_err());
        let m = tube();
        let mut bad = m.clone();
        bad.vertices[1] = m.vertices[0];
        assert!(check_alignment(&m, &bad).is_err());
    }
    fn tube() -> Mesh {
        Mesh {
            vertices: vec![
                [0., 0., 0.],
                [6., 0., 0.],
                [6., 4., 0.],
                [0., 4., 0.],
                [0., 0., 3.],
                [6., 0., 3.],
                [6., 4., 3.],
                [0., 4., 3.],
            ],
            faces: vec![
                vec![0, 1, 5, 4],
                vec![1, 2, 6, 5],
                vec![2, 3, 7, 6],
                vec![3, 0, 4, 7],
            ],
            normals: vec![],
            colors: vec![[30, 40, 50, 255]; 8],
            corner_uvs: (0..16).map(|i| [i as f64, 0.]).collect(),
        }
    }

    #[test]
    fn mesh_hole_one_or_both_reverse_winding_and_preserve_channels() {
        let limits = Limits::default();
        let input = tube();
        let t = Transform::translation([10., 20., 30.]);
        for (edge, n) in [(Some([5, 4]), 1), (None, 2)] {
            let out = cap(&input, t, edge, 0.001, &limits, &mut 0).unwrap();
            assert_eq!(out.filled, n);
            assert_eq!(out.mesh.faces.len(), 4 + 2 * n);
            assert_eq!(out.mesh.colors, input.colors);
            assert_eq!(rings(&out.mesh, &limits).unwrap().len(), 2 - n);
            assert!(out.mesh.faces[4].iter().all(|&v| v >= 4) || n == 2);
            for (i, &source) in out.source_corners.iter().enumerate() {
                assert_eq!(out.mesh.corner_uvs[16 + i], input.corner_uvs[source]);
            }
        }
        assert!(cap(&input, t, Some([0, 4]), 0.001, &limits, &mut 0).is_err());
        assert!(cap(&input, t, None, 0.001, &limits, &mut 2_000_000).is_err());
    }
    #[test]
    fn mesh_hole_refuses_overlap_branching_and_nonplanar() {
        let limits = Limits::default();
        let t = Transform::translation([0.; 3]);
        let mut input = tube();
        input.vertices[5][2] += 1.;
        assert!(cap(&input, t, Some([4, 5]), 0.001, &limits, &mut 0).is_err());
        let out = cap(&input, t, None, 0.001, &limits, &mut 0).unwrap();
        assert_eq!((out.filled, out.skipped), (1, 1));
        input.faces.push(vec![1, 5, 6]);
        input.corner_uvs.clear();
        assert!(rings(&input, &limits).is_err());
        input.faces.truncate(1);
        assert!(cap(&input, t, Some([0, 1]), 0.001, &limits, &mut 0).is_err());
        assert_eq!(
            cap(&input, t, None, 0.001, &limits, &mut 0).unwrap().filled,
            0
        );
    }
}
