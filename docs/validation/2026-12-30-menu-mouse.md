# Thao tác chuột trong Main Menu ngày 30/12/2026

Lượt kiểm tiếp theo có [bảng từng nút Menu, CMD và Icon History](2026-12-30-command-routes.md) và [kết quả đo sau khi bấm lại trên cả chín trang](2026-12-30-three-routes.md). Các con số bên dưới thuộc lượt kiểm chuột trước đó.

Phạm vi lấy từ ảnh của người dùng. Bỏ qua SubD, Art và Render. Dùng số trang PDF tính từ 1 trong bản cục bộ. Các bảng trước là đầu mối đối chiếu, không cộng kết quả cũ vào lượt chạy này.

| Menu | Tài liệu để tra tiếp | Số lời nhắc đầu đã so chuột phải với CMD |
|---|---|---:|
| Curve | Book 1 tr. 132–175, [từng lệnh](curve-matrix8-9-input-audit.md) | 59 |
| Surface | Book 1 tr. 180–218, [từng lệnh](surface-matrix8-9-input-audit.md) | 40 |
| Solid | Book 1 tr. 219–246 | 30 |
| Transform | Book 2 tr. 11–36 | 43 |
| Builder | Book 2, [bảng Builder](2026-12-12-builder-manual.md) | 16 |
| Tools | Book 2, [bảng Tools](tools-matrix8-9-input-audit.md) | 30 |
| Gems | Book 2 tr. 174–241, [bảng Gems](2026-12-02-gems-manual-gestures.md) | 33 |
| Setting | Book 2 tr. 242–271, [bảng Setting](2026-12-02-settings-mouse-audit.md) | 11 |
| Cutters | Book 2 từ tr. 272, [Gem Cutter](2026-12-13-gem-cutter-menu.md) | 11 |

273 là số phiên Matrix có bước nhập ban đầu, không phải số biểu tượng đã bấm hay số lệnh đã nghiệm thu. Hai mã gvSmartFlowBreak và BuilderMetalWeights không có bước nhập ban đầu. File, View, Utilities, Measure (Book 1 tr. 89–131), Custom và Reset thuộc hàng trên và được kiểm riêng. Không dùng nội dung Clayoo trong Matrix 9 Addendum làm hướng dẫn cho các menu khác.

## Nhấp trái vào từng trang

`matrix_primary_icons_reach_their_registered_session` đạt 289/289 vị trí trên chín menu, tương ứng 285 mã khác nhau. Lần đầu đặt sẵn trang trong `cargo-20261230-032814-795963-24488.log`. Lần sau bấm tab, bấm nút chuyển trang rồi nhấn và nhả tại tâm từng biểu tượng trong `cargo-20261230-034207-282440-36716.log`. Cả 10 bài trong nhóm addon_session đều đạt. Một bài Fillet Edge riêng trong cùng lượt chưa thấy tùy chọn mới, đã đạt khi biên dịch lại trong `cargo-20261230-034312-127490-39944.log`. Mỗi phép so dùng hai bản vẽ mới và cùng gói Matrix trong tiến trình. So chủ lệnh và lời nhắc, trạng thái nhập, số vật thể, trạng thái bảng Metal Weights. Smart Flow Break kiểm thông điệp tức thời. Đây là kiểm tra khởi động. Chưa kiểm hoàn tất mọi lệnh bằng chuột.

| Curve | Surface | Solid | Transform | Builder | Tools | Gems | Setting | Cutters |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 59 | 40 | 43 | 40 | 20 | 29 | 35 | 12 | 11 |

Đã sửa cách so vì phiên tích hợp có thể không có phiên add-on. Mảng tọa độ trên thanh bên nay ghi thêm nút do add-on cung cấp. CMD nhận mã biểu tượng Solid và dùng cùng đích với menu, gồm các biến thể Box và Sphere. Lời nhắc Boss và Rib dùng bước chọn riêng theo Book 1 tr. 239–240. Bốn nút Top 11, hai thư viện ẩn trong Tools và Mesh From NURBS thuộc Utilities không tính trong chín nhóm. Book 2 tr. 103 mô tả Matrix Art, ngoài phạm vi.

`cargo-20261230-032515-192202-18956.log` đạt 130 ca trong sáu bộ menu, điều hướng, phím tắt, tay nắm và Transform. `cargo-20261230-032837-364605-13848.log` đạt 156 ca trong chín bộ Builder, Curve, Surface, Measure, Utilities, Setting và Cutters. Có kiểm tương tác trái/phải trên lưới Knot (Book 2 tr. 127), Apply và Undo. Không tính các ca này thành số lệnh.

## Xác nhận trong vùng vẽ

Book 1 tr. 24–26, Rhino 5 tr. 11, 17–18. Nhấn rồi nhả nút phải ở cùng ô vẽ, không kèm phím bổ trợ, gửi bản nháp cho đường xử lý Enter của CMD. Bộ điều khiển quyết định có cho lặp lại khi rảnh. Di chuyển quá 4 điểm giao diện, đổi phiên, đổi bước của add-on hoặc mất tiêu điểm trong lúc nhấn không được xác nhận lệnh. Ngưỡng 4 điểm có sẵn của LAMYNUS. Kiểm tra vùng giao diện che khuất tại điểm nhấn và nhả.

- Lỗi ban đầu trong `cargo-20261230-024049-466420-11000.log`. Scale tích hợp không nhận tọa độ trong CMD khi bấm phải. Kiểm tra đoạn thẳng 10 thành 20 rồi Undo về 10, gồm kéo ra rồi quay về và hủy rồi chạy lại trong lúc nhấn, đạt trong `cargo-20261230-024549-743754-29028.log`.
- Một lần thử chặn cả sự kiện mô phỏng không có keyboard focus khiến Sweep2 không chuyển bước. Đã đổi sang chặn sự kiện mất tiêu điểm. Khi so các Builder phải chờ bố cục ổn định và chọn vị trí không bị bảng nổi che.
- `cargo-20261230-024823-065355-37772.log` đạt 2/2. Trong `viewport_secondary_matches_direct_submit_for_matrix_menus`, gọi mã lệnh trên hai bản vẽ thử qua Matrix trong tiến trình. Một bên nhận cặp nhấn/nhả thật qua egui, bên kia nhận dòng trống qua controller. So prompt, trạng thái, lỗi, số đối tượng. Trong `sweep2_through_the_window_with_right_clicks`, hai lần bấm phải lần lượt chuyển tới tùy chọn và tạo thêm một mặt từ hai rail và một tiết diện.

## Chuột phải trên biểu tượng Transform

Book 2 tr. 11–15. `transform_secondary_icons_commit_geometry_in_one_undo` bấm vào bảy biểu tượng ở hai cấu hình. Không nạp tiện ích và nạp Matrix trong tiến trình. `cargo-20261230-024645-924201-6988.log` đạt. Nguồn là một đoạn thẳng có đầu cuối (2, 3, 4). Dùng chung bộ xử lý tùy chọn với CMD.

