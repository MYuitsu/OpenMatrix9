# Sculpt · Thư viện cọ, nhóm lưới và mặt NURBS từ lưới chữ nhật

## Cách dùng

1. Mở **Art → Sculpt** hoặc nhập `Sculpt`. Chọn **Pinned** để thu gọn hoặc **Library** để xem thư viện. Gõ tên tiếng Anh hoặc từ khóa tiếng Việt, ví dụ `xoan`. Chọn cọ rồi bấm **Pin brush**. LAMYNUS lưu danh sách ghim và kiểu bảng trong `.lamynus/settings/sculpt.json` khi dùng thư mục thiết lập của bản nguồn.
2. Chọn trước các lưới nếu muốn sửa nhóm. **Single** giữ một lưới. Khi có nhiều ứng viên, nét đầu xác định lưới. **Pick another mesh** chỉ chuyển đích, Esc giữ đích cũ. **Group** khóa danh sách lưới phù hợp tại lúc vào Sculpt. Kiểm số lưới và số bị bỏ qua. Nét phải bắt đầu trên lưới trong nhóm.
3. Chọn **Free** để đi theo lưới phía trước tại từng mẫu nét, **Sync** để lặp nét trong hệ trục từng lưới hoặc **Radial** để xoay quanh trục thế giới. Chuyển chế độ giữa hai nét. Esc trước khi nhả hủy cả nét. Undo và Redo tác động đến toàn bộ thay đổi của nét.
4. Bấm mặt CAD rồi **Create mesh copy**. Với lưới đơn dạng bảng chữ nhật ở cấp cao nhất, mở **Grid to NURBS**, chọn dung sai, bấm **Check grid** rồi kiểm số điểm điều khiển và ô có giới hạn sai lệch lớn nhất. **Cancel check** bỏ kết quả kiểm tra. Chỉ khi đạt dung sai mới có nút **Create NURBS copy**. Mỗi lần tạo bản sao giữ hình học nguồn và ẩn nó trong cùng giao dịch.

## Phạm vi thực thi

[Danh mục Rust](../../crates/lamynus-app/src/sculpt_catalog.rs) chứa 64 tên Mesh, 12 Curves và 9 Grease Pencil theo danh sách tham chiếu Blender 5.3 của kế hoạch. Các mục thiếu thuật toán có trạng thái vô hiệu hóa. CMD và bảng cọ dùng cùng bộ xử lý hiện có của LAMYNUS. Ví dụ `SculptDraw` và `SculptBrush` cùng chọn Draw. Các cọ mới là thuật toán Rust của LAMYNUS, chưa kiểm tương đương toàn bộ tùy chọn và kết quả Blender.

| Nhóm | Các cọ có xử lý hình học |
| --- | --- |
| Tạo khối | Draw, Draw Sharp, Clay, Clay Strips, Clay Thumb, Layer, Inflate/Deflate, Blob, Crease Polish, Crease Sharp |
| Bề mặt | Smooth, Flatten/Contrast, Plateau, Fill/Deepen, Scrape/Fill, Trim, Scrape Multiplane |
| Biến dạng | Pinch/Magnify, Grab, Grab 2D, Grab Silhouette, Elastic Grab, Elastic Snake Hook, Snake Hook, Pull, Thumb, Nudge, Twist, Relax Slide, Relax Pinch |

[Stroke](../../crates/lamynus-scene/src/sculpt.rs) tính vùng liên thông từ giao điểm tia với tam giác. Grab 2D dùng khoảng cách chiếu và vẫn bảo vệ mặt sau. Layer tham chiếu bề mặt đầu nét ở cấu trúc cố định. Elastic Grab và Elastic Snake Hook dùng trường Kelvinlet có điều chuẩn và giảm lực trong bán kính cọ. Scrape Multiplane dùng góc nghiêng cố định 30° mỗi bên. Chưa có chế độ xuyên mặt, lưu mốc Layer giữa nhiều nét hoặc tự khớp góc hai mặt.

## Đo nhóm

