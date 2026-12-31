// SPDX-License-Identifier: LGPL-2.1-or-later
//! The Matrix-style **Tools** menu for Lamynus: ring rails and profiles (ring rail, profile
//! placer, outside rail, custom rails, four-rail profile, profile, merge and end cap), smart
//! targets and smart blends, metal weights, ring resizer, surface pullback, findings
//! libraries (our own parametric parts), image trace, object checker, mesh repair, reducer
//! and conversion, 3D printing sprues, object on curve, surface inset, curve transform and
//! center line.
//!
//! Ring rails follow the Matrix habit: the finger circle lies in the Front view (world XZ)
//! around the origin, the ring axis is world Y.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
use lamynus_addon_abi::session::{
    Event, Geo, Input, Interactive, ObjectMatrix, Replacement, Reply, Selected, SelectedMesh,
    TransformOp, Vec3, Want, add, apply, cross, dist, dot, fmt, norm, scale, sub, unit,
};
use lamynus_addon_geom::cmd::{Flow, Show, load, save};
use lamynus_addon_geom::csg::{self, Op};
use lamynus_addon_geom::mesh::{self, Frame, Mesh};
use lamynus_addon_geom::path::{Path, Target, frame_matrix};
use lamynus_addon_geom::{interpolate, nurbs, section, shapes};
// serde traits are used directly inside tool submodules
use serde_json::json;
use std::f64::consts::{PI, TAU};

mod mapping;
mod object_layout;
mod cylinder_supports;
mod blend_supports;
mod tapered_supports;
pub mod mesh_repair;
pub mod printing;
pub mod profiles;
pub mod pullback;
pub mod rails;
pub mod resizer;

pub use mesh_repair::repair;
pub use profiles::{
    OUTSIDE_RAIL_SHAPES, PROFILE_SHAPES, outside_rail_points, outside_rail_shape_points,
    profile_shape, rail_profiles,
};
pub use resizer::{ResizeOptions, resized_ring, resized_ring_protected};

pub const RING_RAIL: &str = "BuilderRingRail";
pub const PROFILE_PLACER: &str = "BuilderProfilePlacer";
pub const OUTSIDE_RAIL: &str = "BuilderOutsideRingRail";
pub const CUSTOM_RAIL: &str = "BuilderCustomRail";
pub const FOUR_PROFILE: &str = "BuilderFourProfile";
pub const METAL_WEIGHTS: &str = "BuilderMetalWeights";
pub const RESIZE: &str = "BuilderResize";
pub const SURFACE_PULLBACK: &str = "BuilderSurfacePullback";
pub const SETTINGS_LIBRARY: &str = "BuilderBermarkLibrary";
pub const FINDINGS_LIBRARY: &str = "BuilderStullerFindingsLibrary";
pub const SMART_TARGET: &str = "gvSmartTarget";
pub const SMART_TARGET_ADD: &str = "gvSmartTargetAdd";
pub const SMART_TARGET_END: &str = "gvSmartTargetOnCrvEnd";
pub const SMART_BLEND: &str = "gvSmartBlend";
pub const SMART_MSR: &str = "gvSmartMSR";
pub const JOIN_HISTORY: &str = "gvJoinHistory";
pub const IMAGE_TRACE: &str = "BuilderImageTrace";
pub const OBJECT_CHECKER: &str = "BuilderObjectChecker";
pub const MESH_REPAIR: &str = "BuilderMeshRepair";
pub const PRINTING: &str = "Builder3dPrinting";
pub const PROFILE: &str = "BuilderProfile";
pub const PROFILE_MERGE: &str = "BuilderProfileMerge";
pub const PROFILE_END_CAP: &str = "BuilderProfileEndCap";
pub const CUSTOM_RAIL_ADVANCED: &str = "BuilderCustomRailAdvanced";
pub const OBJECT_ON_CURVE: &str = "BuilderObjectOnCrv";
pub const SURFACE_INSET: &str = "BuilderSurfaceInset";
pub const MESH_REDUCER: &str = "BuilderMeshReducer";
pub const CONVERT_MESH: &str = "MeshFromNURBSObject";
pub const MESH: &str = "BuilderMesh";
pub const CURVE_TRANSFORM: &str = "BuilderCurveTransformTool";
pub const CENTER_LINE: &str = "BuilderCenterLine";

pub struct Tools;

impl Interactive for Tools {
    const SESSION_COMMANDS: &'static [&'static str] = &[
        RING_RAIL,
        PROFILE_PLACER,
        OUTSIDE_RAIL,
        CUSTOM_RAIL,
        FOUR_PROFILE,
        METAL_WEIGHTS,
        RESIZE,
        SURFACE_PULLBACK,
        SETTINGS_LIBRARY,
        FINDINGS_LIBRARY,
        SMART_TARGET,
        SMART_TARGET_ADD,
        SMART_TARGET_END,
        SMART_BLEND,
        SMART_MSR,
        JOIN_HISTORY,
        IMAGE_TRACE,
        OBJECT_CHECKER,
        MESH_REPAIR,
        PRINTING,
        PROFILE,
        PROFILE_MERGE,
        PROFILE_END_CAP,
        CUSTOM_RAIL_ADVANCED,
        OBJECT_ON_CURVE,
        SURFACE_INSET,
        MESH_REDUCER,
        MESH,
        CONVERT_MESH,
        CURVE_TRANSFORM,
        CENTER_LINE,
    ];
    fn step(e: &Event) -> Result<Reply, String> {
        Ok(match e.command.as_str() {
            RING_RAIL => ring_rail(e),
            PROFILE_PLACER => profiles::profile_placer(e),
            OUTSIDE_RAIL => profiles::outside_rail(e),
            CUSTOM_RAIL | CUSTOM_RAIL_ADVANCED => rails::custom_rail(e),
            FOUR_PROFILE => rails::four_profile(e),
            METAL_WEIGHTS => metal_weights(e),
            RESIZE => resizer::resize(e),
            SURFACE_PULLBACK => pullback::surface_pullback(e),
            SETTINGS_LIBRARY | FINDINGS_LIBRARY => library(e),
            SMART_TARGET => smart_target(e),
            SMART_TARGET_ADD => smart_target_add(e),
            SMART_TARGET_END => smart_target_end(e),
            SMART_BLEND => smart_blend(e),
            SMART_MSR => smart_msr(e),
            JOIN_HISTORY => join(e),
            IMAGE_TRACE => image_trace(e),
            OBJECT_CHECKER => object_checker(e),
            MESH_REPAIR => mesh_repair::mesh_repair(e),
            PRINTING => printing::printing(e),
            PROFILE => profile(e),
            PROFILE_MERGE => profile_merge(e),
            PROFILE_END_CAP => end_cap(e),
            OBJECT_ON_CURVE => object_on_curve(e),
            SURFACE_INSET => if e.text("si_mode","surface")=="pocket" { surface_inset(e) } else { mapping::inset(e) },
            MESH_REDUCER => mesh_reducer(e),
            MESH => mapping::map_mesh(e),
            CONVERT_MESH => to_mesh_command(e),
            CURVE_TRANSFORM => curve_transform(e),
            CENTER_LINE => mapping::center_line(e),
            other => return Err(format!("unknown command {other}")),
        })
    }
}

// ---- shared ----------------------------------------------------------------------------------

/// Inner diameter (mm) of a ring size: US/Canada, ISO (inner circumference) or diameter/VNM (mm).
pub fn inner_diameter(system: &str, size: f64) -> f64 {
    if let Ok(d)=lamynus_core::ring_size::rail_diameter_mm(system,size){return d;}
    match system {
        "diameter" | "vnm" => size,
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

/// The finger circle in the Front view: start at the top, turning toward +X.
pub fn rail_circle(r: f64) -> Geo {
    Geo::Circle {
        center: [0.0; 3],
        x: [0.0, 0.0, 1.0],
        y: [1.0, 0.0, 0.0],
        radius: r,
    }
}

pub(crate) fn rail_point(r: f64, t: f64) -> (Vec3, Vec3) {
    let n = [t.sin(), 0.0, t.cos()];
    (scale(n, r), n)
}

pub(crate) fn to_mesh(m: &SelectedMesh) -> Mesh {
    Mesh {
        vertices: m.vertices.clone(),
        triangles: m.triangles.clone(),
    }
}

pub(crate) fn sel_mesh(m: &Mesh) -> SelectedMesh {
    SelectedMesh {
        vertices: m.vertices.clone(),
        triangles: m.triangles.clone(),
    }
}

pub(crate) fn curves(e: &Event) -> Vec<&Selected> {
    e.selection
        .iter()
        .filter(|s| s.kind == "curve" && s.points.len() >= 2)
        .collect()
}

pub(crate) fn solids(e: &Event) -> Vec<&Selected> {
    e.selection
        .iter()
        .filter(|s| {
            s.gem.is_none()
                && s.kind != "curve"
                && (s.mesh.as_ref().is_some_and(|m| !m.triangles.is_empty())
                    || matches!(s.exact, Some(Geo::Brep { .. } | Geo::Trimmed { .. })))
        })
        .collect()
}

pub(crate) fn smooth(points: &[Vec3], closed: bool) -> Option<Geo> {
    if points.len() == 2 && !closed {
        return Some(Geo::Line {
            start: points[0],
            end: points[1],
        });
    }
    interpolate(points, 3, closed)
}

pub(crate) fn built(
    e: &Event,
    label: &str,
    ask: &str,
    make: impl FnOnce() -> Result<(Vec<Geo>, String), String>,
) -> Reply {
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
            if matches!(e.input, Input::Enter) {
                r.refuse(format!("{label}: {why}"))
            } else {
                r
            }
        }
    }
}

