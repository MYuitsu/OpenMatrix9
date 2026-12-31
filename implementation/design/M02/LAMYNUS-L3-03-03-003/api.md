# LAMYNUS-L3-03-03-003 — Matrix Ambiguous Selection Popup

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-03` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/picking.rs`
- **Positive oracle:** Nhiều hits hiện popup type+layer swatch; chọn ID cụ thể và đóng popup
- **Negative oracle:** Esc popup không thay selection, stale ID lọc bỏ trước khi chọn
- **Verification:** lamynus-app pick_disambiguation: 5 passed; lamynus-app matrix_selection_sequence: 2 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
