// SPDX-License-Identifier: LGPL-2.1-or-later
//! Blends and Match as Matrix (Rhino) runs them. Each curve is picked near the end to use.
//!
//! - Quick Curve Blend (`Blend`): `Select first curve near end ( Continuity=Curvature )`,
//!   then the second; the blend is made at once.
//! - Adjustable Curve Blend (`BlendCrv`): `Select first curve to blend - select near end`,
//!   the second, then the Adjust Curve Blend choices on the command line
//!   (`Continuity1=Curvature Continuity2=Curvature Flip1 Flip2 Bulge1 Bulge2 Join`), Enter.
//! - Arc Blend (`ArcBlend`): two tangent arcs; `AlternateSolution`, `RadiusDifference`, `Join`.
//! - Match Curve (`Match`): `Select open curve to change - select near end`, `Select open
//!   curve to match - select near end`, then `Continuity`, `PreserveOtherEnd`, `Join`, Enter.
use lamynus_addon_abi::session::{Event, Geo, Replacement, Reply, Vec3, add, dist, dot, scale, sub};
use lamynus_addon_geom::blend::{self, Continuity, End};
use lamynus_addon_geom::cmd::{Answer, Collected, Flow, Need, Show};
use lamynus_addon_geom::join;
use lamynus_addon_geom::pick::CurveRef;

/// Normalized locations survive edits to the source curves. The preview,
/// final operation and history producer share the same construction.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct BlendSide {
    pub parameter: f64,
    pub order: usize,
    pub bulge: f64,
    pub reverse: bool,
    pub direction: Option<Vec3>,
}

pub fn blend_curve(curves: [&CurveRef; 2], sides: [BlendSide; 2]) -> Result<Geo, String> {
    let side = |i: usize| -> Result<_, String> {
        let rule = sides[i];
        if !(0.0..=1.0).contains(&rule.parameter) || !rule.bulge.is_finite() || rule.bulge <= 0. {
            return Err("Invalid blend parameter or bulge".into());
        }
        let continuity = Continuity::parse(Continuity::NAMES.get(rule.order).ok_or("Invalid continuity")?);
        let mut end = blend::end_of(curves[i], rule.parameter, !rule.reverse);
        if let Some(v) = rule.direction {
            let n = lamynus_addon_abi::session::norm(v);
            if !n.is_finite() || n < 1e-9 {
                return Err("Choose a direction".into());
            }
            end.d[0] = scale(v, 1. / n);
        }
        Ok((end, continuity))
    };
    let (a, ca) = side(0)?;
    let (b, cb) = side(1)?;
    if dist(a.point, b.point) < 1e-9 {
        return Err("The ends already meet".into());
    }
    Ok(blend::bezier_blend(&a, ca, &b, cb, sides.map(|s| s.bulge)))
}

/// Which end of each picked curve: the end nearest the pick (for preselected curves, the
/// ends nearest each other). Returns `(curve, end parameter 0|1)` for both.
fn ends(c: &Collected) -> Option<((CurveRef, f64), (CurveRef, f64))> {
    // A point has only position continuity. Its constant evaluator supplies
    // the endpoint without creating a temporary document entity.
    let input = |i: usize| match c.answers.get(i)? {
        Answer::Curve(cv, t) => Some((cv.clone(), *t)),
        Answer::Point(p) => Some((CurveRef {
            id: format!("point:{i}"),
            pts: vec![*p, *p],
            ..Default::default()
        }, Some(0.))),
        _ => None,
    };
    let (a, ta) = input(0)?;
    let (b, tb) = input(1)?;
    let near = |cv: &CurveRef, t: Option<f64>, other: &CurveRef| -> f64 {
        match t {
            Some(t) if !cv.closed => {
                if t < 0.5 {
                    0.0
                } else {
                    1.0
                }
            }
            Some(t) => t,
            None => {
                let d0 = dist(cv.at(0.0), other.closest(cv.at(0.0)).1);
                let d1 = dist(cv.at(1.0), other.closest(cv.at(1.0)).1);
                if d0 <= d1 { 0.0 } else { 1.0 }
            }
        }
    };
    let ea = near(&a, ta, &b);
    let eb = near(&b, tb, &a);
    Some(((a, ea), (b, eb)))
}

