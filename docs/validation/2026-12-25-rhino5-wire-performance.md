# Parallel BRep display preparation for 3DM

This remeasures the six cases in [the recovery run](2026-12-25-rhino5-import-recovery.md). Batch `rhino5-local-jewelry-20261225` still has six fixtures. All use archive 50 and millimetres. The input files and detailed logs stay private.

## Execution

The geometry path first tries editable OCCT conversion. These changes take effect after conversion and leave model geometry, the BRep conversion tolerance, curve clipping algorithm, tessellation density and fallback policy unchanged. Rust schedules the default face isocurves and display buffers from immutable BRep source text. Each invocation of the existing OCCT adapter parses its own shape. No kernel handles, UI pointers or mutable document access cross worker boundaries. The native library still has its own safety and temporary allocation limits.

The first implementation processed groups of up to six independent roots. In a profiling run on B, three of 74 tasks spent 41.6, 36.1 and 12.0 seconds on isocurves and display buffers. Task durations can overlap. The final scheduler starts bodies with more faces first within windows of up to 80 roots. Workers take the next available body. Source stamps identify completed buffers and installation still follows scene order. Block occurrences use the original path, which can share display buffers between copies.

At most six lanes including the caller participate, with the count limited to 60% of logical processors rounded down, at least one. A document budget below 6 GiB or available RAM below 2 GiB selects the serial path. Stack and result reservations precede worker startup. The existing account owns each prepared display. Workers finish before installation begins. If parallel preparation exceeds budget, that batch is released before a serial retry. Cancellation and validation errors prevent publication.

## How to interpret the measurements

The Windows Debug test calls `Controller::import_3dm` in a nonempty document and checks Undo and Redo afterwards. Import seconds exclude Undo and Redo. Cases are ordered by increasing source file size. The baseline used up to four simultaneous test processes. The two scheduling experiments used up to three. Other tests and builds overlapped, so these are elapsed times under varying load. The sum of per-file timings differs from total wall time. There is no Release benchmark or direct comparison of the user models against Rhino viewports.

## Import results

| Case | Serial baseline (s) | Fixed groups (s) | Work queue (s) | Reduction from baseline | Editable BReps | Retained BReps | Replacement meshes |
|---|---:|---:|---:|---:|---:|---:|---:|
| A | 17.6 | 19.1 | 16.3 | 7.6% | 2 | 0 | 0 |
| B | 147.4 | 137.5 | 80.7 | 45.3% | 74 | 0 | 0 |
| C | 43.4 | 43.5 | 37.7 | 13.2% | 51 | 34 | 0 |
| D | 85.2 | 69.9 | 70.5 | 17.2% | 66 | 0 | 0 |
| E | 685.4 | 351.4 | 257.4 | 62.4% | 101 | 22 | 8 |
| F | 530.6 | 507.2 | 411.0 | 22.5% | 261 | 0 | 0 |
| Sum | 1509.7 | 1128.6 | 873.6 | 42.1% | 555 | 56 | 8 |

Each of the three runs passed Import, Undo and Redo on all six cases. Per-file source counts, roots, definition membership, linked placements, scene counts, editable and retained BRep counts and mesh vertex and face counts matched the baseline. All six original SHA-256 digests were unchanged. The 1,125 inputs yielded 1,116 roots and nine definition members including 181 placements. All 56 retained BReps have a display. Eight invalid BReps use cached meshes. Full editability of these 64 bodies remains open. No missing objects were reported.

The first scheduling experiment was also profiled on A and B in sequence, taking 12.1 s and 142.5 s respectively. The table uses the main sweeps only. Source logs are local under `build/logs/rhino-{tuned,wire,pool}-*.log`.

## Checks and limits

The eight Rhino version tests passed including the 45-file SDK corpus, unit handling and linked partial blocks. The 82-body test is batch `brep-wire-order`. These runs reuse the version fixtures. No new private source content is included.

The regression `independent_brep_wire_batches_match_serial_buffers_and_root_order` opens one synthetic document with 82 distinct box BReps under two memory profiles. It compares the complete vertex, triangle and edge buffers, interior-wire presence and root order across a full and a partial window. This new fixture covers a scheduling boundary absent from the smaller tests. It is independent of the six original files. The isocurve integration suite passed 58 tests with four ignored.

The remaining prepared batch is `modeling-public-rhino5-generated-exchange` (four fixtures, seven objects). Packages 2–8 remain open. The total number of future batches is unknown. Next isolate expensive trimmed-face clipping and measure independent files saved by Rhino 9.
