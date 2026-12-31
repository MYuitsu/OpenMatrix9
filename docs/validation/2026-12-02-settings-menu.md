# Settings trong Matrix 9 và LAMYNUS

Hai bản `Config/MainMenu.ini` và `Defaults/Settings/MainMenu.ini` của Matrix90 cài trên Windows có cùng 12 mã, cùng thứ tự ở Menu16. Đối chiếu với `Resources/menu/MainMenu.ini` và danh sách mà sidebar LAMYNUS sử dụng cho thấy thiếu 0 biểu tượng. Trước khi sửa, 1/12 biểu tượng dẫn tới lệnh tích hợp khi tắt gói LAMYNUS Matrix. Mười biểu tượng khác dùng ID tính năng trong khi controller nhận mã Builder. Sau khi sửa có 11/12 lệnh tích hợp và 12/12 khi bật gói. Cột kết quả dưới đây ghi phạm vi đã có fixture.

| Ô | Tên hiển thị | Lệnh Matrix | Khi tắt gói | Kết quả và giới hạn |
|---:|---|---|---|---|
| 1 | Head Builder | `gvHeadBuilder` | Có | Dựng đầu ổ với chấu và rail, chỉnh riêng một chấu ở Level 4. Chưa so mặt cắt đầu ổ với mẫu Matrix. |
| 2 | Bezel Builder | `gvBezelBuilder`, `gvBezel` | Có | Ba mode bezel, profile, seat angle và cắt theo Ring Rail có fixture. Chưa so toàn bộ profile và kết quả Boolean gốc. |
| 3 | Clayoo Bezel | `ClayBezel` | Cần gói | Có Seat Length, Seat Angle, Dome Height trong Builder, CMD và viewport. Đầu ra là mesh. Chưa đo mặt giới hạn SubD của Matrix. [Đối chiếu tiết diện](2026-12-02-clayoo-bezel.md) |
| 4 | Pull Object to Rail | `gvPullToRail` | Có | Di chuyển/biến dạng mesh theo rail, có fixture Mode, Zone và Gap. Chưa so kết quả trên đầu ổ bất kỳ. |
| 5 | Bezel Cutter Builder (Scallop Bezel) | `gvBezelCutter` | Có | Dựng cutter, chỉnh kích thước, thử cắt bề mặt. Settings và Cutters dùng chung mã. |
| 6 | Prong Builder | `gvProngAdder` | Có | Xem trước chấu theo hàng đá, đổi thông số, tạo chấu và Undo. Hình chấu của mọi style chưa được so với Matrix. |
| 7 | Prong Editor | `gvProngEditor` | Có | Chỉnh chấu đã tạo, thử chọn nhiều chấu và Undo. Phạm vi fixture dùng chấu LAMYNUS. |
| 8 | Prong on Surface | `gvProngOnSurface` | Có | Đặt nhiều chấu, chỉnh hướng, thử trên mặt và mesh. Chưa so thao tác trên mặt trim phức tạp. |
| 9 | Bead on Surface | `gvOrientOnSurface` | Có | Bản tích hợp đặt bi theo UV. Gói có thêm chế độ Object để định hướng bản sao, xoay, đảo hướng và xem trước mesh đã chọn. |
| 10 | Metal from Gems | `gvMetalPiece` | Có | Dựng kim loại hoặc cutter từ hàng đá, dùng được đường biên đã chọn. Chưa so mọi kiểu góc và hai đầu hàng. |
| 11 | Bead on Curve | `gvBeadOnCrv` | Có | Tạo dãy hạt theo số lượng hoặc khoảng cách. Chưa xác minh hết các loại vật thể và bố trí ở góc. |
| 12 | Channel Border Curve | `gvChannelBorder` | Có | Tạo hai đường dẫn cho hàng đá và dùng lại làm đầu vào Metal Piece. Chưa so riêng cả ba kiểu nối dài Line, Arc và Smooth. |

## Nguồn đối chiếu