[Ánh xạ](../../crates/lamynus-scene/src/sculpt/group.rs) biến đổi camera để phát lại cùng vị trí và khoảng cách mẫu trên từng thành viên. **Proportional** mặc định dùng tỷ lệ cạnh dài nhất của hộp bao theo trục cục bộ sau biến đổi. **Same mm** dùng hệ số 1. Tâm là tâm hộp bao, hệ trục phải trực giao thuận. Phép thử quay 90° và dịch tâm kiểm hai đầu đoạn 5 mm trên mặt phẳng 10, 15 và 20 mm trong cả hai kiểu chiếu. Độ cao sau nhiều lần đắp có thể khác giữa các mật độ lưới.

Radial lấy góc gần nhất theo số phần chia, một lần mỗi thành viên. Cánh lệch bán kính không được tự dời về vòng. Đang giới hạn một góc trên mỗi thành viên. Free chỉ so độ sâu giữa các lưới trong nhóm. Cọ giữ điểm đầu tiếp tục kéo lưới đã bắt. [Giao dịch](../../crates/lamynus-app/src/session/sculpt/group.rs) kiểm lại phiên bản nguồn trước khi công bố. Chỉ dùng các lưới độc lập có thể sửa, hiện, mở khóa, không có Dyntopo và ở mức cao nhất. Không tự chuyển CAD trong nhóm.

## Giới hạn sai lệch Mesh → NURBS

[Bộ dựng lưới](../../crates/lamynus-core/src/sculpt_grid.rs) lan truyền tọa độ nguyên qua cạnh chung của các tứ giác hoặc cặp tam giác có thứ tự phù hợp. Kiểm đủ ô, liên thông, hướng và ánh xạ một đỉnh cho một vị trí. Phép chiếu bảo thủ yêu cầu hai hướng lưới nằm trong hai miền góc tách biệt để loại nếp gập. Có thể từ chối cả những lưới hợp lệ nhưng quá xiên. Giới hạn 65.536 điểm điều khiển.

Mặt mới có bậc (1,1), trọng số 1, nút kẹp đều và mỗi đỉnh làm một điểm điều khiển. Trong mỗi ô với bốn đỉnh tuần tự a, b, c, d theo tọa độ thế giới, chênh lệch giữa nội suy song tuyến tính và hai tam giác ở cùng UV bằng một bội của a − b + c − d. Trị tuyệt đối hệ số tối đa 1/4 với cả hai đường chéo. Lấy giá trị lớn nhất của ‖a − b + c − d‖/4 trên toàn bộ ô để chặn khoảng cách hai chiều theo mm. Giá trị này có thể lớn hơn sai lệch thực. LAMYNUS tính lại trước khi ghi. Mốc mặc định 0,01 mm, có các mức 0,05, 0,005, 0,001 mm và nhập số.

Giới hạn áp dụng cho lưới đang sửa và mặt mới. Sai lệch do lấy mẫu từ CAD gốc chưa được đo. Mặt NURBS mở không tuần hoàn được lấy mẫu 33 đến 129 điểm mỗi chiều. Trường hợp đường nối trùng, cực co hoặc BRep tiếp tục dùng đường tạo lưới hiển thị có hàn đỉnh. Màu đỉnh, UV và dữ liệu Multires ở lại trên lưới nguồn. Không chứng nhận khối kín, độ trơn giữa các ô hay các phép Boolean.

## Kiểm chứng Windows ngày 24-12-2026

Đã dựng `target/debug/lamynus.exe` bằng `python tools/cargo_logged.py build -p lamynus-app --bin lamynus -j 2 --config 'profile.dev.package.lamynus-app.codegen-units=256'`. Nhật ký cục bộ `build/logs/cargo-20261224-140214-080637-46544.log`. SHA-256 tại lần chụp là `2e5a1555a49e6876d1861e1db849b6b3daa412bc33f987fc4953545c54cf8424`.

Chạy lại bằng `python tools/cargo_logged.py test -p lamynus-core --test sculpt_grid -p lamynus-app -p lamynus-scene --test sculpt_group --test sculpt_workspace --test viewport_layout -j 2 --config 'profile.test.package.lamynus-app.codegen-units=256'`. Nhật ký cục bộ `build/logs/cargo-20261224-140308-951602-19140.log`.

