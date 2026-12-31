// SPDX-License-Identifier: LGPL-2.1-or-later
//! The T-Splines-style commands of the TSClay menu (own code on the add-on's polygon cages):
//! Thicken (with CreaseEdges), Remove Creases, Unweld, Insert Point, Slide, Merge, Flatten
//! Points, Make Uniform, Extrude Along Curve, Weight and Smooth Toggle.
use super::*;

/// A change of creases only: kept by the add-on, and on an Lamynus that keeps cages saved with the
/// object too (so its smooth display and a restart see it).
fn sharp_only(id: &str, p: &Poly, sh: &Sharpness, label: &str, what: String) -> Reply {
    if host_cages() {
        return commit_sharp(id, p, sh, Some(selected_faces(id, p)), label, what);
    }
    set_sharpness(id, p, sh);
    Reply::finish(Vec::new()).say(format!("{label}: {what}"))
}

/// The cage vertex nearest to the line through `q` along `dir` (of those as near, the highest).
pub fn pick_vertex(p: &Poly, q: Vec3, dir: Vec3) -> Option<u32> {
    let d = unit(dir);
    let off = |v: usize| {
        let c = sub(p.verts[v], q);
        norm(sub(c, scale(d, dot(c, d))))
    };
    let used = p.face_verts(&(0..p.faces.len()).collect());
    let best = used.iter().map(|&v| off(v as usize)).fold(f64::MAX, f64::min);
    used.into_iter()
        .filter(|&v| off(v as usize) <= best + 1e-6 * (1.0 + best))
        .max_by(|&a, &b| dot(p.verts[a as usize], d).total_cmp(&dot(p.verts[b as usize], d)))
}

/// The border edges of a face set (edges used once by those faces).
pub fn faces_border(p: &Poly, faces: &BTreeSet<usize>) -> BTreeSet<Edge> {
    let mut count: BTreeMap<Edge, usize> = BTreeMap::new();
    for &f in faces {
        let face = &p.faces[f];
        for k in 0..face.len() {
            *count.entry(edge(face[k], face[(k + 1) % face.len()])).or_default() += 1;
        }
    }
    count.into_iter().filter(|(_, n)| *n == 1).map(|(e, _)| e).collect()
}

fn lines(p: &Poly, es: &BTreeSet<Edge>) -> Vec<Geo> {
    es.iter()
        .map(|ed| Geo::Line {
            start: p.verts[ed.0 as usize],
            end: p.verts[ed.1 as usize],
        })
        .collect()
}

fn dots(p: &Poly, vs: &BTreeSet<u32>) -> Vec<Geo> {
    vs.iter().map(|&v| Geo::Point { point: p.verts[v as usize] }).collect()
}

/// The smooth wire of a cage (2 levels; the cage itself when it is big).
fn smooth_wire(p: &Poly, s: &Sharpness) -> Vec<Geo> {
    if p.faces.len() > 1500 {
        wire(p)
    } else {
        wire(&sharpen::subdivide(p, 2, s))
    }
}

/// No SubD object selected: ask for one (Enter without one refuses).
fn need_target(e: &Event, label: &str) -> Reply {
    let r = ask_target(label);
    if matches!(e.input, Input::Enter) {
        r.refuse(format!("{label}: select a SubD object"))
    } else {
        r
    }
}

// ---- Thicken ---------------------------------------------------------------------------------

pub fn thicken(e: &Event) -> Reply {
    let label = "Thicken";
    let flow = Flow::new(label)
        .choice("Direction", &["Normal", "Reverse", "Both"], "Normal")
        .toggle("CreaseEdges", false)
        .number("Thickness", 1.0);
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let sh = sharpness(&s.id, &p);
    let make = |c: &Collected| -> Result<(Poly, Sharpness), String> {
        let t = c.n(0).unwrap_or(1.0);
        if !(t.is_finite() && t > 0.0) {
            return Err("the thickness must be more than 0".into());
        }
        let dir = match c.opt(&flow, "Direction") {
            "Reverse" => ts::Direction::Reverse,
            "Both" => ts::Direction::Both,
            _ => ts::Direction::Normal,
        };
        let (q, t2) = ts::thicken(&p, &sh, t, dir, c.yes(&flow, "CreaseEdges"));
        if ts::thicken_folds(&p, &q) {
            return Err(format!(
                "{} mm is too thick for how tightly this surface curves (a layer turns inside out); use a smaller thickness or the other Direction",
                fmt(t)
            ));
        }
        Ok((q, t2))
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: make(c).map(|(q, t)| smooth_wire(&q, &t)).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let (q, t) = make(c)?;
            let rim = if c.yes(&flow, "CreaseEdges") {
                "square creased rims"
            } else {
                "smooth rounded rims"
            };
            Ok(commit_sharp(
                &s.id,
                &q,
                &t,
                None,
                label,
                format!("{} mm, {rim} ({} faces)", fmt(c.n(0).unwrap_or(1.0)), q.faces.len()),
            ))
        },
    )
}

// ---- edge / vertex picks shared by Crease, Remove Creases, Unweld, Slide --------------------

/// What a pick means: `Loop`, `Edge` or `Vertex`.
fn picked(p: &Poly, how: &str, q: Vec3, dir: Vec3) -> (BTreeSet<Edge>, BTreeSet<u32>) {
    if how == "Vertex" {
        return (BTreeSet::new(), pick_vertex(p, q, dir).into_iter().collect());
    }
    match p.pick_edge(q, dir) {
        Some(ed) if how == "Loop" => (p.edge_loop(ed).into_iter().collect(), BTreeSet::new()),
        Some(ed) => (BTreeSet::from([ed]), BTreeSet::new()),
        None => (BTreeSet::new(), BTreeSet::new()),
    }
}

