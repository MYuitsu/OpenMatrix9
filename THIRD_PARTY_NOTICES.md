# Third-party notices

## Lamynus standalone

The workspace uses LGPL-2.1-or-later for its own code. Each third-party
component retains its own terms. The Windows, Linux and macOS packaging
scripts include `Resources/licenses/` with the following additional material.

- `Lamynus-Rust-notices.txt` associates dependency versions, license expressions,
  upstream texts and bundled font notices. The source inventory includes build
  and test dependencies. The macOS-only dispatch 0.2.0 declares MIT. Its crate
  lacks a separate license text. Confirm the upstream notice before shipping it.
- Portions of this software are copyright © 2016 The FreeType Project
  (www.freetype.org). All rights reserved. See `FreeType-2.6.3-FTL.txt`
  for FreeType as bundled by openNURBS on applicable targets.
- Open CASCADE Technology is distributed under LGPL 2.1 with the OCCT exception.
  Keep both license documents, the offset patch and the source corresponding
  to distributed binaries with their applicable installation information.

Lamynus Gold is owner-supplied application artwork. See `Resources/branding/README.md`
for provenance and the owner’s confirmation of redistribution rights.


The standalone mesh Boolean path uses [golf_boolmesh 0.3.0](https://crates.io/crates/golf_boolmesh/0.3.0)
by Saki Komikado (MPL-2.0). The crate source is available from the linked
release. The CPU preview and mesh path use [glam 0.32.1](https://crates.io/crates/glam/0.32.1)
under the MIT option. See `Resources/licenses/golf_boolmesh-0.3.0-LICENSE`
and `Resources/licenses/glam-0.32.1-LICENSE-MIT`.

The OCCT 8.0.1 meshing toolkit can use Delabella, copyright 2018 GUMIX - Marcin
Sokalski, under the MIT license. The upstream notice is retained in
`Resources/licenses/delabella-LICENSE`; source: https://github.com/msokalski/delabella.

The standalone plugin host/package tool uses `libloading` 0.8.9 (ISC,
https://github.com/nagisa/rust_libloading/) and `zip` 9.0.5 (MIT,
https://github.com/zip-rs/zip2). Their original notices are retained in
`Resources/licenses/libloading-0.8.9-LICENSE` and
`Resources/licenses/zip-9.0.5-LICENSE`. The public plugin SDK uses serde and
serde_json under their upstream MIT/Apache-2.0 declarations; it contains no
Rhino SDK headers, commercial runtime or recovered plugin code. Cargo.lock
records the resolved standalone dependency versions.

## Historical FreeCAD workbench

The Lamynus workbench uses FreeCAD's public APIs and inherits the project's existing
LGPL-2.1-or-later declaration. FreeCAD is maintained by the FreeCAD contributors:
https://github.com/FreeCAD/FreeCAD. Preserve copyright and license notices when
copying or modifying any upstream code.

FreeCAD and its SDK bring their own dependencies, including Qt, Open CASCADE,
Coin, Python and others. Release 0.0.1 provides a separate matching FreeCAD portable host. Its component
licenses and package metadata are included in that archive; FreeCAD source is
provided as a separate release asset. Their respective licenses apply.

Release 0.0.2 distributes only the FreeCAD workbench for the separately installed
official FreeCAD 1.1.4 host. The host and its DLLs are not included in that
plugin archive. The stock selection adapter derives from FreeCAD 1.1.4's
LGPL-2.1-or-later CommandView implementation, with attribution retained in source.

## Exchange, icons and references

3DM exchange uses the open-source openNURBS toolkit from Robert McNeel &
Associates, fetched at the pinned revision in `cmake/OpenNURBS.cmake`:
https://github.com/mcneel/opennurbs. Its license and bundled zlib notice are in
`Resources/licenses/`. Do not remove those notices or confuse openNURBS with a
commercial Rhino SDK.

The command SVG catalog is authored for the project. Its provenance is
recorded in `Resources/menu/source-manifest.json`. Keep private reference
directories out of distributed source and application packages. Matrix, Gemvision, Rhino, Stuller and other product
names that remain as compatibility identifiers belong to their respective
owners. Such identifiers do not grant rights in vendor code or artwork.

The user-approved documentation exception in `ref/rhino5` covers only the unchanged
Rhino 5 User's Guide (Windows), publicly downloadable from Robert McNeel &
Associates at
https://docs.mcneel.com/rhino/5/usersguide/en-us/windows_pdf_user_s_guide.pdf.
The original notice is “© Robert McNeel & Associates, 11/30/2016.”
Its original notices and applicable terms remain in effect; the project's
LGPL declaration does not relicense this vendor document. The source URL,
byte count, SHA256 and verified download identity are in `ref/rhino5/SOURCES.json`.
This exception does not cover recovered code, vendor SDKs, images or Matrix manuals.

The Rust scene crate uses i_overlay 9.2.0 for polygon union. Upstream distributes it
under MIT OR Apache-2.0. [iOverlay upstream](https://github.com/iShape-Rust/iOverlay)

The publication audit records technical exclusions and checks. It does not
establish ownership of every implementation detail or certify freedom from
copyright, trademark, contract or patent claims.

## SDK contributor credit

The Lamynus SDK credit refers to the same project contributors as the [original SDK notice](https://github.com/MYuitsu/Lamynus/blob/7d2802815dffe8e42be9ab7dd270d4cd445bea3f/crates/lamynus-sdk/include/lamynus_sdk.h#L2). The project rename does not change their rights or the LGPL-2.1-or-later license.
