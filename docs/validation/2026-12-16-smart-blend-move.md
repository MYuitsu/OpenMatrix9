# Smart Blend khi dời tay nắm trong LAMYNUS

LAMYNUS-L3-04-04-003. Bản Windows debug, Rust, hai worker BRep hiện có. Không sửa giao diện hoặc cầu nối native.

Khi mở lại tệp, sửa tham số Bulge qua Controller thành công nhưng Move trên cửa sổ LAMYNUS báo lỗi vì Smart Blend chưa hỗ trợ đường tính lại có giới hạn. Hai cách gọi giờ dùng chung hàm tạo đường, kiểm tra yêu cầu hủy trước và sau khi dựng, kiểm tra hình học đầu ra theo giới hạn của bên gọi.

Trong bài tools_smart_blend_history_uses_tagged_lines_and_survives_reopen, MatrixApp nhận tài liệu đã mở lại. Di chuyển tay nắm cuối thêm 1 mm theo X và 0,5 mm theo Z. Đường con giữ ID và điểm đầu ở gốc. Điểm cuối chuyển từ (6, 4, 0) sang (7, 4, 0,5) mm. Undo phục hồi hình học cũ.

Trong cửa sổ LAMYNUS điều khiển qua MCP Live, Move một tay nắm của ổ nhẫn làm đổi đúng đoạn chỉ hướng và đường Smart Blend. Đã chọn lại đường con và kiểm tra Undo trên 58 đối tượng. Dời hai đường cha của vòm làm đổi cả hai đường cha và đường Join History. Các khối Pipe độc lập vẫn giữ nguyên. Video và mô hình thử riêng nằm ngoài nguồn công khai. Chưa kiểm tra nhiều nhánh Smart Blend, độ trễ xem trước, kéo thả bằng chuột hay mọi điểm hủy giữa phép tính.

| Kiểm tra | Kết quả | Nhật ký trong build/logs |
| --- | --- | --- |
| MatrixApp Move trước sửa | Lỗi unsupported limited history producer | cargo-20261216-160026-026953-45580.log |
| Add-on, Join History, giao diện Join History, Outside Ring Rail | 49 + 6 + 45 + 4 đạt, 7 ca bỏ qua | cargo-20261216-160100-229215-26152.log |
| Build LAMYNUS debug | Đạt | cargo-20261216-160229-116061-32200.log |