| Biểu tượng | Tùy chọn và dữ liệu thử | Đầu cuối sau biến đổi | Số đối tượng |
|---|---|---|---:|
| Scale 3D | Copy=Yes, hệ số 2 | (4, 6, 8) | 2 |
| Scale 2D | Copy=Yes, hệ số 2 | (4, 6, 4) | 2 |
| Scale 1D | Copy=Yes, hệ số 2 theo X | (4, 3, 4) | 2 |
| Orient 2 Points | Copy=No, dịch 5 theo X | (7, 3, 4) | 1 |
| Orient 3 Points | Copy=No, dịch 5 theo X | (7, 3, 4) | 1 |
| Rotate 3D | Copy=Yes, quay 90° quanh Z | (−3, 2, 4) | 2 |
| Array Polar | F4 tại gốc thế giới, 2 phần tử, 360° | (−2, −3, 4) | 2 |

Mỗi ca kiểm tọa độ qua placement với sai số dưới 1e−8 và một Undo trả lại nguồn. Các điểm và số sau khi mở lệnh dùng CMD. Matrix thử thêm chọn sau khi mở cho Scale 3D, Orient 2 và Array Polar. Bộ tích hợp yêu cầu chọn trước và có quy trình lấy điểm ngắn hơn cho Orient và Rotate3D. Trong gói Matrix, Orient mặc định giữ bản gốc, bấm phải chuyển Copy=No. Chưa kiểm việc đặt nhiều bản sao liên tiếp.

Thử gói Windows lần đầu không nạp được DLL do thiếu hàm đăng ký ABI. Đã build với `--features export` rồi sao chép riêng DLL sang `build/standalone-validation/menu-mouse-20261230/` trước khi Cargo biên dịch test với bộ tính năng khác. `cargo-20261230-025230-745975-33436.log` build thành công, `cargo-20261230-025448-852032-26432.log` kiểm lại cả bảy biểu tượng qua DLL thành công.

### Bốn thao tác bổ sung trong Transform

Book 2 tr. 14–15, 24, 31, 34–35. Hai lượt Transform trong `cargo-20261230-032113-924342-33520.log` chạy cả 11 trường hợp trên bản tích hợp, gói Matrix trong tiến trình và DLL có xuất ABI. Trước đó bài thử tìm ô Y sai trang vì mỗi trang chỉ có 20 lệnh. Lượt mới kiểm mã biểu tượng, đặt trang trong bộ nhớ egui rồi gửi sự kiện nút chuột. Kiểm thêm chọn sau khi kích hoạt Scale 3D, Orient 2, Array Polar, Cage Edit và Taper. Tọa độ sau bước mở dùng CMD.

| Thao tác | Dữ liệu và kết quả |
|---|---|
| Nhấp phải Bend | Trục từ 0 đến 2 mm theo X, góc 90° về Z. Hai đầu đối xứng từ ±2 trở thành (±4/π, 0, 4/π). Khi tắt Symmetric, phần sau gốc trục giữ nguyên. |
| Nhấp phải Cage Edit | Chọn nguồn sau khi gọi, nhấp phải trong ô nhìn để tạo hộp. Dùng chung `CageEdit BoundingBox` và bộ xử lý tay nắm của LAMYNUS khi có hoặc không có Matrix. Tám tay nắm, dịch góc từ (2, 3, 4) tới (2, 3, 5) bằng API làm đầu mút nguồn đi theo. Hai Undo hoàn tác dịch và tạo hộp. Chỉ hỗ trợ hộp có thể tích, chưa kiểm kéo tay nắm bằng chuột. |
| Nhấp trái Set Points, bấm Y rồi nhấp phải X | Đặt (8, 9, 10) cho đoạn (0, 0, 0) tới (2, 3, 4). Hai đầu thành (8, 0, 0) và (8, 3, 4). |
| Nhấp phải Taper | Hệ số từ 1 đến 2 trên 1 mm theo X. Điểm (2, 3, 4) thành (2, 9, 4). Manual mô tả Flat chưa nhất quán. Dùng một chiều vuông góc trục trong mặt phẳng dựng, giữ chiều sâu và ngoại suy hệ số khi Infinite bật. |

`cargo-20261230-031216-571201-27744.log` đạt 10 ca biến dạng Rust, `cargo-20261230-031326-115038-34568.log` đạt 8 ca gói Transform Tools, `cargo-20261230-031607-957630-30680.log` build DLL.

## Solid

Book 1 tr. 225–226. Fillet Edge trên BRep ghi tối đa 20 bộ cạnh khi hủy, gồm bán kính đầu và cuối. Nhấp phải biểu tượng hoặc nhập `FilletEdge PreviousEdgeSelection` để gọi lại bộ mới nhất. `PreviousEdgeSelection=2` chọn bộ thứ hai. Kiểm phiên, nguồn, quyền chọn và mã cạnh trước khi khôi phục. `cargo-20261230-032113-924342-33520.log` kiểm hai bộ cạnh trên hộp 10 mm. Lấy lại hai cạnh bán kính 1 và 2 mm, đo thể tích preview khép kín bằng OCCT đạt 1000 − 50(1 − π/4) mm³, commit trong một Undo, từ chối bộ cũ sau khi đổi hình, Undo về 1000 mm³. Chưa kiểm hết 20 vị trí. Lệnh làm tròn toàn bộ mesh của add-on không có dữ liệu cạnh BRep.

## Hàng trên

- Book 1 tr. 14 và 24. Bấm Reset hoặc nhập `ResetTools` để hủy lệnh, trả lại bốn ô Wireframe và hiện, mở khóa lớp và đối tượng. Giữ nguyên quyền Selectable, cờ hiển thị riêng, lớp hiện hành và hình học. Thao tác thay đổi thuộc tính tạo một bản ghi Undo, camera thuộc phiên. Không xóa đối tượng PictureFrame. Chưa có bằng chứng cho bitmap nền tách biệt. `cargo-20261230-025324-571766-42404.log` đạt 2/2, gồm trường hợp đang vẽ Line, đối tượng Hidden và Locked trên lớp đang tắt và khóa, lặp Reset, Undo.
- Book 1 tr. 17 và 98. Nhấp phải Custom hoặc View để chỉnh biểu tượng. Chọn lệnh bằng tên, kéo thả hoặc bấm để thêm, nhấp phải ô để gỡ. Cấu hình nằm trong hồ sơ bố cục. `cargo-20261230-025606-383907-39456.log` đạt ca kéo Line vào Custom qua egui, tuần tự hóa rồi nạp bằng DockLayout, bấm biểu tượng, kiểm hai đầu mút và Undo. Chưa kiểm bằng chuột vật lý, chưa thử toàn bộ bộ lệnh có tên. LAMYNUS xếp ô liên tục, giới hạn 100 mục và 32 bộ Custom. Trình sửa sử dụng các biểu tượng đã đăng ký thuộc phạm vi, giữ hai thư viện đang ẩn trong Tools.

