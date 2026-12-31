# LAMYNUS-L3-03-04-002 — Matrix Ortho Planar Project Toggles

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-04` (M02)
- **Sources:** `crates/lamynus-app/src/session.rs`, `crates/lamynus-app/src/ui/sidebar_palettes.rs`, `crates/lamynus-app/src/ui/chrome.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Ortho/Planar/Project toggle thay mode core và ký hiệu bật đúng
- **Negative oracle:** Ba toggle không vi phạm rule tương thích, không làm đổi active CPlane
- **Verification:** lamynus-app sidebar_palettes toggle: 1 passed; lamynus-app snap_panel_modes: 4 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