pub(crate) fn replaced(
    e: &Event,
    label: &str,
    ask: &str,
    make: impl FnOnce() -> Result<(Vec<(String, Geo)>, String), String>,
) -> Reply {
    match make() {
        Ok((items, what)) if !items.is_empty() => {
            if matches!(e.input, Input::Enter) {
                let mut r = Reply::finish(Vec::new()).say(format!("{label}: {what}"));
                r.replace = items
                    .into_iter()
                    .map(|(id, geo)| Replacement { id, geo })
                    .collect();
                r
            } else {
                let preview = items
                    .iter()
                    .flat_map(|(_, g)| match g {
                        Geo::Mesh {
                            vertices,
                            triangles,
                            ..
                        } => Mesh {
                            vertices: vertices.clone(),
                            triangles: triangles.clone(),
                        }
                        .wire(),
                        g => vec![g.clone()],
                    })
                    .collect();
                Reply::ask(format!("{label}: {what}. Enter to apply"), json!({}))
                    .want(Want::Objects)
                    .preview(preview)
            }
        }
        Ok((_, why)) | Err(why) => {
            let r = Reply::ask(format!("{label}: {ask}"), json!({})).want(Want::Objects);
            if matches!(e.input, Input::Enter) {
                r.refuse(format!("{label}: {why}"))
            } else {
                r
            }
        }
    }
}

// ---- ring rails and profiles -----------------------------------------------------------------

/// Canonical Ring Rail session, also used by the legacy Top11 adapter.
pub fn ring_rail(e: &Event) -> Reply {
    // Custom source travels in the bounded session state. The sampled ABI
    // polyline is display-only; the host validates and publishes the exact
    // shared-core curve, never this outline.
    if let Some(value) = e.settings.get("_lamynus_ring_rail_shape") {
        let result = (|| -> lamynus_core::Result<_> {
            let limits = lamynus_core::budget::Limits::default();
            let shape = lamynus_core::ring_rail_shape::RailShape::from_json(&value.to_string(), &limits)?;
            let diameter = lamynus_core::ring_size::rail_diameter_mm(e.text("rr_size_system", "vnm"), e.number("rr_ring_size", 18.))?;
            let center = [e.number("rr_center_x", 0.), e.number("rr_center_y", 0.), e.number("rr_center_z", 0.)];
            let curve = shape.sized_curve(diameter, center, "front", 1., &limits)?;
            let points = lamynus_core::surface_kernel::sample_curve(&curve, 129, &limits)?;
            Ok((curve, points, diameter, shape.name().to_owned()))
        })();
        return match result {
            Ok((curve, points, diameter, name)) => {
                let mut reply = Reply::ask(format!("Ring Rail: {name}, {} mm inside circumference. Enter to create", fmt(PI * diameter)),
                    json!({"_lamynus_ring_rail_curve": curve})).want(Want::Objects);
                if matches!(e.input, Input::Enter) { reply.done = true; }
                else { reply.preview = vec![Geo::Polyline { points, closed: true }]; }
                reply
            }
            Err(error) => Reply::ask("Ring Rail: choose a valid custom shape", json!({})).refuse(error.to_string()),
        };
    }
    built(
        e,
        "Ring Rail",
        "choose the size in the builder, Enter",
        || {
            let diameter = lamynus_core::ring_size::rail_diameter_mm(e.text("rr_size_system", "vnm"), e.number("rr_ring_size", 18.0))
                .map_err(|error| error.to_string())?;
            let center = [e.number("rr_center_x", 0.), e.number("rr_center_y", 0.), e.number("rr_center_z", 0.)];
            let curve = lamynus_core::ring_size::front_rail(center, diameter).map_err(|error| error.to_string())?;
            let lamynus_core::geometry::Curve::Circle { center, x, y, radius, .. } = curve else { unreachable!() };
            Ok((
                vec![Geo::Circle { center, x, y, radius }],
                format!(
                    "{} mm inside diameter, {} mm around",
                    fmt(diameter),
                    fmt(PI * diameter)
                ),
            ))
        },
    )
}

/// The ring rail under the selection (a circle in the Front view), else the size set.
pub(crate) fn rail_radius(e: &Event, p: &str) -> f64 {
    for s in &e.selection {
        if let Some(Geo::Circle { radius, .. }) = &s.exact {
            return *radius;
        }
    }
    ring_radius(e, p)
}

fn profile(e: &Event) -> Reply {
    let kind = e.text("prof_shape", "comfort").to_owned();
    let w = e.number("prof_width", 4.0);
    let h = e.number("prof_height", 2.0);
    if !e.selection.is_empty() {
        return built(e, "Profile", "select one closed planar curve", || {
            let cs = curves(e);
            if e.selection.len() != 1 || cs.len() != 1 || !cs[0].closed {
                return Err("select one closed planar curve".into());
            }
            let c = cs[0];
            let (o, n) = shapes::loop_plane(&c.points).ok_or("degenerate profile")?;
            if c.points.iter().any(|&p| dot(sub(p, o), n).abs() > 1e-6) {
                return Err("the profile must lie in one plane".into());
            }
            let src = c.exact.clone().unwrap_or_else(|| Geo::Polyline {
                points: c.points.clone(),
                closed: true,
            });
            let mut nc = lamynus_addon_geom::exact::Nc::from_geo(&src).ok_or("unsupported profile")?;
            let x = unit(sub(c.points[1], c.points[0]));
            let frame = Frame::new(o, n, x);
            let mut low = [f64::INFINITY; 2];
            let mut high = [f64::NEG_INFINITY; 2];
            for &p in &c.points {
                let q = frame.local(p);
                for j in 0..2 {
                    low[j] = low[j].min(q[j]);
                    high[j] = high[j].max(q[j]);
                }
            }
            // The sample centroid used to construct the frame is not necessarily
            // the bounding-box midpoint. Fit and Origin must use the same anchor.
            let mid = (low[0] + high[0]) * 0.5;
            let base = frame.point([mid, low[1], 0.]);
            if e.flag("prof_fit", false) {
                if (0..2).any(|i| high[i] - low[i] < 1e-9) {
                    return Err("degenerate profile".into());
                }
                let sx = w / (high[0] - low[0]);
                let sy = h / (high[1] - low[1]);
                for p in &mut nc.points {
                    let mut q = frame.local(lamynus_addon_geom::exact::euclid(*p));
                    q[0] = (q[0] - mid) * sx + mid;
                    q[1] = (q[1] - low[1]) * sy + low[1];
                    let pt = frame.point(q);
                    for j in 0..3 {
                        p[j] = pt[j] * p[3];
                    }
                }
            }
            if e.flag("prof_origin", false) {
                let shift = sub(e.plane.origin, base);
                for p in &mut nc.points {
                    for j in 0..3 {
                        p[j] += shift[j] * p[3];
                    }
                }
            }
            Ok((vec![nc.to_geo()], "closed planar profile".into()))
        });
    }
    let flow = Flow::new("Profile")
        .no_selection()
        .point("Where to place the profile (Top view)");
    let make = |p: Vec3| -> Geo {
        let l = e.plane.local(p);
        Geo::Polyline {
            points: profile_shape(&kind, w, h)
                .iter()
                .map(|q| e.plane.at(l[0] + q[0], l[1] + q[1], l[2]))
                .collect(),
            closed: true,
        }
    };
    flow.step(
        e,
        &|_, h| Show {
            geo: h.map(make).into_iter().collect(),
            ..Default::default()
        },
        &|c| {
            Ok(Reply::finish(vec![make(c.p(0).unwrap())]).say(format!(
                "Profile: {kind} {} × {} mm",
                fmt(w),
                fmt(h)
            )))
        },
    )
}

