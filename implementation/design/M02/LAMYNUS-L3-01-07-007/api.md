# LAMYNUS-L3-01-07-007 — Generic Translation Rotation Scale Handles

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-scene/src/gumball_view.rs`, `crates/lamynus-core/src/gumball.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/session/gumball.rs`
- **Positive oracle:** Gizmo Move/Rotate/Scale xuất hiện theo bounding box, trục đúng world axes
- **Negative oracle:** Object không hợp lệ/locked không tạo handle dùng được
- **Verification:** lamynus-scene lib gumball_view: 13 passed; lamynus-app gumball_viewport: 3 passed; lamynus-app gumball_placement: 4 passed; lamynus-app gumball_interaction: 5 passed; lamynus-app gumball_numeric: 5 passed; lamynus-core gumball: 15 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
