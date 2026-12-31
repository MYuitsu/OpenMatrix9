# LAMYNUS-M06-L4-14-005-01 — Bezel Builder Under Bezel And Gallery: Chốt dữ liệu/API và fixture

**Owner:** `LAMYNUS-L2-04-14` · **L3:** `LAMYNUS-L3-04-14-005` · **capability:** `cap.04-14.bezel-builder-under-bezel-and-gallery` · **E11/M06**
**Stack:** Rust + OCCT qua FFI đã được audit; đọc `planning/M06/M06_IMPLEMENTATION_CONTRACT.md`.
**State:** `PLANNED_NOT_EXECUTED`; G00/E10 chưa được chứng minh PASS. Không có source implementation được xác nhận từ ZIP.

## Đầu vào và nguồn

- Canonical spec: `specs/06-ms06-settings-and-prongs/01-febe-head-and-bezel-brep-settings/005-febe-bezel-builder-under-bezel-and-gallery/l3.json`.
- Matrix 8 Book 2: printed [468, 497]/pdf [242, 271] (parent_l2_range); target PDF pages [249, 251, 252].
- Sách 2 trang in 475–478, Bezel Modes.
- Input: bezel có liên kết gem và chọn mode Under Bezel hoặc Gallery Rail.
- Controls: bezel height, base/top thickness, profile, vertical placement.

## Phạm vi đúng 1 thay đổi

Đọc L3, manual và mã nguồn thực, mô tả typed request/result, giới hạn ownership, kiểm chứng dependencies và tạo fixtures theo provenance. Không cài đặt hình học hay GUI trong task này.

**Target invariant:** under-bezel và rail liên kết đồng trục với gem, có clearance và topology hợp lệ.

## Thứ tự làm, từng bước

1. Đọc specs/06-ms06-settings-and-prongs/01-febe-head-and-bezel-brep-settings/005-febe-bezel-builder-under-bezel-and-gallery/l3.json và tài liệu matrix_8_manual_book2.pdf trang PDF [249, 251, 252]; phân biệt manual fact và engineering proposal.
2. Khoanh input/constraints của Under-Bezel & Gallery; đọc các owner-module dependencies ['LAMYNUS-L2-04-09', 'LAMYNUS-L2-01-09', 'LAMYNUS-L2-03-11'].
3. Ở source checkout thực, chạy git rev-parse HEAD, đọc AGENTS.md nếu có, tìm API, phân loại REUSE/ADAPT/ADD và ghi code path + signature.
4. Chốt typed request/result/error, feature references, units/tolerance from G00; xác nhận E10 gem contract, không tạo API giả.
5. Soạn tối thiểu 3 fixtures VALID/INVALID/UPDATE: provenance, source SHA, expected numeric properties và test owner.

## Dependencies

- Gate ngoài: G00_PASS + E10_PASS + frozen gem input contract.
- L4 nội bộ: không có; được phép đọc/sửa spec trước gates, KHÔNG code runtime.

## Acceptance / tests

- [ ] Schema/contract linter verifies required fields, no missing source provenance, fixture metadata non-empty
- [ ] Cross-module call graph ownership check: no 90-after dependency, no geometry invoked from UI
- [ ] Attempt negative fixture in contract validator; reject unsupported/invalid params without code stub

## Manual UI

Không nghiệm thu GUI ở task contract/BE này; task FEBE/QA sẽ kiểm tra sau.

## Lỗi phải xử lý

- rail trùng bezel; profile lỗi; zero wall; thiếu parent bezel.
- Panic/kernel failure/Cancel phải rollback, không thay đổi model/ID/scene một phần.

## Bằng chứng và Done

- [ ] Contract and fixture manifests reviewed and stored at declared evidence paths
- [ ] Known source paths+ABI signatures locally verified; no unverified REUSE claim
- [ ] Local source/audit evidence provided; coding remains BLOCKED until G00/E10 PASS

**Evidence paths (planned, not created):** `implementation/evidence/M06/LAMYNUS-L3-04-14-005/contract-and-source-audit.json`, `implementation/fixtures/M06/LAMYNUS-L3-04-14-005/fixture-manifest.json`

**Khi thiếu điều kiện:** ghi `BLOCKED_SOURCE`, `BLOCKED_GATE`, `BLOCKED_REFERENCE` hoặc `BLOCKED_TOOLCHAIN`, lưu thông tin có thể tái hiện; không viết mock/stub để tuyên bố PASS.

L4 metadata chi tiết: [l4.json](l4.json).
