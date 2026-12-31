# Menu, CMD và Icon History ngày 30/12/2026

**Cập nhật sau lượt đầu.** [289 vị trí đã được đo qua cả ba đường](2026-12-30-three-routes.md), tương ứng với 285 mã lệnh trên chín trang. Các con số bên dưới mô tả lượt kiểm ban đầu.

Mục tiêu là gọi đúng cùng một lệnh, tạo đúng hình rồi kiểm thao tác bấm, chọn và xác nhận. Phạm vi gồm các nhóm trong [bảng kiểm chuột](2026-12-30-menu-mouse.md), bỏ qua các trang SubD, Art và Render. Hai nút dùng chung trên trang Builder và một nút trên Setting vẫn thuộc trang đang kiểm.

## Lỗi tái hiện và cách sửa

- Trước khi sửa, 13 lệnh Curve kết thúc mà Icon History trống. Sau InterpCrv rồi Line, nhấn Enter khi rảnh có thể mở lại InterpCrv. Đã tái hiện trong `cargo-20261230-062238-277469-37340.log`. Nay bộ điều khiển lưu chung một lệnh lặp cho phiên tương tác và lệnh tích hợp. Lệnh hủy và lỗi xử lý nền có ca kiểm riêng. Giữ tối đa chín mục và hai nút Undo, Redo theo Book 1 trang PDF 11, 14.
- Menu và CMD chuyển mã, tên gõ và bí danh đến cùng bộ điều phối. Khi bấm lại, Icon History dùng mã đã lưu. Tên biểu tượng chỉ dùng để vẽ. Với Ring Rail, tên hình trùng với nút Top 11 từng làm thay đổi đường kính mặc định từ 18 thành 17,32 mm. Hai mã Builder và một mã Setting chỉ có hình qua bí danh. Cả bốn sai lệch được phát hiện trong `cargo-20261230-064420-166674-25292.log`.
- Khôi phục xử lý tên Builder do Matrix cung cấp, tùy chọn Degree của InterpCrv và cách nhận cả cụm Gem Map trước khi tách tham số Gem. Đã kiểm lại bằng tên đầy đủ, biểu tượng và các bộ thử tương ứng. Tên bí danh nhập qua CMD vẫn được giữ để áp dụng tùy chọn khởi đầu.

## Độ chính xác

1. Với 12 đường và một điểm, tạo bằng bấm biểu tượng, chọn tọa độ trong vùng vẽ và so với nhập CMD. Lấy 65 mẫu mỗi đường. Sai lệch lớn nhất ở Spiral nhỏ hơn 0,00001 mm. Undo, Redo rồi bấm Icon History và dựng lại trên cùng mặt phẳng. Kiểm hình học, vị trí, hai lần ghi độc lập và Undo của lần lặp. Tắt bắt điểm cho lượt dựng trùng vị trí để tránh đường trước hút con trỏ. Thử bắt điểm riêng bên dưới.
2. Với Box, Sphere, Ellipsoid, Torus, Cylinder, Tube, Pyramid, Cone và TCone, kiểm một khối kín, không có cạnh hở, thể tích đối chiếu công thức và CMD. Bấm lại từ History sau Undo, đo lần nữa. Kiểm thành công trong `cargo-20261230-064144-659889-23136.log`. Lượt này còn lỗi lưu Ellipsoid đơn vị cm được tách riêng.
3. Curve from 2 Views và Curve 2 Views with History theo Book 1 trang 149–150. Dùng đoạn thẳng XY từ x = −4 đến 4 tại y = 2 mm và đường tròn XZ bán kính 5 mm. Mỗi nhánh có 129 điểm kiểm độc lập theo bán kính, dấu độ cao và tọa độ y, sai số bán kính dưới 0,001 mm. Đã kiểm với Matrix bật và tắt, thứ tự chọn hai nguồn, Full bật và tắt, preview, xác nhận chuột phải, lưu mở lại, di chuyển từng nguồn, Undo và Redo. Lệnh thường không lưu công thức. Biến thể History lưu nguồn theo thứ tự, hệ trục và số nhánh. Đây là liên kết hình học, khác với bấm lại biểu tượng gần đây.
4. Các ca khác gồm Plane và Edge Curves, Blend và BlendCrv, Sweep2, Rebuild, FitCrv, biến đổi đối tượng, đo khối, thứ tự ray, gắn đá, chỉnh chấu và cutter. Xem [đối chiếu thao tác và giới hạn từng nhóm](2026-12-30-menu-mouse.md). Mở đúng lệnh chưa đủ để kết luận toàn bộ hình học hay tất cả tùy chọn đều đúng.