pub fn crease(e: &Event) -> Reply {
    let label = "Crease";
    let flow = Flow::new(label)
        .choice("Action", &["Add", "Remove"], "Add")
        .choice("Pick", &["Loop", "Edge", "Vertex"], "Loop")
        .point("Pick an edge or point (or press Enter for the selected faces' border)");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let current = sharpness(&s.id, &p);
    let faces = selected_faces(&s.id, &p);
    // Lamynus's T-Spline selection holds edges or points: crease them at once (Clayoo Crease Edges).
    let hp = host_picks(&s.id);
    if host_cages() && matches!(e.input, Input::Start) && (!hp.edges.is_empty() || !hp.verts.is_empty()) {
        let mut sh = current.clone();
        let ne = hp.edges.iter().filter(|x| p.edge_faces().contains_key(x)).inspect(|x| {
            sh.edges.insert(**x, f64::INFINITY);
        }).count();
        let nv = hp.verts.iter().filter(|v| (**v as usize) < p.verts.len()).inspect(|v| {
            sh.verts.insert(**v, f64::INFINITY);
        }).count();
        let r = sharp_only(&s.id, &p, &sh, label, format!("{ne} edges, {nv} points creased"));
        show_picks(&s.id, &hp);
        return r;
    }
    let apply = |c: &Collected, at: Option<Vec3>| -> Reply {
        let (es, vs) = match at {
            Some(q) => picked(&p, c.opt(&flow, "Pick"), q, e.plane.normal()),
            None => (faces_border(&p, &faces), BTreeSet::new()),
        };
        let add_them = c.opt(&flow, "Action") != "Remove";
        let mut sh = current.clone();
        for ed in &es {
            if add_them {
                sh.edges.insert(*ed, f64::INFINITY);
            } else {
                sh.edges.remove(ed);
            }
        }
        for v in &vs {
            if add_them {
                sh.verts.insert(*v, f64::INFINITY);
            } else {
                sh.verts.remove(v);
            }
        }
        let what = if vs.is_empty() {
            format!("{} edges", es.len())
        } else {
            format!("{} points", vs.len())
        };
        sharp_only(&s.id, &p, &sh, label, format!(
            "{what} {} (they stay sharp in Subdivision Level and Thicken)",
            if add_them { "creased" } else { "smooth again" }
        ))
    };
    if matches!(e.input, Input::Enter) && !faces.is_empty() {
        let c: Collected = load(e);
        if c.p(0).is_none() {
            return apply(&c, None);
        }
    }
    flow.step(
        e,
        &|c, h| {
            let mut g = lines(&p, &current.edges.keys().copied().collect());
            g.extend(dots(&p, &current.verts.keys().copied().collect()));
            if let Some(q) = c.p(0).or(h) {
                let (es, vs) = picked(&p, c.opt(&flow, "Pick"), q, e.plane.normal());
                g.extend(lines(&p, &es));
                g.extend(dots(&p, &vs));
            }
            Show {
                geo: g,
                ..Default::default()
            }
        },
        &|c| Ok(apply(c, c.p(0))),
    )
}

pub fn remove_creases(e: &Event) -> Reply {
    let label = "Remove Creases";
    let flow = Flow::new(label)
        .choice("Pick", &["Loop", "Edge", "Vertex"], "Loop")
        .point("Pick a creased edge or point (Enter: all creases of the selected faces, or of the object)");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let current = sharpness(&s.id, &p);
    let faces = selected_faces(&s.id, &p);
    let hp = host_picks(&s.id);
    if host_cages() && matches!(e.input, Input::Start) && (!hp.edges.is_empty() || !hp.verts.is_empty()) {
        let mut sh = current.clone();
        let before = sh.edges.len() + sh.verts.len();
        sh.edges.retain(|x, _| !hp.edges.contains(x));
        sh.verts.retain(|v, k| !(hp.verts.contains(v) && k.is_infinite()));
        let n = before - sh.edges.len() - sh.verts.len();
        if n == 0 {
            return ask_target(label).refuse(format!("{label}: no creases there"));
        }
        let r = sharp_only(&s.id, &p, &sh, label, format!("{n} creases removed"));
        show_picks(&s.id, &hp);
        return r;
    }
    if matches!(e.input, Input::Enter) {
        let c: Collected = load(e);
        if c.p(0).is_none() {
            if current.edges.is_empty() && current.verts.values().all(|k| k.is_finite()) {
                return ask_target(label).refuse(format!("{label}: the object has no creases"));
            }
            // Creased points are the hard ones; Weight (finite) is left alone.
            let mut sh = current.clone();
            let before = sh.edges.len() + sh.verts.len();
            let vs = if faces.is_empty() {
                (0..p.verts.len() as u32).collect()
            } else {
                p.face_verts(&faces)
            };
            sh.edges.retain(|ed, _| !(vs.contains(&ed.0) && vs.contains(&ed.1)));
            sh.verts.retain(|v, k| !(vs.contains(v) && k.is_infinite()));
            let n = before - sh.edges.len() - sh.verts.len();
            if n == 0 {
                return ask_target(label).refuse(format!("{label}: no creases there"));
            }
            return sharp_only(&s.id, &p, &sh, label, format!("{n} creases removed"));
        }
    }
    flow.step(
        e,
        &|c, h| {
            let mut g = lines(&p, &current.edges.keys().copied().collect());
            g.extend(dots(&p, &current.verts.keys().copied().collect()));
            if let Some(q) = c.p(0).or(h) {
                let (es, vs) = picked(&p, c.opt(&flow, "Pick"), q, e.plane.normal());
                g.extend(lines(&p, &es));
                g.extend(dots(&p, &vs));
            }
            Show {
                geo: g,
                ..Default::default()
            }
        },
        &|c| {
            let (es, vs) = picked(&p, c.opt(&flow, "Pick"), c.p(0).unwrap(), e.plane.normal());
            let mut sh = current.clone();
            let before = sh.edges.len() + sh.verts.len();
            for ed in &es {
                sh.edges.remove(ed);
            }
            for v in &vs {
                if sh.verts.get(v).is_some_and(|k| k.is_infinite()) {
                    sh.verts.remove(v);
                }
            }
            let n = before - sh.edges.len() - sh.verts.len();
            if n == 0 {
                return Err(format!("{label}: nothing creased there"));
            }
            Ok(sharp_only(&s.id, &p, &sh, label, format!("{n} creases removed")))
        },
    )
}

