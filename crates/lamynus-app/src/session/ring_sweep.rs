// SPDX-License-Identifier: LGPL-2.1-or-later
//! Closed Sweep 2 History for four open sections on a linked ring pair.
//! Keep the four section sources editable. Only their evaluated copies are
//! fitted between the current rails. Ordinary Sweep 2 keeps its own semantics.
use super::{
    Controller, HistoryOptionsPending,
    addon_session::{exact_in_world, to_geometry},
    surface_edit,
};
use lamynus_addon_abi::session::{self as s, Geo};
use lamynus_addon_geom::{
    exact::{self, Nc},
    sweep,
};
use lamynus_core::{
    Error, Result,
    associative::{RebuildRequest, RebuiltOutput},
    budget::Limits,
    geometry::Geometry,
    model::Entity,
    producers::{FeatureProducer, OUTSIDE_RAIL_COMMAND, ProducerRegistry},
    request::{Selection, SourceBinding},
    transaction::Cancellation,
};

pub(crate) const COMMAND: &str = "RingSweep2History";
const ROLES: [&str; 6] = ["inner", "outside", "top", "right", "bottom", "left"];

pub(super) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    registry.register(COMMAND, RingSweep)
}

struct RingSweep;

fn curve(entity: &Entity) -> Result<Nc> {
    let geo = exact_in_world(&entity.geometry, &entity.placement, 1.)
        .ok_or(Error::Invalid("ring sweep source"))?;
    if !matches!(
        geo,
        Geo::Circle { .. } | Geo::Nurbs { .. } | Geo::Line { .. }
    ) {
        return Err(Error::Invalid("ring sweep curve"));
    }
    let c = Nc::from_geo(&geo).ok_or(Error::Invalid("ring sweep curve"))?;
    if c.points.len() > 512 || c.degree > 12 {
        return Err(Error::Budget("ring sweep controls"));
    }
    Ok(c)
}

fn build(entities: [&Entity; 6], limits: &Limits) -> Result<Geometry> {
    let inner = curve(entities[0])?;
    let outer = curve(entities[1])?;
    let mut sections = Vec::with_capacity(4);
    for (i, e) in entities[2..].iter().enumerate() {
        let mut section = curve(e)?;
        let t = i as f64 / 4.;
        let a = inner.eval(t);
        let b = outer.eval(t);
        let radial = s::sub(b, a);
        let start = section.start();
        let chord = s::sub(section.end(), start);
        let len2 = s::dot(chord, chord);
        if len2 < 1e-14 || s::norm(radial) < 1e-7 {
            return Err(Error::Invalid("ring section endpoints"));
        }
        // Keep lateral width and the original knot/weight structure while
        // mapping the section chord to the two dimension handles.
        for h in &mut section.points {
            let v = s::sub(exact::euclid(*h), start);
            let f = s::dot(v, chord) / len2;
            let p = s::add(a, s::add(v, s::scale(s::sub(radial, chord), f)));
            for j in 0..3 {
                h[j] = p[j] * h[3];
            }
        }
        sections.push(section);
    }
    let output = sweep::sweep2_ring(&inner, &outer, &sections).map_err(Error::Io)?;
    let geometry = to_geometry(&output.geo(), 1.)?.0;
    if !matches!(geometry, Geometry::Surface(_)) {
        return Err(Error::Invalid("ring sweep surface"));
    }
    geometry.validate(limits)?;
    Ok(geometry)
}

impl FeatureProducer for RingSweep {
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
        let [object] = r.outputs.as_slice() else {
            return Err(Error::Invalid("ring sweep output"));
        };
        if r.inputs.len() != 6 || !r.inputs.iter().zip(ROLES).all(|(v, key)| v.role == key) {
            return Err(Error::Invalid("ring sweep bindings"));
        }
        let geometry = build(std::array::from_fn(|i| &r.inputs[i].entity), limits)?;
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
    // Other profile layouts, slash and flip stay with the general pipe-shell command.
    pub(super) fn try_ring_sweep(&mut self, pending: &HistoryOptionsPending) -> Result<bool> {
        let [inner, outer, profiles @ ..] = pending.ids.as_slice() else {
            return Ok(false);
        };
        let doc = self.document();
        if profiles.len() != 4
            || !doc
                .history
                .owner(*outer)
                .and_then(|id| doc.history.recipes.get(&id))
                .is_some_and(|r| {
                    r.command == OUTSIDE_RAIL_COMMAND
                        && r.parameters.contains_key("top_mm")
                        && r.inputs.first().is_some_and(|b| b.source.object == *inner)
                })
        {
            return Ok(false);
        }
        let entity = |id| {
            doc.entities
                .get(&id)
                .ok_or(Error::Missing("ring sweep input"))
        };
        let a = curve(entity(*inner)?)?;
        let b = curve(entity(*outer)?)?;
        let mut ids = [*inner, *outer, *inner, *inner, *inner, *inner];
        for id in profiles {
            let Ok(c) = curve(entity(*id)?) else {
                return Ok(false);
            };
            let Some(i) = (0..4).find(|i| {
                let t = *i as f64 / 4.;
                s::dist(a.eval(t), c.start()) < 1e-5 && s::dist(b.eval(t), c.end()) < 1e-5
            }) else {
                return Ok(false);
            };
            if ids[i + 2] != *inner {
                return Ok(false);
            }
            ids[i + 2] = *id;
        }
        let inputs = ids
            .iter()
            .zip(ROLES)
            .map(|(id, key)| {
                Ok(SourceBinding {
                    role: key.into(),
                    source: doc.stamp(*id)?,
                    selection: Selection::Whole,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let geometry = build(ids.map(|id| &doc.entities[&id]), self.coordinator.limits())?;
        let output = Entity::new("Sweep 2 History", geometry, doc.current_layer);
        self.history_options_pending = None;
        self.commit_entity_with_history(
            pending.feature,
            surface_edit::label(pending.feature),
            output,
            COMMAND,
            inputs,
        )?;
        Ok(true)
    }
}
