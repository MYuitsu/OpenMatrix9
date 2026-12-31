# Parallel 3DM import and Windows Release

## Implementation

The native reader now borrows the immutable payload for the duration of each synchronous SDK read. The ON_Read3dmBufferArchive and its owned object are destroyed within the call. This removes an input copy from each of the two BRep conversion entry points. The only C++ change is confined to the existing SDK adapter in `crates/lamynus-kernel/src/legacy3dm/brep_3dm_bridge.cpp`, SHA-256 `67075281259ba7ac31fe3a89ea5e2000f53b407dff48bd5115c77753c297e076`. The C ABI and archive format are unchanged. The dependency itself is not certified memory safe.

Rust selects eligible top-level BReps after definition handling. Best-effort editable imports can submit up to four independent payloads at a time when the document budget is at least 6 GiB and available physical memory is at least 2 GiB. Each worker owns its snapshot. A shared admission callback sums pending and live storage across workers, including completed topology manifests. Cache entries are staged in source order and linked only after the group succeeds. Definitions, strict conversion and small-budget imports keep the ordinary serial path. A failed speculative conversion returns to the serial policy, preserving the existing opportunity to import an individual body as opaque when necessary. Cancellation is checked before publication.

The packed decoder uses a fixed lowercase hexadecimal lookup table and retains digit and length checks. For a decoded mesh packet of at least 2 MiB on multiple cores, Rust checks face indices and builds face vectors concurrently with positions, normals and colors. Both tasks borrow disjoint channels in a single decoded buffer. The join retains the original channel order. Worker startup failure uses the same serial decoder. A synthetic test covers full-size channels with a triangle and a quad, an invalid index in the final face and a nonfinite position in the final chunk.

## Measurements

The previous baseline is the [UV clipping sweep](2026-12-25-rhino5-display-wire-speed.md). The opt-in `local_import_sweep` test calls the interactive Controller import in a document containing an existing point. It checks that undo restores the point and redo restores the scene, source counts and sorted per-body face, edge and vertex counts. Counts and the separate editing checks do not establish exact geometry equivalence for every body. The command-line batch converter still retains native BRep payloads by design and is excluded from these timings.

The product was built with the locked Release profile and two Cargo jobs. The local tests were built with Cargo's Release test target. An auxiliary attempt to link a test directly to the product's ThinLTO archives was incompatible with their bitcode format. All reported Release timings come from the successfully linked Cargo integration test. A separate Release Import of E took 29.8 seconds and is excluded from the table. The comparable earlier Debug measurement was 61.7 seconds. The independent product executable was checked by SHA-256 after the integration build and used for the Rhino 9 smoke test.

## Application results

| Case | BReps | Earlier Debug (s) | Updated Debug (s) | Release (s) |
|---|---:|---:|---:|---:|
| A | 2 | 3.5 | 3.6 | 3.3 |
| B | 74 | 46.1 | 43.0 | 36.6 |
| C | 85 | 30.3 | 17.5 | 13.9 |
| D | 66 | 16.2 | 11.9 | 10.3 |
| E | 131 | 82.4 | 46.9 | 28.9 |
| F | 261 | 119.6 | 88.6 | 39.6 |
| Total | 619 | 298.1 | 211.4 | 132.6 |

Each duration covers interactive Import before Undo/Redo. Three test processes at most, same file ordering. Totals sum individual elapsed times. The Debug run includes profiling and overlaps a release build. These are observations under varying CPU load. The Release column includes compiler optimization.

Release and Debug passed interactive Import, Undo and Redo on six local archives with all 619 BReps editable, all 181 linked placements and 1125 objects accounted for. Summed import durations were 298.1 seconds in prior Debug, 211.4 seconds in updated Debug and 132.6 seconds in Release. Debug profiling recorded 154 successful conversion groups and 0 serial retries. Both runs counted 6,850 faces, 16,399 edges and 10,125 BRep vertices. The largest mesh retained 650,672 vertices and 661,242 faces. The comparison against a direct openNURBS read covers ordered double coordinates, float normals, colors if present, and face indices including triangle encoding. All four mesh channel SHA-256 values matched, including after Undo/Redo. The local files contained no mesh vertex colors, so the synthetic decoder test covers those. All six original file digests remained unchanged.

The Windows Release smoke test imported an SDK-generated Rhino 9 fixture, inspected the resulting project and rendered four views. Open separately checked E with 130 editable roots and one definition member. Debug regression checks passed 50 exchange tests, 59 isocurve tests (four ignored), eight version tests including 45 SDK archives, and the 56 solid and eight open-shell payload edits. The single-shell API refused the same 18 disconnected remainder choices. The targeted face tests exercised extraction, connected removal and native roundtrip. This does not establish universal openNURBS coverage.
