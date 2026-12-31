// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_core::sculpt_levels::{self as levels};
use std::collections::BTreeMap;

pub(super) struct Companion {
    pub(super) source: SourceStamp,
    pub(super) stroke: Stroke,
    owner: Arc<ExternalMemoryReservation>,
}

pub(crate) struct MemberPreview {
    pub(crate) buffers: SceneBuffers,
    pub(crate) patch: Vec<(u32, [f32; 6])>,
}
pub(crate) type GroupPreview = BTreeMap<ObjectId, MemberPreview>;

impl Active {
    pub(super) fn group_preview(&self, hide_mask: bool) -> GroupPreview {
        self.companions
            .iter()
            .map(|m| {
                (
                    m.source.object,
                    MemberPreview {
                        buffers: SceneBuffers::transient(m.stroke.preview(), m.owner.clone()),
                        patch: mask::display_patch(&m.stroke, hide_mask),
                    },
                )
            })
            .collect()
    }
}

impl Controller {
    pub(crate) fn sculpt_group_preview(&self, id: Option<uuid::Uuid>) -> Option<&GroupPreview> {
        let p = self.sculpt_preview.as_ref()?;
        (id == Some(p.id) && !p.group.is_empty()).then_some(&p.group)
    }

    pub(super) fn group_mesh(&self, stamp: &SourceStamp) -> Result<&Mesh> {
        self.sculpt_object(stamp)?;
        let e = self.document().resolve(stamp)?;
        if let Geometry::Mesh(mesh) = &e.geometry
            && e.extension(levels::DYNAMIC_SLOT).is_none()
        {
            return Ok(mesh);
        }
        Err(Error::Invalid(
            "Group needs editable, fixed-topology meshes",
        ))
    }

    pub(crate) fn sculpt_group_ids(&self) -> Vec<ObjectId> {
        self.selected()
            .iter()
            .copied()
            .filter(|&id| {
                self.document()
                    .stamp(id)
                    .is_ok_and(|s| self.group_mesh(&s).is_ok())
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn group_strokes(
        &self,
        source: SourceStamp,
        ids: &[ObjectId],
        mode: GroupMapping,
        camera: &Camera,
        viewport: Viewport,
        brush: Brush,
        radius: f64,
        strength: f64,
        pos: [f64; 2],
        mirror: [bool; 3],
    ) -> Result<Vec<Companion>> {
        let mesh = self.group_mesh(&source)?;
        let frame = MeshFrame::new(mesh, self.sculpt_object(&source)?.transform)?;
        let mut group = Vec::new();
        for &id in ids {
            if id == source.object {
                continue;
            }
            let stamp = self.document().stamp(id)?;
            let mesh = self.group_mesh(&stamp)?;
            let placement = self.sculpt_object(&stamp)?.transform;
            let mapped = frame.camera(MeshFrame::new(mesh, placement)?, camera, mode)?;
            let bytes = mesh
                .validate(self.coordinator.limits())?
                .bytes
                .saturating_mul(10);
            let extra = mesh.vertices.len() as u64 * 320 + mesh.faces.len() as u64 * if brush==Brush::FaceSetPaint {512} else {64};
            let owner = Arc::new(self.sculpt_memory(bytes.saturating_add(extra).max(1024))?);
            let triangles = levels::triangles(mesh)?;
            let hidden=self.hidden_sculpt_faces(stamp)?;
            let prepared = Arc::new(Prepared::visible(mesh, &triangles, placement, hidden)?);
            let stroke =
                Stroke::from_prepared(prepared, mapped, viewport, brush, radius, strength, pos)?
                    .with_mirror_axes(mirror)?
                    .with_mask(self.read_mask(stamp, mesh)?)?;
            group.push(Companion {
                source: stamp,
                stroke,
                owner,
            });
        }
        if group.is_empty() {
            return Err(Error::Invalid("Select two or more meshes"));
        }
        Ok(group)
    }

    /// Group strokes always edit the highest level without changing topology.
    /// Stage all edits before publishing so failure or cancellation is atomic.
    pub(super) fn finish_group(&mut self, active: Active) -> Result<bool> {
        let mut edits = vec![];
        for (source, stroke) in std::iter::once((active.source, &active.stroke))
            .chain(active.companions.iter().map(|m| (m.source, &m.stroke)))
        {
            if let Some(changed) = stroke.edited(self.group_mesh(&source)?)? {
                edits.push(Mutation::Geometry {
                    source,
                    geometry: Geometry::Mesh(changed),
                });
            }
        }
        if edits.is_empty() {
            return Ok(false);
        }
        self.commit_utility_mutations(active.label, edits)?;
        let w = self
            .sculpt_work
            .as_ref()
            .ok_or(Error::Stale("group mesh"))?;
        let (n, t) = (active.stroke.vertex_count(), active.stroke.triangle_count());
        self.retain_sculpt_surface(
            active.source,
            (*w.levels).clone(),
            active.stroke.into_prepared(),
            n,
            t,
            None,
        )?;
        Ok(true)
    }
}