Book 2 trang PDF 242–271 mô tả các workflow Setting. Trang 242 còn liệt kê T-Splines Bezel và T-Splines Under Bezel của Matrix 8. Addendum Matrix 9 trang PDF 20–22 xác nhận Clayoo Bezel dùng chung cho Settings, SubD và F6 khi chọn đá. Hai lệnh T-Splines không chiếm ô riêng trong Menu16 của Matrix 9. Trang giao nhau cần đối chiếu tiêu đề và tên lệnh vì phần trích hai cột có thể lẫn nội dung liền kề.

Trong bản VB6 decompile, các form Head, Bezel, Bezel Cutter, Prong Adder, Prong Editor, Prong on Surface, Bead on Surface và Metal Piece chứa tên lệnh. Ví dụ Bezel gọi `_gvBezel` ở 015D059C. Bead on Surface gọi `_gvOrientOnSurface` ở 016C9E24, xử lý Flip ở 016CA081 và có trường góc ở 016CA64F. Trong `modTopMenu`, các vị trí 01A48AB0, 01A5498D, 01A56F2C và 01A58621 lần lượt xác định Clayoo Bezel, Bead on Curve, Channel Border và Pull to Rail. Các vị trí này xác định liên kết giao diện, chưa xác định thuật toán tạo mặt.

## Kiểm chứng và phần còn mở

### Video hướng dẫn 12 lệnh

[Mở video Settings có phụ đề tiếng Việt](../../build/settings-recording-20261202/LAMYNUS-Settings-12-lenh-v2.mp4). Mỗi chương trình diễn một ví dụ trên giao diện LAMYNUS, từ đầu vào được chọn đến kết quả sau Enter. Hình được ghi từ cùng cây widget và viewport GPU với ứng dụng, dùng đầu vào chuột và bàn phím phát lại. Các mẫu đầu vào được chuẩn bị và chọn bằng controller. Cả 12 ví dụ đều thay đổi tài liệu và tạo bước Undo. Số vật thể giữ nguyên ở Pull Object to Rail và Prong Editor vì hai lệnh chỉnh vật thể hiện hữu.

| Mốc | Lệnh | Ví dụ trong video |
|---|---|---|
| 00:00 | Head Builder | Đá tròn, 6 chấu và 2 vòng đỡ |
| 00:17 | Bezel Builder | Seat Angle 35° |
| 00:34 | Clayoo Bezel | Đá oval 6 × 3 mm, kéo đĩa bệ và mũi tên mép bo rồi nhập 0,50 mm, 30° và 0,65 mm |
| 01:05 | Pull Object to Rail | Đầu ổ chấu, Ring Rail, Conform, Zone 35 và Gap 0,10 mm |
| 01:28 | Bezel Cutter Builder | 8 cutter quanh bezel |
| 01:45 | Prong Builder | Hàng 3 đá, đường kính chấu 0,85 mm và chiều cao 1,20 mm |
| 02:05 | Prong Editor | Chỉnh riêng một chấu thành đường kính 1,40 mm và chiều cao 1,80 mm |
| 02:25 | Prong on Surface | Chấu 1,20 mm ở UV (0,4; 0,6) |
| 02:45 | Bead on Surface | Hạt tròn, Scale 2 ở UV (0,6; 0,4) |
| 03:05 | Metal from Gems | Tạo kim loại theo hàng đá với End Offset 0,45 mm |
| 03:23 | Bead on Curve | 7 hạt trên đường dẫn |
| 03:43 | Channel Border Curve | Hai đường biên, Offset 0,30 mm |

Ở 00:35 trong lần quay đầu, các đường chéo nối về đỉnh đầu tiên khi chia tam giác mặt bàn đá oval. Bộ lọc cạnh hiển thị nay nhận diện hai tam giác kề nhau trên mặt bàn phẳng và giữ đường bao. Chương Clayoo quay lại bằng góc nhìn từ trên và góc ngang tô mặt. Với đá 6 × 3 mm, tâm hộp bao XY sau khi tạo vành là (0, 0) mm cho cả hai vật thể. So sánh trước và sau xác nhận mesh và phép đặt của đá không đổi. [Xem riêng chương Clayoo Bezel](../../build/settings-recording-20261202/oval-fixed/Clayoo-Bezel.mp4).

