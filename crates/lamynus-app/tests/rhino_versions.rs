// SPDX-License-Identifier: LGPL-2.1-or-later
//! Real archives authored by the pinned SDK. Run with LAMYNUS_RHINO_PROBE and
//! LAMYNUS_EXCHANGE_NATIVE / LAMYNUS_EXCHANGE_NATIVE_SHA256 configured.
use lamynus_app::{
    file_lifecycle::{FileKind, FilePhase},
    session::Controller,
};
use lamynus_core::{
    budget::Limits,
    geometry::Geometry,
    model::{Document, Entity},
};
use std::{fs, path::PathBuf, process::Command};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("lamynus-versions-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "requires openNURBS 9.x probe and admitted exchange executable"]
fn open_import_and_reopen_versions_5_to_9() {
    let temp = Temp::new();
    for version in 5..=9 {
        let path = temp.0.join(format!("nhẫn-{version}.3DM"));
        let output = Command::new(std::env::var_os("LAMYNUS_RHINO_PROBE").unwrap())
            .arg("--write-fixture")
            .arg(&path)
            .arg(version.to_string())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let original = fs::read(&path).unwrap();
        assert_eq!(&original[30..32], format!("{version}0").as_bytes());
        let mut opened = Controller::from_file(&path, Limits::default()).unwrap();
        assert!(opened.is_dirty().unwrap());
        assert!(opened.active_file_path().is_none());
        assert_eq!(opened.coordinator().undo_len(), 0);
        assert_eq!(opened.document().entities.len(), 5);
        assert!(opened.scene().is_some());
        assert!(
            opened
                .file_diagnostics()
                .last()
                .unwrap()
                .contains(&format!("Rhino {version},"))
        );
        let saved = path.with_extension("lamx");
        opened.save_archive_for_batch(&saved).unwrap();
        let reopened = Controller::from_file(&saved, Limits::default()).unwrap();
        assert_eq!(reopened.document().entities.len(), 5);
        assert!(
            reopened
                .document()
                .entities
                .values()
                .any(|e| matches!(e.geometry, Geometry::Point([1., 2., 3.])))
        );
        opened.begin_file_operation(FileKind::Save).unwrap();
        let op = opened.file_operation().unwrap();
        assert_eq!(op.phase(), FilePhase::SavePath);
        assert!(opened.accept_file_path(op.token(), &path).is_err());
        let mut doc = Document::with_template_tolerance("original");
        let existing = Entity::new("original", Geometry::Point([6., 7., 8.]), None);
        let id = existing.id;
        doc.entities.insert(id, existing);
        let mut editor = Controller::new(doc, Limits::default()).unwrap();
        let diagnostics = editor.import_3dm(&path).unwrap();
        assert!(
            diagnostics
                .last()
                .unwrap()
                .contains("0 unavailable objects")
        );
        assert_eq!(editor.document().entities.len(), 6);
        assert_eq!(editor.coordinator().undo_len(), 1);
        editor.undo().unwrap();
        assert_eq!(editor.document().entities.len(), 1);
        assert!(editor.document().entities.contains_key(&id));
        editor.redo().unwrap();
        assert_eq!(editor.document().entities.len(), 6);
        assert_eq!(original, fs::read(&path).unwrap());
        eprintln!("Rhino {version} Open / Save / reopen / Import / Undo / Redo passed");
    }
}

#[test]
#[ignore = "requires admitted exchange executable"]
fn invalid_rhino_open_preserves_original_world() {
    let temp = Temp::new();
    let bad = temp.0.join("truncated.3dm");
    fs::write(&bad, b"3D Geometry File Format       90").unwrap();
    let mut c = Controller::new(
        Document::with_template_tolerance("original"),
        Limits::default(),
    )
    .unwrap();
    let before = c.coordinator().snapshot();
    c.begin_file_operation(FileKind::Open).unwrap();
    assert!(
        c.accept_file_path(c.file_operation().unwrap().token(), &bad)
            .is_err()
    );
    assert_eq!(c.coordinator().snapshot(), before);
}

#[test]
#[ignore = "requires openNURBS 9.x probe and admitted exchange executable"]
fn text_dot_block_remains_shared_after_reopen() {
    let temp = Temp::new();
    let path = temp.0.join("stones.3dm");
    let output = Command::new(std::env::var_os("LAMYNUS_RHINO_PROBE").unwrap())
        .arg("--write-partial-block")
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let check = |c: &Controller| {
        let doc = c.document();
        assert_eq!(doc.definitions.len(), 1);
        let block = doc.definitions.values().next().unwrap();
        assert_eq!(block.members.len(), 2);
        let text = block.members.iter().find_map(|e| e.extension(lamynus_core::annotation::SLOT)).unwrap();
        assert!(text.payload.contains("Unsupported detail"));
        let mut positions = Vec::new();
        for entity in doc.entities.values() {
            assert!(matches!(entity.geometry, Geometry::Instance(id) if id == block.id));
            positions.push(entity.placement.0[0][3]);
        }
        positions.sort_by(f64::total_cmp);
        assert_eq!(
            positions,
            (0..20).map(|i| (2 * i) as f64).collect::<Vec<_>>()
        );
    };
    let c = Controller::from_file(&path, Limits::default()).unwrap();
    check(&c);
    assert!(
        c.file_diagnostics()
            .iter()
            .any(|s| s.contains("0 unavailable objects"))
    );
    let saved = path.with_extension("lamx");
    c.save_archive_for_batch(&saved).unwrap();
    check(&Controller::from_file(&saved, Limits::default()).unwrap());
}

#[test]
#[ignore = "requires the pinned SDK examples and admitted exchange executable"]
fn sdk_examples_v6_to_v8() {
    let temp = Temp::new();
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/standalone-deps/opennurbs/example_files");
    let mut failed = Vec::new();
    for version in 6..=8 {
        let mut paths = fs::read_dir(base.join(format!("V{version}")))
            .unwrap()
            .map(|item| item.unwrap().path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("3dm"))
            })
            .collect::<Vec<_>>();
        paths.sort();
        assert!(!paths.is_empty());
        for path in paths {
            let name = path.file_name().unwrap().to_string_lossy();
            if let Some(expected) = verify_sdk_open(&path, &name, &temp) {
                verify_sdk_import(&path, &name, expected, &temp);
            } else {
                failed.push(name.into_owned());
            }
        }
    }
    assert!(failed.is_empty(), "failed examples {failed:?}");
}

