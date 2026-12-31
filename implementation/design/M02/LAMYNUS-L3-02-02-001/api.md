# LAMYNUS-L3-02-02-001 — World And Construction Plane Coordinate Context

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-02` (M02)
- **Sources:** `crates/lamynus-scene/src/camera.rs`, `crates/lamynus-scene/src/workspace.rs`, `crates/lamynus-core/src/coords.rs`, `crates/lamynus-app/src/session.rs`
- **Positive oracle:** Điểm local (5,0,0) trên CPlane xoay 90° quanh Z thành world (0,5,0)
- **Negative oracle:** World/local point từ viewport khác không dùng nhầm CPlane của viewport hiện tại
- **Verification:** lamynus-core coordinate_input: 4 passed; lamynus-scene coordinate_frame: 4 passed; lamynus-app cplane_coordinate_input: 10 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
