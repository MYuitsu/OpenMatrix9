// SPDX-License-Identifier: LGPL-2.1-or-later
//! Builder bodies as Lamynus solids: a band, wire or pipe is written as NURBS faces that the host
//! sews into one B-Rep solid ([`Geo::Brep`] with `solid: true`), the same kind of object the
//! Solid menu makes. The triangle mesh the builders already compute stays as the `display`
//! a build without the B-Rep kernel shows.
//!
//! Sections are closed loops of 2D points `(across, out)`. They are split at sharp corners
//! into chains; every chain becomes a cubic (or lower) curve through its points, and those
//! curves are carried around the ring:
//! * [`revolve_band`]: one section all the way round — an exact revolution (rational
//!   quarter circles), four faces per chain.
//! * [`pipe`]: a closed or open run of rings in 3D (rope strands, jump rings, knots);
//!   open runs get planar end caps.
//!
//! Neighbouring faces are built from the same poles along their shared edge, so the edges
//! coincide exactly and sewing never has to guess.
#![allow(clippy::needless_range_loop)]
use lamynus_addon_abi::session::{Geo, Vec3, add, cross, dist, dot, scale, sub};
use lamynus_addon_geom::exact::{self, H, Nc};
use lamynus_addon_geom::mesh::Frame;
use lamynus_addon_geom::{basis, find_span};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

fn h(p: Vec3, w: f64) -> H {
    [p[0] * w, p[1] * w, p[2] * w, w]
}

/// Most stations one face run interpolates (a smooth run is accurate with far fewer stations
/// than the display mesh has rings).
const MAX_STATIONS: usize = 24;

/// Turn at a section point above which the section has a corner (an edge on the body).
const CORNER_DEG: f64 = 28.0;

/// Indices where a closed loop of points has a corner, on any of the loops (all the same
/// length). At least three break points are returned so that no face closes on itself.
fn corners(loops: &[Vec<Vec3>]) -> Vec<usize> {
    let n = loops[0].len();
    let mut out = turns(loops, CORNER_DEG, true);
    // Split the longest chains until there are at least three.
    while out.len() < 3 {
        if out.is_empty() {
            out = vec![0, n / 3, 2 * n / 3];
            out.dedup();
            if out.len() < 3 {
                break;
            }
            continue;
        }
        let mut best = (0usize, 0usize);
        for (k, &a) in out.iter().enumerate() {
            let b = out[(k + 1) % out.len()];
            let len = (b + n - a - 1) % n + 1;
            if len > best.1 {
                best = (k, len);
            }
        }
        if best.1 < 2 {
            break;
        }
        let a = out[best.0];
        out.push((a + best.1 / 2) % n);
        out.sort_unstable();
        out.dedup();
    }
    out
}

/// Indices where runs of points (all the same length; closed loops or open runs) turn by more
/// than `deg` degrees on any of the runs.
fn turns(runs: &[Vec<Vec3>], deg: f64, closed: bool) -> Vec<usize> {
    let n = runs[0].len();
    let cos_lim = deg.to_radians().cos();
    (0..n)
        .filter(|&j| closed || (j > 0 && j + 1 < n))
        .filter(|&j| {
            runs.iter().any(|l| {
                if closed {
                    return turn_cos(l, j) < cos_lim;
                }
                let (a, b, c) = (l[(j + n - 1) % n], l[j], l[(j + 1) % n]);
                let (u, v) = (sub(b, a), sub(c, b));
                let (lu, lv) = (dot(u, u).sqrt(), dot(v, v).sqrt());
                lu > 1e-12 && lv > 1e-12 && dot(u, v) / (lu * lv) < cos_lim
            })
        })
        .collect()
}

/// How far a face may stray from the polygon the builder computed (its display mesh): the
/// shape the user approved is the polygon, so a smooth curve may not bulge away from it.
pub(crate) const FIT_TOL: f64 = 0.01;

/// The same along a run: how far the faces may pass from a station the run left out.
const RUN_TOL: f64 = 0.02;
/// [`RUN_TOL`] for a smooth path sampled by its display rings (knots, rope, bail).
const SMOOTH_TOL: f64 = 0.05;

fn seg_dist(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 1e-24 { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, add(a, scale(ab, t)))
}

/// Turn (cosine) at point `j` of a closed loop, skipping repeated points on either side.
fn turn_cos(l: &[Vec3], j: usize) -> f64 {
    let n = l.len();
    let b = l[j];
    let mut a = None;
    let mut c = None;
    for k in 1..n {
        let q = l[(j + n - k) % n];
        if dist(q, b) > 1e-9 {
            a = Some(q);
            break;
        }
    }
    for k in 1..n {
        let q = l[(j + k) % n];
        if dist(q, b) > 1e-9 {
            c = Some(q);
            break;
        }
    }
    match (a, c) {
        (Some(a), Some(c)) => {
            let (u, v) = (sub(b, a), sub(c, b));
            dot(u, v) / (dot(u, u).sqrt() * dot(v, v).sqrt())
        }
        _ => 1.0,
    }
}

/// Add break points until the curve of every chain stays within [`FIT_TOL`] of its polygon on
/// every loop (a polygon section is straight between its points: a cubic through uneven
/// points overshoots, so a sharper point there becomes an edge instead).
fn refine_breaks(loops: &[Vec<Vec3>], mut breaks: Vec<usize>) -> Option<Vec<usize>> {
    let n = loops[0].len();
    for _ in 0..n {
        let mut worst: Option<(f64, usize, usize)> = None; // (dev, a, b) point indices
        for idx in chains(n, &breaks) {
            if idx.len() < 3 {
                continue;
            }
            let runs: Vec<Vec<Vec3>> = loops.iter().map(|l| idx.iter().map(|&i| l[i]).collect()).collect();
            let curves = chain_curves(&runs)?;
            let t = shared_params(&runs);
            for (c, r) in curves.iter().zip(&runs) {
                for i in 0..r.len() - 1 {
                    for f in [0.25, 0.5, 0.75] {
                        let q = c.eval(t[i] + f * (t[i + 1] - t[i]));
                        let d = seg_dist(q, r[i], r[i + 1]);
                        if worst.is_none_or(|w| d > w.0) {
                            worst = Some((d, idx[i], idx[i + 1]));
                        }
                    }
                }
            }
        }
        let Some((d, a, b)) = worst else { break };
        if d <= FIT_TOL {
            break;
        }
        // Break at the sharper end of the worst segment that is not a break yet.
        let sharp = |j: usize| loops.iter().map(|l| turn_cos(l, j)).fold(1.0, f64::min);
        let cand: Vec<usize> = [a, b].into_iter().filter(|j| !breaks.contains(j)).collect();
        let Some(&j) = cand.iter().min_by(|x, y| sharp(**x).total_cmp(&sharp(**y))) else { break };
        breaks.push(j);
        breaks.sort_unstable();
    }
    Some(breaks)
}

