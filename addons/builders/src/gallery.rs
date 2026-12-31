// SPDX-License-Identifier: LGPL-2.1-or-later
//! **Gallery** (`BuilderGallery`, "giác lòng"): a pierced plate laid on the ring, in the way
//! Matrix Gold's gallery tools work.
//!
//! The user draws one or more closed curves (the outline of the gallery, seen in the Top or a
//! Side view), selects them (with a Ring Rail, or the ring size comes from the panel) and
//! Enter. Each outline is projected along the view direction onto the finger cylinder; a hole
//! pattern from the library (circle, oval, square, diamond, hexagon, heart, teardrop,
//! triangle) is laid out inside it in the cylinder's own (arc length, width) coordinates and
//! only the holes that stay fully inside the outline, an Edge Margin away from it, are kept.
//! The plate is Thickness thick, outward from the finger (or inward).
//!
//! The result is an exact Lamynus solid: the inner and outer cylinders (rational NURBS) trimmed by
//! the outline and the holes, and ruled walls between the two trims. The outer trim of every
//! loop is the inner one scaled radially (an affine map), so a wall's two edges are exactly the
//! face edges. While values change the preview shows the trimmed outlines only (fast); Enter
//! builds the solid.
#![allow(clippy::needless_range_loop)]
use super::{AXIS, body, built, inner_diameter, is_ring_rail};
use lamynus_addon_abi::session::{Event, Geo, Input, Selected, Vec3, add, cross, dot, fmt, norm, scale, sub, unit};
use lamynus_addon_geom::exact::{self, H, Nc};
use lamynus_addon_geom::mesh::Mesh;
use lamynus_addon_geom::shapes;
use std::f64::consts::{PI, TAU};

/// The finger cylinder the gallery lies on, and the frame its (θ, y) coordinates use.
#[derive(Clone, Copy)]
pub(crate) struct Cyl {
    pub(crate) center: Vec3,
    pub(crate) axis: Vec3,
    /// θ = 0 points here (towards the viewer), θ grows towards `e2`.
    pub(crate) e1: Vec3,
    pub(crate) e2: Vec3,
    pub(crate) r: f64,
}

impl Cyl {
    fn point(&self, theta: f64, y: f64, r: f64) -> Vec3 {
        add(add(self.center, scale(self.axis, y)), add(scale(self.e1, r * theta.cos()), scale(self.e2, r * theta.sin())))
    }
    /// Flat (arc length on the base cylinder, width) → 3D at radius `r`.
    pub(crate) fn at(&self, uv: [f64; 2], r: f64) -> Vec3 {
        self.point(uv[0] / self.r, uv[1], r)
    }
    /// Project `p` along `-n` (the view direction) onto the base cylinder, on the side facing
    /// the viewer; flat coordinates of the hit.
    fn project(&self, p: Vec3, n: Vec3) -> Option<[f64; 2]> {
        let w = sub(p, self.center);
        let wp = sub(w, scale(self.axis, dot(w, self.axis)));
        let d = scale(n, -1.0);
        let dp = sub(d, scale(self.axis, dot(d, self.axis)));
        let a = dot(dp, dp);
        if a < 1e-12 {
            return None;
        }
        let b = 2.0 * dot(wp, dp);
        let c = dot(wp, wp) - self.r * self.r;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }
        let t = (-b - disc.sqrt()) / (2.0 * a);
        let q = sub(add(p, scale(d, t)), self.center);
        let qp = sub(q, scale(self.axis, dot(q, self.axis)));
        let theta = dot(qp, self.e2).atan2(dot(qp, self.e1));
        Some([theta * self.r, dot(q, self.axis)])
    }
    /// Radial scale about the axis from the base radius to `r`: an affine map, so a NURBS
    /// curve on the base cylinder maps by its control points.
    fn scale_pole(&self, p: H, r: f64) -> H {
        let k = r / self.r;
        let w = p[3];
        let e = [p[0] / w, p[1] / w, p[2] / w];
        let v = sub(e, self.center);
        let along = scale(self.axis, dot(v, self.axis));
        let q = add(add(self.center, along), scale(sub(v, along), k));
        [q[0] * w, q[1] * w, q[2] * w, w]
    }
}

