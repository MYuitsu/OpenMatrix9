// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix 8 Book 2 pp. 158–159. One group per endpoint click, including mirrors.
use lamynus_addon_abi::session::{Event, Geo, Input, Reply, Vec3, Want, dist, sub};
use lamynus_addon_geom::mesh::{self, Frame};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    tip: Option<Vec3>,
    groups: Vec<Vec<Support>>,
    reused: bool,
}

#[derive(Serialize, Deserialize)]
struct Support {
    start: Vec3,
    end: Vec3,
    diameters: [f64; 2],
}

impl Support {
    fn frame(&self) -> Frame {
        Frame::new(self.end, sub(self.start, self.end), [1., 0., 0.])
    }

    fn preview(&self) -> [Geo; 3] {
        let Frame { x, y, .. } = self.frame();
        [
            Geo::Line {
                start: self.start,
                end: self.end,
            },
            Geo::Circle {
                center: self.start,
                x,
                y,
                radius: self.diameters[0] / 2.,
            },
            Geo::Circle {
                center: self.end,
                x,
                y,
                radius: self.diameters[1] / 2.,
            },
        ]
    }

    fn mesh(&self) -> mesh::Mesh {
        let length = dist(self.start, self.end);
        mesh::revolve(
            &[
                (self.diameters[0] / 2., length),
                (self.diameters[1] / 2., 0.),
            ],
            32,
        )
        .placed(&self.frame())
    }
}

fn group(e: &Event, tip: Vec3, foot: Vec3, shared: bool) -> Result<Vec<Support>, &'static str> {
    let diameters = [
        e.number("pr_start_diameter", 0.55),
        e.number("pr_end_diameter", 1.2),
    ];
    if !diameters.iter().all(|d| (0.05..=10.).contains(d)) || diameters[0] >= diameters[1] {
        return Err("Use 0.05 to 10 mm with StartDiameter smaller than EndDiameter");
    }
    let mut items: Vec<Support> = Vec::new();
    for (mx, my) in [(false, false), (true, false), (false, true), (true, true)] {
        if mx && !e.flag("pr_mirror_x", false) || my && !e.flag("pr_mirror_y", false) {
            continue;
        }
        let mirror = |[x, y, z]: Vec3| [if mx { -x } else { x }, if my { -y } else { y }, z];
        let start = if shared { tip } else { mirror(tip) };
        let end = mirror(foot);
        let length = dist(start, end);
        if !length.is_finite() || length <= 1e-6 {
            return Err("Pick a distinct endpoint for every support");
        }
        if !items
            .iter()
            .any(|s| dist(s.start, start) < 1e-9 && dist(s.end, end) < 1e-9)
        {
            items.push(Support {
                start,
                end,
                diameters,
            });
        }
    }
    Ok(items)
}

pub fn step(e: &Event) -> Reply {
    let project = e.flag("pr_auto_project", true);
    let shared = !project && e.flag("pr_shared_start", false);
    let mut state: State = serde_json::from_value(e.state.clone()).unwrap_or_default();
    if matches!(e.input, Input::Start) {
        state = State::default();
    }
    if state.reused && !shared {
        state.tip = None;
        state.reused = false;
    }
    let mut hover = Vec::new();
    let mut error = None;
    match e.input {
        Input::Point { point } | Input::Hover { point } => {
            let clicked = matches!(e.input, Input::Point { .. });
            if let Some(tip) = state.tip {
                let mut foot = point;
                if project {
                    foot[2] = e
                        .selection
                        .iter()
                        .find(|s| s.name == "Support base" && s.mesh.is_some())
                        .map_or_else(|| e.number("pr_base_z", 0.), |s| s.bbox[1][2]);
                }
                match group(e, tip, foot, shared) {
                    Ok(items) if !clicked => hover = items,
                    Ok(_) if state.groups.len() >= 32 => {
                        error = Some("Finish this batch with Enter")
                    }
                    Ok(items) => {
                        state.groups.push(items);
                        state.reused = shared;
                        if !shared {
                            state.tip = None;
                        }
                    }
                    Err(message) if clicked => error = Some(message),
                    _ => {}
                }
            } else if clicked && point.iter().all(|v| v.is_finite()) {
                state.tip = Some(point);
            }
        }
        Input::Undo => {
            if state.tip.is_some() && !state.reused {
                state.tip = None;
            } else if let Some(last) = state.groups.pop() {
                state.tip = last.first().map(|s| s.start);
                state.reused = false;
            }
        }
        Input::Enter if !state.groups.is_empty() && (state.tip.is_none() || state.reused) => {
            let created = state
                .groups
                .iter()
                .flatten()
                .map(|s| s.mesh().geo("Tapered support", None, Some("Supports")))
                .collect();
            return Reply::finish(created).say("Tapered supports placed");
        }
        Input::Enter => error = Some("Complete a support before finishing"),
        _ => {}
    }
    let ready = !state.groups.is_empty() && (state.tip.is_none() || state.reused);
    let action = if state.tip.is_some() {
        "select end point"
    } else {
        "select start point"
    };
    let prompt = format!(
        "Tapered Supports ({}): {action}{}",
        state.groups.len(),
        if ready { " or Enter to finish" } else { "" }
    );
    let mut preview: Vec<_> = state
        .groups
        .iter()
        .flatten()
        .chain(&hover)
        .flat_map(Support::preview)
        .collect();
    if let Some(point) = state.tip {
        preview.push(Geo::Point { point });
    }
    let mut saved = json!(state);
    saved["can_accept"] = json!(ready);
    let mut reply = Reply::ask(prompt, saved).want(Want::Point).preview(preview);
    if state.tip.is_some() || !state.groups.is_empty() {
        reply.options.push(lamynus_addon_abi::session::OptionToken::action("Undo"));
    }
    if let Some(message) = error {
        reply.refuse(message)
    } else {
        reply
    }
}
