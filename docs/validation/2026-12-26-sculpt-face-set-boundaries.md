# Chia Face Sets theo nhóm cũ, UV và vật liệu

Trong **Art → Sculpt**, chọn lưới, mở **Paint face sets → Auto split**. **Paint mask** cũng có bảng này. Muốn giữ nguyên một vùng, hãy ẩn nhóm đó trước khi chia. Có thể bật **Group** để xử lý nhiều lưới cùng lúc.

| Nút | CMD | Cách nhận biết ranh giới |
| --- | --- | --- |
| By sets | `SculptFaceSetsByBoundaries` | Giữ biên giữa các mã nhóm cũ. Tách các phần rời cùng mã, kể cả phần chưa gán. |
| By UV | `SculptFaceSetsByUV` | Tách tại cạnh mà tọa độ UV của ít nhất một đầu khác nhau giữa hai mặt kề. |
| By material | `SculptFaceSetsByMaterial` | Tách các vùng liên thông có mã vật liệu khác nhau, kể cả khi màu hai vật liệu giống hệt nhau. |

Các lệnh đánh lại mã cho các vùng đang hiện. Biên cũ được dùng làm điều kiện phân chia trong **By sets**, số hiệu có thể đổi. Hai vùng rời cùng vật liệu vẫn là hai nhóm. Mặt ẩn, Mask, vật liệu gốc và hình học giữ nguyên. Mỗi lần chia có thay đổi tạo một Undo chung. Nếu lưới không có dữ liệu cần thiết, LAMYNUS bỏ qua lưới đó và giữ mã của nó. Nếu tất cả đều thiếu, LAMYNUS báo lý do và không thêm Undo.

## Dùng vật liệu trên một phần lưới

1. Dùng **Solo** hoặc **Isolate** để chỉ hiện vùng cần gán. Mở **Auto split → Face slots** rồi chọn vật liệu có sẵn trong tài liệu. Thao tác này gán mã vật liệu cho các mặt đang hiện và có Undo riêng.
2. Bấm **Show all → By material**. Các mặt chưa gán dùng vật liệu của đối tượng hoặc layer theo nguồn vật liệu đã đặt. Một lưới chỉ có vật liệu chung sẽ tách theo vùng liên thông. Nếu chỉ có tên vật liệu trong kênh Mesh UV, nó là vật liệu chung của lưới đó.
3. Dùng **Face slots → Use mesh on all** để bỏ tất cả gán riêng, kể cả phần đang ẩn. Thực hiện bước này trước khi đổi mật độ hoặc cấp lưới.

**Face slots** chỉ dùng để chia vùng Sculpt. Thao tác này không đổi màu hiển thị CAD, không tạo vật liệu mới và không sửa danh mục vật liệu của tài liệu. Nếu tài liệu chưa có vật liệu, danh sách gán sẽ trống. Không suy đoán vật liệu từ màu đỉnh.

## Cách xử lý dữ liệu

- [Phân vùng](../../crates/lamynus-core/src/sculpt_face_sets/regions.rs) tiếp tục dùng cạnh gốc và tập hợp rời của [Auto split](2026-12-26-sculpt-initialize-face-sets.md). Chỉ chung đỉnh không tạo liên kết. Khi có từ ba mặt chung một cạnh, By sets và By material nối riêng từng nhóm cùng mã. By UV dừng tại cạnh đó.
- Đọc UV theo thứ tự góc của các đa giác, ưu tiên kênh của Mesh, sau đó dùng phần mở rộng Mesh UV. Kênh theo đỉnh cũ được ánh xạ sang từng góc. So sánh đúng đỉnh gốc ở cả hai đầu cạnh, dung sai tuyệt đối **0,000001** trên từng trục U và V. Không cuộn giá trị UV về khoảng 0–1. Dữ liệu chỉ có UV theo đỉnh không biểu diễn được hai tọa độ khác nhau trên cùng một đỉnh.
- [Mã vật liệu theo mặt](../../crates/lamynus-core/src/sculpt_face_sets/materials.rs) lưu trong `lamynus.sculpt.face_materials` phiên bản 1. Bảng mã liên kết đến vật liệu tài liệu, chỉ số 0 dùng vật liệu chung. Thứ tự và kết nối các mặt được kiểm tra khi đọc. [Kiểm tra tài liệu](../../crates/lamynus-core/src/model.rs) từ chối tham chiếu vật liệu không tồn tại.
- [Phiên Sculpt](../../crates/lamynus-app/src/session/sculpt/face_sets.rs) giữ lại mã ẩn và mã trên các lưới bị bỏ qua trước khi cấp mã mới. [Bảng điều khiển và CMD](../../crates/lamynus-app/src/ui/sculpt/create_set.rs) gọi cùng một thao tác.
- Phạm vi là cấp cao nhất của lưới tam giác hoặc tứ giác cố định. Chưa bổ sung bộ nhập vật liệu đa mặt từ tệp ngoài, chuyển gán riêng qua Dyntopo, hoặc kiểm chứng hiệu năng lưới lớn.

