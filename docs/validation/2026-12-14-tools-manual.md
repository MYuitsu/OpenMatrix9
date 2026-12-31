# Tools · Đối chiếu 31 lệnh với Matrix

Phạm vi là 31 nút trong Resources/menu/layout.json. Số trang dưới đây tính theo PDF Matrix 8 Book 2, chương Tools. Danh mục gốc ở trang 133. Đối chiếu thêm thao tác F6, MSR và Sweep trong Book 1. Những tiện ích LAMYNUS được ghi riêng. Các trang và tệp mẫu thương mại ở ngoài kho mã.

## Kiểm tra theo lệnh

“Đã kiểm” chỉ nói đến luồng được mô tả trong cột đó. Các hàng còn việc phải kiểm tra tiếp chưa được nghiệm thu toàn bộ.

| # | Lệnh | Trang | Hành vi hiện có hoặc vừa sửa | Phần còn phải kiểm tra hoặc bổ sung |
|---|---|---|---|---|
| 1 | Ring Rail | 134–135 | Giữ VNM mm, tùy chọn vùng, ni riêng, thay rail, Undo và History | Đối chiếu hộp vùng và thao tác chuột |
| 2 | Profile Placer | 135–139 | Dịch Z theo tiếp tuyến cùng X/Y, rail thứ hai, đặt tự do | Mirror liên kết, Break Mirror và chỉnh nhiều profile |
| 3 | Outside Ring Rail | 139–140 | Giữ nguồn, tâm, Lock và Edit Outside. Đo các cực trị ngoài tay nắm | Kéo bốn tay nắm thật, Reset và thư viện tùy chỉnh |
| 4 | Custom Rail | 140–141 | Mặc định hai nửa rời, chung hai đầu. Chỉ xóa nguồn đã dùng nếu bật tùy chọn | Đường dẫn không đơn trị và rail bị xoay |
| 5 | Four Rail Profile | 141–142 | Bốn giao điểm, tạo mặt NURBS nội suy qua tiết diện. Từ chối khi thiếu tiết diện | Kiểm tra xoắn trên rail cong, History của Sweep 4 và chế độ chọn hai điểm |
| 6 | Metal Weights | 142–143 | Kiểm tra khối kín bằng nguồn, giữ bộ lọc Metal Only và chỉ/phân | So sánh chế độ vật liệu từng vật |
| 7 | Ring Resizer | 143–144 | Ưu tiên tâm và bán kính rail XZ, ManualSize cho nhập tay. Đầu ra là bản mesh theo manual | Kiểm tra lưu riêng từng ni, STL Options và vùng bảo vệ qua chuột |
| 8 | Surface Pullback | 144–145 | Drop Depth, Bevel và Cap cho mesh. Chặn việc thay BRep bằng lưới hiển thị | Cắt BRep chính xác và kiểm tra vùng trim |
| 9 | Bermark Library | 145 | Duyệt danh mục 3DM cục bộ, tìm, xem trước và thêm mẫu. Mẫu tham số là tùy chọn | Đối chiếu dữ liệu chi tiết, ảnh thu nhỏ từng mẫu |
| 10 | Stuller Findings Library | 145–146 | Cùng trình duyệt 3DM, bốn góc nhìn, kích thước hiển thị ước lượng. Chưa nhập được 59 mẫu cài sẵn | Lựa chọn chất lượng và cỡ theo dữ liệu nhà cung cấp |
| 11 | Smart Target | 146 | Đánh dấu điểm và tay nắm mới trong tài liệu | Liên kết vị trí điểm với toàn bộ tay nắm |
| 12 | Smart Target Add | 147 | Nhận điểm hoặc tâm tay nắm đã đánh dấu | Di chuyển đồng thời cả cụm |
| 13 | Smart Target on Curve End | 147 | Dùng hướng tiếp tuyến ở đầu gần vị trí chọn, từ chối đường kín | Tự cập nhật theo đường nguồn sau sửa |
| 14 | Smart Blend | 147–148 | Lọc tay nắm, lưu hai nguồn và Bulge khi ghi History | Kiểm tra kéo chuột và cập nhật mạng lưới |
| 15 | Smart MSR | 148–149 | Lọc đối tượng đã đánh dấu trong phiên, gọi lại để tắt | Duy trì lọc qua nhiều lần chỉnh và xoay một nhánh bằng chuột |
| 16 | Join History | 149 | Controller giữ cha, tạo con. Add-on tách rời từ chối khi không có dịch vụ History | Kiểm tra thêm chọn sau khi gọi lệnh |
| 17 | Image Trace | 149–150 | PNG, BMP, PGM/PPM, Invert, Blur, lọc đường ngắn và giới hạn kích thước | Outline, nhóm, định dạng bổ sung và xem trước khi chỉnh |
| 18 | Object Checker | 150–151 | Giữ kiểm tra BRep và mesh hiện hành | Xác minh chọn và tô từng cạnh hở |
| 19 | Mesh Repair | 151 | Giữ nguồn mặc định, kiểm tra kết quả trước khi cho phép xóa. Giữ tùy chọn SDF | Simple Planes, Milgrain và Extended Repair |
| 20 | 3D Printing | 151–160 | Hỗ trợ tay, tự động, đế và bản sửa để in. Giữ mẫu gốc | Chữ trên mặt và trên rail, đầy đủ chế độ trụ, History Mirror |
| 21 | Profile | 160–162 | Nhận một đường kín phẳng, giữ trọng số, đổi kích thước hoặc đặt gốc | Trình chỉnh Origin và thư viện bằng tay nắm |
| 22 | Profile Merge | 162 | Hai biên kín đồng phẳng, giữ nguồn, kiểm tra một biên đầu ra | Đường tiếp xúc và bảo toàn cung chính xác |
| 23 | Profile End Cap | 162–163 | Mặt NURBS hữu tỉ, giữ biên và trọng số, điều chỉnh Amount và Flip | Độ liên tục mép với mặt lân cận, kéo Shift |
| 24 | Custom Rail Advanced | 163–164 | Từ chối phần ngoài không dựng được, chỉ xóa nguồn đã dùng | History điểm điều khiển trên đường dáng |
| 25 | Object on Curve | 164–167 | Chỉ sao chép các vật, giữ đường dẫn. Chọn đoạn, offset, roll, flip, tỷ lệ hai đầu | F4, Gem Tops, trình duyệt, khoảng cách biến thiên |
| 26 | Surface Inset | 167 | Mặt thành NURBS với Angle, Length, Splits, Tolerance và Direction. Pocket là tùy chọn mesh | Tạo đáy, trim, kiểm tra tự giao trên mặt phức tạp |
| 27 | Mesh Reducer | 167–168 | Chỉ nhận mesh nguồn, giữ bản gốc mặc định, có Delete | Weld, Weld Angle, Split Disjoint và Model Units |
| 28 | Mesh Mapper | 168–169 | Top/Bottom và Left/Right, Maintain Z, giữ nguồn. Chuyển mesh dùng MeshFromNURBSObject | Ánh xạ trực tiếp lên mặt và kiểm tra đường bắt chéo |
| 29 | Curve Transform | 169–171 | Giữ đầu được chọn, chuyển tiếp liên tục, Scale, Straighten và Blend | Mirror và thao tác chọn điểm trên viewport |
| 30 | Center Line | 171 | Chiếu đường giữa lên mặt, kiểm tra hai guide. MeanOnly là tùy chọn | Mặt có lỗ trim và đường kín |
| 31 | Boolean Builder | 171–173 | One by One và Force Boolean trên mesh nguồn. Giữ dao thất bại, Keep Cutters và Undo | Đường xử lý BRep trong Builder, Auto Move và Auto Scale từng bên |

