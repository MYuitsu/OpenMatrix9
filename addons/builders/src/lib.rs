// SPDX-License-Identifier: LGPL-2.1-or-later
//! The Matrix-style **Builder** menu for Lamynus: eternity band, signet, SubD signet, SubD
//! ring, text on curve, raised band, award ring top, rope, jump ring, knots (grid and
//! freeform), pattern and nautilus builders, mill work along curves and over areas.
//!
//! Rings follow the Matrix habit: the finger rail lies in the Front view (world XZ) around
//! the origin, the ring axis is world Y and the top of the ring is +Z.
#![allow(clippy::too_many_arguments)]
use lamynus_addon_abi::session::{
    Event, Geo, Input, Interactive, Reply, Selected, Vec3, Want, add, fmt, scale, cross, dist, dot, norm, sub, unit,
};
use lamynus_addon_geom::gems::Gem;
use lamynus_addon_geom::mesh::{self, Frame, Mesh};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::f64::consts::{PI, TAU};

use lamynus_addon_geom::shapes;
mod admin_gem;
mod body;
mod extra;
mod gallery;
pub mod fonts;
mod knots;
mod solid_knot;
mod patterns;
mod rings;
mod text_rope;

pub use knots::{lissajous, weave, weave_all};
pub use patterns::{nautilus_matrices, pattern_matrices, pattern_matrices_for};
pub use rings::{around_circle, award_top, signet_band, size_list};
pub use text_rope::{rope_strands, text_along};

pub const ETERNITY: &str = "BuilderEternity";
pub const SIGNET: &str = "BuilderSignet";
pub const SUBD_SIGNET: &str = "ClayooCreationSignetRing";
pub const SUBD_RING: &str = "ClayooCreationRing";
pub const TEXT_ON_CURVE: &str = "TextOnCurve";
pub const RAISED: &str = "BuilderRaised";
pub const AWARD: &str = "BuilderAwardRingBuilder";
pub const ROPE: &str = "Builder_Rope";
pub const JUMP: &str = "BuilderJump";
pub const FREEFORM_KNOT: &str = "BuilderFreeFormKnot";
pub const KNOT: &str = "BuilderKnot";
pub const PATTERN: &str = "BuilderPatternBuilder";
pub const NAUTILUS: &str = "BuilderNautilusBuilder";
pub const MILL_WORK: &str = "BuilderMillWork";
pub const MILL_AREA: &str = "BuilderMillArea";
pub const MILL_WORK_C: &str = "BuilderMillWorkC";

pub const BAIL_CREATOR: &str = "BuilderBailCreator";
pub const GALLERY: &str = "BuilderGallery";

pub struct Builders;

impl Interactive for Builders {
    const SESSION_COMMANDS: &'static [&'static str] = &[
        ETERNITY,
        SIGNET,
        SUBD_SIGNET,
        SUBD_RING,
        TEXT_ON_CURVE,
        RAISED,
        AWARD,
        ROPE,
        JUMP,
        FREEFORM_KNOT,
        KNOT,
        PATTERN,
        NAUTILUS,
        MILL_WORK,
        MILL_AREA,
        MILL_WORK_C,
        BAIL_CREATOR,
        GALLERY,
    ];
    fn step(e: &Event) -> Result<Reply, String> {
        let rail_builder = matches!(e.command.as_str(), ETERNITY | SIGNET);
        let rail = rail_builder.then(|| selected_ring_rail(e)).flatten();
        if rail_builder && rail.is_none() && e.flag("_lamynus_wait_for_start", false) {
            return Ok(Reply::ask(
                "Choose a ring size, then click Start",
                json!({"awaiting_start": true, "can_accept": false, "builder_handles": []}),
            ).want(Want::Objects));
        }
        let mut reply = match e.command.as_str() {
            ETERNITY => rings::eternity(e),
            SIGNET => rings::signet(e),
            SUBD_SIGNET => rings::clayoo_signet(e),
            SUBD_RING => rings::subd_ring(e),
            TEXT_ON_CURVE => text_rope::text_on_curve(e),
            RAISED => rings::raised(e),
            AWARD => rings::award(e),
            ROPE => text_rope::rope(e),
            JUMP => text_rope::jump_ring(e),
            FREEFORM_KNOT => knots::freeform_knot(e),
            KNOT => knots::grid_knot(e),
            PATTERN => patterns::pattern(e),
            NAUTILUS => patterns::nautilus(e),
            MILL_WORK | MILL_WORK_C => patterns::mill_work(e),
            BAIL_CREATOR => extra::bail_creator(e),
            GALLERY => gallery::gallery(e),
            MILL_AREA => patterns::mill_area(e),
            other => return Err(format!("unknown command {other}")),
        };
        if !matches!(e.input, Input::Enter) && reply.state.is_object() {
            if let Some(radius) = rail {
                reply.state["ring_diameter"] = json!(radius * 2.);
            }
            if e.command == NAUTILUS && e.text("nau_mode","auto") == "auto" {
                reply.state["circle_driven"] = json!(curves(e).iter().any(|s| s.closed && s.points.len() >= 3));
            }
        }
        if matches!(e.command.as_str(), TEXT_ON_CURVE | RAISED | AWARD)
            && !matches!(e.input, Input::Enter) && reply.state.is_object()
        {
            // Send family names only, never file paths or font data.
            let families: std::collections::BTreeSet<_> = fonts::installed().iter()
                .map(|face| face.family.as_str()).collect();
            reply.state["font_families"] = json!(families);
        }
        Ok(reply)
    }
}

