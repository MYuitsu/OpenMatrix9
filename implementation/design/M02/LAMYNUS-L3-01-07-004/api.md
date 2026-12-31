# LAMYNUS-L3-01-07-004 — Selection Window And Crossing

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-scene/src/selection.rs`, `crates/lamynus-scene/src/scene.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Cửa sổ kéo trái→phải chỉ chọn box hoàn toàn nằm trong; phải→trái chọn giao cắt
- **Negative oracle:** Object nằm ngoài không được chọn; locked/hidden đều bỏ qua
- **Verification:** lamynus-scene selection_regressions: 7 passed; lamynus-app rubber_band: 2 passed; lamynus-app acceptance_viewport_selection: 8 passed; lamynus-app selection_overlay: 8 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
