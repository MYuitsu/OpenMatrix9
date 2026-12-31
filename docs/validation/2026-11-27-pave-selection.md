# Auto and Manual Pavé surface selection

## Surface UV domain and trim tolerance (2026-11-29)

New Auto and Manual sessions initialize the default start at the selected
surface's actual UV-domain midpoint. Selecting a different source and Reset do
the same; reselecting the same source retains its current start, and a stored
Pavé feature retains its recorded parameters. The planar girdle/trim segment
test now uses separate linear and orientation error bounds derived from the
local edge differences and coordinate precision, rather than squaring the
absolute UV origin. Uncertain or non-finite intersections remain conservative.

On the same planar geometry with a polygon hole, Auto and Manual previews at
UV origins 0 and ±1,000,000 produce the same station count and world points to
1e-6. Fixtures exercise selecting before and after opening, source replacement,
same-source reselection, Reset, preview transforms, mesh commit and Undo; Auto also saves and reopens
the shifted-domain result, retaining its start and stones. The full default
OCCT Pavé panel suite passed 46 tests; the expanded ±origin case passed again
separately (`L:/lamynus-gems-desktop-20261128/pave-uv-offset-both-20261129.log`).
These checks do not establish arbitrary reparameterizations, curved-surface
footprint containment, exact trim curves, desktop/GPU or Matrix parity.

Auto and Manual Pavé can open before a surface is selected. The session
keeps parameters while the viewport picker waits, previews after a NURBS
surface is chosen, and checks its source stamp before Apply. A new surface
can replace a preselected one. The Matrix F6 forms
`_gvPaveDialog Surface` and `_gvPaveDialog _Surface` keep the picker step
and use the same controller as the menu and CMD entry points.

Windows MSVC with `CARGO_TARGET_DIR=L:/lamynus-target` and `-j 2`:

- `cargo test -p lamynus-app --no-default-features --test gem_pave_panel`
  passed 16 tests, including select-after-open, source replacement, preview,
  commit and one-step Undo.
- `cargo test -p lamynus-app --no-default-features --test f6_context` passed
  33 tests. The surface picker route covers both original macro spellings and
  rejects an unknown suffix.
- The public source audit reported 16,330 source files and zero errors.
  `git diff --check` passed.

These tests use the controller and F6 resolver without OCCT or an actual
desktop click. Multi-face B-rep/trimmed-surface picking, Matrix 9 comparison,
add-on configuration and the complete Auto/Manual Pavé option set remain
open. UI placement and dock behavior have not been visually certified.

## Trimmed NURBS surface centers

The Auto and Manual sessions now carry the selected surface's bounded trim
metadata through selection before or after opening. Preview and commit exclude
station centers outside the outer polygon, inside a hole, or ambiguous on a
trim edge. A reversed trim flips the preview and committed stone frame. On
feature refresh, stored UVs no longer inside the trim become conflicts and
Apply refuses rather than removing their stones; an empty plan also refuses
Apply. The untrimmed source remains unchanged.

On degree-one affine NURBS patches with equal weights, the generated girdle
polyline is projected into UV and checked against outer and inner trim loops.
This also rejects a hole enclosed by the girdle. Other surfaces currently use
only the center classification; the affine test uses numerical tolerances and
does not enforce the requested border distance or certify continuous curves.

With `CARGO_TARGET_DIR=L:/lamynus-target`, `-j 2` and no default features,
the application Pavé panel suite passed 18/18 cases. Auto and Manual tests
use a planar NURBS surface with a rectangular hole and reversed trim, checking
preview UVs/frames, committed UVs, refresh and Undo; another checks refusal
after a new hole covers stored UVs. A separate helper test checks a girdle
crossing the outer edge, crossing a hole, enclosing a hole, and one clear case.
The fixture also checks the world-preview transforms and generated girdle points
against the trim; this is not an actual GPU or desktop rendering test.
The affine helper also passed a translated vertical-plane case with reversed
orientation; this does not establish every placement or nonlinear surface.
The public source audit reported zero errors. True boundary-aware packing,
spacing to edges, B-rep face selection, curved face/trim variants, desktop/GPU
and Matrix parity remain open. The earlier OCCT suite, built before the girdle
change, finished 9/18 passing and 9 failing with `Budget("points")` after
770 seconds. It does not verify the latest code.