fn finish(
    label: &str,
    made: Vec<Geo>,
    join_into: Option<(&CurveRef, &CurveRef)>,
) -> Result<Reply, String> {
    if let Some((a, b)) = join_into {
        let mut pieces = Vec::new();
        if !a.id.starts_with("point:") {
            pieces.push(a.geo());
        }
        pieces.extend(made);
        if !b.id.starts_with("point:") {
            pieces.push(b.geo());
        }
        if pieces.len() == 1 {
            return Ok(Reply::finish(pieces).say(format!("{label}: done")));
        }
        let joined = join::join(&pieces, 1e-6).ok_or("The curves do not join")?;
        if a.id.starts_with("edge:") || b.id.starts_with("edge:") {
            return Ok(Reply::finish(vec![joined]).say(format!("{label}: joined")));
        }
        let (a, b) = if a.id.starts_with("point:") { (b, a) } else { (a, b) };
        let mut r = Reply::finish(Vec::new()).say(format!("{label}: joined"));
        r.replace.push(Replacement {
            id: a.id.clone(),
            geo: joined,
        });
        if b.id != a.id && !b.id.starts_with("point:") {
            r.delete.push(b.id.clone());
        }
        return Ok(r);
    }
    Ok(Reply::finish(made).say(format!("{label}: done")))
}

fn edge_normal(e: &Event, c: &Collected) -> Option<Vec3> {
    let taken: Vec<_> = c.curve(0).map(|(cv, _)| cv.id.as_str()).into_iter().collect();
    let (edge, parameter) = CurveRef::picked(e, &taken)?;
    let p = edge.at(parameter?);
    let selected = e.selection.iter().find(|s| s.id == edge.id)?;
    let face = selected.sub.first()?.exact.as_ref()?;
    let surface = match face {
        Geo::Trimmed { surface, .. } => surface.as_ref(),
        other => other,
    };
    let srf = lamynus_addon_geom::nurbs::Srf::of(surface)?;
    let (u, v) = srf.closest_st(p);
    let n = srf.normal_st(u, v);
    (dist(srf.at_st(u,v), p) < 1e-4 && lamynus_addon_abi::session::norm(n) > 1e-10)
        .then_some(n)
}