/// Index runs of a closed loop of `n` points between break points (each run shares its end
/// with the next run's start).
fn chains(n: usize, breaks: &[usize]) -> Vec<Vec<usize>> {
    (0..breaks.len())
        .map(|k| {
            let (a, b) = (breaks[k], breaks[(k + 1) % breaks.len()]);
            let len = (b + n - a - 1) % n + 1;
            (0..=len).map(|i| (a + i) % n).collect()
        })
        .collect()
}

/// Chord parameters in [0, 1] averaged over several point runs of the same length; distinct
/// even where points repeat.
fn shared_params(runs: &[Vec<Vec3>]) -> Vec<f64> {
    let n = runs[0].len();
    let mut t = vec![0.0; n];
    for r in runs {
        let mut s = vec![0.0; n];
        for i in 1..n {
            s[i] = s[i - 1] + dist(r[i - 1], r[i]);
        }
        let total = s[n - 1];
        for i in 0..n {
            t[i] += if total > 1e-12 { s[i] / total } else { i as f64 / (n - 1) as f64 } / runs.len() as f64;
        }
    }
    for i in 1..n {
        if t[i] <= t[i - 1] + 1e-9 {
            t[i] = t[i - 1] + 1e-9;
        }
    }
    let last = t[n - 1];
    t.iter().map(|v| v / last).collect()
}

pub(crate) fn averaged_knots(t: &[f64], p: usize) -> Vec<f64> {
    let n = t.len();
    let mut k = vec![0.0; p + 1];
    for j in 1..n - p {
        k.push(t[j..j + p].iter().sum::<f64>() / p as f64);
    }
    k.extend(std::iter::repeat_n(1.0, p + 1));
    k
}

/// Poles of the degree-`p` curve through `pts` at `t` (dense elimination; runs are short).
pub(crate) fn through(pts: &[Vec3], t: &[f64], p: usize, knots: &[f64]) -> Option<Vec<Vec3>> {
    let n = pts.len();
    let mut a = vec![vec![0.0; n]; n];
    for (r, &u) in t.iter().enumerate() {
        let span = find_span(n, p, u, knots);
        for (i, v) in basis(span, u, p, knots).iter().enumerate() {
            a[r][span - p + i] = *v;
        }
    }
    let mut x = pts.to_vec();
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        a.swap(col, piv);
        x.swap(col, piv);
        let d = a[col][col];
        if d.abs() < 1e-14 {
            return None;
        }
        for row in 0..n {
            if row == col {
                continue;
            }
            let f = a[row][col] / d;
            if f == 0.0 {
                continue;
            }
            for c in col..n {
                a[row][c] -= f * a[col][c];
            }
            x[row] = sub(x[row], scale(x[col], f));
        }
    }
    Some((0..n).map(|i| scale(x[i], 1.0 / a[i][i])).collect())
}

/// Compatible curves (one per station) through the same chain of every station's loop.
fn chain_curves(runs: &[Vec<Vec3>]) -> Option<Vec<Nc>> {
    let n = runs[0].len();
    let p = 3.min(n - 1);
    let t = shared_params(runs);
    let knots = averaged_knots(&t, p);
    runs.iter()
        .map(|r| {
            let poles = through(r, &t, p, &knots)?;
            Some(Nc { degree: p, points: poles.iter().map(|q| h(*q, 1.0)).collect(), knots: knots.clone() })
        })
        .collect()
}

/// For loops of 2D section points (one loop per station, all the same length): per chain,
/// one compatible curve per station, in the section plane (`[across, out, 0]`).
fn section_chains(loops: &[Vec<[f64; 2]>]) -> Option<Vec<Vec<Nc>>> {
    let pts: Vec<Vec<Vec3>> = loops.iter().map(|l| l.iter().map(|q| [q[0], q[1], 0.0]).collect()).collect();
    let n = pts.first()?.len();
    if n < 3 || pts.iter().any(|l| l.len() != n) {
        return None;
    }
    let breaks = refine_breaks(&pts, corners(&pts))?;
    if breaks.len() < 2 {
        return None;
    }
    chains(n, &breaks)
        .iter()
        .map(|idx| {
            let runs: Vec<Vec<Vec3>> = pts.iter().map(|l| idx.iter().map(|&i| l[i]).collect()).collect();
            chain_curves(&runs)
        })
        .collect()
}

/// One constant section revolved all the way round the ring axis (+Y through the origin),
/// on the finger circle of radius `r`: an exact solid of revolution.
pub fn revolve_band(r: f64, section: &[[f64; 2]], axis: Vec3, display: Geo) -> Option<Geo> {
    let chains = section_chains(&[section.to_vec()])?;
    let w = FRAC_PI_4.cos();
    let mut faces = Vec::new();
    for ch in &chains {
        let c = &ch[0];
        for q in 0..4 {
            let t0 = q as f64 * FRAC_PI_2;
            // Rows along the section (u), three poles round the quarter (v).
            let rows: Vec<Vec<H>> = c
                .points
                .iter()
                .map(|p| {
                    let q2 = exact::euclid(*p);
                    let across = scale(axis, q2[0]);
                    let rho = r + q2[1];
                    let at = |t: f64, s: f64| add(across, scale([t.sin(), 0.0, t.cos()], rho * s));
                    vec![
                        h(at(t0, 1.0), p[3]),
                        h(at(t0 + FRAC_PI_4, 1.0 / w), p[3] * w),
                        h(at(t0 + FRAC_PI_2, 1.0), p[3]),
                    ]
                })
                .collect();
            faces.push(exact::surface(&rows, [c.degree, 2], [c.knots.clone(), vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]));
        }
    }
    Some(Geo::Brep { faces, solid: true, display: Some(Box::new(display)) })
}

