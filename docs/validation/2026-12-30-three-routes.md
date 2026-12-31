# Kiểm hình học và trạng thái qua CMD, menu và Icon History

Ngày 30/12/2026 trên Windows. Xem [bảng từng vị trí](2026-12-30-command-routes.md) và [lượt kiểm bước mở lệnh](2026-12-30-command-history.md). Bỏ qua ba trang SubD, Art và Render. Bảng tính theo vị trí trên chín trang được chọn, giữ cả những nút cùng mã nằm ở hai trang.

**289/289 vị trí đã có ít nhất một lần kiểm kết quả cuối qua đủ ba đường.** Có 285 mã lệnh riêng. Bezel Cutter (Scallop Bezel) có ở Setting và Cutters. Boolean Builder có ở Tools và Cutters. Bail Creator và Gallery mỗi lệnh có hai nút trên trang Builder. Mức kiểm này chưa bao phủ mọi tùy chọn của một lệnh.

| Nhóm | Đã đo | Tổng | Còn lại |
|---|---:|---:|---:|
| Curve | 59 | 59 | 0 |
| Surface | 40 | 40 | 0 |
| Solid | 43 | 43 | 0 |
| Transform | 40 | 40 | 0 |
| Builder | 20 | 20 | 0 |
| Tools | 29 | 29 | 0 |
| Gems | 35 | 35 | 0 |
| Setting | 12 | 12 | 0 |
| Cutters | 11 | 11 | 0 |
| **Tổng** | **289** | **289** | **0** |

Các menu ở hàng trên được theo dõi riêng trong [kiểm tra khởi động](2026-12-30-command-history.md). Lệnh báo cáo, bảng công cụ và lệnh chỉ thay đổi cách nhìn cần tiêu chí riêng cho dữ liệu hoặc trạng thái. Không tính số lần mở hoặc số bước nhập thành số lệnh đã hoàn tất.

## Phương pháp

Nhập tên lệnh hoặc bí danh qua CMD và đo kết quả trước. Sau đó bấm biểu tượng menu, chọn nguồn và xác nhận bằng sự kiện chuột egui. Với bài kiểm mới có thay đổi hình, Undo và Redo phải phục hồi trạng thái hình học tương ứng. Undo lần nữa trước khi bấm chính mục History do lần chạy từ menu vừa ghi. So với cùng công thức hoặc cùng điều kiện hình học ở ba lần chạy. Kiểm tra mỗi lần thành công ghi một mục, giữ đúng mã lặp và có đúng một bước Undo nếu sửa hình. Với báo cáo hoặc thao tác chỉ đọc, kiểm tra dữ liệu trả về, giữ nguyên vật thể và số bước Undo. Các ca vẽ cơ bản từ lượt trước lặp trên cùng bản vẽ và tắt bắt điểm để vẽ trùng vị trí.

CMD dùng bộ điều khiển để chọn ID nguồn và gửi vị trí chọn khi lệnh cần biết đầu đường. Các bài chuột gửi sự kiện con trỏ, nhấn, nhả, kéo, chuột phải hoặc bấm OK. Các ô số và một số tùy chọn vẫn nhập văn bản. Có ca chọn đường trong hộp danh sách khi đường trùng mặt. Khi bảng nổi che vùng vẽ, bài kiểm xác nhận ở khung Through Finger. Đây là mô phỏng sự kiện trong cửa sổ ứng dụng. Chưa có nghiệm thu chuột vật lý, toàn bộ biến thể hoặc bộ dữ liệu sản xuất.

## Lỗi đã tái hiện

| Lệnh | Trước khi sửa | Kiểm chứng sau khi sửa |
|---|---|---|
| Divide | Enter vừa kết thúc chọn đường vừa nhận 10 đoạn mặc định. | Sau Enter, bản vẽ còn nguyên. Chia đoạn dài 10 mm thành 5 đoạn và kiểm đủ 6 điểm ở đúng cao độ. |
| Section, CSec, Curve Boolean | Enter xác nhận nguồn cũng bị dùng để kết thúc lệnh hoặc báo chưa chọn vùng. | Mỗi lệnh chờ lượt nhập tiếp theo. CSec tạo hai tiết diện trong một lần Undo. Curve Boolean lấy đúng miền giao của hai hình chữ nhật. |
| Fillet Corners | Đường ghép từ các đoạn thẳng bị chuyển thành điểm hiển thị, mất đỉnh góc. | Dùng đỉnh gốc của các đoạn thẳng liên thông, có xét phép đặt. Đo bán kính 1 mm tại góc mở và cả bốn góc của đường kín đã dịch chuyển. |
| Scale, Rotate3D, SoftEditCrv | CMD từ chối tọa độ rõ ràng tại bước có thể nhập số hoặc đo bằng điểm. | Đo theo trục Y, xoay bằng cặp điểm tham chiếu, đo vùng tác động và dời điểm giữa. Hệ số thập phân `2,5` vẫn được nhận. |
| Box, Sphere | History lưu mã khối gốc và mất chế độ dựng. Box Center hiểu tọa độ góc là chiều dài. | Dựng lại cả 10 biến thể từ đúng biểu tượng. Đo thể tích, độ kín, số khối và số cạnh hở. Kiểm thêm tâm cầu. |
| Gem Loader, Head Builder, Bezel Builder, Scallop Bezel | Có lệnh hoàn tất mà không ghi History. Đổi riêng Length của đá tròn bị từ chối vì hai trục khác nhau. | Lưu sau giao dịch thành công. Dùng cùng cách nhập cỡ cho hai trục đá tròn. Đo đá, ổ và dao sau khi lặp. |

