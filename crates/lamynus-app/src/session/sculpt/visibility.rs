// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_face_sets::{self as sets, SLOT, Visibility};

impl Controller {
    pub(crate) fn set_sculpt_view(&mut self, open: bool) {
        self.sculpt_view_id = open.then(uuid::Uuid::new_v4);
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }
    pub(crate) fn sculpt_view_id(&self) -> Option<uuid::Uuid> {
        self.sculpt_view_id
    }

    pub(crate) fn hidden_sculpt_faces(&self, source: SourceStamp) -> Result<Vec<bool>> {
        let e = self.document().resolve(&source)?;
        if let Geometry::Mesh(mesh) = &e.geometry
            && let Some(ext) = e.extension(SLOT)
        {
            return Ok(sets::decode_visibility(mesh, ext)?.hidden_faces());
        }
        Ok(Vec::new())
    }
    pub(crate) fn sculpt_set_rows(&self) -> &[(u32, usize, bool)] {
        self.sculpt_work
            .as_ref()
            .map_or(&[], |w| w.set_rows.as_slice())
    }

    pub(crate) fn pick_face_visibility(
        &mut self,
        camera: &Camera,
        viewport: Viewport,
        pos: [f64; 2],
        isolate: bool,
        group: Option<&[ObjectId]>,
    ) -> Result<bool> {
        if group.is_some() || self.sculpt_work.is_none() {
            let source = self
                .scene()
                .ok_or(Error::Missing("Sculpt scene"))?
                .pick_sculpt_face(pos, camera, viewport)?
                .ok_or(Error::Missing("visible face under cursor"))?
                .source;
            if group.is_some_and(|ids| !ids.contains(&source.object)) {
                return Err(Error::Invalid("Pick a mesh in the group"));
            }
            self.prepare_sculpt(source, None)?;
        }
        let w = self
            .sculpt_work
            .as_ref()
            .ok_or(Error::Missing("Select a mesh"))?;
        let face = w
            .prepared
            .face_at(camera, viewport, pos)?
            .ok_or(Error::Missing("visible face under cursor"))?;
        let id = *w
            .sets
            .as_ref()
            .and_then(|ids| ids.get(face as usize))
            .ok_or(Error::Missing("Paint a Face Set first"))?;
        self.change_face_visibility(
            if isolate {
                Visibility::Isolate(id)
            } else {
                Visibility::Hide(id)
            },
            group,
        )
    }

    // Recovery when an entirely hidden mesh cannot be selected by pointer.
    pub(crate) fn reveal_sculpt_sets(&mut self) -> Result<bool> {
        let ids: Vec<_> = self
            .scene()
            .ok_or(Error::Missing("Sculpt scene"))?
            .objects
            .iter()
            .filter(|o| o.root == o.leaf && o.visible && o.editable && o.selectable)
            .filter(|o| {
                self.document()
                    .entities
                    .get(&o.root)
                    .is_some_and(|e| e.extension(SLOT).is_some())
            })
            .map(|o| o.root)
            .collect();
        self.change_face_visibility(Visibility::ShowAll, Some(&ids))
    }

    pub(crate) fn change_face_visibility(
        &mut self,
        action: Visibility,
        group: Option<&[ObjectId]>,
    ) -> Result<bool> {
        if self.is_running()
            || self.sculpt_finishing()
            || self.sculpt_preview.is_some()
            || self.history_worker_pending()
            || self.sculpt_density_info().is_some_and(|s| s.6)
        {
            return Err(Error::Busy);
        }
        let ids = if let Some(group) = group {
            group.to_vec()
        } else if let Some(w) = &self.sculpt_work {
            vec![w.source.object]
        } else {
            return Err(Error::Missing("Pick a mesh first"));
        };
        let mut held = Vec::new();
        let mut edits = Vec::new();
        for id in ids {
            let source = self.document().stamp(id)?;
            self.sculpt_object(&source)?;
            let e = self.document().resolve(&source)?;
            let Some(ext) = e.extension(SLOT) else {
                continue;
            };
            let Geometry::Mesh(mesh) = &e.geometry else {
                return Err(Error::Invalid("Face Set mesh"));
            };
            held.push(self.sculpt_memory((ext.payload.len() as u64).saturating_mul(12))?);
            let mut state = sets::decode_visibility(mesh, ext)?;
            if !state.change(action) {
                continue;
            }
            let mut extensions = e.extensions.clone();
            if state.hidden.is_empty() && state.ids.iter().all(|&id| id == 0) {
                extensions.remove(SLOT);
            } else {
                extensions.insert(
                    SLOT.into(),
                    sets::encode_visibility(mesh, &state.ids, &state.hidden)?,
                );
            }
            edits.push(Mutation::Extensions { source, extensions });
        }
        let label = match action {
            Visibility::Hide(_) => "Hide Face Set",
            Visibility::Show(_) => "Show Face Set",
            Visibility::Isolate(_) => "Isolate Face Set",
            Visibility::ShowAll => "Show All Face Sets",
        };
        let changed = self.publish_masks(label, edits)?;
        if changed {
            self.prepare_sculpt_candidate()?;
        }
        Ok(changed)
    }
}
