# Windows 3DM Import regression with local Rhino 5 documents

Batch `rhino5-local-jewelry-20261225` tests six additional user-supplied files. This exercises larger meshes, complex BReps, history references and linked instances absent from the previous SDK-only sweep. Files remain private. No project, filenames, images or model bytes are included in this record.

The read-only inventory uses the pinned openNURBS 9.x library. C++ is limited to accessing ONX_Model, native validity checks and geometry counts. The LAMYNUS measurement uses Rust Controller::import_3dm with the standard desktop limits, the Windows debug profile, the isolated exchange adapter, default OCCT features and a fresh document containing one point per case. Failure checks compare the transaction snapshot and undo stack length. Success checks keep the point, count the new roots and exercise Undo and Redo. This is a headless check. The standalone command line uses retained BReps and has separate timing.

| Case by increasing file size | Source objects including definition members | Result |
|---|---:|---|
| A | 5 | Refused. The largest mesh has 73,828 vertices and 117,022 faces. The per-array limit is 65,536. |
| B | 103 | Imported in 140.6 seconds. 74 editable BReps, 29 instance references, 37 layers and one definition. 102 new roots and one definition member account for the 103 source objects. No unavailable objects or mesh replacements. |
| C | 130 | Refused. A history antecedent does not resolve to a model geometry record of the expected type. |
| D | 384 | Refused. Two instance transforms have small nonzero terms in the last row and a final element of 0.99999999999999989. The affine test uses exact equality. |
| E | 175 | Refused. Eight BReps fail SDK validity. Edge 4 has the same start and end vertex but the edge curve is not closed. |
| F | 328 | Refused at the 64 MiB source byte limit. Independent inventory also found a mesh with 650,672 vertices and 661,242 faces. |

The SDK opened all six archives and identified millimetres in every model. This does not establish geometry validity. LAMYNUS imported one and refused five. These are real-file regressions and do not change the 45/45 result on the separate SDK corpus.

The initial command-line conversion on B timed out after 180 seconds. The retry completed in 466.5 seconds with 74 opaque, displayable native BReps and 102 roots. The resulting schema 7 file was rejected by the separate `--inspect` path. The application Open path used by `--render-4` loaded it and rendered the geometry in all four views. The editable import and retained conversion are distinct paths. Neither the retry nor the render adds a fixture. Visual equivalence with Rhino and interactive desktop operation remain unverified.

The all-files test finished with a failed assertion because five imports were refused. All five refusals preserved the transaction snapshot and undo depth. The successful import passed Undo and Redo with the original point preserved. Local evidence is in `build/logs/rhino-private25-*.log` and `build/logs/rhino-private25-*.jsonl`. The SDK inspection and temporary test harness ran separately. Cargo built the integration executable but could not replace a running CLI binary. The compiled test was executed directly against the configured workers. No changes were made to production code.

Next isolate a synthetic block transform with a last-row roundoff error and a missing history reference. Preserve all valid placements and the original source. Measure any geometry recovery and memory changes separately. The outstanding independent measurement is `modeling-public-rhino5-generated-exchange` (4 fixtures, 7 objects). Packages 2–8 remain open. Total future batches unknown.
