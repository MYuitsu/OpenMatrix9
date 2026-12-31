# LAMYNUS-L3-01-07-008 — Drag Transaction And Commit Cancel

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-core/src/gumball.rs`, `crates/lamynus-core/src/transaction.rs`
- **Positive oracle:** Kéo box +5 mm rồi release tạo đúng một undo; Escape trước release giữ document cũ
- **Negative oracle:** Lỗi kernel, mất selection giữa kéo hoặc Esc không được tạo journal entry
- **Verification:** lamynus-app gumball_interaction: 5 passed; lamynus-app gumball_numeric: 5 passed; lamynus-app gumball_cold: 1 passed; lamynus-app selection_overlay: 8 passed; lamynus-scene affine_gesture: 5 passed; lamynus-core gumball: 15 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
