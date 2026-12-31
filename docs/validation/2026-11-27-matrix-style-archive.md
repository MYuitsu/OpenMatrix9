# Matrix 9 style archive

## Built-in styles and conversion UI

Pending final batch: the bundled LAMYNUS-authored gemstone catalog now includes
Emerald, Pear, Marquise and Heart in addition to Round and Oval. The Load Style
dispatcher resolves entries from the embedded store instead of a hard-coded list,
and each preset carries complete procedural parameters so it does not inherit
the previous gem's shape parameters. The existing preview/Apply/Undo fixture has
been extended for the four entries, but has not run after this change. These
are independent LAMYNUS presets, not a conversion or full replacement of Matrix's
style catalog; desktop presentation and Gem on Curve use remain unverified.

Following the user's request, the Load Style panel no longer offers conversion
of `.mss` files. LAMYNUS-authored `.lamstyle` presets are embedded by the Rust build;
the current round and oval catalog is not a complete replacement for Matrix's
style library. Local `.mss` inspection and the limited supported mappings remain
available. Changing a Matrix file's extension or encoding does not establish
independent authorship of its contents.

The two independently authored gem-attribute presets embedded for Gem on Curve
are now also exposed with gem thumbnails in Load Style. They use the same
preview and commit path as a saved attribute style, and can be selected before
or after a target gem. An integration fixture has been added for preview,
identity, placement and Undo; this change has not yet been run in the final
test batch or checked on the desktop.

Mixed imported archives are staged as a whole: if a declared builder is
unsupported or a supported Bezel/Prongs section cannot be constructed, the
inspection remains visible but staged setting bodies are discarded. A
no-default-features integration fixture checked a supported prong section
combined with an incomplete Bezel and with an unknown builder; Apply left the
drawing unchanged. It also retained its existing single-prong checks. Desktop,
complete mixed-style equivalence and the Boolean path remain unverified.

## Style picker responsiveness

Pending final batch: a mixed imported style now stops generating supported
setting bodies as soon as another declared builder is known to be unsupported.
Its inspection and reason remain available and Apply still cannot publish a
partial style. This avoids work that would immediately be discarded; elapsed
time and desktop behavior have not been measured. Finger Boolean itself is
still not connected to the UI.

Gem on Curve's user-style loading now bounds the file read and validates only
gem-attribute entries after parsing the store. Setting entries are not rebuilt
merely to discard them from the curve-style list. File schema, total count,
duplicate names and retained attribute styles are still checked. This change
has not yet been benchmarked or included in the final command test run.
Embedded LAMYNUS preset stores are also parsed and validated once per application
process rather than on every selection; user files are still read separately so
their current contents are used. Timing and the final integration run are open.

The picker reuses its bounded file snapshot and format probe for the first
preview instead of reading and identifying the selected `.lamstyle` twice. The
schema probe skips unrelated JSON fields without constructing a second full
archive value, and the inspection reuses the preview digest. The former `.mss`
conversion controls were subsequently removed as described above. Focused tests passed
for the former conversion panel, oversized file rejection, and anisotropic
reporting after correcting an outdated test expectation. The earlier full
`gem_edits` run reported those three failures before the corrections; it has
not been repeated. These changes do not provide a desktop latency measurement
or implement the background finger Boolean.

## Finger-cylinder Boolean investigation

The local native trace identifies `BezelDoBoolean` and a candidate cutter made
from the document's `Ring Rail` radius on the world Y axis at F4. A fresh
native object starts with Difference; on a successful single result whose
world-Y maximum exceeds 99 mm it toggles to Union and tries again. LAMYNUS's
experimental analytic-cylinder helper now mirrors that branch decision, but
its capped solid differs from the native ruled-surface cutter. As an LAMYNUS
safeguard, the alternate result is rejected if it retains either end of the
200 mm cutter; this extra refusal is not a documented Matrix behavior. Focused
fixtures passed for the normal Difference path and rejection of a distant
setting without changing its source mesh. The distant fixture does not prove
which native Boolean step rejected it, so the Union path and end-bound check
remain unverified. LAMYNUS's current recorded Ring Rail
provides a possible document source, but this has not yet been wired into
Load Style. A first floating-point mesh CSG trial refused an intersecting
fixture. The OCCT adapter can instead convert one sampled LAMYNUS bezel to B-rep
and cut it with an analytic, capped ±100 mm finger cylinder; one fixture
verified a non-empty result with reduced source volume. This candidate differs
from the native ruled-surface cutter and is not proof of Matrix parity. The
adapter is not yet called from the UI: source stamps, memory admission,
background work, preview, Match/Save/Load replay and Undo remain to be joined
and validated. The example took approximately 5.4 seconds in the test process;
no desktop performance claim is made.

LAMYNUS now resolves its current Ring Rail to a validated circular radius and
source stamp when the rail is centred at F4 in the Front plane. A controller
fixture passed creation, radius reading, stale-stamp detection after moving
the rail, rejection of the moved rail and Undo. The `.mss` inspector reports
whether such a rail is available while still explicitly marking Boolean Apply
unavailable. A future worker must verify both the recorded stamp and that the
same rail remains current; the resolver alone does not connect the cut.

The kernel now has a cancellable mesh-to-B-rep path that admits the Rust-side
triangle buffer and output snapshots. A fixture checked admission refusal,
cancellation and source volume against the existing conversion. Cancellation
cannot interrupt an OCCT call in progress, and OCCT's internal temporary memory
is not covered by the callback. An experimental admitted finger-cut path now
uses the conversion, primitive, transform and Boolean admission callbacks. A
focused fixture checked refusal, cancellation and volume against the earlier
cut path; this does not establish Matrix geometry parity. The UI worker and
publication remain to be implemented.

An application-side single-cut worker has now been added. It accepts an
already-reserved input mesh, retains that reservation during the work, uses the
admitted kernel operation on a background thread and returns an uncommitted
B-rep with its reservation. Dropping or cancelling its handle requests
cancellation; an OCCT call already in progress cannot be interrupted. This
worker is not yet started by Load Style: session/file/gem/Ring Rail freshness,
preview, publication and Undo still need to be connected. It has only been
compiled, not exercised or benchmarked.

The controller now has an internal start/poll path for one selected gem and a
bezel-only archive. It reserves the sampled input before construction and
rechecks the command session, document epoch, target stamp and current Ring Rail
while the worker runs, plus the file digest before accepting its result. Cancel
drops the job. This path is still not exposed to the panel and the accepted
candidate is not yet rendered or published. These guards are compiled but have
not been exercised; mixed styles, multiple targets and performance remain open.

The Load Style panel now exposes an experimental **Calculate finger-cut
preview** action for one selected gem. It polls the worker and draws the
candidate's B-rep edges in the viewport; Discard or closing the command drops
the job or candidate. Source changes reject it before display. The panel
explicitly keeps Apply unavailable for this result: publication, Undo, style
replay, real desktop interaction and tests are still pending. The capped
cylinder remains an approximation of the traced Matrix cutter.

Follow-up in code: Apply now rechecks the session, document, gem, current Ring
Rail and style digest, registers the reserved B-rep, and inserts it in one gem
transaction. The stored metadata includes the Ring Rail identity and radius;
Match and Save Style report Boolean imported bezels as unsupported until replay
is implemented. An ignored local-installation fixture was added for preview,
stale-file refusal, Apply and Undo, but has not run. A failed publication
discards the candidate and requires recalculation. This path remains limited to
one gem and a bezel-only archive and is not a claim of Matrix parity.