// ---- Unweld ----------------------------------------------------------------------------------

pub fn unweld(e: &Event) -> Reply {
    let label = "Unweld";
    let flow = Flow::new(label)
        .choice("Pick", &["Loop", "Edge"], "Loop")
        .point("Pick the edges to cut open (or press Enter for the selected faces' border)");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let faces = selected_faces(&s.id, &p);
    let cut_of = |c: &Collected, at: Option<Vec3>| -> BTreeSet<Edge> {
        let ef = p.edge_faces();
        let es = match at {
            Some(q) => picked(&p, c.opt(&flow, "Pick"), q, e.plane.normal()).0,
            None => faces_border(&p, &faces),
        };
        // Only edges between two faces can be cut open.
        es.into_iter().filter(|ed| ef.get(ed).is_some_and(|l| l.len() == 2)).collect()
    };
    let run = |cut: BTreeSet<Edge>| -> Result<Reply, String> {
        if cut.is_empty() {
            return Err(format!("{label}: pick an edge between two faces"));
        }
        let (q, copies) = ts::unweld(&p, &cut);
        let n = copies.len();
        if n == 0 {
            return Err(format!(
                "{label}: nothing opens; the cut must run to an open edge or go all the way round"
            ));
        }
        Ok(commit(&s.id, &p, &q, Carry::Index(copies), None, label, format!("{} edges cut open ({n} points split)", cut.len())))
    };
    if matches!(e.input, Input::Enter) && !faces.is_empty() {
        let c: Collected = load(e);
        if c.p(0).is_none() {
            return run(cut_of(&c, None)).unwrap_or_else(|w| ask_target(label).refuse(w));
        }
    }
    flow.step(
        e,
        &|c, h| Show {
            geo: lines(&p, &cut_of(c, c.p(0).or(h))),
            ..Default::default()
        },
        &|c| run(cut_of(c, c.p(0))),
    )
}

// ---- Insert Point ----------------------------------------------------------------------------

pub fn insert_point(e: &Event) -> Reply {
    let label = "Insert Point";
    let flow = Flow::new(label)
        .number("Position along the edge (0–1)", 0.5)
        .point("Pick the edge to put the point on");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let make = |c: &Collected, h: Option<Vec3>| -> Option<(Poly, u32)> {
        let t = c.n(0).unwrap_or(0.5);
        if !(t > 0.0 && t < 1.0) {
            return None;
        }
        let ed = p.pick_edge(c.p(0).or(h)?, e.plane.normal())?;
        Some(ts::insert_point(&p, ed, t))
    };
    flow.step(
        e,
        &|c, h| Show {
            geo: make(c, h)
                .map(|(q, m)| {
                    let mut g = wire(&q);
                    g.extend(dots(&q, &BTreeSet::from([m])));
                    g
                })
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let t = c.n(0).unwrap_or(0.5);
            if !(t > 0.0 && t < 1.0) {
                return Err(format!("{label}: the position must be between 0 and 1 (not at an end)"));
            }
            let (q, _) = make(c, None).ok_or("pick an edge")?;
            Ok(commit(&s.id, &p, &q, Carry::Index(vec![]), None, label, "one point added".into()))
        },
    )
}

// ---- Slide -----------------------------------------------------------------------------------

pub fn slide(e: &Event) -> Reply {
    let label = "Slide";
    let flow = Flow::new(label)
        .choice("Pick", &["Loop", "Edge"], "Loop")
        .number("Slide distance (negative: the other side)", 0.5)
        .point("Pick the edges to slide");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let make = |c: &Collected, h: Option<Vec3>| -> Option<Poly> {
        let q = c.p(0).or(h)?;
        let ed = p.pick_edge(q, e.plane.normal())?;
        let chain: Vec<Edge> = if c.opt(&flow, "Pick") == "Loop" {
            p.edge_loop(ed)
        } else {
            vec![ed]
        };
        Some(ts::slide(&p, &chain, c.n(0).unwrap_or(0.5)))
    };
    flow.step(
        e,
        &|c, h| Show {
            geo: make(c, h).map(|q| wire(&q)).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            if c.n(0).unwrap_or(0.5).abs() < 1e-9 {
                return Err(format!("{label}: the slide distance is 0"));
            }
            let q = make(c, None).ok_or("pick an edge")?;
            Ok(commit(&s.id, &p, &q, Carry::Index(vec![]), None, label, format!("{} mm", fmt(c.n(0).unwrap_or(0.5)))))
        },
    )
}

