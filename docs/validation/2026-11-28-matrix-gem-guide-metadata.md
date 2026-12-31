# Matrix gem guide metadata inspection

## Square Cushion, Octagon and Square Emerald guides

One local Diamond specimen each for Cushion Square and Octagon, and one
Diamond and one Simple specimen for Emerald Square, were evaluated in their
stored rational girdle curves. After bounding-box normalization, the largest
nearest angular deviation from LAMYNUS's rounded symmetric directions was below
0.2 degrees for these samples. LAMYNUS intersects those directions with its own
procedural girdle; no source asset is bundled and this comparison does not
establish identical positions, other sizes, group semantics or Matrix runtime.
A no-default-features integration fixture checked these four variants along
with four earlier Emerald cuts, including rotation, preview points and lines,
committed points and grouped Undo. Desktop and Matrix comparison remain open.

## Pear guides

One local Pear specimen per Diamond, Simple, Gem and Cabochon cut contains
12 candidate prong parameters. The local reference's long axis and pointed
end differ from LAMYNUS's orientation; the direction comparison rotates the
normalized coordinates to match LAMYNUS's negative-X tip. Rounded, symmetric
LAMYNUS directions are within two degrees of the candidate direction sets for
these four samples. This is not evidence of matching radial position, other
aspect ratios, group semantics or Matrix runtime behavior. A fixture checked
all four cuts on LAMYNUS's rotated girdle, the tip, grouped points/lines and Undo.
Desktop and exact geometry remain open.

## Emerald guides

One local Emerald specimen per Diamond, Simple, Gem and Cabochon cut contains
16 candidate prong parameters. Evaluating the stored rational curves and
normalizing by each sampled bounding box informed a rounded symmetric LAMYNUS
direction pattern. The largest nearest-direction deviation across these four
samples was under two degrees; radial position, aspect-ratio dependence and
Matrix runtime behavior remain unverified. The points use LAMYNUS's procedural
girdle, and the panel labels these guides approximate. A focused fixture
checked all four cuts, rotated positions on the LAMYNUS girdle, grouped guide
creation and Undo; the broader `prong_guides` selection passed five tests.
Heart and other unverified shapes remain refused.

## Princess guides (2026-11-29)

One local Princess specimen each for Diamond and Simple contains 16 candidate
prong parameters. After rational-curve evaluation and sampled bounding-box
normalization, the directions are within approximately 0.7 degrees of a
symmetrical rounded direction pattern; this is one sample per cut, not proof
of radial positions, group semantics, another aspect ratio or runtime behavior.
LAMYNUS now intersects its own approximate directions with its own procedural
Princess girdle for these two cuts. The UI explicitly labels the result
approximate; other Princess cuts and custom profiles remain unsupported.
The default-feature `prong_` integration selection passed 13 tests, including
rotated Princess preview, Scale, Offset, grouped points and lines, and Undo.
No live Matrix or desktop comparison was performed.

## Round guides across cuts (2026-11-29)

For the five locally installed Round files (Diamond, Simple, Gem, Cabochon and
Pearl), candidate `CPT0`–`CPT4`, prong parameter and group strings were
byte-identical across the five files. This local comparison does not publish the
data and does not verify every runtime behavior. LAMYNUS now permits the existing
approximate Round prong directions for all five cuts, using each LAMYNUS-generated
girdle. Oval remains restricted to Diamond and other shapes remain refused.
The panel identifies the guidance as approximate.

