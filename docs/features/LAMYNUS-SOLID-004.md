# LAMYNUS-SOLID-004 — Boolean2Objects

<!-- rhino-core-edit-result-20261011:start -->
Rust admission và native CAD Edit GeometryResult đã triển khai trên solver sẵn có.
Runtime14/15 đã đạt các hồi quy CAD/lệnh/guard và cold reload; callback abort còn thất bại 2/5 kiểm tra Redo.
Runtime15: Dimension NaN/Infinity 10/10, callback font/đồ họa và lỗi đúng Explode/source 12/12; dùng lại kiểm finite Rust.
Full Rust 808 đạt; bằng chứng native giữ riêng theo plugin, không suy thành nghiệm thu toàn chương.
**RCORE-01 đang triển khai**, không đóng consumer/lifecycle hay yêu cầu gốc.
[Bằng chứng, lỗi đang mở và bước tiếp](../validation/2026-10-11-rhino-core-edit-result.md).
<!-- rhino-core-edit-result-20261011:end -->

Source engineering contract: `specs/04-solid/lamynus-solid-004-boolean-two-objects.md`. Matrix 8 Book 1 PDF pp.224
re-read through continuation to the next command heading on 2026-10-09.
Original PDF remains an ignored reference, excluded from runtime resources.

Implemented slice: Exactly two same-category BRep solid/surface or closed Mesh inputs; five Union/A-B/B-A/Common/XOR modes, DeleteInput and persistence. Exhaustive topology and live History remain unverified.

Invocation: stable menu/F6 `LAMYNUS_SolidBooleanTwoObjects` and CMD `Boolean2Objects`. The
[shared native Edit contract](edit-native-contract.md) distinguishes manual
facts from host options/defaults, geometry types, tolerance, lifecycle and limits.

Validation: options `build/edit_options_smoke-1/19b793add82d48de9e92ffcbf2c43343/results.json` — 57/57;
core `build/edit_commands_smoke-1/4ebfad5e7e844c999ca94dc0a4493dea/results.json` — 115/115. Fixtures use exact feature IDs.
Both FreeCAD processes exited 0. Matching SDK build passed; Rust 140 tests
and Python 23 tests passed. Current regression reports and audit limitations
are in [implementation ledger](../lamynus-progress.json).

Status: `partially_implemented`, `validated_supported_slice`. Source edits do
not recompute snapshot results. Live Matrix History, annotation/block/cage
adapters, document-tolerance compatibility and exhaustive topology remain open.

## Standalone checkpoint — 2026-10-28

The current standalone Rust command accepts BRep picks while running, with at
most two newly picked objects and Undo of the last pick. The current U/D/I
implementation executes immediately and deletes inputs; it does not yet meet
the documented five-state preview/cycling or DeleteInput contract. The earlier
FreeCAD slice above is historical and does not prove those standalone features.
See the [Solid audit](../validation/2026-10-28-solid-audit.md).

The additional BRep results B−A and symmetric difference are now available as
operation actions and measured by automated tests. They still execute
immediately and delete inputs; preview/cycling and DeleteInput remain open.

The later standalone checkpoint in the audit supersedes that last paragraph:
five-state BRep wire preview, Next/viewport cycling, Enter confirmation and
DeleteInput are now partially implemented and automatically exercised. The
preview does not yet hide input display; human desktop acceptance and the
other geometry categories are still open.

The subsequent transient-visibility checkpoint in the audit adds GPU source
masking during preview and restoration without document visibility edits.
Real desktop and human UI acceptance remain open.

A reopened sphere/box fixture exposed incorrect Boolean results after a pure
translation converted the box through the general affine native adapter. The
translation path now retains exact OCCT geometry; five previews at two display
profiles and Undo/Redo passed for the fixture. [Evidence and limits](../validation/2026-11-12-boolean-two-placed-source.md).

Non-rigid B-rep object placements are temporarily refused by the product Boolean paths after a non-uniform scale fixture produced an incorrect result. This guard does not certify previously baked affine B-rep sources or direct kernel calls; see the same evidence for scope.
