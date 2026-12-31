# Kiểm tra chuột Windows, DPI và tùy chọn LAMYNUS

Ngày 30/12/2026. Xem [từng lệnh và tiêu chí hình học](2026-12-30-command-routes.md), [từng nút trong lời nhắc đầu](2026-12-30-first-prompt-options.md) và [cách kiểm ba đường gọi](2026-12-30-three-routes.md). Chín nhóm gồm 289 vị trí với 285 mã riêng. Phạm vi bỏ qua menu SubD, Art và Render.

## Trên cửa sổ LAMYNUS

Cửa sổ Windows của bản debug mở tài liệu Untitled mới, vùng ứng dụng 1600 × 1000 px. Bản chạy ban đầu thiếu gói Matrix tại thư mục add-on của bản build. Đã đặt bản DLL có hàm xuất ở `target/debug/addons/lamynus_matrix/` và kiểm tra mã băm. Điều khiển con trỏ và bàn phím bằng sự kiện Windows SendInput. LAMYNUS Live chỉ đọc lại trạng thái và tọa độ. Không thay đổi DPI toàn hệ thống. Mức phóng giao diện được trả về ban đầu, các đối tượng thử đã được Undo trước khi đóng.

1. Chọn Solid, Box và bấm Center trên dòng lệnh. Đặt tâm và góc trong Looking Down rồi chốt chiều cao trong Through Finger. Khối có kích thước xấp xỉ 19,991 × 12,032 × 8,006 mm.
2. Trước khi sửa, gọi DupEdge từ CMD rồi bấm hai cạnh mặt trên. Bấm trái trượt ra nền làm mất cả hai cạnh. Enter sau đó tạo một đường theo lưới hiển thị. Đã tách trường hợp chọn cạnh BRep khỏi trường hợp trích cạnh đặc trưng của lưới theo [hướng dẫn DupEdge](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsDuplicateEdge.md).
3. Sau khi sửa, bấm Curve trang 2 ô 19, chọn hai cạnh trong Perspective, bấm trượt rồi nhấp phải. Undo một bước và gọi từ chính biểu tượng History vừa tạo. Enter khi chỉ mới chọn cả khối vẫn chờ chọn cạnh. Chọn hai cạnh rồi Enter. Undo rồi nhập DupEdge vào CMD, phóng giao diện từ 100% lên 150% trong khi đang chọn, chọn lại hai cạnh, bấm trượt rồi Enter.
4. Mỗi lần có một BRep nguồn và hai đường NURBS bậc 1. So trực tiếp dữ liệu của ba kết quả sau khi sắp theo độ dài cho cùng hai đoạn dài 12,031602709 và 19,990970655 mm. Đỉnh chung ở (−10,050437359, 6,062076749, 8,005643341) mm. Mỗi lần chỉ thêm một bước Undo. Dữ liệu cục bộ trong `build/logs/lamynus-mouse-20261230-fixed-{menu,history,cmd150}.json`.

Bấm trượt giữ cạnh đã chọn. Gumball và nhãn khối tạm ẩn khi lấy cạnh. Thanh trạng thái đếm cạnh. Sau lượt trên còn phát hiện lỗi báo thiếu cạnh không tự hết và thông báo dời Command Search lặp khi zoom. Đã chuyển riêng nhắc chọn cạnh sang cảnh báo có thể tiếp tục, giữ nguyên cơ chế xác nhận lỗi khác và ngừng dời hộp tìm kiếm đang ẩn. Bài kiểm tra tự động xác nhận bộ đếm sau khi sửa lựa chọn, thao tác bỏ chọn và tọa độ các đầu mút với dung sai 10⁻⁷ mm.

Trong một tài liệu trống khác, phóng LAMYNUS lên 150%, mở Gems → Gem Loader, mở Material and body và cuộn danh sách đến Tanzanite. Chọn Emerald Square, bấm Apply. History trở về đúng vị trí. Kiểm tra bản ghi cho thấy một BRep trên Gem 01, kiểu diamond và hình emeraldsquare, dài và rộng 6 mm, độ sâu 3,8466640949 mm, góc 1,32 mm, vật liệu tanzanite. Chỉ có một giao dịch. Undo và bấm lại biểu tượng History. Bấm Material trên CMD, nhập tanzanite rồi Enter. Bộ chọn bên trái đổi đúng. Nhập Shape=Asscher lúc này phát hiện lỗi “invalid gem shape” dù Cut=Asscher đã đạt trước đó.

