# Builder Menu Audit & Parity Report (2026-12-05)

Audit of all **16** Matrix `Builder` menu commands (`Resources/menu/layout.json`, `lamynus_app::menu_catalog::BUILDER`) against Matrix 8/9 manuals across command routing, geometry builders, `BUILDERS` panel UI/UX, and Viewport Control Handle (VCH) mouse interactions.

## Scope (16 Builder Commands)

| Catalog Code | Matrix CMD Aliases | Handler Module | UI / VCH Coverage |
|---|---|---|---|
| `BuilderEternity` | `Eternity`, `gvEternity`, `EternityBand`, `EternityRing` | `addons/builders/src/rings.rs` (`eternity`) | Gem List (`+ Add Gem`, `↑`/`↓`, `×`), Ring Rail auto-detect, 6 VCHs |
| `BuilderSignet` | `Signet`, `gvSignet`, `SignetRing` | `addons/builders/src/rings.rs` (`signet`) | `2shape` mode, Cut Bottom (`sg_cut_bottom`), Ring Rail auto-detect, 6–8 VCHs |
| `ClayooCreationSignetRing` | `ClaySignetRing`, `ClayooSignet`, `SubDSignet` | `addons/builders/src/rings.rs` (`clayoo_signet`) | Corner Width/Depth, Seal Width/Depth, 10 VCHs |
| `ClayooCreationRing` | `ClayRing`, `ClayooRing`, `SubDRing` | `addons/builders/src/rings.rs` (`subd_ring`) | Outer/Inner/Left/Right segment controls, 6 VCHs |
| `TextOnCurve` | `TextOnCurve`, `ClayEmbossTextOnCurve` | `addons/builders/src/text_rope.rs` (`text_on_curve`) | `Kind::Str` `TextEdit`, Align, Orientation, Bold/Italic/Mirror/BothSides, 2 red dot VCHs |
| `BuilderRaised` | `RaisedBand`, `gvBuilderRaisedBand` | `addons/builders/src/rings.rs` (`raised`) | Raised (`+`) and Sunken (`-`) relief, custom closed curve flow, UV guides, 3 VCHs |
| `BuilderAwardRingBuilder` | `AwardRing`, `gvAwardRing`, `AwardRingBuilder` | `addons/builders/src/rings.rs` (`award`) | 3-step tabs (Ring Shank / Top & Flutes / Text & Stone), Starburst/Bezel/Flutes/Text/Union, 3 VCHs |
| `Builder_Rope` | `Rope`, `gvRopeBuilder`, `RopeBuilder` | `addons/builders/src/text_rope.rs` (`rope`) | Cap modes (`none`/`flat`/`round`), Twists, ThreadSpacing |
| `BuilderJump` | `JumpRing`, `JumpRingBuilder` | `addons/builders/src/text_rope.rs` (`jump_ring`) | RailProfile (`flat`/`curved`), `half_round` shape |
| `BuilderFreeFormKnot` | `FreeformKnot`, `FreeformKnotBuilder` | `addons/builders/src/knots.rs` (`freeform_knot`) | Multi-curve weave BFS, `KeepCurve` deletion, NURBS profile option |
| `BuilderKnot` | `KnotBuilder`, `Knot` | `addons/builders/src/knots.rs` (`grid_knot`) | Clickable `X`/`L`/`.` grid UI, CornerScale/Angle, CenterKnot at F4 |
| `BuilderPatternBuilder` | `PatternBuilder`, `Pattern` | `addons/builders/src/patterns.rs` (`pattern`) | 40 pattern generators (`1..=40`), X/Y scale, guide triangles, `can_accept` gating |
| `BuilderNautilusBuilder` | `Nautilus`, `gvNatBuiler`, `gvNatBuilder`, `NautilusBuilder` | `addons/builders/src/patterns.rs` (`nautilus`) | Logarithmic spiral copies, optional spiral guide curve, 2 VCHs |
| `BuilderMillWork` | `MillWork`, `ToolpathBuilder` | `addons/builders/src/patterns.rs` (`mill_work`) | 4 cutter shapes, `mw_depth`, `mw_spacing`, 3 VCHs |
| `BuilderMillArea` | `MillArea`, `MillLargeFixtureArea` | `addons/builders/src/patterns.rs` (`mill_area`) | Multi-pass raster milling, 3 VCHs |
| `BuilderMillWorkC` | `MillWorkC`, `ToolpathBuilderC` | `addons/builders/src/patterns.rs` (`mill_work`) | Across-curve milling with `mw_length`, 3 VCHs |

