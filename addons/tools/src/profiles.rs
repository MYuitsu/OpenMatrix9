// SPDX-License-Identifier: LGPL-2.1-or-later
//! Multi-purpose jewelry cross-section library, `BuilderProfilePlacer` (Ring Set & Free Place
//! modes with direct VCH handles), and `BuilderOutsideRingRail` (parametric outer ring shapes
//! with Top/Side/Bottom VCH arrows & Lock toggle).
use crate::{fmt, rail_circle, rail_point, rail_radius, smooth};
use om9_addon_abi::session::{
    Event, Geo, Input, Reply, Selected, Vec3, Want, add, cross, dot, norm, scale, sub, unit,
};
use om9_addon_geom::path::Path;
use serde_json::json;
use std::f64::consts::{PI, TAU};

/// Multi-purpose cross-section profile keys shared by Profile Placer, Four Rail Profile & Profile.
pub const PROFILE_SHAPES: &[&str] = &[
    "flat",
    "d",
    "comfort",
    "court",
    "knife",
    "double_knife",
    "round",
    "beveled",
    "concave",
    "cathedral",
    "cushion",
    "euro_shank",
    "channel",
    "signet",
];

/// Multi-purpose outside ring rail contour keys.
pub const OUTSIDE_RAIL_SHAPES: &[&str] = &[
    "smooth",
    "cathedral",
    "euro_shank",
    "square",
    "peaked",
    "oval",
    "bypass_taper",
];

/// Rotate vector `v` about unit axis `k` by `angle_rad` (Rodrigues formula).
pub(crate) fn rotate_axis(v: Vec3, k: Vec3, angle_rad: f64) -> Vec3 {
    if angle_rad.abs() < 1e-12 {
        return v;
    }
    let (s, c) = angle_rad.sin_cos();
    let kv = cross(k, v);
    let kd = dot(k, v);
    [
        v[0] * c + kv[0] * s + k[0] * kd * (1.0 - c),
        v[1] * c + kv[1] * s + k[1] * kd * (1.0 - c),
        v[2] * c + kv[2] * s + k[2] * kd * (1.0 - c),
    ]
}

