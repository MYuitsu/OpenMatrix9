# LAMYNUS-L3-01-07-006 — Selection Highlighting And Hover

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-render/src/scene.rs`, `crates/lamynus-scene/src/selection.rs`
- **Positive oracle:** Hover cạnh face rồi select box hiển thị màu highlight đồng bộ cả 4 view
- **Negative oracle:** Object hidden hoặc đã xóa không còn outline sau scene refresh
- **Verification:** lamynus-app selection_overlay: 8 passed; lamynus-app subobject_occurrences: 5 passed; lamynus-app acceptance_viewport_selection: 8 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
