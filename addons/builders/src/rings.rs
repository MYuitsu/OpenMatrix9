// SPDX-License-Identifier: LGPL-2.1-or-later
//! Ring-family builders: Eternity Band, Signet, SubD Signet, SubD Ring, Raised Band, Award Ring Top.
use super::{gallery,
    AXIS, HandleSpec, band, built_with, curves, inner_diameter, on_rail, profile, ring_radius,
    selected_ring_rail, smoothstep, stone,
};
use lamynus_addon_abi::session::{Event, Geo, Input, Reply, Selected, Vec3, add, cross, fmt, scale};
use lamynus_addon_geom::csg::{self, Op};
use lamynus_addon_geom::gems::{Cut, Gem, PlacedGem};
use lamynus_addon_geom::mesh::{self, Frame, Mesh};
use lamynus_addon_geom::path::Path;
use lamynus_addon_geom::shapes;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const YELLOW: [u8; 3] = [248, 210, 78];
const ORANGE: [u8; 3] = [250, 148, 65];
const RED: [u8; 3] = [242, 84, 76];
const GREEN: [u8; 3] = [80, 210, 120];
const BLUE: [u8; 3] = [97, 166, 255];
const VIOLET: [u8; 3] = [196, 127, 245];
const WHITE: [u8; 3] = [240, 240, 240];

// ---- Eternity band ---------------------------------------------------------------------------

/// Structured gem specification list for eternity bands: supports `"1.5"`, `"1.5, 1.2"`,
/// or per-stone shape prefixes such as `"round:2.0,princess:2.5"`.
pub fn gem_spec_list(text: &str, default_cut: Cut) -> Vec<(Cut, f64)> {
    let mut out = Vec::new();
    for raw in text.split([',', ';']) {
        let tok = raw.trim();
        if tok.is_empty() {
            continue;
        }
        if let Some((shape, size_s)) = tok.split_once(':') {
            if let Ok(d) = size_s.trim().parse::<f64>()
                && d > 0.1
            {
                let cut = Cut::from_key(shape.trim()).unwrap_or(default_cut);
                out.push((cut, d));
            }
        } else {
            for sub in tok.split_whitespace() {
                if let Ok(d) = sub.parse::<f64>()
                    && d > 0.1
                {
                    out.push((default_cut, d));
                }
            }
        }
    }
    if out.is_empty() {
        vec![(default_cut, 1.5)]
    } else {
        out
    }
}

/// Sizes of the stones of an eternity band: "1.5" or an alternating list "1.5, 1.2".
pub fn size_list(text: &str) -> Vec<f64> {
    gem_spec_list(text, Cut::Round)
        .into_iter()
        .map(|(_, d)| d)
        .collect()
}

/// Stone angles and sizes around a circle of radius `rg`, `gap` apart (sizes alternate).
pub fn around_circle(rg: f64, sizes: &[f64], gap: f64) -> Vec<(f64, f64)> {
    let per = TAU * rg;
    let pitch: f64 = sizes.iter().map(|d| d + gap).sum::<f64>() / sizes.len() as f64;
    let mut n = (per / pitch).floor() as usize;
    n -= n % sizes.len();
    if n == 0 {
        return Vec::new();
    }
    let total: f64 = (0..n).map(|k| sizes[k % sizes.len()] + gap).sum();
    let k = per / total;
    let mut s = 0.0;
    (0..n)
        .map(|i| {
            let d = sizes[i % sizes.len()];
            let a = (s + (d + gap) * k / 2.0) / rg;
            s += (d + gap) * k;
            (a, d)
        })
        .collect()
}

fn channel_section(
    width: f64,
    thickness: f64,
    ch: f64,
    floor: f64,
    edge_profile: &str,
) -> Vec<[f64; 2]> {
    let hw = width / 2.0;
    let fl = floor.clamp(0.2, (thickness - 0.1).max(0.2));
    match edge_profile {
        "comfort" => {
            let inset = (hw - ch).min(0.45) * 0.45;
            vec![
                [hw - inset, 0.0],
                [hw, thickness * 0.35],
                [hw, thickness * 0.85],
                [hw - inset * 0.5, thickness],
                [ch, thickness],
                [ch, fl],
                [-ch, fl],
                [-ch, thickness],
                [-(hw - inset * 0.5), thickness],
                [-hw, thickness * 0.85],
                [-hw, thickness * 0.35],
                [-(hw - inset), 0.0],
            ]
        }
        "d" => {
            let inset = (hw - ch).min(0.45) * 0.5;
            vec![
                [hw, 0.0],
                [hw, thickness * 0.65],
                [hw - inset, thickness],
                [ch, thickness],
                [ch, fl],
                [-ch, fl],
                [-ch, thickness],
                [-(hw - inset), thickness],
                [-hw, thickness * 0.65],
                [-hw, 0.0],
            ]
        }
        "bevel" => {
            let bev = (hw - ch).min(0.45) * 0.6;
            vec![
                [hw - bev * 0.4, 0.0],
                [hw, bev * 0.4],
                [hw, thickness - bev * 0.6],
                [hw - bev * 0.6, thickness],
                [ch, thickness],
                [ch, fl],
                [-ch, fl],
                [-ch, thickness],
                [-(hw - bev * 0.6), thickness],
                [-hw, thickness - bev * 0.6],
                [-hw, bev * 0.4],
                [-(hw - bev * 0.4), 0.0],
            ]
        }
        _ => vec![
            [hw, 0.0],
            [hw, thickness],
            [ch, thickness],
            [ch, fl],
            [-ch, fl],
            [-ch, thickness],
            [-hw, thickness],
            [-hw, 0.0],
        ],
    }
}

