<h1 align="center">
  <img src="Resources/branding/workbench.png" width="96" alt=""><br>
  OpenMatrix9
</h1>

<p align="center">
  <strong>Open-source 3D CAD for jewelry design</strong><br>
  Shape a ring, set stones, estimate metal weight and prepare the model for 3D printing.
</p>

<p align="center">
  <a href="https://github.com/MYuitsu/OpenMatrix9/releases"><strong>Download</strong></a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="#progress">Progress</a> ·
  <a href="#contributors">Contributors</a> ·
  <a href="#donate">Donate</a>
</p>

<a id="release-notes"></a>
<a id="installation"></a>

## Get started

Choose the **All-in-One** archive for your platform from [Releases](https://github.com/MYuitsu/OpenMatrix9/releases). Extract it, then open the file below.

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

## Technical progress

OpenMatrix9 runs as a standalone application. Rust manages the document, undo history and interface. OCCT handles solid modeling and openNURBS handles 3DM exchange.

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
| [OM9 Live menu coverage](docs/validation/2026-12-13-mcp-menu.md) | Discover menu commands, aliases and options through local MCP. |
| [Gem Cutter Library menu](docs/validation/2026-12-13-gem-cutter-menu.md) | Check interactive mesh subtraction with the standard Matrix menu enabled. |
| [Oval pavé study](docs/validation/2026-12-13-oval-pave-fixes.md) | Cut 14 seats in a mesh band and save CPU previews with metal reflections and gem refraction. Desktop acceptance and manufacturing checks remain open. |
| [Sculpt](docs/validation/2026-12-03-sculpt-panel-latency.md) | Mirror brush strokes across local axes and undo each stroke in one step. Continuous strokes still exceed the 33 ms display target. |
| [Production](addons/tools/src/tests.rs) | [Metal Weights](crates/om9-app/tests/metal_weights.rs) estimates weight by material. Mesh Repair joins overlapping parts and 3D Printer adds supports. |
| [File exchange](docs/validation/2026-11-13-large-trim-support.md) | A trimmed NURBS surface retained its hole through an `.om9` save and reopen, STL export and a 3DM round trip. |

**Local checks** · 32/32 [Tools tests](docs/validation/2026-12-14-tools-manual.md) and 10/10 [Builder panel tests](crates/om9-app/tests/builder_panel.rs) passed. The [Builder and TSClay integration checks](docs/validation/2026-12-17-pr11-integration.md) cover 18 Builder commands, including both MillWork variants, MillArea, Bail Creator and Gallery. Five TSClay commands still require additional selections. Desktop layout and physical Revo tooling remain unverified.

<a id="development-checkpoints"></a>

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

OpenMatrix9 is an independent project that uses Matrix9 as a functional reference. It claims no vendor affiliation, clean-room development or legal clearance.