A default-OCCT integration fixture checked all five Round cuts: twelve preview
points lie on each generated girdle polygon, point and line families commit as
three groups, and one Undo removes them. The full Gem Placement integration
target passed 175 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/round-all-cuts-guides-suite-20261129.log`).
The sample comparison confirms shared metadata, not exact equality between
LAMYNUS's approximate points and Matrix9, native desktop interaction, imported
gem metadata, or prong guidance for the other shapes.

An additional local diagnostic evaluated the stored rational NURBS parameters
with SciPy and compared normalized XY directions as unordered sets with the
12 directions currently authored by LAMYNUS. Each of the five Round samples had a
maximum nearest-direction vector difference of approximately `7.45e-13`
(`L:/lamynus-gems-desktop-20261128/compare_round_guides.py`). This compares
directions only, uses the diagnostic candidate extraction, and is not an
independent verification of the object owner or of radial placement. The
generated Simple girdle, for example, is an eight-sided polygon, so the
corresponding LAMYNUS guide sits on that polygon rather than an exact circle.
Group interpretation, radial deviations, transforms, offsets and actual
Matrix runtime behavior remain open.

The same diagnostic estimated each Oval's center and aspect from 4,097 samples
of its stored rational curve. For Oval Diamond, the previous LAMYNUS direction set
had a maximum nearest-direction vector difference of `0.2611` (about 15°);
using common 30° rather than 60° auxiliary directions reduced it to `0.00749`
(about 0.43°) for that one local sample. LAMYNUS's Oval Diamond preview and
committed points now use the corrected common directions. Full default-OCCT Gem
Placement integration passed 175 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/oval-guides-direction-20261129.log`). This is
still approximate, compares directions rather than distances, and has not
been verified against a live Matrix9 session. The other Oval cuts have
different metadata and were not supported at that point.

LAMYNUS now offers approximate prong points and horizontal/vertical guide lines
for the Oval Simple, Gem and Cabochon cuts as well. Their auxiliary directions
use common 22.5° increments; comparison of one candidate local sample per cut
with independently evaluated rational curves found a maximum normalized
direction-vector difference of `0.00863` (about 0.50°). This does not compare
radial position, group interpretation, other aspect ratios or Matrix runtime.
The default-OCCT Gem Placement suite passed 176 tests with six ignored; the
fixture checks four Oval cuts, preview, grouped commit and Undo
(`L:/lamynus-gems-desktop-20261128/oval-all-cuts-guides-20261129.log`). Desktop and
exact geometry remain unverified.

The local decompilation `ref/matrix/decompiled-ui/Matrix/Utilities/GemBlock.cs`
reads `ProngPointCount`, indexed `ProngPoint` and `ProngPointLayer` entries
from `MatrixICGem`. The same code reconstructs a rational NURBS girdle from
`CPT0` through `CPT4`. `ProngPoint` is a curve parameter, not necessarily a
distance, angle, or normalized fraction of the LAMYNUS outline.

`python tools/inspect_matrix_gem_guides.py "C:/Program Files (x86)/Matrix90/Library/ICGems"`
scanned 57 installed files; all had internally consistent candidate fields.
Counts were 4 (one file), 12 (31), 14 (five), and 16 (20). Fifty-six files
used groups 1, 2 and 3; one used groups 1 and 2. The scanner checks domain,
array sizes, knot order, weights and indexed parameters; its two synthetic
unit tests also passed. It does not parse archive ownership or checksums, and
the values must not be treated as authenticated 3DM object metadata. No gem
geometry or table of proprietary positions was added to the source tree.

`lamynus_exchange::matrix_gem_metadata` now decodes the observed RhinoScript
object-user-data version, checks its CRC and identity, reconstructs the rational
curve and evaluates prong parameters in the original domain. With
`CARGO_TARGET_DIR=L:/lamynus-target`,
`cargo test -p lamynus-exchange --test matrix_gem_metadata -j 2 -- --include-ignored`
passed five tests. These include an independently authored rational
quarter-circle, malformed payload rejection and both a byte scan and a separate
openNURBS source inventory of all 57 local files. The latter identifies the
opaque user-data class and application UUID and returns the payload attached to
its owning object; all 766 prong parameters evaluated to finite points. The
ordinary source inventory for Round was identical to the previously built
native executable and did not expose payload data. This does not establish an
independent numeric oracle for the 766 points. Periodicity has not been
certified.

