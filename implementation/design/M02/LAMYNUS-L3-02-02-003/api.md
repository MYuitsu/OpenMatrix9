# LAMYNUS-L3-02-02-003 — CPlane Orientation And Origin Change

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-02` (M02)
- **Sources:** `crates/lamynus-scene/src/camera.rs`, `crates/lamynus-app/src/session.rs`, `crates/lamynus-app/src/viewport_menu.rs`
- **Positive oracle:** Đổi gốc CPlane sang (10,20,0) và quay 30° giữ world geometry không thay đổi
- **Negative oracle:** Đầu vào 3 điểm thẳng hàng hoặc frame singular trả typed error
- **Verification:** lamynus-scene cplane_presets: 6 passed; lamynus-app cplane_coordinate_input: 10 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