/// Quick Curve Blend and Adjustable Curve Blend.
pub(crate) fn blend(e: &Event, adjustable: bool) -> Reply {
    let label = if adjustable {
        "Adjustable Curve Blend"
    } else {
        "Quick Curve Blend"
    };
    let mut flow = if adjustable {
        Flow::new(label)
            .curve("Select first curve to blend - select near end")
            .curve("Select second curve to blend - select near end")
            .confirm("Adjust the blend. Press Enter when done")
            .choice("Continuity1", &Continuity::NAMES, "Curvature")
            .choice("Continuity2", &Continuity::NAMES, "Curvature")
            .toggle("Flip1", false)
            .toggle("Flip2", false)
            .num("Bulge1", 1.0)
            .num("Bulge2", 1.0)
            .toggle("Trim", false)
            .toggle("Join", false)
            .toggle("ShowCurvature", false)
    } else {
        Flow::new(label)
            .curve("Select first curve near end")
            .curve("Select second curve near end")
            .choice("Continuity1", &["Position", "Tangency", "Curvature"], "Curvature")
            .choice("Continuity2", &["Position", "Tangency", "Curvature"], "Curvature")
    };
    flow.label = label.into();
    let mut angled = e.clone();
    if adjustable {
        use lamynus_addon_abi::session::Input;
        use lamynus_addon_geom::cmd::{load, save};
        let mut c: Collected = load(e);
        let index = c.answers.len();
        if index < 2 {
            let key = format!("_pick{index}");
            if let Input::Option { name, .. } = &e.input
                && matches!(name.as_str(), "Point" | "Edges" | "Curves")
            {
                c.options.insert(key.clone(), name.clone());
                angled.state = save(&c);
                angled.selection.clear();
                angled.input = Input::Selection;
            }
            match c.options.get(&key).map(String::as_str) {
                Some("Point") => flow.needs[index] = Need::Point("Point to blend to".into()),
                Some("Edges") => {
                    flow.needs[index] = Need::Curve("Select surface edge near end".into());
                    angled.selection.retain(|s| s.id.starts_with("edge:"));
                }
                // In the default mode a Ctrl+Shift sub-pick also supplies an
                // explicit edge. Selecting Curves explicitly clears this override.
                Some("Curves") => {
                    angled.selection.retain(|s| !s.id.starts_with("edge:"));
                }
                _ => {}
            }
        }
    }
    if !adjustable && e.flag("_curve_interactive", false) {
        use lamynus_addon_abi::session::Input;
        use lamynus_addon_geom::cmd::{load, save};
        let mut c: Collected = load(e);
        flow = flow.toggle("AtAngle", false);
        let index = c.answers.len();
        if index < 2 {
            let key = format!("_perpendicular{index}");
            if let Input::Option { name, value } = &e.input
                && name == "Perpendicular"
            {
                let was_on = c.options.remove(&key).is_some();
                c.options.remove(&format!("_normal{index}"));
                if value.as_ref().map_or(!was_on, |v| v.eq_ignore_ascii_case("Yes")) {
                    c.options.insert(key.clone(), "Yes".into());
                    c.options.remove("AtAngle");
                }
                angled.input = Input::Selection;
                angled.selection.clear();
                angled.state = save(&c);
            }
            if c.options.contains_key(&key) {
                flow.needs[index] = Need::Curve("Select an edge of a single surface".into());
                angled.selection.retain(|s| s.id.starts_with("edge:"));
                if matches!(e.input, Input::Selection) && !angled.selection.is_empty() {
                    if let Some(n) = edge_normal(&angled, &c) {
                        c.options.insert(format!("_normal{index}"), serde_json::json!(n).to_string());
                        angled.state = save(&c);
                    } else {
                        // Keep the pick pending, including for ambiguous shared edges.
                        angled.selection.clear();
                    }
                }
            }
        }
        if let Input::Option { name, value } = &e.input
            && name == "AtAngle"
        {
            let on = value
                .as_ref()
                .map_or(!c.yes(&flow, name), |v| v.eq_ignore_ascii_case("Yes"));
            if on {
                for i in 0..2 {
                    c.options.remove(&format!("_perpendicular{i}"));
                    c.options.remove(&format!("_normal{i}"));
                }
            }
            c.options
                .insert(name.clone(), if on { "Yes" } else { "No" }.into());
            c.answers.truncate(2);
            angled.state = save(&c);
            angled.input = Input::Selection;
        }
        if c.yes(&flow, "AtAngle") {
            flow = flow
                .point("Point on first edge")
                .point("Direction at start");
        }
    }
    let e = &angled;
    let trimming = |c: &Collected| adjustable && c.yes(&flow, "Trim");
    let make = |c: &Collected| -> Result<(Geo, [BlendSide; 2]), String> {
        let ((a, ta), (b, tb)) = ends(c).ok_or("pick two curves")?;
        let (ca, cb, flips, bulge) = if adjustable {
            (
                Continuity::parse(c.opt(&flow, "Continuity1")),
                Continuity::parse(c.opt(&flow, "Continuity2")),
                [c.yes(&flow, "Flip1"), c.yes(&flow, "Flip2")],
                [c.num(&flow, "Bulge1"), c.num(&flow, "Bulge2")],
            )
        } else {
            (
                Continuity::parse(c.opt(&flow, "Continuity1")),
                Continuity::parse(c.opt(&flow, "Continuity2")),
                [false, false],
                [1.0, 1.0],
            )
        };
        if bulge.iter().any(|b| *b <= 0.0) {
            return Err("Bulge must be more than 0".into());
        }
        let mut sides = [0, 1].map(|i| {
            let (cv, t) = [(&a, ta), (&b, tb)][i];
            BlendSide {
                parameter: if flips[i] && !cv.closed { 1. - t } else { t },
                reverse: flips[i] && cv.closed,
                order: if cv.id.starts_with("point:") { 0 } else { [ca, cb][i].order() },
                bulge: bulge[i],
                direction: None,
            }
        });
        if trimming(c) {
            for (i, side) in sides.iter_mut().enumerate() {
                if let Some(Answer::Curve(cv, Some(t))) = c.answers.get(i)
                    && !cv.closed && !cv.id.starts_with("edge:") && !flips[i]
                {
                    side.parameter = *t;
                }
            }
        }
        if !adjustable {
            let sources = [&a, &b];
            for i in 0..2 {
                if c.options.contains_key(&format!("_perpendicular{i}")) {
                    sides[i].parameter = c.curve(i).and_then(|(_, t)| t).ok_or("Pick a point on the surface edge")?;
                }
            }
            let points = [0, 1].map(|i| sources[i].at(sides[i].parameter));
            for i in 0..2 {
                if c.options.contains_key(&format!("_perpendicular{i}")) {
                    let n = c.options.get(&format!("_normal{i}"))
                        .and_then(|s| serde_json::from_str::<Vec3>(s).ok())
                        .ok_or("Select an edge of a single surface")?;
                    let toward = sub(points[1-i], points[i]);
                    sides[i].direction = Some(if dot(n, toward) < 0. { scale(n, -1.) } else { n });
                }
            }
        }
        if !adjustable && let (Some(p), Some(q)) = (c.p(0), c.p(1)) {
            let (t, start) = a.closest(p);
            let tangent = a.tangent(t);
            let side = lamynus_addon_abi::session::unit(lamynus_addon_abi::session::cross(
                e.plane.normal(),
                tangent,
            ));
            let v = sub(q, start);
            let (u, w) = (dot(v, tangent), dot(v, side));
            let direction = if e.flag("_curve_shift", false) {
                if u.abs() > w.abs() {
                    scale(tangent, u)
                } else {
                    scale(side, w)
                }
            } else {
                add(scale(tangent, u), scale(side, w))
            };
            if lamynus_addon_abi::session::norm(direction) < 1e-9 {
                return Err("Choose a direction".into());
            }
            sides[0].parameter = t;
            sides[0].direction = Some(direction);
        }
        for (end, key) in sides.iter_mut().zip(["_dir0", "_dir1"]) {
            if let Some(v) = c
                .options
                .get(key)
                .and_then(|s| serde_json::from_str::<Vec3>(s).ok())
            {
                end.direction = Some(v);
            }
        }
        Ok((blend_curve([&a, &b], sides)?, sides))
    };
    let joining = |c: &Collected| adjustable && c.yes(&flow, "Join");
    let mut reply = flow.step(
        e,
        &|c, h| Show {
            geo: if !adjustable && c.p(0).is_some() && h.is_some() {
                let mut preview = c.clone();
                preview
                    .answers
                    .push(lamynus_addon_geom::cmd::Answer::Point(h.unwrap()));
                make(&preview).map(|m| m.0).into_iter().collect()
            } else {
                make(c).map(|m| m.0).into_iter().collect()
            },
            ..Default::default()
        },
        &|c| {
            let (g, sides) = make(c)?;
            let ((mut a, _), (mut b, _)) = ends(c).ok_or("Pick two curves")?;
            let mut replacements = Vec::new();
            if trimming(c) {
                for (cv, side) in [&mut a, &mut b].into_iter().zip(sides) {
                    let t = side.parameter;
                    if cv.closed || cv.id.starts_with("edge:") || t.min(1.-t) < 1e-9 {
                        continue;
                    }
                    if cv.exact.is_none() {
                        return Err("Trim requires an exact open curve".into());
                    }
                    let geo = if t < 0.5 { cv.sub(t, 1.) } else { cv.sub(0., t) }
                        .ok_or("Cannot trim the input curve")?;
                    cv.exact = Some(geo.clone());
                    replacements.push(Replacement {id:cv.id.clone(), geo});
                }
            }
            if joining(c) {
                let mut r = finish(label, vec![g], Some((&a, &b)))?;
                if r.replace.is_empty() { r.replace = replacements; }
                return Ok(r);
            }
            let mut r = finish(label, vec![g], None)?;
            r.replace = replacements;
            if r.replace.is_empty() && a.exact.is_some() && b.exact.is_some()
                && !a.id.starts_with("edge:") && !b.id.starts_with("edge:")
            {
                r.state = serde_json::json!({"blend_sources":[a.id,b.id],"blend_sides":sides});
            }
            Ok(r)
        },
    );
    if !adjustable && !reply.done && e.flag("_curve_interactive", false) {
        let state: Collected = serde_json::from_value(reply.state.clone()).unwrap_or_default();
        let n = state.answers.len();
        if n < 2 {
            let on = state.options.contains_key(&format!("_perpendicular{n}"));
            reply.state["_edge_pick"] = serde_json::json!(on);
            reply.options.push(lamynus_addon_abi::session::OptionToken::toggle("Perpendicular", on));
        }
    }
    if adjustable && !reply.done {
        use lamynus_addon_abi::session::OptionToken;
        let state: Collected = serde_json::from_value(reply.state.clone()).unwrap_or_default();
        let n = state.answers.len();
        if n < 2 && state.pending.is_none() {
            let mode = state.options.get(&format!("_pick{n}")).map(String::as_str).unwrap_or("Curves");
            reply.state["_edge_pick"] = serde_json::json!(mode == "Edges");
            reply.options.retain(|o| o.name == "Undo");
            for option in ["Edges", "Point", "Curves"] {
                if option != mode {
                    reply.options.push(OptionToken::action(option));
                }
            }
        }
        for (i, answer) in state.answers.iter().take(2).enumerate() {
            if matches!(answer, Answer::Point(_)) {
                for key in ["Continuity", "Flip", "Bulge"] {
                    reply.options.retain(|o| o.name != format!("{key}{}", i + 1));
                }
            }
        }
    }
    reply
}

