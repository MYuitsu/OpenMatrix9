# Face Set Paint trong LAMYNUS

## Tô nhóm mặt

Mở **Art → Sculpt** và chọn **Paint face sets** ở bảng bên phải. Trong Library, có thể tìm `nhom mat` hoặc `Draw Face Sets`. CMD nhận `SculptFaceSetPaint` và `SculptDrawFaceSets`. Nếu bắt đầu từ CAD, dùng **Create mesh copy** trước khi tô.

| Thao tác | Kết quả |
| --- | --- |
| New | Mỗi nét có thay đổi tạo một mã mới. Tất cả lưới nhận nét trong nhóm dùng cùng mã mới. |
| Extend | Bắt đầu trên vùng đã tô và kéo ra ngoài để mở rộng mã đó. Chế độ này dùng cọ tự do. |
| Smooth edge | Nếu trên một nửa số mặt kề chung cạnh có cùng mã và có ít nhất hai phiếu, dùng mã ấy. Hòa phiếu thì giữ nguyên. |
| Erase | Bỏ nhãn, giữ mặt. |
| Back to brush | Quay lại cọ tạo hình gần nhất từ thanh trên cùng. |
| Show face sets | Ẩn hay hiện lớp màu. Tô lại sẽ bật lớp màu. |
| Mask borders | **Thay Mask hiện tại** bằng các đỉnh trên cạnh chung của hai mặt khác mã, kể cả ranh giới với mặt chưa tô. Cạnh ngoài của tấm lưới không tự tạo Mask. |
| Clear sets | Bỏ mọi nhãn trên lưới đích. Giữ lại Mask đang có. |

Cọ Freehand chọn mặt dưới con trỏ, sau đó đi qua các cạnh kề tới những mặt có tâm trong bán kính và nhìn thấy theo hướng lấy mẫu. Box, Lasso, Line và Polyline yêu cầu tất cả đỉnh của mặt nằm trong vùng chọn. **Through mesh** cho phép chọn xuyên khi dùng vùng. Với Polyline, nhấp các góc, dùng Backspace để bỏ góc vừa thêm và Enter để khép vùng. Esc hủy nét.

Nếu một đỉnh đã được che kín, mặt chứa nó được bảo vệ. Với Mask một phần, Strength cần lớn hơn mức bảo vệ ở mọi đỉnh của mặt. Khi không có Mask, ngay cả cường độ thấp cũng gán nguyên mã. Mỗi nét hay thao tác thay đổi dữ liệu của cả nhóm tạo một bước Undo. Việc ẩn lớp màu không thêm lịch sử.

## Cách lưu và hiển thị

- [Dữ liệu](../../crates/lamynus-core/src/sculpt_face_sets.rs) dùng phần mở rộng `lamynus.sculpt.face_sets` phiên bản 1. Mỗi đa giác nguồn có một mã u32. Mã 0 là chưa gán. Kiểm tra thứ tự chỉ số đỉnh và các mặt khi đọc. Lưới chỉ đổi tọa độ vẫn giữ nhãn.
- [Cọ](../../crates/lamynus-scene/src/sculpt/face_sets.rs) nhận mặt gốc từ chỉ số tam giác trúng tia. Danh sách láng giềng dùng cạnh đa giác gốc. Khi làm mượt, lấy phiếu trước khi cập nhật các nhãn của cùng một lần chấm.
- [Phiên làm việc](../../crates/lamynus-app/src/session/sculpt/face_sets.rs) chuẩn bị giao dịch cho từng lưới tương thích rồi công bố cùng lúc. Nét chỉ đổi nhãn không sửa hình học, màu đỉnh, UV hoặc số mặt.
- [Viewport](../../crates/lamynus-app/src/gpu_viewport.rs) tách các góc tam giác trong bộ đệm hiển thị. [Shader](../../crates/lamynus-render/src/scene.rs) áp màu nhóm trước lớp tối của Mask. Dùng 24 màu luân phiên nên hai mã khác nhau có thể cùng màu. Mã lưu trong tệp độc lập với bảng màu.

