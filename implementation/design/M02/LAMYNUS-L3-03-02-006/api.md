# LAMYNUS-L3-03-02-006 — Viewport Center Reset And Home

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-02` (M02)
- **Sources:** `crates/lamynus-app/src/session.rs`, `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/workspace.rs`, `crates/lamynus-scene/src/camera.rs`
- **Positive oracle:** Home phục hồi camera preset rồi lệnh center đưa tâm về world origin
- **Negative oracle:** Không reset CPlane/document layers khi chỉ reset camera
- **Verification:** lamynus-app navigation_commands: 6 passed; lamynus-scene camera_fit: 4 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