Trong Section và CSec, trường hợp đoạn thẳng chính xác dùng khoảng cách có dấu của hai đầu, thay cho 1.024 bước dò và tìm nghiệm lặp. Đoạn nằm trong mặt cắt không tạo hàng nghìn điểm rời. Phép thử gồm cắt giữa đoạn, chạm đầu, không giao và đồng phẳng. Bộ đọc CMD dùng lại kết quả phân tích tọa độ. Khi chỉnh cỡ đá, chỉ tra lớp lúc cần thay lớp.

## Mẫu đo tiêu biểu

- Trên mặt phẳng z = y/2, Pull của (x, 0, 3) là điểm có cùng x với y = 1,2 mm và z = 0,6 mm, còn Project theo hướng nhìn trên cho (x, 0, 0). Hủy Pull giữa hai lần chọn nguồn giữ nguyên hình, Undo và lệnh lặp. Hai lệnh Curve from 2 Views kiểm hai nhánh của giao hình chiếu, cả tùy chọn Direction và Full, sau khi bấm History.
- Đối chiếu vị trí và bán kính, tiếp tuyến, độ dài và điểm đầu cuối của các đường. Với Sketch, kéo qua 24 bước trên đường parabol rồi kiểm 65 mẫu, có cả nét trên mặt và lưới. DupEdge dùng lưới phẳng hai tam giác. [Lượt sau trên Windows](2026-12-30-windows-mouse-dpi.md) đã kiểm hai cạnh BRep, bấm trượt và Undo qua ba đường gọi.
- PlanarSrf tạo mặt có lỗ diện tích 40 mm². Đánh giá mặt NURBS tại lưới 9 × 9 cho nhiều lệnh, kiểm hai phía Offset và độ dài 10 × 6 mm sau khi trải mặt nghiêng. Miền Patch được mở rộng 2% mỗi phía theo thuật toán đang dùng.
- Box chuẩn 4 × 3 × 5 mm có thể tích 60 mm³. Box từ tâm với nửa kích thước 4 và 3 mm cho 240 mm³. Cầu bán kính 2 mm có thể tích 32π/3 mm³. Sai số thể tích tương đối cho phép dưới 0,01% với tọa độ màn hình kiểu f32.
- Array 2 × 2 × 2 giữ nguồn và tạo bảy bản sao ở các bước 3, 5 và 7 mm. Taper và Twist kiểm dọc đường theo tỉ lệ và góc biến thiên. Orient giữ bản gốc theo tùy chọn Copy mặc định.
- Ring Rail đường kính 16 mm trên mặt phẳng đứng. Jump Ring đường kính trong 6 mm, ngoài 8 mm, tiết diện tròn bán kính 0,5 mm. Đá tròn đường kính 4 mm được đặt lệch gốc. Dùng thêm đá 6 mm cho ổ bốn chấu, hai rail và vành cao 1,1 mm. Hai nút Scallop dùng chung mã, mỗi lần tạo 12 dao theo viền đa giác của đá. Gem Cutter dùng đá 2 mm tại cao độ 1 mm, kích thước 120%, kiểm bán kính 1,2 mm và cao độ đỉnh 2 mm.

## Mặt, khối và biến đổi

