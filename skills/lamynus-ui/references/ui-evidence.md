# Read by UI component

Paths below are relative to the Lamynus checkout. Form filenames are resolved through recovered_inputs in `docs/lamynus-reference-locations.json`; feature IDs resolve through the workflow helper `feature ID`.

For layout, read form header/control declarations only, stopping at `Attribute VB_Name`. Locate that boundary with `rg -n 'Attribute VB_Name' <form>`, then inspect the relevant control range. These forms can contain thousands of assembly lines after the designer metadata; search one named event only when behavior remains unresolved.

Use `search Snap --domain M02` to find snap contracts. Check `total`, narrow the search by title and open the selected `feature ID`. The milestone IDs below work with that helper. Form names identify historical sources for unresolved questions.

| Work being done | Read next | Verify before enabling |
|---|---|---|
| Overall startup/sidebar | `LAMYNUS-L2-01-01`, accepted menu design; selected screenshot; `frmMaster.frm` only for shell/control identity | Sidebar order, document editing, dock restoration |
| ICON HISTORY | `frmMenuIconHistory.frm`, accepted design | Latest successful commands only, nine recent commands per v2 UI contract; legacy capacity20 does not override it; own Undo/Redo availability |
| MAIN MENU | `Resources/menu/layout.json`, `LAMYNUS-L2-03-07`, `frmMenuTools.frm` | Current layout: 18 groups, 11 quick icons, Custom and Reset; remeasure if changed |
| DISPLAY | `frmCMenuDisplay.frm`; `LAMYNUS-L2-03-05` | Native view mode/grid command identity and document requirements |
| SNAPS | `frmMenuSnaps.frm`; `LAMYNUS-L2-02-03` and `LAMYNUS-L2-03-04` | Actual geometric snapping integration; a toggle drawing alone is insufficient |
| INFO & SETTINGS | `frmMenuInfoSettings.frm`; `LAMYNUS-L2-03-14` for object information | own Lamynus property/settings contracts; no execution of Rhino macro text |
| LAYERS | `frmMenuLayers.frm`, [Layers contract](../../lamynus-layers-contract/SKILL.md) | Visibility, selection, color and save behavior; leave unsupported semantics disabled |
| PROJECTS | `frmMenuProjects.frm`, `LAMYNUS-L2-03-15` and [Project Manager](project-manager.md) | Files/database are a separate behavior slice |
| F6/context menu | `LAMYNUS-L2-03-09`, `ref/ContextMenu.xml`, `ref/RightClick.ini` | Selection-sensitive command availability |
| Four views/grid/theme | `LAMYNUS-L2-03-01`, [accepted command/grid theme](command-grid-theme.md), packaged reference screenshot and own scene/view/camera APIs | Real camera/model interaction, black canvases, world-space major/minor grid and theme restoration |
| Command region | [accepted command/grid theme](command-grid-theme.md), `LAMYNUS-L2-03-10` | Top green transcript + inline input, shared native geometry, recall/draft/Esc and focus guards |
| Section title styling | `ctrTitleBar.123`, `.ctx` | Parent/control units, font, color encoding and runtime dimensions |
| One icon | `ref/Matrix.rui` macro/GUID/bitmap metadata; selected `.frx`/`.ctx` pointer from form | Resource identity and image dimensions match the command |

## Evidence conversion

`*.123` can be textual UserControl output. Inspect its content instead of assuming the extension is binary. `.frx`/`.ctx` contain resource blobs; an `OleObjectBlob` is not automatically a PNG. Validate offsets and format before extracting. Work on copies/derived outputs; preserve raw exports.

A VB6 form's design dimensions may use Twips or another scale and may be changed at runtime. Determine `ScaleMode`, parent origin and runtime resizing before converting. Likewise verify VB6 BGR/long colors against rendered controls; do not copy integer color values as RGB hex blindly.

The historical INI uses Clayoo/Emboss/Settings; the screenshot uses SubD/Art/Setting. Keep the chosen source order and explicitly record display differences. Clayoo (`14-subd`) and T-Splines (`06-tsplines`) have separate feature catalogs; menu-name similarity does not establish functional equivalence.

## Historical Qt sidebar checks

These checks describe the legacy Qt implementation. Use the standalone milestone and the workspace contract for current startup dimensions, docking and runtime acceptance.

- Seven sections in screenshot order. MAIN MENU and ICON HISTORY interactive according to accepted design.
- Sidebar starts at 300 Qt logical pixels; title/icon dimensions come from the design and are checked visually. Wrap/scroll in small windows; record tested DPI values.
- GUI-thread-only widgets, clear ownership, stable ABI string lifetimes, bounded indices, no Rust unwind across C ABI.
- Successful command acknowledgment precedes history insertion. Reset restores UI state and hidden sections.
- Three workspace activate/deactivate cycles produce one sidebar and restore altered docks. Test no-document and document-open states.
- Missing authored icons have a consistent fallback/tooltip; do not distribute extracted proprietary artwork.
- Use actual screenshots to state similarity. Read the accepted command/grid theme for current workspace targets and the live ledger for verified behavior; visual similarity does not complete the remaining Matrix tools.
