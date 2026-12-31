// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_face_sets::{self as sets, SLOT};
use lamynus_core::{
    identity::MaterialId,
    sculpt_face_sets::{
        SplitBy,
        edges::{self, Kind, Marks},
        materials,
    },
};
use lamynus_scene::sculpt::FaceMode;

pub(crate) struct CreatedSet {
    pub id: u32,
    pub regions: usize,
    pub faces: usize,
    pub meshes: usize,
    pub skipped: usize,
}

impl Controller {
    pub(crate) fn sculpt_has_sets(&self) -> bool {
        self.sculpt_work.as_ref().is_some_and(|w| w.sets.is_some())
    }
    pub(crate) fn face_sets_visible(&self) -> bool {
        !self.sculpt_hide_sets
    }
    pub(crate) fn show_face_sets(&mut self, show: bool) {
        if self.face_sets_visible() == show {
            return;
        }
        self.sculpt_hide_sets = !show;
        if let Some(display) = self.sculpt_work.as_mut().and_then(|w| w.display.as_mut()) {
            display.id = uuid::Uuid::new_v4();
        }
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }
    pub(crate) fn previewing_face_sets(&self, source: SourceStamp) -> bool {
        self.sculpt_preview.as_ref().is_some_and(|p| {
            p.paint_sets && (p.source == source || p.group.contains_key(&source.object))
        })
    }
    pub(crate) fn display_sets(&self, source: SourceStamp) -> Result<Option<Arc<Vec<u32>>>> {
        if !self.face_sets_visible() || self.sculpt_buffers().is_none() {
            return Ok(None);
        }
        let e = self.document().resolve(&source)?;
        let Geometry::Mesh(mesh) = &e.geometry else {
            return Ok(None);
        };
        let current = self.sculpt_work.as_ref().filter(|w| w.source == source);
        let ids = if let Some(w) = current {
            w.sets.clone()
        } else {
            e.extension(SLOT)
                .map(|ext| sets::decode(mesh, ext).map(Arc::new))
                .transpose()?
        };
        if ids.is_none() && self.previewing_face_sets(source) {
            return Ok(Some(Arc::new(vec![0; mesh.faces.len()])));
        }
        Ok(ids)
    }
    // Pick an unused ID once per gesture across the entire compatible group.
    pub(crate) fn prepare_face_stroke(&self, a: &mut Active, mode: FaceMode) -> Result<()> {
        let painting = a.stroke.paints_sets();
        if !self.face_sets_visible() && !painting {
            return Ok(());
        }
        let mut all = Vec::new();
        let mut highest = 0;
        for (source, stroke) in std::iter::once((a.source, &mut a.stroke))
            .chain(a.companions.iter_mut().map(|m| (m.source, &mut m.stroke)))
        {
            let e = self.document().resolve(&source)?;
            if !painting && e.extension(SLOT).is_none() {
                continue;
            }
            let Geometry::Mesh(mesh) = &e.geometry else {
                return Err(Error::Invalid("Face Set mesh"));
            };
            let ids = if let Some(w) = self.sculpt_work.as_ref().filter(|w| w.source == source) {
                w.sets.clone()
            } else {
                e.extension(SLOT)
                    .map(|ext| sets::decode(mesh, ext).map(Arc::new))
                    .transpose()?
            };
            if let Some(values) = &ids
                && painting
                && mode == FaceMode::New
            {
                highest = highest.max(values.iter().copied().max().unwrap_or(0));
            }
            all.push((mesh, ids, stroke));
        }
        let next = highest
            .checked_add(1)
            .ok_or(Error::Overflow("face set ID"))?;
        for (mesh, ids, stroke) in all {
            stroke.set_face_ids(mesh, ids, mode, next)?;
        }
        Ok(())
    }
    fn stage_sets(
        &self,
        source: SourceStamp,
        ids: Option<&[u32]>,
        edits: &mut Vec<Mutation>,
    ) -> Result<()> {
        self.sculpt_object(&source)?;
        let e = self.document().resolve(&source)?;
        let Geometry::Mesh(mesh) = &e.geometry else {
            return Err(Error::Invalid("Face Set mesh"));
        };
        let mut extensions = e.extensions.clone();
        let hidden = if let Some(ext) = e.extension(SLOT) {
            sets::decode_visibility(mesh, ext)?.hidden
        } else {
            Default::default()
        };
        if let Some(ids) = ids.filter(|v| !hidden.is_empty() || v.iter().any(|&x| x != 0)) {
            extensions.insert(SLOT.into(), sets::encode_visibility(mesh, ids, &hidden)?);
        } else {
            extensions.remove(SLOT);
        }
        if extensions != e.extensions {
            edits.push(Mutation::Extensions { source, extensions });
        }
        Ok(())
    }
    pub(super) fn finish_sets(&mut self, a: Active) -> Result<bool> {
        let mut edits = Vec::new();
        for (source, stroke) in std::iter::once((a.source, &a.stroke))
            .chain(a.companions.iter().map(|m| (m.source, &m.stroke)))
        {
            self.stage_sets(
                source,
                Some(stroke.face_ids().ok_or(Error::Missing("Face Set IDs"))?),
                &mut edits,
            )?;
        }
        self.publish_masks(a.label, edits)
    }