/// Interpolate compatible sections round (`closed`) or along a run, and cut the result into
/// faces of at most a quarter of the run each.
fn split_round(sections: &[Nc], params: &[f64], closed: bool) -> Option<Vec<Geo>> {
    let (rows, knots) = exact::interpolate_across(sections, params, 3, closed)?;
    let q = 3.min(sections.len() - 1).max(1);
    let width = rows.first()?.len();
    // Small faces sew and check far faster than long ones (the kernel checks each face
    // against itself): about a dozen stations per face.
    let pieces = if closed { 4.max(sections.len() / 12) } else { 1 + sections.len() / 12 };
    let mut faces = Vec::new();
    for k in 0..pieces {
        let (a, b) = (k as f64 / pieces as f64, (k + 1) as f64 / pieces as f64);
        let mut cols: Vec<Nc> = Vec::with_capacity(width);
        for j in 0..width {
            let c = Nc { degree: q, points: rows.iter().map(|r| r[j]).collect(), knots: knots.clone() };
            cols.push(if pieces == 1 { c } else { c.part(a, b)? });
        }
        let nu = cols[0].points.len();
        let out: Vec<Vec<H>> = (0..nu).map(|i| cols.iter().map(|c| c.points[i]).collect()).collect();
        faces.push(exact::surface(&out, [q, sections[0].degree], [cols[0].knots.clone(), sections[0].knots.clone()]));
    }
    Some(faces)
}

/// A pipe through rings of 3D points (`rings[k]`: one closed loop per station, all the same
/// length, consecutive stations in order). `closed`: the run closes on itself (a jump ring,
/// a closed strand); otherwise both ends are capped with planar faces when `capped` (an open
/// tube, a polysurface, when not).
pub fn pipe(rings: &[Vec<Vec3>], closed: bool, capped: bool, display: Geo) -> Option<Geo> {
    pipe_with(rings, closed, capped, KINK_DEG, true, display)
}

/// Stations where a run turns by more than this many degrees end its faces (an edge).
pub const KINK_DEG: f64 = 20.0;

/// [`pipe`] with its own kink angle: a path that is smooth by design (a knot's woven strand)
/// passes 180 so no station is treated as an edge.
///
/// `polygon`: the rings are the real section (straight between points), so the faces keep
/// within [`FIT_TOL`] of them; otherwise they sample a smooth section (a round wire) and
/// the faces run smoothly through the points.
pub fn pipe_with(rings: &[Vec<Vec3>], closed: bool, capped: bool, kink_deg: f64, polygon: bool, display: Geo) -> Option<Geo> {
    let m = rings.len();
    let n = rings.first()?.len();
    if m < 2 || n < 3 || rings.iter().any(|l| l.len() != n) {
        return None;
    }
    // Faces must face outward (the kernel keeps their sense when it sews them into a solid:
    // an inside-out solid would subtract in a Boolean Union). The faces' sense follows the
    // rings' winding against the run, so a body that comes out inside-out is written again
    // with every ring reversed.
    if (closed || capped) && signed_volume(rings, closed) > 0.0 {
        let flipped: Vec<Vec<Vec3>> = rings.iter().map(|r| r.iter().rev().copied().collect()).collect();
        return pipe_with(&flipped, closed, capped, kink_deg, polygon, display);
    }
    // A round or oval wire: exact ellipse sections swept along it (light, like Matrix).
    if !polygon
        && let Some(g) = smooth_pipe(rings, closed, capped, &display)
    {
        return Some(g);
    }
    let breaks = if polygon { refine_breaks(rings, corners(rings))? } else { corners(rings) };
    let idx = chains(n, &breaks);
    // Stations where the run itself bends sharply (a signet's flat top meeting the shank):
    // the faces end there, so the body keeps that edge instead of rippling round it.
    let along: Vec<Vec<Vec3>> = (0..n).map(|j| rings.iter().map(|l| l[j]).collect()).collect();
    let mut kinks = if kink_deg >= 180.0 { Vec::new() } else { turns(&along, kink_deg, closed) };
    // A few stations of a real polygon (an award top's walls and bevel) are straight between
    // stations: every turning station is an edge, so a curve cannot bulge between them.
    if polygon && !closed && m < 8 {
        kinks = turns(&along, 0.5, false);
    }
    // Runs of stations: (stations, closed periodic run). A run whose faces would bulge
    // between two neighbouring stations of a real polygon gets an edge there instead
    // (`fit_run` asks for it) and the runs are cut again.
    let centre = |l: &Vec<Vec3>| scale(l.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / l.len() as f64);
    let cs: Vec<Vec3> = rings.iter().map(centre).collect();
    let mut runs_u: Vec<(Vec<usize>, bool)> = Vec::new();
    for _ in 0..m {
        kinks.sort_unstable();
        kinks.dedup();
        let mut ks = kinks.clone();
        let cut: Vec<(Vec<usize>, bool)> = if ks.is_empty() {
            vec![((0..m).collect(), closed)]
        } else if closed {
            if ks.len() == 1 {
                ks.push((ks[0] + m / 2) % m);
                ks.sort_unstable();
            }
            chains(m, &ks).into_iter().map(|c| (c, false)).collect()
        } else {
            let mut cuts = vec![0];
            cuts.extend(ks.iter().copied());
            cuts.push(m - 1);
            cuts.windows(2).map(|w| ((w[0]..=w[1]).collect(), false)).collect()
        };
        runs_u.clear();
        let mut split = None;
        for (st, periodic) in cut {
            let picked = decimate(rings, &cs, &st, periodic, polygon);
            match fit_run(rings, &cs, &st, periodic, picked, polygon) {
                Ok(p) => runs_u.push((p, periodic)),
                Err(k) => {
                    split = Some(k);
                    break;
                }
            }
        }
        match split {
            Some(k) if !kinks.contains(&k) => kinks.push(k),
            _ => break,
        }
    }
    let mut faces = Vec::new();
    let mut cap_loops: [Vec<Geo>; 2] = [Vec::new(), Vec::new()];
    for run in &idx {
        let runs: Vec<Vec<Vec3>> = rings.iter().map(|l| run.iter().map(|&i| l[i]).collect()).collect();
        let curves = chain_curves(&runs)?;
        if !closed {
            cap_loops[0].push(curves[0].to_geo());
            cap_loops[1].push(curves[m - 1].to_geo());
        }
        for (stations, periodic) in &runs_u {
            let sections: Vec<Nc> = stations.iter().map(|&k| curves[k].clone()).collect();
            let params = run_params(&stations.iter().map(|&k| &rings[k]).collect::<Vec<_>>(), *periodic);
            faces.extend(split_round(&sections, &params, *periodic)?);
        }
    }
    if !closed && capped {
        for (end, k) in [(0usize, 0usize), (1, m - 1)] {
            faces.push(planar_cap(&rings[k], std::mem::take(&mut cap_loops[end]))?);
        }
    }
    Some(Geo::Brep { faces, solid: closed || capped, display: Some(Box::new(display)) })
}

