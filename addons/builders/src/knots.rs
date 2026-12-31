// SPDX-License-Identifier: LGPL-2.1-or-later
//! Knot builders: Freeform Knot (multi-curve intersection weaving) and Knot Builder (Celtic grid).
use super::{built_with, curves};
use lamynus_addon_abi::session::{Event, Geo, Input, Reply, Vec3, fmt};
use lamynus_addon_geom::mesh::{self, Mesh};
use lamynus_addon_geom::path::Path;
use serde_json::json;
use std::collections::{BTreeMap, VecDeque};
use std::f64::consts::{PI, TAU};

/// Over/under heights along a planar path (CPlane local xy): at each crossing the first pass
/// goes over, the second under, alternating along the path (a woven knot).
pub fn weave(points: &[[f64; 2]], closed: bool, pass: f64, reach: f64) -> Vec<f64> {
    weave_all(&[(points, closed)], pass, reach)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// Over/under heights along multiple planar paths, accounting for both self-intersections and
/// pairwise intersections between distinct curves. Guarantees every crossing has opposite signs.
pub fn weave_all(paths: &[(&[[f64; 2]], bool)], pass: f64, reach: f64) -> Vec<Vec<f64>> {
    if paths.is_empty() {
        return Vec::new();
    }
    let mut s_at: Vec<Vec<f64>> = Vec::with_capacity(paths.len());
    for &(pts, closed) in paths {
        let n = pts.len();
        let mut s = vec![0.0; n + 1];
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            s[i + 1] = s[i] + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        }
        if !closed && !s.is_empty() {
            s[n] = s[n.saturating_sub(1)];
        }
        s_at.push(s);
    }

    #[derive(Clone, Copy)]
    struct Visit {
        s: f64,
        crossing: usize,
        side: usize,
    }

    let mut seen: Vec<[f64; 2]> = Vec::new();
    let mut visits_by_curve: Vec<Vec<Visit>> = vec![Vec::new(); paths.len()];
    let mut crossings: Vec<[Option<(usize, usize)>; 2]> = Vec::new();

    for c0 in 0..paths.len() {
        let (pts0, closed0) = paths[c0];
        let n0 = pts0.len();
        if n0 < 2 {
            continue;
        }
        let m0 = if closed0 { n0 } else { n0 - 1 };
        for i in 0..m0 {
            let (p, q) = (pts0[i], pts0[(i + 1) % n0]);
            for c1 in c0..paths.len() {
                let (pts1, closed1) = paths[c1];
                let n1 = pts1.len();
                if n1 < 2 {
                    continue;
                }
                let m1 = if closed1 { n1 } else { n1 - 1 };
                let j_start = if c0 == c1 { i + 2 } else { 0 };
                for j in j_start..m1 {
                    if c0 == c1 && closed0 && i == 0 && j == m0 - 1 {
                        continue;
                    }
                    let (r, s) = (pts1[j], pts1[(j + 1) % n1]);
                    let d = (q[0] - p[0]) * (s[1] - r[1]) - (q[1] - p[1]) * (s[0] - r[0]);
                    if d.abs() < 1e-12 {
                        continue;
                    }
                    let t = ((r[0] - p[0]) * (s[1] - r[1]) - (r[1] - p[1]) * (s[0] - r[0])) / d;
                    let u = ((r[0] - p[0]) * (q[1] - p[1]) - (r[1] - p[1]) * (q[0] - p[0])) / d;
                    let eps = 1e-9;
                    if (-eps..=1.0 + eps).contains(&t) && (-eps..=1.0 + eps).contains(&u) {
                        let x = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                        if seen
                            .iter()
                            .any(|y: &[f64; 2]| (y[0] - x[0]).hypot(y[1] - x[1]) < 1e-6)
                        {
                            continue;
                        }
                        seen.push(x);
                        let cid = crossings.len();
                        let s0 = s_at[c0][i] + t.clamp(0.0, 1.0) * (s_at[c0][i + 1] - s_at[c0][i]);
                        let s1 = s_at[c1][j] + u.clamp(0.0, 1.0) * (s_at[c1][j + 1] - s_at[c1][j]);
                        crossings.push([None, None]);
                        visits_by_curve[c0].push(Visit {
                            s: s0,
                            crossing: cid,
                            side: 0,
                        });
                        visits_by_curve[c1].push(Visit {
                            s: s1,
                            crossing: cid,
                            side: 1,
                        });
                    }
                }
            }
        }
    }

    for (c, list) in visits_by_curve.iter_mut().enumerate() {
        list.sort_by(|a, b| a.s.total_cmp(&b.s));
        for (idx, v) in list.iter().enumerate() {
            crossings[v.crossing][v.side] = Some((c, idx));
        }
    }

    // 2-color crossings via BFS so opposite passes at every crossing always have opposite signs.
    let mut signs: Vec<Vec<f64>> = visits_by_curve
        .iter()
        .map(|l| vec![0.0; l.len()])
        .collect();
    let mut q = VecDeque::new();
    for c in 0..visits_by_curve.len() {
        for idx in 0..visits_by_curve[c].len() {
            if signs[c][idx] != 0.0 {
                continue;
            }
            signs[c][idx] = 1.0;
            q.push_back((c, idx));
            while let Some((cc, ii)) = q.pop_front() {
                let sgn = signs[cc][ii];
                let v = visits_by_curve[cc][ii];
                let other = crossings[v.crossing][1 - v.side];
                if let Some((oc, oi)) = other
                    && signs[oc][oi] == 0.0
                {
                    signs[oc][oi] = -sgn;
                    q.push_back((oc, oi));
                }
                let len = visits_by_curve[cc].len();
                if len > 1 {
                    let closed = paths[cc].1;
                    if ii + 1 < len {
                        if signs[cc][ii + 1] == 0.0 {
                            signs[cc][ii + 1] = -sgn;
                            q.push_back((cc, ii + 1));
                        }
                    } else if closed && signs[cc][0] == 0.0 {
                        signs[cc][0] = -sgn;
                        q.push_back((cc, 0));
                    }
                    if ii > 0 {
                        if signs[cc][ii - 1] == 0.0 {
                            signs[cc][ii - 1] = -sgn;
                            q.push_back((cc, ii - 1));
                        }
                    } else if closed && signs[cc][len - 1] == 0.0 {
                        signs[cc][len - 1] = -sgn;
                        q.push_back((cc, len - 1));
                    }
                }
            }
        }
    }

    paths
        .iter()
        .enumerate()
        .map(|(c, &(pts, closed))| {
            let n = pts.len();
            let total_len = s_at[c][n];
            (0..n)
                .map(|i| {
                    let s = s_at[c][i];
                    visits_by_curve[c]
                        .iter()
                        .zip(&signs[c])
                        .map(|(v, &sign)| {
                            let mut d = (s - v.s).abs();
                            if closed && total_len > 1e-6 {
                                d = d.min(total_len - d);
                            }
                            if d < reach {
                                sign * pass / 2.0 * (0.5 + 0.5 * (PI * d / reach).cos())
                            } else {
                                0.0
                            }
                        })
                        .sum()
                })
                .collect()
        })
        .collect()
}