// ---- Merge -----------------------------------------------------------------------------------

pub fn merge(e: &Event) -> Reply {
    let label = "Merge";
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    // The other selected SubD objects join this one.
    let mut all = p.clone();
    let mut sh = sharpness(&s.id, &p);
    let mut owner: Vec<usize> = vec![0; p.verts.len()];
    let mut others = Vec::new();
    for o in e.selection.iter().filter(|o| o.id != s.id && o.gem.is_none() && o.kind != "curve") {
        let Some(q) = poly_of(o) else { continue };
        let base = all.verts.len() as u32;
        let qs = sharpness(&o.id, &q);
        for (ed, k) in qs.edges {
            sh.edges.insert(edge(ed.0 + base, ed.1 + base), k);
        }
        for (v, k) in qs.verts {
            sh.verts.insert(v + base, k);
        }
        owner.extend(std::iter::repeat_n(others.len() + 1, q.verts.len()));
        all.verts.extend(q.verts);
        all.faces.extend(q.faces.into_iter().map(|f| f.into_iter().map(|i| i + base).collect()));
        others.push(o.id.clone());
    }
    // Enter at once: the two nearest whole openings with the same number of points.
    let whole_openings = || -> Result<Poly, String> {
        let loops = border_loops(&all);
        if loops.len() < 2 {
            return Err(format!("{label}: select SubD objects with two open edges to join"));
        }
        let center = |l: &Vec<u32>| {
            scale(l.iter().fold([0.0; 3], |a, &v| add(a, all.verts[v as usize])), 1.0 / l.len() as f64)
        };
        let mut best: Option<(f64, usize, usize)> = None;
        for i in 0..loops.len() {
            for j in i + 1..loops.len() {
                if loops[i].len() != loops[j].len() {
                    continue;
                }
                if !others.is_empty() && owner[loops[i][0] as usize] == owner[loops[j][0] as usize] {
                    continue;
                }
                let d = dist(center(&loops[i]), center(&loops[j]));
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, i, j));
                }
            }
        }
        let (_, i, j) = best.ok_or(format!(
            "{label}: pick the two open edges to join (the openings have {} points)",
            loops.iter().map(|l| l.len().to_string()).collect::<Vec<_>>().join(", ")
        ))?;
        // Two whole openings join only when they face each other closely (two tube ends, a
        // ring's gap), never two outlines side by side (two plates would fold onto each other).
        let radius = |l: &Vec<u32>| {
            let c = center(l);
            l.iter().map(|&v| dist(all.verts[v as usize], c)).sum::<f64>() / l.len() as f64
        };
        let gap = dist(center(&loops[i]), center(&loops[j]));
        if gap > 0.5 * radius(&loops[i]).min(radius(&loops[j])) {
            return Err(format!(
                "{label}: the openings are not facing each other; pick the two open edges to join"
            ));
        }
        ts::merge_loops(&all, &loops[i], &loops[j], true)
    };
    let naked = ts::naked(&all);
    let pick_side = |q: Vec3| -> Option<(Vec<u32>, bool)> {
        let d = unit(e.plane.normal());
        let mid = |ed: &Edge| scale(add(all.verts[ed.0 as usize], all.verts[ed.1 as usize]), 0.5);
        let off = |ed: &Edge| {
            let c = sub(mid(ed), q);
            norm(sub(c, scale(d, dot(c, d))))
        };
        let ed = naked.iter().min_by(|x, y| off(x).total_cmp(&off(y)))?;
        let (chain, round) = ts::border_chain(&all, *ed);
        (!chain.is_empty()).then_some((chain, round))
    };
    let picked_pair = |c: &Collected, h: Option<Vec3>| -> Result<Poly, String> {
        let a = c.p(0).and_then(pick_side).ok_or(format!("{label}: pick an open edge"))?;
        let b = c.p(1).or(h).and_then(pick_side).ok_or(format!("{label}: pick the second open edge"))?;
        ts::merge_loops(&all, &a.0, &b.0, a.1 && b.1).map_err(|w| format!("{label}: {w}"))
    };
    let finish = |q: Poly| -> Reply {
        let sh = ts::carry(&all, &sh, &q, &Carry::Position);
        let mut r = commit_sharp(&s.id, &q, &sh, None, label, format!("joined, {} faces", q.faces.len()));
        // Objects whose faces all went into the result are replaced by it.
        r.delete = others.clone();
        r
    };
    if matches!(e.input, Input::Enter) {
        let c: Collected = load(e);
        if c.p(0).is_none() {
            return match whole_openings() {
                Ok(q) => finish(q),
                Err(w) => ask_target(label).refuse(w),
            };
        }
    }
    let flow = Flow::new(label)
        .point("Pick an open edge on the first side (Enter: join the two nearest whole openings)")
        .point("Pick the open edge to join it to");
    flow.step(
        e,
        &|c, h| {
            let mut g: Vec<Geo> = Vec::new();
            for q in [c.p(0), c.p(1).or(h)].into_iter().flatten() {
                if let Some((chain, round)) = pick_side(q) {
                    let pts: Vec<Vec3> = chain.iter().map(|&v| all.verts[v as usize]).collect();
                    g.push(Geo::Polyline { points: pts, closed: round });
                }
            }
            if c.p(0).is_some()
                && let Ok(q) = picked_pair(c, h)
            {
                g.extend(wire(&q));
            }
            Show {
                geo: g,
                ..Default::default()
            }
        },
        &|c| Ok(finish(picked_pair(c, None)?)),
    )
}