    fn set_targets(&mut self, group: Option<&[ObjectId]>) -> Result<Vec<ObjectId>> {
        if self.is_running()
            || self.sculpt_finishing()
            || self.sculpt_preview.is_some()
            || self.history_worker_pending()
            || self.sculpt_density_info().is_some_and(|s| s.6)
        {
            return Err(Error::Busy);
        }
        self.prepare_sculpt_candidate()?;
        if self
            .sculpt_work
            .as_ref()
            .is_some_and(|w| w.index != w.levels.lower.len())
        {
            return Err(Error::Invalid("Return to the highest mesh level first"));
        }
        Ok(match group {
            Some(ids) => ids.to_vec(),
            None => vec![
                self.sculpt_work
                    .as_ref()
                    .ok_or(Error::Missing("Pick a fixed mesh first"))?
                    .source
                    .object,
            ],
        })
    }

    /// Reserve labels on skipped meshes before assigning new IDs.
    pub(crate) fn create_face_set(
        &mut self,
        from: sets::CreateFrom,
        group: Option<&[ObjectId]>,
    ) -> Result<CreatedSet> {
        let mut targets = self.set_targets(group)?;
        let mut skipped = 0;
        let split = match from {
            sets::CreateFrom::Split(by) => Some(by),
            _ => None,
        };
        if split.is_some() {
            targets.sort_unstable();
        }
        let mut reserved = std::collections::BTreeSet::new();
        let mut highest = 0u32;
        let mut has_mask = false;
        let mut pending = Vec::new();
        let mut held = Vec::new();
        for target in targets {
            let stamp = self.document().stamp(target)?;
            let mesh = self.group_mesh(&stamp)?;
            let e = self.document().resolve(&stamp)?;
            if mesh.faces.iter().any(|face| !matches!(face.len(), 3 | 4)) {
                return Err(Error::Invalid("Face Sets require triangles or quads"));
            }
            let bytes = mesh
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(8);
            held.push(self.sculpt_memory(bytes.max(1024))?);
            let state = match e.extension(SLOT) {
                Some(ext) => sets::decode_visibility(mesh, ext)?,
                None => sets::FaceSets {
                    ids: vec![0; mesh.faces.len()],
                    ..Default::default()
                },
            };
            if split.is_some() {
                reserved.extend(state.hidden.iter().copied());
            } else {
                highest = highest.max(state.ids.iter().copied().max().unwrap_or(0));
            }
            let weights = match from {
                sets::CreateFrom::Mask { .. } => self.read_mask(stamp, mesh)?,
                _ => None,
            };
            has_mask |= weights.is_some();
            let selected = from.select(mesh, &state, weights.as_deref().map(Vec::as_slice))?;
            if !selected.is_empty() {
                let regions = if let Some(by) = split {
                    let Some(local) = self.split_regions(by, e, mesh, &state.ids, &selected)?
                    else {
                        reserved.extend(state.ids.iter().copied());
                        skipped += 1;
                        continue;
                    };
                    Some(local)
                } else {
                    None
                };
                pending.push((stamp, state.ids, selected, regions));
            }
        }
        let Some((first, ..)) = pending.first() else {
            return Err(Error::Invalid(match from {
                sets::CreateFrom::Mask { .. } if !has_mask => "Paint a mask first",
                sets::CreateFrom::Mask { .. } => "No visible faces meet the mask cutoff",
                sets::CreateFrom::Split(SplitBy::Existing) if skipped > 0 => {
                    "Paint or create a Face Set first"
                }
                sets::CreateFrom::Split(SplitBy::Uv) if skipped > 0 => {
                    "No UV coordinates on the target meshes"
                }
                sets::CreateFrom::Split(SplitBy::Material) if skipped > 0 => {
                    "No material. Assign face slots or a mesh material first"
                }
                sets::CreateFrom::Split(SplitBy::Marked { .. }) if skipped > 0 => {
                    "No marks of this type. Use Mark borders on visible Face Sets first."
                }
                _ => "No visible faces. Use Show all first",
            }));
        };
        if self.sculpt_work.is_none() {
            self.prepare_sculpt(*first, None)?;
        }
        // Single-set creation shares one fresh ID. Initialization assigns
        // stable, distinct IDs across meshes, skipping every hidden label.
        let mut next_id = || -> Result<u32> {
            loop {
                highest = highest
                    .checked_add(1)
                    .ok_or(Error::Overflow("face set ID"))?;
                if !reserved.contains(&highest) {
                    return Ok(highest);
                }
            }
        };
        let id = next_id()?;
        let mut edits = Vec::with_capacity(pending.len());
        let mut faces = 0;
        let mut regions = 0;
        let meshes = pending.len();
        for (stamp, mut labels, selected, local) in pending {
            faces += selected.len();
            if let Some(local) = local {
                let mut mapping = vec![0];
                for (i, region) in selected.into_iter().zip(local) {
                    if region as usize == mapping.len() {
                        mapping.push(if regions == 0 { id } else { next_id()? });
                        regions += 1;
                    }
                    labels[i] = mapping[region as usize];
                }
            } else {
                for i in selected {
                    labels[i] = id;
                }
                regions = 1;
            }
            self.stage_sets(stamp, Some(&labels), &mut edits)?;
        }
        let label = match from {
            sets::CreateFrom::Mask { .. } => "Face Set from Mask",
            sets::CreateFrom::Visible => "Face Set from Visible",
            sets::CreateFrom::Split(sets::SplitBy::Islands) => "Face Sets by islands",
            sets::CreateFrom::Split(sets::SplitBy::Angle { .. }) => "Face Sets by angle",
            sets::CreateFrom::Split(SplitBy::Existing) => "Face Sets by existing boundaries",
            sets::CreateFrom::Split(SplitBy::Uv) => "Face Sets by UV seams",
            sets::CreateFrom::Split(SplitBy::Material) => "Face Sets by material",
            sets::CreateFrom::Split(SplitBy::Marked { kind, .. }) => match kind {
                Kind::Sharp => "Face Sets by sharp edges",
                Kind::Crease => "Face Sets by crease",
                Kind::Bevel => "Face Sets by bevel weight",
            },
        };
        self.publish_masks(label, edits)?;
        Ok(CreatedSet {
            id,
            regions,
            faces,
            meshes,
            skipped,
        })
    }

