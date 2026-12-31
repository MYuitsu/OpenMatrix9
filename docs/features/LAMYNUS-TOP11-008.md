# LAMYNUS-TOP11-008 — Join

<!-- rhino-core-edit-result-20261011:start -->
Rust admission và native CAD Edit GeometryResult đã triển khai trên solver sẵn có.
Runtime14/15 đã đạt các hồi quy CAD/lệnh/guard và cold reload; callback abort còn thất bại 2/5 kiểm tra Redo.
Runtime15: Dimension NaN/Infinity 10/10, callback font/đồ họa và lỗi đúng Explode/source 12/12; dùng lại kiểm finite Rust.
Full Rust 808 đạt; bằng chứng native giữ riêng theo plugin, không suy thành nghiệm thu toàn chương.
**RCORE-01 đang triển khai**, không đóng consumer/lifecycle hay yêu cầu gốc.
[Bằng chứng, lỗi đang mở và bước tiếp](../validation/2026-10-11-rhino-core-edit-result.md).
<!-- rhino-core-edit-result-20261011:end -->

<!-- rhino-core-tolerance-workers:start -->
Current follow-up: [validated Join tolerance and worker increment](../validation/2026-10-09-rhino-core-tolerance-workers.md). Previous validation below is historical.
<!-- rhino-core-tolerance-workers:end -->

Source engineering contract: `specs/01-core/lamynus-top11-008-join.md`. Matrix 8 Book 1 PDF pp.85–86
re-read through continuation to the next command heading on 2026-10-09.
Original PDF remains an ignored reference, excluded from runtime resources.

Implemented slice: Curve endpoint midpoint snapping and sewn surface shells with Rust-resolved document/explicit/legacy cutoff, backend floor rejection and persisted actual tolerance/context. Full topology and rich History remain unverified.

Invocation: stable menu/F6 `LAMYNUS_TopIconJoin` and CMD `Join`. The
[shared native Edit contract](edit-native-contract.md) distinguishes manual
facts from host options/defaults, geometry types, tolerance, lifecycle and limits.

Validation: options `build/edit_options_smoke-1/19b793add82d48de9e92ffcbf2c43343/results.json` — 57/57;
core `build/edit_commands_smoke-1/4ebfad5e7e844c999ca94dc0a4493dea/results.json` — 115/115. Fixtures use exact feature IDs.
Both FreeCAD processes exited 0. Matching SDK build passed; Rust 140 tests
and Python 23 tests passed. Current regression reports and audit limitations
are in [implementation ledger](../lamynus-progress.json).

Status: `partially_implemented`, `validated_supported_slice`. Ordinary Join
results are snapshots. The separate [Join History contract](history-native-contract.md)
records the supported associative curve workflow and its later validation.
Full Matrix History, operation-wide tolerance coverage and exhaustive topology
remain open.