/// A closed 2D cross-section profile `(across, up)` of `width` × `height` centered at `x = 0`
/// resting on the baseline `y = 0` and rising to `y = height`.
pub fn profile_shape(kind: &str, width: f64, height: f64) -> Vec<[f64; 2]> {
    let w = (width / 2.0).max(0.05);
    let h = height.max(0.05);
    let n = 16;
    match kind {
        "d" => {
            let mut p = vec![[w, 0.0]];
            for k in 0..=n {
                let a = PI * k as f64 / n as f64;
                p.push([w * a.cos(), h * a.sin()]);
            }
            p.push([-w, 0.0]);
            p.dedup();
            p.pop();
            p
        }
        "comfort" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                let (c, s) = (a.cos(), a.sin());
                let up = if s >= 0.0 {
                    h * (0.15 + 0.85 * s)
                } else {
                    h * 0.15 * (1.0 + s)
                };
                [w * c.signum() * c.abs().powf(0.6), up]
            })
            .collect(),
        "court" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                let (c, s) = (a.cos(), a.sin());
                let up = if s >= 0.0 {
                    h * (0.25 + 0.75 * s)
                } else {
                    h * 0.25 * (1.0 + s)
                };
                [w * c, up]
            })
            .collect(),
        "knife" => vec![[w, 0.0], [w, h * 0.4], [0.0, h], [-w, h * 0.4], [-w, 0.0]],
        "double_knife" => vec![
            [w, 0.0],
            [w, h * 0.35],
            [w * 0.52, h],
            [0.0, h * 0.62],
            [-w * 0.52, h],
            [-w, h * 0.35],
            [-w, 0.0],
        ],
        "round" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                [w * a.cos(), h / 2.0 + h / 2.0 * a.sin()]
            })
            .collect(),
        "beveled" => {
            let cw = 0.28;
            let ch = 0.32;
            vec![
                [w, 0.0],
                [w, h * (1.0 - ch)],
                [w * (1.0 - cw), h],
                [-w * (1.0 - cw), h],
                [-w, h * (1.0 - ch)],
                [-w, 0.0],
            ]
        }
        "concave" => {
            let mut p = vec![[w, 0.0], [w, h]];
            let m = 8;
            for k in 1..m {
                let t = k as f64 / m as f64;
                let x = w * (0.72 * (1.0 - 2.0 * t));
                let scoop = (PI * t).sin();
                p.push([x, h * (1.0 - 0.38 * scoop)]);
            }
            p.push([-w, h]);
            p.push([-w, 0.0]);
            p
        }
        "cathedral" => vec![
            [w, 0.0],
            [w, h * 0.26],
            [w * 0.68, h * 0.38],
            [w * 0.42, h * 0.90],
            [0.0, h],
            [-w * 0.42, h * 0.90],
            [-w * 0.68, h * 0.38],
            [-w, h * 0.26],
            [-w, 0.0],
        ],
        "cushion" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                let (c, s) = (a.cos(), a.sin());
                let x = w * c.signum() * c.abs().powf(0.55);
                let y = h * 0.5 + h * 0.5 * s.signum() * s.abs().powf(0.55);
                [x, y]
            })
            .collect(),
        "euro_shank" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                let (c, s) = (a.cos(), a.sin());
                let x = w * c.signum() * c.abs().powf(0.42);
                let raw_y = 0.5 + 0.5 * s.signum() * s.abs().powf(0.45);
                let y = if s < -0.55 { 0.0 } else { h * raw_y };
                [x, y]
            })
            .collect(),
        "channel" => vec![
            [w, 0.0],
            [w, h],
            [w * 0.54, h],
            [w * 0.54, h * 0.50],
            [-w * 0.54, h * 0.50],
            [-w * 0.54, h],
            [-w, h],
            [-w, 0.0],
        ],
        "signet" => vec![
            [w * 0.70, 0.0],
            [w, h * 0.72],
            [w * 0.80, h * 0.92],
            [0.0, h],
            [-w * 0.80, h * 0.92],
            [-w, h * 0.72],
            [-w * 0.70, 0.0],
        ],
        _ => vec![[w, 0.0], [w, h], [-w, h], [-w, 0.0]],
    }
}

/// Place a 2D profile into 3D on frame `(origin, across, up, tangent)` with optional local
/// `tilt` (about `across`), `twist` (about `up`), `roll` (about `tangent`), and local offsets.
pub fn place_profile_on_frame(
    kind: &str,
    width: f64,
    height: f64,
    origin: Vec3,
    across: Vec3,
    up: Vec3,
    tangent: Vec3,
    tilt_deg: f64,
    twist_deg: f64,
    roll_deg: f64,
    offset: [f64; 3],
) -> Geo {
    let shift = add(
        add(scale(across, offset[0]), scale(up, offset[1])),
        scale(tangent, offset[2]),
    );
    let base = add(origin, shift);
    let (tr, wr, rr) = (
        tilt_deg.to_radians(),
        twist_deg.to_radians(),
        roll_deg.to_radians(),
    );
    let pts: Vec<Vec3> = profile_shape(kind, width, height)
        .iter()
        .map(|q| {
            let mut rel = add(scale(across, q[0]), scale(up, q[1]));
            if tr.abs() > 1e-12 {
                rel = rotate_axis(rel, across, tr);
            }
            if wr.abs() > 1e-12 {
                rel = rotate_axis(rel, up, wr);
            }
            if rr.abs() > 1e-12 {
                rel = rotate_axis(rel, tangent, rr);
            }
            add(base, rel)
        })
        .collect();
    Geo::Polyline {
        points: pts,
        closed: true,
    }
}