- Book 1 tr. 101–104. `cargo-20261230-032113-924342-33520.log` đạt các bài thử đồng bộ ô phẳng, bỏ qua Perspective và ô đang phóng tối đa, đưa tâm về gốc, phục hồi khung nhìn, Zoom Window kéo khung nửa ô và Zoom Dynamic kéo lên, Ctrl + nút phải kéo xuống. Vùng chọn và số bước Undo không đổi khi zoom. Đoạn cuối tr. 101 còn nhắc Ctrl + nút trái, giữ thao tác chọn hiện có cho tổ hợp này.
- `cargo-20261230-031012-398626-31544.log` đạt kiểm bật tắt Crosshairs, hộp Zoom 1:1 Calibrate qua menu và CMD, từ chối số âm và NaN, thanh 280 điểm với số đo giả lập 70 mm, hai loại camera, hủy vẫn giữ hiệu chuẩn. Chỉ giữ hiệu chuẩn trong phiên. Chưa đo màn hình thật. Lượt chung đạt 6/7, kiểm tra định danh cửa sổ báo các vị trí sẵn có trong `builder_panel.rs`, `clay_toolbar.rs`, `autocheck_window.rs`.

### File

Book 1 tr. 89–96. `cargo-20261230-034643-662059-29948.log` đạt 11 ca, gồm bấm File → Notes, dán hai dòng tiếng Việt, bấm × để lưu, tuần tự hóa và đọc lại dữ liệu Project Manager. CMD Notes mở lại đúng nội dung. Thay đổi dự án chặn lưu bản nháp sang dự án mới. Không tạo Undo hình học. File Import gọi cùng yêu cầu chọn tệp 3DM với CMD Import. Chưa kiểm hộp thoại hệ điều hành.

`cargo-20261230-035338-095906-30264.log` đạt 12 ca chọn lọc, gồm Save Small và Save Small As với thời gian ổn định sau trả lời trình chọn tệp, tệp .lamx đọc lại bằng Archive giữ nguyên dữ liệu và số bước Undo. LAMYNUS chỉ lưu dữ liệu mô hình và tài nguyên, bỏ lưới hiển thị tạm thời ngay cả khi Save thông thường. Hai nút dùng lại Save và Save As. Không cam kết giảm thêm dung lượng hay ghi tệp .3dm. Đã xác nhận đường chọn Mesh mặc định của Matrix và hai tên CMD cùng vào phiên có tùy chọn của gói.

### Picture Frame

Book 1 tr. 100. `cargo-20261230-035413-061926-5088.log` đạt 19 ca. Nhấp View rồi Picture Frame, cấp PNG 40 × 20 tại điểm nhận kết quả chọn tệp, bấm hai điểm ở Looking Down, kiểm tỉ lệ và một bước Undo/Redo. Gọi lại từ CMD, chọn Vertical, từ chối chiều dài 0, nhập 12 mm cho khung 12 × 6 mm. Lưu tài nguyên bằng giao dịch, dùng lại bộ đọc PNG/JPEG. Chọn ảnh dùng bộ lọc mới trên các bộ điều hợp Rust hộp thoại sẵn có của Windows, Linux và macOS, không thêm FFI trực tiếp. Chưa thử hộp thoại thật hoặc chạy hai hệ còn lại. Chưa có công tắc SelfIllumination và EmbedBitmap.

### Utilities, Measure và Custom

- Book 1 tr. 105–119. `cargo-20261230-033555-372648-14152.log` đạt 56 ca, bỏ qua một phép đo thời gian. So biểu tượng với CMD cho Group, Ungroup, Check, Center Objects và Mesh From NURBS. Thử mặt phẳng 10 × 10 mm đã dịch (10, 20, 30) và một điểm riêng. Khi dùng bộ xử lý tích hợp, mesh mới giữ phép đặt của nguồn. Check giới hạn ở tập đang chọn. Chưa kiểm hết các hệ tọa độ dựng.
- Book 1 tr. 120–131. `cargo-20261230-033939-823116-26840.log` đạt 7 ca giao diện, gồm bỏ một trục trước khi căn giữa, kéo vào Custom, lưu và nạp bộ Bench, xóa ô bằng chuột phải, mở lại và chạy Line. Trong Measure, nhấp phải trong ô soạn thảo, chọn Paste, kiểm yêu cầu dán và truyền sự kiện dán tiếng Việt, nhấp đúp kiểu hiện tại rồi kéo chiều cao chữ. Hình cũ không đổi trước OK. Hai Undo hoàn nguyên lần sửa và lần tạo. Chưa kiểm clipboard của Windows hoặc quản lý nhiều kiểu có tên.

### Gems

`cargo-20261230-033642-812387-14004.log` đạt 18 ca, trượt một ca do thiếu tọa độ tay nắm trong bản build không bật `test-fixtures`. Chạy lại toàn bộ `gem_cluster_panel` có cờ này trong `cargo-20261230-034008-251044-8952.log` đạt 44 ca, gồm nhấp đường dựng đã dịch, kéo XY, kiểm vị trí đá, áp dụng và mở lại. Một ca lưu lại bản sao BRep của Orient cần chương trình xử lý riêng đã bỏ qua. Không cộng hai lượt thành số lệnh.

### Edge Analysis

Book 1 tr. 108–109. `cargo-20261230-035840-246795-41732.log` đạt 21 ca trong lượt kiểm thư viện. Chọn trước rồi nhấp Utilities → Show Edges, đổi Naked và Non-manifold trên mesh ba tam giác chung một cạnh đã dịch (10, 20, 30). Đếm 7 cạnh tổng, 6 cạnh hở, 1 cạnh chung ba mặt. CMD `ShowEdges Current` phóng tới cạnh, `ShowEdges Mark` tạo điểm đúng vị trí thế giới trong một Undo. Hộp BRep 4 × 6 × 8 mm có 12 cạnh, không có cạnh hở hay cạnh chung trên hai mặt. Lấy quan hệ mặt–cạnh và đoạn hiển thị từ cùng ảnh chụp cảnh hiện hành. Khung phân tích giới hạn 100 000 đơn vị công việc mỗi lần chọn. Với mặt NURBS đơn, lấy 64 đoạn mẫu mỗi biên tham số không tuần hoàn. Chưa kiểm đủ mặt cắt tỉa, đường nối, thu phóng trong khung hẹp, màu và thêm/bớt vật qua chuột.

### View Manager

Matrix 9 Addendum tr. 92–93. `cargo-20261230-040339-467730-31180.log` đạt 22 ca. Bấm View → View Manager và AddCurrentView. Ghi rồi đọc bản vẽ qua Archive, đổi camera, mở lại từ `gvViewManager`, nhấp LoadView và View 1, xác nhận chưa đổi camera trước OK. Sau OK đối chiếu tâm, phép chiếu và số phiên bản camera. DeleteView và Undo trả lại góc nhìn đã lưu, không thêm đối tượng. Giới hạn 256 góc nhìn trong mỗi bản vẽ. Chưa kiểm Rename bằng chuột và chưa có hình xem trước từng góc.

### Kiểm tra bổ sung