fn knot_section(width: f64, height: f64, cap_h: f64, nurbs: bool) -> Vec<[f64; 2]> {
    if nurbs {
        let n = 14usize;
        (0..n)
            .map(|k| {
                let a = TAU * k as f64 / n as f64;
                [width / 2.0 * a.cos(), height / 2.0 * a.sin()]
            })
            .collect()
    } else if cap_h > 0.02 {
        let hw = width / 2.0;
        let hh = height / 2.0;
        let cw = (hw * 0.65).max(0.05);
        vec![
            [hw, -hh],
            [hw, hh],
            [cw, hh + cap_h],
            [-cw, hh + cap_h],
            [-hw, hh],
            [-hw, -hh],
        ]
    } else {
        vec![
            [width / 2.0, -height / 2.0],
            [width / 2.0, height / 2.0],
            [-width / 2.0, height / 2.0],
            [-width / 2.0, -height / 2.0],
        ]
    }
}

fn sweep_modulated_knot(
    e: &Event,
    flat: &[[f64; 2]],
    z: &[f64],
    closed: bool,
    width: f64,
    height: f64,
    cap_h: f64,
    cross_h: f64,
    cross_cap_h: f64,
    pass: f64,
    nurbs: bool,
) -> Option<Mesh> {
    if flat.len() < 2 {
        return None;
    }
    let path: Vec<Vec3> = flat
        .iter()
        .zip(z)
        .map(|(p, h)| e.plane.at(p[0], p[1], *h))
        .collect();
    let up = e.plane.normal();
    let base_sec = knot_section(width, height, cap_h, nurbs);
    let cross_sec = knot_section(width, cross_h, cross_cap_h, nurbs);
    if (height - cross_h).abs() < 1e-4 && (cap_h - cross_cap_h).abs() < 1e-4 {
        return mesh::sweep(&path, closed, up, &base_sec);
    }
    let half_pass = (pass / 2.0).max(0.05);
    let rings: Vec<Vec<Vec3>> = (0..path.len())
        .map(|i| {
            let (_, u, side) = mesh::run_frame(&path, closed, i, up);
            let t = (z[i].abs() / half_pass).clamp(0.0, 1.0);
            base_sec
                .iter()
                .zip(&cross_sec)
                .map(|(b, c)| {
                    let q0 = b[0] + (c[0] - b[0]) * t;
                    let q1 = b[1] + (c[1] - b[1]) * t;
                    lamynus_addon_abi::session::add(
                        path[i],
                        lamynus_addon_abi::session::add(
                            lamynus_addon_abi::session::scale(side, q0),
                            lamynus_addon_abi::session::scale(u, q1),
                        ),
                    )
                })
                .collect()
        })
        .collect();
    mesh::loft_rings(&rings, closed)
}

