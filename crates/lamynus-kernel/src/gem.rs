// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gem mesh -> editable OCCT B-Rep.
//!
//! The gem asset stays authored as a typed spec and a procedural closed mesh (`lamynus-core::gem`).
//! This adapter converts the same boundary into one OCCT solid so kernel operations (boolean,
//! fillet, measurement) can act on a real B-Rep without a second geometry source.
use crate::KernelError;
use crate::brep::{from_mesh, from_planar_facets};
use lamynus_core::brep::Brep;
use lamynus_core::budget::Limits;
use lamynus_core::gem::GemMesh;

/// Display deflection used for the converted gem B-Rep. It is an order of magnitude finer than the
/// authored facet resolution so the converted body does not look coarser than its mesh.
pub const GEM_BREP_DEFLECTION_MM: f64 = 0.01;

/// Convert a closed gem mesh into one editable B-Rep solid.
///
/// The conversion refuses an open mesh, a non-manifold mesh and a body without volume; it never
/// repairs the author's boundary into a different shape.
pub fn gem_brep(gem: &GemMesh, limits: &Limits) -> Result<Brep, KernelError> {
    if !gem.closed || gem.volume_mm3 <= 0.0 {
        return Err(KernelError::InvalidInput("gem mesh is not closed".into()));
    }
    // A gem is small and dense: the sewing tolerance must stay well below the smallest authored
    // feature (0.05 mm) and the deflection controls only display tessellation.
    if let Some(faces) = gem.authored_faces() {
        gem.mesh.validate(limits).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
        from_planar_facets(&gem.mesh.vertices, faces, GEM_BREP_DEFLECTION_MM, limits)
    } else {
        from_mesh(&gem.mesh, GEM_BREP_DEFLECTION_MM, limits)
    }
}

/// Subtract an analytic F4 finger cylinder from a sampled setting mesh.
/// The resulting B-rep is in world coordinates; the caller owns source
/// freshness, admission, preview and publication. The native branch begins
/// with Difference and retries with Union if the first result reaches the
/// positive end of its 200 mm cutter. Our capped solid cutter differs from
/// that native ruled surface, so this adapter does not establish parity.
pub fn cut_setting_with_finger_cylinder(mesh: &lamynus_core::geometry::Mesh,
    placement: lamynus_core::geometry::Transform, radius_mm: f64, deflection_mm: f64,
    limits: &Limits) -> Result<Brep, KernelError> {
    use crate::{creation::{self, Primitive}, editing::{self, BooleanOp, BooleanOutcome}, transform_ops};
    if !radius_mm.is_finite() || radius_mm <= 0.0 || !deflection_mm.is_finite() || deflection_mm <= 0.0 {
        return Err(KernelError::InvalidInput("invalid finger cylinder dimensions".into()));
    }
    mesh.validate(limits).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    lamynus_core::settings::inspect_oriented_solid(mesh).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    if transform_ops::handedness(&placement).map_err(|error| KernelError::InvalidInput(error.to_string()))? <= 0.0 {
        return Err(KernelError::InvalidInput("finger cylinder requires a non-reflected placement".into()));
    }
    let mut world = mesh.clone();
    for point in &mut world.vertices {
        *point = placement.point(*point).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    }
    let source = from_mesh(&world, deflection_mm, limits)?;
    let cylinder = creation::primitive(Primitive::Cylinder { radius_mm, height_mm: 200. }, deflection_mm, limits)
        .map_err(|error| KernelError::Failure(error.to_string()))?;
    let axis = lamynus_core::geometry::Transform([[1.,0.,0.,0.], [0.,0.,1.,-100.], [0.,-1.,0.,0.], [0.,0.,0.,1.]]);
    let cylinder = transform_ops::transform_brep(&cylinder, &axis, deflection_mm, limits)
        .map_err(|error| KernelError::Failure(error.to_string()))?;
    let first = match editing::boolean_checked(&source, &cylinder, BooleanOp::Difference, deflection_mm, limits)
        .map_err(|error| KernelError::Failure(error.to_string()))? {
        BooleanOutcome::Body(result) => result,
        BooleanOutcome::Empty => return Err(KernelError::InvalidInput("finger cylinder removed the whole setting".into())),
    };
    let bounds = crate::brep::world_bounds(&first, &lamynus_core::geometry::Transform::identity(), limits)?;
    if bounds[4] <= 99.0 { return Ok(first); }
    drop(first);
    let alternate = match editing::boolean_checked(&source, &cylinder, BooleanOp::Union, deflection_mm, limits)
        .map_err(|error| KernelError::Failure(error.to_string()))? {
        BooleanOutcome::Body(result) => result,
        BooleanOutcome::Empty => return Err(KernelError::InvalidInput("finger cylinder union produced no setting".into())),
    };
    // Unlike Matrix's ruled surface, our finite cylinder is a solid. Do not
    // let its 200 mm body become a setting if the alternate union retains it.
    let alternate_bounds = crate::brep::world_bounds(&alternate, &lamynus_core::geometry::Transform::identity(), limits)?;
    if alternate_bounds[4] > 99.0 || alternate_bounds[1] < -99.0 {
        return Err(KernelError::InvalidInput("finger cylinder union retained the cutter".into()));
    }
    Ok(alternate)
}

