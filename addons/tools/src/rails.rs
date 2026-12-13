// SPDX-License-Identifier: LGPL-2.1-or-later
//! `BuilderCustomRail`, `BuilderCustomRailAdvanced`, and `BuilderFourProfile`.
use crate::profiles::profile_shape;
use crate::{CUSTOM_RAIL_ADVANCED, curves, smooth};
use om9_addon_abi::session::{
    Event, Geo, Input, Reply, Selected, Vec3, Want, add, cross, dot, norm, scale, sub, unit,
};
use om9_addon_geom::mesh::Mesh;
use om9_addon_geom::path::Path;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// `y` of a Top-view shape curve at `x` (first crossing), linear between samples.
fn y_at(shape: &[Vec3], x: f64) -> Option<f64> {
    shape.windows(2).find_map(|w| {
        let (a, b) = (w[0], w[1]);
        ((a[0] - x) * (b[0] - x) <= 0.0 && (b[0] - a[0]).abs() > 1e-12)
            .then(|| a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]))
    })
}

fn curve_spans(c: &Selected) -> (f64, f64, f64, f64) {
    let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut avg_r = 0.0;
    for &p in &c.points {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
        z0 = z0.min(p[2]);
        z1 = z1.max(p[2]);
        avg_r += (p[0] * p[0] + p[2] * p[2]).sqrt();
    }
    let n = c.points.len().max(1) as f64;
    (x1 - x0, y1 - y0, z1 - z0, avg_r / n)
}

fn is_xz_ring_rail(c: &Selected) -> bool {
    if matches!(c.exact, Some(Geo::Circle { .. })) {
        return true;
    }
    let (dx, dy, dz, _) = curve_spans(c);
    dy < 0.05 && dx > 1.0 && dz > 1.0
}

fn is_side_view_curve(c: &Selected) -> bool {
    let (dx, dy, dz, _) = curve_spans(c);
    dx < 0.05 && (dy > 0.2 || dz > 0.5)
}

/// Split a closed/open 3D rail into upper (`z >= 0`) and lower (`z <= 0`) contiguous runs.
fn split_upper_lower(pts: &[Vec3]) -> Vec<Vec<Vec3>> {
    let mut upper: Vec<Vec3> = Vec::new();
    let mut lower: Vec<Vec3> = Vec::new();
    let mut up_runs: Vec<Vec<Vec3>> = Vec::new();
    let mut lo_runs: Vec<Vec<Vec3>> = Vec::new();
    for &p in pts {
        if p[2] >= -1e-6 {
            if !lower.is_empty() {
                lo_runs.push(std::mem::take(&mut lower));
            }
            upper.push(p);
        } else {
            if !upper.is_empty() {
                up_runs.push(std::mem::take(&mut upper));
            }
            lower.push(p);
        }
    }
    if !upper.is_empty() {
        up_runs.push(upper);
    }
    if !lower.is_empty() {
        lo_runs.push(lower);
    }
    let merge = |mut runs: Vec<Vec<Vec3>>| -> Option<Vec<Vec3>> {
        if runs.is_empty() {
            return None;
        }
        if runs.len() == 2 {
            // Closed ring split across start/end seam: stitch tail + head seamlessly.
            let mut combined = runs.remove(1);
            combined.extend(runs.remove(0));
            Some(combined)
        } else {
            Some(runs.remove(0))
        }
    };
    let mut res = Vec::new();
    if let Some(u) = merge(up_runs)
        && u.len() >= 2
    {
        res.push(u);
    }
    if let Some(l) = merge(lo_runs)
        && l.len() >= 2
    {
        res.push(l);
    }
    res
}

