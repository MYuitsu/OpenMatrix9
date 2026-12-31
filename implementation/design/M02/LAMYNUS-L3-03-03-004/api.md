# LAMYNUS-L3-03-03-004 — Matrix Gumball Axis Drag

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-03` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/session/gumball.rs`, `crates/lamynus-core/src/gumball.rs`
- **Positive oracle:** Gumball kéo trục X +5mm từ (0,0,0) và Undo/Redo đúng một lần
- **Negative oracle:** Kéo cancel giữ transform, snapshot, journal unchanged
- **Verification:** lamynus-app gumball_interaction: 6 passed; lamynus-app gumball_viewport: 3 passed; lamynus-core gumball: 15 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
