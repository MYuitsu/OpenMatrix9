# Editable Rhino 5 BReps and large meshes

This is a remeasurement of [the six local files](2026-12-25-rhino5-wire-performance.md) in batch `rhino5-local-jewelry-20261225`. All six have model units of millimetres. The source files, names, extracted ON_Brep records and per-object identifiers stay outside public evidence.

## Native diagnosis and recovery

A separate openNURBS and OCCT probe replayed the old adapter against all 208 valid BReps in C and E. Of its 56 refusals, 50 were seam endpoints outside the initial construction tolerance and six were OCCT interpolation failures synchronizing a planar trim with a 3D curve.

- For the seam case, increasing vertex tolerance alone recovered 16 bodies. Another 34 still had disconnected loops because adjoining edges were making independent vertices. The retry now binds both seam and adjoining edges to the same original face-local vertex identities. The source tolerance can increase the initial 0.0000001 mm allowance only up to the document tolerance of 0.001 mm in these files. No vertex is moved by this retry.
- For the planar case, changing the synchronization tolerance did not resolve the error. An out-of-range exception from OCCT synchronization on a planar face triggers a fresh assembly with non-seam planar edge splines reparameterized to the unit interval. This requires matching source and spline domains. The UV spline is aligned to the same interval. Control points, weights and multiplicities are preserved. Parameters of derived curves may differ from the originals.
- Both retries discard the incomplete attempt. Each option can be activated only once. All normal sewing, solid construction, winding and topology checks still apply. The source archive and fallback policy remain unchanged.

The C++ exception in `crates/lamynus-kernel/src/legacy3dm/ThreeDmBrep.cpp` is limited to the existing SDK and OCCT construction APIs, including native exception handling. Source SHA-256 is `1c93ce24d50ef160cbbf048e78bdaeacc372fe4d59a8934979918593fdd0d012`. No FFI signature changed. Safe Rust owns resource admission, data checks and publication. The native dependencies are not certified memory safe.

## Shape checks

The new regression `rhino5-recovered-solids` reuses 56 individual solid records from the two files. It isolates the previously unavailable conversions, not 56 more source documents. Every result was a single valid solid with the original face count. A local probe sampled each source edge at 17 parameters, 13,294 samples in total. Maximum distance to the nearest output edge was 2.46e-10 mm or less. Maximum source vertex distance to an output vertex was 0.00010641 mm. This is a one-way sample, not proof of equality over the full trimmed surfaces.

All 56 passed BRep serialization, reloading and translation of a detached copy. A separate native test exported each result to an archive-50 ON_Brep object buffer and read and converted it again. All retained solid status and face counts. Relative changes in integrated volume and area were at most 7.36e-7 and 7.66e-7 respectively, measured between converted and reimported geometry. This checks individual records, not a complete Rhino document export.

## Mesh and scene accounting

Triangle and quad validation now checks the maximum index and every duplicate pair directly, retaining index error precedence and capacity checks. The regression covers all 3,900 ordered lists of lengths two through five over five possible indices with four valid vertices. Root wires avoid a temporary path reservation when the path is empty. During scene preparation, intermediate snapshots keep metadata and pending picking storage charged to their construction reservation. Only the final replacement scene registers the picking cache. An unchanged scene retains its existing owner.

The opt-in Rust test `imported_solids_support_face_edits_and_native_roundtrip` loads individual archive-50 solid records from `LAMYNUS_BREP_SOLID_CORPUS`. An initial unconditional removal of face zero succeeded on 38/56. An independent adjacency probe showed that each of the other 18 removals left three separate shells. The single-shell API correctly refused those cases. The revised test computes connectivity from the input topology before editing, asserts the 18 refusals and checks extraction, removal leaving one connected remainder, unchanged original face count and a native write/read on all 56 solids. This does not add support for disconnected remainders.

Also passed 42 core tests covering mesh and model admission and retained baselines, 58 isocurve tests with four ignored, eight Rhino version tests including the 45 SDK examples, and 16 packaging tests. The Windows Debug app and isolated workers were rebuilt. The application imported an SDK-generated archive-90 sample, inspected its project and rendered four views.

## Application results

| Case | Previous editable | New editable | Retained only | Mesh substitutes | Previous (s) | New (s) |
|---|---:|---:|---:|---:|---:|---:|
| A | 2 | 2 | 0 | 0 | 16.3 | 15.4 |
| B | 74 | 74 | 0 | 0 | 80.7 | 107.4 |
| C | 51 | 85 | 0 | 0 | 37.7 | 43.6 |
| D | 66 | 66 | 0 | 0 | 70.5 | 62.6 |
| E | 101 | 123 | 0 | 8 | 257.4 | 233.4 |
| F | 261 | 261 | 0 | 0 | 411.0 | 228.7 |
| Sum | 555 | 611 | 0 | 8 | 873.6 | 691.1 |

All six files passed Import, Undo and Redo with no missing display or unavailable objects. All 1,125 source objects reconcile to 1,116 roots and nine definition members. The 181 placements stayed linked. Counts for each mesh matched the previous run. F retained its 650,672 vertices and 661,242 faces. Original file SHA-256 digests stayed unchanged. The main comparison uses the same six files as the previous run. B and C took 67.3 and 41.9 seconds on sequential repeat. These repeats are excluded from the table.

## Scope

This run measures headless Windows Debug import into a nonempty document. Measurements stop before Undo and Redo. Up to three independent test processes ran concurrently with other tests or builds. Timings vary with system load. No Release timing or manual Rhino viewport comparison is claimed. The original 8 invalid BReps in E still rely on complete cached meshes.

One prepared batch remains, `modeling-public-rhino5-generated-exchange` (four fixtures and seven objects). Packages 2–8 remain open. The total number of future batches is unknown. Next measure the eight invalid source bodies separately and check independent Rhino 9 files.