/// A round or oval wire through `rings` (each ring an ellipse sampled evenly round its
/// centre, as the wire builders make them: jump rings, knots, rope strands, bails), written
/// the way Matrix sweeps a circle profile along a rail: exact rational ellipse sections at a
/// few stations (one every ~15° the wire turns), interpolated along the wire. A ring that is
/// not such an ellipse returns `None` (the caller keeps the fitted faces).
fn smooth_pipe(rings: &[Vec<Vec3>], closed: bool, capped: bool, display: &Geo) -> Option<Geo> {
    let m = rings.len();
    let n = rings.first()?.len();
    if m < 3 || n < 8 || n % 4 != 0 {
        return None;
    }
    let centre = |l: &Vec<Vec3>| scale(l.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / l.len() as f64);
    // Each ring's ellipse: centre, semi-axes along ring[0] and ring[n/4].
    let mut ell: Vec<(Vec3, Vec3, Vec3)> = Vec::with_capacity(m);
    for r in rings {
        let c = centre(r);
        let (u, v) = (sub(r[0], c), sub(r[n / 4], c));
        for (j, p) in r.iter().enumerate() {
            let t = std::f64::consts::TAU * j as f64 / n as f64;
            let q = add(c, add(scale(u, t.cos()), scale(v, t.sin())));
            if dist(*p, q) > 0.01 * dot(u, u).sqrt().max(dot(v, v).sqrt()) + 1e-6 {
                return None;
            }
        }
        ell.push((c, u, v));
    }
    // Stations: every ~15° of turn of the wire (and both ends), at most one per ring.
    let cs: Vec<Vec3> = ell.iter().map(|e| e.0).collect();
    let tangent = |k: usize| {
        let (a, b) = if closed { ((k + m - 1) % m, (k + 1) % m) } else { (k.saturating_sub(1), (k + 1).min(m - 1)) };
        let d = sub(cs[b], cs[a]);
        scale(d, 1.0 / dot(d, d).sqrt().max(1e-12))
    };
    let mut picked = vec![0usize];
    let mut last_t = tangent(0);
    let mut since = 0.0;
    for k in 1..m {
        let t = tangent(k);
        since += dot(last_t, t).clamp(-1.0, 1.0).acos();
        last_t = t;
        if since >= 15f64.to_radians() || (!closed && k == m - 1) {
            picked.push(k);
            since = 0.0;
        }
    }
    if closed && picked.len() < 8 {
        picked = (0..8).map(|i| i * m / 8).collect();
    }
    if !closed && picked.len() < 2 {
        return None;
    }
    // Exact ellipse sections (unit circle's rational quarters mapped by the ellipse's axes).
    let w = FRAC_PI_4.cos();
    let unit_circle: [([f64; 2], f64); 9] = [
        ([1.0, 0.0], 1.0), ([1.0, 1.0], w), ([0.0, 1.0], 1.0), ([-1.0, 1.0], w), ([-1.0, 0.0], 1.0),
        ([-1.0, -1.0], w), ([0.0, -1.0], 1.0), ([1.0, -1.0], w), ([1.0, 0.0], 1.0),
    ];
    let sk = vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0];
    let section = |k: usize| -> Nc {
        let (c, u, v) = ell[k];
        let points = unit_circle.iter().map(|(q, wt)| h(add(c, add(scale(u, q[0]), scale(v, q[1]))), *wt)).collect();
        Nc { degree: 2, points, knots: sk.clone() }
    };
    let sections: Vec<Nc> = picked.iter().map(|&k| section(k)).collect();
    let ring_refs: Vec<&Vec<Vec3>> = picked.iter().map(|&k| &rings[k]).collect();
    let params = run_params(&ring_refs, closed);
    let (rows, knots_u) = exact::interpolate_across(&sections, &params, 3, closed)?;
    let qd = 3.min(sections.len() - 1).max(1);
    let width = rows.first()?.len();
    let pieces = if closed { 4.max(sections.len() / 12) } else { 1 + sections.len() / 12 };
    let mut faces = Vec::new();
    for a in 0..pieces {
        let (a0, a1) = (a as f64 / pieces as f64, (a + 1) as f64 / pieces as f64);
        let cols: Vec<Nc> = (0..width)
            .map(|j| {
                let c = Nc { degree: qd, points: rows.iter().map(|r| r[j]).collect(), knots: knots_u.clone() };
                if pieces == 1 { Some(c) } else { c.part(a0, a1) }
            })
            .collect::<Option<_>>()?;
        let nrow = cols[0].points.len();
        for b in 0..4 {
            let (b0, b1) = (b as f64 / 4.0, (b + 1) as f64 / 4.0);
            let mut out: Vec<Vec<H>> = Vec::with_capacity(nrow);
            let mut vk = Vec::new();
            for i in 0..nrow {
                let c = Nc { degree: 2, points: cols.iter().map(|c| c.points[i]).collect(), knots: sk.clone() }.part(b0, b1)?;
                vk = c.knots.clone();
                out.push(c.points);
            }
            faces.push(exact::surface(&out, [qd, 2], [cols[0].knots.clone(), vk]));
        }
    }
    if !closed && capped {
        for (k, sec) in [(picked[0], &sections[0]), (picked[picked.len() - 1], &sections[sections.len() - 1])] {
            let quarters: Vec<Geo> = (0..4).map(|b| sec.part(b as f64 / 4.0, (b + 1) as f64 / 4.0).map(|c| c.to_geo())).collect::<Option<_>>()?;
            faces.push(planar_cap(&rings[k], quarters)?);
        }
    }
    Some(Geo::Brep { faces, solid: closed || capped, display: Some(Box::new(display.clone())) })
}

