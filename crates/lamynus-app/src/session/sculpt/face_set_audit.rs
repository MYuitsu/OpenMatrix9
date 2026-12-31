// SPDX-License-Identifier: LGPL-2.1-or-later
//! Build independent UV and material inputs on the --ui-audit sphere.
//! The actual split still runs through Studio and the document transaction.
use super::*;
use lamynus_core::{
    exchange::{ExchangeMetadata, RenderMaterial},
    identity::MaterialId,
    sculpt_face_sets::materials,
};

impl Controller {
    pub(crate) fn audit_face_set_input(&mut self, uv: bool) -> Result<()> {
        let id = self
            .sculpt_candidate()
            .ok_or(Error::Missing("audit mesh"))?;
        let doc = self.document();
        let source = doc.stamp(id)?;
        let mesh = self.group_mesh(&source)?;
        let mut edits = Vec::new();
        let positive = |f: &[u32], axis: usize| {
            f.iter()
                .map(|&i| mesh.vertices[i as usize][axis])
                .sum::<f64>()
                >= 0.
        };
        if uv {
            let mut corners = Vec::new();
            for face in &mesh.faces {
                let offset = if positive(face, 2) { 2. } else { 0. };
                for &i in face {
                    let p = mesh.vertices[i as usize];
                    corners.push([p[0] / 12. + offset, p[1] / 12.]);
                }
            }
            // Full precision per-corner data belongs to the mesh channel,
            // not the size-limited legacy JSON UV extension.
            let mut mapped = mesh.clone();
            mapped.corner_uvs = corners;
            edits.push(Mutation::Geometry {
                source,
                geometry: Geometry::Mesh(mapped),
            });
        } else {
            let mut records = ExchangeMetadata::default();
            let ids = ["West", "East"].map(|name| {
                let id = MaterialId::new();
                records.materials.insert(
                    id,
                    RenderMaterial {
                        id,
                        name: name.into(),
                        diffuse: [140, 140, 140, 255],
                    },
                );
                id
            });
            edits.push(Mutation::ExchangeInsert {
                document: doc.id,
                expected_revision: doc.revision,
                records: Box::new(records),
            });
            let slots: Vec<_> = mesh
                .faces
                .iter()
                .map(|f| Some(ids[positive(f, 0) as usize]))
                .collect();
            let mut extensions = doc.resolve(&source)?.extensions.clone();
            extensions.insert(materials::SLOT.into(), materials::encode(mesh, &slots)?);
            edits.push(Mutation::Extensions { source, extensions });
        }
        self.publish_masks("Audit face set inputs", edits)?;
        Ok(())
    }
}
