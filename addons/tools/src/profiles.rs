// SPDX-License-Identifier: LGPL-2.1-or-later
//! Multi-purpose jewelry cross-section library, `BuilderProfilePlacer` (Ring Set & Free Place
//! modes with direct VCH handles), and `BuilderOutsideRingRail` (parametric outer ring shapes
//! with Top/Side/Bottom VCH arrows & Lock toggle).
use crate::{fmt, rail_circle, rail_point, rail_radius};
use lamynus_addon_abi::session::{
    Event, Geo, Input, Reply, Selected, Vec3, Want, add, cross, dot, norm, scale, sub, unit,
};
use lamynus_addon_geom::path::Path;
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

pub use lamynus_core::outside_rail::{OUTSIDE_RAIL_SHAPES, outside_rail_points, outside_rail_shape_points};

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
    if let Some(Geo::Circle {center,x,y,radius}) = rail_curve.and_then(|c|c.exact.as_ref()) {
        let (s,c)=t_rad.sin_cos();
        let radial=add(scale(*x,c),scale(*y,s));
        let tangent=sub(scale(*y,c),scale(*x,s));
        return (add(*center,scale(radial,*radius)),unit(cross(*x,*y)),radial,tangent);
    }
    if rail_curve.is_none() {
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

// Old pinned profiles have four fields. New pins also retain local transforms
// and orientation, so detaching a mirror does not move its section.
fn parse_added_stations(raw: &str) -> Vec<(f64, f64, f64, String, [f64; 6], Option<&str>)> {
    raw.split(';')
        .filter_map(|item| {
            let parts: Vec<&str> = item.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return None;
            }
            let pos = parts[0].parse::<f64>().ok()?;
            let w = parts[1].parse::<f64>().ok()?;
            let h = parts[2].parse::<f64>().ok()?;
            let mut transform = [0.; 6];
            if parts.len() > 4 {
                if parts.len() != 11 { return None; }
                for (v, field) in transform.iter_mut().zip(&parts[4..10]) {
                    *v = field.parse::<f64>().ok().filter(|n| n.is_finite())?;
                }
            }
            Some((pos, w, h, parts[3].to_owned(), transform, parts.get(10).copied()))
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
    let off_z = e.number("pp_offset_z", 0.0);
    let orient = e.text("pp_orient", "y_axis").to_owned();
    let mirror = e.flag("pp_mirror", false);
    let sign = if e.flag("pp_mirror_rotate", true) { -1. } else { 1. };
    let mut detached = None;
    let mut stations = Vec::new();
    let station = |pos: f64, w: f64, h: f64, shape: &str, tr: [f64; 6], orientation: &str| {
        json!({"pp_position":pos.rem_euclid(360.),"pp_top_width":w,"pp_top_height":h,
            "pp_shape":shape,"pp_tilt":tr[0],"pp_twist":tr[1],"pp_roll":tr[2],
            "pp_offset_x":tr[3],"pp_offset_y":tr[4],"pp_offset_z":tr[5],"pp_orient":orientation,
            "pp_size_system":e.text("pp_size_system","us"),"pp_ring_size":e.number("pp_ring_size",7.)})
    };
    let added_raw = e.text("pp_added_stations", "").to_owned();

    let cs = crate::curves(e);
    let primary_rail = cs.first().copied();
    let secondary_rail = cs.get(1).copied();
    let r = rail_radius(e, "pp");

    let mut out = Vec::new();
    let mut handles: Vec<serde_json::Value>;
    let summary: String;

    if mode == "free_place" {
        let extra = parse_added_stations(&added_raw);
        let active_rad = pos_deg.to_radians();
        stations.push(station(pos_deg,tw,th,&kind,[tilt,twist,roll,off_x,off_y,off_z],&orient));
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
            [off_x, off_y, off_z],
        ));
        if mirror && pos_deg.to_radians().sin().abs() > 1e-9 {
            let m_pos = (-pos_deg).rem_euclid(360.);
            let m_rad = m_pos.to_radians();
            stations.push(station(m_pos,tw,th,&kind,[sign*tilt,sign*twist,sign*roll,sign*off_x,off_y,off_z],&orient));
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
                sign * tilt,
                sign * twist,
                sign * roll,
                [sign * off_x, off_y, off_z],
            ));
            detached = Some(format!("{m_pos},{tw},{th},{kind},{},{},{},{},{off_y},{off_z},{orient}",
                sign * tilt, sign * twist, sign * roll, sign * off_x));
        }
        for (epos, ew, eh, eshape, tr, saved_orient) in &extra {
            stations.push(station(*epos,*ew,*eh,eshape,*tr,saved_orient.unwrap_or(&orient)));
            let er = epos.to_radians();
            let (eo, ea, eu, et) = station_frame(primary_rail, r, er, saved_orient.unwrap_or(&orient));
            let final_h = second_rail_height(secondary_rail, eo, eu, *eh);
            out.push(place_profile_on_frame(
                eshape,
                *ew,
                final_h,
                eo,
                ea,
                eu,
                et,
                tr[0], tr[1], tr[2], [tr[3], tr[4], tr[5]],
            ));
        }
        let deg_scale = 180.0 / (PI * r.max(5.0));
        let base = add(orig, add(scale(tangent, off_z), add(scale(across, off_x), scale(up, off_y))));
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
                "pos": add(base, add(scale(across, tw * 0.5), scale(up, eff_h * 0.5))),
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
                "pos": add(base, scale(up, eff_h)),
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
                "pos": add(base, add(scale(up, eff_h + 0.7), scale(tangent, 0.3))),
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
                "pos": add(base, add(scale(across, -tw * 0.65), scale(up, eff_h * 0.5))),
                "axis": across,
                "value": twist,
                "min": -85.0,
                "max": 85.0,
                "scale": 18.0,
                "color": [240, 240, 245],
                "kind": "disc"
            }),
            json!({
                "id":"pp_roll", "key":"pp_roll", "label":"Roll",
                "pos":add(base, scale(up, -1.5)), "axis":across,
                "value":roll, "min":-85., "max":85., "scale":18.,
                "color":[240,240,245], "kind":"disc"
            }),
            json!({
                "id":"pp_off_x", "key":"pp_offset_x", "label":"XOffset",
                "pos":add(base, scale(across, -tw * 0.5 - 1.)), "axis":across,
                "value":off_x, "min":-10., "max":10., "scale":1.,
                "color":[255,220,110], "kind":"arrow"
            }),
            json!({
                "id":"pp_off_z", "key":"pp_offset_z", "label":"ZOffset",
                "pos":add(base, scale(tangent, 2.)), "axis":tangent,
                "value":off_z, "min":-10., "max":10., "scale":1.,
                "color":[255,220,110], "kind":"arrow"
            }),
            json!({
                "id": "pp_off_y",
                "key": "pp_offset_y",
                "label": "YOffset",
                "pos": add(base, scale(across, tw * 0.5 + 1.)),
                "axis": up,
                "value": off_y,
                "min": -10.0,
                "max": 10.0,
                "scale": 1.0,
                "color": [255, 220, 110],
                "kind": "arrow"
            }),
        ];
        if secondary_rail.is_some() {
            handles.retain(|h| h["key"] != "pp_top_height");
        }
        if detached.is_some() {
            let (other, _, _, axis) = station_frame(primary_rail, r, (-pos_deg).to_radians(), &orient);
            handles.push(json!({
                "id":"pp_mirror_pos", "key":"pp_position", "label":"Position",
                "pos":other, "axis":axis, "value":pos_deg, "min":0., "max":360.,
                "scale":-deg_scale, "color":[235,75,75], "kind":"dot"
            }));
        }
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
        // Use one placed frame for both sections and their drag handles.
        for &(ang, w, h, _, _) in &st {
            stations.push(station(ang.to_degrees(),w,h,&kind,[tilt,twist,roll,off_x,off_y,off_z],&orient));
            let (orig, across, up, tangent) = station_frame(primary_rail, r, ang, &orient);
            let height = second_rail_height(secondary_rail, orig, up, h);
            out.push(place_profile_on_frame(
                &kind, w, height, orig, across, up, tangent, tilt, twist, roll, [off_x, off_y, off_z],
            ));
        }
        handles = Vec::new();
        for (i, (prefix, name, label, color)) in [
            ("t", "top", "Top", [255, 210, 70]),
            ("s", "side", "Side", [95, 224, 184]),
            ("b", "bottom", "Bottom", [150, 200, 255]),
        ].into_iter().enumerate() {
            let (angle, w, h, _, _) = st[i];
            let (origin, across, up, tangent) = station_frame(primary_rail, r, angle, &orient);
            let height = second_rail_height(secondary_rail, origin, up, h);
            let base = add(add(origin, scale(tangent, off_z)), add(scale(across, off_x), scale(up, off_y)));
            handles.push(json!({
                "id": format!("pp_{prefix}w"), "key": format!("pp_{name}_width"), "label": format!("{label}Width"),
                "pos": add(base, add(scale(across,w*0.5), scale(up,height*0.5))), "axis": across,
                "value": w, "min": 0.5, "max": 30.0, "scale": 2.0, "color": color, "kind": "arrow"
            }));
            if secondary_rail.is_none() {
                handles.push(json!({
                    "id": format!("pp_{prefix}h"), "key": format!("pp_{name}_height"), "label": format!("{label}Height"),
                    "pos": add(base, scale(up,h)), "axis": up, "value": h, "min": 0.2,
                    "max": 20.0, "scale": 1.0, "color": color, "kind": "arrow"
                }));
            }
        }
        summary = format!("{} profiles on a {} mm rail", out.len(), fmt(2.0 * r));
    }

    if matches!(e.input, Input::Enter) {
        let mut reply = Reply::finish(out).say(format!("Profile Placer: {summary}"));
        reply.state = json!({"pp_stations":stations, "pp_linked_pair":detached.is_some()});
        return reply;
    }

    let mut preview = out;
    if primary_rail.is_none() {
        preview.push(rail_circle(r));
    }
    let state = json!({
        "pp_detected_rails": cs.len(),
        "pp_has_second_rail": secondary_rail.is_some(),
        "pp_rail_diameter": 2.0 * r,
        "ring_diameter": primary_rail.is_some().then_some(2.0 * r),
        "pp_detached": detached,
        "pp_pin": format!("{pos_deg},{tw},{th},{kind},{tilt},{twist},{roll},{off_x},{off_y},{off_z},{orient}"),
        "builder_handles": handles,
    });
    Reply::ask(
        format!("Profile Placer: {summary}. Drag handles or adjust in builder, Enter to create"),
        state,
    )
    .want(Want::Objects)
    .preview(preview)
}