/// The stations a run keeps at first: a smooth run needs far fewer stations than its
/// display mesh — at most `MAX_STATIONS` (evenly, with both ends), more for a run that winds
/// a lot (a knot: one every ~10° it turns), but no closer than about half the section's
/// size along the run (finer stations add poles, and weight, without changing the shape).
fn decimate(rings: &[Vec<Vec3>], cs: &[Vec3], st: &[usize], periodic: bool, polygon: bool) -> Vec<usize> {
    let len = st.len();
    let mut turn = 0.0;
    for w in st.windows(3) {
        let (u, v) = (sub(cs[w[1]], cs[w[0]]), sub(cs[w[2]], cs[w[1]]));
        let (lu, lv) = (dot(u, u).sqrt(), dot(v, v).sqrt());
        if lu > 1e-12 && lv > 1e-12 {
            turn += (dot(u, v) / (lu * lv)).clamp(-1.0, 1.0).acos().to_degrees();
        }
    }
    let size = rings[st[0]].iter().map(|p| dist(*p, cs[st[0]])).fold(0.0, f64::max) * 2.0;
    let length: f64 = st.windows(2).map(|w| dist(cs[w[0]], cs[w[1]])).sum();
    // A smooth path (a knot's or rope's strand, sampled finely for the display) needs a
    // station only every ~30° it turns and about one section size apart: a cubic through
    // them stays within a few µm of the arc, and a long strand stays light (a 6 × 8 knot
    // otherwise has thousands of stations and goes over the document's point budget).
    let (step_deg, spacing) = if polygon { (10.0, 0.5) } else { (30.0, 1.0) };
    let by_size = (length / (spacing * size).max(1e-6)).ceil() as usize;
    let target = MAX_STATIONS.max(((turn / step_deg).ceil() as usize).min(by_size));
    let keep = if periodic { target } else { target + 1 };
    if len <= keep {
        return st.to_vec();
    }
    let mut picked: Vec<usize> = if periodic {
        (0..target).map(|k| st[k * len / target]).collect()
    } else {
        (0..=target).map(|k| st[(k * (len - 1) + target / 2) / target]).collect()
    };
    picked.dedup();
    picked
}

/// Fit a run through its kept stations: put dropped stations back until the faces pass within
/// [`RUN_TOL`] of every station's ring (a knot's over/under passes, a tight bend). For a real
/// polygon (`polygon`) the faces must also stay on the straight segments between stations;
/// where they bulge between two kept neighbours, `Err(station)` asks for an edge there.
fn fit_run(
    rings: &[Vec<Vec3>],
    cs: &[Vec3],
    st: &[usize],
    periodic: bool,
    mut picked: Vec<usize>,
    polygon: bool,
) -> Result<Vec<usize>, usize> {
    let n = rings[st[0]].len();
    let pos = |k: usize| st.iter().position(|&s| s == k).unwrap_or(0);
    // Light faces still: at most four times the stations first kept.
    let cap = (picked.len() * 4).min(st.len());
    let sharp = |i: usize| {
        // Turn of the run at position `i` of `st` (0 at an open run's ends).
        let len = st.len();
        if !periodic && (i == 0 || i + 1 >= len) {
            return -1.0;
        }
        let (a, b, c) = (cs[st[(i + len - 1) % len]], cs[st[i]], cs[st[(i + 1) % len]]);
        let (u, v) = (sub(b, a), sub(c, b));
        let (lu, lv) = (dot(u, u).sqrt(), dot(v, v).sqrt());
        if lu > 1e-12 && lv > 1e-12 { 1.0 - dot(u, v) / (lu * lv) } else { 0.0 }
    };
    for _ in 0..=st.len() {
        let m = picked.len();
        if m < 2 {
            return Ok(picked);
        }
        let params = run_params(&picked.iter().map(|&k| &rings[k]).collect::<Vec<_>>(), periodic);
        let sections: Vec<Nc> = picked
            .iter()
            .map(|&k| Nc { degree: 1, points: rings[k].iter().map(|p| h(*p, 1.0)).collect(), knots: Vec::new() })
            .collect();
        let Some((rows, knots)) = exact::interpolate_across(&sections, &params, 3, periodic) else { return Ok(picked) };
        let q = 3.min(m - 1).max(1);
        if q == 1 {
            return Ok(picked);
        }
        let cols: Vec<Nc> = (0..n)
            .map(|j| Nc { degree: q, points: rows.iter().map(|r| r[j]).collect(), knots: knots.clone() })
            .collect();
        // Worst gap: (distance, position in `st`, at a station (true) or a segment middle).
        let mut worst = (0.0, usize::MAX, true);
        // The worst dropped station of each span, when it misses: all of them go back at
        // once (one interpolation per round, not one per station: a long knot strand).
        let mut misses: Vec<usize> = Vec::new();
        let station_tol = if !polygon { SMOOTH_TOL } else { RUN_TOL };
        for seg in 0..(if periodic { m } else { m - 1 }) {
            let (a, b) = (pos(picked[seg]), if seg + 1 < m { pos(picked[seg + 1]) } else { st.len() });
            let (ua, ub) = (params[seg], params[seg + 1]);
            // Distance of a point to a column curve over this span (sampled, then refined
            // round the best sample): the gap across the run, not along it.
            let near = |c: &Nc, p: Vec3| {
                let steps = 12;
                let mut best = (f64::MAX, ua);
                for k in 0..=steps {
                    let u = ua + (ub - ua) * k as f64 / steps as f64;
                    let d = dist(c.eval(u), p);
                    if d < best.0 {
                        best = (d, u);
                    }
                }
                let mut hw = (ub - ua) / steps as f64;
                for _ in 0..14 {
                    hw *= 0.5;
                    for u in [best.1 - hw, best.1 + hw] {
                        let u = u.clamp(ua, ub);
                        let d = dist(c.eval(u), p);
                        if d < best.0 {
                            best = (d, u);
                        }
                    }
                }
                best.0
            };
            let ring_at = |i: usize| &rings[st[i % st.len()]];
            let mut span_worst = (0.0, usize::MAX);
            for i in a + 1..b {
                let ring = ring_at(i);
                let d = (0..n).map(|j| near(&cols[j], ring[j])).fold(0.0, f64::max);
                if d > worst.0 {
                    worst = (d, i, true);
                }
                if d > span_worst.0 {
                    span_worst = (d, i);
                }
            }
            if span_worst.0 > station_tol {
                misses.push(span_worst.1);
            }
            // (Only a short run is a polygon along it, like an award top's walls; a long run
            // samples a smooth path, where chord middles are not the shape.)
            if polygon && st.len() < 8 {
                for i in a..b {
                    let (r0, r1) = (ring_at(i), ring_at(i + 1));
                    let d = (0..n).map(|j| near(&cols[j], scale(add(r0[j], r1[j]), 0.5))).fold(0.0, f64::max);
                    if d > worst.0 + 1e-12 {
                        worst = (d, i, false);
                    }
                }
            }
        }
        // A smooth path's display rings are its coarse samples (knots, rope: 0.06–0.2 mm from
        // the true strand), so the faces follow them more loosely.
        let tol = if !polygon { SMOOTH_TOL } else if worst.2 { RUN_TOL } else { FIT_TOL.max(RUN_TOL) };
        if worst.0 <= tol || worst.1 == usize::MAX {
            return Ok(picked);
        }
        if misses.len() > 1 && picked.len() < cap {
            let room = cap - picked.len();
            if misses.len() > room {
                // Keep the spans' worst first when the cap is near.
                misses.truncate(room);
            }
            picked.extend(misses.iter().map(|&i| st[i % st.len()]));
            picked.sort_by_key(|&k| pos(k));
            picked.dedup();
            continue;
        }
        let len = st.len();
        let (i, at_station) = (worst.1, worst.2);
        let dropped = |i: usize| !picked.contains(&st[i % len]);
        let add = if at_station {
            Some(i)
        } else if dropped(i) {
            Some(i)
        } else if dropped(i + 1) {
            Some((i + 1) % len)
        } else {
            None
        };
        match add {
            Some(i) if picked.len() < cap => {
                picked.push(st[i]);
                picked.sort_by_key(|&k| pos(k));
            }
            Some(_) => return Ok(picked),
            None => {
                // Both ends kept: an edge at the sharper one (never an open run's end).
                let (s0, s1) = (sharp(i), sharp((i + 1) % len));
                let k = if s0 >= s1 { i } else { (i + 1) % len };
                if sharp(k) <= 0.0 {
                    return Ok(picked);
                }
                return Err(st[k]);
            }
        }
    }
    Ok(picked)
}