// ---- Flatten Points, Make Uniform ------------------------------------------------------------

fn work_verts(id: &str, p: &Poly) -> BTreeSet<u32> {
    let faces = selected_faces(id, p);
    if faces.is_empty() {
        p.face_verts(&(0..p.faces.len()).collect())
    } else {
        p.face_verts(&faces)
    }
}

pub fn flatten(e: &Event) -> Reply {
    let label = "Flatten Points";
    let Some((s, _)) = target(e) else {
        return need_target(e, label);
    };
    let id = s.id.clone();
    whole(e, label, Carry::Index(vec![]), move |p, _| ts::flatten(p, &work_verts(&id, p)))
}

pub fn make_uniform(e: &Event) -> Reply {
    let label = "Make Uniform";
    let flow = Flow::new(label).number("Rounds", 10.0);
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let sh = sharpness(&s.id, &p);
    let faces = selected_faces(&s.id, &p);
    let fixed: BTreeSet<u32> = if faces.is_empty() {
        BTreeSet::new()
    } else {
        let free = p.face_verts(&faces);
        (0..p.verts.len() as u32).filter(|v| !free.contains(v)).collect()
    };
    let make = |n: f64| ts::make_uniform(&p, &sh, &fixed, n.round().clamp(1.0, 200.0) as usize);
    flow.step(
        e,
        &|c, _| Show {
            geo: c.n(0).map(|n| wire(&make(n))).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let n = c.n(0).unwrap_or(10.0);
            if !(n >= 1.0) {
                return Err(format!("{label}: type at least 1 round"));
            }
            Ok(commit(&s.id, &p, &make(n), Carry::Index(vec![]), Some(faces.clone()), label, format!("{} rounds", fmt(n.round()))))
        },
    )
}

/// Smooth (Blender's Smooth Vertices): evens out the picked faces' points, or the whole cage.
/// Repeat = how many passes, each moving a point half way to its neighbours' average.
pub fn smooth(e: &Event) -> Reply {
    let label = "Smooth";
    // Strength: how far one pass goes, in passes of Blender's factor 0.5 (0.05 = a touch,
    // 1 = one full pass, 10 = very soft). The Hub's Smooth slider drives it live.
    let flow = Flow::new(label).num("Strength", SMOOTH_STRENGTH).number("Repeat", 1.0);
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let sh = sharpness(&s.id, &p);
    let faces = selected_faces(&s.id, &p);
    let free = smooth_free_verts(&s.id, &p, &faces);
    let fixed: BTreeSet<u32> = if free.is_empty() {
        BTreeSet::new()
    } else {
        (0..p.verts.len() as u32).filter(|v| !free.contains(v)).collect()
    };
    let amount = |c: &Collected| -> f64 {
        let k = c.num(&flow, "Strength");
        let k = if k.is_finite() && k > 0.0 { k } else { SMOOTH_STRENGTH };
        (k * c.n(0).unwrap_or(1.0).max(0.0)).clamp(0.0, 200.0)
    };
    let make = |a: f64| smooth_amount(&p, &sh, &fixed, a);
    flow.step(
        e,
        &|c, _| Show {
            geo: wire(&make(amount(c))),
            ..Default::default()
        },
        &|c| {
            let n = c.n(0).unwrap_or(1.0);
            if !(n > 0.0) {
                return Err(format!("{label}: type a repeat count above 0"));
            }
            let a = amount(c);
            let r = commit(&s.id, &p, &make(a), Carry::Index(vec![]), Some(faces.clone()), label, format!("strength {}", fmt((a * 100.0).round() / 100.0)));
            // Smooth moves points only: the picked points / edges / faces stay picked, so the
            // next Smooth works on the same part.
            if host_cages() {
                let picks = host_picks(&s.id);
                if !picks.is_empty() {
                    show_picks(&s.id, &picks);
                }
            }
            Ok(r)
        },
    )
}

/// The Hub's Smooth strength before the slider is moved: a gentle half pass, so one click
/// evens a cage out without melting its shape.
pub const SMOOTH_STRENGTH: f64 = 0.5;

/// The points Smooth may move: the selected points, the ends of the selected edges and the
/// points of the selected faces; none selected = the whole cage (empty set).
fn smooth_free_verts(id: &str, p: &Poly, faces: &BTreeSet<usize>) -> BTreeSet<u32> {
    let mut free = p.face_verts(faces);
    if host_cages() {
        let picks = host_picks(id);
        let n = p.verts.len() as u32;
        free.extend(picks.verts.iter().copied().filter(|&v| v < n));
        for &(a, b) in &picks.edges {
            if a < n && b < n {
                free.insert(a);
                free.insert(b);
            }
        }
    }
    free
}

/// Smooth by a continuous amount: whole passes of factor 0.5, then one partial pass for the
/// rest, so the slider moves the shape smoothly instead of in jumps.
pub fn smooth_amount(p: &Poly, sh: &Sharpness, fixed: &BTreeSet<u32>, amount: f64) -> Poly {
    let whole = amount.floor().max(0.0) as usize;
    let rest = amount - whole as f64;
    let q = ts::smooth(p, sh, fixed, 0.5, whole);
    if rest > 1e-6 {
        ts::smooth(&q, sh, fixed, 0.5 * rest, 1)
    } else {
        q
    }
}

// ---- Extrude Along Curve ---------------------------------------------------------------------

