// SPDX-License-Identifier: LGPL-2.1-or-later
//! A continuous closed strand for the regular knot grid. Edited grids keep the
//! cell-based construction in knots.rs.
use super::{body, has_self_intersection, smoothstep};
use lamynus_addon_abi::session::{Event, Geo, Input, Reply, Vec3, fmt};
use lamynus_addon_geom::mesh::{self, Mesh};
use std::f64::consts::{PI, TAU};

fn ring_body_kink(m: Mesh, first: usize, sides: usize, count: usize, closed: bool, capped: bool, kink_deg: f64, polygon: bool, name: &str) -> Option<Geo> {
    if sides < 3 || count < 2 || first + count * sides > m.vertices.len() {
        return None;
    }
    let rings: Vec<Vec<Vec3>> =
        (0..count).map(|k| m.vertices[first + k * sides..first + (k + 1) * sides].to_vec()).collect();
    body::pipe_with(&rings, closed, capped, kink_deg, polygon, m.geo(name, None, None))
}
fn outward(mut m: Mesh) -> Mesh {
    if m.volume() < 0.0 {
        for t in &mut m.triangles {
            t.swap(1, 2);
        }
    }
    m
}
fn min_curvature_radius_2d(pts: &[[f64; 2]], closed: bool) -> f64 {
    let n = pts.len();
    if n < 3 {
        return f64::INFINITY;
    }
    let start = if closed { 0 } else { 1 };
    let end = if closed { n } else { n - 1 };
    let mut min_rho = f64::INFINITY;
    for i in start..end {
        let a = pts[(i + n - 1) % n];
        let b = pts[i];
        let c = pts[(i + 1) % n];
        let ab = (b[0] - a[0]).hypot(b[1] - a[1]);
        let bc = (c[0] - b[0]).hypot(c[1] - b[1]);
        let ca = (c[0] - a[0]).hypot(c[1] - a[1]);
        let a2 = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs();
        if a2 > 1e-12 {
            min_rho = min_rho.min((ab * bc * ca) / (2.0 * a2));
        }
    }
    min_rho
}

