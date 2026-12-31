# LAMYNUS-M05-L4-12-005-03 — Pave Sphere Layout

**Stage:** E10 (M05) | **Owner:** `LAMYNUS-L2-04-12` | **Parent:** `LAMYNUS-L3-04-12-005` | **Phase:** `UI_INTEGRATION_AND_ACCEPTANCE`.

**Trạng thái:** `PLANNED_BLOCKED_G00_E09`. Đây là **kế hoạch**, không phải code hay test đã chạy.

## Mục tiêu và hợp đồng

pavé stone layout on spherical object.

- **Input dự kiến:** sphere-compatible surface and count OR lattice parameters.
- **Output dự kiến:** spherical gem stations, deterministic ordering.
- **Kiểm tra độc lập/lỗi trọng yếu:** test both direct count and X/T mode; poles/seam contain no doubles.
- **Ranh giới:** Không duplicate gem placement primitive.. Không tạo ra tính năng do M06/M07 sở hữu.

## Điều kiện bắt buộc

- [ ] G00-01..G00-07 PASS, documented license/legal approval
- [ ] E01..E09 PASS with actual test evidence and compatible contracts
- [ ] QymCAD HEAD == pinned SHA or explicit approved rebaseline
- [ ] Relevant module source/contract audited locally; never infer paths from planning ZIP
- [ ] Rust-first app + OCCT C++ bridge for OCCT operations; approved FFI boundary
- [ ] Audit task contract and dependency domain outputs have passed

## Các bước Luna phải thực hiện

1. Expose command through real menu/F6/selection context; use existing command dispatch and semantic state, not dummy buttons
2. Implement preview/cancel/confirm with no phantom document objects; ensure control values use mm/deg and invalid controls are disabled
3. Run guided UI scenario: Use Pavé Sphere: set Count, then X/T, preview, compare coverage
4. Check viewport response, Undo/Redo, save/open and source-edit history with screenshots/log
5. Mark READY_FOR_MANUAL_TEST only after runtime UI and BE tests; DONE only after human sign-off

## Tiêu chí kiểm chứng

- [ ] Live command/selection/preview/commit/undo/save-open behavior is correct
- [ ] BE regression and UI smoke have actual logs
- [ ] Screenshots, expected-versus-actual and human sign-off recorded
- [ ] No placeholder actions; unresolved blockers prevent DONE

## Phụ thuộc task trong M05

`LAMYNUS-M05-L4-12-005-02`, `LAMYNUS-M05-L4-10-007-03`, `LAMYNUS-M05-L4-09-006-03`

## Hướng dẫn test tay

Use Pavé Sphere: set Count, then X/T, preview, compare coverage

## Nguồn và bằng chứng

- Canonical L3: `specs/05-ms05-gems-and-layout/04-febe-gem-pave-layout-and-azure/005-febe-pave-sphere-layout/l3.json`.
- Manual: `[{'manual_id': 'book2', 'filename': 'matrix_8_manual_book2.pdf', 'printed_page': 464, 'pdf_page_1based': 238, 'precision': 'section_heading'}, {'manual_id': 'book2', 'filename': 'matrix_8_manual_book2.pdf', 'printed_pages': [451, 464], 'pdf_pages_1based': [225, 238], 'precision': 'parent_l2_range'}]`.
- Ghi chú đối chiếu: Matrix 8 Book 2 printed 464–465: Pavé Sphere has Count or X/T layout mode and removal patterns; verify chosen coverage against actual surface.
- Repository pin **để kiểm chứng tại runtime**: `746a17f127897e921a57118b6caad08968602bf5`. Không có source checkout trong ZIP.
- Kết quả phải ghi trong: `implementation/evidence/M05/12-005/03/` (đúng fields trong `l4.json`).
- **Không đánh dấu DONE** nếu không có source audit, build/test log, fixture, geometry oracle và sign-off theo loại task.