pub(crate) fn area(p: &[[f64; 2]]) -> f64 {
    shapes::area2(p) / 2.0
}

pub(crate) fn inside(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            c = !c;
        }
    }
    c
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l < 1e-18 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

fn dist_to_loop(p: [f64; 2], poly: &[[f64; 2]]) -> f64 {
    (0..poly.len()).map(|i| seg_dist(p, poly[i], poly[(i + 1) % poly.len()])).fold(f64::MAX, f64::min)
}

/// `poly` with points no further apart than `step` (corners kept).
fn densify(poly: &[[f64; 2]], step: f64) -> Vec<[f64; 2]> {
    let n = poly.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let k = ((a[0] - b[0]).hypot(a[1] - b[1]) / step).ceil().max(1.0) as usize;
        for j in 0..k {
            let t = j as f64 / k as f64;
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}

/// Counter-clockwise, without repeated or collinear-duplicate points.
pub(crate) fn clean(mut p: Vec<[f64; 2]>, ccw: bool) -> Vec<[f64; 2]> {
    p.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-7);
    while p.len() > 2 && (p[0][0] - p[p.len() - 1][0]).hypot(p[0][1] - p[p.len() - 1][1]) < 1e-7 {
        p.pop();
    }
    if (area(&p) > 0.0) != ccw {
        p.reverse();
    }
    p
}

