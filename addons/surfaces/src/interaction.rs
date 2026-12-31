// SPDX-License-Identifier: LGPL-2.1-or-later
//! Viewport helpers. Geometry and hit points are always in millimetres.
use super::*;

pub(super) fn grip(e: &Event, count: usize) -> Option<usize> {
    e.settings
        .get("_surface_grip")?
        .as_u64()
        .and_then(|v| usize::try_from(v).ok())
        .filter(|&i| i < count)
}

pub(super) fn pair(r: &mut Reply, start: Vec3, end: Vec3) {
    if r.state.get("_handles").is_none() {
        r.state["_handles"] = json!([]);
    }
    if let Some(h) = r.state["_handles"].as_array_mut() {
        h.extend([json!(start), json!(end)]);
    }
    r.preview.push(Geo::Line { start, end });
}

/// A marker + direction arrow per closed section. Parameters refer to the original
/// curves, so every preview is evaluated from the source, without cumulative drift.
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Seams {
    edits: Vec<(f64, bool)>,
    natural: bool,
    flipping: bool,
}

impl Seams {
    pub fn manual(&self) -> bool {
        self.natural || !self.edits.is_empty()
    }

    pub fn update(&mut self, e: &Event, curves: &mut [Nc]) -> bool {
        if curves.is_empty() || !curves.iter().all(|c| c.closed(1e-6) && c.points.len() > 1) {
            return false;
        }
        let mut consumed = false;
        if let Input::Option { name, .. } = &e.input {
            match name.as_str() {
                "Natural" | "Automatic" => {
                    *self = Self {
                        natural: name == "Natural",
                        ..Self::default()
                    };
                    consumed = true;
                }
                "Flip" => {
                    self.flipping = !self.flipping;
                    consumed = true;
                }
                _ => {}
            }
        }
        let mut adjusted = curves.to_vec();
        if !self.manual() {
            exact::align_sections(&mut adjusted, true);
        }
        if self.edits.len() != curves.len() {
            self.edits.clear();
        }
        if let Input::Point { point } | Input::Hover { point } = &e.input
            && let Some(k) = grip(e, curves.len() * 2)
        {
            if self.edits.is_empty() {
                self.edits = curves
                    .iter()
                    .zip(&adjusted)
                    .map(|(src, c)| {
                        let u = src.closest(c.start());
                        let a = src.eval((u + 0.001) % 1.);
                        let b = src.eval((u + 0.999) % 1.);
                        (u, dist(a, c.eval(0.001)) > dist(b, c.eval(0.001)))
                    })
                    .collect();
            }
            let (u, flip) = &mut self.edits[k / 2];
            if self.flipping || k % 2 == 1 || e.flag("_surface_click", false) {
                *flip = !*flip;
            } else {
                *u = curves[k / 2].closest(*point);
            }
            self.flipping = false;
            consumed = true;
        }
        for (c, &(u, flip)) in curves.iter_mut().zip(&self.edits) {
            *c = c.with_seam(u);
            if flip {
                *c = c.reversed();
            }
        }
        consumed
    }

    pub fn show(&self, r: &mut Reply, curves: &[Nc]) {
        if r.done
            || curves.is_empty()
            || !curves.iter().all(|c| c.closed(1e-6) && c.points.len() > 1)
            || r.want == Want::Number
        {
            return;
        }
        let mut aligned = curves.to_vec();
        if !self.manual() {
            exact::align_sections(&mut aligned, true);
        }
        for c in &aligned {
            let (p, q) = (c.start(), c.eval(0.075));
            pair(r, p, q);
            let v = sub(q, p);
            let w = scale(
                unit(cross(v, cross(sub(c.eval(0.25), p), v))),
                norm(v) * 0.12,
            );
            for sign in [-1., 1.] {
                r.preview.push(Geo::Line {
                    start: q,
                    end: add(sub(q, scale(v, 0.26)), scale(w, sign)),
                });
            }
        }
        r.options
            .extend(["Flip", "Automatic", "Natural"].map(OptionToken::action));
        r.want = Want::Point;
        r.prompt = if self.flipping {
            "Select seam to flip".into()
        } else {
            "Drag seam or click arrow to flip. Press Enter when done".into()
        };
    }
}

