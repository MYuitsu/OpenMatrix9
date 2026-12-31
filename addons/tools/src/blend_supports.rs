// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 2 pp. 156–157. Keep clicks, not generated meshes, in the session.
//! Rebuild the pending chain when a diameter, mirror or continuity changes.
use lamynus_addon_abi::session::{
    Event, Geo, Input, OptionToken, Reply, Vec3, Want, add, cross, dist, dot, norm, scale, sub,
    unit,
};
use lamynus_addon_geom::{
    mesh::{self, Frame},
    sdf::closest_on_triangle,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Pick {
    p: Vec3,
    normal: Option<Vec3>,
}

fn pick(e: &Event, p: Vec3) -> Pick {
    // Use the face direction only at a contact. Do not move typed points
    // to an arbitrary nearby object or scan all faces on mouse motion.
    let mut normal = None;
    if !matches!(e.input, Input::Hover { .. }) {
        'faces: for m in e.selection.iter().filter_map(|s| s.mesh.as_ref()) {
            let v = |i: u32| m.vertices.get(i as usize).copied();
            for &[i, j, k] in &m.triangles {
                let (Some(a), Some(b), Some(c)) = (v(i), v(j), v(k)) else {
                    continue;
                };
                let n = cross(sub(b, a), sub(c, a));
                if norm(n) > 1e-10 && dist(closest_on_triangle(p, a, b, c), p) < 1e-4 {
                    normal = Some(unit(n));
                    break 'faces;
                }
            }
        }
    }
    Pick { p, normal }
}

struct Branch {
    path: Vec<Vec3>,
    diameters: [f64; 2],
}

impl Branch {
    fn new(e: &Event, a: Pick, b: Pick) -> Result<Self, &'static str> {
        let length = dist(a.p, b.p);
        let arm = e.number("pr_arm_length", 0.75);
        let tension = e.number("pr_blend_tension", 1.);
        let diameters = [
            e.number("pr_start_diameter", 0.55),
            e.number("pr_end_diameter", 0.55),
        ];
        if !(0.25..=3.).contains(&arm)
            || !(0.1..=3.).contains(&tension)
            || !diameters.iter().all(|d| (0.05..=10.).contains(d))
        {
            return Err("Check arm length, blend tension and diameters");
        }
        if !length.is_finite() || length <= (diameters[0] + diameters[1]) / 2. + 1e-6 {
            return Err("Pick endpoints farther apart than the contact radii");
        }
        let chord = unit(sub(b.p, a.p));
        let outward = add(a.normal.unwrap_or_default(), b.normal.unwrap_or_default());
        let side = sub(outward, scale(chord, dot(chord, outward)));
        let axis = if norm(side) > 1e-6 {
            unit(side)
        } else {
            Frame::new(a.p, chord, [0., 0., 1.]).x
        };
        let left = add(a.p, scale(axis, arm));
        let right = add(b.p, scale(axis, arm));
        let mut path = vec![a.p, left];
        let shape = e.text("pr_blend_continuity", "continuity");
        if shape != "position" {
            // Cubic end tangents follow the arms. In the quintic case the
            // first three and last three poles are collinear (zero end curvature).
            let h = length * tension / (1. + tension);
            let offset = |p, s| add(p, scale(axis, h * s));
            let poles = match shape {
                "continuity" => vec![left, offset(left, 1.), offset(right, 1.), right],
                "tangency" => vec![
                    left,
                    offset(left, 0.5),
                    offset(left, 1.),
                    offset(right, 1.),
                    offset(right, 0.5),
                    right,
                ],
                _ => return Err("Unknown blend continuity"),
            };
            for i in 1..24 {
                let t = i as f64 / 24.;
                let mut work = poles.clone();
                for n in (1..work.len()).rev() {
                    for j in 0..n {
                        work[j] = add(scale(work[j], 1. - t), scale(work[j + 1], t));
                    }
                }
                path.push(work[0]);
            }
        }
        path.extend([right, b.p]);
        Ok(Self { path, diameters })
    }

    fn geometry(&self, commit: bool) -> Vec<Geo> {
        let path = &self.path;
        let last = path.len() - 1;
        let axis = unit(sub(path[1], path[0]));
        let x = unit(cross(axis, sub(path[last], path[0])));
        if !commit {
            let mut lines = vec![Geo::Polyline {
                points: path.clone(),
                closed: false,
            }];
            for (i, d) in [0, last].into_iter().zip(self.diameters) {
                lines.push(Geo::Circle {
                    center: path[i],
                    x,
                    y: cross(axis, x),
                    radius: d / 2.,
                });
            }
            return lines;
        }
        let mut rings = Vec::with_capacity(path.len());
        for (i, &point) in path.iter().enumerate() {
            let before = unit(sub(point, path[i.saturating_sub(1)]));
            let after = unit(sub(path[(i + 1).min(last)], point));
            let frame = Frame::new(point, scale(add(before, after), -1.), x);
            let t = (i.max(1) - 1).min(last - 2) as f64 / (last - 2) as f64;
            let r = (self.diameters[0] * (1. - t) + self.diameters[1] * t) / 2.;
            rings.push(
                mesh::circle(r, 0., 24)
                    .into_iter()
                    .map(|p| frame.point(p))
                    .collect(),
            );
        }
        vec![mesh::ring_stack(&rings, Some(path[0]), Some(path[last])).geo("Blend support", None, Some("Supports"))]
    }
}

