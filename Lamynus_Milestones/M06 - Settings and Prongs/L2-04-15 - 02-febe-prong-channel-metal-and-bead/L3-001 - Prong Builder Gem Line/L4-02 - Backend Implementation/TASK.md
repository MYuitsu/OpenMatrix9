# LAMYNUS-M06-L4-15-001-02 — Prong Builder Gem Line: Hiện thực lõi không giao diện

**Owner:** `LAMYNUS-L2-04-15` · **L3:** `LAMYNUS-L3-04-15-001` · **capability:** `cap.04-15.prong-builder-gem-line` · **E11/M06**
**Stack:** Rust + OCCT qua FFI đã được audit; đọc `planning/M06/M06_IMPLEMENTATION_CONTRACT.md`.
**State:** `PLANNED_NOT_EXECUTED`; G00/E10 chưa được chứng minh PASS. Không có source implementation được xác nhận từ ZIP.

## Đầu vào và nguồn

- Canonical spec: `specs/06-ms06-settings-and-prongs/02-febe-prong-channel-metal-and-bead-settings/001-febe-prong-builder-gem-line/l3.json`.
- Matrix 8 Book 2: printed 483/pdf 257 (section_heading); printed [468, 497]/pdf [242, 271] (parent_l2_range); target PDF pages [257, 258, 259, 260].
- Sách 2 trang in 483–486, Prong Builder.
- Input: ordered open/closed gem row từ E10; gem transform và spacing.
- Controls: prong modes, count, diameter, height, taper, orientation.

## Phạm vi đúng 1 thay đổi

Triển khai một đơn vị tính toán/domain cho capability với OCCT qua bridge của dự án; test geometry/logic, đầu vào xấu và lỗi nguyên tử. Không chứa menu/F6 hay renderer.

**Target invariant:** prongs theo thứ tự gems, không sinh duplicate ở shared junctions/closed loop.

## Thứ tự làm, từng bước

1. Review reviewed phase-01 schema and prior L4 dependency evidence; verify toolchain/kernel API actually present.
2. Implement only Prongs from gem line computation with typed parameters (prong modes, count, diameter, height, taper, orientation).
3. Ensure output: prongs theo thứ tự gems, không sinh duplicate ở shared junctions/closed loop.
4. Run positive/negative/update fixtures incl. 0/1 gem ở mode không hỗ trợ; chồng lấn; mixed gems; invalid row order; commit output atomically and error cleanly.
5. Log OCCT validity/topology/units and golden numeric comparisons using G00-approved thresholds, not screenshot equivalence.

## Dependencies

- Gate ngoài: G00_PASS + E10_PASS + frozen gem input contract.
- L4 nội bộ: `LAMYNUS-M06-L4-15-001-01`, `LAMYNUS-M06-L4-14-008-02`, `LAMYNUS-M06-L4-14-009-02`

## Acceptance / tests

- [ ] VALID: open/closed rows, varied spacing, count and shared-prong symmetry; valid BRep
- [ ] INVALID: 0/1 gem ở mode không hỗ trợ; chồng lấn; mixed gems; invalid row order ⇒ typed failure, no mutation
- [ ] For BRep outputs: IsValid, orientation/open-edge counts; for curve/library outputs: curve validity, continuity and referential integrity; G00 tolerance
- [ ] Rebuild same params twice ⇒ deterministic geometry measurements and stable references
- [ ] Measure no errors/leaks under repeated construct/dispose in existing FFI test harness

## Manual UI

Không nghiệm thu GUI ở task contract/BE này; task FEBE/QA sẽ kiểm tra sau.

## Lỗi phải xử lý

- 0/1 gem ở mode không hỗ trợ; chồng lấn; mixed gems; invalid row order.
- Panic/kernel failure/Cancel phải rollback, không thay đổi model/ID/scene một phần.

## Bằng chứng và Done

- [ ] Unit/geometry tests recorded real PASS on installed OCCT/toolchain
- [ ] Real BRep/typed curves produced (not solely triangulation/display screenshot)
- [ ] No failures leak handles or leave document geometry dirty

**Evidence paths (planned, not created):** `implementation/evidence/M06/LAMYNUS-L3-04-15-001/geometry-and-unit-test.json`

**Khi thiếu điều kiện:** ghi `BLOCKED_SOURCE`, `BLOCKED_GATE`, `BLOCKED_REFERENCE` hoặc `BLOCKED_TOOLCHAIN`, lưu thông tin có thể tái hiện; không viết mock/stub để tuyên bố PASS.

L4 metadata chi tiết: [l4.json](l4.json).
