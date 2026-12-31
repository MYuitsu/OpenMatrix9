# Rhino 6–9 Open and Import audit

Windows Release · 2026-12-27 · batch `rhino6-9-import-audit-20261227`

**Partial compatibility.** All 93 inputs completed both routes. Of these, 77 reported zero unavailable objects. The other 16 were generated controls. The two routes reported identical counts per file. A successful transaction does not establish complete geometry, native editability or visual fidelity.

| Archive | Files | With omissions | Geometry records | Unavailable | Editable BReps | SubD cages | Inactive clipping surfaces |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 60 | 21 | 4 | 202 | 11 | 12 | 6 | 0 |
| 70 | 22 | 4 | 211 | 11 | 13 | 6 | 0 |
| 80 | 13 | 4 | 204 | 11 | 13 | 3 | 3 |
| 90 | 37 | 4 | 292 | 11 | 30 | 15 | 3 |
| Total | 93 | 16 | 909 | 44 | 68 | 30 | 6 |

## Scope and method

- Local openNURBS revision `3f83e25d9f65bae2bf2a476ad73d7161796f2e6c`. Windows Release lamynus.exe SHA-256 `c7457b3e6edfe3136d2a89216a713f3a4e8d1b2887b95f2b86f42c87c62f58b9`. This audit did not compare upstream versions.
- Reused 26 SDK examples (11 V6, 12 V7, 3 V8). Their 122 geometry records had zero reported omissions. Rewrote each as archive 90 via the SDK. All 26 pairs matched on import summary counts. The other 41 controls comprise nine inventory presets per version, four simple files and one archive 90 table fixture. The 37 version 90 files were SDK generated. Desktop Rhino 9 authoring and third-party plug-in compatibility remain unverified. Six previous local jewelry models use archive 50 and are outside these totals.
- A local Rust harness linked the Release app library. It exercised Open into an unsaved project, Import into a document containing a point, one Undo and Redo on Import, scene availability and LAMYNUS save/reopen on both routes. Reopen checks covered geometry and placement of root entities and block members, instance references, layer and namespace counts and selected cage, clipping and section extensions. All input hashes were unchanged. A pilot outside the worker directory encountered 52 save refusals. The complete rerun beside the packaged workers supersedes the pilot.
- Counts above use one route per file, include definition members once, and count four lights separately as SDK components. The 865 represented records include 192 instances and 101 meshes. All 68 BReps were classified as editable and displayable, with no opaque BReps or mesh substitutions. This checks the representation, without exercising editing commands on every body. Additional counts include 145 layers, 42 annotations, 20 hatches, 16 groups and 28 line patterns. No page-space geometry was counted. Counts alone cannot verify per-attribute fidelity. The inch control mapped one inch to 25.4 mm. Archive 90 retained table kinds 17–19 in the dedicated fixture.

## Where records were unavailable

| Control | Files | Records per file | Finding |
| --- | ---: | ---: | --- |
| Missing units | 4 | 6 | The initial request for units left the current document intact. Supplying model and page millimetres still left three block definitions unresolved, with only 9 of 15 records represented per file. Supplying explicit known scales for those definitions directly to the native reader projected 15 of 15 in each version. The UI currently asks only for model and page units. |
| Mixed mm or inch | 8 | 2 | A point cloud with scalar values and a member of an unplaced definition with a separate unit were absent from the editable scene. |
| Partial definition | 4 | 1 | An ON_TextDot was unavailable. Each file kept 20 placements linked to a single definition containing the supported member, including after reopen. |

The four missing-unit files account for 24 of the 44 unavailable records. The next action is to request missing block units explicitly on both routes, preserve cancellation and verify positions and sizes after reopen. A model-wide scale guess risks changing jewelry dimensions.

## Other checks and limits

- Release four-view renders compared SDK originals with archive 90 rewrites after saving LAMYNUS. The pairs covered the V6 NURBS logo, V7 SubD logo, V8 section hatch and V8 selective clipping on both routes. Seven of eight pairs matched byte for byte. Selective clipping on Open differed at 421 of 3,369,600 pixels. The Import pair matched. The cause remains open. The section sample has low contrast. Inactive clipping surfaces and editable SubD cages do not establish live clipping or limit-surface parity. No desktop Rhino image baseline was used.
- Four truncated archives (60–90) and one projective transform were rejected without output. A placement with roundoff was accepted. Source bytes were preserved.
- Cargo checks passed for lamynus-3dm (8), lamynus-exchange (50), filtered app library tests (4) and rhino_versions (8). The latter includes overlapping SDK coverage across versions 5–8 (45 files, 320 objects). The broader l2_01_13 suite passed 54 of 57, including all twelve numbered checks. These tests and retries are separate from the 93-file denominator.
- Two failing tests, `mirrored_retained_brep_survives_real_3dm_export_import` and `explode_retained_3dm_brep_exports_exact_faces`, construct a fresh document with a retained BRep lacking its paired display. Initialization fails with `native BRep representation requires rebuild` before the editing commands run. Those operations remain unverified by these two tests.
- `nonuniform_native_polycurve_parent_mapping_is_not_silently_projected` expects refusal. The reader produced a degree-one NURBS on [0, 3] with knots [0, 0, 1, 3, 3]. Nine samples per archive from versions 5–9 matched the SDK on both inspection and projection. These samples do not settle the general mapping contract. Review the test against the intended contract.
- The additional regression batch isolates version-dependent losses and missing definition units. One prepared batch remains, `modeling-public-rhino5-generated-exchange` (four fixtures, seven objects). Packages 2–8 remain open. The total future batch count is unknown.