/// Arc Blend: two tangent arcs between the picked ends.
pub(crate) fn arc_blend(e: &Event) -> Reply {
    let flow = Flow::new("Arc Blend")
        .curve("Select first curve near end")
        .curve("Select second curve near end")
        .confirm("Select arc blend point to adjust. Press Enter when done")
        .toggle("AlternateSolution", false)
        .num("RadiusDifference", 0.0)
        .toggle("Join", false);
    let make = |c: &Collected| -> Result<Vec<Geo>, String> {
        let ((a, ta), (b, tb)) = ends(c).ok_or("pick two curves")?;
        let ea: End = blend::end_of(&a, ta, true);
        let eb: End = blend::end_of(&b, tb, true);
        // Travel: leave a along its outward tangent, arrive at b against its own.
        let arrive = scale(eb.d[0], -1.0);
        if let Some(ratio) = c.options.get("_ratio").and_then(|s| s.parse::<f64>().ok()) {
            return blend::biarc(
                ea.point,
                ea.d[0],
                eb.point,
                arrive,
                ratio,
                c.yes(&flow, "AlternateSolution"),
            )
            .map(|a| a.to_vec())
            .ok_or_else(|| "No arc blend for these ends".to_string());
        }
        if c.options
            .get("RadiusDifference")
            .and_then(|s| s.parse::<f64>().ok())
            == Some(0.)
        {
            return blend::balanced_biarc(
                ea.point,
                ea.d[0],
                eb.point,
                arrive,
                c.yes(&flow, "AlternateSolution"),
            )
            .map(|a| a.to_vec())
            .ok_or_else(|| "No arc blend for these ends".to_string());
        }
        let arcs = blend::biarc_with_difference(
            ea.point,
            ea.d[0],
            eb.point,
            arrive,
            c.num(&flow, "RadiusDifference"),
            c.yes(&flow, "AlternateSolution"),
        )
        .ok_or("No arc blend for these ends")?;
        Ok(arcs.to_vec())
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: make(c).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let arcs = make(c)?;
            let pair = ends(c);
            match (&pair, c.yes(&flow, "Join")) {
                (Some(((a, _), (b, _))), true) => finish("Arc Blend", arcs, Some((a, b))),
                _ => finish("Arc Blend", arcs, None),
            }
        },
    )
}

