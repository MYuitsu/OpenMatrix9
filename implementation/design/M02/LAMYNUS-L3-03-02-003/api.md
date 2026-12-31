# LAMYNUS-L3-03-02-003 — Wheel Zoom To Cursor

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/navigation.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/camera.rs`
- **Positive oracle:** Wheel zoom tại pixel (x,y) giữ điểm world dưới cursor tại cùng pixel sau zoom
- **Negative oracle:** Zoom factor 0/NaN/negative hoặc ở ngoài view được từ chối
- **Verification:** lamynus-app navigation_input: 1 passed; lamynus-app navigation_precision: 3 passed; lamynus-scene camera_fit: 4 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