/// Union / intersection / difference of closed planar outlines (through prisms).
pub fn outline_boolean(outlines: &[Vec<Vec3>], normal: Vec3, op: Op) -> Vec<(Vec<Vec3>, bool)> {
    let prisms: Vec<Mesh> = outlines
        .iter()
        .filter_map(|o| {
            let pts: Vec<Vec3> = o.iter().map(|&p| sub(p, normal)).collect();
            shapes::prism(&pts, &[], scale(normal, 2.0))
        })
        .collect();
    let Some(r) = csg::fold(&prisms, op) else {
        return Vec::new();
    };
    section::section(&sel_mesh(&r), outlines[0][0], normal)
}

fn profile_merge(e: &Event) -> Reply {
    let mut r = built(
        e,
        "Profile Merge",
        "select two overlapping closed profiles, Enter",
        || {
            let cs: Vec<&Selected> = curves(e).into_iter().filter(|c| c.closed).collect();
            if cs.len() != 2 || e.selection.len() != 2 {
                return Err("select exactly two closed profiles".into());
            }
            let (o, n) = shapes::loop_plane(&cs[0].points).ok_or("invalid profile")?;
            if cs
                .iter()
                .flat_map(|c| &c.points)
                .any(|&p| dot(sub(p, o), n).abs() > 1e-6)
            {
                return Err("profiles must share a plane".into());
            }
            let out: Vec<Geo> = outline_boolean(
                &cs.iter().map(|c| c.points.clone()).collect::<Vec<_>>(),
                n,
                Op::Union,
            )
            .into_iter()
            .map(|(p, closed)| Geo::Polyline { points: p, closed })
            .collect();
            if !matches!(out.as_slice(), [Geo::Polyline { closed: true, .. }]) {
                return Err("profiles must overlap in a single outline".into());
            }
            Ok((out, "merged outline".into()))
        },
    );
    if matches!(e.input,Input::Selection) && e.pick.is_some() && r.preview.len()==1 {
        return Reply::finish(std::mem::take(&mut r.preview)).say("Profile Merge: merged outline");
    }
    r
}

fn end_cap(e: &Event) -> Reply {
    let amount = e.number("pec_amount", 1.5);
    let flip = e.flag("pec_flip", false);
    let mut reply = built(
        e,
        "Profile End Cap",
        "select the closed end profile, Enter",
        || {
            let c = curves(e)
                .into_iter()
                .find(|c| c.closed)
                .ok_or("select a closed profile")?;
            let (center, mut n) =
                shapes::loop_plane(&c.points).ok_or("the profile is not planar")?;
            if flip {
                n = scale(n, -1.0);
            }
            // A rational quadratic quarter ellipse at each pole retains the
            // original profile (including its knots and weights) at the seam.
            use lamynus_addon_geom::exact::{Nc, euclid};
            if !amount.is_finite() || amount <= 0.0 || e.selection.len() != 1 {
                return Err("select one profile and a positive cap length".into());
            }
            let fallback = Geo::Polyline {
                points: c.points.clone(),
                closed: true,
            };
            let rail =
                Nc::from_geo(c.exact.as_ref().unwrap_or(&fallback)).ok_or("invalid profile")?;
            if !rail.closed(1e-6)
                || rail
                    .points
                    .iter()
                    .any(|&p| dot(sub(euclid(p), center), n).abs() > 1e-6)
            {
                return Err("the profile must be closed and planar".into());
            }
            let rise = scale(n, amount);
            let mut points = Vec::new();
            let mut weights = Vec::new();
            for &h in &rail.points {
                let p = euclid(h);
                points.extend([p, add(p, rise), add(center, rise)]);
                weights.extend([h[3], h[3] * std::f64::consts::FRAC_1_SQRT_2, h[3]]);
            }
            Ok((
                vec![Geo::Surface {
                    degree: [rail.degree, 2],
                    size: [rail.points.len(), 3],
                    points,
                    weights,
                    knots: [rail.knots, vec![0., 0., 0., 1., 1., 1.]],
                }],
                format!("cap {} mm", fmt(amount)),
            ))
        },
    );
    if !reply.done && !reply.preview.is_empty()
        && let Some(c) = curves(e).into_iter().find(|c| c.closed)
        && let Some((center, n)) = shapes::loop_plane(&c.points)
    {
        let axis = if flip { scale(n, -1.) } else { n };
        reply.state["builder_handles"] = json!([{
            "id":"profile-end-cap-amount", "key":"pec_amount", "label":"Amount",
            "pos":add(center, scale(axis, amount)), "axis":axis, "value":amount,
            "min":0.05, "max":20., "scale":1., "color":[255,255,255], "kind":"arrow"
        }]);
    }
    reply
}

// ---- smart targets ---------------------------------------------------------------------------

/// A smart target: a blend point with a handle (a line centered on the point).
pub fn target_line(p: Vec3, dir: Vec3, handle: f64) -> Geo {
    let d = scale(unit(dir), handle / 2.0);
    Geo::Line {
        start: sub(p, d),
        end: add(p, d),
    }
}

fn smart_target(e: &Event) -> Reply {
    let handle = e.number("st_handle", 2.0);
    let flow = Flow::new("Smart Target")
        .no_selection()
        .point("Blend point")
        .point("Direction of the handle");
    flow.step(
        e,
        &|c, h| Show {
            geo: match (c.p(0), h) {
                (Some(p), Some(q)) if dist(p, q) > 1e-9 => vec![target_line(p, sub(q, p), handle)],
                _ => Vec::new(),
            },
            ..Default::default()
        },
        &|c| {
            let (p, q) = (c.p(0).unwrap(), c.p(1).unwrap());
            if dist(p, q) < 1e-9 {
                return Err("pick a direction away from the point".into());
            }
            Ok(Reply::finish(vec![
                Geo::Point { point: p },
                target_line(p, sub(q, p), handle),
            ])
            .say("Smart Target: blend point and handle"))
        },
    )
}

/// The blend point and direction of a selected smart target (a line or polyline handle).
fn target_of(s: &Selected) -> Option<(Vec3, Vec3)> {
    let p = &s.points;
    if s.kind != "curve" || p.len() < 2 {
        return None;
    }
    let (a, b) = (p[0], *p.last().unwrap());
    (dist(a, b) > 1e-9).then(|| (scale(add(a, b), 0.5), unit(sub(b, a))))
}

fn smart_target_add(e: &Event) -> Reply {
    let handle = e.number("st_handle", 2.0);
    let flow = Flow::new("Smart Target Add")
        .select_prompt("Smart Target Add: pick a blend point or handle")
        .point("Direction of the new handle");
    let at = || {
        e.selection
            .iter()
            .find(|s| s.kind == "point")
            .map(|s| scale(add(s.bbox[0], s.bbox[1]), 0.5))
            .or_else(|| curves(e).first().and_then(|s| target_of(s)).map(|t| t.0))
    };
    // A single target completes selection. Keep the direction click separate.
    let picked;
    let input = if matches!(e.input, Input::Selection) && e.selection.len() == 1 && at().is_some() {
        picked = Event { input: Input::Enter, ..e.clone() };
        &picked
    } else { e };
    flow.step(
        input,
        &|_, h| Show {
            geo: match (at(), h) {
                (Some(p), Some(q)) if dist(p, q) > 1e-9 => vec![target_line(p, sub(q, p), handle)],
                _ => Vec::new(),
            },
            ..Default::default()
        },
        &|c| {
            let p = at().ok_or("select a smart target")?;
            let q = c.p(0).unwrap();
            if dist(p, q) < 1e-9 {
                return Err("pick a direction away from the point".into());
            }
            Ok(Reply::finish(vec![target_line(p, sub(q, p), handle)])
                .say("Smart Target Add: handle added"))
        },
    )
}

fn smart_target_end(e: &Event) -> Reply {
    // The selecting click already identifies the desired end. Do not ask for
    // a redundant point when the host has supplied its exact selection hit.
    if matches!(e.input, Input::Selection) && curves(e).len() == 1
        && let Some(point) = e.pick
    {
        return smart_target_end_at(e, point).unwrap_or_else(|why| {
            Reply::ask("Smart Target on Curve End: select an open curve near its end", json!({}))
                .want(Want::Objects).refuse(why)
        });
    }
    let flow = Flow::new("Smart Target on Curve End")
        .select_prompt("Smart Target on Curve End: pick an open curve near its end")
        .point("Pick near the curve end");
    flow.step(e, &|_, _| Show::default(), &|c| smart_target_end_at(e, c.p(0).unwrap()))
}