## Kiểm chứng ngày 26-12-2026

- [Thuật toán](../../crates/lamynus-core/tests/sculpt_mask.rs) kiểm tra hai hướng duyệt cạnh, sai số ở một đầu của cạnh, lệch UV đúng một đơn vị, thiếu tọa độ, cạnh có ba mặt kề, mã lặp trên các vùng rời và bảng vật liệu sai phiên bản, sai lưới hoặc chỉ số.
- [Cửa sổ 1280 × 720](../../crates/lamynus-app/tests/sculpt_workspace.rs) kiểm tra bấm nút và gõ CMD trên cùng mẫu có bốn mặt, mã ban đầu 8, 8, 7, 9. Mặt 9 ẩn và tất cả đỉnh có Mask. Các mã sau By sets là 1, 1, 2, 9. Sau By UV là 1, 2, 2, 9. Sau By material là 1, 2, 3, 9. Hai vật liệu có cùng màu. Kiểm tra thêm gán riêng và bỏ gán qua Face slots, nhóm có lưới thiếu UV, không có dữ liệu, Undo, lưu mở .lamx và bảo toàn hình học.
- [Đọc ghi .lamx](../../crates/lamynus-archive/tests/container_admission.rs) kiểm tra 2.200 mặt, bảng mã vật liệu lớn hơn 16 KiB, thiếu vật liệu trong tài liệu và mở lại sau khi có đủ tham chiếu.

Bản kiểm tra GPU đầu tiên không nạp được 1.836 cặp UV chính xác cao qua phần mở rộng Mesh UV dạng JSON do giới hạn 16 KiB. [Mẫu kiểm tra cuối](../../crates/lamynus-app/src/session/sculpt/face_set_audit.rs) dùng kênh `Mesh.corner_uvs` cho lưới này. Trường Mesh UV cũ vẫn giữ giới hạn và được kiểm tra bằng mẫu bốn mặt. Lượt build đầu hết bộ nhớ khi biên dịch lamynus-exchange. Đã biên dịch riêng gói đó và dùng lại cùng target với hai luồng.

**68/68 ca đạt** trong chín bộ kiểm thử, gồm 24 Sculpt workspace, 3 viewport, 18 lưu mở, 3 grid, 12 Mask và Face Sets, 2 GPU và 6 nhóm lưới. [Nhật ký kiểm thử](../../build/logs/cargo-20261226-170713-723306-6088.log) · [Nhật ký build](../../build/logs/cargo-20261226-170549-838302-23924.log). SHA-256 của lamynus.exe là `2760b7f8b4cff47cffcd9a25acf5545bbd30cea67891aeb197ad0cbb95ea432b`.

Các lượt chạy `--ui-audit` trên NVIDIA GeForce RTX 3060, Vulkan, phát lại nét cọ trên quả cầu 612 tam giác, sau đó gọi thao tác chia trong Studio. Mẫu UV và vật liệu ẩn 32 mặt trước khi chia. Kiểm thử cửa sổ ở trên kiểm tra riêng thao tác bấm nút và nhập CMD.

| Chế độ | Kết quả | Bằng chứng |
| --- | --- | --- |
| By sets | Giữ biên vùng 32 mặt vừa tô và 580 mặt còn lại. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-boundaries-final-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-boundaries-final-20261226/ui-receipt.json) |
| By UV | 580 mặt đang hiện chia thành 4 vùng có 306, 264, 1 và 9 mặt. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-uv-final-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-uv-final-20261226/ui-receipt.json) |
| By material | Hai vật liệu cùng màu tạo 2 vùng có 280 và 300 mặt. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-material-final-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-material-final-20261226/ui-receipt.json) |

Đã kiểm tra độc lập từng mặt trong hai lượt UV và vật liệu bằng duyệt theo chiều rộng qua các cạnh chung. Với UV, phân loại mặt theo dấu tọa độ Z của trọng tâm như khi dựng mẫu. Trước khi ẩn có hai vùng 306 mặt. Phần ẩn cắt một vùng thành ba phần rời nên kết quả có bốn vùng. Với vật liệu, dùng dấu tọa độ X của trọng tâm. Hai vùng ban đầu có 312 và 300 mặt. Mọi tập chỉ số mặt sau khi ẩn đều khớp với dữ liệu nhóm đã lưu.

```powershell
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-archive --test container_admission --test rhino_semantics_persistence -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
foreach ($mode in 'boundaries','uv','material') {
    $env:LAMYNUS_UI_AUDIT_FACE_VISIBILITY = if ($mode -eq 'boundaries') { '' } else { 'hide' }
    $env:LAMYNUS_UI_AUDIT_CREATE_SET = $mode
    target/debug/lamynus.exe --ui-audit "build/standalone-validation/ui-artifacts/sculpt-$mode-recheck"
}
```
