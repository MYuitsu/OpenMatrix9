// SPDX-License-Identifier: LGPL-2.1-or-later
//! **Clayoo Ring** and **Clayoo Signet Ring** for TSClay: a ring made as a SubD control cage
//! (quads only, closed like a torus), the way Clayoo builds it, with its panel of sizes.
//!
//! The finger rail lies in the Front view (world XZ) around the origin, the ring axis is world
//! Y and the top of the ring is +Z (the Matrix habit). The cage of Clayoo Ring has the same
//! points as Clayoo's: `Segments` stations around the finger, each a section loop of
//! `Inner`, `Right`, `Outer` and `Left` segments; inner points lie on the finger circle and
//! outer points `Height` further out. The result stays a cage: Lamynus shows it smooth with the
//! cage over it (Smooth Toggle / Tab shows the box cage), and its points, edges and faces are
//! moved with the T-Splines manipulator.
use super::*;
use std::f64::consts::PI;

pub const CLAY_RING: &str = "TSClayRing";
pub const CLAY_SIGNET: &str = "TSClaySignetRing";

const AXIS: Vec3 = [0.0, 1.0, 0.0];

/// Inner diameter of a US size as Clayoo lists it (size 7 = 17.35 mm, 0.8128 mm a size).
pub fn us_diameter(size: f64) -> f64 {
    17.35 + (size - 7.0) * 0.8128
}

/// The finger diameter from the panel: a listed US size, or the Diameter typed in.
fn diameter(e: &Event, p: &str) -> f64 {
    let size = e.text(&format!("{p}_size"), "7");
    match size.parse::<f64>() {
        Ok(s) => us_diameter(s),
        Err(_) => e.number(&format!("{p}_diameter"), 17.35),
    }
    .clamp(5.0, 40.0)
}

fn count(e: &Event, key: &str, default: f64, lo: f64, hi: f64) -> usize {
    e.number(key, default).round().clamp(lo, hi) as usize
}

/// One station of the cage around the finger: where the section's inner and outer middle
/// points are, and the half widths across the ring there.
#[derive(Clone, Copy, Debug)]
struct Station {
    inner: Vec3,
    outer: Vec3,
    half_in: f64,
    half_out: f64,
}

/// Section loop counts: inner (along the finger), right side, outer, left side.
#[derive(Clone, Copy, Debug)]
pub struct Segs {
    pub inner: usize,
    pub right: usize,
    pub outer: usize,
    pub left: usize,
}

/// A section's points, counter-clockwise seen along the run: along the inner face from left
/// (-Y) to right, up the right side, back along the outer face, down the left side.
fn section(s: &Station, n: Segs) -> Vec<Vec3> {
    let lerp = |a: Vec3, b: Vec3, t: f64| add(a, scale(sub(b, a), t));
    let in_l = add(s.inner, scale(AXIS, -s.half_in));
    let in_r = add(s.inner, scale(AXIS, s.half_in));
    let out_l = add(s.outer, scale(AXIS, -s.half_out));
    let out_r = add(s.outer, scale(AXIS, s.half_out));
    let mut pts = Vec::with_capacity(n.inner + n.right + n.outer + n.left);
    for k in 0..n.inner {
        pts.push(lerp(in_l, in_r, k as f64 / n.inner as f64));
    }
    for k in 0..n.right {
        pts.push(lerp(in_r, out_r, k as f64 / n.right as f64));
    }
    for k in 0..n.outer {
        pts.push(lerp(out_r, out_l, k as f64 / n.outer as f64));
    }
    for k in 0..n.left {
        pts.push(lerp(out_l, in_l, k as f64 / n.left as f64));
    }
    pts
}

fn cage(stations: &[Station], n: Segs) -> Poly {
    let rows: Vec<Vec<Vec3>> = stations.iter().map(|s| section(s, n)).collect();
    finalize(&subd::grid(&rows, true, true))
}

/// Direction from the ring's centre to the finger at angle `t` (0 = top, toward +X).
fn dir(t: f64) -> Vec3 {
    [t.sin(), 0.0, t.cos()]
}