Đã cho trình đọc GemShape nhận tên Asscher và dùng cùng thao tác chọn mẫu cho ô hình, Shape và Cut trong Loader. Mẫu quyết định độ sâu và bán kính góc khi đổi hình. Trang kích thước giữ mục đang chọn. Thêm bài kiểm cả ba cách viết Shape=Asscher, Cut=Asscher và Shape=Emerald Square qua Menu, CMD và History, không ghi đè Size để tránh che lỗi độ sâu. Đã loại hàng soạn thảo ẩn khỏi phép tính vùng cuộn lịch sử chữ. Bảy bài kiểm vùng nhập bao gồm kéo chọn, gõ Unicode, IME và dán văn bản dài.

Kiểm lại trên bản Windows đã sửa. Từ CMD ở 100%, nhập _gvBuilderGemLoader _Material=tanzanite _Shape=Asscher rồi bấm Enter trên dòng lệnh. Undo, phóng lên 150%, bấm Icon History, nhập riêng Shape=Asscher và Material=tanzanite, xác nhận bằng phím Enter. So với lần chọn trực tiếp từ menu, cả ba có cùng thông số gem, màu, vị trí, lớp và số đỉnh, cạnh, mặt là 57, 112, 57. Mã riêng của đá, mặt, cạnh khác nhau theo từng lần tạo. LAMYNUS Live chỉ trả số lượng phần tử topo của BRep. Kiểm tra này không so sánh các mặt theo từng điểm. Nhật ký cục bộ trong build/logs/lamynus-mouse-20261230-gem-{window,cmd,history}.json.

## Tỷ lệ và vùng bấm

[Khung kiểm thử](../../crates/lamynus-app/tests/addon_session/menu_finish.rs) đặt `LAMYNUS_TEST_MENU_DPI` với số điểm logic bằng 1600 × 1000 chia cho tỷ lệ. Kiểm tra tỉ lệ egui nhận được ở từng khung hình. Bộ kiểm giao diện Rust nạp Matrix DLL khi đặt LAMYNUS_TEST_MATRIX_DLL. Một số lượt riêng dùng add-on liên kết trực tiếp, ghi rõ bên dưới. Sự kiện egui do bộ kiểm thử phát, còn các thao tác trên cửa sổ Windows được liệt kê riêng ở trên.

| Phạm vi | Kết quả | Nhật ký trong build/logs |
|---|---|---|
| 125%, chín nhóm | 275/275 bài | `menu-dpi-125-20261230-132611.log` |
| 150%, chín nhóm | 275/275 bài | `menu-dpi-150final-20261230-132633.log` |
| 150%, hộp thoại Surface | 4/4 bài | `menu-dpi-dialogs150-20261230-133427.log` |
| 150%, Gem Loader và các ca sửa | 13/13 bài | `menu-dpi-150verify-20261230-133918.log` |
| 150%, tùy chọn ngay trong lời nhắc | 14/14 bài, 2.508 lần bấm | `menu-dpi-options150b-20261230-134704.log` |
| 200%, chín nhóm và hộp thoại Surface | 280/280 bài | `menu-dpi-200final-20261230-135003.log` |
| File, View, Utilities, Measure | 63 đích và 2 mục User Library ở cả 125% và 150% | `menu-dpi-top125-20261230-133445.log`, `cargo-20261230-132744-710416-12504.log` |
| 150%, nhắc lệnh sau khi đổi cách cuộn | 14/14 bài, 2.508 lần bấm | `menu-dpi-inline150last-20261230-141354.log` |
| 150%, tám ô Builder có dải nút dài và nhóm Gems | 7/7 bài, 315 lượt bấm nút và 234 lượt bấm trong lời nhắc, có đo kết quả sau Reset | `cargo-20261230-142011-098811-39196.log` |
| 200%, hình học, trạng thái và bốn hộp thoại | 283/283 bài với DLL | `menu-dpi-full200last-20261230-141350.log` |
| 200%, File, View, Utilities, Measure và cuộn thanh bên | 11/11 bài, 63 đích và 2 mục User Library | `menu-dpi-top200last-20261230-142202.log` |
| 200%, kiểm lại gói Matrix có tên Asscher | 11/11 bài | `menu-dpi-package200-20261230-142527.log` |

Số bài không bằng số biểu tượng vì một số bài kiểm nhiều lệnh. Bài hình học dùng mục History do menu thực sự tạo. Bài kiểm tra khởi động hàng trên dùng History nạp sẵn. Chỉ kiểm tra trạng thái chờ với lưu, in và gửi tệp. System 6 HD 3 View vẫn bị khóa do chưa có hiệu chuẩn.

