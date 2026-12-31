# Mirror và Pipe theo đường tâm

Áp dụng cho LAMYNUS-L3-03-08-003 và LAMYNUS-L3-03-18-011, Windows x64. Các thay đổi ở mã Rust của LAMYNUS. Dùng lại các hàm tạo BRep và hai worker hiện có. Không thêm FFI.

## Cách lặp lại

1. Bật Record History và Update. Vẽ một Control Point Curve lệch khỏi hai trục của mặt phẳng Top, trên layer Creation.
2. Dùng Mirror với Copy=Yes và History=Yes, chọn XAxis. Chọn đường gốc và bản sao rồi lặp lại với YAxis, cùng hai tùy chọn. Mỗi bản sao lưu nguồn riêng và mặt phẳng trong hệ tọa độ thế giới. Mặc định History=No. Chỉ bật liên kết cho các đường cong nguyên vẹn.
3. Chuyển sang lớp kim loại. Gọi SolidGVDMultiPipe hoặc Pipe rồi Multiple. Chọn bốn đường, nhấn Enter, chọn Cap=Round, nhập hai bán kính 0,49 mm và kết thúc.
4. Lưu, mở lại rồi Move **đường gốc**. Kiểm tra cả tọa độ đầu đường và hình của từng khối. Undo và Redo một lần mỗi lệnh.

## Kiểm chứng

- Trước khi sửa, hai phép thử Pipe đơn và Multiple đều thiếu bản ghi History. Hai lệnh nay dùng chung cách tính biên dạng và tạo một liên kết cho mỗi trục. Khi tính lại, worker trả về cả BRep và thông tin kiểm chứng tô pô để lưu lại. Khi tắt Record History, Pipe vẫn tạo khối độc lập.
- Ở mẫu bốn chấu, sau khi mở lại, một lần Move theo (0,80, −0,80, 0,45) mm đã đổi đúng bốn đường và bốn khối trong 24 đối tượng. Các dấu X và Y đối xứng. Mọi ID được giữ nguyên. Hai tệp trước và sau có 11 bản ghi Clean gồm ba Mirror, bốn Pipe, một Ring Rail, một Outside Rail và hai Sweep 2 History. Đối chiếu cả hình lẫn phép đặt sau Undo và Redo. Hình trong viewport có thể xuất hiện trễ hơn trạng thái lệnh.
- Thử riêng một Smart Blend. Dời tay nắm chỉ đổi đường nối và khối Pipe của nhánh tương ứng. Đường cha của Join History được giữ khi lưu.
- Cửa sổ LAMYNUS nhận thao tác qua MCP Live. Bản quay dùng hình cửa sổ thật, có rút ngắn thời gian chờ. Tệp riêng của người dùng và video không nằm trong mã nguồn công khai.

## Bản đầy đủ

Nhật ký MCP ghi 41 lượt gọi lệnh dựng và biến đổi, không tính thao tác xem, chọn, đổi lớp, kiểm tra, lưu hoặc thử chỉnh. Hai lượt Mirror chung tạo 16 và 28 bản sao, gồm năm nửa tiết diện thân, ba đường tâm chấu chính, sáu đường vòm và tim, cùng 30 trục chấu nhỏ. Hai mặt NURBS trong tệp có dữ liệu hình học trùng khớp với bản dựng trước khi gộp lệnh. Bốn lượt Multi Pipe lần lượt tạo 4, 3, 4 và 40 khối. Object Checker báo 0/51 khối Pipe có lỗi. Ba lần Gem Loader, hai Array Polar và các phép xoay tạo 19 đá BRep.

Mở lại bản 143 đối tượng có 71 đường trên lớp Creation. Dời đường tâm gốc theo (0,55, −0,55, 0,22) mm. Tệp sau chỉnh chỉ có 8 đối tượng đổi hình hoặc phép đặt. Bốn đầu trục ở (±2,90, ±2,90, 14,76) mm. Cả hai tệp đều có 103 bản ghi Clean. Đối chiếu Undo và Redo qua MCP Live. Bản ghi cửa sổ dừng nhận khung hình trong lúc tính lại bản đầy đủ, nên dùng hai ảnh LAMYNUS xuất từ các tệp đã lưu để so sánh. Thử trên cụm bốn chấu có đủ hình trực tiếp. Chưa đo hiệu năng theo quy trình chuẩn.

## Kiểm thử tự động

Dùng tools/cargo_logged.py với -j 2, gói lamynus-app, --locked và --features test-fixtures cho các bài test. Cần worker khớp bản build. Nhật ký tại build/logs trên máy kiểm thử.

| Nhật ký | Kết quả |
| --- | --- |
| cargo-20261216-164203-605136-47428.log | pipe_history đạt 6/6, gồm menu, CMD, Local, bán kính trung gian, lưu lại sau khi mở và Mirror hai trục |
| cargo-20261216-164439-328110-46952.log | join_history 6, solid_workflows 118, top11 152, top11_brep 88, top11_options 14 đều đạt. Một bài native_ui_saved_solid_workflows cần bộ tệp UI riêng đã được đánh dấu bỏ qua |
| cargo-20261216-164053-479275-57552.log | Build thư viện release với OCCT thành công |
| cargo-20261216-165407-831030-32312.log | Kiểm tra biên dịch thư viện khi tắt các tính năng mặc định thành công |
| cargo-20261216-170305-994396-43328.log | lamynus-addon-matrix đạt 6/6 bài kiểm tra đóng gói, gồm trợ giúp và danh mục lệnh |

Chưa xác nhận kéo trực tiếp điểm điều khiển bằng chuột, liên kết ChainEdges, các bản sao Mirror của khối, hoặc khả năng sản xuất của mẫu trang sức. Không suy rộng kết quả này thành số lỗi còn lại của toàn bộ LAMYNUS.