Bản Windows debug trong `target/debug/lamynus.exe` biên dịch thành công qua `cargo-20261230-040402-906916-26272.log`, dùng mã xác nhận cả hai chương trình BRep từ `target/debug`. Chưa chạy nghiệm thu trên desktop. Bản release đang dùng không bị thay thế. Gói Matrix DLL đã thử riêng, không tự cài thay gói người dùng.

`cargo-20261230-034312-127490-39944.log` đạt 154 ca trong solid_difference_ui, 4 ca DupEdge trên tệp mở lại bị chặn lúc lưu vì thiếu mã xác nhận chương trình BRep, 6 ca 3DM bỏ qua. Đã biên dịch hai chương trình ở `target/debug` trong `cargo-20261230-034727-745363-42080.log`. Lượt `cargo-20261230-034844-436735-41536.log` có mã xác nhận nhưng thiếu cờ tìm chương trình ở thư mục cha của deps, đồng thời lọc trúng ba ca nhập 3DM chưa cấp biến môi trường tệp mẫu. Chưa đọc tệp 3DM nào trong ba ca đó. Với `test-fixtures` và cả hai mã xác nhận, `cargo-20261230-035046-852564-13988.log` đạt 7 ca Solid và DupEdge được chọn, kể cả 4 ca từng bị chặn, cùng Orient lưu và mở lại với Undo/Redo. Lượt này còn lỗi Save Small As khi thử ngay sau lần lưu đầu.

### User Library

Matrix 9 Addendum tr. 91–92. `cargo-20261230-041102-041284-20292.log` đạt 4 ca File và kiểm kê hàng trên với Matrix DLL. `cargo-20261230-041210-082805-29144.log` đạt 6 ca. Bấm File → User Library Add, tạo thư mục tiếng Việt, lưu bản sao LAMYNUS của đá tròn 6,5 mm tại (4, 5, 6). Bấm User Library, chọn thư mục, tìm theo tên và kích thước đá, chọn mẫu, Import. Kiểm mã đối tượng và mã đá mới, vị trí, Undo và Redo. Gọi từ CMD bằng `gvSaveCurrentModelLibraryFormat` và `UserLibrary`, thử Cancel rồi Discard trước khi thay bản vẽ bằng Open. Từ chối tên nguy hiểm, ghi đè và tệp bị thay sau khi lập danh mục. Kiểm kích thước hình xem trước và bộ lọc không khớp trong `cargo-20261230-041747-436876-42568.log`.

Đợt hồi quy `menu-user-library-3dm-20261230` của gói 8 đạt 1/1 mẫu 3DM tự tạo trong một lần chạy, `cargo-20261230-041358-911150-43648.log` (7 ca của cả lượt). Có hình xem trước, Import cho một đường từ (1, 2, 3) đến (5, 2, 3), Undo trả về bản gốc. Open thay tài liệu và giữ hai đầu đường với sai số dưới 10⁻⁸. Chưa thử mô hình phức tạp. Còn một đợt đã chuẩn bị `modeling-public-rhino5-generated-exchange` với 4 mẫu và 7 đối tượng, gói 2–8 còn mở, tổng số đợt còn lại chưa xác định. Xem [sổ đo](opennurbs-test-roadmap.md).

### Extract Render Mesh

Book 1 tr. 119. `cargo-20261230-041747-436876-42568.log` đạt 9 ca, bỏ qua ca 3DM đã chạy riêng. Chọn mặt phẳng đã dịch (10, 20, 30), bấm Utilities → trang 2 → Extract Render Mesh. CMD chọn sau khi gọi rồi xác nhận. Hai đường tạo mesh độc lập, đối chiếu từng đỉnh, chỉ số tam giác, phép đặt và nguồn, Undo/Redo. Không lấy hình thay thế khi hiển thị lỗi mặt cắt tỉa. Chưa kiểm mesh hiển thị của khối lồng, BRep sau đổi độ mịn hay vật liệu.

### Fill Hole, Fill Holes và Align Mesh Vertices

Book 1 tr. 115. Hai ca lõi trong `cargo-20261230-042009-721840-40504.log`, chạy lại cùng ca căn đỉnh trong `cargo-20261230-042312-591793-13860.log` đạt 3/3. Kiểm hướng tam giác ngược với cạnh biên, kênh màu và UV, biên có nhánh, trùng mặt, cạnh trong, giới hạn công việc và biên cong. Dùng lại bộ chia đa giác phẳng và kiểm giao của LAMYNUS. Chỉ vá vòng đơn phẳng trong dung sai của tài liệu. Lệnh vá nhiều lỗ báo số vòng đã bỏ qua. Chưa có xem trước các vòng sẽ vá, chưa chứng nhận mesh đủ điều kiện in.

`cargo-20261230-042422-897162-43544.log` đạt 11 ca, bỏ qua ca 3DM đã chạy riêng. Dùng chuột chọn một vành trên ống hở hai đầu sau phép đặt. Bốn mặt bên thành sáu mặt sau Fill Hole và tám sau Fill Holes, so với CMD, hủy, Undo và Redo. Chọn NakedEdges trên dòng lệnh bằng chuột, nhấp hai cạnh hoặc hai đỉnh, xác nhận bằng chuột phải rồi nhập khoảng cách. Hai hàng cách 2 mm được căn khi đặt 2,1 mm. Giá trị 0 bị từ chối. Giữ nguyên bảng mặt. Manual không quy định đích của nhóm, LAMYNUS dùng trung bình tọa độ thế giới, mọi cặp trong nhóm phải nằm trong dung sai. Không gộp chỉ số đỉnh, không tự vá. Có kiểm mặt xẹp và đảo, chưa kiểm hết tự giao sau căn. Bắt thành phần trong 8 điểm giao diện, ưu tiên độ sâu khi trùng vị trí. Chưa phân giải đầy đủ cạnh khuất và vật che.

### Show Z Buffer

Book 1 tr. 114. Nhấp Utilities, bật cho khung hiện hành rồi gõ `ShowZBuffer` để tắt. Không đổi kiểu hiển thị đã chọn và không thêm Undo. Kiểm tra GPU ngoài màn hình trên NVIDIA GeForce RTX 3060. Lần đầu `cargo-20261230-042912-316823-33356.log` đạt 12 ca, trượt hai ca do mức xám giữa ra 127 và bộ thử hủy Open thiếu khởi tạo phông chữ. Chuyển shader sang làm tròn tường minh và khởi tạo egui trước khi thử.

`cargo-20261230-043159-620334-32472.log` đạt 14 ca, trượt bước chọn mesh đầu của Apply Mesh UVN. Cả bốn cấu hình GPU đạt. Ở 1 mẫu và 4 mẫu, ba pixel có độ sâu 0,25 / 0,50 / 0,75 cho RGB xám 255 / 128 / 0 khi chiếu song song và 255 / 170 / 0 khi phối cảnh với gần 1 và xa 5. Lớp ở 0,95 bị che, nền đen không tham gia tìm khoảng độ sâu. Chưa nghiệm thu cửa sổ desktop có lưới, đường dây và nhiều khung nhìn.

