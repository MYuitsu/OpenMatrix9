---
name: lamynus-feature-port
description: Implement, review or specify a standalone Lamynus CAD command or document feature. Use for geometry, parameters, source selection, preview, commit, Undo and persistence under the owning milestone.
---

# Exact Lamynus feature trên nền độc lập

Áp dụng [nguyên tắc làm việc của bộ skill Lamynus](../lamynus-workflow/references/nguyen-tac-lam-viec.md).

Đọc [đích milestone và giao diện Matrix9](../lamynus-workflow/references/milestones-target.md). Resolve checkout, dùng workflow `search` rồi `feature <exact-ID>` và `route feature-port`; đọc spec trả về, migration/backend requirements và options/unknowns của đúng feature.

- Rust trước; [ownership/FFI](../lamynus-workflow/references/rust-first.md). Lamynus sở hữu model/session/transaction/history, UI đúng Matrix9; kernel adapter không giữ document. Chọn routine QymCAD và OCCT theo capability, không cả host/UI.
- Local milestone specs là nguồn triển khai người dùng đã chọn; không yêu cầu đọc lại PDF cho semantics đã mô tả. Chỉ đọc đúng manual/procedure khi có unknown thật sự ảnh hưởng quyết định. Giữ nguồn, inference và quyết định Lamynus riêng; không bịa defaults hoặc bật nhánh chưa có solver.
- Viết record `docs/features/<ID>.md` theo [feature-contract](references/feature-contract.md). Inputs/units/geometry/ownership/error/preview/commit/cancel/History/Undo/Redo/.lamx và UI routes phải có evidence theo đúng effect.
- Builder/History/Styles chỉ đọc khi workflow thực cần. T-Splines khác Clayoo/SubD; MatrixArt khác Emboss. ID/alias/context giữ nguyên, menu/CMD/F6/control dùng cùng dispatcher.
- Các native C++/FreeCAD slices là nguồn port adapter và replay intent; không phải target đã hoàn thành. Dùng build-validation cho executable mới khi đã có target/build config thật; chưa có thì ghi chưa triển khai, không dùng plugin load để đóng gate standalone.
- Đồng bộ [progress](../lamynus-workflow/references/progress.md): milestone runtime_implementation/status/traceability, README và ledger đúng phạm vi đã kiểm. Không ghi kết quả standalone vào v1.

## Tích hợp command từ icon đến input

Đọc [hợp đồng nguồn và viewport](../lamynus-workflow/references/source-and-viewport-contract.md) khi triển khai/sửa command CAD: làm cả phần hình học nguồn và viewport/preview/picking chịu ảnh hưởng trong cùng bàn giao; xác minh placement, trim, dung sai, freshness và scene sau commit/Undo/lưu mở khi liên quan. Nguồn được lấy mẫu vẫn cần đánh giá sai số; không coi hình đúng hoặc kernel pass riêng là hoàn tất command.

Khi kiểm tra command, cũng áp dụng mục “Kiểm tra từng lệnh” của hợp đồng trên: xác nhận phần có sẵn trước khi bổ sung preview nhẹ song song với exact và cập nhật cuối; không coi worker exact hoặc Light/High là đủ. Ghi trạng thái và evidence theo lệnh/mode trong `docs/validation/command-source-viewport-checklist.md` của checkout; làm phần thiếu trong cùng tác vụ trừ yêu cầu chỉ đọc rõ ràng.

Khi implement/port/sửa command, bắt buộc làm đồng bộ binding icon đúng feature/biến thể, thao tác mặc định khi gọi lệnh và tham số có phím tắt gạch chân theo mẫu Polyline. Đọc [hợp đồng icon/default/options](references/command-integration-contract.md) trước khi sửa handler hoặc UI command; chỉ kết luận command hoàn tất khi các trục này và kết quả thực đã được kiểm.

**Sculpt trong Lamynus.** Nút **−/+** chuyển cấp lưới thật. **Dyntopo** chia hoặc gộp tam giác cục bộ trong vùng cọ trên một bản sao mesh. Mỗi nét hoàn tất tạo đúng một bước Undo, kể cả các phần phản chiếu bằng Mirror. Người dùng duyệt ngày 03/12/2026.

