// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_mask::{self, Filter, SLOT};

pub(super) fn display_patch(stroke: &Stroke, hidden: bool) -> Vec<(u32, [f32; 6])> {
    let mut patch = stroke.display_patch();
    if !hidden && let Some(mask) = stroke.mask() {
        for (i, vertex) in &mut patch {
            let [x, y, z] = lamynus_render::scene::sculpt_mask_normal(
                [vertex[3], vertex[4], vertex[5]],
                mask[*i as usize],
            );
            vertex[3..].copy_from_slice(&[x, y, z]);
        }
    }
    if stroke.face_ids().is_some() {
        let mut corners = Vec::new();
        for (i, p) in patch {
            for (index, id) in stroke.display_corners(i) {
                let mut v = p;
                v[3..].copy_from_slice(&lamynus_render::scene::face_set_normal([p[3], p[4], p[5]], id));
                corners.push((index, v));
            }
        }
        corners.sort_unstable_by_key(|c| c.0);
        return corners;
    }
    patch
}

impl Controller {
    pub(super) fn read_mask(
        &self,
        source: SourceStamp,
        mesh: &Mesh,
    ) -> Result<Option<Arc<Vec<u8>>>> {
        self.document()
            .resolve(&source)?
            .extension(SLOT)
            .map(|ext| sculpt_mask::decode(mesh, ext).map(Arc::new))
            .transpose()
    }

    pub(crate) fn sculpt_mask_visible(&self) -> bool {
        !self.sculpt_hide_mask
    }
    pub(crate) fn sculpt_has_mask(&self) -> bool {
        self.sculpt_work.as_ref().is_some_and(|w| w.mask.is_some())
    }

    pub(crate) fn show_sculpt_mask(&mut self, visible: bool) {
        if visible == self.sculpt_mask_visible() {
            return;
        }
        self.sculpt_hide_mask = !visible;
        if let Some(p) = self.sculpt_work.as_mut().and_then(|w| w.display.as_mut()) {
            p.id = uuid::Uuid::new_v4();
        }
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }
    pub(crate) fn sculpt_display_mask(&self, source: SourceStamp) -> Option<Arc<Vec<u8>>> {
        if self.sculpt_hide_mask {
            return None;
        }
        self.sculpt_work
            .as_ref()
            .filter(|w| w.source == source)?
            .mask
            .clone()
    }

    pub(super) fn stage_mask(
        &self,
        source: SourceStamp,
        values: &[u8],
        edits: &mut Vec<Mutation>,
    ) -> Result<()> {
        self.sculpt_object(&source)?;
        let e = self.document().resolve(&source)?;
        let Geometry::Mesh(mesh) = &e.geometry else {
            return Err(Error::Invalid("mask mesh"));
        };
        if e.extension(lamynus_core::sculpt_levels::DYNAMIC_SLOT).is_some()
            || values.len() != mesh.vertices.len()
        {
            return Err(Error::Invalid("Mask requires the highest fixed mesh level"));
        }
        // Filters and boundary masks must obey the same pins as the brush.
        let hidden = self.hidden_sculpt_faces(source)?;
        let mut visible_values;
        let values = if hidden.is_empty() {
            values
        } else {
            let previous = self.read_mask(source, mesh)?;
            visible_values = values.to_vec();
            for (f, hide) in mesh.faces.iter().zip(hidden) {
                if hide {
                    for &v in f {
                        visible_values[v as usize] = previous.as_ref().map_or(0, |m| m[v as usize]);
                    }
                }
            }
            &visible_values
        };
        let mut extensions = e.extensions.clone();
        if values.iter().all(|v| *v == 0) {
            extensions.remove(SLOT);
        } else {
            extensions.insert(SLOT.into(), sculpt_mask::encode(mesh, values)?);
        }
        if extensions != e.extensions {
            edits.push(Mutation::Extensions { source, extensions });
        }
        Ok(())
    }

    pub(super) fn publish_masks(
        &mut self,
        label: &'static str,
        edits: Vec<Mutation>,
    ) -> Result<bool> {
        if edits.is_empty() {
            return Ok(false);
        }
        self.commit_utility_mutations(label, edits)?;
        // The working display belongs to the pre-edit source stamp. Refresh it
        // on the next frame, including after Undo, Redo or switching mesh.
        self.clear_sculpt_preview();
        self.preview_revision = self.preview_revision.wrapping_add(1);
        Ok(true)
    }

    pub(super) fn finish_mask(&mut self, active: Active) -> Result<bool> {
        let mut edits = Vec::new();
        for (source, stroke) in std::iter::once((active.source, &active.stroke))
            .chain(active.companions.iter().map(|m| (m.source, &m.stroke)))
        {
            if let Some(values) = stroke.mask() {
                self.stage_mask(source, values, &mut edits)?;
            }
        }
        self.publish_masks(active.label, edits)
    }

    pub(crate) fn filter_sculpt_mask(
        &mut self,
        filter: Filter,
        group: Option<&[ObjectId]>,
    ) -> Result<bool> {
        if self.is_running()
            || self.sculpt_finishing()
            || self.sculpt_preview.is_some()
            || self.sculpt_density_info().is_some_and(|s| s.6)
        {
            return Err(Error::Busy);
        }
        let ids = match group {
            Some(ids) => ids.to_vec(),
            None => {
                let w = self
                    .sculpt_work
                    .as_ref()
                    .ok_or(Error::Missing("Select a mesh first"))?;
                self.sculpt_object(&w.source)?;
                if w.index != w.levels.lower.len() {
                    return Err(Error::Invalid("Mask requires the highest mesh level"));
                }
                vec![w.source.object]
            }
        };
        // A preselected group can be filtered before the first pointer hit.
        // Give the viewport a working surface so all mask overlays can appear.
        if group.is_some()
            && self.sculpt_work.is_none()
            && let Some(&id) = ids.first()
        {
            self.prepare_sculpt(self.document().stamp(id)?, None)?;
        }
        let mut edits = Vec::new();
        let mut owners = Vec::new();
        for id in ids {
            let source = self.document().stamp(id)?;
            let e = self.document().resolve(&source)?;
            let Geometry::Mesh(mesh) = &e.geometry else {
                return Err(Error::Invalid("mask requires a mesh"));
            };
            let bytes = mesh
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(6);
            owners.push(
                self.sculpt_memory(
                    bytes
                        .saturating_add(mesh.vertices.len() as u64 * 48)
                        .max(1024),
                )?,
            );
            let mut values = match e.extension(SLOT) {
                Some(ext) => sculpt_mask::decode(mesh, ext)?,
                None => vec![0; mesh.vertices.len()],
            };
            filter.apply(mesh, &mut values)?;
            self.stage_mask(source, &values, &mut edits)?;
        }
        self.publish_masks(filter.label(), edits)
    }
}
