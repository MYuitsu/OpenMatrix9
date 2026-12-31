# Gem command batch — 2026-11-28

## Pending: cut and saved gem attributes

Gem attribute edits now select the new cut's default facet count when changing
cut; a full geometry Match or newly saved attribute style retains the source's
explicit facet and profile parameters even for an ordinary outline. Embedded
diamond presets explicitly carry the diamond color. Edits now validate the
combined final dimensions rather than rejecting a temporary oversized corner,
and a requested depth is measured using the final girdle thickness. Fixtures were
added for cut changes, full Match and style roundtrip, but have not yet been
run in the requested final batch. Existing saved styles without these fields
retain their partial-edit semantics. Matrix equivalence and desktop appearance
remain unverified.

## Pending: attribute Match preview freshness

The explicit `Mask=` gem-attribute Match path stages a mesh preview and records
the source and target stamps. Its panel now shows the planned gems and Apply;
Apply checks the same stamps before editing. A fixture has been added for
preview/commit/Undo and for moving either the source or target after preview.
It has not yet been run in the final batch, and desktop interaction remains
unverified. The legacy `Mask=` path retains its first-selected source order;
setting-feature Match retains its target-first, source-last workflow.

The command-line attribute-edit path of Gem Control now stages its geometry
preview and source stamp as well, and the Control panel exposes its staged
gems and Apply/Cancel. A fixture for preview/commit/Undo and rejection after a
source move has been added; this path has not yet been included in the final
batch or checked on desktop. The separate Culet/North orientation workflow is
unchanged by this addition.

## Gem Map with independent girdle scales

Gem Map now reports the two transformed local girdle dimensions separately,
including for a gem inside nested instances with orthogonal unequal scales. It
keeps the source shape/cut and the member path and uses the composed transform
for the viewport anchor; a non-orthogonal shear is still refused. Two focused
no-default integration fixtures passed for an unequally scaled shared gem and
a rotated nested occurrence, including the map dimensions, anchor and unchanged
document. This uses dimensions from the stored gem specification; manually
altered body dimensions, desktop display and Matrix parity were not checked.
Gem History now uses the same transformed dimension calculation instead of
rejecting an occurrence with unequal orthogonal scales. The nested-instance
fixture was extended to check its output, but that addition has not yet run.

## Nested Object-on-Curve prongs and Flow B-rep archives (2026-11-29)

Two ignored default-OCCT fixtures passed when explicitly run with
`test-fixtures`, pinned local B-rep workers, `L:/lamynus-target` and `-j 2`.
`object_curve_prongs_nested_brep_save_reopen` covers a nested Loader B-rep with
gem metadata on either the leaf or root, generates prongs on a line, saves and
reopens, re-enters the row through the F6 command, changes prong diameter and
Undo. `flow_copy_loader_brep_survives_archive_roundtrip` covers one Loader B-rep
copied between two straight curves, checking source, topology, placement, gem
identity and scene after reopening. Logs:
`L:/lamynus-gems-desktop-20261128/curve-nested-prongs-archive-20261129.log` and
`L:/lamynus-gems-desktop-20261128/flow-brep-archive-20261129.log`.
The tests do not establish physical F6/menu input, arbitrary source geometry,
GPU presentation, curved Flow, or Matrix equivalence.

## Non-rigid Splop cylinder seam archive (2026-11-29)

The ignored default-OCCT fixture `nonrigid_splop_cylinder_seam_survives_save_reopen_and_refresh`
passed when explicitly run with `test-fixtures`, SHA-256-pinned local B-rep
workers, `L:/lamynus-target` and `-j 2`. It exercises picking one cylinder side,
non-rigid Splop at its seam, committing a mesh and its face link, saving and
reopening the archive, and previewing Refresh. Log:
`L:/lamynus-gems-desktop-20261128/splop-cylinder-seam-archive-20261129.log`.
This is one generated cylinder and one ray, not proof for arbitrary seams,
trimmed faces, GPU/desktop interaction, or Matrix parity.

## Gem Profile illustrated controls (2026-11-29)

Profile now presents eight illustrated parameter selectors and one active
numeric control, retaining the existing parameter ranges and command options.
An egui fixture verifies selecting Height, retaining the selected field through
right and left dock transitions, preview, Apply and Undo. Along with the artwork
fixture and existing Profile fixtures, five filtered tests passed with default
features (`L:/lamynus-gems-desktop-20261128/gem-profile-art-both-docks-20261129.log`).
On a separate Windows debug build, opening `gvGemProfile`, selecting a Loader
gem in the Top viewport and clicking Height showed the selected tile and Height
control in the left dock. At 1600 x 1024 the lower action row was partly below
the visible window; physical scrolling, resizing, both dock moves, editing a
value, Apply/Undo, and comparison with Matrix were not verified on the desktop.
Follow-up on the same Windows build: scrolling the left sidebar revealed both
Apply and Cancel. The panel-position menu moved Profile to the right dock while
retaining Height and its preview. Clicking its slider changed Height from 6 to
51 mm and visibly changed the preview; Apply left the profile curve in the
viewports, and Ctrl+Z removed that curve while leaving the gem. This verifies
one physical interaction path, not drag-and-drop, floating, Cancel, precise
curve dimensions or Matrix parity. The initial clipped action row still requires
scrolling and is not automatically brought into view after selecting a gem.
The synthetic dock test is not evidence of physical drag-and-drop.
The public source audit reported 16,367 source files and zero errors;
`git diff --check` also passed on the current worktree.

The source row now reserves the same 54-pixel thumbnail area before and after
selection, for both Profile and Guides. A floating egui Profile fixture checks
that the Width selector's vertical position is unchanged when the gem is picked,
and the existing selection/dock/Apply/Undo assertions pass
(`L:/lamynus-gems-desktop-20261128/gem-profile-stable-source-row-20261129.log`).
A separately built Windows executable was checked at 1600 x 1024: after docking
Profile left through its menu and scrolling it into view, selecting the gem kept
both Apply and Cancel visible in the same positions. Moving the panel into the
left dock did not itself scroll it fully into view. Guides, physical dragging,
and other resolutions have not been checked for this change.

Dock reveal investigation: an experimental one-frame reveal on a successful
panel dock passed an API-driven egui fixture, but two Windows menu-driven runs
still left Profile partly below the screen when moved right-to-left, including
after explicitly requesting a repaint. The experimental code and misleading
fixture assertion were removed. The left dock can still be scrolled manually;
the native menu timing/layout transition needs a representative regression before
changing the shared reveal behavior. Neither passing synthetic run proved the
actual menu path.

Follow-up: an egui fixture now clicks the actual panel-position menu and selects
Dock left after moving Profile right. It failed on the previous behavior and
passed after keeping the left-dock reveal request over four layout frames. The
full shell docking target passed 17 tests, and the focused fixture passed again
after adding cancellation when the tool closes. Logs:
`L:/lamynus-gems-desktop-20261128/dock-menu-reveal-repro-20261129.log`,
`L:/lamynus-gems-desktop-20261128/dock-menu-reveal-suite-20261129.log`, and
`L:/lamynus-gems-desktop-20261128/dock-menu-reveal-final-20261129.log`. The
updated Windows attempt lost focus during interaction, so the new behavior is
not yet verified on a physical desktop. Four frames are a bounded layout retry,
not a guarantee for every animation duration, DPI or viewport size.

Windows follow-up: with the current debug executable at 1600 × 1023, opening
`gvGemProfile`, using the panel menu to dock right and then dock left brought
the entire Profile panel, including disabled Apply and visible Cancel, into the
left sidebar without manual scrolling. No gem was selected in this check; this
does not prove physical title-bar drag, other panels, narrower windows, different
DPI, or behavior when the tool is closed during the reveal.

## Previously ignored worker and local-sample fixtures

Using freshly built OCCT workers with their SHA-256 fingerprints embedded and
`test-fixtures`, 15 previously ignored fixtures passed: one Orient, four Gem
Edits, six Placement and four Object Browser. The first combined run failed
the docked Browser fixture because `LAMYNUS_EXCHANGE_NATIVE` was not set; that
fixture passed on rerun with the native exchange path and SHA-256 configured.
Logs: `L:/lamynus-gems-desktop-20261128/gems-ignored-pinned-20261128.log` and
`L:/lamynus-gems-desktop-20261128/browser-docked-pinned.log`. Browser coverage uses
a local Matrix installation sample; style coverage inspects installed and
converted samples. These fixtures do not establish actual Matrix-style geometry
application, all surface cases, or native desktop/GPU behavior.

## OCCT batch rerun and fixture corrections

With `CARGO_TARGET_DIR=L:/lamynus-target`, `RUST_MIN_STACK=16777216` and `-j 2`,
the application integration targets for Loader, Placement, Cluster, Pavé,
Gem Edits, guide art, cutters and Object Browser passed 339 tests across two
runs; 13 tests were ignored. The first batch stopped on the Placement target;
after correcting that fixture, Placement and Object Browser were rerun and
passed. Logs: `L:/lamynus-gems-desktop-20261128/gems-batch-app-20261128-final.log`
and `L:/lamynus-gems-desktop-20261128/gems-placement-browser-20261128.log`.
The five core Gems targets passed 107 tests with no ignored tests, logged at
`L:/lamynus-gems-desktop-20261128/gems-core-20261128-rerun.log`.

The Object Browser test previously referenced a private worker module without
the `test-fixtures` feature; only that worker-specific assertion is now gated.
The target also compiles with OCCT and `test-fixtures`; its ignored native
worker fixture was not run in this batch. A non-rigid Splop refresh fixture now
compares mesh positions and placement to 1e-10, while retaining exact topology
and attribute checks; observed round-off was around 1e-16. The Orient core
fixture explicitly disables scaling when asserting an unscaled basis. These
are test corrections, not proof of Matrix equivalence. Public source audit
reported 16,360 source files, 602 icon bindings, and no errors. Actual desktop
coverage, ignored fixtures and the remaining command options are still open.

## Orient B-rep copies: archive round trip

A default-OCCT fixture orients a generated Box B-rep to two gems, verifies two
new B-rep instances, Undo/Redo, captures save sources, saves an `.lamx` archive,
and reopens it with locally SHA-256-pinned workers. Both copied IDs retain their
placements, canonical source, topology and scene entries. The explicitly run
ignored worker fixture passed (`L:/lamynus-orient-brep-archive-20261128.log`,
`test-fixtures`, `-j 2`). This covers one generated box and two copies; arbitrary
B-reps, native B-reps, copied dependency records, desktop/GPU and Matrix parity
remain unverified.

## Orient reference guide preview

The first selected gem now supplies a temporary procedural wire guide at world
F4. Scale to Gem makes its length 10 mm; otherwise it uses the nominal gem size.
It is available while choosing objects, is not selectable, and disappears on
Cancel without writing to the document. Tests verify 10 mm and original size,
the F4 origin, egui line output and cancellation; all 15 Orient tests passed
with default OCCT (`L:/lamynus-orient-guide-occt-20261128.log`). This is an ephemeral
LAMYNUS preview derived from gem metadata, not Matrix's locked/unlockable document
guide, and it does not reproduce arbitrary custom source geometry. Exact guide
lifetime and size behavior, desktop/GPU and Matrix comparison remain open.

## Orient Scale to Gem

The panel checkbox and `ScaleToGem=` now affect both preview and copied output:
the LAMYNUS add-on's existing rule uses a 10 mm reference and scales each object by
the target gem length divided by 10. A fixture independently checks offsets for
5 mm and 10 mm targets, and an egui pointer fixture toggles the checkbox and
checks the resulting staged placement. Thirteen Orient tests passed with
default OCCT (`L:/lamynus-orient-scale-occt-20261128.log`). Native form and Ghidra
inspection confirms action routing at `01856B60` and `018564D0`, but the COM
calls have not established the numeric formula. Matrix comparison with non-round
gems and the visible reference guide remain open.

## Orient workbench selection across docks

A persistent egui workbench fixture waits for the dock layout to settle, clicks
a gem in the left-docked builder, switches to object picking, docks the builder
on the right, clicks a curve, and commits a copy. It passed both without default
features (`L:/lamynus-orient-workbench-pick-20261128.log`) and with default OCCT
(`L:/lamynus-orient-workbench-pick-occt-20261128.log`). The earlier replay created
new egui contexts while the dock was still animating; its click used a viewport
rectangle that no longer matched the actual frame. The new evidence covers
synthetic workbench input after settling, not native desktop focus, moving the
dock with a mouse, picking during the animation, or GPU presentation. A Back
action is also available when returning from selection with both inputs present.