Further code change: bezel-only Boolean archives can now be staged for several
selected gems. Cuts run serially on the worker with progress shown in the
panel; the preview becomes available only after every cut succeeds. Apply
rechecks all target stamps, the file and Ring Rail, then inserts all bodies in
one transaction. If one preparation or publication fails, no partial batch is
published. A local-installation fixture has been extended to two gems and a
stale file, but has not run. Mixed-builder styles, replay, visual comparison,
performance and desktop behavior remain unverified or unsupported.

Additional code stages compatible imported Prongs together with a Boolean
Bezel: both sets appear only after all cuts finish and Apply inserts them in the
same transaction. Other builders remain refused; the existing Prong restriction
to independent multi-gem layout option 10 still applies. The local two-gem
fixture now includes four prongs per gem and a stale-file refusal but has not
been run. No Matrix geometry equivalence or desktop behavior is established.

Boolean bezel metadata now captures the target gem specification, geometry
revision and placement, plus canonical source and topology fingerprints of the
cut B-rep. The internal capture check refuses mismatched gems, moved bodies or
changed B-reps. It deliberately still refuses ordinary Flow/Match/Save replay:
the cut is stored in world coordinates and needs its own replay path. The
local fixture has been extended to move the gem and body, Undo and recheck;
it has not run or been verified after archive reopen.

Save Style now distinguishes saving from Match support. A Boolean imported
bezel with an intact captured source can be saved as an LAMYNUS style; loading that
style prepares the same worker using the current Ring Rail, and keeps the
original archive provenance separate from the saved-file freshness digest.
The Save panel also exposes existing imported settings and uses available B-rep
display edges for their thumbnail. The local fixture has been extended through
save, reload, preview, Apply and Undo, but has not run. Match/Flow replay,
archive reopen, desktop and Matrix parity remain open.

Match Attributes now stages a captured Boolean bezel on the selected targets
using the current Ring Rail. Other selected settings are staged alongside it;
the command refuses Apply until all Boolean previews are ready, including from
the command line. Source/target stamps, selected features and Ring Rail are
checked again before one transaction. Selecting more than one Boolean bezel
feature remains unsupported. The local integration fixture was extended for
Match with imported prongs, premature Apply refusal and Undo but has not run.
Flow, archive reopen, desktop and Matrix parity remain open.

Rigid Gem Flow now carries a captured Boolean bezel with its gem, preserving
the source B-rep and rebinding the gem identity, placements and revision for
both Copy and move. This transforms the existing cut; it does not recut against
the Ring Rail at the destination. The local fixture has been extended for both
paths, capture validation and Undo, but has not run. General Flow, save/reopen,
desktop interaction and Matrix parity remain open.

The archive decoder also exposes the sampled uncut body explicitly for a
Boolean-enabled round Bezel or Under Bezel. It rejects use as a finished
non-Boolean result and retains the original parameters for a later cut. The
local Under Bezel fixture compared the prepared body to its explicitly
Boolean-disabled counterpart; this checks input preparation only, not the
Boolean, its preview, or Apply.

## Non-Boolean round Under Bezel

For mode-1 archives with Boolean disabled and a compatible round gem, the
loader can now build a sampled closed Under Bezel from the traced control
intermediates and the local style's edge profile. The UI labels it an
approximation. It is linked to the source gem and supports the existing
Match and user `.lamstyle` Save/Load paths. A local fixture used a temporary copy
of an installed style with Boolean explicitly disabled and passed `.mss` and
converted `.lamstyle` preview, Apply, Match, Save/Load and Undo. Seven local
styles, tested with Boolean disabled in memory, produced closed bodies whose
sampled top/bottom rail points lay within 0.1 mm of their saved rails; this
does not prove full-shape or Matrix runtime parity. All seven installed
Under Bezel examples had Boolean enabled and remain inspection-only; no
original file was changed or packaged. Fancy gems, Boolean, desktop and exact
geometry remain open.

## Under Bezel archived-face inspection

The local native trace now identifies mode-1 and mode-2 control intermediates
and their distinct offset-curve branches; details and limits are recorded in
the private native note. LAMYNUS can reconstruct a candidate outer face from the
archived edge and rails for Under Bezel as well as Bezel. On seven installed
Under Bezel files, five points on each reconstructed boundary matched the
respective saved rail within 1e-7 mm. A local controller fixture confirmed
that the Under Bezel inspection holds a sampled face preview and does not
modify the document or permit Apply. This establishes neither the full face
interior nor a target-gem mapping or Boolean behavior. The input files remain
local; no Matrix geometry is bundled. Desktop display remains unverified.

## Load Style before choosing a target

The Load Style panel now exposes file browsing and LAMYNUS presets while no gem is
selected. Saved attribute styles also receive a sample gem thumbnail in that
state. Apply stays disabled until a target and preview exist. A headless egui
fixture selected an LAMYNUS Bezel before picking a gem, then previewed, applied
and undid it. A separate synthetic `.mss` Prong fixture inspected the file
first, then picked a round gem and applied/undid its four approximate prongs.
Native file-dialog interaction, desktop presentation and other `.mss` modes
remain unverified.

## Imported round Bezel preview reuse (2026-11-29)

When staging an imported round Bezel for multiple gems, LAMYNUS now reuses an
already staged local mesh for the same full gem specification within that
preview. The bounded lookup holds indices rather than additional meshes; each
body still has its own placement, source identity and memory-budget charge.
The local `Flat Small.mss` / converted `.lamstyle` integration fixture passed for
6 mm, 4 mm and 6 mm targets, checking equal and distinct geometry, separate
placements, Apply and one-step Undo. `cargo check -p lamynus-app -j 2` passed.
No desktop timing or visual comparison was performed; the imported Bezel is
still a sampled approximation and other modes remain outside this evidence.

## Native Bezel style dispatch and field consumer (2026-11-29)

Bounded static inspection of the installed x64 `gvMatrixCore.rhp` identifies
the RTTI-backed Bezel style vtable and traces the shared style read to the
Bezel field consumer. A candidate geometry routine reads the same height and
angle fields and contains an intermediate `height * tan(angle * pi / 180)`
calculation. This is a new lead, not a complete solver or proof of `.mss`
application parity. The module hash, addresses, limits and next trace are in
the local private reference note
`ref/matrix/analysis/matrix90/2026-11-29-bezel-style-native.md`. No Matrix
resources or native code were added to LAMYNUS.

A further bounded pass mapped the Bezel style fields to native storage offsets
and reconstructed seven intermediate pairs for the mode-zero branch, including
the scale-dependent reference offset, chamfer, bottom and seat calculations.
The native angle and base-thickness intermediates differ from the present LAMYNUS
`section_plain` calculation. The curve coordinate frame, profile construction,
remaining modes and final geometry are not yet proven, so this is evidence for
the next implementation step rather than permission to apply converted styles.

A further bounded trace identifies `BezelDomeHeight` at native offset `0x5188`
and a mode-zero intermediate formed from the midpoint of two stored points
plus that value along openNURBS `ON_zaxis`. Two called helpers copy and
transform point/vector inputs into construction objects; their output's
relationship to the final bezel still needs tracing. This is static evidence,
not a tested field-to-geometry mapping. The local note records addresses.

The Rust archive reader now exposes the seven recovered mode-zero control
pairs and can compute them using the stored BezelProfile start point. A focused
synthetic fixture checks the arithmetic and refusal of other modes. Native
inspection confirms the profile is conditionally read into the field used by
the geometry routine; the flag's meaning and whether a target-gem curve replaces
it remain unresolved. These controls are not a finished bezel, and converted
styles remain inspection-only until the geometry and target mapping are verified.

