# BRep sau khi mở tệp và thứ tự vẽ Ring Rail

## LAMYNUS-L3-01-06-003 · 31/12/2026

Tệp dự án giữ gói nguồn BRep đã kiểm tra. Lệnh đổi mức chi tiết trước đây chỉ tìm chứng thực topology của phiên dựng hình. Khi thiếu chứng thực, Lamynus nay đối chiếu mã liên kết của từng nguồn với gói trong bộ nhớ đệm, yêu cầu tiến trình phục hồi riêng dựng lại ở dung sai mới rồi so sánh nguồn và topology. Không tạo chứng thực chỉnh sửa từ tệp. BRep vừa dựng tiếp tục dùng đường xử lý của phiên làm việc.

Chỉ đổi cảnh sau khi toàn bộ lưới và bộ đệm được chuẩn bị thành công. Hủy, lỗi hoặc thay cảnh trong lúc chờ giữ nguyên mức chi tiết. Phạm vi là Geometry::Brep ở cấp gốc. Chưa mở rộng sang NativeBrep hoặc đối tượng lồng trong block.

## Kết quả Windows x64

Thử trên bản sao riêng có 533 Mesh, 53 Curve, 9 Surface và 7 BRep. Không đưa tệp hay ảnh mẫu vào kho. Lệnh kiểm thử dùng hai worker đã build và giá trị SHA-256 tương ứng khi biên dịch ứng dụng.

| Chế độ | Sai lệch dài (mm) | Góc (rad) | Tổng tam giác của 7 BRep |
| --- | ---: | ---: | ---: |
| Light | 0,03 | 0,35 | 31.866 |
| High detail | 0,01 | 0,30 | 37.826 |

Hai ca trong `archived_detail.rs` đạt, xem `cargo-20261231-223810-687965-28652.log`. Kiểm tra profile của từng BRep, tam giác picking, tài liệu trước và sau, cảnh cũ trong lúc đợi, hủy yêu cầu và trường hợp vật thể mới cùng vật thể mở lại. Ca mẫu riêng cần biến `LAMYNUS_DETAIL_SAMPLE` và `--include-ignored`. Trên giao diện, mở bản sao, chọn Shaded và chuyển High detail → Light → High detail. Cả hai lần đều báo “Viewport detail updated”.

## Ring Rail

Trong Options → View, Always on top là mặc định, kể cả khi chưa tạo Mesh. Normal depth trở lại thứ tự vẽ thông thường. Tùy chọn lưu trong hồ sơ giao diện. Vẽ theo curve đã công bố và camera đang hiển thị. Giữ trạng thái ẩn của lớp, không sửa tài liệu hay thay quy tắc picking. Mẫu có nhiều rail và rail hiện hành nằm trên lớp dựng đang ẩn, nên cần kiểm tra cả các đầu ra RingRail đang hiển thị trong History.

Kiểm thử curve chưa có Mesh, cấu hình cũ và lưu lựa chọn đạt trong cargo-20261231-224416-751677-18676.log. Trên giao diện, vòng Ø18 hiện màu cam ở bốn góc nhìn trong cả hai chế độ. Chọn Normal depth rồi OK bỏ lớp vẽ ưu tiên. MCP vẫn báo 602 đối tượng, revision 90, dữ liệu đối tượng và SHA-256 tệp gốc không đổi.

## Mở trực tiếp dự án

Sau kiểm tra đầu, đường khởi động trực tiếp bằng tệp chỉ nạp bố cục. Nay cửa sổ mới và cửa sổ mở từ tệp cùng nạp options.json. Bản build cargo-20261231-224741-496142-50428.log đã lưu Normal depth vào hồ sơ thử riêng. Đóng cửa sổ và khởi động lại từ chính tệp 602 đối tượng, bật Shaded, xác nhận đường rail trở lại thứ tự bình thường. Hồ sơ thật và tệp gốc không thay đổi.
