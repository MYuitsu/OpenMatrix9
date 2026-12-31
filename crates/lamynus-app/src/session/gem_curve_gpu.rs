// SPDX-License-Identifier: LGPL-2.1-or-later
//! Bounded source-wire and transform snapshots for Object on Curve previews.
use lamynus_core::{Error, Result, geometry::Transform, identity::{DocumentId, ObjectId, SessionId}};
use lamynus_scene::scene::RenderBuffers;
use super::{Controller, gem_placement::{GemPlacementTool, object_pattern_occurrence}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectCurveWireKey {
    pub authority: SessionId,
    pub document: DocumentId,
    pub epoch: u64,
    pub scene: uuid::Uuid,
    pub preview: ObjectId,
    pub revision: u64,
}

#[derive(Debug)]
pub struct ObjectCurveWireGroup {
    /// Local-space line endpoints, two vertices per line.
    pub points: Vec<[f32; 3]>,
    /// Row-major model transforms, one per occurrence.
    pub models: Vec<[[f32; 4]; 4]>,
}

pub struct ObjectCurveWireSnapshot {
    pub key: ObjectCurveWireKey,
    pub groups: Vec<ObjectCurveWireGroup>,
    pub gpu_bytes: u64,
    _reservation: lamynus_core::transaction::ExternalMemoryReservation,
}

/// GPU buffers for one immutable preview revision. The caller must include
/// these bytes in its window budget until all submitted frames have retired.
pub struct ObjectCurveGpuBatches {
    pub key: ObjectCurveWireKey,
    pub batches: Vec<lamynus_render::instanced_wire::InstancedWireBatch>,
    pub gpu_bytes: u64,
}

impl ObjectCurveGpuBatches {
    /// Upload only after the caller has accounted for all current and in-flight
    /// GPU resources and supplied the remaining admission budget. The snapshot
    /// keeps its CPU reservation until this function returns.
    pub fn upload(controller: &Controller, device: eframe::wgpu::Device,
        format: eframe::wgpu::TextureFormat, snapshot: ObjectCurveWireSnapshot,
        available_gpu_bytes: u64) -> Result<Self> {
        if object_curve_wire_key(controller)? != Some(snapshot.key) {
            return Err(Error::Stale("GPU object preview upload"));
        }
        let measured = snapshot.groups.iter().try_fold(0u64, |total, group| {
            total.checked_add((group.points.len() as u64).checked_mul(12)?)?
                .checked_add((group.models.len() as u64).checked_mul(64)?)
        }).ok_or(Error::Overflow("GPU object preview upload"))?;
        if measured != snapshot.gpu_bytes || snapshot.groups.is_empty() {
            return Err(Error::Invalid("GPU object preview upload size"));
        }
        if snapshot.gpu_bytes > available_gpu_bytes {
            return Err(Error::Budget("GPU object preview upload"));
        }
        let scratch = snapshot.groups.iter().map(|group| (group.models.len() as u64).saturating_mul(64))
            .max().unwrap_or(0);
        let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
        let _scratch = controller.coordinator().reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::Upload, scratch, physical, controller.scene_cache_usage()?)?;
        let mut batches = Vec::new();
        batches.try_reserve_exact(snapshot.groups.len()).map_err(|_| Error::Budget("GPU preview batches"))?;
        let mut template = lamynus_render::instanced_wire::InstancedWireBatch::for_ui(device, 1, format);
        for group in &snapshot.groups {
            template.set(&group.points, &group.models).map_err(|_| Error::Invalid("GPU object preview upload"))?;
            let next = template.fork_empty();
            batches.push(template);
            template = next;
        }
        if object_curve_wire_key(controller)? != Some(snapshot.key) {
            return Err(Error::Stale("GPU object preview upload"));
        }
        Ok(Self { key: snapshot.key, batches, gpu_bytes: snapshot.gpu_bytes })
    }
}

fn finite_f32(value: f64) -> Result<f32> {
    let cast = value as f32;
    if !value.is_finite() || !cast.is_finite() { return Err(Error::Invalid("GPU object preview coordinate")); }
    Ok(cast)
}

