# LAMYNUS-L3-02-03-007 — Osnap Debug Marker And Tooltip

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-03` (M02)
- **Sources:** `crates/lamynus-app/src/ui.rs`, `crates/lamynus-scene/src/osnap.rs`
- **Positive oracle:** Marker END hiện đúng khi candidate END thắng và tooltip mô tả chính xác
- **Negative oracle:** Không có candidate thì không còn marker cũ; disabled snap không hiển thị
- **Verification:** lamynus-app osnap UI: 3 passed; lamynus-scene osnap: 11 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