fn smart_target_end_at(e: &Event, q: Vec3) -> Result<Reply, String> {
    let handle = e.number("st_handle", 2.0);
    let s = curves(e).into_iter().next().ok_or("select a curve")?;
    let p = &s.points;
    let (end, prev) = if dist(q, p[0]) <= dist(q, *p.last().unwrap()) {
        (p[0], p[1])
    } else {
        (*p.last().unwrap(), p[p.len() - 2])
    };
    if s.closed {
        return Err("select an open curve".into());
    }
    let at_end = dist(end, p[0]) > 1e-9;
    let dir = s
        .exact
        .as_ref()
        .and_then(|g| nurbs::end_tangent(g, at_end))
        .map(|d| if at_end { d } else { scale(d, -1.) })
        .unwrap_or_else(|| unit(sub(end, prev)));
    // The handle's back half lies on the curve, the front half continues it.
    Ok(Reply::finish(vec![
        Geo::Point { point: end },
        target_line(end, dir, handle),
    ])
    .say("Smart Target on Curve End: target at the end"))
}

fn smart_blend(e: &Event) -> Reply {
    let bulge = e.number("sb_bulge", 1.0);
    let handles = curves(e);
    // Bind the picked half to the handle identity. Settings changes and
    // deselection must never transfer a previous click to another handle.
    let mut sides = json!({});
    let mut clicked = false;
    for handle in &handles {
        let id = handle.id.as_str();
        if let Some(side) = e.state["sides"][id].as_bool() {
            sides[id] = json!(side);
        } else if matches!(e.input, Input::Selection) && handles.len() <= 2
            && handles.last().is_some_and(|last| last.id == id)
            && let (Some(hit),Some((center,axis))) = (e.pick,target_of(handle))
        {
            let along = dot(sub(hit,center),axis);
            if along.abs() > 1e-9 {
                sides[id] = json!(along > 0.);
                clicked = true;
            }
        }
    }
    let ask = |message: &str| {
        let reply = Reply::ask(format!("Smart Blend: {message}"),json!({"sides":sides})).want(Want::Objects);
        if matches!(e.input, Input::Enter) { reply.refuse(message) } else { reply }
    };
    let [first,last] = handles.as_slice() else {
        return ask(if handles.len()==1 { "pick the second handle near its end" }
            else { "pick two handles near their ends" });
    };
    let (Some((p,d)),Some((q,t))) = (target_of(first),target_of(last)) else {
        return ask("select two valid handles");
    };
    if dist(p,q) < 1e-9 { return ask("select targets at different blend points"); }
    let ends = [sides[first.id.as_str()].as_bool(),sides[last.id.as_str()].as_bool()];
    let geo = nurbs::smart_blend_with_ends(p,d,q,t,bulge,ends);
    if matches!(e.input, Input::Enter) || (clicked && ends.iter().all(Option::is_some)) {
        let mut reply = Reply::finish(vec![geo]).say("Smart Blend: blend between the targets");
        reply.state = json!({"blend_ends":ends});
        return reply;
    }
    Reply::ask("Smart Blend: adjust Bulge, Enter to create",json!({"sides":sides,"can_accept":true}))
        .want(Want::Objects).preview(vec![geo])
}

fn smart_msr(e: &Event) -> Reply {
    let flow = Flow::new("Smart MSR")
        .number("Rotate the handles (degrees)", 0.0)
        .number("Scale the handles (%)", 100.0)
        .point("Move from")
        .point("Move to");
    flow.step(e, &|_, _| Show::default(), &|c| {
        let (ang, sc) = (c.n(0).unwrap().to_radians(), c.n(1).unwrap() / 100.0);
        let mv = sub(c.p(1).unwrap(), c.p(0).unwrap());
        let n = e.plane.normal();
        let items: Vec<ObjectMatrix> = curves(e)
            .iter()
            .filter_map(|s| target_of(s).map(|t| (s, t)))
            .map(|(s, (p, d))| {
                let from = Frame::new(p, n, d);
                let to = Frame::new(add(p, mv), n, d).rotated(ang);
                ObjectMatrix {
                    id: s.id.clone(),
                    matrix: frame_matrix(&from, &to, sc),
                }
            })
            .collect();
        if items.is_empty() {
            return Err("select smart targets".into());
        }
        let k = items.len();
        Ok(Reply::finish_transform(TransformOp {
            matrices: Vec::new(),
            keep_original: false,
            per_object: items,
        })
        .say(format!("Smart MSR: {k} targets")))
    })
}

/// Join curves end to end into one (nearest ends), reversing pieces as needed.
pub fn join_curves(pieces: &[Vec<Vec3>], tol: f64) -> Vec<(Vec<Vec3>, bool)> {
    let mut left: Vec<Vec<Vec3>> = pieces.to_vec();
    let mut out = Vec::new();
    while let Some(mut chain) = left.pop() {
        loop {
            let tail = *chain.last().unwrap();
            let head = chain[0];
            let mut found = None;
            for (i, p) in left.iter().enumerate() {
                let (a, b) = (p[0], *p.last().unwrap());
                if dist(tail, a) <= tol {
                    found = Some((i, false, false));
                    break;
                }
                if dist(tail, b) <= tol {
                    found = Some((i, true, false));
                    break;
                }
                if dist(head, b) <= tol {
                    found = Some((i, false, true));
                    break;
                }
                if dist(head, a) <= tol {
                    found = Some((i, true, true));
                    break;
                }
            }
            let Some((i, rev, front)) = found else { break };
            let mut p = left.remove(i);
            if rev {
                p.reverse();
            }
            if front {
                p.pop();
                p.extend(chain);
                chain = p;
            } else {
                chain.extend(p.into_iter().skip(1));
            }
        }
        let closed = chain.len() > 2 && dist(chain[0], *chain.last().unwrap()) <= tol;
        if closed {
            chain.pop();
        }
        out.push((chain, closed));
    }
    out
}

// The add-on ABI cannot publish a dependency recipe. Interactive Lamynus dispatch
// intercepts this command before invoking the package (Controller::create_join_history).
fn join(e: &Event) -> Reply {
    let prompt = "Join History requires the Lamynus History controller";
    let r = Reply::ask(prompt, json!({})).want(Want::Objects);
    if matches!(e.input, Input::Start) { r } else { r.refuse(prompt) }
}

// ---- metal weights ---------------------------------------------------------------------------

fn metal_weights(e: &Event) -> Reply {
    let reply = Reply::ask("Metal Weights requires source-based measurement in Lamynus", json!({}));
    if matches!(e.input, Input::Enter) {
        reply.refuse("Metal Weights requires source-based measurement in Lamynus")
    } else {
        reply
    }
}

// ---- findings libraries ----------------------------------------------------------------------

/// Our own parametric findings and settings (no vendor parts are shipped).
pub fn finding(kind: &str, size: f64) -> Mesh {
    let s = size;
    match kind {
        // Earring post with a ball at its base.
        "post" => {
            let mut m = mesh::cylinder(0.4 * s / 10.0 + 0.35, 0.0, s, 16);
            m.append(&mesh::sphere(0.8 + s / 20.0, 16));
            m
        }
        // A pendant bail: a U strip.
        "bail" => {
            let path: Vec<Vec3> = (0..=24)
                .map(|k| {
                    let a = PI * k as f64 / 24.0;
                    [s / 2.0 * a.cos(), 0.0, s / 2.0 * a.sin() + s / 2.0]
                })
                .collect();
            mesh::sweep(
                &path,
                false,
                [0.0, 1.0, 0.0],
                &[[0.6, -0.4], [0.6, 0.4], [-0.6, 0.4], [-0.6, -0.4]],
            )
            .unwrap_or_default()
        }
        "jump_ring" => mesh::torus(s / 2.0, 0.4, 32, 12),
        // A friction back (butterfly): a disc with a tube.
        "clutch" => {
            let mut m = mesh::cylinder(s / 2.0, 0.0, 0.4, 24);
            m.append(&mesh::cylinder(0.6, 0.4, 2.0, 12));
            m
        }
        // Spring ring clasp: a torus with a pull.
        "clasp" => {
            let mut m = mesh::torus(s / 2.0, s / 7.0, 32, 12);
            m.append(
                &mesh::cylinder(s / 8.0, s / 2.0, s / 2.0 + s / 3.0, 12).placed(&Frame::new(
                    [0.0; 3],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                )),
            );
            m
        }
        // Settings library: peg head (4 prongs on a ring), cup, basket.
        "peg_head" | "basket" => {
            let mut m = mesh::tube(
                &[
                    mesh::circle(s / 2.0 + 0.4, -s * 0.3, 32),
                    mesh::circle(s / 2.0 + 0.4, -s * 0.45, 32),
                ],
                &[
                    mesh::circle(s / 2.0, -s * 0.3, 32),
                    mesh::circle(s / 2.0, -s * 0.45, 32),
                ],
            );
            let n = if kind == "basket" { 6 } else { 4 };
            for k in 0..n {
                let a = TAU * (k as f64 + 0.5) / n as f64;
                let base = [(s / 2.0) * a.cos(), (s / 2.0) * a.sin(), 0.0];
                let mut p = mesh::domed_cylinder(0.08 * s + 0.15, -s * 0.9, 0.25 * s, 12);
                p = p.placed(&Frame::new(base, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]));
                m.append(&p);
            }
            if kind == "peg_head" {
                m.append(&mesh::cylinder(0.12 * s + 0.2, -s * 1.8, -s * 0.9, 12));
            }
            m
        }
        "cup" => mesh::tube(
            &[
                mesh::circle(s / 2.0 + 0.4, 0.2, 32),
                mesh::circle(s / 2.0 * 0.6, -s * 0.5, 32),
            ],
            &[
                mesh::circle(s / 2.0, 0.2, 32),
                mesh::circle(s / 2.0 * 0.6 - 0.3, -s * 0.5 + 0.3, 32),
            ],
        ),
        _ => mesh::sphere(s / 2.0, 16),
    }
}