The archive module also implements the native radial tensor-product NURBS
surface construction from an already transformed Bezel section curve and
outline. A focused rational-curve fixture checks a sampled surface point and a
degenerate reference. This is one face, not a closed Bezel, nor does it yet
transform the saved section onto a different target. No Matrix assets are
bundled; the remaining curve mapping, other faces, capping and Boolean work
are necessary before applying the converted style.

Follow-up: an edge section can now be fitted between the stored top and bottom
rail starts using the stored profile tangent, then used to reconstruct a
candidate outer face in the archive's reference frame. On one locally installed
`Flat Small.mss`, five samples along each reconstructed face boundary match
the corresponding stored top/bottom curves within 1e-7 mm. The Load Style
session caches a sampled isometric face preview for a compatible archive; a
targeted local fixture confirms the same grid for `.mss` and its locally
converted `.lamstyle` without changing the drawing. This is one reference face,
not a complete setting or evidence for adapting to a selected gem. Apply remains
unavailable; other styles, desktop appearance and final geometry remain open.

## Saved setting type symbols (2026-11-29)

Saved setting styles now overlay a type symbol on their gem thumbnail, so the
list distinguishes Bezel, Scallop, Head and Prong. The tooltip identifies it as
a symbol; selecting the image still builds the actual setting preview below.
An egui pointer fixture verifies the saved Bezel symbol is drawn, clicking its
image selects the style, and setting geometry is staged. The Gem Edits target
passed 71 tests with three ignored; public source audit and `git diff --check`
passed. This is not a dimensionally accurate image of the saved setting, and
desktop appearance, the other three symbols, and Matrix parity remain unverified.

## Save Style store changed after preview (2026-11-29)

Save Style now retains the decoded destination store observed by its preview.
Apply compares a fresh bounded read against that snapshot and refuses if the
store changed, rather than silently replacing a style that appeared later. A
two-controller fixture verifies refusal leaves the other controller's file
unchanged, then refreshes the preview, observes the replacement warning and
saves. The default-feature Gem Edits target passed 70 tests, with three ignored
(`L:/lamynus-gems-desktop-20261128/save-style-store-refresh-20261129.log`). This
compares decoded stores, not file identity, and is not an atomic compare-and-swap:
a concurrent write after the check is not covered. Desktop feedback and Matrix
style geometry remain unverified.

## Legacy style native picker (2026-11-29)

The Load Style picker now includes `.json` alongside `.lamstyle` and `.mss` on
Windows, Linux and macOS. A selected JSON file must decode as an LAMYNUS gem style
store; it is not treated as a Matrix archive. An integration fixture selects an
authored legacy store after picking a 3 mm gem, loads a 6 mm style and undoes
it. Selecting an invalid JSON file returns an error without replacing the prior
style session. The full Gem Edits suite passed 69 tests with three ignored;
the invalid-file follow-up passed separately. Public source audit and
`git diff --check` passed. On Windows, a desktop session browsed to an authored
legacy JSON store, previewed and applied its Round 6 mm style to an Oval 8 x 6 mm
gem, then visually restored the oval with Undo. The test instance was closed.
Linux and macOS pickers remain untested; this does not implement `.mss` geometry.

## Legacy style selected before the gem (2026-11-29)

When a legacy LAMYNUS JSON style store was specified before picking the target gem,
Load Style previously skipped loading its choices unless a name was already
specified. It now loads the selected store after picking regardless of its
extension, while retaining the separate missing-default behavior. An authored
JSON fixture sets the file first, picks a 4 mm gem, finds the named 6 mm style,
applies it and checks Undo restores 4 mm. The Gem Edits suite passed 69 tests
with three ignored; public source audit and `git diff --check` passed. This
checks the controller route, not the Windows picker or Matrix style geometry.

## Load Style actions in a short panel (2026-11-29)

Load Style now places Browse, Apply and Cancel ahead of the preset list. Apply
is disabled until a preview exists and continues to check draft path/name and
source freshness. A 360 × 320 egui fixture confirms the controls are visible
with presets expanded, checks that Apply does nothing before selection, and
clicks Apply on the LAMYNUS Bezel preset followed by Undo. The default-feature Gem
Edits suite passed 68 tests, with three ignored; public source audit and
`git diff --check` passed. A rebuilt Windows app was launched but the computer
use helper returned `failed to activate captured window`, including after one
window-selection recovery, so the updated desktop layout and mouse interaction
remain unverified. Matrix style geometry remains unverified.

On a subsequent Windows run the helper recovered: in the default-height
floating panel with presets expanded, Browse, Apply and Cancel were visible;
Apply was disabled before choosing a style. Clicking the LAMYNUS Bezel preset showed
a setting preview, clicking Apply displayed the bezel around the gem, and
Ctrl+Z removed it. The temporary test instance was then closed. This is a
visual desktop check of the LAMYNUS preset, not a measurement of its geometry or a
test of converted Matrix styles, other DPI, or docked layouts.

## Load Style with no default store (2026-11-29)

On a Windows installation with no default `gem-styles.lamstyle`, picking the gem
after opening Load Style previously failed with a file-not-found error, before
the user could browse for a style. The session now accepts the gem and offers
file or preset selection when the implicit default is absent. An explicitly
chosen missing file still reports an error and retains the pick state. The Gem
Edits suite passed 67 tests with three ignored; a targeted follow-up passed
both default and explicitly missing-file assertions. Public source audit and
`git diff --check` passed.

A rebuilt Windows app selected the gem, collapsed LAMYNUS presets to reach Browse,
opened the previously saved `.lamstyle`, selected its Round thumbnail, saw the
viewport preview and submitted with Enter. The source and selected style were
both Round 6 mm, so this run does not independently prove a geometry change.
The Browse and Apply controls were clipped in the default-height floating
panel while presets were expanded; improving their access remains open. Other
routes, `.mss` geometry and Matrix equivalence remain unverified.

## Style input drafts (2026-11-29)

Save and Load Style now scope the pending path and name text to each edit
session. A new invocation cannot inherit an unapplied draft from a previous
one; moving the same panel retains its session ID. A headless egui fixture
seeds an old draft, cancels and reopens, and checks the stale values are not
drawn. The Gem Edits suite passed 66 tests, with three ignored; the floating
panel Apply fixture also passed after checking the session ID survives a dock
transition. Public source audit and `git diff --check` passed.

On the rebuilt Windows app, entering a draft name and a different draft path,
then clicking Cancel and reopening Save Style, restored the default path and an
empty name. Selecting a new path with the native picker and clicking Apply
created a 512-byte store with the default Round 6 mm name and attributes at
`L:/lamynus-gems-desktop-20261128/style-session-reopen-20261129.lamstyle`. This checks
Save Style; Load Style's picker, physical dragging and other operating systems
were not tested in this run.

## Save Style destination picker (2026-11-29)

Save Style now offers a native `.lamstyle` destination chooser, reusing the
existing OS save-path dialog. Its returned `PathBuf` is applied directly to the
session; choosing a path does not write a file, and recomputation validates an
existing store before Apply. Controller coverage checks a Unicode destination,
no file before Apply, refusal of `.mss`, and the saved named style. An egui
fixture checks that the picker button is visible in a floating panel. The full
default-feature Gem Edits suite passed 65 tests with three ignored
(`L:/lamynus-gems-desktop-20261128/gem-save-picker-suite-final-20261129.log`);
public source audit and `git diff --check` passed.