/// Profiles on a circular ring rail: closed curves standing across it at `stations`
/// `(angle_rad_from_top, width, height)`.
pub fn rail_profiles(r: f64, kind: &str, stations: &[(f64, f64, f64)]) -> Vec<Geo> {
    stations
        .iter()
        .map(|&(t, w, h)| {
            let (c, n) = rail_point(r, t);
            let pts: Vec<Vec3> = profile_shape(kind, w, h)
                .iter()
                .map(|q| add(c, add(scale([0.0, 1.0, 0.0], q[0]), scale(n, q[1]))))
                .collect();
            Geo::Polyline {
                points: pts,
                closed: true,
            }
        })
        .collect()
}

/// Resolve `(origin, across, up, tangent)` at parameter `t_rad` (where `0` = 12 o'clock `+Z`).
fn station_frame(
    rail_curve: Option<&Selected>,
    ring_r: f64,
    t_rad: f64,
    orient: &str,
) -> (Vec3, Vec3, Vec3, Vec3) {
    let is_circle = rail_curve
        .and_then(|c| c.exact.as_ref())
        .is_some_and(|g| matches!(g, Geo::Circle { .. }));
    if rail_curve.is_none() || is_circle {
        let (origin, radial) = rail_point(ring_r, t_rad);
        let tangent = unit([t_rad.cos(), 0.0, -t_rad.sin()]);
        let across = [0.0, 1.0, 0.0];
        let up = radial;
        return (origin, across, up, tangent);
    }
    let c = rail_curve.unwrap();
    if let Some(p) = Path::new(&c.points, c.closed) {
        let frac = t_rad.rem_euclid(TAU) / TAU;
        let s = frac * p.length();
        let origin = p.at(s);
        let tangent = unit(p.tangent(s));
        let radial = if norm(origin) > 1e-6 {
            unit(origin)
        } else {
            [0.0, 0.0, 1.0]
        };
        match orient {
            "origin" => {
                let across = unit(cross(tangent, radial));
                let up = radial;
                (origin, across, up, tangent)
            }
            "flat" => {
                let ref_z = [0.0, 0.0, 1.0];
                let up = if dot(tangent, ref_z).abs() < 0.95 {
                    unit(cross(cross(tangent, ref_z), tangent))
                } else {
                    radial
                };
                let across = unit(cross(tangent, up));
                (origin, across, up, tangent)
            }
            _ => {
                // Y-axis default: across tracks +Y when possible, up orthogonal to Y & tangent
                let y = [0.0, 1.0, 0.0];
                let up_cand = cross(y, tangent);
                if norm(up_cand) > 1e-4 {
                    let mut up = unit(up_cand);
                    if dot(up, radial) < 0.0 {
                        up = scale(up, -1.0);
                    }
                    let across = unit(cross(tangent, up));
                    (origin, across, up, tangent)
                } else {
                    let across = unit(cross(tangent, radial));
                    (origin, across, radial, tangent)
                }
            }
        }
    } else {
        let (origin, radial) = rail_point(ring_r, t_rad);
        (origin, [0.0, 1.0, 0.0], radial, [t_rad.cos(), 0.0, -t_rad.sin()])
    }
}

/// Optional 2nd rail height adjustment: if a second rail curve was selected, return radial height gap
/// from `origin` along `up` onto the nearest point of `second_rail`.
fn second_rail_height(second: Option<&Selected>, origin: Vec3, up: Vec3, fallback: f64) -> f64 {
    let Some(s) = second else {
        return fallback;
    };
    let mut best_d2 = f64::INFINITY;
    let mut best_proj = fallback;
    for &p in &s.points {
        let d = sub(p, origin);
        let along = dot(d, up);
        if along <= 0.15 {
            continue;
        }
        let perp = sub(d, scale(up, along));
        let err = dot(perp, perp);
        if err < best_d2 {
            best_d2 = err;
            best_proj = along;
        }
    }
    if best_d2 < 9.0 {
        best_proj.clamp(0.3, 25.0)
    } else {
        fallback
    }
}

fn parse_added_stations(raw: &str) -> Vec<(f64, f64, f64, String)> {
    raw.split(';')
        .filter_map(|item| {
            let parts: Vec<&str> = item.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return None;
            }
            let pos = parts[0].parse::<f64>().ok()?;
            let w = parts[1].parse::<f64>().ok()?;
            let h = parts[2].parse::<f64>().ok()?;
            Some((pos, w, h, parts[3].to_owned()))
        })
        .collect()
}

