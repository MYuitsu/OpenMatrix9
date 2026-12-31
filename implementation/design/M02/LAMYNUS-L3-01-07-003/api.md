# LAMYNUS-L3-01-07-003 — Subobject Face Edge Vertex Picking

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-01-07` (M02)
- **Sources:** `crates/lamynus-scene/src/scene.rs`, `crates/lamynus-scene/src/picking.rs`, `crates/lamynus-app/src/session/subobjects.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Chọn đúng face/edge/vertex của box và lưu khóa topology bền
- **Negative oracle:** Click vùng trống hoặc face không còn sau rebuild báo miss, không đổi sang mặt gần đó
- **Verification:** lamynus-scene subobject_pick: 4 passed; lamynus-app subobject_selection: 8 passed; lamynus-app subobject_occurrences: 5 passed; lamynus-app brep_selection (gpu-sphere): 5 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