    fn split_regions(
        &self,
        by: SplitBy,
        e: &Entity,
        mesh: &Mesh,
        labels: &[u32],
        selected: &[usize],
    ) -> Result<Option<Vec<u32>>> {
        let limits = self.coordinator.limits();
        let regions = match by {
            SplitBy::Marked { kind, .. } => {
                let Some(ext) = e.extension(edges::SLOT) else {
                    return Ok(None);
                };
                let marks = Marks::decode(mesh, ext)?;
                if !marks.has(kind) {
                    return Ok(None);
                }
                by.regions_with_marks(mesh, selected, &marks)?
            }
            SplitBy::Existing => {
                if e.extension(SLOT).is_none() {
                    return Ok(None);
                }
                by.regions_with_labels(mesh, e.placement, selected, labels)?
            }
            SplitBy::Uv => {
                let resolved;
                let source = if mesh.corner_uvs.is_empty() {
                    resolved = super::density::with_uv(e, mesh, limits)?;
                    if resolved.corner_uvs.is_empty() {
                        return Ok(None);
                    }
                    &resolved
                } else {
                    mesh
                };
                by.regions(source, e.placement, selected)?
            }
            SplitBy::Material => {
                let doc = self.document();
                let base = crate::session::metal::effective_render_material(doc, e, None, false)?;
                let overrides = e
                    .extension(materials::SLOT)
                    .map(|ext| materials::decode(mesh, ext))
                    .transpose()?;
                if base.is_none()
                    && overrides.is_none()
                    && !lamynus_core::rhino_semantics::mesh_uv_of(e, limits)?
                        .is_some_and(|u| !u.material.trim().is_empty())
                {
                    return Ok(None);
                }
                let mut ids = std::collections::BTreeMap::new();
                let mut keys = Vec::with_capacity(mesh.faces.len());
                for i in 0..mesh.faces.len() {
                    let material = overrides.as_ref().and_then(|slots| slots[i]).or(base);
                    if let Some(id) = material
                        && !doc.exchange.materials.contains_key(&id)
                    {
                        return Err(Error::Missing("Face material no longer exists"));
                    }
                    let key =
                        u32::try_from(ids.len()).map_err(|_| Error::Overflow("Face materials"))?;
                    keys.push(*ids.entry(material).or_insert(key));
                }
                by.regions_with_labels(mesh, e.placement, selected, &keys)?
            }
            _ => by.regions(mesh, e.placement, selected)?,
        };
        Ok(Some(regions))
    }

