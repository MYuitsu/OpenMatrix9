# LAMYNUS-L3-02-02-005 — Matrix F4 Origin Shortcut

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-02` (M02)
- **Sources:** `crates/lamynus-app/src/session.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** F4 khi đang hỏi point chèn world origin (0,0,0) vào current prompt
- **Negative oracle:** F4 ngoài point prompt không tạo object hoặc insert chuỗi sai
- **Verification:** lamynus-app cplane_f4_ui: 1 passed; lamynus-app cplane_coordinate_input: 10 passed; lamynus-app chrome_actions: 13 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