Ở 150%, trước khi sửa có 106/275 bài thất bại. Nhiều bảng cuộn thanh bên để hiện tham số và để History ngoài tầm bấm sau khi đóng. Thanh bên giờ trả về chỗ cũ trừ khi người dùng tự cuộn. Co chiều cao nội dung không tính là tự cuộn. Bài thử nhấp phải cạnh hộp thoại dùng góc trống của Through Finger vì giữa khung có thể bị che. Lượt giữa còn hai lỗi Gem Loader và Prong on Surface. Đã xử lý giới hạn cuộn và chọn vị trí hiện bảng lần đầu theo khung nhìn đang hoạt động, giữ vị trí đã lưu.

Ở 200%, lượt thăm dò đầu đạt 9/12. Hai vùng chỉnh số nổi của Loft và Gem Cutter đón cú bấm lấy đối tượng. Bảng Prong on Surface che điểm đặt. Trên khung hẹp dưới 360 điểm logic, ô chỉnh nhanh trong viewport tạm ẩn khi chọn đối tượng. Các trường trong Builder và CMD vẫn dùng được. Bảng chấu có thể thu gọn bề ngang ở lần mở đầu. Cả ba trường hợp đạt trong `cargo-20261230-133736-664047-43924.log`.

Lượt rộng ở 200% đạt 268/276 trong `menu-dpi-200all-20261230-133911.log`. Đã đặt lần đầu bảng thông số ở phía xa vùng chọn, cho hàng OK, Cancel và Preview tự xuống dòng khi thiếu chỗ. Chỉnh kịch bản chọn góc trống để xác nhận, chọn đúng đối tượng khi trùng hình chiếu và phóng to đường dẫn ngắn 0,8 mm. Các ca bị ảnh hưởng đạt 15/15 trong `cargo-20261230-134808-424749-45180.log` rồi chạy lại toàn bộ kèm bốn hộp thoại. Các lượt ở mỗi tỷ lệ là ảnh chụp kết quả tại thời điểm ghi nhật ký, các thay đổi muộn có lượt kiểm riêng.

## Tùy chọn và thao tác tiếp theo

[Bài kiểm tra lựa chọn](../../crates/lamynus-app/tests/addon_session/menu_finish/option_routes.rs) chạy với bản vẽ trống mới cho từng nút ở từng đường gọi. CMD gửi tên qua bộ điều khiển. Menu bấm biểu tượng thật trong egui. History nạp sẵn mã để vào đúng bước đầu. So kết quả gồm lời nhắc, nội dung đang nhập, danh sách lựa chọn, số đối tượng và trạng thái lệnh. Một số nút như Undo hoặc Enter có thể yêu cầu thêm dữ liệu. Lựa chọn dạng số có thể chỉ điền tên trường.

| Nhóm | Ô có tùy chọn / tổng số ô | Chữ trong lời nhắc | Nút trên CMD | Lượt bấm cả ba đường |
|---|---:|---:|---:|---:|
| Curve | 34/59 | 122 | 0 | 366 |
| Surface | 17/40 | 46 | 0 | 138 |
| Solid | 39/43 | 184 | 27 | 633 |
| Transform | 21/40 | 0 | 27 | 81 |
| Builder | 20/20 | 0 | 203 | 609 |
| Tools | 24/29 | 140 | 0 | 420 |
| Gems | 35/35 | 286 | 0 | 858 |
| Setting | 12/12 | 46 | 47 | 279 |
| Cutters | 10/11 | 12 | 34 | 138 |
| Tổng | 212/289 | 836 | 338 | 3.522 |

So trạng thái sau khi bấm có thể bỏ sót trường hợp cả ba đường cùng không nhận chuột. Đã kiểm thêm tên nút thực sự tới hàm xử lý trong cấu hình test-fixtures. Tìm thấy 15 lựa chọn của Tools và ba mục File, Apply, Cancel của Gem Map bị bảng nổi chắn. Đặt vùng bảng dưới CMD. Lượt riêng Tools đạt 420/420. Lượt đủ chín nhóm xác nhận cả 2.508 lần vào đúng hàm và so trạng thái sau bấm. Các phản hồi yêu cầu thêm đối tượng hoặc dữ liệu vẫn được tính là đã nhận nút. Ví dụ Preserve=No của Bezel Cutter cần bật Boolean và chọn đối tượng cắt.