pub fn extrude_curve(e: &Event) -> Reply {
    let label = "Extrude Along Curve";
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let Some(cv) = curves(e).into_iter().next() else {
        let r = Reply::ask(format!("{label}: select the SubD object and the curve, Enter"), json!({}))
            .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a curve too"))
        } else {
            r
        };
    };
    let Some(path) = Path::new(&cv.points, cv.closed) else {
        return ask_target(label).refuse(format!("{label}: the curve is too short"));
    };
    let sel = selected_faces(&s.id, &p);
    let mut flow = Flow::new(label);
    if sel.is_empty() {
        flow = flow.point("Pick the face to extrude (or select faces with the Selection commands first)");
    }
    flow = flow.number("Segments", 4.0);
    let make = |c: &Collected| {
        let faces = work_faces(&s.id, &p, c.p(0), e);
        ts::extrude_along(&p, &faces, &path, c.n(0).unwrap_or(4.0).round().clamp(1.0, 200.0) as usize)
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: make(c).map(|(q, _, _)| wire(&q)).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let (q, faces, copies) = make(c)?;
            Ok(commit(&s.id, &p, &q, Carry::Index(copies), Some(faces), label, format!("{} faces", q.faces.len())))
        },
    )
}

// ---- Weight ----------------------------------------------------------------------------------

pub fn weight(e: &Event) -> Reply {
    let label = "Weight";
    let flow = Flow::new(label)
        .number("New control point weight (1 = normal, up to 5: the surface is pulled to the point)", 2.0)
        .point("Pick the control point (or press Enter for the points of the selected faces)");
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    let faces = selected_faces(&s.id, &p);
    let current = sharpness(&s.id, &p);
    let apply = |w: f64, vs: BTreeSet<u32>| -> Result<Reply, String> {
        if !(1.0..=5.0).contains(&w) {
            return Err(format!("{label}: the weight must be from 1 to 5"));
        }
        if vs.is_empty() {
            return Err(format!("{label}: pick a control point"));
        }
        let mut sh = current.clone();
        // A creased point stays a corner (it is already pulled all the way to its place).
        let free: Vec<u32> = vs.iter().copied().filter(|v| !sh.verts.get(v).is_some_and(|k| k.is_infinite())).collect();
        if free.is_empty() {
            return Err(format!("{label}: the point is creased (a corner); remove the crease first"));
        }
        for v in &free {
            if w <= 1.0 {
                sh.verts.remove(v);
            } else {
                sh.verts.insert(*v, w - 1.0);
            }
        }
        Ok(sharp_only(&s.id, &p, &sh, label, format!("{} points at weight {}", free.len(), fmt(w))))
    };
    if matches!(e.input, Input::Enter) && !faces.is_empty() {
        let c: Collected = load(e);
        if c.n(0).is_some() && c.p(0).is_none() {
            return apply(c.n(0).unwrap(), p.face_verts(&faces)).unwrap_or_else(|w| ask_target(label).refuse(w));
        }
    }
    flow.step(
        e,
        &|c, h| Show {
            geo: c
                .p(0)
                .or(h)
                .and_then(|q| pick_vertex(&p, q, e.plane.normal()))
                .map(|v| dots(&p, &BTreeSet::from([v])))
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let v = pick_vertex(&p, c.p(0).unwrap(), e.plane.normal());
            apply(c.n(0).unwrap_or(2.0), v.into_iter().collect())
        },
    )
}

// ---- Smooth Toggle ---------------------------------------------------------------------------

/// The affine map (3 × 4, row-major) taking `from` to `to` by least squares, and the largest
/// miss; `None` when the points do not fix one (fewer than four, or all in a plane).
fn affine_fit(from: &[Vec3], to: &[Vec3]) -> Option<([[f64; 4]; 3], f64)> {
    if from.len() < 4 || from.len() != to.len() {
        return None;
    }
    // Normal equations (XᵀX) a = Xᵀy for each output coordinate, X rows [x y z 1].
    let mut m = [[0.0f64; 4]; 4];
    let mut r = [[0.0f64; 3]; 4];
    for (p, q) in from.iter().zip(to) {
        let x = [p[0], p[1], p[2], 1.0];
        for i in 0..4 {
            for j in 0..4 {
                m[i][j] += x[i] * x[j];
            }
            for k in 0..3 {
                r[i][k] += x[i] * q[k];
            }
        }
    }
    // Gauss–Jordan with partial pivoting.
    let scale_ref = m.iter().map(|row| row.iter().map(|v| v.abs()).fold(0.0, f64::max)).fold(0.0, f64::max).max(1e-300);
    for c in 0..4 {
        let piv = (c..4).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))?;
        if m[piv][c].abs() < 1e-12 * scale_ref {
            return None;
        }
        m.swap(c, piv);
        r.swap(c, piv);
        for i in 0..4 {
            if i != c {
                let f = m[i][c] / m[c][c];
                for j in 0..4 {
                    m[i][j] -= f * m[c][j];
                }
                for k in 0..3 {
                    r[i][k] -= f * r[c][k];
                }
            }
        }
    }
    let mut a = [[0.0; 4]; 3];
    for k in 0..3 {
        for i in 0..4 {
            a[k][i] = r[i][k] / m[i][i];
        }
    }
    let apply = |p: &Vec3| -> Vec3 {
        [0, 1, 2].map(|k| a[k][0] * p[0] + a[k][1] * p[1] + a[k][2] * p[2] + a[k][3])
    };
    let miss = from.iter().zip(to).map(|(p, q)| dist(apply(p), *q)).fold(0.0, f64::max);
    Some((a, miss))
}