fn resample_flat(p: &[[f64; 2]], closed: bool, step: f64) -> Vec<[f64; 2]> {
    let pts: Vec<Vec3> = p.iter().map(|q| [q[0], q[1], 0.0]).collect();
    let Some(path) = Path::new(&pts, closed) else {
        return p.to_vec();
    };
    let n = (path.length() / step.max(0.08)).ceil().max(8.0) as usize;
    (0..if closed { n } else { n + 1 })
        .map(|k| {
            let q = path.at(path.length() * k as f64 / n as f64);
            [q[0], q[1]]
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct SplitSegment {
    pub points: Vec<[f64; 2]>,
    pub start_crossing: Option<usize>,
    pub end_crossing: Option<usize>,
}

/// Split intersecting planar curves at every pairwise and self-intersection into ordered open segments.
pub fn split_curves_at_intersections(paths: &[(&[[f64; 2]], bool)]) -> (Vec<SplitSegment>, usize) {
    if paths.is_empty() {
        return (Vec::new(), 0);
    }
    #[derive(Clone, Copy)]
    struct Hit {
        seg_idx: usize,
        t: f64,
        pt: [f64; 2],
        crossing: usize,
    }
    let mut hits_by_curve: Vec<Vec<Hit>> = vec![Vec::new(); paths.len()];
    let mut seen: Vec<[f64; 2]> = Vec::new();
    let mut crossing_count = 0usize;

    for c0 in 0..paths.len() {
        let (pts0, closed0) = paths[c0];
        let n0 = pts0.len();
        if n0 < 2 {
            continue;
        }
        let m0 = if closed0 { n0 } else { n0 - 1 };
        for i in 0..m0 {
            let (p, q) = (pts0[i], pts0[(i + 1) % n0]);
            for c1 in c0..paths.len() {
                let (pts1, closed1) = paths[c1];
                let n1 = pts1.len();
                if n1 < 2 {
                    continue;
                }
                let m1 = if closed1 { n1 } else { n1 - 1 };
                let j_start = if c0 == c1 { i + 2 } else { 0 };
                for j in j_start..m1 {
                    if c0 == c1 && closed0 && i == 0 && j == m0 - 1 {
                        continue;
                    }
                    let (r, s) = (pts1[j], pts1[(j + 1) % n1]);
                    let d = (q[0] - p[0]) * (s[1] - r[1]) - (q[1] - p[1]) * (s[0] - r[0]);
                    if d.abs() < 1e-12 {
                        continue;
                    }
                    let t = ((r[0] - p[0]) * (s[1] - r[1]) - (r[1] - p[1]) * (s[0] - r[0])) / d;
                    let u = ((r[0] - p[0]) * (q[1] - p[1]) - (r[1] - p[1]) * (q[0] - p[0])) / d;
                    let eps = 1e-6;
                    if (-eps..=1.0 + eps).contains(&t) && (-eps..=1.0 + eps).contains(&u) {
                        let tc = t.clamp(0.0, 1.0);
                        let uc = u.clamp(0.0, 1.0);
                        let x = [p[0] + (q[0] - p[0]) * tc, p[1] + (q[1] - p[1]) * tc];
                        if seen.iter().any(|y| (y[0] - x[0]).hypot(y[1] - x[1]) < 1e-5) {
                            continue;
                        }
                        seen.push(x);
                        let cid = crossing_count;
                        crossing_count += 1;
                        hits_by_curve[c0].push(Hit {
                            seg_idx: i,
                            t: tc,
                            pt: x,
                            crossing: cid,
                        });
                        hits_by_curve[c1].push(Hit {
                            seg_idx: j,
                            t: uc,
                            pt: x,
                            crossing: cid,
                        });
                    }
                }
            }
        }
    }

    let mut out = Vec::new();
    for (c_idx, &(pts, closed)) in paths.iter().enumerate() {
        let n = pts.len();
        if n < 2 {
            continue;
        }
        let mut hits = std::mem::take(&mut hits_by_curve[c_idx]);
        if hits.is_empty() {
            out.push(SplitSegment {
                points: pts.to_vec(),
                start_crossing: None,
                end_crossing: None,
            });
            continue;
        }
        hits.sort_by(|a, b| {
            a.seg_idx
                .cmp(&b.seg_idx)
                .then_with(|| a.t.total_cmp(&b.t))
        });

        let m = if closed { n } else { n - 1 };
        let mut h_ptr = 0usize;
        if closed {
            // Build pieces between consecutive crossings wrapping cleanly across index 0.
            let mut pieces: Vec<SplitSegment> = Vec::new();
            let mut cur_pts = Vec::new();
            let mut cur_start: Option<usize> = None;
            for seg in 0..m {
                cur_pts.push(pts[seg]);
                while h_ptr < hits.len() && hits[h_ptr].seg_idx == seg {
                    let h = hits[h_ptr];
                    h_ptr += 1;
                    if cur_pts.last().is_none_or(|l| (l[0] - h.pt[0]).hypot(l[1] - h.pt[1]) > 1e-6)
                    {
                        cur_pts.push(h.pt);
                    }
                    pieces.push(SplitSegment {
                        points: cur_pts,
                        start_crossing: cur_start,
                        end_crossing: Some(h.crossing),
                    });
                    cur_pts = vec![h.pt];
                    cur_start = Some(h.crossing);
                }
            }
            if !pieces.is_empty() {
                // Prepend wrap-around tail onto pieces[0] so seam at 0 does not create a false gap.
                let mut wrap = cur_pts;
                wrap.extend(pieces[0].points.iter().copied());
                pieces[0].points = wrap;
                pieces[0].start_crossing = cur_start;
                out.extend(pieces);
            }
        } else {
            let mut cur_pts = Vec::new();
            let mut cur_start: Option<usize> = None;
            for seg in 0..m {
                cur_pts.push(pts[seg]);
                while h_ptr < hits.len() && hits[h_ptr].seg_idx == seg {
                    let h = hits[h_ptr];
                    h_ptr += 1;
                    if cur_pts.last().is_none_or(|l| (l[0] - h.pt[0]).hypot(l[1] - h.pt[1]) > 1e-6)
                    {
                        cur_pts.push(h.pt);
                    }
                    if cur_pts.len() >= 2 {
                        out.push(SplitSegment {
                            points: cur_pts,
                            start_crossing: cur_start,
                            end_crossing: Some(h.crossing),
                        });
                    }
                    cur_pts = vec![h.pt];
                    cur_start = Some(h.crossing);
                }
            }
            cur_pts.push(pts[n - 1]);
            if cur_pts.len() >= 2 {
                out.push(SplitSegment {
                    points: cur_pts,
                    start_crossing: cur_start,
                    end_crossing: None,
                });
            }
        }
    }
    (out, crossing_count)
}

fn parse_seg_indices(s: &str, max_len: usize) -> Vec<usize> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.eq_ignore_ascii_case("all") {
        return (0..max_len).collect();
    }
    let mut out = Vec::new();
    for tok in trimmed.split(|c: char| c == ',' || c.is_whitespace()) {
        if let Ok(idx1) = tok.trim().parse::<usize>() {
            if idx1 >= 1 && idx1 <= max_len {
                let z = idx1 - 1;
                if !out.contains(&z) {
                    out.push(z);
                }
            }
        }
    }
    out
}

fn loop_bulge_segment(
    pts: &[[f64; 2]],
    center: [f64; 2],
    axis_x: bool,
    width: f64,
    step: f64,
) -> Vec<[f64; 2]> {
    let dense = resample_flat(pts, false, step);
    let m = dense.len();
    if m < 2 {
        return dense;
    }
    let cx = dense.iter().map(|p| p[0]).sum::<f64>() / m as f64;
    let cy = dense.iter().map(|p| p[1]).sum::<f64>() / m as f64;
    let sign = if axis_x {
        if cx - center[0] >= 0.0 { 1.0 } else { -1.0 }
    } else if cy - center[1] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let span = (0..m.saturating_sub(1))
        .map(|i| (dense[i + 1][0] - dense[i][0]).hypot(dense[i + 1][1] - dense[i][1]))
        .sum::<f64>();
    let amp = (width * 1.6).max(span * 0.28);
    dense
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let u = i as f64 / (m - 1).max(1) as f64;
            let bump = (PI * u).sin() * sign * amp;
            if axis_x {
                [p[0] + bump, p[1]]
            } else {
                [p[0], p[1] + bump]
            }
        })
        .collect()
}

