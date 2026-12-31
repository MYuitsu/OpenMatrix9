# Chia Face Sets theo Sharp, Crease và Bevel Weight

Trong **Art → Sculpt**, mở **Paint face sets → Auto split → Edges**. Cùng bảng này cũng có trong **Paint mask**. Bấm **Faces** để trở lại các cách chia [theo vùng liên thông và góc](2026-12-26-sculpt-initialize-face-sets.md) hoặc [theo nhóm cũ, UV và vật liệu](2026-12-26-sculpt-face-set-boundaries.md).

| Loại cạnh | Nút áp dụng | CMD | Cạnh ngăn nối hai vùng |
| --- | --- | --- | --- |
| Sharp | Split by Sharp | `SculptFaceSetsBySharp` | Cạnh có dấu Sharp. |
| Crease | Split by Crease | `SculptFaceSetsByCrease` | Cạnh có trọng số Crease từ ngưỡng đã đặt trở lên. |
| Bevel | Split by Bevel | `SculptFaceSetsByBevel` | Cạnh có trọng số Bevel từ ngưỡng đã đặt trở lên. |

### Đánh dấu và dùng lại một đường biên

1. Tô một vùng Face Set trên lưới. Để thử với hình có sẵn, có thể chia theo góc trước. Phần chưa gán cũng được tính là một vùng.
2. Trong **Edges**, chọn Sharp, Crease hoặc Bevel. Với hai loại có trọng số, đặt **Mark weight** từ 1 đến 100%, mặc định 100%. Bấm **Mark borders** để ghi dấu ở biên giữa các nhóm đang hiện. Việc này có Undo riêng, giữ lại dấu ở các cạnh khác.
3. Có thể dùng **Create set → From visible** để gộp các mặt rồi quay lại **Auto split → Edges**. Dấu cạnh vẫn còn sau khi gộp và cả sau khi xóa nhãn bằng **Clear sets**.
4. Với Crease và Bevel, đặt **Split at ≥** từ 1 đến 100%, mặc định 50%. Bấm nút **Split by** tương ứng. Cạnh nặng 50% chặn kết nối khi ngưỡng là 50% và cho đi qua khi ngưỡng là 51%. Đổi ngưỡng không đổi trọng số đã ghi.
5. **Clear marks** xóa riêng loại dấu đang chọn trên toàn bộ lưới đích, kể cả phần ẩn. Có thể Undo. Muốn đổi cấp hoặc mật độ lưới, cần xóa các loại dấu còn lại trước.

### Dữ liệu và phạm vi

- Dấu cạnh và nhóm mặt là hai dữ liệu riêng. Các thao tác chia chỉ đổi mã nhóm, giữ nguyên mặt ẩn, Mask, tọa độ, vật liệu, màu và UV. Sharp là thuộc tính đã đánh dấu, khác với góc giữa hai mặt. Crease và Bevel trong bảng này dùng để phân vùng. Chúng không làm lõm hoặc vát hình học.
- [Lưu dấu](../../crates/lamynus-core/src/sculpt_face_sets/edges.rs) theo cặp chỉ số đỉnh trên cạnh đa giác gốc, bất kể thứ tự hai đầu. Không tạo dấu từ đường chéo chia tứ giác. **Mark borders** bỏ qua cạnh hở, cạnh kề mặt ẩn và cạnh chỉ tiếp xúc một nhóm. Các thuộc tính độc lập, một cạnh có thể mang cả ba.
- [Phân vùng](../../crates/lamynus-core/src/sculpt_face_sets/regions.rs) nối các mặt đang hiện qua cạnh chung chưa bị chặn. Một cạnh có nhiều hơn hai mặt kề sẽ chặn tất cả các kết nối qua chính cạnh đó nếu đủ điều kiện. Nếu còn đường nối vòng qua các cạnh khác, hai mặt vẫn ở cùng vùng.
- [Bảng điều khiển](../../crates/lamynus-app/src/ui/sculpt/create_set.rs) và CMD dùng chung [giao dịch Sculpt](../../crates/lamynus-app/src/session/sculpt/face_sets.rs). Khi bật **Group**, lưới thiếu loại dấu cần dùng giữ nguyên nhãn, mã của lưới đó không bị cấp lại. Lưới có trọng số thấp hơn ngưỡng vẫn được chia theo những cạnh đủ điều kiện, có thể gộp các vùng cũ. Mỗi thao tác có thay đổi dùng một Undo chung. Không tạo Undo rỗng.
- Tệp .lamx lưu dấu trong `lamynus.sculpt.edge_marks` phiên bản 1. [Kiểm tra tài liệu](../../crates/lamynus-core/src/model.rs) và [đọc tệp](../../crates/lamynus-archive/src/json_admission.rs) hỗ trợ bản ghi lớn. Đổi tọa độ vẫn giữ dấu, còn thay đổi kết nối hoặc thứ tự mặt làm bản ghi không còn hợp lệ.
- Phạm vi là cấp cao nhất của lưới tam giác hoặc tứ giác cố định. Chưa có nhập dấu trực tiếp từ Blender, chọn từng cạnh tự do, chuyển dấu qua Dyntopo hoặc kiểm chứng độ trễ với lưới lớn.