/// The cage behind an object Smooth Toggle turned smooth (following any move, turn or scale
/// Lamynus gave the smooth object since), with its creases; `None` when the object is a cage or the
/// smooth object was reshaped point by point.
fn smooth_cage(id: &str, p: &Poly) -> Option<(Poly, Sharpness)> {
    let (shown, cage, stored) = with_state(|st| st.smooth.get(id).cloned())?;
    if shown.len() != p.verts.len() {
        return None;
    }
    let size = shown.iter().fold(0.0f64, |m, v| m.max(norm(*v))).max(1.0);
    let same = shown.iter().zip(&p.verts).all(|(a, b)| dist(*a, *b) < 1e-9 * size);
    let moved = if same {
        cage.clone()
    } else {
        // Lamynus moved, turned or scaled the smooth object: the cage follows the same way.
        let (a, _) = affine_fit(&shown, &p.verts).filter(|(_, miss)| *miss < 1e-6 * size)?;
        let mut c = cage.clone();
        for v in &mut c.verts {
            let q = *v;
            *v = [0, 1, 2].map(|k| a[k][0] * q[0] + a[k][1] * q[1] + a[k][2] * q[2] + a[k][3]);
        }
        c
    };
    // The cage keeps its creases by index (its points may have moved with the object).
    let sh = sharp_of(&cage, &stored);
    Some((moved, sh))
}

/// Show `cage` smooth (`levels` subdivisions) in place of the object, remembering the cage so
/// Smooth Toggle and Edit Points can get back to it.
fn commit_smooth(id: &str, cage: &Poly, sh: &Sharpness, levels: usize, label: &str, what: String) -> Reply {
    let (smooth, left) = sharpen::refine(cage, levels, sh);
    let r = commit_sharp(id, &smooth, &left, None, label, what);
    let shown = Poly::from_mesh(&finalize(&smooth).to_mesh());
    let stored = stored_of(cage, sh);
    with_state(|st| st.smooth.insert(id.to_owned(), (shown.verts, cage.clone(), stored)));
    r
}

pub fn smooth_toggle(e: &Event) -> Reply {
    let label = "Smooth Toggle";
    let Some((s, p)) = target(e) else {
        return need_target(e, label);
    };
    if host_cages() {
        // Lamynus keeps the cage and draws it smooth: only the display changes.
        let smooth = !shown_smooth(s);
        let sh = sharpness(&s.id, &p);
        let mut r = Reply::finish(Vec::new()).say(format!(
            "{label}: {}",
            if smooth { "smooth, the cage stays editable" } else { "back to the cage" }
        ));
        r.replace.push(Replacement { id: s.id.clone(), geo: cage_geo(&finalize(&p), &sh, "SubD", smooth) });
        return r;
    }
    if let Some((cage, sh)) = smooth_cage(&s.id, &p) {
        return commit_sharp(&s.id, &cage, &sh, None, label, "back to the cage".into());
    }
    // A cage, or a smooth object reshaped point by point: it is smoothed as it is.
    let levels = e.number("sd_levels", 2.0).round().clamp(1.0, 4.0) as usize;
    let sh = sharpness(&s.id, &p);
    let faces = sharpen::refine(&p, levels, &sh).0.faces.len();
    commit_smooth(&s.id, &p, &sh, levels, label, format!("smooth ({faces} faces); run it again to get the cage back"))
}

// ---- Edit Points -----------------------------------------------------------------------------

/// Move one cage point, T-Splines style: pick the point, then its new place, with the smooth
/// result shown while the cursor moves. On an object Smooth Toggle made smooth, the cage behind
/// it is edited and the object stays smooth.
pub fn edit_points(e: &Event) -> Reply {
    let label = "Edit Points";
    let flow = Flow::new(label)
        .point("Pick the control point to move")
        .point("New place (the point moves as far as the cursor from where you picked)");
    let Some((s, shown)) = target(e) else {
        return need_target(e, label);
    };
    let smooth = smooth_cage(&s.id, &shown);
    let (p, sh) = match &smooth {
        Some((cage, sh)) => (cage.clone(), sh.clone()),
        None => (shown.clone(), sharpness(&s.id, &shown)),
    };
    let levels = e.number("sd_levels", 2.0).round().clamp(1.0, 4.0) as usize;
    let n = e.plane.normal();
    let moved = |c: &Collected, to: Option<Vec3>| -> Option<(Poly, u32)> {
        let a = c.p(0)?;
        let b = c.p(1).or(to)?;
        let v = pick_vertex(&p, a, n)?;
        let mut q = p.clone();
        q.verts[v as usize] = add(p.verts[v as usize], sub(b, a));
        Some((q, v))
    };
    flow.step(
        e,
        &|c, h| {
            if c.p(0).is_none() {
                let g = h.and_then(|q| pick_vertex(&p, q, n)).map(|v| dots(&p, &BTreeSet::from([v]))).unwrap_or_default();
                let mut geo = wire(&p);
                geo.extend(g);
                return Show { geo, ..Default::default() };
            }
            let Some((q, v)) = moved(c, h) else {
                return Show::default();
            };
            let mut geo = wire(&q);
            geo.extend(wire(&sharpen::subdivide(&q, levels.min(2), &sh)));
            geo.extend(dots(&q, &BTreeSet::from([v])));
            Show { geo, ..Default::default() }
        },
        &|c| {
            let (q, _) = moved(c, None).ok_or(format!("{label}: pick a control point"))?;
            if smooth.is_some() {
                return Ok(commit_smooth(&s.id, &q, &sh, levels, label, "1 point moved (smooth view)".into()));
            }
            let faces = selected_faces(&s.id, &p);
            Ok(commit_sharp(&s.id, &q, &sh, Some(faces), label, "1 point moved".into()))
        },
    )
}

