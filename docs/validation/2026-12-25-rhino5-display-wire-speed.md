# Faster default BRep wires for 3DM Open and Import

## What changed

Profiling showed that clipping every surface knot with a separate OCCT 3D boolean was expensive even for small bodies. The existing default display path now builds the oriented trimming boundary once per face. It intersects the same U and V lines with the face pcurves using OCCT's 2D hatcher. It creates 3D segments on the original surface isocurve using the resulting parameter intervals. Both occurrences of a seam and inner loops participate.

The adapter publishes only complete cuts. Missing or unsuitable pcurves, failed transitions, empty, unbounded or unordered intervals, degenerate edges and rejected point classifications return to the original 3D operation. Each candidate interval is checked at 15%, 50% and 85%. The same request limits, output caps and cancellation checkpoints apply. This is a display calculation. It does not decimate source meshes, remove faces, change the import tolerance or replace the explicit ExtractIsocurve algorithm.

The C++ exception in `crates/lamynus-kernel/src/editing_bridge.cpp` only uses native OCCT face, hatching, classification and edge APIs. Source SHA-256 is `7e9de22de230dd75c499334c5727d286ecd22f8b38775a43d1e25d98f2636d93`. No ABI or new dependency is needed. Rust retains worker scheduling, allocation admission, document ownership and publication. Native dependencies are not certified memory safe.

## Six-file Import sweep

| File | Editable BReps | Prior seconds | New seconds | Reduction |
|---|---:|---:|---:|---:|
| A | 2 | 13.1 | 3.5 | 73.6% |
| B | 74 | 103.5 | 46.1 | 55.5% |
| C | 85 | 43.8 | 30.3 | 30.8% |
| D | 66 | 63.5 | 16.2 | 74.4% |
| E | 131 | 254.0 | 82.4 | 67.6% |
| F | 261 | 216.4 | 119.6 | 44.7% |
| Sum | 619 | 694.3 | 298.1 | 57.1% |

Windows Debug, up to three cases in parallel. Times measure each Import before Undo and Redo. The sum excludes the separate repeat and differs from elapsed wall time. Other concurrent work and CPU load vary.

All six local archives passed Import and Undo/Redo with 619 editable BReps, 181 linked placements and zero mesh substitutes or unavailable objects. Summed Windows Debug Import durations decreased from 694.3 to 298.1 seconds (57.1% less time). Open separately verified 130 editable roots and one definition member in case E. The largest mesh retained 650,672 vertices and 661,242 faces. Other root mesh counts, source totals and scene counts match the baseline. All original file digests were unchanged.

When timed separately from the other five files, E dropped from 164.9 to 61.7 seconds. The repeat overlapped a brief test link. These timings are separate from the table. The first checked sweep took 323.7 seconds. A concurrent worker rebuild invalidated a fingerprint in the separate SDK suite. The final timings use the repeat after rebuilding the test host with the matching worker fingerprints. No fingerprint check was bypassed. The isocurve suite passed 59 tests with four opt-in cases ignored. All eight version tests and 16 packaging tests passed. The Debug app imported an SDK-generated Rhino 9 archive, inspected its project and rendered four views.

## Validation method

The first implementation without point checks finished the six imports in a summed 299.0 seconds. A separate probe of 611 SDK-valid bodies found two outside points on one very short interval among 121,071 samples. This led to the classification check and a complete rerun including the eight recovered bodies. Timings below use the checked implementation.

In a separate comparison of 30 selected bodies, 76 of 1,529 fast cuts had summed lengths differing by more than 0.001 mm from the 3D boolean. The boolean omitted some short pieces and sometimes placed endpoints differently from the pcurves. Default display output need not be bitwise identical. Sampling checks are evidence at the sampled positions only. They cannot prove exact equivalence over every interval or detect all missing segments.

The new regression `default_wires_preserve_all_intervals_on_mirrored_trimmed_faces` checks the eight endpoints of four intervals including oblique intersections at two holes, for both directions of the plane U axis. An initial attempt to construct the second fixture via the unsupported reversed-trim exporter was rejected before clipping. The test now mirrors the plane basis. Existing tests cover boxes, cylinders, clipping, internal knots, cancellation and resource refusal.

An external OCCT probe repeated the calculation on all 619 BReps, including valid copies of the eight recovered open shells. Of 39,120 default wire requests, 38,457 passed the fast path and 663 went to the fallback path. Five samples per accepted interval at 10%, 30%, 50%, 70% and 90% yielded 205,780 checks. OCCT classified every sampled point as inside or on the face. The largest distance between a sampled isocurve point and the corresponding surface evaluation was below 1.1e-14 mm. The checks reuse the OCCT classifier and include four fractions beyond the runtime samples.