**Sculpt theo nhóm và chuyển đổi trong Lamynus.** Pick another mesh chỉ đổi đích. Group chỉ sửa lưới tương thích, mỗi nét có một Undo chung. Sync mặc định theo tỷ lệ. Grid to NURBS mặc định 0,01 mm, chỉ tạo bản sao khi đạt dung sai và giữ nguyên hình học nguồn. Người dùng duyệt ngày 24/12/2026.

**Sculpt Mask trong Lamynus.** Mask lưu riêng trên từng đỉnh ở cấp lưới cố định cao nhất. Ẩn lớp phủ vẫn giữ bảo vệ. Mỗi nét hay bộ lọc có thay đổi tạo một Undo chung. Xóa Mask trước khi đổi cấp hoặc cấu trúc lưới. Người dùng duyệt ngày 26/12/2026.

**Face Set Paint trong Lamynus.** Face Set Paint lưu mã theo mặt gốc ở cấp lưới cố định cao nhất. New tạo một mã chung cho mỗi nét, Extend lấy mã ở mặt bắt đầu. Màu hiển thị không đổi vật liệu. Mask borders thay Mask bằng biên giữa các mã khác nhau. Mỗi nét có thay đổi tạo một Undo chung. Người dùng duyệt ngày 26/12/2026.

**Visibility của Face Sets trong Lamynus.** Visibility chỉ ẩn mặt trong Sculpt. Cọ và phép chọn bỏ qua mặt ẩn, giữ cố định cả đỉnh chung với phần ẩn. Show all khôi phục các nhóm trên lưới đích. Group áp dụng theo mã tương ứng, mỗi thay đổi tạo một Undo chung. Tệp .lamx lưu trạng thái ẩn, CAD vẫn hiển thị đầy đủ. Người dùng duyệt ngày 26/12/2026.

**Tạo Face Sets trong Lamynus.** From mask chọn mặt chưa ẩn có Mask trung bình trên các đỉnh đạt ngưỡng, mặc định 50%. From visible gộp mọi mặt chưa ẩn, kể cả mặt phía sau. Giữ nguyên trọng số Mask và nhóm ẩn. Group dùng một mã mới và một Undo chung. Người dùng duyệt ngày 26/12/2026.

**Auto split trong Lamynus.** By islands nối mặt qua cạnh chung. By angle chỉ nối qua cạnh có đúng hai mặt với góc giữa các pháp tuyến không vượt ngưỡng, mặc định 30°. Giữ nguyên Mask và nhóm ẩn. Mỗi vùng có mã riêng trên các lưới đích. Group dùng một Undo chung, không thêm Undo nếu mã không đổi. Người dùng duyệt ngày 26/12/2026.

**By sets, By UV và By material trong Lamynus.** By sets giữ ranh giới nhóm cũ và tách các phần rời. By UV so sánh cả hai đầu cạnh chung với dung sai 0,000001 mỗi trục. By material dùng mã vật liệu. Face slots gán riêng cho mặt đang hiện trong Sculpt, giữ nguyên hiển thị CAD. Lưới thiếu dữ liệu được bỏ qua. Giữ nguyên Mask, nhóm ẩn và một Undo chung khi có thay đổi. Người dùng duyệt ngày 27/12/2026.

## Nghiệp vụ đã duyệt cần đọc theo feature

**Sculpt trong Lamynus.** Nút **−/+** chuyển cấp lưới thật. **Dyntopo** chia hoặc gộp tam giác cục bộ trong vùng cọ trên một bản sao mesh. Mỗi nét hoàn tất tạo đúng một bước Undo, kể cả các phần phản chiếu bằng Mirror. Người dùng duyệt ngày 03/12/2026.

Chọn tài liệu theo phần đang sửa. Với tài liệu dài, tìm tên lệnh hoặc mode để đến đúng fixture.

