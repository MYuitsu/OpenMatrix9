// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::{
    budget::memory::MemoryClass,
    geometry::Mesh,
    identity::{ObjectId, SourceStamp},
    transaction::ExternalMemoryReservation,
};
use lamynus_scene::{
    camera::{Camera, Viewport},
    scene::{SceneBuffers, SceneObject},
    sculpt::{Brush, GroupMapping, MeshFrame, Prepared, Stroke},
};

mod density;
mod dynamic_worker;
mod grid;
mod group;
mod mask;
mod face_sets;
mod face_set_audit;
mod visibility;
pub(crate) use density::DensityAction;
pub(super) use density::Working;
pub(crate) use dynamic_worker::Sample;
pub(crate) use grid::GridCheck;
use group::{Companion, GroupPreview};
pub(crate) struct Active {
    pub region: Option<lamynus_scene::sculpt::MaskRegion>,
    pub stroke: Stroke,
    pub source: SourceStamp,
    pub label: &'static str,
    epoch: u64,
    preview_bytes: u64,
    dynamic: Option<dynamic_worker::Worker>,
    companions: Vec<Companion>,
    free: bool,
    _memory: Arc<ExternalMemoryReservation>,
}
pub(crate) enum Target {
    Mesh(Active),
    Cad(SourceStamp),
}
pub(super) struct Preview {
    paint_sets: bool,
    source: SourceStamp,
    buffers: SceneBuffers,
    id: uuid::Uuid,
    topology_revision: u64,
    patch: Vec<(u32, [f32; 6])>,
    group: GroupPreview,
}

impl Controller {
    pub(crate) fn sculpt_placement(&self) -> Option<lamynus_core::geometry::Transform> {
        self.sculpt_object(&self.sculpt_work.as_ref()?.source)
            .ok()
            .map(|o| o.transform)
    }
    fn sculpt_memory(&self, bytes: u64) -> Result<ExternalMemoryReservation> {
        let physical =
            lamynus_native_owner::physical_memory().map(|m| (m.total_bytes, m.available_bytes));
        let mut owner = self.coordinator.reserve_external_memory_with_held(
            MemoryClass::CpuCache,
            bytes.max(1),
            physical,
            self.scene_cache_usage()?,
        )?;
        owner.set_allocated_bytes(bytes)?;
        Ok(owner)
    }

    fn sculpt_object(&self, stamp: &SourceStamp) -> Result<&SceneObject> {
        self.document().resolve(stamp)?;
        self.scene()
            .and_then(|s| {
                s.objects.iter().find(|o| {
                    o.root == stamp.object
                        && o.root == o.leaf
                        && o.source == *stamp
                        && o.editable
                        && o.visible
                        && o.selectable
                })
            })
            .ok_or(Error::Invalid(
                "Sculpt requires a visible, unlocked mesh or CAD surface",
            ))
    }

