<h1 align="center">
  <img src="Resources/branding/Lamynus-Gold-Icon.png" width="96" height="96" alt=""><br>
  Lamynus
</h1>

<p align="center">
  <strong>Open-source 3D CAD for jewelry design</strong><br>
  Shape a ring, set stones, estimate metal weight and prepare the model for 3D printing.
</p>

<p align="center">
  <a href="https://github.com/MYuitsu/Lamynus/releases"><strong>Releases</strong></a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="#progress">Progress</a> ·
  <a href="#contributors">Contributors</a> ·
  <a href="#donate">Donate</a>
</p>

<a id="release-notes"></a>
<a id="installation"></a>

## Get started

**Lamynus uses `.lamx` project files.** The application checks both the extension and the LAMX signature. Changing the extension of an older project does not convert its contents.

**The Windows x64 development build** has been tested for saving, reopening and 3DM exchange. Extract the entire Lamynus archive, then run `Start-Lamynus.cmd` or `lamynus.exe` in the `Lamynus` folder.

The [development source and Windows validation](docs/validation/2026-12-31-lamynus-identifiers.md) are available on the main branch. This build is not yet on the [Releases page](https://github.com/MYuitsu/Lamynus/releases). For a published package, follow the instructions for its specific version.

| Platform | Launcher in the Lamynus package |
| --- | --- |
| Windows x64 | `Start-Lamynus.cmd` |
| macOS 15+ · Apple Silicon | `Lamynus.app` |
| Ubuntu 24.04 x64 | `Lamynus/lamynus` |

On Ubuntu, use a graphical session with a supported GPU and install `zenity` for file dialogs. See the [Lamynus validation report](docs/validation/2026-12-31-lamynus-lamx.md).

<details>
<summary>Build from source</summary>

With Rust and the [native dependencies](tools/ci/README.md#windows-standalone-build) ready, run this command from the repository root.

```sh
python tools/cargo_logged.py build --release --bin lamynus -j 2
```

The executable goes in `target/release/`, with build logs in `build/logs/`.

</details>

**The default left sidebar** opens with Main Menu above Icon History. File through Reset stay at the top. History fits nine recent commands, Undo and Redo in one row. The Display header contains the viewport detail and display mode selectors. Below Info & Settings, choose from two columns of six categories on the left and browse the 5 × 4 command grid on the right. Long names shorten when space is tight. Hover over a category to see its full name. The 11 shortcuts and the F6 context button span two full rows above Layers. Collapse Main Menu to hide both the strip and the command grid. Saved layouts retain their panel order. Use **View → Lamynus Menus → Reset Menus** to restore the factory layout.

**Menu layout** · Choose **Main Menu → ≡ → Classic** for Icon History first and horizontal categories above a 10 × 2 grid. Choose **Lamynus** to return to the compact layout. Both options are also in **View → Lamynus Menus**. Both layouts use [four background colors](docs/validation/2026-12-31-lamynus-menu-layouts.md) for Snaps, Info & Settings, commands and shortcuts.

**Round bands** · The viewport [refines untrimmed NURBS surfaces by curvature](docs/validation/2026-12-31-adaptive-surface-display.md). Reopen an existing ring to see smoother outlines with the original dimensions.

**Ring Rail** · In **Options → View → Ring Rail**, the default **Always on top** draws visible rails in orange over solids. Choose **Normal depth** to let nearer geometry cover them. Hidden layers stay hidden. You can [switch between Light and High detail](docs/validation/2026-12-31-archive-detail-rail.md) after reopening a BRep project.

**Default colors** · New profiles start with near-black viewports (#020202), dark green docks and Command history (#01391C), and a green input line (#005126). Choose **Near black** in **Options → View** to restore that viewport color. Lamynus preserves saved colors.

**Viewport background** · Under **Options → View**, choose one of 12 muted colors or click the swatch beside **Custom**. Preview all four views, then choose **OK** to save or **Cancel** to discard. **Original** restores each display mode’s default background.

**Region colors and fonts** · Open **Options → Colors & fonts** and select one of 16 regions. Choose a background, text color and font for each text region. The two dock backgrounds have color controls only. Enter a name, choose **Save profile**, then **OK** to include the viewport background in the saved profile. Switch via **Profile** without moving panels. **Reset region** restores just the selected region. **Cancel** discards pending changes.

**Sanzo Wada themes** · In **Colors & fonts**, choose [Indigo 139](https://www.haishokusokan.com/palettes/139), [Jade 202](https://www.haishokusokan.com/palettes/202) or [Amber 192](https://www.haishokusokan.com/palettes/192). These dark adaptations coordinate the viewport, menus, Command and text while keeping your fonts.

**Panel colors** · Look for blue Display, green Snaps, plum Info & Settings, dark slate Main Menu and amber shortcuts and F6. Reselect a theme to apply these colors to an older profile. The category buttons from Builder to Render are 26 logical pixels tall with 3 pixels between buttons. Scroll the sidebar to reach lower panels.

<a id="progress"></a>

The Tools menu shows 29 of its 31 registered commands. **3D Printing** remains on the first page for adding supports. Bermark Library and Stuller Findings Library are temporarily hidden.

## Technical progress

**2027-01-01 · Command icons.** [Faceted artwork](docs/images/lamynus-faceted-icons.svg) covers 602 application SVGs and 16 add-on designs. [Windows checks and catalog regeneration](docs/validation/2027-01-01-faceted-icons.md) cover artwork and rendering only.

**2026-12-31 · Debug storage and ring profiles.** [Disk measurements and pointer checks](docs/validation/2026-12-31-storage-profile-placer.md) cover the Windows cleanup policy, Ring Rail and Profile Placer. The logged Cargo wrapper runs it after successful Windows debug builds and tests in the default target.

**2026-12-30 · Long style names, mixed selections and Prong Builder.** [Windows checks and results by command](docs/validation/2026-12-30-long-styles-mixed-selection.md) cover the Styles picker, ten transforms with a segment and a point, and single-stone Reset. The report separates Windows pointer checks from egui option replays.

**2026-12-30 · Builder styles and selected objects.** [Tests and reproduction steps](docs/validation/2026-12-30-builder-styles-and-selection.md) cover shared Signet, Eternity and Knot styles, Scale Copy feedback, asymmetric Profile placement, CMD paste after Undo and selected-source controls. The report separates native Windows pointer runs from egui tests at four scales.

**2026-12-30 · Windows mouse and DPI.** [Pointer checks and scale tests](docs/validation/2026-12-30-windows-mouse-dpi.md) cover DupEdge, Gem Loader and Signet in the Windows app, three-route geometry at 125%, 150% and 200%, and [first-prompt choices](docs/validation/2026-12-30-first-prompt-options.md).

**2026-12-30 · Geometry after History replay.** [Three-route checks](docs/validation/2026-12-30-three-routes.md) cover all 289 menu positions across nine categories (285 distinct keys). Each position has at least one geometry or state check through CMD, a menu click and the History entry created by that click. The [per-command table](docs/validation/2026-12-30-command-routes.md) lists the measurements and manual references. Mouse events use egui. Option coverage and physical input remain partial.

**2026-12-30 · Upper palettes.** [File, View, Utilities and Measure](docs/validation/2026-12-30-three-routes.md#hàng-trên) cover 65 enabled entries on fresh documents, including seeded Icon History. Separate result checks cover 17 measurements and annotations and 22 utilities, with replay from actual History. System 6 HD 3 View remains disabled pending device calibration.

**2026-12-30 · Menu, CMD and Icon History.** [Validation notes](docs/validation/2026-12-30-command-history.md) and [289 menu positions](docs/validation/2026-12-30-command-routes.md) cover nine menu groups. All positions were compared with CMD through both menu clicks and seeded History clicks. Separate completion tests cover 13 Curve commands and nine Solid primitives through all three entry points. Two-view projection tests also cover Direction, both Full states, archive reload and source edits. Other command variants and physical desktop input remain under review.

[Main Menu mouse checks](docs/validation/2026-12-30-menu-mouse.md) compare 289 icon positions with CMD and exercise right-click at 273 initial prompts. Separate checks cover 11 Transform interactions, Fillet Edge recall, view navigation, Custom, Reset, Utilities, Measure and Cluster. Full gesture coverage is still in progress.

[File and Utilities checks](docs/validation/2026-12-30-menu-mouse.md#user-library) cover the library, mesh repair, surface placement, GPU depth, Make2D, Stuller link requests, print image preparation, selected edge edits and extraction of faulty faces. With the jewelry add-on enabled on Windows, 65 of 66 in-scope upper-menu icons resolve. System 6 HD 3 View, printer output and full desktop gesture coverage remain open.

[Mouse and CMD geometry checks](docs/validation/2026-12-30-menu-mouse.md#curve-surface-solid) compare sampled coordinates for 13 Curve commands, source layers and results for Rebuild and FitCrv, three Surface commands and measured volumes for nine solid primitives, including Undo and Redo.

[Blend and BlendCrv checks](docs/validation/2026-12-30-menu-mouse.md#blend-và-blendcrv) cover menu and CMD input, grip drags, edge picks, Trim and Join. A separate blend between two exact source curves follows a source move after reopening the project.

[Enter in the viewport and command line](docs/validation/2026-12-29-default-enter.md) covers 349 initial prompts across 11 command groups.

[Polyline Enter checks](docs/validation/2026-12-29-polyline-enter.md) cover finishing an open curve from the Curve toolbar, including Windows key-up and newline events.

[Surface mouse and keyboard controls](addons/matrix/addon/surface-input.md) cover Enter, right-click, numeric input and grip dragging. The [per-command checklist](docs/validation/surface-matrix8-9-input-audit.md) lists the source references and remaining manual checks.

Lamynus runs as a standalone application. Rust manages the document, undo history and interface. OCCT handles solid modeling and openNURBS handles 3DM exchange.

**[Rhino 5–9 files](docs/validation/2026-12-25-rhino-compatibility.md)** can be opened as a new unsaved project or imported into the current project in one undo step. If model or page units are missing, choose the source units in the dialog. Check the import report for mesh substitutions, clipping planes and unavailable objects. Rhino 9 coverage uses SDK-generated files. 3DM export remains Rhino 5.

Choose missing units for each block or apply a single choice to the listed definitions. Lamynus keeps unplaced definitions and converts TextDot to editable text. Clipping planes apply to the imported geometry across model views. See the [93-file recovery checks](docs/validation/2026-12-27-rhino-import-recovery.md).

Geometry import can [recover Rhino 5 models](docs/validation/2026-12-25-rhino5-import-recovery.md) with dangling history links or roundoff in block placements. An invalid BRep can be replaced by its cached meshes only if every face has a valid mesh. Such replacements lose BRep editing.

Lamynus can prepare display wires for independent BReps in parallel when CPU and memory allow. See [Import timings and geometry checks](docs/validation/2026-12-25-rhino5-wire-performance.md).

Windows Open and Import reuse face data when clipping repeated BRep display curves. See [Release performance and wire checks](docs/validation/2026-12-26-rhino-brep-display-wires.md). Larger 3DM bodies are scheduled first and published in source order. See the [Release timings and geometry checks](docs/validation/2026-12-25-rhino-priority-release.md) and [parallel mesh decoder](docs/validation/2026-12-25-rhino-release-parallel-import.md).

Open and Import clip default BRep wires in surface coordinates and retry uncertain cuts in 3D. See [six-file timings and geometry checks](docs/validation/2026-12-25-rhino5-display-wire-speed.md).

Lamynus can separate mistakenly welded vertices on short open boundaries while retaining the original curves and surfaces. See [eight recovered shells and six-file results](docs/validation/2026-12-25-rhino5-open-brep-recovery.md).

Lamynus retries selected seam endpoint and planar trim failures using fresh copies of the original geometry. See [recovery of 56 editable solids and large mesh timings](docs/validation/2026-12-25-rhino5-editable-recovery.md).

| Area | Development snapshot · 14 Dec 2026 |
| :--- | :--- |
| [Pavé ring orbit test](docs/validation/2026-12-30-pave-orbit.md) | Maximized Perspective on a 15-stone ring. Shaded smooths the band and prongs while preserving gem facets and sharp edges. Wireframe retains polygon edges. |
| [Viewport motion and display modes](docs/validation/2026-12-29-viewport-motion-materials.md) | Light retains full resolution and 4× MSAA while orbiting. Use the viewport menu for Ghosted, X-Ray, Plastic, Shiny Plastic, Artistic, Ice, Render View with optional OptiX shadows, and False Object for open surfaces. |
| [Viewport display](docs/validation/2026-12-13-grid-ghosted.md) | Press F7 for the active grid or use Display → Show Grid for all four views. Ghosted shows edges through translucent surfaces. Checked offscreen on two overlapping meshes. |
| [Mirror and Pipe History](docs/validation/2026-12-16-mirror-pipe-history.md) | Enable Record History and Update. Mirror a curve with Copy=Yes and History=Yes, mirror the pair across the other axis, then run Multi Pipe once. Edit the first curve to update all four prongs. |
| [Ring Rail and Outside Ring Rail](docs/validation/2026-12-14-ring-rail-pair.md) | With History recording and updates enabled, edit the outer contour with F6. A closed Sweep 2 History on four radial half-sections follows changes to either rail and aligns sections to the circular bore. |
| [Ring design](addons/tools/src/tests.rs) | Choose from 14 cross-sections, adjust guide rails and resize the band while protecting the head and prongs. |
| [Gem placement](docs/validation/2026-11-29-gems-current-run.md) | Place individual gems, arrange stones along a curve or set them on a surface. |
| [Gem cut validation](docs/validation/2026-12-13-gem-facets.md) | Compare the facet boundaries, mesh and pavilion references across the Gem Loader presets. |
| [Lamynus MCP performance](docs/validation/2026-12-13-mcp-performance.md) | Interactive menu timings and saved mesh comparison. |
| [100k round gem viewport](docs/validation/2026-12-13-gem-viewport.md) | Native RTX 3060 window with shared mesh instances. Orbit and zoom about 20 FPS, median selection update 133 ms. |
| [Runtime regression recheck](docs/validation/2026-12-13-103-recheck.md) | All 103 previous failures passed. Workspace totals in batches were 7,195 passed, 0 failed and 340 ignored. Includes Release scene scale probes and MCP timings in separate runs. |
| [Integration tests and performance](docs/validation/2026-12-13-integration-inventory.md) | Both workspace checks compile all applicable tests. In batches 7,018 passed, 103 failed and 323 were ignored. Seven additional Release performance probes passed. |
| [Canonical BRep library tests](docs/validation/2026-12-13-canonical-brep-library.md) | All 95 former app library failures resolved. See the separate [integration test inventory](docs/validation/2026-12-13-integration-inventory.md). |
| [Lamynus MCP command search](docs/validation/2026-12-27-mcp-command-search.md) | Find commands by task in Vietnamese or English. The jewelry add-on (0.9.26) exposes 378 summaries and ranks direct shortcuts for comparable matches. |
| [Lamynus MCP menu coverage](docs/validation/2026-12-13-mcp-menu.md) | Discover menu commands, aliases and options through local MCP. |
| [Gem Cutter Library menu](docs/validation/2026-12-13-gem-cutter-menu.md) | Check interactive mesh subtraction with the standard jewelry menu enabled. |
| [Oval pavé study](docs/validation/2026-12-13-oval-pave-fixes.md) | Cut 14 seats in a mesh band and save CPU previews with metal reflections and gem refraction. Desktop acceptance and manufacturing checks remain open. |
| [Sculpt](docs/validation/2026-12-24-sculpt-library-and-grid.md) | Search and pin 32 active mesh presets, including [Mask](docs/validation/2026-12-26-sculpt-mask.md) and [Face Set Paint](docs/validation/2026-12-26-sculpt-face-sets.md). [Create groups from a mask or visible faces](docs/validation/2026-12-26-sculpt-create-face-sets.md), [split by islands or face angle](docs/validation/2026-12-26-sculpt-initialize-face-sets.md), [by existing boundaries, UV seams or material](docs/validation/2026-12-26-sculpt-face-set-boundaries.md) or [by Sharp, Crease or Bevel Weight](docs/validation/2026-12-27-sculpt-edge-marks.md), and [hide or isolate them](docs/validation/2026-12-26-sculpt-face-visibility.md) without changing CAD geometry. Use Free, Sync or Radial on preselected fixed meshes with one Undo per stroke. Convert a checked rectangular grid to a degree-one NURBS copy. [Continuous stroke latency](docs/validation/2026-12-03-sculpt-panel-latency.md) remains open. |
| [Production](addons/tools/src/tests.rs) | [Metal Weights](docs/validation/2026-11-17-metal-weights-source-routing.md) estimates weight by material. Mesh Repair joins overlapping parts and 3D Printer adds supports. |
| [File exchange](docs/validation/2026-12-31-lamynus-lamx.md) | Saved and reopened a box in `.lamx`, exported it to `.3dm`, then imported it into a new project. |

**Local checks** · 32/32 [Tools tests](docs/validation/2026-12-14-tools-manual.md) and 10/10 Builder panel tests passed. The [Builder and TSClay integration checks](docs/validation/2026-12-17-pr11-integration.md) cover 18 Builder commands, including both MillWork variants, MillArea, Bail Creator and Gallery. Five TSClay commands still require additional selections. Desktop layout and physical Revo tooling remain unverified.

<a id="development-checkpoints"></a>

The [Tools mouse and keyboard audit](docs/validation/tools-matrix8-9-input-audit.md) records menu start and cancellation for all 31 entries and at least one Windows gesture per entry across the validation runs. The 25 commands with shared inline options have 158 paired mouse and keyboard checks. Native Windows replay covers Ctrl-click batch sizing, Shift-click cutter order, Ctrl crossing removal and repeated L followed by Escape. Windows checks cover US/VNM sizing, Mirror toggling in Free Place, linked profile edits through F6, Break Mirror, Four Rail Set Plane by button or L, independent profiles on folded NURBS, Rotate Y on straight rails, Shift-drag steps for Profile End Cap, Sweep 4 from profiles, Smart Blend, tapered spacing, cutter-first F6 Boolean, sequential cutters, guarded Undo Boolean, shared and chained Blend Supports with Quad Mirror, and input undo for supports and Surface Inset. Sweep 4 produced four joined faces between two sections on the same branch of folded open rails. Closed folds, individual rail point edits, BRep Boolean and vendor catalog compatibility remain partial. See [Projects startup memory recovery](docs/validation/2026-12-27-project-catalog-memory-recovery.md).

[Validation reports](docs/validation/) · [Join History after reopening a file](docs/validation/2026-12-16-join-history-restore.md) · [Smart Blend handle edits](docs/validation/2026-12-16-smart-blend-move.md) · [Lamynus commit history](https://github.com/MYuitsu/Lamynus/commits/main/)

<a id="contributors"></a>

## Contributors

**CrimsonJCAD** · [nguyenthaiduy277](https://www.facebook.com/nguyenthaiduy277) · [Jayhuynh](https://linktr.ee/Jayhuynh)

<a id="donate"></a>

## Donate

Voluntary donations support development of the CAD, 3DM and jewelry tools. Thank you!

- **PayPal** · `nguyenthaiduy277@gmail.com`
- **MoMo** · Scan the QR code for **NGUYEN THAI DUY**.

<img src="docs/images/donate/momo-qr.png" width="180" alt="MoMo QR code for NGUYEN THAI DUY">

<a id="license"></a>

---

[LGPL-2.1-or-later](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Source context](docs/public-source-review.md)

Lamynus is an independent project. The source review documents the functional references used in development. The project claims no vendor affiliation, clean-room development or legal clearance.