| Khi làm việc với | Đọc phần liên quan |
|---|---|
| Gem Loader, màu layer của đá | [Bảng cỡ, tab và Depth %](references/feature-contract.md#gem-loader-size-catalog) · [màu theo nhóm đá](references/feature-contract.md#gem-layer-palette) |
| Mọi lệnh Curve, bao gồm MeanCurve | [Chuột, phím tắt, Enter, nhấp phải và biến thể theo từng lệnh](../lamynus-ui/references/curve-input.md) |
| Mọi lệnh Surface, kể cả Sweep History và các ô bổ sung của gói Matrix | [Chuột, phím tắt, xác nhận từng bước và kéo tay nắm](../lamynus-ui/references/surface-input.md) |
| Nhập điểm, nhấp phải, parser, preview hoặc redraw | [Tương tác Curve và hình học có hướng](references/interactive-geometry-regressions.md) |
| 3DM, clipboard, STL, worker 60%, Int sau import, xuất mặt trim | [Trao đổi hình học](references/rhino5-3dm-contract.md) |
| Box, Sphere, FitPoints, AroundCurve hoặc Tangent | [Cách dựng và chọn nghiệm](references/solid-box-sphere-contract.md) · [phục hồi khi thiếu bộ nhớ](references/box-sphere-recovery.md) |
| DupEdge, DupBorder, ExtractIsocurve, ExtractWireframe, Surface Snap, Shell, Extract Surface, Fillet Edge, PipeChain, Length hoặc Sphere AroundCurve chọn cạnh | [Chọn đúng cạnh/mặt nguồn, placement và Undo](references/brep-selection-and-extraction.md) |
| Boolean Builder, Two Objects, Union, Difference, Intersection, Split hoặc compound BRep | [Preview, kết quả hình học và placement](references/boolean-regressions.md) |
| Prompt Solid, Text, đùn, Pipe, Cone, Boss, Slab hoặc Rib | [Option và quy tắc của từng lệnh Solid](references/solid-prompt-contract.md) |
| Document, scene, group, block và ID | [Document và scene](references/document-scene-contract.md) |
| Ring Builder, History và preset của ring | [Họ ring builder và style](references/builder-family-contract.md) |
| Prong, metal, bead và khối lượng | [Quy tắc Settings](references/settings-prong-metal-contract.md) |
| Chọn giữa lệnh tích hợp và add-on, đo chi phí trên bản vẽ lớn | [Hiệu năng add-on](references/addon-performance.md) |

## Trạng thái chọn nguồn và tùy chọn (người dùng duyệt 30/12/2026)

- Bấm trượt khi đang chọn nguồn hoặc cạnh giữ nguyên lựa chọn. Không đổi loại hình học hay tự chốt lệnh. Với DupEdge trên BRep, kiểm trường hợp chưa chọn cạnh và trường hợp chọn hai cạnh rồi bấm trượt.
- Dùng cùng bộ xử lý cho tùy chọn hợp lệ trước và sau khi chọn đối tượng qua Menu, CMD và Icon History. Giữ giá trị đã chọn khi chuyển bước. Đối chiếu giá trị, hình học sau xác nhận và Undo. Tùy chọn chỉ hợp lệ ở bước sau vẫn chờ đúng bước đó.
- Đổi DPI trong phiên không làm mất lựa chọn hoặc nút CMD. Kiểm vùng bấm thực tế sau khi xuống dòng hoặc cuộn theo hướng dẫn trong lamynus-ui.

## Thư viện mẫu Builder (người dùng duyệt 30/12/2026)

- Trong Signet, Eternity và Knot, Styles và hai tùy chọn CMD `StyleSave=tên`, `Style=tên` dùng chung bộ xử lý qua Menu, CMD và Icon History. Mỗi lệnh có thư viện riêng, cho phép trùng tên giữa các lệnh. Mở mẫu chỉ cập nhật xem trước, xác nhận tạo một bước Undo. Mẫu lỗi giữ nguyên thông số.
- Khi đã chọn Ring Rail, cỡ theo rail. Khi chưa có rail, nạp đồng thời hệ cỡ và trị số từ mẫu. Kiểm đường kính và kết quả sau xác nhận.
- Với Knot, Reset Grid và `Grid=` xóa lưới tùy chỉnh để khôi phục lưới mặc định, giữ kích thước. Chuỗi X tường minh của mẫu đã lưu vẫn là lưới tùy chỉnh. Đối chiếu hình xem trước và hình sau khi tạo.
- Kiểm phản hồi Copy tức thời và dán văn bản một dòng sau Undo theo lamynus-ui.

## Cập nhật nghiệp vụ sau khi code

Sau code và kiểm tra, nếu nghiệp vụ đổi, trình bày nội dung trước/sau và hỏi có lưu vào skill không. Yêu cầu cập nhật skill đã có cho chính thay đổi là đủ, không hỏi lại. Xem [quy tắc chung](../lamynus-workflow/references/business-rule-updates.md). Ghi evidence kỹ thuật riêng, không coi nó là đồng ý nghiệp vụ mới.