    /// Only replace the current working level after a valid, explicit pick.
    /// Selecting a mesh must not run a brush or start a Dyntopo worker.
    pub(crate) fn pick_sculpt_mesh(
        &mut self,
        camera: &Camera,
        viewport: Viewport,
        pos: [f64; 2],
    ) -> Result<()> {
        let source = self
            .scene()
            .ok_or(Error::Missing("sculpt scene"))?
            .pick_sculpt_face(pos, camera, viewport)?
            .ok_or(Error::Missing("surface under brush"))?
            .source;
        self.sculpt_object(&source)?;
        self.prepare_sculpt(source, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sculpt_start(
        &mut self,
        camera: &Camera,
        viewport: Viewport,
        pos: [f64; 2],
        label: &'static str,
        brush: Brush,
        radius: f64,
        strength: f64,
        mirror_axes: [bool; 3],
        group: Option<(GroupMapping, &[ObjectId])>,
    ) -> Result<Target> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let scene = self.scene().ok_or(Error::Missing("sculpt scene"))?;
        let source = if let Some(w) = self
            .sculpt_work
            .as_ref()
            .filter(|w| group.is_none() && self.sculpt_object(&w.source).is_ok())
        {
            w.source
        } else {
            let hit = scene
                .pick_sculpt_face(pos, camera, viewport)?
                .ok_or(Error::Missing("surface under brush"))?;
            hit.source
        };
        self.sculpt_object(&source)?;
        if let Some((_, ids)) = group {
            if !ids.contains(&source.object) {
                return Err(Error::Invalid("Start on a mesh in the locked group"));
            }
            if self
                .sculpt_work
                .as_ref()
                .is_some_and(|w| w.index != w.levels.lower.len())
            {
                return Err(Error::Invalid(
                    "Return to the highest level before group sculpting",
                ));
            }
        }
        let entity = self.document().resolve(&source)?;
        match &entity.geometry {
            Geometry::Mesh(_) => {}
            Geometry::Brep(_) | Geometry::NativeBrep(_) | Geometry::Surface(_) => {
                return Ok(Target::Cad(source));
            }
            _ => return Err(Error::Invalid("Sculpt requires a polygon mesh")),
        };
        self.prepare_sculpt(source, None)?;
        let w = self.sculpt_work.as_ref().unwrap();
        if (brush.paints_mask() || brush == Brush::FaceSetPaint)
            && (w.index != w.levels.lower.len()
                || self
                    .sculpt_density_info()
                    .is_none_or(|info| info.4 || info.6))
        {
            return Err(Error::Invalid("Mask and Face Sets require the highest fixed mesh level"));
        }
        let bytes = w.vertices as u64 * 320 + w.triangles as u64 * if brush==Brush::FaceSetPaint { 480 } else {24};
        let memory = Arc::new(self.sculpt_memory(if w.dynamic_edge.is_some() {
            bytes.saturating_mul(3)
        } else {
            bytes
        })?);
        let stroke = Stroke::from_prepared(
            w.prepared.clone(),
            camera.clone(),
            viewport,
            brush,
            radius,
            strength,
            pos,
        )?
        .with_mirror_axes(mirror_axes)?;
        let stroke = stroke.with_mask(w.mask.clone())?;
        let companions = if let Some((mode, ids)) = group {
            self.group_strokes(
                source,
                ids,
                mode,
                camera,
                viewport,
                brush,
                radius,
                strength,
                pos,
                mirror_axes,
            )?
        } else {
            Vec::new()
        };
        let dynamic = if let Some(size) = w.dynamic_edge {
            // The published scene already retains this immutable document.
            // Clone the mesh's face buffers on the worker, after the first preview can paint.
            let document = self
                .scene()
                .ok_or(Error::Missing("sculpt scene"))?
                .document
                .clone();
            let limits = *self.coordinator.limits();
            Some(dynamic_worker::Worker::start(
                stroke.fixed_topology_preview(),
                memory.clone(),
                move |exact| {
                    let Geometry::Mesh(mesh) = &document.resolve(&source)?.geometry else {
                        return Err(Error::Invalid("dynamic mesh"));
                    };
                    exact.enable_dynamic(mesh, size, limits)
                },
            )?)
        } else {
            None
        };
        Ok(Target::Mesh(Active {
            region: None,
            stroke,
            source,
            label,
            epoch: self.coordinator.epoch(),
            preview_bytes: 512 + w.vertices as u64 * 24 + w.triangles as u64 * 16,
            _memory: memory,
            dynamic,
            companions,
            free: matches!(group, Some((GroupMapping::Free, _))),
        }))
    }

    pub(crate) fn sculpt_publish(&mut self, active: &Active) -> Result<()> {
        self.check_sculpt_active(active)?;
        let revision = active.stroke.topology_revision();
        if let Some(preview) = self.sculpt_preview.as_mut()
            && preview.source == active.source
            && preview.topology_revision == revision
        {
            preview.patch = mask::display_patch(&active.stroke, self.sculpt_hide_mask);
            for m in &active.companions {
                let member = preview
                    .group
                    .get_mut(&m.source.object)
                    .ok_or(Error::Stale("group preview"))?;
                member.patch = mask::display_patch(&m.stroke, self.sculpt_hide_mask);
            }
            self.preview_revision = self.preview_revision.wrapping_add(1);
            return Ok(());
        }
        if revision == 0
            && let Some(base) = self
                .sculpt_work
                .as_ref()
                .filter(|w| w.source == active.source)
                .and_then(|w| w.display.as_ref())
        {
            self.sculpt_preview = Some(Preview {
                paint_sets: active.stroke.paints_sets(),
                source: active.source,
                buffers: base.buffers.clone(),
                id: if active.companions.is_empty() && !active.stroke.paints_sets() {
                    base.id
                } else {
                    uuid::Uuid::new_v4()
                },
                topology_revision: 0,
                patch: mask::display_patch(&active.stroke, self.sculpt_hide_mask),
                group: active.group_preview(self.sculpt_hide_mask),
            });
            self.preview_revision = self.preview_revision.wrapping_add(1);
            return Ok(());
        }
        let owner = self.sculpt_memory(active.preview_bytes.max(
            512 + active.stroke.vertex_count() as u64 * 24
                + active.stroke.triangle_count() as u64 * 16,
        ))?;
        self.sculpt_preview = Some(Preview {
            source: active.source,
            buffers: SceneBuffers::transient(active.stroke.preview(), Arc::new(owner)),
            id: self
                .sculpt_work
                .as_ref()
                .and_then(|w| w.display.as_ref())
                .map_or_else(uuid::Uuid::new_v4, |p| p.id),
            topology_revision: revision,
            paint_sets: false,
            patch: Vec::new(),
            group: active.group_preview(self.sculpt_hide_mask),
        });
        self.preview_revision = self.preview_revision.wrapping_add(1);
        Ok(())
    }
    fn check_sculpt_active(&self, active: &Active) -> Result<()> {
        if self.coordinator.epoch() != active.epoch || self.is_running() {
            return Err(Error::Stale("sculpt stroke"));
        }
        self.sculpt_object(&active.source)?;
        for m in &active.companions {
            self.sculpt_object(&m.source)?;
        }
        Ok(())
    }
    pub(crate) fn sculpt_buffers(&self) -> Option<(&SceneBuffers, &[SourceStamp], uuid::Uuid)> {
        let p = self
            .sculpt_preview
            .as_ref()
            .or_else(|| self.idle_sculpt_preview())?;
        self.sculpt_object(&p.source).ok()?;
        Some((&p.buffers, std::slice::from_ref(&p.source), p.id))
    }
    pub(crate) fn sculpt_patch(
        &self,
        snapshot: Option<uuid::Uuid>,
    ) -> Option<(ObjectId, &[(u32, [f32; 6])])> {
        let p = self.sculpt_preview.as_ref()?;
        (Some(p.id) == snapshot && (!p.patch.is_empty() || !p.group.is_empty()))
            .then_some((p.source.object, &p.patch))
    }
    pub(crate) fn sculpt_replacement(
        &self,
        snapshot: Option<uuid::Uuid>,
    ) -> Option<(ObjectId, u64, &SceneBuffers)> {
        let p = self.sculpt_preview.as_ref()?;
        (snapshot == Some(p.id) && p.topology_revision > 0).then_some((
            p.source.object,
            p.topology_revision,
            &p.buffers,
        ))
    }
    pub(crate) fn clear_sculpt_preview(&mut self) {
        if let Some(preview) = self.sculpt_preview.take() {
            if let Some(base) = self.sculpt_work.as_mut().and_then(|w| w.display.as_mut())
                && base.id == preview.id
            {
                // GPU vertices may already include the last submitted patch.
                base.id = uuid::Uuid::new_v4();
            }
            self.preview_revision = self.preview_revision.wrapping_add(1);
        }
    }
    pub(crate) fn release_sculpt(&mut self, mut active: Active) -> Result<Option<bool>> {
        if let Some(worker) = active.dynamic.as_mut() {
            worker.release()?;
            self.sculpt_publish(&active)?;
            self.sculpt_pending = Some(active);
            return Ok(None);
        }
        self.sculpt_finish(active, None).map(Some)
    }
    pub(crate) fn sculpt_finishing(&self) -> bool {
        self.sculpt_pending.is_some()
    }
    pub(crate) fn cancel_sculpt_finish(&mut self) -> bool {
        let canceled = self.sculpt_pending.take().is_some();
        if canceled {
            self.clear_sculpt_preview();
        }
        canceled
    }
    pub(crate) fn poll_sculpt_finish(&mut self) -> Result<Option<bool>> {
        let Some(mut active) = self.sculpt_pending.take() else {
            return Ok(None);
        };
        match active
            .dynamic
            .as_ref()
            .expect("pending Dyntopo stroke")
            .try_result()
        {
            Ok(Some((exact, mesh))) => {
                active.dynamic = None;
                active.stroke = exact;
                let Some(mesh) = mesh else {
                    self.clear_sculpt_preview();
                    self.check_sculpt_active(&active)?;
                    return Ok(Some(false));
                };
                self.sculpt_finish(active, Some(mesh)).map(Some)
            }
            Ok(None) => {
                if let Err(e) = self.check_sculpt_active(&active) {
                    self.clear_sculpt_preview();
                    return Err(e);
                }
                self.sculpt_pending = Some(active);
                Ok(None)
            }
            Err(e) => {
                self.clear_sculpt_preview();
                Err(e)
            }
        }
    }
    fn sculpt_finish(&mut self, active: Active, worker_mesh: Option<Mesh>) -> Result<bool> {
        self.clear_sculpt_preview();
        self.check_sculpt_active(&active)?;
        if active.stroke.paints_sets() { return self.finish_sets(active); }
        if active.stroke.paints_mask() {
            return self.finish_mask(active);
        }
        if !active.companions.is_empty() {
            return self.finish_group(active);
        }
        let Geometry::Mesh(mesh) = &self.document().resolve(&active.source)?.geometry else {
            return Err(Error::Stale("sculpt mesh"));
        };
        let w = self
            .sculpt_work
            .as_ref()
            .filter(|w| w.source == active.source)
            .ok_or(Error::Stale("sculpt working level"))?;
        let index = w.index;
        let edited = match worker_mesh {
            Some(edited) => edited,
            None => match active.stroke.edited(w.levels.mesh(mesh, index)?)? {
                Some(edited) => edited,
                None => return Ok(false),
            },
        };
        let mut levels = (*w.levels).clone();
        let high = levels.propagate(mesh, index, edited, self.coordinator.limits())?;
        let (source, label) = (active.source, active.label);
        let topology_changed = active.stroke.topology_revision() != 0;
        let new_owner = if topology_changed {
            // A Dyntopo copy has no stored lower levels. Resize the working-set
            // reservation before committing the new topology to the document.
            let bytes = high
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(10);
            Some(Arc::new(self.sculpt_memory(bytes.max(1024))?))
        } else {
            None
        };
        let vertices = active.stroke.vertex_count();
        let triangles = active.stroke.triangle_count();
        self.commit_sculpt_data(source, label, high, &levels)?;
        if !topology_changed {
            // A refused compression leaves the admitted snapshot in history.
            let _ = self.coordinator.compact_sculpt_undo(source);
        }
        // The worker already owns the exact triangle fans and bounds of the
        // committed surface. Reuse them for the next hit test after pointer-up.
        self.retain_sculpt_surface(
            source,
            levels,
            active.stroke.into_prepared(),
            vertices,
            triangles,
            new_owner,
        )?;
        Ok(true)
    }

    pub(crate) fn sculpt_mesh_copy(&mut self, source: SourceStamp) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let obj = self.sculpt_object(&source)?;
        let entity = self.document().resolve(&source)?;
        if !matches!(
            entity.geometry,
            Geometry::Brep(_) | Geometry::NativeBrep(_) | Geometry::Surface(_)
        ) {
            return Err(Error::Invalid("CAD surface"));
        }
        // Preserve a regular parameter grid on open NURBS surfaces. Subdividing
        // the display triangles independently would lose the two grid directions.
        if let Geometry::Surface(surface) = &entity.geometry
            && !surface.periodic.contains(&true)
        {
            let _memory = self.sculpt_memory(129 * 129 * 512)?;
            if let Some(mesh) = grid::sample_surface(surface, self.coordinator.limits())? {
                return self.insert_sculpt_copy(source, mesh);
            }
        }
        let RenderBuffers::Mesh {
            vertices,
            triangles,
            ..
        } = obj.buffers.as_ref()
        else {
            return Err(Error::Missing("surface tessellation"));
        };
        if triangles.is_empty() {
            return Err(Error::Missing("surface triangles"));
        }
        let _memory = self.sculpt_memory(
            512 + vertices.len() as u64 * 144 + triangles.len().max(2048) as u64 * 144,
        )?;
        let mut points = Vec::new();
        let mut weld = std::collections::BTreeMap::new();
        let indices = vertices
            .iter()
            .map(|&p| {
                *weld
                    .entry(p.map(|v| if v == 0. { 0 } else { v.to_bits() }))
                    .or_insert_with(|| {
                        let id = points.len() as u32;
                        points.push(p);
                        id
                    })
            })
            .collect::<Vec<_>>();
        let faces = triangles
            .iter()
            .filter_map(|(ids, _)| {
                let [a, b, c] = ids.map(|i| indices[i as usize]);
                (a != b && b != c && a != c).then_some([a, b, c])
            })
            .collect::<Vec<_>>();
        if faces.is_empty() {
            return Err(Error::Invalid("degenerate surface mesh"));
        }
        let mut faces = faces;
        // Coarse CAD displays (e.g. a flat face made of two triangles) need
        // interior samples so a brush in the middle can move real vertices.
        while faces.len() < 512 {
            let mut midpoints = std::collections::BTreeMap::new();
            let mut midpoint = |a: u32, b: u32| {
                *midpoints.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let id = points.len() as u32;
                    points.push(std::array::from_fn(|axis| {
                        0.5 * points[a as usize][axis] + 0.5 * points[b as usize][axis]
                    }));
                    id
                })
            };
            faces = faces
                .iter()
                .flat_map(|&[a, b, c]| {
                    let (ab, bc, ca) = (midpoint(a, b), midpoint(b, c), midpoint(c, a));
                    [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
                })
                .collect();
        }
        let faces = faces.into_iter().map(|f| f.to_vec()).collect();
        let mesh = Mesh {
            vertices: points,
            faces,
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        };
        self.insert_sculpt_copy(source, mesh)
    }

    fn insert_sculpt_copy(&mut self, source: SourceStamp, mesh: Mesh) -> Result<()> {
        let entity = self.document().resolve(&source)?;
        let mut copy = Entity::new(
            format!("{} · Sculpt", entity.label),
            Geometry::Mesh(mesh),
            entity.attributes.layer,
        );
        copy.placement = entity.placement;
        copy.attributes = entity.attributes.clone();
        let mut hidden = entity.attributes.clone();
        hidden.hidden = true;
        self.commit_utility_mutations(
            "Create sculpt mesh copy",
            vec![
                Mutation::Insert {
                    document: self.document().id,
                    entity: copy,
                },
                Mutation::Attributes {
                    source,
                    attributes: hidden,
                },
            ],
        )
    }
}
