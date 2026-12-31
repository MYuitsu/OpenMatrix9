// SPDX-License-Identifier: LGPL-2.1-or-later
//! Opt-in validation on an external directory. No paths or geometry are checked in.
use lamynus_app::session::Controller;
use lamynus_core::{geometry::Geometry, model::Document};

// Reconstruct the packed channel order from the admitted mesh. This runs
// outside the Import timer and supports comparison with a direct SDK read.
fn mesh_channels(doc: &Document) -> Vec<String> {
    use sha2::{Digest, Sha256};
    let mut receipts = Vec::new();
    for entity in doc.entities.values().chain(doc.definitions.values().flat_map(|d| d.members.iter())) {
        let Geometry::Mesh(mesh) = &entity.geometry else { continue };
        let mut hash = Sha256::new();
        for (i, point) in mesh.vertices.iter().enumerate() {
            for value in point { hash.update(value.to_le_bytes()); }
            if let Some(normal) = mesh.normals.get(i) {
                for value in normal { hash.update((*value as f32).to_le_bytes()); }
            }
            if let Some(color) = mesh.colors.get(i) { hash.update(color); }
        }
        for face in &mesh.faces {
            for index in face { hash.update(index.to_le_bytes()); }
            if face.len() == 3 { hash.update(face[2].to_le_bytes()); }
        }
        receipts.push(format!("{:x}", hash.finalize()));
    }
    receipts.sort_unstable();
    receipts
}

// Compare the complete serialized geometry even when models have the same
// face/edge counts. Ignore fresh document IDs and iteration order.
fn brep_digest(doc: &Document) -> String {
    use sha2::{Digest, Sha256};
    let mut bodies: Vec<_> = doc.entities.values()
        .chain(doc.definitions.values().flat_map(|d| d.members.iter()))
        .filter_map(|e| match &e.geometry {
            Geometry::Brep(body) => Some(Sha256::digest(body.source().as_bytes())),
            _ => None,
        }).collect();
    bodies.sort_unstable();
    let mut combined = Sha256::new();
    for digest in bodies { combined.update(digest); }
    format!("{:x}", combined.finalize())
}

// Compare exact endpoints in display order within each occurrence. Bind the
// receipt to its BRep source so swapping wires between bodies cannot pass.
fn wire_digest(app: &Controller) -> (usize, usize, String) {
    use lamynus_scene::scene::RenderBuffers;
    use sha2::{Digest, Sha256};
    let scene = app.scene().unwrap();
    let mut receipts = Vec::new();
    let mut segments = 0;
    for object in &scene.objects {
        let entity = scene.entity_for(&scene.document, object).unwrap();
        let Geometry::Brep(body) = &entity.geometry else { continue };
        assert!(scene.brep_occurrence_has_interior_wires(object).unwrap());
        let RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else {
            panic!("BRep occurrence missing mesh buffers");
        };
        let mut hash = Sha256::new();
        hash.update(Sha256::digest(body.source().as_bytes()));
        for edge in edges {
            for &index in edge {
                for coordinate in vertices[index as usize] {
                    hash.update(coordinate.to_le_bytes());
                }
            }
        }
        segments += edges.len();
        receipts.push(hash.finalize());
    }
    receipts.sort_unstable();
    let mut hash = Sha256::new();
    for receipt in &receipts { hash.update(receipt); }
    (receipts.len(), segments, format!("{:x}", hash.finalize()))
}

fn editable_topology(doc: &Document) -> Vec<(usize, usize, usize)> {
    let mut bodies: Vec<_> = doc.entities.values()
        .chain(doc.definitions.values().flat_map(|d| d.members.iter()))
        .filter_map(|e| match &e.geometry {
            Geometry::Brep(body) => {
                let topology = body.topology();
                Some((topology.faces.len(), topology.edges.len(), topology.vertex_ids.len()))
            }
            _ => None,
        })
        .collect();
    bodies.sort_unstable();
    bodies
}

/// Independent Open check for a mixed archive whose root BReps should all
/// be editable. The user supplies the archive and expected root count.
#[test]
#[ignore = "requires LAMYNUS_LOCAL_OPEN, LAMYNUS_EXPECT_EDITABLE and the native exchange process"]
fn local_open_editable_roots() {
    let path = std::path::PathBuf::from(std::env::var_os("LAMYNUS_LOCAL_OPEN").unwrap());
    let expected: usize = std::env::var("LAMYNUS_EXPECT_EDITABLE").unwrap().parse().unwrap();
    let opened = Controller::from_file(&path, lamynus_app::document_limits()).unwrap();
    let doc = opened.document();
    let editable = doc.entities.values()
        .filter(|e| matches!(&e.geometry, Geometry::Brep(_)))
        .count();
    let summary = opened.file_diagnostics().last().unwrap();
    eprintln!("Open found {editable} editable roots. {summary}");
    assert_eq!(editable, expected);
    assert!(summary.contains(" 0 mesh substitutes,"));
    assert!(summary.contains(" 0 unavailable objects,"));
    assert!(summary.contains(" 0 opaque,"));
    assert!(opened.scene().is_some());
    assert!(opened.active_file_path().is_none());
    assert_eq!(opened.coordinator().undo_len(), 0);
}

