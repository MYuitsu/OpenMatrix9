// SPDX-License-Identifier: LGPL-2.1-or-later
//! **Bail Creator** (`BuilderBailCreator`), the Matrix Gold pendant bail on the Builder menu:
//! a bail from a style library and a wire profile, placed on top of the selected pendant (or
//! at the CPlane origin). A BUILDERS-panel command like the rest of this crate: every value
//! comes from the panel (`e.settings`), the viewport shows the real result, Enter creates it
//! as exact Lamynus solids.
use super::built;
use lamynus_addon_abi::session::{Event, Geo, Plane, Selected, Vec3, add, cross, dot, fmt, scale, sub, unit};
use lamynus_addon_geom::mesh::Mesh;
use lamynus_addon_geom::shapes;
use std::f64::consts::{PI, TAU};

const EPS: f64 = 1e-9;

/// Bail values (mm) as the panel gives them.
#[derive(Clone)]
struct BailState {
    style: String,
    profile: String,
    height: f64,
    width: f64,
    top_width: f64,
    depth: f64,
    thickness: f64,
    pinch: f64,
}



fn selection_bbox(selection: &[Selected], fallback: Vec3) -> [Vec3; 2] {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for o in selection {
        for i in 0..3 {
            lo[i] = lo[i].min(o.bbox[0][i]);
            hi[i] = hi[i].max(o.bbox[1][i]);
        }
    }
    if lo[0].is_finite() {
        [lo, hi]
    } else {
        [fallback, fallback]
    }
}

fn bbox_center(b: [Vec3; 2]) -> Vec3 {
    scale(add(b[0], b[1]), 0.5)
}



fn profile_2d(shape: &str, w: f64, h: f64) -> Vec<[f64; 2]> {
    let hw = (w * 0.5).max(0.05);
    let h = h.max(0.05);
    match shape {
        "Flat" => vec![[-hw, 0.0], [hw, 0.0], [hw, h], [-hw, h]],
        "ComfortFit" => {
            let mut pts = Vec::with_capacity(20);
            for i in 0..=8 {
                let a = PI * (i as f64 / 8.0);
                pts.push([-hw * a.cos(), -0.18 * h * a.sin()]);
            }
            for i in 0..=8 {
                let a = PI * (1.0 - i as f64 / 8.0);
                pts.push([-hw * a.cos(), h * a.sin()]);
            }
            pts
        }
        "KnifeEdge" => vec![[-hw, 0.0], [hw, 0.0], [hw, h * 0.35], [0.0, h], [-hw, h * 0.35]],
        "Round" => (0..16)
            .map(|i| {
                let a = TAU * (i as f64 / 16.0);
                [hw * a.cos(), h * 0.5 + h * 0.5 * a.sin()]
            })
            .collect(),
        _ => {
            // HalfRound (D-profile)
            let mut pts = vec![[-hw, 0.0], [hw, 0.0]];
            for i in 1..12 {
                let a = PI * (i as f64 / 12.0);
                pts.push([hw * a.cos(), h * a.sin()]);
            }
            pts
        }
    }
}

fn loft_closed_rings(rings: &[Vec<Vec3>], closed_u: bool) -> Mesh {
    if rings.len() < 2 || rings[0].len() < 3 {
        return Mesh::default();
    }
    let m = rings[0].len();
    let n = rings.len();
    let mut verts = Vec::with_capacity(n * m);
    for ring in rings {
        verts.extend_from_slice(&ring[..m]);
    }
    let mut tris = Vec::new();
    let segs = if closed_u { n } else { n - 1 };
    for i in 0..segs {
        let i_next = (i + 1) % n;
        for j in 0..m {
            let j_next = (j + 1) % m;
            let a = (i * m + j) as u32;
            let b = (i * m + j_next) as u32;
            let c = (i_next * m + j_next) as u32;
            let d = (i_next * m + j) as u32;
            tris.push([a, b, c]);
            tris.push([a, c, d]);
        }
    }
    // Cap ends if open
    if !closed_u {
        let mut c0 = [0.0; 3];
        for p in &rings[0] {
            c0 = add(c0, *p);
        }
        c0 = scale(c0, 1.0 / m as f64);
        let ic0 = verts.len() as u32;
        verts.push(c0);
        for j in 0..m {
            let jn = (j + 1) % m;
            tris.push([ic0, jn as u32, j as u32]);
        }
        let mut c1 = [0.0; 3];
        for p in &rings[n - 1] {
            c1 = add(c1, *p);
        }
        c1 = scale(c1, 1.0 / m as f64);
        let ic1 = verts.len() as u32;
        verts.push(c1);
        let base = ((n - 1) * m) as u32;
        for j in 0..m {
            let jn = (j + 1) % m;
            tris.push([ic1, base + j as u32, base + jn as u32]);
        }
    }
    outward(shapes::weld(&Mesh { vertices: verts, triangles: tris }, 1e-6))
}

