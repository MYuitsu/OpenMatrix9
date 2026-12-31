# LAMYNUS-L3-03-02-002 — Orthographic Right Drag Pan

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/navigation.rs`, `crates/lamynus-scene/src/camera.rs`
- **Positive oracle:** Right drag ở Top dịch camera target, hướng nhìn không đổi
- **Negative oracle:** Drag không làm thay đổi zoom hoặc scene object transform
- **Verification:** lamynus-app navigation_drag: 3 passed; lamynus-app viewport_layout: 3 passed; lamynus-scene camera_grid: 5 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