/// Top (cos = 1), middle (cos = 0) and bottom (cos = -1) values blended smoothly around.
fn around(top: f64, middle: f64, bottom: f64, t: f64) -> f64 {
    let c = t.cos();
    middle + (top - bottom) / 2.0 * c + ((top + bottom) / 2.0 - middle) * c * c
}

/// Clayoo Ring's cage: finger radius `r`, `segments` stations; width and height blend from
/// the top through the middle (sides) to the bottom.
pub fn ring_cage(r: f64, segments: usize, n: Segs, width: [f64; 3], height: [f64; 3]) -> Poly {
    let stations: Vec<Station> = (0..segments)
        .map(|k| {
            let t = TAU * k as f64 / segments as f64;
            let w = around(width[0], width[1], width[2], t).max(0.05);
            let h = around(height[0], height[1], height[2], t).max(0.05);
            Station {
                inner: scale(dir(t), r),
                outer: scale(dir(t), r + h),
                half_in: w / 2.0,
                half_out: w / 2.0,
            }
        })
        .collect();
    cage(&stations, n)
}

/// Clayoo Signet Ring's measures (mm).
#[derive(Clone, Copy, Debug)]
pub struct Signet {
    pub r: f64,
    pub seal_width: f64,
    pub seal_depth: f64,
    pub corner_width: f64,
    pub corner_depth: f64,
    pub top_width: f64,
    pub top_thickness: f64,
    pub shoulder_width: f64,
    pub shoulder_thickness: f64,
    pub middle_width: f64,
    pub middle_thickness: f64,
    pub bottom_width: f64,
    pub bottom_thickness: f64,
}

/// The signet's section counts: the seal's chamfered corners need two outer segments on
/// each half.
pub const SIGNET_SEGS: Segs = Segs { inner: 4, right: 2, outer: 4, left: 2 };

/// Clayoo Signet Ring's cage, 16 stations. On top the seal: a flat face `Seal Width` across
/// the ring and `Seal Depth` along it, its corners cut `Corner Width` × `Corner Depth`, at
/// `Shoulder Thickness` above the finger's top; under its edge a straight rim `Top Thickness`
/// high and `Top Width` wide. Then the shoulders, the middle (sides) and the bottom, each
/// with its width and thickness.
pub fn signet_cage(g: &Signet) -> Poly {
    let r = g.r;
    let half_d = (g.seal_depth / 2.0).max(0.5);
    let half_w = (g.seal_width / 2.0).max(0.5);
    let cw = g.corner_width.clamp(0.0, half_w * 0.9);
    let cd = g.corner_depth.clamp(0.0, half_d * 0.9);
    let z_seal = r + g.shoulder_thickness.max(g.top_thickness + 0.2);
    let z_rim = z_seal - g.top_thickness.clamp(0.05, z_seal - r * 0.2);
    // Shoulder: just past the seal's edge, out by the shoulder thickness.
    let ro = r + g.shoulder_thickness;
    let t_sh = ((half_d + 1.0) / ro).clamp(-1.0, 1.0).asin().clamp(40f64.to_radians(), 100f64.to_radians());
    let t_mid = (t_sh + PI) / 2.0;
    let at = |t: f64| scale(dir(t), r);
    let radial = |t: f64, thick: f64, w: f64| Station {
        inner: at(t),
        outer: scale(dir(t), r + thick),
        half_in: w / 2.0,
        half_out: w / 2.0,
    };
    let under = g.shoulder_width / 2.0;
    let flat = |x: f64, z: f64, half: f64, t_in: f64| Station {
        inner: at(t_in),
        outer: [x, 0.0, z],
        half_in: under.min(half),
        half_out: half,
    };
    let rim_half = (g.top_width / 2.0 - cw).max(0.25);
    let mix = |a: f64, b: f64| (a + b) / 2.0;
    let mut right = vec![
        flat(half_d - cd, z_seal, half_w, t_sh * 0.45),
        flat(half_d, z_seal, half_w - cw, t_sh * 0.62),
        flat(half_d, z_rim, rim_half, t_sh * 0.8),
        radial(t_sh, g.shoulder_thickness, g.shoulder_width),
        radial(
            mix(t_sh, t_mid),
            mix(g.shoulder_thickness, g.middle_thickness),
            mix(g.shoulder_width, g.middle_width),
        ),
        radial(t_mid, g.middle_thickness, g.middle_width),
        radial(
            mix(t_mid, PI),
            mix(g.middle_thickness, g.bottom_thickness),
            mix(g.middle_width, g.bottom_width),
        ),
    ];
    let top = flat(0.0, z_seal, half_w, 0.0);
    let bottom = radial(PI, g.bottom_thickness, g.bottom_width);
    let mirror = |s: &Station| Station {
        inner: [-s.inner[0], s.inner[1], s.inner[2]],
        outer: [-s.outer[0], s.outer[1], s.outer[2]],
        ..*s
    };
    let left: Vec<Station> = right.iter().rev().map(mirror).collect();
    let mut stations = vec![top];
    stations.append(&mut right);
    stations.push(bottom);
    stations.extend(left);
    cage(&stations, SIGNET_SEGS)
}