- CutPlane trước đây kết thúc ngay sau khi xác nhận tập chọn đầu tiên. Giờ Enter nhận đủ tập chọn rồi chuyển sang cặp điểm cắt. Nếu chọn sẵn, lệnh đi thẳng tới điểm đầu. Khi đổi khung nhìn giữa hai lượt chọn, VariableChamferSrf từng nhận lại điểm của mặt trước. Lệnh nay lấy tọa độ trên mặt phẳng dựng của khung đang bấm. Ca vát hai mặt vuông góc kiểm điểm thứ hai ở cao độ 3 mm.
- ShrinkTrimmedSrf từng tính lại miền từ lưới hiển thị và xóa dữ liệu cắt khi thay mặt. Đối với mặt có dữ liệu cắt UV, dùng trực tiếp biên ngoài, giữ lề 1% mỗi phía trong miền cũ rồi đổi tham số của cả biên và lỗ. Mẫu 10 × 6 mm còn 8,2 × 4,92 mm ở mặt nền. Untrim trên cùng mẫu trả lại mặt gốc và bỏ cả hai vòng cắt.
- CMD nhận cả BooleanTwoObjects và Boolean2Objects. Hai khối thể tích 100 và 80 mm³ có phần giao 18 mm³, hợp 162 mm³ và hiệu 82 mm³. Khi DeleteInput tắt, Difference thay khối đích và giữ dao. Split kiểm đủ ba phần 18, 62 và 82 mm³. Đợi tác vụ nền kết thúc trước khi kiểm History.
- Lệnh đùn khối nhận đường cong được chọn sau khi mở lệnh và ghi History khi công bố kết quả. Multi Pipe lặp lại với hai đường dẫn thay vì trở về Pipe một đường. Boss dùng biên phẳng, kiểm năm mặt với tổng diện tích 76 mm². Lệnh Shell trên khối lập phương cạnh 4 mm, bỏ một mặt và để thành dày 0,5 mm, còn 32,5 mm³.
- MakeHole trên tấm 100 mm³ cho đúng 99 mm³ nhưng từng để cạnh hở ở nơi đỉnh của tam giác này rơi giữa cạnh của tam giác bên cạnh. Bản sửa chỉ chia các cạnh tự do tại đỉnh đã có, sau dao cuối cùng. Kiểm độ kín và thể tích của lỗ đơn, bốn lỗ theo lưới 2 × 2, bốn lỗ xếp quanh tâm và lỗ dời tới (2, 1). Mẫu âm kiểm mặt bị thiếu vẫn hở.
- Kiểm thêm cung uốn 90°, ảnh đối xứng, hướng và số bản sao trên đường và mặt, chuyển động mềm, lồng biến dạng, chuyển mặt phẳng dựng và lật đá qua đai. Smart Flow Break trong phiên bản này chỉ báo vật đã độc lập. Ca đó kiểm thông báo, History và số giao dịch bằng 0. Chưa chứng minh khả năng gỡ một quan hệ Smart Flow đang hoạt động.
- Các ca chọn chồng bấm dòng tương ứng trong cửa sổ chọn đối tượng. Mẫu ExtrudeCrvNormal dùng khung Through Finger để chọn cao độ khi đường và mặt trùng hình chiếu. Các phép đo chỉ áp dụng cho mẫu đã nêu. Chưa nghiệm thu toàn bộ chế độ bắt điểm hoặc thao tác bằng chuột vật lý.

## Nhật ký các lượt đầu

- [Phép thử sửa khối](../../crates/lamynus-app/tests/addon_session/menu_finish/solid_edits.rs) và [xử lý mép cắt](../../addons/solid/src/seams.rs). 13 bài Solid và 57 bài Surface đạt trong `cargo-20261230-084958-295189-24440.log`.
- `cargo-20261230-085817-754518-30240.log` có 148 bài đạt, hai bài Offset bấm hộp chọn hai lần sau khi gộp hàm chọn. Đã bỏ lần bấm thừa. `cargo-20261230-090250-021451-44444.log` kiểm lại cả hai bài cùng nhóm Surface, Solid và Transform. Các lượt trùng được tính một lần cho mỗi vị trí.