On Windows, a debug build was exercised from `gvLoader` through `gvSaveStyle`,
viewport gem selection and the panel's destination chooser. The chosen new
path appeared in the panel and did not exist before Apply; Enter then wrote a
512-byte `.lamstyle` store containing the selected 6 mm Round Diamond attributes.
This run used an ASCII path; Unicode acceptance and Cancel were checked by the
owned native-dialog fixture. The shared dialog caption has been changed to
“Save LAMYNUS style” for both normal saves and conversion; the native Windows
fixture passed with the new caption, including Unicode and Cancel. Linux/macOS
and a full visual retest of the updated application have not been exercised.
In the original floating panel, a long path wrapped the status and clipped
Apply. Save Style now places Apply and Cancel at the top, preserving the path,
name and source-freshness guards. A 360 × 320 egui fixture with a long path
checks both buttons are visible and clicks Apply to create a style file; the
Gem Edits suite passed 65 tests, with three ignored. A rebuilt Windows app
showed both buttons after selecting a gem, and its chooser displayed the new
caption; this desktop observation used the default short path and did not
click Apply. Docked layouts, other DPI values, and Matrix style geometry remain
unverified by this check.

A follow-up on that rebuilt Windows app selected a long new destination through
the native chooser, moved the active panel from floating to right dock and then
left dock using the panel menu, and observed the same destination and visible
Apply/Cancel at each position. No file existed before Apply; clicking Apply in
the left dock created the expected 512-byte store with Round 6 mm attributes at
`L:/lamynus-gems-desktop-20261128/save-style-long-destination-desktop-mouse-20261129.lamstyle`.
This tests menu-driven docking at 1600 × 1024, not title-bar dragging, other
DPI or every style/setting. Matrix style geometry remains unverified.

## Save Style source freshness (2026-11-29)

Save Style captures the selected gem's source stamp during preview and checks
it together with any setting stamps before writing. The shared panel freshness
guard can therefore disable Apply if that gem changes. A controller fixture
moves the source after preview, verifies that Apply refuses, leaves the changed
document untouched and creates no style file. Default-feature Gem Edits passed
63 tests with three ignored (`L:/lamynus-gems-desktop-20261128/save-style-stale-suite-20261129.log`);
public source audit and `git diff --check` passed. The fixture does not exercise
the warning or button on Windows, all possible source changes, concurrent edits
to the style file, or Matrix style geometry.

## Bounded LAMYNUS style-store read (2026-11-29)

Save Style now reads an existing LAMYNUS style store through the configured byte
limit at both preview and Apply. Load Style parses the already bounded `.lamstyle`
bytes rather than reopening the same file without a limit; legacy store paths
use the same bounded store reader. A missing store retains the existing empty
store behavior on Save. An integration test supplies an oversized legacy store
to both commands and verifies budget refusal and unchanged file contents. The
default-feature Gem Edits integration suite passed 62 tests, with three ignored
(`L:/lamynus-gems-desktop-20261128/gem-style-bounded-suite-20261129.log`); public
source audit reported no errors and `git diff --check` passed. This does not
verify concurrent external modifications or implement Matrix style geometry.

## Bezel style menu route (2026-11-29)

The Bezel form's Styles menu action maps by native address to Ghidra
`FUN_015d00b0`; it forwards `_Style` through a late-bound member after a state
check. The dispatch target and geometry consumer remain unresolved. This is
evidence for interface routing only, and does not justify applying converted
style parameters to the LAMYNUS solver. The bounded source references, hashes,
branch and error-path limits are in the local note
`L:/lamynus-gems-desktop-20261128/bezel-style-menu-015d00b0.md`.

Further inspection of the separately decompiled managed Styles browser shows
that a valid soft selection calls `MatrixCoreInterface.ReadStyleSheetFromFile`
with the selected path, while Cancel calls `RevertStyleSheet`. The interface
resolves the named native functions from the plugin path obtained via the Rhino
registry. A local `Plugins/gvMatrixCore.rhp` exists, but its implementation has
not been traced. The link between the Bezel form's late-bound `_Style` action
and this particular managed browser is also not yet established. Consequently
this observation suggests where to investigate preview/revert and native field
consumption; it does not establish Bezel geometry or authorize shipping Matrix
data. A separate Bezel slider event maps to native VA `015D09B0`; the native
body names height and thickness controls, while its Ghidra definition loses the
strings in its switch and does not establish units or formulas.

## Incomplete Bezel inspection (2026-11-29)

A structurally valid Matrix Bezel archive with missing, non-finite or unsupported
typed parameters remains inspectable: the panel shows its available raw fields
and explains that application is unavailable. The same applies to a losslessly
converted `.lamstyle`; malformed framing, resource limits and other errors are not
silenced. A synthetic fixture covers both formats, refusal to Apply, unchanged
document and the visible panel message. The `matrix_` Gem Edits selection passed
7 tests, with two installation-dependent tests ignored. This does not implement
or validate the Matrix setting geometry mapping.

## Multiple profile inspection (2026-11-29)

The `.mss` and converted `.lamstyle` inspector retains every decoded curve, within
aggregate point and output limits. Its panel offers a named profile selector
and a preview for Bezel as well as other style families. A synthetic two-profile
fixture checks retained names, selected label and XZ thumbnail; the default
Gem Edits integration suite passed 56 tests with two local fixtures ignored.
The installed Bezel, Head and Prong inspection fixture also passed separately.
This remains read-only and does not establish Matrix geometry application or
desktop interaction. No Matrix resources are bundled.

Follow-up: an egui pointer fixture opens the selector, chooses a second,
different profile and checks that the drawn path changes; the selected index
persists when the panel moves to the right dock. An installation-dependent app
fixture inspected all 443 `.mss` files under `Defaults/Styles` without an
error or document mutation. Logs: `L:/lamynus-gems-desktop-20261128/mss-profile-click-20261129.log`
and `L:/lamynus-gems-desktop-20261128/mss-inspect-all-20261129.log`. These checks
do not verify a Windows mouse interaction or applying the settings.

## Bezel field-name evidence (2026-11-28)

The local VB6-lite `Matrix90/modICProfile.bas`, `Proc_95_8_16ED500`,
contains native instructions at `016ED997` and `016EDA06` registering the
strings `BezelHeight` and `BezelTopThickness` in a table. The file does not
show an `Attribute VB_Name` declaration. The local Ghidra export reports that
`FUN_016ed500` could not be decompiled, so no matching pseudocode definition
was available. The disassembly confirms field-name registration only; it does
not establish how either value or a stored profile produces the final mesh.
Next evidence should trace the Bezel builder's consumer of this table and
compare its output against a locally authored Matrix reference. Converted
styles remain inspection-only pending a defensible geometry mapping.

## Gem edit panel error feedback (2026-11-28)

Errors from the Style, Match, Control and report panels now use the shared
status/transcript feedback. The former generic command warning could be dropped
because Gem Edits has its own session. An egui integration fixture selects the
LAMYNUS round Bezel preset on an Oval gem, checks that the incompatibility appears
in the status line and verifies that neither preview nor document changes.
The no-default Gem Edits integration suite passed 55 tests, with two local-file
fixtures ignored (`L:/lamynus-style-ui-feedback-suite-20261128.log`); public source
audit reported no errors. This is synthetic input, not desktop verification,
and does not add or certify Matrix `.mss` geometry mapping.

## Staged conversion publication

