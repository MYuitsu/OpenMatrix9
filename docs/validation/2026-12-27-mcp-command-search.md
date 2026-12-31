# LAMYNUS Live command search

On 27 December 2026 the local MCP adapter gained task search for the standalone Matrix menu. This covers discovery under LAMYNUS-L3-01-02-001. Command implementations and their geometry contracts are unchanged.

## Choosing a command

Read `lamynus_state` first. Use a short task in `lamynus_menu.query`, optionally scoped by `menu`. Search returns five choices by default. Set `limit` and `offset` to page, or omit the query and browse a group in menu order, 40 rows at a time. Read the summary and first step, then check any shortcut or caveat against the desired inputs and output. For full help, pass the returned ID as `lamynus_menu.feature`.

| Query | First feature | When to choose it |
| --- | --- | --- |
| đối xứng giữ bản gốc | TopIconMirror | Use Copy=Yes and a CPlane axis when appropriate. |
| nhân bản quanh tâm | TransformArrayPolar | Repeat objects around one center. |
| rải đá theo đường cong | BuilderGemOnCrv | Place one row of round stones along a curve. |
| rai da nhieu hang | BuilderGemOnCrvMulti | Select the middle guide first, then the other guides. |
| rải đá theo đường cong nâng cao | BuilderGemOnCrvAdvanced | Use extra controls such as taper or offsets. |
| Sweep 2 History | Sweep2History | Select two rails and ordered sections for the linked variant. |

Dispatch the exact feature with menu origin. Inspect the returned result and prompt before each answer. A menu name such as Ring Rail can identify multiple features. The response reports the colliding IDs even with a page size of one. The adapter still rejects ambiguous aliases, task descriptions and excluded file commands at dispatch.

## Scope and evidence

The existing Python stdio adapter owns local search because it already loads the menu layout, route allowlist, localized add-on manifest and tool schemas. The Rust Controller still owns execution. Search builds an index once per catalog and makes no calls to the document. It ranks exact names and IDs, task phrases, title keywords, partial names and summary matches in that order. Quick actions and documented shortcuts break ties, followed by menu order. This orders by suitability and convenience. It does not predict geometry runtime or validate selected objects, Mesh constraints or History propagation.

The old Matrix 0.9.5 profile failed four of nine baseline tests on the local Release executable, including Circle and Line dispatch. Matrix 0.9.26 passed all nine on the same executable. The default prepared profile and the local ChatGPT launch script now point to `build/logs/pr11-runtime/live`. For another installation set `LAMYNUS_LIVE_PROFILE` to the profile root used by LAMYNUS. With no prepared profile or override, discovery can read the shipped source manifest. This fallback cannot enable an add-on. Restart the local MCP connection to reload a cached catalog. An existing window continues to use its original profile.

- The installed launcher returned eight tools over stdio. Matrix 0.9.26 exposed 378 commands in 15 groups and excluded 73 codes. All 378 have summaries, 338 have a first step and 13 have shortcut guidance. The original and new adapter produced identical IDs, routes and alias maps with this profile.
- Run `python -X utf8 tools/test_lamynus_live_menu.py` with the prepared profile. Tests cover every exact feature, 140 curated phrases, Vietnamese accents, English, paging, ambiguous names and local-only search. Headless checks include resolving Circle and Mirror from tasks, producing circle centers at X = ±4, Undo and Redo, arrays, measurement, stones and a bezel. The routing sweep includes a prepared selection for Sweep 2 History. Accepted dispatch alone does not establish correct geometry for each feature.
- Windows Release executable SHA-256 for the initial comparison was `c7457b3e6edfe3136d2a89216a713f3a4e8d1b2887b95f2b86f42c87c62f58b9`. The adapter ran under Python 3.13.5. No live model was edited.
- All 14 adapter tests passed with 366 accepted routes and 12 expected precondition errors. All five discovery tests also passed against the shipped manifest. The public source audit reported no errors.
- Rust MCP stdio passed 13 tests with one existing desktop inspection ignored. The initial run lacked packaged worker fingerprints. Supplying both hashes alone still left four integration tests looking for workers under `deps`. Build the Debug workers with `python tools/cargo_logged.py build --locked -p lamynus-kernel --features isolated-brep-worker --bins -j 2`, set `LAMYNUS_BREP_WORKER_SHA256` and `LAMYNUS_NATIVE_BREP_WORKER_SHA256` to the respective lowercase binary hashes, put `target/debug` on PATH and run `python tools/cargo_logged.py test --locked -p lamynus-app --features test-fixtures --test mcp_stdio --config profile.test.package.lamynus-app.codegen-units=256 -j 2 -- --test-threads=1`. The fixture feature resolves the workers beside the application. The successful local log is `build/logs/cargo-20261227-094051-511494-54572.log`.

## Lookup timing

Compared with the adapter at `c8e6fbb82` using the same 0.9.26 profile, median time per lookup fell from **3.3624 ms to 0.4171 ms**. Each of five paired runs used an already loaded catalog and 20 repetitions of the ten queries below with limit 3. Times exclude startup, JSON transport, inference and CAD execution. The earlier adapter could return no matches for task phrases.

| Before (ms) | After (ms) |
| ---: | ---: |
| 2.5881 | 0.3007 |
| 3.3184 | 0.4324 |
| 3.4584 | 0.5333 |
| 3.3624 | 0.3689 |
| 3.6981 | 0.4171 |

The ordered queries were Mirror, Circle, Ring Rail, Gem On Curve, array, rải đá theo đường cong, thêm chấu, do khoang cach, Sweep2History and Pipe. Next check representative multi-row placements and output types on a disposable live model.