/// One hole of the library, centred on the origin, `w` across and `l` long (along v), as a
/// closed polygon (smooth shapes finely sampled, sharp ones by their corners).
fn hole_shape(kind: &str, w: f64, l: f64) -> Vec<[f64; 2]> {
    let (a, b) = (w / 2.0, l / 2.0);
    let round = |n: usize, f: &dyn Fn(f64) -> [f64; 2]| (0..n).map(|i| f(TAU * i as f64 / n as f64)).collect::<Vec<_>>();
    match kind {
        "square" => vec![[-a, -b], [a, -b], [a, b], [-a, b]],
        "diamond" => vec![[0.0, -b], [a, 0.0], [0.0, b], [-a, 0.0]],
        "hexagon" => round(6, &|t| [a * (t + PI / 6.0).cos(), b * (t + PI / 6.0).sin()]),
        "triangle" => vec![[-a, -b], [a, -b], [0.0, b]],
        "heart" => {
            // Classic heart curve, scaled into w × l, point down.
            let pts = round(96, &|t| {
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                [x, y]
            });
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in &pts {
                for k in 0..2 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            pts.iter()
                .map(|p| [(p[0] - (lo[0] + hi[0]) / 2.0) / (hi[0] - lo[0]) * w, (p[1] - (lo[1] + hi[1]) / 2.0) / (hi[1] - lo[1]) * l])
                .collect()
        }
        "teardrop" => {
            // Round end below, point above.
            round(96, &|t| {
                let s = (t / 2.0).sin();
                [a * t.sin() * s.powf(1.0), b * -t.cos()]
            })
        }
        "oval" | "circle" => round(72, &|t| [a * t.cos(), b * t.sin()]),
        _ => Vec::new(),
    }
}

/// The holes of the pattern inside `outline` (flat coordinates), each fully inside and at
/// least `margin` from it.
#[allow(clippy::too_many_arguments)]
fn layout(outline: &[[f64; 2]], kind: &str, w: f64, l: f64, gap: f64, margin: f64, stagger: bool, rot: f64) -> Vec<Vec<[f64; 2]>> {
    let base = hole_shape(kind, w, l);
    if base.is_empty() {
        return Vec::new();
    }
    let (c, s) = (rot.cos(), rot.sin());
    let base: Vec<[f64; 2]> = base.iter().map(|p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c]).collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &base {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let (sx, sy) = (hi[0] - lo[0], hi[1] - lo[1]);
    let px = sx + gap;
    // Staggered rows nest: rows closer, every other one shifted by half a pitch.
    let py = if stagger { (sy + gap) * 0.866_f64.max(((sy + gap).powi(2) - (px / 2.0).powi(2)).max(0.0).sqrt() / (sy + gap)) } else { sy + gap };
    let (mut olo, mut ohi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in outline {
        for k in 0..2 {
            olo[k] = olo[k].min(p[k]);
            ohi[k] = ohi[k].max(p[k]);
        }
    }
    let mid = [(olo[0] + ohi[0]) / 2.0, (olo[1] + ohi[1]) / 2.0];
    let nx = ((ohi[0] - olo[0]) / px).ceil() as i64 + 2;
    let ny = ((ohi[1] - olo[1]) / py).ceil() as i64 + 2;
    let mut out = Vec::new();
    for j in -ny..=ny {
        let shift = if stagger && j.rem_euclid(2) == 1 { px / 2.0 } else { 0.0 };
        for i in -nx..=nx {
            let cxy = [mid[0] + i as f64 * px + shift, mid[1] + j as f64 * py];
            let hole: Vec<[f64; 2]> = base.iter().map(|p| [p[0] + cxy[0], p[1] + cxy[1]]).collect();
            if hole.iter().all(|p| inside(*p, outline) && dist_to_loop(*p, outline) >= margin)
                && outline.iter().all(|p| !inside(*p, &hole))
            {
                out.push(hole);
            }
            if out.len() > 4000 {
                return out;
            }
        }
    }
    out
}

/// Corner indices of a closed polygon (turn above 25°).
fn corner_ids(p: &[[f64; 2]]) -> Vec<usize> {
    let n = p.len();
    (0..n)
        .filter(|&i| {
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
            if lu < 1e-12 || lv < 1e-12 {
                return false;
            }
            (u[0] * v[0] + u[1] * v[1]) / (lu * lv) < 25f64.to_radians().cos()
        })
        .collect()
}

fn h1(p: Vec3) -> H {
    [p[0], p[1], p[2], 1.0]
}

/// A cubic (or line) through 3D points in order, by chord length.
fn open_through(pts: &[Vec3]) -> Option<Nc> {
    if pts.len() < 2 {
        return None;
    }
    if pts.len() < 4 {
        return Some(Nc { degree: 1, points: vec![h1(pts[0]), h1(pts[pts.len() - 1])], knots: vec![0.0, 0.0, 1.0, 1.0] });
    }
    let mut t = vec![0.0];
    for i in 1..pts.len() {
        t.push(t[i - 1] + lamynus_addon_abi::session::dist(pts[i - 1], pts[i]).max(1e-12));
    }
    let total = *t.last().unwrap();
    for v in &mut t {
        *v /= total;
    }
    let knots = body::averaged_knots(&t, 3);
    let poles = body::through(pts, &t, 3, &knots)?;
    Some(Nc { degree: 3, points: poles.into_iter().map(h1).collect(), knots })
}

/// The loop's curves on the base cylinder: one periodic cubic for a smooth loop, else one
/// curve per run between corners.
pub(crate) fn loop_curves(cyl: &Cyl, poly: &[[f64; 2]]) -> Option<Vec<Nc>> {
    let n = poly.len();
    let corners = corner_ids(poly);
    if corners.is_empty() {
        // Resample evenly by length (60–160 points) and close a periodic cubic through them.
        let total: f64 = (0..n).map(|i| (poly[i][0] - poly[(i + 1) % n][0]).hypot(poly[i][1] - poly[(i + 1) % n][1])).sum();
        let m = ((total / 0.12).ceil() as usize).clamp(24, 160);
        let even = densify(poly, total / m as f64);
        let pts: Vec<Vec3> = even.iter().map(|q| cyl.at(*q, cyl.r)).collect();
        return Some(vec![body::closed_cubic(&body::periodic_through(&pts))?]);
    }
    let mut out = Vec::new();
    for k in 0..corners.len() {
        let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
        let mut run = vec![poly[a]];
        let mut i = a;
        loop {
            i = (i + 1) % n;
            run.push(poly[i]);
            if i == b {
                break;
            }
        }
        // Straight runs (two points) get interior samples so the curve follows the cylinder.
        let len: f64 = run.windows(2).map(|w| (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1])).sum();
        let dense = {
            let mut d = Vec::new();
            for w in run.windows(2) {
                let seg = (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1]);
                let k = ((seg / 0.15).ceil() as usize).max(if run.len() == 2 { 6 } else { 1 });
                for j in 0..k {
                    let t = j as f64 / k as f64;
                    d.push([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]);
                }
            }
            d.push(*run.last().unwrap());
            d
        };
        let _ = len;
        let pts: Vec<Vec3> = dense.iter().map(|q| cyl.at(*q, cyl.r)).collect();
        out.push(open_through(&pts)?);
    }
    Some(out)
}