fn library(e: &Event) -> Reply {
    if !e.flag("lib_procedural",false) {
        return Reply::ask("Choose a local 3DM item in the library or enable Lamynus parametric items",json!({}));
    }
    let settings = e.command == SETTINGS_LIBRARY;
    let (p, label) = if settings {
        ("lib_setting", "Settings Library")
    } else {
        ("lib_finding", "Findings Library")
    };
    let kind = e
        .text(p, if settings { "peg_head" } else { "post" })
        .to_owned();
    let size = e.number(&format!("{p}_size"), if settings { 5.0 } else { 10.0 });
    let flow = Flow::new(label).no_selection().point("Where to place it");
    let make = |at: Vec3| finding(&kind, size).placed(&Frame::new(at, e.plane.normal(), e.plane.x));
    flow.step(
        e,
        &|_, h| Show {
            geo: h.map(|p| make(p).wire()).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            Ok(Reply::finish(vec![make(c.p(0).unwrap()).geo(
                &format!("{label}: {kind}"),
                None,
                None,
            )])
            .say(format!("{label}: {kind} {} mm", fmt(size))))
        },
    )
}

// ---- image trace -----------------------------------------------------------------------------

/// A greyscale image (0 = black … 1 = white), row 0 at the top.
pub struct Grey {
    pub w: usize,
    pub h: usize,
    pub px: Vec<f64>,
}

/// Read PNG, BMP (24/32-bit) or PGM/PPM (binary) files.
pub fn read_image(path: &std::path::Path) -> Result<Grey, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(&bytes));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = dec.read_info().map_err(|e| e.to_string())?;
        if u64::from(r.info().width)*u64::from(r.info().height)>16_777_216 {return Err("PNG dimensions exceed trace budget".into());}
        let mut buf = vec![0; r.output_buffer_size().ok_or("png too large")?];
        let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let ch = info.color_type.samples();
        let (w, h) = (info.width as usize, info.height as usize);
        let px = (0..w * h)
            .map(|i| {
                let p = &buf[i * ch..i * ch + ch];
                let (g, a) = match ch {
                    1 => (p[0] as f64, 255.0),
                    2 => (p[0] as f64, p[1] as f64),
                    3 => (
                        0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64,
                        255.0,
                    ),
                    _ => (
                        0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64,
                        p[3] as f64,
                    ),
                };
                // Transparent pixels count as white paper.
                (g * a / 255.0 + 255.0 * (1.0 - a / 255.0)) / 255.0
            })
            .collect();
        return Ok(Grey { w, h, px });
    }
    if bytes.starts_with(b"BM") && bytes.len() > 54 {
        let u32_at =
            |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let off = u32_at(10) as usize;
        let w = u32_at(18) as i32;
        let hh = u32_at(22) as i32;
        let bpp = u16::from_le_bytes([bytes[28], bytes[29]]) as usize;
        if bpp != 24 && bpp != 32 {
            return Err("only 24- and 32-bit BMP files".into());
        }
        let (w, h, bottom_up) = (
            w.unsigned_abs() as usize,
            hh.unsigned_abs() as usize,
            hh > 0,
        );
        let row = (w * bpp / 8).div_ceil(4) * 4;
        if w==0 || h==0 || w.saturating_mul(h)>16_777_216 || row.saturating_mul(h)>bytes.len().saturating_sub(off) {return Err("invalid bitmap dimensions".into());}
        let mut px = vec![1.0; w * h];
        for y in 0..h {
            let src = if bottom_up { h - 1 - y } else { y };
            for x in 0..w {
                let o = off + src * row + x * bpp / 8;
                if o + 2 < bytes.len() {
                    px[y * w + x] = (0.114 * bytes[o] as f64
                        + 0.587 * bytes[o + 1] as f64
                        + 0.299 * bytes[o + 2] as f64)
                        / 255.0;
                }
            }
        }
        return Ok(Grey { w, h, px });
    }
    if bytes.starts_with(b"P5") || bytes.starts_with(b"P6") {
        let text: String = bytes.iter().take(64).map(|&b| b as char).collect();
        let mut it = text.split_whitespace();
        let magic = it.next().unwrap_or("");
        let w: usize = it.next().and_then(|t| t.parse().ok()).ok_or("pnm")?;
        let h: usize = it.next().and_then(|t| t.parse().ok()).ok_or("pnm")?;
        let maxv: f64 = it.next().and_then(|t| t.parse().ok()).ok_or("pnm")?;
        let ch = if magic == "P6" { 3 } else { 1 };
        let len=w.checked_mul(h).filter(|n|*n>0 && *n<=16_777_216).and_then(|n|n.checked_mul(ch)).ok_or("invalid image size")?;
        if !(1.0..=255.).contains(&maxv) || bytes.len()<=len {return Err("invalid image payload".into());}
        let data = &bytes[bytes.len() - len..];
        let px = (0..w * h)
            .map(|i| {
                if ch == 1 {
                    data[i] as f64 / maxv
                } else {
                    (0.299 * data[3 * i] as f64
                        + 0.587 * data[3 * i + 1] as f64
                        + 0.114 * data[3 * i + 2] as f64)
                        / maxv
                }
            })
            .collect();
        return Ok(Grey { w, h, px });
    }
    Err("use a PNG, BMP or PGM/PPM image".into())
}

/// Outlines of the dark areas (below `threshold`) by marching squares, in pixel units with
/// y up (row 0 at the top becomes the highest y).
pub fn trace(img: &Grey, threshold: f64) -> Vec<(Vec<Vec3>, bool)> {
    let at = |x: isize, y: isize| -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < img.w
            && (y as usize) < img.h
            && img.px[y as usize * img.w + x as usize] < threshold
    };
    let mut segs = Vec::new();
    let p = |x: f64, y: f64| [x, img.h as f64 - y, 0.0];
    for y in -1..img.h as isize {
        for x in -1..img.w as isize {
            let c = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            let idx = c
                .iter()
                .enumerate()
                .fold(0, |a, (i, &b)| a | ((b as usize) << i));
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let (t, r, b, l) = (
                p(fx + 0.5, fy),
                p(fx + 1.0, fy + 0.5),
                p(fx + 0.5, fy + 1.0),
                p(fx, fy + 0.5),
            );
            let edges: &[(Vec3, Vec3)] = match idx {
                1 | 14 => &[(l, t)],
                2 | 13 => &[(t, r)],
                3 | 12 => &[(l, r)],
                4 | 11 => &[(r, b)],
                5 => &[(l, t), (r, b)],
                6 | 9 => &[(t, b)],
                7 | 8 => &[(l, b)],
                10 => &[(t, r), (l, b)],
                _ => &[],
            };
            for &(a, bb) in edges {
                segs.push([a, bb]);
            }
        }
    }
    section::chain(&segs, 1e-6)
}

