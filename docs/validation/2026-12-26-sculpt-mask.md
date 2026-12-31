# Sculpt Mask trong LAMYNUS

## Cách dùng

Mở **Art → Sculpt**, chọn một lưới rồi bấm **Paint mask** ở bảng bên phải. Có thể nhập `SculptMask` trong CMD hoặc tìm `mat na` ở Library. Với một mặt CAD, tạo **Create mesh copy** trước khi tô.

| Thao tác | Kết quả |
| --- | --- |
| Paint và Erase | Tăng và giảm độ bảo vệ theo cường độ cùng độ suy giảm từ tâm cọ. |
| Smooth with brush | Làm mịn vùng quét, lấy mẫu các đỉnh kề theo cạnh. |
| Box và Lasso | Kéo khung hoặc khoanh vùng để che kín các đỉnh nằm trong đường bao. |
| Polyline | Nhấp từng góc. Backspace bỏ góc vừa thêm. Sau ít nhất ba điểm, nhấn Enter hoặc nhấp lại điểm đầu để khép vùng. Esc hủy cả đường bao. |
| Line | Kéo theo hướng mũi tên. Nửa mặt phẳng bên trái mũi tên được chọn. Đổi hướng kéo để chọn phía đối diện. |
| Through mesh | Cho phép tác động lên các đỉnh bị che theo hướng nhìn. Mặc định kiểm độ sâu trên lưới đang sửa. |
| Back to… | Trở về cọ tạo hình và chiều ZAdd hoặc ZSub đã dùng trước khi chuyển sang Mask. |
| Show mask | Bật tắt phần tô tối. Mức bảo vệ giữ nguyên khi ẩn. |
| Clear mask, Invert mask, Fill mask | Xóa, đảo hoặc bảo vệ toàn bộ lưới đích. |

Bốn kiểu chọn vùng đặt mức bảo vệ 100% khi dùng **Paint** và 0% khi dùng **Erase**. Chúng dùng hình chiếu đỉnh trong viewport. Nhấn Esc để hủy vùng. Với Box, Lasso và Line, thả ngoài viewport cũng hủy vùng đang kéo. **Freehand** dùng độ mạnh cọ và chỉ lan trên bề mặt liên thông.

**Mask filters** có Grow và Shrink để nới hoặc thu một vòng cạnh, Smooth và Sharpen để chỉnh chuyển tiếp, Contrast + và Contrast − để đổi tương phản. **Open edges** thay vùng hiện tại bằng các đỉnh trên cạnh hở. Bấm Grow để mở rộng dải đó. **Cavities** và **Ridges** thay vùng bằng ước lượng độ lõm hoặc nổi theo một vòng cạnh trong hệ tọa độ lưới. Chiều mặt quyết định dấu, nên nếu mặt bị đảo thì hai kết quả cũng đổi chỗ.

## Dữ liệu và phạm vi

- [Bản ghi Mask](../../crates/lamynus-core/src/sculpt_mask.rs) lưu một trọng số 8 bit cho mỗi đỉnh vào phần mở rộng `lamynus.sculpt.mask` phiên bản 1. Bộ đọc kiểm độ dài, phiên bản và dấu nhận dạng thứ tự các mặt cùng chỉ số đỉnh. Thay tọa độ đỉnh không đổi dấu này. Clear xóa bản ghi khi mọi trọng số bằng 0.
- [Bộ xử lý nét](../../crates/lamynus-scene/src/sculpt.rs) áp hệ số (255 − trọng số)/255 lên dịch chuyển cuối ở từng đỉnh sau khi phối hợp Mirror. Giá trị 255 chặn dịch chuyển, kể cả Grab. Khi tô trên mặt phẳng đối xứng, mỗi lần chấm chỉ lấy ảnh hưởng mạnh nhất. [Chọn vùng](../../crates/lamynus-scene/src/sculpt/region.rs) kiểm tia theo góc nhìn. Free kiểm cả các thành viên cùng nhóm. Sync và Radial dùng các camera đã ánh xạ.
- [Phiên Sculpt](../../crates/lamynus-app/src/session/sculpt/mask.rs) ghi một giao dịch cho các thành viên có thay đổi. Các lưới giữ nguyên màu và tọa độ khi chỉ sửa Mask. Trong nhóm, các bộ lọc áp dụng trên tất cả thành viên tương thích. Một nét không đổi dữ liệu không cần thêm bước Undo.
- [Hiển thị GPU](../../crates/lamynus-render/src/scene.rs) truyền độ bảo vệ bằng độ dài pháp tuyến trong bộ đệm riêng của Sculpt. Shader trả lại hướng pháp tuyến trước khi nội suy. Màu gốc và độ trong suốt của mô hình được giữ riêng. Trong lúc tô bằng cọ, chỉ các đỉnh đổi được cập nhật. Khi kéo vùng, viewport vẽ đường bao và chốt trọng số lúc nhả.

