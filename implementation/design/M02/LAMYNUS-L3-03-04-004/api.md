# LAMYNUS-L3-03-04-004 — Matrix Smarttrack Toggle And Feedback

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-04` (M02)
- **Sources:** `crates/lamynus-scene/src/osnap.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/ui/sidebar_palettes.rs`
- **Positive oracle:** SmartTrack bật/ tắt đồng bộ guides trên tất cả view liên quan
- **Negative oracle:** Không còn anchors thì không còn ghost guides
- **Verification:** lamynus-app snap_panel_modes: 4 passed; lamynus-app osnap_ui: 3 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