fn branches(e: &Event, picks: &[Pick]) -> Result<Vec<Branch>, &'static str> {
    let mut out: Vec<Branch> = Vec::new();
    for i in 1..picks.len() {
        let a = if e.flag("pr_chain", true) {
            picks[i - 1]
        } else {
            picks[0]
        };
        let base = Branch::new(e, a, picks[i])?;
        for (mx, my) in [(false, false), (true, false), (false, true), (true, true)] {
            if mx && !e.flag("pr_mirror_x", false) || my && !e.flag("pr_mirror_y", false) {
                continue;
            }
            let path: Vec<_> = base
                .path
                .iter()
                .map(|&[x, y, z]| [if mx { -x } else { x }, if my { -y } else { y }, z])
                .collect();
            if !out
                .iter()
                .any(|s| s.path.iter().zip(&path).all(|(&p, &q)| dist(p, q) < 1e-8))
            {
                out.push(Branch {
                    path,
                    diameters: base.diameters,
                });
            }
        }
    }
    Ok(out)
}

pub fn step(e: &Event) -> Reply {
    let mut picks: Vec<Pick> =
        serde_json::from_value(e.state["blend_picks"].clone()).unwrap_or_default();
    let mut error = None;
    let mut hover = None;
    match e.input {
        Input::Start => picks.clear(),
        Input::Undo => {
            picks.pop();
        }
        Input::Point { point } | Input::Hover { point } => {
            if !point.iter().all(|v| v.is_finite()) || picks.len() >= 33 {
                if matches!(e.input, Input::Point { .. }) {
                    error = Some("Check the point or finish this batch with Enter");
                }
            } else {
                let next = pick(e, point);
                if matches!(e.input, Input::Hover { .. }) {
                    hover = Some(next);
                } else {
                    picks.push(next);
                    if let Err(msg) = branches(e, &picks) {
                        picks.pop();
                        error = Some(msg);
                    }
                }
            }
        }
        _ => {}
    }
    let mut items = match branches(e, &picks) {
        Ok(v) => v,
        Err(msg) => {
            error = Some(msg);
            Vec::new()
        }
    };
    let ready = !items.is_empty() && error.is_none();
    if matches!(e.input, Input::Enter) {
        if ready {
            return Reply::finish(items.iter().flat_map(|b| b.geometry(true)).collect())
                .say("Blend supports placed");
        }
        error.get_or_insert("Pick a start and at least one endpoint");
    }
    let tip = if e.flag("pr_chain", true) {
        picks.last()
    } else {
        picks.first()
    }
    .map(|a| a.p);
    let saved =
        json!({"blend_picks":picks,"tip":tip,"can_accept":ready,"branch_count":items.len()});
    let prompt = format!(
        "Blend Supports ({}): {}",
        items.len(),
        match picks.len() {
            0 => "pick start",
            1 => "pick endpoint",
            _ => "pick endpoint or Enter to finish",
        }
    );
    if let Some(next) = hover {
        picks.push(next);
        if let Ok(result) = branches(e, &picks) {
            items = result;
        }
    }
    let mut preview: Vec<_> = items.iter().flat_map(|b| b.geometry(false)).collect();
    if let Some(point) = tip {
        preview.push(Geo::Point { point });
    }
    let mut reply = Reply::ask(prompt, saved).want(Want::Point).preview(preview);
    if tip.is_some() {
        reply.options.push(OptionToken::action("Undo"));
    }
    if let Some(reason) = error {
        reply.refuse(reason)
    } else {
        reply
    }
}
