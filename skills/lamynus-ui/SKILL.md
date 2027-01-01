---
name: lamynus-ui
description: Implement or review how menus, sidebar, F6, CMD and viewports respond to input in standalone Lamynus. Includes Project Manager interactions, catalog import, Info drafts and Job Bags.
---

# Giao diện Matrix9, implementation Lamynus độc lập

Giữ File–Reset ở đầu, tiếp theo là Lịch sử, Display, Snaps, Info & Settings. Trong bố cục Lamynus, xếp 12 nhóm thành 2 cột × 6 hàng cạnh lưới lệnh 5 × 4. Chỉ viết tắt tên khi thiếu chỗ và hiện tên đầy đủ khi rê chuột. Giữ Main Menu và Top 11 gọn, tăng cỡ nút Snaps và Info & Settings trong giới hạn chiều rộng thanh bên. Đặt 11 lệnh nhanh và F6 thành hai hàng đủ chiều ngang ngay trên Layers. Hai phần thuộc Main Menu và cùng thu gọn. Giữ nguyên cách xếp nhóm và lệnh của Classic.

Giữ tối đa chín lệnh gần nhất cùng Undo và Redo trên một hàng để lưới không dịch chuyển. Ở thanh trái đủ rộng, đặt hai ô chọn độ chi tiết và chế độ hiển thị ngay trên tiêu đề Display.

Mặc định dùng tiếng Anh cho hồ sơ Matrix mới và giữ nguyên lựa chọn ngôn ngữ mà người dùng đã lưu.

Builder giữ nguyên số nhập từ CMD và MCP khi vẽ lại giao diện. Chỉ áp dụng bước thanh trượt khi người dùng chỉnh thanh trượt.

Menu, CMD và Icon History dùng chung bộ điều phối. Chỉ cập nhật lệnh lặp sau khi hoàn tất thành công, kể cả khi xử lý nền. Kiểm thử theo thứ tự độ chính xác hình học, thao tác chuột và tối ưu hiệu năng.

Áp dụng [nguyên tắc làm việc của bộ skill Lamynus](../lamynus-workflow/references/nguyen-tac-lam-viec.md).

Đọc [đích milestone](../lamynus-workflow/references/milestones-target.md) và bản ghi của thành phần đang sửa. Khi thay đổi grid, CMD hoặc bố cục mặc định, đối chiếu [workspace contract](../lamynus-workspace-contract/SKILL.md). Giữ UI và hành vi Matrix9. QymCAD chỉ cung cấp routine tham khảo.

1. Chọn `route ui-menu`, `route ui-viewports` hoặc `route project-manager`, rồi tra ID của tính năng. Với menu, đọc thêm `Resources/menu/layout.json`. [Nguồn theo thành phần](references/ui-evidence.md) chỉ tới milestone tương ứng.
2. Rust sở hữu UI/session state và dispatcher; UI/scene adapter hiển thị snapshot, gửi event. Menu/CMD/F6/control dùng cùng schema, giữ names/options/units/Enter/Esc/focus/lifecycle; command chưa kiểm chứng visible-disabled với lý do.
3. Own camera/scene/picking/document và bốn view phải thao tác thật. Tái dùng routine QymCAD/framework sau rà dependencies/license, không đem workflow upstream vào sản phẩm hoặc gọi FreeCAD views trong target.
4. Dùng authored assets và palette/meaning đã duyệt; không trích thương mại để ship. Runtime không phụ thuộc ref/manuals/đường dẫn máy này. Missing reference tra `docs/lamynus-reference-locations.json`, không tự thay bằng screenshot QymCAD.
5. [Build-validation](../lamynus-build-validation/SKILL.md) kiểm actual app/screenshot/pointer/DPI/lifecycle. Old Qt/Coin/FreeCAD fixtures chỉ là baseline nguồn port. Sync milestone và ledger đúng evidence.

Khi sửa màu, chữ hoặc cách trình bày popup/dock/Builder, dùng [ui-theme](../lamynus-ui-theme/SKILL.md). Vẽ lại biểu tượng thuộc [icons](../lamynus-icons/SKILL.md). Hành vi ẩn, khóa, chọn đối tượng hoặc đổi layer hiện hành thuộc [layers-contract](../lamynus-layers-contract/SKILL.md).

[Command/grid theme](references/command-grid-theme.md) và workspace references giữ Command xanh, canvas đen, finite world grid, titles/dropdowns, pinned copyable CMD và Line/Polyline interaction đã duyệt. Defaults/unknowns không lấy từ upstream. UI giống hình không chứng minh solver đã hoạt động.

Khi sửa focus, phím tắt hoặc quyền nhập giữa viewport và CMD, đọc [tương tác viewport và CMD](references/viewport-interaction.md).

## La bàn Sculpt (người dùng duyệt 2026-12-03)

