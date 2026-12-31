# LAMYNUS-L3-03-02-007 — Viewport Maximize By Title

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/viewport_menu.rs`, `crates/lamynus-scene/src/workspace.rs`
- **Positive oracle:** Double click title maximize active viewport, lần hai restore 2×2 và đúng cameras cũ
- **Negative oracle:** Maximize viewport A không xóa camera B/C/D; double click trên canvas không toggle
- **Verification:** lamynus-app navigation_maximize: 2 passed; lamynus-app viewport_layout: 3 passed; lamynus-app viewport_title_menu: 17 passed; lamynus-scene camera_grid: 5 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