## Orient selection after opening

Orient can now open without a selection and switch between gem and object pick
modes; Enter or Done advances selection. The panel also exposes pick buttons for
changing existing sources. A controller fixture selects two gems and an object,
advances, creates copies and undoes them. An isolated egui viewport-handler
fixture picks a gem and line through the actual scene picker in a fixed viewport
(`L:/lamynus-orient-handler-20261128.log`, no default features). A separate full
workbench replay attempt did not select the gem while its dock/view rectangles
changed (`L:/lamynus-orient-pick-replay-20261128.log`); its cause remains unresolved,
so actual desktop clicking and docking are not established by the handler test.
Ten focused tests passed with OCCT (`L:/lamynus-orient-pick-occt-20261128.log`)
before the final source-count guard; nine passed without default features after
that guard (`L:/lamynus-orient-pick-final-20261128.log`).
Guide, Scale to Gem, dependency copying and Matrix comparison remain open.

## Orient multiple gems and objects

With gems and objects preselected, Orient stages every object/gem pair and
commits copies while keeping source objects, following the existing LAMYNUS Matrix
add-on's copy model. All copies are inserted in one transaction; source stamps,
output count and estimated geometry usage are checked before cloning. Objects
with extensions are rejected because their dependency remapping is not yet
implemented. Preview draws at most 128 pairs and reports that limit. A two-gem,
two-object fixture checks four positions, untouched sources and one-step
Undo/Redo; another checks stale secondary gem and output limit. OCCT fixture
checks one B-rep copy. The entire Gem Cluster integration suite passed 19 tests
with default OCCT (`L:/lamynus-orient-multi-suite-20261128.log`). This is evidence
of the LAMYNUS add-on copy model, not proof of exact Matrix behavior; picking after
opening, guide and Scale to Gem, dependent objects, B-rep multi-copy archive,
desktop/GPU and Matrix comparison remain open.

## Orient preserves object frame

Orient now composes the object placement with the gem frame instead of replacing
the object's translation and axes with the gem's frame and one uniform scale.
A 90-degree gem fixture independently checks the transformed origin and two
axes of an offset, non-uniformly scaled object; an application fixture checks
the offset preview, commit and Undo. Seven focused app tests passed with default
OCCT features (`L:/lamynus-orient-frame-app-final-20261128.log`). The existing LAMYNUS
add-on models the input relative to a guide frame; the exact Matrix guide and
scale semantics remain to be checked, and multiple gems/objects are not yet
implemented. The `lamynus-core` lib-test target could not compile due to 107 errors
in existing B-rep tests (`L:/lamynus-orient-frame-core-20261128.log`); the focused
app integration suite builds the changed core and runs the independent fixture.

## Orient curve and B-rep preview

Orient now draws current scene representations of non-mesh objects using the
same placement as Apply, with source and scene freshness checks. A line fixture
checks preview strokes, analytic transformed endpoints, commit and Undo; an
OCCT box fixture checks preview strokes, unchanged canonical geometry,
placement and Undo. Five focused Orient tests passed with default OCCT features
(`L:/lamynus-orient-scene-preview-occt-20261128.log`); four passed without default
features (`L:/lamynus-orient-curve-preview-20261128.log`). This is display-derived
preview, not an exactness proof for arbitrary curved or trimmed B-reps. Desktop,
GPU presentation, multi-selection and Matrix comparison remain open.

## Orient object preview and source freshness

For a selected mesh object, Orient previews the original mesh at the same
transform used by Apply. Both the gem and object stamps are captured on open;
a changed source hides the preview and prevents Apply. An egui fixture checks
that preview lines disappear on Cancel; controller fixtures compare preview
and committed placements, Undo, and changed-gem or changed-object rejection. All
13 no-default Gem Cluster tests passed (`L:/lamynus-orient-preview-suite-20261128.log`);
the three focused tests also passed with default OCCT features
(`L:/lamynus-orient-preview-occt-final-20261128.log`). This
does not cover B-rep/curve preview, changed-object UI, multi-selection, desktop,
GPU or comparison with Matrix.

## Orient to Gem panel and incorrect cluster preview

Orient now displays its selected gem thumbnail and object with a Set to Gems
button instead of the unrelated Cluster controls. Its recompute no longer creates
an unrelated cluster of preview stones. The existing command still requires one
gem and one object selected before opening. Scale to Gem is disabled because a
reference guide gem is not implemented. Two no-default tests passed: egui
rendered the selected inputs and command, Cancel left the object unchanged,
and the existing placement/Undo fixture produced no cluster preview. Log:
`L:/lamynus-orient-ui-20261128.log`. Interactive selection, multiple gems/objects,
guide, object preview, desktop/GPU and Matrix comparison remain open.

## Rigid Flow of one independent gem with prongs

A focused fixture moves and copies an unlinked mesh gem together with its
gem-centered mesh prongs, verifies copy links, preview shapes, stale and added
prong refusal, one-step Undo/Redo and save/reopen. It passed with default OCCT
features (`L:/lamynus-flow-prongs-occt-20261128.log`); 17 Flow tests passed in the
no-default configuration (`L:/lamynus-flow-prongs-final-20261128.log`). This does
not establish support for linked gems, shared prongs, other settings, arbitrary
surfaces, non-rigid flow or desktop/GPU behavior.

## Rigid Gem Flow to 3D curves

Two no-default integration fixtures flow an independent offset mesh gem from a
straight base onto a vertical line and a quarter-circle in the XZ plane. They
check the preview transform against independent analytic positions and axes,
the committed transform, unchanged gem geometry and Undo/Redo. All 16 focused
Flow integration tests passed (`-j 2`, `L:/lamynus-target`), log
`L:/lamynus-flow-3d-suite-20261128.log`; public source audit found zero errors.
These checks cover rigid Flow only. The manual's general non-rigid option,
coordinated prongs/objects, History, desktop/GPU and Matrix comparison remain
open; no new behavior is claimed from these fixtures.

## Gem Update ordinary-gem viewport preview

For the no-selection, whole-document scan, the preview now retains the scanned
document revision. Any intervening document edit makes that preview stale and
prevents Apply; selection-scoped Update still relies on its selected source
stamps. A no-default-features fixture moved an unrelated point after each kind
of preview: the whole-document scan refused Apply without changing the drawing,
while the selected gem could still be rebuilt. Adding or deleting gems, desktop
presentation and other concurrent edits were not directly exercised.

Gem Update now retains the ordinary gem mesh it already builds while checking
the stored record, and draws that staged mesh before Apply. Preview allocation
is checked against the configured byte limit; stale source stamps suppress the
preview and prevent commit. A headless egui fixture compares staged and committed
mesh, checks Undo and verifies stale rejection after moving the source. Seven
filtered no-default tests passed across Gem Edits and Gem Placement (`-j 2`,
`L:/lamynus-target`); log `L:/lamynus-update-preview-suite-20261128.log`. Public source
audit found zero errors. This fixture covers one round mesh; B-rep preview,
batch stress, desktop/GPU presentation and Matrix comparison remain open.

## Gem Links source status

Gem Links now displays the recorded link state separately from the source's
observed presence and revision, and reports whether an optional orientation
guide exists. It does not infer that matching revisions prove geometric validity.
The report panel warns after a document change and disables stale export; the
existing command guard also refuses it. Two no-default Gem Placement fixtures
passed for unchanged, moved and deleted source, panel warning and stale export;
five filtered Gem Edits history tests passed (`-j 2`, `L:/lamynus-target`). Logs:
`L:/lamynus-gem-links-status-final-20261128.log`,
`L:/lamynus-gem-links-history-20261128.log`. Public source audit found zero errors.
This checks a curve source; guide topology, all surface types and desktop/Matrix
behavior remain unverified.

## Gem Placement Links panel

The existing Gem Links report now opens a themed, dockable report panel with
gem thumbnails, and retains its command transcript output. The panel supports
the existing report `File=` export and closes on Enter or Cancel; report rows
remain bound to the selection captured on opening even if selection changes.
An egui/controller fixture checks the CMD alias, selected curve source, panel
title, export after a selection change and unchanged document. Focused test
passed after the selection-binding change (`L:/lamynus-gem-links-final-20261128.log`).
The no-default Gem Placement suite passed 149 tests and Gem Edits passed 51
with two ignored before that final binding change (`-j 2`, `L:/lamynus-target`);
public source audit had zero errors. Actual mouse docking, F6/menu entry and
desktop/Matrix behavior remain unverified.

## Matrix style profile projection

The read-only `.mss` profile thumbnail formerly always projected XY, flattening
profiles lying in XZ or YZ. It now selects the two axes with the greatest sampled
extent. An egui fixture constructs a rational XZ quarter-circle style, opens
the floating inspector and checks that the drawn path spans both screen axes;
the source archive stays unchanged. The no-default Gem Edits suite passed 51
tests with two local tests ignored (`-j 2`, `L:/lamynus-target`), log
`L:/lamynus-mss-xz-suite-20261128.log`; public source audit reported zero errors.
This is a sampled orthogonal inspection view, not a general best-fit plane or a
Matrix Bezel solver mapping. `.mss` geometry application remains unavailable.

## Selected setting thumbnail

Load Style now draws a top-view thumbnail of the actual staged setting meshes
when a setting is selected, reusing the existing linked-setting thumbnail path.
It hides this thumbnail if its source stamps are stale. An egui fixture checks
the selected-preview caption and mesh-edge shapes as well as the existing
viewport and stale-source behavior. The no-default Gem Edits integration suite
passed 50 tests with two local tests ignored (`-j 2`, `L:/lamynus-target`); log
`L:/lamynus-setting-thumbnail-suite-20261128.log`. Public source audit had no errors.
This is a small top view of selected staged meshes; unselected saved settings
still show target-gem thumbnails. Visual quality, multiple separated targets,
desktop/GPU and Matrix parity are not verified.

## Stale Gem Edits preview

Match, Load Style and Gem Update now check their staged source stamps before
painting their preview; stale previews are hidden and the panel disables the
corresponding Apply/Create button with a message. The existing commit guards
still refuse stale results. Headless egui fixtures move a Bezel style target or
the surface of a non-rigid Splop after staging, and check that the preview
disappears, Enter refuses and the document is not changed by Apply. Filtered
no-default preview tests passed 5 in Gem Edits and 26 in Gem Placement (`-j 2`,
`L:/lamynus-target`); log `L:/lamynus-gem-stale-preview-20261128.log`. Public source
audit found zero errors. Match's stale panel behavior, physical desktop,
GPU and arbitrary source changes remain unverified by these fixtures.

## Load Style with two B-reps

An OCCT fixture applies one authored Oval style to two Loader B-reps at
different positions. It checks both staged previews, one-step Undo/Redo,
save-source capture, and a pinned-worker save/reopen preserving each B-rep's
source, topology, placement, gem shape and scene object. The focused test passed
with `test-fixtures`, locally SHA-256-pinned workers, `-j 2` and
`L:/lamynus-target`; log `L:/lamynus-style-multi-brep-20261128.log`. The proof vector
introduced for Gem Edits is now memory-reserved before growth. The fallback
`--no-default-features` Gem Edits suite passed 50 tests with two local tests
ignored; public source audit had zero errors. This fixture covers two generated
gems and one style, not arbitrary batch sizes, curves or desktop/GPU behavior.

## Gem edit B-rep save evidence

A pinned-worker fixture exposed `Missing("BRep save topology proof")` after
applying an Oval style to a Loader B-rep. The shared Gem Edits geometry path
now reserves an attested candidate and retains the published topology proof,
following Gem Loader's existing path. The fixture then saved and reopened the
result and checked canonical source, topology, placement, gem spec and scene.
Another fixture checks source capture after Apply, Undo and Redo. Both passed
with OCCT, `test-fixtures`, locally SHA-256-pinned workers and `-j 2`; the full
Gem Edits integration run passed 51 with three ignored, including the separately
run archive fixture. Logs: `L:/lamynus-style-oval-roundtrip-20261128.log` (failure),
`L:/lamynus-style-brep-evidence-final-20261128.log` (focused pass), and
`L:/lamynus-style-brep-gem-edits-suite-20261128.log` (suite). Public source audit
reported zero errors. The checked case is one Oval B-rep; other geometry,
multi-target edits, GPU/desktop and Matrix compatibility remain open.

## Oval style on a Loader B-rep