/// Match Curve: change the end of the first curve to meet the second with the chosen
/// continuity, keeping the other end as asked.
pub(crate) fn match_curve(e: &Event) -> Reply {
    let flow = Flow::new("Match Curve")
        .curve("Select open curve to change - select near end")
        .curve("Select open curve to match - select near end")
        .confirm("Match. Press Enter when done")
        .choice(
            "Continuity",
            &["Position", "Tangency", "Curvature"],
            "Curvature",
        )
        .choice(
            "PreserveOtherEnd",
            &["None", "Position", "Tangency", "Curvature"],
            "Position",
        )
        .toggle("AverageCurves", false)
        .toggle("Join", false)
        .toggle("Merge", false);
    // Rhino 5 AverageCurves: both curves move to meet halfway; the second keeps its
    // own direction there and the first matches it.
    let averaged = |c: &Collected| -> Option<(CurveRef, f64)> {
        let ((a, ta), (b, tb)) = ends(c)?;
        if !c.yes(&flow, "AverageCurves") {
            return Some((b, tb));
        }
        let ea = blend::end_of(&a, ta, true);
        let eb = blend::end_of(&b, tb, true);
        let mid = scale(add(ea.point, eb.point), 0.5);
        let goal = End {
            point: mid,
            d: [scale(eb.d[0], -1.0), eb.d[1], eb.d[2], eb.d[3]],
        };
        let moved = matched(&b, tb >= 0.5, &goal, Continuity::Position, Some(Continuity::Position))?;
        let t = if tb >= 0.5 { 1.0 } else { 0.0 };
        Some((CurveRef { exact: Some(moved), ..b.clone() }, t))
    };
    let make = |c: &Collected| -> Result<Geo, String> {
        let ((a, ta), _) = ends(c).ok_or("pick two curves")?;
        let (b, tb) = averaged(c).ok_or("Could not average these curves")?;
        if a.closed {
            return Err("Select an open curve to change".into());
        }
        let target = blend::end_of(&b, tb, true);
        let cont = Continuity::parse(c.opt(&flow, "Continuity"));
        let keep = match c.opt(&flow, "PreserveOtherEnd") {
            "None" => None,
            other => Some(Continuity::parse(other)),
        };
        matched(&a, ta >= 0.5, &target, cont, keep)
            .ok_or_else(|| "Could not match these curves".to_owned())
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: make(c).into_iter().collect(),
            ..Default::default()
        },
        &|c| {
            let g = make(c)?;
            let ((a, _), _) = ends(c).ok_or("pick two curves")?;
            let (b, _) = averaged(c).ok_or("Could not average these curves")?;
            // Merge (Curvature only in Rhino 5) makes one curve, like Join.
            let merge = c.yes(&flow, "Merge") && c.opt(&flow, "Continuity") == "Curvature";
            if c.yes(&flow, "AverageCurves") && !(c.yes(&flow, "Join") || merge) {
                let mut r = Reply::finish(Vec::new()).say("Match Curve: averaged");
                r.replace.push(Replacement { id: a.id.clone(), geo: g });
                r.replace.push(Replacement { id: b.id.clone(), geo: b.geo() });
                return Ok(r);
            }
            if c.yes(&flow, "Join") || merge {
                let joined = join::join(&[g, b.geo()], 1e-6).ok_or("The curves do not join")?;
                let mut r = Reply::finish(Vec::new()).say("Match Curve: joined");
                r.replace.push(Replacement {
                    id: a.id.clone(),
                    geo: joined,
                });
                r.delete.push(b.id.clone());
                return Ok(r);
            }
            let mut r = Reply::finish(Vec::new()).say("Match Curve: done");
            r.replace.push(Replacement {
                id: a.id.clone(),
                geo: g,
            });
            Ok(r)
        },
    )
}

