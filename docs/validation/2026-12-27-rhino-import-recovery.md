# Rhino 6–9 geometry recovery and Release validation

Windows · 2026-12-27 · LAMYNUS-L2-03-15 and LAMYNUS-L2-01-13

The [first audit](2026-12-27-rhino-6-9-import-audit.md) found 44 unavailable records. The repeat of `rhino6-9-import-audit-20261227` represented all 909 geometry records on both Open and Import. This includes block members once per definition. The four light components are separate. The 186 successful transactions cover 93 files.

| Rhino | Files | Geometry records | Recovered | Unavailable | Editable BReps | SubD cages | Clipping surfaces |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 6 | 21 | 202 | 11 | 0 | 12 | 6 | 0 |
| 7 | 22 | 211 | 11 | 0 | 13 | 6 | 0 |
| 8 | 13 | 204 | 11 | 0 | 13 | 3 | 3 |
| 9 | 37 | 292 | 11 | 0 | 30 | 15 | 3 |

## Changes and checks

- Four files required separate choices for three embedded definitions each. Explicit millimetres matched the known source fixtures and recovered 24 records. The dialog supports individual scales by ID and a shared choice for listed blocks. A partial resolution requests only the remaining definitions. No mutation occurs during unit requests. Open starts unsaved and Import adds one undo step.
- Eight mixed-unit controls recovered eight unplaced members without creating placements. Eight point clouds kept their per-point values 1.5 and 2.5, independent of coordinate scale. Four TextDots became editable text at the original anchor. Each of these four blocks kept 20 linked placements and two members through LAMYNUS save and reopen. The SDK adapter reads the original ON_PointCloud channel and ON_TextDot anchor and label. Rust handles host metadata, document admission, decisions and history. Retained-only preservation policy stays separate.
- After reopening each LAMYNUS project, the harness compared root and member geometry and placements, definition targets, selected extension payloads and counts. It checked Import Undo and Redo against a document containing a point. The two routes produced identical counts per source, including 108 embedded definitions and 208 placements. None of the 68 BReps became a mesh or opaque record.
- The 26 SDK originals (11 V6, 12 V7 and 3 V8) and their archive 90 rewrites matched on counts. The other 41 generated files cover inventory presets, simple archives and tables. All 37 archive 90 inputs were SDK generated. There was no desktop Rhino 9 file. The local SDK pin was `3f83e25d9f65bae2bf2a476ad73d7161796f2e6c`.

## Display and geometry

- Rust clips derived triangles, wire segments, curves and points for enabled assigned model planes in the same import namespace. The original entity, topology, cage and picking geometry remain intact. Model views share those planes because source viewport IDs have no direct mapping to LAMYNUS cameras. Selection uses source object IDs and layer indices. Editing a section does not split the solid. Filled section caps, page layouts, matching per-camera visibility, picking only the visible fragments and desktop appearance remain outside the verified result.
- On these SubD cages, two refinement steps previously differed by up to 0.381123 mm. LAMYNUS now reweights smooth edges at darts and creases using the number of faces in the incident sector. The new behavior applies to imported Rhino cages. An independent openNURBS check recomputed refined vertices after clearing derived caches on a copy. The original V6 file had cached positions that differed from fresh evaluation. For each route, the maximum bidirectional nearest-vertex distance across 151,660 displayed vertices in 30 cages was 5.73e-14 mm. This measures the sampled refinement and does not certify the analytical limit surface. Variable edge sharpness can still require a mesh fallback.
- Four-view images compared V6 NURBS, V7 SubD, V8 section hatch and V8 selective clipping with SDK rewrites in archive 90, independently on both routes. All eight pairs were byte-identical. The earlier discrepancy was 421 pixels. These images compare LAMYNUS runs. They do not certify agreement with desktop Rhino.
- The nonuniform PolyCurve test now checks its domain, knots and nine positions against the SDK. Mirror and Explode tests attach independent display data to retained bodies in their new document. A corrupted body still has to fail export without replacing an existing destination.

## Six jewelry files and performance

The `rhino5-local-jewelry-20261225` batch reused six archive 50 files. The 1,125 source objects included 619 editable BReps and 181 linked placements. Geometry hashes, topology counts (6,850 faces, 16,399 edges and 10,125 vertices), mesh channels and wire digests for 791 occurrences and 9,977,395 segments matched earlier results. Every Import passed Undo and Redo. No opaque body, missing object, substitute mesh or unavailable display was reported. Separate editing checks passed for the 56 previously recovered solids and eight shells, including extraction, removal with a connected remainder and native roundtrip. The 18 removals that would disconnect a body were refused. The remaining bodies were checked for editable representation and geometry preservation.