pub fn custom_rail(e: &Event) -> Reply {
    let advanced = e.command == CUSTOM_RAIL_ADVANCED;
    let label = if advanced {
        "Custom Rail Advanced"
    } else {
        "Custom Rail"
    };
    let mirror_y = e.flag("cr_mirror", false);
    let rotate_180 = e.flag("cr_rotate", false);
    let ring_size_ref = e.flag("cr_ring_size_ref", true);
    let ring_width_ref = e.flag("cr_ring_width_ref", false);
    let ring_width = e.number("cr_ring_width", 6.0).max(0.5);
    let split_halves = e.flag("cr_split_halves", false);
    let delete_curves = e.flag("cr_delete_curves", false);
    let side_blend = (e.number("cr_side_blend", 50.0) / 100.0).clamp(0.0, 1.0);

    let cs = curves(e);
    let mut xz_rails: Vec<&Selected> = cs.iter().copied().filter(|c| is_xz_ring_rail(c)).collect();
    xz_rails.sort_by(|a, b| curve_spans(a).3.total_cmp(&curve_spans(b).3));

    let inner_rail = xz_rails.first().copied();
    let outside_rail = if advanced {
        xz_rails.get(1).copied()
    } else {
        None
    };

    let used_rail_ids: Vec<&str> = [inner_rail, outside_rail]
        .into_iter()
        .flatten()
        .map(|c| c.id.as_str())
        .collect();
    let other_curves: Vec<&Selected> = cs
        .iter()
        .copied()
        .filter(|c| !used_rail_ids.contains(&c.id.as_str()))
        .collect();

    let side_curve = if advanced {
        other_curves
            .iter()
            .copied()
            .find(|c| is_side_view_curve(c))
            .or_else(|| other_curves.get(1).copied())
    } else {
        None
    };
    let top_curve = other_curves
        .iter()
        .copied()
        .find(|c| side_curve.is_none_or(|s| s.id != c.id));

    let build_one_rail = |rail: &Selected, top: &Selected| -> Result<Vec<Vec<Vec3>>, String> {
        let side_pts: Option<Vec<Vec3>> = side_curve.map(|s| {
            let (dx, _, dz, _) = curve_spans(s);
            if dx < 0.05 && dz > 0.2 {
                // YZ/Side viewport curve -> map (z, y)
                s.points.iter().map(|p| [p[2], p[1], 0.0]).collect()
            } else {
                s.points.iter().map(|p| [p[2], p[1], 0.0]).collect()
            }
        });
        let mut pts = Vec::new();
        for &p in &rail.points {
            let Some(yt) = y_at(&top.points, p[0]) else {
                continue;
            };
            let y = match &side_pts {
                Some(sp) => {
                    let ys = y_at(sp, p[2]).unwrap_or(yt);
                    let r = norm(p).max(1e-9);
                    let w_z = (p[2] / r).abs();
                    // side_blend tunes between pure Looking Down top shape and Side profile
                    let w_side = (1.0 - w_z) * (0.3 + 0.7 * side_blend) + w_z * side_blend;
                    yt * (1.0 - w_side) + ys * w_side
                }
                None => yt,
            };
            pts.push([p[0], y, p[2]]);
        }
        if pts.len() < 4 {
            return Err("the shape curve must span the rail across the Top view".into());
        }
        Ok(if split_halves {
            split_upper_lower(&pts)
        } else {
            vec![pts]
        })
    };

    let rail_r = inner_rail.map(|r| curve_spans(r).3).unwrap_or(8.66);
    let mut ref_guides = Vec::new();
    if ring_size_ref {
        ref_guides.push(Geo::Line {
            start: [-rail_r, -14.0, 0.0],
            end: [-rail_r, 14.0, 0.0],
        });
        ref_guides.push(Geo::Line {
            start: [rail_r, -14.0, 0.0],
            end: [rail_r, 14.0, 0.0],
        });
    }
    if ring_width_ref {
        let hw = ring_width * 0.5;
        let rx = rail_r + 6.0;
        ref_guides.push(Geo::Line {
            start: [-rx, hw, 0.0],
            end: [rx, hw, 0.0],
        });
        ref_guides.push(Geo::Line {
            start: [-rx, -hw, 0.0],
            end: [rx, -hw, 0.0],
        });
    }

    let status = json!({
        "cr_status": {
            "has_inner_rail": inner_rail.is_some(),
            "has_outside_rail": outside_rail.is_some(),
            "has_top_shape": top_curve.is_some(),
            "has_side_profile": side_curve.is_some(),
            "rail_diameter": 2.0 * rail_r,
            "advanced": advanced,
        }
    });

    let (Some(rail), Some(top)) = (inner_rail, top_curve) else {
        let mut preview = ref_guides;
        for c in &cs {
            if let Some(g) = smooth(&c.points, c.closed) {
                preview.push(g);
            }
        }
        let r = Reply::ask(
            format!("{label}: select the ring rail and the shape curve(s) drawn in the Top view, Enter"),
            status,
        )
        .want(Want::Objects)
        .preview(preview);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!(
                "{label}: {}",
                if inner_rail.is_none() {
                    "select the ring rail"
                } else {
                    "select the shape curve (Top view)"
                }
            ))
        } else {
            r
        };
    };

    let mut raw_runs = Vec::new();
    match build_one_rail(rail, top) {
        Ok(runs) => raw_runs.push((rail, runs)),
        Err(why) => {
            let r = Reply::ask(format!("{label}: {why}"), status).want(Want::Objects);
            return if matches!(e.input, Input::Enter) {
                r.refuse(format!("{label}: {why}"))
            } else {
                r
            };
        }
    }
    if let Some(out_rail) = outside_rail
        && let Ok(runs) = build_one_rail(out_rail, top)
    {
        raw_runs.push((out_rail, runs));
    }

    let mut out = Vec::new();
    let mut handle_anchor: Option<Vec3> = None;
    for (src_rail, runs) in &raw_runs {
        for pts in runs {
            let closed = !split_halves && src_rail.closed && pts.len() == src_rail.points.len();
            if handle_anchor.is_none() {
                handle_anchor = pts.get(pts.len() / 4).copied().or_else(|| pts.first().copied());
            }
            out.extend(smooth(pts, closed));
            if mirror_y {
                let m: Vec<Vec3> = pts.iter().map(|p| [p[0], -p[1], p[2]]).collect();
                out.extend(smooth(&m, closed));
            }
            if rotate_180 {
                let rot: Vec<Vec3> = pts.iter().map(|p| [-p[0], -p[1], p[2]]).collect();
                out.extend(smooth(&rot, closed));
            }
        }
    }

    let n = out.len();
    if matches!(e.input, Input::Enter) {
        let mut r = Reply::finish(out).say(format!("{label}: {n} rails"));
        if delete_curves {
            r.delete = cs.iter().map(|c| c.id.clone()).collect();
        }
        return r;
    }

    let mut preview = out;
    preview.extend(ref_guides);
    let mut state = status;
    if advanced && side_curve.is_some()
        && let Some(anchor) = handle_anchor
    {
        state["builder_handles"] = json!([{
            "id": "cr_side_blend",
            "key": "cr_side_blend",
            "label": "SideBlend",
            "pos": anchor,
            "axis": [0.0, 0.0, 1.0],
            "value": side_blend * 100.0,
            "min": 0.0,
            "max": 100.0,
            "scale": 10.0,
            "color": [245, 245, 250],
            "kind": "dot"
        }]);
    }
    Reply::ask(
        format!("{label}: {n} rails. Adjust in the builder, Enter to create"),
        state,
    )
    .want(Want::Objects)
    .preview(preview)
}

