# Gem Count on Curve: explicit count

The Matrix manual (Book 2, PDF pages 187–191) describes a requested count,
starting position as a percentage, direction and a spacing measured between
gems. The previous LAMYNUS command only computed the maximum number of equal
stones that fit. It now also accepts `Count=`, `Position=`, `Direction=` and
`Spacing=`; explicit count uses the existing chord/outline clearance placement
service. The curve may be selected before or after opening the command, and a
preselected gem supplies its shape and dimensions. `Size=` scales that shape.
An existing auto-fit behavior remains available as `Count=Auto` / Auto fit;
the new graphical panel exposes the current implemented parameters and shares
the existing dock infrastructure.

With `CARGO_TARGET_DIR=L:/lamynus-target` and `-j 2`, the no-default-features app
`gem_placement` and `dock_layout_persistence` tests passed 33 and 9 cases.
The new application test measured three 6 mm round gems with a 2 mm gap on a
straight 100 mm line: centers at 20, 28, 36 mm, and after reversing at 80,
72, 64 mm. It checked an overfull count is refused without changing preview,
commit/Undo, picking the source after opening, and resizing a selected oval.
This test does not certify curved-path boundary clearances or Matrix9 parity.

Count on Curve remains incomplete relative to the manual: the three Matrix
spacing methods, culet orientation options, shape
browser, viewport handles, copy/reset and session-memory behavior are not
implemented or have not been verified here. Auto fit is an LAMYNUS compatibility
path, not an assertion about Matrix9's default. UI appearance and pointer
interaction in a native desktop window remain untested.

Explicit-count mode now provides `TaperGems=` and `EndSize=` in the panel and
command line. The end spec initially equals the start spec until adjusted;
this is an LAMYNUS choice, not a measured Matrix default. It uses the existing taper
and per-stone placement services. A line fixture with diameters 6, 4 and 2 mm
and a 1 mm gap measured preview centers at 0, 6 and 10 mm; commit retained the
three sizes and Undo removed the row. `gem_placement` and
`dock_layout_persistence` passed 34 and 9 tests respectively after this change.
Native viewport handles still need separate verification.

`TaperSpacing` now uses the existing Gem on Curve rule: each clearance is the
entered gap multiplied by the two neighboring projected half-widths' sum,
divided by the mean of start and end full widths. This follows the manual's
larger-stone/larger-gap description but has not been numerically verified as
Matrix9's formula. For 6/4/2 mm round stones and a 1 mm input, the straight
line test measured successive center distances 6.25 and 3.75 mm. A closed
circle test measured the same chord distances in both directions, with the
forward row crossing the seam; it does not prove general outline-to-outline clearance on arbitrary
3D paths. The full `lamynus-core` and no-default-features `lamynus-app` gem placement
suites passed 25 and 35 tests respectively.

`TaperZOffset` and `EndZOffset` now interpolate axial offsets between the first
and last stone. Each per-station Z offset is used while searching for the next
center, then stored in the committed placement link. A straight-line fixture
with three 6 mm round stones, 1 mm input spacing and Z offsets 0/3/6 mm checks
preview and committed coordinates plus Undo. It measures center distances;
it does not establish actual surface-to-surface clearance for vertically
separated gems or verify Matrix9's formula. The core and no-default-features
app gem-placement suites passed 25 and 36 tests after this addition.

Explicit-count mode now supports Y offset and an independently specified end
Y offset in the curve's unspun local lateral direction. The row search uses the
offset center positions. Each resulting curve link stores its own offset;
zero-offset older link JSON remains readable and unchanged. A straight-line
fixture checks 0/2/4 mm offsets, save/reopen `.lamx`, Follow on the same source,
and Flow to a parallel target. Afterward the full core and no-default-features
app gem-placement suites passed 25 and 37 tests. This does not prove the
surface-to-surface clearance for 3D or irregular gems, the behavior of every
follow/flow mode, or equivalence to Matrix9 on curved paths.

`Placement=Girdle|Table|Culet` is available in the panel and CMD. It uses the
LAMYNUS stone's actual table and culet heights relative to its girdle, including
the dimensions of each tapered stone. The explicit-count placement search uses
the resulting axial positions, and the committed link records the effective
offset. A straight-line test checked Table preview and Culet preview/commit for
three tapered stones with a 1 mm Z offset and then Undo. The core and
no-default-features app suites passed 25 and 38 tests. Auto fit also applies
the axial shift, but that branch has not been independently measured for
clearance on a curved path; native desktop and Matrix9 comparison remain open.

