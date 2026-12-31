# Recovering local Rhino 5 geometry in Lamynus

The six files in [the original measurement](2026-12-25-rhino5-local-import.md) form batch `rhino5-local-jewelry-20261225`. All are archive 50 models in millimetres. The SDK read all six before the changes. The first application run accepted B and rejected the other five. This remeasurement uses the same cases in order of increasing file size. Filenames, source bytes, per-object IDs, images and full logs stay private.

## Changes to the geometry reader

- A and F use a checked chunked transfer of mesh positions, face indices, normals and colors. Double coordinates and triangle or quad boundaries survive transfer. A contains a mesh with 73,828 vertices and 117,022 faces. F contains 650,672 vertices and 661,242 faces. The reader does not simplify either mesh.
- C contains dangling history links. The geometry reader warns and leaves the unresolved links in the original source. It still checks references required to place objects. Two legacy polycurves use an SDK NURBS conversion that preserves their locus but can change parameterization.
- D contains two non-affine last rows caused by roundoff. Normalization requires valid definition bounds and a worst-case homogeneous-coordinate error of at most 32 times double precision epsilon. The ordinary transform checks still run afterwards.
- E contains eight invalid BReps. A substitute requires valid cached meshes on every face. Each replacement is reported and counted. It preserves a mesh for display and loses BRep editing. The process does not repair the defective topology.
- The SDK adapter uses a separate geometry projection mode. Strict retained projection and export keep their existing validation. Source archives remain unchanged. This is a targeted recovery path for Open and Import, with no guarantee of a lossless export.

Rust owns decoding, admission, transactions, undo and scene preparation. The C++ exception covers SDK access to instance transforms, source history, polycurves and native face caches and their transfer through the isolated bridge. The Windows adapter used here has SHA-256 `1673ae7b5142268443117e9c38ca28b5713333822bde230db35ac012f46c33e4`. See [provenance](../../native/provenance.json) for the source hash. Native libraries retain their own memory-safety risks.

## Measurement method

Run the ignored `local_import_sweep` integration test in `lamynus-app` with the OCCT runtime, configured exchange adapter, worker digests and `LAMYNUS_LOCAL_INPUT` pointing to an external folder. `LAMYNUS_LOCAL_CASE` selects one zero-based case after sorting by size and path. The test creates a document with one point and calls the same Controller Import used by the desktop application. It checks transaction isolation on refusal, verifies the root and definition member count against the summary, resolves instance definitions, checks the scene and undoes and redoes each successful import. The time column stops when Import returns. It excludes the subsequent Undo and Redo checks.

The SDK geometry projection alone took 1.09–5.59 seconds per file in a separate run. Import also pays for editable topology conversion, clipping face isocurves, scene buffers, memory admission and history. Local sampling found repeated full-document checks while the wire buffers grew and expensive OCCT intersections. The revised wire reservation grows in bounded increments with an exact-size retry on budget pressure. Extra capacity remains charged and is released once actual size is known. Mesh baseline validation reuses the geometry digest while checking immutable data. The development and test profiles optimize core and exchange code plus two serialization and hashing dependencies. This increases clean build time.

With a document budget of at least 6 GiB the application scales the point and node limits with available budget up to 32 million each. These limits also affect other documents in that application. Explicit point overrides still take precedence. Large geometry projection is capped at 128 MiB of source, 256 MiB of output and 1 GiB of native committed memory, with a separate one-million vertex and face ceiling per mesh. These are ceilings. Byte, physical-memory and cancellation checks still apply.

## Application results

| Case | Source | Roots | Definition members | Instances | Editable BReps | Opaque BReps | Mesh replacements | Import (s) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 5 | 5 | 0 | 0 | 2 | 0 | 0 | 17.6 |
| B | 103 | 102 | 1 | 29 | 74 | 0 | 0 | 147.4 |
| C | 130 | 128 | 2 | 18 | 51 | 34 | 0 | 43.4 |
| D | 384 | 382 | 2 | 26 | 66 | 0 | 0 | 85.2 |
| E | 175 | 174 | 1 | 42 | 101 | 22 | 8 | 685.4 |
| F | 328 | 325 | 3 | 66 | 261 | 0 | 0 | 530.6 |
| Total | 1125 | 1116 | 9 | 181 | 555 | 56 | 8 | — |

All six reported zero unavailable objects and zero missing BRep displays. Root count plus definition membership reconciles with the independent SDK inventory. The instance count is included in these totals. All six passed Undo and Redo. Source file SHA-256 digests were unchanged.

Intermediate runs admitted A–D. E and F hit the original scene point budget without modifying the existing document. The revised run used the default RAM-derived limits without overrides. The timings are concurrent Debug measurements on Windows. Only B had a successful original baseline (140.6 seconds). The other five original attempts only measured rejection. Check the local logs under `build/logs/rhino-tuned-*.log` for application receipts and the separate SDK and wire tests.

B took 147.4 seconds and 148.6 seconds on repeat, compared with 140.6 seconds originally. A, C and D took 19.9, 44.8 and 97.1 seconds before the final wire reservation change. E and F took 733.3 and 1118.2 seconds in that run. Concurrent workload and native geometry cost vary. The oldest superseded F timing run was stopped after a newer run reproduced its point-budget refusal. Retries do not add fixtures.

SDK and application regression checks passed 8 version tests and 13 file contract tests. The isocurve suite passed 57 tests with 4 ignored. The exchange library passed 49 tests, retained baselines 22, selected application limits and Rhino tests 5, and package tests 16. The production Debug executable imported a generated version-90 model with populated tables, inspected the project and rendered four views.

## Additional checks

The new batch `rhino-affine-roundoff` distinguishes harmless serialization noise from an actual projective transform, which the earlier SDK corpus did not isolate. Two generated archive-90 fixtures passed their respective expectations. The geometry reader retained all 20 linked placements in the near-affine case. Strict projection refused the modified matrix. Both modes rejected the projective control. The SDK corpus `rhino-sdk-corpus` covers another 45 files with 320 source objects. Application tests cover Open and Import, missing units, partial definitions and generated archives through version 90. These checks do not establish full compatibility with every Rhino release or plug-in.

## Scope and follow-up

The tests run headlessly on Windows. They do not verify interactive dialogs, exact visual equivalence with Rhino, editability of every face or Release performance. The remaining prepared batch is `modeling-public-rhino5-generated-exchange` with four fixtures and seven objects. Packages 2–8 remain open. Total remaining batches are unknown. Next check independent files saved directly from Rhino 9 and measure the cost of clipping face wires on dense models.