- [Bộ kiểm ba đường](../../crates/lamynus-app/tests/addon_session/menu_finish/three_routes.rs), [sửa đường](../../crates/lamynus-app/tests/addon_session/menu_finish/curve_edits.rs), [hai hình chiếu](../../crates/lamynus-app/tests/addon_session/menu_finish/two_views.rs), [mặt](../../crates/lamynus-app/tests/addon_session/menu_finish/surfaces.rs), [biến thể khối](../../crates/lamynus-app/tests/addon_session/menu_finish/variants.rs), [biến đổi](../../crates/lamynus-app/tests/addon_session/menu_finish/transforms.rs) và [trang sức](../../crates/lamynus-app/tests/addon_session/menu_finish/jewelry.rs).
- Nhật ký phát hiện lỗi trong `build/logs/` gồm `cargo-20261230-075456-565355-536.log`, `cargo-20261230-080153-217866-7932.log`, `cargo-20261230-080356-166437-42448.log`, `cargo-20261230-081043-633598-37252.log`, `cargo-20261230-081707-315882-30620.log` và `cargo-20261230-082137-040930-43744.log`.
- 50 bài Curve Tools đạt trong `cargo-20261230-082339-819677-24932.log`. 12 bộ hồi quy của ứng dụng có 421 bài đạt, một bài đánh dấu bỏ qua trong `cargo-20261230-081924-947808-20456.log`. Các số này đếm bài thử, không dùng để tính số lệnh.
- Lượt chính có 98 bài đạt trong `cargo-20261230-082422-407710-44656.log`. Một bài có thể kiểm nhiều biểu tượng, một lệnh có thể xuất hiện trong nhiều bài. Giao dịch và tọa độ được kiểm từ các lần chạy riêng.
- Kiểm lại 113 vị trí trên DLL xuất cho Windows đạt 98/98 bài trong `three-routes-dll-20261230-082703.log`. Lượt đối chiếu mở lệnh đủ 289 vị trí với CMD đạt 2/2 bài trong `three-routes-entry-20261230-082727.log`. History ở bài mở lệnh được nạp sẵn, khác với History do thao tác vừa xác nhận tạo ra.
- Bản Windows debug trong `target/debug` được biên dịch bằng `-j 2`. Nhật ký `cargo-20261230-082546-113360-29880.log` và `cargo-20261230-082550-437693-42100.log` có cảnh báo biên dịch. Ứng dụng đã tạo và đọc lại tệp `lamynus-three-routes-20261230-082721.lamx` bằng `--create-fixture` và `--audit`, cả hai trả mã 0.
- Ở lượt 08 giờ 27, SHA-256 của `lamynus.exe` là `6B6047E4EB21BC98B76E79378384DBF3724315DBB980596A49514810F3331F38`. SHA-256 của `lamynus_matrix.dll` là `3173D3E270E2B10BA4BF34639F231948D0F2CF944820AB90B32DD97C83B317D9`.

## Trang sức, báo cáo và xử lý nền

Lượt 09 giờ 28 đạt 61/61 bài qua CMD, menu và Icon History. Có đủ 35 vị trí Gems, 12 Setting, 11 Cutters, Jump Ring, Ring Rail và Boolean Builder bên Tools. Nhật ký `build/logs/cargo-20261230-092849-588321-20252.log`. Lượt trước đạt 105/105 sau khi kiểm lại thao tác bấm Offset. Mười hai bộ hồi quy lúc 09 giờ 06 có 421 bài đạt, 1 bỏ qua. Sáu bộ Gems và Setting lúc 09 giờ 16 có 588 bài đạt, 19 bỏ qua.

- Các công cụ Setting từng ghi thay đổi vào tài liệu nhưng thiếu lệnh trong History. Chỉ ghi lệnh và chuyển đường Channel Border cho Metal Piece sau khi tài liệu nhận thay đổi. Boolean Builder ghi kết quả sau khi tác vụ nền thành công ở cả Tools và Cutters. Hai khối có phần chung 18 mm³, khối ban đầu 100 mm³ còn 82 mm³ sau khi trừ.
- Gem placements, cluster, pavé và edits dùng cùng bước ghi nhận thành công. Khi Join History phải tính lại đối tượng liên quan, lệnh chỉ được ghi sau khi tác vụ đó thành công. Các bí danh TaperBagChannel, GemsBetweenCurves, PaveDialog, AutoPave, PaveAzure và PaveProng đi qua bộ xử lý của biểu tượng.
- Emerald và Baguette nhận điểm ở CMD và viewport khi tạo mới. Kiểm điểm (2, −1, 0) cộng Move (1, 2, 0), xoay 90°, đo tâm (3, 1, 0) và kích thước 3 × 5 mm. Gem Update khôi phục hình 4 mm từ lưới cũ 2 mm. Save Style ghi riêng từng đường chạy và nạp lại vào viên đá khác.
- Kiểm Gem Reporter bằng số viên, số nhóm và quy đổi carat sang gram. Kiểm Gem Map bằng số thứ tự. Hai lệnh này và Save Style giữ nguyên đối tượng và không thêm Undo. Bead on Surface trong gói Matrix nhận tọa độ điểm. Prong on Surface dùng UV và kiểm tọa độ chuột ngoài vùng bảng nổi.
- Các mẫu có nhiều đá, đường hoặc mặt chồng nhau có thể dùng cùng tập ID chọn sẵn trước khi bấm. Kết quả cuối vẫn đi qua từng đường. Pavé trên mặt phẳng dùng Margin 1 mm để chứa trọn viên. Margin mặc định 0,3 mm là khoảng lùi của tâm, có thể để gờ đá vượt mép mặt chưa cắt. Gem Springs với hai tâm cách 0,7 mm, đích 2 mm, cường độ 0,5 sau tám vòng đạt 1,994921875 mm. Chưa kiểm đủ mọi cấu hình hoặc xác nhận chế tác.

## Builder và Tools

