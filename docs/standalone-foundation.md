# Standalone Lamynus foundation

Active specification: `../Lamynus_Codex_Spec_v2/specs/00-rhino-core/00-qymcad-foundation-migration.md`.

This workspace owns model, transactions, source admission, History/results, embedded resources, jobs, scene and `.lamynus` persistence. Validation passed 260 workspace Rust tests plus 7 explicitly invoked native export tests and 8 native import tests. The `lamynus` executable provides initial headless and native UI slices with four Matrix9 viewports, finite grids, a protected CMD transcript and shared Line/Point sessions. The latest supplied Matrix9 image governs the left sidebar, classic compact gray chrome, top toolbars and view ordering. Full Matrix9 interaction, selected native CAD/openNURBS exchange and migration gates remain under implementation. Unsupported commands/options remain visible disabled; no FreeCAD or QymCAD desktop is a dependency.

```powershell
rtk cargo test --locked --manifest-path Cargo.toml --workspace
rtk cargo fmt --all --manifest-path Cargo.toml --check
rtk cargo clippy --locked --manifest-path Cargo.toml --workspace --all-targets -- -D warnings
rtk cargo build --locked --release --manifest-path Cargo.toml -p lamynus-app
rtk proxy python tools/validate_standalone_foundation.py
rtk proxy python tools/validate_standalone_ui.py
rtk proxy python tools/validate_standalone_exchange.py
rtk proxy python tools/validate_standalone_import.py
rtk proxy python tools/validate_standalone_resources.py
```

Run these from the Lamynus root. Cargo's default build directory is `standalone/target` on H:. UI dependencies require Rust 1.95 or later; the current build uses Rust 1.98. Validation records actual source/binary/fixture fingerprints and live module/child observations. Initial UI receipts do not close full Matrix9/native/performance gates.

Launch `target/release/lamynus.exe` with no arguments for a new document, or `--ui path.lamynus` for a saved document. CMD supports `Line` and `Point`, then `x,y[,z]` in page units and the captured CPlane; Line exposes `BothSides=Yes|No`. Esc cancels, `Undo`/`Redo` operate the owned document. The initial `BothSides=No` choice is an explicit Lamynus policy, not a recovered Matrix9 default. Specialized branches, file dialogs, editable Layers, full F6 context/placement and GPU geometry caching remain pending. Native UI validation injects events only into this application's normal widget path and captures its rendered framebuffer.

Startup opens maximized with a 300-point left sidebar. Looking Down/Perspective occupy the upper row, Through Finger/Side View the lower row, with separate dropdown titles and axis triads; Through Finger projects global XZ and Side View global YZ. Initial orthographic span 41 and perspective eye [35,-35,35]/FOV35 are explicit Lamynus visual-fit choices for the supplied reference. Embedded authored SVG icons use pinned pure-Rust resvg 0.45.1, rasterized once and cached; no screenshot bitmap is included. Decorative Project/Builder previews and layer slots do not create document objects or claim unavailable editors.

Schema 3 uses `LAMYNUS\0\r\n\x1a\n` magic, a version/chunk count and 72-byte chunk entries. Kind 1 stores typed JSON metadata; kind 2 stores immutable embedded resource bytes with exact ResourceId, length and SHA-256 correspondence. Missing/orphan/duplicate payloads, malformed ranges and noncanonical UUID keys reject. Resource insert/delete joins one coordinator transaction and Undo/Redo, with permanently retired IDs. Runtime restore admits the input/document/diagnostics/traversal peak before allocation, gates replay modules and creates a fresh owner session. Undo stacks are session-only.

Schema 1 requires explicit `lamynus --migrate-v1 path.lamynus`, schema 2 `lamynus --migrate-v2 path.lamynus`; default open/inspect rejects both. Migration preserves durable IDs, schema-2 payloads and existing resource kinds, creates empty provenance and checks runtime restoration before replacement. Absent replay modules remain unresolved. It preserves the original file on failure. Windows save verifies and publishes through the same held file handle in `lamynus-native-owner`; this adds no openNURBS process or CAD backend to the application. Schema 3 adds document-owned source/namespace tables with original resolved units, namespace-local native keys, streaming host baselines, retained-only records and sticky edited/deleted dispositions. Atomic import bundles publish resource/source/namespace/layers/definitions/entities together, with one Undo and retired identities. Existing direct edits and solver publication reconcile bindings; tombstones prevent resurrection on cold load, and unsupported retained cross-document transfer rejects. Structural ownership tests do not establish native import correspondence or preservation export. Full resource families, general native family admission/current-state merge, further migrations and external relinking remain pending.