With the default `occt-brep` feature and local OCCT 8.0.1 runtime, a fixture
creates a round Loader B-rep, stages an authored Oval `.lamstyle` gem style, applies
it and compares the preview mesh's X bounds with the resulting B-rep's source
bounds. It also checks Oval metadata, scene publication and Undo/Redo. The six
`load_`-filtered Gem Edits integration tests passed (`-j 2`, `L:/lamynus-target`);
log `L:/lamynus-style-default-load-20261128.log`. This is one generated B-rep and
one measured axis; it does not establish full surface equivalence, archive
round-trip, GPU/desktop presentation or Matrix `.mss` application.

## Load Style gem attribute preview

For native `.lamstyle` attribute styles that change gem geometry, Load Style now
builds and bounds a disposable preview mesh during recomputation, draws it from
the target's stamped placement and refuses Apply if that source has changed.
An egui fixture clicks the saved style image, checks a viewport preview shape,
compares the staged mesh with the committed mesh, exercises Undo and confirms
that moving the target after preview prevents Apply. The no-default `gem_edits`
suite passed 50 tests with two local fixtures ignored (`-j 2`,
`L:/lamynus-target`); public source audit found zero errors. Log:
`L:/lamynus-style-gem-preview-suite-20261128.log`. This checks a round mesh gem;
B-rep output, GPU/desktop presentation, other cuts and Matrix behavior remain
unverified. Matrix `.mss` remains inspection only.

## Load Style setting preview and selectable images

Load Style now paints the staged setting and seat meshes in the viewport using
the same path as Match Attributes; previously those plans existed without being
drawn. A headless egui fixture checks that the authored Bezel preview is drawn,
disappears on Cancel and leaves the document unchanged. The saved-style gem
thumbnail is now clickable and the list identifies Gem, Bezel, Scallop, Head
and Prong entries. The list no longer invokes setting validation, including
prong mesh construction, on every frame. A pointer fixture selects the image,
applies an attribute style and undoes it. The no-default `gem_edits` suite
passed 50 tests with two local fixtures ignored (`-j 2`, `L:/lamynus-target`);
public source audit had zero errors. Log `L:/lamynus-style-viewport-suite-20261128.log`.
This verifies an egui shape stream, not GPU presentation or desktop. The setting
list thumbnail still shows the target gem rather than the setting geometry;
attribute-style viewport preview and Matrix `.mss` application remain open.

## Native LAMYNUS style choices

Load Style now lists the styles in a selected native `.lamstyle` store, with a gem
thumbnail and selectable name, instead of requiring the name to be typed. A real
egui pointer fixture chooses a saved gem-attribute style, applies it and undoes
the result; the complete `gem_edits` integration target passed 49 tests with two
local-installation tests ignored (`--no-default-features`, `-j 2`,
`L:/lamynus-target`). Public source audit reported zero errors. Log:
`L:/lamynus-style-picker-suite-20261128.log`. Setting entries currently show the
target gem thumbnail rather than a drawing of the setting; desktop, narrow docks
and Matrix comparisons remain open. Converted `.mss` continues to be inspection
only: the mapping to equivalent Matrix geometry is not established.

## Gem Attribute History panel

The existing read-only history report now has its own stable ToolPanel, using
the shared dock/floating host and theme. It shows gem thumbnails and the recorded
placement/linked-setting rows, and closes or exports through the existing report
session. A headless egui fixture checks the rendered title and a report row,
the panel key, Enter closing the session, and unchanged document entities.
`gem_edits` integration tests passed 48 with two local-installation fixtures
ignored (`--no-default-features`, `L:/lamynus-target`, `-j 2`); public source audit
reported zero errors. Log `L:/lamynus-history-panel-suite-20261128.log`.
This is an inventory of recorded links and settings, not a full Matrix History
implementation. Mouse close, dock movement, DPI, desktop and Matrix comparison
remain unverified.

## Gem Update persistence and egui preview

Two focused `gem_placement` integration tests passed with `--no-default-features`,
`L:/lamynus-target` and `-j 2`. A NURBS-plane fixture saves a non-rigid Splop,
reopens it, moves the source and applies Gem Update; Undo/Redo restore the
expected entity and a second save/reopen followed by Refresh preserves its mesh
and placement. A separate workbench egui fixture finds the staged green preview
segments and verifies that they disappear when Update is cancelled. Logs:
`L:/lamynus-update-persistence-20261128.log` and `L:/lamynus-update-preview-20261128.log`.
These fixtures do not verify desktop interaction, GPU presentation, OCCT/B-rep,
arbitrary surfaces or equivalence with Matrix.

## Gem Update replays non-rigid Splop

Gem Update now stages the same guarded non-rigid replay as Refresh Links,
including its preview mesh, placement, link and morph digest. Apply commits
these together with other update plans; it checks both the gem and surface
stamps. A fixture moves the source surface and tests selected and document-scan
routes, Undo, changed-source rejection, and refusal/skip of an independently
edited output. A mixed scan also rebuilt a regular gem and replayed a deformed
gem together, then undid both in one step. The Gem Edits integration suite passed 47 tests with two local
fixtures ignored; the focused replay fixture passed afterward, using no default
features and `-j 2`. Desktop preview, arbitrary surfaces, B-reps and Matrix
parity remain open.

## Gem Update and non-rigid Splop

Gem Update previously rebuilt a non-rigid Splop mesh from nominal gem dimensions,
discarding its deformation while leaving its replay metadata. The initial guard
rejected an explicitly selected deformed or unreadable placement and skipped it
during document-wide scanning. A fixture used
a real non-rigid Splop to check both routes, unchanged geometry and subsequent
Refresh Links. Another checks skipping a malformed placement. Gem Edits passed
47 tests with two local fixtures ignored before the added malformed-link case;
both focused cases passed afterward with no default features and `-j 2`.
The later replay above supersedes the deformed-placement guard for valid recipes;
unreadable or diverged data remains refused or skipped. Desktop acceptance and
Matrix behavior remain open.

## Rigid Flow girdle on planar trim

Rigid surface Flow now uses the shared Pavé affine-surface footprint check for
both linked and independent gems before showing or applying a station. A planar
fixture covers a safe position and a centre outside a hole whose nominal girdle
crosses its boundary; the latter reports a conflict and leaves the document
unchanged. No-default Gem Placement passed 144/144 and Pavé 43/43 with `-j 2`.
The check is for the LAMYNUS nominal girdle polyline on affine patches. Curved or
non-affine patches still use the previous centre check, and arbitrary modified
gem geometry, B-rep faces, desktop presentation and Matrix parity are not proven.

## Gem Loader B-rep Flow Copy

On Windows with OCCT, a Loader-created B-rep gem was copied along two lines;
the fixture checked that source geometry and topology are preserved, the copy
has a distinct gem ID, the result is in the scene, and Undo/Redo restores it.
With `test-fixtures`, a separate ignored fixture was explicitly run using the
SHA-256 fingerprints of the local restore workers: actual save/reopen retained
the copied B-rep source, topology, placement, gem ID and scene object. Both
focused fixtures passed with `L:/lamynus-target`, `-j 2` and a 16 MiB Rust stack.
The tests cover one generated round gem and two lines; GPU presentation,
desktop interaction, other B-reps and Matrix parity remain open.

## Flow Copy to a curved trimmed surface

A new non-OCCT fixture flows a copied non-rigid Splop from a plane onto a
quadratic NURBS surface with a trim hole. A stone away from the hole previews,
commits and refreshes with identical geometry and placement, retains its
source and supports Undo. A second stone whose footprint crosses the hole
reports a conflict, has no valid preview and leaves the document unchanged.
All 13 focused Flow integration tests passed with `-j 2`. This covers these
two sampled placements, not all curved or trimmed surfaces, B-reps, desktop or
Matrix parity.

## Flow Copy of a non-rigid Splop

Flow Copy now carries the original Splop morph recipe to the copied result and
rebinds its output digest to the new mesh and placement. A planar fixture checks
that the source stays unchanged, the copy has a distinct gem identity and
target link, Refresh replays its geometry, and Undo/Redo restores both steps.
The twelve focused Flow tests and ten focused Splop tests passed with no default
features and `-j 2`. The later curved/trimmed fixture above adds limited coverage;
B-rep cases, desktop operation, History and Matrix parity remain open.

## Core library test migration

The core library unit-test target now compiles after migration of fixtures from
document-owned B-rep/display pairs to canonical sources and representation
owners. The `display_`, `reserved_` and `source_` subsets passed 17/17, 4/4 and
35/35 respectively. Canonical shared-B-rep integrity, damaged insertion and
preallocated insertion fixtures also passed. Two old memory assertions were
updated to include the account's baseline metadata reservation; an occurrence
fixture now registers the display needed by its scene receipt. The full unit
suite has not been run. Integration tests reported elsewhere do not replace it.

## Gem Guides with nested NativeBrep

Gem Guides and Profile resolve a NativeBrep body in nested blocks when a
single gem record is on the body or the root. The guide uses the stored
GemSpec and composed occurrence transform; it does not infer a gem shape from
the native body. A migrated local archive fixture checked both metadata
locations, the guide origin, Profile insertion and Undo. The fixture does not
establish source-shape equivalence or Windows viewport behavior.

## Gem Flow with seated Head

Flow can now transport a gem with an LAMYNUS Head whose seat has been cut into
the gem. It checks that the seat record matches the Head bodies before
staging. Copy remaps both the gem identity and the shared Head feature
identity; Move preserves them. A fixture cuts real seats via Match, then
checks Move, Copy, preserved geometry, seat/body metadata, save/reopen and
Undo on perpendicular curves. Surface targets, desktop and Matrix comparison
remain unverified.

## Gem Flow with LAMYNUS settings

Flow now transports linked LAMYNUS Bezel, Scallop and Head bodies with an
independent gem, preserving each body's geometry and relative transform.
Copy gives the new gem and each copied feature new identities. A targeted
fixture checked six round/oval presets on perpendicular lines in Move and
Copy modes, subsequent Save Style selection and Undo. Head seat support was
subsequently added as described above.
This fixture does not establish surface Flow, save/reopen, Windows viewport
interaction, or Matrix parity.

## Gem Flow with imported bezel style

An independently placed gem can carry the supported non-Boolean imported
round Bezel through Flow. Copy remaps the imported metadata to the new gem;
Move preserves the link. An explicitly run local-only fixture used one
installed `Flat Small.mss` to check a perpendicular-line Move/Copy, selecting
the resulting setting for Save Style, and Undo. The Matrix input is not
distributed. This is a sampled LAMYNUS reconstruction, not proof of native
geometry parity; Boolean styles, surface targets and desktop remain open.
Flow's visible preview now shares the cached source and setting-membership
check used by Apply. The existing stale-prong Apply fixture passed, but the
new preview invalidation has not been exercised by a desktop pointer test.

## Gem Flow with imported prong style

The supported sampled `.mss` prong layout now follows an independent gem
through Flow. Move preserves its style metadata; Copy assigns a new gem and
feature identity to the copied prongs. Source prongs are verified against their
recorded recipe before preview, and source stamps and membership are checked
before Apply. A synthetic four-prong archive fixture covers Move and Copy onto
a perpendicular line, style re-selection after the move, and Undo. This does
not establish Matrix geometry parity, desktop behavior, surface Flow or
support for other imported style types.

## Gem Flow with B-rep prong

An independently placed gem can carry an attached B-rep prong along a curve
in Move or Copy mode. The original B-rep source is retained, the prong remains
linked to the moved or copied gem, and Undo restores the inputs. A targeted
OCCT fixture also checks that the prong contributes preview lines in egui.
NativeBrep, multiple prongs, save/reopen, surface targets and desktop/Matrix
comparison have not been validated by this fixture.

## Gem Flow Copy

The Flow panel and `Copy=Yes/No` now choose between inserting gem copies and
moving the originals. A mixed independent/curve-linked mesh fixture checks that
the originals remain unchanged, copies receive distinct gem identities, the
linked copy references the target, and Undo/Redo restores the transaction.
The no-default Gem Placement suite passed 141/141 with `-j 2`. Copy is initially
off to retain the prior LAMYNUS behavior; the Matrix default has not been verified.
Flow Copy of a non-rigid Splop is covered by the later fixture above; B-rep,
desktop, coordinated prongs and History remain unverified or unsupported.

## Independent gems with explicit Flow base

