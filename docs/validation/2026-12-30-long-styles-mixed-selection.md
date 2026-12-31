# Tên mẫu dài, chọn nhiều đối tượng và Reset chấu

Ngày 30/12/2026. Xem thêm [lượt trước về thư viện Builder và chọn đối tượng](2026-12-30-builder-styles-and-selection.md) và [phạm vi menu đã đối chiếu](2026-12-30-command-routes.md). Lượt này tiếp tục kiểm tra sau khi chọn nguồn. Các con số dưới đây tách kiểm tra hình học, thao tác trên cửa sổ Windows và bấm nút trong khung giao diện thử.

## Tên mẫu trong Styles

Trong [Signet](../../addons/matrix/addon/commands/Builder/BuilderSignet.md), dùng hai mẫu có tên tiếng Việt dài, cùng tiền tố, kết thúc bằng “11 mm” và “8 mm”. Thuộc tính tương ứng là `sg_top_width`. Trên Windows, tài liệu thử có 32 mẫu Signet, gồm 27 mẫu được đánh số. Cửa sổ LAMYNUS debug rộng 1600 px, cao 1000 px.

- Trước khi sửa, mở Signet từ CMD, tăng phóng giao diện lên 150%, mở Styles và cuộn danh sách đến cuối. Bảng trải gần hết cửa sổ. Tăng lên 200% làm mất phần tên phân biệt hai mẫu. Esc đóng danh sách và giữ lệnh. Bài kiểm tra egui ở 200% đo cạnh phải tên ở 832, vượt vùng cắt 800 điểm logic, xem `cargo-20261230-211056-241903-13340.log`.
- Đã giới hạn chiều rộng theo cửa sổ, tối đa 288 điểm cho nội dung. Tên dài xuống dòng trong cùng một nút. Di chuột trên ô tên để đọc toàn bộ. Danh sách dùng chung trong Signet, Eternity và Knot.
- Trên Windows sau khi sửa xuống dòng, bấm Builder ô 2, tăng từ 100% qua 150% đến 200%. Cuộn bảng trái rồi cuộn danh sách Open. Đọc được cả hai đuôi tên. Bấm vào phần “11 mm” rồi Start. Lời nhắc báo đường kính 17,3196 mm, mặt 21,7196 × 11 mm. Xác nhận, đưa giao diện về 100%, Undo rồi mở từ Icon History. Bấm vào đuôi “8 mm” ở cuối danh sách cho mặt 21,7196 × 8 mm. Sau Undo, nhập Signet và `Style=` với tên 11 mm qua CMD rồi bấm Start. Kích thước khớp lượt menu. Trước mỗi lần xác nhận có 0 đối tượng và 0 bước Undo. Sau mỗi lần có 1 lưới 5.120 đỉnh, 10.240 mặt và 1 bước Undo. Đã hoàn tác cả ba lần.
- Bài `signet_style_long_names` mở liên tiếp mẫu 11 rồi 8 mm qua cả ba đường, đo chiều rộng lưới sau xác nhận với sai số 0,05 mm. Lần chạy đầu ở 125% và 150% cho thấy mép dưới dòng cuối vượt vùng cắt lần lượt 0,2 và 0,3 điểm. Đã thêm đệm 1 điểm ở cả hai đầu danh sách.

## Hình học và thứ tự chọn

Dùng đường từ (0, 0, 0) tới (2, 3, 4) và một điểm ở (−3, 2, 1). Tắt bắt điểm và chọn lần lượt sau khi mở lệnh. Dùng phím Enter hoặc bấm phải để kết thúc chọn. Với CMD, bộ thử chọn theo ID. Với Menu và Icon History, bộ thử bấm đối tượng trong Looking Down và bấm tùy chọn. Icon History dùng mục thật sinh ra từ lần chạy menu, sau Undo.

[Rotate3D](../../addons/matrix/addon/commands/Transform/TransformRotate3D.md) từng dùng lần chọn thứ hai làm điểm đầu trục. Bật Copy sau khi chọn gốc và nhập 90 dẫn tới lỗi `Not an angle: 90`. Đã sửa bước nhận nguồn chung của Rotate3D, [ArrayPolar](../../addons/matrix/addon/commands/Transform/TransformArrayPolar.md), [ArrayLinear](../../addons/matrix/addon/commands/Transform/TransformArrayArrayLinear.md) và [Array](../../addons/matrix/addon/commands/Transform/TransformArrayRectangular.md). Nếu có sẵn lựa chọn khi mở lệnh thì chuyển sang bước kế tiếp ngay. Luồng biểu tượng Move vẫn như cũ.

| Lệnh | Thao tác | Đầu cuối đường | Điểm |
| --- | --- | --- | --- |
| ScaleNU | Copy, hệ số 2, 3, 0,5 | (4, 9, 2) | (−6, 6, 0,5) |
| Orient, Orient3Pt | Tắt Copy, bật Scale | (−2, 4, 8) | (0, −6, 2) |
| Rotate3D | Copy, trục X, 90° | (2, −4, 3) | (−3, −1, 2) |
| ArrayPolar | 2 phần tử, góc phủ 360° | (−2, −3, 4) | (3, −2, 1) |
| ArrayLinear | 2 phần tử, bước (3, −1, 0) | (5, 2, 4) | (0, 1, 1) |
| Array | 2 × 1 × 1, bước 3, 5, 7 | (5, 3, 4) | (0, 2, 1) |
| ScaleByPlane | Copy, hệ số 2 | (4, 6, 4) | (−6, 4, 1) |
| Shear | Copy, góc 45° | (5, 3, 4) | (−1, 2, 1) |
| MoveUVN | Copy, tịnh tiến (1, −2, 3) | (3, 1, 7) | (−2, 0, 4) |

Kiểm cả hai đầu đoạn thẳng và điểm với dung sai 0,001. Hai lệnh Orient thay đổi đúng hai đối tượng. Tám lệnh còn lại giữ nguyên hai nguồn và tạo hai bản sao. Kiểm không có thay đổi tài liệu trong bước đổi tùy chọn, sau xác nhận có một bước Undo. Lỗi Rotate3D được ghi ở `cargo-20261230-211439-994176-41572.log`. Ca Array được điều chỉnh để nhập đủ cả ba khoảng cách như lời nhắc yêu cầu. Cả 30 lượt đã đạt ở `cargo-20261230-212205-505578-16196.log`.

