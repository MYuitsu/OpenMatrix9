// SPDX-License-Identifier: LGPL-2.1-or-later
//! Manual Cylinder Supports: base, diameter, height, with remembered dimensions.
use lamynus_addon_abi::session::{Event, Input, Reply, Vec3, Want, add, dist, dot, fmt, sub};
use lamynus_addon_geom::mesh;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    cylinder_stage: String,
    base: Option<Vec3>,
    diameter: f64,
    height: f64,
    setting_diameter: f64,
    setting_height: f64,
}

fn dimensions_valid(diameter: f64, height: f64) -> bool {
    diameter.is_finite() && (0.3..=5.).contains(&diameter)
        && height.is_finite() && (0.5..=30.).contains(&height.abs())
}

fn geometry(e: &Event, base: Vec3, diameter: f64, height: f64) -> Vec<mesh::Mesh> {
    let mut centers = vec![base];
    for (x, y) in [(true, false), (false, true), (true, true)] {
        if (!x || e.flag("pr_mirror_x", false)) && (!y || e.flag("pr_mirror_y", false)) {
            let p = [if x { -base[0] } else { base[0] }, if y { -base[1] } else { base[1] }, base[2]];
            if !centers.iter().any(|&other| dist(other, p) < 1e-9) { centers.push(p); }
        }
    }
    centers.into_iter().map(|center| {
        let mut cylinder = mesh::cylinder(diameter / 2., height.min(0.), height.max(0.), 48);
        for p in &mut cylinder.vertices { *p = add(*p, center); }
        cylinder
    }).collect()
}

pub fn step(e: &Event) -> Reply {
    let diameter = e.number("pr_diameter", 1.2);
    let height = e.number("pr_cylinder_height", 4.);
    let mut state: State = serde_json::from_value(e.state.clone()).unwrap_or_default();
    if matches!(e.input, Input::Start) || state.cylinder_stage.is_empty() {
        state = State { cylinder_stage: "base".into(), diameter, height,
            setting_diameter: diameter, setting_height: height, ..Default::default() };
    }
    if state.setting_diameter != diameter { state.diameter = diameter; state.setting_diameter = diameter; }
    if state.setting_height != height { state.height = height; state.setting_height = height; }
    let mut preview_base = state.base;
    let mut preview_diameter = state.diameter;
    let mut preview_height = state.height;
    let mut error = None;
    let mut finish = false;
    match e.input {
        Input::Point { point } | Input::Hover { point } => {
            let clicked = matches!(e.input, Input::Point { .. });
            match state.cylinder_stage.as_str() {
                "base" => {
                    preview_base = Some(point);
                    if clicked {
                        state.base = Some(point);
                        if e.flag("_tools_shift", false) || e.flag("pr_define_dimensions", false) {
                            state.cylinder_stage = "diameter".into();
                        } else { finish = true; }
                    }
                }
                "diameter" => if let Some(base) = state.base {
                    let value = 2. * (point[0] - base[0]).hypot(point[1] - base[1]);
                    if value.is_finite() && (0.3..=5.).contains(&value) {
                        preview_diameter = value;
                        if clicked { state.diameter = value; state.cylinder_stage = "height".into(); }
                    } else if clicked { error = Some("Cylinder diameter must be between 0.3 and 5 mm"); }
                },
                "height" => if let Some(base) = state.base {
                    // In Top, mouse-up/down supplies height through CPlane Y;
                    // Front/Side use their vertical world-Z component.
                    let delta = sub(point, base);
                    let value = if e.plane.y[2].abs() > 0.5 { delta[2] } else { dot(delta, e.plane.y) };
                    if dimensions_valid(state.diameter, value) {
                        preview_height = value;
                        if clicked { state.height = value; finish = true; }
                    } else if clicked { error = Some("Cylinder height must be 0.5 to 30 mm above or below the base"); }
                },
                _ => {},
            }
        }
        Input::Enter => match state.cylinder_stage.as_str() {
            "diameter" if (0.3..=5.).contains(&state.diameter) => state.cylinder_stage = "height".into(),
            "height" => finish = true,
            _ => error = Some("Select the cylinder base point"),
        },
        Input::Undo => {
            if state.cylinder_stage == "height" { state.cylinder_stage = "diameter".into(); }
            else { state.cylinder_stage = "base".into(); state.base = None; preview_base = None; }
        }
        _ => {},
    }
    if !dimensions_valid(state.diameter, state.height) {
        error = Some("Use Diameter 0.3 to 5 mm and nonzero Height 0.5 to 30 mm");
        finish = false;
    }
    if finish && error.is_none() && let Some(base) = state.base {
        let created = geometry(e, base, state.diameter, state.height).into_iter()
            .map(|mesh| mesh.geo("Support cylinder", None, Some("Supports"))).collect();
        let mut reply = Reply::finish(created).say(format!("Cylinder Supports: diameter {} mm, height {} mm", fmt(state.diameter), fmt(state.height)));
        reply.state = json!({"cylinder_dimensions":{"diameter":state.diameter,"height":state.height}});
        return reply;
    }
    let prompt = match state.cylinder_stage.as_str() {
        "diameter" => format!("Cylinder Supports: set Diameter ({} mm), click or Enter", fmt(state.diameter)),
        "height" => format!("Cylinder Supports: set Height ({} mm), move up/down and click or Enter", fmt(state.height)),
        _ => "Cylinder Supports: select base; hold Shift to set diameter and height".into(),
    };
    let preview = preview_base.filter(|_| dimensions_valid(preview_diameter, preview_height))
        .map(|base| geometry(e, base, preview_diameter, preview_height).into_iter().flat_map(|mesh| mesh.wire()).collect())
        .unwrap_or_default();
    let dimensions = json!({"diameter":state.diameter,"height":state.height});
    let mut saved = serde_json::to_value(state).expect("finite cylinder state");
    saved["cylinder_dimensions"] = dimensions;
    let mut reply = Reply::ask(prompt, saved)
        .want(Want::Point).preview(preview);
    if reply.state["cylinder_stage"] != "base" {
        reply.options.push(lamynus_addon_abi::session::OptionToken::action("Undo"));
    }
    if let Some(error) = error { reply = reply.refuse(error); }
    reply
}