- [Builder](../../crates/lamynus-app/tests/addon_session/menu_finish/builders.rs) có 19 bài đạt trong `cargo-20261230-093250-269882-33148.log`. Jump Ring đã có trong bộ trang sức. Đo khoảng góc đá 2 mm trên Eternity cỡ 7, chiều rộng 5 mm của Raised sau UpdateText và UpdateRing, mặt Award 14 × 12 mm. Rope trên đường 10 mm có ba sợi. Nautilus tạo sáu bản sao, bán kính đầu 5 mm, mỗi bước nhân 0,8. Kiểm riêng hai cặp nút lặp Bail Creator và Gallery.
- [Tools](../../crates/lamynus-app/tests/addon_session/menu_finish/tools.rs) có 26 bài đạt trong `cargo-20261230-093825-837802-9080.log` ngoài Ring Rail và Boolean Builder đã kiểm. Lượt thử còn lại bấm vào bảng Metal Weights đang che vị trí chọn. Sau khi đóng bảng trước lượt chọn kế, `cargo-20261230-094019-618922-36400.log` đạt. Kiểm thêm Ring Resizer với lòng nhẫn từ 16 thành 18 mm, độ dày giữ 2 mm. Mesh Reducer ở 25% làm giảm số tam giác và giữ các biên của cầu trong 0,25 mm.
- Metal Weights chỉ ghi lệnh và cho phép lặp sau khi nhận báo cáo thành công. Khối 4 × 3 × 2 mm cho 24 mm³, vàng trong mẫu nặng 0,372 g. Kiểm cả giá trị pennyweight, số đối tượng và Undo. Phép thử gọi hàm tính sau khi mở bảng bằng từng đường. Các bài riêng kiểm các nút của bảng.

## Kiểm tra gộp trên Windows

- `cargo-20261230-094046-021340-26092.log` đạt **277/277**. Đối chiếu cả mã và vị trí của 265 nút với từng lượt CMD, menu và History. Ba bài theo nhóm kiểm thêm 13 vị trí Curve cơ bản, 9 khối Solid và hai lệnh từ hai hình chiếu. Ba trường hợp lặp thêm tùy chọn Fillet Corners, Rotate3D và Scale3D chỉ tính một lần mỗi vị trí. Có thêm bài bắt điểm, đổi lệnh lặp, kiểm bước mở và giải quyết đích ở hàng trên. Bản biên dịch không bật test-fixtures cũng tạo được chương trình kiểm thử trong `cargo-20261230-094202-156084-3312.log`.
- Lượt 32 bộ hồi quy `cargo-20261230-094051-737708-44204.log` đạt 1.256 bài, 21 bài được đánh dấu bỏ qua. Trong số đó, chạy riêng với hai tiến trình BRep đã kiểm SHA-256 cho kết quả 12/12 ở `menu-worker-repeat-20261230-095244.log`. Chín bài còn lại cần bộ mẫu ngoài, bản cài đặt hoặc phép đo riêng và được kiểm ở lượt sau. Không cộng số bài hồi quy vào số lệnh.
- Ứng dụng debug tạo và đọc lại `lamynus-three-routes-20261230-094505.lamx` với cùng bốn đối tượng, cùng mã kiểm tra tài liệu và mã thoát 0. Lượt dùng DLL trong `three-routes-dll-20261230-094456.log` bị gián đoạn khi Cargo thay DLL bằng bản không xuất hàm đăng ký. Không dùng lượt đó làm bằng chứng đạt. Lượt chạy lại giữ một bản riêng trong target/debug và so SHA-256 trước và sau.
- Kiểm Python về menu, biểu tượng và điều khiển đạt 33/33 trong `menu-python-20261230-094632.log`. Mục kiểm công cụ rà soát nguồn cần đúng tên tệp của tài liệu Rhino 5. Tệp cục bộ mang tên khác nhưng khớp số byte và SHA-256 đã công bố trong mã kiểm tra. Chạy lại 11/11 bài đạt trong thư mục tạm với tên chuẩn, xem `menu-python-audit-20261230-094703.log`. Giữ nguyên tài liệu gốc và chính sách rà soát.
- Lượt DLL riêng `three-routes-pinned-20261230-095326.log` đạt **274/274**. Cả 274 bài đều nạp gói đã cài trong thư mục tạm. Cùng 289 vị trí, 285 mã và cùng các phép đo như lượt gộp. Ba bài chỉ kiểm bước mở và danh mục chạy riêng trên bản liên kết trực tiếp. SHA-256 của DLL ở lượt này là `D133705CFEA127253AC01AD3FF6E3C05DB3101728F9CD7B444070C72A08231F8`. Sau lần biên dịch lại, mã SHA-256 của tệp mới có thể khác.

