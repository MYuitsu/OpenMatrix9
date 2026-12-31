// SPDX-License-Identifier: LGPL-2.1-or-later
//! Ring Resizer (`BuilderResize`): resizes a finished ring to multiple target finger sizes while
//! optionally protecting the top head / prongs / setting zone with a smooth C1 transition.
use crate::{curves, fmt, inner_diameter, solids};
use lamynus_addon_abi::session::{
    Event, Geo, Input, Reply, SelectedMesh, Vec3, Want,
};
use serde_json::json;
use std::f64::consts::PI;

/// Options controlling head/prong protection during ring resizing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResizeOptions {
    pub protect_head: bool,
    pub left_angle_deg: f64,
    pub right_angle_deg: f64,
    pub transition_deg: f64,
}

impl Default for ResizeOptions {
    fn default() -> Self {
        Self {
            protect_head: true,
            left_angle_deg: 35.0,
            right_angle_deg: 35.0,
            transition_deg: 25.0,
        }
    }
}

/// Resize a ring uniformly about the world Y axis: every point moves radially by `to_r - from_r`,
/// keeping shank thickness constant.
pub fn resized_ring(m: &SelectedMesh, from_r: f64, to_r: f64) -> SelectedMesh {
    let dr = to_r - from_r;
    let mut out = m.clone();
    for v in &mut out.vertices {
        let rho = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if rho > 1e-9 {
            let k = (rho + dr) / rho;
            v[0] *= k;
            v[2] *= k;
        }
    }
    out
}

