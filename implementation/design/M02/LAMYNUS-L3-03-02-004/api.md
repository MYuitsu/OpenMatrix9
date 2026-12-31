# LAMYNUS-L3-03-02-004 — Perspective Shift Right Drag Pan

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/navigation.rs`
- **Positive oracle:** Shift+right drag Perspective pan target mà không thay đổi rotation
- **Negative oracle:** Không pan trong khi UI popup chiếm pointer focus
- **Verification:** lamynus-app navigation_drag: 3 passed; lamynus-app navigation_lifecycle: 8 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
