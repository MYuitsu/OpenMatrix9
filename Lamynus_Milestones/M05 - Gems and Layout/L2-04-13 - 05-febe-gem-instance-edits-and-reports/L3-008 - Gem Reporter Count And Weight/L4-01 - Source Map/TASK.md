# LAMYNUS-M05-L4-13-008-01 — Gem Reporter Count And Weight

**Stage:** E10 (M05) | **Owner:** `LAMYNUS-L2-04-13` | **Parent:** `LAMYNUS-L3-04-13-008` | **Phase:** `SOURCE_AUDIT_CONTRACT`.

**Trạng thái:** `PLANNED_BLOCKED_G00_E09`. Đây là **kế hoạch**, không phải code hay test đã chạy.

## Mục tiêu và hợp đồng

aggregate stones by shape/size and calculated mass.

- **Input dự kiến:** scene gem instance collection and reported unit/density basis.
- **Output dự kiến:** count, grouping and estimated carat/weight with provenance.
- **Kiểm tra độc lập/lỗi trọng yếu:** never present an estimate as exact stone weight; hidden/duplicate instances policy specified.
- **Ranh giới:** Gem metadata owner là CAD Base, không nhân đôi.. Không tạo ra tính năng do M06/M07 sở hữu.

## Điều kiện bắt buộc

- [ ] G00-01..G00-07 PASS, documented license/legal approval
- [ ] E01..E09 PASS with actual test evidence and compatible contracts
- [ ] QymCAD HEAD == pinned SHA or explicit approved rebaseline
- [ ] Relevant module source/contract audited locally; never infer paths from planning ZIP
- [ ] Rust-first app + OCCT C++ bridge for OCCT operations; approved FFI boundary

## Các bước Luna phải thực hiện

1. Inspect local pinned source; git rev-parse HEAD; cargo metadata; AGENTS/CLAUDE rules; license scope; source API and tests
2. Select REUSE, ADAPT or ADD with source file:line proof; list actual affected crate paths
3. Inspect owning service and callers; resolve BE/FEBE split and document rollback strategy
4. Record exact command surface in Matrix 8 Book 2 without assuming original command names exist in Lamynus
5. If G00 or E09 is missing, only produce contract/audit and BLOCKED evidence, NOT feature completion

## Tiêu chí kiểm chứng

- [ ] Source path ownership, QymCAD symbol and line ranges verified locally
- [ ] REUSE/ADAPT/ADD decision backed by local source evidence
- [ ] Typed input/output and ABI boundary reviewed
- [ ] Dependencies and acceptance oracle recorded

## Phụ thuộc task trong M05

Không có task L4 nội bộ (vẫn phải PASS G00 và E09).

## Hướng dẫn test tay

Không áp dụng cho giai đoạn này; không giả mạo bằng chứng kiểm thử thủ công.

## Nguồn và bằng chứng

- Canonical L3: `specs/05-ms05-gems-and-layout/05-febe-gem-instance-edits-and-reports/008-febe-gem-reporter-count-and-weight/l3.json`.
- Manual: `[{'manual_id': 'book2', 'filename': 'matrix_8_manual_book2.pdf', 'printed_page': 450, 'pdf_page_1based': 224, 'precision': 'section_heading'}, {'manual_id': 'book2', 'filename': 'matrix_8_manual_book2.pdf', 'printed_pages': [450, 467], 'pdf_pages_1based': [224, 241], 'precision': 'parent_l2_range'}]`.
- Ghi chú đối chiếu: Manual references inherited from canonical L3; if parent_l2_range only, do not present as command-level proof. Reinspect relevant PDF pages before asserting behavior.
- Repository pin **để kiểm chứng tại runtime**: `746a17f127897e921a57118b6caad08968602bf5`. Không có source checkout trong ZIP.
- Kết quả phải ghi trong: `implementation/evidence/M05/13-008/01/` (đúng fields trong `l4.json`).
- **Không đánh dấu DONE** nếu không có source audit, build/test log, fixture, geometry oracle và sign-off theo loại task.