/// Resize a ring while preserving the top head / prong cluster inside `[-left_angle_deg, +right_angle_deg]`
/// (measured from top `+Z` in the Front XZ plane). Vertices inside the protected zone translate rigidly
/// by `[0, 0, to_r - from_r]` with zero distortion; vertices in the transition band blend with C1
/// Hermite interpolation to full radial shank resizing.
pub fn resized_ring_protected(
    m: &SelectedMesh,
    from_r: f64,
    to_r: f64,
    opts: &ResizeOptions,
) -> SelectedMesh {
    if !opts.protect_head {
        return resized_ring(m, from_r, to_r);
    }
    let dr = to_r - from_r;
    if dr.abs() < 1e-12 {
        return m.clone();
    }
    let left_rad = opts.left_angle_deg.clamp(0.0, 179.0).to_radians();
    let right_rad = opts.right_angle_deg.clamp(0.0, 179.0).to_radians();
    let trans_rad = opts.transition_deg.max(1e-4).to_radians();
    let mut out = m.clone();
    for v in &mut out.vertices {
        let rho = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if rho <= 1e-9 {
            v[2] += dr;
            continue;
        }
        // Angle from top (+Z) toward +X in [-PI, PI].
        let theta = v[0].atan2(v[2]);
        let w = if theta >= -left_rad && theta <= right_rad {
            0.0
        } else {
            let excess = if theta < -left_rad {
                -left_rad - theta
            } else {
                theta - right_rad
            };
            let t = (excess / trans_rad).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let rad = [dr * v[0] / rho, 0.0, dr * v[2] / rho];
        let rig = [0.0, 0.0, dr];
        v[0] += (1.0 - w) * rig[0] + w * rad[0];
        v[1] += (1.0 - w) * rig[1] + w * rad[1];
        v[2] += (1.0 - w) * rig[2] + w * rad[2];
    }
    out
}

/// Detect a Ring Rail circle (Front view XZ around origin) in the selection, returning its radius.
fn detect_rail_radius(e: &Event) -> Option<f64> {
    for c in curves(e) {
        if let Some(Geo::Circle { radius, .. }) = &c.exact
            && *radius >= 4.0
            && *radius <= 30.0
        {
            return Some(*radius);
        }
    }
    for c in curves(e) {
        if !c.closed || c.points.len() < 12 {
            continue;
        }
        let max_y = c.points.iter().map(|p| p[1].abs()).fold(0.0_f64, f64::max);
        if max_y > 0.2 {
            continue;
        }
        let mean_r = c
            .points
            .iter()
            .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
            .sum::<f64>()
            / c.points.len() as f64;
        if (4.0..=30.0).contains(&mean_r)
            && c.points
                .iter()
                .all(|p| ((p[0] * p[0] + p[2] * p[2]).sqrt() - mean_r).abs() < 0.2)
        {
            return Some(mean_r);
        }
    }
    None
}

fn preview_cone_guides(guide_r: f64, left_deg: f64, right_deg: f64) -> Vec<Geo> {
    let lr = left_deg.clamp(0.0, 179.0).to_radians();
    let rr = right_deg.clamp(0.0, 179.0).to_radians();
    let p_left: Vec3 = [-guide_r * lr.sin(), 0.0, guide_r * lr.cos()];
    let p_right: Vec3 = [guide_r * rr.sin(), 0.0, guide_r * rr.cos()];
    vec![
        Geo::Line {
            start: [0.0; 3],
            end: p_left,
        },
        Geo::Line {
            start: [0.0; 3],
            end: p_right,
        },
    ]
}

fn build_handles(guide_r: f64, symmetrical: bool, left_deg: f64, right_deg: f64) -> serde_json::Value {
    let lr = left_deg.clamp(0.0, 179.0).to_radians();
    let rr = right_deg.clamp(0.0, 179.0).to_radians();
    let scale_deg = 180.0 / (PI * guide_r.max(5.0));
    let right_key = if symmetrical { "rs_left_angle" } else { "rs_right_angle" };
    let right_val = if symmetrical { left_deg } else { right_deg };
    json!([
        {
            "id": "rs_left",
            "key": "rs_left_angle",
            "label": "Left Angle",
            "pos": [-guide_r * lr.sin(), 0.0, guide_r * lr.cos()],
            "axis": [-lr.cos(), 0.0, -lr.sin()],
            "value": left_deg,
            "min": 0.0,
            "max": 120.0,
            "scale": scale_deg,
            "color": [255, 200, 80],
            "kind": "dot"
        },
        {
            "id": "rs_right",
            "key": right_key,
            "label": "Right Angle",
            "pos": [guide_r * rr.sin(), 0.0, guide_r * rr.cos()],
            "axis": [rr.cos(), 0.0, -rr.sin()],
            "value": right_val,
            "min": 0.0,
            "max": 120.0,
            "scale": scale_deg,
            "color": [95, 224, 184],
            "kind": "dot"
        }
    ])
}

pub fn resize(e: &Event) -> Reply {
    let system = e.text("rs_size_system", "us").to_owned();
    let detected_r = detect_rail_radius(e);
    let rail = curves(e).into_iter().find_map(|c| match &c.exact {
        Some(Geo::Circle {
            center,
            x,
            y,
            radius,
        }) if Some(*radius) == detected_r => Some((*center, x[1].abs() + y[1].abs())),
        _ => None,
    });
    let (center, tilt) = rail.unwrap_or(([0.; 3], 0.));
    if tilt > 1e-6 || (detected_r.is_none() && !e.flag("rs_manual_source", false)) {
        let r = Reply::ask("Ring Resizer: select the original XZ ring rail", json!({}))
            .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("select the original XZ ring rail or enable manual size")
        } else {
            r
        };
    }
    let from = if let Some(radius) = detected_r {
        radius
    } else if let Ok(mm) = lamynus_core::ring_size::rail_diameter_mm(&system, e.number("rs_ring_size", 7.0)) {
        mm / 2.
    } else {
        return Reply::ask("Ring Resizer: check original size", json!({}))
            .want(Want::Objects).refuse("invalid manual ring size");
    };
    let sizes: Vec<f64> = e
        .text("rs_sizes", "6, 8")
        .split([',', ';', ' '])
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.trim().parse().unwrap_or(f64::NAN))
        .collect();
    let gap = e.number("rs_spacing", 30.0);
    let protect_head = e.flag("rs_protect_head", true);
    let symmetrical = e.flag("rs_symmetrical", true);
    let left_angle_deg = e.number("rs_left_angle", 35.0);
    let right_angle_deg = if symmetrical {
        left_angle_deg
    } else {
        e.number("rs_right_angle", 35.0)
    };
    let transition_deg = e.number("rs_transition_angle", 25.0);
    let keep_original = e.flag("rs_keep_original", true);

    let objs = solids(e);
    let skipped_gems = e.selection.iter().filter(|s| s.gem.is_some()).count();
    let opts = ResizeOptions {
        protect_head,
        left_angle_deg,
        right_angle_deg,
        transition_deg,
    };

    if objs.is_empty() || sizes.is_empty() {
        let state = json!({
            "rs_detected_diameter": detected_r.map(|r| r * 2.0),
            "rs_skipped_gems": skipped_gems,
            "rs_solid_count": objs.len(),
        });
        let r = Reply::ask(
            "Ring Resizer: select the ring (gems excluded automatically), Enter",
            state,
        )
        .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("Ring Resizer: select the ring and list the sizes")
        } else {
            r
        };
    }

    if objs
        .iter()
        .any(|s| s.mesh.as_ref().is_none_or(|m| m.triangles.is_empty()))
        || !from.is_finite()
        || from <= 0.
        || sizes
            .iter()
            .any(|s| lamynus_core::ring_size::rail_diameter_mm(&system, *s).is_err())
    {
        return Reply::ask("Ring Resizer", json!({"rs_detected_diameter": detected_r.map(|r| r * 2.)}))
            .want(Want::Objects).refuse("invalid size or missing geometry");
    }
    let mut max_outer_r = (from + 3.0).max(10.0);
    for o in &objs {
        if let Some(m) = o.mesh.as_ref() {
            for v in &m.vertices {
                max_outer_r = max_outer_r.max((v[0] - center[0]).hypot(v[2] - center[2]));
            }
        }
    }
    let guide_r = max_outer_r * 1.25;

    let mut out = Vec::new();
    for (k, s) in sizes.iter().enumerate() {
        let to = inner_diameter(&system, *s) / 2.0;
        for o in &objs {
            let Some(src_mesh) = o.mesh.as_ref() else {
                continue;
            };
            let mut local = src_mesh.clone();
            for p in &mut local.vertices {
                *p = lamynus_addon_abi::session::sub(*p, center);
            }
            let mut m = resized_ring_protected(&local, from, to, &opts);
            for v in &mut m.vertices {
                *v = lamynus_addon_abi::session::add(*v, center);
                v[0] += gap * (k + 1) as f64;
            }
            out.push(Geo::Mesh {
                name: format!("Ring size {}", fmt(*s)),
                vertices: m.vertices,
                triangles: m.triangles,
                meta: None,
                layer: None,
            });
        }
    }

    let size_list = sizes.iter().map(|s| fmt(*s)).collect::<Vec<_>>().join(", ");
    let mode_tag = if protect_head {
        format!(
            "head protected ±{}°/{}°",
            fmt(left_angle_deg),
            fmt(right_angle_deg)
        )
    } else {
        "uniform shank".to_owned()
    };
    let what = format!("{} sizes ({size_list}) · {mode_tag}", sizes.len());

    if matches!(e.input, Input::Enter) {
        let mut r = Reply::finish(out).say(format!("Ring Resizer: {what}"));
        if !keep_original {
            r.delete = objs.iter().map(|s| s.id.clone()).collect();
        }
        return r;
    }

    let mut preview = out;
    if protect_head {
        for mut line in preview_cone_guides(guide_r, left_angle_deg, right_angle_deg) {
            if let Geo::Line { start, end } = &mut line {
                *start = lamynus_addon_abi::session::add(*start, center);
                *end = lamynus_addon_abi::session::add(*end, center);
            }
            preview.push(line);
        }
    }
    let mut state = json!({
        "rs_detected_diameter": detected_r.map(|r| r * 2.0),
        "rs_skipped_gems": skipped_gems,
        "rs_solid_count": objs.len(),
        "builder_handles": if protect_head {
            build_handles(guide_r, symmetrical, left_angle_deg, right_angle_deg)
        } else {
            json!([])
        }
    });
    if let Some(handles) = state["builder_handles"].as_array_mut() {
        for handle in handles {
            if let Ok(pt) = serde_json::from_value::<Vec3>(handle["pos"].clone()) {
                handle["pos"] = json!(lamynus_addon_abi::session::add(pt, center));
            }
        }
    }
    Reply::ask(
        format!("Ring Resizer: {what}. Adjust in the builder, Enter to create"),
        state,
    )
    .want(Want::Objects)
    .preview(preview)
}