The separate native `--inventory-source` operation emits schema-2 source DTOs with strict registered-table completeness checks, original units, native keys/relations, userdata descriptors and exact geometry projections. All DTOs require host admission; SDK-decoded indices are explicit and original source bytes remain authoritative. Actual source fixtures and independent native Circle D0–D3 oracles are recorded by `tools/validate_native_source_inventory.py`; this operation enables no application import/export command.

`--project-source` emits schema 3 tied to the SHA-256 of the actual held source bytes. Its application-authored resolution packet chooses explicit factors for unknown model/page/definition units; declared units reject conflicting choices. Definition members use their local canonical scale and instance placements conjugate parent/definition scales. Rust owns source snapshotting, strict DTO/relationship/depth/budget admission, fresh namespace identities and guarded atomic import. Default `Preserve` keeps uncovered geometry/attributes/dependencies retained-only. Explicit `Geometry` names omitted bound fields, including unsupported parent/material color selectors. Imported sources keep durable original/resolved definition contexts and bytes after the external file is removed. Eight actual tests with 15 source files are recorded in [import evidence](../docs/validation/2026-10-13-standalone-import.json). This slice does not enable an app import dialog or a retained merged writer.

Owned circles keep native `domain` and optional `angle_domain` for affine parameter-to-angle correspondence. Missing/null `angle_domain` preserves native radians. The current native Circle writer requires an exact full angular turn; near-full and partial arcs remain unsupported/retained-only. Fractional D0–D3 uses the composed angular map to avoid canceling intermediate scale overflow and narrow-domain phase loss. Display/picking retain reproducing native parameters; unresolved f64 sample bindings emit a precision diagnostic without modifying the durable circle.

QymCAD remains reference-only; no code has been copied. The bounded rational evaluator ports authored Lamynus Rust code under LGPL-2.1-or-later, recorded in `provenance.json`. Dependency versions/licenses are pinned in Cargo metadata/lock. The native UI uses eframe/egui and wgpu; selected native CAD adapters are not present in this profile. Affine scene previews reuse immutable geometry buffers; the initial egui painter still projects/tessellates on the CPU, so warm-pointer GPU performance is not accepted.

`native/` separately builds the authored openNURBS dependency probe and `lamynus-exchange-native` against official pin `eb92af3ba1806b0a34a99aba0d3bda83e3d46083`, cached at `build/standalone-deps/opennurbs`. Native JSON uses nlohmann/json 3.11.3, with header/license hashes checked by CMake; its MIT notice is in `Resources/licenses/nlohmann-json.txt`. Configure with CMake/VS2022 x64, then build targets `lamynus-opennurbs-probe` and `lamynus-exchange-native` in `build/standalone-native` Release. Run `rtk proxy python tools/validate_standalone_opennurbs_probe.py` and `rtk proxy python tools/validate_native_exchange_conversion.py`.

`lamynus-exchange` captures current owned masters and runs the pinned native binary in a dedicated bounded process. It checks cold on-disk native geometry/IDs/layers/definitions/units, then revalidates sources and cancellation before same-directory atomic replacement. Failed/stale/canceled/readonly/tampered output preserves the good destination and document/Undo. Seven real Rust lifecycle tests are explicitly ignored in portable workspace runs; `rtk proxy python tools/validate_standalone_exchange.py` invokes them and writes the receipt. Geometry-only export discloses omitted History/results/runtime/document metadata and native default-layer/false-only cloud-channel conversions. Unsupported native fields reject explicitly. These components are not linked into the `lamynus.exe` UI and do not enable an application import/export capability. Retained-source merge, full import namespace/clipboard/archive fixtures, aggregate concurrent job reservations and actual Rhino 5 open/edit remain pending.

## Owned File UI and native cancellation — 2026-10-14

[Current scoped evidence](../docs/validation/2026-10-14-owned-file-ui.md): 475 workspace tests/96 focused subset;16 File widgets;8 native File checks and3 real Windows picker cancellations, distinct from scripted path delivery. Native `.lamynus` menu/CMD/F6/Standard routes and owned prompts are connected.10+13+6 Layers/viewport regressions and7 cold children are separate. OS successful selection/save/open, native backend diagnostics/single overwrite UX, UI/native peak ownership, native startup, close/async/full persistence/.3dm remain required. All full feature/RCORE/M9IMG gates and catalog statuses remain open.