## Giới hạn

Áp dụng cho cấp cao nhất của lưới tam giác hoặc tứ giác có cấu trúc cố định. Cần xóa nhóm và Mask trước khi đổi cấp hoặc cấu trúc lưới. Chưa chuyển nhãn qua Dyntopo, NURBS hay định dạng trao đổi. Chưa có lệnh ẩn hoặc cô lập nhóm, tự phân nhóm theo UV hoặc góc và chưa đo độ trễ trên lưới lớn. Tô nhóm không thay thế công cụ tô màu vật liệu.

## Kiểm chứng ngày 26-12-2026

Bản thử cuối đạt 37/37 ca trong 7 bộ. Các ca dùng dữ liệu tổng hợp. Không nạp tệp riêng của người dùng.

| Bộ kiểm thử | Số ca đạt | Nội dung đã kiểm tra |
| --- | ---: | --- |
| [sculpt_workspace](../../crates/lamynus-app/tests/sculpt_workspace.rs) | 20 | CMD và nút trong bảng, Esc, New, Extend, Box, lớp màu, Sync trên hai lưới và một đối tượng không tương thích, Undo, Redo, Mask borders, cọ tạo hình sau khi tô, lưu mở .lamx |
| [sculpt_group](../../crates/lamynus-scene/tests/sculpt_group.rs) | 5 | Tứ giác, hai tam giác hiển thị chung mã, Mirror, bảo vệ góc, xóa nhãn, mở rộng từ mặt trống, hòa phiếu khi làm mượt và các kiểm tra nhóm trước đây |
| [sculpt_mask](../../crates/lamynus-core/tests/sculpt_mask.rs) | 4 | Nhãn sai phiên bản, sai ký tự, đổi thứ tự mặt, giữ nhãn khi di chuyển đỉnh, phân biệt biên nhóm với cạnh hở |
| [smooth_normals_gpu](../../crates/lamynus-render/tests/smooth_normals_gpu.rs) | 1 | Đọc điểm ảnh lớp màu, Mask kín, độ trong suốt và độ mượt |
| [sculpt_patch_gpu](../../crates/lamynus-render/tests/sculpt_patch_gpu.rs) | 1 | Chỉ cập nhật vùng bộ đệm cần đổi |
| [viewport_layout](../../crates/lamynus-app/tests/viewport_layout.rs) | 3 | Hồi quy bố cục viewport |
| [sculpt_grid](../../crates/lamynus-core/tests/sculpt_grid.rs) | 3 | Hồi quy chuyển lưới chữ nhật |

[Ảnh cửa sổ](../../build/standalone-validation/ui-artifacts/sculpt-face-sets-ui-20261226/workspace.png) và [biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-face-sets-ui-20261226/ui-receipt.json) từ NVIDIA GeForce RTX 3060, Vulkan, hiển thị một nhóm màu cam trên bản sao Mesh của hình cầu CAD. Nét Freehand tự động gán 32 mặt, không tạo Mask. Hình cầu có 612 tam giác hiển thị. Lịch sử có 3 bước gồm tạo cầu, tạo bản sao và tô. Phiên bản này có nút Back to brush và bốn chế độ bố trí thành hai hàng. Chưa thử trên bút cảm ứng.

SHA-256 của lamynus.exe trong lần chụp là `9946d8c6ddcc24335a94e5cb397ac13c58fa03a097ee57821765a5c3c54cdf8b`.

[Nhật ký kiểm thử](../../build/logs/cargo-20261226-132456-830230-46092.log) và [nhật ký dựng](../../build/logs/cargo-20261226-132630-638858-32756.log) có thể tái tạo bằng các lệnh sau.

```powershell
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
target/debug/lamynus.exe --ui-audit build/standalone-validation/ui-artifacts/sculpt-face-sets-recheck
```
