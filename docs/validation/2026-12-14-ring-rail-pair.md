# Ring Rail và Outside Ring Rail trong cấu hình Matrix

## Hiệu chỉnh lần hai · vị trí cực trị và hướng tiết diện

Kiểm tra chỉ ở 12, 3, 6 và 9 giờ đã bỏ sót hai chỗ phình bên dưới hông và một chỗ lõm giữa đáy Euro Shank. Hình cũ đối xứng qua mặt phẳng giữa hai vai. Nguyên nhân nằm ở dạng nội suy. Số mũ 1,2 làm thân nở nhanh hơn độ giảm hình chiếu bán kính khi đi khỏi vị trí đo. Công thức mới dùng số mũ 2 và giới hạn độ nở theo độ cong tại hông và đáy. Đường ngoài vẫn giữ phần Euro bo tròn tại hai góc dưới.

Khi Sweep 2 History nhận một lòng tròn và đúng bốn tiết diện gắn vào rail ngoài, mỗi điểm trên đường ngoài được ghép với điểm cùng hướng bán kính trên đường trong. Trước đó, hai điểm tương ứng theo phần trăm chiều dài cung có thể khác góc. Các lệnh Sweep 2 tổng quát tiếp tục ghép theo chiều dài cung.

Đo lại các curve đã lưu tại 32.769 tham số và hai mặt tại 1.025 × 513 tham số. Dùng cùng bốn vị trí gốc và cùng đơn vị mm cho hai bản.

| Đại lượng | Trước | Sau |
|---|---:|---:|
| Hông rộng thêm ngoài vị trí 3 và 9 giờ, mỗi bên | 0,115694 mm | dưới 0,000001 mm |
| Độ nhô thêm hai bên đáy so với 6 giờ | 0,127418 mm | dưới 0,000001 mm |
| Góc lệch lớn nhất của tiết diện so với bán kính | 0,629519° | 0,000094° |
| Đường kính lòng trên biên mặt | 16,919715–16,920030 mm | 16,919993–16,920001 mm |
| Độ dày tại 12 / 3 / 6 / 9 giờ | 2,48 / 2,03 / 1,85 / 2,03 | Giữ nguyên |

Hai mép chung trùng nhau tại mẫu đo. Mặt trên và đáy khác độ dày theo thiết kế, nên cao độ biên ngoài lần lượt là +10,94 và −10,31 mm. Mọi sai số nêu trên là kết quả lấy mẫu.

Bản chạy Windows dùng cargo-20261214-164003-123425-12512.log. Các ca kiểm tra đều đạt, gồm 4 ca trên cặp rail (cargo-20261214-164225-681167-51500.log), 13 ca Sweep (cargo-20261214-164237-113154-51948.log) và 4 ca Tools (cargo-20261214-164326-017671-10924.log). Đã dùng F6 Edit Outside trên bản sao tệp thân để dựng lại hai mặt và giữ bốn recipe Clean.

Kiểm tra bản lắp v2 sau khi lưu bằng MCP. Toàn bộ 137 ID, lớp, vị trí và dữ liệu mở rộng được giữ nguyên. Chỉ Outside Rail và hai mặt Sweep 2 History thay đổi hình học. Bốn recipe Clean, 65 Curve, 70 Brep và 2 Surface. Kiểm thử dựng mới qua menu gvSweep2History cũng đạt sau khi lần lượt đổi độ dày đáy và đường kính trên bản thử. Người dùng duyệt thêm kiểm tra cực trị và độ thẳng theo bán kính vào lamynus-command-selection. Hai bản SKILL.md đã xác thực và trùng khớp.

## Kết quả lần đầu ngày 14-12-2026

