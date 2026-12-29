# OM9 jewelry skill validation, 27 December 2026

The [skill directory](../openmatrix9-skills.md) links six product skills and the shared [selection guide](../../skills/openmatrix9-command-selection/SKILL.md). This is a documentation and local tooling change. No CAD command implementation or product acceptance state changed.

## Manual review

The [page map](../../skills/openmatrix9-command-selection/references/manual-map.md) uses one-based PDF locations. Four distinct manuals were found locally. The extra Rhino copy under ref/rhino5 matched the local manual byte for byte. The old registry locations were unavailable. The following prefixes identify the reviewed PDFs by SHA-256.

| Book | Pages | Hash prefix |
| --- | ---: | --- |
| Matrix 8 Book 1 | 246 | 8595cc94deaf5314 |
| Matrix 8 Book 2 | 342 | 2eaede4e55f918dc |
| Matrix 9.0 Addendum | 94 | d632bc7ec879e4d2 |
| Rhino 5 User’s Guide | 284 | f42df0ecced753d9 |

The review covered extracted text, bookmarks, page topics and searches for operating constraints across 966 pages. The 59 low-text pages were also inspected in a thumbnail sheet. Relevant command passages received closer review. This does not constitute line-by-line visual inspection of every diagram. Each page belongs to exactly one indexed span. No commercial manuals or figures were added to the deliverables.

The manuals cover many ring tools. Book 2 PDF page 65 also names earrings, bracelets and pendants as applications. The product-level checks for fitting, post direction, moving joints, garment fasteners and link pitch are proposed OM9 workflows. They require the actual dimensions, materials and assembly constraints of the design.

## Local observations

Isolated headless MCP documents used the existing Windows Release executable with SHA-256 `0f2419190a545c2f8dc19e3206ae2a58dca20ad4ae89a9040be5374d0e3cda0c` and the Matrix 0.9.26 profile. Each probe started on an empty document with the add-on enabled. Menu dispatch used exact IDs through the adapter. Verify the command prompt before sending each option. The [runtime table](../../skills/openmatrix9-command-selection/references/runtime.md) records counts and geometry types. Undo restored the initial object count for the committed examples.

- A radius 10 circle and Count=12 in Gem Count on Curve yielded 12 mesh stones spanning about 139 degrees. Close=Yes was rejected. Position=0 moved the first center to 0° without closing the row. Starting with one round stone of size 2 at (10,0,0), Array Polar about the origin with 12 items and 360° produced 12 distinct placements 30° apart. The BRep and Mesh trials kept their respective types and all 12 gem records.
- Three parallel segments of length 10 at Y 0, −3 and 3 produced a staggered 4/3/3 distribution with Gem on Curve Multi. The outer centers were at ±1.6. A default Eternity Band produced 75 objects. A second state read with limit 200 captured 37 BRep gems, 37 mesh cutters and one BRep body.
- Jump Ring, Bail Creator, Rope, Signet, Torus, Tube, one-row gem placement, Head, Bezel, Halo and Prong Adder were checked separately. The settings tests used a round size 4 stone with BRep enabled and disabled. Neither input guaranteed an all-BRep output. The private local logs are under `build/logs/om9-jewelry-skill*-1227.log`.
- The skill-only forward test covered an incompatible 3 mm end and 2 mm bail, asymmetric earrings with lettering, 3 center stones plus 40 small stones, and preserving an oval opening after a wire size change. No production model was edited. This sample does not certify manufacturing suitability, desktop interaction, motion, saved links or complete jewelry assemblies.

## Repeatable checks

The initial reference-index check found missing routes for the six new skills and the two earlier jewelry skills. All eight routes now resolve through both copies of the workflow router. The two updated workflow files match and the workflow skill passed validation. All ten tests passed with `python -m unittest discover -s tools/tests -p test_skill_reference_index.py`.

Run `python tools/tests/test_jewelry_round_layout.py` for six checks covering chord spacing, wraparound, exact fits, explicit over-capacity requests, invalid parameters and independent pairwise distances. This portable Python helper runs in the skill host with only the standard library. It returns planning data and never calls the Controller. The source and installed skill folders passed the skill validator and matched across 20 files. All 45 local Markdown links resolved in both copies and all 62 referenced command IDs checked against the local menu resolved. Next verify a physical assembly example using a dimensioned bail and mating end.