    pub(crate) fn sculpt_has_edge_marks(&self) -> bool {
        self.sculpt_work.as_ref().is_some_and(|w| {
            self.document()
                .entities
                .get(&w.source.object)
                .is_some_and(|e| e.extension(edges::SLOT).is_some())
        })
    }

    /// A weight marks visible borders. None removes just the chosen channel.
    pub(crate) fn edit_edge_marks(
        &mut self,
        kind: Kind,
        weight: Option<u8>,
        group: Option<&[ObjectId]>,
    ) -> Result<usize> {
        let targets = self.set_targets(group)?;
        let mut held = Vec::new();
        let mut edits = Vec::new();
        let mut changed = 0;
        for id in targets {
            let source = self.document().stamp(id)?;
            let mesh = self.group_mesh(&source)?;
            let e = self.document().resolve(&source)?;
            let bytes = mesh
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(10);
            held.push(self.sculpt_memory(bytes.max(1024))?);
            let mut marks = e
                .extension(edges::SLOT)
                .map(|ext| Marks::decode(mesh, ext))
                .transpose()?
                .unwrap_or_default();
            let count = if let Some(value) = weight {
                let Some(ext) = e.extension(SLOT) else {
                    continue;
                };
                let state = sets::decode_visibility(mesh, ext)?;
                marks.mark_borders(mesh, &state, kind, value)?
            } else {
                marks.clear(kind)
            };
            if count == 0 {
                continue;
            }
            changed += count;
            let mut extensions = e.extensions.clone();
            if marks.is_empty() {
                extensions.remove(edges::SLOT);
            } else {
                extensions.insert(edges::SLOT.into(), marks.encode(mesh)?);
            }
            edits.push(Mutation::Extensions { source, extensions });
        }
        self.publish_masks(
            if weight.is_some() {
                "Mark Face Set borders"
            } else {
                "Clear edge channel"
            },
            edits,
        )?;
        Ok(changed)
    }