## Quy trình kiểm tra

- Dùng phiên bản Matrix đã tạo lại từ manifest nguồn. Kiểm thử Tools riêng và Matrix chung, kiểm tra cả khi tắt add-on.
- Mỗi lệnh cần thử bằng menu, CMD, các đường F6 và MCP được hỗ trợ. So sánh nguồn, xem trước, kết quả, Cancel, Undo, Redo, lưu và mở lại. Kết quả gọi qua controller chưa xác nhận thao tác chuột hoặc ảnh GPU.
- Tệp DDLR-651 chỉ dùng làm dữ liệu kiểm thử riêng. Kiểm tra mã đối tượng, layer, 19 viên đá, mặt NURBS và độ thẳng của tiết diện sau khi thay Bottom Thickness. Không lưu đè tệp nguồn.
- Trình đọc 3DM cần worker trao đổi dữ liệu của LAMYNUS. Tệp xem trước không được ghi vào bản vẽ trước khi nhấn Add. Mở lại thư mục khi tệp đã thay đổi.

## Kết quả Windows ngày 14-12-2026

Đã chạy Rust ở chế độ debug, hai tác vụ Cargo đồng thời tối đa. Các lượt kiểm thử ứng dụng dùng RUST_MIN_STACK 32 MiB sau khi một ca Clay Box tràn ngăn xếp mặc định. Tên log dưới đây nằm trong build/logs. Một số bài được chạy lại ở nhiều cấu hình nên không cộng tổng các lượt.