pub(super) fn eternity(e: &Event) -> Reply {
    let r = selected_ring_rail(e).unwrap_or_else(|| ring_radius(e, "et"));
    let width = e.number("et_width", 3.0).max(1.0);
    let culet = e.number("et_culet_to_finger", 0.3).max(0.0);
    let gap = e.number("et_spacing", 0.1).max(0.0);
    let cover = e.number("et_channel", 85.0).clamp(40.0, 120.0) / 100.0;
    let channel_depth = e.number("et_channel_depth", 0.35).max(0.1);
    let extra_height = e.number("et_extra_height", 0.35).max(0.0);
    let edge_profile = e.text("et_edge_profile", "flat").to_owned();
    let cut = Cut::from_key(e.text("et_cut", "round")).unwrap_or(Cut::Round);
    let gem_specs = gem_spec_list(e.text("et_sizes", "1.5"), cut);
    let sizes: Vec<f64> = gem_specs.iter().map(|(_, d)| *d).collect();
    let mat = e.text("et_material", "diamond").to_owned();
    let draw_band = e.flag("et_band", true);
    built_with(
        e,
        "Eternity Band",
        "adjust the band in the builder, Enter to create",
        || {
            let (big_cut, big) = gem_specs
                .iter()
                .copied()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap_or((cut, 1.5));
            let probe = Gem::new(big_cut, big, big * big_cut.default_ratio());
            let (top_z, culet_z) = probe.top_bottom();
            let rg = r + culet - culet_z;
            let wall_top = (rg - r) + top_z * 0.2 + extra_height;
            let floor = (rg - r - (-culet_z) * 0.35 + channel_depth * 0.5).max(0.25);
            let mut out = Vec::new();
            let mut cutters = Vec::new();
            let stones = around_circle(rg, &sizes, gap);
            for (idx, (a, d)) in stones.iter().enumerate() {
                let stone_cut = gem_specs[idx % gem_specs.len()].0;
                let g = Gem::new(stone_cut, *d, *d * stone_cut.default_ratio());
                let (c, n) = on_rail(rg, *a);
                let f = Frame::new(c, n, AXIS);
                let f = Frame::new(f.origin, f.z, cross(f.z, AXIS));
                let spec = super::admin_gem::spec(stone_cut, *d, *d * stone_cut.default_ratio())?;
                out.push(super::admin_gem::gem_geo(stone_cut, &spec, &f, &mat, "eternity_band")?);
                cutters.push(gem_cutter::cutter_for(
                    &PlacedGem {
                        id: String::new(),
                        gem: g,
                        frame: f,
                        material: mat.clone(),
                    },
                    &gem_cutter::Params::default(),
                ));
            }
            let wmax = gem_specs
                .iter()
                .map(|(c, d)| d * c.default_ratio().max(1.0))
                .fold(0.0, f64::max);
            let ch = (wmax * cover / 2.0).min(width / 2.0 - 0.15).max(0.1);
            if draw_band {
                let sec = channel_section(width, wall_top, ch, floor, &edge_profile);
                if let Some(b) = band(r, 128, &|_| sec.clone()) {
                    let display = b.geo("Eternity band", None, None);
                    let geometry = if matches!(e.input, Input::Enter) {
                        super::body::revolve_band(r, &sec, AXIS, display).ok_or("Invalid Eternity band section")?
                    } else { display };
                    out.insert(0, geometry);
                }
            }
            let n = cutters.len();
            out.extend(cutters);

            let top_p = [0.0, 0.0, r + wall_top];
            let tangent0 = [1.0, 0.0, 0.0];
            let handles = vec![
                HandleSpec {
                    id: "et_width".into(),
                    key: "et_width".into(),
                    label: "Ring Width".into(),
                    pos: [0.0, width / 2.0, r + wall_top * 0.5],
                    axis: [0.0, 2.0, 0.0],
                    value: width,
                    min: 1.0,
                    max: 20.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "et_channel".into(),
                    key: "et_channel".into(),
                    label: "Channel Width %".into(),
                    pos: [0.0, ch, r + wall_top],
                    axis: [0.0, 0.02 * wmax.max(0.5), 0.0],
                    value: cover * 100.0,
                    min: 50.0,
                    max: 120.0,
                    scale: 1.0,
                    color: VIOLET,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "et_channel_depth".into(),
                    key: "et_channel_depth".into(),
                    label: "Channel Depth".into(),
                    pos: [0.0, 0.0, r + floor],
                    axis: [0.0, 0.0, 1.0],
                    value: channel_depth,
                    min: 0.1,
                    max: 5.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "et_extra_height".into(),
                    key: "et_extra_height".into(),
                    label: "Extra Height".into(),
                    pos: top_p,
                    axis: [0.0, 0.0, 1.0],
                    value: extra_height,
                    min: 0.0,
                    max: 5.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "et_culet_to_finger".into(),
                    key: "et_culet_to_finger".into(),
                    label: "Culet to Finger".into(),
                    pos: [0.0, 0.0, r + culet],
                    axis: [0.0, 0.0, 1.0],
                    value: culet,
                    min: 0.0,
                    max: 5.0,
                    scale: 1.0,
                    color: BLUE,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "et_spacing".into(),
                    key: "et_spacing".into(),
                    label: "Gem Spacing".into(),
                    pos: [rg * 0.08, 0.0, rg],
                    axis: tangent0,
                    value: gap,
                    min: 0.0,
                    max: 3.0,
                    scale: 1.0,
                    color: BLUE,
                    kind: "arrow",
                },
            ];
            Ok(super::BuiltReply {
                create: out,
                preview_extra: Vec::new(),
                summary: format!(
                    "{n} stones {} on a {} mm ring",
                    sizes.iter().map(|d| fmt(*d)).collect::<Vec<_>>().join("/"),
                    fmt(2.0 * r)
                ),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

// ---- Signet, SubD signet, raised band, SubD ring ---------------------------------------------

fn top_pad_half_width(shape: &str, u: f64, half_len: f64, half_w: f64) -> f64 {
    let s = (u / half_len.max(1e-6)).clamp(-1.0, 1.0);
    let a = s.abs();
    let f = match shape {
        "round" | "oval" => (1.0 - s * s).max(0.0).sqrt(),
        "cushion" => (1.0 - a.powf(3.2)).max(0.0).powf(1.0 / 3.2),
        "octagonal" => {
            if a < 0.65 {
                1.0
            } else {
                (1.0 - (a - 0.65) / 0.35 * 0.35).max(0.65)
            }
        }
        "shield" => {
            let taper = 0.85 + 0.15 * s;
            (1.0 - a.powf(2.6)).max(0.0).powf(0.4) * taper
        }
        "square" => 1.0,
        _ => (1.0 - s * s).max(0.0).sqrt(),
    };
    half_w * f.max(0.15)
}

/// A signet band: thickness and width grow from the bottom to the top; the top is flattened
/// at height `flat` above the finger's top; `round` gives an oval section.
pub fn signet_band(
    r: f64,
    bottom_w: f64,
    top_w: f64,
    bottom_t: f64,
    top_t: f64,
    flat: f64,
    round: bool,
) -> Option<Mesh> {
    let z_flat = r + flat;
    band(r, 160, &|t| {
        let f = smoothstep((1.0 + t.cos()) / 2.0).powf(1.5);
        let w = bottom_w + (top_w - bottom_w) * f;
        let h = bottom_t + (top_t - bottom_t) * f;
        let sec = profile(if round { "comfort" } else { "flat" }, w, h);
        let c = t.cos();
        sec.iter()
            .map(|q| {
                let z = (r + q[1]) * c;
                if c > 0.05 && z > z_flat {
                    [q[0], (z_flat / c - r).max(0.05)]
                } else {
                    *q
                }
            })
            .collect()
    })
}

fn resample_closed_profile(pts: &[[f64; 2]], count: usize) -> Vec<[f64; 2]> {
    if pts.is_empty() || count == 0 {
        return Vec::new();
    }
    if pts.len() == 1 {
        return vec![pts[0]; count];
    }
    let n = pts.len();
    let mut cum = Vec::with_capacity(n + 1);
    cum.push(0.0);
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let seg = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        cum.push(cum[i] + seg);
    }
    let total = *cum.last().unwrap_or(&0.0);
    if total <= 1e-12 {
        return vec![pts[0]; count];
    }
    let mut out = Vec::with_capacity(count);
    let mut seg = 0usize;
    for k in 0..count {
        let target = total * k as f64 / count as f64;
        while seg + 1 < n && cum[seg + 1] < target {
            seg += 1;
        }
        let len = (cum[seg + 1] - cum[seg]).max(1e-12);
        let u = ((target - cum[seg]) / len).clamp(0.0, 1.0);
        let a = pts[seg];
        let b = pts[(seg + 1) % n];
        out.push([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]);
    }
    out
}

pub(super) fn signet(e: &Event) -> Reply {
    let r = selected_ring_rail(e).unwrap_or_else(|| ring_radius(e, "sg"));
    let mode = e.text("sg_mode", "cross_section").to_owned();
    let top_profile = e.text("sg_top_profile", "oval").to_owned();
    let edge_profile = e.text("sg_edge_profile", "comfort").to_owned();
    let middle_profile = e.text("sg_middle_profile", "d").to_owned();
    let top_len = e.number("sg_top_length", 14.0).max(2.0);
    let top_w = e.number("sg_top_width", 12.0).max(1.0);
    let top_t = e.number("sg_top_thickness", e.number("sg_top_height", 4.0)).max(0.5);
    let shank_t = e.number("sg_shank_thickness", 2.2).max(0.5);
    let mid_w_param = e.number("sg_middle_width", 6.0).max(1.0);
    let bot_w = e.number("sg_bottom_width", 3.0).max(1.0);
    let bot_t = e.number("sg_bottom_thickness", 1.6).max(0.5);
    let cut_bottom = e.flag("sg_cut_bottom", true);
    let bot_w_scale = e.number("sg_bottom_width_scale", 100.0).clamp(40.0, 200.0) / 100.0;
    let bot_l_scale = e.number("sg_bottom_length_scale", 100.0).clamp(40.0, 200.0) / 100.0;
    let cut_angle = e.number("sg_bottom_cut_angle", 45.0).clamp(10.0, 85.0);

    built_with(
        e,
        "Signet",
        "adjust the signet in the builder, Enter to create",
        || {
            let half_len = (top_len / 2.0).min(r * 1.15);
            let top_ang = (half_len / (r + top_t)).clamp(0.08, 1.1);
            let z_flat = r + top_t;
            let cut_rad = cut_angle.to_radians();
            let m = band(r, 160, &|t| {
                let a = t.rem_euclid(TAU);
                let d = a.min(TAU - a);
                // 0 = top (+Z), PI/2 = 3/9 o'clock, PI = bottom (-Z).
                let (w, h, blend) = if d <= top_ang {
                    let u = (r + top_t) * t.sin();
                    let w_pad = top_pad_half_width(&top_profile, u, half_len, top_w / 2.0) * 2.0;
                    (w_pad, top_t, 0.0)
                } else if d <= FRAC_PI_2 {
                    let f = smoothstep((d - top_ang) / (FRAC_PI_2 - top_ang).max(1e-6));
                    let edge_u = (r + top_t) * top_ang.sin() * t.sin().signum();
                    let w_edge = top_pad_half_width(&top_profile, edge_u, half_len, top_w / 2.0) * 2.0;
                    let w_mid = if mode == "two_shape" {
                        mid_w_param
                    } else {
                        (bot_w * 0.55 + w_edge * 0.45).max(bot_w)
                    };
                    let w = w_edge + (w_mid - w_edge) * f;
                    let h = top_t + (shank_t - top_t) * f;
                    (w, h, f)
                } else {
                    let f = smoothstep((d - FRAC_PI_2) / FRAC_PI_2);
                    let w_mid = if mode == "two_shape" {
                        mid_w_param
                    } else {
                        (bot_w * 0.55 + top_w * 0.35).max(bot_w)
                    };
                    let mut w_end = bot_w;
                    let mut h_end = bot_t;
                    if cut_bottom {
                        let cut_zone = smoothstep(((d - (PI - cut_rad)) / cut_rad.max(0.1)).clamp(0.0, 1.0));
                        w_end *= 1.0 + (bot_w_scale - 1.0) * cut_zone;
                        h_end *= 1.0 + (bot_l_scale - 1.0) * 0.35 * cut_zone;
                    }
                    let w = w_mid + (w_end - w_mid) * f;
                    let h = shank_t + (h_end - shank_t) * f;
                    (w, h, 1.0)
                };
                let sec = if mode == "two_shape" {
                    let a = resample_closed_profile(&profile(&middle_profile, w.max(0.6), h.max(0.4)), 32);
                    let b_pts = resample_closed_profile(&profile(&edge_profile, w.max(0.6), h.max(0.4)), 32);
                    a.into_iter()
                        .zip(b_pts)
                        .map(|(p, q)| [p[0] + (q[0] - p[0]) * blend, p[1] + (q[1] - p[1]) * blend])
                        .collect()
                } else {
                    profile(&edge_profile, w.max(0.6), h.max(0.4))
                };
                let c = t.cos();
                sec.iter()
                    .map(|q| {
                        let z = (r + q[1]) * c;
                        if c > 0.05 && z > z_flat {
                            [q[0], (z_flat / c - r).max(0.05)]
                        } else {
                            *q
                        }
                    })
                    .collect()
            })
            .ok_or("signet")?;
            let b = m.bbox();

            let mut handles = vec![
                HandleSpec {
                    id: "sg_top_length".into(),
                    key: "sg_top_length".into(),
                    label: "Top Length".into(),
                    pos: [half_len, 0.0, z_flat],
                    axis: [2.0, 0.0, 0.0],
                    value: top_len,
                    min: 2.0,
                    max: 35.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sg_top_width".into(),
                    key: "sg_top_width".into(),
                    label: "Top Width".into(),
                    pos: [0.0, top_w / 2.0, z_flat],
                    axis: [0.0, 2.0, 0.0],
                    value: top_w,
                    min: 1.0,
                    max: 30.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sg_top_thickness".into(),
                    key: "sg_top_thickness".into(),
                    label: "Top Thickness".into(),
                    pos: [0.0, 0.0, z_flat],
                    axis: [0.0, 0.0, 1.0],
                    value: top_t,
                    min: 0.5,
                    max: 20.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sg_shank_thickness".into(),
                    key: "sg_shank_thickness".into(),
                    label: "Shank Thickness".into(),
                    pos: [r + shank_t, 0.0, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    value: shank_t,
                    min: 0.5,
                    max: 12.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sg_bottom_width".into(),
                    key: "sg_bottom_width".into(),
                    label: "Bottom Width".into(),
                    pos: [0.0, bot_w / 2.0, -(r + bot_t)],
                    axis: [0.0, 2.0, 0.0],
                    value: bot_w,
                    min: 1.0,
                    max: 20.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sg_bottom_thickness".into(),
                    key: "sg_bottom_thickness".into(),
                    label: "Bottom Thickness".into(),
                    pos: [0.0, 0.0, -(r + bot_t)],
                    axis: [0.0, 0.0, -1.0],
                    value: bot_t,
                    min: 0.5,
                    max: 10.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
            ];
            if mode == "two_shape" {
                handles.push(HandleSpec {
                    id: "sg_middle_width".into(),
                    key: "sg_middle_width".into(),
                    label: "Middle Width".into(),
                    pos: [r + shank_t, mid_w_param / 2.0, 0.0],
                    axis: [0.0, 2.0, 0.0],
                    value: mid_w_param,
                    min: 1.0,
                    max: 25.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                });
            }
            if cut_bottom {
                handles.extend([
                    HandleSpec {
                        id: "sg_bottom_width_scale".into(),
                        key: "sg_bottom_width_scale".into(),
                        label: "Bottom Width Scale %".into(),
                        pos: [0.0, -bot_w * bot_w_scale / 2.0, -(r + bot_t * 0.5)],
                        axis: [0.0, -0.05, 0.0],
                        value: bot_w_scale * 100.0,
                        min: 40.0,
                        max: 200.0,
                        scale: 1.0,
                        color: ORANGE,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "sg_bottom_length_scale".into(),
                        key: "sg_bottom_length_scale".into(),
                        label: "Bottom Length Scale %".into(),
                        pos: [0.0, 0.0, -(r + bot_t * (1.0 + (bot_l_scale - 1.0) * 0.35))],
                        axis: [0.0, 0.0, -0.05],
                        value: bot_l_scale * 100.0,
                        min: 40.0,
                        max: 200.0,
                        scale: 1.0,
                        color: ORANGE,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "sg_bottom_cut_angle".into(),
                        key: "sg_bottom_cut_angle".into(),
                        label: "Bottom Cut Angle".into(),
                        pos: [(r + bot_t) * cut_rad.sin(), 0.0, -(r + bot_t) * cut_rad.cos()],
                        axis: [cut_rad.cos(), 0.0, cut_rad.sin()],
                        value: cut_angle,
                        min: 10.0,
                        max: 85.0,
                        scale: 4.0,
                        color: WHITE,
                        kind: "arrow",
                    },
                ]);
            }

            Ok(super::BuiltReply {
                create: vec![m.geo("Signet", None, None)],
                preview_extra: Vec::new(),
                summary: format!(
                    "{} mm ring, top {} × {} mm",
                    fmt(2.0 * r),
                    fmt(b[1][0] - b[0][0]),
                    fmt(b[1][1] - b[0][1])
                ),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

pub(super) fn clayoo_signet(e: &Event) -> Reply {
    let r = selected_ring_rail(e).unwrap_or_else(|| ring_radius(e, "sds"));
    let seal_w = e.number("sds_seal_width", e.number("sds_top_width", 14.0)).max(2.0);
    let seal_d = e.number("sds_seal_depth", 14.0).max(2.0);
    let corner_w = e.number("sds_corner_width", 3.5).max(0.0001);
    let corner_d = e.number("sds_corner_depth", 3.5).max(0.0001);
    let top_w = e.number("sds_top_width", 15.0).max(2.0);
    let top_t = e.number("sds_top_thickness", e.number("sds_top_height", 5.0)).max(0.1);
    let sh_w = e.number("sds_shoulder_width", 11.0).max(1.0);
    let sh_t = e.number("sds_shoulder_thickness", 3.6).max(0.4);
    let mid_w = e.number("sds_middle_width", 4.5).max(1.0);
    let mid_t = e.number("sds_middle_thickness", 2.2).max(0.4);
    let bot_w = e.number("sds_bottom_width", 3.0).max(1.0);
    let bot_t = e.number("sds_bottom_thickness", 1.8).max(0.4);

    built_with(
        e,
        "SubD Signet",
        "adjust the SubD signet in the builder, Enter to create",
        || {
            let half_seal_x = (seal_d / 2.0).min(r * 1.15);
            let top_ang = (half_seal_x / (r + top_t)).clamp(0.1, 0.95);
            let sh_ang = (top_ang + 0.45).min(FRAC_PI_2 - 0.1);
            let width_exp = 2.0 + corner_w * 0.5;
            let depth_exp = 2.0 + corner_d * 0.5;
            let z_flat = r + top_t;

            let m = band(r, 160, &|t| {
                let a = t.rem_euclid(TAU);
                let d = a.min(TAU - a);
                let (w, h) = if d <= top_ang {
                    let f = (d / top_ang).clamp(0.0, 1.0);
                    let seal_profile = (1.0 - f.powf(depth_exp)).max(0.0).powf(1.0 / width_exp);
                    let w_seal = seal_w * seal_profile.max(0.25);
                    let w = w_seal * (1.0 - f * 0.3) + top_w * (f * 0.3);
                    (w, top_t)
                } else if d <= sh_ang {
                    let f = smoothstep((d - top_ang) / (sh_ang - top_ang).max(1e-6));
                    let w_start = seal_w * 0.25 * 0.7 + top_w * 0.3;
                    (w_start + (sh_w - w_start) * f, top_t + (sh_t - top_t) * f)
                } else if d <= FRAC_PI_2 {
                    let f = smoothstep((d - sh_ang) / (FRAC_PI_2 - sh_ang).max(1e-6));
                    (sh_w + (mid_w - sh_w) * f, sh_t + (mid_t - sh_t) * f)
                } else {
                    let f = smoothstep((d - FRAC_PI_2) / FRAC_PI_2);
                    (mid_w + (bot_w - mid_w) * f, mid_t + (bot_t - mid_t) * f)
                };
                let sec = profile("comfort", w.max(0.8), h.max(0.1));
                let c = t.cos();
                sec.iter()
                    .map(|q| {
                        let z = (r + q[1]) * c;
                        if c > 0.05 && z > z_flat {
                            [q[0], (z_flat / c - r).max(0.05)]
                        } else {
                            *q
                        }
                    })
                    .collect()
            })
            .ok_or("subd signet")?;
            let b = m.bbox();

            // 10 Red/Green VCH arrows per Matrix 9 Addendum p.25-26
            let handles = vec![
                HandleSpec {
                    id: "sds_seal_width".into(),
                    key: "sds_seal_width".into(),
                    label: "Seal Width".into(),
                    pos: [0.0, seal_w / 2.0, z_flat],
                    axis: [0.0, 2.0, 0.0],
                    value: seal_w,
                    min: 2.0,
                    max: 30.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_seal_depth".into(),
                    key: "sds_seal_depth".into(),
                    label: "Seal Depth".into(),
                    pos: [half_seal_x, 0.0, z_flat],
                    axis: [2.0, 0.0, 0.0],
                    value: seal_d,
                    min: 2.0,
                    max: 30.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_top_width".into(),
                    key: "sds_top_width".into(),
                    label: "Top Width".into(),
                    pos: [0.0, -top_w / 2.0, z_flat - 0.3],
                    axis: [0.0, -2.0, 0.0],
                    value: top_w,
                    min: 2.0,
                    max: 30.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_top_thickness".into(),
                    key: "sds_top_thickness".into(),
                    label: "Top Thickness".into(),
                    pos: [0.0, 0.0, z_flat],
                    axis: [0.0, 0.0, 1.0],
                    value: top_t,
                    min: 0.1,
                    max: 20.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_shoulder_width".into(),
                    key: "sds_shoulder_width".into(),
                    label: "Shoulder Width".into(),
                    pos: [(r + sh_t) * sh_ang.sin(), sh_w / 2.0, (r + sh_t) * sh_ang.cos()],
                    axis: [0.0, 2.0, 0.0],
                    value: sh_w,
                    min: 1.0,
                    max: 25.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_shoulder_thickness".into(),
                    key: "sds_shoulder_thickness".into(),
                    label: "Shoulder Thickness".into(),
                    pos: [(r + sh_t) * sh_ang.sin(), 0.0, (r + sh_t) * sh_ang.cos()],
                    axis: [sh_ang.sin(), 0.0, sh_ang.cos()],
                    value: sh_t,
                    min: 0.4,
                    max: 15.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_middle_width".into(),
                    key: "sds_middle_width".into(),
                    label: "Middle Width".into(),
                    pos: [r + mid_t, mid_w / 2.0, 0.0],
                    axis: [0.0, 2.0, 0.0],
                    value: mid_w,
                    min: 1.0,
                    max: 20.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_middle_thickness".into(),
                    key: "sds_middle_thickness".into(),
                    label: "Middle Thickness".into(),
                    pos: [r + mid_t, 0.0, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    value: mid_t,
                    min: 0.4,
                    max: 12.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_bottom_width".into(),
                    key: "sds_bottom_width".into(),
                    label: "Bottom Width".into(),
                    pos: [0.0, bot_w / 2.0, -(r + bot_t)],
                    axis: [0.0, 2.0, 0.0],
                    value: bot_w,
                    min: 1.0,
                    max: 20.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sds_bottom_thickness".into(),
                    key: "sds_bottom_thickness".into(),
                    label: "Bottom Thickness".into(),
                    pos: [0.0, 0.0, -(r + bot_t)],
                    axis: [0.0, 0.0, -1.0],
                    value: bot_t,
                    min: 0.4,
                    max: 10.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
            ];

            Ok(super::BuiltReply {
                create: vec![m.geo("SubD Signet", None, None)],
                preview_extra: Vec::new(),
                summary: format!(
                    "{} mm ring, top {} × {} mm",
                    fmt(2.0 * r),
                    fmt(b[1][0] - b[0][0]),
                    fmt(b[1][1] - b[0][1])
                ),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

fn clayoo_ring_section(
    kind: &str,
    w: f64,
    h: f64,
    outer_seg: usize,
    inner_seg: usize,
    left_seg: usize,
    right_seg: usize,
) -> Vec<[f64; 2]> {
    let hw = w / 2.0;
    let mut pts = Vec::new();
    let push_lerp = |out: &mut Vec<[f64; 2]>, a: [f64; 2], b: [f64; 2], n: usize| {
        for k in 0..n {
            let t = k as f64 / n.max(1) as f64;
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    };
    let arch = match kind {
        "flat" => 0.0,
        "knife" => 0.6,
        _ => 0.25,
    };
    let inside_crown = match kind {
        "comfort" | "round" => h * 0.15,
        _ => 0.0,
    };
    // Right wall: bottom-right -> top-right
    let br = [hw, inside_crown];
    let tr = [hw, h * (1.0 - arch * 0.6)];
    let tl = [-hw, h * (1.0 - arch * 0.6)];
    let bl = [-hw, inside_crown];
    push_lerp(&mut pts, br, tr, right_seg.max(1));
    // Outer wall: top-right -> top-left
    for k in 0..outer_seg.max(1) {
        let t = k as f64 / outer_seg.max(1) as f64;
        let x = hw * (1.0 - 2.0 * t);
        let y = match kind {
            "knife" => h * (0.4 + 0.6 * (1.0 - (2.0 * t - 1.0).abs())),
            "flat" => h,
            _ => h * (0.85 + 0.15 * (PI * t).sin()),
        };
        pts.push([x, y]);
    }
    // Left wall: top-left -> bottom-left
    push_lerp(&mut pts, tl, bl, left_seg.max(1));
    // Inner wall: bottom-left -> bottom-right
    for k in 0..inner_seg.max(1) {
        let t = k as f64 / inner_seg.max(1) as f64;
        let x = -hw * (1.0 - 2.0 * t);
        let y = if inside_crown > 0.0 {
            inside_crown * (1.0 - (PI * t).sin())
        } else {
            0.0
        };
        pts.push([x, y]);
    }
    pts
}

pub(super) fn subd_ring(e: &Event) -> Reply {
    let r = selected_ring_rail(e).unwrap_or_else(|| ring_radius(e, "sdr"));
    let legacy_w = e.number("sdr_width", 4.0);
    let legacy_t = e.number("sdr_thickness", 1.8);
    let top_w = e.number("sdr_top_width", legacy_w).max(0.5);
    let top_h = e.number("sdr_top_height", legacy_t).max(0.3);
    let mid_w = e.number("sdr_middle_width", legacy_w * 0.85).max(0.5);
    let mid_h = e.number("sdr_middle_height", legacy_t).max(0.3);
    let bot_w = e.number("sdr_bottom_width", legacy_w * 0.75).max(0.5);
    let bot_h = e.number("sdr_bottom_height", legacy_t * 0.9).max(0.3);
    let segs = e.number("sdr_segments", 48.0).round().clamp(6.0, 160.0) as usize;
    let outer_seg = e.number("sdr_outer_segments", 4.0).round().clamp(1.0, 16.0) as usize;
    let inner_seg = e.number("sdr_inner_segments", 4.0).round().clamp(1.0, 16.0) as usize;
    let left_seg = e.number("sdr_left_segments", 2.0).round().clamp(1.0, 16.0) as usize;
    let right_seg = e.number("sdr_right_segments", 2.0).round().clamp(1.0, 16.0) as usize;
    let kind = e.text("sdr_profile", "comfort").to_owned();

    built_with(
        e,
        "SubD Ring",
        "adjust the ring in the builder, Enter to create",
        || {
            let m = band(r, segs, &|t| {
                let a = t.rem_euclid(TAU);
                let d = a.min(TAU - a);
                let (w, h) = if d <= FRAC_PI_2 {
                    let f = smoothstep(d / FRAC_PI_2);
                    (top_w + (mid_w - top_w) * f, top_h + (mid_h - top_h) * f)
                } else {
                    let f = smoothstep((d - FRAC_PI_2) / FRAC_PI_2);
                    (mid_w + (bot_w - mid_w) * f, mid_h + (bot_h - mid_h) * f)
                };
                clayoo_ring_section(&kind, w, h, outer_seg, inner_seg, left_seg, right_seg)
            })
            .ok_or("ring")?;

            let handles = vec![
                HandleSpec {
                    id: "sdr_top_width".into(),
                    key: "sdr_top_width".into(),
                    label: "Top Width".into(),
                    pos: [0.0, top_w / 2.0, r + top_h],
                    axis: [0.0, 2.0, 0.0],
                    value: top_w,
                    min: 0.5,
                    max: 20.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sdr_top_height".into(),
                    key: "sdr_top_height".into(),
                    label: "Top Height".into(),
                    pos: [0.0, 0.0, r + top_h],
                    axis: [0.0, 0.0, 1.0],
                    value: top_h,
                    min: 0.3,
                    max: 12.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sdr_middle_width".into(),
                    key: "sdr_middle_width".into(),
                    label: "Middle Width".into(),
                    pos: [r + mid_h, mid_w / 2.0, 0.0],
                    axis: [0.0, 2.0, 0.0],
                    value: mid_w,
                    min: 0.5,
                    max: 20.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sdr_middle_height".into(),
                    key: "sdr_middle_height".into(),
                    label: "Middle Height".into(),
                    pos: [r + mid_h, 0.0, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    value: mid_h,
                    min: 0.3,
                    max: 12.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sdr_bottom_width".into(),
                    key: "sdr_bottom_width".into(),
                    label: "Bottom Width".into(),
                    pos: [0.0, bot_w / 2.0, -(r + bot_h)],
                    axis: [0.0, 2.0, 0.0],
                    value: bot_w,
                    min: 0.5,
                    max: 20.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "sdr_bottom_height".into(),
                    key: "sdr_bottom_height".into(),
                    label: "Bottom Height".into(),
                    pos: [0.0, 0.0, -(r + bot_h)],
                    axis: [0.0, 0.0, -1.0],
                    value: bot_h,
                    min: 0.3,
                    max: 12.0,
                    scale: 1.0,
                    color: GREEN,
                    kind: "arrow",
                },
            ];

            Ok(super::BuiltReply {
                create: vec![m.geo("Ring", None, None)],
                preview_extra: Vec::new(),
                summary: format!(
                    "{} mm ring, {} × {} mm {kind} ({segs} segs)",
                    fmt(2.0 * r),
                    fmt(top_w),
                    fmt(top_h)
                ),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

// ---- Raised Band (Matrix 8 Book 2 p.121-123) -------------------------------------------------

fn stroke_ribbon_mesh(
    pts_uv: &[[f64; 2]],
    half_stroke: f64,
    map_cyl: &dyn Fn(f64, f64, f64) -> Vec3,
    radial_h: f64,
    embed: f64,
    text_profile: &str,
) -> Option<Mesh> {
    if pts_uv.len() < 2 || radial_h.abs() < 1e-4 {
        return None;
    }
    let path3: Vec<Vec3> = pts_uv.iter().map(|p| [p[0], p[1], 0.0]).collect();
    let path = Path::new(&path3, false)?;
    let len = path.length();
    let steps = (len / 0.35).ceil().clamp(2.0, 12.0) as usize;
    let (h0, h1) = if radial_h >= 0.0 {
        (-embed, radial_h)
    } else {
        (radial_h, embed * 0.5)
    };
    let taper = match text_profile {
        "dome" => 0.72,
        "bevel" => 0.65,
        _ => 1.0,
    };
    let mut rings = Vec::with_capacity(steps + 1);
    for k in 0..=steps {
        let s = len * k as f64 / steps as f64;
        let p = path.at(s);
        let t = path.tangent(s);
        let side = [-t[1], t[0]];
        let hw = half_stroke;
        let hw_top = hw * taper;
        rings.push(vec![
            map_cyl(p[0] + side[0] * hw, p[1] + side[1] * hw, h0),
            map_cyl(p[0] + side[0] * hw_top, p[1] + side[1] * hw_top, h1),
            map_cyl(p[0] - side[0] * hw_top, p[1] - side[1] * hw_top, h1),
            map_cyl(p[0] - side[0] * hw, p[1] - side[1] * hw, h0),
        ]);
    }
    mesh::loft_rings(&rings, false)
}

/// Map the unfolded lettering as one group so spacing survives a change of target.
/// Estimate arc lengths on the two centre isocurves, then evaluate each vertex on
/// the original surface and offset along its local normal.
fn relief_on_surface(e: &Event, mut meshes: Vec<Mesh>, height: f64, show: bool) -> Result<super::BuiltReply, String> {
    use lamynus_addon_geom::nurbs::Srf;
    use lamynus_addon_abi::session::dist;
    let mut surfaces = e.selection.iter().filter_map(|s| s.exact.as_ref().and_then(Srf::of));
    let s = surfaces.next().ok_or("select an untrimmed NURBS surface")?;
    if surfaces.next().is_some() || meshes.is_empty() {
        return Err("select one surface and enter text or closed curves".into());
    }
    let span = |axis| {
        let at = |i: usize| {
            let t = i as f64 / 32.;
            if axis == 0 { s.at_st(t, 0.5) } else { s.at_st(0.5, t) }
        };
        (0..32).map(|i| dist(at(i), at(i + 1))).sum::<f64>()
    };
    let (du, dv) = (span(0), span(1));
    if du < 1e-6 || dv < 1e-6 {
        return Err("degenerate surface".into());
    }
    let fit = meshes.iter().flat_map(|m| &m.vertices).fold(1.0_f64, |fit, p| {
        fit.min(du / (2. * p[0].abs())).min(dv / (2. * p[1].abs()))
    });
    for p in meshes.iter_mut().flat_map(|m| &mut m.vertices) {
        let (u,v) = (0.5 + p[0]*fit/du, 0.5 + p[1]*fit/dv);
        let n = s.normal_st(u,v);
        if !n.iter().all(|x| x.is_finite()) || lamynus_addon_abi::session::norm(n) < 0.9 {
            return Err("singular surface normal".into());
        }
        *p = add(s.at_st(u,v), scale(n,p[2]));
    }
    let label = if height < 0. { "Recess cutter" } else { "Raised text" };
    let preview_extra = if show {
        vec![s.isocurve(0,0.5), s.isocurve(1,0.5)]
    } else { vec![] };
    Ok(super::BuiltReply {
        create: meshes.into_iter().map(|m| m.geo(label,None,None)).collect(),
        preview_extra, summary: format!("{label} {} mm", fmt(height)),
        handles: vec![], delete: vec![],
    })
}

pub(super) fn raised(e: &Event) -> Reply {
    let pick_surface = e.flag("rb_pick_surface", false);
    let update = e.text("_lamynus_rb_update", "");
    if update == "text" {
        return Reply::ask("Update Text, then Update Ring",
            serde_json::json!({"can_accept": false, "builder_handles": []}))
            .want(lamynus_addon_abi::session::Want::Objects);
    }
    let flat_preview = update == "ring";
    let r = selected_ring_rail(e).unwrap_or_else(|| ring_radius(e, "rb"));
    let w = e.number("rb_width", 5.0).max(1.0);
    let h = e.number("rb_height", 2.0).max(0.5);
    let shank_profile = e.text("rb_shank_profile", "comfort").to_owned();
    let text_profile = e.text("rb_text_profile", "flat").to_owned();
    let text = e.text("rb_text", "Lamynus").to_owned();
    let rb_font_other = e.text("rb_font_other", "").trim().to_owned();
    let rb_font = if rb_font_other.is_empty() {
        e.text("rb_font", "Arial").to_owned()
    } else {
        rb_font_other
    };
    let rb_bold = e.flag("rb_bold", false);
    let rb_italic = e.flag("rb_italic", false);
    let edge_offset = e.number("rb_edge_offset", 0.6).clamp(0.0, w * 0.45);
    let raised_h = e.number("rb_raised_height", 0.6);
    let center_text = e.flag("rb_center_text", true);
    let show_guide = e.flag("rb_show_guide", false);

    // Honor legacy M04 parameters if supplied directly in tests.
    let legacy_top_w = e.settings.get("rb_top_width").and_then(|v| v.as_f64());
    let legacy_top_t = e.settings.get("rb_top_thickness").and_then(|v| v.as_f64());

    built_with(
        e,
        "Raised Band",
        if flat_preview { "Update Ring" }
        else if pick_surface { "select one untrimmed surface and enter text" }
        else { "adjust the band and text in the builder, Enter to create" },
        || {
            let mut out = Vec::new();
            let base_band = if let (Some(tw), Some(tt)) = (legacy_top_w, legacy_top_t) {
                let span = e.number("rb_top_depth", 40.0).to_radians() / 2.0;
                let mid_t = e.number("rb_middle_thickness", 2.0);
                let bot_t = e.number("rb_bottom_thickness", 1.5);
                band(r, 96, &|t| {
                    let a = t.rem_euclid(TAU).min(TAU - t.rem_euclid(TAU));
                    let (ht, wid) = if a <= span {
                        (tt, tw)
                    } else if a <= PI / 3.0 {
                        let f = smoothstep((a - span) / (PI / 3.0 - span).max(1e-6));
                        (tt + (mid_t - tt) * f, tw + (w - tw) * f)
                    } else {
                        let f = smoothstep((a - PI / 3.0) / (2.0 * PI / 3.0));
                        (mid_t + (bot_t - mid_t) * f, w)
                    };
                    profile(&shank_profile, wid, ht)
                })
            } else {
                band(r, 96, &|_| profile(&shank_profile, w, h))
            }
            .ok_or("band")?;
            // Use the font outlines as separate exact cutting tools on a standard band.
            // Surface-mapped text and the staged Update Text / Ring path retain their own input.
            if raised_h < 0.0 && !pick_surface && !flat_preview && legacy_top_w.is_none()
                && legacy_top_t.is_none() && !show_guide && e.selection.iter().all(|s| s.kind != "curve" || s.closed)
            {
                // Keep a cylindrical engraving land across the entire glyph height.
                // A rounded shank alone leaves the outer strokes outside the solid.
                let land = (w - 2.0 * edge_offset).max(0.6);
                if h + raised_h < 0.5 {
                    return Err("engraving must leave at least 0.5 mm of band".into());
                }
                let shoulder = (h * 0.25).max(0.1).min(h - 0.5);
                let section = raised_band_section(w, h - shoulder, land + 0.2, shoulder, &shank_profile);
                let shown = band(r, 160, &|_| section.clone()).ok_or("Raised band")?
                    .geo("Raised band", None, None);
                let enter = matches!(e.input, Input::Enter);
                let band = if enter {
                    super::body::revolve_band(r, &section, AXIS, shown).ok_or("Raised band surfaces")?
                } else { shown };
                let spec = lamynus_solid::text::Spec {
                    text: text.clone(), font: installed_font(&rb_font), bold: rb_bold,
                    italic: rb_italic, height: 1.0, spacing: 0.0, small_caps: None,
                };
                let (tools, lines) = band_font_text(&spec, (w - 2.0 * edge_offset).max(0.6),
                    r + h, TAU * (r + h) * 0.92, raised_h, 0.10, enter)?;
                let mut create = vec![band];
                create.extend(tools);
                return Ok(super::BuiltReply {
                    create, preview_extra: lines, handles: Vec::new(), delete: Vec::new(),
                    summary: "Engraving cutters for Boolean Difference".into(),
                });
            }
            let combined_band = base_band;

            let outer_r = r + h;
            let map = |u: f64, v: f64, z: f64| {
                if pick_surface || flat_preview { return [u,v,z]; }
                let theta = u / outer_r.max(1.);
                let rr = outer_r + z;
                [rr * theta.sin(), v, rr * theta.cos()]
            };
            let text_h = (w - 2.0 * edge_offset).max(0.6);
            let char_w = text_h * 0.65;
            let char_gap = text_h * 0.2;
            let total_w = shapes::text_width(&text, text_h, 0.2);
            let u0 = if center_text { -total_w / 2.0 } else { 0.0 };
            let v0 = -text_h / 2.0;
            let half_stroke = (text_h * 0.085).clamp(0.08, 0.45);
            let mut relief_meshes = Vec::new();

            if !text.trim().is_empty() && raised_h.abs() >= 1e-3 {
                if let Some((glyphs, total_tt_w)) =
                    crate::fonts::layout_text(&text, &rb_font, rb_bold, rb_italic, text_h, 0.2)
                {
                    let u_start = if center_text { -total_tt_w / 2.0 } else { 0.0 };
                    let (h0, h1) = if raised_h >= 0.0 {
                        (-0.12, raised_h)
                    } else {
                        (raised_h, 0.1)
                    };
                    for (x_g, glyph) in glyphs {
                        let map_pt = |p: [f64; 2], z_h: f64| -> Vec3 {
                            let u = u_start + x_g + p[0];
                            let v = v0 + p[1];
                            map(u, v, z_h)
                        };
                        relief_meshes.extend(crate::fonts::extrude_glyph_mapped(
                            &glyph.parts,
                            h0,
                            h1,
                            &text_profile,
                            &map_pt,
                        ));
                    }
                } else {
                    let mut u = u0;
                    for ch in text.chars() {
                        if ch != ' ' {
                            for st in shapes::glyph(ch) {
                                let pts: Vec<[f64; 2]> = st
                                    .iter()
                                    .map(|p| [u + p[0] * char_w, v0 + p[1] * text_h])
                                    .collect();
                                if let Some(m) = stroke_ribbon_mesh(
                                    &pts,
                                    half_stroke,
                                    &map,
                                    raised_h,
                                    0.12,
                                    &text_profile,
                                ) {
                                    relief_meshes.push(m);
                                }
                            }
                        }
                        u += char_w + char_gap;
                    }
                }
            }

            // Custom closed planar curves selected by the user flow onto the band as well.
            let sel_curves = curves(e);
            if !sel_curves.is_empty() && raised_h.abs() >= 1e-3 {
                for c in sel_curves {
                    if c.closed && c.points.len() >= 3 {
                        // A supplied finger rail is a sizing reference, never lettering.
                        if c.points.len() >= 16 && c.points.iter().all(|p|
                            p[1].abs() < 0.15 && (p[0].hypot(p[2]) - r).abs() < 0.15)
                        { continue; }
                        let pts2: Vec<[f64; 2]> = c
                            .points
                            .iter()
                            .map(|p| {
                                let l = e.plane.local(*p);
                                [l[0], l[1]]
                            })
                            .collect();
                        let h0 = if raised_h >= 0.0 { -0.1 } else { raised_h };
                        let h1 = if raised_h >= 0.0 { raised_h } else { 0.1 };
                        let contour = |z| pts2.iter().map(|q| map(q[0],q[1],z)).collect::<Vec<Vec3>>();
                        let base_ring = contour(h0);
                        let top_ring = contour(h1);
                        if let Some(m) = mesh::loft_rings(&[top_ring, base_ring], false) {
                            relief_meshes.push(m);
                        }
                    }
                }
            }

            if flat_preview {
                return Ok(super::BuiltReply {
                    create: vec![],
                    preview_extra: relief_meshes.into_iter().map(|m| m.geo("Text preview", None, None)).collect(),
                    summary: String::new(), handles: vec![], delete: vec![],
                });
            }
            if pick_surface {
                return relief_on_surface(e, relief_meshes, raised_h, show_guide);
            }
            if raised_h < 0.0 && !relief_meshes.is_empty() {
                let mut cutter = Mesh::default();
                for rm in &relief_meshes {
                    let base_v = cutter.vertices.len() as u32;
                    cutter.vertices.extend_from_slice(&rm.vertices);
                    for f in &rm.triangles {
                        cutter.triangles.push([f[0] + base_v, f[1] + base_v, f[2] + base_v]);
                    }
                }
                let cut_band = csg::boolean(&combined_band, &cutter, Op::Difference);
                out.push(cut_band.geo("Raised band", None, None));
            } else {
                out.push(combined_band.geo("Raised band", None, None));
                for rm in relief_meshes {
                    out.push(rm.geo("Raised text", None, None));
                }
            }

            let mut preview_extra = Vec::new();
            if show_guide {
                let circum = TAU * outer_r;
                let hc = circum / 2.0;
                let hw = w / 2.0;
                let hi = (w / 2.0 - edge_offset).max(0.2);
                preview_extra.push(Geo::Polyline {
                    points: vec![
                        e.plane.at(-hc, -hw, 0.0),
                        e.plane.at(hc, -hw, 0.0),
                        e.plane.at(hc, hw, 0.0),
                        e.plane.at(-hc, hw, 0.0),
                    ],
                    closed: true,
                });
                preview_extra.push(Geo::Line {
                    start: e.plane.at(-hc, hi, 0.0),
                    end: e.plane.at(hc, hi, 0.0),
                });
                preview_extra.push(Geo::Line {
                    start: e.plane.at(-hc, -hi, 0.0),
                    end: e.plane.at(hc, -hi, 0.0),
                });
            }

            // Matrix 8 Book 2 p348 uses the viewer controls only.
            let handles = Vec::new();

            Ok(super::BuiltReply {
                create: out,
                preview_extra,
                summary: format!(
                    "{} mm ring, \"{}\" ({} mm)",
                    fmt(2.0 * r),
                    text,
                    fmt(raised_h)
                ),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

// ---- Award ring top (Matrix 8 Book 2 p.123-127) ----------------------------------------------

fn award_outline_point(shape: &str, hx: f64, hy: f64, a: f64) -> [f64; 2] {
    let (c, s) = a.sin_cos();
    let (c, s) = (s, c);
    match shape {
        "rect" => {
            let t = c.abs().max(s.abs()).max(1e-6);
            [hx * c / t, hy * s / t]
        }
        "cushion" => {
            let p = 3.2;
            let k = (c.abs().powf(p) + s.abs().powf(p)).powf(1.0 / p).max(1e-6);
            [hx * c / k, hy * s / k]
        }
        "octagonal" => {
            let t = c.abs().max(s.abs()).max((c.abs() + s.abs()) * 0.72).max(1e-6);
            [hx * c / t, hy * s / t]
        }
        _ => [hx * c, hy * s],
    }
}

/// A beveled block (frustum): base `x` × `y`, `height` straight then a bevel inset by `bevel`
/// over `bevel_h`, sitting on `base` (world), table up +Z.
pub fn award_top(base: Vec3, x: f64, y: f64, height: f64, bevel: f64, bevel_h: f64) -> Mesh {
    let rect = |dx: f64, dy: f64, z: f64| -> Vec<Vec3> {
        vec![
            add(base, [dx, -dy, z]),
            add(base, [dx, dy, z]),
            add(base, [-dx, dy, z]),
            add(base, [-dx, -dy, z]),
        ]
    };
    let (hx, hy) = (x / 2.0, y / 2.0);
    let rings = vec![
        rect((hx - bevel).max(0.2), (hy - bevel).max(0.2), height + bevel_h),
        rect(hx, hy, height),
        rect(hx, hy, 0.0),
    ];
    mesh::ring_stack(&rings, None, None)
}

pub(super) fn award(e: &Event) -> Reply {
    let outer_rail = e.text("aw_outer_rail", "oval").to_owned();
    let inner_rail = e.text("aw_inner_rail", "oval").to_owned();
    let x = e.number("aw_x", 14.0).max(2.0);
    let y = e.number("aw_y", 12.0).max(2.0);
    let h = e.number("aw_z", 2.0).max(0.2);
    let z_off = e.number("aw_z_offset", 0.0);
    let inner_x = e.number("aw_inner_x", (x - 4.0).max(1.5)).min(x - 0.5).max(1.0);
    let inner_y = e.number("aw_inner_y", (y - 4.0).max(1.5)).min(y - 0.5).max(1.0);
    let inner_z = e.number("aw_inner_z", 1.2).max(0.0);
    let bevel = e.number("aw_bevel", (x - inner_x) * 0.4).clamp(0.0, 8.0);
    let bevel_h = e.number("aw_bevel_height", inner_z).max(0.0);

    let top_mode = e.text("aw_top_mode", "profile").to_owned();
    let star_count = e.number("aw_star_count", 16.0).round().clamp(4.0, 48.0) as usize;
    let star_inner_h = e.number("aw_star_inner_h", 0.4);
    let star_outer_h = e.number("aw_star_outer_h", 0.1);
    let bezel_on = e.flag("aw_bezel", false);
    let bezel_shape = e.text("aw_bezel_shape", "flat").to_owned();
    let bezel_w = e.number("aw_bezel_width", 1.6).max(0.3);
    let bezel_h = e.number("aw_bezel_height", 1.0).max(0.2);
    let flutes_on = e.flag("aw_flutes", false);
    let flute_shape = e.text("aw_flute_shape", "square").to_owned();
    let flutes_count = e.number("aw_flutes_count", 24.0).round().clamp(4.0, 72.0) as usize;
    let flutes_w = e.number("aw_flutes_width", 0.4).max(0.1);
    let flutes_h = e.number("aw_flutes_height", 0.5).max(0.1);
    let flutes_z_ang = e.number("aw_flutes_z_angle", 0.0).to_radians();
    let flutes_x_ang = e.number("aw_flutes_x_angle", 0.0).to_radians();
    let flutes_z_off = e.number("aw_flutes_z_offset", 0.0);

    let artwork_mode = e.flag("aw_artwork_mode", false);
    let aw_text = e.text("aw_text", "").to_owned();
    let aw_font_other = e.text("aw_font_other", "").trim().to_owned();
    let aw_font = if aw_font_other.is_empty() {
        e.text("aw_font", "Arial").to_owned()
    } else {
        aw_font_other
    };
    let aw_bold = e.flag("aw_bold", false);
    let aw_italic = e.flag("aw_italic", false);
    let aw_text_profile = e.text("aw_text_profile", "flat").to_owned();
    let aw_text_orient = e.text("aw_text_orient", "normal_top").to_owned();
    let aw_text_h = e.number("aw_text_height", 0.4);
    let mirror_angle = e.flag("aw_mirror_angle", false);
    let aw_start_ang = e.number("aw_start_angle", -60.0);
    let aw_end_ang = if mirror_angle {
        -aw_start_ang
    } else {
        e.number("aw_end_angle", 60.0)
    };
    let text_top_off = e.number("aw_text_top_offset", 0.0);
    let text_bot_off = e.number("aw_text_bottom_offset", 0.0);
    let text_left_off = e.number("aw_text_left_offset", 0.0);
    let text_right_off = e.number("aw_text_right_offset", 0.0);

    let gem_d = e.number("aw_stone", 0.0).max(0.0);

    built_with(
        e,
        "Award Ring Top",
        if artwork_mode { "select closed planar artwork in Top view" } else { "select the signet (optional), Enter" },
        || {
            let solids: Vec<&Selected> = e
                .selection
                .iter()
                .filter(|s| s.mesh.is_some() && s.gem.is_none())
                .collect();
            let base = solids
                .first()
                .map_or([0.0, 0.0, inner_diameter("us", 7.0) / 2.0 + 2.0 + z_off], |s| {
                    [
                        (s.bbox[0][0] + s.bbox[1][0]) / 2.0,
                        (s.bbox[0][1] + s.bbox[1][1]) / 2.0,
                        s.bbox[1][2] - 0.2 + z_off,
                    ]
                });

            let segs = 64usize;
            let (hx, hy) = (x / 2.0, y / 2.0);
            let (ihx, ihy) = ((inner_x / 2.0).max(0.4), (inner_y / 2.0).max(0.4));
            let ring_at = |shape: &str, rx: f64, ry: f64, z: f64, mod_z: Option<&dyn Fn(usize) -> f64>| -> Vec<Vec3> {
                (0..segs)
                    .map(|k| {
                        let a = TAU * k as f64 / segs as f64;
                        let p = award_outline_point(shape, rx, ry, a);
                        let dz = mod_z.map_or(0.0, |f| f(k));
                        add(base, [p[0], p[1], z + dz])
                    })
                    .collect()
            };

            let top_z = h + bevel_h;
            let mut top = if top_mode == "starburst" {
                let star_fn = |k: usize| -> f64 {
                    let a = TAU * k as f64 / segs as f64;
                    let wave = (a * star_count as f64).cos() * 0.5 + 0.5;
                    star_outer_h * wave
                };
                let rings = vec![
                    ring_at(&inner_rail, ihx, ihy, top_z + star_inner_h * 0.5, Some(&star_fn)),
                    ring_at(&outer_rail, hx, hy, h, None),
                    ring_at(&outer_rail, hx, hy, 0.0, None),
                ];
                mesh::ring_stack(&rings, Some(add(base, [0.0, 0.0, top_z + star_inner_h])), None)
            } else {
                let (thx, thy) = (
                    (hx - bevel).min(ihx).max(0.4),
                    (hy - bevel).min(ihy).max(0.4),
                );
                let rings = vec![
                    ring_at(&inner_rail, thx, thy, top_z, None),
                    ring_at(&outer_rail, hx, hy, h, None),
                    ring_at(&outer_rail, hx, hy, 0.0, None),
                ];
                mesh::ring_stack(&rings, None, None)
            };

            let mut out = Vec::new();
            if bezel_on {
                let inset = match bezel_shape.as_str() {
                    "bevel" => (bezel_w * 0.25).min(0.4),
                    "round" => (bezel_w * 0.18).min(0.3),
                    _ => 0.0,
                };
                let outer_bez = if inset > 0.0 {
                    vec![
                        ring_at(&outer_rail, (hx - inset).max(0.4), (hy - inset).max(0.4), top_z + bezel_h, None),
                        ring_at(&outer_rail, hx, hy, top_z + bezel_h * 0.7, None),
                        ring_at(&outer_rail, hx, hy, top_z - 0.1, None),
                    ]
                } else {
                    vec![
                        ring_at(&outer_rail, hx, hy, top_z + bezel_h, None),
                        ring_at(&outer_rail, hx, hy, top_z - 0.1, None),
                    ]
                };
                let ihb = (hx - bezel_w).max(0.4);
                let iwb = (hy - bezel_w).max(0.4);
                let inner_bez = if inset > 0.0 {
                    vec![
                        ring_at(&inner_rail, (ihb + inset).min(hx - inset), (iwb + inset).min(hy - inset), top_z + bezel_h, None),
                        ring_at(&inner_rail, ihb, iwb, top_z + bezel_h * 0.7, None),
                        ring_at(&inner_rail, ihb, iwb, top_z - 0.1, None),
                    ]
                } else {
                    vec![
                        ring_at(&inner_rail, ihb, iwb, top_z + bezel_h, None),
                        ring_at(&inner_rail, ihb, iwb, top_z - 0.1, None),
                    ]
                };
                out.push(mesh::tube(&outer_bez, &inner_bez).geo("Award bezel", None, None));
                if flutes_on {
                    for k in 0..flutes_count {
                        let a = TAU * k as f64 / flutes_count as f64;
                        let p = award_outline_point(&outer_rail, hx - bezel_w * 0.5, hy - bezel_w * 0.5, a);
                        let az = a + flutes_z_ang;
                        let (sx, cx) = flutes_x_ang.sin_cos();
                        let fx = [az.cos(), az.sin(), 0.0];
                        let fz = [-az.sin() * sx, az.cos() * sx, cx];
                        let f = Frame::new(
                            add(base, [p[0], p[1], top_z + bezel_h + flutes_z_off]),
                            fz,
                            fx,
                        );
                        let prism = |sec: &[[f64; 2]]| -> Option<Mesh> {
                            let r0: Vec<Vec3> = sec.iter().map(|[y, z]| [-bezel_w * 0.5, *y, *z]).collect();
                            let r1: Vec<Vec3> = sec.iter().map(|[y, z]| [bezel_w * 0.5, *y, *z]).collect();
                            mesh::loft_rings(&[r0, r1], false)
                        };
                        let flute_base = match flute_shape.as_str() {
                            "round" => {
                                let mut sec = Vec::new();
                                for j in 0..=8 {
                                    let ang = PI * j as f64 / 8.0;
                                    sec.push([flutes_w * 0.5 * ang.cos(), -flutes_h * ang.sin()]);
                                }
                                prism(&sec)
                                    .unwrap_or_else(|| mesh::cuboid([-bezel_w * 0.5, -flutes_w * 0.5, -flutes_h], [bezel_w * 0.5, flutes_w * 0.5, 0.1]))
                            }
                            "v" => prism(&[
                                [-flutes_w * 0.5, 0.1],
                                [0.0, -flutes_h],
                                [flutes_w * 0.5, 0.1],
                            ])
                            .unwrap_or_else(|| mesh::cuboid([-bezel_w * 0.5, -flutes_w * 0.5, -flutes_h], [bezel_w * 0.5, flutes_w * 0.5, 0.1])),
                            _ => mesh::cuboid(
                                [-bezel_w * 0.5, -flutes_w * 0.5, -flutes_h],
                                [bezel_w * 0.5, flutes_w * 0.5, 0.1],
                            ),
                        };
                        let flute = flute_base.placed(&f);
                        out.push(flute.geo("Award flute", None, Some("Cutting")));
                    }
                }
            }

            if artwork_mode {
                let paths = curves(e);
                if paths.is_empty() || aw_text_h.abs() < 1e-3 {
                    return Err("select closed artwork and set a nonzero height".into());
                }
                // Scale all artwork together. Normalizing every contour by its own
                // bounds would stack disjoint letters on top of one another.
                let mut lo = [f64::INFINITY; 2];
                let mut hi = [f64::NEG_INFINITY; 2];
                for c in &paths {
                    if !c.closed || c.points.len() < 3 {
                        return Err("artwork must be closed".into());
                    }
                    let z = e.plane.local(c.points[0])[2];
                    for &p in &c.points {
                        let q = e.plane.local(p);
                        if (q[2] - z).abs() > 1e-6 {
                            return Err("artwork must lie in the construction plane".into());
                        }
                        for i in 0..2 {
                            lo[i] = lo[i].min(q[i]);
                            hi[i] = hi[i].max(q[i]);
                        }
                    }
                }
                let cx = (lo[0]+hi[0])/2.;
                let cy = (lo[1]+hi[1])/2.;
                let fit = (ihx*1.4/(hi[0]-lo[0]).max(1e-4))
                    .min(ihy*1.4/(hi[1]-lo[1]).max(1e-4)).min(1.);
                let (bottom, top) = if aw_text_h > 0. {
                    (top_z - 0.05, top_z + aw_text_h)
                } else {
                    (top_z + aw_text_h, top_z + 0.05)
                };
                for c in paths {
                    let mut points = c.points.as_slice();
                    if points.first() == points.last() {
                        points = &points[..points.len()-1];
                    }
                    let contour = |z| points.iter().map(|&p| {
                        let q = e.plane.local(p);
                        add(base, [(q[0]-cx)*fit, (q[1]-cy)*fit, z])
                    }).collect::<Vec<Vec3>>();
                    let m = mesh::loft_rings(&[contour(top), contour(bottom)], false)
                        .ok_or("invalid artwork")?;
                    out.push(m.geo("Award artwork", None, None));
                }
            }

            if !artwork_mode && !aw_text.trim().is_empty() && aw_text_h.abs() >= 1e-3 {
                let rad_bias = (text_top_off - text_bot_off) * 0.5;
                let r_text_x = ((hx + ihx) * 0.5 + rad_bias).max(0.5);
                let r_text_y = ((hy + ihy) * 0.5 + rad_bias).max(0.5);
                let a0 = (aw_start_ang + text_left_off).to_radians();
                let a1 = (aw_end_ang - text_right_off).to_radians();
                let chars: Vec<char> = aw_text.chars().collect();
                let n = chars.len().max(1);
                let char_h = (bezel_w * 0.65).max(0.8);
                let char_w = char_h * 0.55;
                let mirror_lr = matches!(aw_text_orient.as_str(), "mirror_top" | "mirror_bottom");
                let bottom_arc = matches!(aw_text_orient.as_str(), "normal_bottom" | "mirror_bottom");
                if let Some((glyphs, total_tt_w)) =
                    crate::fonts::layout_text(&aw_text, &aw_font, aw_bold, aw_italic, char_h, 0.15)
                {
                    let (h0, h1) = if aw_text_h >= 0.0 {
                        (-0.05, aw_text_h)
                    } else {
                        (aw_text_h, 0.05)
                    };
                    for (x_g, glyph) in glyphs {
                        let map_pt = |p: [f64; 2], z_h: f64| -> Vec3 {
                            let u_norm = (x_g + p[0]) / total_tt_w.max(1e-4);
                            let u_m = if mirror_lr { 1.0 - u_norm } else { u_norm };
                            let ang = a0 + (a1 - a0) * u_m + if bottom_arc { PI } else { 0.0 };
                            let pos = award_outline_point(&outer_rail, r_text_x, r_text_y, ang);
                            let pos_len = (pos[0] * pos[0] + pos[1] * pos[1]).sqrt().max(1e-9);
                            let rad = [pos[0] / pos_len, pos[1] / pos_len, 0.0];
                            let v_rad = p[1] - 0.5 * char_h;
                            add(
                                base,
                                [
                                    pos[0] + rad[0] * v_rad,
                                    pos[1] + rad[1] * v_rad,
                                    top_z + z_h,
                                ],
                            )
                        };
                        for m in crate::fonts::extrude_glyph_mapped(
                            &glyph.parts,
                            h0,
                            h1,
                            &aw_text_profile,
                            &map_pt,
                        ) {
                            out.push(m.geo("Award text", None, None));
                        }
                    }
                } else {
                    for (idx, ch) in chars.into_iter().enumerate() {
                        if ch == ' ' {
                            continue;
                        }
                        let frac = (idx as f64 + 0.5) / n as f64;
                        let ang = a0 + (a1 - a0) * frac + if bottom_arc { PI } else { 0.0 };
                        let pos = award_outline_point(&outer_rail, r_text_x, r_text_y, ang);
                        let tan = [-r_text_y * ang.cos(), r_text_x * ang.sin(), 0.0];
                        let tan_len = (tan[0] * tan[0] + tan[1] * tan[1]).sqrt().max(1e-9);
                        let tan = [tan[0] / tan_len, tan[1] / tan_len, 0.0];
                        let pos_len = (pos[0] * pos[0] + pos[1] * pos[1]).sqrt().max(1e-9);
                        let rad = [pos[0] / pos_len, pos[1] / pos_len, 0.0];
                        let f = Frame::new(add(base, [pos[0], pos[1], top_z]), [0.0, 0.0, 1.0], tan);
                        for st in shapes::glyph(ch) {
                            let pts: Vec<Vec3> = st
                                .iter()
                                .map(|p| {
                                    let lx = (if mirror_lr { 1.0 - p[0] } else { p[0] } - 0.5) * char_w;
                                    let ly = (p[1] - 0.5) * char_h;
                                    add(f.origin, add(scale(tan, lx), scale(rad, ly)))
                                })
                                .collect();
                            if let Some(m) = mesh::pipe(&pts, false, 0.09, 8) {
                                out.push(m.geo("Award text", None, None));
                            }
                        }
                    }
                }
            }

            if gem_d > 0.0 {
                let g = Gem::new(Cut::Round, gem_d, gem_d);
                let f = Frame::new(
                    add(base, [0.0, 0.0, top_z - g.girdle().0 - 0.2]),
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0],
                );
                let cutter = gem_cutter::cutter_for(
                    &PlacedGem {
                        id: String::new(),
                        gem: g.clone(),
                        frame: f,
                        material: "diamond".into(),
                    },
                    &gem_cutter::Params::default(),
                );
                if let Geo::Mesh {
                    vertices,
                    triangles,
                    ..
                } = &cutter
                {
                    top = csg::boolean(
                        &top,
                        &Mesh {
                            vertices: vertices.clone(),
                            triangles: triangles.clone(),
                        },
                        Op::Difference,
                    );
                }
                out.push(stone(&g, &f, "award_ring", "diamond"));
            }

            let mut geo = vec![top.geo("Award top", None, None)];
            geo.extend(out);

            let handles = vec![
                HandleSpec {
                    id: "aw_x".into(),
                    key: "aw_x".into(),
                    label: "Outer X Size".into(),
                    pos: add(base, [hx, 0.0, h * 0.5]),
                    axis: [2.0, 0.0, 0.0],
                    value: x,
                    min: 2.0,
                    max: 40.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "aw_y".into(),
                    key: "aw_y".into(),
                    label: "Outer Y Size".into(),
                    pos: add(base, [0.0, hy, h * 0.5]),
                    axis: [0.0, 2.0, 0.0],
                    value: y,
                    min: 2.0,
                    max: 40.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "aw_z".into(),
                    key: "aw_z".into(),
                    label: "Outer Z Height".into(),
                    pos: add(base, [0.0, 0.0, h]),
                    axis: [0.0, 0.0, 1.0],
                    value: h,
                    min: 0.2,
                    max: 10.0,
                    scale: 1.0,
                    color: YELLOW,
                    kind: "arrow",
                },
            ];

            Ok(super::BuiltReply {
                create: geo,
                preview_extra: Vec::new(),
                summary: format!("{} × {} mm top", fmt(x), fmt(y)),
                handles,
                delete: Vec::new(),
            })
        },
    )
    .with_union(e, solids_union(e))
}

/// Award top: union with the selected signet when asked.
fn solids_union(e: &Event) -> bool {
    e.flag("aw_union", false)
}

trait WithUnion {
    fn with_union(self, e: &Event, on: bool) -> Self;
}

impl WithUnion for Reply {
    fn with_union(mut self, e: &Event, on: bool) -> Self {
        if !(self.done && on) {
            return self;
        }
        let Some(ring) = e
            .selection
            .iter()
            .find(|s| s.mesh.is_some() && s.gem.is_none())
        else {
            return self;
        };
        let Some(Geo::Mesh {
            vertices,
            triangles,
            ..
        }) = self.create.first().cloned()
        else {
            return self;
        };
        let m = ring.mesh.as_ref().unwrap();
        let joined = csg::boolean(
            &Mesh {
                vertices: m.vertices.clone(),
                triangles: m.triangles.clone(),
            },
            &Mesh {
                vertices,
                triangles,
            },
            Op::Union,
        );
        self.create.remove(0);
        self.replace.push(lamynus_addon_abi::session::Replacement {
            id: ring.id.clone(),
            geo: joined.geo("Award ring", None, None),
        });
        self
    }
}

/// The font picked from the panel's list, or, when this computer lacks it (the list holds
/// the usual Windows fonts), the nearest common sans font it has. A name typed in "Other
/// installed font" is used as typed (a missing one is refused by the text layout).
fn installed_font(name: &str) -> String {
    use lamynus_solid::text::{find, installed};
    if find(name, false, false).is_some() {
        return name.to_owned();
    }
    ["Arial", "Segoe UI", "Liberation Sans", "DejaVu Sans", "FreeSans"]
        .into_iter()
        .find(|f| find(f, false, false).is_some())
        .map(str::to_owned)
        .or_else(|| installed().first().map(|f| f.family.clone()))
        .unwrap_or_else(|| name.to_owned())
}

/// Letters of an installed font round a band: the text is scaled so its full height fills
/// `avail` across the band (Text Edge Offset kept at both edges) and centred on the top of
/// the ring. Every letter is wrapped onto the band (bent with it, as Matrix lays text on a
/// band), so it sits flush along its whole width: an exact solid between the radii
/// `r_surf + z0` and `r_surf + z1` (`r_surf`: the band's outer radius; only when `solids`),
/// and its outlines on the band as the preview.
fn band_font_text(
    spec: &lamynus_solid::text::Spec,
    avail: f64,
    r_surf: f64,
    max_arc: f64,
    z0: f64,
    z1: f64,
    solids: bool,
) -> Result<(Vec<Geo>, Vec<Geo>), String> {
    if spec.text.trim().is_empty() {
        return Err("enter text or select text curves".into());
    }
    let glyphs = lamynus_solid::text::layout(spec)?;
    let pts = || glyphs.iter().flatten().flatten();
    let (x0, x1) = (pts().map(|p| p[0]).fold(f64::MAX, f64::min), pts().map(|p| p[0]).fold(f64::MIN, f64::max));
    let (y0, y1) = (pts().map(|p| p[1]).fold(f64::MAX, f64::min), pts().map(|p| p[1]).fold(f64::MIN, f64::max));
    let sc = avail / (y1 - y0).max(1e-9);
    let total = (x1 - x0) * sc;
    if total > max_arc {
        return Err(format!("text ({} mm) is too long for the ring ({} mm round)", fmt(total), fmt(max_arc)));
    }
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    // The band's cylinder: θ = 0 on top (+Z), growing towards +X; width along the finger.
    let e1 = [0.0, 0.0, 1.0];
    let cyl = gallery::Cyl { center: [0.0; 3], axis: AXIS, e1, e2: cross(AXIS, e1), r: r_surf };
    let flat = |p: [f64; 2]| [(p[0] - cx) * sc, (p[1] - cy) * sc];
    let (r0, r1) = (r_surf + z0.min(z1), r_surf + z0.max(z1));
    let mut letters = Vec::new();
    let mut outlines = Vec::new();
    for g in &glyphs {
        let contours: Vec<Vec<[f64; 2]>> = g.iter().map(|c| gallery::bezier_poly(c, &flat, 0.05)).collect();
        let (made, lines) = gallery::wrapped_outlines(&cyl, &contours, r0, r1, solids)?;
        if solids && made.is_empty() && !contours.is_empty() {
            return Err("this font gives no closed letter outlines".into());
        }
        letters.extend(made);
        outlines.extend(lines);
    }
    Ok((letters, outlines))
}

fn raised_band_section(
    shank_w: f64,
    shank_t: f64,
    band_w: f64,
    band_h: f64,
    kind: &str,
) -> Vec<[f64; 2]> {
    let sw = shank_w.max(band_w + 0.3) * 0.5;
    let bw = band_w * 0.5;
    let st = shank_t.max(0.5);
    let bh = band_h.max(0.1);
    let edge_h = match kind {
        "flat" => st,
        "knife" => st * 0.45,
        _ => st * 0.65,
    };
    let inner_arch = if kind == "comfort" { st * 0.14 } else { 0.0 };
    // Single non-self-intersecting CCW polygon: shank + raised text band on outer face.
    vec![
        [sw, inner_arch],
        [sw, edge_h],
        [bw, st],
        [bw, st + bh],
        [-bw, st + bh],
        [-bw, st],
        [-sw, edge_h],
        [-sw, inner_arch],
        [-sw * 0.5, 0.0],
        [sw * 0.5, 0.0],
    ]
}