/// `a` changed so its start (or end) meets `target` with continuity `cont`. The curve is
/// worked as a non-rational NURBS (degree ≥ 3, enough poles to leave the other end alone).
fn matched(
    a: &CurveRef,
    at_end: bool,
    target: &End,
    cont: Continuity,
    keep: Option<Continuity>,
) -> Option<Geo> {
    let g = a.geo();
    let g = if at_end { join::reverse(&g)? } else { g };
    // A non-rational NURBS to work on.
    let (p, mut pts, mut kv) = match &g {
        Geo::Nurbs {
            degree,
            points,
            weights,
            knots,
        } if *degree >= 3 && weights.iter().all(|w| (w - 1.0).abs() < 1e-12) => {
            (*degree, points.clone(), knots.clone())
        }
        _ => {
            let n = 24;
            let samples: Vec<Vec3> = (0..=n)
                .filter_map(|i| lamynus_addon_geom::eval_geo(&g, i as f64 / n as f64))
                .collect();
            match lamynus_addon_geom::interpolate(&samples, 3, false)? {
                Geo::Nurbs {
                    degree,
                    points,
                    knots,
                    ..
                } => (degree, points, knots),
                _ => return None,
            }
        }
    };
    // Enough poles: the matched end moves poles 0..=k, the kept end needs its own.
    let need = cont.order() + 1 + keep.map_or(0, |k| k.order() + 1) + 1;
    while pts.len() < need {
        let (i, _) = kv
            .windows(2)
            .enumerate()
            .max_by(|x, y| (x.1[1] - x.1[0]).total_cmp(&(y.1[1] - y.1[0])))?;
        let u = (kv[i] + kv[i + 1]) / 2.0;
        let (np, nk) = insert_knot(p, &pts, &kv, u);
        pts = np;
        kv = nk;
    }
    let old = pts.clone();
    pts[0] = target.point;
    if cont >= Continuity::Tangency {
        let len = dist(old[1], old[0]).max(1e-9);
        pts[1] = lamynus_addon_abi::session::add(pts[0], scale(target.d[0], len));
    }
    if cont >= Continuity::Curvature {
        let pf = p as f64;
        let a1 = pf / (kv[p + 1] - kv[1]);
        let b2 = pf * (pf - 1.0) / (kv[p + 1] - kv[2]);
        let s = a1 * dist(pts[1], pts[0]);
        // Keep the old tangential part of C''(0); the normal part gives the curvature.
        let c2_old = scale(
            sub(
                scale(sub(old[2], old[1]), 1.0 / (kv[p + 2] - kv[2])),
                scale(sub(old[1], old[0]), 1.0 / (kv[p + 1] - kv[1])),
            ),
            b2,
        );
        let t_old = lamynus_addon_abi::session::unit(sub(old[1], old[0]));
        let lambda = dot(c2_old, t_old);
        let c2 = lamynus_addon_abi::session::add(scale(target.d[1], s * s), scale(target.d[0], lambda));
        let q = lamynus_addon_abi::session::add(
            scale(c2, 1.0 / b2),
            scale(sub(pts[1], pts[0]), 1.0 / (kv[p + 1] - kv[1])),
        );
        pts[2] = lamynus_addon_abi::session::add(pts[1], scale(q, kv[p + 2] - kv[2]));
    }
    let out = Geo::Nurbs {
        degree: p,
        points: pts,
        weights: Vec::new(),
        knots: kv,
    };
    if at_end {
        join::reverse(&out)
    } else {
        Some(out)
    }
}

