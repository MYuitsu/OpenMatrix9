// SPDX-License-Identifier: LGPL-2.1-or-later
//! Keep the two picked handle lines as the sources of a Smart Blend.
use super::{
    Controller,
    addon_session::{exact_in_world, to_geometry},
};
use lamynus_addon_abi::session::{self as s, Geo};
use lamynus_core::{
    Error, Result,
    associative::{RebuildRequest, RebuiltOutput},
    budget::Limits,
    geometry::Geometry,
    model::Entity,
    producers::{FeatureProducer, ProducerRegistry},
    request::{Selection, SourceBinding, Value},
    transaction::Cancellation,
};

pub(crate) const COMMAND: &str = "SmartBlend";
struct SmartBlend;

pub(super) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    registry.register(COMMAND, SmartBlend)
}

const PICK_KEYS: [&str;2] = ["start_positive", "end_positive"];

fn geometry(a: &Entity, b: &Entity, bulge: f64, ends: [Option<bool>;2]) -> Result<Geometry> {
    let handle = |entity: &Entity| -> Result<_> {
        let Some(Geo::Line { start, end }) =
            exact_in_world(&entity.geometry, &entity.placement, 1.)
        else {
            return Err(Error::Invalid("Smart Blend handle"));
        };
        if entity.extension("lamynus.smart_target").is_none() || s::dist(start, end) < 1e-9 {
            return Err(Error::Invalid("Smart Blend handle"));
        }
        Ok((
            s::scale(s::add(start, end), 0.5),
            s::unit(s::sub(end, start)),
        ))
    };
    let (p, d) = handle(a)?;
    let (q, e) = handle(b)?;
    if s::dist(p, q) < 1e-9 || !bulge.is_finite() || bulge <= 0. {
        return Err(Error::Invalid("Smart Blend inputs"));
    }
    let geo = lamynus_addon_geom::nurbs::smart_blend_with_ends(p, d, q, e, bulge, ends);
    Ok(to_geometry(&geo, 1.)?.0)
}

impl FeatureProducer for SmartBlend {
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
        let ([a, b], [object]) = (request.inputs.as_slice(), request.outputs.as_slice()) else {
            return Err(Error::Invalid("Smart Blend bindings"));
        };
        if a.role != "start" || b.role != "end" {
            return Err(Error::Invalid("Smart Blend roles"));
        }
        let Some(Value::Quantity {
            value,
            dimension: lamynus_core::request::Dimension::Ratio,
        }) = request.parameters.get("bulge")
        else {
            return Err(Error::Invalid("Smart Blend bulge"));
        };
        let mut ends = [None;2];
        for (end, key) in ends.iter_mut().zip(PICK_KEYS) {
            *end = match request.parameters.get(key) {
                None => None, // Preselection and older recipes use automatic orientation.
                Some(Value::Boolean(value)) => Some(*value),
                _ => return Err(Error::Invalid("Smart Blend handle direction")),
            };
        }
        let geometry = geometry(&a.entity, &b.entity, *value, ends)?;
        geometry.validate(limits)?;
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
    pub(super) fn commit_smart_blend(&mut self, event: &s::Event, reply: &s::Reply) -> Result<usize> {
        let doc = self.document();
        let mut bindings = Vec::new();
        let ordered = self.selected_ordered();
        for handle in event.selection.iter().filter(|item| item.kind == "curve") {
            let id = ordered
                .iter()
                .find(|id| id.to_string() == handle.id)
                .ok_or(Error::Stale("Smart Blend selection"))?;
            bindings.push(SourceBinding {
                role: if bindings.is_empty() { "start" } else { "end" }.into(),
                source: doc.stamp(*id)?,
                selection: Selection::Whole,
            });
        }
        let [a, b] = bindings.as_slice() else {
            return Err(Error::Invalid("Smart Blend selection"));
        };
        let bulge = event.number("sb_bulge", 1.);
        let ends = [0,1].map(|i:usize| reply.state["blend_ends"][i].as_bool());
        let shape = geometry(
            &doc.entities[&a.source.object],
            &doc.entities[&b.source.object],
            bulge,
            ends,
        )?;
        let output = Entity::new("Smart Blend", shape, doc.current_layer);
        let mut params = lamynus_core::request::Options::new();
        params.insert("bulge".into(), Value::ratio(bulge)?);
        for (key, side) in PICK_KEYS.into_iter().zip(ends) {
            if let Some(value) = side { params.insert(key.into(), Value::Boolean(value)); }
        }
        self.commit_entity_with_history_inner(
            "gvSmartBlend",
            "Smart Blend",
            output,
            COMMAND,
            bindings,
            None,
            params,
            true,
        )?;
        Ok(1)
    }
}