fn verify_sdk_open(path: &std::path::Path, name: &str, temp: &Temp) -> Option<usize> {
    let start = std::time::Instant::now();
    match Controller::from_file(path, lamynus_app::document_limits()) {
        Ok(c) => {
            let summary = c.file_diagnostics().last().unwrap();
            eprintln!("SDK {name} {:?} {summary}", start.elapsed());
            let entities = &c.document().entities;
            match name {
                "V6_annotation.3dm" => {
                    assert_eq!(
                        entities
                            .values()
                            .filter(|e| lamynus_core::annotation::Annotation::read(e).is_ok())
                            .count(),
                        6
                    );
                    assert!(
                        entities
                            .values()
                            .any(|e| matches!(e.geometry, Geometry::Curve(_)))
                    );
                    assert!(
                        c.file_diagnostics()
                            .iter()
                            .any(|d| d.contains("parameterization changed"))
                    );
                }
                "v7_rhino_logo_subd.3dm" => {
                    assert_eq!(
                        entities
                            .values()
                            .filter(|e| lamynus_core::model::is_tspline_box_cage(e))
                            .count(),
                        6
                    );
                    assert!(summary.contains("6 editable SubD cages"));
                    assert!(summary.contains("0 mesh substitutes"));
                }
                "v8_selective_clipping.3dm" | "v8_section_hatch.3dm" => {
                    let clips = entities
                        .values()
                        .filter(|e| {
                            matches!(e.geometry, Geometry::Surface(_))
                                && e.extension("lamynus.rhino.clipping_plane").is_some()
                        })
                        .count();
                    assert_eq!(clips, if name == "v8_section_hatch.3dm" { 1 } else { 2 });
                    if name == "v8_section_hatch.3dm" {
                        let mut scales = entities
                            .values()
                            .filter_map(|e| e.extension("lamynus.rhino.section_style"))
                            .map(|ext| {
                                serde_json::from_str::<serde_json::Value>(&ext.payload)
                                    .unwrap()["hatch_scale"]
                                    .as_f64()
                                    .unwrap()
                            })
                            .collect::<Vec<_>>();
                        scales.sort_by(f64::total_cmp);
                        assert_eq!(scales, vec![2., 3.]);
                    }
                    assert!(summary.contains("0 unavailable objects"));
                }
                "v7_rhino_logo_nurbs.3dm" => {
                    assert_eq!(
                        entities
                            .values()
                            .filter(|e| matches!(
                                e.geometry,
                                Geometry::Brep(_) | Geometry::NativeBrep(_)
                            ))
                            .count(),
                        6
                    );
                }
                "v8_caps_and_joins.3dm" => assert_eq!(entities.len(), 6),
                _ => {}
            }
            let expected = entities.len();
            if matches!(name, "v7_rhino_logo_subd.3dm" | "v8_section_hatch.3dm") {
                let output = temp.0.join(format!("{name}.lamx"));
                c.save_archive_for_batch(&output).unwrap();
                let reopened = Controller::from_file(&output, lamynus_app::document_limits()).unwrap();
                for (id, entity) in &c.document().entities {
                    let restored = &reopened.document().entities[id];
                    for slot in [
                        lamynus_core::model::TSPLINE_BOX_CAGE_SLOT,
                        "lamynus.rhino.clipping_plane",
                        "lamynus.rhino.section_style",
                    ] {
                        if let Some(original) = entity.extension(slot) {
                            assert_eq!(Some(original), restored.extension(slot));
                            assert_eq!(entity.geometry, restored.geometry);
                        }
                    }
                }
            }
            Some(expected)
        }
        Err(error) => {
            eprintln!("SDK {name} failed {error:?}");
            None
        }
    }
}