/// Insert one knot into a non-rational clamped NURBS (Boehm).
fn insert_knot(p: usize, pts: &[Vec3], kv: &[f64], u: f64) -> (Vec<Vec3>, Vec<f64>) {
    let n = pts.len();
    let mut k = p;
    while k + 1 < n && kv[k + 1] <= u {
        k += 1;
    }
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..=n {
        out.push(if i + p <= k {
            pts[i]
        } else if i > k {
            pts[i - 1]
        } else {
            let a = (u - kv[i]) / (kv[i + p] - kv[i]);
            lamynus_addon_abi::session::add(scale(pts[i - 1], 1.0 - a), scale(pts[i], a))
        });
    }
    let mut nk = kv.to_vec();
    nk.insert(k + 1, u);
    (out, nk)
}

// All adjustable blends are single-span, non-rational Béziers. Evaluate
// P, P' and P'' from the same control polygon as the accepted curve.
fn curvature_graph(points: &[Vec3]) -> Vec<Geo> {
    use lamynus_addon_abi::session::{norm, unit};
    let degree = points.len() - 1;
    if degree < 2 {
        return Vec::new();
    }
    let mut samples = Vec::new();
    let mut maximum = 0.0_f64;
    for k in 0..=32 {
        let t = k as f64 / 32.;
        let mut row = points.to_vec();
        let mut d2 = [0.; 3];
        let mut d1 = [0.; 3];
        for n in (1..=degree).rev() {
            if n == 2 {
                d2 = scale(sub(sub(row[2], row[1]), sub(row[1], row[0])), (degree * (degree - 1)) as f64);
            } else if n == 1 {
                d1 = scale(sub(row[1], row[0]), degree as f64);
            }
            for i in 0..n {
                row[i] = add(scale(row[i], 1. - t), scale(row[i + 1], t));
            }
        }
        let speed2 = dot(d1, d1);
        if speed2 < 1e-18 { continue; }
        let tangent = unit(d1);
        let curvature = scale(sub(d2, scale(tangent, dot(d2, tangent))), 1. / speed2);
        maximum = maximum.max(norm(curvature));
        samples.push((row[0], curvature));
    }
    if maximum < 1e-12 || samples.len() < 2 {
        return Vec::new();
    }
    let size = dist(points[0], points[degree]) * 0.2 / maximum;
    let mut graph = Vec::new();
    let mut tips = Vec::new();
    for (start, curvature) in samples {
        let end = sub(start, scale(curvature, size));
        if dist(start, end) > 1e-9 {
            graph.push(Geo::Line { start, end });
        }
        tips.push(end);
    }
    graph.push(Geo::Polyline { points: tips, closed: false });
    graph
}