/// Volume of the closed polyhedron through the rings (quads between neighbouring rings, fans
/// at an open run's ends). Its quads turn the other way from the faces (a face's normal is
/// along-run × along-section), so the faces face outward when this is negative (checked in
/// the app: OCCT's Boolean Union of a signet and an award top).
fn signed_volume(rings: &[Vec<Vec3>], closed: bool) -> f64 {
    let (m, n) = (rings.len(), rings[0].len());
    let tri = |a: Vec3, b: Vec3, c: Vec3| dot(a, cross(b, c)) / 6.0;
    let mut v = 0.0;
    for k in 0..(if closed { m } else { m - 1 }) {
        let (r0, r1) = (&rings[k], &rings[(k + 1) % m]);
        for j in 0..n {
            let (a, b, c, d) = (r0[j], r0[(j + 1) % n], r1[(j + 1) % n], r1[j]);
            v += tri(a, b, c) + tri(a, c, d);
        }
    }
    if !closed {
        for (r, sign) in [(&rings[0], 1.0), (&rings[m - 1], -1.0)] {
            let c = scale(r.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n as f64);
            for j in 0..n {
                v += sign * tri(c, r[(j + 1) % n], r[j]);
            }
        }
    }
    v
}

/// Parameters of stations along a run: chord length of the ring centres (one more value,
/// 1.0, closing a periodic run).
fn run_params(rings: &[&Vec<Vec3>], periodic: bool) -> Vec<f64> {
    let m = rings.len();
    let centre = |l: &Vec<Vec3>| scale(l.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / l.len() as f64);
    let cs: Vec<Vec3> = rings.iter().map(|l| centre(l)).collect();
    let mut s = vec![0.0];
    for k in 1..m {
        s.push(s[k - 1] + dist(cs[k - 1], cs[k]).max(1e-9));
    }
    let total = s[m - 1] + if periodic { dist(cs[m - 1], cs[0]).max(1e-9) } else { 0.0 };
    let mut params: Vec<f64> = s.iter().map(|v| v / total).collect();
    if periodic {
        params.push(1.0);
    } else {
        params[m - 1] = 1.0;
    }
    params
}

/// A planar face bounded by `loop_curves` (end to end), on the plane of the points `ring`.
fn planar_cap(ring: &[Vec3], loop_curves: Vec<Geo>) -> Option<Geo> {
    let n = ring.len();
    let c = scale(ring.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n as f64);
    // Newell normal.
    let mut nrm = [0.0; 3];
    for i in 0..n {
        nrm = add(nrm, cross(sub(ring[i], c), sub(ring[(i + 1) % n], c)));
    }
    if dot(nrm, nrm).sqrt() < 1e-12 {
        return None;
    }
    // The end must be flat: a cap can only close it if its outline lies on the plane.
    let unit = scale(nrm, 1.0 / dot(nrm, nrm).sqrt());
    // (The kernel projects the cap's edges onto its plane exactly: they must lie on it.)
    if ring.iter().any(|p| dot(sub(*p, c), unit).abs() > 1e-6) {
        return None;
    }
    let f = Frame::new(c, nrm, sub(ring[0], c));
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in ring {
        let l = f.local(*p);
        (x0, x1, y0, y1) = (x0.min(l[0]), x1.max(l[0]), y0.min(l[1]), y1.max(l[1]));
    }
    let m = 0.1 * (x1 - x0).max(y1 - y0) + 0.05;
    let corner = |x: f64, y: f64| f.point([x, y, 0.0]);
    let plane = Geo::Surface {
        degree: [1, 1],
        size: [2, 2],
        points: vec![corner(x0 - m, y0 - m), corner(x0 - m, y1 + m), corner(x1 + m, y0 - m), corner(x1 + m, y1 + m)],
        weights: Vec::new(),
        knots: [vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]],
    };
    Some(Geo::Trimmed { surface: Box::new(plane), loops: vec![loop_curves], display: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faces(g: &Geo) -> &[Geo] {
        match g {
            Geo::Brep { faces, solid: true, .. } => faces,
            _ => panic!("not a solid"),
        }
    }

    #[test]
    fn rectangle_section_revolves_into_sixteen_exact_faces() {
        let sec = vec![[1.5, 0.0], [1.5, 1.6], [-1.5, 1.6], [-1.5, 0.0]];
        let g = revolve_band(8.66, &sec, [0.0, 1.0, 0.0], Geo::Point { point: [0.0; 3] }).unwrap();
        assert_eq!(faces(&g).len(), 16);
        // Every face corner lies on the circle of its section point.
        for f in faces(&g) {
            let Geo::Surface { points, weights, .. } = f else { panic!() };
            assert_eq!(points.len(), weights.len());
            for (p, w) in points.iter().zip(weights) {
                let rho = (p[0] * p[0] + p[2] * p[2]).sqrt();
                if (*w - 1.0).abs() < 1e-12 {
                    assert!((rho - 8.66).abs() < 1e-9 || (rho - 10.26).abs() < 1e-9, "{rho}");
                }
            }
        }
    }

    #[test]
    fn corners_split_a_channel_section_at_every_turn() {
        let sec = vec![[1.5, 0.0], [1.5, 2.0], [0.6, 2.0], [0.6, 1.0], [-0.6, 1.0], [-0.6, 2.0], [-1.5, 2.0], [-1.5, 0.0]];
        let pts: Vec<Vec3> = sec.iter().map(|q| [q[0], q[1], 0.0]).collect();
        assert_eq!(corners(&[pts]).len(), 8);
        // A smooth loop still gets three faces round its section.
        let round: Vec<Vec3> = (0..32).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 32.0;
            [a.cos(), a.sin(), 0.0]
        }).collect();
        assert_eq!(corners(&[round]).len(), 3);
    }
}


