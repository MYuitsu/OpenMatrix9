# LAMYNUS-L3-03-05-001 — Wireframe Shaded Mode Switcher

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-05` (M02)
- **Sources:** `crates/lamynus-app/src/viewport_menu.rs`, `crates/lamynus-app/src/session.rs`, `crates/lamynus-scene/src/workspace.rs`
- **Positive oracle:** Box BRep hiển thị wireframe và shaded cùng bbox, không mutate model
- **Negative oracle:** Chuyển mode không thay đổi document dirty/undo journal
- **Verification:** lamynus-app display_modes: 3 passed; lamynus-app viewport_title_menu: 18 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
