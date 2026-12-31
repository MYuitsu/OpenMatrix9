# LAMYNUS-M06-L4-15-006-04 — Bead On Curve Milgrain: Hồi quy, liên kết, nghiệm thu E11

**Owner:** `LAMYNUS-L2-04-15` · **L3:** `LAMYNUS-L3-04-15-006` · **capability:** `cap.04-15.bead-on-curve-milgrain` · **E11/M06**
**Stack:** Rust + OCCT qua FFI đã được audit; đọc `planning/M06/M06_IMPLEMENTATION_CONTRACT.md`.
**State:** `PLANNED_NOT_EXECUTED`; G00/E10 chưa được chứng minh PASS. Không có source implementation được xác nhận từ ZIP.

## Đầu vào và nguồn

- Canonical spec: `specs/06-ms06-settings-and-prongs/02-febe-prong-channel-metal-and-bead-settings/006-febe-bead-on-curve-milgrain/l3.json`.
- Matrix 8 Book 2: printed 494/pdf 268 (section_heading); printed [468, 497]/pdf [242, 271] (parent_l2_range); target PDF pages [268, 269, 270].
- Sách 2 trang in 494–496, Bead on Curve.
- Input: one guide curve; bead/sphere prototype hoặc instance reference.
- Controls: count, spacing, roll, Z-offset, object type, taper start/end, direction.

## Phạm vi đúng 1 thay đổi

Bổ sung kiểm thử tích hợp, roundtrip, thao tác tay có kịch bản; ghi evidence còn thiếu. Không tự ký PASS, chỉ nâng trạng thái khi có log thực và sign-off.

**Target invariant:** instances distributed along arc length/frame, không vỡ ID nếu đổi spacing.

## Thứ tự làm, từng bước

1. Use fixtures VALID, INVALID, UPDATE; check exact goal: curve curved/straight; arc-length spacing, start/end dimensions, reject overflow.
2. Test end-to-end in real app: create or open E10 gem(s), generate setting, modify gem, observe update or explicit conflict.
3. Test save/open, cross-module associations, stable IDs, mm units, Undo/Redo and no invisible orphan shapes.
4. Run E01–E10 required regression suites and E11 affected tests using exact commands and capture stdout/stderr/exit codes.
5. Record screenshot/video for manual FEBE and reviewer + machine profile; pass only with external sign-off.

## Dependencies

- Gate ngoài: G00_PASS + E10_PASS + frozen gem input contract.
- L4 nội bộ: `LAMYNUS-M06-L4-15-006-03`

## Acceptance / tests

- [ ] E2E VALID: curve curved/straight; arc-length spacing, start/end dimensions, reject overflow
- [ ] E2E INVALID: curve zero length; tangents discontinuous; too many instances/memory; invalid prototype ⇒ typed failure, unchanged doc
- [ ] Roundtrip persistence: IDs, params, feature graph, solids and mass (where applicable), unit conversion
- [ ] Undo/Redo and canceled preview leave no artifacts; reset/restart shows same persisted model
- [ ] Re-run actual E10 and kernel/OCCT contract regressions; log differences as blockers

## Manual UI

- [ ] F6 từ curve chọn Milgrain; thay spacing/object type, preview positions
- [ ] Expected: render only reflects committed geometry; details and material remain stable after reopen
- [ ] Expected: reviewer documents OS/GPU/toolchain, expected vs actual and sign-off/FAIL

## Lỗi phải xử lý

- curve zero length; tangents discontinuous; too many instances/memory; invalid prototype.
- Panic/kernel failure/Cancel phải rollback, không thay đổi model/ID/scene một phần.

## Bằng chứng và Done

- [ ] Tests and manual run actually performed; attached log and golden geometry metrics
- [ ] No unsolved P0/P1 data/geometry blockers; no license/proprietary-asset blockers
- [ ] Human signed E11-UI checklist; QA task remains PLANNED/BLOCKED otherwise

**Evidence paths (planned, not created):** `implementation/evidence/M06/LAMYNUS-L3-04-15-006/acceptance-and-regression.json`

**Khi thiếu điều kiện:** ghi `BLOCKED_SOURCE`, `BLOCKED_GATE`, `BLOCKED_REFERENCE` hoặc `BLOCKED_TOOLCHAIN`, lưu thông tin có thể tái hiện; không viết mock/stub để tuyên bố PASS.

L4 metadata chi tiết: [l4.json](l4.json).