pub(super) fn loft_input(e: &Event) -> Reply {
    let mut sub = e.clone();
    let mut seams: Seams = serde_json::from_value(e.state["seams"].clone()).unwrap_or_default();
    let mut picked: Vec<_> = sub
        .selection
        .iter_mut()
        .filter(|s| s.kind == "curve")
        .collect();
    let mut curves: Vec<_> = picked.iter().filter_map(|s| nc_of(s)).collect();
    if curves.len() < 2 || curves.len() != picked.len() || !curves.iter().all(|c| c.closed(1e-6)) {
        return loft(e);
    }
    if matches!(e.input, Input::Enter) && e.state.get("seams").is_none() {
        sub.input = Input::Start;
    }
    seams.update(e, &mut curves);
    if seams.manual() {
        sub.settings.insert("loft_seams".into(), json!("natural"));
        for (pick, c) in picked.iter_mut().zip(&curves) {
            pick.exact = Some(c.to_geo());
            pick.points = (0..48).map(|i| c.eval(i as f64 / 48.)).collect();
        }
    }
    let mut r = loft(&sub);
    if !r.done {
        r.state["seams"] = json!(seams);
        seams.show(&mut r, &curves);
    }
    r
}

#[derive(Serialize, Deserialize, Default)]
struct Split {
    target: String,
    dir: usize,
    cuts: Vec<Vec<(usize, f64)>>,
}

impl Split {
    fn pieces(&self, g: &Geo) -> Result<Vec<Geo>, String> {
        let mut pieces = vec![g.clone()];
        for axis in 0..2 {
            let mut cuts: Vec<_> = self
                .cuts
                .iter()
                .flatten()
                .filter(|x| x.0 == axis)
                .map(|x| x.1)
                .collect();
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-7);
            if pieces.len() * (cuts.len() + 1) > 256 {
                return Err("too many surface pieces".into());
            }
            let mut next = vec![];
            for mut piece in pieces {
                let mut last = 0.;
                for &cut in &cuts {
                    let (x, y) = lamynus_addon_geom::surfedit::split_at(
                        &piece,
                        axis,
                        (cut - last) / (1. - last),
                    )?;
                    last = cut;
                    next.push(x);
                    piece = y;
                }
                next.push(piece);
            }
            pieces = next;
        }
        Ok(pieces)
    }
}

