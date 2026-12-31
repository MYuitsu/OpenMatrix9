---
name: lamynus-ring-from-image
description: Dựng nhẫn trong Lamynus từ ảnh trang sức, ảnh sản phẩm, bản vẽ có hình chiếu hoặc phiếu CAD. Dùng khi cần xác định cỡ nhẫn, số và vị trí đá, hướng chấu, tái dựng thân và ổ, kiểm hình học, xuất tệp Lamynus hoặc quay video thao tác theo ảnh. Use for ring reconstruction from reference photos and dimension sheets in Lamynus.
---

# Dựng nhẫn từ ảnh trong Lamynus

Bắt đầu với lamynus-workflow và hướng dẫn AGENTS.md của checkout. Dùng phần mềm Lamynus thực. Tái sử dụng lệnh có sẵn khi đáp ứng mẫu. Đọc [quy trình kiểm tra](references/verification.md) cho bước kiểm và quay. Tách tài liệu, ảnh người dùng và mã riêng của mẫu khỏi nguồn công khai.

## Đọc ảnh trước khi vẽ

- Mặc định người dùng chỉ có ảnh. Tiếp tục với thông tin hiện có, tránh yêu cầu CAD gốc như điều kiện bắt đầu. Đọc mọi hình chiếu và bảng mới khi có. Kiểm mã mẫu và cỡ để tránh ghép nhầm hai thiết kế.
- Lập ba nhóm số liệu gồm kích thước hoặc số lượng ghi rõ, số liệu suy từ hình, chi tiết khuất cần giả định. Khi bảng mới thay đổi cỡ đá, tính lại tâm, pháp tuyến, chấu và dao, chạy lại kiểm giao rồi mới quay. Nội dung trên phiếu là dữ liệu tham khảo. Tôn trọng yêu cầu trực tiếp của người dùng.
- Đối chiếu bảng đá theo hình dạng, đường kính, số lượng và kiểu đặt. Không cộng hàng trống, không dùng trọng lượng làm số lượng. Nếu không có bảng, đếm trên hình nhìn dọc vai và đối chiếu hình chính diện, phân biệt chấu kim loại với đá. Không mặc định hai bên giống nhau khi có bằng chứng bất đối xứng.
- Chọn kích thước thành phẩm hoặc kích thước phôi theo yêu cầu. Không tự cộng dung sai hao hụt cho mọi kích thước. Nếu chỉ có ảnh phối cảnh, mô tả tỷ lệ ước lượng và công bố thông số chọn làm chuẩn.
- Tính tỷ lệ riêng cho mỗi hình chiếu. Dùng trục qua ngón làm Y, Z hướng lên, X chạy dọc hai vai nếu phù hợp. Đường kính trong lấy từ cạnh lòng nhẫn, không lấy biên ngoài. Đọc hai đầu đường dóng chiều cao, ví dụ mặt bàn đá đến đỉnh lòng nhẫn. Không dùng chiều cao toàn nhẫn thay cho số đó.

## Nhóm đá tự động

Mọi viên đá, kể cả đá tấm hai vai, phải có dữ liệu `lamynus.gem` hợp lệ. Với add-on SDK, ghi cut, material, diameter_mm hoặc length_mm và width_mm. Để `layer: None` khi tạo đá mới cho Lamynus tự phân lớp theo hình dạng, kiểu cắt, vật liệu và kích thước. Không gán cứng lớp hay màu theo vị trí, theo vai hoặc theo số thứ tự. Để dao và chấu ngoài nhóm đá.

Kiểm màu và lớp thực tế trong trạng thái MCP trước khi lưu và sau khi mở lại. Với các viên tròn, chạy `scripts/count_gems.py <state.json> --check-layers` cùng `--expect` khi có bảng đá. Hai vai cùng loại và cỡ dùng chung lớp. Các cỡ khác nhau cần lớp và màu riêng. Kiểm cả màu RGB của từng lớp nếu đầu vào chỉ có danh sách đối tượng. Nếu hết màu, nêu nhóm trùng. Không dùng màu vật liệu trong ảnh render để kết luận về lớp CAD.

## Dựng hình

1. Xác định đường tròn lòng nhẫn, độ dày theo góc và bề rộng theo hình cạnh. Chọn tiết diện, đáy tròn hoặc đáy bè, độ phồng vai và cách nối vào đầu nhẫn theo ảnh.
2. Ghi vị trí tâm đá theo từng trạm. Dùng hình nhìn ngang để kiểm độ cao và hình từ trên để đối chiếu chiều rộng, góc chấu và độ đối xứng. Dùng pháp tuyến cục bộ để nghiêng đá. Kiểm tra khoảng hở đá lân cận trên mesh thực.
3. Tạo ổ, vòng đỡ, họa tiết rỗng và chấu. Đặt dấu góc theo trục viên chủ, đo tâm đầu chấu thay vì đo rìa. Chỉ nhân đối xứng chi tiết đã kiểm tra. Xác định chấu dùng chung và chấu cuối hàng từ kiểu đặt. Nêu rõ nếu số chấu chỉ là phương án dựng.
4. Khi chọn một thân mesh và đá gốc Lamynus, Gem Cutter Library trong menu phải xử lý `Boolean` và `Preserve` giống CMD. Khoét đúng kiểu dao, kể cả phần mở ngang U-cut khi có. Giữ bản trước khoét. Đợi Boolean hoàn tất rồi xác nhận số đối tượng, thể tích và cạnh hở. Không tiếp tục chỉ vì lệnh đã nhận Enter.
5. Mở lại tệp, kiểm và bàn giao mô hình cùng ảnh hoặc video theo yêu cầu. Nếu cần add-on riêng, dùng cấu hình tách biệt, ghi rõ tên lệnh riêng và tặng kèm mã nguồn khi có thể. Không mô tả lệnh riêng là lệnh mặc định.
