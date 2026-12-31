# Gem Control direction groundwork

Pavé Prong source groundwork (2026-11-29): the live plan now uses the selected
document occurrence IDs consistently for single, shared and center sites;
committed prong meshes record those source occurrences, builder parameters and
optional surface. The two-gem integration fixture passed source IDs for shared
and unshared sites, recorded metadata, preview/commit equality and Undo. Azure
preview records its selected occurrence ID as well. Gem Control currently
refuses a gem with these recorded Pavé prongs rather than silently moving the
gem alone. Automatic prong recomputation, old unrecorded prongs, save/reopen,
clipboard remapping, desktop and Matrix parity remain open; this metadata is
provenance, not a History link.

Copy/Paste follow-up: a recorded Pavé prong can be copied with all its source
occurrences and optional surface, and paste remaps those references to the
copied objects. Explicit clipboard selections missing dependencies are refused;
Job Bag dependency closure includes them. A focused two-gem shared-prong
fixture passed missing-source refusal, Job Bag closure, remapping and Undo.
The fixture did not cover surface-backed or nested-instance copying, desktop,
or moving the copied objects after paste. Automatic prong following is still
unimplemented.

Prong frame groundwork: new Pavé prongs record each source occurrence's frame
and the original body placement. A core helper computes the resulting body
placement when every source undergoes the same rigid transform, while refusing
different transforms, reflection and scaling. The focused core fixture passed
a shared two-gem rotation/translation, extension round-trip, divergent motion,
scaling and the older frame-free payload. `cargo check -p lamynus-app -j 2` passed.
This helper is not yet connected to Gem Control, preview or History; divergent
shared-prong motion needs a contact-layout rebuild. No desktop or Matrix
comparison was performed.

Prong History groundwork: a placement-only producer now reads the recorded
source frames and current source snapshots, with portable and OCCT registry
entries and archive replay registration. The output cache hash includes the
prong provenance and invalidates older hash entries. Two core integration tests
passed the common rigid transform, producer output, rejection of divergent
motion, provenance cache change and legacy payload handling. The Gem Control
viewport now checks guide, gem and Pavé owner stamps before drawing staged
frames; Apply uses the same freshness predicate. `cargo check -p lamynus-app -j 2`
passed before the final cache-hash-only edit. There is not yet a History recipe
created for a prong and this producer is not wired into Gem Control; viewport
interaction, dependent History transaction, save/reopen and Matrix behavior are
not verified.

Prong recipe creation: when History recording is on, newly committed Pavé
prongs now receive a `PaveProngFollowHistory` recipe with their source
occurrences. The background dependent-edit routing also recognizes that
command. The focused Pavé Prong fixture passed creation of the recipes alongside
the recorded source metadata, preview/commit identity and Undo. This does not
yet wire Gem Control's own Apply/preview to those prongs or prove a dependent
worker rebuild, save/reopen, History-off behavior or clipboard after recipe
creation. The producer still refuses differing motions of shared sources.

Gem Control now stages recorded Pavé prong placements with its gem frames,
draws their preview and commits both in the same transaction. It refreshes the
existing prong recipe stamps and published results, and validates all prong and
gem sources before Apply. A focused controller fixture passed one gem with
unshared prongs through preview/commit, Undo/Redo, a second control edit, moving
the guide through the dependent History worker, and Undo of that move. The
shared-prong clipboard fixture also passed again with recipes present. Shared
sources must currently have the same rigid motion; differing source motion,
surface-backed interaction, History-off, old prongs without frames, reopen and
desktop presentation remain unverified or unsupported. The viewport drawing
code was compiled but was not inspected in a desktop run.

Shared-prong follow-up: newly created Pavé prongs also retain the effective gem
specifications and occurrence frames. If source motions differ, the same LAMYNUS
contact solver is rerun for the participants and the recorded body is placed
at the new shared/center site; lost or ambiguous contact is refused. The core
fixture passed a two-round-gem separation and a lost-contact case, and the app
fixture passed preview placement, Apply and Undo when two round gems point in
different directions. This supersedes the same-motion limitation for those
fixtures. The solver is still an approximation, checks only the participating
gems, and has not established Matrix parity, other nearby-stone clearances,
re-projection of the prong base onto a curved surface, altered source gem
geometry, nested-definition changes, History replay for divergent motions or
desktop appearance. Older records without effective gem geometry continue to
require common rigid motion.

