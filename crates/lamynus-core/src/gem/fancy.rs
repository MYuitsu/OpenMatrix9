// SPDX-License-Identifier: LGPL-2.1-or-later
//! Planar step cuts and modified brilliants. Preserve the girdle indexing used
//! by shape tools. Only the table is triangulated in the portable representation.
use super::{GemCut, GemShape, GemSpec, Point3, ring_faces};

pub(super) fn step(s: &GemSpec) -> bool {
    use GemShape::*;
    (s.profile.is_none()
        || (s.shape == Baguette
            && s.profile.as_ref().is_some_and(|p| {
                p.len() == 4
                    && p.iter()
                        .all(|q| (q[0].abs() - s.length_mm * 0.5).abs() < 1e-8)
            })))
        && matches!(s.shape, Emerald | EmeraldSquare | Baguette | Octagon)
        && (s.cut == GemCut::Diamond
            || (s.cut == GemCut::Gem && matches!(s.shape, Emerald | Baguette)))
}
pub(super) fn applies(s: &GemSpec) -> bool {
    use GemShape::*;
    step(s)
        || (s.profile.is_none()
            && s.cut == GemCut::Diamond
            && matches!(
                s.shape,
                Princess
                    | Radiant
                    | RadiantSquare
                    | Cushion
                    | CushionSquare
                    | Pear
                    | Marquise
                    | Heart
                    | Trillion
                    | TrillionStraight
                    | Triangle
                    | Calf
                    | HalfMoon
            ))
}

// Retain both tips, the heart cleft and the flat back of half moons.
pub(super) fn stations(shape: GemShape, n: usize) -> Vec<usize> {
    use GemShape::*;
    match (shape, n) {
        (Pear, 26) => vec![0, 4, 8, 12, 16, 20, 24, 25],
        (HalfMoon, 17) => (0..17).step_by(2).collect(),
        (Marquise, 48) => (0..48).step_by(6).collect(),
        (Trillion, 24) => (0..24).step_by(4).collect(),
        // The concave shoulders near the tip cannot share one fan.
        (Heart, 32) => vec![0, 4, 8, 12, 14, 15, 16, 17, 18, 20, 24, 28],
        (Cushion | CushionSquare, 20) => vec![0, 2, 4, 5, 7, 9, 10, 12, 14, 15, 17, 19],
        _ => (0..n).collect(),
    }
}

pub(super) const CROWN_STEPS: [(f64, f64); 2] = [(0.29, 0.39), (0.63, 0.74)];
pub(super) fn lower_steps(s: &GemSpec) -> Vec<(f64, f64)> {
    let rows = if s.cut == GemCut::Gem {
        s.pavilion_rows.max(1)
    } else {
        3
    };
    (1..rows)
        .map(|i| {
            let t = i as f64 / rows as f64;
            ((1. - t).powf(0.8 + 0.12 * s.bulge), t)
        })
        .collect()
}
fn point(v: &mut Vec<Point3>, p: Point3) -> u32 {
    let i = v.len() as u32;
    v.push(p);
    i
}
fn ring(v: &mut Vec<Point3>, outline: &[[f64; 2]], scale: f64, z: f64) -> Vec<u32> {
    outline
        .iter()
        .map(|p| point(v, [p[0] * scale, p[1] * scale, z]))
        .collect()
}

