# Hiển thị mặt NURBS theo độ cong · 31/12/2026

## Phạm vi LAMYNUS-L3-01-06-003

Mặt Revolve tròn bậc 2 × 1 có 9 × 7 điểm điều khiển. Ngưỡng cũ chỉ tăng số mẫu cho mặt kín có từ 32 điểm điều khiển trên một trục. Vì thế đai tròn chỉ hiện 11 cạnh.

Trong `lamynus-scene`, lưới hiển thị của Surface chưa trim bắt đầu từ các khoảng nút U và V. Mỗi lần chia đôi khoảng có sai lệch lớn nhất giữa điểm trên mặt và dây cung. Các đường khảo sát gồm hai biên, các vị trí đều và một số đường qua nút. Mặt bậc ba trở lên có thêm hai điểm kiểm tra ở ¼ và ¾ khoảng để nhận ra đoạn uốn chữ S. Lưới tam giác, cạnh và isocurve dùng chung tham số. Dự toán bộ nhớ và đường cập nhật từng đối tượng dùng cùng thuật toán.

Mục tiêu hiển thị 0,002 mm, giới hạn 256 đoạn mỗi trục. Nếu có quá nhiều khoảng nút thì chia đều đến giới hạn. Đây là sai lệch lấy mẫu theo các đường khảo sát trong tọa độ cục bộ, không bảo đảm chặn sai số toàn mặt, nhất là với biến dạng cục bộ, tỷ lệ lớn hoặc khi đã đạt giới hạn. Không thay đổi nguồn CAD, dung sai dựng, Snap, trim, BRep hoặc định dạng lưu.

## Đo trên Windows x64

Lượt chạy song song cuối với hai luồng kiểm thử đạt 257 ca, bỏ qua hai benchmark. Ca tranh chấp bộ nhớ dùng 200 điểm, không có Surface. Xem `cargo-20261231-222658-857583-19476.log`.

- Bản phát triển từ `df25f67a5` có thay đổi cục bộ. Biên dịch hai worker bằng `python tools/cargo_logged.py build -j 2 --locked -p lamynus-kernel --features isolated-brep-worker --bin lamynus-brep-restore-worker --bin lamynus-native-brep-worker`. Đặt hai biến SHA-256 theo `tools/build_lamynus_with_brep_worker.ps1` rồi chạy `python tools/cargo_logged.py build -j 2 --locked -p lamynus-app --bin lamynus`. Bản build thiếu hai giá trị này không mở được mẫu có BRep. Nhật ký thành công `cargo-20261231-222153-789403-23088.log` và `cargo-20261231-222156-657999-44560.log`.
- Bản thử dùng OCCT, tệp và hồ sơ riêng. So sánh dữ liệu MCP sau mở với bản lưu của 602 đối tượng. ID, placement, lớp, hình học được báo và extension đều khớp. SHA-256 tệp gốc không đổi. Xem Wireframe, Shaded, Perspective và Through Finger. Chọn cùng lúc Ring Rail và mặt đai trong High detail. Tệp có 7 BRep chặn chuyển sang Light do thiếu chứng thực topology. Kiểm riêng Light trên bản thử bỏ 7 BRep, giữ 9 Surface, 53 Curve và 533 Mesh. Hồ sơ thử còn cảnh báo thiếu add-on cũ om9_matrix. Không đưa mẫu riêng hoặc ảnh vào kho nguồn.
- Dùng lưới từ Scene::capture với dữ liệu NURBS lấy qua MCP. Đếm các đoạn theo góc, bỏ cạnh trùng ở seam. Tính độ võng bằng bán kính trừ khoảng cách từ trung điểm mỗi dây đến trục Y. Lòng R9 từ 11 đoạn, 0,398231889 mm xuống 256 đoạn, 0,000753888 mm. Biên R10,62 có 256 đoạn, 0,000889587 mm. Mặt đai có 3.072 tam giác. Chi tiết trong nhật ký cục bộ `halo-surface-measure-2221.log`.
- Kiểm thử hồi quy trước sửa thất bại ở đoạn đầu R9 với sai lệch 0,351020195 mm. Sau sửa, kiểm hai hướng U/V, hai bán kính, cạnh, mặt, dây, uốn chữ S, góc tiết diện hẹp, cập nhật và dự toán. `python tools/cargo_logged.py test -j 2 --locked -p lamynus-scene -- --test-threads=1` đạt 257 ca, 2 ca bỏ qua theo cấu hình. Nhật ký `cargo-20261231-222635-352849-17428.log`. Một lượt song song có hai yêu cầu cùng nhận vùng nhớ thu hồi trong `managed_picking_cache` thay vì chỉ một. Tách việc điều tra tình huống tranh chấp này khỏi phạm vi chia lưới.