Source-change guard: new prong payloads retain the unscaled gem specifications.
Gem Control checks the current record and effective occurrence frame against
them before staging; the History producer checks direct-gem records before
replay. The core fixture passed refusal after a source specification change;
the existing two-round shared-prong and single-gem History controller fixtures
passed after the change. The tolerance for effective scale allows floating-point
rotation noise. This detects a change rather than rebuilding a prong for the
new size. History replay for instance definitions is explicitly unsupported
until their dependencies can be verified; older payloads without the original
specifications also cannot use this follow path. Arbitrary edits to a mesh while
leaving its gem record unchanged, changed surfaces, and desktop remain open.

Resize follow-up: direct-gem History replay now re-evaluates an unshared
prong's original radial direction on the current girdle, and recomputes a
shared site's contact using current gem specifications. A core fixture checked
2 mm to 3 mm for an unshared prong and an independently resized shared source;
an app fixture changed a 2 mm round gem to 3 mm through the dependent History
transaction, checked each unshared site's radius and one-step Undo. This
supersedes the preceding statement that all size changes are refused. Center
prongs whose body dimensions change still require body rebuilding; instance
definition replay, clearance to nonparticipants, changed surfaces, desktop and
Matrix equivalence remain open. Arbitrary geometry edits that leave the gem
record unchanged are not detected by this check.

Center-prong resize: new Pavé prongs retain their signed base depth. A center
prong's producer rebuilds its sampled body for the current three gem sizes and
places it at the recalculated contact. Dependent History can now publish
geometry and placement with one source revision through a combined mutation.
A transaction fixture passed combined geometry/placement, extension update,
conflict rejection, Undo and Redo. The center-prong core fixture and an app
fixture passed changing one of three round gems, rebuilding body and pose in
one History transaction and Undo. This supersedes the center-body refusal for
new records with base data. The original base depth is retained rather than
reprojected onto a changed or curved surface; older records without base data,
nearby stones, nested instances, viewport pixels, desktop, and Matrix parity
remain open. The general combined mutation was not validated for every geometry
type or every caller.

Surface-backed prong follow-up: newly created prong recipes now bind the source
surface. The OCCT History producer intersects the updated prong axis with the
source surface, checks the trim, and rebuilds the base at the resolved height;
Gem Control uses the same producer for its staged mesh and commits that mesh
with the staged placement. A focused application fixture passed a tilted gem
over a plane, preview/commit mesh equality, a later surface move, a numerical
base-depth check, and Undo. `cargo check -p lamynus-app -j 2` passed. This does not
yet establish curved/trimmed cases, multiple intersections, nested-definition
replay, old recipes lacking the surface input, desktop performance or Matrix
equivalence. The portable producer refuses surface replay without a host that
performs this projection; it does not substitute a display mesh.

The Matrix 8 manual describes controlling the culet and North using point or
curve objects, reversing each direction with Z or X, and updating the gems when
a control object moves. The existing LAMYNUS Gem Control session edits gem
attributes and does not yet implement that workflow.

LAMYNUS now has pure geometry functions to resolve a world-space direction toward a
placed point or the closest point on a placed curve, or along a placed curve's
tangent, and to orient a rigid gem frame while keeping its girdle centre fixed.
Focused core tests cover point and line targets, tangent and reversed direction,
degenerate guides, incompatible North direction and a non-rigid frame.

The edit session now exposes a staged guide API. A point or curve can drive
each direction; committing the planned frames uses one Undo transaction and
checks both gem and guide source stamps. A controller test verifies preview
staging, Apply, Undo/Redo, and refusal when a guide moves before Apply. The
viewport code draws mesh previews and culet/North arrows, but this presentation
has not yet been exercised in a desktop test. Gems with placement links are
currently refused so that directional edits do not silently invalidate them.

