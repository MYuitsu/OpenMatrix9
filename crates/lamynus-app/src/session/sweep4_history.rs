// SPDX-License-Identifier: LGPL-2.1-or-later
//! Grip edits of Sweep 4 parents. Refit attached NURBS in their existing
//! section planes before the History worker rebuilds the dependent surfaces.
use super::{profile_plane, rail_plane_hits};
use lamynus_addon_abi::session::{add, cross, dist, dot, scale, sub, unit};
use lamynus_core::{
    Error, Result,
    budget::{Limits, Usage},
    geometry::{Curve, Geometry, Point3},
    history::{EvaluationState, Recipe},
    identity::{DocumentId, ObjectId},
    model::{Document, Entity},
    rhino_semantics::four_rail_profile_of,
    surface_kernel::sample_curve,
    top11::inverse_affine,
    transaction::{
        Cancellation, ExternalMemoryReservation, Mutation, TransactionCoordinator,
        TransactionRequest,
    },
};
use std::collections::{BTreeMap, BTreeSet};

fn active(recipe: &Recipe) -> bool {
    recipe.command == "Sweep4" && recipe.policy.update && recipe.state != EvaluationState::Detached
}

pub(super) fn affected(doc: &Document, ids: &[ObjectId]) -> bool {
    doc.history
        .recipes
        .values()
        .any(|r| active(r) && r.inputs.iter().any(|i| ids.contains(&i.source.object)))
}

fn samples(entity: &Entity, geometry: &Geometry, limits: &Limits) -> Result<Vec<Point3>> {
    let Geometry::Curve(curve) = geometry else {
        return Err(Error::Invalid("Sweep 4 curve"));
    };
    let mut points = sample_curve(curve, 128, limits)?;
    for p in &mut points {
        *p = entity.placement.point(*p)?;
    }
    Ok(points)
}

type RailPair = (Vec<Point3>, Vec<Point3>);

fn refit_section(entity: &Entity, rails: [&RailPair; 4], limits: &Limits) -> Result<Geometry> {
    let Geometry::Curve(Curve::Nurbs(section)) = &entity.geometry else {
        return Err(Error::Unsupported("Sweep 4 attached section type"));
    };
    let points = samples(entity, &entity.geometry, limits)?;
    let (origin, normal) = profile_plane(&points).ok_or(Error::Invalid("Sweep 4 section plane"))?;
    let center = scale(
        points.iter().copied().fold([0.; 3], add),
        1. / points.len() as f64,
    );
    // Use the same frame as Four Rail Profile. Keep the user's shape and
    // roll by mapping the existing poles from the old rail box to the new one.
    let up = if normal[2].abs() < 0.9 {
        [0., 0., 1.]
    } else {
        [1., 0., 0.]
    };
    let u = unit(cross(up, normal));
    let axes = [u, unit(cross(normal, u))];
    let mut bounds = [[[f64::INFINITY, f64::NEG_INFINITY]; 2]; 2];
    for (old, new) in rails {
        let (station, before) = rail_plane_hits(old, origin, normal)
            .min_by(|a, b| dist(a.1, center).total_cmp(&dist(b.1, center)))
            .ok_or(Error::Invalid("Sweep 4 original rail misses section"))?;
        // Nearest parameter on the same rail keeps the selected fold.
        let (_, after) = rail_plane_hits(new, origin, normal)
            .min_by(|a, b| (a.0 - station).abs().total_cmp(&(b.0 - station).abs()))
            .ok_or(Error::Invalid("edited rail misses Sweep 4 section"))?;
        for (frame, point) in bounds.iter_mut().zip([before, after]) {
            for (range, axis) in frame.iter_mut().zip(axes) {
                let value = dot(sub(point, origin), axis);
                range[0] = range[0].min(value);
                range[1] = range[1].max(value);
            }
        }
    }
    if bounds.iter().flatten().any(|r| r[1] - r[0] < 1e-8) {
        return Err(Error::Invalid("collapsed Sweep 4 section"));
    }
    let inverse = inverse_affine(entity.placement)?;
    let mut result = section.clone();
    for pole in &mut result.poles {
        let world = entity.placement.point(*pole)?;
        let mut moved = world;
        for (i, axis) in axes.into_iter().enumerate() {
            let [lo, hi] = bounds[0][i];
            let [start, end] = bounds[1][i];
            let x = dot(sub(world, origin), axis);
            let y = start + (x - lo) * (end - start) / (hi - lo);
            moved = add(moved, scale(axis, y - x));
        }
        *pole = inverse.point(moved)?;
    }
    result.validate(limits)?;
    Ok(Geometry::Curve(Curve::Nurbs(result)))
}

pub(super) fn refit(
    coordinator: &TransactionCoordinator,
    document: DocumentId,
    request: &mut TransactionRequest,
    owner: &mut ExternalMemoryReservation,
    cancel: &Cancellation,
) -> Result<()> {
    let doc = coordinator
        .world()
        .documents
        .get(&document)
        .ok_or(Error::Missing("Sweep 4 document"))?;
    let limits = coordinator.limits();
    let edited = request
        .mutations
        .iter()
        .filter_map(|m| match m {
            Mutation::Geometry { source, geometry } => Some((source.object, geometry)),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    let mut profiles = BTreeSet::new();
    let mut changes = Vec::new();
    for recipe in doc.history.recipes.values().filter(|r| active(r)) {
        if cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        let Some(first) = recipe.inputs.get(..4) else {
            continue;
        };
        if !first.iter().any(|i| edited.contains_key(&i.source.object)) {
            continue;
        }
        let ids: [ObjectId; 4] = std::array::from_fn(|i| first[i].source.object);
        let mut pairs = Vec::with_capacity(4);
        for id in ids {
            let rail = doc
                .entities
                .get(&id)
                .ok_or(Error::Missing("Sweep 4 rail"))?;
            let original = samples(rail, &rail.geometry, limits)?;
            let current = match edited.get(&id) {
                Some(g) => samples(rail, g, limits)?,
                None => original.clone(),
            };
            pairs.push((original, current));
        }
        for input in &recipe.inputs[4..] {
            if cancel.is_canceled() {
                return Err(Error::Canceled);
            }
            let id = input.source.object;
            if edited.contains_key(&id) || !profiles.insert(id) {
                continue;
            }
            let section = doc
                .entities
                .get(&id)
                .ok_or(Error::Missing("Sweep 4 profile"))?;
            let Some(link) = four_rail_profile_of(section, limits)? else {
                continue;
            };
            if link.rails != ids {
                return Err(Error::Invalid("Sweep 4 profile rail binding"));
            }
            if doc.history.owner(id).is_some() {
                continue;
            }
            let bytes = section
                .geometry
                .validate(limits)?
                .bytes
                .checked_add(Usage::array::<Mutation>(2)?.bytes)
                .ok_or(Error::Overflow("Sweep 4 section"))?;
            let physical =
                lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
            coordinator.grow_external_memory_with_held(owner, bytes, physical, Usage::default())?;
            let geometry = refit_section(section, std::array::from_fn(|i| &pairs[i]), limits)?;
            if geometry != section.geometry {
                changes.push(Mutation::Geometry {
                    source: doc.stamp(id)?,
                    geometry,
                });
            }
        }
    }
    request
        .mutations
        .try_reserve_exact(changes.len())
        .map_err(|_| Error::Budget("Sweep 4 sections"))?;
    request.mutations.extend(changes);
    Ok(())
}