Trên Windows, tạo đúng đoạn thẳng và điểm nêu trên bằng Line và Point. Mở Transform ô 7. Bấm vào đoạn tại (635, 314), rồi bấm điểm tại (592, 309) trong Looking Down. Bấm phải. LAMYNUS báo chọn đủ Line, Point và hỏi đầu trục. Nhập gốc, bấm Copy, nhập (2, 0, 0) và 90. Sau Undo, bấm mục Rotate3D trong History với hai nguồn đã chọn sẵn. Bật Copy trước khi nhập hai điểm. Undo lần nữa, nhập Rotate3D và dùng `Copy=Yes` giữa hai điểm qua CMD. Mỗi lượt có 4 đối tượng, bộ đếm Undo tăng từ 2 lên 3. Tính tọa độ thế giới từ hình học và ma trận đặt của từng đối tượng trong `rotate-menu.json`, `rotate-history.json` và `rotate-cmd.json`. Cả ba khớp bốn bộ tọa độ nêu trên tới 8 chữ số thập phân.

## Prong Builder

Theo [hướng dẫn Prong Builder](../../addons/matrix/addon/commands/Settings/BuilderProngAdder.md), một viên đá phù hợp với Gem North. Gem Flow cần hướng của hàng đá. Từ lựa chọn một viên, chỉnh Diameter thành 0,6 rồi Reset từng trả lỗi `Invalid("prong gem row")` do khôi phục Gem Flow, xem `cargo-20261230-212347-639969-42528.log`.

Đã dùng cùng quy tắc chọn mặc định khi mở lệnh, bấm chọn, nạp lựa chọn và Reset. Một viên dùng Gem North. Khi thêm viên thứ hai, chế độ tự động chuyển sang Gem Flow. Nếu người dùng đã chọn chế độ thì giữ chế độ đó tới khi Reset. Bấm lại cùng một viên không nhân đôi nguồn. Kiểm 4 chấu sau Reset, đường kính 1 mm, đáy −0,5 mm, đỉnh 1 mm và hoàn tác một lần. Với hai viên và Gem North tường minh, kiểm đủ 8 chấu.

Trên Windows, tạo viên Round Diamond Cut 2 mm với `BRep=Off`. Mở Setting ô 6 rồi bấm đá trong Looking Down. Khi chọn một viên, bảng chuyển sang Gem North và có 4 chấu. Đường kính 0,6 mm cho thể tích xem trước 1,677 mm³. Sau Reset có 4 chấu đường kính 1 mm, tổng thể tích 4,659 mm³. Trong lần này hàng biểu tượng có 7 cột cố định đã đẩy ô kích thước ra khỏi mép phải bảng. Đã đổi sang bố trí theo chiều rộng.

Mở lại từ CMD sau khi sửa hàng biểu tượng. Cả hai ô đường kính hiện đủ 0,60 mm, 14 kiểu hiện thành ba hàng 5, 5 và 4 ở bảng rộng 340 px. Bấm Reset rồi Enter, Undo, chọn đá và bấm Icon History. Chọn kiểu cuối “6 Prongs 90 Degrees” ở hàng thứ ba, xem trước 6 chấu, bấm Reset và xác nhận. Hai lượt đều cho 4 chấu đường kính và chiều cao 1 mm, độ hạ 0,5 mm với các góc −19,471°, 19,471°, 160,529° và 199,471°. Sau Undo, bấm lại từ menu và nhập trực tiếp 0,6 mm vào ô Large Prong Diameter. Enter tạo đủ 4 chấu 0,6 mm. Đối chiếu dữ liệu chấu trong `prong-menu-first.json`, `prong-cmd.json`, `prong-history.json` và `prong-menu.json`. Đã hoàn tác về tài liệu trống.

Kiểm riêng ở 200% phát hiện đơn vị “mm” của ô đường kính vượt vùng cắt 4 điểm. egui vẽ số và đơn vị riêng, xem các tệp `cargo-20261230-214900-652527-32004.log` và `cargo-20261230-215106-144615-22340.log`. Bài kiểm đối chiếu vị trí từng nhãn, số và đơn vị trên cùng hàng. Bảng hẹp dùng chiều rộng hiển thị thực, cho các hàng nút xuống dòng và dùng chung vùng cuộn dọc của bảng công cụ. Lời nhắc sau khi chọn sẵn đá hoặc chấu không lặp lại dãy tùy chọn đã có trên CMD.

## Nhật ký và giới hạn