pub(crate) fn scaled(cyl: &Cyl, c: &Nc, r: f64) -> Nc {
    Nc { degree: c.degree, points: c.points.iter().map(|p| cyl.scale_pole(*p, r)).collect(), knots: c.knots.clone() }
}

/// The ruled wall between a curve and its radial copy.
pub(crate) fn wall(a: &Nc, b: &Nc) -> Geo {
    let rows: Vec<Vec<H>> = a.points.iter().zip(&b.points).map(|(p, q)| vec![*p, *q]).collect();
    exact::surface(&rows, [a.degree, 1], [a.knots.clone(), vec![0.0, 0.0, 1.0, 1.0]])
}

/// The cylinder patch at radius `r` over θ ∈ [t0, t1], y ∈ [y0, y1] (rational, exact).
pub(crate) fn patch(cyl: &Cyl, r: f64, t0: f64, t1: f64, y0: f64, y1: f64) -> Geo {
    let x = add(scale(cyl.e1, t0.cos()), scale(cyl.e2, t0.sin()));
    let y = add(scale(cyl.e1, -t0.sin()), scale(cyl.e2, t0.cos()));
    let arc = exact::arc(cyl.center, x, y, r, t1 - t0);
    let shift = |p: H, s: f64| [p[0] + cyl.axis[0] * s * p[3], p[1] + cyl.axis[1] * s * p[3], p[2] + cyl.axis[2] * s * p[3], p[3]];
    let rows: Vec<Vec<H>> = arc.points.iter().map(|p| vec![shift(*p, y0), shift(*p, y1)]).collect();
    exact::surface(&rows, [2, 1], [arc.knots.clone(), vec![0.0, 0.0, 1.0, 1.0]])
}

