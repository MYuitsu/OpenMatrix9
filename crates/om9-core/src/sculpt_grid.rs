// SPDX-License-Identifier: LGPL-2.1-or-later
//! Conservative single-chart conversion of an open rectangular sculpt grid.
//! Model coordinates and the world-space error bound are in millimetres.
use crate::{
    Error, Result,
    budget::Limits,
    geometry::{Mesh, NurbsSurface, Point3, Transform},
    sculpt_levels::{cross, dot, mul, sub},
};
use std::collections::{HashMap, VecDeque};

pub struct GridSurface {
    pub surface: NurbsSurface,
    pub bound_mm: f64,
    pub worst_cell: [usize; 2],
}
const GRID: &str = "Requires a rectangular quad grid or ordered triangle pairs";
pub const MAX_GRID_POLES: usize = 65536;

fn ordered_grid(mesh: &Mesh) -> Result<([usize; 2], Vec<Point3>)> {
    let invalid = || Error::Invalid(GRID);
    let mut faces = Vec::<[u32; 4]>::new();
    let mut input = mesh.faces.iter();
    while let Some(face) = input.next() {
        let quad = match face.as_slice() {
            [a, b, c, d] => [*a, *b, *c, *d],
            [a, b, c] => {
                let [e, f, d] = input.next().ok_or_else(invalid)?.as_slice() else {
                    return Err(invalid());
                };
                if a != e || c != f {
                    return Err(invalid());
                }
                [*a, *b, *c, *d]
            }
            _ => return Err(invalid()),
        };
        faces.push(quad);
    }
    if faces.is_empty() {
        return Err(invalid());
    }
    // Transport integer grid coordinates across oppositely oriented half edges.
    let mut edges = HashMap::with_capacity(4 * faces.len());
    for (i, f) in faces.iter().enumerate() {
        for k in 0..4 {
            if edges.insert((f[k], f[(k + 1) % 4]), (i, k)).is_some() {
                return Err(invalid());
            }
        }
    }
    let mut coords = vec![None; mesh.vertices.len()];
    let mut queue = VecDeque::from([(0usize, 0usize, [0i32, 0i32], [1i32, 0i32])]);
    let mut seen = vec![false; faces.len()];
    let (mut low, mut high) = ([0i32; 2], [0i32; 2]);
    while let Some((i, k, [x, y], [u, v])) = queue.pop_front() {
        let points = [
            [x, y],
            [x + u, y + v],
            [x + u - v, y + v + u],
            [x - v, y + u],
        ];
        for t in 0..4 {
            let a = faces[i][(k + t) % 4];
            let b = faces[i][(k + t + 1) % 4];
            let p = points[t];
            let q = points[(t + 1) % 4];
            let old = &mut coords[a as usize];
            if old.replace(p).is_some_and(|previous| previous != p) {
                return Err(invalid());
            }
            for axis in 0..2 {
                low[axis] = low[axis].min(p[axis]);
                high[axis] = high[axis].max(p[axis]);
            }
            if !seen[i]
                && let Some(&(next, side)) = edges.get(&(b, a))
                && !seen[next]
            {
                queue.push_back((next, side, q, [p[0] - q[0], p[1] - q[1]]));
            }
        }
        seen[i] = true;
    }
    let size = [0, 1].map(|i| (high[i] - low[i] + 1) as usize);
    if seen.contains(&false)
        || size[0].checked_mul(size[1]) != Some(mesh.vertices.len())
        || (size[0] - 1) * (size[1] - 1) != faces.len()
    {
        return Err(invalid());
    }
    let mut poles = vec![None; mesh.vertices.len()];
    for (p, xy) in mesh.vertices.iter().zip(coords) {
        let [i, j] = xy.ok_or_else(invalid)?;
        let index = (i - low[0]) as usize * size[1] + (j - low[1]) as usize;
        if poles[index].replace(*p).is_some() {
            return Err(invalid());
        }
    }
    Ok((
        size,
        poles
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(invalid)?,
    ))
}

fn unit(v: Point3) -> Result<Point3> {
    let len = dot(v, v).sqrt();
    if len < 1e-12 || !len.is_finite() {
        return Err(Error::Invalid("collapsed grid axis"));
    }
    Ok(mul(v, 1. / len))
}

pub fn reconstruct(mesh: &Mesh, placement: Transform, limits: &Limits) -> Result<GridSurface> {
    if mesh.vertices.len() > MAX_GRID_POLES || mesh.faces.len() > 2 * mesh.vertices.len() {
        return Err(Error::Budget("NURBS grid size"));
    }
    mesh.validate(limits)?;
    let (size, poles) = ordered_grid(mesh)?;
    let [nu, nv] = size;
    placement.validate()?;
    let mut linear = placement;
    for row in &mut linear.0[..3] {
        row[3] = 0.;
    }
    let world = poles
        .iter()
        .map(|p| linear.point(sub(*p, poles[0])))
        .collect::<Result<Vec<_>>>()?;
    let x = unit(sub(world[(nu - 1) * nv], world[0]))?;
    let z = unit(cross(x, sub(world[nv - 1], world[0])))?;
    let y = cross(z, x);
    let mut bound_mm = 0f64;
    let mut worst_cell = [0; 2];
    for i in 0..nu - 1 {
        for j in 0..nv - 1 {
            let k = i * nv + j;
            let [a, b, c, d] = [k, k + nv, k + nv + 1, k + 1].map(|idx| world[idx]);
            // In this projection all positive U steps must lie strictly in
            // the X cone and all V steps in the Y cone. This excludes folds,
            // self intersections and collapsed cells for either triangulation.
            for (v, along, across) in [
                (sub(b, a), x, y),
                (sub(c, d), x, y),
                (sub(d, a), y, x),
                (sub(c, b), y, x),
            ] {
                if dot(v, along) <= dot(v, across).abs() + 1e-12 {
                    return Err(Error::Unsupported(
                        "grid folds or exceeds a single height chart",
                    ));
                }
            }
            // On either diagonal the difference between a bilinear cell and
            // its linear triangles is (a-b+c-d) times a scalar in [-1/4,1/4].
            // Matching identical UV points gives a bound in both directions.
            let twist = sub(sub(c, d), sub(b, a));
            let error = dot(twist, twist).sqrt() * 0.25;
            if !error.is_finite() {
                return Err(Error::Invalid("grid deviation"));
            }
            if error > bound_mm {
                bound_mm = error;
                worst_cell = [i, j];
            }
        }
    }
    let surface = NurbsSurface {
        degree: [1, 1],
        size,
        weights: vec![1.; poles.len()],
        poles,
        knots: size.map(|n| {
            std::iter::once(0.)
                .chain((0..n).map(|i| i as f64 / (n - 1) as f64))
                .chain(std::iter::once(1.))
                .collect()
        }),
        domain: [[0., 1.]; 2],
        periodic: [false; 2],
        reversed: false,
    };
    surface.validate(limits)?;
    Ok(GridSurface {
        surface,
        bound_mm,
        worst_cell,
    })
}