pub(super) fn freeform_knot(e: &Event) -> Reply {
    let width = e.number("ffk_width", 1.0).max(0.1);
    let height = e.number("ffk_height", 0.8).max(0.1);
    let cross_h = e.number("ffk_knot_height", height).max(0.1);
    let spacing = e.number("ffk_spacing", (width / 3.0).clamp(0.1, 2.0)).max(0.08);
    let pass = e.number("ffk_pass", 1.0).max(0.0);
    let nurbs = e.flag("ffk_nurbs", false);
    let keep_curve = e.flag("ffk_keep_curve", true);
    let cross_segs_str = e.text("ffk_cross_segs", "all").to_owned();
    let loop_x_str = e.text("ffk_loop_x_segs", "").to_owned();
    let loop_y_str = e.text("ffk_loop_y_segs", "").to_owned();
    let show_split = e.flag("ffk_show_split", true);

    let mut split_count_out = 0usize;
    let mut crossing_count_out = 0usize;

    let mut reply = built_with(
        e,
        "Freeform Knot",
        "select one or more crossing curves (drawn in the Top view), Enter",
        || {
            let cs = curves(e);
            if cs.is_empty() {
                return Err("select a curve".into());
            }
            let resampled: Vec<(Vec<[f64; 2]>, bool)> = cs
                .iter()
                .map(|c| {
                    let flat: Vec<[f64; 2]> = c
                        .points
                        .iter()
                        .map(|&p| {
                            let l = e.plane.local(p);
                            [l[0], l[1]]
                        })
                        .collect();
                    (resample_flat(&flat, c.closed, spacing), c.closed)
                })
                .collect();
            let refs: Vec<(&[[f64; 2]], bool)> = resampled
                .iter()
                .map(|(pts, closed)| (pts.as_slice(), *closed))
                .collect();
            let (segs, crossing_count) = split_curves_at_intersections(&refs);
            split_count_out = segs.len();
            crossing_count_out = crossing_count;

            let mut preview_extra = Vec::new();
            if show_split {
                for seg in &segs {
                    if let Some(&pt) = seg.points.first() {
                        let d = width * 0.45;
                        preview_extra.push(Geo::Polyline {
                            points: vec![
                                e.plane.at(pt[0] - d, pt[1], 0.0),
                                e.plane.at(pt[0], pt[1] + d, 0.0),
                                e.plane.at(pt[0] + d, pt[1], 0.0),
                                e.plane.at(pt[0], pt[1] - d, 0.0),
                            ],
                            closed: true,
                        });
                    }
                }
            }

            let all_default_cross = loop_x_str.trim().is_empty()
                && loop_y_str.trim().is_empty()
                && (cross_segs_str.trim().is_empty()
                    || cross_segs_str.trim().eq_ignore_ascii_case("all"));

            let mut create = Vec::new();
            if all_default_cross {
                let reach = width * 2.5;
                let zs = weave_all(&refs, pass, reach);
                for ((flat, closed), z) in resampled.iter().zip(&zs) {
                    if let Some(m) = sweep_modulated_knot(
                        e, flat, z, *closed, width, height, 0.0, cross_h, 0.0, pass, nurbs,
                    ) {
                        create.push(m.geo("Knot", None, None));
                    }
                }
            } else {
                let all_pts: Vec<[f64; 2]> =
                    resampled.iter().flat_map(|(pts, _)| pts.iter().copied()).collect();
                let center = if all_pts.is_empty() {
                    [0.0, 0.0]
                } else {
                    [
                        all_pts.iter().map(|p| p[0]).sum::<f64>() / all_pts.len() as f64,
                        all_pts.iter().map(|p| p[1]).sum::<f64>() / all_pts.len() as f64,
                    ]
                };
                let cross_idx = parse_seg_indices(&cross_segs_str, segs.len());
                let loop_x_idx = parse_seg_indices(&loop_x_str, segs.len());
                let loop_y_idx = parse_seg_indices(&loop_y_str, segs.len());

                for (idx, seg) in segs.iter().enumerate() {
                    if loop_x_idx.contains(&idx) {
                        let pts = loop_bulge_segment(&seg.points, center, true, width, spacing);
                        let z = vec![0.0; pts.len()];
                        if let Some(m) = sweep_modulated_knot(
                            e, &pts, &z, false, width, height, 0.0, cross_h, 0.0, pass, nurbs,
                        ) {
                            create.push(m.geo("Knot (Loop X)", None, None));
                        }
                    } else if loop_y_idx.contains(&idx) {
                        let pts = loop_bulge_segment(&seg.points, center, false, width, spacing);
                        let z = vec![0.0; pts.len()];
                        if let Some(m) = sweep_modulated_knot(
                            e, &pts, &z, false, width, height, 0.0, cross_h, 0.0, pass, nurbs,
                        ) {
                            create.push(m.geo("Knot (Loop Y)", None, None));
                        }
                    } else if cross_idx.contains(&idx) {
                        let pts = resample_flat(&seg.points, false, spacing);
                        let m_len = pts.len();
                        let sgn0 = if idx % 2 == 0 { 1.0 } else { -1.0 };
                        let z: Vec<f64> = (0..m_len)
                            .map(|k| {
                                let u = k as f64 / (m_len - 1).max(1) as f64;
                                if seg.start_crossing.is_some() && seg.end_crossing.is_some() {
                                    sgn0 * (pass / 2.0) * (PI * u).cos()
                                } else {
                                    sgn0 * (pass / 2.0) * (1.0 - 2.0 * u).abs()
                                }
                            })
                            .collect();
                        if let Some(m) = sweep_modulated_knot(
                            e, &pts, &z, false, width, height, 0.0, cross_h, 0.0, pass, nurbs,
                        ) {
                            create.push(m.geo("Knot (Cross)", None, None));
                        }
                    }
                }
            }
            if create.is_empty() {
                return Err("knot".into());
            }
            let delete = if keep_curve {
                Vec::new()
            } else {
                cs.iter().map(|c| c.id.clone()).collect()
            };
            let n = create.len();
            Ok(super::BuiltReply {
                create,
                preview_extra,
                summary: format!(
                    "{n} strand(s) {} × {} mm ({} split segs)",
                    fmt(width),
                    fmt(height),
                    segs.len()
                ),
                handles: Vec::new(),
                delete,
            })
        },
    );
    if !reply.state.is_object() {
        reply.state = json!({});
    }
    if let Some(obj) = reply.state.as_object_mut() {
        obj.insert("ffk_split_count".into(), json!(split_count_out));
        obj.insert("ffk_crossing_count".into(), json!(crossing_count_out));
    }
    reply
}

