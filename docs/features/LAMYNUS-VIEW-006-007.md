# LAMYNUS-VIEW-006 / LAMYNUS-VIEW-007 — Zoom Extents and Zoom Selected

Implemented original public commands `Zoom_Extents` and `Zoom_Selected` from local 01-core specs. Menu/sidebar and CMD dispatch the same CoreViewControls handler. Rust maps the original icon keys to the original command names; existing native mappings still supply task permissions.

`Zoom_Extents` fits the visible native scene bounds in the active view. The workspace construction grid is excluded by the host scene-bound calculation. `Zoom_Selected` fits all selected targets in the active document using native view-provider bounds, including native subobject bounds, without truncating at the host MaxViewSelections preference. Empty selection disables the selected action; selected targets without valid bounds leave the camera unchanged. No new geometry, document transaction, selection change or Undo entry is created.

Camera orientation and projection mode are retained. Coin's Perspective bounding-sphere fit uses radius/tan(halfAngle); the handler adjusts its focal distance to radius/sin(halfAngle), translating position and clipping planes together while retaining focal center and heightAngle. This prevents near corners of a small 3D box from falling outside the viewport. Orthographic fitting uses native viewBoundBox unchanged. Saved cameras use the existing workspace metadata lifecycle.

Native evidence: 23 checks and process exit zero in `build/zoom-bounds-isolated-1/191e8b2008cf4c36871b8fdf66289194/results.json`. Coverage includes QAction menu and CMD equality, all model corners projecting into four native viewports, multiple separated selected objects with MaxViewSelections=1, empty/unrenderable selection, inactive-view invariance, geometry/selection/Undo invariance, task restrictions, save/reload and clean shutdown. Tests use native Qt events; physical mouse invocation and additional DPI scales are not claimed by this run.

All 32 Rust tests pass; fmt, Clippy and release build pass. C++ compiles and links into a separate test module without replacing the user's open preview.
