# Gem List on Curve — 2026-11-28

The builder uses the same source-curve placement and orientation machinery as
Gem Count, while retaining each list entry's shape and dimensions. It supports
partial rows, guide point/curve/surface, surface pull, tapered Y and Z offsets,
tilt, roll, flip, Copy and Reset. Source and guide stamps guard the preview.
Parameters and list entries are remembered within the controller session; an
explicitly selected set of stones takes precedence, and document references
are not retained. The panel includes illustrated parameter selectors and
viewport handles.

Validation on Windows, `CARGO_TARGET_DIR=L:/lamynus-target`, `-j 2`:

- `cargo test -p lamynus-app --no-default-features --test gem_placement`: 64 passed.
- `cargo test -p lamynus-core --test gem_placement`: 27 passed.
- `cargo test -p lamynus-app --no-default-features --lib list_position_handle_drag_routes_through_full_workbench`: one headless egui drag, Apply and Undo.
- `python tools/public_source_audit.py`: no errors.

The tests cover multiple stone sizes and shapes, tapered offsets, rotation,
Copy, Reset, Follow, surface pull, and retained parameters on a different
source. They do not establish parity with Matrix on the Windows GPU viewport,
all handles, B-rep surface orientation or exact clearance on arbitrary curves.
Source-curve evaluation and trim projection still include sampled operations.

The complete list is now validated even before a curve is selected and when
only a prefix fits the curve. Invalid later entries are refused without changing
the prior list or preview. Regression tests also cover a deleted orientation
guide and selected stones replacing the remembered list.