The dock panel and viewport selection code now allow selecting gems and Culet
or North guides after opening, changing guide direction and using curve
tangents. The panel also routes X/Z direction keys when the workspace has
keyboard focus. A headless egui test verifies mounting before selection, and a
controller test exercises selecting a gem and guide after opening and applying.
Those tests do not prove pointer picking or keyboard behavior in the desktop.
The pure `GemControlRecipe` stores guide identities, modes and a fixed reference
frame and resolves them against current document geometry. Its core test moves
a guide away and back and verifies that the frame returns without cumulative
rotation, and also exercises serialization and a missing guide. The existing
History rebuild output can now optionally publish placement alongside geometry;
invalid placement rolls back the output, and placement participates in the
versioned cache hash. A dependent-history transaction test with a test producer
verifies that a source edit and a placement-only dependent update commit in one
transaction and survive Undo/Redo. The producer and dependent transaction suites
passed 15/15. Simultaneously changing both geometry and placement is explicitly
refused by this handoff until it can publish both with consistent revisions.
The Gem Control producer is registered in the portable and OCCT History
registries. It reads a snapshot of the existing gem and the current guide
snapshots, keeps the source geometry, and emits the new placement. A focused
test verifies recomputation as a point guide moves away and back, without
changing geometry. Apply records one recipe per controlled gem when History
recording is enabled. A headless workbench test saves and reopens the document,
then moves the point guide by numeric transform and gumball; the gem follows and
the combined changes Undo/Redo. LAMYNUS's archive open paths now explicitly register
this replay module, while unregistered modules remain unresolved. Other guide
editing routes, History disabled/re-enabled, prong updates, other linked gems,
curved and transformed guide coverage, desktop behavior, and Matrix parity
remain open.

Gem Control checks the gem's placement/frame extensions and Pavé host records
before staging and again at Apply. It refuses unrelated or unavailable History
owners and linked settings. For a Pavé child without a frame, it derives a
surface-relative frame from the unique host and stored UV after checking trim
and position. A focused test covers frame creation, Undo and refusal when the
host changes after preview. Curve-linked stones and settings remain unsupported.

A gem already owned by a clean, unlocked Gem Control recipe can be edited again:
the panel restores the recorded guides, and Apply updates the existing recipe
and published result in the same transaction. Tests cover reversing a guide,
preserving the owner through Undo/Redo, and retargeting to another guide followed
by a source move through the workbench History worker. Mixed owners and desktop
interaction are not established by these tests.

For a Pavé child which already has a `PaveGemFrame`, the core now has a
`with_pose` operation that preserves the surface-relative basis while replacing
the recorded rigid pose. It rejects stale, scaled and reflected frames. The
core test verifies reconstruction, extension serialization and reversing the
change. The History producer can now update an existing Pavé frame together
with the placement, and dependent transactions carry both changes through
Undo/Redo. Cache validation tracks output attribute revisions and the frame
payload, so edited metadata does not produce a stale cache hit. These paths are
covered by core producer and transaction tests. Gem Control now creates or
updates the frame at Apply. An app integration test controls two generated
Pavé children, runs Refresh, moves the host and refreshes again, checks the
guide-directed orientation and clean recipes, and exercises Undo. The complete
Pavé panel suite passed 43/43 before the two-child extension; the expanded
focused test also passed. A headless workbench test then moves the guide after
Refresh, verifies that both controlled gems and their recorded frames update,
and checks Undo/Redo and a further Refresh. Prongs, B-rep and desktop operation
remain unverified.

Copy/Paste now remaps the guide IDs inside the serialized Gem Control recipe,
as well as the History input stamps. A controller test checks the new owner,
guide, Undo and Redo; a workbench-worker test moves the copied guide and checks
that the copied gem follows while the original remains unchanged. Other
clipboard dependency combinations remain to be tested.

Validation after these changes: `gem_edits` passed 46 tests with two local
fixtures initially ignored, and `gem_pave_panel` passed 43 tests. Both ignored
local-style inspection tests were then run explicitly and passed. They verify
inspection of selected Matrix style samples and a locally converted `.lamstyle`,
not general application compatibility with `.mss` files.