/// Display mesh: the plate between radii `r0` < `r1` with its holes, closed and outward.
pub(crate) fn display(cyl: &Cyl, outline: &[[f64; 2]], holes: &[Vec<[f64; 2]>], r0: f64, r1: f64) -> Mesh {
    // Flat triangulation with the holes bridged in, then edges that run round the ring split
    // until each spans at most 0.6 mm of arc (sag under 0.005 mm on a size 7 ring). Edges along
    // the axis lie straight on the cylinder and stay whole; the split is per edge, so
    // neighbouring triangles stay conforming.
    let flat = shapes::bridge_holes(outline, &holes.iter().map(|h| clean(h.clone(), false)).collect::<Vec<_>>());
    let mut v: Vec<[f64; 2]> = flat.clone();
    let mut tris: Vec<[usize; 3]> = shapes::triangulate(&flat);
    let max_arc = 0.6 * (r1 / cyl.r).max(1.0);
    for _ in 0..10 {
        let mut mids = std::collections::HashMap::<(usize, usize), usize>::new();
        let mut split = |a: usize, b: usize, v: &mut Vec<[f64; 2]>| -> Option<usize> {
            if (v[a][0] - v[b][0]).abs() <= max_arc {
                return None;
            }
            let key = (a.min(b), a.max(b));
            Some(*mids.entry(key).or_insert_with(|| {
                v.push([(v[a][0] + v[b][0]) / 2.0, (v[a][1] + v[b][1]) / 2.0]);
                v.len() - 1
            }))
        };
        let mut next = Vec::with_capacity(tris.len() * 2);
        let mut any = false;
        for t in &tris {
            let m = [split(t[0], t[1], &mut v), split(t[1], t[2], &mut v), split(t[2], t[0], &mut v)];
            let k = m.iter().filter(|x| x.is_some()).count();
            any |= k > 0;
            match k {
                0 => next.push(*t),
                3 => {
                    let (ab, bc, ca) = (m[0].unwrap(), m[1].unwrap(), m[2].unwrap());
                    next.extend([[t[0], ab, ca], [ab, t[1], bc], [ca, bc, t[2]], [ab, bc, ca]]);
                }
                _ => {
                    // Rotate so edge 0 (a→b) is split; c is the far corner.
                    let r = (0..3).find(|&r| m[r].is_some() && (k == 1 || m[(r + 2) % 3].is_none())).unwrap();
                    let (a, b, c) = (t[r], t[(r + 1) % 3], t[(r + 2) % 3]);
                    let ab = m[r].unwrap();
                    if k == 1 {
                        next.extend([[a, ab, c], [ab, b, c]]);
                    } else {
                        let bc = m[(r + 1) % 3].unwrap();
                        next.extend([[ab, b, bc], [a, ab, bc], [a, bc, c]]);
                    }
                }
            }
        }
        tris = next;
        if !any {
            break;
        }
    }
    let mut m = Mesh::default();
    let n = v.len() as u32;
    m.vertices.extend(v.iter().map(|q| cyl.at(*q, r0)));
    m.vertices.extend(v.iter().map(|q| cyl.at(*q, r1)));
    for t in &tris {
        m.triangles.push([t[0] as u32, t[2] as u32, t[1] as u32]);
        m.triangles.push([t[0] as u32 + n, t[1] as u32 + n, t[2] as u32 + n]);
    }
    // Walls along the boundary edges of the flat triangulation (each used once).
    let mut count = std::collections::HashMap::<(usize, usize), i32>::new();
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *count.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if count[&(a.min(b), a.max(b))] == 1 {
                let (a, b) = (a as u32, b as u32);
                m.triangles.push([a, b, b + n]);
                m.triangles.push([a, b + n, a + n]);
            }
        }
    }
    let m = shapes::weld(&m, 1e-7);
    // Outward: positive signed volume.
    let vol: f64 = m.triangles.iter().map(|t| {
        let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
        dot(a, cross(b, c)) / 6.0
    }).sum();
    if vol < 0.0 {
        Mesh { vertices: m.vertices, triangles: m.triangles.iter().map(|t| [t[0], t[2], t[1]]).collect() }
    } else {
        m
    }
}