Panel conversion writes and synchronizes a uniquely named file in the target
directory, then uses LAMYNUS's verified no-replace publication to expose the final
name. Cleanup owns only a successfully created staging file and is disarmed
after publication. Existing destination and stale-source fixtures check that
the destination remains unchanged and no staging file remains. Four focused
tests passed with default OCCT (`L:/lamynus-mss-staged-convert-occt-final-20261128.log`)
before the final staging-owner guard; the no-default refusal fixture passed after
that guard (`L:/lamynus-mss-staged-owner-final-20261128.log`). Abrupt process or
power loss and every filesystem implementation have not been tested.

## Windows converted-style dialog

The real Windows save dialog was exercised with a hidden test-owned parent and
a process/thread/owner/title-restricted probe. Cancel returned no path; Accept
returned the selected Unicode `.lamstyle` path; neither action created a file.
The ignored native-owner fixture passed explicitly on the Windows desktop
(`L:/lamynus-style-native-dialog-20261128.log`). This covers the native chooser and
its owned test window, not the full LAMYNUS panel-to-dialog interaction, other
operating systems, nor conversion or application of Matrix geometry.

## Converted-style destination picker

The conversion panel can request the platform save-path chooser with an `.lamstyle`
filter; choosing a path only fills the destination, and creating the file remains
a separate action with the existing stale-source and no-overwrite checks. A
chosen `PathBuf` is retained without a text round trip until the user edits the
field. Four focused tests passed with default OCCT on Windows
(`L:/lamynus-mss-save-picker-occt-20261128.log`); an egui fixture also injected a
selected Unicode path and created the converted file at that path
(`L:/lamynus-mss-picker-unicode-20261128.log`, no-default). These checks compile the
Windows picker and exercise the panel's selected-path state; the real OS dialog,
Linux/macOS chooser behavior and native desktop focus were not tested.

## Convert an inspected style from the panel

Load Style can now create a new `.lamstyle` from an inspected local `.mss` at an
editable destination path. Conversion retains the source digest and all encoded
fields; it does not turn the contents into an independently authored LAMYNUS style.
The action rechecks the inspected source digest, rejects an existing destination
and removes an incomplete output if writing fails. Matrix data is not bundled
as a result. A synthetic archive fixture verifies lossless reconstruction,
existing-file refusal, stale-source refusal and unchanged document; an egui
pointer fixture exercises the conversion button. Four focused tests passed with
default OCCT (`L:/lamynus-mss-ui-convert-occt-final-20261128.log`); the no-default
Gem Edits suite passed 54 tests with two installation-dependent cases ignored
(`L:/lamynus-mss-convert-final-20261128.log`). The converted style remains
inspection-only: mapping its settings and geometry to the LAMYNUS solver, a native
save picker, actual desktop interaction and Matrix equivalence remain open.

The Matrix 9 installation contains 443 default `.mss` files under
`Defaults/Styles`. Their two nested anonymous openNURBS chunks use four-byte
lengths and separate CRC32 checks. The inner chunk contains named typed fields.
Inspection of the installed files found integer, double, point, vector, UUID,
string, double-array, point-array and NURBS curve values. The NURBS payload
matches the version 1.0 layout in the locally available openNURBS archive code.

`lamynus-exchange::matrix_style` reads and writes that framing and preserves each
field's encoded payload. The reader validates lengths, checksums, entry counts,
UTF-16 keys, and bounded NURBS and array lengths. Typed double access checks
the field type and rejects non-finite values. Unsupported field types and curve
versions return an error.

Windows MSVC, `CARGO_TARGET_DIR=L:/lamynus-target`, `-j 2`:

- `cargo test -p lamynus-exchange --test matrix_style -- --include-ignored`
  passed all six tests. The installation-dependent test read all 443 files,
  decoded every type-15 curve and compared every in-memory archive roundtrip
  byte for byte to its input. A separate authored rational quarter-circle
  verifies the converted curve at its midpoint and after editing. It also
  read all 35 factory Bezel styles into typed parameters and checked that a
  no-op write is byte-identical. Changing the height in memory preserved every
  other field's encoded payload. Bezel scale remains in Matrix percentage units.
- `python tools/public_source_audit.py` reported 16,331 source files,
  602 icon bindings and zero errors. `git diff --check` passed.

This establishes archive framing, NURBS decoding and lossless roundtrip for the
installed samples. Edited untrimmed forward NURBS curves can be encoded. The
typed curve path rejects periodic, reversed or trimmed curves on write, and
the read path has not certified periodicity. These tests do not establish that
Matrix 9 accepts edited values, nor do the typed Bezel fields establish a
mapping to LAMYNUS setting geometry. Save Styles, Load Styles, previews and geometry generation have
not yet been connected to this codec. The existing JSON gem style store remains
a separate path and refuses a `.mss` filename to avoid overwriting an archive
with JSON. `cargo test -p lamynus-app --no-default-features --test gem_edits -j 2`
passed 13 tests, including that refusal.

The installed `Defaults/Styles/GemOnCurve/Open` and `Closed` directories are
empty. A scan of the installation found 443 `.mss` files but none with `gem`
in their path. The decompiled managed UI tree has no matching GemOnCurve style
sheet reference in a text search. These observations do not prove a Gem on Curve
style format or its absence; in particular they do not justify interpreting the
existing LAMYNUS JSON gemstone attributes as Matrix row styles.

The installed `Defaults/Styles/Pave` directory was also empty when inspected.
The other builder archives therefore do not establish the Pavé style schema or
an equivalent mapping to its controls. A product-level import/export remains open.

On 2026-11-28 an attempt to launch the installed `Matrix90.exe` to author a
reference style reached a Windows permission prompt and did not reach the
application workspace. No Gem `.mss` sample was created or verified in that attempt.

On 2026-11-28, a further text search under the user's Documents and OneDrive
found no `.mss` paths visible to `rg`. The recovered managed `MatrixStyle`
uses a styles directory under the user's documents; the library editor calls
the native `SaveStyleSheetToFileWithDescription` with an `.mss` path. This
confirms the general save route, not the field schema of Gem on Curve, Gem
Style or Pavé. The recovered native VB6 tree available in this checkout did
not expose a matching Gem style procedure by the searched names; no inference
about unsupported or absent functionality follows from that search.

On 2026-11-28 Gem Attribute History gained a typed, identity-based inventory
of linked head, bezel, scallop and gem prong features. Grouping and exclusion
of an unrelated gem were verified in the `gem_edits` integration tests. This
is groundwork for style transfer. Match can rebuild linked Bezel features on
same-shape gems, but does not yet provide a style picker or other setting/cutter
families. This does not map builder parameters to `.mss` or implement Matrix
style Load/Save.


## Bezel archive inspection (2026-11-28)

The 35 factory Bezel files distinguish modes 0, 1 and 2 in the `Bezels`,
`UnderBezels` and `GalleryBezels` folders respectively. The typed decoder now
exposes `GalleryProfileCPT`, `BezelProfile`, `BezelTopOuter` and
`BezelBottomOuter` as well as `BezelEdgeCPT`; no-op writes preserve their
original payloads. Replacing an existing curve is atomic in memory and adding
or deleting an optional curve through this typed API is refused. The seven
exchange integration tests, including the installation-dependent byte-for-byte
roundtrip and the 35 mode checks, passed (`L:/lamynus-mss-bezel-modes-20261128.log`).

The Gem Load Style session can inspect a Bezel `.mss` from a user-supplied path;
it exposes typed dimensions and a preview of the stored edge/gallery profile.
It does not apply the archive to a gem. A focused integration test verified
inspection without changing the document or source file
(`L:/lamynus-mss-inspect-20261128.log`). The panel drawing and dock were compiled
but not visually tested. The profile/outline geometry and parameter conventions
are not yet mapped to the LAMYNUS Bezel solver, and `.mss` Save/Load for actual
settings remains incomplete. No Matrix sample files are distributed with LAMYNUS.