## Hàng trên

Đối chiếu Book 1 trang 14, 17, 24–26, 89–131 và [các ca chuột đã phân tích theo lệnh](2026-12-30-menu-mouse.md). Đếm các mục của bốn bảng riêng với 289 vị trí chính. Bỏ Blueprint thuộc SubD. Với Custom và Reset, kiểm hành vi chỉnh bảng và khôi phục giao diện riêng.

| Bảng | Đang bật | Tổng | Kết quả kiểm |
|---|---:|---:|---|
| File | 13 | 13 | Tạo tài liệu mới, trạng thái mở và lưu, yêu cầu nhập tệp, điều kiện xuất và gửi, chế độ của User Library, mở Notes và thiết lập in. |
| View | 13 | 14 | Chọn ảnh, camera khi khôi phục, đồng bộ và về tâm, Crosshairs, View Manager, lời nhắc phóng, hiệu chuẩn và tên tệp. Zoom Extents và Selected báo thiếu phạm vi khi không có vật. |
| Utilities | 22 | 22 | So khớp đích, các bước chọn, từ chối khi thiếu dữ liệu và kiểm riêng kết quả trên vật mẫu. |
| Measure | 17 | 17 | So khớp bước đầu và đo kết quả qua CMD, menu và mục History do lệnh tạo. |
| **Tổng** | **65** | **66** | System 6 HD 3 View chưa có thông số hiệu chuẩn nên vẫn bị vô hiệu hóa. |

- [Phép so bước đầu](../../crates/lamynus-app/src/ui/test_mouse/upper.rs) dùng tài liệu mới, nhấn từng biểu tượng và đối chiếu trạng thái với CMD và History được nạp mã để kiểm đường gọi. Với File và View, chỉ xác nhận các trạng thái nêu trên. Không tự gửi tài liệu đi, in ra máy in, ghi đè tệp hoặc thay đổi hiệu chuẩn máy. Hai mục User Library dùng [thư mục riêng](../../crates/lamynus-app/src/ui/user_library/tests.rs).
- Lượt `cargo-20261230-095110-561150-20364.log` cho thấy 19 mã gõ đầy đủ bị từ chối dù nút bấm chạy được. Hai mã Utilities là AnalyzeDirection và AnalyzeBoundingBox, 17 mã còn lại nằm trên Measure. Đã nối mã đầy đủ với ánh xạ biểu tượng sẵn có sau các bí danh. Với File, giữ các lệnh New, Open, Save, SaveAs và nhận cả mã của biểu tượng. Kiểm lại cả 65 mục bật trong `cargo-20261230-095611-588309-44384.log`. Bộ này có 42 bài đạt, một bài User Library thiếu đường dẫn bộ chuyển đổi. Sau khi kiểm SHA-256 và khai báo bộ chuyển đổi bằng biến môi trường tiến trình, bài tạo, xem trước, nhập và mở 3DM đạt trong `menu-library-20261230-100050.log`.
- [Bài Measure](../../crates/lamynus-app/tests/measure_ui/replay.rs) có đủ 17 vị trí và Bounding Box, đạt cùng ba bài giao diện trước trong `cargo-20261230-100036-732859-40076.log` (7/7). Bấm lại mục vừa tạo, kiểm góc 90°, khoảng cách và chiều dài 5 mm, bán kính 5 mm và hộp 3 × 4 × 0 mm có tâm (1,5, 2, 0). Với bản ghi kích thước, kiểm các giá trị ngang 3 mm, đứng 4 mm, góc 90°, xoay 4 mm, theo đường 5 mm, đường kính 10 mm và bán kính 5 mm. Kiểm Leader, Text Block, giữ ID sau khi sửa, chữ về tâm và cao 4 mm. Các phép đọc không thêm Undo, hủy chế độ liên tục hoặc từ chối bán kính không thay lệnh vừa thành công.


## Kết quả Utilities

Lượt cuối `cargo-20261230-100639-674978-47032.log` đạt **53/53** bài giao diện, gồm cả bài 3DM. Lượt này dùng đúng bộ chuyển đổi đã kiểm SHA-256. Có 63 mục so trạng thái ban đầu qua ba đường, cộng hai mục thư viện trong bài riêng. Các bài có kết quả ghi bên dưới dùng mục History do lệnh vừa chạy tạo ra. Chuột là sự kiện egui. Một số bài chọn sẵn vật hoặc nhập thông số qua bộ điều khiển.

