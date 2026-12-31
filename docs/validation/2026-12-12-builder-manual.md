# Menu Builder ngày 12/12/2026

Đối chiếu 16 mã lệnh trong `Resources/menu/layout.json` với danh mục Rust, gói Matrix, Matrix 8 Book 1 (B1), Book 2 (B2) và Matrix 9 Addendum (A9). Số trang dưới đây là số in trên trang. B1 trang 5 và B2 trang 340–341 mô tả nhóm lệnh và vòng đời Builder. A9 đặt hai lệnh Clayoo trong SubD và Text On Curve trong Solids. LAMYNUS giữ các đường tắt này trong Builder và giữ nguyên mã lệnh. Tài liệu không xác nhận cả 16 mục cùng xuất hiện trong một phiên bản Matrix.

## Đối chiếu từng lệnh

| Mục LAMYNUS | Trang | Thao tác và kết quả | Giới hạn |
|---|---|---|---|
| BuilderEternity | B2 342–343 | Khi thiếu rail, chọn cỡ trong + Ring Rail rồi Start. RingWidth và Width dùng chung một giá trị. Danh sách đá, đổi cỡ, kéo tay nắm, nhập số và Styles. | Bộ chọn đá gọn trong bảng. Chưa tái hiện toàn bộ Gem Loader. |
| BuilderSignet | B2 343–346 | Start, Cross-Section hoặc 2 Shape. Ẩn thông số không dùng. Rê lên profile thử hình, rời mục khôi phục, bấm để giữ. Có Styles. | Chưa có trình sửa thư viện profile như Matrix. |
| ClayooCreationSignetRing | A9 18–20 | OK, Seal và Shoulder. Nhận Corner 0.0001 và Top Thickness 0.36. Hai chiều góc có ảnh hưởng riêng. | Xấp xỉ bằng mesh. Chưa đối chiếu mặt chia nhỏ với Clayoo. |
| ClayooCreationRing | A9 16–18 | Số đoạn trong, ngoài, trái, phải và kích thước trên, giữa, dưới. OK hoặc Enter. | Chưa xác nhận topology Clayoo. |
| TextOnCurve | A9 82–84 | Nhập chữ, chọn họ phông hệ thống, chỉnh căn và hai điểm đỏ. Both Sides chỉ hiện khi đùn dương. | Không đảm bảo mọi phông đều tạo được khối. |
| BuilderRaised | B2 347–349 | Sau khi chỉnh chữ, bấm Update Text để xem chữ phẳng rồi Update Ring để đặt lên đai hoặc một mặt NURBS đã chọn. Không có tay nắm trên viewport. | Pick Surface hỗ trợ một mặt chưa cắt. Chiều cao âm trên mặt riêng tạo khối cắt rời. Chưa hỗ trợ mặt trim hoặc tự trừ khối trên mặt này. |
| BuilderAwardRingBuilder | B2 349–353 | Ba bước hình viền, tiết diện và chữ hoặc họa tiết. Góc đối xứng thay cho hai góc. Giữ khoảng cách giữa nhiều đường kín. | Chưa kiểm mọi tổ hợp mặt, đá, khía, chữ và Boolean. |
| Builder_Rope | A9 82 | Dùng đường dẫn đã chọn, 1–6 sợi, Twists, Thread Spacing và ba kiểu đầu. Khi thiếu đường dẫn có thể bật Ring. | Ring là mở rộng của LAMYNUS. Vẫn có thể dùng Ring Rail tự nhận. |
| BuilderJump | B2 356 | Make Ring, rail phẳng hoặc cong. Kiểm kích thước ngoài và chiều dày với tiết diện tròn, vuông, bán nguyệt. | Chưa có trình sửa rail phẳng tùy ý. |
| BuilderFreeFormKnot | B2 354–356 | Hai đường cắt nhau tạo bốn đoạn. Chọn vai trò giao hoặc vòng X/Y, Apply và Select. | Chưa xác nhận các giao điểm suy biến. |
| BuilderKnot | B2 353–354 | Lưới 1–12 hàng và cột, cuộn, chuột trái/phải, ô trắng trống. Save và Open lưu mẫu cùng kích thước. | Mẫu lưu theo cấu hình LAMYNUS. Chưa kiểm trao đổi tệp với Matrix. |
| BuilderPatternBuilder | B2 356–357 | Danh sách 1–40. Gán lần lượt hai nhóm, bỏ chọn vẫn giữ nguồn. Chặn nhóm thiếu, trùng hoặc mất đối tượng. Preview theo từng nhóm. | Giữ đường tắt tự chia khi chưa gán ô. Chưa so hình từng mẫu với Matrix. |
| BuilderNautilusBuilder | B2 357 | Auto dùng tâm, bán kính và trục của đường tròn nguồn. Giữ tên gvNatBuiler của sách. | Khi thiếu mô tả tròn chính xác, lệnh dùng mẫu điểm. Chế độ nhân bản là mở rộng LAMYNUS. |
| BuilderMillWork | B1 5, B2 340 | Dùng đường cong để tạo hình dao và kiểm đường chạy dao LAMYNUS. | Thiếu Revo Manual và kiểm chứng thiết bị. |
| BuilderMillArea | B1 5 | Không chọn đối tượng sẽ mở Fixture Outline. Tạo một đường bao kín theo X/Y nhập. Chọn đường kín vẫn có chế độ dao và CAM. | Gợi ý 40 × 30 mm lấy từ khung dự phòng LAMYNUS, chưa xác nhận kích thước gá Revo. |
| BuilderMillWorkC | B1 5, B2 340 | Kiểm hình dao ngang và đường chạy dao trục C trong LAMYNUS. | Thiếu Revo Manual và kiểm chứng thiết bị. |

## Phạm vi kiểm chứng

Các ca egui dùng cửa sổ mô phỏng 1400 × 960 và gói Matrix chạy trong tiến trình. Với mỗi lệnh, bài thử lấy đích biểu tượng, tạo kết quả, Undo, rồi lặp lại qua CMD. Cả hai lượt phải có preview, tăng số đối tượng, cùng số kết quả và một bước Undo về số ban đầu. Kiểm từng bí danh riêng ở mức định tuyến. Chỉ những thao tác chuột có ca egui cụ thể mới có bằng chứng tương tác. Hình dựng chủ yếu là mesh, đường và phép biến đổi. Chưa nghiệm thu B-rep chính xác, toàn bộ F6, ảnh desktop, GPU, hiệu năng trên mô hình lớn hay vận hành máy phay.

## Kiểm thử trên Windows

| Nhóm | Kết quả | Nhật ký trong `build/logs/` |
|---|---|---|
| [Builder](../../addons/builders/src/tests.rs) | 14/14 | `cargo-20261212-211823-799208-36036.log` |
| [Điều khiển và tích hợp](../../crates/lamynus-app/tests/builder_commands.rs) | builder_commands 9/9, builder_panel 10/10, command_catalog 1/1, ring_family_panel 5/5 | `cargo-20261212-211819-948704-43880.log` |
| [Đóng gói](../../addons/matrix/tests/package.rs) | Một menu cho mỗi lệnh 1/1, gói Matrix 5/5 | `cargo-20261212-211823-799208-36036.log` |
| Ứng dụng và add-on Matrix | Build debug thành công | `cargo-20261212-211912-936081-37060.log` |

Tổng cộng 45 ca kiểm thử. Bài thử một cửa sổ mới đọc lại mẫu Knot dùng thư mục cấu hình tạm. Khi chạy từ mã nguồn, các mẫu được đặt cạnh cấu hình bố cục. Thử nghiệm trên đây chưa thay gói đã cài của người dùng.