The final build retains the six-worker limit for concurrent OCCT conversions. Shared memory checks, smaller retry windows and serial fallback remain in place. Three paired sweeps varied the order of the previous and new Release harnesses by file, with their respective native readers. The reader used as a baseline already contains the object recovery fixes. Only the import call is timed. Case IDs follow ascending source size. The table reports medians per file and the sums of those medians. The three observed totals in seconds (previous → updated) were 73.89 → 52.59 / 70.73 → 49.09 / 74.47 → 50.85. This includes scheduling variation.

A trial with only the scheduling change and the shared baseline reader took 59.20 seconds compared with 57.09. Raising parallelism alone did not show a benefit. With the faster reader and ten workers, the sum of per-file medians was 56.74 seconds versus 64.33 in three paired sweeps. However, in case E the median BRep conversion stage rose from 6.17 to 11.88 seconds and the median import rose from 13.64 to 16.18 seconds. We discarded the higher limit. The table below uses only the final build and its paired baseline. The final SDK adapter reuses a bounded input buffer populated during the first file hash pass for geometry projections of 1–128 MiB. It rechecks the held source, retains the streaming path if allocation fails, moves packed JSON payloads and writes geometry output without text translation on Windows. The first buffer prototype triggered an SDK diagnostic for an invalid initial version and was discarded. The packaged reader initializes with the SDK version before reading the actual file properties.

In a separate trial of geometry projection and output capture, elapsed time for the six files changed from 10.32 to 8.56 seconds. The before and after projection output matched byte for byte across the 93 files. For three of the six additional files the SDK generated different image IDs even on repeated baseline reads. Excluding only those image ID fields, the six projection responses matched. All 93 original controls were smaller than one MiB. The additional reader check used SDK rewrites of the smallest jewelry model into formats 60–90. Each of the four files was larger than 6 MB and kept five records. Both readers produced identical output and rejected all eight one-byte truncation and trailing-byte variants. These temporary controls and the extra timing runs add no independent source models. The paired end-to-end import timings below include conversion and scene work.

| Case | Prior (s) | Updated (s) | Change | Editable BReps |
| --- | ---: | ---: | ---: | ---: |
| A | 2.59 | 1.71 | -34.2% | 2 |
| B | 11.55 | 9.72 | -15.8% | 74 |
| C | 10.81 | 7.15 | -33.9% | 85 |
| D | 5.76 | 4.37 | -24.1% | 66 |
| E | 18.13 | 11.38 | -37.2% | 131 |
| F | 24.64 | 16.65 | -32.4% | 261 |
| **Σ** | **73.49** | **50.98** | **-30.6%** | **619** |

Across those runs, the sum of per-file medians for the BRep conversion and caching stage alone changed from 29.76 to 28.23 seconds. That stage rose from 7.97 to 8.62 seconds on case F even though its overall Import time fell. Times reflect this machine and its workload.

## Reproduction and remaining coverage

Build the pinned openNURBS adapter with `tools/build-native-exchange.ps1` and use its matching SHA-256. Build the isolated kernel workers with `python tools/cargo_logged.py build --locked --release -p lamynus-kernel --features isolated-brep-worker --bins -j 2`. Use `python tools/cargo_logged.py build --locked --release -p lamynus-app --config profile.release.package.lamynus-app.codegen-units=128 --bin lamynus -j 2` with the matching worker digests and OCCT runtime. The local test executable used the Release app library selected by the Cargo fingerprint. Use `local_rhino_check` with `LAMYNUS_LOCAL_INPUT` for the six-file comparison. Private geometry and raw performance logs are kept outside tracked sources.

- Release app SHA-256 `0f2419190a545c2f8dc19e3206ae2a58dca20ad4ae89a9040be5374d0e3cda0c`. Exchange adapter SHA-256 `73ec0eb129901952482d38a3206900ea6eeafb58189b610a73258a0962c23296`.
- The extended L2 suite passed 59/59 and rhino_versions passed 8/8. The app library passed seven filtered checks, lamynus-exchange passed 50 and lamynus-3dm passed eight. Four truncated files and a projective placement were rejected. The roundoff control imported successfully. After the reader optimization, all 59 L2 tests and the six focused version tests passed again before restoring the worker limit. The final Release rechecked both batches, the six CLI controls, 16 images and the independent SubD samples. These tests overlap with the main fixtures.
- An early run used a stale native executable fingerprint and was rejected. The rerun used the verified matching pair. Cargo linked the Release application. Both the intermediate and final invocations exited with Windows error 5 during the subsequent copy because an existing executable was open. The older executables were renamed without closing any sessions. The newly linked deps/lamynus.exe was copied to target/release/lamynus.exe and the two file hashes matched. The CLI used that exact copy. A future Cargo run may relink it. The matrix used the corresponding Release library. Retries add no fixtures.
- One prepared batch remains, `modeling-public-rhino5-generated-exchange` (four fixtures, seven objects). Packages 2–8 remain open. Total future batches unknown. Next, use a file authored directly in desktop Rhino 9 to check viewport assignment, units, section graphics and SubD against a matching desktop view.