Count on Curve now has `CuletDir=Down|F4` and `Flip` controls. F4 uses the
world-origin direction projected perpendicular to the curve tangent; at an
indeterminate origin or parallel direction the existing frame fallback applies.
The placement link optionally stores this orientation and spin so Follow and
Flow can reconstruct the curve frame. Existing links without the fields remain
readable. A circular-source fixture checked F4 plus Flip and 25° spin through
`.lamx` save/reopen, Follow and Flow to a second circle. It does not validate
Matrix9's fallback, arbitrary 3D curves or orientation toward a point, curve or
surface. The full core and no-default-features app gem-placement suites passed
25 and 39 tests, respectively.

The count builder also accepts a point as the culet direction, either through
the Point picker or `CuletDir=Point` with a selected point. The link stores the
point object identity and its orientation rule; Follow and curve-to-curve Flow
resolve its current world position. Point revisions are checked before commit.
An automated straight-line fixture verifies preview, save/reopen, moving the
point, Follow and Flow. The gem-placement suites passed 25 core and 40 app
tests; the fixture was rerun after adding the point movement. This is not a
Matrix9 comparison and does not establish behavior for point-on-tangent
singularities, curve or surface direction guides, or an interactive desktop run.

The Point picker now filters hits to point entities before selecting from the
viewport. An additional application fixture deletes the selected point after
preview and verifies that Apply fails without creating gems. This fixture does
not exercise viewport hit testing; desktop selection still needs verification.
The full gem-placement integration target passed all 41 tests afterward.
The unit-test target had failed to compile because seven plugin tests used an
obsolete publication method name. Updating those tests to call the current
selection-aware publication method restored compilation; its seven active
plugin tests passed (one package-dependent test was ignored). A picker unit
test now checks that the point filter rejects a curve and accepts a point; the
13 app unit tests matching `gem` passed. This does not exercise viewport hit
testing itself.

The decompiled Matrix Count builder initializes five stones, position 50%,
2 mm start/end diameter, 0.2 mm spacing and Y-axis orientation. Its update
loop retains the stones already generated when an open curve ends. LAMYNUS now
uses these initial values and keeps the stations it can place; the panel
reports when fewer than the requested count fit. It keeps the original requested
count as the interpolation denominator for tapered offsets and records each
station's actual offset for Follow. The older Auto mode remains available.
Tests cover short straight paths in both directions, Apply/Undo, and Y-axis
orientation and Flip followed by Follow. LAMYNUS uses a search and closed-seam
clearance rule that have not been proven equivalent to Matrix's sampled
algorithm. Desktop controls and Matrix comparison remain open; falling exactly
on the end can be sensitive to search tolerance.
Additional fixtures check a tapered lateral offset through Follow after a
partial placement, and a closed circle stopping before the first stone. The
core gem-placement suite passed 25 tests, the app integration suite 45, and
the app unit-test filter `gem` 13. These checks do not establish actual
surface-to-surface clearance for arbitrary 3D or irregular gems.

The builder now exposes Copy and Reset in both panel and command input. Copy
commits the current preview in one transaction and keeps the builder and its
parameters open; Reset restores the Count defaults while retaining its source
curve. An integration test copies a row, changes the offset, applies the next
row, and checks two-step Undo/Redo. Another checks Reset and the retained curve.
The app gem-placement integration target passed 47 tests afterward. These
tests drive command/session behavior; desktop button interaction and comparison
with Matrix's Copy/Reset behavior have not been recorded.

The Count builder now displays the current stone and offers a Cut/Shape/Size
gallery based on the LAMYNUS loader catalog, with five columns and illustrated
tiles. Choosing a catalog model preserves the row's start and end diameters,
consistent with the separate diameter controls in the decompiled builder.
An application fixture switches a tapered row to oval and checks preview,
commit and Undo. A headless egui check confirms both gallery pages draw gemstone
illustrations. A separate egui test clicks Oval and a size, updates the real
controller preview, applies five stones and undoes the insertion. It tests the
catalog widget with synthetic pointer events, not the complete dock, OS focus,
DPI, or visual equivalence to Matrix on Windows. The size gallery is an LAMYNUS
interface to this selection and has not been verified against the original
Windows message flow.

Count builder parameters are now retained in the controller for successive
invocations after Apply or Cancel. Source curve and orientation guide IDs are
not retained; the next invocation uses its newly selected curve and initializes
the orientation to Y Axis, as indicated by the decompiled initialization.
Reset followed by Cancel also retains the reset values. An explicitly selected
gem takes precedence over the remembered model while the end diameter remains
independent. Application fixtures cover these paths. The settings have not been
verified across changing documents or against Matrix's handling of a canceled
builder, and are not stored as persistent application preferences.

