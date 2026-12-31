# LAMYNUS-L3-03-09-005 — F6 Custom User Mode

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-09` (M02)
- **Sources:** `crates/lamynus-app/src/f6.rs`, `crates/lamynus-app/src/session/f6_state.rs`
- **Positive oracle:** User custom menu lưu command IDs và reload với thứ tự giống cũ
- **Negative oracle:** Command ID đã xoá thì menu entry disabled thay vì dispatch sai
- **Verification:** lamynus-app f6 unit: 7 passed; lamynus-app f6_context: 2 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
