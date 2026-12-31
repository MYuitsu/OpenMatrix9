// SPDX-License-Identifier: LGPL-2.1-or-later
//! Bind the two picked projections and every generated branch in one edit.
use super::{
    Controller,
    addon_session::{exact_in_world, to_geometry},
};
use lamynus_addon_abi::session::{Plane, Reply};
use lamynus_addon_geom::pick::CurveRef;
use lamynus_core::{
    Error, Result,
    associative::{RebuildRequest, RebuiltOutput},
    budget::Limits,
    geometry::{Geometry, Transform, Unit},
    history::{EvaluationState, Recipe, ReplayEnvironment, Tolerance},
    identity::ObjectId,
    model::Entity,
    producers::{FeatureProducer, ProducerRegistry},
    request::{Options, Selection, SourceBinding, Value},
    result::{ConversionReport, PublishedResult, ResultStatus},
    transaction::{Cancellation, Mutation},
};
use lamynus_curve_tools::Projection;

pub(crate) const COMMAND: &str = "Crv2ViewHistory";
struct Views;
pub(super) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    registry.register(COMMAND, Views)
}

fn view(source: &Entity, limits: &Limits) -> Result<CurveRef> {
    let Geometry::Curve(curve) = &source.geometry else {
        return Err(Error::Invalid("projection curve input"));
    };
    let exact = exact_in_world(&source.geometry, &source.placement, 1.);
    let pts = if let Some(g) = &exact {
        let at = |t| lamynus_addon_geom::eval_geo(g, t).ok_or(Error::Invalid("view curve evaluation"));
        vec![at(0.)?, at(1.)?]
    } else {
        // Legacy selections include Polycurve, which has no single exact
        // add-on primitive. Preserve the original 257 source stations.
        let world = lamynus_core::top11::bake_curve(curve, source.placement)?;
        lamynus_core::surface_kernel::sample_curve(&world, 257, limits)?
    };
    let closed = lamynus_addon_abi::session::dist(pts[0], *pts.last().unwrap()) < 1e-9;
    Ok(CurveRef {
        id: source.id.to_string(),
        pts,
        closed,
        exact,
    })
}

pub(super) fn shapes(inputs: [&Entity; 2], params: &Options, limits: &Limits) -> Result<Vec<Geometry>> {
    let a = view(inputs[0], limits)?;
    let b = view(inputs[1], limits)?;
    let (projection, full) = match (params.get("Projection"), params.get("Full")) {
        (Some(Value::Text(json)), Some(Value::Boolean(full))) => {
            let projection: Projection =
                serde_json::from_str(json).map_err(|_| Error::Invalid("projection axes"))?;
            (projection, *full)
        }
        // Older single-branch recipes have no stored projection.
        (None, None) => (
            Projection::infer([&a, &b], &Plane::default(), None).map_err(Error::Io)?,
            false,
        ),
        _ => return Err(Error::Invalid("view history options")),
    };
    projection
        .build([&a, &b], full)
        .map_err(Error::Io)?
        .iter()
        .map(|g| {
            let shape = to_geometry(g, 1.)?.0;
            shape.validate(limits)?;
            Ok(shape)
        })
        .collect()
}

impl FeatureProducer for Views {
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
        let [a, b] = r.inputs.as_slice() else {
            return Err(Error::Invalid("projection inputs"));
        };
        if a.entity.id == b.entity.id || a.role != "view" || b.role != "view" {
            return Err(Error::Invalid("projection source roles"));
        }
        let curves = shapes([&a.entity, &b.entity], &r.parameters, limits)?;
        if cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        if r.outputs.len() != curves.len() {
            return Err(Error::Stale("projection branch count changed"));
        }
        Ok(r.outputs
            .iter()
            .zip(curves)
            .map(|(&object, geometry)| RebuiltOutput {
                object,
                geometry,
                placement: None,
                pave_frame: None,
                gem_record: None,
            })
            .collect())
    }
}

impl Controller {
    pub(super) fn two_view_recipe(
        &self,
        reply: &Reply,
        seen: &std::collections::BTreeSet<ObjectId>,
        edits: &[Mutation],
    ) -> Result<Mutation> {
        let doc = self.document();
        let src: [String; 2] = serde_json::from_value(reply.state["view_sources"].clone())
            .map_err(|_| Error::Invalid("projection sources"))?;
        let mut inputs = Vec::new();
        for id in src {
            let id =
                ObjectId(uuid::Uuid::parse_str(&id).map_err(|_| Error::Invalid("view source id"))?);
            if !seen.contains(&id) && !self.selection.contains(&id) {
                return Err(Error::Stale("view source selection"));
            }
            inputs.push(SourceBinding {
                role: "view".into(),
                source: doc.stamp(id)?,
                selection: Selection::Whole,
            });
        }
        let ids = [inputs[0].source.object, inputs[1].source.object];
        if ids[0] == ids[1] {
            return Err(Error::Invalid("two distinct views required"));
        }
        let full = reply.state["full"]
            .as_bool()
            .ok_or(Error::Invalid("Full"))?;
        let parameters = Options::from([
            ("Full".into(), Value::Boolean(full)),
            (
                "Projection".into(),
                Value::Text(reply.state["projection"].to_string()),
            ),
        ]);
        let current = shapes(
            [&doc.entities[&ids[0]], &doc.entities[&ids[1]]],
            &parameters,
            self.coordinator.limits(),
        )?;
        if edits.is_empty() || current.len() != edits.len() {
            return Err(Error::Invalid("projection output count"));
        }
        let mut entities = Vec::new();
        for (edit, expected) in edits.iter().zip(current) {
            let Mutation::Insert { entity, .. } = edit else {
                return Err(Error::Invalid("new projection curve"));
            };
            let (Geometry::Curve(a), Geometry::Curve(b)) = (&entity.geometry, &expected) else {
                return Err(Error::Invalid("projection output type"));
            };
            let sample = |c| lamynus_core::curve_ops::sample_curve(c, 65, self.coordinator.limits());
            if sample(a)?
                .into_iter()
                .zip(sample(b)?)
                .any(|(p, q)| lamynus_addon_abi::session::dist(p, q) * doc.page_unit.factor() > 1e-5)
            {
                return Err(Error::Stale("view sources changed"));
            }
            entities.push(entity);
        }
        let mut recipe = Recipe::new(
            self.document,
            COMMAND,
            inputs,
            entities.iter().map(|e| e.id).collect(),
            ReplayEnvironment {
                command_version: 1,
                solver: "lamynus-app".into(),
                solver_version: env!("CARGO_PKG_VERSION").into(),
                schema_version: 1,
                length_unit: Unit::Millimeter,
                frame: Transform::identity(),
                tolerance: doc
                    .tolerance()
                    .cloned()
                    .unwrap_or_else(Tolerance::lamynus_template),
            },
        );
        recipe.parameters = parameters;
        recipe.state = EvaluationState::Clean;
        recipe.policy.record = true;
        recipe.policy.update = self.history_update;
        let published = entities
            .into_iter()
            .map(|e| {
                (
                    e.id,
                    PublishedResult {
                        operation: COMMAND.into(),
                        geometry_revision: e.geometry_revision,
                        geometry_snapshot: e.geometry.clone(),
                        source_stamps: recipe.inputs.iter().map(|s| s.source).collect(),
                        conversion: ConversionReport::identity(e.geometry.kind()),
                        recipe: Some(recipe.id),
                        status: ResultStatus::Current,
                    },
                )
            })
            .collect();
        Ok(Mutation::History {
            document: self.document,
            expected_revision: doc.revision,
            recipe: Box::new(recipe),
            published,
        })
    }
}