### Native file selection

Gem Load Style now has an open-only OS file picker filtered to `.mss`, with
the current native window as its parent on Windows. The chosen `PathBuf` is
passed to the bounded archive reader without a text-command conversion; a
wrong extension or invalid archive leaves the previous session unchanged. The
Gem Edits integration suite passed 23/23, including valid inspection, refusal
of another extension and preservation of the input and document
(`L:/lamynus-mss-picker-20261128.log`). The native dialog itself and docked panel
have not yet been exercised on a physical desktop. This remains inspection,
not Matrix-style application or save.


### General style inspection

Read-only inspection recognizes `StyleSheet_*` identities for other builders
and displays stored scalar fields without treating Head or Prong as Bezel.
Non-finite doubles appear as unset rather than being coerced to a value; the
first stored curve, if any, can be drawn from its NURBS data. String decoding
checks UTF-16 and limits. App integration passed 24 tests and a separate
installation-dependent test inspected real Bezel, Head and Prong factory files
without altering the document (`L:/lamynus-mss-general-inspect-20261128.log`,
`L:/lamynus-mss-installed-kinds-20261128.log`). Exchange passed 8 tests including
installed archive roundtrips (`L:/lamynus-mss-strings-20261128.log`). This is
inspection only; style application, save, and desktop validation remain open.
## Optional Matrix style image (2026-11-28)

The style inspector now looks for a same-name `.bmp` next to the selected
`.mss`, displays it when available, and keeps the text/curve inspection when
it is absent or invalid. Reads and decoded dimensions are bounded; the image
is only a visual reference and does not provide style parameters. All nine
installed Prong factory `.mss` files have a same-name BMP. Their scalar fields
include non-finite values, so image availability is not evidence that applying
or saving their settings is supported. Both default and no-default app checks
and the public source audit passed. A separately rebuilt Windows executable
displayed the BMP paired with one installed Prong style; other styles and the
native file picker remain unverified on desktop.


## Local `.lamstyle` conversion and LAMYNUS-authored presets

On user request, all 443 `.mss` files found in the installed Matrix 9
`Defaults/Styles` tree were converted locally to versioned `.lamstyle` files
under `Resources/user-converted-styles/`, preserving the folder structure.
The converter checks lossless reconstruction and SHA-256 for every converted
file and never overwrites an existing output. The folder is Git-ignored and
not part of the distributable: format conversion does not change rights in
the source content. No Matrix bitmaps were copied.

The Gem Load Style inspector recognizes converted `.lamstyle` as well as `.mss`;
the picker accepts both. It still does not apply converted setting/cutter
geometry. Independently authored LAMYNUS gem presets live in
`Resources/styles/gem-defaults.lamstyle`, are embedded into the application and
appear with shape thumbnails in Gem on Curve. User-authored gem styles can be
saved/loaded as `.lamstyle`, with existing `gem-styles.json` retained as a legacy
default when present. These LAMYNUS gem attribute presets are not evidence of
Matrix Bezel/Head/Prong `.mss` geometry parity.

The exchange suite converted all 443 installed files in memory and verified
lossless reconstruction; two exchange tests passed. The local conversion
produced 443 files and an app integration test inspected one converted
Bezel without changing the document. Gem Edits passed 34 tests, and an
independent Gem on Curve test verified an authored Oval preset through
preview, Apply and Undo. The no-default app library check and public source
audit passed. The updated picker and thumbnails have not yet been observed
on desktop.


## Native LAMYNUS Bezel style

The LAMYNUS gem-style store now has a version-2 setting recipe for LAMYNUS-authored
Bezel parameters and source shape. Save Style can choose a linked Bezel (or
legacy gem attributes); Load Style builds its preview against same-shape
targets and applies all resulting Bezel bodies in one Undo transaction. The
source or target changing after preview is rejected. Existing version-1 gem
attribute styles remain readable. The independently authored round preset in
`Resources/styles/bezel-round.lamstyle` is embedded and selectable in the panel.
Writing a style store now uses a unique staged file and verified atomic
publication rather than the earlier Windows copy fallback.

The complete default-feature app Gem Edits integration target passed 39/39
including installed-file inspections. It covers a saved Bezel on a different
size of the same shape, Undo, stale preview, incompatible shape, replacing a
store, relative paths, selecting another file and the built-in preset. Core
Gem Edits passed 15/15; the no-default application library check and public
source audit passed. The panel and rendered result have not been checked on
the desktop. At that point only LAMYNUS Bezel setting recipes were supported; see the update below for Scallop and Head. Converted Matrix `.lamstyle` remains
read-only inspection and is not claimed to recreate Matrix geometry.


## Native LAMYNUS Scallop and Head styles (2026-11-28)

The version 2 `.lamstyle` store also saves linked LAMYNUS Scallop and Head recipes,
including recorded Head seat parameters when available. Loading previews and
rebuilds the selected setting on compatible target gems in one Undo transaction.
A target with existing seat history is rejected rather than overwritten. Three
independently authored round presets (Bezel, Scallop and Head) are embedded
from `Resources/styles` and selectable in the Load Style panel.

The Gem Edits integration suite passed 42/42, including installed-file checks,
saved Scallop and Head replay, rotated Head seats, preset preview/apply and Undo.
The public source audit passed. These results do not establish desktop behavior
or Matrix geometry parity. Prong and other setting/cutter styles remain open;
converted Matrix `.lamstyle` files are still inspection-only and are not shipped.


## Native LAMYNUS Prong style (2026-11-28)

Save Style can snapshot a linked gem Prong feature into a native `.lamstyle`
recipe. Its individual sites and parameters are stored in gem-local coordinates
without retaining the source gem ID. Load Style previews and rebuilds the prongs
on compatible target stones in one Undo transaction. Round targets may change
size; fancy gems currently require identical specifications. Both source and
target placements must be rigid.

The Gem Edits integration suite passed 43/43, including a four-prong save/load
on a rotated, resized target with one individually edited prong and Undo.
Desktop interaction, further style families, and applying converted Matrix
styles remain open. This test does not establish Matrix geometry parity.


The independently authored `Resources/styles/prong-round.lamstyle` adds a
four-prong round preset generated by LAMYNUS's own prong builder. The Load Style
panel includes a separate schematic selection. The 43-test Gem Edits suite
passed after adding it, including preset preview, Apply and Undo; the panel's
visual appearance has not yet been checked on the desktop.

## Imported round Bezel, partial (2026-11-29)

For a round gem and a supported mode-zero non-Boolean Bezel archive, Load
Style now stages a sampled, closed LAMYNUS mesh from parameters read from a local
`.mss` or its converted `.lamstyle`. The preview is an approximation; it is not a
claim of Matrix geometry parity. The imported parameters and source digest are
stored with the result, so the linked feature is discoverable after reopening
and can be replayed onto a compatible round gem through Match. Apply checks
that the source file has not changed since inspection. A changed source body
is rejected for Match. The Matrix archive and its assets are not distributed
with LAMYNUS.

The earlier statements that *all* converted Matrix styles are inspection-only
are superseded only for this narrow case. Boolean styles, other modes, fancy
shapes, other style families, exact geometry comparison and desktop/GPU
behavior remain open. The Flat Small source fixture previously checked source
file freshness, preview/apply, archive reopening and Undo. The same targeted
fixture now also passes Match onto a smaller round gem after reopening and
Undo of the matched result. It does not establish general behavior for the
other imported styles or desktop interaction.

