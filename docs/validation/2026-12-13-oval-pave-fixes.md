# Kiểm tra lại nhẫn oval sau khi sửa lệnh LAMYNUS

Ngày 13/12/2026 · Windows x64 · LAMYNUS standalone · Matrix 0.9.5

Dùng lại [ca lỗi ngày 12/12](2026-12-12-oval-pave-mcp.md). Mẫu thử dùng mm, đường kính trong 17,40, hai hàng bảy viên tròn đường kính 1,55 và một oval 7,6 × 5,8 × 3,5. Các số này là kích thước thử, không suy ra được cỡ thật từ ảnh. Không đưa ảnh tham chiếu hay tệp thiết kế vào nguồn công khai.

## Thay đổi và cách thử lại

| Lệnh | Cách kiểm tra | Tiêu chí |
| --- | --- | --- |
| Ring Rail | Tạo cỡ VNM 18. Lần lượt nhập `Diameter=20.42mm`, `Diameter=20.42` và `RingSize=20.42` trên tài liệu mới | Đọc hình tròn từ MCP, bán kính 10,21 mm ở cả ba lần |
| Eternity Band → Prong Builder | Chọn riêng 7 viên liền nhau. Lặp lại qua dispatch và CMD | 16 chấu mới. Tâm, trục và hướng của đá được đổi sang hệ tọa độ thế giới đúng một lần |
| Gem on Curve → Gem Cutter / Gem Cutter Library | Lưu 14 viên, mở lại khi có và khi không có Matrix. Thử cả mã menu và tên lệnh | Mỗi đường gọi thêm đủ 14 dao. Tham số mặc định của Gem Cutter tính theo khoảng hở tối thiểu 0,05 mm |
| Prong Builder | Giữ Flow, Diameter 0,42, Height 0,27 và Drop 0,68. Bỏ cả Nudge và Spacing khỏi kịch bản ngày 12 | Khoảng cách tự động giữa hai tâm bằng 1,1 lần đường kính chấu. Spacing nhập tay vẫn được ưu tiên |
| Gem Loader → Head Builder | Oval Diamond, BRep No, xoay 90°, bốn chấu ở 45° | 302 tam giác thay cho 94, biên 5,8 × 7,6 mm. Head đo góc từ trục dài, tránh lệch nửa bước mặt cắt |
| MeshBooleanDifference | Mở tệp 70 đối tượng gồm cả 14 dao. Chọn thân rồi chọn cả nhóm dao. Mở lại tệp gốc trước từng lần thử riêng | Thử độc lập từng dao, thử một lần 14 dao, kiểm tra thể tích, hướng mặt, cạnh hở, Undo, Redo và lưu mở |
| Gem Cutter Library | Chọn thân với 1 hoặc 14 viên, bật Boolean. Thử mặc định và Brite | Kiểm riêng thân đã khoét, tránh nhầm với dao được giữ lại |

Ở cao độ tâm oval 12,60 mm, đáy oval mới nằm ở 10,066 mm và chạm thân. Trong mẫu cuối đặt tâm và tâm xoay ở 12,76 mm, nâng đầu trên hai thanh đỡ từ 11,29 lên 11,45 mm. Đây là thay đổi của mẫu thử. Lệnh không tự di chuyển đá do người dùng đặt.

[Đường Boolean cho mesh](../../crates/lamynus-core/src/mesh_csg/manifold.rs) dùng golf_boolmesh 0.3.0 với hai lưới kín không có UV từ 512 tam giác tổng cộng. LAMYNUS kiểm đầu vào, cặp mặt ứng viên, hạn mức, hướng mặt và giao cắt đầu ra. Khi hai tam giác đồng phẳng tạo thành một tứ giác lồi với một mặt quá mảnh, có thể đổi đường chéo để tránh lật mặt khi xuất STL 32 bit. Thư viện tính giao có bộ nhớ tạm riêng. Việc hủy được kiểm tra trước và sau lời gọi đó. Chưa đo chi phí nội bộ cho mọi lưới lớn.

## Render trên CPU

