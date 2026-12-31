# LAMYNUS-L3-03-04-005 — Matrix Snap Shortcut Modes

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-04` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/osnap.rs`
- **Positive oracle:** Shortcut đổi END/MID theo registry, trạng thái panel cập nhật cùng frame
- **Negative oracle:** Shortcut khi focus text editor không kích hoạt snap và không gõ ký tự lạ
- **Verification:** lamynus-app snap_panel_modes: 4 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