Gem Flow now accepts independent gem entities and adds an illustrated Base
picker. After picking gems, a base and a target of the same kind, the session
previews rigid transport along two curves or between two NURBS surfaces and
commits their placements together. Preview uses the existing source mesh or
available B-rep scene geometry; the source, base and target stamps are checked
again before Apply. Tests cover both line and planar-surface workflows,
offsets, Undo/Redo and edits to each source after preview. The no-default Gem
Placement integration suite passed 140/140 with `-j 2`.

This is not yet general Gem Flow: Copy/Rigid options, independent associated
History, arbitrary other objects and coordinated settings/prongs remain open;
gems with owned History, Pavé membership or linked settings are rejected.
Trim tests cover the centre, not the full footprint. The new panel and source
preview have not been checked on desktop or against Matrix9.

## Curve Flow frame and tangent offset

Core curve Flow now transports the existing station frame and its displacement
from the source path by the tangent rotation, instead of reconstructing a frame
from spin and a single offset. A core fixture checks a tilted, laterally offset
frame carried between perpendicular straight lines. The linked-gem Flow path
also preserves its tangent offset in the new link: an application fixture uses
a Multi-row gem, flows it, refreshes and undoes both operations. Core Gem
Placement passed 38/38 and eight focused application Flow tests passed with
`-j 2` and no default features. This does not validate general unlinked Flow,
arbitrary curves, desktop presentation or Matrix parity.

## Surface Flow trim and cylinder checks

Flow now checks that a gem's projected base point is inside the base trim and
does not draw a destination station whose target link fails validation. Two
planar fixtures place the projected point in a source or destination trim hole:
both report a conflict, show no gem preview and leave the document unchanged on
Apply. A core cylinder fixture also checks the carried UV tangent, normal and
offset. Seven focused application Flow tests and the cylinder fixture passed;
the public source audit passed. This validates the projected centre only, not
the complete gem footprint against trim, arbitrary curved trims or desktop.

## Surface Flow UV orientation

Rigid and non-rigid surface Flow now transport the local orthonormal UV frame,
not just the normal. A core fixture with parallel planes whose UV axes differ
by 90 degrees checks the carried orientation and normal offset for both paths;
an application fixture checks the linked gem preview count, committed frame
and Undo. Core Gem Placement passed 36/36, six focused app Flow tests and seven
Transform Flow tests passed with `-j 2`. These fixtures do not establish behavior
on arbitrary curved or trimmed surfaces, desktop preview or Matrix parity.

## Gem Flow conflict atomicity

Flow now refuses Apply when any selected linked gem has a conflict or lacks a
resolved station, and the panel disables Apply while conflicts are displayed.
A mixed curve-linked and surface-linked selection targeting a curve confirms
that the valid preview is not committed alone and the session remains open.
The five focused Flow integration tests passed with `--no-default-features`
and `-j 2`; desktop conflict recovery has not been checked. This guard does not
implement general Flow Base/Target or the other missing manual options.

## Gem Flow selection after opening

The existing linked-gem Flow path now opens without preselection and offers
illustrated gem and target pickers. Users can toggle several linked gems, finish
selection, then pick a curve or NURBS surface target. A controller integration
fixture covers this sequence, preview, untouched unselected gems and Undo;
the complete no-default Gem Placement suite passed 134/134 with `-j 2` and the
public source audit passed. The new pointer path and panel have not been checked
on desktop. This does not implement the manual's general object flow, explicit
Base/Target, Copy/Rigid options, prongs, or History; the existing linked-gem
path remains only a partial implementation.

## Gem Follow selection after opening

The Follow picker stays active until the user finishes selecting, so a group may
contain more than two gems. Clicking a selected gem removes it; Enter or the
panel's Done selecting button finishes the selection without committing, and a
subsequent Apply commits the preview. At least two gems are required. The
`gem_placement` integration suite passed 133/133 with `--no-default-features`
and `-j 2`; the selection fixture covers three gems, removal and re-addition,
preview, separate selection/commit steps and Undo. Desktop picking, panel
appearance and Matrix behavior remain unverified.

## Prong placement in Match and LAMYNUS styles

Match Attributes and Save Style now account for each source prong body's rigid
placement when interpreting its recorded site. The transformed anchor is checked
against the source gem before a setting is copied or saved; an independently
displaced prong is refused rather than silently replayed at its old position.
The Gem Edits integration suite passed 47 tests with two local-installation
fixtures ignored (`--no-default-features`, `-j 2`). Fixtures cover a source gem
and its prongs rotated and translated together, target replay, individual prong
parameters, Undo, and refusal after moving a prong away from its gem. These checks
do not establish automatic prong following in Gem Control, desktop behavior,
arbitrary edited body geometry, or Matrix style compatibility.

Requested after the Gem Splop implementation pass. Windows, `CARGO_TARGET_DIR=L:/lamynus-target`, build parallelism `-j 2`; native runtime uses the pinned OCCT and adapter directories.

- `cargo test -p lamynus-core --test gem_placement --test gem_pave --test gem_edits -j 2 -- --test-threads=2`: 62 passed across the three integration binaries; log `L:/lamynus-gem-batch-core-20261128.log`.
- `cargo test -p lamynus-kernel --features 3dm-brep --test trimmed_surface_face -j 2 -- --test-threads=2`: initial 12 passed and one seam test failed. A closed but non-periodic spline seam was not recognized; after checking endpoint derivative continuity and wrapping the closed chart, the focused case passed and the full 13 tests passed; logs `L:/lamynus-gem-batch-trim-20261128.log`, `L:/lamynus-gem-seam-retest-20261128.log`, and `L:/lamynus-gem-batch-trim-rerun-20261128.log`.
- App batch (`gem_placement`, `gem_pave_panel`, `gem_edits`): Gem Edits 13 passed, Pavé 40 passed, and Gem Placement initially 139 passed / 1 failed. The Splop B-rep fixture discarded its transient representation by cloning the document; it was corrected to insert its curve into the existing controller, and its obsolete conflict-only expectation was updated to verify active replay and Undo. The corrected case passed alone and the complete Gem Placement binary then passed 140/140. Logs `L:/lamynus-gem-batch-app-20261128.log`, `L:/lamynus-gem-brep-splop-retest-20261128.log`, `L:/lamynus-gem-brep-splop-retest2-20261128.log`, and `L:/lamynus-gem-placement-rerun-20261128.log`.
- The app library test target could not compile: 315 errors include stale `Brep`/`CanonicalBrep` fixture APIs throughout existing library tests. Log `L:/lamynus-gem-nonrigid-unit-20261128.log`; those library fixtures were not run. An equivalent public-command integration case for non-rigid Splop, Refresh, Flow, edited output conflict and Undo was added and passed separately; log `L:/lamynus-gem-nonrigid-integration-20261128.log`.
- The Gem Positioner filter in `gem_panel` passed 4 tests; 26 other tests were filtered. Log `L:/lamynus-gem-positioner-20261128.log`.
- `cargo check -p lamynus-app --features occt-brep --tests` also encountered pre-existing `selection_overlay` fixture type errors; this is not a clean whole-suite test build.

These automated tests do not establish desktop UI behavior, equivalence with Matrix9, or complete command/option coverage. Desktop runs and recording remain open. The seam checks cover specific fixtures, not all periodic surfaces and trims.

## Linked setting inventory

Gem Attribute History now discovers linked Bezel, Head, Scallop and gem-centred
Prong features by recorded gem identity, groups the multiple bodies of one
feature, and lists the feature and object count. It does not infer links from
spatial proximity. A focused unrelated-gem/grouping fixture and the complete
`gem_edits` integration binary passed (14/14); log
`L:/lamynus-gem-edits-style-index-20261128.log`. These records are an inventory,
not Matrix `.mss` compatibility. Match now rebuilds associated Bezel features
on same-shape target gems when targets are selected before the source; it uses
one transaction and rejects stale sources. With no linked setting, Apply is
refused; the legacy gem-attribute path remains available only with `Mask=`.
The JSON Save/Load paths still operate on gem attributes. Other setting/cutter
types, a style picker, selection after opening and Matrix `.mss` remain open.


## Match Attributes — linked Bezel

An integration fixture checks target-before-source ordering, non-mutating
preview, rebuilding Bezel parameters on the target, one-step Undo and refusal
when a source body disappears after preview. Another confirms an unstyled source
does not replace a target gem; the legacy explicit `Mask=geometry` case remains
covered. `gem_edits` passed 16/16; log
`L:/lamynus-match-bezel-suite-final-20261128.log`. Viewport preview was wired to the
exact staged meshes afterward and has only been compiled, not visually tested.
The source/target workflow, geometry and appearance have not been compared with
Matrix9; other setting families and selection UI remain incomplete.


## Match style picker and Scallop

The Match panel is registered as a dock/floating tool, lists source features and
selects Bezel and Scallop individually. It draws thumbnails from linked source
meshes and shows selected target previews; Head/Prong remain disabled. The new
Scallop integration test deselects Bezel, creates three cutters, confirms their
parameters and one-step Undo; `gem_edits` passed 17/17. Log
`L:/lamynus-match-scallop-picker-20261128.log`. Thumbnails, dragging/docking, source
selection after invoking, desktop preview, and actual Matrix comparison remain
unverified; the current entry still requires target and source preselection.


## Match selection after opening

The controller now opens Match with no selection, collects target gems until
Enter, and then accepts a distinct source gem; clicking an already-selected
target removes it. Viewport selection uses the source-aware scene picker and
staged target markers. The 18-test Gem Edits suite passed before the target
toggle was added; the updated target-toggle, source, Apply and Undo fixture
then passed independently. Logs `L:/lamynus-match-interactive-20261128.log` and
`L:/lamynus-match-pick-toggle-20261128.log`. The physical desktop pick, marker,
dock and clipboard-style workflows are not yet visually verified.


## Match Head and seats

Match now rebuilds linked Head bodies. A Head with seats is available when its
complete `SeatParams` are stored; the target gem mesh is transformed to world
space, cut, transformed back and committed with the new head and seat record in
one Undo transaction. New Head Builder commits preserve those parameters. An
older record with seat cuts but no parameters is disabled. A target with existing
seat history and multiple matching seat-bearing heads are refused to avoid
overwriting history.

Gem Edits passed 20/20 and Head Builder passed 9/9, including a rotated and
translated target and Undo; additional focused tests checked builder seat
parameter persistence and refusal of an existing seat history. Logs:
`L:/lamynus-match-head-complete-20261128.log`, `L:/lamynus-head-seat-persistence-20261128.log`,
`L:/lamynus-match-head-seat-conflict-20261128.log`. This does not verify Matrix9
parity or physical viewport interaction. Prong and other setting types remain open.


## Match gem-centred Prong

Match rebuilds gem-centred Prong bodies for round gems using their recorded
individual site and parameters. It rotates the site into the target's rigid
frame, adjusts radial placement for the target diameter, creates fresh feature
identities and refuses stale anchor positions or non-rigid transforms. One
fixture verifies four prongs, a 90-degree rotated and differently sized target,
one individually edited fillet, and Undo. The full Gem Edits suite passed 22/22;
log `L:/lamynus-match-prong-suite-20261128.log`. Shared/junction prongs, fancy gem
shapes, desktop and Matrix equivalence remain unverified or unsupported.


## Match style conflict recovery

When selected styles cannot all be rebuilt, the Match session remains open,
discards every partial preview and reports the issue so the user can deselect a
style. An integration fixture combines an incompatible Head seat with a valid
Bezel, deselects the Head, applies the Bezel and checks Undo; the Gem Edits
suite passed 25 tests (one installation-dependent fixture ignored). Log
`L:/lamynus-match-style-conflict-20261128.log`. Desktop appearance remains open.

## Match prongs on identical fancy gems

Gem-centred prongs can now be copied between fancy gems with identical complete
specifications and rigid placements. The original recorded prong sites and
parameters are transformed into the target frame, without inferring a new
girdle placement. A focused integration fixture checks an oval target rotated
90 degrees, preview, Apply, Undo and refusal for a different size. Both prong
matching fixtures passed. Resizing fancy gems, shared prongs, desktop behavior
and Matrix comparison remain open; the original placement algorithm is not
validated by this copying fixture. No-default app check and public audit passed.

## Map, Reporter and History — gem instances

The three read-only reports include each occurrence of a shared single-member
gem definition. Map composes the occurrence and member transforms; History uses
the occurrence identity and Reporter counts each occurrence. A focused fixture
checks two occurrences with translation and rotation, the member offset,
document immutability and refusal of a non-rigid scaled occurrence. It passed;
the no-default app check and public audit passed. Multi-member/nested gem
definitions, nonuniform instance reporting, desktop overlays and Matrix comparison
remain open.