Mask chỉ dùng cho mức cao nhất của lưới cố định. Xóa Mask trước khi thay đổi cấu trúc hoặc chuyển cấp. Chưa truyền trọng số sang Dyntopo, vùng cắt, mặt NURBS hoặc định dạng trao đổi khác. Che khuất khi chọn vùng chỉ xét các lưới đang sửa. Lasso và Polyline lưu tối đa 4.096 điểm. Chưa đo hiệu năng trên lưới sản xuất lớn. Chưa có Mask by Color, Face Sets hay Mask Extract.

## Kết quả kiểm chứng ngày 26-12-2026

Cả 34 ca đều đạt. Bộ kiểm thử gồm sculpt_workspace (19), viewport_layout (3), sculpt_grid (3), sculpt_mask (3), sculpt_patch_gpu (1), smooth_normals_gpu (1) và sculpt_group (4). Trong đó có kiểm tra lưu và mở lại .lamx, Undo, màu đỉnh, mức bảo vệ một phần, Grab, đối xứng, hai lớp lưới cách nhau 0,01 mm và đọc điểm ảnh GPU.

```powershell
rtk proxy python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'
rtk proxy python tools/cargo_logged.py test --no-fail-fast -p lamynus-core --test sculpt_grid --test sculpt_mask -p lamynus-render --test sculpt_patch_gpu --test smooth_normals_gpu -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256' -- --test-threads=1
$env:LAMYNUS_UI_AUDIT_SCULPT = '1'
$env:LAMYNUS_UI_AUDIT_SCULPT_MASK = '1'
target/debug/lamynus.exe --ui-audit build/standalone-validation/ui-artifacts/sculpt-mask-recheck
```

Nhật ký cục bộ nằm trong [cargo build](../../build/logs/cargo-20261226-101232-675943-8304.log) và [cargo test](../../build/logs/cargo-20261226-101330-157506-3776.log).

Sau khi thêm Polyline, hai lần thử bị chặn vì RAM trống dưới ngưỡng dự phòng. Khi RAM trống tăng trở lại, cả bảy bộ đều qua với một luồng thử và giữ nguyên giới hạn bộ nhớ. Ca mask_paint_protect_erase_filters_and_archive kiểm tra hai cách khép Polyline, sửa điểm bằng Backspace, hủy bằng Esc và so sánh từng trọng số với Box có cùng bốn góc. Chỉ tạo một bước Undo khi khép vùng có thay đổi. Ca mask_regions_cover_only_visible_skin_unless_through_is_selected kiểm tra cả bốn kiểu vùng với hai lớp lưới.

Lần chạy nền đầu tiên mở đúng công cụ nhưng không tô được đỉnh nào. Sau khi cấp tiêu điểm cho chuỗi sự kiện thử, [ảnh chụp](../../build/standalone-validation/ui-artifacts/sculpt-mask-polyline-20261226/workspace.png) và [biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-mask-polyline-20261226/ui-receipt.json) trên NVIDIA GeForce RTX 3060, Vulkan, cho thấy đường Mask tối trên quả cầu 612 tam giác trong Perspective. Có 15 đỉnh được bảo vệ và 3 bước Undo gồm tạo cầu, sao chép Mesh và tô Mask. Ảnh ghi thao tác Freehand bằng chuột phát lại tự động, chưa kiểm chứng bằng bút cảm ứng.

SHA-256 của lamynus.exe dùng cho lần chụp là `f87e986c4cd63b6ee88fce97fb28883036be151adfcaba45e5c6291ffe25a12b`.
