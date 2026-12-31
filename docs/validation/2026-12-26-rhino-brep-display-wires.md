# BRep display wires and 3DM import on Windows Release

All six local files passed with 619 editable bodies. The 791 BRep occurrences preserved 9,977,395 display segments. The paired sweep reduced summed Windows Release import time from 103.01 s to 80.10 s. Case B's slowest isocurve and buffer task took 2.56 s instead of 8.93 s.

## Implementation and ownership

The hatcher still intersects the oriented trim curves in UV, checks ordered finite domains and samples the same three fractions per interval. When one axis has at least four candidate cuts, the OCCT adapter builds a face-local `BRepTopAdaptor_FClass2d` and reuses it for interior probes, with periodic wrapping disabled. Non-interior classifications and OCCT failures use the original point test. Ambiguous intervals or failed edges retain the existing 3D intersection fallback. The optional classifier is local to one face and one worker. C++ is required for the OCCT face and classifier, with no added FFI, persistent native handle or cross-thread sharing. The adapter `crates/lamynus-kernel/src/editing_bridge.cpp` has SHA-256 `b6861aea2de5be8b5574d6527428dc1b01d022213f9b5aea8de9594f6cdde079`. No general native memory safety claim is implied.

Rust now considers 96 eligible independent roots at once, up from 48. This lets both expensive conversions in B start in one window. The six-worker cap, live and pending byte admission, cancellation, ordered publication, smaller retry and individual fallback are unchanged. Definitions and strict imports keep their processing order. Curve sampling, model tolerance and BRep source bytes are unchanged on this corpus.

## Timings

The [previous Release](2026-12-25-rhino-priority-release.md) and current Release ran consecutively per file, one process at a time in order B, E, F, A, C, D. The timer covers the interactive controller's Import into an existing document with a point. It excludes launch, test digests and Undo/Redo. Both runs used kernel profiling. These are wall times under variable machine load. The wire metric is the maximum of individual isocurve and buffer tasks before Import returned. It excludes GPU frame presentation. Worker times can overlap.

| Case | Editable BReps | Before (s) | After (s) | Time saved |
|---|---:|---:|---:|---:|
| B | 74 | 28.34 | 14.94 | 47.3% |
| E | 131 | 21.03 | 19.23 | 8.5% |
| F | 261 | 32.73 | 27.76 | 15.2% |
| A | 2 | 2.76 | 2.21 | 20.0% |
| C | 85 | 10.63 | 9.89 | 7.0% |
| D | 66 | 7.52 | 6.06 | 19.3% |
| Sum | 619 | 103.01 | 80.10 | 22.2% |

A separate initial sweep of A–F recorded 2.96, 21.83, 11.67, 7.08, 21.56, 35.35 s before and 2.13, 13.92, 9.89, 5.20, 15.74, 21.73 s after. In that sweep the longest wire task in B went from 5.78 to 2.25 s. In the paired sweep the two root conversion windows in B took a combined 16.35 s. Its single new window took 9.14 s. Across the six paired imports 9 groups completed with 0 serial retries. No timing guarantees extend to other files.

## Preservation and limitations

- A separate native diagnostic compared 123,470 point classifications on all 619 bodies. No cached interior decision accepted a sample rejected by the old classifier. This is finite sampling. General polygonal classification can differ close to trims.
- The updated `local_rhino_check` harness also linked against the prior Debug libraries to capture the reference display. Each occurrence digest hashes the OCCT source digest and both endpoint coordinates of every segment in buffer order. Sorted occurrence digests match across the reference and current Debug and Release. These counts include boundary edges and internal display wires. The scene checks resolve each occurrence to its document entity and verify its prepared buffers. No interactive desktop or GPU timing claim is made.
- All six original SHA-256 values matched. Source geometry digests, 6,850 faces, 16,399 edges, 10,125 vertices, 1,125 objects, 181 linked placements and four SDK mesh channel digests matched. No unavailable objects, opaque BReps, display failures or mesh substitutions. Undo and Redo restored the expected state on all six imports. Case B has 448,544 displayed segments and 74 distinct editable BReps.
- Face extraction, removal with a connected remainder and a native roundtrip were checked for 56 recovered solids and eight open shells. The same 18 disconnected choices were refused. The remaining bodies were checked for editable representation and geometry preservation. The exchange library passed 50 tests. The isocurve suite passed 60 tests with four ignored, including a repeated-knot face with a hole and eight expected segments, source picking and two display profiles. Open separately verified B with 73 editable roots. The product CLI imported an SDK-generated Rhino 9 sample, inspected its project and rendered four views.

## Reproduction

Use the checkout's existing target and SDK helper paths. Pin the two Release worker hashes after building them with `python tools/cargo_logged.py build --locked --release -p lamynus-kernel --features isolated-brep-worker --bins -j 2`. The initial compiler runs exhausted system commit. The retry used `python tools/cargo_logged.py build --locked --release -p lamynus-app --config profile.release.package.lamynus-app.codegen-units=128 --bin lamynus -j 2`. Release uses opt-level 3 and ThinLTO. The codegen setting differs from the earlier default, so timing differences include that effect. Application SHA-256 `c7457b3e6edfe3136d2a89216a713f3a4e8d1b2887b95f2b86f42c87c62f58b9`. The independent Release test was linked directly with rustc against the exact same lamynus_app library and matching optimization settings. The Cargo fingerprint dependency was checked. Run the ignored `local_import_sweep` with `LAMYNUS_KERNEL_PROFILE=1`, `LAMYNUS_LOCAL_INPUT` and `LAMYNUS_LOCAL_CASE` in ascending file size order. Early attempts under memory pressure returned the existing RAM budget error and preserved the previous document. The successful reruns used the same safety limits. All private data and raw logs remain local.
