// SPDX-License-Identifier: LGPL-2.1-or-later
//! Display-only sections clipped to the stone's actual triangles.
use super::{DOME_ROWS, GemCut};
use crate::geometry::Point3;
use crate::settings::{cross, dot, lerp, norm, sub, unit};
use std::collections::{BTreeMap, BTreeSet};

type Triangle = [Point3; 3];
type Key = [i64; 3];

#[derive(Default)]
pub struct GemWires {
    pub boundaries: Vec<[Point3; 2]>,
    pub guides: Vec<[Point3; 2]>,
}

/// SDK stones arrive as triangle soups with shared vertex indices, already
/// rotated into world space. Drop only two-sided edges inside a flat facet.
pub fn filter_triangle_wires(mesh: &crate::geometry::Mesh, edges: &mut Vec<[u32;2]>) {
    if mesh.faces.len()>8192 || mesh.faces.iter().any(|f|f.len()!=3) {return;}
    let mut adjacency=BTreeMap::new();
    let key=|a:u32,b:u32|(a.min(b),a.max(b));
    for face in &mesh.faces {
        let [a,b,c]=[face[0],face[1],face[2]];
        let [Some(&p),Some(&q),Some(&r)]=[a,b,c].map(|i|mesh.vertices.get(i as usize)) else {return};
        let Ok(n)=unit(cross(sub(q,p),sub(r,p))) else {return};
        for (u,v) in [(a,b),(b,c),(c,a)]{
            let (count,normal,flat)=adjacency.entry(key(u,v)).or_insert((0,n,false));
            *count+=1;
            *flat=norm(sub(*normal,n))<1e-7;
        }
    }
    edges.retain(|&[a,b]| !matches!(adjacency.get(&key(a,b)),Some((2,_,true))));
}

fn section(tri: Triangle, axis: Point3, level: f64, tol: f64) -> Option<[Point3; 2]> {
    let d = tri.map(|p| dot(p, axis) - level);
    if d.iter().all(|v| v.abs() <= tol) {
        return None;
    }
    let mut hits = [tri[0]; 3];
    let mut count = 0;
    for i in 0..3 {
        let j = (i + 1) % 3;
        if d[i].abs() <= tol {
            hits[count] = tri[i];
        } else if (d[i] > tol && d[j] < -tol) || (d[i] < -tol && d[j] > tol) {
            hits[count] = lerp(tri[i], tri[j], d[i] / (d[i] - d[j]));
        } else {
            continue;
        }
        count += 1;
    }
    (count == 2 && norm(sub(hits[0], hits[1])) > tol).then_some([hits[0], hits[1]])
}

fn point_key(p: Point3, tol: f64) -> Key {
    p.map(|v| (v / tol).round() as i64)
}

fn edge_key([a, b]: [Point3; 2], tol: f64) -> [Key; 2] {
    let mut key = [point_key(a, tol), point_key(b, tol)];
    key.sort_unstable();
    key
}

/// Mesh and native display triangulations may have different indices at the
/// same position. Only the triangles referencing the surface enter this pass.
pub fn gem_surface_wires(
    vertices: &[Point3],
    triangles: &[([u32; 3], u32)],
    cut: GemCut,
) -> Option<GemWires> {
    let (tris, tol) = display_triangles(vertices, triangles)?;
    if matches!(cut, GemCut::Pearl | GemCut::Cabochon) {
        return dome_wires(&tris, cut, tol);
    }
    facet_wires(tris, tol)
}

