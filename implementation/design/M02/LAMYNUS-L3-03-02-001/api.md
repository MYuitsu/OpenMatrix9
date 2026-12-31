# LAMYNUS-L3-03-02-001 — Perspective Right Drag Orbit

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-app/src/navigation.rs`, `crates/lamynus-scene/src/camera.rs`
- **Positive oracle:** Right drag 100 px trên Perspective đổi hướng camera nhưng không đổi target world và model
- **Negative oracle:** Right drag trên Orthographic không orbit; pointer ngoài viewport không điều khiển view khác
- **Verification:** lamynus-app navigation_drag: 3 passed; lamynus-app navigation_lifecycle: 8 passed; lamynus-scene camera_orbit: 5 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