Save Style additionally writes a user-created `.lamstyle` recipe for that linked
imported Bezel, and Load Style can rebuild it without the original archive.
The newly saved recipe retains 17 sampled edge points and numeric parameters,
derived from the source, rather than its archived NURBS and other outline
curves. Derivation does not make the source content independently authored.
These user-created files are not LAMYNUS-distributed presets. The implementation and its
new save/load fixture passed for Flat Small: Save Style to `.lamstyle`, load onto
a smaller round gem, preview, Apply and Undo. Its rebuilt mesh matches the
previously matched mesh topology and vertex coordinates within 1e-8 mm for
that fixture. Desktop use and other inputs have not been checked.

Load Style now also records the digest of the exact native `.lamstyle` or `.json`
file read for an attribute or setting preview. Apply checks it again before
mutating the document; built-in presets do not depend on a file. The targeted
attribute-style fixture passed: a changed file is refused without modifying
the document, and the restored file applies. The imported setting variant is
included in the local installation-dependent fixture for later verification.

Prong inspection follow-up: the style panel summarizes finite stored Drop,
Taper and rotation, plus a base diameter inferred from local style descriptions
and the archived radius. It continues to show raw fields and marks application
unavailable; sentinel and non-finite fields are not converted into geometry.
Native entry-point and sample analysis is recorded privately in
`ref/matrix/analysis/matrix90/2026-11-29-prong-style-native.md`. The focused
synthetic inspection fixture passed; desktop presentation and actual Prong-style
reconstruction remain open.

A later native trace established that middle-option values 4, 6 and 8
produce four type-30 angle records for the one-stone branch. The inspection
panel now draws these as a labelled schematic; it is not a reconstructed
setting. The focused synthetic fixture passed for value 4 and the four
angles. Actual site coordinates, cap geometry, other options, visual desktop
checks and committed Prong-style application remain open.

Section follow-up: the native section constructor traces separate top and
bottom radii, cap height and total height. LAMYNUS now calculates these as typed
inspection intermediates, and fixes the previous misleading “base diameter”
label to “top diameter”. The stored taper is shown as a percentage because
the traced section formula divides it by 100, despite some local descriptions
calling it degrees. One synthetic exchange fixture passed for the decoded
section and rejection of zero bottom radius. The updated app presentation has
not yet been checked; this does not reconstruct the NURBS surface or enable
Prong-style Apply.

Local surface follow-up: the traced constructor's 9 × 9 rational control net
is represented as an LAMYNUS NURBS surface and sampled for an inspection thumbnail.
One exchange fixture passed boundary evaluations. This is a local pre-placement
surface, with no boolean or Apply; Matrix-output and desktop comparisons remain
open. The related synthetic app inspection fixture passed and confirms the
sampled grid is available to the panel; it does not verify actual pixels.

Viewport preview follow-up: LAMYNUS now samples the local surface as a closed mesh
and, for one unmodified procedural round mesh gem, stages four non-committable
preview occurrences using the traced angles and radial nudge intermediate.
Nonzero rotation and known variable-radius interpolation are refused. The
preview is approximate: final native transform, other source types and desktop
appearance remain unverified, and Apply stays disabled. The synthetic fixture
passed for four preview placements and Apply refusal before the final rotation
and interpolation guards were added; those guards await verification.

The preview now also accepts one unmodified procedural round Gem Loader
B-rep after comparing its source with a freshly rebuilt B-rep from the record,
using the existing Object-on-Curve prong verification service. A targeted
fixture passed for one Loader B-rep, including four staged preview objects,
Apply refusal and unchanged document. The synthetic B-rep fixture includes
zero rotation; tilted/interpolated styles, modified B-reps, desktop pixels and
native placement parity remain open. The preview is still non-committable.

Apply follow-up: the supported single-round-gem case can now commit four
sampled mesh prongs in one transaction. Each records the gem ID, feature ID,
source digest and section/placement inputs; the feature is discoverable after
reopening and protected from Gem Control edits that would orphan it. The UI
labels this a sampled approximation. Two targeted synthetic app fixtures
passed for mesh and Loader B-rep targets, including stale style refusal, Apply
and one Undo; the mesh fixture also checks save/reopen and grouped feature
identity. Imported Prong Match/Save replay, native frame parity, tilted and
interpolated styles, arbitrary sources and desktop remain open. This supersedes
the preceding statements that this narrow preview cannot be committed.

Imported Prong Match follow-up: the linked four-body feature is now available
to Match. Before replay, LAMYNUS verifies the source gem, each body's stored recipe,
angle, placement and sampled mesh; it stages all target bodies atomically and
tracks the source stamps. The focused synthetic mesh fixture passed after
save/reopen, matching onto a smaller round gem, Undo and refusal of a moved
source prong. The shape remains a sampled approximation; B-rep Match, locked
source layers, Save Style replay, desktop and Matrix parity remain unverified.

Imported Prong Save/Load follow-up: a validated linked four-prong feature can
be saved as a user-created `.lamstyle` recipe with numeric section/nudge values
and a source digest. The original `.mss` and its images are not embedded or
distributed. Loading stages the same sampled approximation for compatible
round gems and labels it accordingly. The focused synthetic fixture passed
save, load onto a smaller mesh gem, stale style-file refusal, Apply and Undo;
it also covers the previous Match and source-change checks. It does not prove
Matrix geometry parity, B-rep style replay or desktop behavior. These recipes
are source-derived; format conversion does not establish ownership of inputs.

Prong tilt follow-up: the imported one-gem sampled recipe now retains the
stored rotation, applies a radial-axis tilt around each prong base and
preserves it through Match and user `.lamstyle` Save/Load. A focused synthetic
fixture passed a -10° preview, Match, style save/load and Undo, checking the
resulting axes. Older stored recipes without rotation default to zero. This is
based on a traced native transform but is not yet a Matrix desktop comparison;
other layouts and interpolation remain open.

The one-stone type-30 trace now identifies a native radial-placement
intermediate containing `(stored nudge / 100) × prong radius`. The panel also
lists that stored percentage, without applying it; the added assertion has not
yet been run. Point-frame meaning, final position and cap geometry remain
unverified, so the trace does not establish equivalence to LAMYNUS's prongs.

Single-gem size-range follow-up: native builder `0x1801c27a0` computes the
minimum and maximum from the selected gems, then supplies that range to the
prong placement code. For one gem both bounds coincide, so the large section
is used without interpolation even when a style contains differing stored
small and large values. LAMYNUS no longer rejects that single-gem case. The
focused synthetic import/preview/Match/Save/Load test passed with distinct
stored bounds and radii. Multiple-gem interpolation and visual parity remain
unverified; the imported geometry is still a sampled approximation.

Additional one-gem Prong layouts: the type-30 switch trace now supports
selected two-, three-, four- and six-position layouts, including the installed
single- and two-prong styles. The linked bodies and user-created `.lamstyle`
recipe retain their angles through Match and Save/Load; older four-position
payloads without the field default to the previous layout. One focused
synthetic integration test passed for four, two, three and six positions,
covering preview, Apply, archive reopen, Match, style Save/Load, angles and
Undo. The native trace and test do not prove viewport appearance, Matrix
geometry parity or multi-gem/shared-prong behavior. Middle option 9 is not
enabled because its native branch appears to emit duplicate sites.

The remaining traced Middle 10 / End 13 branch adds the six-site sequence
30, 90, 150, 210, 270 and 330 degrees. The focused integration fixture passed
that sequence as well, and also removed the angles field from a four-prong
document payload to verify Match can read the previous payload format. It did
not separately exercise an older `.lamstyle` file without that field.

