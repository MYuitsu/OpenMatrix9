# Polyline từ biểu tượng Curve và phím Enter

Ngày 29/12/2026, LAMYNUS-L3-03-16-001, Windows x64. Mốc nguồn `5205a43d4`. Người dùng nhấp biểu tượng Polyline trong Curve, chọn ít nhất hai điểm rồi nhấn Enter nhưng lệnh vẫn chờ điểm.

Bản sửa tiếp theo đã [mở rộng xử lý Enter cho các nhóm lệnh](2026-12-29-default-enter.md). Phần dưới ghi lại bản sửa riêng ban đầu.

## Đường nhập

Kiểm thử thực hiện qua thanh công cụ và vùng Looking Down, có gọi `eframe::App::raw_input_hook`. Trước sửa, cặp nhấn và nhả Enter thông thường đã hoạt động. Tái hiện được triệu chứng với ba chuỗi sự kiện mô phỏng trên cả lệnh tích hợp và DLL Matrix trong `cargo-20261229-135136-121626-20056.log`. Chuỗi thứ nhất chỉ còn sự kiện nhả Enter vật lý. Hai chuỗi kia có ký tự CR hoặc LF kèm lần nhấn khiến CMD nhận tiêu điểm trước khi vùng vẽ xử lý Enter.

LAMYNUS lọc ký tự xuống dòng đi kèm phím và theo dõi cặp nhấn, nhả. Chỉ dùng lần nhả đơn lẻ để xác nhận khi Polyline đã đủ đỉnh, vùng vẽ giữ quyền nhập và dòng nhập trống. Giữ điều kiện chặn của IME, đổi tiêu điểm, hộp thoại và bước lấy điểm lồng nhau. Lệnh tiếp tục dùng đường xác nhận chung, giữ nguyên cách dựng hình, bắt điểm, hiện bản xem trước và giao dịch Undo.

## Bằng chứng

- `crates/lamynus-app/tests/addon_session.rs` kiểm năm chuỗi trên lệnh tích hợp, Matrix liên kết trong bài thử và DLL Matrix. Kiểm Enter chuẩn, nhả đơn lẻ, CR, LF và Enter sau khi nhập tọa độ. Kiểm thêm sự kiện đổi tiêu điểm, IME, một đoạn có hai đầu khác nhau, kết thúc phiên, đúng một giao dịch và Undo. Bài kiểm bắt điểm End qua DLL đối chiếu bản xem trước với tọa độ nguồn và kết quả.
- Nhật ký `build/logs/cargo-20261229-135632-322573-37852.log` có 3 ca đạt. `build/logs/cargo-20261229-135722-974028-35488.log` có 39 ca đạt, gồm nhập lệnh, điều hướng và các nhóm Polyline. Đặt `RUST_MIN_STACK=33554432`, `LAMYNUS_TEST_MATRIX_DLL` trỏ đến `target/release/addons/lamynus_matrix/lamynus_matrix.dll` trong checkout và thêm `target/debug` vào PATH trước khi chạy.

```powershell
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-app --test addon_session -- --include-ignored polyline_enter_after_viewport_clicks native_addon_polyline_commits_viewport_end_snap_preview --test-threads=1
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-app --test polyline --test polyline_command --test polyline_mode_regression --test polyline_options_interface --test polyline_shortcuts --test command_transcript --test navigation_drag --no-fail-fast -- --test-threads=1
```

- Bản debug riêng ở `build/standalone-validation/polyline-enter-20261229`, dùng DLL của gói release. Đã kiểm qua MCP với Polyline, (0,0), (10,0), (10,10) và xác nhận trống. Số đối tượng sau khi tạo, Undo, Redo và lưu là 1, 0, 1 và 1. MCP kiểm tra lệnh và lưu tệp. Các sự kiện phím được kiểm riêng trong egui.
- SHA-256 của lamynus.exe là `5d5f2aca46012b4db57f7760b51daa88639c30069959295c4c39a3938fefeab9`. SHA-256 của lamynus_matrix.dll là `c84ff7a14602080789e779cf777ebc2ee765772fa41a54a1dd17cda832aef7f7`.

Chưa thu được sự kiện từ bàn phím thực tế của người dùng. Cần thử lại trong cửa sổ Windows bằng thiết bị và bộ gõ đang dùng. Chưa thay thế bản release hoặc các phiên đang chạy.