/// Signed volume of a closed mesh (positive when its triangles face outward).
fn volume(m: &Mesh) -> f64 {
    m.triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
            dot(a, cross(b, c)) / 6.0
        })
        .sum()
}

/// The mesh with its triangles facing out (a slicer reads an inside-out solid as empty).
fn outward(mut m: Mesh) -> Mesh {
    if volume(&m) < 0.0 {
        for t in &mut m.triangles {
            t.swap(1, 2);
        }
    }
    m
}






fn bail_spine_raw(st: &BailState, n: usize) -> Vec<[f64; 2]> {
    let h = st.height.clamp(2.0, 40.0);
    let d = st.depth.clamp(1.5, 25.0);
    let pinch = st.pinch.clamp(0.2, 1.2);
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let a = -PI * 0.5 + TAU * t;
            let eff_pinch = if pinch <= 1.0 {
                0.58 + (pinch - 0.2) * (1.0 - 0.58) / 0.8
            } else {
                pinch
            };
            let z = h * 0.5 * (1.0 + a.sin());
            let u = (z / h.max(EPS)).clamp(0.0, 1.0);
            let taper = eff_pinch + (1.0 - eff_pinch) * u;
            match st.style.as_str() {
                "VShape" => {
                    let w_fac = (0.58 + 0.42 * u.powf(0.85)) * (0.75 + 0.25 * taper);
                    [d * 0.5 * w_fac * a.cos(), z]
                }
                "HiddenBail" => {
                    let (c, s) = (a.cos(), a.sin());
                    let y = d * 0.5 * (0.65 + 0.35 * taper) * if c >= 0.0 { c } else { -(-c).powf(0.72) };
                    let zz = h * 0.5 * (1.0 + if s >= 0.0 { s } else { -(-s).powf(0.92) });
                    [y, zz]
                }
                "TaperedOval" => {
                    [d * 0.5 * (0.65 + 0.35 * taper) * a.cos(), z]
                }
                _ => {
                    [d * 0.5 * taper * a.cos(), z]
                }
            }
        })
        .collect()
}

/// The bail's centre line in its plane: (across, up). Scaled so the bail is `height` tall
/// overall (wire included) and its opening is `depth` wide inside the wire (for the chain).
fn bail_spine_2d(st: &BailState, n: usize) -> Vec<[f64; 2]> {
    // Corners rounded (Chaikin, 3 times) so a thick wire does not fold over itself, then
    // evenly spaced again.
    let mut raw = bail_spine_raw(st, n);
    raw.pop();
    for _ in 0..3 {
        let m = raw.len();
        raw = (0..m)
            .flat_map(|i| {
                let (a, b) = (raw[i], raw[(i + 1) % m]);
                [[0.75 * a[0] + 0.25 * b[0], 0.75 * a[1] + 0.25 * b[1]], [0.25 * a[0] + 0.75 * b[0], 0.25 * a[1] + 0.75 * b[1]]]
            })
            .collect();
    }
    let raw = resample_closed(&raw, n);
    let (mut y, mut z) = ([f64::MAX, f64::MIN], [f64::MAX, f64::MIN]);
    for p in &raw {
        y = [y[0].min(p[0]), y[1].max(p[0])];
        z = [z[0].min(p[1]), z[1].max(p[1])];
    }
    let t = st.thickness;
    let (sy, sz) = ((st.depth + t) / (y[1] - y[0]).max(EPS), (st.height - t).max(EPS) / (z[1] - z[0]).max(EPS));
    let mid = (y[0] + y[1]) / 2.0;
    raw.iter().map(|p| [(p[0] - mid) * sy, t / 2.0 + (p[1] - z[0]) * sz]).collect()
}

