// SPDX-License-Identifier: LGPL-2.1-or-later
//! Derive shading for ordinary indexed meshes on the presentation workers.
//! Edge sharing is by vertex index. Never weld coincident shells or smooth
//! across an open, inconsistently oriented, degenerate or non-manifold edge.
use lamynus_render::MeshData;

type Triangle = ([u32; 3], u32);
type Point = [f64; 3];

fn next(c: usize) -> usize {
    if c % 3 == 2 { c - 2 } else { c + 1 }
}

fn normal([a, b, c]: [Point; 3]) -> Point {
    let x: Point = std::array::from_fn(|i| b[i] - a[i]);
    let y: Point = std::array::from_fn(|i| c[i] - a[i]);
    [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(n: Point) -> Point {
    let len = dot(n, n).sqrt();
    if len > 0. && len.is_finite() {
        n.map(|v| v / len)
    } else {
        [0.; 3]
    }
}

fn key(a: u32, b: u32) -> [u32; 2] {
    [a.min(b), a.max(b)]
}

fn smooth_edges(
    vertices: &[Point],
    triangles: &[Triangle],
    mut visit: impl FnMut([u32; 2], usize, usize),
) {
    let mut edges = Vec::with_capacity(3 * triangles.len());
    let mut normals = Vec::with_capacity(triangles.len());
    for (face, (ids, _)) in triangles.iter().enumerate() {
        normals.push(unit(normal(ids.map(|i| vertices[i as usize]))));
        for i in 0..3 {
            edges.push((key(ids[i], ids[(i + 1) % 3]), 3 * face + i));
        }
    }
    edges.sort_unstable_by_key(|e| e.0);
    let threshold = 35_f64.to_radians().cos();
    for run in edges.chunk_by(|a, b| a.0 == b.0) {
        if let &[(edge, a), (_, b)] = run
            && triangles[a / 3].0[a % 3] != triangles[b / 3].0[b % 3]
            && dot(normals[a / 3], normals[b / 3]) >= threshold
        {
            visit(edge, a, b);
        }
    }
}

pub(super) fn interior(
    vertices: &[Point],
    triangles: &[Triangle],
) -> std::collections::HashSet<[u32; 2]> {
    let mut hidden = std::collections::HashSet::new();
    smooth_edges(vertices, triangles, |edge, _, _| {
        hidden.insert(edge);
    });
    hidden
}

fn root(groups: &mut [usize], mut i: usize) -> usize {
    while groups[i] != i {
        groups[i] = groups[groups[i]];
        i = groups[i];
    }
    i
}

pub(super) fn mesh(vertices: &[Point], triangles: &[Triangle]) -> MeshData {
    // Join corners only through a continuous fan of smooth edges.
    let mut groups: Vec<_> = (0..3 * triangles.len()).collect();
    smooth_edges(vertices, triangles, |_, a, b| {
        for (i, j) in [(a, next(b)), (next(a), b)] {
            let left = root(&mut groups, i);
            let right = root(&mut groups, j);
            groups[right] = left;
        }
    });
    let mut remap = vec![u32::MAX; groups.len()];
    let mut out = MeshData::new(
        Vec::with_capacity(vertices.len()),
        Vec::with_capacity(groups.len()),
    );
    let mut sums = Vec::<Point>::with_capacity(vertices.len());
    for (face, (ids, _)) in triangles.iter().enumerate() {
        let points = ids.map(|i| vertices[i as usize]);
        let n = unit(normal(points));
        for i in 0..3 {
            let slot = &mut remap[root(&mut groups, 3 * face + i)];
            if *slot == u32::MAX {
                *slot = out.positions.len() as u32;
                out.positions.push(points[i].map(|v| v as f32));
                sums.push([0.; 3]);
            }
            // Angle weighting makes a quad's diagonal independent of its shading.
            let a = points[i];
            let x = std::array::from_fn(|k| points[(i + 1) % 3][k] - a[k]);
            let y = std::array::from_fn(|k| points[(i + 2) % 3][k] - a[k]);
            let angle = dot(unit(x), unit(y)).clamp(-1., 1.).acos();
            for (sum, v) in sums[*slot as usize].iter_mut().zip(n) {
                *sum += v * angle;
            }
            out.indices.push(*slot);
        }
    }
    out.normals = sums
        .into_iter()
        .map(|v| unit(v).map(|x| x as f32))
        .collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gentle_bend_shares_normals_but_crease_and_boundary_stay_distinct() {
        let points = [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., -1., 0.25],
            [0., 0., 1.],
        ];
        let pair = [([0, 1, 2], 0), ([1, 0, 3], 1)];
        let smooth = mesh(&points, &pair);
        assert_eq!(smooth.positions.len(), 4);
        assert_eq!(smooth.indices[0], smooth.indices[4]);
        assert_eq!(interior(&points, &pair), [[0, 1]].into());
        let hard = [pair[0], ([1, 0, 4], 1)];
        assert_eq!(mesh(&points, &hard).positions.len(), 6);
        assert!(interior(&points, &hard).is_empty());
        let triple = [pair[0], pair[1], hard[1]];
        assert!(interior(&points, &triple).is_empty());
        assert_eq!(mesh(&points, &triple).positions.len(), 9);
    }
}
