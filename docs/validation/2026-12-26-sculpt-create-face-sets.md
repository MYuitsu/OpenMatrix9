# Tạo Face Set từ Mask và các mặt đang hiện

Trong **Art → Sculpt**, khóa lưới cần sửa, mở **Paint mask** hoặc **Paint face sets** rồi chọn **Create set** bên phải. Chọn **Group** trước nếu muốn dùng chung mã cho các lưới đã chọn.

| Thao tác | CMD | Các mặt được gán mã mới |
| --- | --- | --- |
| From mask | `SculptFaceSetFromMask` | Mặt không bị ẩn có mức Mask trung bình đạt ngưỡng phần trăm đã đặt. |
| From visible | `SculptFaceSetFromVisible` | Tất cả mặt chưa ẩn trong Visibility, kể cả mặt quay ra sau hoặc khuất sau mặt khác. |

**From mask** đọc trọng số của các đỉnh trên đa giác gốc. Mặc định là 50%. Đổi bằng cách kéo hoặc nhập giá trị 1–100% ở ô phần trăm cạnh **Create set** trong phiên Sculpt. Một mặt tứ giác có hai đỉnh được che kín, hai đỉnh còn lại không có Mask, đạt ngưỡng 50% và không đạt ngưỡng 51%. Với ngưỡng 100%, mọi đỉnh phải được che kín. Không phụ thuộc đường chéo chia mặt tứ giác.

Sau khi tạo từ Mask, LAMYNUS chuyển đến Face Set Paint và ẩn lớp phủ tối để thấy màu mới. **Mask vẫn bảo vệ các đỉnh**. Bật **Show mask** để xem lại. Nếu không có Mask hoặc không mặt nào đạt ngưỡng, LAMYNUS báo lý do và giữ nguyên lịch sử.

**From visible** gộp tất cả mặt chưa ẩn vào một nhóm mới, kể cả phần chưa gán và phần có Mask. Để giữ riêng một nhóm, ẩn nhóm đó trước. Tắt màu bằng Show face sets không ẩn mặt. Dùng Undo để khôi phục các nhãn trước khi gộp.

## Dữ liệu và lịch sử

- [Chọn mặt](../../crates/lamynus-core/src/sculpt_face_sets.rs) so sánh tổng trọng số 8 bit nhân 100 với số đỉnh nhân 255 nhân ngưỡng phần trăm. Các mặt ẩn bị loại trước phép so sánh.
- [Phiên Sculpt](../../crates/lamynus-app/src/session/sculpt/face_sets.rs) kiểm tra các lưới đích trước khi ghi. Mã mới lớn hơn mã lớn nhất trong toàn bộ nhóm tương thích, tính cả mã ẩn và mã trên lưới không có Mask. Lưới không có mặt được chọn giữ nguyên. Nếu hết miền mã u32, lệnh trả lỗi.
- [Bảng điều khiển và CMD](../../crates/lamynus-app/src/ui/sculpt/create_set.rs) dùng cùng phép tạo. Một lần tạo thành công chỉ sinh một Undo, kể cả khi nhiều lưới đổi nhãn. Undo/Redo xử lý dữ liệu nhóm mặt. Trạng thái hiển thị lớp màu và cọ là tùy chọn giao diện.
- Các nhãn được lưu theo đa giác trong .lamx, cùng trạng thái ẩn, độc lập với màu đỉnh. Hai lệnh không tạo mặt, tách lưới hay thay đổi tọa độ. Chỉ hỗ trợ cấp cao nhất của lưới tam giác hoặc tứ giác có cấu trúc cố định. Với CAD, tạo bản sao lưới trước khi dùng. Chưa có tạo nhóm từ lựa chọn trong chế độ sửa mặt hoặc tự chia nhóm theo UV, góc cạnh và vật liệu.

## Kiểm chứng

[Kiểm thử đa giác](../../crates/lamynus-core/tests/sculpt_mask.rs) kiểm tra các ngưỡng 50/51%, 66/67% và 100%, ngưỡng không hợp lệ, mặt ẩn và trường hợp không có Mask. [Kiểm thử giao diện](../../crates/lamynus-app/tests/sculpt_workspace.rs) bấm nút và nhập CMD trên cùng một mẫu ba mặt có mã 2, 4, 9. Mặt 9 bị ẩn. Tạo từ Mask cho kết quả 10, 4, 9. Tạo từ các mặt đang hiện cho kết quả 11, 11, 9. Kiểm tra thêm lưu và đọc .lamx, Undo/Redo, không thêm Undo khi mọi mặt bị ẩn, cùng nhóm hai lưới và một đối tượng điểm. Lưới không có Mask giữ nguyên các mã 20, 21, 22 khi lưới kia nhận mã 23. From visible tạo mã 24 chung trên hai lưới, một Undo khôi phục cả hai.

Sau khi thêm hai nút, một số thao tác bị đẩy quá mép dưới cửa sổ 1280 × 720. Bản cuối đặt ngưỡng trên cùng dòng với tiêu đề, xếp hai tùy chọn hiển thị cạnh nhau khi đủ chỗ và bỏ bảng Visibility khi cả nhóm không còn nhãn. Đã chạy lại cả các ca Isolate, Clear sets và Paint mask sau Undo.

Bộ kiểm thử đạt 42/42 ca gồm 22 Sculpt workspace, 3 viewport, 3 grid, 6 Mask và Face Sets, 2 GPU và 6 nhóm lưới. [Nhật ký kiểm thử](../../build/logs/cargo-20261226-153311-408501-51448.log) · [Nhật ký build](../../build/logs/cargo-20261226-153438-519879-16504.log). SHA-256 của lamynus.exe là `fb33ae4de6e0628c6021a72ff4e24b83543c7a475fb9841ae9a2a8dc8b22733b`.

Hai lượt chạy LAMYNUS bằng `--ui-audit` trên NVIDIA GeForce RTX 3060, Vulkan, dùng cùng mẫu 612 tam giác. Mỗi lượt phát lại nét cọ rồi gọi thao tác tạo nhóm trong Studio. Phần kiểm thử cửa sổ ở trên kiểm tra riêng thao tác bấm nút và nhập CMD.

| Nguồn | Kết quả | Bằng chứng |
| --- | --- | --- |
| Mask | 15 đỉnh có Mask, 12 mặt thuộc Set 1, 600 mặt còn lại chưa gán. Lớp phủ Mask tắt. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-create-mask-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-create-mask-20261226/ui-receipt.json) |
| Visible | 32 mặt của Set 1 vẫn ẩn. Toàn bộ 580 mặt còn lại thuộc Set 2. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-create-visible-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-create-visible-20261226/ui-receipt.json) |

```powershell
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_MASK = '1'
$env:LAMYNUS_UI_AUDIT_CREATE_SET = 'mask'
target/debug/lamynus.exe --ui-audit build/standalone-validation/ui-artifacts/sculpt-create-mask-recheck
Remove-Item Env:LAMYNUS_UI_AUDIT_SCULPT_MASK
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
$env:LAMYNUS_UI_AUDIT_FACE_VISIBILITY = 'hide'
$env:LAMYNUS_UI_AUDIT_CREATE_SET = 'visible'
target/debug/lamynus.exe --ui-audit build/standalone-validation/ui-artifacts/sculpt-create-visible-recheck
```