Follow-up: report discovery now traverses nested definitions, composes their
transforms and still rejects multiple recorded gems per root occurrence. A
two-level fixture verifies discovery, position and uniform-scale dimensions
in Map and Report. The traversal has depth, node and cycle guards; those guards
have not been exercised by this fixture. Default-feature Gem Edits passed 58
tests with three local fixtures ignored
(`L:/lamynus-gems-desktop-20261128/gem-report-nested-suite-20261129.log`).

Uniform scale is now included in the reported dimensions for plain gems and
single-member instances, with the composed member transform. A focused fixture
checks doubled width and eightfold calculated mass, Map position and dimensions,
plus refusal of nonuniform scaling. Gem Edits passed 27 tests with one ignored
before an additional plain-gem scale fixture passed separately. The calculation
uses the recorded gem specification; it does not certify arbitrary edited mesh
geometry or guarantee equivalence with Matrix9.

## Partial Windows observation — Loader and Curve

On the current debug build, `_gvLoader` opened its docked panel and displayed a
round preview. Selecting Oval changed the panel to its graphical size dial and
changed the preview; Enter created the displayed 8 × 6 mm oval at the origin.
On a separate line created by CMD and selected in the top viewport,
`_gvGemOnCrv` opened the illustrated panel and showed 24 preview stones; the
panel Apply button created the row visibly. These observations do not measure
the geometry, cover all options or establish Matrix equivalence, and do not
cover Surface, Browser, F6, dock dragging, Undo or a recording. The left dock
needed scrolling to expose the Loader's lower controls at this window height.
Launching the bare debug executable without its OCCT DLL search path produced a
Windows loader error; launching it with the project dependency paths succeeded.

## Gem Edits CMD aliases and style entry

A Windows check exposed `_gvLoadStyle` as an unknown command despite its alias
being defined. CMD now routes Gem Control, Match, Save/Load Style, Update, Map,
Report and History aliases to their existing services. Macro options accept
Matrix underscore prefixes and quoted values containing spaces; invalid macros
close the newly opened session. Load Style also keeps a name while the user
chooses the file, instead of discarding it when the default store lacks it.

The Gem Edits integration suite passed 29 tests, with one installed-file test
ignored. To avoid replacing the running debug executable, that test run
temporarily gated the binary target in Cargo metadata and restored the manifest
afterward. On a separately built Windows executable, `_gvLoadStyle` opened the
panel and a local Matrix Prong `.mss` displayed its matching BMP. This confirms
inspection, not application of Matrix style geometry; the other aliases and
macro options have not all been exercised on the desktop.

## Gem Placement macro routing

The common CMD path now resolves the remaining Placement aliases and canonical
IDs with options, including the installed F6 macro
`_gvGemGuides _Information=_On _Enter`. A terminal Enter/Apply/Cancel followed
by another token is rejected before the command runs. Integration checks cover
the Guides macro and Undo, Advanced options through alias and canonical ID,
and the full command name with spaces. The app Placement suite passed 145/145;
Gem Edits passed 29 with one ignored, the no-default check and public audit
passed. This does not verify the Guides information overlay after commit, the
physical F6 menu, all macros, Browser or Matrix9 behavior.

## Matrix style archives and Gem Guides layer visibility (2026-11-28)

The manual describes Gem Load Styles as applying a setting or cutter builder
recipe to a selected gem. The current LAMYNUS Gem Style store instead stores gem
attributes, and the Matrix `.mss` path only inspects archives. These are not
interchangeable workflows. An installed-file test read and byte-for-byte
round-tripped the 443 Matrix factory `.mss` archives on this machine, including
their encoded NURBS entries; it also exercised typed Bezel parameters. This
proves archive handling for those samples, not geometry reconstruction or
Matrix compatibility of Save/Load Styles. Builder-specific geometry, linked
feature metadata, preview, Undo and desktop acceptance remain to be implemented
and checked against Matrix-generated examples.

Guide overlays now use the document's effective visibility permissions, so a
hidden source layer suppresses the overlay without discarding its toggle state.
The focused integration test passed after hiding and showing the assigned layer;
it checks the same overlay iterator used by the viewport, not rendered pixels.

## Style command selection after opening

Save Style and Load Style can now start with no selection and ask for a gem in
the viewport. The common viewport picking path validates the hit before the
session accepts it; the menu and command aliases share that path. A controller
integration check exercises both commands, pending file/name options, a store
round trip and Undo. The Gem Edits suite passed 30 tests with one installed-file
test ignored; the public source audit passed. The new click interaction has
not yet been exercised in a desktop window. This is selection workflow only:
Matrix `.mss` setting/cutter application and saving remain unimplemented.

## Windows check: choosing a gem after Style opens

On an isolated Windows build, a test gem was created through Gem Loader. With
no gem selected, `_gvSaveStyle` opened the selection prompt; clicking the gem
in Perspective advanced the panel to its file/name controls. Applying wrote an
LAMYNUS JSON test file, whose chosen name was verified on disk. `_gvLoadStyle` then
opened without preselection, accepted a viewport click, loaded that file and
closed on Apply. The same gem was used for both operations, so this desktop
check does not prove a visible geometry change, Undo, Matrix `.mss` application,
or menu/F6 routing. The existing integration test covers a different-sized
target and Undo.

The check exposed misleading Save Style preview text that said "saved" before
Apply; the source now says it will save or replace on Apply. The focused test
passed and asserts that the file does not exist before Apply. The Windows build
used for the interaction predates this text correction; the corrected message
has not been checked visually. Public source audit passed.

## Auto Pavé desktop preview and performance work

In the separate Windows test document, a 20 × 20 mm surface was made using
Rectangle and PlanarSrf. `_gvPaveDialog` accepted a viewport click and showed
137 stones in the four viewports. The application became temporarily
unresponsive while drawing the preview; Apply and parameter changes were not
verified in that run. The preview renderer previously rebuilt each gem mesh
for each viewport on every draw. It now reuses shared meshes for equal gem
specifications until the layout, Springs working set or refresh changes. The
full Pavé integration run and a repeat of the desktop timing were started after
this change; do not treat the optimization as desktop-validated until that
repeat succeeds. This does not address unverified Matrix behavior or `.mss`.

After the cache change the `gem_pave_panel` integration suite passed 40/40,
including a new check that changing spacing replaces the preview and keeps its
transforms consistent. A later draw-path change reuses the camera projector and
projects each vertex once per stone; that later change compiled but the full
suite was not rerun after it. The public source audit passed.

In the original Windows preview session, Enter ultimately committed the 137
stones and Ctrl+Z removed the row in one step. On separate builds with the
mesh cache and then with the projector change, the same 137-stone preview
appeared, but accessibility reads still timed out during some redraws. There
were multiple test windows open, so these observations do not quantify speedup;
responsiveness and changing Spacing during a dense preview remain open. The
cache and projector changes preserve full facet lines rather than reducing
preview detail.

## Pavé aliases, macros and preview invalidation

CMD now routes all six Pavé builder aliases and their canonical IDs through
the same sessions, including Matrix-style leading underscores on commands,
option names and option values. A terminal Apply/Cancel must be last; invalid
options cancel the newly opened session. Focused integration checks verified
all six aliases and actual option values, two installed-F6-style Surface macro
cases, and cache invalidation when preview data is changed through the mutable
session accessor. All four focused checks passed. The broader 40-test Pavé run
was performed before these latest dispatch changes; it has not been rerun since.
The public source audit passed. Desktop checks of these new macro spellings and
the unresolved dense-preview responsiveness remain open.

## Refresh after an in-session surface edit

Pavé Refresh reloads the current surface geometry, placement, trim, feature
recipe and source stamp before rebuilding stations. Preparation is staged on a
session copy, so an error leaves the previous session intact. A focused test
moved the host surface while its builder was open, confirmed that Apply refused
the stale preview, then refreshed, committed and undid the new placements while
preserving child IDs. A broader set of refresh tests is running; this is not a
desktop or save/reopen acceptance of every refresh scenario.

## Refresh via CMD and Matrix Bezel comparison

An open Pavé session now accepts `Refresh` and `_Refresh`, and a builder macro
can invoke `_Refresh` after opening. The moved-surface integration test passed
through both the direct CMD option and `_gvPaveDialog _Refresh`, with stale
preview refusal, preserved child IDs and Undo; desktop use remains unverified.
Public source audit passed.

A local inspection compared straight, tapered and under-bezel factory archives.
Their stored top and bottom NURBS outlines have distinct placement conventions,
and the stored edge is a separate profile. The currently implemented LAMYNUS
section builder does not yet establish equivalent geometry from those values.
This observation rules out assuming a one-to-one mapping of the named scalar
fields; it does not establish the full Matrix solver. No reference archives or
images are copied into the product. Matrix `.mss` application and save remain
open.

The complete app `gem_pave_panel` integration binary was rerun after the CMD
Refresh and alias changes with two test threads: 42 passed, zero failed. This
covers the tested Pavé/Azure/Prong/Sphere/Springs/Refresh scenarios in the
integration suite. It does not replace a desktop comparison with Matrix or prove
the unresolved dense-preview performance and `.mss` behavior.

## Gem Guides Information: dimensions and weight

The Information panel now exposes independent X, Y, Z and Weight toggles.
Weight uses a valid stored carat value when available; otherwise it is computed
from the procedural gem volume and a known material density. Unknown density
is shown as unavailable. The displayed axes follow the local occurrence axes;
weight accounts for the absolute determinant of its affine transform. These
are LAMYNUS calculations and have not been measured against Matrix9's weight rules.

The full Gem Placement integration binary passed 146/146 after the data and
control changes. A later UI-only fix enabled Apply for view-only guides and
added a background behind the label; that build succeeded, but the full suite
was not rerun after those two visual changes. On a separate Windows build, the
left dock showed all four toggles; turning Y off removed it from the label,
Weight appeared above X/Z, and Apply kept the information visible after the
panel closed. Right dock, floating host, source save/reopen and comparison with
Matrix9 remain unverified. Public source audit and scoped diff check passed.

## Mixed Gem Guides selection

Gem Guides now restores the existing guide settings when a gem is picked after
opening the builder. For several gems with different settings, the viewport
shows each gem's own state; applying an edit changes only the toggles touched
in the session. The panel indicates that the selected gems have different
settings. A new integration case covers post-open picking and verifies that
changing Culet does not overwrite either gem's other settings. The complete
Gem Placement integration suite passed 147/147, the application compiled, and
the public source audit passed. The mixed-selection panel has not yet been
observed on desktop; guide settings still live only in the document session.

## Gem Map, Reporter and History exports

Entering `File=` now prepares an export without changing the file. Enter/Apply
writes the map or history as text, or the reporter as JSON; Cancel leaves the
file unchanged. The Map and Reporter panel button follows the same Apply path
and indicates Export when a file was specified. A changed document revision
invalidates the report, so a stale preview cannot be exported. The full Gem
Edits integration suite passed 32 tests, with one Matrix-installation-specific
test ignored. The new cases cover cancellation, actual output and changed-source
rejection for all three commands. The public source audit passed. These results
do not establish Matrix report format parity or desktop panel behavior.

## Rigid Gem Splop B-rep scaling

Rigid Splop can now scale an existing canonical B-rep when the target and
reference radii differ. OCCT transforms the authored source body, rather than
replacing it with geometry inferred from the gem record. Failure prunes
unpublished candidate representations. The OCCT-enabled fixture exercises both
Copy and move, checks the native source X bounds at twice the original width,
preview dimensions, placement link, Undo and Redo. The full Gem Placement
suite passed 148/148 before the additional ignored save regression was added;
the focused B-rep test passed again afterward. Desktop and arbitrary imported
gem preview parity have not been verified.

Attempting the additional save/reopen test failed with `Missing("BRep save
topology proof")`. The same failure occurs on a freshly created Gem Loader
B-rep before Splop, so save/reopen remains an open cross-command defect. A
separate ignored `loader_brep_can_be_saved_and_reopened` regression records
the missing requirement; it is not counted as a pass.

Gem Loader and rigid Splop B-rep creation now use the existing native topology
attestation and retain its reserved proof after commit. Focused tests verify
the save-source capture after creation, Copy/Move and Undo/Redo. With a newly
built, SHA-256-pinned worker and its OCCT DLLs, the original missing-proof
error no longer occurs; actual save still fails when the worker reports
`invalid topology descriptor mismatch`. The ignored roundtrip regression was
run and failed at that later stage. Neither file save nor reopen is claimed
to work for this case. The matching requirement must be fixed without guessing
or silently replacing face/edge identity.

