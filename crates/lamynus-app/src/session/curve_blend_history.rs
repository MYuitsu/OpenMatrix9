// SPDX-License-Identifier: LGPL-2.1-or-later
//! Rebuild a separate Blend/BlendCrv from the picked parameters, not the
//! closest endpoints after a source moves. Edge picks and Join are separate edits.
use super::{
    Controller,
    addon_session::{exact_in_world, inverse, to_geometry},
};
use lamynus_addon_abi::session::{self as s, Geo};
use lamynus_addon_geom::pick::CurveRef;
use lamynus_core::{
    Error, Result,
    associative::{RebuildRequest, RebuiltOutput},
    budget::Limits,
    geometry::Geometry,
    model::Entity,
    producers::{FeatureProducer, ProducerRegistry},
    request::{Options, Selection, SourceBinding, Value},
    transaction::Cancellation,
};
use lamynus_curve_tools::{BlendSide, blend_curve};

pub(crate) const COMMAND: &str = "CurveBlend";
const ROLES: [&str; 2] = ["start", "end"];
struct CurveBlend;

pub(super) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    registry.register(COMMAND, CurveBlend)
}

fn vector(matrix: &[[f64; 4]], v: s::Vec3) -> s::Vec3 {
    std::array::from_fn(|i| s::dot([matrix[i][0], matrix[i][1], matrix[i][2]], v))
}

fn shape(inputs: [&Entity; 2], params: &Options, limits: &Limits) -> Result<Geometry> {
    let read = |i: usize| -> Result<_> {
        let source = inputs[i];
        let Some(Value::Text(json)) = params.get(ROLES[i]) else {
            return Err(Error::Invalid("blend history side"));
        };
        let mut side: BlendSide =
            serde_json::from_str(json).map_err(|_| Error::Invalid("blend history parameters"))?;
        side.direction = side.direction.map(|d| vector(&source.placement.0, d));
        if !matches!(source.geometry, Geometry::Curve(_)) {
            return Err(Error::Invalid("blend source curve"));
        }
        let geo = exact_in_world(&source.geometry, &source.placement, 1.)
            .ok_or(Error::Unsupported("blend source type"))?;
        let at =
            |t| lamynus_addon_geom::eval_geo(&geo, t).ok_or(Error::Invalid("blend source evaluation"));
        let pts = vec![at(0.)?, at(1.)?];
        let closed = s::dist(pts[0], pts[1]) < 1e-9;
        Ok((
            CurveRef {
                id: source.id.to_string(),
                pts,
                closed,
                exact: Some(geo),
            },
            side,
        ))
    };
    let (a, start) = read(0)?;
    let (b, end) = read(1)?;
    let g = blend_curve([&a, &b], [start, end]).map_err(Error::Io)?;
    let geometry = to_geometry(&g, 1.)?.0;
    geometry.validate(limits)?;
    Ok(geometry)
}

impl FeatureProducer for CurveBlend {
    fn produce(&self, r: &RebuildRequest) -> Result<Vec<RebuiltOutput>> {
        self.produce_with_limits(r, &Limits::default(), &Cancellation::default())
    }
    fn produce_with_limits(
        &self,
        r: &RebuildRequest,
        limits: &Limits,
        cancel: &Cancellation,
    ) -> Result<Vec<RebuiltOutput>> {
        if cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        let ([a, b], [object]) = (r.inputs.as_slice(), r.outputs.as_slice()) else {
            return Err(Error::Invalid("blend bindings"));
        };
        if a.role != ROLES[0] || b.role != ROLES[1] || a.entity.id == b.entity.id {
            return Err(Error::Invalid("blend source roles"));
        }
        let geometry = shape([&a.entity, &b.entity], &r.parameters, limits)?;
        if cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        Ok(vec![RebuiltOutput {
            object: *object,
            geometry,
            placement: None,
            pave_frame: None,
            gem_record: None,
        }])
    }
}

impl Controller {
    pub(super) fn commit_curve_blend(
        &mut self,
        code: &str,
        reply: &s::Reply,
        seen: &std::collections::BTreeSet<lamynus_core::identity::ObjectId>,
    ) -> Result<usize> {
        let doc = self.document();
        let ids: [String; 2] = serde_json::from_value(reply.state["blend_sources"].clone())
            .map_err(|_| Error::Invalid("blend sources"))?;
        let sides: [BlendSide; 2] = serde_json::from_value(reply.state["blend_sides"].clone())
            .map_err(|_| Error::Invalid("blend parameters"))?;
        let [expected @ Geo::Nurbs { .. }] = reply.create.as_slice() else {
            return Err(Error::Invalid("blend output"));
        };
        let mut bindings = Vec::new();
        let mut params = Options::new();
        for (i, mut side) in sides.into_iter().enumerate() {
            let id = lamynus_core::identity::ObjectId(
                uuid::Uuid::parse_str(&ids[i]).map_err(|_| Error::Invalid("blend source id"))?,
            );
            if !self.selection.contains(&id) && !seen.contains(&id) {
                return Err(Error::Stale("blend source"));
            }
            let stamp = doc.stamp(id)?;
            if let Some(d) = side.direction {
                side.direction = Some(vector(&inverse(&doc.entities[&id].placement)?, d));
            }
            params.insert(
                ROLES[i].into(),
                Value::Text(
                    serde_json::to_string(&side).map_err(|_| Error::Invalid("blend side"))?,
                ),
            );
            bindings.push(SourceBinding {
                role: ROLES[i].into(),
                source: stamp,
                selection: Selection::Whole,
            });
        }
        let a = bindings[0].source.object;
        let b = bindings[1].source.object;
        if a == b {
            return Err(Error::Invalid("blend requires distinct curves"));
        }
        let geometry = shape(
            [&doc.entities[&a], &doc.entities[&b]],
            &params,
            self.coordinator.limits(),
        )?;
        let k = doc.page_unit.factor();
        let (Geometry::Curve(lamynus_core::geometry::Curve::Nurbs(actual)), Geo::Nurbs { points, .. }) =
            (&geometry, expected)
        else {
            return Err(Error::Invalid("blend history curve"));
        };
        if actual.poles.len() != points.len()
            || actual
                .poles
                .iter()
                .zip(points)
                .any(|(&p, &q)| s::dist(s::scale(p, k), q) > 1e-5)
        {
            return Err(Error::Stale("blend preview no longer matches sources"));
        }
        let (feature, name) = if code == lamynus_curve_tools::BLEND {
            (lamynus_curve_tools::BLEND, "Quick Curve Blend")
        } else {
            (lamynus_curve_tools::BLEND_ADJ, "Adjustable Curve Blend")
        };
        let output = Entity::new(name, geometry, doc.current_layer);
        self.commit_entity_with_history_inner(
            feature, name, output, COMMAND, bindings, None, params, true,
        )?;
        Ok(1)
    }
}