Trong Sculpt, bấm **X** để chọn mặt **Right** (+X thế giới), **Y** để chọn **Front** (−Y thế giới) và **Z** để chọn **Top** (+Z thế giới). Dùng phép chiếu song song cho cả ba mặt, kể cả khi mesh đã xoay. Các nhánh của la bàn hiển thị trục cục bộ của mesh dùng cho Mirror.

## Kéo bảng và đổi profile bố cục (người dùng duyệt 2026-11-22)

Khi kéo bảng giữa dock trái, dock phải và cửa sổ nổi, hoặc khi đổi profile bố cục, chỉ thay đổi cách sắp xếp giao diện. Lệnh đang chạy phải tiếp tục ở đúng bước với các điểm đã chọn. Giữ nguyên trạng thái làm việc của workspace, gồm các chế độ Snap, lớp hiện hành và dự án đang chọn.

Ví dụ, nếu lệnh `Line` đang chờ điểm thứ hai, sau khi kéo bảng hoặc đổi profile, lệnh vẫn chờ điểm thứ hai và dùng đúng điểm đầu đã chọn. Xem bằng chứng trong checkout tại `docs/validation/2026-11-22-dock-popup-theme.md`.

## Command: icon, mặc định và tham số

Khi sửa UI/input/preview/picking của lệnh CAD, áp dụng [hợp đồng nguồn và viewport](../lamynus-workflow/references/source-and-viewport-contract.md): đồng bộ đường tương tác với hình học nguồn và kiểm kết quả commit, không dừng ở hình vẽ hoặc handler mở được. Pick/snap phải gắn đúng nguồn và trạng thái; không dùng độ mịn hiển thị để thay dung sai CAD.

Khi kiểm tra lệnh qua UI, đọc cả mục “Kiểm tra từng lệnh” trong hợp đồng: tái dùng phần đã đúng, bổ sung preview nhẹ trước exact khi có chờ và kiểm việc thay preview/cancel/stale/Undo theo đúng nguồn. Cập nhật danh sách `docs/validation/command-source-viewport-checklist.md` của checkout; layout/icon thuần túy ghi căn cứ không ảnh hưởng thay vì tự mở sửa kernel.

Khi triển khai command hoặc binding/hành vi gọi command, đọc [hợp đồng icon/default/options](../lamynus-feature-port/references/command-integration-contract.md). Icon/menu/CMD cho cùng biến thể phải tới cùng owner; thao tác mặc định và các tham số gạch chân accelerator phải hoạt động thật theo mẫu Polyline. Không nghiệm thu command chỉ từ icon hiển thị hoặc handler mở được.

## Chuột và phím tắt Curve

Khi sửa hoặc kiểm tra bất kỳ lệnh Curve nào, đọc [quy tắc của 58 ô Curve và MeanCurve](references/curve-input.md). Enter và nhấp phải trong vùng vẽ gửi cùng dữ liệu đang gõ, đúng một lần theo bước hiện hành. Kéo phải để điều hướng. Nhấp phải trên biểu tượng mở biến thể riêng. Kiểm tra cả khi bật và tắt Matrix.

## Chuột và phím tắt Surface

Khi thêm, sửa hoặc kiểm tra lệnh Surface, đọc [quy tắc của 40 ô Surface và hai lệnh Sweep History](references/surface-input.md). Enter và nhấp phải trong vùng vẽ gửi cùng bản nháp đúng một lần theo bước hiện tại. Kéo phải để điều hướng. Nhấp phải biểu tượng Plane để đặt tâm. Khi kéo tay nắm, giữ mặt nguồn và ngăn khung chọn lấy mất thao tác. Kiểm tra cả khi bật và tắt Matrix.

## Option hiển thị theo stage (người dùng duyệt 2026-11-02)

Option chỉ hiện **inline trong prompt**; mode/measure/giá trị hiện tại là chữ prompt (`Center of sphere`, `Diameter`), option chỉ là các lựa chọn thay thế còn lại của stage đó. Option của bước sau bị ẩn tới khi thao tác xảy ra (`Length` sau góc Rectangle, `Cube` sau góc chéo, `FromLastPoint`/`UseLast*` sau bản copy đầu); option mà parser từ chối ở stage hiện tại thì không quảng bá. Theo hướng Matrix đã chốt 2026-11-02: Line không có option `Length` (gõ số trần ở prompt cuối là length; `Length=` chỉ còn alias gõ tay), Rectangle không có option `Square` (giữ **Shift** khi pick góc để vuông; chữ `Square` chỉ còn alias). Mode construction giữ chữ trơn, flag/giá trị giữ `Name=Value` như chuẩn Polyline; Cancel là Esc trừ prompt mà contract đã có. Ẩn token không có nghĩa là bỏ đường gõ tay.

