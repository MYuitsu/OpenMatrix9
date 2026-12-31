// SPDX-License-Identifier: LGPL-2.1-or-later
//! Utilities, Book 1 PDF p.110. Selection and tolerance are scoped to this edit.
use super::*;
#[cfg(feature = "occt-brep")]
use lamynus_core::brep::Brep;
#[cfg(feature = "occt-brep")]
use lamynus_kernel::{
    brep,
    editing::selected_edges::{self, Pick},
    measurement, transform_ops,
};

pub(crate) struct Edge {
    source: ObjectId,
    index: usize,
    pub lines: Vec<[Point3; 2]>,
}
pub(crate) struct Edit {
    pub context: CommandContext,
    pub edges: Vec<Edge>,
    pub picked: Vec<usize>,
    unjoin: bool,
    pub tolerance: Option<f64>,
}
impl Edit {
    pub fn picking_second(&self) -> bool {
        !self.unjoin && self.picked.len() == 1
    }

    pub fn prompt(&self) -> String {
        if self.unjoin {
            format!(
                "UnjoinEdge — Select shared edges, Enter when done [{}]",
                self.picked.len()
            )
        } else if let Some(t) = self.tolerance {
            format!("Edge Joining — Join with tolerance {t:.8} mm? (Yes No)")
        } else if self.picked.is_empty() {
            "Join Edges — Select first naked edge".into()
        } else {
            "Join Edges — Select second naked edge".into()
        }
    }
}
fn delta(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot3(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(v: Point3) -> f64 {
    dot3(v, v).sqrt()
}
fn interpolate(a: Point3, d: Point3, t: f64) -> Point3 {
    std::array::from_fn(|i| a[i] + d[i] * t)
}

// Bound the separation over locally parallel overlapping chord intervals.
// A chord pair's separation is convex. Curved edges are an estimate and
// still require OCCT to certify the picked pair in the resulting shell.
fn required_gap(a: &Edge, b: &Edge) -> Result<f64> {
    if a.source == b.source {
        return Err(Error::Unsupported("select edges of two separate objects"));
    }
    if a.lines.len().saturating_mul(b.lines.len()) > 2_000_000 {
        return Err(Error::Budget("edge overlap checks"));
    }
    let mut gap = 0f64;
    let mut found = false;
    for &[p, q] in &a.lines {
        let d = delta(q, p);
        let dd = dot3(d, d);
        if dd <= 1e-20 {
            continue;
        }
        let mut best = f64::INFINITY;
        for &[r, s] in &b.lines {
            let h = delta(s, r);
            let dh = dot3(d, h);
            if dh.abs() <= 1e-20 || dh * dh < 0.98 * dd * dot3(h, h) {
                continue;
            }
            let x = dot3(delta(r, p), d) / dd;
            let y = x + dh / dd;
            let lo = x.min(y).max(0.);
            let hi = x.max(y).min(1.);
            if hi - lo <= 1e-8 {
                continue;
            }
            let sep = |t| {
                length(delta(
                    interpolate(p, d, t),
                    interpolate(r, h, (t - x) / (y - x)),
                ))
            };
            best = best.min(sep(lo).max(sep(hi)));
        }
        if best.is_finite() {
            gap = gap.max(best);
            found = true;
        }
    }
    if found {
        Ok(gap)
    } else {
        Err(Error::Invalid("Unable to find overlapping intervals"))
    }
}

impl Controller {
    #[cfg(not(feature = "occt-brep"))]
    pub(crate) fn start_edge_join(&mut self, _: bool) -> Result<()> {
        Err(Error::Unsupported("OCCT edge editing"))
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn start_edge_join(&mut self, unjoin: bool) -> Result<()> {
        let scene = self
            .scene()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("edge scene"))?;
        let mut edges = vec![];
        let mut remaining = 100_000usize;
        let mut charge = |n: usize| {
            remaining = remaining
                .checked_sub(n)
                .ok_or(Error::Budget("edge selection"))?;
            Ok(())
        };
        for obj in &scene.objects {
            if !obj.visible
                || !obj.editable
                || obj.root != obj.leaf
                || obj.buffers.is_trim_display_fallback()
            {
                continue;
            }
            let Some(entity) = self.document().entities.get(&obj.root) else {
                continue;
            };
            let source = entity.id;
            match &entity.geometry {
                Geometry::Surface(_) if !unjoin => {
                    for (index, span) in crate::session::surface_edge::spans(
                        entity,
                        self.coordinator.limits(),
                        &mut charge,
                    )?
                    .into_iter()
                    .enumerate()
                    {
                        edges.push(Edge {
                            source,
                            index,
                            lines: span.points.windows(2).map(|w| [w[0], w[1]]).collect(),
                        });
                    }
                }
                Geometry::Brep(_) => {
                    let d = obj
                        .pick_brep_display(entity)?
                        .ok_or(Error::Stale("BRep edge display"))?;
                    charge(
                        d.segments.len() + d.topology.edges.len() + d.topology.face_edges.len(),
                    )?;
                    let mut uses = vec![Vec::new(); d.topology.edges.len()];
                    for &[f, e] in &d.topology.face_edges {
                        uses.get_mut(e as usize)
                            .ok_or(Error::Stale("BRep adjacency"))?
                            .push(f);
                    }
                    let mut lines = vec![vec![]; uses.len()];
                    for &[a, b, e] in &d.segments {
                        let at = |i: u32| {
                            entity
                                .placement
                                .point(*d.points.get(i as usize).ok_or(Error::Stale("BRep point"))?)
                        };
                        lines
                            .get_mut(e as usize)
                            .ok_or(Error::Stale("BRep segment"))?
                            .push([at(a)?, at(b)?]);
                    }
                    for (index, lines) in lines.into_iter().enumerate() {
                        let eligible = match uses[index].as_slice() {
                            [_] => !unjoin,
                            [a, b] => unjoin && a != b,
                            _ => false,
                        };
                        if eligible && !lines.is_empty() {
                            edges.push(Edge {
                                source,
                                index,
                                lines,
                            });
                        }
                    }
                }
                _ => {}
            }
        }
        if edges.is_empty() {
            return Err(Error::Missing(if unjoin {
                "shared edges of distinct BRep faces"
            } else {
                "naked edges"
            }));
        }
        self.edge_join = Some(Edit {
            context: self.context(),
            edges,
            picked: vec![],
            unjoin,
            tolerance: None,
        });
        Ok(())
    }
    pub(crate) fn pick_join_edge(&mut self, index: usize) -> Result<()> {
        let s = self
            .edge_join
            .as_ref()
            .ok_or(Error::Missing("edge selection"))?;
        self.validate_context(&s.context)?;
        if s.tolerance.is_some() {
            return Err(Error::Busy);
        }
        let edge = s.edges.get(index).ok_or(Error::Stale("selected edge"))?;
        if let Some(i) = s.picked.iter().position(|&p| p == index) {
            self.edge_join.as_mut().unwrap().picked.remove(i);
            return Ok(());
        }
        if s.unjoin || s.picked.is_empty() {
            if s.picked.len() >= 1024 {
                return Err(Error::Budget("unjoin selection"));
            }
            self.edge_join.as_mut().unwrap().picked.push(index);
            return Ok(());
        }
        let first = &s.edges[s.picked[0]];
        let gap = required_gap(first, edge)?.max(required_gap(edge, first)?);
        let model = self.document().effective_tolerance()?.absolute_mm;
        let s = self.edge_join.as_mut().unwrap();
        s.picked.push(index);
        if gap > model {
            s.tolerance = Some((gap + 1e-7).max(gap * (1. + 1e-8)));
            return Ok(());
        }
        self.finish_edge_join(model)
    }
    pub(crate) fn submit_edge_join(&mut self, text: &str) -> Result<()> {
        let s = self
            .edge_join
            .as_ref()
            .ok_or(Error::Missing("edge selection"))?;
        let key = text.trim_start_matches('_').to_ascii_lowercase();
        if matches!(key.as_str(), "esc" | "cancel" | "no" | "n") {
            self.edge_join = None;
            return Ok(());
        }
        if let Some(t) = s.tolerance {
            if matches!(key.as_str(), "yes" | "y") {
                return self.finish_edge_join(t);
            }
            return Err(Error::Missing("confirm the join tolerance with Yes or No"));
        }
        if s.unjoin && !s.picked.is_empty() && matches!(key.as_str(), "" | "enter") {
            return self.finish_edge_join(0.);
        }
        Err(Error::Missing("select an edge"))
    }
    #[cfg(not(feature = "occt-brep"))]
    fn finish_edge_join(&mut self, _: f64) -> Result<()> {
        Err(Error::Unsupported("OCCT edge editing"))
    }
}

#[cfg(feature = "occt-brep")]
fn failure(e: impl std::fmt::Display) -> Error {
    Error::Io(format!("Edge edit: {e}"))
}
#[cfg(feature = "occt-brep")]
impl Edge {
    fn witness(&self, inverse: Transform, deflection: f64) -> Result<Pick> {
        let [a, b] = *self
            .lines
            .iter()
            .max_by(|[a, b], [c, d]| length(delta(*a, *b)).total_cmp(&length(delta(*c, *d))))
            .ok_or(Error::Missing("display segment"))?;
        Ok(Pick {
            segment: [inverse.point(a)?, inverse.point(b)?],
            deflection: deflection.max(1e-6),
            endpoint_tolerance: 1e-5,
        })
    }
}
#[cfg(feature = "occt-brep")]
impl Controller {
    fn edge_world_body(&self, id: ObjectId, deflection: f64) -> Result<Brep> {
        let e = &self.document().entities[&id];
        let limits = self.coordinator.limits();
        let (body, placement) = match &e.geometry {
            Geometry::Surface(surf) => {
                if let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(e, limits)? {
                    let src = measurement::trimmed_surface_to_face_source_admitted(
                        &trim,
                        limits,
                        |_, _| Ok(()),
                    )
                    .map_err(failure)?;
                    (
                        brep::read_brep(&src, deflection, limits).map_err(failure)?,
                        e.placement,
                    )
                } else {
                    return measurement::surface_to_face(surf, e.placement, deflection, limits)
                        .map_err(failure);
                }
            }
            Geometry::Brep(body) => {
                if e.placement != Transform::identity() {
                    return transform_ops::transform_brep(body, &e.placement, deflection, limits)
                        .map_err(failure);
                }
                return self
                    .coordinator
                    .materialize_brep_with_held(body, self.scene_cache_usage()?);
            }
            _ => return Err(Error::Stale("join source")),
        };
        if placement == Transform::identity() {
            Ok(body)
        } else {
            transform_ops::transform_brep(&body, &placement, deflection, limits).map_err(failure)
        }
    }
    fn finish_edge_join(&mut self, tolerance: f64) -> Result<()> {
        let result = self.edge_join_transaction(tolerance);
        if result.is_err() {
            self.coordinator.prune_orphaned_brep_representations();
            if let Some(s) = &mut self.edge_join
                && !s.unjoin
            {
                s.picked.truncate(1);
                s.tolerance = None;
            }
        } else {
            self.edge_join = None;
        }
        result
    }
    fn edge_join_transaction(&mut self, tolerance: f64) -> Result<()> {
        let s = self
            .edge_join
            .as_ref()
            .ok_or(Error::Missing("edge session"))?;
        self.validate_context(&s.context)?;
        let limits = self.coordinator.limits();
        let mut mutations = vec![];
        let mut guards = vec![];
        let mut ids = vec![];
        let mut add = |source: ObjectId, body: Brep, world: bool| -> Result<()> {
            let original = &self.document().entities[&source];
            let (geometry, guard) = self.reserve_top11_candidate(body)?;
            let mut out = child_entity(original, Geometry::Brep(geometry));
            lamynus_core::rhino_semantics::clear_trimmed_surface(&mut out);
            if world {
                out.placement = Transform::identity();
            }
            ids.push(out.id);
            mutations.push(Mutation::Insert {
                document: self.document,
                entity: out,
            });
            guards.push(guard);
            Ok(())
        };
        let sources = s
            .picked
            .iter()
            .map(|&i| s.edges[i].source)
            .collect::<BTreeSet<_>>();
        if s.unjoin {
            for &id in &sources {
                let e = &self.document().entities[&id];
                let Geometry::Brep(source) = &e.geometry else {
                    return Err(Error::Stale("unjoin source"));
                };
                let inverse = transform_ops::inverse(&e.placement).map_err(failure)?;
                let deflection = self.top11_deflection(id)?;
                let cuts = s
                    .picked
                    .iter()
                    .map(|&i| &s.edges[i])
                    .filter(|x| x.source == id)
                    .map(|x| Ok((x.index, x.witness(inverse, deflection)?)))
                    .collect::<Result<Vec<_>>>()?;
                for body in
                    selected_edges::unjoin(source, &cuts, deflection, limits).map_err(failure)?
                {
                    add(id, body, false)?;
                }
            }
        } else {
            let [i, j] = s.picked[..] else {
                return Err(Error::Missing("select two naked edges"));
            };
            let (a, b) = (&s.edges[i], &s.edges[j]);
            let da = self.top11_deflection(a.source)?;
            let db = self.top11_deflection(b.source)?;
            let pa = self.edge_world_body(a.source, da)?;
            let pb = self.edge_world_body(b.source, db)?;
            let picks = [
                a.witness(Transform::identity(), da)?,
                b.witness(Transform::identity(), db)?,
            ];
            let body = selected_edges::join(&pa, &pb, picks, tolerance, da.min(db), limits)
                .map_err(failure)?;
            add(a.source, body, true)?;
        }
        for source in sources {
            mutations.push(Mutation::Delete {
                source: self.document().stamp(source)?,
            });
        }
        let unjoin = s.unjoin;
        self.commit_named_edit(
            if unjoin { "UnjoinEdge" } else { "JoinEdges" },
            mutations,
            Some(ids),
            Some(&mut guards),
        )?;
        self.remember_feature(if unjoin {
            "AnalyzeEdgeToolsUnjoinEdge"
        } else {
            "AnalyzeEdgeToolsJoin2NakedEdges"
        });
        Ok(())
    }
}