Dùng `Render` hoặc `BuilderRenderEditor` để mở cửa sổ. Chọn Draft hoặc Studio, kim loại, chiết suất đá, độ phơi sáng và kích thước rồi bấm Render. Trong CMD có thể ghi trực tiếp bằng `Render "C:\Temp\ring.png"`, `BuilderFourViewCapture "C:\Temp\views.png"` và `SaveRenderWindowAs "C:\Temp\copy.png"` khi thư mục đã có và tệp đích chưa tồn tại.

- [Studio](../../crates/lamynus-app/src/offline.rs) chụp lưới hiển thị, giới hạn 500.000 tam giác, 2.048 pixel mỗi chiều và 16 đèn. Bản xem trước trong cửa sổ chạy trên luồng riêng, có thể hủy. Lệnh có đường dẫn chạy đồng bộ.
- [Bộ dựng ảnh](../../crates/lamynus-app/src/offline/trace.rs) tính phản xạ kim loại, khúc xạ đá và phản xạ toàn phần. Góc mặc định dùng phép chiếu trực giao nghiêng 15°. Chế độ bốn góc dùng hướng camera của bốn viewport và tự căn khung. Bỏ qua các đối tượng không có lưới hiển thị.
- `RenderSetRenderer` mở thiết lập Draft và Studio của CPU. Các lệnh Create Spot, Point, Directional, Rectangular, Linear thêm đèn trong phiên. `RenderSetSpotLighttoView` đặt đèn rọi gần nhất theo hướng nhìn hiện tại. Ánh sáng xấp xỉ, chưa lưu đèn thành đối tượng trong tài liệu. Không hỗ trợ V-Ray, hiệu ứng tụ sáng hay đầy đủ chức năng chỉnh ảnh của Render Editor.
- [Alpha Erase](../../crates/lamynus-app/src/offline/alpha.rs) nhận PNG có alpha tối đa 4.096 pixel mỗi chiều. Nhập đường dẫn và nhấn + để thêm tệp, chọn Remove hoặc Flatten, nhập thư mục đích có sẵn rồi Run. Remove giữ RGB. Flatten trộn với màu nền. Dùng `gvAlphaErase in.png | out.png` hoặc `gvAlphaErase in.png | out.png | FFFFFF`. Tệp đích phải mới. Chưa có hộp chọn nhiều tệp gốc của hệ điều hành.

Các mã còn thiếu trong Render vẫn bị từ chối khi gọi bằng CMD và menu. Cần triển khai riêng từng chức năng trước khi bật.

| Nhóm | Mã |
| --- | --- |
| Kiểu và cảnh | `BuilderRenderVrayRenderStyler`, `BuilderProps`, `AnalyzeSurfaceEnvironmentMap` |
| Hiệu ứng | `RenderEffectsApplyEdgeSoftening`, `RenderEffectsApplyDisplacement` |
| Hoạt ảnh | `BuilderAnimationBuilder`, `BuilderAnimationBuilderAdvanced`, `MatrixMovieMaker` |
| Hàng đợi và xuất bản | `BuilderBatchRender`, `BuilderLayoutTools`, `BuilderRenderScheduler`, `WebViewer` |

## Bằng chứng kiểm thử

Đã chạy `python tools/cargo_logged.py` ở thư mục gốc với `-j 2` và target có sẵn. Các nhóm tập trung có 97 bài đạt, 2 bài được đánh dấu bỏ qua.

| Nhóm | Đạt | Bỏ qua |
| --- | ---: | ---: |
| [Cutters](../../crates/lamynus-core/tests/cutters.rs) | 17 | 0 |
| [Gem assets](../../crates/lamynus-core/tests/gem_assets.rs) | 29 | 0 |
| [Mesh CSG](../../crates/lamynus-core/tests/mesh_csg.rs) | 19 | 2 |
| `lamynus-core --lib settings::prong` | 27 | 0 |
| [Addon session](../../crates/lamynus-app/tests/addon_session.rs), chỉ Ring Rail và Gem Cutter | 3 | 0 |
| [Studio và Alpha Erase](../../crates/lamynus-app/tests/studio_render.rs) | 2 | 0 |

