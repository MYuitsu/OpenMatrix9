# Enter trong vùng vẽ và dòng lệnh LAMYNUS

Ngày 29/12/2026, Windows x64, LAMYNUS-L3-03-10-006. Mở rộng [ca Polyline](2026-12-29-polyline-enter.md) trên nền 5205a43d4.

## Lỗi và thay đổi

- Trước sửa, có thể bỏ lỡ Enter khi CMD nhận lại tiêu điểm sau lượt xử lý phím của ô nhập. Khi ký tự cuối và Enter cùng đến, CMD có thể gửi nội dung cũ. Vùng vẽ chỉ xử lý một số loại yêu cầu của tiện ích và chỉ cho lặp một phần các lệnh hợp lệ.
- Kiểm thử tái hiện trên Line và Point trong `cargo-20261229-141440-312283-39760.log`. Bài nhập nhanh và chuyển tiêu điểm còn lỗi trong `cargo-20261229-142059-000141-3968.log`. Đây là sự kiện mô phỏng, chưa có bản ghi từ bàn phím của người dùng.
- `ui.rs` theo dõi nhấn và nhả Enter, lọc ký tự CR/LF đi kèm và lần tự lặp do giữ phím vật lý. Khi chỉ nhận nhả Enter vật lý, LAMYNUS có thể chuyển thành xác nhận cho lệnh đang chạy hoặc bản nháp đang có nội dung. Có chặn khi IME hoạt động, đổi tiêu điểm trong khung hình, hộp thoại, ô nhập khác và các bước lấy điểm phụ. Nhả phím đơn lẻ không lặp lệnh khi rảnh.
- `ui/command.rs` cho ô nhập nhận ký tự cuối trước khi gửi. Vùng vẽ kiểm tra Enter chưa xử lý kể cả lúc CMD vừa nhận tiêu điểm. Chủ lệnh vẫn kiểm tra dữ liệu, chuyển bước, kết thúc hoặc báo thiếu dữ liệu. Chỉ lặp khi bộ điều khiển cho phép. Không thay đổi xử lý hình học, bắt điểm, dung sai hay dữ liệu lưu.

## Kiểm thử

Bài `default_enter_matches_direct_submit_for_matrix_sessions` duyệt danh sách `lamynus_matrix::SESSION` trên bộ nạp Matrix trong tiến trình. So sánh một cặp nhấn và nhả kèm CR/LF qua egui với gửi chuỗi trống trực tiếp ở bước đầu. Kiểm tra phản hồi phiên gồm lời nhắc, trạng thái và lỗi, hoặc lời nhắc tích hợp, cùng trạng thái đang chạy và số đối tượng. Bảng Ring Resizer ẩn một số tùy chọn khi vẽ nên dùng lời nhắc do lệnh trả về. Hai mục không có bước nhập CMD là gvSmartFlowBreak chạy ngay và BuilderMetalWeights mở bảng báo cáo.

| Nhóm | Lệnh có bước nhập |
|---|---:|
| Top11 | 7 |
| Curve | 59 |
| Transform | 43 |
| Solid | 30 |
| Surface | 40 |
| SubD | 69 |
| Builder | 16 |
| Tools | 30 |
| Gems | 33 |
| Settings | 11 |
| Cutters | 11 |
| Tổng | 349 |

Kiểm thử riêng bao gồm mở Polyline từ biểu tượng Curve qua lệnh tích hợp, Matrix trong tiến trình và DLL, chọn hai điểm trên Looking Down, kiểm tra kết quả, Undo, bắt điểm End, chuột phải và kéo chuột. Các ca khác gồm Line, Point, nhập nhanh, giữ phím, IME, dán văn bản, hộp thoại tệp, Builder, Cylinder, Join History, End Cap và Sweep2.

Windows dùng `RUST_MIN_STACK=33554432`, thêm `target/debug` vào PATH, đặt `LAMYNUS_TEST_MATRIX_DLL` tới `target/release/addons/lamynus_matrix/lamynus_matrix.dll`.

```powershell
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-app --test command_shortcuts --test command_transcript --test polyline --test polyline_command --test polyline_options_interface --test polyline_mode_regression --test polyline_shortcuts --test navigation_drag --test file_widgets --test command_options_and_repeat --test builder_panel --no-fail-fast -- --test-threads=1
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-app --test addon_session -- --include-ignored polyline_enter_after_viewport_clicks native_addon_polyline_commits_viewport_end_snap_preview default_enter curve_all_matrix_entries surface_all_matrix_entries tools_input_cylinder_shift tools_input_end_cap tools_input_join_history sweep2_through_the_window jewelry_flow_through_the_controller --test-threads=1 --nocapture
```

Đạt 84 bài trong `cargo-20261229-142917-277127-28444.log` và 11 bài trong `cargo-20261229-143113-229364-14544.log`.

## Bản chạy thử và giới hạn

Bản debug riêng tại `build/standalone-validation/default-enter-20261229/LAMYNUS.cmd` dùng cấu hình riêng và DLL Matrix release. Đã kiểm tra bằng MCP với Polyline qua ba điểm, gửi dòng trống, Undo, Redo và lưu. Số đối tượng lần lượt là 1, 0, 1 và 1. MCP kiểm tra lệnh và tệp, còn egui kiểm tra phím.

- SHA-256 lamynus.exe `74a8965517208b9d6317e06993392144ef7b5131764711944aac281cb35f7634`
- SHA-256 lamynus_matrix.dll `c84ff7a14602080789e779cf777ebc2ee765772fa41a54a1dd17cda832aef7f7`

Chưa thay thế bản release. Chưa kiểm tra toàn bộ bước, nguồn hình học, liên kết chọn nguồn, GPU, xem trước và Undo của từng lệnh. Chưa xác minh với bàn phím và bộ gõ thực tế trên máy người dùng.
