# Open Rhino 5 boundary recovery

## Scope

The earlier [editable recovery run](2026-12-25-rhino5-editable-recovery.md) left eight invalid BReps displayed as cached meshes. In one local archive each affected BRep has four faces and two short open edges with identical start and end vertex indices. Their endpoint separations range from 0.0000200 to 0.0000287 mm. The SDK reports valid topology and invalid geometry.

For Open and Import in model space, the native adapter tries a detached copy before the cached mesh fallback. It requires valid topology and checks each incorrectly welded edge and the next boundary edge in loop order. The short curve box diagonal must fit the model tolerance. Both endpoints and the joint gap must fit the recorded vertex tolerance, which must also fit the model tolerance. Only a pair of singly trimmed boundary edges can be separated this way. Trim directions select the correct edge ends. Each split updates the two incident edge lists and corresponding endpoint references. The copy must pass SDK validation as an open body and binary projection. Page space, definition-local coordinates and strict source validation remain outside this repair.

The C++ exception is confined to native/native_exchange.cpp because ON_Brep topology, curve proxies and object serialization belong to the SDK. The ABI is unchanged. Rust still owns resource budgets, transactions and scene publication. The native dependencies are not certified memory safe.

## Geometry evidence

Regression batch `rhino5-recovered-open-shells` derives eight payloads from the same input. It checks a failure mode outside the earlier valid-solid batch. No new source archives enter the corpus.

- All eight repaired copies passed SDK validation. Every surface, 2D trim curve and 3D edge curve kept its SDK data CRC. Each copy has seven vertices instead of five, ten edges and four faces. The adapter declined all eight when given zero tolerance, a tolerance of 0.000001 mm or an already repaired input.
- OCCT returned four faces, eleven edges and zero solids per body. A direct comparison against the original curves sampled 17 points on each of 80 edges. Maximum nearest-edge distance was below 0.000000000000008 mm across 1,360 samples. Maximum nearest-vertex distance including the new joints was below 0.0000293 mm against a 0.001 mm document tolerance. Shape serialization, readback and rigid translation preserved validity and surface area within a relative difference of 0.000001.
- The opt-in Rust test `imported_shells_support_face_edits_and_native_roundtrip` uses archive-50 payloads from `LAMYNUS_BREP_OPEN_CORPUS`. All eight passed extraction of one face, removal of a face leaving a connected remainder and native write/read with unchanged face count. Kernel health before and after the roundtrip confirmed a valid open shape, naked edges and no solid. This does not establish identical edge numbering or an exact roundtrip of the entire archive.

## Application results

| Case | Previous editable | New editable | Retained only | Mesh substitutes | Previous (s) | New (s) |
|---|---:|---:|---:|---:|---:|---:|
| A | 2 | 2 | 0 | 0 | 15.4 | 13.1 |
| B | 74 | 74 | 0 | 0 | 107.4 | 103.5 |
| C | 85 | 85 | 0 | 0 | 43.6 | 43.8 |
| D | 66 | 66 | 0 | 0 | 62.6 | 63.5 |
| E | 123 | 131 | 0 | 0 | 233.4 | 254.0 |
| F | 261 | 261 | 0 | 0 | 228.7 | 216.4 |
| Sum | 611 | 619 | 0 | 0 | 691.1 | 694.3 |

Times are sums of individual Import durations before Undo and Redo. Up to three cases ran concurrently on Windows Debug alongside other tests and compilation. CPU contention varies across runs.

Open separately checked case E with 130 editable roots and one definition member. A separate Import of E took 164.9 seconds with no other LAMYNUS tests running. That repeat is excluded from the table. Six local archive-50 files passed Import, Undo and Redo with 619 editable BReps, 0 opaque, 0 mesh substitutes and all 1125 objects accounted for. The largest mesh kept 650672 vertices and 661242 faces. Its file went from 228.7 to 216.4 seconds on Windows Debug. Summed per-file times went from 691.1 to 694.3 seconds under varying load. No aggregate speedup established.

The Windows Debug product imported an SDK-generated Rhino 9 archive, inspected the resulting project and rendered four views. The regression suite passed 58 isocurve tests with four ignored, eight version tests including 45 SDK examples and 16 packaging tests. Across the 320 SDK objects the importer reported 129 editable BReps, nine opaque and two mesh substitutes, with zero unavailable objects. These results only cover the measured inputs.

## Import cost

Rust now starts wire preparation with a 64 KiB reservation, with a one-byte retry if that window exceeds the budget. Topology and both scene owner charges use the same reservation before excess capacity is returned. This avoids a separate growth admission per body when the capacity is sufficient. Pending charges are checked before publication. A parallel budget failure can still retry serially. No mesh simplification or change to the source tolerance is involved.