pub(super) fn body(s: &GemSpec, outline: &[[f64; 2]]) -> (Vec<Point3>, Vec<Vec<u32>>) {
    let n = outline.len();
    let mut v = vec![];
    let mut f = vec![];
    let b = s.girdle_mm * 0.5;
    let top = ring(&mut v, outline, 1., b);
    let bottom = ring(&mut v, outline, 1., -b);
    ring_faces(&mut f, &bottom, &top);
    let ratio = s.table_ratio();
    let st = stations(s.shape, n);
    let table: Vec<_> = st
        .iter()
        .map(|&i| {
            let [x, y] = outline[i];
            point(&mut v, [x * ratio, y * ratio, b + s.crown_height_mm])
        })
        .collect();
    f.push(table.clone());
    let z = -b - s.pavilion_depth_mm;
    if step(s) {
        let mut previous = top;
        for (inset, height) in CROWN_STEPS {
            let row = ring(
                &mut v,
                outline,
                1. - inset * (1. - ratio),
                b + s.crown_height_mm * height,
            );
            ring_faces(&mut f, &previous, &row);
            previous = row;
        }
        ring_faces(&mut f, &previous, &table);
        let mut previous = bottom;
        let axis = usize::from(s.width_mm > s.length_mm);
        let mut half = 0.45 * (s.length_mm - s.width_mm).abs();
        for (scale, depth) in lower_steps(s) {
            let row = ring(&mut v, outline, scale, -b - depth * s.pavilion_depth_mm);
            if s.profile.is_none() {
                for (&id, p) in row.iter().zip(outline) {
                    v[id as usize][axis] += p[axis].signum() * half * (1. - scale);
                }
            } else {
                half = half.min(0.45 * s.length_mm * scale);
            }
            ring_faces(&mut f, &previous, &row);
            previous = row;
        }
        // A keel parallel to the long axis. The two long sides end in
        // planar trapezoids and the end facets meet at the keel endpoints.
        let mut p = [0., 0., z];
        p[axis] = -half;
        let a = point(&mut v, p);
        p[axis] = half;
        let c = if half > 1e-7 { point(&mut v, p) } else { a };
        let keel = |i: usize| if outline[i][axis] < 0. { a } else { c };
        for i in 0..n {
            let j = (i + 1) % n;
            let mut face = vec![previous[i], previous[j], keel(j)];
            if keel(i) != keel(j) {
                if s.profile.is_some() && (outline[i][1] - outline[j][1]).abs() > 1e-9 {
                    // The sloping side of a tapered baguette is not parallel to the keel.
                    f.push(vec![previous[i], keel(j), keel(i)]);
                } else {
                    face.push(keel(i));
                }
            }
            f.push(face);
        }
        return (v, f);
    }

    // Each sector has a star below the table edge and a junction for
    // the lower halves. Use chord midpoints to avoid twisting non-round cuts.
    use GemShape::*;
    let (inset, height, lower) = match s.shape {
        Princess => (0.48, 0.65, 0.34),
        Radiant | RadiantSquare => (0.51, 0.67, 0.31),
        Triangle | Trillion | TrillionStraight => (0.46, 0.62, 0.29),
        Cushion | CushionSquare => (0.47, 0.63, 0.25),
        _ => (0.43, 0.60, 0.21),
    };
    let mut stars = Vec::new();
    let mut junctions = Vec::new();
    let sectors = st.len();
    let mut base = bottom;
    // Chevron bands break up the pavilion on square and clipped cuts.
    let bands: &[(f64, f64)] = match s.shape {
        Princess => &[(0.82, 0.24), (0.56, 0.52)],
        Radiant | RadiantSquare => &[(0.68, 0.38)],
        _ => &[],
    };
    for i in 0..sectors {
        let j = (i + 1) % sectors;
        let a = outline[st[i]];
        let c = outline[st[j]];
        let mid = |r: f64, z: f64| [(a[0] + c[0]) * 0.5 * r, (a[1] + c[1]) * 0.5 * r, z];
        stars.push(point(
            &mut v,
            mid(1. - inset * (1. - ratio), b + height * s.crown_height_mm),
        ));
        junctions.push(point(
            &mut v,
            mid(lower, z + lower * s.pavilion_depth_mm * 0.87),
        ));
    }
    for i in 0..sectors {
        let j = (i + 1) % sectors;
        let start = st[i];
        let end = if j == 0 { n } else { st[j] };
        for k in start..end {
            f.push(vec![top[k], top[(k + 1) % n], stars[i]]);
        }
        f.push(vec![stars[i], table[j], table[i]]);
        f.push(vec![top[start], stars[i], table[i]]);
        f.push(vec![stars[i], top[st[j]], table[j]]);
    }
    for &(scale, depth) in bands {
        let next = ring(&mut v, outline, scale, -b - depth * s.pavilion_depth_mm);
        for i in 0..n {
            let j = (i + 1) % n;
            let a = outline[i];
            let c = outline[j];
            let mid = point(
                &mut v,
                [
                    (a[0] + c[0]) * scale * 0.53,
                    (a[1] + c[1]) * scale * 0.53,
                    -b - (depth - 0.024) * s.pavilion_depth_mm,
                ],
            );
            // Split the inner edge at the chevron tip, retaining a closed band.
            f.push(vec![base[i], base[j], mid]);
            f.push(vec![base[i], mid, next[i]]);
            f.push(vec![base[j], next[j], mid]);
            f.push(vec![next[i], mid, next[j]]);
        }
        base = next;
    }
    let culet = point(&mut v, [0., 0., z]);
    for i in 0..sectors {
        let j = (i + 1) % sectors;
        let start = st[i];
        let end = if j == 0 { n } else { st[j] };
        for k in start..end {
            f.push(vec![base[k], junctions[i], base[(k + 1) % n]]);
        }
        f.push(vec![base[start], culet, junctions[i]]);
        f.push(vec![base[st[j]], junctions[i], culet]);
    }
    (v, f)
}