Lần chạy rộng hơn của `lamynus-core --lib` trong đợt sửa có 378 bài đạt, 30 lỗi và 1 bỏ qua. Các lỗi tập trung ở `transaction::memory_refusal` và `transaction::retained_validation_tests`. Nhiều bài giả định CPU cache bắt đầu từ 0 trong khi [make_projection_root](../../crates/lamynus-core/src/transaction/retained_projection_cache.rs) đã giữ chỗ. Chênh lệch thường thấy là 472 byte, có trường hợp khác. Cần đối chiếu vòng đời bộ nhớ riêng. Không đổi kỳ vọng kiểm thử hoặc vô hiệu hóa giới hạn bộ nhớ.

Trong lần chạy MCP bản debug với gói Matrix đã build, Undo và Redo trả đúng danh sách đối tượng trước và sau phép trừ. Mở lại giữ đủ 56 đối tượng. Thân có 7.840 tam giác, một thành phần, không có cạnh hở hay cạnh phi đa tạp. Thể tích từ 133,294 xuống 121,925 mm³. Kiểm giao cắt cạnh với tam giác trên STL không phát hiện thân cắt 14 viên vai hoặc đá giữa. Cả 32 chấu vai giao thân, không giao nhau, 24 chấu giao hai đá và 8 chấu giao một đá. Hai thanh đỡ chạm thân và cả hai vòng đỡ. Bốn chấu giữa chạm đá oval và hai vòng đỡ.

Kiểm tra trên tam giác xuất có giới hạn ở mặt đồng phẳng và tiếp xúc sát. Đây là các phần tử riêng của bản thiết kế. Chưa chứng minh toàn bộ kim loại đã hợp thành một khối, dung sai chế tác, độ giữ đá hay tương tác chuột trên desktop.

## Đối chiếu bản Release

Đã build lại hai worker BRep, Matrix và ứng dụng với SHA-256 của worker. Tệp `target/release/lamynus.exe` có SHA-256 `206f94bf086574a4bfcf8e64df1e17c2c3846a96cda9e0d705b02f2643c839c2`. Matrix 0.9.5 được kiểm tra và bật trong cấu hình riêng. Kịch bản dùng [MCP client](../../tools/lamynus_mcp_client.py), gọi `lamynus_dispatch` với origin menu và `lamynus_command` từ CMD.

- Ring Rail trả bán kính 9,00 rồi 10,21 mm như dự kiến. Tám đường gọi qua hai lệnh cutter, hai trạng thái Matrix và hai cách nhập đều thêm 14 dao. Bảy viên Eternity tạo 16 chấu hoặc 7 dao theo lệnh. Pipe hai bán kính 0,39 và 0,34 mm lưu được, mở lại có danh sách đối tượng trùng khớp.
- Bản Release lặp lại kết quả hình học, Undo, Redo, mở lại và xuất STL nêu trên. Đạt 14/14 phép thử riêng và phép trừ cả nhóm. Bốn phép Boolean của Gem Cutter Library đều cho thân kín và giảm thể tích. Với 1 và 14 viên, thể tích sau khoét mặc định là 132,482 và 121,925 mm³. Brite cho 132,828 và 126,763 mm³.
- **Lưu ý về Brite.** Dù lưới sau trừ kín, mặt thân ở Brite mặc định vẫn giao 14 viên. Trên đúng mẫu này, giữ ScaleX và ScaleY ở 100, đặt `ZScale=110` và `ZOffset=0.03` mm, thân còn 126,522 mm³ và không phát hiện giao với 14 viên. Không thay đổi preset toàn cục. Mẫu giao cho người dùng dùng dao mặc định của thư viện.
- 11/23 mã Render được nhận qua cả hai đường gọi. Kiểm tra thiếu đèn và thiếu ảnh đều trả lỗi đúng. Ảnh 800 × 800 đổi khi thêm đèn. Bản lưu lại khớp từng pixel và ảnh bốn góc có nội dung trong cả bốn ô. Các lệnh Render không thay đổi danh sách đối tượng. Kiểm thử Rust xác nhận riêng hai chế độ Alpha Erase.
- Báo cáo và các ca Rust ở trên lưu bằng chứng trong nguồn. Nhật ký máy cục bộ và tệp thử nằm ở `build/logs/ring-mcp-1213-0744/`. Cấu hình thử tách khỏi cài đặt chính.