fn model(transform: Transform) -> Result<[[f32; 4]; 4]> {
    let mut result = [[0.; 4]; 4];
    for (row, values) in transform.0.iter().enumerate() {
        for (column, value) in values.iter().enumerate() { result[row][column] = finite_f32(*value)?; }
    }
    Ok(result)
}

fn vertex_count(buffers: &RenderBuffers) -> Result<usize> {
    let count = match buffers {
        RenderBuffers::Points { .. } => return Err(Error::Unsupported("GPU object preview points")),
        RenderBuffers::Curve { points, .. } => points.len().saturating_sub(1),
        RenderBuffers::Mesh { edges, triangles, .. } => if edges.is_empty() {
            triangles.len().checked_mul(3).ok_or(Error::Overflow("GPU object preview edges"))?
        } else { edges.len() },
    };
    count.checked_mul(2).ok_or(Error::Overflow("GPU object preview vertices"))
}

fn lines(buffers: &RenderBuffers, limits: &lamynus_core::budget::Limits) -> Result<Vec<[f32; 3]>> {
    let vertices = vertex_count(buffers)?;
    if vertices as u64 > limits.max_points || (vertices as u64).saturating_mul(12) > limits.max_bytes {
        return Err(Error::Budget("GPU object preview vertices"));
    }
    let mut result = Vec::new();
    result.try_reserve_exact(vertices).map_err(|_| Error::Budget("GPU object preview vertices"))?;
    let mut push = |point: [f64; 3]| -> Result<()> {
        result.push([finite_f32(point[0])?, finite_f32(point[1])?, finite_f32(point[2])?]);
        Ok(())
    };
    match buffers {
        RenderBuffers::Curve { points, .. } => for pair in points.windows(2) { push(pair[0])?; push(pair[1])?; },
        RenderBuffers::Mesh { vertices, edges, triangles } => {
            let triangle_edges = triangles.iter().flat_map(|(triangle, _)|
                [[triangle[0], triangle[1]], [triangle[1], triangle[2]], [triangle[2], triangle[0]]]);
            for [a, b] in edges.iter().copied().chain(triangle_edges.filter(|_| edges.is_empty())) {
                push(*vertices.get(a as usize).ok_or(Error::Invalid("GPU object preview edge"))?)?;
                push(*vertices.get(b as usize).ok_or(Error::Invalid("GPU object preview edge"))?)?;
            }
        }
        RenderBuffers::Points { .. } => unreachable!("checked above"),
    }
    Ok(result)
}

/// Return the current key without allocating the wire snapshot.
pub fn object_curve_wire_key(controller: &Controller) -> Result<Option<ObjectCurveWireKey>> {
    let Some(session) = controller.gem_placement_session() else { return Ok(None) };
    if session.tool != GemPlacementTool::OnCurve || session.curve_row.object_sources.is_empty() { return Ok(None); }
    if !session.curve_preview_is_current(controller) { return Err(Error::Stale("object curve preview")); }
    let scene = controller.scene().ok_or(Error::Missing("object curve preview scene"))?;
    Ok(Some(ObjectCurveWireKey { authority: controller.coordinator().authority(), document: controller.document().id,
        epoch: controller.coordinator().epoch(), scene: scene.publication_id(), preview: session.preview_id,
        revision: session.preview_revision }))
}