fn image_trace(e: &Event) -> Reply {
    let file = e.text("it_file", "").to_owned();
    let width = e.number("it_width", 20.0);
    let threshold = e.number("it_threshold", 50.0) / 100.0;
    let smooth_on = e.flag("it_smooth", true);
    let flow = Flow::new("Image Trace")
        .no_selection()
        .point("Lower left corner of the traced image");
    let make = |at: Vec3| -> Result<Vec<Geo>, String> {
        if file.trim().is_empty() {
            return Err("choose the image file in the builder (File=…)".into());
        }
        let mut img = read_image(std::path::Path::new(&file))?;
        if e.flag("it_invert",false){for p in &mut img.px{*p=1.-*p;}}
        for _ in 0..e.number("it_blur",0.).clamp(0.,8.) as usize {
            let mut tmp=img.px.clone();
            for y in 0..img.h {for x in 0..img.w {
                let i=y*img.w+x;
                tmp[i]=(2.*img.px[i]+img.px[y*img.w+x.saturating_sub(1)]+img.px[y*img.w+(x+1).min(img.w-1)])*0.25;
            }}
            for y in 0..img.h {for x in 0..img.w {
                let i=y*img.w+x;
                img.px[i]=(2.*tmp[i]+tmp[y.saturating_sub(1)*img.w+x]+tmp[(y+1).min(img.h-1)*img.w+x])*0.25;
            }}
        }
        let k = width / img.w.max(1) as f64;
        let l = e.plane.local(at);
        let mut out = Vec::new();
        for (pts, closed) in trace(&img, threshold) {
            if pts.len() < e.number("it_despeckle",6.).clamp(3.,1000.) as usize {
                continue;
            }
            let w: Vec<Vec3> = pts
                .iter()
                .map(|q| e.plane.at(l[0] + q[0] * k, l[1] + q[1] * k, l[2]))
                .collect();
            let g = if smooth_on {
                let step = (w.len() / 64).max(1);
                let thin: Vec<Vec3> = w.iter().step_by(step).copied().collect();
                smooth(&thin, closed).unwrap_or(Geo::Polyline { points: w, closed })
            } else {
                Geo::Polyline { points: w, closed }
            };
            out.push(g);
        }
        if out.is_empty() {
            return Err("nothing darker than the threshold".into());
        }
        Ok(out)
    };
    flow.step(e, &|_, _| Show::default(), &|c| {
        let out = make(c.p(0).unwrap())?;
        let n = out.len();
        Ok(Reply::finish(out).say(format!("Image Trace: {n} curves, {} mm wide", fmt(width))))
    })
}

// ---- checking and repairing meshes -----------------------------------------------------------

fn object_checker(e: &Event) -> Reply {
    let label = "Object Checker";
    let objs = solids(e);
    if objs.is_empty() {
        let r =
            Reply::ask(format!("{label}: select objects, Enter"), json!({})).want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select solids or meshes"))
        } else {
            r
        };
    }
    let mut lines = Vec::new();
    let mut naked = Vec::new();
    let mut bad = 0;
    for s in &objs {
        if let Some(Geo::Brep { faces, solid, .. }) = &s.exact {
            let v = s.mesh.as_ref().map(|m| m.volume().abs()).unwrap_or(0.0);
            if *solid {
                lines.push(format!(
                    "{}: OK — closed B-Rep solid ({} faces, volume {} mm³)",
                    s.name,
                    faces.len(),
                    fmt(v)
                ));
                continue;
            }
            bad += 1;
            let open_edges = s
                .mesh
                .as_ref()
                .map(|m| m.open_and_nonmanifold_edges().0)
                .unwrap_or(0);
            lines.push(format!(
                "{}: PROBLEM — open B-Rep polysurface ({} faces, {} open edges)",
                s.name,
                faces.len(),
                open_edges
            ));
            if let Some(m) = s.mesh.as_ref() {
                naked.extend(
                    section::feature_edges(m, 180.0, true)
                        .into_iter()
                        .map(|seg| Geo::Line {
                            start: seg[0],
                            end: seg[1],
                        }),
                );
            }
            continue;
        }
        let Some(m) = s.mesh.as_ref() else {
            continue;
        };
        let (open, nm) = m.open_and_nonmanifold_edges();
        let degenerate = m
            .triangles
            .iter()
            .filter(|t| {
                let [a, b, c] = [
                    m.vertices[t[0] as usize],
                    m.vertices[t[1] as usize],
                    m.vertices[t[2] as usize],
                ];
                norm(cross(sub(b, a), sub(c, a))) < 1e-14
            })
            .count();
        let v = m.volume();
        let ok = open == 0 && nm == 0 && degenerate == 0 && v > 0.0;
        if !ok {
            bad += 1;
        }
        lines.push(format!(
            "{}: {}{} open edges, {} non-manifold, {} degenerate triangles, volume {} mm³{}",
            s.name,
            if ok { "OK — " } else { "PROBLEM — " },
            open,
            nm,
            degenerate,
            fmt(v),
            if v < 0.0 {
                " (normals point inward)"
            } else {
                ""
            }
        ));
        naked.extend(
            section::feature_edges(m, 180.0, true)
                .into_iter()
                .map(|s| Geo::Line {
                    start: s[0],
                    end: s[1],
                }),
        );
    }
    if matches!(e.input, Input::Enter) {
        let mut r = Reply::finish(Vec::new());
        r.messages = lines;
        r.messages.push(format!(
            "{label}: {} of {} objects need repair",
            bad,
            objs.len()
        ));
        return r;
    }
    Reply::ask(
        format!(
            "{label}: {bad} of {} objects have problems (naked edges shown). Enter for the report",
            objs.len()
        ),
        json!({}),
    )
    .want(Want::Objects)
    .preview(naked)
}

/// Reduce a mesh by clustering vertices on a grid of `cell` mm.
pub fn reduce(m: &SelectedMesh, cell: f64) -> Mesh {
    let mut map = std::collections::HashMap::<[i64; 3], (u32, Vec3, f64)>::new();
    let mut ids = Vec::with_capacity(m.vertices.len());
    let mut next = 0u32;
    for v in &m.vertices {
        let k = [
            (v[0] / cell).floor() as i64,
            (v[1] / cell).floor() as i64,
            (v[2] / cell).floor() as i64,
        ];
        let e = map.entry(k).or_insert_with(|| {
            next += 1;
            (next - 1, [0.0; 3], 0.0)
        });
        e.1 = add(e.1, *v);
        e.2 += 1.0;
        ids.push(e.0);
    }
    let mut verts = vec![[0.0; 3]; next as usize];
    for (_, (i, s, n)) in map {
        verts[i as usize] = scale(s, 1.0 / n);
    }
    let mut seen = std::collections::HashSet::new();
    let tris = m
        .triangles
        .iter()
        .map(|t| [ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize]])
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .filter(|t| {
            let mut k = *t;
            k.sort();
            seen.insert(k)
        })
        .collect();
    Mesh {
        vertices: verts,
        triangles: tris,
    }
}

fn mesh_reducer(e: &Event) -> Reply {
    let target = e.number("mred_percent", 50.0) / 100.0;
    let mut reply = built(e, "Mesh Reducer", "select source meshes, Enter", || {
        if !(0.01..=1.).contains(&target)
            || e.selection.iter().any(|s| {
                s.kind != "mesh"
                    || s.gem.is_some()
                    || s.mesh.as_ref().is_none_or(|m| m.triangles.is_empty())
            })
        {
            return Err("select source meshes and 1–100 percent".into());
        }
        let objs = solids(e);
        let mut what = Vec::new();
        let items: Vec<Geo> = objs
            .iter()
            .map(|s| {
                let m = s.mesh.as_ref().unwrap();
                let want = ((m.triangles.len() as f64) * target).max(8.0);
                let b = to_mesh(m).bbox();
                let diag = dist(b[0], b[1]).max(1e-6);
                // Search the cell size that gives about the wanted triangle count.
                let (mut lo, mut hi) = (diag * 1e-5, diag / 4.0);
                let mut best = to_mesh(m);
                for _ in 0..30 {
                    let mid = (lo * hi).sqrt();
                    let r = reduce(m, mid);
                    if (r.triangles.len() as f64) > want {
                        lo = mid
                    } else {
                        hi = mid;
                        best = r;
                    }
                }
                what.push(format!("{} → {}", m.triangles.len(), best.triangles.len()));
                best.geo(&s.name, None, None)
            })
            .collect();
        if items
            .iter()
            .any(|m| matches!(m,Geo::Mesh{triangles,..} if triangles.is_empty()))
        {
            return Err("reduction collapsed a mesh".into());
        }
        Ok((items, format!("triangles {}", what.join(", "))))
    });
    if reply.done && e.flag("mred_delete", false) {
        reply.delete = solids(e).iter().map(|s| s.id.clone()).collect();
    }
    reply
}

