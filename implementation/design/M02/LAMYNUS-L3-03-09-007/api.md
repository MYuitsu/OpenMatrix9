# LAMYNUS-L3-03-09-007 — F6 Floating Pin And Position

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-09` (M02)
- **Sources:** `crates/lamynus-app/src/f6.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** F6 hiện tại cursor, pin/move rồi reopen nhớ vị trí khi đủ screen space
- **Negative oracle:** Mở cạnh biên không render ra ngoài monitor hoặc giữ stale screen px DPI
- **Verification:** lamynus-app f6 unit: 7 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
