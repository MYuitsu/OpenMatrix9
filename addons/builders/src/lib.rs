// SPDX-License-Identifier: LGPL-2.1-or-later
//! The Matrix-style **Builder** menu for OM9: eternity band, signet, SubD signet, SubD
//! ring, text on curve, raised band, award ring top, rope, jump ring, knots (grid and
//! freeform), pattern and nautilus builders, mill work along curves and over areas.
//!
//! Rings follow the Matrix habit: the finger rail lies in the Front view (world XZ) around
//! the origin, the ring axis is world Y and the top of the ring is +Z.
#![allow(clippy::too_many_arguments)]
use om9_addon_abi::session::{
    Event, Geo, Input, Interactive, Reply, Selected, Vec3, Want, add, fmt, scale,
};
use om9_addon_geom::gems::Gem;
use om9_addon_geom::mesh::{self, Frame, Mesh};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::f64::consts::{PI, TAU};

pub mod fonts;
mod knots;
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
    ];
    fn step(e: &Event) -> Result<Reply, String> {
        let rail_builder = matches!(e.command.as_str(), ETERNITY | SIGNET);
        let rail = rail_builder.then(|| selected_ring_rail(e)).flatten();
        if rail_builder && rail.is_none() && e.flag("_om9_wait_for_start", false) {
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
        _ => Mesh::default(),
    }
}

/// For `fmt` convenience in tests.
pub fn format_mm(v: f64) -> String {
    fmt(v)
}

#[cfg(test)]
mod tests;