## Thao tác chuột

[Bảng từng trang, ô, mã lệnh và trợ giúp](2026-12-30-command-routes.md) ghi 289/289 vị trí, 285 mã riêng. Cả lượt bấm menu và lượt bấm History đều đạt trong `cargo-20261230-065113-624200-35472.log`. Tên của hai bài là `matrix_primary_icons_reach_their_registered_session` và `matrix_history_icons_reach_their_registered_session`.

Thử nghiệm Windows đưa sự kiện egui qua cửa sổ ứng dụng. Đã nhấn, nhả vào từng trang và nút menu. Để phân biệt lỗi chọn sai lệnh với lỗi ghi lịch sử, phép thử thứ hai đặt sẵn một mã qua hàm ghi phiên rồi nhấn nút History trong bản vẽ mới. Cả hai so với CMD trên bản vẽ độc lập, gồm mã phiên, bước nhập, trạng thái đang chạy, số vật thể và bảng Metal Weights. Chỉ các ca hoàn tất đã nêu mới chứng minh việc ghi sau khi tạo hình.

| Nhóm | Số vị trí | Bước nhập đầu kiểm chuột phải | Hướng dẫn đã dùng |
|---|---:|---:|---|
| Curve | 59 | 59 | [Book 1 tr. 132–175](curve-matrix8-9-input-audit.md) |
| Surface | 40 | 40 | [Book 1 tr. 180–218](surface-matrix8-9-input-audit.md) |
| Solid | 43 | 30 | Book 1 tr. 219–246, Ellipsoid tr. 233–234 |
| Transform | 40 | 43 | Book 2 tr. 11–40 và Addendum tr. 86–87 |
| Builder | 20 | 16 | [Hướng dẫn Builder](2026-12-12-builder-manual.md) |
| Tools | 29 | 30 | [Hướng dẫn Tools](tools-matrix8-9-input-audit.md) |
| Gems | 35 | 33 | [Book 2 tr. 174–241](2026-12-02-gems-manual-gestures.md) |
| Setting | 12 | 11 | [Book 2 tr. 242–271](2026-12-02-settings-mouse-audit.md) |
| Cutters | 11 | 11 | [Book 2 từ tr. 272](2026-12-13-gem-cutter-menu.md) |
| Tổng | 289 | 273 | Hai cột đếm theo vị trí và theo phiên nên không cộng hai cột. |

Chuột phải trong vùng vẽ gửi bước nhập như Enter theo Book 1 tr. 24–26. So khớp ở 273 bước nhập đầu trong `cargo-20261230-063608-297527-42952.log`. Hai mã tức thời gvSmartFlowBreak và BuilderMetalWeights không chờ nhập. Một bài Enter chung trong lượt này còn chạy cả mã ngoài chín trang. Không tính chúng vào bảng.

Hàng trên có File 13/13, View 13/14, Utilities 22/22 và Measure 17/17 mục có đích đang bật. Đã bỏ Clayoo Blueprint khỏi phép đếm. System 6 HD 3 View vẫn bị vô hiệu hóa do thiếu thông tin hiệu chuẩn thiết bị. Các bài kiểm tra chrome và phím tắt kiểm riêng Custom, Reset và thao tác điều hướng. Tham khảo Book 1 tr. 89–131.

## Tối ưu và giới hạn

Khi bật nhiều kiểu bắt điểm, Mid trên đường gấp khúc bậc một từng không hội tụ, làm mất cả End hợp lệ trên Polyline. Đã tính trực tiếp độ dài các đoạn trong không gian thế giới với đường bậc một đầy đủ, trọng số đơn vị và các khoảng nút tăng. Kiểm đảo chiều, tỉ lệ không đều, đoạn dài bằng không và đổi khoảng nút trong `cargo-20261230-065115-589186-38696.log` (36/36). Đã bấm đầu mút sau khi gọi Polyline từ History với End một lần và với thiết lập bắt điểm mặc định, xác nhận đúng tọa độ và Undo. Chưa kết luận về mọi kiểu bắt điểm khi vẽ đè các đường bậc cao.

