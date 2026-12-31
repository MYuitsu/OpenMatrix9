# Mã định danh Lamynus

Ngày 31/12/2026. Bản phát triển dùng tiền tố `LAMYNUS-` cho cả 610 mã lệnh và các mã yêu cầu. Xem [danh mục JSON](../../crates/lamynus-app/assets/features.json) để cập nhật script theo ID. Các tên lệnh như `Dir`, `Circle` và `Mirror` vẫn dùng được.

## Cách gọi

Mở tài liệu bằng `lamynus_new` rồi gọi `lamynus_dispatch` với các đối số sau để xem hướng đường cong.

```json
{"feature":"LAMYNUS-UTIL-001","origin":"menu"}
```

Khi chưa chọn đường cong, ứng dụng chờ chọn đối tượng. Phép kiểm tra [MCP](../../crates/lamynus-app/tests/mcp_stdio.rs) xác nhận lệnh khởi chạy và không tự tạo đối tượng.

## Phạm vi chuyển đổi

- Mã lệnh, khóa tra cứu, tên tệp, tài liệu, skill và đường dẫn kiểm thử dùng chung cách đặt tên. Đã tạo lại 22 gói mẫu add-on và kiểm tra 425 liên kết icon có mã đặc tả.
- Bản phát triển dùng `.lamx` với chữ ký LAMX. Tệp dự án cũ không được chuyển đổi. Đã tách 37 tệp mẫu lịch sử, hai plugin Rhino đã biên dịch và hai ảnh nhận diện cũ khỏi cây công khai. Mã nguồn kiểm thử Rhino vẫn có trong `tests/`.
- Tên trong các bản ghi lịch sử ở nhánh hiện hành đã được chuẩn hóa để tiện tìm kiếm. Khi kiểm tra tên gốc, đường dẫn thực tế hoặc mã băm cũ, xem [cây trước khi đổi định danh](https://github.com/MYuitsu/Lamynus/tree/7d2802815dffe8e42be9ab7dd270d4cd445bea3f). Các con số trong bản ghi cũ vẫn thuộc lần chạy ban đầu.
- Bộ Gold được giữ nguyên. [Thông báo bản quyền](../../THIRD_PARTY_NOTICES.md) ghi rõ nguồn và nhóm đóng góp. Không đưa tệp tham khảo riêng hoặc thiết lập cá nhân vào kho.

## Kiểm tra Windows x64

| Phạm vi | Kết quả |
| --- | --- |
| Cargo | `check --locked --workspace --all-targets -j 2` thành công trên 34 gói |
| Rust | 134 bài ứng dụng và 20 bài tích hợp add-on đạt, 4 bài được đánh dấu bỏ qua |
| Menu và MCP | 14/14 bài đạt. 367 lượt nhận lệnh, 11 lượt báo đúng điều kiện còn thiếu |
| Tài sản và đóng gói | 40/40 bài kiểm tra công cụ đạt. Kiểm tra bộ cài và cập nhật có 82 phép kiểm đạt |
| Gói chạy thử | Đối chiếu 825 tệp. Lưu và mở lại BRep, trao đổi 3DM, bật hai add-on, từ chối sai đuôi và sai chữ ký |
| Giao diện | Mở tên tệp Unicode, kiểm tra sáu cỡ icon Gold và thanh bên rộng 240, 300, 460 px |

SHA-256 của bản chạy thử Windows trên máy là `c281165972ca62ce6c38741f692f03c82b9f51ebdf6e15709371d85518814e98`. Gói này dùng để kiểm thử nội bộ.

Đợt chạy rộng `tools/tests` vẫn báo 5 lỗi do thiếu dữ liệu đo Rhino 5 và báo cáo SDK cũ. Xem [phạm vi của đợt trước](2026-12-31-lamynus-source.md). Linux và macOS được kiểm tra riêng qua [GitHub Actions](https://github.com/MYuitsu/Lamynus/actions).