/// Build the sampled finger cut with cooperative cancellation and admission
/// of Rust-owned buffers. OCCT's internal temporary memory and a native call
/// already in progress remain outside the callback's control.
pub fn cut_setting_with_finger_cylinder_cancellable_admitted(
    mesh: &lamynus_core::geometry::Mesh, placement: lamynus_core::geometry::Transform,
    radius_mm: f64, deflection_mm: f64, limits: &Limits,
    cancel: &lamynus_core::transaction::Cancellation,
    mut admit: impl FnMut(u64, u64) -> lamynus_core::Result<()>,
) -> lamynus_core::Result<Brep> {
    use crate::{creation::{self, Primitive}, editing::{self, BooleanOp, BooleanOutcome}, transform_ops};
    use lamynus_core::{budget::Usage, Error};
    if cancel.is_canceled() { return Err(Error::Canceled); }
    if !radius_mm.is_finite() || radius_mm <= 0.0 || !deflection_mm.is_finite() || deflection_mm <= 0.0 {
        return Err(Error::Invalid("finger cylinder dimensions"));
    }
    if transform_ops::handedness(&placement).map_err(|error| Error::Io(error.to_string()))? <= 0.0 {
        return Err(Error::Invalid("finger cylinder placement"));
    }
    let input = mesh.validate(limits)?;
    let edges = mesh.faces.iter().try_fold(0usize, |total, face| total.checked_add(face.len())
        .ok_or(Error::Overflow("finger cylinder mesh edges")))?;
    let inspection = Usage::btree::<(u32, u32), (u32, i32)>(edges)?;
    limits.remaining_after(input)?.remaining_after(inspection)?;
    admit(input.bytes, inspection.bytes)?;
    lamynus_core::settings::inspect_oriented_solid(mesh)?;
    if cancel.is_canceled() { return Err(Error::Canceled); }
    admit(input.bytes, 0)?;
    limits.remaining_after(input)?.remaining_after(input)?;
    admit(input.bytes, input.bytes)?;
    let mut world = mesh.clone();
    let world_usage = world.validate(&limits.remaining_after(input)?)?;
    let mut both_meshes = input;
    both_meshes.add(world_usage, limits)?;
    admit(both_meshes.bytes, 0)?;
    for point in &mut world.vertices {
        if cancel.is_canceled() { return Err(Error::Canceled); }
        *point = placement.point(*point)?;
    }
    let source = crate::brep::from_mesh_cancellable_admitted(&world, deflection_mm,
        &limits.remaining_after(input)?, cancel, |live, pending| {
            admit(input.bytes.checked_add(live).ok_or(Error::Overflow("finger cylinder source"))?, pending)
        })?;
    drop(world);
    let mut held = input;
    held.add(source.storage_usage(&limits.remaining_after(held)?)?, limits)?;
    admit(held.bytes, 0)?;
    let mut refusal = None;
    let local = creation::primitive_admitted(Primitive::Cylinder { radius_mm, height_mm: 200. }, deflection_mm,
        &limits.remaining_after(held)?, |live, pending| {
            let result = if cancel.is_canceled() { Err(Error::Canceled) } else {
                held.bytes.checked_add(live).ok_or(Error::Overflow("finger cylinder primitive"))
                    .and_then(|total| admit(total, pending))
            };
            if let Err(error) = &result { refusal = Some(error.clone()); }
            result
        }).map_err(|error| refusal.unwrap_or_else(|| Error::Io(format!("finger cylinder primitive: {error}"))))?;
    if cancel.is_canceled() { return Err(Error::Canceled); }
    let axis = lamynus_core::geometry::Transform([[1.,0.,0.,0.], [0.,0.,1.,-100.], [0.,-1.,0.,0.], [0.,0.,0.,1.]]);
    let cylinder = transform_ops::transform_brep_cancellable_admitted(&local, &axis, deflection_mm,
        &limits.remaining_after(held)?, cancel, |live, pending| {
            admit(held.bytes.checked_add(live).ok_or(Error::Overflow("finger cylinder placement"))?, pending)
        })?;
    drop(local);
    held.add(cylinder.storage_usage(&limits.remaining_after(held)?)?, limits)?;
    admit(held.bytes, 0)?;
    let run = |op, admit: &mut dyn FnMut(u64, u64) -> lamynus_core::Result<()>| {
        editing::boolean_breps_cancellable_admitted(&source, &cylinder, op, deflection_mm, true,
            &limits.remaining_after(input)?, cancel, &mut |live, pending| {
                admit(input.bytes.checked_add(live).ok_or(Error::Overflow("finger Boolean admission"))?, pending)
            })
    };
    let first = match run(BooleanOp::Difference, &mut admit)? {
        BooleanOutcome::Body(body) => body,
        BooleanOutcome::Empty => return Err(Error::Invalid("finger cylinder removed the whole setting")),
    };
    if cancel.is_canceled() { return Err(Error::Canceled); }
    let bounds = crate::brep::world_bounds(&first, &lamynus_core::geometry::Transform::identity(), &limits.remaining_after(held)?)
        .map_err(|error| Error::Io(error.to_string()))?;
    if cancel.is_canceled() { return Err(Error::Canceled); }
    if bounds[4] <= 99.0 { return Ok(first); }
    drop(first);
    let alternate = match run(BooleanOp::Union, &mut admit)? {
        BooleanOutcome::Body(body) => body,
        BooleanOutcome::Empty => return Err(Error::Invalid("finger cylinder union produced no setting")),
    };
    if cancel.is_canceled() { return Err(Error::Canceled); }
    let bounds = crate::brep::world_bounds(&alternate, &lamynus_core::geometry::Transform::identity(), &limits.remaining_after(held)?)
        .map_err(|error| Error::Io(error.to_string()))?;
    if cancel.is_canceled() { return Err(Error::Canceled); }
    if bounds[4] > 99.0 || bounds[1] < -99.0 { return Err(Error::Invalid("finger cylinder union retained the cutter")); }
    Ok(alternate)
}