Dựng cặp mới bằng Builder Ring Rail và Builder Outside Ring Rail. Dùng đường kính trực tiếp để giữ Ø16,92 mm. Tại CenterX 4 mm, trục đối xứng của Oval nằm ở X 4 mm. Khi bật Lock, Oval và Bypass Taper đều cho 2,03 mm tại 3 và 9 giờ. Hình học được đo từ spline đã lưu tại các tia đi qua tâm đường trong. Cực trị X của Euro Shank lệch khỏi hai tia ngang vì phần đáy nở. Hệ số nội suy giữa bốn vị trí đo là lựa chọn của LAMYNUS.

* Cả bảy preset dùng chung mã tạo curve NURBS bậc ba và bốn tay nắm. Bốn đoạn nội suy có tiếp tuyến chung và tách phép giải tại các vị trí đo. Lock bật giữ phần dưới khi đổi TopThickness. Khi Lock tắt, biến thiên của đỉnh có ảnh hưởng đến hông. Đường mẫu tự lưu phải kín, nằm trong mặt phẳng Front và có một giao điểm trên mỗi tia lấy mẫu. Dùng Library hoặc OutsideProfile=tên. Chọn Use preset để trở lại công thức. Tệp lưu bản sao thông số và đường mẫu.
* Khi bật ghi và cập nhật History, chọn rail trong hoặc dùng rail hiện hành. Replace Yes từ Ø16,92 sang Ø18 giữ ID và dịch đỉnh ngoài từ 10,94 lên 11,48 mm. Undo và Redo phục hồi cặp. Sau khi mở lại, F6 Edit Outside với TopThickness=3.36 cho đỉnh 12,36 mm. Cửa sổ chỉnh sửa và CMD dùng cùng tham số. Các tệp Offset cũ vẫn dùng offset. Đường độc lập cũ không tự gán nguồn.
* Với thân bốn vị trí, chọn rail trong, rail ngoài, sau đó bốn nửa tiết diện mở theo chiều trong ra ngoài. Dùng Sweep 2 History (LAMYNUS-SURFACE-104), Closed=Yes và Flip=No. Lặp lại cho phía đối diện. Mỗi mặt liên kết với sáu curve. Thử lưu và mở lại 14 curve và hai mặt, sửa BottomThickness thành 2,15 mm, Undo, rồi sửa đường kính thành 18 mm. Mỗi lần chỉnh tăng đúng một revision cho mỗi mặt. Cả bốn recipe đều Clean. Nửa tiết diện gốc được giữ nguyên để chỉnh lại. Bản sao dùng để tính mặt tự khớp theo hai rail. Các lệnh Sweep 2 thường, Slash, Flip và bố cục khác giữ đường xử lý cũ.
* Bản thử trên Windows sử dụng target/debug và một profile Matrix riêng. MCP headless nhận kết quả worker khi đọc trạng thái. Khi còn đang tính, không ghi bản cũ vào tệp. Hai mặt 79 × 17 điểm điều khiển trước đây hiển thị thành 11 cạnh quanh vòng. Ảnh kiểm tra LAMYNUS sau thay đổi lấy 129 × 25 mẫu trên mỗi mặt để hiển thị. Mô hình lưu curve và surface.
* Phạm vi kiểm chứng gồm trình điều khiển, menu, F6 qua dispatch, tệp và kết xuất bốn góc. Còn cần thao tác chuột thật trên các tay nắm và kiểm tra thêm biên dạng tùy chỉnh. Các phép đo này không xác nhận toàn bộ preset trùng công thức Matrix thương mại, không chứng nhận gia công hay đúc.

### Kiểm tra kích thước từ dữ liệu tệp

Đánh giá hai mặt hữu tỉ bằng B-spline theo hai hướng ở 1.025 × 513 tham số. Đường kính tại biên trong dao động từ 16,919715 đến 16,920030 mm. Hai nửa khớp tại các điểm biên được lấy mẫu. Tiết diện đỉnh, hông và đáy lần lượt rộng × dày 1,62 × 2,48 mm, 2,10 × 2,03 mm và 3,05 × 1,85 mm. Đây là kiểm tra lấy mẫu, không phải chứng nhận solid kín.

