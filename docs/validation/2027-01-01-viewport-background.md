# Màu nền vùng vẽ · LAMYNUS-L3-01-06-006

Trong **Options → View** hoặc **Appearance → Colors**, chọn một trong 12 màu, nhấn ô cạnh **Custom** để tự pha hoặc chọn **Original** để trở lại nền theo chế độ hiển thị. Bảng màu dùng chung bốn góc nhìn. Lựa chọn tạm thời dùng để xem thử, OK lưu vào options.json, Cancel bỏ lựa chọn.

Theo mẫu A người dùng chọn, bốn góc nhìn mặc định dùng nền gần đen **#020202**. Hồ sơ thiếu trường `viewport_background` cũng dùng màu này. Chọn **Near black** để khôi phục riêng màu nền vùng vẽ. Lamynus giữ mã RGB hoặc lựa chọn **Original** đã lưu. Pine vẫn có trong 12 ô màu.

Hồ sơ mới dùng xanh lá đậm **#01391C** cho hai thanh bên và lịch sử Command, xanh lá **#005126** cho dòng nhập. Năm nhóm Display, Snaps, Info & Settings, Main Menu và Top 11 giữ màu nhận diện riêng. Khi người dùng chọn Indigo, Jade hoặc Amber, bộ màu đó áp dụng cho cả vùng vẽ và giao diện.

Wireframe và các chế độ có mặt dùng cùng mã RGB trên đích Rgba8Unorm. Giữ nguyên phép thử độ sâu, mã màu trục, màu đối tượng và Ring Rail. Lưới trên nền mới sáng hơn 21 hoặc 45 mức ở mỗi kênh với nền tối, tối hơn tương ứng với nền sáng, giới hạn trong 0–255. Không đổi lưới khi chọn Original. Màu tùy chỉnh cần được cân nhắc nếu gần màu đối tượng hoặc trục.

Khóa bộ đệm đường lưới và khung hình có chứa màu nền. Màu mới áp dụng cho ViewCapture nền đục, giữ đường xử lý riêng cho nền trong suốt và Z-buffer. Không thay đổi tài liệu, Undo hoặc màu kết xuất ngoại tuyến.

## Kiểm tra Windows

Bản `cargo-20270101-115452-353953-29080.log` chạy với bảy cấu hình cách ly trên Windows, Vulkan, RTX 3060. Mỗi ảnh `--ui-audit` có kích thước 1600 × 1000. Lấy màu phổ biến nhất trong một vùng ở mỗi góc nhìn để loại ảnh hưởng của lưới và trục.

| Cấu hình | Độ rộng thanh bên (px) | Kết quả ở cả bốn góc nhìn |
| --- | --- | --- |
| Hồ sơ mới | 240, 300, 460 | #020202 |
| Tệp cũ thiếu trường màu | 300 | #020202 |
| Pine đã lưu | 300 | #152824 |
| Taupe đã lưu | 300 | #4C443E |
| Original đã lưu | 300 | #000000 ở chế độ Wireframe |

Không tệp cấu hình mẫu nào thay đổi SHA-256 sau khi chạy. Trên ảnh mặc định với thanh bên rộng 300 px, điểm (160, 85) ở thanh bên và (1010, 72) trong lịch sử Command cùng có màu #01391C. Điểm (1050, 100) trong dòng nhập có màu #005126. Cả bảy lần chạy đều có 84 biểu tượng nằm trong thanh bên và không có lỗi bố cục.

Đối chiếu mẫu A đã chọn với ảnh hồ sơ mới ở cùng kích thước. Vùng bốn góc nhìn bắt đầu tại (300, 111), rộng 1300 px và cao 869 px. SHA-256 của các hàng pixel BGRA 32 bit giống nhau trên hai ảnh (`50f76330d70ceeb822f5e84a806ce6ac24124191dc448d5bfa406e49567c03b7`). Phép so sánh này dùng hai ảnh của Lamynus.

Bản này đạt 15 kiểm thử đơn vị về nền, lưới, bảng màu, biểu tượng và bố cục trong `cargo-20270101-115552-742591-38960.log`. Thêm 47 kiểm thử giao diện và 21 kiểm thử dock đều đạt trong `cargo-20270101-115715-275696-50216.log`.

## Kết quả trước khi chọn mẫu A

Bản thử Pine trong `cargo-20270101-113110-857898-52056.log` chạy hai lần với cấu hình cách ly. Đo màu phổ biến nhất trên từng góc nhìn ở 1600 × 1000 cho kết quả #152824 cả bốn lần với hồ sơ mới và #4C443E cả bốn lần với hồ sơ có màu Taupe. Mã SHA-256 của tệp cấu hình Taupe không đổi.

Bản build cargo-20270101-015114-621463-49816.log. Dùng hồ sơ thử riêng, chọn Slate (#303944), lưu và khởi động lại bằng tệp 602 đối tượng. Bốn góc nhìn giữ màu đã chọn. Đổi thử sang Taupe (#4C443E), bấm Cancel để trở lại Slate. Ring Rail cam, trục và lưới vẫn hiện rõ. SHA-256 tệp gốc và bản sao giống nhau. Chưa đo ảnh xuất trong suốt hoặc Z-buffer.

Bốn kiểm thử đạt trong cargo-20270101-015222-263289-3216.log, gồm màu lưới, loại bỏ bộ đệm cũ, lưu và hủy màu, ưu tiên Ring Rail. Kiểm tra nguồn công khai không có lỗi.
