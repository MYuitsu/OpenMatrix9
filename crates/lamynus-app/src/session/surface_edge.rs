// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 1 pp.109–110. Edit source UV boundaries, never the display tessellation.
use super::{CommandContext, Controller, Mutation};
use lamynus_core::{
    Error, Result,
    budget::Limits,
    geometry::{Geometry, Point3},
    identity::ObjectId,
    model::Entity,
    rhino_semantics::{self as rh, TrimmedSurface},
    surface_kernel,
};
type Uv = [f64; 2];
pub(crate) struct Span {
    pub source: ObjectId,
    ring: usize,
    index: usize,
    a: Uv,
    b: Uv,
    pub points: Vec<Point3>,
}
impl Span {
    fn uv(&self, t: f64) -> Uv {
        lerp(self.a, self.b, t)
    }
}
fn lerp(a: Uv, b: Uv, t: f64) -> Uv {
    if t == 1. {
        return b;
    }
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}
fn source_trim(entity: &Entity, limits: &Limits) -> Result<TrimmedSurface> {
    let Geometry::Surface(s) = &entity.geometry else {
        return Err(Error::Invalid("NURBS surface"));
    };
    if let Some(trim) = rh::trimmed_surface_of(entity, limits)? {
        if trim.underlying != *s {
            return Err(Error::Stale("trim source"));
        }
        rh::validate_trim_loop_topology(&trim)?;
        return Ok(trim);
    }
    let [[a, b], [c, d]] = s.domain;
    Ok(TrimmedSurface {
        underlying: s.clone(),
        outer: vec![[a, c], [b, c], [b, d], [a, d]],
        inners: vec![],
        reversed: s.reversed,
    })
}
pub(super) fn spans(
    entity: &Entity,
    limits: &Limits,
    charge: &mut impl FnMut(usize) -> Result<()>,
) -> Result<Vec<Span>> {
    let trim = source_trim(entity, limits)?;
    let s = &trim.underlying;
    let eval = surface_kernel::point_evaluator(s, limits)?;
    let mut out = vec![];
    for (ring, points) in std::iter::once(&trim.outer).chain(&trim.inners).enumerate() {
        for (index, &a) in points.iter().enumerate() {
            let b = points[(index + 1) % points.len()];
            if (0..2).any(|i| s.periodic[i] && a[i] == b[i] && s.domain[i].contains(&a[i])) {
                continue;
            }
            charge(64)?;
            let mut curve = Vec::with_capacity(65);
            for j in 0..=64 {
                let [u, v] = lerp(a, b, j as f64 / 64.);
                curve.push(entity.placement.point(eval(u, v)?)?);
            }
            out.push(Span {
                source: entity.id,
                ring,
                index,
                a,
                b,
                points: curve,
            });
        }
    }
    Ok(out)
}
pub(crate) struct Edit {
    pub context: CommandContext,
    pub spans: Vec<Span>,
    pub merge: bool,
    pub first: Option<usize>,
    pub splits: Vec<(f64, Point3)>,
}
impl Edit {
    pub fn prompt(&self) -> String {
        match (self.merge, self.first) {
            (true, None) => "MergeEdge — Select a naked surface edge".into(),
            (true, Some(_)) => "MergeEdge — Select a smooth adjacent edge".into(),
            (false, None) => "SplitEdge — Select a surface edge".into(),
            (false, Some(_)) => format!(
                "SplitEdge — Pick split points or enter a fraction (0–1), Enter to finish [{}]",
                self.splits.len()
            ),
        }
    }
}
fn distance(a: Point3, b: Point3) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
fn joins(a: &Span, b: &Span, angular: f64) -> bool {
    if a.source != b.source || a.ring != b.ring || a.b != b.a {
        return false;
    }
    // Only erase a UV vertex if the replacement traces the very same path.
    let [x, y] = [a.b[0] - a.a[0], a.b[1] - a.a[1]];
    let [u, v] = [b.b[0] - b.a[0], b.b[1] - b.a[1]];
    if x * u + y * v <= 0. || (x * v - y * u).abs() > 64. * f64::EPSILON * x.hypot(y) * u.hypot(v) {
        return false;
    }
    let p = a.points[a.points.len() - 2];
    let q = b.points[0];
    let r = b.points[1];
    let norm = distance(p, q) * distance(q, r);
    let dot = (0..3).map(|i| (q[i] - p[i]) * (r[i] - q[i])).sum::<f64>();
    norm > 0. && dot / norm >= angular.min(std::f64::consts::FRAC_PI_2).cos() - 1e-12
}
impl Controller {
    pub(super) fn start_surface_edge(&mut self, merge: bool) -> Result<()> {
        let scene = self
            .scene()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("surface scene"))?;
        let mut targets = vec![];
        let mut remaining = 100_000usize;
        for obj in &scene.objects {
            if !obj.visible
                || !obj.editable
                || obj.root != obj.leaf
                || obj.buffers.is_trim_display_fallback()
                || (!self.selection.is_empty() && !self.selection.contains(&obj.root))
            {
                continue;
            }
            let Some(e) = self.document().entities.get(&obj.root) else {
                continue;
            };
            let Geometry::Surface(surface) = &e.geometry else {
                continue;
            };
            if surface.periodic.contains(&true) {
                continue;
            }
            targets.extend(spans(e, self.coordinator.limits(), &mut |n| {
                remaining = remaining
                    .checked_sub(n)
                    .ok_or(Error::Budget("surface edge picking"))?;
                Ok(())
            })?);
        }
        if targets.is_empty() {
            return Err(Error::Missing("editable non-periodic NURBS surface edges"));
        }
        self.surface_edge = Some(Edit {
            context: self.context(),
            spans: targets,
            merge,
            first: None,
            splits: vec![],
        });
        Ok(())
    }
    pub(crate) fn pick_surface_edge(&mut self, index: usize, t: f64) -> Result<()> {
        let edit = self
            .surface_edge
            .as_ref()
            .ok_or(Error::Missing("edge command"))?;
        self.validate_context(&edit.context)?;
        let span = edit
            .spans
            .get(index)
            .ok_or(Error::Invalid("surface edge"))?;
        let tol = self.document().effective_tolerance()?;
        let Some(first) = edit.first else {
            if edit.merge
                && !edit
                    .spans
                    .iter()
                    .any(|b| joins(span, b, tol.angular_rad) || joins(b, span, tol.angular_rad))
            {
                return Err(Error::Invalid("The edge is already merged"));
            }
            self.surface_edge.as_mut().unwrap().first = Some(index);
            return Ok(());
        };
        if edit.merge {
            let other = &edit.spans[first];
            let vertex = if joins(other, span, tol.angular_rad) {
                span.index
            } else if joins(span, other, tol.angular_rad) {
                other.index
            } else {
                return Err(Error::Invalid(
                    "select an adjacent smooth edge on this surface",
                ));
            };
            return self.apply_surface_edge(Some(vertex));
        }
        if first != index || !(0. < t && t < 1.) {
            return Err(Error::Invalid("pick inside the selected edge"));
        }
        if edit.splits.len() >= 256 {
            return Err(Error::Budget("split locations"));
        }
        let e = &self.document().entities[&span.source];
        let Geometry::Surface(surface) = &e.geometry else {
            return Err(Error::Stale("surface"));
        };
        let [u, v] = span.uv(t);
        let point = {
            let eval = surface_kernel::point_evaluator(surface, self.coordinator.limits())?;
            e.placement.point(eval(u, v)?)?
        };
        if [span.points[0], *span.points.last().unwrap()]
            .into_iter()
            .chain(edit.splits.iter().map(|p| p.1))
            .any(|p| distance(p, point) <= tol.absolute_mm)
        {
            return Err(Error::Invalid("split too close to another endpoint"));
        }
        self.surface_edge.as_mut().unwrap().splits.push((t, point));
        Ok(())
    }
    pub(super) fn submit_surface_edge(&mut self, text: &str) -> Result<()> {
        let edit = self
            .surface_edge
            .as_ref()
            .ok_or(Error::Missing("edge command"))?;
        if matches!(text.to_ascii_lowercase().as_str(), "esc" | "cancel") {
            self.surface_edge = None;
            return Ok(());
        }
        let first = edit.first.ok_or(Error::Missing("select an edge"))?;
        if edit.merge {
            return Err(Error::Missing("select an adjacent edge"));
        }
        if text.is_empty() || text.eq_ignore_ascii_case("enter") {
            return self.apply_surface_edge(None);
        }
        self.pick_surface_edge(
            first,
            text.parse().map_err(|_| Error::Invalid("edge fraction"))?,
        )
    }
    fn apply_surface_edge(&mut self, remove: Option<usize>) -> Result<()> {
        let edit = self
            .surface_edge
            .as_ref()
            .ok_or(Error::Missing("edge command"))?;
        self.validate_context(&edit.context)?;
        let edge = &edit.spans[edit.first.ok_or(Error::Missing("edge"))?];
        let limits = self.coordinator.limits();
        let mut entity = self.document().entities[&edge.source].clone();
        let mut trim = source_trim(&entity, limits)?;
        let ring = if edge.ring == 0 {
            &mut trim.outer
        } else {
            &mut trim.inners[edge.ring - 1]
        };
        let label = if let Some(index) = remove {
            ring.remove(index);
            "MergeEdge"
        } else {
            if edit.splits.is_empty() {
                return Err(Error::Missing("pick split locations"));
            }
            let mut cuts = edit.splits.clone();
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let i = edge.index + 1;
            ring.splice(i..i, cuts.into_iter().map(|(t, _)| edge.uv(t)));
            "SplitEdge"
        };
        rh::validate_trim_loop_topology(&trim)?;
        rh::set_trimmed_surface(&mut entity, &trim, limits)?;
        let source = self.document().stamp(edge.source)?;
        self.commit_utility_mutations(
            label,
            vec![Mutation::Extensions {
                source,
                extensions: entity.extensions,
            }],
        )?;
        self.remember_feature(if remove.is_some() {
            "AnalyzeEdgeToolsMergeEdge"
        } else {
            "AnalyzeEdgeToolsSplitEdge"
        });
        self.surface_edge = None;
        Ok(())
    }
}
