# LAMYNUS-L3-03-03-005 — Matrix Gumball Alignment And Relocate

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-03` (M02)
- **Sources:** `crates/lamynus-app/src/session/gumball.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-core/src/gumball.rs`
- **Positive oracle:** World/CPlane/Object alignment chuyển đổi gizmo basis nhưng không sửa BRep
- **Negative oracle:** Gizmo origin relocation ngoài object không làm tự thay đổi object position
- **Verification:** lamynus-app gumball_placement: 4 passed; lamynus-app gumball_interaction: 6 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
