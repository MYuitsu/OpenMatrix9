# Windows Release performance for six local 3DM models

## Changes

Rust schedules up to 48 independent roots per window for best-effort editable imports. At most six workers claim the largest remaining archives first. Their pending and retained bytes count against a shared reservation. Windows publish in input order, including archive hints. A refused large window retries at four roots before returning to individual conversion. Definitions, strict imports, cancellation and the low-memory fallback retain their existing policies. Display workers prioritize larger serialized bodies within a bounded window of 288 roots. Geometry tolerance, tessellation, wire clipping and source retention policies are unchanged.

The native exception is confined to the existing OCCT adapters. Assembly reuses a successful topology check while the shape stays unchanged. Repaired shapes, new solids, converted NURBS shapes and deserialized bodies still undergo validation. The OCCT output stream charges each write against its byte limit before buffering up to 8 KiB. It flushes before ending a descriptor or a shape set and propagates callback refusal. Rust still owns hashes, scheduling, document data and the transaction. No ABI or file format changes. These checks do not certify native memory safety.

- `crates/lamynus-kernel/src/legacy3dm/ThreeDmBrep.cpp` SHA-256 `94f1159ccb302731139adf4e0735b2ad9e46e0ef726c6607f418dd352e048b33`
- `crates/lamynus-kernel/src/legacy3dm/brep_3dm_bridge.cpp` SHA-256 `4514ae524ef66dcea7d3759a252afab02ced8201c03505969f9d6d34e74a1d2e`
- `crates/lamynus-kernel/src/brep_bridge.cpp` SHA-256 `35ccd86460e3d881eb4701e49ab17904bc1890922fdd2f56c4bdb43e793a632c`

## Reproduction

Use the pinned Windows native workers, OCCT 8.0.1 runtime and the existing SDK exchange helper. Build with `python tools/cargo_logged.py build --locked --release -p lamynus-app --bin lamynus --test local_rhino_check -j 2`. Tested executable SHA-256 `ee4056345d3e78cafebc3a5d1a1d38288e4709a0272d4a1a8d172f98a7b9c4b2`. Run the ignored `local_import_sweep` with `LAMYNUS_LOCAL_INPUT` pointing to the external corpus and `LAMYNUS_LOCAL_CASE` set to an index in ascending file size order, A through F. Private files and raw logs stay local. The timer covers interactive Controller Import into a document containing a point. It excludes subsequent digest comparisons and history operations. The batch conversion CLI has a separate opaque retention policy.

The [earlier Release](2026-12-25-rhino-release-parallel-import.md) is the baseline. Priority tests use kernel profiling. The six-file comparison uses the same F, E, C, B, D, A submission order with three processes and profiling off. Totals sum command times, which overlap when processes run concurrently. Measurements vary with contention and filesystem caching.

## Three priority cases, one process at a time

| Case | BReps | Before (s) | After (s) | Time saved |
|---|---:|---:|---:|---:|
| B | 74 | 28.41 | 19.27 | 32.2% |
| E | 131 | 26.13 | 16.44 | 37.1% |
| F | 261 | 34.11 | 21.66 | 36.5% |
| Sum | 466 | 88.65 | 57.38 | 35.3% |

## All six cases, up to three processes concurrently

| Case | BReps | Before (s) | After (s) | Time saved |
|---|---:|---:|---:|---:|
| A | 2 | 3.27 | 2.03 | 38.0% |
| B | 74 | 36.64 | 23.72 | 35.3% |
| C | 85 | 13.88 | 9.56 | 31.1% |
| D | 66 | 10.34 | 5.83 | 43.6% |
| E | 131 | 28.85 | 16.99 | 41.1% |
| F | 261 | 39.62 | 25.43 | 35.8% |
| Sum | 619 | 132.60 | 83.56 | 37.0% |

## Preservation checks

For each source, the opt-in test hashes each serialized OCCT body, sorts the 32-byte hashes and hashes the resulting sequence. This preserves multiplicity and ignores fresh document IDs. The prior Debug libraries were linked to the updated test to get reference digests. All six document digests matched in current Debug and Release and again after Undo and Redo. The earlier Release logs also match the current per-file totals of faces, edges and vertices. All six input SHA-256 values stayed unchanged.

The six files retained 1,125 objects including 1,116 roots and nine definition members, 181 linked placements and 619 editable BReps with 6,850 faces, 16,399 edges and 10,125 vertices. No unavailable objects, opaque BReps, mesh substitutions or missing BRep displays. The four original meshes matched the direct SDK channel digests. Debug completed 16 conversion windows with zero serial retries. Open separately verified E with 130 editable roots and one editable definition member.

## Regression scope

The face-edit tests exercised extraction, removal with a connected remainder and native roundtrip on the 56 recovered solids and eight open shells. The same 18 disconnected removal choices were refused. This targeted editing check covers 64 bodies. The six-file tests check representation and geometry for all 619. Regression tests passed for exchange (50), kernel BRep (40, three ignored), isocurves (59, four ignored) and Rhino versions (eight). The separate SDK suite covers 45 archives and 320 objects, including nine BReps still retained as opaque. The Release application imported a generated Rhino 9 fixture, inspected its project and rendered four views. Full SDK and desktop parity remain unproven.

## Paired repeat of the priority imports

The second pass ran the previous and updated Release consecutively on each file. Means include the first isolated pass and the paired repeat, both in seconds.

| Case | Before 2 | After 2 | Mean before | Mean after | Reduction |
|---|---:|---:|---:|---:|---:|
| B | 24.85 | 19.13 | 26.63 | 19.20 | 27.9% |
| E | 23.39 | 15.87 | 24.76 | 16.16 | 34.8% |
| F | 29.65 | 21.65 | 31.88 | 21.66 | 32.1% |
| Sum | 77.89 | 56.65 | 83.27 | 57.01 | 31.5% |