/// Interactive viewport handle metadata passed via `reply.state["builder_handles"]`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandleSpec {
    pub id: String,
    pub key: String,
    pub label: String,
    pub pos: Vec3,
    pub axis: Vec3,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub scale: f64,
    pub color: [u8; 3],
    pub kind: &'static str,
}

pub(crate) struct BuiltReply {
    pub create: Vec<Geo>,
    pub preview_extra: Vec<Geo>,
    pub summary: String,
    pub handles: Vec<HandleSpec>,
    pub delete: Vec<String>,
}

/// Inner diameter (mm) of a ring size: US/Canada sizes, ISO circumference, or mm diameter.
pub fn inner_diameter(system: &str, size: f64) -> f64 {
    match system {
        "diameter" => size,
        // ISO 8653: the size is the inner circumference in mm.
        "iso" => size / PI,
        _ => 11.63 + 0.8128 * size,
    }
}

pub(crate) fn ring_radius(e: &Event, p: &str) -> f64 {
    inner_diameter(
        e.text(&format!("{p}_size_system"), "us"),
        e.number(&format!("{p}_ring_size"), 7.0),
    ) / 2.0
}

/// Detects a selected Ring Rail (closed circular curve around the origin in XZ or XY) so F6
/// on a Ring Rail or pre-selecting a Ring Rail adopts its finger radius automatically.
pub(crate) fn selected_ring_rail(e: &Event) -> Option<f64> {
    for s in curves(e) {
        if !s.closed || s.points.len() < 16 {
            continue;
        }
        let n = s.points.len() as f64;
        let center = scale(
            s.points.iter().fold([0.0; 3], |a, &p| add(a, p)),
            1.0 / n,
        );
        if center[0].abs() > 0.5 || center[1].abs() > 0.5 || center[2].abs() > 0.5 {
            continue;
        }
        let radii: Vec<f64> = s
            .points
            .iter()
            .map(|&p| ((p[0] - center[0]).powi(2) + (p[1] - center[1]).powi(2) + (p[2] - center[2]).powi(2)).sqrt())
            .collect();
        let mean = radii.iter().sum::<f64>() / radii.len() as f64;
        if !(4.0..=30.0).contains(&mean) {
            continue;
        }
        let max_dev = radii.iter().map(|r| (r - mean).abs()).fold(0.0, f64::max);
        let y_spread = s.points.iter().map(|p| (p[1] - center[1]).abs()).fold(0.0, f64::max);
        let z_spread = s.points.iter().map(|p| (p[2] - center[2]).abs()).fold(0.0, f64::max);
        if max_dev <= 0.15 && (y_spread <= 0.15 || z_spread <= 0.15) {
            return Some(mean);
        }
    }
    None
}

/// The point on the finger circle at angle `t` (0 = top, +Z; turning toward +X) and the
/// outward direction there.
pub(crate) fn on_rail(r: f64, t: f64) -> (Vec3, Vec3) {
    let n = [t.sin(), 0.0, t.cos()];
    (scale(n, r), n)
}

pub(crate) const AXIS: Vec3 = [0.0, 1.0, 0.0];

/// A closed band: around the finger circle of radius `r`, the section at angle `t` is
/// `section(t)`: points `(across, out)` (across along the ring axis, out from the finger),
/// counter-clockwise seen along the run.
pub fn band(r: f64, steps: usize, section: &dyn Fn(f64) -> Vec<[f64; 2]>) -> Option<Mesh> {
    let rings: Vec<Vec<Vec3>> = (0..steps)
        .map(|k| {
            let t = TAU * k as f64 / steps as f64;
            let (c, n) = on_rail(r, t);
            section(t)
                .iter()
                .map(|q| add(c, add(scale(AXIS, q[0]), scale(n, q[1]))))
                .collect()
        })
        .collect();
    mesh::loft_rings(&rings, true)
}

