# LAMYNUS-TOP11-005 — Explode

<!-- rhino-core-edit-result-20261011:start -->
Rust admission và native CAD Edit GeometryResult đã triển khai trên solver sẵn có.
Runtime14/15 đã đạt các hồi quy CAD/lệnh/guard và cold reload; callback abort còn thất bại 2/5 kiểm tra Redo.
Runtime15: Dimension NaN/Infinity 10/10, callback font/đồ họa và lỗi đúng Explode/source 12/12; dùng lại kiểm finite Rust.
Full Rust 808 đạt; bằng chứng native giữ riêng theo plugin, không suy thành nghiệm thu toàn chương.
**RCORE-01 đang triển khai**, không đóng consumer/lifecycle hay yêu cầu gốc.
[Bằng chứng, lỗi đang mở và bước tiếp](../validation/2026-10-11-rhino-core-edit-result.md).
<!-- rhino-core-edit-result-20261011:end -->

Source engineering contract: `specs/01-core/lamynus-top11-005-explode.md`. Matrix 8 Book 1 PDF pp.84–85
re-read through continuation to the next command heading on 2026-10-09.
Original PDF remains an ignored reference, excluded from runtime resources.

Implemented slice: Polycurve edges, polysurface faces, compound children and Mesh connected components; source groups/world placement/display fields preserved. The supported block/text/dimension/cage adapters are native validated; see the shared contract for rejected types and limits.

Invocation: stable menu/F6 `LAMYNUS_TopIconExplode` and CMD `Explode`. The
[shared native Edit contract](edit-native-contract.md) distinguishes manual
facts from host options/defaults, geometry types, tolerance, lifecycle and limits.

Validation of the earlier geometry slice: options `build/edit_options_smoke-1/19b793add82d48de9e92ffcbf2c43343/results.json` — 57/57;
core `build/edit_commands_smoke-1/4ebfad5e7e844c999ca94dc0a4493dea/results.json` — 115/115. Fixtures use exact feature IDs.
Both FreeCAD processes exited 0. Matching SDK build passed; Rust 140 tests
and Python 23 tests passed. Current regression reports and audit limitations
are in [implementation ledger](../lamynus-progress.json).

Status: partially_implemented; validated_supported_slice.
Explicit CMD Explode expands native/retained embedded blocks; menu/F6 preserves
instances. Native Draft/ShapeString annotations, current dimensions and cage
components, plus retained3DM current exact boundaries, use atomic typed adapters.
Native Label retains leader/frame graphics; dimension arrows use current Coin
primitive outlines and angular arcs use analytic native geometry. Geometric
block members preserve supported display attributes and source labels.
Unavailable fonts, view-dependent annotations and unsupported custom arrows
reject atomically. Ordinary Explode breaks affected Join/Surface History
records; it remains a snapshot operation. Full Matrix/Gem History,
document-tolerance compatibility, rich styles and exhaustive topology remain open.

Final SDK: retained3DM40/40
build/edit_3dm_special_smoke-1/2f68c35673a44bfba6f26c318c833ea7/results.json;
native25/25 build/edit_special_types_smoke-1/b52b0d2757dc464c8b6ccd91a864d5ef/results.json.
Core115/115 and options57/57 final SDK regressions pass. See the
[validation record](../validation/2026-10-09-edit-history-special-types.md).