## Kiểm chứng trên LAMYNUS ngày 27-12-2026

Ba lượt chạy `--ui-audit` trên NVIDIA GeForce RTX 3060, Vulkan, dùng bản [build](../../build/logs/cargo-20261227-091214-592374-8216.log) có SHA-256 `6805d51c5ca392d7948952b8a40c9775914fde2f268077ac015dc912e3b08d1f`. Mỗi lượt phát lại nét cọ trên quả cầu 612 tam giác, đánh dấu 24 cạnh, gộp tất cả nhãn thành một bằng From visible rồi gọi lệnh chia trong Studio. Sau khi chia, nhóm 1 có 580 mặt và nhóm 2 có 32 mặt. Mỗi lượt có sáu mục Undo tính cả các thao tác dựng mẫu.

| Loại | Dấu đã ghi và ngưỡng | Bằng chứng |
| --- | --- | --- |
| Sharp | Cờ Sharp | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-edge-sharp-final-20261227/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-edge-sharp-final-20261227/ui-receipt.json) |
| Crease | 50%, ngưỡng 50% | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-edge-crease-final-20261227/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-edge-crease-final-20261227/ui-receipt.json) |
| Bevel | 75%, ngưỡng 50% | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-edge-bevel-final-20261227/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-edge-bevel-final-20261227/ui-receipt.json) |

Đối chiếu độc lập từ từng tệp ui-receipt.json bằng cách duyệt các cặp đỉnh liên tiếp của từng mặt và tập mã nhóm kề cạnh. Cả ba lượt đều có đúng 24 cạnh kề hai mã khác nhau. Tập cặp đỉnh này trùng hoàn toàn với bản ghi dấu cạnh, hai loại dấu còn lại đều bằng 0. Trên ảnh, **Mark weight** là trọng số cho lần ghi tiếp theo. Trọng số của mẫu thử do trình phát lại đặt riêng.

Lượt build đầu bị chặn vì hàm cập nhật lời nhắc CMD trong [Gem](../../crates/lamynus-app/src/ui/gem.rs) được gọi từ module UI cha nhưng chưa cho phép truy cập. Chỉ mở phạm vi hàm đó thành `pub(super)`. Không sửa logic chọn đá.

[Nhật ký kiểm thử](../../build/logs/cargo-20261227-090846-928459-62500.log) ghi nhận **73/73 ca đạt** trong chín bộ, gồm 25 ca Sculpt workspace, 3 viewport, 19 lưu mở, 3 grid, 15 Mask và Face Sets, 2 GPU và 6 nhóm lưới.

- [Kiểm thử cạnh](../../crates/lamynus-core/tests/sculpt_mask.rs) kiểm tra trọng số 49%, 50%, 51%, 100%, ngưỡng không hợp lệ, cạnh chung đảo chiều, đường chéo tứ giác, cạnh có ba mặt kề, mặt ẩn và dữ liệu sai cấu trúc.
- [Kiểm thử cửa sổ](../../crates/lamynus-app/tests/sculpt_workspace.rs) bấm nút trên khung 1280 × 720 và nhập CMD sau khi mở lại .lamx. Mẫu bốn mặt có mã 8, 8, 7, 9 với nhóm 9 ẩn. Đánh dấu biên rồi gộp ba mặt đang hiện thành mã 10. Mỗi cách chia trả về 1, 1, 2, 9. Kiểm tra thêm thiếu dấu, thao tác lặp, xóa dấu và Undo, bảo toàn Mask, hình học và bỏ qua thành viên không có dấu khi dùng Group.
- [Kiểm thử tệp](../../crates/lamynus-archive/tests/container_admission.rs) lưu đồng thời cả ba loại dấu trên 800 cạnh, đọc lại dữ liệu lớn hơn 16 KiB và từ chối gắn bản ghi vào đối tượng điểm.

```powershell
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-archive --test container_admission --test rhino_semantics_persistence -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
$env:LAMYNUS_UI_AUDIT_FACE_VISIBILITY = ''
foreach ($mode in 'sharp','crease','bevel') {
    $env:LAMYNUS_UI_AUDIT_CREATE_SET = $mode
    target/debug/lamynus.exe --ui-audit "build/standalone-validation/ui-artifacts/sculpt-edge-$mode-recheck"
}
```