/// Control points of the uniform periodic cubic B-spline through `pts` at equal steps
/// (P_i = (Q_{i-1} + 4 Q_i + Q_{i+1}) / 6, solved by Gauss-Seidel: the system is strongly
/// diagonally dominant).
pub(crate) fn periodic_through(pts: &[Vec3]) -> Vec<Vec3> {
    let n = pts.len();
    let mut q = pts.to_vec();
    for _ in 0..60 {
        for i in 0..n {
            let s = add(q[(i + n - 1) % n], q[(i + 1) % n]);
            q[i] = scale(sub(scale(pts[i], 6.0), s), 0.25);
        }
    }
    q
}

/// The clamped closed cubic (domain [0, 1]) of the uniform periodic poles `q`.
pub(crate) fn closed_cubic(q: &[Vec3]) -> Option<Nc> {
    let n = q.len();
    let points: Vec<H> = (0..n + 3).map(|i| h(q[i % n], 1.0)).collect();
    let knots: Vec<f64> = (0..n + 7).map(|j| j as f64 / n as f64).collect();
    let a = 3.0 / n as f64;
    Nc { degree: 3, points, knots }.part(a, a + 1.0)
}

/// `ring` resampled to `n` points evenly by length, starting at its first point.
fn resample_loop(ring: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = ring.len();
    let mut s = vec![0.0];
    for i in 0..m {
        s.push(s[i] + dist(ring[i], ring[(i + 1) % m]));
    }
    let total = s[m].max(1e-12);
    let mut out = Vec::with_capacity(n);
    let mut k = 0;
    for j in 0..n {
        let t = total * j as f64 / n as f64;
        while k + 1 < m && s[k + 1] <= t {
            k += 1;
        }
        let seg = (s[k + 1] - s[k]).max(1e-12);
        let f = ((t - s[k]) / seg).clamp(0.0, 1.0);
        out.push(add(ring[k], scale(sub(ring[(k + 1) % m], ring[k]), f)));
    }
    out
}

/// A closed ring body (a band round the finger: every station a closed section, the run of
/// stations closed) as a light NURBS solid, the way Matrix sweeps a few profiles round the
/// ring rail: `stations` sections picked from `rings`, each a closed cubic through
/// `per_section` points, interpolated round the ring. The result has
/// `stations × per_section` poles (cut into 4 × 4 faces so the kernel sews them quickly),
/// instead of faces fitted to the display mesh.
pub fn loft_rings(rings: &[Vec<Vec3>], stations: usize, per_section: usize, display: Geo) -> Option<Geo> {
    let m = rings.len();
    if m < 4 || rings.iter().any(|r| r.len() < 3) {
        return None;
    }
    let flip = signed_volume(rings, true) > 0.0;
    let stations = stations.clamp(4, m);
    let picked: Vec<Vec<Vec3>> = (0..stations)
        .map(|k| {
            let r = &rings[k * m / stations];
            let r: Vec<Vec3> = if flip { r.iter().rev().copied().collect() } else { r.clone() };
            resample_loop(&r, per_section)
        })
        .collect();
    // Poles round each section, then round the ring (column by column).
    let mut grid: Vec<Vec<Vec3>> = picked.iter().map(|p| periodic_through(p)).collect();
    for j in 0..per_section {
        let col: Vec<Vec3> = grid.iter().map(|r| r[j]).collect();
        for (k, q) in periodic_through(&col).into_iter().enumerate() {
            grid[k][j] = q;
        }
    }
    let _ = display;
    loft_poles(&grid, "Ring body")
}

/// A closed ring body from a grid of poles (`grid[k]`: the closed control polygon of station
/// `k`, stations in order round the ring, all the same length): uniform periodic cubic in both
/// directions (Rhino's Loose loft of closed sections, closed), cut into 4 × 4 faces. The
/// display mesh is the surface itself, sampled. A grid that would face inward is reversed.
pub fn loft_poles(grid: &[Vec<Vec3>], name: &str) -> Option<Geo> {
    let m = grid.len();
    let n = grid.first()?.len();
    if m < 4 || n < 4 || grid.iter().any(|r| r.len() != n) {
        return None;
    }
    if signed_volume(grid, true) > 0.0 {
        let flipped: Vec<Vec<Vec3>> = grid.iter().map(|r| r.iter().rev().copied().collect()).collect();
        return loft_poles(&flipped, name);
    }
    let sections: Vec<Nc> = grid.iter().map(|q| closed_cubic(q)).collect::<Option<_>>()?;
    let (rows, knots_v, qd) = exact::loose_across(&sections, true)?;
    ring_faces(&rows, &knots_v, qd, &sections[0].knots, name)
}

