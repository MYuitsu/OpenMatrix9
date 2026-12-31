# LAMYNUS-L3-02-03-002 — Osnap Near Point Intersection

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Owner:** `LAMYNUS-L2-02-03` (M02)
- **Sources:** `crates/lamynus-scene/src/osnap.rs`, `crates/lamynus-scene/src/scene.rs`
- **Positive oracle:** Hai đoạn cắt ở (5,0) trả INTERSECTION; NEAR trả closest point có tham số t hợp lệ
- **Negative oracle:** Hai đoạn song song không trả giao điểm giả; point ngoài curve được clamp
- **Verification:** lamynus-scene osnap: 11 passed; lamynus-app osnap UI: 3 passed
- **Manual gate:** M02-UI review pending; no human sign-off is claimed.
