# Chọn lệnh theo phần phải thay đổi

Số trang dưới đây tính từ 1 theo trình đọc PDF, kể cả bìa. Đây là chỉ dẫn tra cứu. Đối chiếu tên, ID, lựa chọn đầu vào và kiểu kết quả bằng MCP trước khi áp dụng. Chỉ mở lại sách khi cần giải quyết chi tiết chưa rõ và được phép.

| Mã | Tài liệu | Số trang | Phạm vi |
|---|---|---:|---|
| A | matrix8_book_1.pdf | 246 | Giao diện, Builder, History, layer, bắt điểm, đo, Curve, Surface và Solid |
| B | matrix_8_book_2.pdf | 342 | Biến đổi, T-Splines, Matrix Art, thân, đá, ổ, dao và render |
| C | matrix9.0_addendum.pdf | 94 | Clayoo/SubD, Emboss, Smart Pattern, Texture, văn bản và quản lý góc nhìn |
| R | rhino5.pdf | 284 | Kiểu đối tượng, dựng chính xác, NURBS, phân tích và bài tập thực hành |

## Chọn cấu trúc hình học

| Dấu hiệu hoặc nhu cầu | Lệnh nên xét và đầu vào phải giữ | Khi chuyển sang phương án khác | Trang |
|---|---|---|---|
| Kích thước, trục và vòng chuẩn | Dùng đường tròn, cung, ellipse hoặc đoạn thẳng chính xác. Ring Rail nhận cỡ hoặc đường kính. Giữ tâm, mặt phẳng và đơn vị. | Lòng tròn mà đáy ngoài bè thì giữ lòng tròn, chỉnh tiết diện ngoài. Không scale cả bộ đá khi đổi size. | A 67–72, 87–88, 120–125, 132–143 · B 134–135, 143 · R 45–51 |
| Chỉ có hình chiếu | Hiệu chuẩn từng hình. Curve from 2 Views cho cùng một biên ở hai mặt phẳng. Interpolate Points khi đường phải đi qua mốc, Control Points khi cần ít tay nắm để chỉnh độ cong. | Khi các biên không tương ứng, dùng Cross Section Profiles, bổ sung tiết diện tại chỗ đổi dáng. Kiểm hướng và độ lệch khi Rebuild hoặc Refit. | A 135–136, 144–150, 166–167 · R 215–224, 241–247 |
| Thân trơn đối xứng trục, viền tròn xoay | Revolve quanh trục từ một biên dạng. Với đường chuẩn ngoài biến đổi, xét Rail Revolve. | Bề rộng hoặc độ dày thay đổi quanh ngón thì dùng Sweep hay Loft. | A 201–203 · R 57–63, 133–142 |
| Thân có một đường chạy quyết định hình | Ring Rail → Profile Placer → Sweep 1 Rail. Giữ các tiết diện đáy, hông, vai và đỉnh cần điều chỉnh. Kiểm mặt phẳng cục bộ. | Khi hai mép đều phải đi đúng hai đường chuẩn, dùng Sweep 2 Rails và kiểm các đầu tiết diện chạm đúng ray. | A 180–186 · B 135–141 · R 64–67, 149–159 |
| Nhiều tiết diện đã xác định theo góc hoặc trạm | Loft qua tiết diện cùng loại mở hoặc kín, chọn theo thứ tự, đồng hướng và căn seam. Giữ thứ tự theo góc trong biên bản dựng. | Nếu cần khống chế cả biên dọc, xét Sweep 2 hoặc Sweep Multi. Profile Sweep cho hai biên dạng phẳng kín khi không cần ray, nếu có hỗ trợ. | A 187, 193–195, 212 · B 137–139 · R 56, 223, 246 |
| Hình có lưới biên, vai tách, chuyển tiếp | Curve Network khi hai họ đường cắt nhau nhất quán. Blend Curve hoặc Blend Surface để nối. Xác định cần khớp vị trí, tiếp tuyến hay độ cong. | Tránh ép nối biên vượt dung sai. Kiểm hướng, độ cong và cạnh hở trước Union. | A 107–110, 146–148, 189–196, 209–211 · R 93–96 |
| Dây tròn, tim, vòm, chấu, đai đỡ | Solid Pipe từ đường tâm, giữ bán kính, đầu mút và kiểu nắp. Dùng Circle làm đường tâm cho đai tròn. | Dây dẹt, móng thay đổi tiết diện hoặc cần điều khiển hướng thì Sweep 1 với profile riêng. Kiểm bán kính cong nhỏ nhất, giao nhau và liên kết chân. | A 180–183, 231–232 · R 122–131, 165–169 |
| Mặt phẳng, lỗ, dải thẳng | Planar Curves cho vòng kín đồng phẳng. Extrude theo trục nếu tiết diện không đổi. Giữ vòng trong/ngoài. | Mặt hở cần xử lý mép. Cap chỉ cho lỗ phẳng thích hợp. Đo lại khối sau cắt. | A 197–201, 219–229 · R 30–31, 54–55, 269–277 |

