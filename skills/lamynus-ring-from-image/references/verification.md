# Kiểm mô hình và quay video

## Kiểm tra độc lập

- Lưu bằng Lamynus, mở lại với cấu hình sạch và đối chiếu ID, labels, placement, extension, số lượng. Với MCP, yêu cầu giới hạn đủ lớn và kiểm tra objects_total trước khi đếm. Dùng `python scripts/count_gems.py state.json --expect 1.30=8 1.50=10 6.30=1` khi đã xuất danh sách objects hoặc kết quả lamynus_state. Thay cỡ và số bằng dữ liệu riêng của mẫu. Công cụ kiểm metadata đá tròn, chỉ ra bản ghi không đọc được. Kiểm riêng hình học đá thật và instance.
- Xuất STL theo nhóm để đo bằng nguồn độc lập. Kiểm kích thước thực của đá theo mặt phẳng cục bộ. Kiểm thân theo mặt cắt đáy, lòng nhẫn và chiều cao chỉ định. Xem riêng mặt trước, cạnh, trên và phối cảnh với cùng tỷ lệ tương ứng hình gốc. Ghi sai số đường bao, góc và trạm đá nếu có thể đo được.
- Kiểm giáp mặt và giao khối riêng. Đá không được xuyên nhau hoặc xuyên thân sau khi khoét. Tìm chấu rời thân, chấu không bắt đá và chi tiết treo. Xác nhận liên kết từng bộ phận với thân qua chuỗi tiếp xúc. Giao chấu với đá trong mẫu trước khi sửa chấu cần ghi rõ. Lưới kín rời nhau chưa chứng minh hợp khối hay đạt chuẩn đúc.
- Đối chiếu tổng trọng lượng theo từng loại kim loại chỉ khi có thể tích hợp khối, đơn vị và mật độ tương ứng. Không cộng thể tích các khối chồng nhau để cam kết cân nặng.

## Ghi hình nếu được yêu cầu

Dùng executable của đúng checkout, add-on cục bộ và cấu hình riêng. Trên Windows có thể dùng Windows Graphics Capture theo HWND của đúng PID. Chỉ quay cửa sổ Lamynus. Khởi chạy bằng tài liệu trống. Kiểm số đối tượng ban đầu bằng 0. Dùng MCP live với Controller cửa sổ, không coi --mcp headless là ghi màn hình. Nếu dùng LOCALAPPDATA riêng cho buổi quay thì đặt giống nhau cho tiến trình cửa sổ và cầu nối, giữ nguyên dữ liệu người dùng.

Ghi dấu thời gian thực khi mở, chọn layer, dựng thân, khoét ổ, làm chấu, đặt đá và lưu. Đợi từng preview, commit, worker và viewport cập nhật. Giữ màn hình thao tác rõ nét. Ghi nhãn phần quay thật và phần minh họa dựng riêng từ mesh. Không giả lập con trỏ hay ghép ảnh chụp tĩnh thành bằng chứng thao tác. Kiểm tra giải mã toàn bộ tệp và đọc mẫu đầu, giữa, cuối trước khi bàn giao. Không để lộ thông tin liên hệ trên phiếu đặt hàng.

## Khi thiếu số liệu

Trong mẫu có bốn góc nhìn, một hàng có thể cho thấy bốn viên nhỏ và năm viên lớn. Đó là kết quả của mẫu, không phải giá trị mặc định cho các nhẫn khác. Nếu bảng đá xác nhận 8 viên 1,30 mm và 10 viên 1,50 mm thì phân bố 4 + 5 cho mỗi vai chỉ khi ảnh cho thấy hai bên đối xứng. Hình dáng và tọa độ 3D phần khuất vẫn phải ghi là suy ra.
