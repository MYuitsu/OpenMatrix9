# LAMYNUS-M06-L4-14-001-04 — Head Builder Basket: Hồi quy, liên kết, nghiệm thu E11

**Owner:** `LAMYNUS-L2-04-14` · **L3:** `LAMYNUS-L3-04-14-001` · **capability:** `cap.04-14.head-builder-basket` · **E11/M06**
**Stack:** Rust + OCCT qua FFI đã được audit; đọc `planning/M06/M06_IMPLEMENTATION_CONTRACT.md`.
**State:** `PLANNED_NOT_EXECUTED`; G00/E10 chưa được chứng minh PASS. Không có source implementation được xác nhận từ ZIP.

## Đầu vào và nguồn

- Canonical spec: `specs/06-ms06-settings-and-prongs/01-febe-head-and-bezel-brep-settings/001-febe-head-builder-basket/l3.json`.
- Matrix 8 Book 2: printed 469/pdf 243 (section_heading); printed [468, 497]/pdf [242, 271] (parent_l2_range); target PDF pages [243, 244, 245].
- Sách 2 trang in 469–471, Head Builder và Level 1.
- Input: một gem có girdle, pavilion, normal hợp lệ; số chân; profile; số/lớp rail.
- Controls: head mode, prong count, profile, head angle, rail drop, height above girdle.

## Phạm vi đúng 1 thay đổi

Bổ sung kiểm thử tích hợp, roundtrip, thao tác tay có kịch bản; ghi evidence còn thiếu. Không tự ký PASS, chỉ nâng trạng thái khi có log thực và sign-off.

**Target invariant:** dựng chân và gallery rails theo hệ tọa độ viên đá, không chọc xuyên pavilion; solid hợp lệ.

## Thứ tự làm, từng bước

1. Use fixtures VALID, INVALID, UPDATE; check exact goal: đổi kích thước gem và số chân, kiểm tâm/prong symmetry/rail clearance trên round và non-round gems.
2. Test end-to-end in real app: create or open E10 gem(s), generate setting, modify gem, observe update or explicit conflict.
3. Test save/open, cross-module associations, stable IDs, mm units, Undo/Redo and no invisible orphan shapes.
4. Run E01–E10 required regression suites and E11 affected tests using exact commands and capture stdout/stderr/exit codes.
5. Record screenshot/video for manual FEBE and reviewer + machine profile; pass only with external sign-off.

## Dependencies

- Gate ngoài: G00_PASS + E10_PASS + frozen gem input contract.
- L4 nội bộ: `LAMYNUS-M06-L4-14-001-03`

## Acceptance / tests

- [ ] E2E VALID: đổi kích thước gem và số chân, kiểm tâm/prong symmetry/rail clearance trên round và non-round gems
- [ ] E2E INVALID: gem thiếu girdle; profile mở; chân cắt nhau; góc gây self-intersection ⇒ typed failure, unchanged doc
- [ ] Roundtrip persistence: IDs, params, feature graph, solids and mass (where applicable), unit conversion
- [ ] Undo/Redo and canceled preview leave no artifacts; reset/restart shows same persisted model
- [ ] Re-run actual E10 and kernel/OCCT contract regressions; log differences as blockers

## Manual UI

- [ ] F6 từ gem hoặc Settings > Head Builder; preview basket; chỉnh count, height; Cancel/Commit/Undo
- [ ] Expected: render only reflects committed geometry; details and material remain stable after reopen
- [ ] Expected: reviewer documents OS/GPU/toolchain, expected vs actual and sign-off/FAIL

## Lỗi phải xử lý

- gem thiếu girdle; profile mở; chân cắt nhau; góc gây self-intersection.
- Panic/kernel failure/Cancel phải rollback, không thay đổi model/ID/scene một phần.

## Bằng chứng và Done

- [ ] Tests and manual run actually performed; attached log and golden geometry metrics
- [ ] No unsolved P0/P1 data/geometry blockers; no license/proprietary-asset blockers
- [ ] Human signed E11-UI checklist; QA task remains PLANNED/BLOCKED otherwise

**Evidence paths (planned, not created):** `implementation/evidence/M06/LAMYNUS-L3-04-14-001/acceptance-and-regression.json`

**Khi thiếu điều kiện:** ghi `BLOCKED_SOURCE`, `BLOCKED_GATE`, `BLOCKED_REFERENCE` hoặc `BLOCKED_TOOLCHAIN`, lưu thông tin có thể tái hiện; không viết mock/stub để tuyên bố PASS.

L4 metadata chi tiết: [l4.json](l4.json).