pub fn outside_rail(e: &Event) -> Reply {
    let shape = e.text("orr_shape", "smooth").to_owned();
    let t = e.number("orr_top", 3.0);
    let s = e.number("orr_side", 1.8);
    let b = e.number("orr_bottom", 1.5);
    let lock = e.flag("orr_lock", true);
    let selected = e.selection.iter().find(|sel| matches!(sel.exact, Some(Geo::Circle { .. })));
    let limits = lamynus_core::budget::Limits::default();
    let build = || -> lamynus_core::Result<_> {
        use lamynus_core::{geometry::Curve, outside_rail::Outside, ring_rail_shape::RailShape};
        let source = if let Some(value) = e.settings.get("_lamynus_outside_source") {
            serde_json::from_value::<Curve>(value.clone()).map_err(|_| lamynus_core::Error::Invalid("outside source"))?
        } else if let Some(Geo::Circle {center,x,y,radius})=selected.and_then(|v|v.exact.as_ref()) {
            Curve::Circle {center:*center,x:*x,y:*y,radius:*radius,domain:[0.,TAU],angle_domain:None}
        } else {
            let diameter=lamynus_core::ring_size::rail_diameter_mm(e.text("orr_size_system","us"),e.number("orr_ring_size",7.))?;
            lamynus_core::ring_size::front_rail([0.;3],diameter)?
        };
        source.validate(&limits)?;
        let custom=e.settings.get("_lamynus_outside_profile")
            .map(|v|RailShape::from_json(&v.to_string(),&limits)).transpose()?;
        let profile=Outside {shape:&shape,top:t,side:s,bottom:b,lock,custom:custom.as_ref()};
        let r=match source {Curve::Circle {radius,..}=>radius,_=>lamynus_core::curve_ops::arc_length(&source,&limits)?/TAU};
        Ok((profile.build(&source,&limits)?,r))
    };
    let (contour,r)=match build() {
        Ok(result)=>result,
        Err(err)=>return Reply::ask("Outside Ring Rail: select a valid rail",json!({})).refuse(err.to_string()),
    };
    let has_rail = selected.is_some() || e.settings.contains_key("_lamynus_outside_source");
    let n = contour.curve;
    let rail_geo = Geo::Nurbs {degree:n.degree, points:n.poles, weights:n.weights, knots:n.knots};

    let summary = format!("top {} / side {} / bottom {} mm ({shape})", fmt(t), fmt(s), fmt(b));
    if matches!(e.input, Input::Enter) {
        return Reply::finish(vec![rail_geo]).say(format!("Outside Ring Rail: {summary}"));
    }

    let mut preview = vec![rail_geo];
    if !has_rail {
        preview.push(rail_circle(r));
    }
    let mut handles = json!([
        {"id":"orr_top","key":"orr_top","label":"TopThickness","value":t,"color":[255,210,70]},
        {"id":"orr_side_r","key":"orr_side","label":"SideThickness","value":s,"color":[95,224,184]},
        {"id":"orr_bottom","key":"orr_bottom","label":"BottomThickness","value":b,"color":[150,200,255]},
        {"id":"orr_side_l","key":"orr_side","label":"SideThickness","value":s,"color":[95,224,184]}
    ]);
    for (i,(pos,axis)) in contour.handles.into_iter().enumerate(){
        let handle=&mut handles[i];
        handle["pos"]=json!(pos);
        handle["axis"]=json!(axis);
        handle["min"]=json!(0.2);
        handle["max"]=json!(20.);
        handle["kind"]=json!("arrow");
        handle["scale"]=json!(if i%2==1 && !lock {1./0.76} else {1.});
    }
    Reply::ask(
        format!("Outside Ring Rail: {summary}. Drag handles or adjust in builder, Enter to create"),
        json!({
            "orr_rail_diameter": 2.0 * r,
            "ring_diameter": has_rail.then_some(2.0 * r),
            "builder_handles": handles,
        }),
    )
    .want(Want::Objects)
    .preview(preview)
}