- Tất cả nhật ký được nêu nằm trong `build/logs`. Các tệp JSON đọc trạng thái Windows ở `lamynus-options-20261230-2107`. Ảnh cửa sổ được kiểm trực tiếp trong phiên. Các tệp thử và lịch sử người dùng được tách riêng. Không cập nhật bản release.
- Điều khiển chuột và bàn phím trên ứng dụng Windows đang chạy bằng SendInput. Kiểm phóng giao diện trong LAMYNUS. Không đổi mức DPI Windows, không thử kéo qua hai màn hình và chưa kiểm trên thiết bị chuột vật lý. LAMYNUS Live chỉ đọc trạng thái trong các bước đối chiếu.
- Lượt sàng lọc ở 125% trong `menu-dpi-selected125-20261230-211328.log` có 21 nhóm đạt. Trong đó 11 nút SubD Bezel nằm ở ô 3 của Setting đã được bộ thử tự động gọi nhầm. Loại các nút này và các lần lặp khỏi thống kê. Trong `menu-dpi-remaining200-20261230-211506.log`, 24 nhóm đạt và một ca trùng tìm nút phụ ở Head, Bezel báo không có nút. Sau đó lọc mã TSClay cả trên các trang khác. Không mở menu SubD, Art hay Render trên Windows.
- Bản host dùng trong lượt quét đầy đủ đã có sửa Reset cho lựa chọn một viên. Ca riêng sau đó kiểm thêm cách Reset khi đã yêu cầu Flow trước lần bấm viên đầu tiên. Bộ `settings_commands` đạt 45/45 ở `cargo-20261230-212959-528123-6136.log`. Bộ 10 bài gồm thư viện, chọn nguồn, Transform và chấu đạt trong `cargo-20261230-212543-929840-44820.log`.
- Lần thử nạp gói sau một lượt liên kết tĩnh trong `menu-dpi-selectedall200-20261230-212656.log` dừng ở khâu đăng ký vì tệp thiếu hàm ABI. Đã dựng lại thư viện có export trong `cargo-20261230-212718-940375-42744.log`, xác nhận ABI 1 và dùng cùng DLL debug có SHA-256 `81C47F46B9842C0DDD9ED28B4ADAEBC62703CCC15BE14E696EF8AAE4F6FF36B0` cho các lượt sau.
- Các tệp `menu-dpi-finalopts{100,125,150,200}-20261230-*.log` có 10/10 ở 100% và 200%, 9/10 ở 125% và 150%. Chỉ ca tên dài thất bại ở hai mức lẻ. Thêm đệm dưới đã giải quyết mép cuối, sau đó phát hiện mép trên ở History trong `cargo-20261230-213024-567099-39632.log`. Phiên bản cuối thêm đệm cho cả hai mép.
- Phiên bản có đệm cả hai mép đạt hai bài tên mẫu và Reset chấu ở mỗi mức trong `menu-dpi-pad100-20261230-213847.log`, `menu-dpi-pad125-20261230-213838.log`, `menu-dpi-pad150-20261230-213828.log` và `menu-dpi-pad200-20261230-213856.log`. Bộ Transform đạt 7/7 ở `cargo-20261230-213445-542301-9840.log`.
- Bản debug kiểm Windows cho Rotate3D ở `cargo-20261230-213321-599831-28044.log`. Lượt quét ở `menu-dpi-verifiedall200-20261230-212749.log` đạt 45/45 nhóm. Lượt bổ sung ở `cargo-20261230-213305-372994-10188.log` đạt 3 nhóm cùng 1 ca đổi đường kính Prong Editor lên 1,4 mm và kiểm các đối tượng khác giữ nguyên.
- Điều chỉnh các hàng của Prong Builder sau khi kiểm cửa sổ từ `cargo-20261230-214354-251950-33188.log`. Kiểm riêng hai ô đường kính cùng số và đơn vị, khả năng cuộn dọc và Reset ở các mức 100%, 125%, 150%, 200%. Cả ba đường đều đạt ở từng mức trong `menu-dpi-prongvisible100-20261230-215349.log`, `menu-dpi-prongvisible125-20261230-215358.log`, `menu-dpi-prongvisible150-20261230-215407.log` và `menu-dpi-prongvisible200-20261230-215417.log`. Sau sửa, `settings_commands` đạt 45/45 trong `cargo-20261230-215214-548383-36888.log`.
- Sau khi rút gọn lời nhắc, 6 bài liên quan đến chấu và các tùy chọn sau chọn nguồn đạt trong `cargo-20261230-215209-608517-10928.log`. Trên LAMYNUS Windows ở 200% từ `cargo-20261230-215415-383091-40012.log`, cuộn xuống cho thấy Apply và Cancel chồng lên ô chiều cao. Khi cuộn hết, hai nút còn nằm trên Save Style. Bài chỉ đọc hai ô đường kính đã bỏ sót lỗi ở cuối bảng.
- Đã đặt toàn bộ các hàng trong cùng một cột dọc có thể cuộn. Hai lượt đầu `cargo-20261230-220020-155235-33448.log` và `cargo-20261230-220222-312229-46548.log` không tìm được Load Gems. Bài kiểm giờ xét vị trí cuộn sau khi mở lại từ Icon History. Kiểm cuộn lên trên, cuộn xuống cuối, thứ tự Save Style, Apply và Cancel, bấm Apply trong bảng rồi kiểm kích thước chấu. CMD vẫn xác nhận bằng Enter.
- Đổi từ Gem North sang Gem Flow với một viên đã chọn báo `Invalid("prong gem row")` ở `cargo-20261230-220456-501581-7232.log`. CMD và bảng dùng chung hàm cập nhật xem trước. Khi Gem Flow chưa có viên thứ hai, giữ viên đầu tiên, xóa các chấu xem trước của Gem North và chờ chọn tiếp. Nạp một viên trong Gem Flow cũng chờ viên thứ hai. Bấm lại chế độ đang sáng để giữ lựa chọn đó như khi chỉ định Family hoặc Mode trong CMD.
- Lượt `cargo-20261230-220551-737397-44876.log` đạt qua ba đường ở 200% với thao tác chuyển chế độ sau chọn đá, Reset và kiểm vị trí nút cuối bảng. Trong `cargo-20261230-220606-866955-11200.log`, bộ Settings đạt 45/45, gồm nạp một viên trong Flow rồi chọn tiếp viên thứ hai. Bộ `builder_styles` đạt 9/9, gồm kiểm RailProfile có hai mẫu nhẫn không dùng hình thay thế, khóa mẫu đá không tương thích, lưu và nạp lại tệp, lấy thuộc tính đối tượng đang chọn và dùng Style, StyleSave. Đây là kiểm dữ liệu và trạng thái thư viện, chưa xác minh hình thu nhỏ bằng mắt trên Windows.
- Chạy lại bảy bài, mỗi mức phóng đều đạt 7/7 trong `menu-dpi-footer100-20261230-220716.log`, `menu-dpi-footer125-20261230-220726.log`, `menu-dpi-footer150-20261230-220736.log` và `menu-dpi-footer200-20261230-220747.log`. Gồm mẫu Signet, Eternity, Knot, từ chối mẫu sai, Signet với rail chọn sẵn, tên dài và chuyển chế độ Prong Builder.
- Kiểm lại Windows 200% với bản `cargo-20261230-220620-865695-25096.log`. Từ CMD, bấm Gem Flow rồi Gem North với cùng viên 2 mm, thấy số chấu trong bảng chuyển từ 4 xuống 0 rồi trở lại 4. Sau khi cuộn hết, hàng Save Style ở y = 766 px, tổng thể tích ở y = 839 px, Apply và Cancel ở y = 890 px. Bấm Apply tại (998, 891). Sau Undo, mở từ History, bảng giữ vị trí cuộn. Nhập Diameter=0.6, thấy 1,677 mm³, bấm Reset cạnh Styles cho 4,659 mm³ rồi Apply. Sau Undo, mở từ Setting ô 6, tắt Auto Spacing cho ô 1,0 mm, bấm Reset trên CMD trả về tự động rồi Apply. Ba tệp `prong-footer.json`, `prong-footer-history.json`, `prong-footer-menu.json` có dữ liệu từng vị trí chấu giống hệt nhau khi xếp theo góc. Mỗi lần tạo bốn chấu tăng Undo từ 1 lên 2. Khôi phục giao diện 100% và hoàn tác toàn bộ trong `end-final.json`.
- Khi bấm Gem Flow, bảng đã về 0 chấu nhưng Info còn báo 4. Đã cập nhật Info từ cùng dữ liệu xem trước và yêu cầu chọn viên thứ hai khi cần. Bản thử đầu có lỗi kiểu trả về của hàm cập nhật Info, đã sửa. Trong `cargo-20261230-221243-379271-2028.log`, một bài cho ba đường gọi và ba bài Settings đều đạt. Đã đối chiếu thông báo khi đổi họ chấu qua bảng và lời nhắc khi nhập từ CMD trong `menu-dpi-status100-20261230-221414.log`, `menu-dpi-status125-20261230-221424.log`, `menu-dpi-status150-20261230-221434.log` và `menu-dpi-status200-20261230-221444.log`.
- Kiểm Windows lần cuối ở 100% từ `cargo-20261230-221246-634098-17740.log` trên đá Round Diamond Cut 6 mm dạng lưới. Bấm Gem Flow, bảng có 0 chấu, Info báo một viên và CMD yêu cầu chọn viên thứ hai. Tài liệu vẫn chỉ có viên nguồn và một bước Undo trong `flow-wait.json`. Bấm Gem North, Info và bảng cùng báo bốn chấu, 4,659 mm³. Cuộn và bấm Cancel tại (1361, 595), không thêm đối tượng hay Undo trong `prong-cancel.json`. Hoàn tác đá, xác nhận tài liệu trống trong `end-status.json`. Đã đóng cửa sổ thử.
- Chưa kiểm toàn bộ tổ hợp giá trị, mọi thứ tự chọn, thư viện hình thu nhỏ hoặc tất cả lệnh bằng chuột Windows. Các bước Boolean cần đủ hai khối, thao tác nhiều giai đoạn cần đúng nguồn cho từng giai đoạn. Dùng [bảng đối chiếu từng lệnh](2026-12-30-command-routes.md) để xem phạm vi hình học đã kiểm riêng.