/// A profile shape `(across, out)` of `width` × `thickness`, counter-clockwise.
pub fn profile(kind: &str, width: f64, thickness: f64) -> Vec<[f64; 2]> {
    let (w, h) = (width / 2.0, thickness);
    let n = 16;
    match kind {
        // Flat inside, half-round outside.
        "d" => {
            let mut p = vec![[w, 0.0]];
            for k in 0..=n {
                let a = PI * k as f64 / n as f64;
                p.push([w * a.cos(), h * a.sin()]);
            }
            p.push([-w, 0.0]);
            p.dedup();
            p
        }
        // Comfort fit: rounded inside and outside.
        "comfort" => {
            let mut p = Vec::new();
            for k in 0..2 * n {
                let a = TAU * k as f64 / (2 * n) as f64;
                let (c, s) = (a.cos(), a.sin());
                let out = if s >= 0.0 {
                    h * (0.15 + 0.85 * s)
                } else {
                    h * 0.15 * (1.0 + s)
                };
                p.push([w * c.signum() * c.abs().powf(0.6), out]);
            }
            p
        }
        // Knife edge: a ridge along the top.
        "knife" => vec![[w, 0.0], [w, h * 0.4], [0.0, h], [-w, h * 0.4], [-w, 0.0]],
        // Beveled / Euro shank edge.
        "bevel" => {
            let b = (w.min(h) * 0.28).max(0.05);
            vec![
                [w - b, 0.0],
                [w, b],
                [w, h - b],
                [w - b, h],
                [-w + b, h],
                [-w, h - b],
                [-w, b],
                [-w + b, 0.0],
            ]
        }
        // Oval / round wire.
        "round" => (0..2 * n)
            .map(|k| {
                let a = TAU * k as f64 / (2 * n) as f64;
                [w * a.cos(), h / 2.0 + h / 2.0 * a.sin()]
            })
            .collect(),
        _ => vec![[w, 0.0], [w, h], [-w, h], [-w, 0.0]],
    }
}

pub(crate) fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn built_with(
    e: &Event,
    label: &str,
    ask: &str,
    make: impl FnOnce() -> Result<BuiltReply, String>,
) -> Reply {
    match make() {
        Ok(b) if !b.create.is_empty() => {
            if matches!(e.input, Input::Enter) {
                let mut r = Reply::finish(b.create).say(format!("{label}: {}", b.summary));
                r.delete = b.delete;
                r
            } else {
                let mut preview = b.create;
                preview.extend(b.preview_extra);
                Reply::ask(
                    format!("{label}: {}. Adjust in the builder, Enter to create", b.summary),
                    json!({
                        "builder_handles": b.handles,
                        "can_accept": true,
                    }),
                )
                .want(Want::Objects)
                .preview(preview)
            }
        }
        Ok(b) => {
            let mut r = Reply::ask(
                format!("{label}: {ask}"),
                json!({ "builder_handles": [], "can_accept": false }),
            )
            .want(Want::Objects);
            if !b.preview_extra.is_empty() {
                r = r.preview(b.preview_extra);
            }
            if matches!(e.input, Input::Enter) {
                r.refuse(format!("{label}: nothing to create"))
            } else {
                r
            }
        }
        Err(why) => {
            let r = Reply::ask(
                format!("{label}: {ask}"),
                json!({ "builder_handles": [], "can_accept": false }),
            )
            .want(Want::Objects);
            if matches!(e.input, Input::Enter) {
                r.refuse(format!("{label}: {why}"))
            } else {
                r
            }
        }
    }
}

pub(crate) fn curves(e: &Event) -> Vec<&Selected> {
    e.selection
        .iter()
        .filter(|s| s.kind == "curve" && s.points.len() >= 2)
        .collect()
}

pub(crate) fn stone(g: &Gem, f: &Frame, source: &str, material: &str) -> Geo {
    g.mesh()
        .placed(f)
        .geo(&g.name(), Some(g.record(f, source, material)), None)
}

/// For tests.
pub fn mesh_of(g: &Geo) -> Mesh {
    match g {
        Geo::Mesh {
            vertices,
            triangles,
            ..
        } => Mesh {
            vertices: vertices.clone(),
            triangles: triangles.clone(),
        },
        Geo::Brep { display: Some(mesh), .. } => mesh_of(mesh),
        _ => Mesh::default(),
    }
}