/// Find exact crossings along a 2D polyline and compute strictly alternating piecewise-smoothstep
/// Z heights holding flat (`±eff_pass/2`) across every crossing span so `dz == eff_pass`!
fn weave_strict_w(
    pts: &[[f64; 2]],
    closed: bool,
    eff_pass: f64,
    extra_over: f64,
    band_w: f64,
) -> (Vec<f64>, usize, f64) {
    let n = pts.len();
    if n < 3 {
        return (vec![0.0; n], 0, 0.0);
    }
    let m = if closed { n } else { n - 1 };
    let mut s_at = vec![0.0; n + 1];
    for i in 0..m {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        s_at[i + 1] = s_at[i] + (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let total = s_at[m].max(1e-9);
    let mut events: Vec<(f64, usize, f64)> = Vec::new();
    let mut seen: Vec<[f64; 2]> = Vec::new();
    for i in 0..m {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        for j in i + 2..m {
            if closed && i == 0 && j == m - 1 {
                continue;
            }
            let c = pts[j];
            let d = pts[(j + 1) % n];
            let den = (b[0] - a[0]) * (d[1] - c[1]) - (b[1] - a[1]) * (d[0] - c[0]);
            if den.abs() < 1e-12 {
                continue;
            }
            let t = ((c[0] - a[0]) * (d[1] - c[1]) - (c[1] - a[1]) * (d[0] - c[0])) / den;
            let u = ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])) / den;
            let eps = 1e-9;
            if (-eps..=1.0 + eps).contains(&t) && (-eps..=1.0 + eps).contains(&u) {
                let x = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                if seen
                    .iter()
                    .any(|y: &[f64; 2]| (y[0] - x[0]).hypot(y[1] - x[1]) < 1e-5)
                {
                    continue;
                }
                let cid = seen.len();
                seen.push(x);
                let l1 = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
                let l2 = (d[0] - c[0]).hypot(d[1] - c[1]).max(1e-12);
                let sn = (den.abs() / (l1 * l2)).clamp(1e-3, 1.0);
                let cs = (1.0 - sn * sn).max(0.0).sqrt();
                let hold = if band_w > 0.0 { 0.5 * band_w * (1.0 + cs) / sn + 0.05 } else { 0.0 };
                events.push((s_at[i] + t * (s_at[i + 1] - s_at[i]), cid, hold));
                events.push((s_at[j] + u * (s_at[j + 1] - s_at[j]), cid, hold));
            }
        }
    }
    let crossings = seen.len();
    if events.is_empty() {
        return (vec![0.0; n], 0, 0.0);
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let m_ev = events.len();
    let mut worst = 0.0f64;
    // Assign alternating signs; if any crossing gets same parity on an open curve, flip second pass
    let mut signs: Vec<f64> = (0..m_ev)
        .map(|k| if k % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let mut first_idx = vec![None::<usize>; crossings];
    for (idx, &(_, cid, _)) in events.iter().enumerate() {
        if let Some(prev) = first_idx[cid] {
            if signs[prev] * signs[idx] > 0.0 {
                signs[idx] = -signs[prev];
            }
        } else {
            first_idx[cid] = Some(idx);
        }
    }
    let z_of = |sign: f64| -> f64 {
        if sign > 0.0 {
            eff_pass * 0.5 + extra_over
        } else {
            -eff_pass * 0.5
        }
    };
    let zs = (0..n)
        .map(|i| {
            let sv = s_at[i];
            if closed {
                let pos = events.partition_point(|ev| ev.0 <= sv);
                let k0 = (pos + m_ev - 1) % m_ev;
                let k1 = pos % m_ev;
                let s0 = events[k0].0;
                let s1 = events[k1].0;
                let span = (s1 - s0).rem_euclid(total).max(1e-9);
                let u = (sv - s0).rem_euclid(total) / span;
                let h0 = (events[k0].2 / span).max(0.30).min(0.45);
                let h1 = (events[k1].2 / span).max(0.30).min(0.45);
                let u_ramp = ((u - h0) / (1.0 - h0 - h1).max(1e-6)).clamp(0.0, 1.0);
                let z0 = z_of(signs[k0]);
                let z1 = z_of(signs[k1]);
                z0 + (z1 - z0) * smoothstep(u_ramp)
            } else {
                let pos = events.partition_point(|ev| ev.0 <= sv);
                if pos == 0 {
                    let s1 = events[0].0;
                    let d = (s1 - sv).max(0.0);
                    let r = (s1 * 0.8).max(0.5);
                    z_of(signs[0]) * smoothstep(1.0 - (d / r).min(1.0))
                } else if pos >= m_ev {
                    let s0 = events[m_ev - 1].0;
                    let d = (sv - s0).max(0.0);
                    let r = ((total - s0) * 0.8).max(0.5);
                    z_of(signs[m_ev - 1]) * smoothstep(1.0 - (d / r).min(1.0))
                } else {
                    let k0 = pos - 1;
                    let k1 = pos;
                    let span = (events[k1].0 - events[k0].0).max(1e-9);
                    let u = ((sv - events[k0].0) / span).clamp(0.0, 1.0);
                    let h0 = (events[k0].2 / span).max(0.30).min(0.45);
                    let h1 = (events[k1].2 / span).max(0.30).min(0.45);
                    let u_ramp = ((u - h0) / (1.0 - h0 - h1).max(1e-6)).clamp(0.0, 1.0);
                    let z0 = z_of(signs[k0]);
                    let z1 = z_of(signs[k1]);
                    z0 + (z1 - z0) * smoothstep(u_ramp)
                }
            }
        })
        .collect();
    for k in 0..m_ev {
        let k1 = (k + 1) % m_ev;
        if !closed && k1 == 0 {
            break;
        }
        let span = (events[k1].0 - events[k].0).rem_euclid(total).max(1e-9);
        worst = worst.max((events[k].2 + events[k1].2) / span);
    }
    (zs, crossings, worst)
}

/// Sweep a 2D knot polyline with precomputed vertical weave heights `zs`, keeping the section
/// strictly upright along `e.plane.normal()` so vertical clearance never tilts into crossings!
fn sweep_knot_with_zs(
    e: &Event,
    flat: &[[f64; 2]],
    zs: &[f64],
    closed: bool,
    width: f64,
    base_h: f64,
    cross_h: f64,
    cap_h: f64,
    cross_cap_h: f64,
    half_pass: f64,
) -> Option<Mesh> {
    let n = flat.len();
    if n < 2 || zs.len() != n {
        return None;
    }
    let w = width.max(0.06);
    let hw = w * 0.5;
    let hp = half_pass.max(1e-6);
    let rings: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let prev = if i > 0 { flat[i - 1] } else if closed { flat[n - 1] } else { flat[0] };
            let next = if i + 1 < n { flat[i + 1] } else if closed { flat[0] } else { flat[n - 1] };
            let (tx, ty) = (next[0] - prev[0], next[1] - prev[1]);
            let l = tx.hypot(ty).max(1e-9);
            let (sx, sy) = (-ty / l, tx / l);
            let frac = (zs[i].abs() / hp).clamp(0.0, 1.0);
            let h = (base_h + (cross_h - base_h) * frac).max(0.06);
            let cap = (cap_h + (cross_cap_h - cap_h) * frac).max(0.0);
            let hh = h * 0.5;
            let sec = [
                [hw, -hh],
                [hw, hh],
                [hw * 0.5, hh + cap * 0.72],
                [0.0, hh + cap],
                [-hw * 0.5, hh + cap * 0.72],
                [-hw, hh],
                [-hw, -hh],
            ];
            sec.iter()
                .map(|&[qx, qy]| {
                    e.plane.at(flat[i][0] + sx * qx, flat[i][1] + sy * qx, zs[i] + qy)
                })
                .collect()
        })
        .collect();
    mesh::loft_rings(&rings, closed).map(outward)
}
fn resample_uniform_2d(pts: &[[f64; 2]], closed: bool, step: f64) -> Vec<[f64; 2]> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let m = if closed { n } else { n - 1 };
    let mut acc = vec![0.0; m + 1];
    for i in 0..m {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        acc[i + 1] = acc[i] + (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let total = acc[m];
    if total < 1e-9 {
        return pts.to_vec();
    }
    let cnt = ((total / step.max(0.05)).ceil() as usize).clamp(24, 4800);
    let k_max = if closed { cnt } else { cnt + 1 };
    let mut out = Vec::with_capacity(k_max);
    let mut idx = 0usize;
    for k in 0..k_max {
        let target = total * k as f64 / cnt as f64;
        while idx + 1 < m && acc[idx + 1] < target {
            idx += 1;
        }
        let seg = (acc[idx + 1] - acc[idx]).max(1e-12);
        let u = ((target - acc[idx]) / seg).clamp(0.0, 1.0);
        let a = pts[idx];
        let b = pts[(idx + 1) % n];
        out.push([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]);
    }
    out
}
fn tri_bounce(u: f64, len: f64) -> f64 {
    let v = u.rem_euclid(2.0 * len);
    if v <= len { v } else { 2.0 * len - v }
}

/// A2 & A3: Uniformly resampled circular-arc Celtic billiard-grid knot with wall-skew
/// CornerAngle (-45..135°) and CornerScale (0..2), preserving exact SizeX × SizeY with 0 SI.
fn billiard_celtic_path(
    p: usize,
    q: usize,
    sx: f64,
    sy: f64,
    corner_scale: f64,
    corner_angle_deg: f64,
    step: f64,
) -> Vec<[f64; 2]> {
    let period = (2 * p * q) as f64;
    let mut bs: Vec<f64> = Vec::with_capacity(2 * p + 2 * q);
    for k in 0..(2 * q) {
        bs.push(((k * p) as f64).rem_euclid(period));
    }
    for m in 0..(2 * p) {
        bs.push(((m * q) as f64 - 0.5).rem_euclid(period));
    }
    bs.sort_by(f64::total_cmp);
    bs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);

    let raw_pts: Vec<[f64; 2]> = bs
        .iter()
        .map(|&s| {
            let gx = tri_bounce(s, p as f64) / p as f64 - 0.5;
            let gy = tri_bounce(s + 0.5, q as f64) / q as f64 - 0.5;
            [gx * sx, gy * sy]
        })
        .collect();
    let nb = raw_pts.len();

    let cs_c = corner_scale.clamp(0.0, 2.0);
    let trim_s = 0.25 + 0.055 * cs_c;
    let t_ang = corner_angle_deg.clamp(-45.0, 135.0);
    let wall_skew = if t_ang >= 0.0 {
        (t_ang / 135.0) * 0.22
    } else {
        (t_ang / 45.0) * 0.14
    };
    let dx = sx / p as f64;
    let dy = sy / q as f64;
    let shifted: Vec<[f64; 2]> = raw_pts
        .into_iter()
        .map(|[rx, ry]| {
            let on_x = (rx.abs() - sx * 0.5).abs() < 1e-6;
            let on_y = (ry.abs() - sy * 0.5).abs() < 1e-6;
            let mut nx = rx;
            let mut ny = ry;
            if on_x && !on_y {
                let sgn = if rx > 0.0 { 1.0 } else { -1.0 };
                ny = (ry + sgn * wall_skew * dy).clamp(-sy * 0.5 + 0.1 * dy, sy * 0.5 - 0.1 * dy);
                nx = rx * (0.93 + 0.07 * cs_c);
            } else if on_y && !on_x {
                let sgn = if ry > 0.0 { 1.0 } else { -1.0 };
                nx = (rx - sgn * wall_skew * dx).clamp(-sx * 0.5 + 0.1 * dx, sx * 0.5 - 0.1 * dx);
                ny = ry * (0.93 + 0.07 * cs_c);
            }
            [nx, ny]
        })
        .collect();

    let mut c_in = Vec::with_capacity(nb);
    let mut c_out = Vec::with_capacity(nb);
    for i in 0..nb {
        let p_prev = shifted[(i + nb - 1) % nb];
        let p_curr = shifted[i];
        let p_next = shifted[(i + 1) % nb];
        let d_prev = (bs[i] - bs[(i + nb - 1) % nb]).rem_euclid(period);
        let d_next = (bs[(i + 1) % nb] - bs[i]).rem_euclid(period);
        let t_prev = (trim_s / d_prev.max(1e-6)).min(0.46);
        let t_next = (trim_s / d_next.max(1e-6)).min(0.46);
        c_in.push([
            p_curr[0] + (p_prev[0] - p_curr[0]) * t_prev,
            p_curr[1] + (p_prev[1] - p_curr[1]) * t_prev,
        ]);
        c_out.push([
            p_curr[0] + (p_next[0] - p_curr[0]) * t_next,
            p_curr[1] + (p_next[1] - p_curr[1]) * t_next,
        ]);
    }

    let mut dense: Vec<[f64; 2]> = Vec::new();
    for i in 0..nb {
        let a = c_in[i];
        let p_curr = shifted[i];
        let b = c_out[i];
        let va = [a[0] - p_curr[0], a[1] - p_curr[1]];
        let vb = [b[0] - p_curr[0], b[1] - p_curr[1]];
        let la = va[0].hypot(va[1]);
        let lb = vb[0].hypot(vb[1]);
        let arm = la.min(lb);
        if arm > 1e-6 {
            let ua = [va[0] / la, va[1] / la];
            let ub = [vb[0] / lb, vb[1] / lb];
            let bx = ua[0] + ub[0];
            let by = ua[1] + ub[1];
            let bl = bx.hypot(by);
            if bl > 1e-6 {
                let bis = [bx / bl, by / bl];
                let cos_a = (ua[0] * bis[0] + ua[1] * bis[1]).clamp(-0.9998, 0.9998);
                let sin_a = (1.0 - cos_a * cos_a).max(1e-9).sqrt();
                let dist_c = arm / cos_a.max(1e-4);
                let rad = arm * sin_a / cos_a.max(1e-4);
                let cx = p_curr[0] + bis[0] * dist_c;
                let cy = p_curr[1] + bis[1] * dist_c;
                let ta = [p_curr[0] + ua[0] * arm, p_curr[1] + ua[1] * arm];
                let tb = [p_curr[0] + ub[0] * arm, p_curr[1] + ub[1] * arm];
                let ang0 = (ta[1] - cy).atan2(ta[0] - cx);
                let ang1 = (tb[1] - cy).atan2(tb[0] - cx);
                let da = (ang1 - ang0 + PI).rem_euclid(TAU) - PI;
                if la > arm + 1e-6 {
                    dense.push(a);
                }
                for j in 0..16 {
                    let u = j as f64 / 16.0;
                    let ang = ang0 + da * u;
                    dense.push([cx + rad * ang.cos(), cy + rad * ang.sin()]);
                }
                dense.push(tb);
                if lb > arm + 1e-6 {
                    dense.push(b);
                }
            } else {
                dense.push(a);
                dense.push(b);
            }
        } else {
            dense.push(a);
            dense.push(b);
        }
    }

    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &[x, y] in &dense {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let cx = 0.5 * (x0 + x1);
    let cy = 0.5 * (y0 + y1);
    let scx = sx / (x1 - x0).max(1e-6);
    let scy = sy / (y1 - y0).max(1e-6);
    let normed: Vec<[f64; 2]> = dense
        .into_iter()
        .map(|[x, y]| [(x - cx) * scx, (y - cy) * scy])
        .collect();
    resample_uniform_2d(&normed, true, step)
}

pub(super) fn grid_knot(e: &Event, center: Vec3) -> Reply {
    let cols = e.number("knot_columns", 3.0).round().clamp(1.0, 12.0) as usize;
    let rows = e.number("knot_rows", 2.0).round().clamp(1.0, 12.0) as usize;
    let sx = e.number("knot_size_x", 15.0).clamp(2.0, 100.0);
    let sy = e.number("knot_size_y", 10.0).clamp(2.0, 100.0);
    let width = e.number("knot_width", 0.8).clamp(0.0, 1.5);
    let height = e.number("knot_height", 0.8).clamp(0.0, 3.0);
    let cross_h = e.number("knot_cross_height", 0.8).clamp(0.0, 2.0);
    let cap_h = e.number("knot_cap_height", 0.2).clamp(0.0, 1.0);
    let cross_cap_h = e.number("knot_cross_cap_height", 0.2).clamp(0.0, 1.0);
    let pass = e.number("knot_pass", 1.0).clamp(0.0, 3.0);
    let corner_ang = e.number("knot_corner_angle", 0.0).clamp(-45.0, 135.0);
    let corner_scale_raw = e.number("knot_corner_scale", 1.0).clamp(0.0, 2.0);
    let corner_scale = corner_scale_raw.max(0.5);
    let req_w = width.max(0.08);
    let make = |c: Vec3, w_scale: f64| -> Result<(Mesh, Option<f64>, Option<f64>, f64), String> {
        let target_w = (req_w * w_scale).max(0.08);
        let q = rows;
        let mut p = 1usize;
        let mut found = 0usize;
        while found < cols {
            p += 1;
            if gcd(p as u64, q as u64) == 1 {
                found += 1;
            }
        }
        let sx_in = (sx - target_w).max(0.5);
        let sy_in = (sy - target_w).max(0.5);
        let dx = sx_in / p as f64;
        let dy = sy_in / q as f64;
        let s_perp = (dx * dy) / dx.hypot(dy);
        let sin_th = (2.0 * dx * dy) / (dx * dx + dy * dy).max(1e-9);
        let d_cross = 0.5 * dx.hypot(dy);
        let approx_len = (2 * p * q) as f64 * dx.hypot(dy);
        let step = (dx.min(dy) / 5.0)
            .clamp(0.14, 0.24)
            .max(approx_len / 4800.0);

        let strand_max_w = (s_perp * 0.72).min(d_cross * sin_th * 0.80);
        if target_w > strand_max_w + 1e-4 {
            return Err(format!(
                "knot is too dense for width {} mm (max safe width {} mm) — reduce Rows/Columns or increase SizeX/SizeY",
                fmt(req_w),
                fmt(strand_max_w.max(0.0))
            ));
        }

        let l = e.plane.local(c);
        let mut cs_eff = corner_scale;
        let mut cs_raised_to: Option<f64> = None;
        let mut flat: Vec<[f64; 2]> = billiard_celtic_path(p, q, sx_in, sy_in, cs_eff, corner_ang, step)
            .into_iter()
            .map(|[x, y]| [x + l[0], y + l[1]])
            .collect();
        let mut min_rho = min_curvature_radius_2d(&flat, true);
        if target_w > min_rho * 1.9 + 1e-4 && cs_eff < 2.0 {
            for cand in [1.0_f64, 1.35, 1.7, 2.0] {
                if cand <= cs_eff + 1e-4 {
                    continue;
                }
                let f_try: Vec<[f64; 2]> = billiard_celtic_path(p, q, sx_in, sy_in, cand, corner_ang, step)
                    .into_iter()
                    .map(|[x, y]| [x + l[0], y + l[1]])
                    .collect();
                let r_try = min_curvature_radius_2d(&f_try, true);
                if r_try > min_rho {
                    flat = f_try;
                    min_rho = r_try;
                    cs_eff = cand;
                    cs_raised_to = Some(cand);
                }
                if target_w <= min_rho * 1.9 + 1e-4 {
                    break;
                }
            }
        }
        let eff_w = if target_w > min_rho * 1.9 + 1e-4 {
            (min_rho * 1.88).max(0.08)
        } else {
            target_w
        };

        let max_sec_h = height.max(cross_h).max(0.08) + cap_h.max(cross_cap_h);
        let min_pass = max_sec_h + 0.15;
        let (eff_pass, pass_raised) = if pass < min_pass - 1e-4 {
            (min_pass, Some(min_pass))
        } else {
            (pass, None)
        };
        let (zs, _, _worst) = weave_strict_w(&flat, true, eff_pass, 0.0, eff_w);
        let m = sweep_knot_with_zs(
            e,
            &flat,
            &zs,
            true,
            eff_w,
            height.max(0.08),
            cross_h.max(0.08),
            cap_h,
            cross_cap_h,
            eff_pass * 0.5,
        )
        .ok_or_else(|| "knot".to_owned())?;
        Ok((m, pass_raised, cs_raised_to, eff_w))
    };
    let commit_at = |pt: Vec3| -> Result<Reply, String> {
        let mut last_err: Option<String> = None;
        let mut built_ok: Option<(Mesh, Option<f64>, Option<f64>, f64, bool)> = None;
        for k in 0..=12i32 {
            let w_scale = 0.95_f64.powi(k);
            match make(pt, w_scale) {
                Ok((m, pass_raised, cs_raised_to, eff_w)) => {
                    if !has_self_intersection(&m) {
                        built_ok = Some((m, pass_raised, cs_raised_to, eff_w, k > 0));
                        break;
                    }
                    last_err = Some(format!(
                        "knot self-intersects for width {} mm — reduce Width, Rows/Columns, or Corner Scale, or increase SizeX/SizeY",
                        fmt(req_w)
                    ));
                }
                Err(why) => {
                    if last_err.is_none() {
                        last_err = Some(why);
                    }
                }
            }
        }
        let (m, pass_raised, cs_raised_to, eff_w, overlap_backoff) = built_ok.ok_or_else(|| {
            last_err.unwrap_or_else(|| {
                format!(
                    "knot self-intersects for width {} mm — reduce Width, Rows/Columns, or Corner Scale, or increase SizeX/SizeY",
                    fmt(req_w)
                )
            })
        })?;
        let mut note = String::new();
        if width < 0.08 - 1e-4 {
            note.push_str(" (Knot Width raised to 0.08 mm)");
        } else if overlap_backoff && eff_w < req_w - 1e-3 {
            note.push_str(&format!(" (Knot Width reduced to {} mm to avoid strand overlap)", fmt(eff_w)));
        } else if eff_w < req_w - 1e-3 {
            note.push_str(&format!(" (Knot Width reduced to {} mm to fit tight corners)", fmt(eff_w)));
        }
        if let Some(cs_v) = cs_raised_to {
            note.push_str(&format!(" (Corner Scale raised to {} to fit width)", fmt(cs_v)));
        } else if corner_scale_raw < 0.5 - 1e-4 {
            note.push_str(" (Corner Scale raised to 0.5)");
        }
        if let Some(p_min) = pass_raised {
            note.push_str(&format!(" (Pass raised to {} mm to clear wire height)", fmt(p_min)));
        }
        let stations = m.vertices.len() / 7;
        let solid = ring_body_kink(m, 0, 7, stations, true, true, 180.0, false, "Knot").ok_or("knot surfaces")?;
        Ok(Reply::finish(vec![solid]).say(format!(
            "Knot Builder: {} × {} mm, width {} mm{note}",
            fmt(sx),
            fmt(sy),
            fmt(eff_w)
        )))
    };
    if matches!(e.input, Input::Enter | Input::Point { .. }) {
        return commit_at(center).unwrap_or_else(|why| Reply::ask("Knot Builder", e.state.clone()).refuse(why));
    }
    match make(center, 1.0) {
        Ok((mesh, ..)) => Reply::ask("Knot Builder: center, Enter to create", serde_json::json!({"center":center,"can_accept":true}))
            .want(lamynus_addon_abi::session::Want::Point).preview(vec![mesh.geo("Knot", None, None)]),
        Err(why) => Reply::ask(format!("Knot Builder: {why}"), serde_json::json!({"center":center,"can_accept":false})),
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
