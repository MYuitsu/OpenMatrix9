# Chia Face Sets theo vùng liên thông và góc giữa các mặt

Trong **Art → Sculpt**, khóa lưới, chọn **Paint face sets** hoặc **Paint mask** rồi bấm **Auto split** ở bảng bên phải. Chọn **Group** trước nếu muốn xử lý nhiều lưới. Chuyển sang Auto split chỉ đổi công cụ. Nhãn mới được áp dụng khi bấm một trong hai nút dưới đây.

| Nút | CMD | Cách chia |
| --- | --- | --- |
| By islands | `SculptFaceSetsByIslands` | Các mặt nối với nhau qua cạnh chung thuộc một vùng. |
| By angle | `SculptFaceSetsByAngle` | Nối các mặt kề có góc giữa hai pháp tuyến nhỏ hơn hoặc bằng ngưỡng. |

Kéo hoặc nhập giá trị vào ô độ bên phải **Auto split** trước khi bấm **By angle**. Mặc định là **30°**, phạm vi **0–180°**. Tăng ngưỡng để gộp nhiều mặt hơn. Trên một khối hộp có các cạnh chung, ngưỡng 89° tách sáu phía, còn 90° gộp cả khối thành một nhóm. Mỗi cặp mặt kề được xét riêng, nên một dải cong thoải có thể là một nhóm dù hai mặt ở hai đầu có hướng rất khác nhau.

**Các nhóm đang hiện sẽ được chia lại.** Hãy ẩn nhóm muốn giữ trước khi chia. Mặt ẩn giữ mã và trạng thái, không nối hai vùng qua phần khuất đó. Mặt quay ra sau vẫn tham gia nếu chưa ẩn. Trọng số Mask, màu, vật liệu và hình học giữ nguyên. Dùng **Create set** để quay về [tạo một nhóm từ Mask hoặc các mặt đang hiện](2026-12-26-sculpt-create-face-sets.md).

## Thuật toán và giới hạn

- [Cạnh đa giác gốc](../../crates/lamynus-core/src/sculpt_face_sets.rs) được sắp theo cặp chỉ số đỉnh. Chạm một đỉnh, trùng tọa độ với chỉ số khác hoặc chỉ trùng đường chéo của tứ giác đều không tạo liên kết.
- [Phân vùng](../../crates/lamynus-core/src/sculpt_face_sets/regions.rs) dùng cấu trúc tập hợp rời với nén đường dẫn. By islands nối tất cả các mặt hiện cùng chung cạnh. By angle chỉ qua cạnh có đúng hai mặt kề trên lưới gốc. Nếu không xác định được pháp tuyến do diện tích bằng không, mặt đó đứng riêng ở chế độ góc.
- Góc dựa vào pháp tuyến hình học có hướng sau biến đổi của đối tượng. Với tứ giác, lấy tích có hướng của hai đường chéo. Không dùng pháp tuyến làm mượt hoặc độ nghiêng của camera. Mặt có thứ tự đỉnh đảo ngược có thể tách khỏi mặt đồng phẳng ở ngưỡng dưới 180°.
- [Giao dịch](../../crates/lamynus-app/src/session/sculpt/face_sets.rs) đánh mã dương theo thứ tự đối tượng và thứ tự mặt gốc. Từng vùng trên từng lưới có mã riêng. Bỏ qua mọi mã ẩn trên các lưới đích. Một Undo khôi phục cả nhóm. Chạy lại mà nhãn giữ nguyên không thêm Undo.
- [Bảng công cụ và CMD](../../crates/lamynus-app/src/ui/sculpt/create_set.rs) dùng chung thiết lập trong phiên Sculpt. Áp dụng cho cấp cao nhất của lưới tam giác hoặc tứ giác cố định. Xem thêm [chia theo nhóm cũ, đường UV và vật liệu](2026-12-26-sculpt-face-set-boundaries.md). Bản ngày 27-12 bổ sung [Sharp, Crease và Bevel Weight](2026-12-27-sculpt-edge-marks.md). Chi phí sắp cạnh là O(E log E), bộ nhớ tạm O(E + F) với E là tổng số cạnh của từng mặt và F là số mặt. Chưa đo độ trễ trên lưới lớn.

## Kiểm chứng ngày 26-12-2026

Đạt **46/46 ca** trong bảy bộ kiểm thử. Có 23 ca Sculpt workspace, 3 viewport, 3 grid, 9 Mask và Face Sets, 2 GPU và 6 nhóm lưới. [Nhật ký kiểm thử](../../build/logs/cargo-20261226-162347-879000-13392.log) · [Nhật ký build](../../build/logs/cargo-20261226-162231-607631-59740.log). SHA-256 của lamynus.exe là `e3e1e186227405673aecd7514beafdb59f6503157dc72d18914a9cf44c752245`.

- [Kiểm thử hình học](../../crates/lamynus-core/tests/sculpt_mask.rs) kiểm tra tứ giác và tam giác, đường chéo, đỉnh chung, ngắt liên thông qua mặt ẩn, 44°/45°, 89°/90°, 0°/180°, pháp tuyến đảo, co giãn không đều, cạnh có ba mặt kề và tam giác diện tích bằng không.
- [Kiểm thử giao diện](../../crates/lamynus-app/tests/sculpt_workspace.rs) bấm nút ở 1280 × 720 và nhập CMD trên mẫu có bốn mặt, gồm một mặt ẩn mã 2. Từ các mã 5, 6, 7, 2, By islands cho 1, 1, 3, 2 và By angle mặc định cho 1, 3, 4, 2. Kiểm tra chạy lại, Undo/Redo, nhóm hai lưới, trọng số Mask, bảo toàn hình học và đọc lại .lamx.

Hai lượt phát lại LAMYNUS trên NVIDIA GeForce RTX 3060, Vulkan, tô rồi ẩn Set 1 trên quả cầu 612 tam giác và gọi thao tác trong Studio. Lượt góc dùng ngưỡng thử 9° để thấy các dải màu trên bề mặt cong. Mỗi lượt có tổng cộng 5 mục Undo kể cả các thao tác dựng mẫu. Các ảnh dưới đây đã được đối chiếu với chế độ được chọn trong bảng Auto split.

| Chế độ | Kết quả | Bằng chứng |
| --- | --- | --- |
| By islands | 32 mặt ẩn. 580 mặt thuộc một vùng, mã 2. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-auto-islands-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-auto-islands-20261226/ui-receipt.json) |
| By angle, 9° | 32 mặt ẩn. 580 mặt thuộc 18 vùng, mã 2–19. | [Ảnh](../../build/standalone-validation/ui-artifacts/sculpt-auto-angle-20261226/workspace.png) · [Số liệu](../../build/standalone-validation/ui-artifacts/sculpt-auto-angle-20261226/ui-receipt.json) |

```powershell
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_FACE_SETS = '1'
$env:LAMYNUS_UI_AUDIT_FACE_VISIBILITY = 'hide'
foreach ($mode in 'islands','angle') {
    $env:LAMYNUS_UI_AUDIT_CREATE_SET = $mode
    target/debug/lamynus.exe --ui-audit "build/standalone-validation/ui-artifacts/sculpt-auto-$mode-recheck"
}
```
