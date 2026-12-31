# LAMYNUS-L3-01-07-001 — Screen Ray And Hit Test Query

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-scene/src/scene.rs`, `crates/lamynus-scene/src/picking.rs`, `crates/lamynus-scene/src/spatial.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Box tại tâm tia, điểm click ở viewport P trúng BodyId của box
- **Negative oracle:** Ray không giao đối tượng trả danh sách rỗng, không chọn
- **Verification:** lamynus-scene acceptance_l2_01_07: 9 passed; lamynus-scene world_picking: 7 passed; lamynus-scene navigation_snapshot: 2 passed; lamynus-app brep_selection (gpu-sphere): 5 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
