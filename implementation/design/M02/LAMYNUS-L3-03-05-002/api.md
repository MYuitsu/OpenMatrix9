# LAMYNUS-L3-03-05-002 — Gem View Material Color Cues

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-05` (M02)
- **Sources:** `crates/lamynus-app/src/display.rs`, `crates/lamynus-core/src/model.rs`
- **Positive oracle:** Gem-like semantic material cue có token màu nếu semantic provider tồn tại
- **Negative oracle:** Không có M05 Gem records thì hiển thị neutral placeholder và ghi DEFERRED_WAIT_M05
- **Verification:** lamynus-app display cues: 6 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
