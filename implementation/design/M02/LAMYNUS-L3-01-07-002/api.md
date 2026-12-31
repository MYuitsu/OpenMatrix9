# LAMYNUS-L3-01-07-002 — Object Selection Set Core

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-app/src/session/layers.rs`, `crates/lamynus-core/src/selection.rs`, `crates/lamynus-sdk/src/lib.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Click ID A rồi Ctrl click ID B trả set {A,B}, toggle A trả {B}
- **Negative oracle:** ID đã xóa hoặc layer khóa bị loại và không lưu stale ID
- **Verification:** lamynus-app acceptance_selection_set: 6 passed; lamynus-core selection_state: 7 passed; lamynus-app selection_overlay: 8 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