/// Retain the source surface while collecting cuts. Split at sorted parameters
/// in the remaining interval, never by distance on already split pieces.
pub(super) fn split_input(e: &Event) -> Reply {
    let mut st: Split = serde_json::from_value(e.state.clone()).unwrap_or_default();
    let sel = nurbs_surfaces(e);
    let [(obj, f)] = sel.as_slice() else {
        let r = Reply::ask("Select a single surface to split", Value::Null).want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("Select one surface")
        } else {
            r
        };
    };
    if matches!(e.input, Input::Selection) {
        return Reply::ask("Press Enter to confirm surface", Value::Null).want(Want::Objects);
    }
    let ready = st.target == obj.id;
    if !ready {
        st = Split {
            target: obj.id.clone(),
            ..Default::default()
        };
    }
    let dirs = ["U", "V", "Both"];
    let mut error = None;
    let mut hover = Vec::new();
    match &e.input {
        Input::Option { name, value } if name == "Direction" => {
            if let Some(v) = value {
                if let Some(i) = dirs.iter().position(|s| s.eq_ignore_ascii_case(v)) {
                    st.dir = i;
                } else {
                    error = Some("Choose U, V or Both".into());
                }
            } else {
                st.dir = (st.dir + 1) % 3;
            }
        }
        Input::Option { name, .. } if name == "Toggle" => st.dir = usize::from(st.dir == 0),
        Input::Undo => {
            st.cuts.pop();
        }
        Input::Point { point } | Input::Hover { point } => {
            let (a, b) = f.closest_st(*point);
            let cuts: Vec<_> = [(0, a), (1, b)]
                .into_iter()
                .filter(|(d, _)| st.dir == 2 || st.dir == *d)
                .collect();
            if matches!(e.input, Input::Hover { .. }) {
                hover = cuts;
            } else if cuts.iter().any(|(_, t)| !(1e-8..=1. - 1e-8).contains(t)) {
                error = Some("Pick inside the surface".into());
            } else if st.cuts.len() >= 255 {
                error = Some("too many cuts".into());
            } else {
                st.cuts.push(cuts);
            }
        }
        Input::Enter if ready => {
            if st.cuts.is_empty() {
                error = Some("Pick an isocurve".into());
            } else {
                match st.pieces(obj.exact.as_ref().unwrap()) {
                    Ok(mut pieces) => {
                        let first = pieces.remove(0);
                        let mut r = Reply::finish(pieces);
                        r.replace.push(Replacement {
                            id: obj.id.clone(),
                            geo: first,
                        });
                        return r;
                    }
                    Err(why) => error = Some(why),
                }
            }
        }
        _ => {}
    }
    let mut r = Reply::ask("Pick isocurves. Press Enter when done", json!(st)).want(Want::Point);
    r.options
        .push(OptionToken::choice("Direction", dirs[st.dir], &dirs));
    r.options.push(OptionToken::action("Toggle"));
    if !st.cuts.is_empty() {
        r.options.push(OptionToken::action("Undo"));
    }
    r.preview.extend(
        st.cuts
            .iter()
            .flatten()
            .chain(&hover)
            .map(|&(axis, t)| f.isocurve(axis, t)),
    );
    r.error = error;
    r
}

pub(super) fn tween_input(e: &Event) -> Reply {
    let flow = Flow::new("Tween Surfaces")
        .no_selection()
        .plain()
        .num("NumberOfSurfaces", e.number("tw_count", 1.))
        .choice("MatchMethod", &["None", "Refit", "SamplePoints"], "None")
        .num("SampleNumber", 16.);
    let make = |c: &Collected| -> Result<Vec<Geo>, String> {
        let ss = nurbs_surfaces(e);
        if ss.len() != 2 {
            return Err("Select two surfaces".into());
        }
        let n = c.num(&flow, "NumberOfSurfaces");
        if n.fract() != 0. || !(1. ..=50.).contains(&n) {
            return Err("Choose 1 to 50 surfaces".into());
        }
        let mut out = lamynus_addon_geom::surfedit::tween(
            ss[0].0.exact.as_ref().unwrap(),
            ss[1].0.exact.as_ref().unwrap(),
            n as usize,
        )?;
        let method = c.opt(&flow, "MatchMethod");
        if method != "None" {
            let samples = c.num(&flow, "SampleNumber");
            if samples.fract() != 0. || !(4. ..=100.).contains(&samples) {
                return Err("Choose 4 to 100 samples".into());
            }
            for g in &mut out {
                let s = Srf::of(g).ok_or("no surface to sample")?;
                let count = if method == "Refit" {
                    32
                } else {
                    samples as usize
                };
                *g = surface_through(&grid(&s, count, count), [3, 3])
                    .ok_or("could not fit tween surface")?;
            }
        }
        Ok(out)
    };
    let mut r = flow.step(
        e,
        &|c, _| Show {
            geo: make(c).unwrap_or_default(),
            ..Default::default()
        },
        &|c| Ok(Reply::finish(make(c)?)),
    );
    if !r.done && r.want == Want::Objects {
        r.prompt = match nurbs_surfaces(e).len() {
            0 => "Select start surface",
            1 => "Select end surface",
            2 => "Press Enter to create intermediate surfaces",
            _ => "Select two surfaces",
        }
        .into();
    }
    r
}