/// The drag starts on a pole or the biarc junction. Only release persists
/// the new parameters. Enter commits the same geometry used by the preview.
pub(crate) fn adjust(e: &Event) -> Reply {
    use lamynus_addon_abi::session::{Input, Want, norm, unit};
    use lamynus_addon_geom::cmd::{load, save};
    let arc = e.command == super::ARC_BLEND;
    let mut c: Collected = load(e);
    let mut next = e.clone();
    let mut active = e.state["_active"].as_u64().map(|i| i as usize);
    let handles: Vec<Option<Vec3>> =
        serde_json::from_value(e.state["_handles"].clone()).unwrap_or_default();
    if !arc && let Some(i) = e.settings.get("_curve_grip").and_then(|v| v.as_u64()) {
        if e.flag("_curve_click", false) {
            next.input = Input::Selection;
            active = None;
        } else if handles.get(i as usize).is_some_and(Option::is_some) {
            active = Some(i as usize);
        }
    }
    if let Some(((a, ta), (b, tb))) = ends(&c) {
        let position = |cv:&CurveRef, t:f64, i:usize| {
            if !arc && !cv.closed {
                if c.options.get(&format!("Flip{}", i+1)).is_some_and(|s| s=="Yes") {
                    return cv.at(1.-t);
                }
                if !cv.id.starts_with("edge:") && c.options.get("Trim").is_some_and(|s| s=="Yes")
                    && let Some(Answer::Curve(_, Some(u))) = c.answers.get(i)
                {
                    return cv.at(*u);
                }
            }
            cv.at(t)
        };
        let ends = [position(&a,ta,0),position(&b,tb,1)];
        let chord = dist(ends[0], ends[1]).max(1e-9);
        match next.input.clone() {
            Input::Option { ref name, .. } if !arc && matches!(name.as_str(), "Flip1" | "Flip2" | "Continuity1" | "Continuity2") => {
                c.options.remove(if name.ends_with('1') { "_dir0" } else { "_dir1" });
                next.state = save(&c);
            }
            Input::Option { ref name, .. } if !arc && name == "Reset" => {
                for key in ["Bulge1","Bulge2","_dir0","_dir1"] {
                    c.options.remove(key);
                }
                active = None;
                next.state = save(&c);
                next.input = Input::Selection;
            }
            Input::Point { ref point } if active.is_none() => {
                active = handles.iter().enumerate()
                    .filter_map(|(i, p)| Some((i, dist(*point, (*p)?))))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i);
                next.input = Input::Selection;
            }
            Input::Point { ref point } | Input::Hover { ref point } if active.is_some() => {
                let i = active.unwrap().min(1);
                if arc {
                    let d = ends.map(|p| dist(*point, p));
                    if d[0].min(d[1]) <= 1e-6 {
                        c.options.remove("_ratio");
                        c.options.insert("RadiusDifference".into(), "0".into());
                    } else {
                        c.options.insert(
                            "_ratio".into(),
                            (d[0] / d[1]).clamp(0.001, 1000.).to_string(),
                        );
                    }
                } else {
                    let delta = sub(*point, ends[i]);
                    let order = |key: &str| {
                        Continuity::parse(
                            c.options
                                .get(key)
                                .map(String::as_str)
                                .unwrap_or("Curvature"),
                        )
                        .order()
                    };
                    let mut orders = [order("Continuity1"),order("Continuity2")];
                    for (i, answer) in c.answers.iter().take(2).enumerate() {
                        if matches!(answer, Answer::Point(_)) { orders[i] = 0; }
                    }
                    if e.flag("_curve_alt", false) {
                        orders[i] = 1;
                    }
                    let degree = orders[0] + orders[1] + 1;
                    if norm(delta) > 1e-8 {
                        let length = (norm(delta) * degree as f64 / chord)
                            .clamp(0.001, 1000.)
                            .to_string();
                        c.options.insert(format!("Bulge{}", i + 1), length.clone());
                        if e.flag("_curve_shift", false) {
                            c.options.insert(format!("Bulge{}", 2 - i), length);
                        }
                        if e.flag("_curve_alt", false) {
                            c.options.insert(
                                format!("_dir{i}"),
                                serde_json::json!(unit(delta)).to_string(),
                            );
                            c.options
                                .insert(format!("Continuity{}", i + 1), "Tangency".into());
                        }
                    }
                }
                if matches!(e.input, Input::Point { .. }) {
                    active = None;
                }
                next.state = save(&c);
                next.input = Input::Selection;
            }
            Input::Text { text } if arc && c.pending.is_none() && text.parse::<f64>() == Ok(0.) => {
                c.options.remove("_ratio");
                c.options.insert("RadiusDifference".into(), "0".into());
                next.state = save(&c);
                next.input = Input::Selection;
            }
            Input::Option { name, .. } if name == "RadiusDifference" => {
                c.options.remove("_ratio");
                next.state = save(&c);
            }
            _ => {}
        }
    }
    let mut r = if arc {
        arc_blend(&next)
    } else {
        blend(&next, true)
    };
    if r.done || r.want != Want::Nothing {
        return r;
    }
    if !arc {
        r.options.push(lamynus_addon_abi::session::OptionToken::action("Reset"));
    }
    let handles = match r.preview.as_slice() {
        [Geo::Nurbs { points, .. }] if points.len() >= 2 => {
            let handles = ["Continuity1", "Continuity2"].into_iter().enumerate()
                .map(|(i, key)| {
                    let token = r.options.iter().find(|o| o.name == key)?;
                    (token.value.as_deref() != Some("Position"))
                        .then_some(points[if i == 0 { 1 } else { points.len() - 2 }])
                }).collect::<Vec<_>>();
            if r.state["options"]["ShowCurvature"] == "Yes" {
                let graph = curvature_graph(points);
                r.preview.extend(graph);
            }
            handles
        }
        [first, _] if arc => vec![lamynus_addon_geom::eval_geo(first, 1.)],
        _ => return r,
    };
    r.state["_handles"] = save(&handles);
    r.state["_active"] = save(&active);
    r.want = Want::Point;
    r
}