| Vị trí theo thứ tự hiển thị | Phép thử sau khi lệnh chạy |
|---|---|
| 1–3 · Direction, Select Bad Objects, Check | Đảo đường từ (1, 2, 1) đến (4, 6, 1) và đo đầu mới. Kiểm báo cáo không có vật lỗi trên mẫu hợp lệ. Mẫu mặt cắt nhau được nhận là vật lỗi. |
| 4–6 · Show Edges, Split, Merge | Mở lại Show Edges với 7 cạnh, 6 cạnh hở và 1 cạnh không đa tạp. Kiểm hai đỉnh mới ở tham số 0,25 và 0,75. Biên có 4, 6 rồi 5 đỉnh. |
| 7–9 · Join, Unjoin, Make2D | Ghép hai mặt thành một hình có 7 cạnh, 6 cạnh tự do. Tách lại thành hai mặt có 4 cạnh mỗi mặt. Đường bao khối 4 × 6 × 8 mm khi nhìn từ trên có chu vi 20 mm. |
| 10–13 · Bounding Box, Center, Group, Ungroup | Đo hộp theo bài Measure. Với trục XZ, tâm (2, 4, 6) về (0, 4, 0). Hai vật được nhóm rồi bỏ nhóm trong các giao dịch riêng. |
| 14–15 · Extract Bad Surface, Show Z Buffer | Giữ mặt nguồn và lấy hai mặt lỗi diện tích 18 mm² mỗi mặt. Bật, tắt hiển thị độ sâu trong khung đang dùng, không đổi hình. |
| 16–18 · Fill Hole, Fill Holes, Align Mesh Vertices | Lưới 4 mặt thành 6 mặt khi vá một lỗ, 8 mặt khi vá cả hai. Kiểm vị trí chung của cặp đỉnh đã căn chỉnh. |
| 19–22 · Mesh from NURBS, Reduce Mesh, Apply Mesh UVN, Extract Render Mesh | Lưới phẳng 8 × 6 mm, giảm số mặt cầu, ánh xạ theo pháp tuyến có giữ UV, so đỉnh, tam giác và phép đặt với lưới hiển thị. |

[Phép thử dùng chung](../../crates/lamynus-app/src/ui/test_mouse.rs) kiểm 14 mục với cả Undo và Redo, cộng các báo cáo chỉ đọc. Các ca còn lại nằm trong [phân tích cạnh](../../crates/lamynus-app/src/ui/edge_analysis.rs), [nối cạnh](../../crates/lamynus-app/src/ui/edge_join.rs), [sửa lưới](../../crates/lamynus-app/src/ui/mesh_edit.rs) và [đo](../../crates/lamynus-app/tests/measure_ui/replay.rs). Không cộng các ca trùng để tính thêm lệnh.

Khi có cập nhật đối tượng phụ thuộc, Direction và Center dùng cùng cơ chế chờ tác vụ History thành công với các lệnh đá. ReduceMesh giữ mã phiên khi lặp và dùng đúng mã biểu tượng Utilities. Phép đo liên tục đang chạy, hủy, lỗi và thao tác xem trước không thêm mục lặp.

## Kiểm tra hồi quy và tệp đã lưu