fn to_mesh_command(e: &Event) -> Reply {
    let delete = e.flag("mesh_delete_input", false);
    let r = built(
        e,
        "Mesh",
        "select surfaces or solids to convert, Enter",
        || {
            let objs = solids(e);
            if objs.is_empty()
                || objs.len() != e.selection.len()
                || objs
                    .iter()
                    .any(|o| o.mesh.as_ref().is_none_or(|m| m.triangles.is_empty()))
            {
                return Err("all sources must provide mesh data".into());
            }
            let out: Vec<Geo> = objs
                .iter()
                .map(|s| Geo::Mesh {
                    name: format!("{} mesh", s.name),
                    vertices: s.mesh.as_ref().unwrap().vertices.clone(),
                    triangles: s.mesh.as_ref().unwrap().triangles.clone(),
                    meta: None,
                    layer: None,
                })
                .collect();
            let n: usize = objs
                .iter()
                .map(|s| s.mesh.as_ref().unwrap().triangles.len())
                .sum();
            Ok((out, format!("{n} triangles")))
        },
    );
    if r.done && delete {
        let mut r = r;
        r.delete = solids(e).iter().map(|s| s.id.clone()).collect();
        return r;
    }
    r
}

// ---- surface inset ---------------------------------------------------------------------------

fn surface_inset(e: &Event) -> Reply {
    let depth = e.number("si_depth", 0.5);
    let inset = e.number("si_inset", 0.0);
    replaced(
        e,
        "Surface Inset",
        "select the solid and a closed curve on its surface, Enter",
        || {
            let objs = solids(e);
            let s = objs.first().ok_or("select the solid")?;
            if s.kind != "mesh" || objs.len() != 1 || e.selection.len() != 2 {
                return Err("pocket requires one source mesh and one closed curve".into());
            }
            let c = curves(e)
                .into_iter()
                .find(|c| c.closed)
                .ok_or("select a closed curve on the surface")?;
            let m = s.mesh.as_ref().ok_or("no mesh data")?;
            let n = e.plane.normal();
            let t = Target::new(m, n).ok_or("surface")?;
            // The pocket: the curve (inset in the CPlane) dropped onto the surface, cut down by
            // `depth` along the CPlane normal.
            let flat: Vec<[f64; 2]> = c
                .points
                .iter()
                .map(|&p| {
                    let l = e.plane.local(p);
                    [l[0], l[1]]
                })
                .collect();
            let o = if inset.abs() > 0.0 {
                mesh::offset_outline(&flat, -inset)
            } else {
                flat
            };
            let top: Vec<Vec3> = o
                .iter()
                .filter_map(|q| t.drop(e.plane.at(q[0], q[1], 1e6)).map(|h| h.0))
                .collect();
            if top.len() < 3 {
                return Err("the curve is not over the surface".into());
            }
            let zmax = top.iter().map(|p| dot(*p, n)).fold(f64::MIN, f64::max);
            let zmin = top.iter().map(|p| dot(*p, n)).fold(f64::MAX, f64::min);
            let base: Vec<Vec3> = o
                .iter()
                .map(|q| e.plane.at(q[0], q[1], zmin - depth))
                .collect();
            let tool =
                shapes::prism(&base, &[], scale(n, zmax - zmin + depth + 1.0)).ok_or("pocket")?;
            let cut = csg::boolean(&to_mesh(m), &tool, Op::Difference);
            Ok((
                vec![(s.id.clone(), cut.geo(&s.name, None, None))],
                format!("pocket {} mm deep", fmt(depth)),
            ))
        },
    )
}

// ---- object on curve, curve transform, center line -------------------------------------------

fn object_on_curve(e: &Event) -> Reply {
    let mode = e.text("ooc_mode", "count").to_owned();
    let count = e.number("ooc_count", 10.0).round().max(1.0) as usize;
    let spacing = e.number("ooc_spacing", 2.0);
    let scale_end = e.number("ooc_end_scale", 100.0) / 100.0;
    let twist = e.number("ooc_rotation", 0.0).to_radians();
    let label = "Object on Curve";
    let direction = e.text("ooc_direction", "cplane");
    let (inputs, target) = if direction == "object" {
        let Some((last, rest)) = e.selection.split_last().filter(|(_, rest)| rest.len() >= 2) else {
            let r = Reply::ask("Object on Curve: select guide, source, then a target point, curve or surface", json!({}))
                .want(Want::Objects);
            return if matches!(e.input, Input::Enter) { r.refuse("missing orientation target") } else { r };
        };
        (rest, Some(last))
    } else {
        (e.selection.as_slice(), None)
    };
    let cs: Vec<_> = inputs.iter().filter(|s| s.kind == "curve").collect();
    let objs: Vec<_> = inputs.iter().filter(|s| s.kind != "curve").collect();
    let Some(c) = cs.first().filter(|_| !objs.is_empty()) else {
        let r = Reply::ask(
            format!(
                "{label}: select one guide curve and the source objects, Enter"
            ),
            json!({}),
        )
        .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a curve and objects"))
        } else {
            r
        };
    };
    let Some(path) = Path::new(&c.points, c.closed) else {
        return Reply::ask(label, json!({}));
    };
    let start = e.number("ooc_start", 0.) / 100.;
    let end = e.number("ooc_end", 100.) / 100.;
    let roll = e.number("ooc_roll", 0.).to_radians();
    let offset = e.number("ooc_z", 0.);
    let first = e.number("ooc_start_scale", 100.) / 100.;
    let mirror = e.flag("ooc_mirror", false);
    let len = path.length() * (end - start);
    let wrap = c.closed && start == 0. && end == 1.;
    if cs.len() != 1
        || !(0.0..1.).contains(&start)
        || end > 1.
        || end <= start
        || !len.is_finite()
    {
        return Reply::ask(label, json!({}))
            .want(Want::Objects)
            .refuse("check range, spacing and number of copies");
    }
    let layout = object_layout::Layout {
        len, wrap, first, last: scale_end, mirror, limit: 10_000 / objs.len(),
    };
    let stations = match layout.stations(&mode, count, spacing, e.flag("ooc_taper_spacing", false), &objs) {
        Ok(v) => v,
        Err(why) => return Reply::ask(label, json!({})).want(Want::Objects).refuse(why),
    };
    let mut from = if direction == "cplane" {
        Frame::new(e.plane.origin, e.plane.normal(), e.plane.x)
    } else {
        Frame::WORLD
    };
    // A group shares a single source frame. Only one gem can supply its table.
    let gem = (objs.len() == 1).then(|| objs[0].gem.as_ref()).flatten();
    let tops = e.flag("ooc_gem_tops", false);
    if let Some(gem) = gem {
        let anchor = if tops { "table" } else { "center" };
        if let Ok(point) = serde_json::from_value::<Vec3>(gem[anchor].clone()) {
            from.origin = point;
        } else if tops {
            return Reply::ask(label, json!({})).want(Want::Objects).refuse("Gem Tops requires a known table");
        }
    } else if tops {
        return Reply::ask(label, json!({})).want(Want::Objects).refuse("Gem Tops requires one Lamynus gem");
    }
    let start_s = start * path.length();
    // The culet points along local -Z. Keep +Z toward the table and project
    // the tangent onto its plane, even when the guide is tilted.
    let target_path = target.filter(|s| s.kind == "curve").and_then(|s| Path::new(&s.points, s.closed));
    let frame_at = |s: f64| -> Option<Frame> {
        let p = path.at(s);
        let axis = match direction {
            "f4" => p,
            "down" => Frame::WORLD.z,
            "object" => {
                let obj = target?;
                let q = match obj.kind.as_str() {
                    "point" => obj.bbox[0],
                    "curve" => {
                        let curve = target_path.as_ref()?;
                        curve.at(curve.closest(p))
                    }
                    "surface" => {
                        let surface = nurbs::Srf::of(obj.exact.as_ref()?)?;
                        let (u,v) = surface.closest_st(p);
                        surface.at_st(u,v)
                    }
                    _ => return None,
                };
                sub(p, q)
            }
            _ => return Some(path.frame(s, Some(e.plane.normal()))),
        };
        (norm(axis) > 1e-9).then(|| Frame::new(p, axis, path.tangent(s)))
    };
    let Some(frames) = stations.iter().map(|s| frame_at(start_s + s)).collect::<Option<Vec<_>>>() else {
        let msg = if direction == "f4" { "F4 has no direction at world origin. Change the interval or use Down." }
            else { "Select a separate point, curve or NURBS surface last. Target must not coincide with a copy." };
        return Reply::ask(label, json!({})).want(Want::Objects).refuse(msg);
    };
    let mats: Vec<[f64; 16]> = frames.iter().enumerate().map(|(k, frame)| {
            let t = layout.fraction(k, stations.len());
            let mut f = frame.rotated(roll + twist * t);
            f.origin = add(f.origin, scale(f.z, offset));
            if e.flag("ooc_flip", false) {
                f.z = scale(f.z, -1.);
                f.y = scale(f.y, -1.);
            }
            frame_matrix(&from, &f, first + (scale_end - first) * t)
        })
        .collect();
    let n = mats.len();
    if matches!(e.input, Input::Enter) {
        return Reply::finish_transform(TransformOp {
            matrices: Vec::new(),
            keep_original: true,
            per_object: objs
                .iter()
                .flat_map(|obj| {
                    mats.iter().map(move |&matrix| ObjectMatrix {
                        id: obj.id.clone(),
                        matrix,
                    })
                })
                .collect(),
        })
        .say(format!("{label}: {n} copies"));
    }
    let mut r = Reply::ask(
        format!("{label}: {n} copies. Adjust in the builder, Enter"),
        json!({}),
    )
    .want(Want::Objects);
    let mut handles = Vec::new();
    let mut handle = |key: &str, name: &str, pos: Vec3, axis: Vec3, value: f64, min: f64, max: f64,
                      factor: f64, color: [u8; 3], kind: &str| {
        handles.push(json!({"id":key,"key":key,"label":name,"pos":pos,"axis":axis,
            "value":value,"min":min,"max":max,"scale":factor,"color":color,"kind":kind}));
    };
    let percent = 100. / path.length();
    for (s, key, name, value, low, high) in [
        (start_s, "ooc_start", "StartPosition", start, 0., (end * 100. - 0.1).max(0.)),
        (end * path.length(), "ooc_end", "EndPosition", end, (start * 100. + 0.1).min(100.), 100.),
    ] {
        // Full closed guides share a seam. Separate the two grab points.
        let p = if wrap { add(path.at(s), scale(path.tangent(s), if value == 0. { 0.9 } else { -0.9 })) }
            else { path.at(s) };
        handle(key, name, p, path.tangent(s), 100. * value, low, high, percent, [255,118,192], "dot");
    }
    for (key, name, i, value) in [
        ("ooc_start_scale", "StartScale", 0, first),
        ("ooc_end_scale", "EndScale", if mirror { n / 2 } else { n - 1 }, scale_end),
    ] {
        if i == 0 && key == "ooc_end_scale" { continue; }
        let f = frames[i].rotated(roll + twist * layout.fraction(i, n));
        let base = add(f.origin, scale(f.z, offset));
        handle(key, name, add(base, scale(f.y, 3. + value)), f.y, value * 100.,
            1., 500., 100., [70,158,255], "dot");
    }
    let f = frames[n / 2].rotated(roll);
    let base = add(f.origin, scale(f.z, offset));
    handle("ooc_z", "ZOffset", add(base, scale(f.z, 2.)), f.z, offset, -100., 100., 1., [255,76,76], "cube");
    handle("ooc_roll", "Roll", add(base, scale(f.y, 2.)), scale(f.x,-1.), roll.to_degrees(),
        -360., 360., 0.5_f64.to_degrees(), [255,255,255], "disc");
    if matches!(mode.as_str(), "spacing" | "fixed") {
        handle("ooc_spacing", "Spacing", sub(base, scale(f.y, 2.)), path.tangent(start_s + stations[n/2]),
            spacing, 0.05, 100., 1., [183,114,252], "dot");
    }
    r.state = json!({"pattern_groups":[objs.iter().map(|s|&s.id).collect::<Vec<_>>(),[],[]],
        "builder_handles":handles});
    r.preview_transforms = mats;
    r
}