Trong `cargo-20261230-064757-751347-29788.log`, 16/16 bài qua, gồm bấm Direction rồi chọn hai điểm ở Looking Down và so với CMD cả khi có và không có Matrix. Đã kiểm các trường hợp tạo hình trùng nhau, nhấn Enter sau khi đổi lệnh, hủy và thao tác nền thành công hoặc bị từ chối.

Các chỉ mục mã tính năng và tên biểu tượng được dựng một lần cho danh mục, bảng bí danh được cập nhật khi làm mới gói. Trạng thái cho phép chạy vẫn tra tại lúc sử dụng. Phép chiếu hai hình chiếu dùng lại 33 mẫu mỗi nguồn khi chọn hệ trục, dùng công thức trực tiếp cho đường tròn phù hợp. Chưa đo mức tăng tốc trên máy người dùng.

Ellipsoid 2 × 3 × 4 trong tài liệu đơn vị cm có thể tích đúng nhưng không lưu được. Đầu tiên phải biên dịch bản test với dấu xác thực của cả hai worker đặt cạnh ứng dụng. Khi dùng đúng worker, giới hạn 128 MiB vẫn làm việc tạo bản hiển thị thất bại. Thử 256 MiB bị từ chối vì đã dùng hết hạn mức tài liệu trước khi tính các bộ đệm. Mã cuối đặt giới hạn riêng 192 MiB cho worker BRep khi xử lý tệp dự án. Vẫn giữ giới hạn yêu cầu 64 MiB, các giới hạn đầu ra, thời gian và kiểm tra tiến trình. Chỉ trả phần bộ nhớ của tiến trình con sau khi đã xác nhận nó thoát và không còn tiến trình hoạt động. Giữ phần dự trù cho dữ liệu trả về trong suốt quá trình giải mã.

## Nhật ký kiểm thử Windows

Các tên tệp dưới đây nằm trong `build/logs/`. Số ca là số hàm kiểm thử, có những lượt chạy lại trùng nhau. Dùng Cargo với `-j 2`, hai luồng kiểm thử và `RUST_MIN_STACK=33554432` cho các bài giao diện. Chạy lại các bài có `#[ignore]` theo bộ lọc cụ thể khi có đủ điều kiện.

| Bộ thử | Kết quả | Nhật ký |
|---|---|---|
| 17 thư viện add-on | 427 đạt. Sau tối ưu chạy lại Curve Tools 48/48 | `cargo-20261230-061915-526956-31720.log`, `cargo-20261230-063712-539360-7000.log` |
| 46 bộ ứng dụng, gồm menu, lệnh, bắt điểm, chọn, phím, nhóm trang sức, công cụ và khối | 1.483 đạt, hai ca Ellipsoid lỗi ngân sách, 25 bỏ qua | `cargo-20261230-064229-790224-576.log` |
| 47 bộ khác, gồm hình học Curve, Surface và Builder | 251 đạt, một ca DupBorder mở lại lỗi ngân sách, một bỏ qua | `cargo-20261230-064644-644014-6512.log` |
| Chạy lại toàn bộ Solid, DupBorder và bộ khôi phục BRep sau sửa | 235 đạt, hai bỏ qua. Ba lỗi trên đều đạt. Có kiểm bản chụp đặt tên và Job Bag sau khi xóa nguồn | `cargo-20261230-065424-987602-14316.log` |
| Lặp độc lập hai ca Ellipsoid | 2/2, so thể tích với công thức trước và sau lưu mở lại | `menu-project-reclaim-20261230-065709.log` |
| Menu, History, điều khiển, thao tác vùng vẽ | 60 đạt trong nhóm tích hợp, gồm trường hợp kiểm khởi động và kiểm hình học | `cargo-20261230-063608-297527-42952.log` |
| Thanh công cụ, Custom và tùy chọn lệnh | 60/60. Cập nhật phép thử Set View cũ để so lời nhắc Zoom Window và Zoom Dynamic với CMD, giữ nguyên mô hình và Undo | `cargo-20261230-065636-535761-39052.log` |
| Kiểm lại sau sửa bộ nhớ | 366 đạt trong bảy bộ gồm giao diện, mở tệp, bắt điểm và Solid Workflows. Bốn ca bỏ qua theo cấu hình bài thử. Nhóm tích hợp tạo hình chạy lại 16/16 | `cargo-20261230-065443-104605-37512.log`, `cargo-20261230-065650-265384-14860.log` |
| Các ca bổ sung cần worker BRep đã xác thực | 14/14, gồm định hướng, sao chép, chỉnh đá, chấu, liên kết mặt, luồng lưu mở lại và bắt điểm | `cargo-20261230-070118-221010-33408.log` |
| Python | 14 bài menu và 17 bài xuất tài nguyên đạt | `menu-history-checks-20261230-065817.log` |