/// Collect rail and profile sets independently. Split each profile at consecutive
/// rail contacts and sweep those spans, so intermediate rails constrain the result.
pub(super) fn multi_input(e: &Event) -> Reply {
    let cs = curves(e);
    if matches!(e.input, Input::Start) && cs.len() >= 3 || e.state.get("preselection").is_some() {
        let mut r = multi_rail(e);
        if !r.done {
            r.state["preselection"] = json!(true);
        }
        return r;
    }
    let ids: Vec<String> = serde_json::from_value(e.state["rails"].clone()).unwrap_or_default();
    let ask = |rails: &[String]| {
        Reply::ask(
            if rails.is_empty() {
                "Select two to four rails. Press Enter when done"
            } else {
                "Select at least two profiles. Press Enter when done"
            },
            json!({"rails":rails}),
        )
        .want(Want::Objects)
    };
    if ids.is_empty() {
        if !matches!(e.input, Input::Enter) {
            return ask(&[]);
        }
        if !(2..=4).contains(&cs.len()) {
            return ask(&[]).refuse("Select two to four rails");
        }
        return ask(&cs.iter().map(|s| s.id.clone()).collect::<Vec<_>>());
    }
    let Some(rails) = ids
        .iter()
        .map(|id| nc_of(cs.iter().find(|s| s.id == *id)?))
        .collect::<Option<Vec<_>>>()
    else {
        return ask(&[]).refuse("Reselect rails");
    };
    let sections: Vec<_> = cs
        .iter()
        .filter(|s| !ids.contains(&s.id))
        .filter_map(|s| nc_of(s))
        .collect();
    let finish = matches!(e.input, Input::Enter);
    let mut r = ask(&ids);
    if sections.len() < 2 {
        if finish {
            r.error = Some("Select at least two profiles".into());
        }
        return r;
    }
    let tol = e.number("sw_tolerance", 0.001).max(1e-6);
    let opts = sweep::Options2 {
        tol,
        ..Default::default()
    };
    let mut out = vec![];
    for pair in rails.windows(2) {
        let mut spans = vec![];
        for c in &sections {
            if rails.len() == 2 {
                spans.push(c.clone());
                continue;
            }
            let Some(span) = sweep::profile_span(c, &pair[0], &pair[1]) else {
                return r.refuse("Choose distinct rail contacts on every profile");
            };
            spans.push(span);
        }
        match sweep::sweep2(&pair[0], &pair[1], &spans, &opts) {
            Ok(s) => out.push(s.geo()),
            Err(why) => return r.refuse(why),
        }
    }
    if finish {
        Reply::finish(out)
    } else {
        r.preview(out)
    }
}

/// Enter at the axis-end prompt picks the normal of the active construction plane.
pub(super) fn revolve_input(e: &Event) -> Reply {
    let c: Collected = serde_json::from_value(e.state.clone()).unwrap_or_default();
    let mut sub = e.clone();
    if matches!(e.input, Input::Enter)
        && c.pending.is_none()
        && c.p(1).is_none()
        && let Some(p) = c.p(0)
    {
        sub.input = Input::Point {
            point: add(p, e.plane.normal()),
        };
    }
    let mut r = revolve(&sub);
    if !r.done && r.prompt == "End of revolve axis" {
        r.prompt = "End of revolve axis. Press Enter for CPlane Z".into();
    }
    r
}

/// Circumradius through neighbours of the picked parameter, using a one-sided
/// stencil at an endpoint. Straight lines do not yield a finite radius.
pub(super) fn radius_at(s: &Selected, pick: Option<Vec3>) -> Option<f64> {
    match s.exact.as_ref() {
        Some(Geo::Circle { radius, .. } | Geo::Arc { radius, .. }) => return Some(*radius),
        Some(Geo::Line { .. }) => return None,
        _ => {}
    }
    let c = nc_of(s)?;
    let h = 1e-4;
    let t = c.closest(pick?).clamp(h, 1. - h);
    let (a, b, d) = (c.eval(t - h), c.eval(t), c.eval(t + h));
    let area = norm(cross(sub(b, a), sub(d, a)));
    if area < 1e-12 * dist(a, b) * dist(a, d) {
        return None;
    }
    let r = dist(a, b) * dist(b, d) * dist(d, a) / (2. * area);
    (r.is_finite() && r > 0.).then_some(r)
}
