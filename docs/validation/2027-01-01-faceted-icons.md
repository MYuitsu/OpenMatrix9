# Biểu tượng mảng khối của Lamynus

Ngày 01/01/2027, người dùng chọn mẫu B cho toàn bộ biểu tượng lệnh. [Xem 56 biểu tượng tiêu biểu](../images/lamynus-faceted-icons.svg).

## Phạm vi

- 602 tệp trong `Resources/icons` phục vụ 603 mục trong `Resources/menu/icons.ini`. ReleaseFromCage và TransformCageEditingCageEdit dùng chung một tệp. Mục ClayooEditRebuild tiếp tục dùng cùng hình với OthersSurfaceRebuild.
- 16 hình bổ sung có mặt trong cả gói Matrix và các gói Builders, SubD, Gem on Curve. Hai bản của từng hình giống hệt nhau. Tổng cộng có 634 tệp SVG trong mã sản phẩm.
- Hình khối dùng mặt sáng, mặt tối và cạnh nổi. Đường dựng, đường cong, mũi tên, tâm và điểm điều khiển vẫn biểu thị đúng loại hình học. Ký tự hướng nhìn và phép đo dùng nét vector để hoạt động khi bộ hiển thị không có phông hệ thống.
- Giữ nguyên logo, thứ tự, mã lệnh, tooltip, trạng thái bật tắt và xử lý chuột. Không có thay đổi API, native, hình học, Undo hay tùy chọn người dùng.

## Nguồn màu

Sáu mẫu B lấy màu trực tiếp từ các bản ghi dưới đây trong ButtonIcons.bin của Matrix 9 cài cục bộ. Chỉ lưu mã màu và hình vector tự vẽ. Các nhóm còn lại giữ vai trò màu của từng danh mục, dùng các sắc độ cùng họ cho từng mặt. Xem mã màu thực tế, nguồn ý nghĩa từng lệnh và SHA-256 trong [manifest](../../Resources/menu/source-manifest.json).

| Bản ghi | Màu chính và màu nhấn |
| --- | --- |
| CurveFreeFormControlPoints_1 | #FFFF00, #FFFFFF |
| SurfaceLoft_1 | #0C7F0E, #32BE3A, #7FDA83 |
| SolidBoxCornertoCornerHeight_1 | #713496, #A163CC, #CA95F1, #F6C5FF |
| TransformArrayPolar_1 | #BC3100, #FF4E00, #FF9575, #FFF3C8 |
| BuilderSignet_1 | #930000, #FC5B5E, #FFCCCF |
| BuilderGemLoader_1 | #0081C0, #00BDEF, #C9EEFF |

## Kiểm tra Windows x64

Chạy tại thư mục gốc.

```powershell
rtk proxy python tools/export_menu_assets.py --refresh-authored --output-root Resources
rtk proxy python -m unittest discover -s tools/tests -p '*icon*.py'
rtk proxy python -m unittest discover -s tools/tests -p test_export_menu_assets.py
rtk proxy python skills/lamynus-icons/scripts/audit_icons.py --project-root . --group All
rtk proxy python tools/cargo_logged.py build -j 2 --locked -p lamynus-app --bin lamynus
rtk proxy python tools/cargo_logged.py test -j 2 --locked -p lamynus-app --features test-fixtures --lib icons::tests -- --test-threads=1
rtk proxy python tools/public_source_audit.py
```

- 21 kiểm tra Python về biểu tượng và 17 kiểm tra xuất tài nguyên đạt. Có thể sinh lại toàn bộ SVG chính từ các danh mục công khai và hai tệp quản lý liên kết. So sánh từng byte, bảng màu và hash. Rà 441 vị trí trong các nhóm menu, tất cả đều có SVG.
- Sharp 0.35.5 hiển thị đủ 634 SVG ở 24 và 64 px. Ở 24 px, cả 634 ảnh đều khác bản vẽ trước đó. Sáu mẫu đã chọn khớp từng điểm ảnh ở cả hai cỡ. Đã xem bảng tổng hợp trên nền menu và nền xám. Các phép so sánh này không đo tốc độ nhận biết của người dùng.
- Bản debug Windows hiển thị qua Vulkan trên RTX 3060. Chạy `--ui-audit` với hồ sơ riêng, cửa sổ 1600 × 1000 và thanh bên 300 px. Cả 84 biểu tượng nằm trong thanh bên, không có cảnh báo bố cục. Ba kiểm tra Rust đạt, gồm hiển thị SVG nhúng, dùng chung bộ nhớ đệm và thứ tự tra cứu bí danh.
- SHA-256 của lamynus.exe là `245528327d2f0c65a3d7e2110d49a24ad74844fb96a41652875f2cf8399f6317`. Nhật ký cục bộ là `build/logs/cargo-20270101-095348-094621-51432.log` và `build/logs/cargo-20270101-095454-293812-47412.log`. Dung lượng debug sau kiểm tra là 34,997 GiB.
- Chưa kiểm từng nút trên mọi DPI, macOS, Linux hay từng gói tiện ích đã cài. Các tệp SVG và chương trình trong checkout được cập nhật độc lập với bản cài đặt trên máy. Không nâng trạng thái triển khai lệnh CAD.