fn display_triangles(
    vertices: &[Point3],
    triangles: &[([u32; 3], u32)],
) -> Option<(Vec<Triangle>, f64)> {
    // The procedural family supports up to 128 outline stations. Imported or
    // edited dense bodies keep their ordinary source wire representation.
    if triangles.is_empty() || triangles.len() > 8192 {
        return None;
    }
    let mut tris = Vec::with_capacity(triangles.len());
    let mut scale: f64 = 0.;
    for &(ids, _) in triangles {
        let [Some(&a), Some(&b), Some(&c)] = ids.map(|i| vertices.get(i as usize)) else {
            return None;
        };
        for p in [a, b, c] {
            scale = scale.max(norm(p));
        }
        tris.push([a, b, c]);
    }
    if !scale.is_finite() || scale <= 0. {
        return None;
    }
    Some((tris, scale * 1e-8))
}
fn facet_wires(tris: Vec<Triangle>, tol: f64) -> Option<GemWires> {
    // Each group lies on one plane. Intersect its triangles independently so
    // a midpoint guide cannot cross the notch of a heart or an open interval.
    let mut planes = BTreeMap::<[i64; 4], (Point3, Vec<Triangle>)>::new();
    for tri in tris {
        let Ok(mut n) = unit(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]))) else {
            continue;
        };
        let i = (0..3)
            .max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
            .unwrap();
        if n[i] < 0. {
            n = n.map(|v| -v);
        }
        let [x, y, z] = point_key(n, 1e-7);
        planes
            .entry([x, y, z, (dot(tri[0], n) / tol).round() as i64])
            .or_insert_with(|| (n, Vec::new()))
            .1
            .push(tri);
    }
    let mut wires = GemWires::default();
    let mut seen = BTreeSet::new();
    for (n, tris) in planes.into_values() {
        let u = if n[2].abs() > 0.99 {
            unit(cross([0., 1., 0.], n)).ok()?
        } else {
            unit(cross([0., 0., 1.], n)).ok()?
        };
        for axis in [u, cross(n, u)] {
            let (lo, hi) = tris
                .iter()
                .flatten()
                .map(|&p| dot(p, axis))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                });
            for &tri in &tris {
                if let Some(seg) = section(tri, axis, (lo + hi) * 0.5, tol)
                    && seen.insert(edge_key(seg, tol))
                {
                    wires.guides.push(seg);
                }
            }
        }
    }
    Some(wires)
}

struct DomeLayout {
    levels: Vec<f64>,
    base: usize,
    outline: BTreeMap<Key, Point3>,
    scales: BTreeMap<i64, f64>,
}
fn dome_layout(tris: &[Triangle], cut: GemCut, tol: f64) -> Option<DomeLayout> {
    let mut levels = BTreeMap::new();
    for p in tris.iter().flatten() {
        levels.insert(point_key(*p, tol)[2], p[2]);
    }
    let levels: Vec<_> = levels.into_values().collect();
    let pearl = cut == GemCut::Pearl;
    if levels.len()
        != if pearl {
            2 * DOME_ROWS + 2
        } else {
            DOME_ROWS + 2
        }
    {
        return None;
    }
    let base = if pearl { DOME_ROWS + 1 } else { 1 };
    let top = levels[base];
    let bottom = levels[base - 1];
    let bullet = !pearl && (levels[base + 1] - top - (levels.last()? - top) / DOME_ROWS as f64).abs() <= tol;
    let mut outline = BTreeMap::new();
    for &p in tris.iter().flatten().filter(|p| (p[2] - top).abs() <= tol) {
        outline.insert(point_key(p, tol), p);
    }
    if !(3..=128).contains(&outline.len()) {
        return None;
    }
    let mut scales = BTreeMap::new();
    for (i, &z) in levels.iter().enumerate() {
        let row = if i >= base { i - base } else { base - 1 - i };
        scales.insert((z / tol).round() as i64, super::dome_section(row,bullet).0);
    }
    // A customer may edit a stored stone at the same Z height. Keep source
    // edges when a vertex no longer belongs to a scaled copy of the girdle.
    for &p in tris.iter().flatten() {
        let k = scales.get(&point_key(p, tol)[2])?;
        if !outline
            .values()
            .any(|v| (p[0] - k * v[0]).abs() <= tol && (p[1] - k * v[1]).abs() <= tol)
        {
            return None;
        }
    }
    // Check the sampled dome profile before substituting presentation wires.
    for row in 1..DOME_ROWS {
        let (_, z) = super::dome_section(row,bullet);
        if (levels[base + row] - (top + (levels.last()? - top) * z)).abs() > tol
            || (pearl && (levels[base - 1 - row] - (bottom + (levels[0] - bottom) * z)).abs() > tol)
        {
            return None;
        }
    }
    Some(DomeLayout {
        levels,
        base,
        outline,
        scales,
    })
}