Manual Pavé's `Count` is treated as an exact requested quantity. The command
now rejects negative, fractional, non-finite and over-limit values, and keeps
the session and document unchanged when fewer stations fit than requested.
Zero continues to select region fill. The 19-case no-default-features panel
suite covers an unachievable count followed by a valid retry.

For one Apply, Auto/Manual Pavé, Pavé Sphere and Gem Springs now reuse an
immutable B-rep source when the complete gemstone specifications are equal.
Every stone still gets its own entity, gem record and placement. With OCCT,
the 24-stone sphere fixture passed, including source sharing, distinct gem IDs,
preview placements and Undo/Redo, in 106.97 seconds. This does not establish
sharing after archive reopen. The OCCT Auto Pavé reproducer still failed with
`Budget("points")` after source reuse, in 75.64 seconds. Instrumentation isolated
the error to candidate-scene construction. Scene capture now shares a local
display buffer for objects with the same in-process canonical B-rep identity;
each object retains its own transform, source stamp and picking pin. The same
Auto Pavé reproducer then passed with OCCT in 15.27 seconds. A scene fixture
with a three-point quota checks same-source sharing, independent-source quota,
per-object transforms and picking pins; it passed, as did seven subobject-pick
tests. A per-root remesh fixture verifies that replacing one shared buffer leaves
the other root's buffer and both picking pins intact. This does not establish GPU
output or general remesh behavior.

The broader `lamynus-scene --test instance_admission` run failed four of nine
checks: an external CPU-cache reservation was 472 bytes rather than the
fixtures' expected zero. The same four failures reproduced with the buffer-key
changes temporarily disabled and the previous tuple key restored. This is a
separate unresolved baseline; neither the failure nor its cause is attributed
to B-rep buffer sharing. The full OCCT Pavé panel suite then passed 19/20; its
remaining failure reconstructed a Controller from a raw document clone without
its B-rep representation store. The fixture now uses mesh stones for that
clone-and-change-trim scenario; this exercises trim conflict behavior but is
not evidence of B-rep archive reopening. The subsequent full OCCT Pavé panel
suite passed 20/20 in 145.47 seconds with two test threads.
`lamynus-scene --lib --no-run` also currently fails to compile its existing unit
tests with 20 errors including old `Brep` versus `CanonicalBrep` API usage;
the successful scene checks above are integration tests, not that unit suite.

On 2026-11-28 Pavé Refresh was changed to use each child's current GemRecord
specification before testing its footprint against trim; missing child records
are refused. It captures child source stamps, so Apply refuses changes made
after Refresh. The existing recipe format is unchanged. Fixtures cover a
different child size, deletion followed by `.lamx` reopen and Refresh, a small
stone near a planar trim boundary, and a child moved after preview. The full
no-default-feature panel passed 34/34 before the additional trim fixture, which
also passed separately; the OCCT `refresh` filter passed 4/4 and the added trim
fixture passed separately. The footprint test remains limited to affine planar
NURBS. Springs updates Pavé UVs and a per-gem relative frame when the selected
surface owns the recipe and the preview center projects within document
tolerance. It does not yet synchronize positions or orientation with another
owner; general curved surface deformation and 3DM roundtrip remain unverified.

## Sampled curved trim footprints

For non-periodic curved NURBS, Pavé and rigid Gem Flow now locally project
two samples per girdle-polyline edge to the source surface, starting from the
station's tangent frame. The resulting UV polygon is checked for trim crossings
and enclosed holes; singular or non-convergent projections are rejected. This
is a bounded local approximation, not a proof of the globally nearest point or
of the entire continuous footprint. A follow-up unwraps geometrically closed
axes when the outer trim is exactly the full UV rectangle, and checks translated
copies of holes across the seam. Other periodic trim configurations still use
the older center-only check. Requested border spacing, arbitrary
reparameterizations and Matrix parity remain open.