- Lượt `cargo-20261230-100421-514366-30792.log` đạt 277/277 bài. Đối chiếu 795 tổ hợp vị trí và đường gọi của 265 nút với mã trong bảng. Ba bài gộp kiểm thêm 24 vị trí gồm các đường cơ bản, hai hình chiếu và khối cơ bản. Không có mã lệch. Các lần chạy bổ sung cho cùng một nút chỉ đếm một lần.
- Lượt `cargo-20261230-100656-475703-28040.log` gồm 36 bộ, đạt 1.278 bài, bỏ qua mặc định 21 bài. Nhật ký `menu-ignored-20261230-101647.log` ghi 19 bài đạt khi cấp các bộ mẫu, bản cài Matrix, tiến trình BRep và điều kiện đo riêng. Hai bài còn lại được kiểm dưới đây. Không cộng dồn các lượt kiểm lại vào tổng số lệnh.
- Đo chiều dài trên trụ ở mức chia 994 đoạn hiển thị. Trung vị 5 lần xác thực một đoạn là 0,3189 ms, xác thực toàn bộ là 5,81 ms. Đây là hai lượng công việc khác nhau trên bản debug. Số đo này không cho biết mức tăng tốc của bản phát hành.
- [Ellipsoid](../../crates/lamynus-app/tests/solid.rs) dùng tệp gốc lưu từ ứng dụng. Đường đọc cũ của bài thử không phục hồi được BRep. Đổi sang cùng bộ mở tệp với File Open, giữ nguyên tệp và ngưỡng sai số tương đối 10⁻¹⁰. Kết quả có một khối kín, không có cạnh hở, thể tích 100,530964914874 mm³. Xem `menu-ellipsoid-20261230-101754.log` và `cargo-20261230-101835-802252-7228.log`.
- [Boolean Bezel](../../crates/lamynus-app/tests/gem_edits.rs) ban đầu thiếu dung sai bản vẽ ở bước Flow. Sau khi dùng dung sai mẫu và đường dẫn tạm hợp lệ, gặp lỗi thật khi lưu khối đã cắt trong `cargo-20261230-101922-161657-42284.log`. [Tác vụ cắt](../../crates/lamynus-app/src/session/gem_style_worker.rs) nay dùng chung [hàm xác thực BRep](../../crates/lamynus-app/src/session/solid.rs) với Solid, tận dụng bộ nhớ đã cấp cho hình đầu vào. [Bước áp dụng](../../crates/lamynus-app/src/session/gem_edits.rs) giữ chứng cứ xác thực theo từng khối sau khi giao dịch thành công. Không bỏ qua điều kiện kiểm tra khi lưu.
- Trước khi sửa Boolean Bezel, 67/67 bài với DLL xuất cho Windows đạt trong `final-native-menu-20261230-101535.log`. Lượt đó có 60 bài trang sức và khối lượng, cùng 7 bài chạy gói cài đặt. Ca cắt vành theo kiểu Matrix đã lưu cần bộ mẫu cục bộ và nằm trong nhóm chạy riêng.
- Sau khi sửa, ba bộ Gem Edits, Gem Placement và Solid đạt lần lượt 103, 261 và 202 bài trong `cargo-20261230-102622-970591-44772.log`. Khi chạy thêm các bài cần mẫu cục bộ, 7 bài Gem Edits và 9 bài Gem Placement đạt trong `menu-extra-final-20261230-102905.log`. Bài Ellipsoid đạt trên bản biên dịch hiện hành trong `menu-extra-ellipsoid-20261230-103022.log`.
- Lượt `cargo-20261230-102603-232199-45956.log` qua được bước xác thực, rồi dừng do chi phí giữ hình, Undo và dữ liệu lưu vượt ngân sách mặc định 256 MiB của bài thử. Dùng `lamynus_app::document_limits()` cho bản vẽ này để tuân theo ngân sách của ứng dụng và cấu hình máy đang chạy. Chính sách giới hạn của ứng dụng không thay đổi. Chưa kiểm chứng thao tác lưu mẫu này với ngân sách 256 MiB.
- `cargo-20261230-103000-946421-20092.log` kiểm thành công trên ngân sách của ứng dụng. Bài thử từ chối áp dụng khi mẫu thay đổi sau lúc xem trước, tạo hai vành và tám chấu, kiểm lưu và nạp lại kiểu, Match và Undo. Trong cả hai chế độ Flow sao chép và di chuyển, mở lại bản vẽ, kiểm vị trí và liên kết với đá, rồi kiểm Undo trên tài liệu đang sửa. Như vậy 21/21 bài bỏ qua mặc định đã đạt khi chạy riêng với đúng điều kiện.

## Bản Windows sau khi sửa

Tạo lại `target/debug/lamynus.exe` và `target/debug/lamynus_matrix.dll` với `-j 2` trong `cargo-20261230-103030-174156-40056.log` và `cargo-20261230-103040-256956-39792.log`. Cả hai bản biên dịch thành công, còn cảnh báo. Bản kiểm thử dùng gói DLL nằm trong `cargo-20261230-102641-302514-46276.log`.

- `lamynus-menu-final-20261230-103257-create-fixture.log` và `lamynus-menu-final-20261230-103257-audit.log` cùng trả mã 0, khớp mã kiểm tra tài liệu và đủ bốn đối tượng.
- `menu-final-dll-20261230-103300.log` đạt 26/26 trên DLL xuất của bản mới. Gồm kiểm gói, bắt điểm, Sweep2, các khối cơ bản, các chế độ Box và Sphere, Boolean, Load Style, Save Style, Match, Flow, Bezel và Finger Cylinder. So SHA-256 trước và sau khi chạy. Lượt này tập trung vào các nhóm vừa sửa.
- SHA-256 của `lamynus.exe` là `237F2F2DD53E90A51578A43C38FBF5188E474CF6CC4A6CDFBA2CC0DA54D410C9`. SHA-256 của `lamynus_matrix.dll` là `357E0BEDD5103180A01C26167F0513F5EBAA16C4FD2B3CC04D9AA070FD1BAF3F`.
- `menu-prune-20261230-103231.log` giữ 10 lượt mới nhất và 262 lượt cũ còn được trích dẫn. Không có lượt thừa để xóa.
- Kiểm tra khoảng trắng trong các tệp đã sửa đạt ở `menu-diff-20261230-103602.log`. Rà soát mã nguồn công khai `public-source-menu-20261230-103607.log` kiểm 16.735 tệp, 603 liên kết biểu tượng và 602 tệp SVG, không báo lỗi.
