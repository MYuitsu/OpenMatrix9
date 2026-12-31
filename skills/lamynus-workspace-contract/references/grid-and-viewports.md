# Grid and native viewports

Target: milestones, own Lamynus scene/UI và Matrix9 như mô tả. Các số native tests/Qt-Coin/FreeCAD reports dưới đây là historical evidence, phải replay trên target mới. Runtime ownership theo [v2](../../lamynus-workflow/references/milestones-target.md), không link host cũ.


## Finite construction grid

The grid has **8 by 8 major cells**, each divided into **5 by 5 minor cells**, giving **40 by 40 minor cells**. Current Lamynus spacing is 1 mm minor and 5 mm major; the construction-plane extent is -20 to +20 mm on each axis. This is a bounded world grid, not an infinite screen overlay. Pan/zoom changes its screen position and scale; rotation follows the native camera.

Keep the grid unpickable, outside document geometry and excluded from model fit bounds. Viewport canvases are black (#000000); major lines are stronger than minor lines. Command/active UI uses Matrix green (#82B48C), with black text. New Curve edges use green (#008255). Own Lamynus scene/document/rendering implement the four-view behavior; FreeCAD is only the historical reference adapter.

Reference: user's finite grid screenshot (registry other_private_references key `matrix-finite-grid.png`; resolve docs/lamynus-reference-locations.json in checkout).

## Grid Snap ở đúng nửa bước

Người dùng duyệt ghi quy tắc này ngày 2026-11-21. Khi chỉ bật Grid Snap, bắt điểm chuột về vạch lưới gần nhất theo từng trục X và Y của CPlane. Khi điểm nằm đúng giữa hai vạch, chọn vạch có tọa độ lớn hơn trên trục đang xét, kể cả phía âm. Công thức là `floor(coordinate / step + 0.5) * step`.

Với bước 0,5 mm trong Looking Down và CPlane World Top, X thô `−2,25 mm` bắt về `−2,0 mm`. X thô `+2,25 mm` bắt về `+2,5 mm`. Khi kiểm hồi quy, xác nhận điểm thô đúng nửa bước, preview và điểm cuối Line đã lưu trùng nhau, rồi Undo. Bằng chứng đo trực tiếp Matrix9 và replay Lamynus nằm trong `docs/validation/2026-11-17-snaps-p07.md#lamynus-matches-the-matrix9-standalone-grid-snap-tie` của checkout.

## Giao điểm biểu kiến khi khởi động

Người dùng duyệt ghi quy tắc này ngày 2026-11-21. Lamynus bật sẵn tùy chọn giao điểm biểu kiến khi khởi động, giống Matrix9. Tùy chọn có hiệu lực khi bật **Int** để bắt điểm tại nơi hai đường giao nhau trên màn hình. Người dùng có thể đổi tùy chọn qua menu chuột phải của O-Snap hoặc lệnh `ApparentIntersections On/Off`.

Khi kiểm hồi quy, mở một phiên Lamynus mới, bật Int và kiểm hai đường khác cao độ chỉ giao nhau trên màn hình. Viewport phải hiện `Apparent Int` và Line phải nhận đúng điểm nguồn. Bằng chứng nằm trong `docs/validation/2026-11-17-snaps-p07.md#lamynus-starts-with-apparent-intersections-enabled` của checkout.

## Viewport titles and layout

Each native view has a small top-left label and a separate small dropdown arrow. Keep the original names: **Looking Down**, **Perspective**, **Side View**, **Through Finger**. Active label uses Matrix green; inactive labels use gray.

Clicking a label activates its own view. Double-clicking the label shows only that view; double-clicking again restores four views (4V). Dropdown **Maximize / Restore 4V** calls the same action. Tabs switch the active single view while maximized.

Preserve camera pose/zoom, geometry, selection, document Undo and an active point command while toggling. Native redraw may update automatic near/far clipping; this does not authorize resetting the camera. Restore native title chrome and display settings on workbench exit. Rebuild one title/menu per replaced view; respect active-document and native task restrictions.

Reference: user's viewport title and dropdown screenshot (registry other_private_references key `matrix-viewport-menu.png`; resolve docs/lamynus-reference-locations.json in checkout).

## Display modes and implementation limits

### Xoay viewport và False Object

Người dùng duyệt quy tắc riêng của Lamynus ngày 30-12-2026.

- Khi xoay ở Light hoặc High, giữ độ phân giải gốc của ô nhìn và MSAA 4×. Ưu tiên 60 FPS. Khi quá tải kéo dài, có thể giảm nhịp vẽ mà vẫn giữ độ phân giải và khử răng cưa.
- Mỗi viewport có chế độ hiển thị độc lập. Khi đổi chế độ qua menu, bảng Display hoặc CMD, chỉ cập nhật ô được chọn và đánh dấu đúng chế độ của ô đó.
- False Object tô đỏ mặt rời, mesh hở và khối chưa kín, xanh ngọc cho khối kín, vàng hổ phách khi chưa xác định được. Màu chỉ phục vụ kiểm tra độ kín, không sửa hình học hoặc màu gốc.

Xem bằng chứng trong checkout tại docs/validation/2026-12-29-viewport-motion-materials.md. Khi đo tốc độ xoay, kiểm tra độ phân giải và MSAA trong lúc kéo. Ghi rõ cảnh thử và GPU vì tốc độ thực tế phụ thuộc vào tải.

### Display menu and CAD wires

Keep the original display-mode names and mark the current mode. Wireframe, Shaded, Ghosted, X-Ray, Plastic, Shiny Plastic, Artistic, Ice, Render View and False Object are available in Lamynus. Keep unsupported modes and submenu operations visible and disabled.

User-approved CAD Wireframe contract (2026-10-08): for BReps, show native CAD boundaries and trimmed surface isocurves; suppress render-mesh triangle diagonals. Separate meshes retain polygon wire lines. Shaded fills native surfaces. Keep each viewport's mode independent, including neighboring Shaded views. Preserve source line RGB and source `m_wire_density` in `ViewObject.LamynusIsoCurveDensity` through geometry/preservation import and .lamx reopen. The viewport colour rule below supersedes the earlier display rule for source colours and dark edges; stored colour is unchanged.

### Object line colours (user instruction, 2026-10-30)

Except for gem wires, object lines and points in the viewport are green `#008255` when unselected and magenta `#FF00FF` when selected, independent of the stored object or layer colour. Do not recolour faces, mutate the document, change picking or add geometry merely to display these colours. The reference also requests face-midpoint lines on rectangular boxes and three great-circle lines on spheres, green normally and magenta when selected. Box and sphere guides are presentation-only. Current tested guide recognition covers six-face/twelve-triangle rectangular meshes and full single-face spherical meshes; broader representations and desktop screenshot parity remain unverified. The existing selected guide overlay can show through an unrelated foreground object. See `docs/validation/2026-10-30-object-line-colours.md`, `docs/validation/2026-10-30-rectangular-box-display.md`, and `docs/validation/2026-10-30-sphere-viewport-guides.md`.

Isocurves are display guides, unpickable and outside document geometry; native CAD edge/vertex picking remains available. Trim guides against pcurves/holes, skip interior guides on analytical planes except for the Round Diamond facet guides described below, and invalidate caches on shape/density/color changes. Adapt sources behind external/nested/reflected Links; on workbench exit restore canonical provider modes across documents before removing shared scene nodes, without forwarding stale Link modes into sources. Rendering must not change shapes, archive bytes/UUID graphs, source files or Undo.

Density semantics: -1 means boundaries only; 0 means knot wires; 1 adds an interior wire when there are no internal knots; N>=2 adds N-1 wires per knot span. Current display caps density at32 with a warning while retaining the raw source property. Display chord deflection0.005mm is not a geometry tolerance. Preview limits are4096 parameter lines per face,65536 points per guide and2 million points per object; report preview failure and keep CAD boundaries. Newly inserted providers normalize on the next workspace update/activation (currently a200ms timer).

Verified limits: affine compound previews do not retain distinct per-member density, and mixed affine preview children still default to1. ViewObject density edits currently affect display only; geometry-only export does not write these edits into native attributes. No new Rhino5 isocurve/pixel oracle exists. CAD display acceptance does not establish full openNURBS or equivalence to every Matrix/Rhino preset. Repository evidence: `docs/validation/2026-10-08-cad-wireframe.md` and its `cad-wireframe-20261008/summary.json`, resolved against the active Lamynus checkout; compact packaged checkpoint: [cad-wireframe-proof.json](../assets/cad-wireframe-proof.json).

Verify original names, active marks, double-click and dropdown toggles, independent view modes, exit/reactivation, document/view replacement and pending Polyline preservation. Check actual native geometry and both menu/mouse and CMD entry paths where available; matching screenshots alone is not acceptance.

For CAD display changes, use an independent planar BRep to detect unwanted triangle diagonals and verify face/edge picking; include a trimmed curved face with a hole, knot/density variants, a separate mesh, inactive external/nested reflected Links, edit/cache and .lamx reopen. Compare source/shape hashes, Undo and neighboring view images; run Lamynus UI Import/Export actions to cover the actual menu callback. Keep the supplied ring fixtures as regression. Report binary-bound evidence and unresolved properties rather than a completion percentage.

### Round Diamond Wireframe

Quy tắc Lamynus được duyệt ngày 2026-11-22. Trong Wireframe, gem chưa chọn lấy màu cơ sở từ layer của nhóm đá. Khi chọn gem, dùng màu magenta `#FF00FF`. Với Round Diamond, cạnh thật gần camera dày và sáng hơn, cạnh ở xa mảnh và nhạt hơn. Xác định độ sâu theo camera của từng viewport để nét thay đổi theo góc nhìn.

Trên nền đen, vẽ đường giữa theo hai hướng tham số U và V của từng mặt đá, cắt mỗi đường tại biên mặt. Các đường này rộng một pixel và chỉ dùng để hiển thị. Khi đối chiếu hình, dùng ảnh Top của chính Round Diamond. Xem [quy tắc cấp layer cho gem](../../lamynus-feature-port/references/feature-contract.md#gem-layer-palette) và bằng chứng trong checkout Lamynus tại `docs/validation/2026-11-22-round-wire-palette.md`.