With those changes, the full Loader panel suite passed 31/31 and the placement
suite passed 148 with the known save regression ignored. A separate kernel
fixture reproduces the mismatch on restoration of a generated faceted gem's
shape-set packet after a successful capture and proof rebinding; it is marked
ignored and fails when explicitly run. This localizes the remaining issue to
packet restoration, but does not identify a safe mapping fix. The no-default
application library check passed.

## Dense Pavé preview facet reuse

During each viewport draw, equal preview meshes share the computed visible
facet-edge list, use one camera projector and submit their lines together.
All facet lines are retained; this does not alter the committed source or
layout. The default-feature Pavé integration suite passed 42/42. A separate
egui frame test with a 20 mm surface verified that facet lines are emitted and
change when spacing changes. The public source audit passed. No desktop timing
or GPU presentation measurement has been made for this change, so its practical
responsiveness and visual parity remain open.

On a separately launched Windows default-feature build, a 20 × 20 mm planar
surface produced the 137-stone preview in all four views. A single surface
click plus screenshot capture took about 1.2 seconds. `Spacing=2.2` changed
the preview to 93 stones, with Enter plus capture taking about 1.1 seconds.
These are observations including automation overhead, not benchmark results.
Applying the 93 stones temporarily caused Windows to label the window Not
Responding; the commit subsequently completed and the stones appeared in the
document. Apply remains a responsiveness issue. The test used a separate
unsaved document and did not measure Undo or visual parity with Matrix.

The wire sampler now represents a continuous non-periodic, non-reversed
degree-one NURBS by its domain endpoints and interior knots; each resulting
span is a straight segment, including for rational weights. Reversed, periodic,
seamed and discontinuous parameterizations retain the conservative sampler.
An independent geometry test checks all kink positions and 101 points on a
rational degree-one curve, plus the reversed fallback. In a default-feature
93-stone fixture, instrumented scene wire preparation fell from about 15.6 s
to 1.9 s in separate runs on the same machine; these are diagnostic observations,
not controlled benchmarks. The complete Pavé suite passed 43/43, the scene
NURBS corner suite passed 2/2, and the public source audit passed. On a new
Windows build, the same 93-stone Apply returned to Command and showed the
stones by the next observation, 10.4 s after Enter; the exact completion time
was between captures. One run does not prove that all dense commits stay
responsive, and the Matrix comparison and Undo remain open.

## Splop source preview and topology diagnosis

The rigid B-rep Splop preview now projects the source scene edges with the
same placement and radius scale used for the committed result. It falls back
to the existing generated preview if source display edges are unavailable.
This change compiled with the default OCCT feature, but direct visual and
imported-source viewport acceptance remain open.

For the generated round gem in the kernel restore fixture, a diagnostic
comparison found 121 face descriptors (25 equal), 272 edge descriptors (171
equal), and 153 vertex descriptors (all equal) across the native shape-set
roundtrip. Small differences in geometric axis components around 2e-16 were
observed in the native serialized shapes. Eight repeated identity-transform
roundtrips did not stabilize the descriptors. No approximate matching or
index-based reassignment has been enabled; the save/reopen regression remains
failing and ignored. These observations describe that fixture only.

An attempted app library unit-test build was blocked by 315 compilation
errors in the existing library test modules, including BRep versus CanonicalBrep
type mismatches. Integration tests use separate targets and are reported
separately.

The requested command batch was rerun as default-feature application
integration targets after the Splop changes: Gem Placement 148 passed and one
known archive regression ignored; Pavé 43 passed; Gem Edits 32 passed and
one installation-specific inspection ignored; Loader 31 passed. These suites
exercise existing scenarios, not every manual option or Matrix UI acceptance.
A subsequently added focused egui frame test passed: it compares the 514
projected source mesh edges with the scaled Splop preview, allowing for dock
translation between test contexts. This does not establish desktop appearance
or correctness for every imported gem. Public source audit reported no errors.

## Matrix style inspection recheck

The installation-dependent Gem Edits inspection was run explicitly and passed
for the selected Bezel, Head and Prong factory files without changing the
document. The exchange Matrix style integration target also passed all eight
tests including its installation-dependent scan: files under the installed
Defaults/Styles directory were decoded and written back byte-for-byte, and
stored Bezel values and NURBS curves were exercised. This confirms archive
inspection and codec roundtrips only. It does not prove that Matrix accepts
edited files or that LAMYNUS can apply or save a Matrix setting style.

The Matrix style inspector previously rounded nonzero subnormal doubles to
`0.0000`. It now displays them in scientific notation with a `subnormal`
label, while preserving true zero and retaining the archive unchanged. This
does not interpret the value or use it as a construction parameter. The Gem
Edits suite passed all 33 tests with the installed-file test included; the
actual Four Prongs 01 style was checked for this display, and the synthetic
fixture checks zero, subnormal, and NaN. The no-default application library
check and public source audit passed. The panel has not been checked on
desktop after this display change.

## Gem topology packet and source diagnostics

The explicitly run ignored regression now checks Oval Diamond, Round Simple,
and Round Cabochon in addition to the existing Round Diamond case. Each of
the three additional examples failed during shape-set restore with the same
`topology descriptor mismatch`; this is evidence for those fixtures only.

A second explicitly run, ignored diagnostic captured descriptors from the
same unchanged source in a parent process and three fresh child processes
per fixture. Round Diamond, Oval Diamond, Round Simple and Round Cabochon all
produced equal ordered descriptor/incidence digests, with no duplicate
descriptors in each fixture. This supports further investigation of storing
*untrusted mapping hints* derived from the canonical source and validating
them afresh against the current native read. It does not attest descriptors
across kernel builds, platforms, arbitrary B-reps or files; the in-process
attestation must not be serialized or trusted as such. Any new file format
would need bounded parsing, unique matching, complete oriented incidence
validation, source binding, rejection of altered hints and backward
compatibility before publication. No production restore behavior changed.

The app and kernel library test targets currently also fail to compile due to
pre-existing BRep/CanonicalBrep test migration errors (the kernel target showed
10 errors); the independent kernel integration test target compiled and ran
the diagnostics described above.

A separate cross-process experiment serialized source-derived topology mapping
hints for Round and Oval Diamond, then freshly parsed the same B-rep in a
child and matched the hints against the child's native capture. Both fixtures
recovered the saved topology IDs. Altered source digest, face descriptor,
duplicate face descriptor, invalid orientation, and changed valid incidence
orientation were rejected. The test uses JSON and unbounded fixture parsing;
it is not a file format or an authorization boundary. It does not prove
backward compatibility, safety against every altered ID association, resource
limits, cross-version stability or integration with the isolated worker.
Existing ShapeSet restore and actual archive save/reopen still fail.

A bounded binary codec for untrusted source-mapping hints and a private
native-capture rebinding operation are now implemented. The parser checks
version, length, node and memory limits and incidence bounds; it does not
accept a stored process/kernel attestation. Rebinding compares all descriptors
and oriented incidences against a fresh native capture before carrying IDs.
Core integration passed the roundtrip, corruption, truncation, budget and
cancellation checks; a kernel integration test passed four gemstone fixtures
and rejected modified descriptor bytes. The earlier cross-process experiment
passed separately. These pieces are not connected to archive save or the
isolated restore worker; the ShapeSet save/reopen defect remains open. The
public source audit passed. This does not authenticate a user-supplied file
or establish behavior across OCCT versions.

## Source-hint archive worker integration

New saves capture untrusted topology mapping hints together with the verified
canonical source and topology. The isolated worker decodes these hints with
budgets, freshly reads the source and verifies descriptors and oriented
incidences before attaching IDs. Old ShapeSet packet decoding is retained.
A SHA-256-pinned, locally rebuilt worker passed actual save/reopen for Round
Diamond, Oval Diamond, Round Simple and Round Cabochon; each preserved source,
topology and gem spec. A separate rigid Splop test passed Undo/Redo, saving
and reopening two B-reps, retaining source, topology and placement link.

Two isolated host checks passed, including an old ShapeSet box and rejection
of a changed or truncated hint; the first run overflowed the Rust test-thread
stack, and the successful repeat used `RUST_MIN_STACK=16777216`. This does not
fix old Gem ShapeSet packets, which still fail the earlier descriptor matching
regression. New hint packets require an updated worker; they have not been
tested with older LAMYNUS releases, other OCCT builds or arbitrary imported B-reps.
The existing archive checks and hints are integrity checks, not file
authentication. No installed user application was updated by these tests.

After the source-hint integration, the broader default-feature app checks
with `test-fixtures`, the pinned worker and `RUST_MIN_STACK=16777216` passed:
BRep restore host 7 passed / 1 offscreen-GPU case ignored; Gem Placement
149 passed / 2 pinned-worker roundtrip cases ignored in the general run;
Gem Loader panel 31 passed. Both pinned-worker cases were run separately and
passed as described above. The no-default application library check and public
source audit passed. These integration results do not establish viewport GPU
presentation, installed-app behavior or compatibility across OCCT builds.

A pinned-worker integration case also reopened an Oval Loader B-rep, checked
its scene occurrence, moved it, performed Undo/Redo, saved it a second time
and reopened it again. Source, topology IDs, placement and scene occurrence
were retained. This checks scene publication rather than GPU pixels or CAD
picking; old Gem ShapeSet archives remain outside that successful path.

The Bezel form Styles control maps to a late-bound `_Style` command branch;
the derived mapping is stored in the private Matrix reference area. The bounded native
read does not expose the style-to-geometry solver and does not justify
claiming `.mss` application parity.

A pinned-worker Gem on Surface fixture placed a stone on an identified flat
B-rep face, saved and reopened the file, moved the source, refreshed the
linked placement, undid/redid, saved and reopened again. The face ID, UV,
link and resulting placement remained consistent. This is a flat box face
and does not establish the same behavior for curved or trimmed faces or
physical viewport picking.


## Gem Placement integration rerun (2026-11-28)

With the current code, OCCT, pinned workers and `RUST_MIN_STACK=16777216`,
`gem_placement` passed 150/150 ordinary tests. Four separately ignored
pinned-worker tests also passed: Loader save/reopen, re-edit/resave, scaled
Splop B-rep roundtrip, and flat B-rep Surface link refresh after reopen.
The ordinary run includes the non-rigid Splop plane Refresh/Flow/conflict
fixture and the curved trimmed Surface ray fixture. These tests do not establish
non-rigid seam/degenerate-edge behavior, every curved source, desktop GPU
interaction, Matrix parity or completion of the other Gem command families.
# Gem Flow dock panel — 2026-11-28

Gem Flow now opens a shared dock panel after a valid preselection. It shows the
selected curve or surface target, preview count and conflict messages, with
Apply and Cancel routed through the existing session. A headless egui test
uses a generated linked gem and target curve to verify the panel is mounted,
drawn and retains the expected target and preview. Selection after opening,
direct pointer operation, floating and both docks, and full Matrix UI parity
remain unverified; the current session requires preselection.

## Gem Report single gem with accessories (2026-11-29)

Member source follow-up: History distinguishes the stored link state from a
source-type and geometry-revision check in the member's own definition or the
document. Duplicate identities are reported as ambiguous; a missing source is
scoped to those two locations. A fixture verifies matching, changed and absent
source cases. This does not check parent definitions, transforms, trim or full
link validity. App Gem Edits passed 60 tests with three local fixtures ignored
(`L:/lamynus-gems-desktop-20261128/gem-history-source-check-20261129.log`).

Member History follow-up: the leaf member's stored placement link is reported
with its stored state, source ID and revision, explicitly without validating
the source. Bezel, Head, Scallop and Prong features in the same definition are
grouped only when their anchor matches that member's gem ID. A two-gem fixture
checks that one stored link and one Bezel appear once, and that the report
warns that settings outside the definition are not checked. The app Gem Edits
suite passed 60 tests, three local fixtures ignored
(`L:/lamynus-gems-desktop-20261128/gem-history-member-suite-20261129.log`). This
does not resolve links or settings in parent/other definitions or establish
live link validity and desktop presentation.

History follow-up: each stone in a multi-gem instance now has its own report
line with the root, definition-gem ID, member path and scaled dimensions. It
explicitly states that member links/settings are unresolved rather than
attributing an instance-level link to every stone. Single-gem occurrences
retain separately labelled root link/setting information. The multi-gem
fixture verifies two paths, both sizes and this limitation; the default app
Gem Edits suite passed 59 tests with three local fixtures ignored
(`L:/lamynus-gems-desktop-20261128/gem-history-block-20261129.log`). Definition
member links/settings and desktop presentation remain open.