Hai lượt 46 và 47 bộ có 1.737 ca đã chạy, trong đó ba ca lỗi đã đạt khi chạy lại. Trong 26 ca được đánh dấu bỏ qua đã chạy thêm 14 ca có đủ worker và một ca đo thời gian chọn đoạn. Còn 11 ca ngoài số đã chạy. Bảy ca cần bộ kiểu trang sức cục bộ hoặc kiểu đã chuyển đổi. Hai ca cần tệp Solid lưu bằng giao diện gốc. Hai ca còn lại cần hai tệp Rhino 5 cùng worker trao đổi và mẫu DDLR riêng. Không tính ca chạy lại hay số mẫu hình học thành số lệnh đã hoàn tất.

Bài đo OCCT `selected_length_segment_verification_timing` trong `menu-occt-length-20261230-070525.log` kiểm cạnh tròn bán kính 2 mm ở bốn mức chia lưới, từ 10 đến 994 đoạn. Cả hai cách xác thực đều cho sai lệch so với 4π dưới 0,000001 mm. Với 994 đoạn, trung vị năm lần đo là 0,232 ms khi xác thực một đoạn và 5,160 ms khi kiểm toàn bộ đoạn. Đây là phép đo riêng trong bản debug. Chưa đo tốc độ toàn ứng dụng trước và sau sửa.

Windows từng khóa tệp Solid Workflows trong `cargo-20261230-065258-086071-5160.log`. Đã tách lượt biên dịch khỏi quá trình đang chạy. Khi biên dịch các bài thử, Cargo có thể thay DLL xuất cho Matrix bằng thư viện phụ thuộc. Bản kiểm tra DLL phải được xuất sau các lượt Cargo test và giữ nguyên đến hết bài thử.

Lần đầu Windows từ chối sao chép DLL đang biên dịch sau hai ca đầu trong `menu-history-dll-20261230-070119.log`. Sau khi xuất lại trong `cargo-20261230-070150-438372-16368.log`, **17/17** bài qua với DLL cài tạm trong thư mục thử nghiệm. Xem `menu-history-dll-20261230-070305.log`, gồm tạo hình, History, bắt điểm End, Enter, Metal Weights, Setting và biến thể Transform. Mã SHA-256 của DLL là `9CD537DFAF96148F3804B7B70D4FF7F4214E797A5C2674434527C3BBFCF16661`. Không thay gói trong phiên làm việc của người dùng.

Sau tất cả các lượt Cargo test, biên dịch lại `target/debug/lamynus.exe` với dấu xác thực hai worker, `cargo-20261230-070424-940227-16896.log`. Biên dịch thành công, còn cảnh báo. SHA-256 là `285C9904A791F03CA1C7421024755E28D9A766BDDBDDA696D2CC850954DF1152`. Đã tạo tệp mẫu bằng `--create-fixture`, đọc lại bằng `--audit` với mã thoát 0 và chạy công cụ dọn các lượt kiểm cũ trong `menu-final-20261230-070620.log`. Công cụ không xóa lượt nào.

## Đối chiếu tài liệu

Đã ghi trang tham chiếu cho 279 vị trí, kể cả biến thể dùng chung trang với lệnh gốc. Sau lượt đầu, bổ sung bốn tham chiếu Addendum cho hai nút Clayoo trên trang Builder, Rope và Clayoo Bezel ở Setting. Chưa xác định trang riêng cho 10 vị trí gồm Mean Curve, Smash, Refit trên mặt, ba nút bổ sung ở đuôi Solid và hai cặp Bail Creator, Gallery. Đối chiếu các mục này với tài liệu nội bộ. Không suy ra hành vi của nút riêng từ tài liệu của menu đã loại trừ. Có bốn cặp vị trí dùng lại mã nên bảng vẫn giữ đủ 289 dòng.

Chưa có nghiệm thu bằng chuột vật lý và nhiều mức DPI, mọi trình tự chọn sai rồi sửa lại, hoặc từng biến thể tạo hình trên tất cả 289 vị trí. Không chuyển trạng thái nghiệm thu chung. Lượt sau đã đo Pullback, kiểm giữ nguồn, Undo và lặp qua History. Xem [báo cáo cập nhật](2026-12-30-three-routes.md).
