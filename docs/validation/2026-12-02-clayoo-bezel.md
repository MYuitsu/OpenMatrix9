# Clayoo Bezel trong Matrix 9

Trong hệ trục tiết diện của vành, lấy hướng ra ngoài là trục ngang dương và hướng lên mặt bàn đá là trục đứng dương. Gốc nằm trên đường bao đá. Với chiều dài bệ đỡ `L` và góc `A`, điểm cuối bệ có tọa độ `(-L cos A, -L sin A)`. Đỉnh bo nằm ở nửa bề dày thành trên, cao hơn hai vai của mép đúng bằng Dome Height. Placement tịnh tiến cả tiết diện. Các tọa độ này mô tả điểm điều khiển của Clayoo. Mặt sau khi chia nhỏ còn phụ thuộc lưới điều khiển và quy tắc làm mượt.

| Nguồn tại máy đối chiếu | Kết luận |
|---|---|
| Matrix90 VB6, `modTopMenu`, VA `01A48AB0` và `01A48ADC` | Biểu tượng gọi `_ClayBezel`. |
| Matrix 9 Addendum, trang PDF 21–22 | Nhập giá trị trong Builder, kéo đĩa màu be cho cả Seat Length và Seat Angle, kéo mũi tên đứng màu đỏ cho Dome Height. |
| Clayoo 2.0, `Clay4Rhino.dll`, `ClayBezelViewModel` | Setter Dome Height tại RVA `470F0`, Seat Length tại `47258`, Seat Angle tại `472A4`. Góc người dùng nhập theo độ, solver nhận radian. Cùng một đĩa trả về khoảng dịch và góc, mũi tên trả về khoảng dịch theo trục. |
| `ClayKernel.dll`, entry RVA `2710`, mặt phẳng tay nắm `2A5C`, điểm điều khiển `2CE0` | Đường bao quyết định frame cục bộ. Xác định được công thức chân bệ và đỉnh bo. Hướng đo góc của Bezel T-Splines khác ClayBezel. |
| Khởi tạo model và đổi cỡ trong `ClayBezelViewModel` | Giá trị tham chiếu ứng với đường chéo bounding box 3 mm là Seat Length 0,4 mm, Seat Angle 45°, Dome Height 0,25 mm. Chiều dài thay đổi theo tỉ lệ đường chéo, góc giữ nguyên. |

Bản đối chiếu có SHA-256 `2699D8A9074EEB9E36E651EFF42BEF025A0E1AD674FA2936866EAC79E360BFC0` cho Clay4Rhino và `3A708710331B2E8B6464B9ED1A1763F6016C0D2D89B2A64257FC4CEDA1600793` cho ClayKernel. Đã đọc các phương thức liên quan bằng metadata và decompiler trên bản cài tại máy.

## Hành vi trong LAMYNUS

- Builder và CMD dùng chung `SeatLength`, `SeatAngle`, `DomeHeight`. Với đá được chọn đầu tiên, LAMYNUS lấy đường chéo hộp bao đường girdle đã lấy mẫu trong hệ thế giới. Giá trị hiển thị và nhập là mm và độ. Khi xác nhận, style trên đá lưu số đo của phiên. Giá trị cho lần mở tiếp theo được quy về kích thước tham chiếu để tránh nhân tỉ lệ hai lần.
- Đĩa ở đầu bệ chỉnh đồng thời chiều dài và góc theo hướng kéo. Mũi tên ở đỉnh bo chỉnh riêng độ cao. Nhấp đúp mở các trường số tương ứng. Tiết diện gập qua thành hoặc bệ làm sập đường bao bị từ chối. Preview và commit dùng cùng một hàm dựng.
- LAMYNUS dựng mesh, nội suy mép bo thành tám đoạn trên mỗi tiết diện. Kết quả hiện tại chưa chứng minh tương đương mặt SubD chỉnh tiếp của Clayoo, đặc biệt ở góc nhọn. Các tham số chiều cao và góc của toàn vành giữ cách diễn giải hiện có của LAMYNUS.

## Mốc kiểm chứng

- Đá tròn đường kính 5 mm, Seat Length 0,6 mm. Ở 0° điểm cuối đi vào 0,6 mm. Ở 30° điểm cuối đi vào khoảng 0,519615 mm và hạ 0,3 mm. Ở 90° điểm cuối hạ 0,6 mm. Đo riêng đỉnh bo, hai vai, chiều dài bằng 0, Dome Height bằng 0, tính kín và hình preview so với commit.
- Đá oval native 6 × 3 mm xoay 90° và tịnh tiến. Fixture kiểm giá trị mở Builder, nhập ba tham số bằng CMD, biên độ và hướng mesh, style đá, Undo và hai đường gọi qua biểu tượng/CMD. Gói native được cài trong hồ sơ kiểm thử tạm.
- Ca egui kéo đĩa từ bệ dài 0,8 mm ở 0° đến bệ dài 1 mm ở khoảng 53,13°. Kéo mũi tên nâng dome từ 0,25 lên 0,75 mm vẫn giữ cả hai số đo của bệ. Nhấp đúp mũi tên, gõ 0,58 rồi nhấn Enter cập nhật dome và giữ Builder mở. Cancel sau đó giữ nguyên đá ban đầu. Chưa nghiệm thu bằng chuột trên desktop Matrix và LAMYNUS. Lần thử gọi ClayKernel ngoài tiến trình Rhino kết thúc với stack overflow trước khi lấy được điểm. Hiện chưa có số đo trên bề mặt xuất thực từ bản gốc.
- Bước đối chiếu tiếp theo là xuất cùng một vành từ Rhino 5 có Clayoo, với đá oval và bộ tham số trong fixture. Cắt qua hai trục chính, đo vị trí chân bệ, tiếp tuyến và đỉnh bo sau làm mượt rồi so với LAMYNUS.

Trên Windows, 23 ca thư viện Settings/Setting Tools, 3 ca tích hợp Settings và 53 ca hồi quy Settings, Head, Ring Cutters và danh mục đã đạt. Bộ `lamynus-app --lib` rộng hơn chưa biên dịch được do các fixture BRep hiện dùng lẫn `Brep` và `CanonicalBrep`. Ca giao diện Clayoo chạy qua `MatrixApp::show` trong bộ tích hợp. Kiểm tra nguồn công khai đạt.