Latest update: Gem Map now enumerates each gem occurrence, retaining the root
object ID and a member-ID path for distinct stones in nested definitions.
Fixtures check two unique paths in both direct and nested blocks, source
selection and scaled dimensions. Gem Edits passed 59 app tests with three
local fixtures ignored, and 15 core tests passed. History still rejects
multi-gem blocks; desktop overlays and path persistence across definition edits
remain unverified (`L:/lamynus-gems-desktop-20261128/gem-map-multi-20261129.log`).

Further update: Gem Report now enumerates multiple recorded stones per block,
including shared and nested definitions. The fixture checks four stones at
four scaled dimensions and a selected-block report containing two. Map and
History still reject a multi-gem occurrence pending individual member identity.
Default-feature Gem Edits passed 59 tests with three local fixtures ignored
(`L:/lamynus-gems-desktop-20261128/gem-multi-report-suite-20261129.log`).

Gem Map and Report accept an instance definition with exactly one gem-recorded
member alongside non-gem members. They use the gem member's transform and the
occurrence identity; a definition containing multiple gem-recorded members is
still rejected rather than silently counted as one stone. The integration
fixture checks the position, count, unchanged document and ambiguous case.
Default-feature Gem Edits passed 57 tests with three installation-dependent
tests ignored (`L:/lamynus-gems-desktop-20261128/gem-reports-block-suite-20261129.log`).
Nested definitions, multiple gems per occurrence, desktop and Matrix parity
remain open.

## Guide source instances (2026-11-29)

Guides and Profile now resolve the member placement when a root instance has
gem metadata and its definition has one unambiguous mesh or B-rep body. When
both root and member carry a gem record, their specifications must agree. A
definition with multiple recorded members or multiple possible unrecorded bodies
is rejected instead of silently choosing the first gem. A later update resolves
one recorded gem through nested definitions using the bounded Gem Report traversal,
and verifies that all records on the selected member path agree on its specification.
The preview checks the source definition revision as well as the root stamp.
A controller fixture checks the composed placement, committed overlay and
refusal of ambiguous and conflicting records. The complete default-feature
Gem Placement integration target passed 203 tests, with six ignored; the
focused Guides subset passed five. Logs:
`L:/lamynus-gems-desktop-20261128/gem-placement-guide-instance-suite-20261129.log`
and `L:/lamynus-gems-desktop-20261128/gem-guides-instance-final-20261129.log`.
Nested-Guides tests cover preselection, selecting after opening, committed overlay,
and refusal of two stones; Profile checks the transformed curve, commit and Undo.
Log: `L:/lamynus-gems-desktop-20261128/gem-guides-nested-profile-20261129.log`.
After that update the full default-feature Gem Placement target passed 204
tests with six ignored; Gem Edits passed 61 with three ignored. Log:
`L:/lamynus-gems-desktop-20261128/gem-guides-nested-regression-20261129.log`.
The revision guard has not yet been exercised by an actual definition edit;
individual member selection in multi-gem definitions and desktop acceptance
remain open. The separate placement helper is also used by Splop; this update
does not extend Splop's nested-instance support.

Follow-up: a gem record stored only on the outer instance may now resolve a
single unrecorded mesh or B-rep body through nested definitions. Traversal is
bounded by node and depth limits, checks cycles and any intervening gem records,
and rejects two possible bodies. A fixture checks the composed three-level
placement, persistent guide overlay, Profile commit and Undo, and ambiguity
refusal (`L:/lamynus-gems-desktop-20261128/gem-guides-root-nested-profile-20261129.log`).
The default Gem Placement and Gem Edits regression targets passed 205 and 61
tests, with six and three ignored respectively, before the final Profile test
assertions (`L:/lamynus-gems-desktop-20261128/gem-guides-root-nested-regression-20261129.log`).
This is not verification of nested-source desktop picking or Matrix parity.

## Gem on Surface reference occurrence (2026-11-29)

The Gems reference ring now resolves the unique gem occurrence inside a block,
including its nested member transforms, instead of drawing at the root block's
origin. `Gems=On` and the reference picker validate the source; ambiguous
multi-gem blocks are refused and previously selected references whose contents
become ambiguous are suppressed. A controller fixture checks nested placement,
an altered member placement, and the ambiguous case. The five `gem_on_surface`
integration tests passed with OCCT, including the curved trimmed-face case:
`L:/lamynus-gems-desktop-20261128/surface-nested-reference-verified-20261129.log`.
The changed-member fixture constructs a second controller from an edited
document; it does not exercise a live definition edit or desktop picking.
Follow-up: the existing LAMYNUS interpretation of Spacing as an increment to the
guide diameter now offsets the transformed reference outline in its world
plane, rather than scaling the increment with the block. A fixture checks
uniform scale, shear and reflection: a 1 mm increment moves every sampled point
0.5 mm outward, perpendicular to the transformed tangent. An egui viewport
fixture checks a 4 mm scaled reference ring grows to 5 mm. Both passed:
`L:/lamynus-gems-desktop-20261128/surface-spacing-viewport-20261129.log`.
The ring remains a 24-segment circular-source approximation; the manual's
spacing behavior and Matrix geometry have not been independently compared.


## Gem Reporter depth grouping

Gem Reporter now groups by length, width and total depth in addition to shape, cut and material, and displays all three dimensions. Previously a 4 x 4 x 2 mm stone and a 4 x 4 x 3 mm stone were combined into one row, making the recorded depth indistinguishable even though each stone contributed separately to mass. A failing-before core fixture and an app fixture verify distinct rows, the displayed text, JSON export and a read-only document. The default-feature app Gem Edits target passed 72 tests with three ignored; the core target passed 16. The grouped report still uses the procedural GemSpec model for weight and does not establish actual mass of modified geometry, non-uniform instance transforms, desktop appearance or Matrix equivalence.

## Gem Reporter mesh volume follow-up

Pending final batch: a report now reuses a measured mesh volume for repeated
occurrences of the same immutable document mesh. Different mesh sources are
still measured independently, even if their gem records have equal dimensions;
each occurrence receives its own transform determinant. A regression fixture
for shared and distinct sources was added but has not been run. No desktop
timing or GPU performance claim is made.

Gem Reporter now measures a selected closed mesh body's volume and applies the uniform occurrence scale rather than rebuilding its volume solely from GemSpec. A fixture doubles the mesh depth without changing its record and verifies the reported mass doubles. Fourteen report-related app tests passed, including shared and nested instances; this is a targeted run, not the final full acceptance. The report identifies dimensions as record-derived and B-rep/non-mesh volume as a procedural estimate. Nonuniform instance transforms remain unsupported; closure/orientation and actual B-rep volume still require broader validation.

Reporter winding follow-up: mesh volume now requires each shared edge to be
traversed in opposite directions by its two faces. The edge count and winding
are checked in one traversal; a consistently reversed shell is accepted. A
targeted app fixture passed for a globally reversed gem and rejects a single
reversed face without modifying the document. This is not a proof against
self-intersection, inconsistent nested-shell orientation or other invalid solids;
actual B-rep volume and desktop reporting remain open.

Reporter B-rep follow-up: with OCCT enabled, canonical closed B-rep occurrences
now use the same source-volume measurement service as Metal Weights and their
composed occurrence placement. The density calculation uses that source volume;
dimensions still come from the gem record. A targeted fixture passed for one
Gem Loader B-rep and compared the reported grams with a direct canonical
measurement. This does not establish desktop responsiveness, nested/modified
B-rep coverage, archive/reopen, nonuniform instance reporting, or Matrix
parity. Non-mesh/non-B-rep bodies retain the labelled procedural estimate.

Within a single report, canonical B-rep measurements are now reused by source
identity and occurrence scale is applied separately. Source validation scratch
uses an external kernel reservation that includes the current scene holdings;
native OCCT allocations are not fully accounted by this mechanism. The single
Loader B-rep fixture passed again with that reservation. Shared-source cache
behavior, large reports, cancellation and desktop responsiveness have not yet
been measured.

Reporter depth-scale follow-up: orthogonal occurrences with equal X/Y girdle
scales and an independent Z scale now preserve the recorded shape, scale the
reported dimensions by the corresponding local axes and multiply measured
source volume by the affine determinant. A targeted shared-mesh fixture passed
for scales 2 × 2 × 3, including 12-times mass and unchanged document. Unequal
X/Y scales, shear, depth-scaled sources without a measured volume, B-rep
depth-scale fixtures and desktop behavior remain open. This supersedes the
earlier blanket statement that all nonuniform instance transforms are rejected.

## Custom gem shape matching and styles

An explicit shape choice now replaces a previous custom outline instead of
leaving that outline to override the selected shape. Match Attributes copies
the custom outline when shape is included; a shape-only match scales it to the
target dimensions. Save/Load Style retains the outline in the user `.lamstyle`
record. Two focused app fixtures passed shape replacement, Match, style
roundtrip and Undo; the 17-test core Gem Edits suite passed, including the
shape-only case. Existing styles without an outline still load as standard
shapes. Desktop and Matrix9 comparison remain unverified.

## Gem Positioner duplicate

Duplicate now starts at the original placement as described in the manual,
then applies the session's Move, Rotate and Scale to the new occurrence. The
original source geometry is retained in a shared definition, each occurrence
has its own gem identity, and duplicating an existing instance reuses that
definition. Only the gem record is copied to the shared member; the original
occurrence keeps its own placement and history extensions. The five Positioner
tests passed, including Loader B-rep source preservation, mesh preview scale,
transform, repeat duplication and Undo. Save/reopen, desktop control handles,
repeated plus actions in one session and Matrix comparison remain open.

Positioner instance follow-up: Scale on an existing instance now changes only
that occurrence's transform and preserves the shared source; duplicate also
retains the source occurrence's display attributes. The five focused tests
passed, including scaling a previously duplicated instance, leaving its source
unchanged, Undo and retaining a custom color through repeat duplication.
Record dimensions for scaled instances remain local to the definition; users
of those dimensions must account for the occurrence transform. Desktop and
archive/reopen behavior are not established by this run.

Positioner source-preview follow-up: move-only, duplicate and instance
previews now draw the source occurrence's scene buffers with the requested
transform, rather than reconstructing a different body from its gem record.
If those scene buffers are unavailable, no substituted procedural body is
drawn. `cargo check -p lamynus-app -j 2` passed and the five Positioner integration
tests passed before the final fallback adjustment. An egui regression fixture
was added but could not run: the app's `--lib` test target currently has 315
compile errors in other B-rep tests, including outdated `CanonicalBrep` API
uses. Visual output and the new fixture remain unverified; scaling a direct
non-instance body still uses its existing procedural regeneration path.

The Positioner preview fixture was moved to the separate `gem_panel`
integration target using a test-only UI hook. It passed: an intentionally
modified tetrahedral source renders its 12 source triangle-edge segments,
including a vertex at the expected moved and scaled screen location. This
checks headless egui drawing for one mesh; it does not cover B-rep display,
GPU, desktop interaction or direct-body procedural scaling. The separate
`--lib` target's existing B-rep compile errors remain unresolved.

Positioner direct-body scale follow-up: a direct mesh is uniformly scaled
from its existing vertices; an OCCT B-rep is transformed from its existing
source and admitted with topology/save evidence. The gem record's dimensions,
girdle and stored carat value are scaled consistently, and the viewport uses
the source occurrence for this case as well. Seven Positioner integration
fixtures passed with `test-fixtures`, including a modified tetrahedral mesh,
record/weight preservation, headless source preview, Undo and the existing
Loader B-rep scale path. The B-rep fixture does not measure exact geometry or
test archive/reopen; desktop and Matrix parity remain open. This supersedes
the earlier note that direct-body scaling regenerates the procedural gem.

Positioner group follow-up: selecting multiple gems now stages a common Move,
Rotate and Scale about the average of their occurrence origins, previews each
source in the viewport, and commits all changes in one transaction. Duplicate
stages one shared-definition occurrence per selected gem with a distinct gem
identity; the source occurrences remain in place. The session checks source
stamps and document revision before preview/commit. Eight Positioner tests
passed, including group transform, group duplicate and one-step Undo; a
separate headless egui fixture passed for both transformed source meshes and
one independently projected vertex. The choice of group pivot is an LAMYNUS
interpretation: nested instances with an offset gem member, desktop handles,
save/reopen and Matrix parity remain unverified. A scaled group's record
dimensions remain local and must be interpreted with its occurrence transform.