| Bộ thử | Qua | Bằng chứng |
| --- | ---: | --- |
| [sculpt_workspace](../../crates/lamynus-app/tests/sculpt_workspace.rs) | 18 | 30 cọ tạo kết quả khác nhau trên da trước, bảo toàn da sau và màu, Undo, Redo và lưu mở. Tìm và ghim qua lần khởi động sau. Hai lưới chọn cùng một điểm đánh dấu và một lưới ngoài nhóm. Hủy và hoàn tác từng chế độ. |
| [viewport_layout](../../crates/lamynus-app/tests/viewport_layout.rs) | 3 | Camera, tối đa hóa view và trục lưới. |
| [sculpt_group](../../crates/lamynus-scene/tests/sculpt_group.rs) | 2 | Đo tọa độ hai đầu nét trên ba kích thước, hai kiểu chiếu và 12 góc xuyên tâm với thành viên lệch vòng. |
| [sculpt_grid](../../crates/lamynus-core/tests/sculpt_grid.rs) | 3 | Đổi thứ tự ô, đo dưới phép tỷ lệ, sửa điểm điều khiển, từ chối lỗ, nếp gập, mặt trùng, cặp tam giác ngược và đỉnh rời. |

Ca UI từ mặt phẳng CAD tạo 1.024 tứ giác, áp cọ, yêu cầu kiểm lại sau khi nguồn thay đổi, đối chiếu cả 1.089 điểm điều khiển với lưới đã sửa, mở lại và hoàn tác về CAD ban đầu. Ca yên ngựa có giới hạn 0,02 mm bị chặn tại 0,01 mm và chỉ được tạo sau khi nâng lên 0,05 mm.

Đặt `LAMYNUS_UI_AUDIT_SCULPT=1` rồi chạy `target/debug/lamynus.exe --ui-audit build/standalone-validation/ui-artifacts/sculpt-group-grid-20261224`. [Ảnh 1600 × 1000](../../build/standalone-validation/ui-artifacts/sculpt-group-grid-20261224/workspace.png) và [biên nhận](../../build/standalone-validation/ui-artifacts/sculpt-group-grid-20261224/ui-receipt.json) ghi nhận bảng Pinned, một viewport Perspective trên Vulkan RTX 3060, thanh chính Matrix đã ẩn. Ảnh chỉ kiểm bố cục khi vào Sculpt. Các phép thử nhóm và chuyển đổi dùng sự kiện egui cùng dữ liệu hình học. Chưa đo độ trễ GPU khi quét nhiều đối tượng.

## Đồng bộ quy tắc đã duyệt

Ngày 24-12-2026, người dùng đồng ý ghi quy tắc chọn đích, nhóm, Sync và Grid to NURBS vào `lamynus-feature-port`. Hai bản SKILL.md của dự án và Codex khớp SHA-256 `9e48a1552aa322797bad65b93874cf2956956ef40595c4fe2a1cc3bda29661ed`. Cả hai qua quick_validate. Tuyến standalone-foundation tra đủ sáu tài liệu. Kiểm tra toàn bộ chỉ mục skill đạt 9/10. Ca test_all_required_stage_documents_exist báo thiếu hai mục đã tồn tại trong kho là lamynus-command-selection và lamynus-ring-from-image ở stages.json. Không thay đổi hai skill đó hay bộ định tuyến chung.

## Phần tiếp theo

Đối chiếu từng cọ theo bản 5.3, bổ sung mặt nạ, Face Sets, công cụ màu, vải và các chế độ biến dạng còn thiếu. Cần bổ sung Curves và Grease Pencil, luồng nhập và sửa lưới theo từng định dạng, thử bút thật, kiểm tra tải lớn và đo độ trễ nhóm. Với lưới tam giác tự do cần phân vùng, khớp mặt bậc cao, đo hai chiều, bản đồ sai lệch và kiểm các đường nối. Trạng thái ClayEmboss riêng của LAMYNUS-L3-09-14-003 vẫn một phần.
