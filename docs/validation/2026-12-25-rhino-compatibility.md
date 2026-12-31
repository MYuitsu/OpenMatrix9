# Rhino 5–9 Open and Import on Windows x64 · 2026-12-25

The [McNeel openNURBS 9.x SDK](https://github.com/mcneel/opennurbs/tree/v9.2.26342.13001) used here matches the remote HEAD and the peeled tag at `3f83e25d9f65bae2bf2a476ad73d7161796f2e6c`. Support is partial. The measured [SDK corpus](https://github.com/mcneel/opennurbs/tree/3f83e25d9f65bae2bf2a476ad73d7161796f2e6c/example_files) has no V9 directory. Every archive 90 check below uses an SDK-generated file. Export remains archive 50.

## What changed since [the first sweep](2026-12-24-rhino-5-9.md)

- The native reader now accepts 45/45 samples, up from 38/45. Four v5 files first request explicit units. Three previously exceeded the reader budget. The larger desktop profile is available at a document ceiling of at least 2 GiB. It allows 512 MiB in the native process and 64 MiB of projection output. Other ceilings still apply.
- Open and Import ask separately for missing model and page units. Only the missing choices appear. There is no default. Select mm, cm, m, in or ft, or cancel. The pending document is checked before retry. An Open produces a new unsaved project. Import is one undoable change.
- Supported SubDs become editable LAMYNUS cages with crease and corner information. N-gons can require one refinement. Smooth evaluation can differ. Three previously unavailable clipping planes become editable rectangular surfaces. Viewport IDs, participation and section parameters are retained. Live clipping and cut hatching are inactive.
- Supported annotation witnesses are rebuilt with LAMYNUS formatting. Leader bends can be simplified. Detail views produce boundary curves. Page-space geometry is overlaid with page units. Full Rhino layout and typography remain in the source.
- Editable BReps keep the topology evidence from the conversion snapshot for .lamx save and restore. Singular optional isocurves can be omitted while keeping face and edge buffers. Two v5_clip BReps failed SDK validation after scaling. Their complete cached meshes are scaled once and reported as substitutions. Opaque BReps retain native geometry and have limited editing.

## Fixture measurements

| SDK files | Files | Source objects | Roots | Editable BReps | Opaque BReps | Mesh replacements | Editable cages | Inactive clips |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Rhino 5 | 19 | 198 | 198 | 101 | 11 | 2 | 0 | 0 |
| Rhino 6 | 11 | 37 | 37 | 8 | 0 | 0 | 6 | 0 |
| Rhino 7 | 12 | 46 | 46 | 9 | 0 | 0 | 6 | 0 |
| Rhino 8 | 3 | 39 | 39 | 9 | 0 | 0 | 3 | 3 |
| **Total** | **45** | **320** | **320** | **127** | **11** | **2** | **15** | **3** |

Counts refer to the same files at different stages. Roots count objects in the document and do not imply identical Rhino behavior. The v5 application sweep exercises Import and Undo. The v6–8 sweep exercises Open, Import and Undo. The v7 SubD logo and v8 section sample also check .lamx save and reopen. The latter checks section hatch scales 2 and 3, plus a separate save and reopen after Import.

| Batch | Input and result |
|---|---|
| rhino-sdk-corpus | 45 files remeasured. All 45 passed native projection, Import and Undo. No objects were reported unavailable. |
| rhino-units | Four reused v5 inputs. v5_disk_brake requested model and page units. v5_my_mesh, v5_my_surfaces and v5_my_trimmed_surface requested model units. Tests supplied mm explicitly. Opening the mesh in inches produced 25.4 times the extent of importing in mm. Cancel and Escape leave the document unchanged. |
| rhino-versions | 5/5 generated files passed Open, Save, reopen, Import, Undo and Redo with unchanged source bytes. |
| rhino9-populated-tables | 1/1 additional archive with five objects. SectionStyle, Markup and PageViewGroup each retain a record in the source namespace after .lamx reopen. This new regression covers populated tables absent in the version-only check. Live editing of arbitrary table content is unverified. |
| rhino-partial-block | 1/1 archive. Twenty placements still reference the same partial definition after reopen. |
| rhino-truncated | 1/1 expected refusal with the original world intact. |

## Reproduction and limits

The C++ exception to Rust-first ownership is limited to SDK class access, archive serialization, geometry extraction and test-file generation. Rust owns unit selection, validation, memory admission, document transactions, history, UI and restore orchestration. The SDK and OCCT remain native dependencies. Adapter SHA-256 is `bd563cd178d8fea670e6d2acf257f52cc2cef26c58eeced423cc30eb3dc18321`.

Run with the pinned probe, source fixture and adapter paths as in the [previous report](2026-12-24-rhino-5-9.md). Build both isolated workers first. Supply matching LAMYNUS_BREP_WORKER_SHA256 and LAMYNUS_NATIVE_BREP_WORKER_SHA256 values and the OCCT runtime on PATH. Run from the checkout.

```text
python tools/cargo_logged.py build -p lamynus-kernel --features isolated-brep-worker --bin lamynus-brep-restore-worker --bin lamynus-native-brep-worker -j 2
python tools/cargo_logged.py test -p lamynus-exchange --lib -j 2
python tools/cargo_logged.py test -p lamynus-app --features test-fixtures --lib --config profile.test.package.lamynus-app.codegen-units=256 -j 2 -- rhino_ --test-threads=1
python tools/cargo_logged.py test -p lamynus-app --features test-fixtures --test rhino_versions --test l2_01_13 --config profile.test.package.lamynus-app.codegen-units=256 -j 2 -- --ignored --test-threads=1 --nocapture m03_01_13_0 legacy_page_annotations sdk_legacy sdk_examples unitless_open populated_rhino9 invalid_rhino open_import_and_reopen partial_block_remains
python tools/cargo_logged.py build -p lamynus-app --bin lamynus --config profile.dev.package.lamynus-app.codegen-units=256 -j 2
```

Local logs under `build/logs` include `rhino9-adapter9.log`, `rhino-20261225-final.jsonl`, `rhino9-legacy25.log` and Cargo logs dated 20261225 starting 095019 (47 exchange tests), 095159 (4 filtered app tests), 095123 (13 previous 3DM tests), 095517 (split SDK test), 095823 (v5 layout and annotation check), 095826 (exchange rerun) and 095829 (Windows debug build). A simultaneous relink first hit a Windows file lock. The combined SDK test later exhausted the test thread stack. Open and Import assertions were separated and rerun with the default stack. These retries do not add fixtures. The v5 import log predates a diagnostic correction. Its v5_example_file entry counted only three annotations. The additional Open check verifies seven annotations including four leaders, five page-space objects and 35 total roots. The object total did not change. All 16 packaging tests passed in `rhino9-package25.log`.

The CLI imported, inspected and rendered the generated tables file in four views (`rhino9-cli-25.log`). Black geometry has low contrast on the dark grid. This smoke check does not establish visual equivalence.

Physical picker interaction, independently authored Rhino 9 documents, external block links, other operating systems and a release build remain unverified. Next compare independent Rhino 9 documents with populated tables and nested definitions against the source. One prepared batch remains, `modeling-public-rhino5-generated-exchange` (4 fixtures and 7 objects). The recorded historical script was absent at its listed path. Packages 2–8 are open. The total number of future batches is unknown.

## Per-file counts

| Version | SDK file | Requested units | Source | Roots | Mesh substitutes | Unavailable | Editable BReps | Opaque BReps | Cages | Inactive clips |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | `v5_clip.3dm` | — | 16 | 16 | 2 | 0 | 10 | 4 | 0 | 0 |
| 5 | `v5_disk_brake.3dm` | Model and page | 77 | 77 | 0 | 0 | 62 | 4 | 0 | 0 |
| 5 | `v5_dril.3dm` | — | 23 | 23 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_example_file.3dm` | — | 35 | 35 | 0 | 0 | 7 | 0 | 0 | 0 |
| 5 | `v5_extrusions.3dm` | — | 17 | 17 | 0 | 0 | 7 | 0 | 0 | 0 |
| 5 | `v5_my_brep.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 5 | `v5_my_curves.3dm` | — | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_mesh.3dm` | Model | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_mesh_with_material.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_point_with_user_data.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_points.3dm` | — | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_spot_light.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_surfaces.3dm` | Model | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_my_trimmed_surface.3dm` | Model | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 5 | `v5_my_viewports.3dm` | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5 | `v5_rhino_logo.3dm` | — | 6 | 6 | 0 | 0 | 6 | 0 | 0 | 0 |
| 5 | `v5_ring.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 5 | `v5_teacup.3dm` | — | 6 | 6 | 0 | 0 | 5 | 1 | 0 | 0 |
| 5 | `v5_teapot.3dm` | — | 3 | 3 | 0 | 0 | 1 | 2 | 0 | 0 |
| 6 | `V6_annotation.3dm` | — | 7 | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_curves.3dm` | — | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_mesh.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_mesh_with_material.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_points.3dm` | — | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_spot_light.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_surfaces.3dm` | — | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 6 | `my_trimmed_surface.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 6 | `my_viewports.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 6 | `v6_rhino_logo.3dm` | — | 6 | 6 | 0 | 0 | 6 | 0 | 0 | 0 |
| 6 | `v6_rhino_subd_logo.3dm` | — | 12 | 12 | 0 | 0 | 0 | 0 | 6 | 0 |
| 7 | `v7_my_brep.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 7 | `v7_my_curves.3dm` | — | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_mesh.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_mesh_with_material.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_points.3dm` | — | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_spot_light.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_surfaces.3dm` | — | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_my_trimmed_surface.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 7 | `v7_my_viewports.3dm` | — | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 |
| 7 | `v7_rhino_logo_annotations.3dm` | — | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | `v7_rhino_logo_nurbs.3dm` | — | 6 | 6 | 0 | 0 | 6 | 0 | 0 | 0 |
| 7 | `v7_rhino_logo_subd.3dm` | — | 6 | 6 | 0 | 0 | 0 | 0 | 6 | 0 |
| 8 | `v8_caps_and_joins.3dm` | — | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 | `v8_section_hatch.3dm` | — | 4 | 4 | 0 | 0 | 3 | 0 | 0 | 1 |
| 8 | `v8_selective_clipping.3dm` | — | 29 | 29 | 0 | 0 | 6 | 0 | 3 | 2 |