/// Faces (4 × 4) and a closed display grid of a closed ring body given by its poles:
/// `rows[i][j]`, pole `i` round the ring (clamped, `knots_v`, degree `qd`), `j` round the
/// section (closed cubic with `sec_knots`).
fn ring_faces(rows: &[Vec<H>], knots_v: &[f64], qd: usize, sec_knots: &[f64], name: &str) -> Option<Geo> {
    let width = rows.first()?.len();
    let pieces = 4;
    let mut faces = Vec::new();
    for a in 0..pieces {
        let (a0, a1) = (a as f64 / pieces as f64, (a + 1) as f64 / pieces as f64);
        let cols: Vec<Nc> = (0..width)
            .map(|j| Nc { degree: qd, points: rows.iter().map(|r| r[j]).collect(), knots: knots_v.to_vec() }.part(a0, a1))
            .collect::<Option<_>>()?;
        let nu = cols[0].points.len();
        for b in 0..pieces {
            let (b0, b1) = (b as f64 / pieces as f64, (b + 1) as f64 / pieces as f64);
            let mut out: Vec<Vec<H>> = Vec::with_capacity(nu);
            let mut vk = Vec::new();
            for i in 0..nu {
                let c = Nc { degree: 3, points: cols.iter().map(|c| c.points[i]).collect(), knots: sec_knots.to_vec() }.part(b0, b1)?;
                vk = c.knots.clone();
                out.push(c.points);
            }
            let face = exact::surface(&out, [qd, 3], [cols[0].knots.clone(), vk]);
            faces.push(face);
        }
    }
    // The display: the whole surface sampled on a closed grid that keeps every knot (each
    // station and section break is a grid line), seams shared, so it is closed and exact at
    // the stations.
    let samples = |knots: &[f64], per: usize| -> Vec<f64> {
        let mut k: Vec<f64> = knots.iter().copied().filter(|v| (0.0..1.0).contains(v)).collect();
        k.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        k.push(1.0);
        let mut out = Vec::new();
        for w in k.windows(2) {
            for s in 0..per {
                out.push(w[0] + (w[1] - w[0]) * s as f64 / per as f64);
            }
        }
        out
    };
    let us = samples(knots_v, 3);
    let vs = samples(sec_knots, 2);
    let full = exact::surface(rows, [qd, 3], [knots_v.to_vec(), sec_knots.to_vec()]);
    let srf = lamynus_addon_geom::nurbs::Srf::of(&full)?;
    let (nu, nv) = (us.len(), vs.len());
    let verts: Vec<Vec3> = us.iter().flat_map(|&u| vs.iter().map(move |&v| (u, v))).map(|(u, v)| srf.at(u, v)).collect();
    let mut triangles = Vec::with_capacity(2 * nu * nv);
    let at = |i: usize, j: usize| ((i % nu) * nv + j % nv) as u32;
    for i in 0..nu {
        for j in 0..nv {
            let (p, q, r, t) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            triangles.push([p, q, r]);
            triangles.push([p, r, t]);
        }
    }
    let display = lamynus_addon_geom::mesh::Mesh { vertices: verts, triangles };
    Some(Geo::Brep { faces, solid: true, display: Some(Box::new(display.geo(name, None, None))) })
}


/// A closed ring body through sections: `targets[k]` is the closed control polygon of station
/// `k` (stations in order round the ring). The ring is cut at the stations in `edges` into
/// open runs, each interpolated through its stations (chord-length parameters), so the
/// surface passes through every section and keeps a crisp edge at each cut (a signet's seal
/// outline). Sections whose top poles are coplanar give an exactly planar run between them.
pub fn loft_through(targets: &[Vec<Vec3>], edges: &[usize], name: &str) -> Option<Geo> {
    let m = targets.len();
    let n = targets.first()?.len();
    if m < 4 || n < 4 || targets.iter().any(|r| r.len() != n) {
        return None;
    }
    if signed_volume(targets, true) > 0.0 {
        let flipped: Vec<Vec<Vec3>> = targets.iter().map(|r| r.iter().rev().copied().collect()).collect();
        return loft_through(&flipped, edges, name);
    }
    let sections: Vec<Nc> = targets.iter().map(|q| closed_cubic(q)).collect::<Option<_>>()?;
    let sec_knots = sections[0].knots.clone();
    let mut cuts: Vec<usize> = edges.iter().copied().filter(|&k| k < m).collect();
    cuts.sort_unstable();
    cuts.dedup();
    if cuts.len() < 2 {
        return None;
    }
    let mut faces = Vec::new();
    // Display rows round the ring (each run without its last station, which starts the next).
    let vs = {
        let mut k: Vec<f64> = sec_knots.iter().copied().filter(|v| (0.0..1.0).contains(v)).collect();
        k.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        k.push(1.0);
        let mut out = Vec::new();
        for w in k.windows(2) {
            for s in 0..2 {
                out.push(w[0] + (w[1] - w[0]) * s as f64 / 2.0);
            }
        }
        out
    };
    let mut verts: Vec<Vec3> = Vec::new();
    let mut nu = 0usize;
    for (ci, &c0) in cuts.iter().enumerate() {
        let c1 = cuts[(ci + 1) % cuts.len()];
        let idx: Vec<usize> = if c1 > c0 { (c0..=c1).collect() } else { (c0..m).chain(0..=c1).collect() };
        let run: Vec<Nc> = idx.iter().map(|&k| sections[k].clone()).collect();
        let params = run_params(&idx.iter().map(|&k| &targets[k]).collect::<Vec<_>>(), false);
        let (rows, knots_u) = exact::interpolate_across(&run, &params, 3, false)?;
        let qd = 3.min(run.len() - 1).max(1);
        let width = rows.first()?.len();
        let pieces_u = 1 + run.len() / 8;
        for a in 0..pieces_u {
            let (a0, a1) = (a as f64 / pieces_u as f64, (a + 1) as f64 / pieces_u as f64);
            let cols: Vec<Nc> = (0..width)
                .map(|j| {
                    let c = Nc { degree: qd, points: rows.iter().map(|r| r[j]).collect(), knots: knots_u.clone() };
                    if pieces_u == 1 { Some(c) } else { c.part(a0, a1) }
                })
                .collect::<Option<_>>()?;
            let nrow = cols[0].points.len();
            for b in 0..4 {
                let (b0, b1) = (b as f64 / 4.0, (b + 1) as f64 / 4.0);
                let mut out: Vec<Vec<H>> = Vec::with_capacity(nrow);
                let mut vk = Vec::new();
                for i in 0..nrow {
                    let c = Nc { degree: 3, points: cols.iter().map(|c| c.points[i]).collect(), knots: sec_knots.clone() }.part(b0, b1)?;
                    vk = c.knots.clone();
                    out.push(c.points);
                }
                faces.push(exact::surface(&out, [qd, 3], [cols[0].knots.clone(), vk]));
            }
        }
        // Display: the run sampled at its stations and between them.
        let full = exact::surface(&rows, [qd, 3], [knots_u.clone(), sec_knots.clone()]);
        let srf = lamynus_addon_geom::nurbs::Srf::of(&full)?;
        let mut us = Vec::new();
        for w in params[..idx.len()].windows(2) {
            for s in 0..3 {
                us.push(w[0] + (w[1] - w[0]) * s as f64 / 3.0);
            }
        }
        for &u in &us {
            for &v in &vs {
                verts.push(srf.at(u, v));
            }
        }
        nu += us.len();
    }
    let nv = vs.len();
    let mut triangles = Vec::with_capacity(2 * nu * nv);
    let at = |i: usize, j: usize| ((i % nu) * nv + j % nv) as u32;
    for i in 0..nu {
        for j in 0..nv {
            let (p, q, r, t) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            triangles.push([p, q, r]);
            triangles.push([p, r, t]);
        }
    }
    let display = lamynus_addon_geom::mesh::Mesh { vertices: verts, triangles };
    Some(Geo::Brep { faces, solid: true, display: Some(Box::new(display.geo(name, None, None))) })
}