### Apply Mesh UVN và chọn vật sau khi gọi lệnh

Book 1 tr. 118–119. Sửa lỗi của lượt 04:31 khi nhấp trái vào mesh đang bị chuyển thành nhập điểm. Bước chờ vật ở Utilities và biến thể Transform nhận lựa chọn từ cùng khung nhìn. `cargo-20261230-043413-895644-24956.log` đạt 16/16 ca. Nhấp Utilities → trang 2 → Apply Mesh UVN → mesh → chuột phải → mặt NURBS không cắt tỉa. Kiểm bốn góc, đỉnh nổi 1 mm trên mặt cong 8 × 6 đã dịch, hướng ngược qua CMD, UV, giữ mặt đích, từ chối đích sai và Undo/Redo. Lệnh sửa mesh tại chỗ. Cách quy đổi do LAMYNUS chọn là lấy khung bao XY trong CPlane khi xác nhận mesh, co giãn vào miền UV của mặt và dùng cao độ Z có dấu theo pháp tuyến thế giới. Giới hạn 100 000 đỉnh và 2 triệu tích số đỉnh với số cực mặt. Chưa có mặt BRep cắt tỉa, lựa chọn mẫu UV khác hoặc liên kết History.

Cùng lượt kiểm tra gọi `CageEdit BoundingBox` trước, nhấp đường trong Looking Down, nhấp phải tạo hộp tám tay nắm rồi Undo. Nút Reset tắt Z Buffer. User Library dùng lại `VerifiedFile::publish_new` khi công bố bản sao và đối chiếu lượt Open gốc trước khi dùng đường dẫn đã chọn. Thử hủy rồi mở tệp khác trước khung hình sau, không dùng nhầm đường dẫn. Chưa kiểm tra duyệt thư mục bằng hộp thoại Windows thật.

Biên dịch lại `target/debug/lamynus.exe` với cả hai chương trình BRep trong `cargo-20261230-043458-506925-42772.log` thành công, còn cảnh báo trình biên dịch. Không thay chương trình release đang sử dụng.

### Make 2D Drawing

Book 1 tr. 110–112. `cargo-20261230-044006-684364-38260.log` đạt ca chia đoạn theo biên tam giác và độ sâu. `cargo-20261230-044234-232690-41228.log` đạt 16 ca và trượt 3 ca trước khi chiếu vì lớp Band của tài liệu thử chưa có trong thứ tự lớp. Sửa dữ liệu thử. Lượt `cargo-20261230-044442-736977-34048.log` đạt 20/20, trong đó có bốn ca Make2D.

- Bấm Utilities → Make 2D Drawing rồi chọn mặt và đường trong Looking Down, xác nhận bằng chuột phải. Chọn Current CPlane và nét khuất, hủy mà không tạo lớp hay đối tượng. Chọn trước, bấm lại, xác nhận OK. Đường dài 8 mm đi sau mặt rộng 4 mm tạo ba đoạn từ −2 đến 0, 0 đến 4 và 4 đến 6. Đoạn giữa ở lớp Hidden Lines, hai đoạn kia ở Visible Lines. Một lần Undo bỏ đường và các lớp mới, Redo khôi phục số đối tượng.
- CMD Current View trên hộp BRep 4 × 6 × 8 mm cho chu vi 20 mm nhìn từ trên, không có cạnh chéo của tam giác. Current CPlane với mặt dựng ở cao độ 7 mm cho đường tại đúng cao độ. Từ chối nguồn mesh. Bốn góc USA và Europe dùng cùng tập phép chiếu song song thế giới, cùng số đoạn, đổi phía bố trí và tạo lớp Band Visible cùng màu nguồn. Đã bật khung hình khi thử hai bố cục này.
- LAMYNUS dùng cạnh của tam giác hiển thị để xấp xỉ đường bao và phân đoạn theo chiều sâu. Đường ra là các đoạn thẳng. Mặc định Current View, không tạo nét khuất, không thêm khung. Chưa có đường cắt bởi clipping plane, chú thích, xử lý nền có tiến độ và hủy khi đang tính. Chưa đối chiếu sai số đường cong, tiếp tuyến, đường gần trùng, khối lồng và chất lượng in. Giới hạn mỗi lần 100 000 đơn vị dữ liệu hình học, 4 triệu phép xét che khuất và tối đa 10 000 đoạn đầu ra.

### Stuller Studio CAM Services

