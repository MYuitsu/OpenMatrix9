---
name: openmatrix9-feature-port
description: Implement, review or specify a standalone OpenMatrix9 CAD command or document feature. Use for geometry, parameters, source selection, preview, commit, Undo and persistence under the owning milestone.
---

# Exact OM9 feature trên nền độc lập

Áp dụng [nguyên tắc làm việc của bộ skill OpenMatrix9](../openmatrix9-workflow/references/nguyen-tac-lam-viec.md).

Đọc [đích milestone và giao diện Matrix9](../openmatrix9-workflow/references/milestones-target.md). Resolve checkout, dùng workflow `search` rồi `feature <exact-ID>` và `route feature-port`; đọc spec trả về, migration/backend requirements và options/unknowns của đúng feature.

- Rust trước; [ownership/FFI](../openmatrix9-workflow/references/rust-first.md). OM9 sở hữu model/session/transaction/history, UI đúng Matrix9; kernel adapter không giữ document. Chọn routine QymCAD và OCCT theo capability, không cả host/UI.
- Local milestone specs là nguồn triển khai người dùng đã chọn; không yêu cầu đọc lại PDF cho semantics đã mô tả. Chỉ đọc đúng manual/procedure khi có unknown thật sự ảnh hưởng quyết định. Giữ nguồn, inference và quyết định OM9 riêng; không bịa defaults hoặc bật nhánh chưa có solver.
- Viết record `docs/features/<ID>.md` theo [feature-contract](references/feature-contract.md). Inputs/units/geometry/ownership/error/preview/commit/cancel/History/Undo/Redo/.om9 và UI routes phải có evidence theo đúng effect.
- Builder/History/Styles chỉ đọc khi workflow thực cần. T-Splines khác Clayoo/SubD (menu SubD là TSClay, xem bảng dưới); MatrixArt khác Emboss. ID/alias/context giữ nguyên, menu/CMD/F6/control dùng cùng dispatcher.
- Các native C++/FreeCAD slices là nguồn port adapter và replay intent; không phải target đã hoàn thành. Dùng build-validation cho executable mới khi đã có target/build config thật; chưa có thì ghi chưa triển khai, không dùng plugin load để đóng gate standalone.
- Đồng bộ [progress](../openmatrix9-workflow/references/progress.md): milestone runtime_implementation/status/traceability, README và ledger đúng phạm vi đã kiểm. Không ghi kết quả standalone vào v1.

## Tích hợp command từ icon đến input

Đọc [hợp đồng nguồn và viewport](../openmatrix9-workflow/references/source-and-viewport-contract.md) khi triển khai/sửa command CAD: làm cả phần hình học nguồn và viewport/preview/picking chịu ảnh hưởng trong cùng bàn giao; xác minh placement, trim, dung sai, freshness và scene sau commit/Undo/lưu mở khi liên quan. Nguồn được lấy mẫu vẫn cần đánh giá sai số; không coi hình đúng hoặc kernel pass riêng là hoàn tất command.

Khi kiểm tra command, cũng áp dụng mục “Kiểm tra từng lệnh” của hợp đồng trên: xác nhận phần có sẵn trước khi bổ sung preview nhẹ song song với exact và cập nhật cuối; không coi worker exact hoặc Light/High là đủ. Ghi trạng thái và evidence theo lệnh/mode trong `docs/validation/command-source-viewport-checklist.md` của checkout; làm phần thiếu trong cùng tác vụ trừ yêu cầu chỉ đọc rõ ràng.

Khi implement/port/sửa command, bắt buộc làm đồng bộ binding icon đúng feature/biến thể, thao tác mặc định khi gọi lệnh và tham số có phím tắt gạch chân theo mẫu Polyline. Đọc [hợp đồng icon/default/options](references/command-integration-contract.md) trước khi sửa handler hoặc UI command; chỉ kết luận command hoàn tất khi các trục này và kết quả thực đã được kiểm.

**Sculpt trong OM9.** Nút **−/+** chuyển cấp lưới thật. **Dyntopo** chia hoặc gộp tam giác cục bộ trong vùng cọ trên một bản sao mesh. Mỗi nét hoàn tất tạo đúng một bước Undo, kể cả các phần phản chiếu bằng Mirror. Người dùng duyệt ngày 03/12/2026.

## Nghiệp vụ đã duyệt cần đọc theo feature

**Sculpt trong OM9.** Nút **−/+** chuyển cấp lưới thật. **Dyntopo** chia hoặc gộp tam giác cục bộ trong vùng cọ trên một bản sao mesh. Mỗi nét hoàn tất tạo đúng một bước Undo, kể cả các phần phản chiếu bằng Mirror. Người dùng duyệt ngày 03/12/2026.

Chọn tài liệu theo phần đang sửa. Với tài liệu dài, tìm tên lệnh hoặc mode để đến đúng fixture.

| Khi làm việc với | Đọc phần liên quan |
|---|---|
| Gem Loader, màu layer của đá | [Bảng cỡ, tab và Depth %](references/feature-contract.md#gem-loader-size-catalog) · [màu theo nhóm đá](references/feature-contract.md#gem-layer-palette) |
| Nhập điểm, nhấp phải, parser, preview hoặc redraw | [Tương tác Curve và hình học có hướng](references/interactive-geometry-regressions.md) |
| 3DM, clipboard, STL, worker 60%, Int sau import, xuất mặt trim | [Trao đổi hình học](references/rhino5-3dm-contract.md) |
| Box, Sphere, FitPoints, AroundCurve hoặc Tangent | [Cách dựng và chọn nghiệm](references/solid-box-sphere-contract.md) · [phục hồi khi thiếu bộ nhớ](references/box-sphere-recovery.md) |
| DupEdge, DupBorder, ExtractIsocurve, ExtractWireframe, Surface Snap, Shell, Extract Surface, Fillet Edge, PipeChain, Length hoặc Sphere AroundCurve chọn cạnh | [Chọn đúng cạnh/mặt nguồn, placement và Undo](references/brep-selection-and-extraction.md) |
| Boolean Builder, Two Objects, Union, Difference, Intersection, Split hoặc compound BRep | [Preview, kết quả hình học và placement](references/boolean-regressions.md) |
| Prompt Solid, Text, đùn, Pipe, Cone, Boss, Slab hoặc Rib | [Option và quy tắc của từng lệnh Solid](references/solid-prompt-contract.md) |
| Document, scene, group, block và ID | [Document và scene](references/document-scene-contract.md) |
| Ring Builder, History và preset của ring | [Họ ring builder và style](references/builder-family-contract.md) |
| Menu Builder (15 lệnh), bảng Builder, menu SubD/TSClay, TSClayHub | [Builder và TSClay đã duyệt](references/builder-tsclay-contract.md) |
| Prong, metal, bead và khối lượng | [Quy tắc Settings](references/settings-prong-metal-contract.md) |
| Chọn giữa lệnh tích hợp và add-on, đo chi phí trên bản vẽ lớn | [Hiệu năng add-on](references/addon-performance.md) |

## Cập nhật nghiệp vụ sau khi code

Sau code và kiểm tra, nếu nghiệp vụ đổi, trình bày nội dung trước/sau và hỏi có lưu vào skill không. Yêu cầu cập nhật skill đã có cho chính thay đổi là đủ, không hỏi lại. Xem [quy tắc chung](../openmatrix9-workflow/references/business-rule-updates.md). Ghi evidence kỹ thuật riêng, không coi nó là đồng ý nghiệp vụ mới.