## Chọn cách đặt đá, làm ổ và cắt

| Điều người dùng chốt | Ưu tiên xét trong Matrix | Kiểm trong Lamynus | Trang |
|---|---|---|---|
| Một viên có cỡ, dáng và chiều sâu | Gem Loader. Gem Profile và Gem Guides để lấy đường chuẩn. | Kiểm đường kính tại girdle, độ sâu, mặt bàn, hướng culet và metadata. Không thay đá bằng Sphere. | B 176–177, 197–202 |
| Hàng đá một cỡ có khe đều | Gem on Curve. Advanced khi cần thêm điều khiển. | Chọn điểm chuẩn girdle/table, chiều tăng dọc đường, khoảng đầu/cuối, hướng xoay và khoảng hở thực. | B 177–186 |
| Chính xác N viên, hoặc chuỗi nhiều cỡ | Array Polar cho N viên giống nhau đều quanh tâm. Gem Count on Curve khi khóa số lượng trên đường và chấp nhận kết quả đã kiểm. Gem List on Curve khi khóa thứ tự, cỡ hoặc hình. Multi cho nhiều hàng. | [Đo góc phủ thật](jewelry.md). Không nội suy cỡ khi bảng yêu cầu các nhóm rời. Nếu cấm Mesh, dùng tuyến BRep đã kiểm. | B 15, 187–197 |
| Đá theo mặt, giữa hai biên hoặc quanh đá chủ | Gem on Surface cho từng vị trí, Gems Between 2 Curves cho dải, Halo Builder cho quầng, Pavé cho vùng. | Dùng pháp tuyến cục bộ, bảo toàn kích thước đá khi đổi hướng. Đối chiếu số lượng, khoảng cách, chỗ giao và khả năng giữ đá. | B 203–209, 217–232 |
| Ổ chủ, viền kín hoặc hàng chấu | Head Builder cho basket, Bezel Builder cho viền, Prong Builder cho hàng. Phân biệt Flow theo hàng với North theo từng viên. | Kiểm đầu ra trước khi nhân. Khi có họa tiết riêng hoặc lệnh chỉ trả Mesh, tách đường tâm và profile, dựng Pipe/Sweep. Chấu dùng chung cần chạm hai viên, chấu biên đúng viên cuối. | B 243–264 |
| Ổ từng viên, đường kênh hoặc lỗ thoát | Gem Cutter, Gem Cutter Library, Channel Builder, Micro Prong Cutter, Bright Cutter theo mặt cắt cần tạo. | Giữ dao riêng. Kiểm U-cut ở mặt cắt ngang. Dao Azure chưa chứng minh rãnh U. Khi thân là Surface, xác nhận phép cắt hỗ trợ đầu vào đó hoặc chuẩn bị biên cắt để dựng tiếp. | A 219–224 · B 171–173, 272–292 |

## Chọn mức sửa và kiểm tra

- **Builder và History.** A 27–29, 43–55, 82–86, 183–187 và B 149, 264, 273, 291. Tách nguồn và kết quả. Phân biệt ghi quan hệ với cập nhật quan hệ. Sửa trực tiếp kết quả, Join, Trim, Split hoặc Boolean có thể thay ID hay làm đứt quan hệ. Dùng bản sao hoặc mốc trước biến đổi. Kiểm khả năng sửa sau mở lại. R 69–71, 97–100 giải thích giới hạn điểm điều khiển và phân nhóm.
- **Biến đổi.** B 9–40, 164–166, 233–241 và R 73–91, 263–268. Dùng Rotate 3D, Mirror hoặc Orient cho vật cứng. Kiểm chiều trục và metadata sau sao chép. Flow biến dạng chỉ hợp với đối tượng được phép biến dạng. Đá trên đường tròn có thể xoay từ vị trí đỉnh quanh trục ngón theo góc trạm. Trên đường bất kỳ dùng khung tiếp tuyến và pháp tuyến.
- **Tạo hình tự do.** B 41–113 và C 7–57. SubD và T-Splines phù hợp khi cần sửa lưới điều khiển hữu cơ và kiểu đó được phép. Phân biệt Clayoo Pipe, Ring, Sweep, Loft với lệnh Surface/Solid cùng tên. Chuyển sang NURBS sau cùng không khôi phục đường dựng ban đầu. C 58–84 mô tả Emboss có thể sinh Mesh ngay cả từ Curve kín.
- **Hiển thị và sản xuất.** A 73–80, 89–104, 107–125, B 142–151, 224–225, 293–340, C 85–93 và R 93–104, 278–284. Phân biệt vật liệu, texture, lưới hiển thị, bản in và hình học lưu. Đo trên hình học. Kiểm vật thể lỗi, hướng, cạnh hở, va chạm và liên kết trước khi nói tới khối đúc, thể tích hay trọng lượng.