Dải nút phía trên CMD được kiểm riêng. Trong `cargo-20261230-135946-590168-28612.log` ở 150%, 11 nút trong Eternity, Signet, Clay Signet, Text On Curve và Raised Band mất 33 lượt bấm. Hàng nút giờ xuống dòng và có thanh cuộn riêng. Bản thử đầu tiên sau khi xuống dòng vẫn che chỗ nhập do vùng lịch sử chiếm tối thiểu 64 điểm logic. Bỏ giới hạn này và kiểm tra hai vùng độc lập. Trên Windows ở 200%, mở Builder → [Signet](../../addons/matrix/addon/commands/Builder/BuilderSignet.md), cuộn đến cuối, bấm BottomCutAngle, gõ 36 và Enter. Cả nút phía trên và ô bên trái đổi từ 45° thành 36°. Đã nhập lại 45°, hủy Signet và trả tỷ lệ về 100%.

Ở 200%, `cargo-20261230-141328-265728-33260.log` kiểm 338 nút bổ sung, 1.014 lượt bấm và ba bài kiểm hình học, tổng 16/16 bài đạt. Lượt này chạy với add-on liên kết trong tiến trình. Các bài hình học kiểm thêm Copy sau khi chọn nguồn ở [Scale 1D](../../addons/matrix/addon/commands/Transform/TransformScaleScale1D.md), [2D](../../addons/matrix/addon/commands/Transform/TransformScaleScale2D.md), [3D](../../addons/matrix/addon/commands/Transform/TransformScaleScale3D.md) và Origin, NumberOfItems, Angle của [Array Polar](../../addons/matrix/addon/commands/Transform/TransformArrayPolar.md). Kiểm tra giữ nguyên đoạn nguồn, điểm cuối của bản sao, phép xoay 90° và lịch sử Undo/Redo. Nút Accept bị khóa khi không có preview được loại khỏi phép đếm. Hai loại nút không trùng nhau ở các phiên mở này.

Ở [Gem on Surface](../../addons/matrix/addon/commands/Gems/BuilderGemOnSurface.md), Reset có thể bấm ngay lúc chưa chọn mặt nhưng trước đây trả lỗi cú pháp. Cho phép đặt lại tham số ở bước này như khi đặt thủ công, các phím thao tác trên mặt vẫn cần mặt đích. Bài kiểm đặt Angle, VerticalOffset và Spacing rồi Reset kiểm không đổi tài liệu hoặc số bước Undo. Lượt `cargo-20261230-141720-951503-45232.log` đạt 281 bài về đặt đá và nhập lệnh.

[Gem Loader](../../addons/matrix/addon/commands/Gems/BuilderGemLoader.md) có thêm mẫu kiểm từng kiểu cắt. Sáu vật liệu trước đây bị từ chối gồm moissanite, CZ, garnet, aquamarine, peridot và tanzanite. Đã dùng chung bảng màu cho bộ chọn và CMD, giữ nguyên màu cũ, bảo toàn mục Clear và giữ nguyên bảng tỷ trọng. Màu của sáu vật liệu mới là màu gợi ý hiển thị do người triển khai chọn. Asscher dùng EmeraldSquare theo ánh xạ hình học sẵn có. Thử 14 cặp kiểu cắt và vật liệu, bao gồm cả 12 vật liệu trong hướng dẫn. Mỗi cặp chạy đủ ba đường với Size, Width=0, đặt thử, U, đặt lại, xác nhận và Undo/Redo. Kiểm loại, màu, vật liệu, kích thước, vị trí và phạm vi lưới. Có bài BRep riêng cho đá tròn. Xem `cargo-20261230-133337-282869-32700.log`.

## Lựa chọn trước khi bấm đối tượng

Lượt 200% đầu cho nhóm chữ đạt 2.499/2.508 lần bấm trong menu-dpi-inline200-20261230-142617.log. [Gem on Curve Advanced](../../addons/matrix/addon/commands/Gems/BuilderGemOnCrvAdvanced.md) mất Reset, Enter và Cancel trên cả ba đường gọi vì CMD dành hẳn một dòng cho lịch sử. Khi thiếu chỗ, lời nhắc được dùng thêm phần này. Vùng gõ vẫn là một dòng cuộn ngang khi đang soạn.

Quan sát trạng thái còn phát hiện lựa chọn nhận chuột nhưng giữ nguyên giá trị. Lúc chưa chọn đối tượng, bộ xử lý chung chỉ giữ cờ Yes/No. Đã dùng cùng hàm xác nhận giá trị cho lựa chọn, cờ và số có giá trị tường minh trước và sau khi chọn. Thêm phép so giá trị trả về và nhãn trong bảng. Các ca sau kiểm cả giá trị mong đợi sau khi bấm, ngoài việc so ba đường gọi.