/// A Lissajous knot path (CPlane xy): `p` × `q` lobes, `size_x` × `size_y`.
pub fn lissajous(p: f64, q: f64, size_x: f64, size_y: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            [
                size_x / 2.0 * (p * t).sin(),
                size_y / 2.0 * (q * t + PI / (2.0 * q.max(1.0))).sin(),
            ]
        })
        .collect()
}

/// Edge midpoint identifier on a `cols × rows` unit cell grid:
/// `H(c, r)` = horizontal edge at bottom of `(c, r)` (`0 <= c < cols`, `0 <= r <= rows`)
/// `V(c, r)` = vertical edge at left of `(c, r)` (`0 <= c <= cols`, `0 <= r < rows`)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Mid {
    H(usize, usize),
    V(usize, usize),
}

impl Mid {
    fn pos(self) -> [f64; 2] {
        match self {
            Mid::H(c, r) => [c as f64 + 0.5, r as f64],
            Mid::V(c, r) => [c as f64, r as f64 + 0.5],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct DirEdge {
    from: (usize, usize),
    to: (usize, usize),
    mid: Mid,
    outward: [i32; 2],
}

fn celtic_grid_strands(
    cols: usize,
    rows: usize,
    grid_str: &str,
    sx: f64,
    sy: f64,
    corner_scale: f64,
    corner_angle_deg: f64,
    step: f64,
) -> Vec<Vec<[f64; 2]>> {
    let chars: Vec<char> = grid_str
        .chars()
        .filter(|c| matches!(c, 'X' | 'x' | 'L' | 'l' | '.'))
        .collect();
    let cell_at = |c: usize, r: usize| -> char {
        let idx = r * cols + c;
        match chars.get(idx).copied() {
            Some('L' | 'l') => 'L',
            Some('.') => '.',
            _ => 'X',
        }
    };
    let active = |c: isize, r: isize| -> bool {
        c >= 0
            && r >= 0
            && (c as usize) < cols
            && (r as usize) < rows
            && cell_at(c as usize, r as usize) != '.'
    };

    // Build adjacency: each Mid connects to exactly 2 neighbors (1 from internal cell wiring,
    // 1 from either neighbor cell or boundary pairing), plus optional control midpoint for curves.
    let mut adj: BTreeMap<Mid, Vec<(Mid, Option<[f64; 2]>)>> = BTreeMap::new();
    let mut link = |a: Mid, b: Mid, ctrl: Option<[f64; 2]>| {
        adj.entry(a).or_default().push((b, ctrl));
        adj.entry(b).or_default().push((a, ctrl));
    };

    let corner_blend = corner_scale.clamp(0.1, 1.5);
    let ang_off = (corner_angle_deg - 45.0).to_radians().tan() * 0.12;

    for r in 0..rows {
        for c in 0..cols {
            let kind = cell_at(c, r);
            if kind == '.' {
                continue;
            }
            let (w, e, s, n) = (Mid::V(c, r), Mid::V(c + 1, r), Mid::H(c, r), Mid::H(c, r + 1));
            let center = [c as f64 + 0.5, r as f64 + 0.5];
            if kind == 'X' {
                link(w, e, Some(center));
                link(s, n, Some(center));
            } else {
                // Loop cell ('L'): strands curve smoothly without crossing.
                let k = 0.25 * corner_blend;
                if (c + r).is_multiple_of(2) {
                    link(w, n, Some([c as f64 + k, r as f64 + 1.0 - k + ang_off]));
                    link(s, e, Some([c as f64 + 1.0 - k, r as f64 + k - ang_off]));
                } else {
                    link(w, s, Some([c as f64 + k, r as f64 + k - ang_off]));
                    link(n, e, Some([c as f64 + 1.0 - k, r as f64 + 1.0 - k + ang_off]));
                }
            }
        }
    }

    // Collect directed boundary unit edges around active polyomino (active cell on the left).
    let mut b_edges: Vec<DirEdge> = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if !active(c as isize, r as isize) {
                continue;
            }
            if !active(c as isize, r as isize - 1) {
                b_edges.push(DirEdge {
                    from: (c, r),
                    to: (c + 1, r),
                    mid: Mid::H(c, r),
                    outward: [0, -1],
                });
            }
            if !active(c as isize + 1, r as isize) {
                b_edges.push(DirEdge {
                    from: (c + 1, r),
                    to: (c + 1, r + 1),
                    mid: Mid::V(c + 1, r),
                    outward: [1, 0],
                });
            }
            if !active(c as isize, r as isize + 1) {
                b_edges.push(DirEdge {
                    from: (c + 1, r + 1),
                    to: (c, r + 1),
                    mid: Mid::H(c, r + 1),
                    outward: [0, 1],
                });
            }
            if !active(c as isize - 1, r as isize) {
                b_edges.push(DirEdge {
                    from: (c, r + 1),
                    to: (c, r),
                    mid: Mid::V(c, r),
                    outward: [-1, 0],
                });
            }
        }
    }

    // Walk each closed boundary cycle and pair consecutive edges (0-1, 2-3, ...).
    let mut used = vec![false; b_edges.len()];
    for start_idx in 0..b_edges.len() {
        if used[start_idx] {
            continue;
        }
        let mut loop_edges = Vec::new();
        let mut cur = start_idx;
        while !used[cur] {
            used[cur] = true;
            loop_edges.push(b_edges[cur]);
            let target = b_edges[cur].to;
            // Pick next edge starting at `target` (if 2 meet at a diagonal corner, turn right-most).
            let next = b_edges
                .iter()
                .enumerate()
                .find(|(idx, e)| !used[*idx] && e.from == target)
                .map(|(idx, _)| idx);
            match next {
                Some(n) => cur = n,
                None => break,
            }
        }
        for pair in loop_edges.chunks_exact(2) {
            let (e0, e1) = (pair[0], pair[1]);
            let p0 = e0.mid.pos();
            let p1 = e1.mid.pos();
            let arch = 0.42 * corner_blend;
            let n0 = [e0.outward[0] as f64, e0.outward[1] as f64];
            let n1 = [e1.outward[0] as f64, e1.outward[1] as f64];
            let ctrl = [
                (p0[0] + p1[0]) * 0.5 + (n0[0] + n1[0]) * arch,
                (p0[1] + p1[1]) * 0.5 + (n0[1] + n1[1]) * arch,
            ];
            link(e0.mid, e1.mid, Some(ctrl));
        }
    }

    // Extract closed strand cycles from the 2-regular graph.
    let mut visited_edges: std::collections::BTreeSet<(Mid, Mid)> = std::collections::BTreeSet::new();
    let mut strands = Vec::new();
    let all_nodes: Vec<Mid> = adj.keys().copied().collect();
    for start in all_nodes {
        let Some(nbs) = adj.get(&start) else { continue };
        for &(first_next, _) in nbs {
            let key = if start < first_next {
                (start, first_next)
            } else {
                (first_next, start)
            };
            if visited_edges.contains(&key) {
                continue;
            }
            let mut poly = Vec::new();
            let mut prev = start;
            let mut curr = first_next;
            visited_edges.insert(key);
            loop {
                let Some(prev_nbs) = adj.get(&prev) else { break };
                let ctrl = prev_nbs
                    .iter()
                    .find(|(nb, _)| *nb == curr)
                    .and_then(|(_, c)| *c);
                let a = prev.pos();
                let b = curr.pos();
                if let Some(c) = ctrl {
                    let sub_n = 6usize;
                    for s in 0..sub_n {
                        let t = s as f64 / sub_n as f64;
                        let u = 1.0 - t;
                        poly.push([
                            u * u * a[0] + 2.0 * u * t * c[0] + t * t * b[0],
                            u * u * a[1] + 2.0 * u * t * c[1] + t * t * b[1],
                        ]);
                    }
                } else {
                    poly.push(a);
                }
                if curr == start {
                    break;
                }
                let Some(curr_nbs) = adj.get(&curr) else { break };
                let next = curr_nbs.iter().find(|(nb, _)| *nb != prev).map(|(nb, _)| *nb);
                let Some(next) = next else { break };
                let ek = if curr < next {
                    (curr, next)
                } else {
                    (next, curr)
                };
                if visited_edges.contains(&ek) {
                    break;
                }
                visited_edges.insert(ek);
                prev = curr;
                curr = next;
            }
            if poly.len() >= 4 {
                // Scale from grid units [0..cols] × [0..rows] into centered mm [-sx/2..sx/2] × [-sy/2..sy/2].
                let scaled: Vec<[f64; 2]> = poly
                    .into_iter()
                    .map(|p| {
                        [
                            (p[0] / cols as f64 - 0.5) * sx,
                            (p[1] / rows as f64 - 0.5) * sy,
                        ]
                    })
                    .collect();
                strands.push(resample_flat(&scaled, true, step));
            }
        }
    }
    strands
}

pub(super) fn grid_knot(e: &Event) -> Reply {
    let cols = e.number("knot_columns", 3.0).round().clamp(1.0, 12.0) as usize;
    let rows = e.number("knot_rows", 2.0).round().clamp(1.0, 12.0) as usize;
    let grid_str = e.text("knot_grid", "").to_owned();
    let sx = e.number("knot_size_x", 15.0).max(2.0);
    let sy = e.number("knot_size_y", 10.0).max(2.0);
    let width = e.number("knot_width", 1.0).max(0.1);
    let height = e.number("knot_height", 0.8).max(0.1);
    let cap_h = e.number("knot_cap_height", 0.2).max(0.0);
    let corner_scale = e.number("knot_corner_scale", 1.0);
    let corner_angle = e.number("knot_corner_angle", 45.0);
    let cross_h = e.number("knot_cross_height", height).max(0.1);
    let cross_cap_h = e.number("knot_cross_cap_height", cap_h).max(0.0);
    let pass = e.number("knot_pass", 1.0).max(0.0);
    let nurbs = e.flag("knot_nurbs", false);
    let center_at_f4 = e.flag("knot_center", true);

    let prev_center: Vec3 = serde_json::from_value(
        e.state.get("center").cloned().unwrap_or(json!([0.0, 0.0, 0.0])),
    )
    .unwrap_or([0.0, 0.0, 0.0]);

    let center = match e.input {
        Input::Point { point } | Input::Hover { point } if !center_at_f4 => point,
        Input::Point { point } => point,
        _ if center_at_f4 => [0.0, 0.0, 0.0],
        _ => prev_center,
    };

    if grid_str.trim().is_empty() && !nurbs {
        return super::solid_knot::grid_knot(e, center);
    }
    let build = |c: Vec3| -> Result<Vec<Geo>, String> {
        let step = (width / 3.0).clamp(0.12, 0.6);
        let strands = celtic_grid_strands(
            cols,
            rows,
            &grid_str,
            sx,
            sy,
            corner_scale,
            corner_angle,
            step,
        );
        if strands.is_empty() {
            return Err("knot grid has no active cells".into());
        }
        let lc = e.plane.local(c);
        let shifted: Vec<Vec<[f64; 2]>> = strands
            .into_iter()
            .map(|st| st.into_iter().map(|p| [p[0] + lc[0], p[1] + lc[1]]).collect())
            .collect();
        let refs: Vec<(&[[f64; 2]], bool)> = shifted.iter().map(|s| (s.as_slice(), true)).collect();
        let zs = weave_all(&refs, pass, width * 2.5);
        let out: Vec<Geo> = shifted
            .iter()
            .zip(&zs)
            .filter_map(|(flat, z)| {
                sweep_modulated_knot(
                    e, flat, z, true, width, height, cap_h, cross_h, cross_cap_h, pass, nurbs,
                )
                .map(|m| m.geo("Knot", None, None))
            })
            .collect();
        if out.is_empty() {
            Err("knot".into())
        } else {
            Ok(out)
        }
    };

    match e.input {
        Input::Enter | Input::Point { .. } => match build(center) {
            Ok(geo) => Reply::finish(geo).say(format!("Knot Builder: {} × {} mm", fmt(sx), fmt(sy))),
            Err(why) => Reply::ask(
                format!("Knot Builder: {why}"),
                json!({ "center": center, "can_accept": false }),
            )
            .want(lamynus_addon_abi::session::Want::Point)
            .refuse(format!("Knot Builder: {why}")),
        },
        _ => match build(center) {
            Ok(geo) => Reply::ask(
                format!(
                    "Knot Builder: {cols}×{rows} ({} × {} mm). Edit grid or click center / Enter",
                    fmt(sx),
                    fmt(sy)
                ),
                json!({ "center": center, "can_accept": true }),
            )
            .want(lamynus_addon_abi::session::Want::Point)
            .preview(geo),
            Err(why) => Reply::ask(
                format!("Knot Builder: {why}"),
                json!({ "center": center, "can_accept": false }),
            )
            .want(lamynus_addon_abi::session::Want::Point),
        },
    }
}
