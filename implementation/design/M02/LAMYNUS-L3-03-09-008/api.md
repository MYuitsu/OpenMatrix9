# LAMYNUS-L3-03-09-008 — F6 Disabled Unimplemented Actions

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-09` (M02)
- **Sources:** `crates/lamynus-app/src/f6.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Unavailable command hiển thị disabled cùng lý do; click không dispatch
- **Negative oracle:** Click nút disabled không gọi M01 command engine và không mutate doc
- **Verification:** lamynus-app f6 unit: 7 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