/// Display normal groups for a recognized dome. Shading splits at the flat
/// underside; the renderer also preserves hard creases within the curved part.
pub fn dome_shading_groups(
    vertices: &[Point3],
    triangles: &[([u32; 3], u32)],
    cut: GemCut,
) -> Option<Vec<([u32; 3], u32)>> {
    if !matches!(cut, GemCut::Pearl | GemCut::Cabochon) {
        return None;
    }
    let (tris, tol) = display_triangles(vertices, triangles)?;
    let floor = dome_layout(&tris, cut, tol)?.levels[0];
    Some(
        triangles
            .iter()
            .zip(tris)
            .map(|(&(ids, _), points)| {
                let cap =
                    cut == GemCut::Cabochon && points.iter().all(|p| (p[2] - floor).abs() <= tol);
                (ids, u32::from(cap))
            })
            .collect(),
    )
}

fn dome_wires(tris: &[Triangle], cut: GemCut, tol: f64) -> Option<GemWires> {
    let DomeLayout {
        levels,
        base,
        outline,
        scales,
    } = dome_layout(tris, cut, tol)?;
    let (top, bottom) = (levels[base], levels[base - 1]);
    let pearl = cut == GemCut::Pearl;
    let mut wires = GemWires::default();
    let mut seen = BTreeSet::new();
    // Follow a corner of the girdle through the entire dome. A dihedral
    // threshold on individual triangles would break the same seam partway up.
    let mut neighbors = BTreeMap::<Key, BTreeSet<Key>>::new();
    for &tri in tris {
        for i in 0..3 {
            let (a, b) = (tri[i], tri[(i + 1) % 3]);
            if (a[2] - top).abs() <= tol && (b[2] - top).abs() <= tol {
                let a = point_key(a, tol);
                let b = point_key(b, tol);
                neighbors.entry(a).or_default().insert(b);
                neighbors.entry(b).or_default().insert(a);
            }
        }
    }
    let span = |i: usize| {
        let (lo, hi) = outline
            .values()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[i]), hi.max(p[i]))
            });
        (hi - lo).max(tol)
    };
    let (sx, sy) = (span(0), span(1));
    for (k, ns) in neighbors {
        if ns.len() != 2 {
            return None;
        }
        let mut ns = ns.into_iter();
        let (a, p, b) = (
            outline.get(&ns.next()?)?,
            outline.get(&k)?,
            outline.get(&ns.next()?)?,
        );
        let direction =
            |a: Point3, b: Point3| unit([(b[0] - a[0]) / sx, (b[1] - a[1]) / sy, 0.]).ok();
        if dot(direction(*a, *p)?, direction(*p, *b)?) >= 35_f64.to_radians().cos() {
            continue;
        }
        let on_seam = |z: f64| {
            let scale = scales[&((z / tol).round() as i64)];
            [p[0] * scale, p[1] * scale, z]
        };
        for pair in levels.windows(2) {
            let seg = [on_seam(pair[0]), on_seam(pair[1])];
            if seen.insert(edge_key(seg, tol)) {
                wires.boundaries.push(seg);
            }
        }
    }
    let ring = if pearl {
        (top + bottom) * 0.5
    } else {
        levels[base + DOME_ROWS / 2]
    };
    for (axis, level) in [
        ([1., 0., 0.], 0.),
        ([0., 1., 0.], 0.),
        ([0., 0., 1.], ring),
        ([0., 0., 1.], bottom),
    ] {
        if pearl && axis[2] == 1. && level == bottom {
            continue;
        }
        for &tri in tris {
            if let Some(seg) = section(tri, axis, level, tol)
                && seen.insert(edge_key(seg, tol))
            {
                if !pearl && axis[2] == 1. && level == bottom {
                    wires.boundaries.push(seg);
                } else {
                    wires.guides.push(seg);
                }
            }
        }
    }
    Some(wires)
}
