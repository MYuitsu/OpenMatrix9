# Tương tác viewport và CMD

**Quyền bàn phím của viewport và CMD (2026-11-18, cập nhật 2026-11-23).** Viewport xử lý phím tắt trước. Khi cửa sổ có focus và không có ô nhập hoặc hộp thoại giữ bàn phím, văn bản từ phím chưa gán đi vào CMD. Ô nhập đang hoạt động giữ phím và dữ liệu ghép chữ IME. Bấm `E` gọi End Snap một lần cho điểm kế tiếp, kể cả khi End thường trực đang tắt. Đổi nhóm icon, chuyển viewport, đóng menu tiêu đề và chọn đối tượng thông thường vẫn giữ phím tắt. Icon hoặc phím tắt khởi động lệnh đưa focus vào CMD theo prompt. Nếu lệnh yêu cầu chọn đối tượng rồi nhập tham số, chuyển focus sang CMD khi chọn xong đối tượng và tới bước nhập. Sau click nhận điểm trong viewport, kể cả điểm trả từ worker, trả bàn phím cho viewport trừ bước đang yêu cầu nhập như Elevator height. Khi lệnh kết thúc hoặc bị hủy, trả bàn phím cho viewport. Người dùng vẫn có thể bấm trực tiếp vào ô CMD để chủ động nhập lệnh hoặc tham số.

## Viewport GPU đã duyệt

Người dùng duyệt ngày 2026-10-19: viewport desktop chỉ dùng GPU, không giữ nhánh render CPU/software dự phòng. Thiếu GPU phù hợp phải báo lỗi renderer. Model, picking và chuẩn bị dữ liệu vẫn do Rust xử lý; các lớp UI/Gumball qua egui không phải một renderer viewport CPU riêng. Bản mặc định phải dùng GPU mà không cần cờ bật; native OCCT là capability độc lập.

Khi sửa backend hoặc startup, xem bằng chứng trong checkout `implementation/evidence/M02/2026-10-19-gpu-only.md`; kiểm cả bốn viewport và trường hợp thiếu adapter, không dùng kết quả của renderer CPU cũ để nghiệm thu.

## Tốc độ điều hướng viewport

Người dùng đồng ý ghi quy tắc ngày 2026-11-01: orbit Perspective mặc định dùng π/600 radian mỗi điểm logic; một nấc bánh xe làm span nhân 0,81, nấc ngược nhân 1/0,81; pan theo span hiển thị tại độ sâu target. Giữ zoom neo con trỏ và input phân đoạn tỉ lệ. Đây là lựa chọn OM9 suy ra từ native Rhino 5, không phải chứng nhận giống Matrix9; chuột thật, DPI và cảm giác desktop còn cần kiểm tra. Xem `docs/validation/2026-11-01-rhino-inspired-navigation.md`.

## Selection BRep đã duyệt

Người dùng duyệt ngày 2026-10-19 cho OM9: pick BRep giữ root, đầy đủ member path, UUID face/edge/vertex và SourceStamp/publication. Không chọn đường chéo tessellation như cạnh BRep. Publication mới làm pick cũ mất hiệu lực; Undo không làm pick cũ hợp lệ trở lại. Đây là quy tắc OM9 đã duyệt, không tự coi là hành vi Matrix gốc được chứng minh.

Khi triển khai hoặc kiểm tra selection BRep, đối chiếu bằng chứng trong checkout: `implementation/evidence/M02/2026-10-19-brep-selection.md` và các test/runtime được dẫn tại đó. Bằng chứng tự động không thay chữ ký reviewer UI.
