# LAMYNUS-L3-02-02-004 — Coordinate Text Point Entry

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-02` (M02)
- **Sources:** `crates/lamynus-core/src/coords.rs`, `crates/lamynus-app/src/session.rs`
- **Positive oracle:** Parse W10,20,30 và relative @5,0,0 thành điểm world đúng theo active CPlane
- **Negative oracle:** Chuỗi NaN, dấu phân cách mơ hồ, overflow không được mutate prompt
- **Verification:** lamynus-core coordinate_input: 4 passed; lamynus-app cplane_coordinate_input: 10 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