#[test]
#[ignore = "requires LAMYNUS_LOCAL_INPUT and the native exchange process"]
fn local_import_sweep() {
    let path = std::env::var_os("LAMYNUS_LOCAL_INPUT").unwrap();
    let mut paths: Vec<_> = std::fs::read_dir(path)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s.eq_ignore_ascii_case("3dm")))
        .collect();
    paths.sort();
    paths.sort_by_key(|p| p.metadata().unwrap().len());
    assert!(!paths.is_empty());
    let case = std::env::var("LAMYNUS_LOCAL_CASE")
        .ok()
        .map(|i| i.parse::<usize>().unwrap());
    assert!(case.is_none_or(|i| i < paths.len()));
    let mut failures = 0;
    for (i, path) in paths.iter().enumerate() {
        if case.is_some_and(|index| i != index) {
            continue;
        }
        let mut app = Controller::new(
            Document::with_template_tolerance("Check"),
            lamynus_app::document_limits(),
        )
        .unwrap();
        app.submit("Point").unwrap();
        app.submit("0,0,0").unwrap();
        let before = app.coordinator().snapshot();
        let history = app.coordinator().undo_len();
        let id = *app.document().entities.keys().next().unwrap();
        let start = std::time::Instant::now();
        eprintln!("Case {i} start");
        match app.import_3dm(path) {
            Err(e) => {
                assert_eq!(before, app.coordinator().snapshot());
                assert_eq!(history, app.coordinator().undo_len());
                eprintln!(
                    "Case {i} refused after {:?}, unchanged: {e:?}",
                    start.elapsed()
                );
                failures += 1;
            }
            Ok(diag) => {
                eprintln!(
                    "Case {i} imported after {:?}: {}",
                    start.elapsed(),
                    diag.last().unwrap()
                );
                for d in diag
                    .iter()
                    .filter(|s| {
                        s.contains("Rounded instance")
                            || s.contains("Invalid source BRep")
                            || s.contains("Unresolved history")
                            || s.contains("reparameter")
                            || s.contains("unavailable:")
                            || s.contains("BREP_CONVERSION_FAILED")
                    })
                    .take(12)
                {
                    eprintln!("{i} {d}");
                }
                if !diag.last().unwrap().contains(" 0 unavailable objects,") {
                    failures += 1;
                }
                let n = app.document().entities.len();
                let topology = editable_topology(app.document());
                let geometry = brep_digest(app.document());
                eprintln!("Case {i} BRep digest={geometry}");
                let wires = wire_digest(&app);
                eprintln!("Case {i} BRep wires={wires:?}");
                let channels = mesh_channels(app.document());
                eprintln!("Case {i} mesh channels={channels:?}");
                assert!(diag.last().unwrap().contains(&format!(" {} editable BRep,", topology.len())));
                eprintln!("Case {i} document BReps={} faces={} edges={} vertices={}",
                    topology.len(), topology.iter().map(|v| v.0).sum::<usize>(),
                    topology.iter().map(|v| v.1).sum::<usize>(),
                    topology.iter().map(|v| v.2).sum::<usize>());
                let members: usize = app
                    .document()
                    .definitions
                    .values()
                    .map(|d| d.members.len())
                    .sum();
                let mut meshes = Vec::new();
                let mut placements = 0;
                for e in app.document().entities.values() {
                    match &e.geometry {
                        Geometry::Mesh(m) => meshes.push((m.vertices.len(), m.faces.len())),
                        Geometry::Instance(def) => {
                            assert!(app.document().definitions.contains_key(def));
                            placements += 1;
                        }
                        _ => {}
                    }
                }
                let scene = app.scene().unwrap();
                let visible = scene.objects.len();
                assert!(visible > 1);
                eprintln!(
                    "Case {i} roots={} members={members} placements={placements} scene={visible} meshes={meshes:?}",
                    n - 1
                );
                assert!(
                    diag.last()
                        .unwrap()
                        .contains(&format!(" {} source objects,", n - 1 + members))
                );
                assert!(app.document().entities.contains_key(&id));
                assert_eq!(history + 1, app.coordinator().undo_len());
                app.undo().unwrap();
                assert_eq!(app.document().entities.len(), 1);
                assert!(app.document().entities.contains_key(&id));
                app.redo().unwrap();
                assert_eq!(app.document().entities.len(), n);
                assert_eq!(editable_topology(app.document()), topology);
                assert_eq!(brep_digest(app.document()), geometry);
                assert_eq!(wire_digest(&app), wires);
                assert_eq!(mesh_channels(app.document()), channels);
                assert_eq!(app.scene().unwrap().objects.len(), visible);
                eprintln!("Case {i} Undo/Redo passed, {} added", n - 1);
            }
        }
    }
    assert_eq!(failures, 0);
}