Positioner viewport controls: the viewport now offers three move handles,
rotation rings and a scale handle, all driving the same session as the panel
and CMD. Holding Shift snaps the change from the drag start to 0.1 mm for
movement or 5 degrees for rotation. A headless egui pointer fixture passed a
two-gem group move, scale, Shift rotation, grouped commit and Undo. The handles
currently use world axes rather than the manual's gem-relative axes; screen
projection can hide an edge-on axis. The last change after the fixture only
relabels hover text. Physical desktop interaction, repeated plus controls,
relative axes and Matrix appearance remain open.

Positioner local-axis follow-up: viewport movement follows the current local
orientation; rotation is composed in the initial frame of the first selected
occurrence. The numeric Move fields remain world coordinates and are labelled
accordingly. Group rotation uses that first occurrence's frame. A fixture
passed dragging local X on a gem pre-rotated 90°, then rotating again and
dragging its updated local X, applying a local rotation and Undo. All 11
Positioner integration tests passed; the only later edit labels the numeric
controls. Normalizing a sheared or reflected occurrence, physical viewport
interaction and exact Matrix group-frame behavior remain unverified. This
supersedes the preceding world-axis limitation for these controls.

Positioner plus control: `+` in the viewport and panel, or `+`/`Add` in CMD,
freezes the current configuration and continues with a new active copy. It
can be used repeatedly for one gem or a selected group. Frozen and active
occurrences use the same source geometry in preview; Apply creates shared
definitions and distinct occurrence identities in one transaction. Twelve
Positioner integration tests passed, including two successive group copies,
the viewport plus control, both frozen and active preview positions, Undo and
Redo. The pre-existing `Duplicate=Yes` mode remains available before using
plus. Physical desktop dragging, archive/reopen and Matrix parity remain open.

Positioner copy-preview budgeting: source-to-occurrence transforms are
collected once per draw instead of searching the whole scene for every copy.
The detailed preview count is based on source complexity, and later frozen
copies are represented by points with a visible explanation. The active copy
and the staged data are retained. Thirteen Positioner integration tests passed,
including a 200-copy headless egui fixture that checks the detailed-line bound,
point fallback and retained staged count. This fixture did not benchmark CPU
or GPU, apply 200 copies, or test very large source groups on the desktop.

Positioner nested occurrence follow-up: the unique gemstone and its composed
member transform now determine each center; the first gemstone's frame also
determines the local axes. Scaling/rotation of an instance uses that center,
including for Duplicate and plus. Fourteen Positioner tests passed; a
separate headless fixture passed a two-level nested mesh with an offset and
rotated member, checking its center, transformed axis, duplicate and Undo. An
egui check also matched a preview vertex to the committed geometry. Ambiguous
multi-gem definitions are refused; nested B-reps, desktop and Matrix behavior
remain open. This supersedes the earlier use of outer occurrence origins.

## Pavé Prong body and preview

Pavé Prong and Azure now resolve a unique gem inside nested definitions and
use its composed placement and uniformly scaled size in world coordinates.
Nonuniform scale and shear are refused for these cutters; definition revisions
are checked before recomputation and Apply. The focused `gem_pave_panel prong`
run passed three tests, including nested uniformly scaled sources, Azure size,
Prong commit and Undo, and rejection of nonuniform scale. This does not establish
Matrix parity or cover every transformed source on the desktop.

Pavé Prong can now open without a selection, prompt for a surface and gems,
and change those sources from its panel. For a selected surface, each site's
base is placed from a ray intersection with that source and extended by Drop;
the same mesh is used for preview and Apply. Four focused `gem_pave_panel prong`
tests passed, including a planar surface 0.5 mm below the girdle, a 0.3 mm drop,
the complete source-selection sequence and Undo. Curved or trimmed surfaces,
desktop input, the placement of contact sites and Matrix parity remain open.

For two unequal round gems, the shared-prong site now bisects the gap between
their facing girdle radii instead of their centers. Two focused core Prong tests
passed, including reversed selection order and coincident-center rejection.
The contact graph still approximates non-round outlines and three-gem center
sites; those cases and Matrix parity are not established by this check.

Prong shared and outer sites now use ray intersections with the LAMYNUS girdle
outline in the gem's local frame for non-round shapes. Three focused core Prong
tests passed, including an oval rotated 90 degrees beside a round stone. Round
stones retain their circular radius. This uses a polygonal outline and a 3D
center-distance approximation; three-stone sites, varying surface normals,
custom concave profiles, viewport behavior and Matrix parity remain open.

For three round stones, the center-prong site now uses an equal-clearance
solution within the triangle of centers; degenerate or unsuitable triples do
not receive a fabricated center. Its diameter is bounded by Center Min/Max
before Scale. Five focused core Prong tests passed, including unequal round
stones, reversed order and the maximum for larger stones. Non-round triples
still use the earlier center approximation; curved-surface placement, desktop
behavior and Matrix parity remain unverified.

The unshared-prong sector check now compares the candidate body radius with
the neighbouring gem's facing girdle boundary, instead of suppressing sectors
based only on the neighbour's projected center. Six focused core Prong tests
passed, including two adjacent round stones where ten outer sectors remain
clear. The six-sector sampling, non-round and curved-surface contacts remain
approximations and have not been compared with Matrix on desktop. A fallback
that forced an outer prong into a blocked sector has been removed.
The clearance check now also considers stones outside the shared-contact
graph, because a stone can be too far away for a shared prong yet still
intersect an outer prong. Seven focused core Prong tests passed, including that
case; the preceding approximation and desktop limitations still apply.

Shared and center prongs now use the normalized mean of their participating
gem axes instead of only the first gem's axis, with incompatible opposing axes
refused. Eight focused core Prong tests passed, including a 30-degree pair,
reversed selection order and opposing axes. Averaging remains an approximation;
it does not establish the native Matrix orientation or exact surface normal.

The Azure and Prong panels now present illustrated parameter tiles and show
the selected parameter's numeric slider, with a highlighted selection retained
by the UI context across dock positions. Azure's bottom-surface picker also has
an illustration. `cargo check -p lamynus-app -j 2` passed before the final slider
range correction; this is compilation evidence only. Pointer/keyboard use,
narrow-dock appearance, floating-panel appearance and desktop DPI remain open.

The visual manual page separates Azure controls from the preceding Pavé
Builder column. Azure's panel now shows Depth, Size, Through Hole, Seat Angle
and Hexagonal; the separate Angle, Minimum Spacing and Scale macro parameters
are retained for compatibility. The native property initialization suggests
Size and Through Hole are percentage-based, whereas the current LAMYNUS fields
are millimetres. Their mapping, defaults and downstream geometry still require
correction and verification; the UI grouping change alone does not establish
Matrix parameter behavior. The last UI grouping edit was not recompiled.

Follow-up: the installed Matrix slider configuration confirms Depth in mm,
Size and Through Hole in percent, and Seat Angle in degrees; the native
initializer supplies 0.5, 50, 75 and 45. LAMYNUS now exposes those units, ranges and
defaults. Size changes the bottom section, Through Hole the middle section,
Depth the middle-section height and Seat Angle the seat section. Two focused
core Azure tests and four app Azure tests passed. The percentage is currently
interpreted relative to the LAMYNUS girdle radius and the seat geometry is an LAMYNUS
approximation: the native solver's exact reference and formula are not proven.
Zero depth or zero-size sections are currently refused by the mesh builder even
though the Matrix sliders include zero. This supersedes the unit limitation
in the preceding paragraph, not the outstanding Matrix comparison.

Azure Size 0% now collapses the bottom ring to one shared apex instead of
rejecting it or creating a degenerate ring. Three focused core Azure tests
passed, including closed oriented meshes for round and hexagonal profiles; four
app Azure tests passed, including the apex projected onto a tilted bottom and
Apply/Undo. Through Hole 0% and Depth 0 remain unsupported; the exact Matrix
zero-boundary behavior, curved-bottom approximation and desktop remain open.

Depth 0 follow-up: the sampled Azure builder now supports a planar shrinking
seat-to-through annulus and merges coincident rings before triangulation. A core
integration fixture passed round and hexagonal profiles at 75% and 100% through
size, including oriented closed-body inspection. The app fixture passed the
hexagonal Depth 0 preview, matching commit and Undo. This is LAMYNUS's sampled
interpretation, not proof of Matrix's zero-depth geometry; Through Hole 0%,
curved bottoms and desktop comparison remain open. The core library unit-test
target did not compile because of 107 unrelated existing B-rep type errors;
the separate integration target compiled and passed.

Pavé Azure's Angle parameter now rotates all four generated profiles around
the placed gem's local axis. Two focused core Azure tests passed, including a
hexagonal profile on a rotated and translated gem. Azure can now select a top
surface, bottom surface and gems in sequence. With a bottom surface selected,
the bottom profile vertices are projected along the gem axis onto that source
surface and checked against its trim; surface and gem source revisions are
checked before Apply. Four generated profiles are now joined into a closed
triangulated mesh for each cutter. The same mesh supplies the viewport preview
and the committed entity; intersections or reversal of consecutive sections
are rejected. The focused `gem_pave_panel azure` run passed three tests,
including a closed consistently oriented mesh, equality of preview and commit,
sequential selection, a translated planar bottom surface, Apply and Undo. A
curved bottom is approximated by triangles, not an exact B-rep. Curved and
trimmed source surfaces, Boolean cutting, desktop interaction and Matrix parity
still require acceptance.

Azure also projects its top profile to the selected top surface along the gem
axis. Both top and bottom profile UV rings are checked against trim boundaries
and holes; periodic seam crossings are refused rather than guessed, and a trim
whose underlying surface differs from the selected source is refused. Four
focused Azure tests passed, including translated top and bottom planes and a
trim hole fully enclosed by the bottom ring. The checks use polygonal UV
profiles and do not establish continuous curved-boundary accuracy, curved
surface equivalence, performance, desktop behavior or Matrix parity.

Azure and Prong ray intersections now use a direct affine-plane calculation
for degree-one, equal-weight parallelogram surface patches, retaining source UV
and trim checks; non-affine surfaces still use the native intersection path.
The surface frame is prepared once per preview recomputation. Four focused
Azure tests passed, including a transformed tilted bottom plane and a trim hole;
the focused Prong source-selection and Drop test passed. This reduces native
intersection calls on those planes, but no timing benchmark, GPU claim, curved
surface acceptance or desktop result is implied.

For curve-based gem rows, the shared curve-length service now evaluates line
and orthonormal circle arc lengths analytically and inverts those lengths
directly, avoiding repeated numerical integration and bisection. The 30-test
`lamynus-core --test curve_ops` suite passed, including nontrivial line and circle
parameter domains. Other curve types retain their existing solver; no desktop
benchmark or Matrix equivalence is implied.

Polycurve length inversion now finds the containing segment in traversal order
and solves within that segment, including reversed polycurves, instead of
bisecting the complete composite curve repeatedly. The 31-test `curve_ops`
suite passed, including differently sized line segments in both directions.
Mixed nonlinear segments, desktop timing and Matrix comparison remain open.

Gem on Surface preview now uses each placed station's recorded material color
and the current material for the hover station. A focused headless egui fixture
passed with Ruby and Emerald placed plus a Sapphire hover; it checks the
generated line colors, not desktop appearance, shaded rendering or Matrix color
parity. This supersedes the previous single-wire-color limitation.

The same surface preview fixture now alternates Round, Oval and Round while
changing materials, confirming that each click retains its own shape and color
and that the hover uses the current shape. The painter caches up to 16 distinct
gem meshes within a frame, avoiding repeated construction for recurring specs.
The focused headless fixture passed; no desktop benchmark or full acceptance is
implied.

The Pavé Prong command now constructs closed, revolved LAMYNUS mesh bodies at its
existing contact sites instead of committing circular markers. The preview
draws those same bodies; Apply inserts them together and Undo removes them in
one step. Height, Drop, Taper and Fillet affect the generated section. A
bounded cumulative memory/output check protects the staged bodies, and the
contact graph stops at its prong limit while generating sites. Two focused
fixtures passed closed-solid checks, measured height and radii, preview/commit
mesh equality, one egui preview vertex and Undo. The contact layout and rounded
mesh are LAMYNUS approximations; original Matrix geometry, linked/edited gem
sources, solids in native B-rep form and desktop remain open.