/// Bend a curve like wire: points after the bend point (arc-length fraction `bend`) rotate
/// by `angle` about the axis through the bend point; points before the hold point stay.
pub fn bent(points: &[Vec3], hold: f64, bend: f64, angle: f64, axis: Vec3) -> Vec<Vec3> {
    transform_wire(points, hold, bend, angle, axis, 1., 0., 0.)
}

// Evaluate the free end using the transformed bend point, so the rigid
// continuation and the bending interval always meet at the same position.
fn transform_wire(
    points: &[Vec3],
    hold: f64,
    bend: f64,
    angle: f64,
    axis: Vec3,
    stretch: f64,
    straighten: f64,
    blend: f64,
) -> Vec<Vec3> {
    if hold > bend {
        let reversed: Vec<_> = points.iter().copied().rev().collect();
        let mut out = transform_wire(
            &reversed,
            1. - hold,
            1. - bend,
            angle,
            axis,
            stretch,
            straighten,
            blend,
        );
        out.reverse();
        return out;
    }
    let Some(path) = Path::new(points, false) else {
        return vec![];
    };
    let h = hold * path.length();
    let b = bend * path.length();
    let pivot = path.at(h);
    let end = path.at(b);
    let rotate =
        |q: Vec3, t: f64| apply(&lamynus_addon_abi::session::rotation(pivot, axis, angle * t), q);
    let mut s = 0.;
    let mut out = Vec::with_capacity(points.len());
    for (i, &q) in points.iter().enumerate() {
        if i > 0 {
            s += dist(q, points[i - 1]);
        }
        out.push(if s <= h {
            q
        } else if s >= b {
            rotate(
                add(add(pivot, scale(sub(end, pivot), stretch)), sub(q, end)),
                1.,
            )
        } else {
            let t = (s - h) / (b - h);
            let weight = t + blend * (t * t * (3. - 2. * t) - t);
            let chord = add(pivot, scale(sub(end, pivot), t));
            let mid = add(q, scale(sub(chord, q), straighten));
            rotate(add(pivot, scale(sub(mid, pivot), stretch)), weight)
        });
    }
    out
}

fn curve_transform(e: &Event) -> Reply {
    let hold = e.number("ct_hold", 40.0) / 100.0;
    let bend = e.number("ct_bend", 50.0) / 100.0;
    let angle = e.number("ct_angle", 30.0).to_radians();
    replaced(e, "Curve Transform", "select curves, Enter", || {
        let cs = curves(e);
        if cs.is_empty() || cs.len() != e.selection.len() || cs.iter().any(|c| c.closed) {
            return Err("select open curves only".into());
        }
        // Book 2 p.170 uses signed changes. Old direct SDK callers supplied
        // an absolute percentage, so their neutral 100 still means no change.
        let stretch = if e.settings.contains_key("ct_scale_delta") {
            1. + e.number("ct_scale_delta", 0.) / 100.
        } else {
            e.number("ct_scale", 100.) / 100.
        };
        let straighten = e.number("ct_straighten", 0.) / 100.;
        let blend = e.number("ct_blend", 0.) / 100.;
        let mirror = e.flag("ct_mirror",false);
        let reflect = e.text("ct_mirror_mode","reflect")=="reflect";
        let mut items = Vec::new();
        for c in cs {
            let path = Path::new(&c.points, false).ok_or("invalid curve")?;
            let mut samples: Vec<_> = (0..=96).map(|i| i as f64 / 96.).collect();
            // In mirror mode both percentages run from the midpoint to each
            // end. Preserve the shared midpoint and evaluate each half once.
            if mirror {
                for f in [hold,bend] { samples.extend([0.5-f/2.,0.5+f/2.]); }
            } else { samples.extend([hold,bend]); }
            samples.sort_by(f64::total_cmp);
            samples.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
            let pts: Vec<_> = samples.iter().map(|f| path.at(f * path.length())).collect();
            let deform = |part: &[Vec3], a| transform_wire(part,hold,bend,a,e.plane.normal(),stretch,straighten,blend);
            let mut transformed = if mirror {
                if hold > bend { return Err("Mirror needs Hold at or before Bend on each half".into()); }
                let middle = samples.partition_point(|v| *v < 0.5-1e-7);
                let left: Vec<_> = pts[..=middle].iter().rev().copied().collect();
                let mut out = deform(&left,if reflect {-angle} else {angle});
                out.reverse();
                out.pop();
                out.extend(deform(&pts[middle..],angle));
                out
            } else { deform(&pts,angle) };
            transformed.dedup_by(|a,b| dist(*a,*b) < 1e-9);
            let geo = smooth(&transformed, false).ok_or("invalid transformed curve")?;
            items.push((c.id.clone(), geo));
        }
        let n = items.len();
        Ok((
            items,
            format!("{n} curves bent {}°", fmt(angle.to_degrees())),
        ))
    })
}

#[cfg(test)]
mod tests;
