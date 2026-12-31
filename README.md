<h1 align="center">
  Lamynus
</h1>

<p align="center">
  <strong>Open-source 3D CAD for jewelry design</strong><br>
  Shape a ring, set stones, estimate metal weight and prepare the model for 3D printing.
</p>

<p align="center">
  <a href="https://github.com/MYuitsu/Lamynus/releases"><strong>Download</strong></a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="#progress">Progress</a> ·
  <a href="#contributors">Contributors</a> ·
  <a href="#donate">Donate</a>
</p>

<a id="release-notes"></a>
<a id="installation"></a>

## Get started

**OpenMatrix9 is now Lamynus.** Existing downloads still use the former name. Keep your `.om9` project files as they are. If you use the legacy FreeCAD launcher, check the releases page for updates.

Choose the **All-in-One** archive for your platform from [Releases](https://github.com/MYuitsu/Lamynus/releases). Extract it, then open the file below.

| Windows x64 | macOS 15+ · Apple Silicon | Ubuntu 24.04 x64 |
| :--- | :--- | :--- |
| `Start-OM9.cmd` | `OpenMatrix9.app` | `OpenMatrix9/om9` |

On Ubuntu, use a graphical session with a supported GPU and install `zenity` for file dialogs.

<details>
<summary>Build from source</summary>

With Rust and the [native dependencies](tools/ci/README.md#windows-standalone-build) ready, run this command from the repository root.

```sh
python tools/cargo_logged.py build --release -p om9-app --bin om9 -j 2
```

The executable goes in `target/release/`, logs in `build/logs/` and local preferences in `.om9/settings/`.

</details>

<a id="progress"></a>

The Tools menu shows 29 of its 31 registered commands. **3D Printing** remains on the first page for adding supports. Bermark Library and Stuller Findings Library are temporarily hidden.

## Technical progress

[Surface mouse and keyboard controls](addons/matrix/addon/surface-input.md) cover Enter, right-click, numeric input and grip dragging. The [per-command checklist](docs/validation/surface-matrix8-9-input-audit.md) lists the Matrix 8/9 references and remaining manual checks.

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
| [Viewport display](docs/validation/2026-12-13-grid-ghosted.md) | Press F7 for the active grid or use Display → Show Grid for all four views. Ghosted shows edges through translucent surfaces. Checked offscreen on two overlapping meshes. |
| [Mirror and Pipe History](docs/validation/2026-12-16-mirror-pipe-history.md) | Enable Record History and Update. Mirror a curve with Copy=Yes and History=Yes, mirror the pair across the other axis, then run Multi Pipe once. Edit the first curve to update all four prongs. |
| [Ring Rail and Outside Ring Rail](docs/validation/2026-12-14-ring-rail-pair.md) | With History recording and updates enabled, edit the outer contour with F6. A closed Sweep 2 History on four radial half-sections follows changes to either rail and aligns sections to the circular bore. |
| [Ring design](addons/tools/src/tests.rs) | Choose from 14 cross-sections, adjust guide rails and resize the band while protecting the head and prongs. |
| [Gem placement](docs/validation/2026-11-29-gems-current-run.md) | Place individual gems, arrange stones along a curve or set them on a surface. |
| [Gem cut validation](docs/validation/2026-12-13-gem-facets.md) | Compare the facet boundaries, mesh and pavilion references across the Gem Loader presets. |
| [OM9 Live performance](docs/validation/2026-12-13-mcp-performance.md) | Interactive menu timings and saved mesh comparison. |
| [100k round gem viewport](docs/validation/2026-12-13-gem-viewport.md) | Native RTX 3060 window with shared mesh instances. Orbit and zoom about 20 FPS, median selection update 133 ms. |
| [Runtime regression recheck](docs/validation/2026-12-13-103-recheck.md) | All 103 previous failures passed. Workspace totals in batches were 7,195 passed, 0 failed and 340 ignored. Includes Release scene scale probes and MCP timings in separate runs. |
| [Integration tests and performance](docs/validation/2026-12-13-integration-inventory.md) | Both workspace checks compile all applicable tests. In batches 7,018 passed, 103 failed and 323 were ignored. Seven additional Release performance probes passed. |
| [Canonical BRep library tests](docs/validation/2026-12-13-canonical-brep-library.md) | All 95 former app library failures resolved. See the separate [integration test inventory](docs/validation/2026-12-13-integration-inventory.md). |
| [OM9 Live command search](docs/validation/2026-12-27-mcp-command-search.md) | Find commands by task in Vietnamese or English. Matrix 0.9.26 exposes 378 summaries and ranks direct shortcuts for comparable matches. |
| [OM9 Live menu coverage](docs/validation/2026-12-13-mcp-menu.md) | Discover menu commands, aliases and options through local MCP. |
| [Gem Cutter Library menu](docs/validation/2026-12-13-gem-cutter-menu.md) | Check interactive mesh subtraction with the standard Matrix menu enabled. |
| [Oval pavé study](docs/validation/2026-12-13-oval-pave-fixes.md) | Cut 14 seats in a mesh band and save CPU previews with metal reflections and gem refraction. Desktop acceptance and manufacturing checks remain open. |
| [Sculpt](docs/validation/2026-12-24-sculpt-library-and-grid.md) | Search and pin 32 active mesh presets, including [Mask](docs/validation/2026-12-26-sculpt-mask.md) and [Face Set Paint](docs/validation/2026-12-26-sculpt-face-sets.md). [Create groups from a mask or visible faces](docs/validation/2026-12-26-sculpt-create-face-sets.md), [split by islands or face angle](docs/validation/2026-12-26-sculpt-initialize-face-sets.md), [by existing boundaries, UV seams or material](docs/validation/2026-12-26-sculpt-face-set-boundaries.md) or [by Sharp, Crease or Bevel Weight](docs/validation/2026-12-27-sculpt-edge-marks.md), and [hide or isolate them](docs/validation/2026-12-26-sculpt-face-visibility.md) without changing CAD geometry. Use Free, Sync or Radial on preselected fixed meshes with one Undo per stroke. Convert a checked rectangular grid to a degree-one NURBS copy. [Continuous stroke latency](docs/validation/2026-12-03-sculpt-panel-latency.md) remains open. |
| [Production](addons/tools/src/tests.rs) | [Metal Weights](crates/om9-app/tests/metal_weights.rs) estimates weight by material. Mesh Repair joins overlapping parts and 3D Printer adds supports. |
| [File exchange](docs/validation/2026-11-13-large-trim-support.md) | A trimmed NURBS surface retained its hole through an `.om9` save and reopen, STL export and a 3DM round trip. |

**Local checks** · 32/32 [Tools tests](docs/validation/2026-12-14-tools-manual.md) and 10/10 [Builder panel tests](crates/om9-app/tests/builder_panel.rs) passed. The [Builder and TSClay integration checks](docs/validation/2026-12-17-pr11-integration.md) cover 18 Builder commands, including both MillWork variants, MillArea, Bail Creator and Gallery. Five TSClay commands still require additional selections. Desktop layout and physical Revo tooling remain unverified.

<a id="development-checkpoints"></a>

The [Tools mouse and keyboard audit](docs/validation/tools-matrix8-9-input-audit.md) records menu start and cancellation for all 31 entries and at least one Windows gesture per entry across the validation runs. The 25 commands with shared inline options have 158 paired mouse and keyboard checks. Native Windows replay covers Ctrl-click batch sizing, Shift-click cutter order, Ctrl crossing removal and repeated L followed by Escape. Windows checks cover US/VNM sizing, Mirror toggling in Free Place, linked profile edits through F6, Break Mirror, Four Rail Set Plane by button or L, independent profiles on folded NURBS, Rotate Y on straight rails, Shift-drag steps for Profile End Cap, Sweep 4 from profiles, Smart Blend, tapered spacing, cutter-first F6 Boolean, sequential cutters, guarded Undo Boolean, shared and chained Blend Supports with Quad Mirror, and input undo for supports and Surface Inset. Sweep 4 produced four joined faces between two sections on the same branch of folded open rails. Closed folds, individual rail point edits, BRep Boolean and vendor catalog compatibility remain partial. See [Projects startup memory recovery](docs/validation/2026-12-27-project-catalog-memory-recovery.md).

[Validation reports](docs/validation/) · [Join History after reopening a file](docs/validation/2026-12-16-join-history-restore.md) · [Smart Blend handle edits](docs/validation/2026-12-16-smart-blend-move.md) · [Development log](docs/openmatrix9-progress.json)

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

Lamynus is an independent project that uses Matrix9 as a functional reference. It claims no vendor affiliation, clean-room development or legal clearance.
