# LAMYNUS-L3-02-03-003 — Osnap Tangent Perpendicular

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-03` (M02)
- **Sources:** `crates/lamynus-scene/src/osnap.rs`
- **Positive oracle:** Line từ điểm ngoài circle tìm tangent và perpendicular có nghiệm phù hợp
- **Negative oracle:** Điểm nằm trong circle không có tangent thực; không báo snap giả
- **Verification:** lamynus-scene osnap: 11 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