// ---- Hub ---------------------------------------------------------------------------------------

/// The TSClay hub's tools: (setting value, command, label in the BUILDERS panel). Clayoo and
/// T-Splines together, one entry where both had the same tool (Thicken stands for Shell; Edit
/// Points for dragging cage points).
pub const HUB_TOOLS: &[(&str, &str, &str)] = &[
    ("box", BOX, "Box – Hộp"),
    ("sphere", SPHERE, "Sphere – Cầu"),
    ("cylinder", CYLINDER, "Cylinder – Trụ"),
    ("cone", CONE, "Cone – Nón"),
    ("torus", TORUS, "Torus – Xuyến"),
    ("plane", PLANE, "Plane – Mặt phẳng"),
    ("pipe", PIPE, "Pipe – Ống theo đường"),
    ("loft", LOFT, "Loft – Qua tiết diện"),
    ("revolve", REVOLVE, "Revolve – Xoay"),
    ("from_curve", FROM_CURVE, "From Curve – Từ đường cong"),
    ("from_surface", FROM_SURFACE, "From Surface – Từ mặt"),
    ("from_mesh", FROM_MESH, "From Mesh – Từ lưới"),
    ("select_loop", SELECT_LOOP, "Select Loop – Chọn vòng"),
    ("select_ring", SELECT_RING, "Select Ring – Chọn dải"),
    ("paint", PAINT, "Paint Selection – Quét chọn"),
    ("select_all", SELECT_ALL, "Select All – Chọn hết"),
    ("select_none", SELECT_NONE, "Select None – Bỏ chọn"),
    ("grow", GROW, "Grow – Nới vùng chọn"),
    ("shrink", SHRINK, "Shrink – Thu vùng chọn"),
    ("invert", INVERT, "Invert – Đảo vùng chọn"),
    ("edit_item", ITEM, "Move / Scale / Rotate faces – Dời, co, xoay mặt"),
    ("extrude", EXTRUDE, "Extrude – Đùn mặt"),
    ("extrude_curve", EXTRUDE_CURVE, "Extrude Along Curve – Đùn theo đường"),
    ("inset", INSET, "Inset – Lồng mặt vào trong"),
    ("offset", OFFSET, "Offset – Dời mặt"),
    ("divide", DIVIDE, "Subdivide Face – Chia mặt"),
    ("knife", KNIFE, "Insert Edge – Thêm cạnh"),
    ("insert_point", INSERT_POINT, "Insert Point – Thêm điểm"),
    ("slide", SLIDE, "Slide – Trượt cạnh"),
    ("bridge", BRIDGE, "Bridge – Nối cầu"),
    ("append", APPEND_FACE, "Append Face – Thêm mặt"),
    ("fill", FILL, "Fill Hole – Lấp lỗ"),
    ("merge", MERGE, "Merge – Gộp lồng"),
    ("weld", WELD, "Weld – Hàn điểm"),
    ("unweld", UNWELD, "Unweld – Tách cạnh"),
    ("collapse", COLLAPSE, "Delete Faces – Xoá mặt"),
    ("flatten", FLATTEN, "Flatten Points – Ép phẳng"),
    ("make_uniform", MAKE_UNIFORM, "Make Uniform – Làm đều"),
    ("smooth_points", SMOOTH, "Smooth – Làm mượt (Blender)"),
    ("symmetry", SYMMETRY, "Symmetry – Đối xứng"),
    ("thicken", THICKEN, "Thicken – Làm dày"),
    ("crease", CREASE, "Crease – Cạnh sắc"),
    ("remove_creases", REMOVE_CREASES, "Remove Creases – Bỏ cạnh sắc"),
    ("weight", WEIGHT, "Weight – Trọng số điểm"),
    ("level", LEVEL, "Subdivision Level – Mức mịn"),
    ("smooth", SMOOTH_TOGGLE, "Smooth / Cage – Bản mịn / lồng"),
    ("to_nurbs", TO_NURBS, "To NURBS – Sang NURBS"),
];

/// TSClay Hub: one command for the whole TSClay toolset. The tool is picked in the BUILDERS
/// panel (or `Tool=…` on the command line); the hub runs it in place and remembers it, so a
/// right click runs the same tool again.
pub fn hub(e: &Event) -> Result<Reply, String> {
    let picked = e.text("hub_tool", "sphere");
    let (tool, code, label) = HUB_TOOLS
        .iter()
        .copied()
        .find(|t| t.0 == picked)
        .unwrap_or(HUB_TOOLS[1]);
    let before = e.state.get("hub").and_then(serde_json::Value::as_str);
    let mut inner = e.clone();
    inner.command = code.to_owned();
    if matches!(e.input, Input::Start) || before != Some(tool) {
        inner.input = Input::Start;
        inner.state = serde_json::Value::Null;
    } else {
        inner.state = e.state.get("inner").cloned().unwrap_or(serde_json::Value::Null);
    }
    let mut r = <SubD as Interactive>::step(&inner)?;
    r.state = json!({ "hub": tool, "inner": r.state });
    let name = label.split(" – ").next().unwrap_or(label);
    r.notes.push((String::new(), format!("TSClay Hub: {name}")));
    Ok(r)
}