## Tùy chọn sau khi chọn nguồn ở 200%

Hai lượt bổ sung và đối chiếu có 3.606 lần bấm bằng egui, mỗi tùy chọn qua Menu, CMD và Icon History. Có 1.171 tổ hợp khác nhau theo nhóm, vị trí, mã lệnh, loại nút và tên trong 210 mã lệnh. Vài lệnh lặp lại với nguồn khác. Một lượt bấm kiểm tra vùng nhận chuột, tên nút nhận sự kiện và phản hồi giữa ba đường gọi. Các nút yêu cầu thêm thao tác có thể giữ nguyên trạng thái, báo thiếu đầu vào hoặc đợi nhập giá trị. Vì vậy số lượt bấm không phải số hình đã dựng thành công.

Chọn điểm trên đường, đường kín, rail, mặt, trụ, khối hoặc đá theo nhóm thử. Mỗi lượt bắt đầu từ một tài liệu thử độc lập và dùng mục History tạo sẵn. Ca kiểm hình học ở trên dùng History phát sinh từ lệnh đã hoàn tất. Với Head và Bezel, kiểm các mục nội tuyến sau khi chọn đá. Bộ dò hàng nút phụ cho hai lệnh này từng trả về rỗng, tạo ra một lỗi giả trong lượt sàng lọc. Đã bỏ ca trùng và giữ kiểm tra hàng nội tuyến. Chọn đường kín cho Custom Gem, chọn chấu đã tạo cho Prong Editor và mặt cho Prong on Surface trong lượt bổ sung.

