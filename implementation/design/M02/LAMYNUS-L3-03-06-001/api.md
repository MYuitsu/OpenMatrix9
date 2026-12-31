# LAMYNUS-L3-03-06-001 — Pictureframe Image Import

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-03-06` (M02)
- **Sources:** `crates/lamynus-app/src/pictureframe.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Import PNG 100×100 gắn quad 20×20 mm vào active plane
- **Negative oracle:** Ảnh sai định dạng/giải mã lỗi báo typed error, không tạo quad rỗng
- **Verification:** lamynus-app pictureframe unit: 6 passed; lamynus-app pictureframe persistence: 3 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
