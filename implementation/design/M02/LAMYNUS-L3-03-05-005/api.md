# LAMYNUS-L3-03-05-005 — Selection Highlight Overrides

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-05` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/tests/selection_overlay.rs`
- **Positive oracle:** Selected/hover outline vẫn nhìn rõ trong shaded/wireframe
- **Negative oracle:** Object hidden không hiển thị dù selected cũ và mode switch không mất selected IDs
- **Verification:** lamynus-app selection_overlay: 8 passed; lamynus-app display_modes: 3 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