## Key Fixes Implemented

1. **Command Routing & Alias Parity** ([session.rs](../../crates/lamynus-app/src/session.rs#L7829-L7856), [lamynus_addon.toml](../../addons/builders/addon/lamynus_addon.toml)):
   - Registered Matrix CMD aliases across all 16 commands with zero collisions across `addons/*/addon/lamynus_addon.toml`.
   - Prioritized `self.addon_code(text.trim())` over `ContextPreset::Builder(_)` in `Controller::submit` so typed `gvEternity`, `gvSignet`, and `gvBuilderRaisedBand` match menu icons whenever `lamynus_matrix` is attached, while still falling back to built-in `BuilderSession` when add-ons are detached.
2. **UI/UX Builder Panel Controls** ([builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs), [addon_builder.rs](../../crates/lamynus-app/src/session/addon_builder.rs)):
   - Added `Kind::Str` single-line `TextEdit` editing in `param_widget` (fixes `TextOnCurve` / `BuilderRaised` / `BuilderAwardRingBuilder` text fields previously falling into numeric `DragValue`).
   - Added Eternity Gem List (`+ Add Gem`, `↑`, `↓`, `×`), clickable Knot Grid (`X` / `L` / `.` via left/right click + Reset Grid), and 3-step Award Ring tab filtering.
   - Wired `adjust_ring_size` for all 6 ring builders and gated Accept / `preview.count` / `can_accept` cleanly (fixing empty-selection commit on `BuilderPatternBuilder` and `BuilderNautilusBuilder`).
   - Refreshed live preview on Reset Defaults.
3. **Viewport Control Handles (VCH)** ([builder_handles.rs](../../crates/lamynus-app/src/ui/builder_handles.rs), [ui.rs](../../crates/lamynus-app/src/ui.rs)):
   - Added `addon_builder_handles_ui` rendering `"arrow"`, `"dot"`, and `"disc"` handles from `reply.state["builder_handles"]`, axis-projected pointer drag, double-click numeric `DragValue` popups, and invalid-preview revert.
   - Updated `builder_owns_viewport_handles()` to suppress Gumball while add-on VCH handles are active.
4. **Sunken Raised Band Optimization** ([rings.rs](../../addons/builders/src/rings.rs)):
   - Combined stroke relief cutter meshes into a single compound cutter before running `csg::boolean(..., Op::Difference)` once instead of sequentially per glyph stroke.

## Verification Results

All checks run with `-j 2` on Windows MSVC (`vcvars64.bat`, Python 3.13.5, 16 MiB test stack, standalone OCCT/3rdparty DLLs on `PATH`):

- `cargo test -j 2 -p lamynus-addon-builders`: **11 passed, 0 failed** (`build/logs/cargo-20261205-110130-066328-30884.log`, finished in 9.45s).
- `cargo test -j 2 -p lamynus-addon-matrix --test package`: **5 passed, 0 failed** (`build/logs/cargo-20261205-110142-485782-42980.log`, finished in 0.39s / after `LAMYNUS_UPDATE_PACKAGE=1` sync).
- `cargo test -j 2 -p lamynus-app --test builder_commands --test ring_family_panel`:
  - `builder_commands`: **3 passed, 0 failed** in 6.67s — verifies all 16 menu icons & manual CMD aliases, `PatternBuilder` selection gating & Undo, `TextOnCurve` `Kind::Str`, Eternity Gem List & SizeSystem conversion, clickable Knot Grid & Undo, Award 3-step tabs, Ring Rail auto-detect, VCH drag, and double-click numeric popup (`build/logs/cargo-20261205-111144-445528-35960.log`).
  - `ring_family_panel`: **5 passed, 0 failed** in 31.73s (`build/logs/cargo-20261205-111144-445528-35960.log`).
- `cargo test -j 2 -p lamynus-app --no-default-features --test addon_session`: **42 passed, 2 failed, 2 ignored** (`build/logs/cargo-20261205-111235-697483-31548.log`).
  - All builder-related & general UI/VCH/F6 tests passed (`every_addon_command_has_an_icon_that_calls_it`, `settings_menu_clay_bezel_viewport_disc_and_arrow_edit_the_builder`, `ring_rail_addon_and_direct_share_sizes_front_placement_and_undo`, `surface_and_solid_menus_run_end_to_end`, etc.).
  - The 2 failures (`jewelry_flow_through_the_controller`, `styles_follow_stones_through_the_controller`) are pre-existing unrelated `BuilderProngAdder` failures (`Invalid("settings need gem objects")`) in untouched Gem/Settings modules.
- `python tools/public_source_audit.py`: **passed** (`{"source_files": 16445, "icon_bindings": 602, "svg_files": 601, "errors": []}`).

## Gói A Follow-up (2026-12-05)

Manual double-check against Matrix 8/9 manuals aligned parameter coverage, F6 routing, feature IDs, and UI/VCH controls across all edited modules:

- **F6 Leading Prefix & Feature IDs** ([addon_command.rs](../../crates/lamynus-app/src/session/addon_command.rs), [icons.rs](../../crates/lamynus-app/src/icons.rs)):
  - `Controller::addon_code` strips leading `!` and `_` so F6 macros (`_gvEternity`, `_gvSignet`, `_gvBuilderRaisedBand`) route to `lamynus_builders` instead of built-in `BuilderSession`.
  - Corrected `ClayooCreationRing` (`LAMYNUS-SUBD-017`), `ClayooSelectionSelectRing` (`LAMYNUS-TSPLINE-005`), `TextOnCurve` (`LAMYNUS-MATRIXTOOLS-004`), and `Builder_Rope` (`LAMYNUS-MATRIXTOOLS-003`).
- **`BuilderSignet` 2-Shape & VCHs** ([rings.rs](../../addons/builders/src/rings.rs), [lamynus_addon.toml](../../addons/builders/addon/lamynus_addon.toml)):
  - Added `sg_middle_width` (`MiddleWidth`, enabled in `two_shape`), Yellow horizontal `sg_middle_width` VCH, Orange vertical `sg_bottom_length_scale` VCH, and `resample_closed_profile` blending between `middle_profile` and `edge_profile` so mixed profile vertex counts loft cleanly.
- **`BuilderEternity`, `Builder_Rope`, `BuilderJump`** ([rings.rs](../../addons/builders/src/rings.rs), [text_rope.rs](../../addons/builders/src/text_rope.rs), [builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs)):
  - Added multi-shape `gem_spec_list` (`"round:2.0,princess:2.5"`) + Cut/Shape picker in the Eternity Gem List panel UI while preserving `size_list`.
  - Clamped `rope_strands` (`Threads`) to `1..=6`; added `jr_rail_height` (`RailProfileHeight`) and `jr_rail_width` (`RailProfileWidth`) with fallback to `jr_diameter`/`jr_ratio`.
- **`BuilderAwardRingBuilder` Steps 2 & 3** ([rings.rs](../../addons/builders/src/rings.rs), [lamynus_addon.toml](../../addons/builders/addon/lamynus_addon.toml), [builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs)):
  - Added Step 2 (`aw_bezel_shape`, `aw_flute_shape`, `aw_flutes_z_angle`, `aw_flutes_x_angle`, `aw_flutes_z_offset`) and Step 3 (`aw_artwork_mode`, `aw_text_profile`, `aw_mirror_angle`, `aw_text_top_offset`, `aw_text_bottom_offset`, `aw_text_left_offset`, `aw_text_right_offset`).
- **`BuilderKnot` Select / Presets / 2D Preview** ([session.rs](../../crates/lamynus-app/src/session.rs), [addon_session.rs](../../crates/lamynus-app/src/session/addon_session.rs), [builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs)):
  - Tracked `last_addon_created` per add-on command with `select_last_addon_created` (`Select` button), `Save`/`Open` named grid presets, and live 2D strand + corner angle preview painter.
- **Latest Verification Results (post Gói A edits)**:
  - `cargo test -j 2 -p lamynus-addon-builders`: **11 passed, 0 failed** (`build/logs/cargo-20261205-135542-139021-30608.log`, finished in 8.06s).
  - `cargo test -j 2 -p lamynus-addon-matrix --test package`: **5 passed, 0 failed** (`build/logs/cargo-20261205-135553-026065-31548.log`, finished in 0.36s).
  - `cargo test -j 2 -p lamynus-app --test builder_commands --test ring_family_panel`: `builder_commands` **3 passed, 0 failed** (8.67s) and `ring_family_panel` **5 passed, 0 failed** (41.16s) (`build/logs/cargo-20261205-135855-791431-52516.log`).
  - `python tools/public_source_audit.py`: **passed** (`{"source_files": 16446, "icon_bindings": 602, "svg_files": 601, "errors": []}`).

## Gói B Follow-up (2026-12-05)

Deep Matrix 8/9 manual upgrades implemented and verified across font outlines, ornament builders, Freeform Knot weaving, and dual-mode CAM milling:

- **TrueType / OpenType System Font Engine** ([fonts.rs](../../addons/builders/src/fonts.rs), [Cargo.toml](../../addons/builders/Cargo.toml), [text_rope.rs](../../addons/builders/src/text_rope.rs), [rings.rs](../../addons/builders/src/rings.rs)):
  - Added `ttf-parser = "=0.25.1"` to `lamynus-addon-builders`, system font directory scanner + byte cache, contour hole partitioning (`partition_contours`), and mapped 3D extrusion (`extrude_glyph_mapped`).
  - Wired into `TextOnCurve` (`toc_font`, `toc_font_other`), `BuilderRaised` (`rb_font`, `rb_font_other`, `rb_bold`, `rb_italic`), and `BuilderAwardRingBuilder` (`aw_font`, `aw_font_other`, `aw_bold`, `aw_italic`), retaining `"single_stroke"` (`shapes::glyph`) fallback.
- **`BuilderNautilusBuilder` Spiral Curve + Chambers** ([patterns.rs](../../addons/builders/src/patterns.rs)):
  - Supports `nau_mode` (`auto` / `nautilus_curve` / `array_copies`) and `nau_chambers`: closed circle selection (or `nautilus_curve` mode) generates a logarithmic spiral plus curved septum chamber ribs with live `nau_radius`/`nau_rotation` VCHs, while mesh/object selection preserves logarithmic transform arrays.
- **`BuilderPatternBuilder` Two Guide Triangles** ([patterns.rs](../../addons/builders/src/patterns.rs), [builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs)):
  - Added `pat_set1_ids`, `pat_set2_ids`, and `pat_auto_split_triangles` partitioning objects between Triangle 1 and Triangle 2 via `TransformOp::per_object` (`pattern_pair_matrices_for`), plus dedicated `+ Assign` / `×` triangle controls in `BUILDERS` panel UI.
- **`BuilderFreeFormKnot` Split Intersections & 3 Segment Groups** ([knots.rs](../../addons/builders/src/knots.rs), [builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs)):
  - Implemented `split_curves_at_intersections` and explicit `ffk_cross_segs` / `ffk_loop_x_segs` / `ffk_loop_y_segs` / `ffk_show_split` assignment into Crossover, Loop X, and Loop Y sweeps, exposed with clickable role pills (`Cross` / `Loop X` / `Loop Y` / `Off`) and `Select` last knot button in `builder_panel.rs`.
- **Dual-Mode CAM for `BuilderMillWork`, `BuilderMillWorkC`, `BuilderMillArea`** ([patterns.rs](../../addons/builders/src/patterns.rs), [lamynus_addon.toml](../../addons/builders/addon/lamynus_addon.toml)):
  - Preserved geometric cutters (`mw_mode="cutter"`, `mla_mode="cutter"`) and added CAM Toolpath (`mw_mode="toolpath"` with stepdown passes, safe-Z retract, and 4-axis rotary `mw_rotary_axis`) and Fixture Area CAM (`mla_mode="fixture_cam"` with `mla_fixture_margin` boundary + multi-pass boustrophedon raster toolpaths).
- **Latest Verification Results (post Gói B edits)**:
  - `cargo test -j 2 -p lamynus-addon-builders`: **12 passed, 0 failed** (`build/logs/cargo-20261205-141641-068881-6056.log`, finished in 63.95s).
  - `cargo test -j 2 -p lamynus-addon-matrix --test package`: **5 passed, 0 failed** (`build/logs/cargo-20261205-141747-944141-54484.log`, finished in 0.37s).
  - `cargo test -j 2 -p lamynus-app --test builder_commands --test ring_family_panel`: `builder_commands` **4 passed, 0 failed** (8.98s) and `ring_family_panel` **5 passed, 0 failed** (41.12s) (`build/logs/cargo-20261205-142033-049327-15328.log`).
  - `python tools/public_source_audit.py`: **passed** (`{"source_files": 16447, "icon_bindings": 602, "svg_files": 601, "errors": []}`).

## 7 App / Add-on Parity & Repo Hygiene Fixes (2026-12-07)

Resolved all 7 application/add-on parity and repo-hygiene items:

1. **Auto-append new add-on commands (`new = true, group = ...`) to menus**:
   - Added `Host::extra_menu_commands`, `Controller::extra_menu_commands`, and `Controller::addon_command_label` ([host.rs](../../crates/lamynus-addons/src/host.rs), [addon_command.rs](../../crates/lamynus-app/src/session/addon_command.rs)), appended extra group entries to menu palettes in [chrome.rs](../../crates/lamynus-app/src/ui/chrome.rs) with monogram icon fallback in [icons.rs](../../crates/lamynus-app/src/icons.rs) and `Tr::command` tooltips.
2. **Panel UI & prompt localization (`Vi`/`En`)**:
   - Routed panel titles, parameter labels/tooltips, combo-box labels/choices, preview messages/errors, thumbnail hover text, and interactive builder prompts through `Tr` ([builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs), [addon_builder.rs](../../crates/lamynus-app/src/session/addon_builder.rs)).
3. **Auto-supply document Ring Rail for Ring commands**:
   - Updated `Controller::session_selection` ([addon_session.rs](../../crates/lamynus-app/src/session/addon_session.rs)) to inject the document's existing Ring Rail (`ring_rail_tier`, including XZ origin-centered closed circles `4.0..=30.0 mm`) when not already selected, and updated `rope` ([text_rope.rs](../../addons/builders/src/text_rope.rs)) to adopt the supplied rail radius.
4. **Unlock Join History (`gvJoinHistory` / `LAMYNUS-TOOLS-017`)**:
   - Enabled `gvJoinHistory` across [addon_command.rs](../../crates/lamynus-app/src/session/addon_command.rs), [dispatch_geometry.rs](../../crates/lamynus-app/src/session/dispatch_geometry.rs), and [session.rs](../../crates/lamynus-app/src/session.rs) routing to `Controller::create_join_history`, and wired `join_curves` in [addons/tools/src/lib.rs](../../addons/tools/src/lib.rs) (returning an error on disjoint curves).
5. **Fix `gvProfile` vs `Four Rail Profile` routing**:
   - Aligned `BuilderFourProfile` (`LAMYNUS-TOOLS-005`) and `BuilderProfile` (`LAMYNUS-TOOLS-032`) in [icons.rs](../../crates/lamynus-app/src/icons.rs), [ring_tools.rs](../../crates/lamynus-app/src/session/ring_tools.rs), [surface_edit.rs](../../crates/lamynus-app/src/session/surface_edit.rs), and [addons/tools/addon/lamynus_addon.toml](../../addons/tools/addon/lamynus_addon.toml) (`aliases = ["Profile", "gvProfile"]`).
6. **Object Checker real B-Rep / welded-mesh solidity**:
   - Enabled `brep_data = true` on `BuilderObjectChecker`, passed raw topological mesh / `Geo::Brep { solid, .. }` (with OCCT `measure` fallback and welded display fallback) in [addon_session.rs](../../crates/lamynus-app/src/session/addon_session.rs), and evaluated `Geo::Brep` authoritatively in [addons/tools/src/lib.rs](../../addons/tools/src/lib.rs).
7. **Regenerated stale package & catalog artifacts**:
   - Regenerated `addons/matrix/addon/*` (`LAMYNUS_UPDATE_PACKAGE=1` via `package_files_match_the_menu_crates`) and [docs/matrix9-commands.md](../matrix9-commands.md) (`LAMYNUS_UPDATE_CATALOG=1` via `lamynus-app --test command_catalog`).
- **Verification Results (2026-12-07)**:
  - `cargo test -j 2 -p lamynus-addons`: **38 passed (unit), 19 passed (integration), 0 failed** (`build/logs/cargo-20261207-093548-508985-57984.log`).
  - `cargo test -j 2 -p lamynus-addon-tools`: **13 passed, 0 failed** (`build/logs/cargo-20261207-093543-606145-31432.log`).
  - `cargo test -j 2 -p lamynus-addon-builders`: **12 passed, 0 failed** (`build/logs/cargo-20261207-093551-089835-53828.log`).
  - `cargo test -j 2 -p lamynus-app --test builder_commands --test command_catalog --test join_history --test ring_family_panel --test ring_tools`: `builder_commands` **5 passed, 0 failed** (9.81s), `command_catalog` **1 passed, 0 failed** (1.89s), `join_history` **6 passed, 0 failed** (0.13s), `ring_family_panel` **5 passed, 0 failed** (44.16s), `ring_tools` **12 passed, 0 failed** (328.67s) (`build/logs/cargo-20261207-094244-955917-61740.log`).
  - `cargo test -j 2 -p lamynus-app --no-default-features --test addon_session`: `join_history_creation_is_visible_and_enabled` **1 passed, 0 failed** (`build/logs/cargo-20261207-094943-848915-56724.log`); `every_addon_command_has_an_icon_that_calls_it` **1 passed, 0 failed** (`build/logs/cargo-20261207-095137-215216-62424.log`).
  - `cargo test -j 2 -p lamynus-addon-matrix --test package`: **5 passed, 0 failed** (`build/logs/cargo-20261207-095144-831676-60996.log`).
  - `python tools/public_source_audit.py`: **passed** (`{"source_files": 16447, "icon_bindings": 602, "svg_files": 601, "errors": []}`).

## Strict Vietnamese / English Separation Audit (2026-12-07)

Eliminated cross-language leaks across menus, tooltips, command line tokens, VCH handles, dialogs, Add-ons manager, and Builder panels:

- **Shared Bidirectional Localization Helpers** ([addon_builder.rs](../../crates/lamynus-app/src/session/addon_builder.rs), [session.rs](../../crates/lamynus-app/src/session.rs), [addon_session.rs](../../crates/lamynus-app/src/session/addon_session.rs), [addon_dialog.rs](../../crates/lamynus-app/src/session/addon_dialog.rs)):
  - Added `is_vietnamese_text`, `humanize_ident`, `localize_command_title`, `localize_field_label`, `localize_choice_label`, `localize_description`, `display_value_tr`, and `AddonBuilder::tokens_tr` so English mode never leaks accented or ASCII-Vietnamese labels while preserving English jewelry loanwords (`Auto Pavé`) and mapping `"iso"`, `"vnm"`, `"cplane"`, `"cao trong z"`, etc., into natural English.
  - Localized `submit_builder_text` and `submit_session_text` error messages on `Lang::En` vs `Lang::Vi`.
- **Full UI Wiring** ([builder_panel.rs](../../crates/lamynus-app/src/ui/builder_panel.rs), [builder_handles.rs](../../crates/lamynus-app/src/ui/builder_handles.rs), [command.rs](../../crates/lamynus-app/src/ui/command.rs), [addons_window.rs](../../crates/lamynus-app/src/ui/addons_window.rs), [chrome.rs](../../crates/lamynus-app/src/ui/chrome.rs)):
  - Localized layout sketch overlays (`gap`/`khe`, `stones`/`viên`), Eternity gem cuts, Pattern triangle object counts, Freeform Knot role toggles, Metal Weights panel, VCH popup/tooltip labels, top menu bar items & Tools/Help submenus, feature icon tooltips for both built-in and add-on icons, `BUILDERS` header, and the Add-ons window + `LAMYNUS Matrix language` switcher.
- **Complete Translation Table** ([addons/matrix/addon/lang/vi.toml](../../addons/matrix/addon/lang/vi.toml)):
  - Added missing `[menus]` (`Edit`, `Mesh`, `Dimension`, `Analyze`, `Help`), `[options]` (`InnerZ`, `BezelHeight`, `SizeY`, `Z`), `[values]`, and `[phrases]` (all 41 Builder VCH handle labels, Builder summary strings, Object Checker mesh/B-Rep outputs, `Joined into {} curve(s)`, and `operation unavailable`).
- **Verification Results (post Vi/En separation)**:
  - `cargo test -j 2 -p lamynus-app --test builder_commands --test command_catalog`: `builder_commands` **6 passed, 0 failed** (9.93s, includes `strict_vietnamese_and_english_ui_separation`), `command_catalog` **1 passed, 0 failed** (1.82s) (`build/logs/cargo-20261207-100616-782774-59388.log`).
  - `cargo test -j 2 -p lamynus-app --no-default-features --test addon_session every_addon_command_has_an_icon_that_calls_it`: **1 passed, 0 failed** (0.31s) (`build/logs/cargo-20261207-100647-889789-4756.log`).
  - `cargo test -j 2 -p lamynus-addon-matrix --test package`: **5 passed, 0 failed** (0.38s) (`build/logs/cargo-20261207-100807-940771-63216.log`).
  - `cargo test -j 2 -p lamynus-addons`: **38 passed (unit), 19 passed (integration), 0 failed** (`build/logs/cargo-20261207-100826-489966-61460.log`).
  - `python tools/public_source_audit.py`: **passed** (`{"source_files": 16447, "icon_bindings": 602, "svg_files": 601, "errors": []}`).