/// For `fmt` convenience in tests.
pub fn format_mm(v: f64) -> String {
    fmt(v)
}

fn built(
    e: &Event,
    label: &str,
    ask: &str,
    make: impl FnOnce() -> Result<(Vec<Geo>, String), String>,
) -> Reply {
    if matches!(e.input, Input::Hover { .. }) {
        return Reply::ask(format!("{label}: {ask}"), e.state.clone()).want(Want::Objects);
    }
    match make() {
        Ok((geo, what)) if !geo.is_empty() => {
            if matches!(e.input, Input::Enter) {
                Reply::finish(geo).say(format!("{label}: {what}"))
            } else {
                Reply::ask(
                    format!("{label}: {what}. Adjust in the builder, Enter to create"),
                    json!({}),
                )
                .want(Want::Objects)
                .preview(geo)
            }
        }
        Ok((_, why)) | Err(why) => {
            let r = Reply::ask(format!("{label}: {ask}"), json!({})).want(Want::Objects);
            // Always show parameter/geometry errors immediately on the BUILDERS panel (before Enter)
            // so the user sees why there is no preview; only suppress selection prompts on Start.
            let is_select_prompt = why.starts_with("select ") || why.starts_with("choose ");
            if matches!(e.input, Input::Enter) || !is_select_prompt {
                r.refuse(format!("{label}: {why}"))
            } else {
                r
            }
        }
    }
}

/// A recognized Ring Rail (either labeled "Ring Rail" or a closed circular curve in the Front
/// plane around the ring axis Y with radius 4..=20 mm).
#[derive(Clone, Debug)]
pub struct RingRail {
    pub center: Vec3,
    pub diameter: f64,
    pub id: String,
    pub is_custom: bool,
}

fn curve_perimeter_and_centroid(pts: &[Vec3]) -> (f64, Vec3) {
    let n = pts.len();
    if n == 0 {
        return (0.0, [0.0; 3]);
    }
    let mut c = [0.0; 3];
    let mut perim = 0.0;
    for i in 0..n {
        c = add(c, pts[i]);
        perim += dist(pts[i], pts[(i + 1) % n]);
    }
    (perim, scale(c, 1.0 / n as f64))
}

pub(crate) fn is_ring_rail(s: &Selected) -> Option<RingRail> {
    if s.kind != "curve" || !s.closed {
        return None;
    }
    if s.name.eq_ignore_ascii_case("Ring Rail") {
        if let Some(Geo::Circle { center, radius, .. }) = s.exact {
            if radius.is_finite() && radius > 0.5 {
                return Some(RingRail {
                    center,
                    diameter: 2.0 * radius,
                    id: s.id.clone(),
                    is_custom: false,
                });
            }
        }
        if s.points.len() >= 3 {
            let (perim, c) = curve_perimeter_and_centroid(&s.points);
            if perim > PI {
                return Some(RingRail {
                    center: c,
                    diameter: perim / PI,
                    id: s.id.clone(),
                    is_custom: true,
                });
            }
        }
    }
    if let Some(Geo::Circle { center, x, y, radius, .. }) = s.exact {
        let n = cross(x, y);
        if norm(n) > 1e-9 && dot(unit(n), AXIS).abs() > 0.999 && (4.0..=20.0).contains(&radius) {
            return Some(RingRail {
                center,
                diameter: 2.0 * radius,
                id: s.id.clone(),
                is_custom: false,
            });
        }
    }
    if s.points.len() >= 8 {
        if let Some((c, n)) = shapes::loop_plane(&s.points) {
            if dot(n, AXIS).abs() > 0.999 {
                let mut r_min = f64::MAX;
                let mut r_max = 0.0f64;
                let mut r_sum = 0.0;
                for &p in &s.points {
                    let r = dist(p, c);
                    r_min = r_min.min(r);
                    r_max = r_max.max(r);
                    r_sum += r;
                }
                let r_mean = r_sum / s.points.len() as f64;
                if r_min > 1e-6 && r_max / r_min < 1.02 && (4.0..=20.0).contains(&r_mean) {
                    return Some(RingRail {
                        center: c,
                        diameter: 2.0 * r_mean,
                        id: s.id.clone(),
                        is_custom: false,
                    });
                }
            }
        }
    }
    None
}

pub(crate) fn ring_rail_of(e: &Event) -> Result<Option<RingRail>, String> {
    let rails: Vec<RingRail> = e.selection.iter().filter_map(is_ring_rail).collect();
    match rails.len() {
        0 => Ok(None),
        1 => Ok(Some(rails.into_iter().next().unwrap())),
        _ => Err("More than one Ring Rail found — select one".into()),
    }
}