#[derive(Default, Serialize, Deserialize)]
struct FourState {
    line_start: Option<Vec3>,
}

fn plane_curve_hit(s: &Selected, a: Vec3, n: Vec3) -> Option<Vec3> {
    let p = &s.points;
    let m = if s.closed { p.len() } else { p.len().saturating_sub(1) };
    (0..m).find_map(|i| {
        let (x, y) = (p[i], p[(i + 1) % p.len()]);
        let (dx, dy) = (dot(sub(x, a), n), dot(sub(y, a), n));
        ((dx > 0.0) != (dy > 0.0)).then(|| add(x, scale(sub(y, x), dx / (dx - dy))))
    })
}

/// Fit `shape` into the orthonormal section frame of 4 rail intersection hits, with optional
/// `roll_deg` rotation strictly re-normalized inside the 4-rail bounding box so the profile never
/// protrudes past the 4 rails.
fn fit_profile_in_4hits(
    hits: &[Vec3; 4],
    n: Vec3,
    shape: &str,
    roll_deg: f64,
) -> Option<(Vec<Vec3>, [Vec3; 4])> {
    let c0 = scale(hits.iter().fold([0.0; 3], |s, &p| add(s, p)), 0.25);
    // Align section axes cleanly with world Z (or X if vertical) perpendicular to section normal `n`
    // so the 4-rail bounding box does not skew diagonally across corner-to-corner rays.
    let ref_up = if n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u_axis = unit(cross(ref_up, n));
    let v_axis = unit(cross(n, u_axis));

    let (mut u0, mut u1) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut v0, mut v1) = (f64::INFINITY, f64::NEG_INFINITY);
    for &h in hits {
        let d = sub(h, c0);
        let u = dot(d, u_axis);
        let v = dot(d, v_axis);
        u0 = u0.min(u);
        u1 = u1.max(u);
        v0 = v0.min(v);
        v1 = v1.max(v);
    }
    let bw = (u1 - u0).max(0.2);
    let bh = (v1 - v0).max(0.2);
    let uc = 0.5 * (u0 + u1);
    let vc = 0.5 * (v0 + v1);

    let raw = profile_shape(shape, 1.0, 1.0);
    let (sr, cr) = roll_deg.to_radians().sin_cos();
    let mut rot_2d: Vec<[f64; 2]> = raw
        .iter()
        .map(|q| {
            let rx = q[0];
            let ry = q[1] - 0.5;
            [rx * cr - ry * sr, rx * sr + ry * cr]
        })
        .collect();
    let (mut pu0, mut pu1) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut pv0, mut pv1) = (f64::INFINITY, f64::NEG_INFINITY);
    for &[px, py] in &rot_2d {
        pu0 = pu0.min(px);
        pu1 = pu1.max(px);
        pv0 = pv0.min(py);
        pv1 = pv1.max(py);
    }
    let pw = (pu1 - pu0).max(1e-6);
    let ph = (pv1 - pv0).max(1e-6);
    let puc = 0.5 * (pu0 + pu1);
    let pvc = 0.5 * (pv0 + pv1);
    for pt in &mut rot_2d {
        pt[0] = uc + (pt[0] - puc) * (bw / pw);
        pt[1] = vc + (pt[1] - pvc) * (bh / ph);
    }

    let mut world_pts: Vec<Vec3> = rot_2d
        .iter()
        .map(|&[u, v]| add(c0, add(scale(u_axis, u), scale(v_axis, v))))
        .collect();
    // Sample points tightly along straight segments when few vertices exist so cubic NURBS
    // interpolation follows corners closely inside the 4-rail bounding box.
    if world_pts.len() < 16 {
        let mut dense = Vec::with_capacity(world_pts.len() * 4);
        for i in 0..world_pts.len() {
            let a = world_pts[i];
            let b = world_pts[(i + 1) % world_pts.len()];
            let ab = sub(b, a);
            dense.push(a);
            dense.push(add(a, scale(ab, 0.2)));
            dense.push(add(a, scale(ab, 0.5)));
            dense.push(add(a, scale(ab, 0.8)));
        }
        world_pts = dense;
    }

    let corner = |u: f64, v: f64| add(c0, add(scale(u_axis, u), scale(v_axis, v)));
    let bbox_quad = [
        corner(u0, v0),
        corner(u1, v0),
        corner(u1, v1),
        corner(u0, v1),
    ];
    Some((world_pts, bbox_quad))
}

