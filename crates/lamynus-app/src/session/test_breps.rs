// SPDX-License-Identifier: LGPL-2.1-or-later
//! Explicit per-fixture source/display pairs. In particular, never regenerate
//! intentionally permuted or inconsistent displays from the canonical source.
use super::{Controller, Document, Geometry, Limits, Result};
use lamynus_core::{brep::Brep, geometry::NativeBrep, legacy_v4::LegacyDisplays};

#[derive(Default)]
pub(crate) struct TestBreps(LegacyDisplays);

impl TestBreps {
    /// Retained input solids need current save evidence absent from v4.
    #[cfg(feature = "occt-brep")]
    pub(crate) fn save_attested(self, path: &std::path::Path, mut doc: Document, limits: Limits) -> Result<()> {
        let entities = std::mem::take(&mut doc.entities);
        let mut controller = Controller::new(doc, limits)?;
        for (id, mut entity) in entities {
            let Geometry::Brep(source) = &entity.geometry else { panic!("expected solid") };
            let (_, display) = self.0.occt.iter().find(|(s, _)| s.identity() == source.identity()).unwrap();
            let body = Brep::from_canonical_and_representation(source, display, &limits)?;
            let (body, mut guard, proof, storage) = controller.reserve_attested_brep_candidate(body)?;
            entity.geometry = Geometry::Brep(body);
            controller.commit_entity_reserved_brep("LAMYNUS-SOLID-012", "fixture", entity, &mut guard)?;
            controller.retain_published_brep_proof(id, proof, storage)?;
        }
        controller.save_archive_for_batch(path)
    }

    pub(crate) fn body(&mut self, body: Brep) -> Geometry {
        let (mut source, mut display) = body.into_canonical_and_representation();
        if !display.is_unpinned() {
            // A fixture may keep a second copy for comparison. Give the
            // controller exclusive storage before it accounts for the mesh.
            (source, display) = Brep::from_native(
                source.source().to_owned(),
                display.display().clone(),
                &Limits::default(),
            )
            .unwrap()
            .into_canonical_and_representation();
        }
        self.0.occt.push((source.clone(), display));
        Geometry::Brep(source)
    }

    pub(crate) fn native(&mut self, mut body: NativeBrep) -> Geometry {
        #[cfg(feature = "occt-brep")]
        if body.display.faces.is_empty() {
            // to_3dm can return a source-only payload. Tessellate that payload
            // for tests that need a selectable object before the first remesh.
            let shape =
                lamynus_kernel::brep::from_3dm(&body.payload, 1e-6, 0.1, &Limits::default()).unwrap();
            let display = shape.display();
            body.display = std::sync::Arc::new(lamynus_core::geometry::Mesh {
                vertices: display.points.clone(),
                faces: display.triangles.iter().map(|t| t[..3].to_vec()).collect(),
                normals: Vec::new(),
                colors: Vec::new(),
                corner_uvs: Vec::new(),
            });
        }
        std::sync::Arc::make_mut(&mut body.display);
        let (source, display) = body.into_source_and_representation();
        self.0.native.push((source.clone(), display));
        Geometry::NativeBrep(source)
    }

    pub(crate) fn copy_pairs(&self) -> Self {
        Self(LegacyDisplays {
            occt: self.0.occt.clone(),
            native: self.0.native.clone(),
        })
    }

    pub(crate) fn controller(self, document: Document, limits: Limits) -> Result<Controller> {
        Controller::test_with_legacy_displays(document, limits, self.0)
    }

    /// Carry over the unchanged bodies of a cloned multi-input document.
    pub(crate) fn with_originals(
        mut self,
        mut doc: Document,
        initial: &Controller,
    ) -> Result<Controller> {
        self.restore_originals(&mut doc, initial)?;
        self.controller(doc, *initial.coordinator().limits())
    }

    pub(crate) fn restore_originals(
        &mut self,
        doc: &mut Document,
        initial: &Controller,
    ) -> Result<()> {
        for entity in doc.entities.values_mut() {
            let Geometry::Brep(source) = &entity.geometry else {
                continue;
            };
            if self
                .0
                .occt
                .iter()
                .any(|(s, _)| s.identity() == source.identity())
            {
                continue;
            }
            entity.geometry = self.body(initial.coordinator().materialize_brep(source)?);
        }
        Ok(())
    }

    // V5 intentionally omits display data. Reopen tests for legacy display
    // binding need a V4 document entry with the original paired geometry.
    pub(crate) fn save_v4(
        self,
        path: &std::path::Path,
        doc: &Document,
        limits: &Limits,
        cancel: &lamynus_core::transaction::Cancellation,
    ) -> Result<()> {
        use sha2::{Digest, Sha256};
        assert!(self.0.native.is_empty());
        let mut metadata = serde_json::to_value(doc).unwrap();
        for entity in doc.entities.values() {
            let Geometry::Brep(source) = &entity.geometry else {
                continue;
            };
            let (_, display) = self
                .0
                .occt
                .iter()
                .find(|(s, _)| s.identity() == source.identity())
                .expect("paired fixture");
            let shape = Brep::from_canonical_and_representation(source, display, limits)?;
            let entry = metadata["entities"]
                .get_mut(entity.id.to_string())
                .expect("fixture entity");
            entry["geometry"]["Brep"] = serde_json::to_value(shape).unwrap();
        }
        let bytes = serde_json::to_vec(&metadata).unwrap();
        let mut archive = lamynus_archive::Archive::encode(&Document::new("fixture"), limits)?;
        archive.truncate(88);
        archive[8..12].copy_from_slice(&4u32.to_le_bytes());
        archive[12..16].copy_from_slice(&1u32.to_le_bytes());
        archive[40..48].copy_from_slice(&88u64.to_le_bytes());
        archive[48..56].copy_from_slice(&(bytes.len() as u64).to_le_bytes());
        archive[56..88].copy_from_slice(&Sha256::digest(&bytes));
        archive.extend_from_slice(&bytes);
        assert!(!cancel.is_canceled());
        std::fs::write(path, archive).map_err(|e| lamynus_core::Error::Io(e.to_string()))
    }
}

#[cfg(feature = "occt-brep")]
#[test]
fn fixture_keeps_source_and_original_display_across_reopen() {
    use lamynus_core::{model::Entity, transaction::Cancellation};
    let limits = Limits::default();
    let mut fixtures = TestBreps::default();
    let body = lamynus_kernel::brep::box_brep([4., 5., 6.], 0.037, &limits).unwrap();
    let mut doc = Document::new("fixture round trip");
    let entity = Entity::new("box", fixtures.body(body.clone()), None);
    let id = entity.id;
    doc.entities.insert(id, entity);
    let path = std::env::temp_dir().join(format!("lamynus-fixture-{}.lamx", uuid::Uuid::new_v4()));
    fixtures
        .copy_pairs()
        .save_v4(&path, &doc, &limits, &Cancellation::default())
        .unwrap();
    let reopened = Controller::from_file(&path, limits);
    std::fs::remove_file(&path).unwrap();
    for controller in [fixtures.controller(doc, limits).unwrap(), reopened.unwrap()] {
        let Geometry::Brep(source) = &controller.document().entities[&id].geometry else {
            panic!()
        };
        assert_eq!(source.source(), body.source());
        let stamp = controller.document().stamp(id).unwrap();
        let display = controller
            .scene()
            .unwrap()
            .root_brep_pick_display(&stamp)
            .unwrap();
        assert_eq!(display.segments, body.display().segments);
        assert_eq!(display.deflection_mm, 0.037);
    }
}