/// Fast early-exit triangle-triangle self-intersection check (3D spatial hash grid).
/// Used as a final Enter-only gate on Knot, Freeform Knot, and Bail so no SI mesh is committed.
fn seg_tri_hit_fast(p0: Vec3, p1: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let eps = 1e-7;
    let d = sub(p1, p0);
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let inv = 1.0 / det;
    let s = sub(p0, a);
    let u = inv * dot(s, h);
    if u < eps || u > 1.0 - eps {
        return false;
    }
    let q = cross(s, e1);
    let v = inv * dot(d, q);
    if v < eps || u + v > 1.0 - eps {
        return false;
    }
    let t = inv * dot(e2, q);
    t > eps && t < 1.0 - eps
}

pub(crate) fn has_self_intersection(m: &Mesh) -> bool {
    if m.triangles.len() < 4 {
        return false;
    }
    let b = m.bbox();
    let diag = dist(b[0], b[1]).max(1.0);
    let cell = (diag / 24.0).clamp(0.4, 2.0);
    let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<usize>> =
        std::collections::HashMap::new();
    let mut boxes: Vec<[Vec3; 2]> = Vec::with_capacity(m.triangles.len());
    for (idx, t) in m.triangles.iter().enumerate() {
        let (p0, p1, p2) = (
            m.vertices[t[0] as usize],
            m.vertices[t[1] as usize],
            m.vertices[t[2] as usize],
        );
        let lo = [
            p0[0].min(p1[0]).min(p2[0]),
            p0[1].min(p1[1]).min(p2[1]),
            p0[2].min(p1[2]).min(p2[2]),
        ];
        let hi = [
            p0[0].max(p1[0]).max(p2[0]),
            p0[1].max(p1[1]).max(p2[1]),
            p0[2].max(p1[2]).max(p2[2]),
        ];
        boxes.push([lo, hi]);
        for ix in (lo[0] / cell).floor() as i32..=(hi[0] / cell).floor() as i32 {
            for iy in (lo[1] / cell).floor() as i32..=(hi[1] / cell).floor() as i32 {
                for iz in (lo[2] / cell).floor() as i32..=(hi[2] / cell).floor() as i32 {
                    grid.entry((ix, iy, iz)).or_default().push(idx);
                }
            }
        }
    }
    let mut checked = std::collections::HashSet::<(usize, usize)>::new();
    for bucket in grid.values() {
        for ai in 0..bucket.len() {
            let i = bucket[ai];
            let t1 = m.triangles[i];
            let b1 = boxes[i];
            for &j in &bucket[(ai + 1)..] {
                let pair = if i < j { (i, j) } else { (j, i) };
                if !checked.insert(pair) {
                    continue;
                }
                let t2 = m.triangles[j];
                if t1[0] == t2[0]
                    || t1[0] == t2[1]
                    || t1[0] == t2[2]
                    || t1[1] == t2[0]
                    || t1[1] == t2[1]
                    || t1[1] == t2[2]
                    || t1[2] == t2[0]
                    || t1[2] == t2[1]
                    || t1[2] == t2[2]
                {
                    continue;
                }
                let b2 = boxes[j];
                if b1[1][0] < b2[0][0]
                    || b2[1][0] < b1[0][0]
                    || b1[1][1] < b2[0][1]
                    || b2[1][1] < b1[0][1]
                    || b1[1][2] < b2[0][2]
                    || b2[1][2] < b1[0][2]
                {
                    continue;
                }
                let (a0, a1, a2) = (
                    m.vertices[t1[0] as usize],
                    m.vertices[t1[1] as usize],
                    m.vertices[t1[2] as usize],
                );
                let (c0, c1, c2) = (
                    m.vertices[t2[0] as usize],
                    m.vertices[t2[1] as usize],
                    m.vertices[t2[2] as usize],
                );
                if seg_tri_hit_fast(a0, a1, c0, c1, c2)
                    || seg_tri_hit_fast(a1, a2, c0, c1, c2)
                    || seg_tri_hit_fast(a2, a0, c0, c1, c2)
                    || seg_tri_hit_fast(c0, c1, a0, a1, a2)
                    || seg_tri_hit_fast(c1, c2, a0, a1, a2)
                    || seg_tri_hit_fast(c2, c0, a0, a1, a2)
                {
                    return true;
                }
            }
        }
    }
    false
}


#[cfg(test)]
mod tests;