An OCCT-default controller fixture on a non-periodic cylindrical NURBS checks
both Auto and Manual Pavé: clear interior stones remain; a stone whose center is
outside a small hole but whose girdle encloses it is removed; mesh Apply and Undo
work; and Refresh flags that stone when the hole is added after placement. A
separate Gem Flow fixture checks linked and standalone gems against an empty
trim and the hole, including refusal without commit and Undo. These fixtures do
not exercise native B-rep faces, GPU, desktop input or actual polygon-edge
clearance between stones. The focused tests passed.
The complete default-feature Pavé panel target passed 47 tests; the Gem
Placement `flow` filter passed 25 tests with one ignored. Before the extra
curved Flow fixture, the complete Gem Placement target passed 212 with six
ignored after the shared helper change.

Seam follow-up: closed-cylinder Flow initially failed because the shared
closest-surface search started at one end of the seam and clamped there. It
now also refines from coincident opposite seam parameters. Core tests cover
four points on either side of the clamped cylinder seam; application fixtures
cover clear stones and holes across the seam for Auto/Manual Pavé and linked
and unlinked rigid Flow. The UV footprint remains sampled; exact continuous
containment, nonrectangular periodic trims, other surfaces and desktop/GPU
behavior are not established by these fixtures.
The default-feature application targets passed 48 Pavé tests and 213 Gem
Placement tests (six ignored); the core curve/surface target passed 35 and
the core Gem Placement target passed 42.

## Pavé relaxation direction

The UV relaxation pair update previously had its signs reversed: one iteration
on a planar fixture moved centres 0.6 mm apart to 0.4 mm apart. The pair now
moves apart. Explicit seed UVs remain fixed and only the other station moves;
a coincident free station gets a deterministic separation direction. Core
fixtures cover both a nearby and a coincident seed. An application fixture for
Auto and Manual checks the unchanged seed, measured preview positions, matching
committed mesh placements and one-step Undo. Relaxation can move a free station
outside an existing user-supplied edge curve, so the candidate list is clipped
again before surface stations are evaluated; the existing closed-edge and
attractor application fixture failed before this follow-up and passed after it.
The core Pavé target passed 17 tests and the default-feature application Pavé
target passed 49 tests. The iterative UV solver still does not prove minimum physical girdle
clearance for every curved surface, boundary, pair of locked seeds or seam;
Matrix behavior and desktop/GPU interaction have not been compared.

The relaxation pass now also uses the shortest UV displacement across a
geometrically closed seam and wraps moved coordinates back into the surface
domain. A cylinder fixture previously left two centres approximately 0.343 mm
apart unchanged; it now increases their separation while preserving the seed.
The fixture also checks a station pushed across the seam. Auto/Manual app
fixtures compare preview transforms to committed mesh placements and Undo.
The complete core Pavé suite passed 18 tests and the application Pavé suite
passed 50 tests with the default features.
This remains a local metric approximation: it does not guarantee the requested
physical girdle gap, solve seed/seed conflicts, or prove behavior on arbitrary
closed surfaces, trims or desktop/GPU. At that point the independent
domain-margin rule around the seam was still present; see the follow-up below.

Follow-up: on a geometrically closed axis the domain seam no longer acts as a
margin or as an edge for sizing/taper, including HexReverse; an open cylinder
end still uses the requested margin. Generated lattice stations exactly on
both parameter ends are merged so the same seam point is not emitted twice.
Core fixtures cover the seam margin, sizing for Hex and HexReverse, the real
end border and an exact seam duplicate. Controller fixtures cover Auto and
Manual preview/mesh Apply/Undo. A later follow-up also canonicalizes a candidate
within 64 floating-point epsilons of a seam only when evaluating the source
surface confirms it lies within 1e-9 mm of the canonical point. It checks a
near-seam rounding case and, on a UV domain shifted by 1,000,000, retains two
source points that are numerically close in UV but more than 1e-9 mm apart.
Other near-seam duplicate configurations, closed trim edges, arbitrary closed
surfaces and physical girdle gaps remain open.
After this numeric follow-up the complete core Pavé suite passed 21 tests and
the default-feature application Pavé suite passed 52 tests.
When the source has a full-domain rectangular trim, an exact centre at the
closed seam is accepted in both preview and Refresh, unless it lies in or on a
trim hole. The expanded Auto/Manual fixture verifies preview, Apply, Refresh,
Cancel and Undo; another fixture checks a hole touching the seam. The complete
core Pavé target passed 20 tests; default-feature app targets passed 52 Pavé
and 213 Gem Placement tests, with six Gem Placement tests ignored.