## Selected Win32 File adapter and replay guards — 2026-10-14

[Current scoped evidence](../docs/validation/2026-10-14-owned-file-win32.md): 483 workspace/104 focused subsets; selected authored Win32 adapter exposes HRESULT errors and disables OS overwrite prompt for the existing owned confirmation.4 audit+3 native+1 UI-error checks;8 native File checks/3 real Windows cancels;10+13+6 regressions/7 cold children. Readiness guards prevent missing-modal events from editing CMD; original missed-click cause remains unknown. OS selection/save/open/overwrite/native startup, full budgets/close/async/persistence/.3dm and all full feature/RCORE/Matrix9 gates remain required.

## Owned window close — 2026-10-14

[Scoped close evidence](../docs/validation/2026-10-14-owned-file-close.md): 494 workspace/115 focused subset. Owned Save/Discard/Cancel controls window closing in normal UI and minimized logic; stale consent/save failure/chooser Cancel cannot approve shutdown. Native replay11 checks includes2 root WM_CLOSE requests and4 real picker cancels; original File8 and Layers10+13/viewport6 are separate overlapping regressions;7 cold children exit. Successful OS selection/save/open/overwrite/startup, native Save-success/Discard-button shutdown, complete teardown/budgets/async/persistence/.3dm and full gates remain required.

## Native File selection and startup — 2026-10-14

[Scoped native File evidence](../docs/validation/2026-10-14-owned-file-selection.md): 498 workspace/119 focused subset;3 real Windows Show/GetResult selections, alternate SaveAs/owned Replace adopts path only after acceptance with original/seed SHA256 preservation. Native actual --ui path clean startup3checks and cold report match. Success5/close11/File8/Layers10+13/viewport6 are separate overlapping replays;7 Job-owned cold children plus2 bounded CLI inspections. Missing-module native startup, native success/Discard shutdown, complete persistence/.3dm/async/budgets/disposal and all full gates remain open.

## Rhino 5 editable BRep — 2026-10-20

`lamynus-kernel` has an optional `3dm-brep` feature that links the pinned openNURBS
library and converts a 3DM ON_Brep payload to an owned OCCT `Geometry::Brep`.
`lamynus-app` enables it by default through the `occt-brep` feature; the same feature
wires the conversion into `ThreeDmHost` import and export. `--no-default-features`
is a developer fallback: BReps stay `NativeBrep` and cannot be displayed without
the OCCT kernel.

```powershell
$env:CARGO_TARGET_DIR='L:\lamynus-target'
cargo build --release -p lamynus-app -j 2
```

The process needs the OCCT 8.0.1 `bin` directory, `tbb12.dll` and
`jemalloc.dll` on `PATH` (or in the application layout). The native exchange
helper stays openNURBS-only.

Measured on the local Rhino 5 jewelry fixture (`bong 5X7.3dm`, SHA-256
`573bb8b0b1523424c95cf0dfa2b26500c71e5add06b57462421a2ffc697f1218`): import
bound 44/44 source objects, 34 layers, 30/30 BReps became editable
`Geometry::Brep`, `.lamynus` was 8,566,153 bytes and release import took 5.37 s.
Export produced a 2,195,121-byte V5 3DM that native `--inspect` read as 44
objects / 34 layers / 1 definition / 30 `ON_Brep` / 0 diagnostics in 4.83 s;
reimport returned 43 root objects (29 BRep + 13 curve + 1 instance) and 34
layers. Evidence is in
[`implementation/evidence/M03/2026-10-20-rhino5-editable-brep.json`](../implementation/evidence/M03/2026-10-20-rhino5-editable-brep.json).

Current limits: public openNURBS has no `ON_Brep::CreateMesh` implementation, so
the R5-A fallback cannot tessellate BReps without OCCT; V6–V8 are deferred and
V4 legacy policy is not implemented; manual four-view/selection smoke and
extended V5 annotation/hatch/light host types remain open. The 5.37 s/4.83 s
release timings are close to, but still above, the proposed 5 s target.

`tools/public_source_audit.py` defaults to the git-public set and passes with
0 errors; `--strict` still reports private local/reference material.