/// The seal of a signet stays a flat table with crisp edges, as in Clayoo: the edges round
/// the cage's top face set (every point at the seal's height) are fully sharp. Without
/// them the smooth surface rounds the seal into a bump and the signet looks like a ring.
pub fn signet_sharpness(p: &Poly) -> Sharpness {
    let top = p.verts.iter().map(|v| v[2]).fold(f64::NEG_INFINITY, f64::max);
    let on_seal = |i: u32| (p.verts[i as usize][2] - top).abs() < 1e-6;
    let mut seal_faces = BTreeMap::<Edge, (usize, usize)>::new();
    for f in &p.faces {
        let whole = f.iter().all(|&i| on_seal(i));
        for k in 0..f.len() {
            let e = edge(f[k], f[(k + 1) % f.len()]);
            let slot = seal_faces.entry(e).or_default();
            if whole {
                slot.0 += 1;
            } else {
                slot.1 += 1;
            }
        }
    }
    let mut s = Sharpness::default();
    for (e, (inside, outside)) in seal_faces {
        if inside > 0 && outside > 0 && on_seal(e.0) && on_seal(e.1) {
            s.edges.insert(e, 10.0);
        }
    }
    s
}

/// The preview: the smooth ring (three Catmull–Clark steps) and its cage wire.
fn preview(p: &Poly, name: &str) -> Vec<Geo> {
    preview_sharp(p, name, &Sharpness::default())
}

fn preview_sharp(p: &Poly, name: &str, sharp: &Sharpness) -> Vec<Geo> {
    let smooth = finalize(&sharpen::subdivide(p, 3, sharp));
    let mut geo = vec![smooth.to_mesh().geo(name, None, None)];
    geo.extend(wire(p));
    geo
}

fn run(e: &Event, label: &str, p: Poly, what: String) -> Reply {
    run_sharp(e, label, p, what, Sharpness::default())
}

fn run_sharp(e: &Event, label: &str, p: Poly, what: String, sharp: Sharpness) -> Reply {
    if matches!(e.input, Input::Enter) {
        let faces = p.faces.len();
        return Reply::finish(vec![out_geo_sharp(&p, 0, label, &sharp)])
            .say(format!("{label}: {what}, {faces} cage faces"));
    }
    let (key, id, label_width, width) = if e.command == CLAY_RING {
        ("clr_top_width", "sdr_top_width", "Top width", e.number("clr_top_width", 4.0))
    } else {
        ("cls_seal_width", "sds_seal_width", "Seal width", e.number("cls_seal_width", 15.0))
    };
    let top = p.verts.iter().copied().max_by(|a,b| a[2].total_cmp(&b[2]).then(a[1].total_cmp(&b[1]))).unwrap();
    let state = json!({"can_accept":true, "builder_handles":[{
        "id":id,"key":key,"label":label_width,"pos":top,"axis":AXIS,"value":width,
        "min":0.1,"max":50.0,"scale":2.0,"color":[255,190,50],"kind":"arrow"
    }]});
    Reply::ask(format!("{label}: {what}. Adjust in the panel, Enter (OK) to create"), state)
        .want(Want::Objects)
        .preview(preview_sharp(&p, label, &sharp))
}

