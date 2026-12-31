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

**Left sidebar** opens with Main Menu above Icon History. File through Reset stay at the top. History fits nine recent commands, Undo and Redo in one row. The Display header contains the viewport detail and display mode selectors. Below Info & Settings, choose a category on the left and browse its 5 × 4 command grid on the right. The 11 shortcuts and the F6 context button span two full rows above Layers. Collapse Main Menu to hide both the strip and the command grid. Saved layouts retain their panel order. Use **View → Lamynus Menus → Reset Menus** to restore the factory layout.

**Round bands** · The viewport [refines untrimmed NURBS surfaces by curvature](docs/validation/2026-12-31-adaptive-surface-display.md). Reopen an existing ring to see smoother outlines with the original dimensions.

**Ring Rail** · In **Options → View → Ring Rail**, the default **Always on top** draws visible rails in orange over solids. Choose **Normal depth** to let nearer geometry cover them. Hidden layers stay hidden. You can [switch between Light and High detail](docs/validation/2026-12-31-archive-detail-rail.md) after reopening a BRep project.

<a id="progress"></a>

## Technical progress

Lamynus runs as a standalone application. Rust manages the document, undo history and interface. OCCT handles solid modeling and openNURBS handles 3DM exchange.

| Area | Development snapshot · 9 Dec 2026 |
| :--- | :--- |
| [Ring design](addons/tools/src/tests.rs) | Choose from 14 cross-sections, adjust guide rails and resize the band while protecting the head and prongs. |
| [Gem placement](docs/validation/2026-11-29-gems-current-run.md) | Place individual gems, arrange stones along a curve or set them on a surface. |
| [Sculpt](docs/validation/2026-12-03-sculpt-panel-latency.md) | Mirror brush strokes across local axes and undo each stroke in one step. Continuous strokes still exceed the 33 ms display target. |
| [Production](addons/tools/src/tests.rs) | [Metal Weights](docs/validation/2026-11-17-metal-weights-source-routing.md) estimates weight by material. Mesh Repair joins overlapping parts and 3D Printer adds supports. |
| [File exchange](docs/validation/2026-12-31-lamynus-lamx.md) | Saved and reopened a box in `.lamx`, exported it to `.3dm`, then imported it into a new project. |

**Local checks** · 21/21 Tools tests and 10/10 Builder panel tests passed. The Tools results include changes still in development locally. Manual review of the [16 Builder commands](docs/validation/2026-12-05-builder-menu-audit.md) is still open.

<a id="development-checkpoints"></a>

[Validation reports](docs/validation/) · [Lamynus commit history](https://github.com/MYuitsu/Lamynus/commits/main/)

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
