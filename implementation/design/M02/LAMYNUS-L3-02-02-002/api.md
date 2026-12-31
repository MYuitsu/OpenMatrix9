# LAMYNUS-L3-02-02-002 — CPlane Preset Worldtop Front Right

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-02` (M02)
- **Sources:** `crates/lamynus-scene/src/camera.rs`, `crates/lamynus-scene/src/workspace.rs`, `crates/lamynus-app/src/viewport_menu.rs`, `crates/lamynus-app/src/session.rs`
- **Positive oracle:** Top/Front/Right preset có origin đúng và basis right-handed
- **Negative oracle:** Preset có norm trục zero/không trực giao phải bị chặn
- **Verification:** lamynus-scene cplane_presets: 6 passed; lamynus-app cplane_menu: 1 passed; lamynus-app viewport_title_menu: 17 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