pub(crate) fn gallery(e: &Event) -> lamynus_addon_abi::session::Reply {
    let pattern = e.text("gl_pattern", "circle").to_owned();
    let thick = e.number("gl_thickness", 0.8).clamp(0.2, 5.0);
    let outward = e.text("gl_direction", "outward") != "inward";
    let w = e.number("gl_hole_size", 1.2).clamp(0.2, 10.0);
    let l = w * e.number("gl_hole_length", 100.0).clamp(30.0, 400.0) / 100.0;
    let gap = e.number("gl_spacing", 0.5).clamp(0.1, 10.0);
    let margin = e.number("gl_margin", 0.6).clamp(0.1, 10.0);
    let stagger = e.flag("gl_stagger", true);
    let rot = e.number("gl_rotation", 0.0).to_radians();
    built(e, "Gallery", "select the closed curves of the gallery (and a Ring Rail), Enter", || {
        let rail = super::ring_rail_of(e)?;
        let (center, r_finger) = match &rail {
            Some(r) => (r.center, r.diameter / 2.0),
            None => {
                let d = inner_diameter(e.text("gl_size_system", "us"), e.number("gl_ring_size", 7.0));
                ([0.0; 3], d / 2.0)
            }
        };
        let outlines: Vec<&Selected> =
            e.selection.iter().filter(|s| s.kind == "curve" && s.closed && s.points.len() >= 3 && is_ring_rail(s).is_none()).collect();
        if outlines.is_empty() {
            return Err("select the closed curves of the gallery (and a Ring Rail)".into());
        }
        // Projection along the view (CPlane normal), onto the side of the ring facing it.
        let n = unit(e.plane.normal());
        let side = sub(n, scale(AXIS, dot(n, AXIS)));
        if norm(side) < 0.2 {
            return Err("draw the gallery curves in the Top or a Side view (the Front view looks along the finger)".into());
        }
        let e1 = unit(side);
        let cyl = Cyl { center, axis: AXIS, e1, e2: cross(AXIS, e1), r: r_finger };
        let (r0, r1) = if outward { (r_finger, r_finger + thick) } else { ((r_finger - thick).max(0.5), r_finger) };
        let mut out = Vec::new();
        let mut kept = 0usize;
        for s in &outlines {
            let flat: Option<Vec<[f64; 2]>> = s.points.iter().map(|p| cyl.project(*p, n)).collect();
            let flat = flat.ok_or("a gallery curve reaches past the ring as seen from this view: keep it inside the ring's outline")?;
            let outline = clean(flat, true);
            if outline.len() < 3 || area(&outline).abs() < 1e-3 {
                return Err("a gallery curve has no area in this view".into());
            }
            if outline.iter().any(|p| (p[0] / cyl.r).abs() > 0.49 * TAU) {
                return Err("a gallery curve wraps more than half way round the ring".into());
            }
            let holes = if pattern == "none" { Vec::new() } else { layout(&outline, &pattern, w, l, gap, margin, stagger, rot) };
            kept += holes.len();
            let dense_outline = densify(&outline, 0.3);
            if !matches!(e.input, Input::Enter) {
                // Preview: the trimmed outlines on the face away from the finger.
                for poly in std::iter::once(&dense_outline).chain(holes.iter()) {
                    out.push(Geo::Polyline { points: poly.iter().map(|q| cyl.at(*q, r1)).collect(), closed: true });
                }
                continue;
            }
            // Exact faces: both cylinders trimmed by the same loops, walls between them.
            let mut loops_in: Vec<Vec<Nc>> = Vec::new();
            for poly in std::iter::once(&outline).chain(holes.iter()) {
                loops_in.push(loop_curves(&cyl, poly).ok_or("gallery trim curves")?);
            }
            let base = |r: f64| -> Vec<Vec<Nc>> { loops_in.iter().map(|lp| lp.iter().map(|c| scaled(&cyl, c, r)).collect()).collect() };
            let (inner, outer) = (base(r0), base(r1));
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in &outline {
                for k in 0..2 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            let pad = 0.5;
            let (t0, t1) = ((lo[0] - pad) / cyl.r, (hi[0] + pad) / cyl.r);
            let (y0, y1) = (lo[1] - pad, hi[1] + pad);
            let mut faces = Vec::new();
            for (r, lps) in [(r0, &inner), (r1, &outer)] {
                faces.push(Geo::Trimmed {
                    surface: Box::new(patch(&cyl, r, t0, t1, y0, y1)),
                    loops: lps.iter().map(|lp| lp.iter().map(Nc::to_geo).collect()).collect(),
                    display: None,
                });
            }
            for (a, b) in inner.iter().zip(&outer) {
                for (ca, cb) in a.iter().zip(b) {
                    faces.push(wall(ca, cb));
                }
            }
            let shown = display(&cyl, &dense_outline, &holes, r0, r1);
            out.push(Geo::Brep { faces, solid: true, display: Some(Box::new(shown.geo("Gallery", None, None))) });
        }
        let name = match pattern.as_str() {
            "none" => "no holes".to_owned(),
            _ => format!("{kept} holes"),
        };
        Ok((out, format!("{name}, {} plate(s) {} mm thick, finger Ø{} mm", outlines.len(), fmt(thick), fmt(2.0 * r_finger))))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cyl() -> Cyl {
        let e1 = [0.0, 0.0, 1.0];
        Cyl { center: [0.0; 3], axis: AXIS, e1, e2: cross(AXIS, e1), r: 8.66 }
    }

    #[test]
    fn projection_lands_on_the_ring_facing_the_view() {
        let c = cyl();
        let uv = c.project([2.0, 3.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        let p = c.at(uv, c.r);
        assert!((p[0] - 2.0).abs() < 1e-9 && (p[1] - 3.0).abs() < 1e-9 && p[2] > 0.0, "{p:?}");
        assert!(((p[0] * p[0] + p[2] * p[2]).sqrt() - 8.66).abs() < 1e-9);
        assert!(c.project([9.0, 0.0, 0.0], [0.0, 0.0, 1.0]).is_none());
    }

    #[test]
    fn holes_stay_inside_with_their_margin() {
        let outline = vec![[-5.0, -3.0], [5.0, -3.0], [5.0, 3.0], [-5.0, 3.0]];
        for kind in ["circle", "oval", "square", "diamond", "hexagon", "heart", "teardrop", "triangle"] {
            let holes = layout(&outline, kind, 1.2, 1.5, 0.5, 0.6, true, 0.3);
            assert!(!holes.is_empty(), "{kind}");
            for h in &holes {
                for p in h {
                    assert!(inside(*p, &outline) && dist_to_loop(*p, &outline) >= 0.6 - 1e-9, "{kind}");
                }
            }
        }
    }

    #[test]
    fn loop_curves_follow_the_cylinder() {
        let c = cyl();
        let sq = vec![[-3.0, -2.0], [3.0, -2.0], [3.0, 2.0], [-3.0, 2.0]];
        let circle: Vec<[f64; 2]> = (0..72).map(|i| { let t = TAU * i as f64 / 72.0; [1.0 * t.cos(), 1.0 * t.sin()] }).collect();
        for poly in [sq, circle] {
            let curves = loop_curves(&c, &poly).unwrap();
            for cv in &curves {
                for i in 0..=200 {
                    let p = cv.eval(i as f64 / 200.0);
                    let rho = (p[0] * p[0] + p[2] * p[2]).sqrt();
                    assert!((rho - 8.66).abs() < 2e-4, "off the cylinder by {}", rho - 8.66);
                }
            }
            // The loop closes end to start.
            let (a, b) = (curves[0].start(), curves.last().unwrap().end());
            assert!(lamynus_addon_abi::session::dist(a, b) < 1e-9);
        }
    }

    #[test]
    fn display_is_closed_and_outward() {
        let c = cyl();
        let outline = vec![[-5.0, -3.0], [5.0, -3.0], [5.0, 3.0], [-5.0, 3.0]];
        let holes = layout(&outline, "circle", 1.2, 1.2, 0.5, 0.6, true, 0.0);
        let m = display(&c, &densify(&outline, 0.3), &holes, 8.66, 9.46);
        assert!(shapes::boundary_loops(&m).is_empty(), "open display");
        let vol: f64 = m.triangles.iter().map(|t| {
            let (a, b, cc) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
            dot(a, cross(b, cc)) / 6.0
        }).sum();
        // Plate 10 × 6 mm, 0.8 thick, minus the holes.
        assert!(vol > 10.0 && vol < 10.0 * 6.0 * 0.85, "{vol}");
    }
}

/// Points along a closed cubic Bézier chain `[p0, c1, c2, p1, …]` mapped by `map`: a
/// straight segment gives its end only, a curved one a point every `step` or so.
pub(crate) fn bezier_poly(contour: &[[f64; 2]], map: &dyn Fn([f64; 2]) -> [f64; 2], step: f64) -> Vec<[f64; 2]> {
    let segs = (contour.len().saturating_sub(1)) / 3;
    let mut out = Vec::new();
    for k in 0..segs {
        let [a, b, c, d] = [contour[3 * k], contour[3 * k + 1], contour[3 * k + 2], contour[3 * k + 3]].map(map);
        let chord = (d[0] - a[0]).hypot(d[1] - a[1]);
        let off = |q: [f64; 2]| {
            if chord < 1e-12 {
                (q[0] - a[0]).hypot(q[1] - a[1])
            } else {
                ((q[0] - a[0]) * (d[1] - a[1]) - (q[1] - a[1]) * (d[0] - a[0])).abs() / chord
            }
        };
        let straight = off(b) < 1e-6 && off(c) < 1e-6;
        let len = (b[0] - a[0]).hypot(b[1] - a[1]) + (c[0] - b[0]).hypot(c[1] - b[1]) + (d[0] - c[0]).hypot(d[1] - c[1]);
        let n = if straight { 1 } else { ((len / step).ceil() as usize).clamp(4, 48) };
        for j in 0..n {
            let t = j as f64 / n as f64;
            let s = 1.0 - t;
            out.push([
                s * s * s * a[0] + 3.0 * s * s * t * b[0] + 3.0 * s * t * t * c[0] + t * t * t * d[0],
                s * s * s * a[1] + 3.0 * s * s * t * b[1] + 3.0 * s * t * t * c[1] + t * t * t * d[1],
            ]);
        }
    }
    out
}

/// Letters (or any closed outlines, in the cylinder's flat (arc length, width) coordinates)
/// wrapped onto the cylinder between radii `r0` < `r1`: every outline bends with the ring as
/// the Gallery plate does (both cylinders trimmed by the same loops, ruled walls between),
/// so a letter sits flush on the band all along it. Outlines inside another are its holes.
/// Returns the solids (only when `solids`) and the outlines on the outer radius as polylines.
pub(crate) fn wrapped_outlines(
    cyl: &Cyl,
    contours: &[Vec<[f64; 2]>],
    r0: f64,
    r1: f64,
    solids: bool,
) -> Result<(Vec<Geo>, Vec<Geo>), String> {
    let polys: Vec<Vec<[f64; 2]>> =
        contours.iter().map(|c| clean(c.clone(), true)).filter(|p| p.len() >= 3 && area(p).abs() > 1e-8).collect();
    // Nesting depth: even = an outline, odd = a hole of the smallest outline round it.
    let depth: Vec<usize> =
        (0..polys.len()).map(|i| (0..polys.len()).filter(|&j| j != i && inside(polys[i][0], &polys[j])).count()).collect();
    let mut groups: Vec<(usize, Vec<usize>)> = (0..polys.len()).filter(|&i| depth[i] % 2 == 0).map(|i| (i, Vec::new())).collect();
    for h in (0..polys.len()).filter(|&i| depth[i] % 2 == 1) {
        let owner = groups
            .iter_mut()
            .filter(|(o, _)| depth[*o] + 1 == depth[h] && inside(polys[h][0], &polys[*o]))
            .min_by(|a, b| area(&polys[a.0]).abs().total_cmp(&area(&polys[b.0]).abs()));
        if let Some((_, hs)) = owner {
            hs.push(h);
        }
    }
    let mut out = Vec::new();
    let mut lines = Vec::new();
    for (o, holes) in &groups {
        let outline = polys[*o].clone();
        let holes: Vec<Vec<[f64; 2]>> = holes.iter().map(|&h| clean(polys[h].clone(), false)).collect();
        for poly in std::iter::once(&outline).chain(&holes) {
            let mut pts: Vec<Vec3> = densify(poly, 0.25).iter().map(|q| cyl.at(*q, r1)).collect();
            pts.push(pts[0]);
            lines.push(Geo::Polyline { points: pts, closed: true });
        }
        if !solids {
            continue;
        }
        let mut loops_in: Vec<Vec<Nc>> = Vec::new();
        for poly in std::iter::once(&outline).chain(&holes) {
            loops_in.push(loop_curves(cyl, poly).ok_or("letter outline curves")?);
        }
        let base = |r: f64| -> Vec<Vec<Nc>> { loops_in.iter().map(|lp| lp.iter().map(|c| scaled(cyl, c, r)).collect()).collect() };
        let (inner, outer) = (base(r0), base(r1));
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &outline {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let pad = 0.2;
        let (t0, t1) = ((lo[0] - pad) / cyl.r, (hi[0] + pad) / cyl.r);
        let (y0, y1) = (lo[1] - pad, hi[1] + pad);
        let mut faces = Vec::new();
        for (r, lps) in [(r0, &inner), (r1, &outer)] {
            faces.push(Geo::Trimmed {
                surface: Box::new(patch(cyl, r, t0, t1, y0, y1)),
                loops: lps.iter().map(|lp| lp.iter().map(Nc::to_geo).collect()).collect(),
                display: None,
            });
        }
        for (a, b) in inner.iter().zip(&outer) {
            for (ca, cb) in a.iter().zip(b) {
                faces.push(wall(ca, cb));
            }
        }
        let shown = display(cyl, &outline, &holes, r0, r1);
        out.push(Geo::Brep { faces, solid: true, display: Some(Box::new(shown.geo("Letter", None, None))) });
    }
    Ok((out, lines))
}
