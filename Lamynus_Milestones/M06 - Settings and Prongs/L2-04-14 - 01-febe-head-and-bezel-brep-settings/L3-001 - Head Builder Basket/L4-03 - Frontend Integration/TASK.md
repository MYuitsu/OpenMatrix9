# LAMYNUS-M06-L4-14-001-03 — Head Builder Basket: Tích hợp lệnh, preview, giao diện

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

Gắn command/service vào UI hiện có qua một owner, typed params, responsive preview, Commit/Cancel/Undo, lỗi hiển thị. Không sao chép toán hình học vào UI.

**Target invariant:** dựng chân và gallery rails theo hệ tọa độ viên đá, không chọc xuyên pavilion; solid hợp lệ.

## Thứ tự làm, từng bước

1. Use exactly one command owner LAMYNUS-L2-04-14; map from Settings/F6/CLI through existing registry.
2. Expose parameters head mode, prong count, profile, head angle, rail drop, height above girdle in typed builder state, preserving the controls described in manual.
3. Perform manual flow: F6 từ gem hoặc Settings > Head Builder; preview basket; chỉnh count, height; Cancel/Commit/Undo.
4. No-op actions must be disabled with reason; all errors visible; preview transient only; Enter commits, Escape cancels.
5. Route edits through shared history journal and GPU preview invalidation; do not run OCCT on frame/render loop.

## Dependencies

- Gate ngoài: G00_PASS + E10_PASS + frozen gem input contract.
- L4 nội bộ: `LAMYNUS-M06-L4-14-001-02`

## Acceptance / tests

- [ ] Command handler routes to the unique feature owner, not a second implementation
- [ ] Preview/Cancel leaves document checksum unchanged; no lingering preview ID
- [ ] Single Commit ⇒ exactly one undo transaction; Undo/Redo restores same feature parameters/IDs
- [ ] Bad input surfaces typed UI error, no spinner stuck or silent click

## Manual UI

- [ ] F6 từ gem hoặc Settings > Head Builder; preview basket; chỉnh count, height; Cancel/Commit/Undo
- [ ] Expected: preview matches selected gem/curve/surface, changes respond to typed input; Cancel leaves original; Commit/Undo/Redo predictable
- [ ] Expected: object not supported ⇒ disabled with tooltip or explanatory error, not silent no-op

## Lỗi phải xử lý

- gem thiếu girdle; profile mở; chân cắt nhau; góc gây self-intersection.
- Panic/kernel failure/Cancel phải rollback, không thay đổi model/ID/scene một phần.

## Bằng chứng và Done

- [ ] Command/F6 builder is callable from real executable without error
- [ ] Preview/Commit/Cancel/Undo shown by real automated/manual UI evidence
- [ ] FEBE not DONE without named human reviewer

**Evidence paths (planned, not created):** `implementation/evidence/M06/LAMYNUS-L3-04-14-001/ui-integration-and-transaction.json`

**Khi thiếu điều kiện:** ghi `BLOCKED_SOURCE`, `BLOCKED_GATE`, `BLOCKED_REFERENCE` hoặc `BLOCKED_TOOLCHAIN`, lưu thông tin có thể tái hiện; không viết mock/stub để tuyên bố PASS.

L4 metadata chi tiết: [l4.json](l4.json).
