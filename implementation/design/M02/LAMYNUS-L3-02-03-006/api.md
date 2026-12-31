# LAMYNUS-L3-02-03-006 — Smarttrack Inferred Alignment Lines

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-03` (M02)
- **Sources:** `crates/lamynus-scene/src/osnap.rs`, `crates/lamynus-app/src/ui.rs`
- **Positive oracle:** Hai end snap khác nhau sinh SmartTrack alignment tạm thời qua điểm tham chiếu
- **Negative oracle:** Không có anchor/đã cancel thì xoá guide, không ghi guide vào document
- **Verification:** lamynus-scene osnap: 11 passed; lamynus-app osnap UI: 3 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