Lệnh CMD gvOutsideRingRail dùng rail hiện hành tại X = 4 khi không chọn đối tượng. Thử No cho ba đối tượng gồm cặp cũ và rail trong mới. Cancel giữ nguyên số đối tượng. Đổi đỉnh Smooth từ 2,48 lên 4,48 mm khi Lock bật cho chênh lệch cực đại bằng 0 trên 4.097 điểm nửa dưới. Tắt Lock tăng độ dày hai hông từ 2,0624 lên 2,3024 mm.

### Kiểm thử Rust

| Nhóm | Kết quả | Log trong build/logs |
|---|---|---|
| BuilderSession và producers | 15 + 15 đạt | cargo-20261214-135424-308070-2896.log |
| Add-on Tools | 22 đạt | cargo-20261214-140503-877605-47824.log |
| Builder panel | 10 đạt trước khi chạy nhóm F6 | cargo-20261214-140946-131447-20204.log |
| F6 và ring_tools | 40 + 12 đạt khi chạy lại với stack 16 MiB | cargo-20261214-141118-521704-53220.log |
| Cặp rail, thư viện, Undo và Sweep 2 History | 3 đạt | cargo-20261214-141821-277646-17784.log |
| Scene và surface_broad_phase | 51 + 7 đạt | cargo-20261214-142312-262125-27464.log |
| Sweep 2 History trên nhẫn và hồi quy nhóm surface | 1 + 11 đạt | cargo-20261214-142400-120432-29212.log |

Các lượt trên chạy ở các bước khác nhau. Một số ca được chạy nhiều lần. Không cộng thành số ca duy nhất.

### Danh mục MCP

Cầu nối Python hiện có đọc thêm mục con Sweep 2 History trong menu Surface. Tên lệnh gvSweep2History ánh xạ đến LAMYNUS-SURFACE-104. Sweep2 vẫn trỏ đến SurfaceSweepSweep2Rails. Cầu nối chỉ khai báo metadata và chuyển lời gọi. Hình học và cập nhật tài liệu nằm trong Rust. Ba kiểm thử danh mục, giới hạn đầu vào và phản hồi một lần đều đạt. Khởi tạo danh mục mới, chạy lại cả hai nửa thân qua menu gvSweep2History, mở lại, F6 sửa đáy và sửa ni đều đạt. Tiến trình cầu nối nạp trước khi sửa cần kết nối lại để nhận mục mới.

### Lưu và mở thân có ổ đá

Khi Pipe được dùng ở chế độ Multiple với hai bán kính, chương trình đã tạo các khối nhưng chưa giữ chứng cứ topology để ghi tệp. Mỗi ứng viên nay đi qua cùng hàm xác nhận nguồn BRep như Pipe đơn. Sau commit, LAMYNUS giữ chứng cứ cho từng ID. Không bỏ kiểm tra nguồn khi Save. Trong bản chạy, cần build cả hai worker của kernel, đặt DLL phụ thuộc cạnh chúng và nhúng SHA-256 của từng worker vào ứng dụng như trong tools/build_lamynus_with_brep_worker.ps1.

* Kiểm tra chấp nhận nguồn cho hai Pipe, Undo rồi Redo đạt ở cargo-20261214-143909-770057-52592.log. Bản thử lưu vòng đỡ, hai Pipe từ Line và một đá BRep. Bản có ổ đá riêng lưu 38 đối tượng.
* Kiểm tra alias và menu gốc đạt ở cargo-20261214-144201-092975-43992.log. Chạy lại core và Tools đạt 30 và 22 ở cargo-20261214-143813-745115-35876.log và cargo-20261214-143820-492329-47544.log.
* Worker build ở cargo-20261214-143432-474397-42708.log. Host Windows debug kèm thông tin worker ở cargo-20261214-143546-317504-11900.log. Đường xử lý Multiple có thêm trạm trung gian, Thick và các dạng Chain chưa được xác nhận trong lần kiểm tra này.