fn resample_loop(pts: &[Vec3], m: usize) -> Vec<Vec3> {
    if let Some(p) = Path::new(pts, true) {
        let l = p.length();
        (0..m).map(|k| p.at(l * k as f64 / m as f64)).collect()
    } else {
        pts.to_vec()
    }
}

/// Closed watertight Sweep 4 loft mesh connecting profile stations along the 4 rails.
fn loft_closed_rings(rings: &[Vec<Vec3>]) -> Option<Mesh> {
    if rings.len() < 2 {
        return None;
    }
    let m = rings[0].len();
    if m < 3 || rings.iter().any(|r| r.len() != m) {
        return None;
    }
    let mut mesh = Mesh::default();
    for r in rings {
        mesh.vertices.extend_from_slice(r);
    }
    for k in 0..rings.len() - 1 {
        let base0 = (k * m) as u32;
        let base1 = ((k + 1) * m) as u32;
        for j in 0..m {
            let jn = (j + 1) % m;
            let (a, b, c, d) = (base0 + j as u32, base0 + jn as u32, base1 + jn as u32, base1 + j as u32);
            mesh.triangles.push([a, b, c]);
            mesh.triangles.push([a, c, d]);
        }
    }
    // Start and end planar fan caps
    let c_start = scale(rings[0].iter().fold([0.0; 3], |s, &p| add(s, p)), 1.0 / m as f64);
    let idx_s = mesh.vertices.len() as u32;
    mesh.vertices.push(c_start);
    for j in 0..m {
        let jn = (j + 1) % m;
        mesh.triangles.push([idx_s, jn as u32, j as u32]);
    }
    let last_base = ((rings.len() - 1) * m) as u32;
    let c_end = scale(
        rings.last().unwrap().iter().fold([0.0; 3], |s, &p| add(s, p)),
        1.0 / m as f64,
    );
    let idx_e = mesh.vertices.len() as u32;
    mesh.vertices.push(c_end);
    for j in 0..m {
        let jn = (j + 1) % m;
        mesh.triangles.push([idx_e, last_base + j as u32, last_base + jn as u32]);
    }
    if mesh.volume() < 0.0 {
        for t in &mut mesh.triangles {
            t.swap(1, 2);
        }
    }
    Some(mesh)
}