/// The smallest bend radius along a closed spine (circle through three neighbours).
fn min_bend_radius(p: &[[f64; 2]]) -> f64 {
    let m = p.len();
    (0..m)
        .map(|i| {
            let (a, b, c) = (p[(i + m - 1) % m], p[i], p[(i + 1) % m]);
            let ab = (b[0] - a[0]).hypot(b[1] - a[1]);
            let bc = (c[0] - b[0]).hypot(c[1] - b[1]);
            let ca = (a[0] - c[0]).hypot(a[1] - c[1]);
            let cross = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs();
            if cross < 1e-12 { f64::INFINITY } else { ab * bc * ca / (2.0 * cross) }
        })
        .fold(f64::INFINITY, f64::min)
}

/// A closed profile resampled to `n` points evenly by length (so no corner is skipped).
fn resample_closed(p: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    let m = p.len();
    let seg = |i: usize| (p[(i + 1) % m][0] - p[i][0]).hypot(p[(i + 1) % m][1] - p[i][1]);
    let total: f64 = (0..m).map(seg).sum();
    let mut out = Vec::with_capacity(n);
    let (mut i, mut acc) = (0usize, 0.0);
    for k in 0..n {
        let target = total * k as f64 / n as f64;
        while i < m - 1 && acc + seg(i) < target {
            acc += seg(i);
            i += 1;
        }
        let t = if seg(i) > 0.0 { ((target - acc) / seg(i)).clamp(0.0, 1.0) } else { 0.0 };
        let (a, b) = (p[i], p[(i + 1) % m]);
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    out
}

fn build_bail_rings(st: &BailState, plane: &Plane, anchor: Vec3, steps: usize) -> Vec<Vec<Vec3>> {
    let spine = bail_spine_2d(st, steps);
    let ux = unit(plane.x);
    let uy = unit(plane.y);
    let uz = unit(plane.normal());
    let h = st.height.max(EPS);
    let mut rings = Vec::with_capacity(steps);
    for i in 0..steps {
        let [yp, zp] = spine[(i + spine.len() - 1) % spine.len()];
        let [y0, z0] = spine[i];
        let [yn, zn] = spine[(i + 1) % spine.len()];
        let p = add(anchor, add(scale(uy, y0), scale(uz, z0)));
        let tan = unit(add(scale(uy, yn - yp), scale(uz, zn - zp)));
        let out_n = unit(cross(ux, tan));
        let frac = (z0 / h).clamp(0.0, 1.0);
        let w = st.width + (st.top_width - st.width) * frac;
        let p2d = resample_closed(&profile_2d(&st.profile, w, st.thickness), 24);
        let (lo, hi) = p2d.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        let ring: Vec<Vec3> = (0..24)
            .map(|j| {
                // The profile is centred on the spine and exactly `thickness` thick.
                let [px, py] = p2d[j];
                let py = (py - (lo + hi) / 2.0) * st.thickness / (hi - lo).max(EPS);
                add(p, add(scale(ux, px), scale(out_n, py)))
            })
            .collect();
        rings.push(ring);
    }
    rings
}






pub(crate) fn bail_creator(e: &Event) -> lamynus_addon_abi::session::Reply {
    let (style, style_label) = match e.text("bl_style", "pear") {
        "rabbit" => ("RabbitEar", "Rabbit Ear"),
        "hidden" => ("HiddenBail", "Hidden"),
        "v" => ("VShape", "V Shape"),
        "oval" => ("TaperedOval", "Tapered Oval"),
        _ => ("StandardPear", "Pear"),
    };
    let (profile, profile_label) = match e.text("bl_profile", "half_round") {
        "flat" => ("Flat", "Flat"),
        "comfort" => ("ComfortFit", "Comfort"),
        "knife" => ("KnifeEdge", "Knife Edge"),
        "round" => ("Round", "Round"),
        _ => ("HalfRound", "Half Round"),
    };
    let height = e.number("bl_height", 8.0).clamp(2.0, 40.0);
    let depth = e.number("bl_depth", 3.0).clamp(1.0, 25.0);
    let req_thickness = e.number("bl_thickness", 1.1).clamp(0.3, 5.0);
    let st = BailState {
        style: style.into(),
        profile: profile.into(),
        height,
        width: e.number("bl_width", 3.2).clamp(0.6, 20.0),
        top_width: e.number("bl_top_width", 4.2).clamp(0.6, 24.0),
        depth,
        // The wire can not be thicker than the bail leaves room for.
        thickness: req_thickness.min(0.4 * height).min(depth).max(0.3),
        pinch: e.number("bl_pinch", 55.0).clamp(20.0, 120.0) / 100.0,
    };
    let min_nonadj_clearance = |sp: &[[f64; 2]], thick: f64| -> f64 {
        let m = sp.len();
        let mut acc = vec![0.0; m + 1];
        for i in 0..m {
            let a = sp[i];
            let b = sp[(i + 1) % m];
            acc[i + 1] = acc[i] + (b[0] - a[0]).hypot(b[1] - a[1]);
        }
        let total = acc[m];
        let skip = (2.2 * thick).max(0.8);
        let mut best = f64::INFINITY;
        for i in 0..m {
            for j in (i + 1)..m {
                let arc_d = (acc[j] - acc[i]).min(total - (acc[j] - acc[i]));
                if arc_d < skip {
                    continue;
                }
                let d = (sp[j][0] - sp[i][0]).hypot(sp[j][1] - sp[i][1]);
                if d < best {
                    best = d;
                }
            }
        }
        best
    };
    // B12: Keep a strict >= 0.30 mm castable wire floor (matching lamynus_addon.toml min = 0.3).
    // Refuse if geometry would require wire < 0.30 mm; otherwise note any reduction explicitly.
    let mut st = st;
    let mut bail_too_tight = false;
    for _ in 0..8 {
        let sp = bail_spine_2d(&st, 64);
        let r = min_bend_radius(&sp);
        let clr = min_nonadj_clearance(&sp, st.thickness);
        let max_t = (1.75 * r).min(0.90 * clr);
        if st.thickness <= max_t + 1e-4 {
            bail_too_tight = false;
            break;
        }
        if max_t < 0.30 - 1e-4 {
            bail_too_tight = true;
            break;
        }
        st.thickness = max_t.max(0.30);
    }
    let wire_note = if st.thickness < req_thickness - 0.01 {
        format!(
            ". Wire reduced from {} to {} mm to avoid self-intersection",
            fmt(req_thickness),
            fmt(st.thickness)
        )
    } else {
        String::new()
    };
    let n = unit(e.plane.normal());
    // On the selected pendant: the middle of its top along the CPlane normal, sunk half a wire
    // into it so the two join; else at the CPlane origin.
    let anchor = if e.selection.is_empty() {
        e.plane.origin
    } else {
        let [lo, hi] = selection_bbox(&e.selection, e.plane.origin);
        let corners = (0..8).map(|k| [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }]);
        let top = corners.map(|c| dot(sub(c, e.plane.origin), n)).fold(f64::MIN, f64::max);
        let c = bbox_center([lo, hi]);
        add(c, scale(n, top - dot(sub(c, e.plane.origin), n) - st.thickness / 2.0))
    };
    built(e, "Bail Creator", "select the pendant (optional)", || {
        let loops: Vec<Vec<Vec<Vec3>>> = if st.style == "RabbitEar" {
            // Two loops side by side, 0.1 mm apart: two closed shells (overlapping loops would
            // leave internal faces), both standing on the pendant.
            let ux = unit(e.plane.x);
            let shift = st.width.max(st.top_width) / 2.0 + 0.05;
            vec![
                build_bail_rings(&st, &e.plane, add(anchor, scale(ux, -shift)), 48),
                build_bail_rings(&st, &e.plane, add(anchor, scale(ux, shift)), 48),
            ]
        } else {
            vec![build_bail_rings(&st, &e.plane, anchor, 64)]
        };
        let mut body = Mesh::default();
        for rings in &loops {
            body.append(&loft_closed_rings(rings, true));
        }
        if bail_too_tight {
            return Err("bail loop is too tight for the wire thickness — increase Opening Depth or reduce Height/Thickness".into());
        }
        if body.triangles.is_empty() {
            return Err("no bail for these values".into());
        }
        if matches!(e.input, lamynus_addon_abi::session::Input::Enter) && super::has_self_intersection(&body) {
            return Err("bail wire self-intersects for these dimensions — increase Opening Depth or reduce Height/Thickness".into());
        }
        // Each loop is an Lamynus solid through its rings (the mesh stays as display).
        let name = format!("Bail {}", st.style);
        let solids = loops
            .iter()
            .map(|rings| {
                let shown = loft_closed_rings(rings, true).geo(&name, None, None);
                super::body::pipe_with(rings, true, true, super::body::KINK_DEG, false, shown)
            })
            .collect::<Option<Vec<Geo>>>()
            .ok_or("bail surfaces")?;
        Ok((
            solids,
            format!(
                "{style_label} / {profile_label}, height {} mm, opening {} mm, wire {} mm{wire_note}",
                fmt(st.height),
                fmt(st.depth),
                fmt(st.thickness)
            ),
        ))
    })
}