Before enabling Prong Points, Horizontal Lines and Vertical Lines, connect the
bounded native payload and decoder to LAMYNUS's imported object owner, establish
how Matrix selects groups and maps the result to its gem, and compare against
live Matrix9 for the different cuts and shapes. LAMYNUS needs an independent
implementation for generated gems and imported records. The diagnostic path
does not provide that implementation or establish UI parity.

Generated Round and Oval Diamond cases now have a `ProngPoints` toggle.
LAMYNUS intersects approximate normalized angular directions with its own generated girdle, then applies
the gem transform and the guide Offset/Scale. Preview uses those same points;
Apply inserts them as one group in a single undoable transaction. Other
shapes, cuts and custom profiles refuse this option rather than reuse these
patterns. In the inspected Oval reference one normalized angle was 30.42867°,
whereas the current LAMYNUS approximation uses 30°; exact parity remains open.
The UI labels the mode approximate. `cargo test -p lamynus-app --no-default-features --test
gem_placement -j 2` passed 28 tests including transformed preview, oval aspect,
offset, group insertion, Undo/Redo and unsupported-shape refusal.

Round/Oval Diamond now also offer horizontal radial and vertical axial prong
lines with separate lengths; the current LAMYNUS choice centers each line on its
site and initializes lengths to 1 mm. Their preview and committed geometry use
the same points and the two line families are grouped separately. These choices
are not yet confirmed as Matrix9's precise endpoints or defaults; the panel
labels the feature approximate. The same test command passed 29 cases after
adding a rotated-gem line length, axes, group and Undo/Redo check. Desktop
rendering, grouped selection, imported gem data and Matrix9 visual comparison
remain unverified.

The Gem Guides panel now presents graphical toggle tiles for profile, points,
horizontal and vertical lines, culet, north and information. An egui-only
test of the production illustration module passed with simulated pointer press
and release; it checks drawing primitives and click response, not the whole
panel or GPU output. `Matrix90.exe` and `MatrixStartup.exe` were attempted on
this machine, but neither exposed a targetable Matrix window, so no live Matrix
comparison is claimed.

An application-level egui dock test exposed that the List on Curve, Gem
Profile and Gem Guides panel keys were missing from `ToolPanel::ALL`. The
resulting registered section could not be recovered from its key; in debug
builds the first dock operation asserted. All three keys are now registered.
The new test opens Gem Guides on a selected round stone, moves its host right,
floating and left, verifies that preview and selection survive, and cancels
without inserting geometry. Separate key roundtrips cover all three panels.
With `--no-default-features -j 2`, `gem_placement`,
`dock_layout_persistence` and `gem_guide_art` passed 31, 9 and 1 tests
respectively. This uses programmatic dock operations and headless egui frames;
it does not demonstrate pointer dragging, a native desktop window or a video.
# Marquise direction sampling, 2026-11-29

The locally installed Diamond, Simple, Gem and Cabochon Marquise specimens each
contained 12 candidate prong parameters. A rational B-spline evaluation and
4,097-point sampled XY bounding box were used to compare their normalized
directions with the rounded directions now used by LAMYNUS. The largest angular
difference was approximately 0.62 degrees for Diamond and 1.82 degrees for the
other three cuts. This is a comparison of one installed specimen per cut, not a
measurement of physical point displacement or proof of Matrix's runtime output.
LAMYNUS intersects those rounded directions with its own procedural girdle; its
outline differs from the reference and its prong locations are approximate.
The remaining shapes and imported Matrix guide metadata are not supported.

## Concave guide offset follow-up

The Gem Guides bezel-profile offset now accepts a concave procedural girdle
when its mitered offset remains a simple, non-collapsed polygon. It checks
non-adjacent segments and rejects self-intersection or reversed edges. A
focused Heart Diamond fixture passed a 0.02 mm preview, matching committed
curve and Undo, and refused a -10 mm collapse while retaining the preview.
This covers the polygonal LAMYNUS guide only; it does not establish a general
planar offset solver, Matrix parity, imported guide metadata or desktop use.
