# Workspace Sculpt trên Windows

Ngày 3/12 đã thay mẫu thử gợn bán kính 8,84–9,16 mm bằng cầu bán kính 9 mm và quay lại tám cọ với Mirror. [Mẫu và clip mới](2026-12-03-sculpt-mirror.md)

Nút thứ năm trong **Art** (`EmbossSculpt`) và lệnh `Sculpt` mở cùng workspace. Chọn cọ rồi kéo chuột trái trên mesh. Muốn sửa một khối CAD, bấm vào mặt rồi chọn **Create mesh copy**. LAMYNUS giữ bản CAD gốc trong tài liệu và ẩn nó. Undo hoàn tác riêng từng nét và bước tạo bản sao. Esc khi đang kéo hủy nét. Esc khi nghỉ hoặc **Exit Sculpt** trả lại bố cục và camera trước đó.

## Kết quả sau khi nối tám cọ với mesh

[Clip Windows 44 giây, tám chương](../../build/standalone-validation/ui-artifacts/sculpt-deform-20261202/LAMYNUS-Sculpt-8-co.mp4) có thao tác chuột trong LAMYNUS và ảnh trước/sau cùng góc nhìn cho từng nét. Tám nét liên tiếp dùng lại mesh 4.514 đỉnh, 4.608 mặt của lần quay đầu. Số đỉnh và mặt giữ nguyên. Mỗi hàng đối chiếu tọa độ với trạng thái ngay trước nét. [Số liệu từ document](../../build/standalone-validation/ui-artifacts/sculpt-deform-20261202/states.jsonl) · [Tệp sau nét cuối](../../build/standalone-validation/ui-artifacts/sculpt-deform-20261202/sculpt-result.lamx)

| Cọ | Đỉnh dịch chuyển | Dịch chuyển lớn nhất (mm) | Số bước Undo |
| --- | ---: | ---: | ---: |
| Brush | 120 | 0,952 | 1 |
| Crease | 106 | 0,771 | 2 |
| Flatten | 120 | 0,186 | 3 |
| Inflate | 111 | 1,226 | 4 |
| Pinch | 86 | 0,449 | 5 |
| Smooth | 105 | 0,427 | 6 |
| Twist | 93 | 0,788 | 7 |
| Drag | 23 | 5,171 | 8 |

Bài tương tác thử từng cọ độc lập trên hai lớp mesh lượn sóng cách nhau 0,55 mm. Mỗi cọ dịch chuyển một vùng ở lớp trước, để nguyên tọa độ lớp sau và khôi phục chính xác qua Undo, Redo và lưu mở. Một bài riêng dựng cầu bằng lệnh Sphere, tạo bản mesh qua khay Tool, sửa mặt rồi Undo đến khi cầu CAD gốc hiện lại.

`cargo test -p lamynus-app --test sculpt_workspace --test viewport_layout -j 2` đạt 8/8 ở bản cuối, gồm đường CMD cho từng tên cọ. LAMYNUS Windows đã mở lại tệp kết quả qua `--ui` và hiển thị đủ bốn viewport. SHA-256 của `lamynus.exe` là `722EEBDF015A2AE8582BB5EA4B6B379CFA1390042E721266E1CB7EBD9EC882F4`. [Receipt mở lại](../../build/standalone-validation/ui-artifacts/sculpt-deform-20261202/reopened/ui-receipt.json)

## Lần quay đầu và lỗi đã tái hiện

- [Clip thử đủ tám cọ, 38,8 giây](../../build/standalone-validation/ui-artifacts/sculpt-clip-20261202-0957836/LAMYNUS-Sculpt.mp4). Phiên quay phát lại sự kiện chuột qua cửa sổ LAMYNUS trên một mesh có 4.514 đỉnh và 4.608 mặt. Đã chọn rồi kéo lần lượt Brush, Crease, Flatten, Inflate, Pinch, Smooth, Twist và Drag. Sau từng nét, tên cọ khớp với lựa chọn, hàm băm dữ liệu mesh giữ nguyên và số bước Undo vẫn bằng 0. Clip còn ghi các điều khiển cọ, thao tác camera và khôi phục bốn view. [Trạng thái sau từng nét](../../build/standalone-validation/ui-artifacts/sculpt-clip-20261202-0957836/states.jsonl)

- `cargo test -p lamynus-app --test sculpt_workspace --test viewport_layout -j 2` đạt 5/5. Bài tích hợp nhấn Art rồi nhấn biểu tượng, kiểm vị trí các bảng quanh viewport, chọn Smooth, kéo chuột phải và đối chiếu camera trước/sau khi thoát. Bài thứ hai nhập lệnh qua trình soạn CMD và nhấn Esc để trở về một Side View đã phóng lớn.
- Trên Windows, đặt `LAMYNUS_UI_AUDIT_SCULPT=1` và chạy `lamynus.exe --ui-audit <thư-mục-run>`. LAMYNUS nhận chuỗi CMD dựng sphere bán kính 6 rồi mở Sculpt. Renderer Vulkan trên GeForce RTX 3060 xuất ảnh 1600 × 1000. Receipt ghi một đối tượng, một view GPU Perspective và sidebar Matrix ẩn. Build SHA-256 `0DCB0868783B187D6D302D45EEFD927BB0EFAB9DB36CA7BA68341F8AD68871AC`. [Ảnh GPU](../../build/standalone-validation/ui-artifacts/sculpt-gpu-20261202-200652/workspace.png) · [Receipt](../../build/standalone-validation/ui-artifacts/sculpt-gpu-20261202-200652/ui-receipt.json)
- Bộ `lamynus-app --lib` còn lỗi biên dịch ở các fixture BRep cũ. Hai bộ tích hợp trên chạy với cấu hình mặc định có OCCT. Bài thử tiếp theo cho phần hình học là đắp một nét trên vai nhẫn mỏng, kiểm tọa độ mặt trong, Undo và lưu mở. [Kế hoạch](../../implementation/design/M01/SCULPT-READINESS.md)
