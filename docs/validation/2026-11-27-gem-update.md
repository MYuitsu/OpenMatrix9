# Gem Update — partial implementation

## Dock panel (2026-11-28)

The Gem Update session is now registered with the shared dock host. Its panel
shows whether it scanned the document or used the selection, the rebuild,
unchanged and skipped counts, and thumbnails and dimensions for planned
rebuilds. Apply and Cancel call the existing edit session. A headless egui
workbench test opens the panel for a stale mesh and checks its planned target.
This does not establish Windows dock, pointer, Apply/Undo, DPI or Matrix UI
parity; those remain to be checked in the running application.

The Matrix manual identifies `gvGemUpdater` and starts Gem Update with no
selection. LAMYNUS now accepts that alias and scans the active document when the
selection is empty. For editable mesh gems with readable LAMYNUS records it
compares the body with the mesh rebuilt from the record, stages changed bodies
and reports unchanged and skipped candidates. A valid update is one
transaction. A second run on the same repaired mesh is a no-op. Candidate
source stamps are rechecked when applying.

Windows MSVC, `CARGO_TARGET_DIR=L:/lamynus-target`,
`cargo test -p lamynus-app --no-default-features --test gem_edits -j 2`
passed 12 tests. The scan regression includes an outdated mesh, an unchanged
mesh and a malformed gem record, followed by Undo, Redo and a second run.

The automatic scan currently skips non-mesh bodies, locked layers and records
that cannot be parsed. Recovering Rhino 5 or Matrix 9 gems whose metadata no
longer contains a valid LAMYNUS record is still open. Native B-rep repair, desktop
invocation and the final M05 acceptance pass remain unverified.
