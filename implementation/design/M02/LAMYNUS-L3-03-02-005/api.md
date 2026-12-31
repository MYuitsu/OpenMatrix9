# LAMYNUS-L3-03-02-005 — Zoom Extents And Selected

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/session.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/camera.rs`
- **Positive oracle:** Fit 10×20×30 mm box vào viewport với margin, ZoomSelected chỉ fit selected IDs
- **Negative oracle:** Scene trống hoặc bbox zero không sinh scale vô hạn
- **Verification:** lamynus-app navigation_commands: 6 passed; lamynus-scene camera_fit: 4 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