The sampled single-gem Prong recipe can now be staged independently for several
rigid round gems of equal diameter in one operation; each output retains its
own linked feature and the whole operation undoes together. The focused
`load_matrix_prong_inspects_fields` integration test passed with two translated
equal-size gems and the existing layout cases. Different diameters still require
the unverified native interpolation, and independently repeated single-gem
layouts do not establish Matrix multi-gem or shared-prong parity.

For selected round gems of different diameters, the imported Prong path now
interpolates stored small/large radius and height over the selected size range;
equal-size selections retain the large section. It stages each supported
one-gem layout independently and commits all targets together. The focused
synthetic integration fixture passed three sizes, checked each interpolated
section, applied them and undid the group. Native shared-prong layouts, the
exact measurement and interpolation threshold, desktop behavior and Matrix
geometry parity remain unverified. This supersedes the prior refusal of
different diameters, not the caveat about multi-gem layout parity.

Subsequent native dispatch tracing narrows the multi-target path: Middle option
10 repeats the one-gem layout, while other options use different shared-prong
generators. Applying the latter to multiple gems is now refused with an explicit
inspection message, rather than silently substituting independent layouts. The
focused synthetic fixture passed supported option 10 on equal and varying
sizes and refusal of a shared-prong option. This supersedes the broader
multi-target applicability stated above; the other native branches still need
geometry and desktop verification.

For supported option-10 round gems, interpolation now uses the girdle radius
as the selected-size measure, matching the traced native center-to-boundary
distance; the 0.001 threshold therefore applies to radius rather than diameter.
The focused synthetic integration fixture passed an additional near-equal-size
case. This remains limited to verified procedural round sources; general native
measurement, shared layout geometry and desktop parity remain open.

Imported option-10 Prong preview now groups targets with identical derived
sections before sampling the local surface, so each distinct section is sampled
once per recomputation. Each target still receives its own linked bodies. The
focused synthetic import test passed equal-size and mixed-size targets, Apply
and Undo; it did not benchmark elapsed time or establish GPU performance.

When a Prong archive cannot be applied, the inspector now shows the specific
validation reason rather than only a generic unavailable message. The focused
synthetic fixture passed a mixed-size archive missing the small-height field:
it reports the missing section field, leaves no partial preview, refuses Apply
and preserves the document. Desktop presentation remains unverified.

Load Style now offers an explicit add/remove-target step after the first gem is
selected. Viewport selection reflects the target list, preview is recomputed
for each change, and Enter or Done finishes selection before Apply. One focused
integration test passed for the LAMYNUS Round Bezel preset, covering add, remove,
selection state, both targets' linked results and one-step Undo. The same
selection route feeds imported styles, but multi-target `.mss` desktop input
and Matrix behavior have not been separately verified.

Selection-performance follow-up: while adding or removing targets, the old
preview is cleared and only selection feedback is updated. Done or Enter
rebuilds the selected style once for the final target list, rather than
rebuilding after every click. The focused target-selection fixture passed,
including Apply/Undo; `cargo check -p lamynus-app -j 2` passed after the UI change.
No desktop timing measurement was made. This supersedes the previous sentence
that described rebuilding the preview on each selection change.
# LAMYNUS-authored oval presets follow-up

The distributed LAMYNUS style resources now include independent oval Bezel,
Scallop and Head recipes, based on LAMYNUS-authored round recipe parameters. The
style panel offers oval-specific icons and disables presets for a mismatched
gem shape. The focused `authored_oval_setting_presets_preview_apply_and_undo`
integration test passed for all three recipes. This does not establish Matrix
style parity or desktop visual acceptance.

## Offline Matrix style conversion — 2026-11-29

The offline converter processed 443 local Matrix default `.mss` files and
verified each converted archive by reconstructing its source bytes. The
result is staged in ignored local `Resources/user-converted-styles/Matrix90-20261129`.
This verifies file conversion only: the converted data retains its original
provenance, most builder mappings are not yet implemented, and these files are
not included in an installer. Renaming or encoding the original data does not
by itself establish rights to redistribute it. Do not represent this as 443
usable or independently authored LAMYNUS presets.

The local converted inventory contains 325 Head, 35 Bezel and 9 Prong files;
the `GemOnCurve` and `Pave` directories contain no `.mss` files. Their absence
is not evidence that Matrix has no built-in styles: other resources or code may
provide them. The 443 converted files therefore cannot by themselves provide
Gem on Curve or Pavé style presets. No mapping or runtime behavior was tested
by this inventory.

The standalone packager now accepts `--local-style-dir` for an explicitly
supplied private `.lamstyle` tree and includes those files in its runtime manifest;
public CI rejects this option. The packaging fixture passed for nested `.lamstyle`
files and confirmed that a `.mss` sibling is excluded. No installation package
has been built with the local set, and inclusion does not imply that all style
families can be applied. Converted data retains the source rights.
The Windows standalone build script now forwards its `-LocalStyleDir` argument
to that packaging option. Eight packager unit tests passed. No current release
binary was present in `L:/lamynus-target/release`, so older build-path records are
not evidence of an up-to-date package; the full release build remains pending.

Follow-up: a private standalone build completed at
`L:/lamynus-gems-private-20261129-r4/packages/Lamynus-0.3.6-202610211407-Standalone-Windows-x64.zip`.
The ZIP integrity check passed and both the archive and its manifest contain 443
local `.lamstyle` files. Its receipt explicitly says `tests_executed: false`.
This is an uninstalled private package, not a public release or proof that the
application can apply every style. The source-derived data retains its rights.
Earlier attempts failed due to process Git configuration and the default
PowerShell environment; the successful build used PowerShell 7 and avoids
reinitializing an already active x64 MSVC environment for native exchange.

After that package was built, the style file picker was changed to start in
`Resources/user-converted-styles` next to the executable when its previously
chosen file is absent. It preserves an existing chosen path and also works
when the program is launched from another working directory. `cargo check -p
lamynus-app --lib -j 2` passed (`L:/lamynus-style-picker-check.log`); this change has
not been installed or checked in the native picker, and the ZIP above does not
contain it.

While Load Style target selection is active, choosing another LAMYNUS preset or a
listed `.lamstyle` style now records the choice and clears the old preview. The
preview is built after target selection is finished. The focused
`load_style_can_add_and_remove_targets_after_opening` fixture passed preset
switching, deferred preview, Apply and Undo. The listed-file path and desktop
interaction have not been separately verified.

Style-panel frame follow-up: the panel now snapshots its control state without
cloning staged preview entities or their meshes; it reads the selected thumbnail
from the live staged geometry. Matrix inspection and Bezel preview data use
shared immutable ownership across session and panel snapshots. The focused
egui tests for the staged thumbnail, stale-source suppression and cancellation,
and the Matrix profile thumbnail passed. The preset-disabled test was updated
to match the disabled control. No desktop timing or GPU benchmark was made;
initial geometry generation and drawing the thumbnail still have CPU costs.

## Multi-part setting thumbnail — implementation pending validation

The selected setting thumbnail now gathers retained B-rep display edges and
mesh edges from all linked setting bodies into one shared top-view frame. This
allows mixed and multi-body settings to appear together instead of omitting
B-reps when more than one body is present. Sampling is bounded per body; it
does not change the stored geometry. `cargo check -p lamynus-app --lib -j 2`
passed with `L:/lamynus-target` before a subsequent change from prefix sampling to
evenly spaced sampling; that final sampling change has not been compiled or
tested. Sampled lines are not a complete wireframe or a Matrix parity claim.
Include mixed and multi-B-rep selections in the final UI validation.