Book 1 tr. 96. File → Submit to CAD/CAM và CMD `_gvStullerSubmit` yêu cầu mở [Stuller CAD/CAM Services](https://www.stuller.com/cadcamservices) khi tài liệu hiện hành đã lưu trên đĩa và không có thay đổi chưa lưu. LAMYNUS không chuyển tên, đường dẫn, nội dung tệp hay thông tin khách hàng. Bật tính năng links của eframe để chuyển yêu cầu cho trình duyệt mặc định. Không tự chọn tệp, yêu cầu báo giá hay đặt hàng.

Lượt `cargo-20261230-044516-159696-32124.log` bắt được nút chưa bật. Sau khi nối lệnh, `cargo-20261230-044818-661291-30540.log` đạt 16 ca, còn 7 nút chưa có đích. Lượt `cargo-20261230-044733-482656-24048.log` đạt 20 ca, lỗi khi bộ thử bỏ qua cập nhật texture của egui. Sửa bộ thử, chạy lại `cargo-20261230-045059-654399-5192.log` đạt 1/1. Chặn yêu cầu mở URL tại đầu ra của egui để đối chiếu, không chạy trình duyệt thật. Kiểm tra khi chưa lưu và sau khi chỉnh sửa, tài liệu không bị thay đổi bởi lệnh.

### Print

Book 1 tr. 93–96. File → Print, Ctrl+P, `Print` và `FilePrint` vào cùng hộp thiết lập trên Windows. Chọn khung đang hiển thị, toàn khung, căn theo mô hình hoặc kéo một hình chữ nhật trong khung đã chọn. Có tùy chọn thang xám, nền, lưới và trục lưới. Chọn In để chuẩn bị ảnh rồi mở hộp thoại máy in Windows. Dùng lại bộ in ảnh của Gem Map, căn giữa và co giãn vừa vùng in. Đổi nhãn tác vụ chung trong hàng đợi thành Lamynus. Không thêm FFI. Kiểm mã phiên, bản sửa tài liệu và lựa chọn trước khi bàn giao ảnh, kiểm thêm báo cáo với Gem Map.

`cargo-20261230-045410-490101-43060.log` đạt 2/2. Kéo ngược từ 75% tới 25% theo hai trục, trở lại hộp, hủy, thử CMD và phím tắt. Kiểm thứ tự dòng RGBA, kênh alpha, từ chối vùng rỗng. `cargo-20261230-045514-441305-18328.log` đạt 3/3 gồm GPU ngoài màn hình. Ảnh vuông 256 px của đoạn thẳng 16 mm, cắt trung tâm cho 128 × 128 và 200 pixel có độ phủ. Extents cho 256 × 256 và 504 pixel có độ phủ. Các kênh RGB bằng nhau, không đổi phiên bản camera. Lượt tích hợp `cargo-20261230-045613-221883-21232.log` đạt 16 ca và còn 6 nút chưa có đích.

Chưa gọi máy in hoặc kiểm hộp thoại Windows thật. Chưa xác nhận in ra tệp PRN, nền và lưới khi in, thiết bị, số bản, khổ hay hướng giấy. Chưa có xuất vector, màu in theo lớp, tỉ lệ giấy theo đơn vị mô hình, lề và vị trí tùy biến, đầy đủ bộ lọc hiển thị, ghi chú, tên tệp hay hiệu chuẩn.

### Split Edge, Merge Edge và Show Edges trên mặt cắt tỉa

Book 1 tr. 109–110. Lượt `cargo-20261230-045959-508719-29544.log` không biên dịch do còn giữ hàm tính tọa độ khi cập nhật điểm chia. Thu hẹp phạm vi mượn dữ liệu. `cargo-20261230-050038-304120-32260.log` đạt 26/26 ca ứng dụng, gồm cả hai ca cạnh, Print, Stuller, Make2D và các ca hồi quy của đợt trước. Mẫu 3DM chạy riêng.

- Nhấp Utilities → Split Edge, chọn cạnh dài 12 mm của mặt phẳng đã dịch. Nhấp lần lượt ở 3 và −3 mm rồi nhấp phải. Vòng ngoài từ 4 thành 6 đỉnh, hai tham số mới là 0,25 và 0,75 theo thứ tự trên cạnh. Hình học mặt gốc không đổi. Nhấp Merge Edge và chọn hai đoạn liền nhau, còn 5 đỉnh. Undo hai lần trả lại dữ liệu mở rộng ban đầu, Redo khôi phục vị trí tách.
- CMD trên mặt có lỗ, từ chối gộp góc vuông, điểm trùng và điểm đầu cạnh. Hủy không ghi Undo. Tách ở giữa cạnh trong, vòng ngoài giữ nguyên, Show Edges đếm 9 cạnh. Từ chối đoạn thứ hai sai hướng, gộp hai đoạn kề theo thứ tự ngược và đối chiếu toàn bộ vòng biên với bản gốc.
- Chỉ sửa mặt NURBS đơn không tuần hoàn, ở cấp tài liệu. Mỗi lần tách nhận tối đa 256 điểm. Chọn gần nhất trong 8 điểm giao diện trên đường lấy 64 đoạn mẫu, có xét độ sâu. Ghi vị trí theo tham số biên UV. Khi gộp, hai đoạn UV phải cùng hướng và thẳng hàng, hai dây cung gần đỉnh phải nằm trong dung sai góc. Cách lưu trên mặt ban đầu không cắt tỉa là thêm vòng biên UV bằng miền mặt, vì vậy những lệnh chỉ hỗ trợ mặt không cắt tỉa có thể từ chối mặt sau sửa. Chưa kiểm cạnh BRep, đường nối mặt tuần hoàn, sai số trên mặt cong và vật che. Chưa đo lưu mở lại các cạnh sửa.

### Nối và tách cạnh, tách mặt lỗi

Book 1 tr. 110, 114. Các nút Utilities và CMD dùng chung phiên chọn và cùng giao dịch. `cargo-20261230-052634-138546-11976.log` đạt 31/31 ca ứng dụng, gồm năm ca ở `ui/edge_join.rs`. `cargo-20261230-052557-045055-15828.log` đạt 5/5 ca kernel trên OCCT 8.0.1.

| Thao tác | Kết quả đo |
|---|---|
| Join 2 Naked Edges, Join Edges | Hai mặt 4 × 6 mm, hai lần nhấp ở cùng điểm ảnh. Khe 0,02 mm cần xác nhận. Từ chối giữ nguyên tài liệu và số Undo. Đồng ý tạo vỏ 2 mặt, 7 cạnh, 6 cạnh hở, giữ dung sai 0,001 mm. Đã thử cạnh trùng nhau. |
| Chỉ chồng 4 trong 6 mm | Lượt đầu từ chối nhầm đoạn bị chia. Sau sửa, mỗi đoạn nối phải xuất hiện trong kết quả biến đổi của cả hai cạnh đã chọn. Có 9 cạnh, 8 cạnh hở. Từ chối nếu thao tác sẽ nối thêm cạnh khác. |
| Unjoin Edge | Chọn lại để bỏ chọn. Nhấp phải kết thúc. Hộp 4 × 6 × 8 mm tách một cạnh còn 6 mặt, 13 cạnh, 2 cạnh hở. Tách cả bốn cạnh quanh một mặt cho hai phần gồm 1 và 5 mặt. Bỏ qua đường nối cùng mặt trụ. Kiểm tra hoàn tác và làm lại. |
| Check, Select Bad Objects, Extract Bad Surface | Vỏ ba mặt có hai mặt cắt nhau. Trích đúng mặt 0 và 2, mỗi mặt 18 mm², giữ chẩn đoán và vị trí, giữ mã đối tượng cho phần còn lại. Kiểm menu, `_ExtractBadSrf`, Undo, Redo, hủy và đối tượng sạch. |

Rust quản lý lựa chọn, dự toán dung sai theo dây cung, thành phần liên thông, chẩn đoán, giao dịch và ngân sách. Ngoại lệ C++ trong `editing_bridge.cpp` phục vụ các thao tác cần cấu trúc nội bộ OCCT. Sewing đối chiếu ModifiedSubShape của từng cạnh, kiểm soát số mặt và so sánh mặt nền. Unjoin dùng EmptyCopied và BRepTools_ReShape giữ đỉnh và đường tham số trên mặt. BRepAlgoAPI_Check cung cấp vị trí lỗi. Mảng đầu vào mượn trong lời gọi đồng bộ và kết quả chuyển qua callback. Không chứng nhận an toàn bộ nhớ native hay hủy giữa thao tác.

Join hiện dùng hai đối tượng riêng biệt. Ước lượng trên đường cong phức tạp còn cần thử. Chỉ tách lỗi có thể định vị được trên BRep OCCT đã được nhận vào tài liệu. Không suy rộng sang tệp hỏng, không tự sửa mặt.

## Curve, Surface, Solid

Các ca `menu_finish_` chạy mã Matrix trong tiến trình qua giao diện JSON. Khung egui 1360 × 980 nhận nhấp thẻ, chuyển trang, nhấp biểu tượng và điểm trong vùng vẽ. Nhấp phải xác nhận khi có yêu cầu. Kiểm tra trước khi ghi, kết quả, một Undo và Redo.

- Book 1 tr. 132–144, 159–162, 167. Lượt `cargo-20261230-051938-765304-21016.log` phát hiện CMD không nhận tọa độ ở bước bán kính của Circle, Spiral và Helix. Giờ ba lệnh nhận tọa độ rõ nghĩa qua bộ xử lý điểm. Ca Circle kiểm tra `@3,4`, `w4,6,0` và số thập phân `2,5`. Lượt `cargo-20261230-052948-730686-37300.log` đạt 13 lệnh gồm Polyline, Line, Interp Curve, Rectangle, Circle, Ellipse, hai loại Arc, Polygon, Spiral, Helix, Point và Curve theo điểm điều khiển. So 65 mẫu mỗi đường và tọa độ Point. Độ lệch lớn nhất khoảng 0,0000093 mm trên Spiral.
- Book 1 tr. 197–199. `cargo-20261230-053131-328170-38000.log` đạt 2/2 bài Surface. Plane từ góc, từ tâm bằng nhấp phải và giữ Shift ở cả hai cách cho kích thước 4 × 3, 8 × 6, 4 × 4 và 8 × 8 mm. Kiểm bốn góc và CMD nhập 20,20 rồi 10 rồi 6 hoặc Enter.
- Chọn đường sau khi bấm biểu tượng, kiểm xem trước, nhấp phải và so với CMD. Planar Curves tạo một mặt có lỗ từ hai hình chữ nhật, diện tích 48 − 8 = 40 mm². Edge Curves từ hai đoạn thẳng cho bốn góc dự kiến. Giữ cả hai đường nguồn, kiểm Undo và Redo. `cargo-20261230-053057-710479-20304.log` đạt 57/57 ca của gói Surface. Trước đây Edge Curves còn chia một đường kín thành bốn đoạn. Giờ yêu cầu 2–4 đường mở riêng, từ chối cả polyline nhiều đoạn và dạng NURBS bậc một tương ứng. Chưa kiểm đủ các trường hợp cạnh khối, đường ghép bậc cao và đường không đồng phẳng.
- Book 1 tr. 232–239. Box, Sphere, Ellipsoid, Torus, Cylinder, Tube, Pyramid, Cone và TCone dùng Looking Down và Through Finger. Cả chuột và CMD tạo một khối BRep kín, không cạnh hở. Đối chiếu thể tích với công thức trong sai số tương đối 0,0001. Ví dụ Box đo được 60,000008 mm³ so với 60 mm³. Chưa kiểm hết vị trí, hướng và tùy chọn.

### Rebuild và FitCrv

Book 1 tr. 144–146. Trước khi sửa, hộp thoại Rebuild có báo độ lệch nhưng thiếu dấu trên đường cong. Enter ở ô Degree cũng có thể kết thúc lệnh ngay trong cùng khung. Ca tái hiện trong `cargo-20261230-053755-771569-18016.log`. Giờ ô số nhận phím Enter một lần. Chỉ sau khi nhấn OK hoặc xác nhận ngoài ô số mới ghi hình học.

Lượt `cargo-20261230-053943-212237-5624.log` đạt 3/3 bài. Chọn đường gấp khúc qua biểu tượng Rebuild, đặt Degree 1 và Point Count 2 trong hộp thoại. Dấu nằm ở đỉnh lệch 5 mm, biến mất khi tắt Preview. Cancel giữ nguyên nguồn, OK cho cùng đường thẳng như CMD, không ghi thêm điểm. Kiểm tra Undo và Redo. Chạy lại hộp thoại Sweep 2 và thử từ chối cả đường ghép mở khi dùng Edge Curves.

Độ lệch là giá trị lớn nhất tại 201 mẫu trên đường gốc so với điểm gần nhất trên đường mới. Đây là ước lượng một chiều. Rebuild từ chối số lẻ và số điểm vượt số mẫu dùng để khớp đường (400 cho đường kín, 401 cho đường mở). Không khẳng định cực đại liên tục hoặc đã thử mọi tùy chọn.

FitCrv từng giữ ứng viên cuối kể cả khi độ lệch vượt dung sai. Bây giờ chỉ chấp nhận ứng viên qua kiểm tra mẫu. Lượt `cargo-20261230-054246-808597-42292.log` đạt 46/46 bài Curve Tools và 57/57 bài Surface. Với đường gấp khúc có đỉnh tại (0, 5, 0), giới hạn hai điểm điều khiển bậc một không đạt 0,01 mm. Ba điểm đạt. Thuật toán tăng số điểm theo bước nên chưa chứng minh số điểm nhỏ nhất. Còn tùy chọn Angle Tolerance và thử mặc định bằng nhấp phải.

Lượt `cargo-20261230-054617-759673-39856.log` kiểm tra bốn trường hợp trên hai lớp riêng. FitCrv nhập trực tiếp 0,01 và qua FittingTolerance. Giữ nguồn và đưa kết quả lên lớp gốc hoặc xóa nguồn và đặt trên lớp hiện hành. Rebuild giữ nguồn, chọn lần lượt lớp gốc và hiện hành. Đối chiếu 65 điểm, hai đầu, mã nguồn, lớp và Undo/Redo. Dùng chuột chọn đường sau khi gọi lệnh, CMD nhập tùy chọn. Nhấp phải trên vùng Through Finger kết thúc Rebuild. Nhấp trên viền hộp thoại nổi không gửi xác nhận vào vùng vẽ.

### Gói Matrix trên Windows

Lượt `cargo-20261230-053345-796661-30716.log` thất bại khi Cargo liên kết lại DLL không có hàm xuất đăng ký. Đã biên dịch gói với tính năng `export`, giữ một bản tạm trong target/debug trong lúc chạy và xóa bản tạm sau đó. `cargo-20261230-053609-460171-30020.log` đạt 25/25 bài. Các bài `menu_finish_` trong lượt này cài DLL vào cấu hình tạm, kiểm 13 lệnh Curve, 3 lệnh Surface và 9 khối. Cũng thử Polyline, Metal Weights, Setting và Mesh Mapper qua gói cài, cùng nhóm kiểm File và Utilities. Không thay bản phát hành hay cấu hình của người dùng.

Lượt cuối `cargo-20261230-054642-112017-2876.log` đạt 23/23 ca tích hợp. LAMYNUS debug và DLL Matrix có hàm xuất đã biên dịch thành công, còn cảnh báo trong `cargo-20261230-054645-801354-8524.log` và `cargo-20261230-054803-565518-40704.log`. Chạy lại trực tiếp sáu bài `menu_finish_` của chương trình thử trên với DLL mới nhất. `menu-mouse-dll-20261230-054822.log` có mã băm của hai tệp và kết quả 6/6. Gồm 15 lệnh Curve, 3 Surface và 9 Solid. Các lượt lặp lại không tăng số lệnh. Một số bước nhập tùy chọn vẫn dùng CMD.

## Blend và BlendCrv

Đối chiếu Book 1 tr. 146–149 với hai biểu tượng Curve 11 và 12. Cả hai dùng chung phần dựng đường khi xem trước, khi xác nhận và khi tính lại History. Mỗi đầu lưu tham số chọn, độ liên tục, độ phình và hướng trong hệ tọa độ nguồn.

| Thao tác | Kết quả đã kiểm |
|---|---|
| Nhấp gần từng đầu, đối chiếu CMD | Hai lệnh tạo cùng các cực NURBS như CMD trên cặp đoạn thẳng. Giữ nguyên nguồn. Kiểm vị trí và hướng ở cả hai đầu. |
| Lưu .lamx và mở lại | Di chuyển nguồn thứ nhất, đầu tương ứng của đường nối đi theo. Đầu kia giữ nguyên. Undo và Redo khôi phục đúng các cực. |
| AtAngle | Chọn trước lần nhấp thứ hai, nhấp vị trí và hướng trên mặt phẳng dựng. Đối chiếu hướng tự do và Shift. |
| Edges và Point | Nhấp trái trúng cạnh trên hộp ở z = 5 mm và giữ nguyên khối. Đổi bộ lọc về Curves rồi chọn Point ở đầu thứ hai, không có tay nắm giả tại điểm. |
| Kéo tay nắm | Nhấp hụt hoặc thả tại chỗ giữ nguyên. Shift đổi độ phình cả hai đầu, Alt đổi hướng. Chọn Reset và Flip1 qua CMD, kiểm hủy và nhấp phải xác nhận. |
| Trim | Thử trên hai đoạn thẳng. Tắt Join thì cắt hai nguồn tại vị trí đã chọn và tạo đường nối. Bật Join thì còn một đối tượng. Undo phục hồi cả hai nguồn. |
| ShowCurvature | Các đoạn đồ thị chỉ có trong bản xem trước. Kiểm bậc, số tay nắm và đường tạo ra ở năm mức liên tục trên hai đoạn thẳng. |
| Perpendicular | Thử trong Rust với một mặt phẳng NURBS. Kiểm cả hai thứ tự chọn, tọa độ trong cạnh và hướng pháp tuyến. Chưa nghiệm thu qua cửa sổ thật. |

History ở đây áp dụng cho đường nối riêng giữa hai đường có biểu diễn chính xác khi bật ghi lịch sử. Chưa có liên kết với cạnh khối, điểm tự do, nguồn chỉ có mẫu hay phép sửa nguồn. Đồ thị lấy mẫu đạo hàm trên đoạn Bézier và tự chỉnh tỷ lệ. Chưa đo sai số đạo hàm G3 và G4 trên đường cong hữu tỉ. Còn kiểm mặt cong, cạnh chung nhiều mặt, xoay nguồn, hệ đơn vị khác mm, DPI và chuột vật lý. Các thử nghiệm giao diện chạy bằng sự kiện egui trên Windows.

Trong `build/logs/`, `cargo-20261230-060510-973676-41328.log` đạt 48 bài Curve Tools và 57 bài Surfaces. `cargo-20261230-060445-978985-32272.log` đạt 13 bài addon_session, 8 bài file_widgets và 7 bài utilities. Có chạy lại Smart Blend để kiểm tra hồi quy. Biên dịch ứng dụng và DLL debug với `-j 2` thành công, còn cảnh báo trong `cargo-20261230-060611-153615-40344.log` và `cargo-20261230-060726-495013-9584.log`.

Chạy lại với DLL vừa xuất, `menu-mouse-dll-20261230-060741.log` lưu mã băm và kết quả 10/10 bài, bao gồm 17 lệnh Curve, 3 lệnh Surface và 9 lệnh Solid. Đây là lượt kiểm lại cùng nhóm lệnh, chỉ tăng hai lệnh Curve so với lượt 05:48. `menu-mouse-20261230-060824.log` ghi nhận 16 715 tệp nguồn, 603 liên kết và 602 SVG không lỗi. Python đạt 14 bài và 140 ca con. Đã giữ 10 lượt mới nhất cùng 262 lượt cũ còn trích dẫn. Không xóa lượt nào.

## Phần còn mở

`cargo-20261230-040012-727323-35640.log` đạt 14 ca, ghi nhận 18 nút chưa có đích khi bật Matrix trước khi thêm View Manager. Sau View Manager còn 17. Lượt `cargo-20261230-043222-379386-25108.log` đạt 16 ca (1 kiểm kê và so lệnh Mesh, 8 File và 7 Utilities), còn 9 nút. Kiểm kê đo trạng thái khả dụng. Không tính mục Clayoo Blueprint, Custom do người dùng bố trí và phần mở rộng của add-on trong bảng này.

Lượt Windows `cargo-20261230-050041-003968-33424.log` đạt 16/16 ca. Sửa số đếm cũ từ 63/67 thành 62/66 vì Clayoo Blueprint bị bỏ qua khi thử nhưng vẫn được cộng vào hai số. Sau khi thêm ba lệnh Utilities, `cargo-20261230-052948-730686-37300.log` đạt 19/19 ca. File 13/13, View 13/14, Utilities 22/22 và Measure 17/17 có đích khi bật Matrix. Các dòng chỉ có chữ của menu thả xuống chưa nằm trong mẫu số.

| Menu | Nút chưa có đích khả dụng |
|---|---|
| File | Không còn nút bị vô hiệu hóa trong 13 mục. Còn kiểm hộp thoại thật. |
| View | System 6 HD 3 View |
| Utilities | Không có nút bị vô hiệu hóa trong 22 mục. Còn thử các biên phức tạp. |
| Measure | Không có nút bị vô hiệu hóa trong 17 mục. Còn kiểm kết quả từng nhánh. |

Book 1 tr. 98, 103 và đăng ký lệnh gốc xác định tên System 6 HD 3 View và tiện ích riêng. Chưa xác định được tỉ lệ, tâm và dữ liệu đi kèm tệp máy ảnh theo LAMYNUS-VIEW-010. Giữ tắt đến khi có mẫu xác thực. Tiếp tục kiểm chuỗi chọn, kéo tay nắm, hủy, xem trước, liên kết nguồn, kết quả, Undo và Redo của từng lệnh. Các sự kiện egui không xác minh DPI hay chuột vật lý. Không thay cấu hình chạy của người dùng.

Biên dịch lại `target/debug/lamynus.exe` trong `cargo-20261230-050231-988010-42876.log` thành công, còn cảnh báo. Đã kiểm nguồn công khai ở `menu-mouse-20261230-043606.log` và kiểm lại với 16 707 tệp nguồn, 603 liên kết, 602 tệp SVG, không có lỗi trong `menu-mouse-20261230-050403.log`. Đã loại thư mục ảnh đính kèm cục bộ `.codex-attachments` khỏi Git, giữ ảnh gốc tại chỗ. `tools/test_lamynus_live_menu.py` đạt 14 ca và 140 ca con. `git diff --check` đạt. Công cụ dọn giữ 10 lượt mới nhất cùng 262 lượt cũ còn được trích dẫn, không xóa lượt nào. Không đưa dữ liệu của manual vào gói phát hành.

Kiểm tra cuối trong `menu-mouse-20261230-054949.log` đạt 14 bài Python và 140 ca con. Đã chuyển ghi chú đối chiếu đăng ký lệnh sang khu vực phân tích riêng mà Git bỏ qua. Kiểm toán lại trong `menu-mouse-20261230-055018.log` đạt 16 713 tệp nguồn, 603 liên kết và 602 SVG, không lỗi. `git diff --check` đạt. Giữ 10 lượt mới nhất và 262 lượt còn trích dẫn. Không xóa lượt nào.
