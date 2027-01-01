# Hai bố cục menu của Lamynus

Trong **Main Menu → ≡**, chọn **Classic** (Cổ điển) hoặc **Lamynus**. Nếu đã ẩn bảng, vào **View → Lamynus Menus**. Lựa chọn được lưu theo hồ sơ. Nút **Reset** trên thanh lệnh vẫn có tác dụng hủy lệnh và đặt lại khung nhìn.

- **Lamynus** mặc định giữ nhóm dọc bên trái lưới 5 × 4, hai hàng lệnh nhanh và F6 phía trên Layers.
- **Classic** đặt Icon History trước Main Menu trong bố cục ban đầu. Mười hai nhóm nằm ngang, lưới 10 × 2 có số trang bên phải. Mười một lệnh nhanh và F6 nằm trên một hàng trước Display. Menu đã chuyển sang cột phải hoặc cửa sổ nổi vẫn ở vị trí đã chọn.
- **Màu nền** giúp phân biệt Snaps (xanh lam), Info & Settings (tím), lệnh (xanh ngọc) và lệnh nhanh (hổ phách). Viền xanh sáng vẫn chỉ Snap đang bật.

## Kiểm tra Windows x64 ngày 31/12/2026

Khoảng cách từ đỉnh cửa sổ 1600 × 1000 tới đầu Layers trong ảnh chụp ứng dụng. Mỗi trường hợp có 84 biểu tượng trong giới hạn thanh bên, không có cảnh báo bố cục.

| Độ rộng thanh bên | Lamynus | Classic | Layers lên cao thêm |
| --- | ---: | ---: | ---: |
| 240 px | 482.3 px | 387.6 px | 94.8 px |
| 300 px | 512.3 px | 406.2 px | 106.0 px |
| 460 px | 528.6 px | 450.0 px | 78.6 px |

- 47 bài `chrome_actions` và 21 bài `shell_docking` đạt. Thao tác chuột kiểm tra bốn màu nền riêng, thứ tự 12 nhóm, chuyển trang, đổi bố cục giữa lệnh Line, hoàn tất đường thẳng và Undo. Mở lại cả cấu hình đơn và hồ sơ có tên để kiểm tra lựa chọn. Không thay đổi hình học hoặc bộ xử lý lệnh.
- Chạy `python tools/cargo_logged.py test -j 2 --locked -p lamynus-app --features test-fixtures --test chrome_actions --test shell_docking -- --test-threads=1`. Dùng `--ui-audit` với `LAMYNUS_UI_LAYOUT` riêng và `LAMYNUS_UI_AUDIT_RAIL_WIDTH` cho sáu ảnh.
- Gói thử Windows gồm 825 tệp trong danh mục kiểm tra. Đã thử mở cửa sổ, lưu và mở lại BRep, trao đổi 3DM và nạp hai tiện ích. SHA-256 của tệp ZIP là `58412f9948c54aea1202d9b1c1996a57f8b92b8c2b989955a5619381c24b23df`.
- Phạm vi xác minh là bản phát triển trên Windows. [Preview 14](https://github.com/MYuitsu/Lamynus/releases/tag/preview-v0.3.6-202610211407-cross-platform.14) có trước thay đổi này. Chưa chạy giao diện mới trên Linux hoặc macOS.