/// Capture the current Object-on-Curve preview without projecting or copying
/// source geometry per station. The snapshot retains its CPU reservation; a
/// caller must separately admit GPU storage and recheck the key on publication.
pub fn object_curve_wire_snapshot(controller: &Controller) -> Result<Option<ObjectCurveWireSnapshot>> {
    let Some(key) = object_curve_wire_key(controller)? else { return Ok(None) };
    let session = controller.gem_placement_session().ok_or(Error::Stale("object curve preview"))?;
    let scene = controller.scene().ok_or(Error::Missing("object curve preview scene"))?;
    let limits = controller.coordinator().limits();
    let held = controller.scene_cache_usage()?;
    let physical = lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
    let scratch_bytes = (scene.objects.len() as u64).checked_mul(160).and_then(|v| v.checked_add(256))
        .ok_or(Error::Overflow("GPU preview planning"))?;
    let _planning = controller.coordinator().reserve_external_memory_with_held(
        lamynus_core::budget::memory::MemoryClass::CpuCache, scratch_bytes, physical, held)?;
    let mut plan = Vec::<(&RenderBuffers, usize)>::new();
    let mut seen = std::collections::BTreeMap::<usize, usize>::new();
    let mut bytes = 0u64;
    let mut vertices = 0u64;
    let mut instances = 0u64;
    for object in scene.objects.iter().filter(|object| session.curve_row.object_sources.contains(&object.root)) {
        let id = object.buffers.as_ref() as *const RenderBuffers as usize;
        let index = if let Some(index) = seen.get(&id) { *index } else {
            let count = vertex_count(object.buffers.as_ref())? as u64;
            vertices = vertices.checked_add(count).ok_or(Error::Overflow("GPU preview vertices"))?;
            bytes = bytes.checked_add(count.checked_mul(12).ok_or(Error::Overflow("GPU preview bytes"))?)
                .ok_or(Error::Overflow("GPU preview bytes"))?;
            if vertices > limits.max_points || bytes > limits.max_bytes { return Err(Error::Budget("GPU object preview")); }
            let index = plan.len();
            plan.try_reserve(1).map_err(|_| Error::Budget("GPU preview planning"))?;
            plan.push((object.buffers.as_ref(), 0));
            seen.insert(id, index);
            index
        };
        plan[index].1 = plan[index].1.checked_add(1).ok_or(Error::Overflow("GPU preview sources"))?;
    }
    if plan.is_empty() { return Err(Error::Missing("GPU object preview geometry")); }
    let station_count = session.preview_stations().count();
    for (_, occurrences) in &plan {
        let count = station_count.checked_mul(*occurrences).ok_or(Error::Overflow("GPU preview instances"))?;
        instances = instances.checked_add(count as u64).ok_or(Error::Overflow("GPU preview instances"))?;
        bytes = bytes.checked_add((count as u64).checked_mul(64).ok_or(Error::Overflow("GPU preview bytes"))?)
            .ok_or(Error::Overflow("GPU preview bytes"))?;
    }
    if instances > limits.max_outputs || bytes > limits.max_bytes { return Err(Error::Budget("GPU object preview")); }
    let reserve_bytes = bytes.checked_mul(2).and_then(|v| v.checked_add((plan.len() as u64).checked_mul(128)?))
        .and_then(|v| v.checked_add(256)).ok_or(Error::Overflow("GPU preview allocation"))?;
    let mut reservation = controller.coordinator().reserve_external_memory_with_held(
        lamynus_core::budget::memory::MemoryClass::CpuCache, reserve_bytes, physical, held)?;
    let mut groups = Vec::<ObjectCurveWireGroup>::new();
    groups.try_reserve_exact(plan.len()).map_err(|_| Error::Budget("GPU preview groups"))?;
    for (buffers, occurrences) in &plan {
        let points = lines(buffers, limits)?;
        let count = station_count.checked_mul(*occurrences).ok_or(Error::Overflow("GPU preview instances"))?;
        let mut models = Vec::new();
        models.try_reserve_exact(count).map_err(|_| Error::Budget("GPU preview instances"))?;
        groups.push(ObjectCurveWireGroup { points, models });
    }
    for object in scene.objects.iter().filter(|object| session.curve_row.object_sources.contains(&object.root)) {
        let id = object.buffers.as_ref() as *const RenderBuffers as usize;
        let index = *seen.get(&id).ok_or(Error::Stale("GPU preview planning"))?;
        for station in session.preview_stations() {
            groups[index].models.push(model(object_pattern_occurrence(station, session.curve_row.object_width, object.transform)?)?);
        }
    }
    let allocated = groups.iter().try_fold((groups.capacity() as u64).saturating_mul(std::mem::size_of::<ObjectCurveWireGroup>() as u64), |total, group| {
        total.checked_add((group.points.capacity() as u64).checked_mul(12)?)?
            .checked_add((group.models.capacity() as u64).checked_mul(64)?)
    }).ok_or(Error::Overflow("GPU preview allocation"))?;
    reservation.set_allocated_bytes(allocated)?;
    Ok(Some(ObjectCurveWireSnapshot { key, groups, gpu_bytes: bytes, _reservation: reservation }))
}