pub fn profile_placer(e: &Event) -> Reply {
    let mode = e.text("pp_mode", "ring_set").to_owned();
    let kind = e.text("pp_shape", "comfort").to_owned();
    let (tw, th) = (
        e.number("pp_top_width", 4.0),
        e.number("pp_top_height", 2.0),
    );
    let (sw, sh) = (
        e.number("pp_side_width", 3.0),
        e.number("pp_side_height", 1.8),
    );
    let (bw, bh) = (
        e.number("pp_bottom_width", 2.5),
        e.number("pp_bottom_height", 1.5),
    );
    let five = e.number("pp_count", 3.0).round() as usize >= 5;
    let pos_deg = e.number("pp_position", 0.0);
    let tilt = e.number("pp_tilt", 0.0);
    let twist = e.number("pp_twist", 0.0);
    let roll = e.number("pp_roll", 0.0);
    let off_x = e.number("pp_offset_x", 0.0);
    let off_y = e.number("pp_offset_y", 0.0);
    let orient = e.text("pp_orient", "y_axis").to_owned();
    let mirror = e.flag("pp_mirror", false);
    let added_raw = e.text("pp_added_stations", "").to_owned();

    let cs = crate::curves(e);
    let primary_rail = cs.first().copied();
    let secondary_rail = cs.get(1).copied();
    let r = rail_radius(e, "pp");

    let mut out = Vec::new();
    let handles: Vec<serde_json::Value>;
    let summary: String;

    if mode == "free_place" {
        let extra = parse_added_stations(&added_raw);
        let active_rad = pos_deg.to_radians();
        let (orig, across, up, tangent) = station_frame(primary_rail, r, active_rad, &orient);
        let eff_h = second_rail_height(secondary_rail, orig, up, th);
        out.push(place_profile_on_frame(
            &kind,
            tw,
            eff_h,
            orig,
            across,
            up,
            tangent,
            tilt,
            twist,
            roll,
            [off_x, off_y, 0.0],
        ));
        if mirror && pos_deg.abs() > 0.5 && (pos_deg - 180.0).abs() > 0.5 {
            let m_rad = (-pos_deg).to_radians();
            let (m_orig, m_ac, m_up, m_tan) = station_frame(primary_rail, r, m_rad, &orient);
            let m_h = second_rail_height(secondary_rail, m_orig, m_up, th);
            out.push(place_profile_on_frame(
                &kind,
                tw,
                m_h,
                m_orig,
                m_ac,
                m_up,
                m_tan,
                -tilt,
                -twist,
                -roll,
                [-off_x, off_y, 0.0],
            ));
        }
        for (epos, ew, eh, eshape) in &extra {
            let er = epos.to_radians();
            let (eo, ea, eu, et) = station_frame(primary_rail, r, er, &orient);
            let final_h = second_rail_height(secondary_rail, eo, eu, *eh);
            out.push(place_profile_on_frame(
                eshape,
                *ew,
                final_h,
                eo,
                ea,
                eu,
                et,
                0.0,
                0.0,
                0.0,
                [0.0; 3],
            ));
        }
        let deg_scale = 180.0 / (PI * r.max(5.0));
        handles = vec![
            json!({
                "id": "pp_pos",
                "key": "pp_position",
                "label": "Position",
                "pos": orig,
                "axis": tangent,
                "value": pos_deg,
                "min": 0.0,
                "max": 360.0,
                "scale": deg_scale,
                "color": [235, 75, 75],
                "kind": "dot"
            }),
            json!({
                "id": "pp_width",
                "key": "pp_top_width",
                "label": "TopWidth",
                "pos": add(orig, add(scale(across, tw * 0.5), scale(up, eff_h * 0.5))),
                "axis": across,
                "value": tw,
                "min": 0.5,
                "max": 30.0,
                "scale": 2.0,
                "color": [255, 210, 70],
                "kind": "arrow"
            }),
            json!({
                "id": "pp_height",
                "key": "pp_top_height",
                "label": "TopHeight",
                "pos": add(orig, scale(up, eff_h)),
                "axis": up,
                "value": th,
                "min": 0.2,
                "max": 20.0,
                "scale": 1.0,
                "color": [255, 210, 70],
                "kind": "arrow"
            }),
            json!({
                "id": "pp_tilt",
                "key": "pp_tilt",
                "label": "Tilt",
                "pos": add(orig, add(scale(up, eff_h + 0.7), scale(tangent, 0.3))),
                "axis": tangent,
                "value": tilt,
                "min": -85.0,
                "max": 85.0,
                "scale": 18.0,
                "color": [240, 240, 245],
                "kind": "disc"
            }),
            json!({
                "id": "pp_twist",
                "key": "pp_twist",
                "label": "Twist",
                "pos": add(orig, add(scale(across, -tw * 0.65), scale(up, eff_h * 0.5))),
                "axis": across,
                "value": twist,
                "min": -85.0,
                "max": 85.0,
                "scale": 18.0,
                "color": [95, 224, 184],
                "kind": "disc"
            }),
            json!({
                "id": "pp_off_y",
                "key": "pp_offset_y",
                "label": "YOffset",
                "pos": add(orig, scale(up, off_y)),
                "axis": up,
                "value": off_y,
                "min": -10.0,
                "max": 10.0,
                "scale": 1.0,
                "color": [255, 220, 110],
                "kind": "dot"
            }),
        ];
        summary = format!(
            "{} profile(s) ({kind}) on {} mm rail",
            out.len(),
            fmt(2.0 * r)
        );
    } else {
        // Default "ring_set" mode: preserves standard 4 or 6 symmetric stations + direct VCH handles.
        let mut st = vec![
            (0.0, tw, th, "top_width", "top_height"),
            (PI / 2.0, sw, sh, "side_width", "side_height"),
            (PI, bw, bh, "bottom_width", "bottom_height"),
            (-PI / 2.0, sw, sh, "", ""),
        ];
        if five {
            let mid = |a: f64, b: f64| (a + b) / 2.0;
            st.push((PI / 4.0, mid(tw, sw), mid(th, sh), "", ""));
            st.push((-PI / 4.0, mid(tw, sw), mid(th, sh), "", ""));
        }
        let use_frame = primary_rail
            .and_then(|c| c.exact.as_ref())
            .is_some_and(|g| !matches!(g, Geo::Circle { .. }))
            || secondary_rail.is_some()
            || tilt.abs() > 1e-6
            || twist.abs() > 1e-6
            || roll.abs() > 1e-6
            || off_x.abs() > 1e-6
            || off_y.abs() > 1e-6;

        if !use_frame {
            let plain: Vec<(f64, f64, f64)> = st.iter().map(|&(a, w, h, _, _)| (a, w, h)).collect();
            out = rail_profiles(r, &kind, &plain);
        } else {
            for &(ang, w, h, _, _) in &st {
                let (orig, across, up, tangent) = station_frame(primary_rail, r, ang, &orient);
                let eff_h = second_rail_height(secondary_rail, orig, up, h);
                out.push(place_profile_on_frame(
                    &kind,
                    w,
                    eff_h,
                    orig,
                    across,
                    up,
                    tangent,
                    tilt,
                    twist,
                    roll,
                    [off_x, off_y, 0.0],
                ));
            }
        }
        handles = vec![
            json!({
                "id": "pp_tw", "key": "pp_top_width", "label": "TopWidth",
                "pos": [0.0, tw * 0.5, r + th * 0.5], "axis": [0.0, 1.0, 0.0],
                "value": tw, "min": 0.5, "max": 30.0, "scale": 2.0,
                "color": [255, 210, 70], "kind": "arrow"
            }),
            json!({
                "id": "pp_th", "key": "pp_top_height", "label": "TopHeight",
                "pos": [0.0, 0.0, r + th], "axis": [0.0, 0.0, 1.0],
                "value": th, "min": 0.2, "max": 20.0, "scale": 1.0,
                "color": [255, 210, 70], "kind": "arrow"
            }),
            json!({
                "id": "pp_sw", "key": "pp_side_width", "label": "SideWidth",
                "pos": [r + sh * 0.5, sw * 0.5, 0.0], "axis": [0.0, 1.0, 0.0],
                "value": sw, "min": 0.5, "max": 30.0, "scale": 2.0,
                "color": [95, 224, 184], "kind": "arrow"
            }),
            json!({
                "id": "pp_sh", "key": "pp_side_height", "label": "SideHeight",
                "pos": [r + sh, 0.0, 0.0], "axis": [1.0, 0.0, 0.0],
                "value": sh, "min": 0.2, "max": 20.0, "scale": 1.0,
                "color": [95, 224, 184], "kind": "arrow"
            }),
            json!({
                "id": "pp_bw", "key": "pp_bottom_width", "label": "BottomWidth",
                "pos": [0.0, bw * 0.5, -(r + bh * 0.5)], "axis": [0.0, 1.0, 0.0],
                "value": bw, "min": 0.5, "max": 30.0, "scale": 2.0,
                "color": [150, 200, 255], "kind": "arrow"
            }),
            json!({
                "id": "pp_bh", "key": "pp_bottom_height", "label": "BottomHeight",
                "pos": [0.0, 0.0, -(r + bh)], "axis": [0.0, 0.0, -1.0],
                "value": bh, "min": 0.2, "max": 20.0, "scale": 1.0,
                "color": [150, 200, 255], "kind": "arrow"
            }),
        ];
        summary = format!("{} profiles on a {} mm rail", out.len(), fmt(2.0 * r));
    }

    if matches!(e.input, Input::Enter) {
        return Reply::finish(out).say(format!("Profile Placer: {summary}"));
    }

    let mut preview = out;
    if primary_rail.is_none() {
        preview.push(rail_circle(r));
    }
    let state = json!({
        "pp_detected_rails": cs.len(),
        "pp_has_second_rail": secondary_rail.is_some(),
        "pp_rail_diameter": 2.0 * r,
        "builder_handles": handles,
    });
    Reply::ask(
        format!("Profile Placer: {summary}. Drag handles or adjust in builder, Enter to create"),
        state,
    )
    .want(Want::Objects)
    .preview(preview)
}