| Nhóm | Vị trí trong danh sách | Lệnh | Loại | Số mục | Tên trong lần chạy |
| --- | ---: | --- | --- | ---: | --- |
| Builder | 1 | BuilderEternity | Nút | 11 | et_band, et_channel, et_channel_depth, et_culet_to_finger, et_cut, et_edge_profile, et_extra_height, et_material, et_sizes, et_spacing, et_width |
| Builder | 2 | BuilderSignet | Nút | 13 | sg_bottom_cut_angle, sg_bottom_length_scale, sg_bottom_thickness, sg_bottom_width, sg_bottom_width_scale, sg_cut_bottom, sg_edge_profile, sg_mode, sg_shank_thickness, sg_top_length, sg_top_profile, sg_top_thickness, sg_top_width |
| Builder | 5 | TextOnCurve | Nút | 17 | toc_align, toc_angle, toc_bold, toc_both_sides, toc_end_frac, toc_extrusion, toc_facing, toc_font, toc_font_other, toc_height, toc_italic, toc_mirror_x, toc_mirror_y, toc_orientation, toc_spacing, toc_start_frac, toc_text |
| Builder | 6 | BuilderRaised | Nút | 16 | rb_bold, rb_center_text, rb_edge_offset, rb_font, rb_font_other, rb_height, rb_italic, rb_pick_surface, rb_raised_height, rb_ring_size, rb_shank_profile, rb_show_guide, rb_size_system, rb_text, rb_text_profile, rb_width |
| Builder | 7 | BuilderAwardRingBuilder | Nút | 11 | aw_bevel, aw_bevel_height, aw_inner_rail, aw_inner_x, aw_inner_y, aw_inner_z, aw_outer_rail, aw_x, aw_y, aw_z, aw_z_offset |
| Builder | 8 | Builder_Rope | Nút | 6 | rope_cap, rope_ring, rope_spacing, rope_strands, rope_twists, rope_wire |
| Builder | 9 | BuilderJump | Nút | 7 | jr_profile, jr_rail_height, jr_rail_profile, jr_rail_width, jr_shape, jr_width, jr_wire |
| Builder | 10 | BuilderFreeFormKnot | Nút | 8 | ffk_height, ffk_keep_curve, ffk_knot_height, ffk_nurbs, ffk_pass, ffk_show_split, ffk_spacing, ffk_width |
| Builder | 11 | BuilderKnot | Nút | 14 | knot_cap_height, knot_center, knot_columns, knot_corner_angle, knot_corner_scale, knot_cross_cap_height, knot_cross_height, knot_height, knot_nurbs, knot_pass, knot_rows, knot_size_x, knot_size_y, knot_width |
| Builder | 12 | BuilderPatternBuilder | Nút | 9 | pat_auto_split_triangles, pat_mirror, pat_pattern, pat_show_triangles, pat_size, pat_x_repeat, pat_x_scale, pat_y_repeat, pat_y_scale |
| Builder | 13 | BuilderNautilusBuilder | Nút | 7 | nau_amount, nau_chambers, nau_flip, nau_length, nau_mode, nau_rotation, nau_shrink |
| Builder | 14 | BuilderMillWork | Nút | 5 | mw_depth, mw_mode, mw_shape, mw_size, mw_spacing |
| Builder | 15 | BuilderMillArea | Nút | 6 | mla_angle, mla_cross, mla_depth, mla_mode, mla_spacing, mla_width |
| Builder | 16 | BuilderMillWorkC | Nút | 5 | mw_depth, mw_length, mw_mode, mw_size, mw_spacing |
| Builder | 17 | BuilderBailCreator | Nút | 8 | bl_depth, bl_height, bl_pinch, bl_profile, bl_style, bl_thickness, bl_top_width, bl_width |
| Builder | 18 | BuilderGallery | Nút | 11 | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |
| Builder | 20 | BuilderGallery | Nút | 11 | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |
| Curve | 1 | CurvePolylinePolyline | Nội tuyến | 1 | PersistentClose |
| Curve | 2 | CurveLineSingleLine | Nội tuyến | 9 | BothSides, Normal, Angled, Vertical, FourPoint, Bisector, Perpendicular, Tangent, Extension |
| Curve | 3 | CurveFreeFormInterpolatePoints | Nội tuyến | 4 | Degree, Knots, PersistentClose, StartTangent |
| Curve | 4 | CurveRectangleCornertoCorner | Nội tuyến | 4 | 3Point, Vertical, Center, Rounded |
| Curve | 5 | CurveCircleCenterRadius | Nội tuyến | 7 | Deformable, Vertical, 2Point, 3Point, Tangent, AroundCurve, FitPoints |
| Curve | 6 | CurveEllipseFromCenter | Nội tuyến | 6 | Deformable, Vertical, Corner, Diameter, FromFoci, AroundCurve |
| Curve | 7 | CurveArcCenterStartAngle | Nội tuyến | 4 | Deformable, StartPoint, Tangent, Extension |
| Curve | 8 | CurveArcStartEndDirection | Nội tuyến | 4 | Deformable, Center, Tangent, Extension |
| Curve | 9 | OthersCurveRebuild | Nội tuyến | 7 | PointCount, Degree, DeleteInput, CurrentLayer, PreserveTangents, Preview, SelectMasterCurve |
| Curve | 10 | CurveCurveEditToolsRefitToTolerance | Nội tuyến | 4 | DeleteInput, OutputLayer, Degree, FittingTolerance |
| Curve | 11 | CurveBlendCurvesBlendCurves | Nội tuyến | 5 | Continuity1, Continuity2, AtAngle, Undo, Perpendicular |
| Curve | 12 | CurveBlendCurvesBlendCrv | Nội tuyến | 3 | Undo, Edges, Point |
| Curve | 13 | CurveCurveFrom2Views | Nội tuyến | 2 | Direction, Undo |
| Curve | 14 | BuilderCrv2ViewHistory | Nội tuyến | 2 | Full, Undo |
| Curve | 15 | CurveCurveFromObjectsPullback | Nội tuyến | 2 | Loose, DeleteInput |
| Curve | 16 | CurveCurveFromObjectsProject | Nội tuyến | 2 | Loose, DeleteInput |
| Curve | 18 | CurveOffsetCurve | Nội tuyến | 8 | Distance, Corner, ThroughPoint, Tolerance, BothSides, InCPlane, Cap, Undo |
| Curve | 19 | CurveOffsetOffsetCrvOnSrf | Nội tuyến | 1 | ThroughPoint |
| Curve | 21 | CurveFilletCurves | Nội tuyến | 5 | Radius, Join, Trim, ExtendArcsBy, Undo |
| Curve | 23 | CurveChamferCurves | Nội tuyến | 5 | Distances, Join, Trim, ExtendArcsBy, Undo |
| Curve | 26 | CurveFreeFormThroughPoints | Nội tuyến | 3 | Degree, CurveType, Knots |
| Curve | 27 | CurveExtendCurveExtendCurve | Nội tuyến | 1 | Type |
| Curve | 28 | CurvePolygonCenterRadius | Nội tuyến | 6 | NumSides, Mode, Edge, Star, Vertical, AroundCurve |
| Curve | 29 | CurveSpiral | Nội tuyến | 3 | Flat, Vertical, AroundCurve |
| Curve | 30 | CurveHelix | Nội tuyến | 2 | Vertical, AroundCurve |
| Curve | 31 | CurvePointObjectSinglePoint | Nội tuyến | 1 | Multiple |
| Curve | 36 | OthersCurveDivideCurve | Nội tuyến | 3 | Length, Split, MarkEnds |
| Curve | 38 | CurveTweenCurves | Nội tuyến | 5 | Number, MatchMethod, SampleNumber, Flip, Undo |
| Curve | 41 | CurveFreeFormControlPoints | Nội tuyến | 2 | Degree, PersistentClose |
| Curve | 45 | CurveFreeFormSketch | Nội tuyến | 4 | Closed, Planar, OnSurface, OnMesh |
| Curve | 50 | CurveConvertCurveToLines | Nội tuyến | 6 | Output, DeleteInput, Angle, Tolerance, MinimumLength, MaximumLength |
| Curve | 52 | CurveCurveEditToolsMatch | Nội tuyến | 6 | Continuity, PreserveOtherEnd, AverageCurves, Join, Merge, Undo |
| Curve | 55 | CurveCurveEditToolsSoftEdit | Nội tuyến | 4 | Distance, Copy, FixEnds, Undo |
| Curve | 57 | CurveBlendCurvesArcBlend | Nội tuyến | 4 | AlternateSolution, RadiusDifference, Join, Undo |
| Curve | 59 | CurveMeanCurve | Nội tuyến | 2 | AdjustCurveDirections, Undo |
| Cutters | 1 | BuilderGemCutter | Nút | 7 | cutter_z_offset, girdle_scale, girdle_width, lower_depth, lower_taper, seat_size, top_height |
| Cutters | 2 | BuilderGemCutterLibrary | Nút | 3 | lib_scale_xy, lib_scale_z, lib_style |
| Cutters | 3 | BuilderChannelBuilder | Nút | 5 | ch_bottom, ch_extension, ch_top, ch_width, ch_zoffset |
| Cutters | 4 | BuilderMicroProngCutter | Nút | 4 | mp_depth, mp_height, mp_overlap, mp_width |
| Cutters | 5 | BuilderBrightCutChannel | Nút | 5 | bcc_width, ch_bottom, ch_extension, ch_top, ch_zoffset |
| Cutters | 6 | BuilderBrightCutter | Nút | 5 | bc_depth, bc_extension, bc_height, bc_offset, bc_width |
| Cutters | 7 | BuilderBezelCutter | Nội tuyến | 9 | Count, Depth, Offset, Angle, Boolean, Preserve, Surface, Reset, Apply |
| Cutters | 8 | OthersCuttoFingerRail | Nút | 1 | ftr_length |
| Cutters | 9 | BuilderPlaneandCubeCutters | Nút | 4 | cube_mode, cube_x, cube_y, cube_z |
| Cutters | 11 | BuilderBooleanBuilder | Nội tuyến | 3 | Mode, KeepCutters, OneByOne |
| Gems | 1 | BuilderGemLoader | Nội tuyến | 12 | Shape, Cut, Size, Length, Width, Depth, Origin, Material, BRep, OnSurface, Enter, Cancel |
| Gems | 2 | BuilderGemOnCrv | Nội tuyến | 10 | Size, Spacing, Start, End, Count, CuletDir, ShowProngs, ProngMode, Enter, Cancel |
| Gems | 3 | BuilderGemOnCrvAdvanced | Nội tuyến | 11 | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel |
| Gems | 4 | BuilderGemCountOnCrv | Nội tuyến | 11 | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel |
| Gems | 5 | BuilderGemListOnCrv | Nội tuyến | 11 | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel |
| Gems | 6 | BuilderGemOnCrvMulti | Nội tuyến | 11 | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel |
| Gems | 7 | BuilderGemProfile | Nội tuyến | 6 | Width, Height, Add, Reset, Enter, Cancel |
| Gems | 8 | BuilderGemGuides | Nội tuyến | 7 | BezelProfile, ProngPoints, Culet, North, Reset, Enter, Cancel |
| Gems | 9 | BuilderOrientToGem | Nội tuyến | 3 | ScaleToGem, Apply, Cancel |
| Gems | 10 | BuilderHalo | Nội tuyến | 13 | Length, Width, Spacing, Count, FromCenter, Height, Angle, Metal, ProngsMeshed, BRep, Reset, Apply, Cancel |
| Gems | 11 | BuilderGemOnSurface | Nội tuyến | 8 | Size, Spacing, Angle, VerticalOffset, Flip, Reset, Enter, Cancel |
| Gems | 12 | BuilderCustomGem | Nội tuyến | 10 | Cut, Facets, CrownAngle, CrownHeight, PavilionDepth, Origin, Material, BRep, Enter, Cancel |
| Gems | 13 | BuilderEmerald | Nội tuyến | 10 | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel |
| Gems | 14 | BuilderBaguette | Nội tuyến | 10 | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel |
| Gems | 15 | BuilderTaperBagChannel | Nội tuyến | 14 | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Lengths, Aspect, Angles, ChangeStart, Apply, Cancel |
| Gems | 16 | BuilderTaperBagBetweenTwoCurves | Nội tuyến | 10 | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Apply, Cancel |
| Gems | 17 | BuilderGemBetweenTwoCurves | Nội tuyến | 10 | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Apply, Cancel |
| Gems | 18 | BuilderClusterBuilderOld | Nội tuyến | 21 | Length, Width, Count, XY, Z, Start, Bezels, AddGems, AddBezels, AddProngs, SelectStage, UndoStage, EdgeProfile, BezelHeightPercent, BezelDiameterPercent, GirdleDistance, Prongs, BRep, Reset, Apply, Cancel |
| Gems | 19 | BuilderGemReporter | Nội tuyến | 4 | Density, File, Apply, Cancel |
| Gems | 20 | BuilderGemMap | Nội tuyến | 3 | File, Apply, Cancel |
| Gems | 21 | BuilderPaveDialog | Nội tuyến | 10 | Pattern, Base, Min, Max, Spacing, Count, Flip, Reset, Apply, Cancel |
| Gems | 22 | BuilderPaveBuilder | Nội tuyến | 10 | Pattern, Base, Min, Max, Spacing, Count, Flip, Reset, Apply, Cancel |
| Gems | 23 | BuilderPaveAzureBuilder | Nội tuyến | 7 | Depth, Size, Through, Seat, Reset, Apply, Cancel |
| Gems | 24 | BuilderPaveProngBuilder | Nội tuyến | 9 | Height, Drop, Fillet, Taper, Shared, Unshared, Reset, Apply, Cancel |
| Gems | 25 | BuilderGemSprings | Nội tuyến | 7 | Spacing, Iterations, Strength, Resize, Reset, Apply, Cancel |
| Gems | 26 | BuilderGemFollow | Nội tuyến | 4 | NorthAxis, Z, Enter, Cancel |
| Gems | 27 | BuilderGemControl | Nội tuyến | 6 | Cut, Shape, Size, Material, Apply, Cancel |
| Gems | 28 | OthersMatchAttributes | Nội tuyến | 3 | Mask, Apply, Cancel |
| Gems | 29 | OthersSaveStyle | Nội tuyến | 4 | Name, Feature, Apply, Cancel |
| Gems | 30 | OthersLoadStyle | Nội tuyến | 4 | Name, File, Apply, Cancel |
| Gems | 31 | BuilderGVDGemFlow | Nội tuyến | 5 | Copy, Rigid, Stretch, Enter, Cancel |
| Gems | 32 | BuilderGVDGemSplop | Nội tuyến | 6 | Copy, Rigid, ReferenceRadius, TargetRadius, Enter, Cancel |
| Gems | 33 | BuilderPaveSphere | Nội tuyến | 7 | Radius, Size, Count, Removal, Reset, Apply, Cancel |
| Gems | 34 | BuilderGemUpdate | Nội tuyến | 2 | Apply, Cancel |
| Gems | 35 | BuilderGemPositioner | Nội tuyến | 7 | Move, Rotate, Scale, Duplicate, +, Enter, Cancel |
| Setting | 1 | BuilderHead | Nội tuyến | 18 | Mode, Prongs, Profile, ProfileSave, Rails, Height, Drop, Size, HeadAngleX, TopAngle, Nudge, Dome, Shear, SeatDepth, Level, Reset, Enter, Cancel |
| Setting | 2 | BuilderBezel | Nội tuyến | 20 | Mode, Profile, ProfileSave, Height, Top, Base, Dome, Angle, SeatAngle, SeatDepth, SeatLength, Placement, Scale, ChamferX, ChamferZ, Shear, Boolean, Reset, Enter, Cancel |
| Setting | 4 | BuilderPullToRail | Nút | 2 | ptr_gap, ptr_zone |
| Setting | 5 | BuilderBezelCutter | Nội tuyến | 9 | Count, Depth, Offset, Angle, Boolean, Preserve, Surface, Reset, Apply |
| Setting | 6 | BuilderProngAdder | Nội tuyến | 13 | Mode, Diameter, Height, Drop, Nudge, Fillet, Taper, Rotate, Ends, Spacing, Reset, Enter, Cancel |
| Setting | 7 | BuilderProngEditor | Nội tuyến | 12 | Diameter, Height, Drop, Nudge, Fillet, Taper, Rotate, Angle, AddProng, Reset, Enter, Cancel |
| Setting | 8 | BuilderProngOnSurface | Nội tuyến | 12 | Diameter, Height, Drop, Fillet, Taper, Rotate, Flip, UV, Keys, Reset, Enter, Cancel |
| Setting | 9 | BuilderBeadOnSurface | Nút | 7 | bos_angle, bos_copy, bos_curve, bos_flip, bos_mode, bos_size, bos_vertical_offset |
| Setting | 10 | BuilderMetalPiece | Nút | 6 | metal_depth, metal_floor, metal_gap, metal_height, metal_mode, metal_wall |
| Setting | 11 | BuilderBeadOnCrv | Nút | 5 | bead_end, bead_size, bead_spacing, bead_start, bead_zoffset |
| Setting | 12 | BuilderChannelBorderCurve | Nút | 1 | cbc_offset |
| Solid | 1 | SolidUnion | Nội tuyến | 3 | DeleteInput, Undo, Cancel |
| Solid | 2 | SolidDifference | Nội tuyến | 3 | DeleteInput, Undo, Cancel |
| Solid | 3 | SolidIntersection | Nội tuyến | 3 | DeleteInput, Undo, Cancel |
| Solid | 4 | SolidBooleanTwoObjects | Nội tuyến | 9 | Union, Difference, ReverseDifference, Intersection, InversionIntersection, Next, DeleteInput, Undo, Cancel |
| Solid | 5 | SolidCapPlanarHoles | Nội tuyến | 2 | Undo, Cancel |
| Solid | 6 | SolidExtractSurface | Nội tuyến | 4 | Copy, OutputLayer, Undo, Cancel |
| Solid | 7 | SolidFilletEdgeFilletEdge | Nội tuyến | 4 | NextRadius, ShowRadius, Undo, Cancel |
| Solid | 8 | SolidText | Nút | 12 | text_bold, text_create, text_depth, text_fillet, text_font, text_font_other, text_height, text_italic, text_small_caps, text_small_caps_size, text_spacing, text_string |
| Solid | 11 | SolidPipe | Nội tuyến | 9 | ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel |
| Solid | 12 | SolidBoxCornertoCornerHeight | Nội tuyến | 4 | Diagonal, 3Point, Vertical, Center |
| Solid | 13 | SolidSphereCenterRadius | Nội tuyến | 8 | 2Point, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 14 | SolidEllipsoidFromCenter | Nội tuyến | 6 | Diameter, Corner, AroundCurve, FromFoci, Undo, Cancel |
| Solid | 15 | SolidTorus | Nội tuyến | 6 | 2Point, 3Point, Vertical, AroundCurve, Undo, Cancel |
| Solid | 16 | SolidCylinder | Nội tuyến | 9 | Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel |
| Solid | 17 | SolidTube | Nội tuyến | 9 | Tangent, AroundCurve, FitPoints, 3Point, 2Point, BothSides, Diameter, Undo, Cancel |
| Solid | 18 | SolidPyramid | Nội tuyến | 8 | Circumscribed, Star, Edge, AroundCurve, NumSides, Solid, Undo, Cancel |
| Solid | 19 | SolidCone | Nội tuyến | 9 | Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel |
| Solid | 20 | SolidTruncatedCone | Nội tuyến | 9 | Tangent, AroundCurve, FitPoints, 2Point, 3Point, Solid, Diameter, Undo, Cancel |
| Solid | 21 | SolidBoss | Nội tuyến | 2 | Undo, Cancel |
| Solid | 22 | SolidRib | Nút | 4 | Distance, DraftAngle, Mode, Offset |
| Solid | 23 | SolidSlab | Nút | 3 | BothSides, Distance, ThroughPoint |
| Solid | 24 | SolidSolidEditToolsHolesMakeHole | Nút | 3 | BothSides, DeleteInput, Direction |
| Solid | 25 | SolidSolidEditToolsHolesArrayHole | Nút | 2 | Rectangular, UseASpacing |
| Solid | 27 | SolidSolidEditToolsHolesMoveHole | Nút | 1 | Copy |
| Solid | 28 | SolidSolidEditToolsFacesMoveFace | Nút | 2 | DeleteBoundary, DirectionConstraint |
| Solid | 29 | SolidShell | Nội tuyến | 3 | Thickness, Undo, Cancel |
| Solid | 31 | SolidBooleanSplit | Nội tuyến | 3 | DeleteInput, Undo, Cancel |
| Solid | 32 | SolidCreateSolid | Nội tuyến | 3 | DeleteInput, Undo, Cancel |
| Solid | 33 | SolidGVDMultiPipe | Nội tuyến | 9 | ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel |
| Solid | 34 | SolidBoxDiagonal | Nội tuyến | 4 | Diagonal, 3Point, Vertical, Center |
| Solid | 35 | SolidBox3PointsHeight | Nội tuyến | 4 | Diagonal, 3Point, Vertical, Center |
| Solid | 36 | SolidBoxVerticalBase | Nội tuyến | 4 | Diagonal, 3Point, Vertical, Center |
| Solid | 37 | SolidBoxCenterofBaseCornerHeight | Nội tuyến | 4 | Diagonal, 3Point, Vertical, Center |
| Solid | 38 | SolidSphere2Points | Nội tuyến | 8 | Center, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 39 | SolidSphere3Points | Nội tuyến | 8 | Center, 2Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 40 | SolidSphere4Points | Nội tuyến | 8 | Center, 2Point, 3Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 41 | SolidSphereAroundCurve | Nội tuyến | 8 | Center, 2Point, 3Point, 4Point, Vertical, FitPoints, Tangent, Cancel |
| Solid | 42 | SolidSphereTangenttoCurves | Nội tuyến | 3 | Point, Undo, Cancel |
| Solid | 43 | SolidSphereFitSpheretoPoints | Nội tuyến | 8 | Center, 2Point, 3Point, 4Point, Vertical, AroundCurve, Tangent, Cancel |
| Surface | 1 | SurfaceSweepSweep1Rail | Nội tuyến | 1 | Point |
| Surface | 5 | SurfacePlaneCornertoCorner | Nội tuyến | 4 | Deformable, 3Point, Vertical, Center |
| Surface | 8 | SurfaceVariableFilletBlendChamferVariableBlendSurfaces | Nội tuyến | 1 | Radius |
| Surface | 14 | SurfaceSurfaceEditToolsUntrim | Nội tuyến | 1 | KeepTrimObjects |
| Surface | 15 | SurfaceGVDExtrudeAll | Nội tuyến | 3 | BothSides, Solid, DeleteInput |
| Surface | 16 | SurfaceRevolve | Nội tuyến | 6 | StartAngle, FullCircle, Deformable, PointCount, SplitAtTangents, DeleteInput |
| Surface | 17 | SurfaceRailRevolve | Nội tuyến | 1 | ScaleHeight |
| Surface | 20 | SurfaceTweenSurfaces | Nội tuyến | 3 | NumberOfSurfaces, MatchMethod, SampleNumber |
| Surface | 21 | SurfaceFilletSurfaces | Nội tuyến | 4 | Radius, Extend, Trim, Split |
| Surface | 22 | SurfaceVariableFilletBlendChamferVariableFilletSurfaces | Nội tuyến | 1 | Radius |
| Surface | 23 | SurfaceChamferSurfaces | Nội tuyến | 4 | Distances, Extend, Trim, Split |
| Surface | 24 | SurfaceVariableFilletBlendChamferVariableChamferSurfaces | Nội tuyến | 1 | Distance |
| Surface | 25 | SurfaceOffsetSurface | Nội tuyến | 6 | FlipAll, Loose, Tolerance, BothSides, DeleteInput, Distance |
| Surface | 26 | SurfaceVariableOffsetSurface | Nội tuyến | 5 | SetAll, AddHandle, Flip, CopyHandle, LinkHandles |
| Surface | 27 | SurfaceSurfaceEditToolsMerge | Nội tuyến | 3 | Smooth, Tolerance, RoundnessFactor |
| Surface | 31 | SurfaceSurfaceEditToolsSplitatIsocurve | Nội tuyến | 2 | Direction, Toggle |
| Surface | 32 | SurfaceExtendSurface | Nội tuyến | 1 | Type |
| Surface | 33 | SurfaceExtrudeCurveNormalToSurface | Nội tuyến | 1 | Direction |
| Surface | 36 | SurfaceSurfaceEditToolsSoftEdit | Nội tuyến | 5 | DirConstraint, UDistance, VDistance, FixEdges, Copy |
| Surface | 37 | SurfacePlaneCuttingPlane | Nội tuyến | 1 | 3Point |
| Surface | 38 | SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam | Nội tuyến | 1 | Direction |
| Tools | 1 | BuilderRingRail | Nội tuyến | 7 | SizeSystem, RingSize, CenterX, CenterY, CenterZ, Shape, ShapeSave |
| Tools | 2 | BuilderProfilePlacer | Nội tuyến | 17 | Mode, Shape, Count, TopWidth, TopHeight, SideWidth, SideHeight, BottomWidth, BottomHeight, Tilt, Twist, Roll, XOffset, YOffset, Orientation, AddedStations, ZOffset |
| Tools | 3 | BuilderOutsideRingRail | Nội tuyến | 5 | Shape, TopThickness, SideThickness, BottomThickness, Lock |
| Tools | 4 | BuilderCustomRail | Nội tuyến | 6 | Mirror, Rotate, RingSizeRef, RingWidthRef, SplitHalves, DeleteCurves |
| Tools | 5 | BuilderFourProfile | Nội tuyến | 8 | Shape, Position, RotateZ, RotateY, Count, CreateSweep, DeleteCurves, ExtraPositions |
| Tools | 7 | BuilderResize | Nội tuyến | 10 | SizeSystem, RingSize, Sizes, Spacing, ProtectHead, Symmetrical, LeftAngle, TransitionAngle, KeepOriginal, ManualSize |
| Tools | 8 | BuilderSurfacePullback | Nội tuyến | 4 | Mode, DropDepth, BevelEdge, KeepOriginal |
| Tools | 9 | gvSmartTarget | Nội tuyến | 1 | Handle |
| Tools | 10 | gvSmartTargetAdd | Nội tuyến | 1 | Handle |
| Tools | 11 | gvSmartTargetOnCrvEnd | Nội tuyến | 1 | Handle |
| Tools | 12 | gvSmartBlend | Nội tuyến | 1 | Bulge |
| Tools | 15 | BuilderImageTrace | Nội tuyến | 7 | File, Width, Threshold, Smooth, Invert, Blur, Despeckle |
| Tools | 17 | BuilderMeshRepair | Nội tuyến | 6 | Mode, Preset, SmoothIters, Simplify, Tolerance, DeleteInput |
| Tools | 18 | Builder3dPrinting | Nội tuyến | 14 | SupportType, AutoSupports, OverhangAngle, DensitySpacing, TipDiameter, Diameter, Length, Base, BaseShape, BaseThickness, MirrorX, MirrorY, AutoRepair, ManualPoints |
| Tools | 19 | BuilderProfile | Nội tuyến | 5 | Shape, Width, Height, Fit, Origin |
| Tools | 21 | BuilderProfileEndCap | Nội tuyến | 2 | Amount, Flip |
| Tools | 22 | BuilderCustomRailAdvanced | Nội tuyến | 6 | Mirror, Rotate, RingSizeRef, RingWidthRef, DeleteCurves, SideBlend |
| Tools | 23 | BuilderObjectOnCrv | Nội tuyến | 13 | Mode, Count, EndScale, Rotation, Direction, GemTops, StartPosition, EndPosition, Roll, ZOffset, StartScale, Mirror, Flip |
| Tools | 24 | BuilderSurfaceInset | Nội tuyến | 8 | Length, Inset, Mode, Angle, Tolerance, Splits, Surface, Direction |
| Tools | 25 | BuilderMeshReducer | Nội tuyến | 2 | Percent, Delete |
| Tools | 26 | BuilderMesh | Nội tuyến | 2 | Lines, MaintainZ |
| Tools | 27 | BuilderCurveTransformTool | Nội tuyến | 7 | Hold, Bend, Angle, Scale, Mirror, Straighten, Blend |
| Tools | 28 | BuilderCenterLine | Nội tuyến | 1 | MeanOnly |
| Tools | 29 | BuilderBooleanBuilder | Nội tuyến | 3 | Mode, KeepCutters, OneByOne |
| Transform | 1 | TransformScaleScale3D | Nút | 1 | Copy |
| Transform | 2 | TransformScaleScale2D | Nút | 1 | Copy |
| Transform | 3 | TransformScaleScale1D | Nút | 1 | Copy |
| Transform | 4 | TransformScaleNonUniformScale | Nút | 1 | Copy |
| Transform | 5 | TransformOrient2Points | Nút | 2 | Copy, Scale |
| Transform | 6 | TransformOrient3Points | Nút | 2 | Copy, Scale |
| Transform | 7 | TransformRotate3D | Nút | 1 | Copy |
| Transform | 8 | TransformBend | Nút | 1 | Symmetric |
| Transform | 9 | TransformArrayPolar | Nút | 3 | Angle, NumberOfItems, Origin |
| Transform | 11 | gvSmartFlow | Nút | 1 | Stretch |
| Transform | 12 | gvSmartFlowRigid | Nút | 1 | Stretch |
| Transform | 15 | TransformSmartPattern | Nút | 1 | Orient |
| Transform | 18 | TransformSymmetry | Nút | 1 | Axis |
| Transform | 21 | TransformArrayAlongCurve | Nút | 1 | Orient |
| Transform | 26 | TransformFlowAlongCurve | Nút | 2 | Rigid, Stretch |
| Transform | 29 | TransformSetPoints | Nút | 3 | X, Y, Z |
| Transform | 30 | TransformScaleScaleByPlane | Nút | 1 | Copy |
| Transform | 32 | TransformTaper | Nút | 2 | Flat, Infinite |
| Transform | 33 | TransformShear | Nút | 1 | Copy |
| Transform | 37 | TransformOrientRemaptoCPlane | Nút | 1 | Copy |
| Transform | 38 | TransformMoveUVN | Nút | 1 | Copy |