| Kiểm tra | Kết quả | Log |
|---|---|---|
| Trước sửa | 5 ca đỏ cho Join History, Sweep 4, End Cap và Mesh Reducer | cargo-20261214-170114-990614-10336.log |
| Add-on Rust | 32 Tools, 18 Setting Tools, 1 Matrix đạt | cargo-20261214-174007-715698-45016.log |
| Gói Matrix | 6/6 đạt, gồm so manifest, tài liệu lệnh, tên gọi và tiếng Việt | cargo-20261214-174142-582017-56836.log |
| Ứng dụng | 49 phiên add-on, 6 Join History, 45 Join History UI, 1 thư viện, 4 Outside Rail và 1 Sweep 2 đạt. Cấu hình này bỏ qua 12 ca có điều kiện | cargo-20261214-173911-886496-53308.log |
| Luồng Tools riêng | 6/6 đạt, gồm Mesh Mapper qua DLL đã đóng gói, Smart Blend lưu và mở lại, từ chối nguồn Stuller thiếu hình học và thử thư mục khác | cargo-20261214-173843-794021-19056.log |
| DDLR-651 | 1/1 đạt, gồm khôi phục BRep bằng worker khớp SHA-256, lưu bản sao, mở lại, chỉnh đáy và Undo. Toàn ca chạy 482,70 giây | cargo-20261214-173221-197392-37868.log |
| Kiểm kê Stuller | 59 tệp, 41 không có root nhập được, 18 bị từ chối, 0 tệp có root nhập được | cargo-20261214-173414-845445-18800.log |

Sau khi mở lại DDLR-651 có 137 đối tượng, 65 curve, 19 viên đá, 2 mặt và 4 recipe. Không có đối tượng mesh. Lấy 32.769 mẫu trên rail ngoài, thử 1.025 vị trí trên mỗi mặt ở nhiều tọa độ ngang. Biên ngoài có đỉnh +10,94 mm, đáy −10,31 mm và hai bên ±10,49 mm. Đường kính lòng 16,92 mm với sai số lấy mẫu dưới 0,0001 mm. Đổi BottomThickness từ 1,85 sang 1,95 mm chỉ thay đổi hình học Outside Rail và hai mặt liên kết. Giữ ID và lớp của từng nguồn. Phép thử này không đo lại chiều rộng đáy, kích thước đá hay độ bền khi đúc.

Danh mục tại máy có 244 tệp Bermark. Một mẫu Engagement đã qua xem trước, chèn và Undo. Trình đọc Stuller chưa có hình học nhập được trong các tệp cài sẵn. Bài thử xác minh từ chối mà không tạo đối tượng hay thêm Undo, sau đó kiểm tra chức năng chọn thư mục khác bằng mẫu 3DM được hỗ trợ. Không tính mẫu thay thế là kết quả nhập Stuller thành công.

### Bản thử

- Host debug được build với hai worker BRep hiện hữu và dấu kiểm SHA-256 trong cargo-20261214-174004-234294-16116.log.
- Gói Matrix dùng bản dựng riêng có tính năng export trong cargo-20261214-173757-837348-57820.log. Kiểm tra bằng lamynus-addon validate cho kết quả 344 tệp, 339 lệnh và 741 thiết lập trên toàn gói. SHA-256 ZIP là `f2408bb4075a5d2a417599e27f9c63f0762c37d963bb7302a586036b463cd4bb`.
- Không chép thư viện thương mại, tài liệu PDF hoặc mô hình riêng vào gói. Gói ZIP là add-on, cần host mới để có đầy đủ thay đổi History, giao diện thư viện và tiến trình nền. Chưa thay phiên bản release hay cấu hình MCP đang hoạt động.