/// The default smooth outside rail: radial thickness from the finger `top`, `side`, and `bottom`.
pub fn outside_rail_points(r: f64, top: f64, side: f64, bottom: f64, n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            let c = t.cos();
            let th = if c >= 0.0 {
                side + (top - side) * c * c
            } else {
                side + (bottom - side) * c * c
            };
            rail_point(r + th, t).0
        })
        .collect()
}

/// Outside rail contour with selectable profile shape and Matrix `Lock` handle isolation.
pub fn outside_rail_shape_points(
    shape: &str,
    r: f64,
    top: f64,
    side: f64,
    bottom: f64,
    lock: bool,
    n: usize,
) -> Vec<Vec3> {
    if shape == "smooth" && lock {
        return outside_rail_points(r, top, side, bottom, n);
    }
    // When Lock is OFF, top/bottom gently skew side thickness (per Matrix manual p.140).
    let eff_side = if lock {
        side
    } else {
        side * 0.76 + (top + bottom) * 0.12
    };
    (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            let c = t.cos();
            let s = t.sin();
            let base_th = if c >= 0.0 {
                eff_side + (top - eff_side) * c * c
            } else {
                eff_side + (bottom - eff_side) * c * c
            };
            let th = match shape {
                "cathedral" => {
                    if c >= 0.0 {
                        let lift = (PI * c).sin().max(0.0) * (top - eff_side).max(0.0) * 0.35;
                        eff_side + (top - eff_side) * c.powf(1.4) + lift
                    } else {
                        base_th
                    }
                }
                "euro_shank" => {
                    if c < 0.0 {
                        // Flattened square corners around 4:30 and 7:30 o'clock
                        let lobe = (2.0 * (-c) * s.abs()).powf(1.2);
                        base_th + bottom * 0.55 * lobe
                    } else {
                        base_th
                    }
                }
                "square" => {
                    let p = (c.abs().powf(3.2) + s.abs().powf(3.2)).powf(-1.0 / 3.2);
                    let scaled_r = r * p + if c >= 0.0 { top * c * c } else { bottom * c * c } + eff_side * s * s;
                    return rail_point(scaled_r.max(r + 0.1), t).0;
                }
                "peaked" => {
                    if c >= 0.0 {
                        eff_side + (top - eff_side) * c.powf(3.0)
                    } else {
                        base_th
                    }
                }
                "oval" => {
                    if c >= 0.0 {
                        eff_side * 0.88 + (top - eff_side * 0.88) * c.abs()
                    } else {
                        eff_side * 0.88 + (bottom - eff_side * 0.88) * c.abs()
                    }
                }
                "bypass_taper" => {
                    let asym = 1.0 + 0.22 * s;
                    base_th * asym.max(0.4)
                }
                _ => base_th,
            };
            rail_point(r + th.max(0.1), t).0
        })
        .collect()
}