fn verify_sdk_import(path: &std::path::Path, name: &str, expected: usize, temp: &Temp) {
    let mut editor = Controller::new(
        Document::with_template_tolerance("SDK import"),
        lamynus_app::document_limits(),
    )
    .unwrap();
    editor
        .import_3dm(path)
        .unwrap_or_else(|e| panic!("{name} Import failed {e:?}"));
    assert_eq!(editor.document().entities.len(), expected, "{name}");
    if name == "v8_section_hatch.3dm" {
        let archive = temp.0.join("import-section.lamx");
        editor.save_archive_for_batch(&archive).unwrap();
        let restored = Controller::from_file(&archive, lamynus_app::document_limits()).unwrap();
        assert_eq!(restored.document().entities.len(), expected);
        for (id, original) in &editor.document().entities {
            let saved = &restored.document().entities[id];
            assert_eq!(original.geometry, saved.geometry);
            for slot in ["lamynus.rhino.clipping_plane", "lamynus.rhino.section_style"] {
                assert_eq!(original.extension(slot), saved.extension(slot));
            }
        }
    }
    editor.undo().unwrap();
    assert!(editor.document().entities.is_empty());
}

#[test]
#[ignore = "requires the pinned SDK examples and admitted exchange executable"]
fn sdk_legacy() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/standalone-deps/opennurbs/example_files/V5");
    let mut failed = Vec::new();
    let mut paths = fs::read_dir(base)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| {
            p.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("3dm"))
        })
        .collect::<Vec<_>>();
    paths.sort();
    assert_eq!(paths.len(), 19);
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy();
        let mut editor = Controller::new(
            Document::with_template_tolerance("SDK legacy"),
            lamynus_app::document_limits(),
        )
        .unwrap();
        let before = editor.coordinator().snapshot();
        let mut result = editor.import_3dm(&path);
        if matches!(
            result,
            Err(lamynus_core::Error::Missing(
                "3DM model and page units" | "3DM model units"
            ))
        ) {
            assert_eq!(before, editor.coordinator().snapshot());
            eprintln!("Asked for units {name}");
            result = editor.import_3dm_with_units(
                &path,
                lamynus_exchange::UnitResolution {
                    model_mm_per_unit: Some(1.),
                    page_mm_per_unit: matches!(
                        result,
                        Err(lamynus_core::Error::Missing("3DM model and page units"))
                    )
                    .then_some(1.),
                    ..Default::default()
                },
            );
        }
        match result {
            Ok(d) => {
                eprintln!("SDK5 {name} {}", d.last().unwrap());
                assert!(
                    d.last().unwrap().contains(" 0 unavailable objects"),
                    "{name}"
                );
                if name == "v5_clip.3dm" {
                    assert!(d.last().unwrap().contains("2 mesh substitutes"));
                    assert_eq!(editor.document().entities.len(), 16);
                }
                editor.undo().unwrap();
                assert!(editor.document().entities.is_empty());
            }
            Err(e) => {
                assert_eq!(before, editor.coordinator().snapshot());
                eprintln!("SDK5 failed {name} {e:?}");
                failed.push(name.into_owned());
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
#[ignore = "requires the pinned SDK layout example and admitted exchange executable"]
fn legacy_page_annotations_include_leaders() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/standalone-deps/opennurbs/example_files/V5/v5_example_file.3dm");
    let opened = Controller::from_file(&path, lamynus_app::document_limits()).unwrap();
    let summary = opened.file_diagnostics().last().unwrap();
    assert!(summary.contains(" 7 annotation,"), "{summary}");
    assert!(summary.contains(" 5 page-space,"), "{summary}");
    let objects = &opened.document().entities;
    assert_eq!(objects.len(), 35);
    assert_eq!(
        objects
            .values()
            .filter(|e| lamynus_core::annotation::Annotation::read(e).is_ok())
            .count(),
        7
    );
}

#[test]
#[ignore = "requires the SDK probe and admitted exchange adapter"]
fn populated_rhino9_tables_survive_reopen() {
    let temp = Temp::new();
    let path = temp.0.join("tables.3dm");
    assert!(
        Command::new(std::env::var_os("LAMYNUS_RHINO_PROBE").unwrap())
            .arg("--write-tables")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    let c = Controller::from_file(&path, Limits::default()).unwrap();
    let saved = path.with_extension("lamx");
    c.save_archive_for_batch(&saved).unwrap();
    let reopened = Controller::from_file(&saved, Limits::default()).unwrap();
    for doc in [c.document(), reopened.document()] {
        assert_eq!(doc.entities.len(), 5);
        let records = &doc.import_namespaces.values().next().unwrap().records;
        for native_type in 17..=19 {
            assert_eq!(
                records
                    .iter()
                    .filter(|r| r.key.kind
                        == lamynus_core::retained::NativeRecordKind::Other { native_type })
                    .count(),
                1
            );
        }
    }
}

#[test]
#[ignore = "requires a unitless SDK file and admitted exchange adapter"]
fn unitless_open_retry_scales_once() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/standalone-deps/opennurbs/example_files/V5/v5_my_mesh.3dm");
    let mut editor = Controller::new(
        Document::with_template_tolerance("original"),
        lamynus_app::document_limits(),
    )
    .unwrap();
    let before = editor.coordinator().snapshot();
    editor.begin_file_operation(FileKind::Open).unwrap();
    let token = editor.file_operation().unwrap().token();
    assert!(matches!(
        editor.accept_file_path(token, &path),
        Err(lamynus_core::Error::Missing("3DM model units"))
    ));
    assert_eq!(before, editor.coordinator().snapshot());
    let next = editor.file_operation().unwrap();
    assert_eq!(next.phase(), FilePhase::OpenPath);
    let units = |factor| lamynus_exchange::UnitResolution {
        model_mm_per_unit: Some(factor),
        page_mm_per_unit: None,
        ..Default::default()
    };
    editor
        .request_rhino_open_with_units(next.token(), &path, units(25.4))
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(45);
    loop {
        if let Some(done) = editor.poll_file_open_worker() {
            done.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mut mm = Controller::new(
        Document::with_template_tolerance("mm"),
        lamynus_app::document_limits(),
    )
    .unwrap();
    mm.import_3dm_with_units(&path, units(1.)).unwrap();
    let extent = |c: &Controller| {
        let Geometry::Mesh(m) = &c.document().entities.values().next().unwrap().geometry else {
            panic!()
        };
        m.vertices
            .iter()
            .flatten()
            .map(|v| v.abs())
            .fold(0.0, f64::max)
    };
    assert!(extent(&mm) > 0.);
    assert!((extent(&editor) / extent(&mm) - 25.4).abs() < 1e-9);
    assert_eq!(editor.coordinator().undo_len(), 0);
    assert_eq!(mm.coordinator().undo_len(), 1);
}
