// SPDX-License-Identifier: LGPL-2.1-or-later
//! Opt-in links for curve copies reflected about a fixed world plane.
use super::Controller;
use lamynus_core::{
    Error, Result,
    associative::{RebuildRequest, RebuiltOutput},
    budget::Limits,
    geometry::{Point3, Transform, Unit},
    history::{Recipe, ReplayEnvironment, Tolerance},
    identity::ObjectId,
    producers::{FeatureProducer, ProducerRegistry},
    request::{Dimension, Selection, SourceBinding, Value},
    transaction::{Cancellation, Mutation},
    units::LengthMm,
};

pub(crate) const COMMAND: &str = "Mirror";
struct Mirror;
pub(super) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    registry.register(COMMAND, Mirror)
}

impl Controller {
    pub(super) fn mirror_history_mutation(
        &self,
        id: ObjectId,
        output: ObjectId,
        origin: Point3,
        normal: Point3,
    ) -> Result<Mutation> {
        let mut recipe = Recipe::new(
            self.document,
            COMMAND,
            vec![SourceBinding {
                role: "source".into(),
                source: self.document().stamp(id)?,
                selection: Selection::Whole,
            }],
            vec![output],
            ReplayEnvironment {
                command_version: 1,
                solver: "lamynus-app".into(),
                solver_version: env!("CARGO_PKG_VERSION").into(),
                schema_version: 1,
                length_unit: Unit::Millimeter,
                frame: Transform::identity(),
                tolerance: self
                    .document()
                    .tolerance()
                    .cloned()
                    .unwrap_or_else(Tolerance::lamynus_template),
            },
        );
        for i in 0..3 {
            recipe.parameters.insert(
                format!("origin_{i}"),
                Value::length(LengthMm::try_new(origin[i])?),
            );
            recipe
                .parameters
                .insert(format!("normal_{i}"), Value::ratio(normal[i])?);
        }
        recipe.policy.update = self.history_update;
        Ok(Mutation::History {
            document: self.document,
            expected_revision: self.document().revision,
            recipe: Box::new(recipe),
            published: vec![],
        })
    }
}

impl FeatureProducer for Mirror {
    fn produce(&self, request: &RebuildRequest) -> Result<Vec<RebuiltOutput>> {
        self.produce_with_limits(request, &Limits::default(), &Cancellation::default())
    }
    fn produce_with_limits(
        &self,
        request: &RebuildRequest,
        limits: &Limits,
        cancel: &Cancellation,
    ) -> Result<Vec<RebuiltOutput>> {
        if cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        let ([input], [output]) = (request.inputs.as_slice(), request.outputs.as_slice()) else {
            return Err(Error::Invalid("Mirror bindings"));
        };
        if input.role != "source" || request.parameters.len() != 6 {
            return Err(Error::Invalid("Mirror recipe"));
        }
        let triple = |key: &str, unit: Dimension| -> Result<Point3> {
            let mut p = [0.; 3];
            for (i, n) in p.iter_mut().enumerate() {
                match request.parameters.get(&format!("{key}_{i}")) {
                    Some(Value::Quantity { value, dimension }) if *dimension == unit => *n = *value,
                    _ => return Err(Error::Invalid("Mirror plane")),
                }
            }
            Ok(p)
        };
        let origin = triple("origin", Dimension::Length)?;
        let normal = triple("normal", Dimension::Ratio)?;
        let geometry =
            lamynus_core::top11::mirror_curve_geometry(&input.entity, origin, normal, limits)?;
        Ok(vec![RebuiltOutput {
            object: *output,
            geometry,
            placement: None,
            pave_frame: None,
            gem_record: None,
        }])
    }
}
