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

## Technical progress

Lamynus runs as a standalone application. Rust manages the document, undo history and interface. OCCT handles solid modeling and openNURBS handles 3DM exchange.

| Area | Development snapshot · 9 Dec 2026 |
| :--- | :--- |
| [Ring design](addons/tools/src/tests.rs) | Choose from 14 cross-sections, adjust guide rails and resize the band while protecting the head and prongs. |
| [Gem placement](docs/validation/2026-11-29-gems-current-run.md) | Place individual gems, arrange stones along a curve or set them on a surface. |
| [Sculpt](docs/validation/2026-12-03-sculpt-panel-latency.md) | Mirror brush strokes across local axes and undo each stroke in one step. Continuous strokes still exceed the 33 ms display target. |
| [Production](addons/tools/src/tests.rs) | [Metal Weights](crates/om9-app/tests/metal_weights.rs) estimates weight by material. Mesh Repair joins overlapping parts and 3D Printer adds supports. |
| [File exchange](docs/validation/2026-11-13-large-trim-support.md) | A trimmed NURBS surface retained its hole through an `.om9` save and reopen, STL export and a 3DM round trip. |

**Local checks** · 21/21 Tools tests and 10/10 [Builder panel tests](crates/om9-app/tests/builder_panel.rs) passed. The Tools results include changes still in development locally. Manual review of the [16 Builder commands](docs/validation/2026-12-05-builder-menu-audit.md) is still open.

<a id="development-checkpoints"></a>

[Validation reports](docs/validation/) · [Development log](docs/openmatrix9-progress.json)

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