// Only use an explicitly selected finger circle, in world millimetres.
fn finger_rail(e: &Event) -> Result<Option<(Vec3, f64)>, String> {
    let mut rail = None;
    for item in &e.selection {
        if item.kind != "curve" || !item.closed { continue; }
        let Some(Geo::Circle { center, radius, x, y }) = &item.exact else {
            if item.name.eq_ignore_ascii_case("Ring Rail") {
                return Err("Select a circular Ring Rail".into());
            }
            continue;
        };
        if dot(unit(cross(*x, *y)), AXIS).abs() < 0.999 || !radius.is_finite() || *radius <= 0.0 {
            return Err("Select a circular Ring Rail in the Front plane".into());
        }
        if rail.replace((*center, 2.0 * radius)).is_some() {
            return Err("Select only one Ring Rail".into());
        }
    }
    Ok(rail)
}

pub fn clay_ring(e: &Event) -> Reply {
    let (center, d) = match finger_rail(e) {
        Ok(rail) => rail.unwrap_or_else(|| ([0.; 3], diameter(e, "clr"))),
        Err(reason) => return Reply::ask("Ring Rail", json!({})).refuse(reason),
    };
    let segments = count(e, "clr_segments", 16.0, 4.0, 64.0);
    let n = Segs {
        outer: count(e, "clr_outer_segments", 3.0, 1.0, 12.0),
        inner: count(e, "clr_inner_segments", 3.0, 1.0, 12.0),
        left: count(e, "clr_left_segments", 2.0, 1.0, 8.0),
        right: count(e, "clr_right_segments", 2.0, 1.0, 8.0),
    };
    let w = |k: &str| e.number(&format!("clr_{k}_width"), 4.0);
    let h = |k: &str| e.number(&format!("clr_{k}_height"), 1.7);
    let width = [w("top"), w("middle"), w("bottom")];
    let height = [h("top"), h("middle"), h("bottom")];
    let mut p = ring_cage(d / 2.0, segments, n, width, height);
    for point in &mut p.verts { *point = add(*point, center); }
    run(
        e,
        "TSClay Ring",
        p,
        format!("Ø {} mm, top {} × {} mm", fmt(d), fmt(width[0]), fmt(height[0])),
    )
}

pub fn clay_signet(e: &Event) -> Reply {
    let (center, d) = match finger_rail(e) {
        Ok(rail) => rail.unwrap_or_else(|| ([0.; 3], diameter(e, "cls"))),
        Err(reason) => return Reply::ask("Ring Rail", json!({})).refuse(reason),
    };
    let n = |k: &str, v: f64| e.number(&format!("cls_{k}"), v);
    let g = Signet {
        r: d / 2.0,
        seal_width: n("seal_width", 15.0),
        seal_depth: n("seal_depth", 15.0),
        corner_width: n("corner_width", 2.25),
        corner_depth: n("corner_depth", 2.266),
        top_width: n("top_width", 15.0),
        top_thickness: n("top_thickness", 1.0),
        shoulder_width: n("shoulder_width", 8.0),
        shoulder_thickness: n("shoulder_thickness", 3.0),
        middle_width: n("middle_width", 4.0),
        middle_thickness: n("middle_thickness", 2.0),
        bottom_width: n("bottom_width", 4.0),
        bottom_thickness: n("bottom_thickness", 2.0),
    };
    let mut p = signet_cage(&g);
    for point in &mut p.verts { *point = add(*point, center); }
    let sharp = signet_sharpness(&p);
    run_sharp(
        e,
        "TSClay Signet Ring",
        p,
        format!("Ø {} mm, seal {} × {} mm", fmt(d), fmt(g.seal_width), fmt(g.seal_depth)),
        sharp,
    )
}