Mẫu oval trong thư viện Diamond của Matrix 9 có một mặt bàn phẳng với tám cạnh. Trong LAMYNUS, Gem Loader nay giữ mặt bàn thành một mặt CAD khi tạo B-rep. Kiểm thử với 4, 16 và 128 đỉnh xác nhận số cạnh CAD trên mặt bàn bằng số cạnh đường bao và thể tích khối khớp mesh trong 0,000001 mm³. Trên viên oval 6 × 3 × 2 mm, hai ảnh lấy từ cùng một camera sau khi tạo B-rep bằng CMD. Các cạnh hội tụ xuống chóp đá vẫn nhìn xuyên được trong Wireframe. Undo trả tài liệu về trạng thái trống. Mẫu LAMYNUS mặc định có 16 cạnh mặt bàn, nên kết quả này chỉ xác nhận cách biểu diễn mặt phẳng và đường biên. [Đối chiếu Wireframe và Shaded trong LAMYNUS](../../build/settings-recording-20261202/oval-fixed/Oval-Wireframe-Shaded.png).

FFmpeg đã giải mã toàn bộ 2.882 khung hình H.264. FFprobe xác nhận 12 chương, 1440 × 1000, 12 fps, 240,167 giây. SHA-256 của MP4 là `F37E4E64E2AE2B6AF244F860787203D509A35AB3D8DB17CEFB373BE3AC83DE8C`. Video dùng Book 2 trang PDF 242–271 và Addendum trang PDF 20–22 làm hướng dẫn. Việc đo so sánh với mô hình xuất từ Matrix 9 vẫn còn mở.

- Kiểm thử `settings_commands`, `head_commands` và `ring_cutters` chạy với OCCT. Ca Prong Builder đi từ mã biểu tượng qua controller đến số lượng chấu thực tế và dữ liệu của từng chấu.
- Ca add-on `object_on_surface_previews_the_same_oriented_copy_it_commits` kiểm tra điểm đặt, trục X/Z, đỉnh và tam giác preview của một khối bất đối xứng khi xoay 90°, bật Flip và đặt offset 0,5 mm. Ca Clayoo kiểm cả thứ tự mép trong/ngoài vì một mesh tự cắt vẫn có thể kín và có thể tích dương.
- Hai ca tích hợp kiểm cả 12 mã với gói tắt và bật. Một ca nạp gói qua DLL Windows thật trong hồ sơ tạm. Cả hai chạy Clayoo Bezel lần lượt bằng biểu tượng và CMD với đá oval LAMYNUS 6 × 3 mm, xoay 90° và tịnh tiến. Preview giữ nguyên tài liệu. Khi xác nhận, tâm và trục dài của vành khớp đá, bản ghi đá gốc còn nguyên, style được lưu riêng và một lần Undo khôi phục các vật thể ban đầu. Chưa kiểm đá nằm trong block instance.
- Fixture Python kiểm SVG Settings được ưu tiên khi xuất và Clayoo dùng lại đúng tài nguyên SubD.
- Đã đạt 53 ca ứng dụng (Settings, Head, Ring Cutters và danh mục), 22 ca của hai thư viện add-on, 2 ca tích hợp ở trên và 19 ca xuất biểu tượng. Khi chạy rộng hơn, hai ca ngoài Settings còn lỗi ở Union và Box. Bộ kiểm đồng bộ tài liệu toàn gói còn báo các trang lệnh Gems/SubD lệch manifest.
- Chưa đo sai số so với hình học xuất từ Matrix 9 trên cùng bộ đá, chưa nghiệm thu bằng chuột và ảnh chụp đủ 12 bảng trên desktop. Bước đối chiếu tiếp theo là dựng cùng một bezel trên cùng đá oval trong Matrix và LAMYNUS, đo tiết diện tại girdle, chân, seat và dome khi thay từng tham số của Addendum trang 21–22.