fn station_profile_at(
    rails: &[&Selected; 4],
    paths: &[Path; 4],
    t_frac: f64,
    tilt_deg: f64,
    roll_deg: f64,
    shape: &str,
) -> Option<(Vec<Vec3>, [Vec3; 4], Vec3, Vec3)> {
    let f = t_frac.clamp(0.01, 0.99);
    let pts: [Vec3; 4] = [
        paths[0].at(f * paths[0].length()),
        paths[1].at(f * paths[1].length()),
        paths[2].at(f * paths[2].length()),
        paths[3].at(f * paths[3].length()),
    ];
    let avg_tan = unit(add(
        add(paths[0].tangent(f * paths[0].length()), paths[1].tangent(f * paths[1].length())),
        add(paths[2].tangent(f * paths[2].length()), paths[3].tangent(f * paths[3].length())),
    ));
    let mut n = avg_tan;
    if tilt_deg.abs() > 1e-4 {
        let up_ref = if n[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let rot_axis = unit(cross(n, up_ref));
        n = crate::profiles::rotate_axis(n, rot_axis, tilt_deg.to_radians());
    }
    let center = scale(pts.iter().fold([0.0; 3], |s, &p| add(s, p)), 0.25);
    let hits = [
        plane_curve_hit(rails[0], center, n).unwrap_or(pts[0]),
        plane_curve_hit(rails[1], center, n).unwrap_or(pts[1]),
        plane_curve_hit(rails[2], center, n).unwrap_or(pts[2]),
        plane_curve_hit(rails[3], center, n).unwrap_or(pts[3]),
    ];
    let (prof, quad) = fit_profile_in_4hits(&hits, n, shape, roll_deg)?;
    Some((prof, quad, center, n))
}

fn parse_extra_positions(raw: &str) -> Vec<f64> {
    raw.split([',', ';', ' '])
        .filter_map(|s| s.trim().parse::<f64>().ok())
        .map(|v| v.clamp(2.0, 98.0))
        .collect()
}

pub fn four_profile(e: &Event) -> Reply {
    let shape = e.text("frp_shape", "comfort").to_owned();
    let pos_pct = e.number("frp_position", 50.0).clamp(2.0, 98.0);
    let rotate_z = e.number("frp_rotate_z", 0.0);
    let rotate_y = e.number("frp_rotate_y", 0.0);
    let count = (e.number("frp_count", 1.0).round() as usize).clamp(1, 5);
    let create_sweep = e.flag("frp_create_sweep", false);
    let delete_inputs = e.flag("frp_delete", false);
    let extra_raw = e.text("frp_extra_positions", "").to_owned();

    let cs = curves(e);
    if cs.len() != 4 {
        let r = Reply::ask("Four Rail Profile: select four rail curves, Enter", json!({}))
            .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("Four Rail Profile: select four curves")
        } else {
            r
        };
    }

    let mut st: FourState = serde_json::from_value(e.state.clone()).unwrap_or_default();

    // Path A: 2-point explicit section line (preserving direct CMD / click-plane workflow).
    if let Input::Point { point } = e.input {
        if let Some(a) = st.line_start.take() {
            let n = unit(cross(sub(point, a), e.plane.normal()));
            if norm(n) < 1e-6 {
                return Reply::ask("Four Rail Profile: pick two distinct points", json!({}))
                    .want(Want::Point);
            }
            let mut hit_vec = Vec::with_capacity(4);
            for s in &cs {
                let Some(h) = plane_curve_hit(s, a, n) else {
                    return Reply::ask(
                        "Four Rail Profile: a curve does not cross the line's plane",
                        json!({}),
                    )
                    .refuse("a curve does not cross the line's plane");
                };
                hit_vec.push(h);
            }
            let hits: [Vec3; 4] = hit_vec.try_into().unwrap();
            let Some((pts, _)) = fit_profile_in_4hits(&hits, n, &shape, rotate_y) else {
                return Reply::ask("Four Rail Profile: degenerate intersection", json!({}))
                    .refuse("degenerate intersection");
            };
            let Some(g) = smooth(&pts, true) else {
                return Reply::ask("Four Rail Profile: profile", json!({})).refuse("profile");
            };
            let mut r = Reply::finish(vec![g])
                .say(format!("Four Rail Profile: {shape} profile through the four rails"));
            if delete_inputs {
                r.delete = cs.iter().map(|s| s.id.clone()).collect();
            }
            return r;
        }
        st.line_start = Some(point);
        return Reply::ask(
            "Four Rail Profile: End of the profile line",
            serde_json::to_value(&st).unwrap_or_default(),
        )
        .want(Want::Point);
    }

    // Path B: Live parametric station placement + Sweep 4 mesh + VCH handles.
    let rails: [&Selected; 4] = [cs[0], cs[1], cs[2], cs[3]];
    let Some(p0) = Path::new(&rails[0].points, rails[0].closed) else {
        return Reply::ask("Four Rail Profile: invalid rail", json!({})).refuse("invalid rail");
    };
    let mut oriented_pts: [Vec<Vec3>; 4] = Default::default();
    let ref_dir = sub(p0.at(p0.length()), p0.at(0.0));
    for (idx, r) in rails.iter().enumerate() {
        let mut v = r.points.clone();
        if idx > 0
            && !v.is_empty()
            && dot(sub(*v.last().unwrap(), v[0]), ref_dir) < 0.0
        {
            v.reverse();
        }
        oriented_pts[idx] = v;
    }
    let Some(pa) = Path::new(&oriented_pts[0], rails[0].closed) else {
        return Reply::ask("Four Rail Profile: invalid rail", json!({})).refuse("invalid rail");
    };
    let Some(pb) = Path::new(&oriented_pts[1], rails[1].closed) else {
        return Reply::ask("Four Rail Profile: invalid rail", json!({})).refuse("invalid rail");
    };
    let Some(pc) = Path::new(&oriented_pts[2], rails[2].closed) else {
        return Reply::ask("Four Rail Profile: invalid rail", json!({})).refuse("invalid rail");
    };
    let Some(pd) = Path::new(&oriented_pts[3], rails[3].closed) else {
        return Reply::ask("Four Rail Profile: invalid rail", json!({})).refuse("invalid rail");
    };
    let paths = [pa, pb, pc, pd];

    let mut fracs = vec![pos_pct / 100.0];
    if count > 1 {
        fracs.clear();
        for k in 0..count {
            let t = 0.08 + 0.84 * (k as f64) / ((count - 1) as f64);
            fracs.push(t);
        }
    }
    for ep in parse_extra_positions(&extra_raw) {
        fracs.push(ep / 100.0);
    }

    let mut profile_geos = Vec::new();
    let mut preview_geos = Vec::new();
    let mut primary_center = [0.0; 3];
    let mut primary_tan = [0.0, 1.0, 0.0];
    let mut primary_quad = [[0.0; 3]; 4];

    for (idx, f) in fracs.iter().copied().enumerate() {
        if let Some((prof_pts, quad, center, n)) =
            station_profile_at(&rails, &paths, f, rotate_z, rotate_y, &shape)
        {
            if idx == 0 {
                primary_center = center;
                primary_tan = n;
                primary_quad = quad;
            }
            if let Some(g) = smooth(&prof_pts, true) {
                preview_geos.push(g.clone());
                profile_geos.push(g);
            }
            if idx == 0 {
                preview_geos.push(Geo::Polyline {
                    points: quad.to_vec(),
                    closed: true,
                });
            }
        }
    }

    let sweep_mesh = if create_sweep {
        let mut rings = Vec::new();
        for k in 0..=16 {
            let f = 0.02 + 0.96 * (k as f64 / 16.0);
            if let Some((prof_pts, _, _, _)) =
                station_profile_at(&rails, &paths, f, rotate_z, rotate_y, &shape)
            {
                rings.push(resample_loop(&prof_pts, 32));
            }
        }
        loft_closed_rings(&rings)
    } else {
        None
    };

    if matches!(e.input, Input::Enter) {
        let mut created = profile_geos;
        let has_sweep = sweep_mesh.is_some();
        if let Some(m) = sweep_mesh {
            created.push(m.geo("Sweep 4 Surface", None, None));
        }
        let mut r = Reply::finish(created).say(format!(
            "Four Rail Profile: {} profile(s) ({shape}){}",
            fracs.len(),
            if has_sweep { " + Sweep 4" } else { "" }
        ));
        if delete_inputs {
            r.delete = cs.iter().map(|s| s.id.clone()).collect();
        }
        return r;
    }

    if let Some(m) = &sweep_mesh {
        preview_geos.extend(m.wire());
    }
    let rail_len = paths[0].length().max(1.0);
    let corner_top = primary_quad[2];
    let corner_side = primary_quad[1];
    let state = json!({
        "line_start": st.line_start,
        "frp_stations": fracs.len(),
        "builder_handles": [
            {
                "id": "frp_move", "key": "frp_position", "label": "Position",
                "pos": primary_center, "axis": primary_tan,
                "value": pos_pct, "min": 2.0, "max": 98.0, "scale": 100.0 / rail_len,
                "color": [255, 210, 70], "kind": "dot"
            },
            {
                "id": "frp_rot_z", "key": "frp_rotate_z", "label": "RotateZ",
                "pos": corner_top, "axis": primary_tan,
                "value": rotate_z, "min": -60.0, "max": 60.0, "scale": 15.0,
                "color": [240, 240, 245], "kind": "disc"
            },
            {
                "id": "frp_rot_y", "key": "frp_rotate_y", "label": "RotateY",
                "pos": corner_side, "axis": unit(sub(corner_side, primary_center)),
                "value": rotate_y, "min": -180.0, "max": 180.0, "scale": 25.0,
                "color": [95, 224, 184], "kind": "disc"
            }
        ]
    });
    Reply::ask(
        format!(
            "Four Rail Profile: {} profile(s) ({shape}). Drag handles, click 2 points to set plane, or Enter to create",
            fracs.len()
        ),
        state,
    )
    .want(Want::Point)
    .preview(preview_geos)
}