Bản lắp cục bộ đã lưu và kết xuất bằng LAMYNUS --render-4. Tệp 10.617.990 byte có 65 Curve, 2 Surface và 70 Brep. Cả bốn recipe vẫn Clean. Dữ liệu hình học của 16 đối tượng ban đầu trùng với bản thân riêng. Trong 70 khối có 51 Pipe và 19 đá. Các phần này không tự di chuyển khi đổi ni. Chưa thực hiện U-cut hay xác minh tính sẵn sàng cho sản xuất. Các tệp thiết kế riêng nằm trong thư mục build cục bộ, ngoài mã nguồn công khai.

## Đối chiếu trước khi sửa trên bản release cũ

Ngày 14-12-2026. Kiểm tra hành vi qua menu MCP trên Controller headless của bản release cục bộ, theo fixture trong `tools/test_lamynus_live_menu.py`. Đối chiếu Matrix 8 Book 1 trang PDF 87–88, 184–186 và Book 2 trang PDF 134–140. Không thay đổi tài liệu người dùng.

## Cách kiểm

Mỗi trường hợp dùng tài liệu trống có add-on Matrix. Gọi `BuilderRingRail`, chọn ID đường trong, gọi `BuilderOutsideRingRail` và xác nhận. Mặc định cho phép đo này là đường kính 16,92 mm tại gốc, TopThickness 2,48, SideThickness 2,03, BottomThickness 1,85 mm và Lock bật. Đọc đường tròn, NURBS và History từ tệp tạm sau Save As. Tìm giao đường ngoài với tia tại góc cần đo trong XZ và trừ bán kính lòng đối với các ca đồng tâm. Không dùng bề rộng hộp bao để đo tại 3 và 9 giờ.

| Ca | Quan sát |
|---|---|
| US 6,5 và đường kính nhập trực tiếp | Lần lượt Ø16,91 và Ø16,92 mm. Đây là khác biệt đầu vào và bảng ni. Manual không cung cấp chuẩn số đủ để quy lỗi bảng ni. |
| Smooth, CenterX 4 mm | Tâm đường tròn ở X = 4. Biên ngoài vẫn đối xứng quanh X = 0. Xem `addons/tools/src/lib.rs`, hàm `rail_radius` và `addons/tools/src/profiles.rs`, hàm `outside_rail`. |
| Smooth, tăng TopThickness từ 2,48 lên 4,48 | Lock bật giữ 2,03 tại hai hông, 1,94 tại 4 giờ 30 và 7 giờ 30, 1,85 tại 6 giờ. Lock tắt đổi hông từ 2,0624 lên 2,3024. Chỉ xác nhận các điểm đã đo. |
| Oval, Lock bật | Hai hông đều 1,7864 mm. Nhánh oval dùng hệ số 0,88 cho SideThickness. |
| Euro Shank, Lock bật | Hai hông 2,03 mm, đáy giữa 1,85 mm, tại 4 giờ 30 và 7 giờ 30 là 2,9575 mm. Phần nở theo công thức của LAMYNUS. Sách không xác định công thức preset này. |
| Euro Shank, gọi lại Ring Rail Ø18,00 và chọn Yes | Vẫn có hai đối tượng. Đường trong đổi, dữ liệu hình học đường ngoài giữ nguyên. History trong tệp đã lưu chỉ có RingRail. |

Manual mô tả chọn đường ngoài rồi vào F6 để chỉnh lại, và phân biệt Sweep 2 với Sweep 2 History. Kết quả Replace là phép thử liên kết trong LAMYNUS. Không suy ra mọi lệnh Sweep bắt buộc tự cập nhật. Chưa kiểm F6, nhập CMD trực tiếp, thao tác tay nắm, Preview, Undo/Redo hay phục hồi sau mở lại trên desktop trong đợt này.