| Theo hướng dẫn | Cách kiểm |
|---|---|
| [Refit to Tolerance](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsRefitToTolerance.md) | OutputLayer chuyển sang Current |
| [Through Points](../../addons/matrix/addon/commands/Curve/CurveFreeFormThroughPoints.md) | CurveType sang Interpolated, Knots sang SqrtChrd |
| [Curve to Lines](../../addons/matrix/addon/commands/Curve/CurveConvertCurveToLines.md) | Output sang Arcs |
| [Soft Edit Surface](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsSoftEdit.md) | DirConstraint sang SrfNormal |
| [Adjust Closed Surface Seam](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam.md) | Direction sang V |

Hai bài mới tái hiện lỗi trong cargo-20261230-142853-397773-35224.log. [Through Points](../../crates/lamynus-app/tests/addon_session/menu_finish/three_routes.rs) dùng ba điểm tại (−4, 0, 0), (0, 2, 0), (4, 0, 0) và bậc 2. Nội suy phải qua (0, 2, 0) trong dung sai 10⁻⁶ mm. Đường dùng ba điểm làm điểm điều khiển chỉ đạt y = 1 ở giữa.

Ở [Scale](../../crates/lamynus-app/tests/addon_session/menu_finish/transforms.rs), cú bấm thứ hai từng bị lấy làm điểm gốc. Ba kiểu Scale bây giờ nhận nhiều nguồn, chờ Enter hoặc nhấp phải để chốt rồi mới lấy gốc. Nguồn chọn sẵn vẫn đi thẳng sang chọn gốc. Scale 1D còn cho nhập hệ số sau khi chỉ phương. Với Copy bật, nhân hai một đoạn từ gốc đến (2, 3, 4) và điểm (−3, 2, 1). Kiểm cả bản gốc, số bản sao, hai đầu đoạn, độ dài, tọa độ điểm trong dung sai 0,001 mm và Undo/Redo. Ở Scale 1D, hướng Y dùng đoạn tham chiếu dài 3 mm. Hệ số 2 cho đầu đoạn (2, 6, 4) và điểm (−3, 4, 1). Bài riêng thử gốc khác 0 và kiểm hệ số 0 bị từ chối.

Lượt đầu sau khi sửa đạt 49/50 bài nhưng làm Move chờ thêm Enter, xem cargo-20261230-143214-571759-21484.log. Đã giới hạn thay đổi bước chọn nguồn ở ba lệnh Scale. Lượt kiểm lại tại 200% đạt 50/50 bài trong cargo-20261230-143459-738922-39416.log. Bộ kiểm CMD và menu Transform đạt 57/57 trong cargo-20261230-143416-272359-45736.log. Trước khi thu hẹp thay đổi, bốn thư viện geom, curve-tools, surfaces và transform đã đạt 223/223 trong cargo-20261230-143106-935077-15520.log.

## Kiểm tra hồi quy

Lượt đầu đạt 686 bài Rust và 11 bài yêu cầu worker trong `cargo-20261230-132830-021251-14088.log` và `menu-extra-workers-20261230-133859.log`. Sau sửa Shape và vùng lịch sử, 517 bài về nhập lệnh, tùy chọn và gem đạt trong `cargo-20261230-140032-329582-44772.log`. Thư viện mẫu đá đạt 29/29 trong cargo-20261230-140540-799984-11324.log. Không cộng dồn các lượt vì có bài chạy lại. Kiểm tra công cụ xuất biểu tượng đạt 28/28 trong `menu-python-dpi-20261230-134947.log`.

Khi bật gpu-sphere để kiểm tra lựa chọn, phát hiện mẫu đối tượng lồng nhau vẫn đưa BRep chưa tách vào tài liệu. Mẫu giờ đưa hình học chuẩn vào định nghĩa, cấp dữ liệu hiển thị cho bộ điều khiển và kiểm mặt của hai bản sao dùng chung định nghĩa. Bài kiểm riêng đạt trong `cargo-20261230-141527-942626-45384.log`. Thay đổi giới hạn ở mẫu kiểm tra và tính năng kiểm tra tùy chọn.

## Kiểm lại với bố cục lưu trên máy