pub fn outside_rail(e: &Event) -> Reply {
    let shape = e.text("orr_shape", "smooth").to_owned();
    let t = e.number("orr_top", 3.0);
    let s = e.number("orr_side", 1.8);
    let b = e.number("orr_bottom", 1.5);
    let lock = e.flag("orr_lock", true);
    let r = rail_radius(e, "orr");
    let has_rail = e
        .selection
        .iter()
        .any(|sel| matches!(sel.exact, Some(Geo::Circle { .. })));

    let Some(rail_geo) = smooth(&outside_rail_shape_points(&shape, r, t, s, b, lock, 64), true)
    else {
        return Reply::ask("Outside Ring Rail: select the ring rail (or use the size), Enter", json!({}))
            .refuse("Outside Ring Rail: invalid rail");
    };

    let summary = format!("top {} / side {} / bottom {} mm ({shape})", fmt(t), fmt(s), fmt(b));
    if matches!(e.input, Input::Enter) {
        return Reply::finish(vec![rail_geo]).say(format!("Outside Ring Rail: {summary}"));
    }

    let mut preview = vec![rail_geo];
    if !has_rail {
        preview.push(rail_circle(r));
    }
    let eff_side = if lock {
        s
    } else {
        s * 0.76 + (t + b) * 0.12
    };
    let handles = json!([
        {
            "id": "orr_top", "key": "orr_top", "label": "TopThickness",
            "pos": [0.0, 0.0, r + t], "axis": [0.0, 0.0, 1.0],
            "value": t, "min": 0.2, "max": 20.0, "scale": 1.0,
            "color": [255, 210, 70], "kind": "arrow"
        },
        {
            "id": "orr_side_r", "key": "orr_side", "label": "SideThickness",
            "pos": [r + eff_side, 0.0, 0.0], "axis": [1.0, 0.0, 0.0],
            "value": s, "min": 0.2, "max": 20.0, "scale": 1.0,
            "color": [95, 224, 184], "kind": "arrow"
        },
        {
            "id": "orr_side_l", "key": "orr_side", "label": "SideThickness",
            "pos": [-(r + eff_side), 0.0, 0.0], "axis": [-1.0, 0.0, 0.0],
            "value": s, "min": 0.2, "max": 20.0, "scale": 1.0,
            "color": [95, 224, 184], "kind": "arrow"
        },
        {
            "id": "orr_bottom", "key": "orr_bottom", "label": "BottomThickness",
            "pos": [0.0, 0.0, -(r + b)], "axis": [0.0, 0.0, -1.0],
            "value": b, "min": 0.2, "max": 20.0, "scale": 1.0,
            "color": [150, 200, 255], "kind": "arrow"
        }
    ]);
    Reply::ask(
        format!("Outside Ring Rail: {summary}. Drag handles or adjust in builder, Enter to create"),
        json!({
            "orr_rail_diameter": 2.0 * r,
            "builder_handles": handles,
        }),
    )
    .want(Want::Objects)
    .preview(preview)
}
