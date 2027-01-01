# Màu nền vùng vẽ · LAMYNUS-L3-01-06-006

Trong **Options → View** hoặc **Appearance → Colors**, chọn một trong 12 màu, nhấn ô cạnh **Custom** để tự pha hoặc chọn **Original** để trở lại nền theo chế độ hiển thị. Bảng màu dùng chung bốn góc nhìn. Lựa chọn tạm thời dùng để xem thử, OK lưu vào options.json, Cancel bỏ lựa chọn.

Hồ sơ mới dùng nền xanh lá đậm Pine (#152824) cho vùng vẽ và Indigo cho các bảng. Hồ sơ thiếu trường `viewport_background` cũng dùng Pine. Tệp đã lưu mã RGB hoặc lựa chọn Original vẫn giữ lựa chọn đó. Việc chủ động áp dụng một trong ba bộ màu vẫn đổi cả nền vùng vẽ.

Wireframe và các chế độ có mặt dùng cùng mã RGB trên đích Rgba8Unorm. Giữ nguyên phép thử độ sâu, mã màu trục, màu đối tượng và Ring Rail. Lưới trên nền mới sáng hơn 21 hoặc 45 mức ở mỗi kênh với nền tối, tối hơn tương ứng với nền sáng, giới hạn trong 0–255. Không đổi lưới khi chọn Original. Màu tùy chỉnh cần được cân nhắc nếu gần màu đối tượng hoặc trục.

Khóa bộ đệm đường lưới và khung hình có chứa màu nền. Màu mới áp dụng cho ViewCapture nền đục, giữ đường xử lý riêng cho nền trong suốt và Z-buffer. Không thay đổi tài liệu, Undo hoặc màu kết xuất ngoại tuyến.

## Kiểm tra Windows

Bản `cargo-20270101-113110-857898-52056.log` chạy hai lần với cấu hình cách ly. Đo màu phổ biến nhất trên từng góc nhìn ở 1600 × 1000 cho kết quả #152824 cả bốn lần với hồ sơ mới và #4C443E cả bốn lần với hồ sơ có màu Taupe. Mã SHA-256 của tệp cấu hình Taupe không đổi.

Bản build cargo-20270101-015114-621463-49816.log. Dùng hồ sơ thử riêng, chọn Slate (#303944), lưu và khởi động lại bằng tệp 602 đối tượng. Bốn góc nhìn giữ màu đã chọn. Đổi thử sang Taupe (#4C443E), bấm Cancel để trở lại Slate. Ring Rail cam, trục và lưới vẫn hiện rõ. SHA-256 tệp gốc và bản sao giống nhau. Chưa đo ảnh xuất trong suốt hoặc Z-buffer.

Bốn kiểm thử đạt trong cargo-20270101-015222-263289-3216.log, gồm màu lưới, loại bỏ bộ đệm cũ, lưu và hủy màu, ưu tiên Ring Rail. Kiểm tra nguồn công khai không có lỗi.