Bốn bài ở 200% trong menu-dpi-values200-20261230-143347.log đạt 366 lượt chọn Curve, 138 Surface, 237 Gems và 126 nút Builder. Trong đó có sáu phép kiểm giá trị cụ thể ở bảng trên. Với DLL, menu-dpi-installed200-20261230-143754.log đạt 15/15 bài, gồm 237 lượt Gems, 138 Surface và 189 lượt Builder. Như vậy chín lượt bị mất trong nhóm Gems của lần chạy đủ 2.508 lượt ở 200% đã được kiểm lại trong cả nhóm bị ảnh hưởng. Không cộng số lần thử lại vào tổng 3.522 lượt của bảng.

**Trên Windows có khác biệt với cấu hình kiểm thử.** Chiều cao khung Command đã lưu là 64 điểm logic, mặc định của khung kiểm là 90. Trên bản trước, ở 200% chữ Reset hiện trong hướng dẫn nhưng bấm chỉ đặt con trỏ, còn danh sách nút thật bị đẩy ra dưới. Khi chưa có đường cong, Advanced và Multi giờ hỏi chọn đường và hiển thị lựa chọn như các lệnh đặt đá dọc đường khác. Với lời nhắc dài hơn khung, cho cuộn phần lời nhắc độc lập, bắt đầu ở cuối để thấy nút. Vùng bấm dùng cùng độ dời với văn bản. Giữ nguyên chiều cao lưu trên máy.

Mở lại bản Windows cuối với tài liệu mới ở 200%, vào Gems ô 3. Lời nhắc còn hai dòng. Bấm Reset trong CMD thấy bản ghi Reset, bấm Enter khi không có nguồn thấy thông báo thiếu vị trí đặt đá, bấm Cancel trở lại Command với bốn khung nhìn trống. Đóng thông báo, trả về 100%, đóng cửa sổ. [Bài kiểm khung 64 điểm](../../crates/lamynus-app/tests/addon_session/menu_finish/gems.rs) còn thử trường hợp có đường chọn sẵn, cuộn hai chiều ở 200%, bấm Cancel, xác nhận bản vẽ không đổi và không có bước Undo.

| Lượt kiểm sau khi sửa khung 64 điểm | Kết quả | Nhật ký trong build/logs |
|---|---|---|
| Đặt đá trên đường, nội suy và Scale, liên kết trực tiếp | 8/8 | cargo-20261230-144131-792992-44600.log |
| Khung 64 điểm, đặt đá, nội suy, Scale với DLL ở 100%, 125%, 150% và 200% | 5/5 ở từng tỷ lệ | menu-dpi-short100-20261230-144339.log, menu-dpi-short125-20261230-144349.log, menu-dpi-short150-20261230-144400.log, menu-dpi-short200-20261230-144410.log |
| Đặt đá, lời nhắc, nhập liệu | 281 đạt, 9 bỏ qua mặc định | cargo-20261230-144159-871048-35116.log |
| Chạy riêng tám bài BRep cần worker | 8/8 | menu-final-workers-20261230-144502.log |
| Bản debug LAMYNUS và DLL có hàm xuất | Biên dịch thành công | cargo-20261230-144258-206259-24912.log, cargo-20261230-144508-432858-14312.log |
| Gói DLL cuối ở 200%, gồm các ca mới và chọn nút phải của Transform | 12/12 | menu-dpi-final200-20261230-144539.log |

Bản chạy cuối dùng target/debug/lamynus.exe và target/debug/addons/lamynus_matrix/lamynus_matrix.dll. SHA-256 của DLL là 357E62C24544D85C412D8E65F13F68739FBDDF3BB4D52B4E9505D4AB7C4602A5. Không thay bản release. Bài flow_carries_imported_bezel_and_remaps_copy chạy riêng với mẫu có sẵn trên máy và đạt 1/1 trong menu-final-style-20261230-144748.log. Đã kiểm đủ chín bài bỏ qua mặc định. Không đưa mẫu riêng vào kho mã nguồn.

## Giới hạn

Các phép kiểm bước đầu không bao trùm mọi nhánh sau chọn đối tượng, ô trong bảng, mọi tổ hợp số, độ chính xác carat từng vật liệu, kéo trên nhiều màn hình hay thao tác chuột phần cứng. Builder và Transform có thể dùng bảng hoặc hỏi thêm sau khi nhận đầu vào. Ưu tiên tiếp theo là chọn nhiều nguồn cho các lệnh Transform ngoài Scale, các mục trong thư viện Builder và đổi DPI giữa hai màn hình. Không dùng số lần bấm làm tỷ lệ hoàn thành thủ công.