For a curve tangent parallel to the target direction, the fallback frame now
honors Flip for F4, Y Axis and point orientations. A core fixture checks that
the resulting axes are opposite in that singular case; Matrix's choice of
fallback direction has not been compared.

Count exposes independent Tilt and Roll controls. The station transform applies
local X tilt before local Z roll, matching the transformation order visible in
the decompiled builder. Tilt is saved in the placement link with a zero default
for older links, and reapplied after lateral placement by Follow and curve Flow.
A fixture checks a 90°/90° rotation matrix and the same frame after `.lamx`
save/open, Follow and Flow. It does not establish Matrix parity for arbitrary
angles, projected gem bounds, tilted Table/Culet anchoring, surface Flow, or
actual stone clearance. Preview and desktop handles still require comparison.
The gem-placement suites passed 26 core and 51 app tests; the existing artwork
test also passed. The application tests used `--no-default-features`.

Count can now orient culets toward a picked curve. For each source station,
LAMYNUS finds the closest point on the placed guide and evaluates that orientation
while searching the next station; the guide identity and type are recorded for
Follow and curve Flow. Tests cover a diagonal 3D guide with independently
calculated directions, a moved guide after `.lamx` reopening, retargeting with
Flow, and refusal when the guide is deleted after preview. The closest-point
solver uses bounded sampling for nonlinear curves; it and the treatment of
offsets are not yet validated against Matrix's source solver. Native viewport
comparison remains open. The gem-placement test targets
passed 26 core and 54 app tests; the picker was exercised by a unit test.

Count also supports a NURBS surface as an orientation guide. LAMYNUS evaluates a
closest-point witness in world space and uses the source normal, accounting for
the reversed flag on trimmed surfaces; Flip reverses that normal. If the
underlying surface projection lies outside the valid trim or in a hole, LAMYNUS
now searches the polygonal UV trim edges for a closest evaluated witness.
This bounded sampled search does not prove a global closest point for arbitrary
curved surfaces. Native BRep faces are not yet handled.
Surface-guide links retain their source type and identity for Follow and Flow.
The tests cover a vertical plane, Flip, save/open, Follow/Flow, deletion after
preview, and a projection in a trim hole. Desktop interaction and Matrix comparison
remain open. The core gem-placement target passed 26 tests, the application
integration target passed 57 using `--no-default-features`, and the surface
picker unit test passed.

For a planar 100 mm patch with a 20 mm central hole, an independent fixture
checks the nearest boundary distance from above the hole and from outside the
outer loop. Another fixture places a row over the hole and applies Follow. The
57-test application integration target and the boundary fixture passed after
this change. The edge search samples and refines UV segments and is not an
OCCT closest-face proof or a replacement for native trimmed BRep support.

Pull is available for surface orientation. The placement search uses the
projected surface point as its base before Y/Z and anchor offsets; the link
records Pull so Follow and curve Flow reproject against the current guide. A
fixture checks Pull off/on, Z offset, Flip, save/reopen, moving the guide,
Follow and Flow on a planar surface. A second checks Pull into a trim-hole
boundary and Follow. The core gem-placement suite passed 26 tests and the app
integration target 58 (`--no-default-features`). This does not prove parity
for curved surfaces, large offsets, native BReps, surface Flow or arbitrary
Matrix tolerances; the closest-point search remains sampled.

Count preview now exposes viewport handles for Position, start/end size,
Spacing, start/end Y and Z offset, Tilt and Roll. Handles route changes through
the same command options as the builder and are omitted when their screen axis
is too short to drag reliably. A headless egui fixture drags Position and Size
on an orthographic view, verifies the new preview and committed stone, and
undoes it. Separate synthetic pointer tests check linear parameter mapping and
90-degree angular mapping. These are not native Windows input, a GPU-presented
viewport or complete end-to-end tests of every handle; perspective accuracy,
overlap between controls and Matrix visual parity remain open.
The app's `count_` unit-test filter passed 12 tests, and the gem-placement
integration target passed 58, both with `--no-default-features`.

An additional full-workbench egui replay exposed Y Offset overlapping and
capturing the Position handle at the default zoom. Linear controls now maintain
a minimum screen separation from their anchor, and the Spacing control is
offset perpendicular to its drag direction with a connector. The replay drags
Position and Size through `MatrixApp::show`, checks committed placement and
size, and undoes the result. Thirteen Count-focused app unit tests and all 58
gem-placement integration tests passed with `--no-default-features`. This tests
egui routing without proving native window/GPU input or eliminating every
possible overlap.