    pub(crate) fn sculpt_has_face_materials(&self) -> bool {
        self.sculpt_work.as_ref().is_some_and(|w| {
            self.document()
                .entities
                .get(&w.source.object)
                .is_some_and(|e| e.extension(materials::SLOT).is_some())
        })
    }

    /// Author Sculpt-specific slots separately from the split command.
    /// Clearing the entire map is explicit and also recovers a stale topology.
    pub(crate) fn assign_face_material(
        &mut self,
        material: Option<MaterialId>,
        group: Option<&[ObjectId]>,
    ) -> Result<bool> {
        let targets = self.set_targets(group)?;
        if let Some(id) = material
            && !self.document().exchange.materials.contains_key(&id)
        {
            return Err(Error::Missing("Document material"));
        }
        let mut edits = Vec::new();
        let mut held = Vec::new();
        for target in targets {
            let source = self.document().stamp(target)?;
            let mesh = self.group_mesh(&source)?;
            let e = self.document().resolve(&source)?;
            let bytes = mesh
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(8);
            held.push(self.sculpt_memory(bytes.max(1024))?);
            let mut extensions = e.extensions.clone();
            if let Some(id) = material {
                let state = e
                    .extension(SLOT)
                    .map(|ext| sets::decode_visibility(mesh, ext))
                    .transpose()?;
                let mut values = match e.extension(materials::SLOT) {
                    Some(ext) => materials::decode(mesh, ext)?,
                    None => vec![None; mesh.faces.len()],
                };
                let mut changed = false;
                for (i, v) in values.iter_mut().enumerate() {
                    if state.as_ref().is_some_and(|s| s.hidden.contains(&s.ids[i])) {
                        continue;
                    }
                    changed |= *v != Some(id);
                    *v = Some(id);
                }
                if !changed {
                    continue;
                }
                extensions.insert(materials::SLOT.into(), materials::encode(mesh, &values)?);
            } else if extensions.remove(materials::SLOT).is_none() {
                continue;
            }
            edits.push(Mutation::Extensions { source, extensions });
        }
        self.publish_masks("Sculpt face material slots", edits)
    }

    pub(crate) fn face_set_action(
        &mut self,
        group: Option<&[ObjectId]>,
        boundary: bool,
    ) -> Result<bool> {
        if self.is_running()
            || self.sculpt_finishing()
            || self.sculpt_preview.is_some()
            || self.sculpt_density_info().is_some_and(|s| s.6)
        {
            return Err(Error::Busy);
        }
        let ids = match group {
            Some(g) => g.to_vec(),
            None => vec![
                self.sculpt_work
                    .as_ref()
                    .ok_or(Error::Missing("Pick a mesh"))?
                    .source
                    .object,
            ],
        };
        let mut edits = Vec::new();
        let mut held = Vec::new();
        for id in ids {
            let source = self.document().stamp(id)?;
            let e = self.document().resolve(&source)?;
            let Some(ext) = e.extension(SLOT) else {
                continue;
            };
            if boundary {
                let Geometry::Mesh(mesh) = &e.geometry else {
                    return Err(Error::Invalid("Face Set mesh"));
                };
                held.push(
                    self.sculpt_memory(
                        mesh.validate(self.coordinator.limits())?
                            .bytes
                            .saturating_mul(8),
                    )?,
                );
                let weights = sets::boundary_mask(mesh, &sets::decode(mesh, ext)?)?;
                self.stage_mask(source, &weights, &mut edits)?;
            } else {
                self.stage_sets(source, None, &mut edits)?;
            }
        }
        self.publish_masks(
            if boundary {
                "Mask Face Set Boundaries"
            } else {
                "Clear Face Sets"
            },
            edits,
        )
    }
}
