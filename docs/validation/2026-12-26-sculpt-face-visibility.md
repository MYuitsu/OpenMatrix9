# Ẩn, hiện và cô lập nhóm mặt trong Sculpt

## Thao tác

Mở **Art → Sculpt** rồi chọn lưới có Face Sets. Nếu chưa có nhóm, chọn **Paint face sets** hoặc nhập `SculptFaceSetPaint` và tô một nét. Trong bảng bên phải, **Visibility** quản lý mặt được vẽ và được chọn. Ô **Show face sets** riêng biệt chỉ điều khiển màu.

| Thao tác | Tác dụng |
| --- | --- |
| Hide picked | Nhấp một mặt đang hiện để ẩn các mặt cùng mã. |
| Isolate | Nhấp một mặt để chỉ hiện nhóm đó. |
| Ô bên cạnh Set hoặc Unassigned | Bật, tắt từng nhóm. Số bên cạnh là số đa giác nguồn. Mã 0 là các mặt chưa gán. |
| Solo | Chỉ hiện dòng này, kể cả khi nhóm đó đang ẩn. |
| Show all | Hiện lại tất cả nhóm trên lưới đích. |
| Geometry → Reveal all face sets | Hiện mọi nhóm trên các lưới có thể sửa, kể cả khi lưới đã ẩn hết và không còn mặt để nhấp chọn. |
| Esc | Hủy thao tác đang chờ chọn mặt. |

Có thể tắt hết các nhóm và bật lại bằng danh sách. Ở chế độ Group, mỗi nút tác động đến các lưới tương thích có cùng mã. Isolate bỏ qua lưới không có mã được chọn. Show all trong Group khôi phục mọi nhóm trên các lưới tương thích. Một thao tác làm thay đổi dữ liệu tạo một bước Undo chung.

## Tác động lên hình học

- Các mặt ẩn vẫn ở trong mô hình. Chỉ vùng vẽ Sculpt và phép chọn của Sculpt bỏ qua chúng. CAD và dữ liệu xuất hình học giữ đầy đủ bề mặt.
- Cọ tạo hình giữ nguyên cả đỉnh thuộc mặt ẩn lẫn đỉnh dùng chung với mặt hiện. Mask và thao tác chọn xuyên cũng bảo vệ các đỉnh này. Nhờ vậy khi hiện lại, phần bị che giữ nguyên hình dạng. Nếu cần sửa đường giáp ranh, hiện cả hai nhóm trước khi quét.
- Trạng thái ẩn đi theo mã Face Set, độc lập với màu hiển thị. Tệp .lamx cũ thiếu trường `hidden` được đọc với tất cả nhóm hiện. **Clear sets** bỏ cả nhãn lẫn trạng thái ẩn của những nhãn đó.
- Chỉ áp dụng cho lưới có cấu trúc cố định ở cấp cao nhất. Chưa có chuyển trạng thái ẩn qua Dyntopo hay tái tạo NURBS. Chưa đo trên lưới sản xuất lớn.

## Triển khai

[Thuộc tính Face Sets](../../crates/lamynus-core/src/sculpt_face_sets.rs) lưu dãy mã ẩn có thứ tự. [Phiên chỉnh sửa](../../crates/lamynus-app/src/session/sculpt/visibility.rs) gom các thay đổi vào một giao dịch. [Bảng Visibility](../../crates/lamynus-app/src/ui/sculpt/visibility.rs) dùng danh sách cuộn. [Bề mặt Sculpt](../../crates/lamynus-scene/src/sculpt.rs) loại tam giác ẩn trước khi dựng cây tìm giao điểm và quan hệ kề. Chỉ số đỉnh và mặt gốc giữ nguyên. [Phép chọn](../../crates/lamynus-scene/src/picking.rs) cũng lọc mặt ẩn trước khi so độ sâu. [Viewport](../../crates/lamynus-app/src/gpu_viewport.rs) áp cùng bộ lọc cho các lưới còn lại khi ở trong Sculpt.

## Kết quả ngày 26-12-2026

Bộ kiểm thử cuối đạt 40/40 ca trong 7 bộ. Có 21 ca sculpt_workspace, 3 ca viewport_layout, 3 ca sculpt_grid, 5 ca sculpt_mask, 1 ca sculpt_patch_gpu, 1 ca smooth_normals_gpu và 6 ca sculpt_group. [Nhật ký kiểm thử](../../build/logs/cargo-20261226-150855-409741-25872.log) và [nhật ký dựng](../../build/logs/cargo-20261226-151037-751823-58084.log) lưu cục bộ.

- [Giao diện](../../crates/lamynus-app/tests/sculpt_workspace.rs) dùng hai tấm chồng nhau và kiểm tra mặt phía sau khi ẩn tấm phía trước. Kiểm cả Esc, chọn từng nhóm, ẩn toàn bộ, Solo, Show all, khôi phục từ Geometry, lịch sử nhóm và mở lại tệp. Phép chọn CAD vẫn trúng mặt trước.
- [Xử lý nét](../../crates/lamynus-scene/tests/sculpt_group.rs) kiểm hai mặt tứ giác chung cạnh khi dùng Mirror, Draw, Mask xuyên và Face Set Paint. Mặt ẩn và đỉnh chung được bảo vệ.
- [Đọc dữ liệu](../../crates/lamynus-core/tests/sculpt_mask.rs) kiểm tệp cũ, mã không tồn tại, trạng thái ẩn hết và thao tác không thay đổi dữ liệu.

Bản chạy trên NVIDIA GeForce RTX 3060 qua Vulkan tạo một bản sao lưới từ cầu CAD, tô 32 mặt bằng cách phát lại nét chuột rồi gọi thao tác hiển thị qua bộ điều khiển. Kiểm thử giao diện riêng ở trên kiểm các nút bằng sự kiện chuột. Trong mẫu này mỗi mặt là một tam giác.

| Thao tác | Tam giác hiện | Mặt ẩn | Số bước Undo | Bằng chứng |
| --- | ---: | ---: | ---: | --- |
| Hide picked | 580 | 32 | 4 | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-sets-hide-20261226/workspace.png) · [Biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-sets-hide-20261226/ui-receipt.json) |
| Isolate | 32 | 580 | 4 | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-sets-isolate-20261226/workspace.png) · [Biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-sets-isolate-20261226/ui-receipt.json) |
| Isolate rồi Show all | 612 | 0 | 5 | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-sets-restore-20261226/workspace.png) · [Biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-sets-restore-20261226/ui-receipt.json) |

Ở lượt đầu, bảng Visibility đẩy Clear mask xuống ngoài khung 1280 × 720. Bản cuối ưu tiên công cụ đang dùng. Một lượt phát lại trước đó không tô được vì viewport chưa sẵn sàng. Bản cuối chờ viewport trước khi phát chuột và chụp ảnh. Cả ba lượt cuối giữ nguyên 32 nhãn đã tô. SHA-256 của lamynus.exe là `a43f90f0ef1fc9c1f51473e16cca7133181e8555eea0d5d230dc4ae31962d2d6`.

```powershell
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
foreach ($mode in 'hide','isolate','restore') {
    $env:LAMYNUS_UI_AUDIT_FACE_VISIBILITY = $mode
    target/debug/lamynus.exe --ui-audit "build/standalone-validation/ui-artifacts/sculpt-sets-$mode-recheck"
}
```