Nguồn hành vi là các extract Matrix đã nằm trong `Lamynus_Milestones/**/L3-*/reference/text` (book 1/2/addendum), không đọc lại PDF. Trước khi sửa một lệnh: đọc `Steps` + `Command Line Options` của ref, lập bảng stage (prompt, input bắt buộc, option khả dụng, giá trị hiện tại, chuyển bước, finish/cancel/undo), so với provider/`describe_command_option`/parser rồi mới sửa. Nếu Matrix khác contract cục bộ đã duyệt (M01 fixture, OWNER-CARDS), ghi cả hai và hỏi — không tự đổi. Sau khi sửa: cập nhật fixture stage, kiểm ba đường kích hoạt, geometry/Undo và ghi evidence.

Đọc [command-option-visibility](references/command-option-visibility.md) cho luật đầy đủ, workflow và các gap còn mở; [command-options-by-menu](references/command-options-by-menu.md) là file tra theo đúng 12 menu (Curve, Surface, Solid, Transform, SubD, Art, Builder, Tools, Gems, Setting, Cutters, Render): mỗi lệnh có option Matrix, trạng thái verified/auto/pending, ref trang và token Lamynus hiện tại. Index thô từ 1130 ref L3: `docs/validation/matrix-ref-command-options-2026-11-02.md`; diff option với app: `docs/validation/matrix-ref-option-diff-2026-11-02.md`; ghi chú theo trang: `docs/validation/2026-11-02-matrix-command-prompts.md`.

Khi sửa input điểm, preview hoặc chuyển preview → scene, đọc [hướng kéo/CMD/redraw](../lamynus-feature-port/references/interactive-geometry-regressions.md). Chuyển điểm qua parser/owner chung; kiểm preview bám đúng phía con trỏ trong CPlane và hình sau commit. Đối chiếu model/scene rồi kiểm UI thật khi có triệu chứng chớp/mất hình; không suy ra GPU đã hiển thị từ semantic test.

## Viewport và Project Manager

- Khi sửa renderer, orbit/pan/zoom hoặc chọn BRep, đọc [quy tắc viewport và giới hạn đã kiểm](references/viewport-interaction.md).
- Khi sửa lưu, nhập hoặc di chuyển catalog, bảo vệ bản nháp Info hoặc lọc Job Bag, đọc [Project Manager nhúng và workspace](references/project-manager.md).

## Giữ lựa chọn và vùng bấm khi đổi DPI (người dùng duyệt 30/12/2026)

- Khi đang thu thập đối tượng hoặc cạnh, bấm trượt giữ nguyên tập đã chọn. Vẫn cho phép bỏ chọn có chủ ý. Với DupEdge trên BRep, nếu chưa chọn cạnh thì nhắc chọn cạnh và tiếp tục chờ.
- Qua Menu, CMD và Icon History, tùy chọn hợp lệ ở cả hai bước phải giữ cùng giá trị và tác dụng trước và sau khi chọn nguồn. Kiểm giá trị và kết quả thực tế sau khi bấm. Chỉ hiện lựa chọn hợp lệ ở bước hiện hành.
- Khi đổi DPI hoặc thu phóng, giữ dòng nhập và các nút của CMD trong tầm bấm. Bảng nổi không che chúng. Cho xuống dòng hoặc cuộn khi thiếu chỗ, đồng bộ vị trí chữ và vùng nhận chuột. Kiểm cả chiều cao CMD đã lưu và mặc định, trước và sau khi chọn nguồn.

## Phản hồi tùy chọn và nhập lệnh (người dùng duyệt 30/12/2026)

- Scale 3D, Scale2D, Scale1D, Rotate, Rotate3D và Mirror phải trả về giá trị Copy mới ngay trong phản hồi đầu tiên sau khi đổi. Kiểm nhãn trước khi di chuột tiếp, số đối tượng và Undo qua Menu, CMD và Icon History.
- Sau Undo, nếu CMD đang rảnh và không ô nào giữ bàn phím, dán một dòng văn bản không rỗng trong giới hạn bản nháp phải đưa chữ vào CMD và chờ Enter. Ưu tiên clipboard hình học khi đang thao tác mô hình. Không lấy văn bản của ô khác hay ngắt IME.
- Với Signet, Eternity và Knot, kiểm Save, Open và tùy chọn CMD theo quy tắc thư viện ở lamynus-feature-port. Reset Grid của Knot cập nhật lưới và hình xem trước ngay khi nhả chuột.

## Cập nhật nghiệp vụ sau khi code

Sau code và kiểm tra, nếu nghiệp vụ đổi, trình bày nội dung trước/sau và hỏi có lưu vào skill không. Yêu cầu cập nhật skill đã có cho chính thay đổi là đủ, không hỏi lại. Xem [quy tắc chung](../lamynus-workflow/references/business-rule-updates.md). Ghi evidence kỹ thuật riêng, không coi nó là đồng ý nghiệp vụ mới.
