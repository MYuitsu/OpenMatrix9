# Dung lượng bản debug và kiểm tra Profile Placer

Ngày 31/12/2026 trên Windows. Chỉ thao tác trên phiên LAMYNUS debug và tài liệu thử riêng.

## Dung lượng trong checkout

| Vị trí | Trước, GiB trên đĩa | Ngay sau dọn, GiB trên đĩa |
|---|---:|---:|
| Toàn thư mục | 96,82 | 60,23 |
| target/debug | 66,29 | 34,48 |
| target/release | 6,35 | 6,35 |
| build/standalone-validation/ui-artifacts | 10,44 | 5,72 |

**Sau khi build lại và kiểm thử**, dung lượng chiếm trên đĩa khoảng 60,58 GiB, giảm 36,24 GiB so với ban đầu. Phần debug chiếm khoảng 34,84 GiB trên đĩa. Công cụ báo 34,817 GiB khi bỏ qua phần làm tròn. Đã đối chiếu lại 1.345 mã băm và danh sách tệp Release sau các lượt build.

Tổng kích thước nội dung giảm từ 96,51 xuống 83,51 GiB. Số trên đĩa là ước tính theo từng đường dẫn, làm tròn tệp thông thường lên 4 KiB và dùng GetCompressedFileSizeW cho tệp nén. Liên kết cứng có thể được tính nhiều lần. Độ tăng chỗ trống trên cả ổ L phụ thuộc cả các thư mục khác.

- [Công cụ quản lý dung lượng](../../tools/lamynus_build_storage.py) đọc dep-info để nhận diện đúng bài test tích hợp. Khi vượt 35 GiB, giữ hai bản mới nhất cho mỗi tệp nguồn test và loại các bộ cũ hơn. Lượt đầu xóa 292 tệp của 76 bộ, tiết kiệm 13,008 GiB. Đối chiếu sau dọn xác nhận còn đủ 1.006 tệp được bảo vệ trong danh sách kiểm tra.
- Nếu vẫn vượt ngưỡng, nén NTFS các bản biên dịch trong target/debug/deps, ưu tiên tệp ký hiệu. Lần đầu nén 1.763 tệp, tiết kiệm 18,797 GiB. Ngưỡng 35 GiB dùng để kích hoạt dọn, không bảo đảm giới hạn cứng. Số đo của công cụ bỏ qua phần làm tròn tệp thường nên ở mốc này là 34,461 GiB.
- Với nhật ký, dữ liệu dạng văn bản và BMP từ 64 KiB cũ hơn bảy ngày trong hai thư mục bằng chứng, nén tại chỗ. 1.345 tệp tiết kiệm 4,785 GiB. SHA-256 trước và sau của 1.345 tệp trùng nhau. Danh sách đường dẫn, kích thước và thời điểm ghi của 4.142 tệp Release giữ nguyên.
- [Trình chạy Cargo](../../tools/cargo_logged.py) kiểm tra sau build hoặc test debug thành công trên Windows ở target mặc định. Lỗi dọn được báo riêng và giữ nguyên mã thoát Cargo. Khi có thao tác ghi, kiểm tra tiến trình Cargo và rustc, khóa thư mục build, bỏ qua liên kết và đối chiếu lại các tệp sắp dọn. [Mười bài thử](../../tools/tests/test_lamynus_build_storage.py) kiểm chứng khóa, tệp bận, liên kết, nhận diện bài test, giới hạn và nén dữ liệu.
- Xem trước bằng `python tools/lamynus_build_storage.py`. Thêm `--apply` để chạy thật. Nhật ký đầu trong build/logs gồm storage-1231-apply.log, storage-1231-proof.json và storage-1231-unittest.log. Các số trên đã được lưu ở đây để có thể dọn nhật ký cục bộ sau này.

## Kiểm tra trên LAMYNUS

Dựa trên hướng dẫn [Ring Rail](../../addons/matrix/addon/commands/Tools/BuilderRingRail.md) và [Profile Placer](../../addons/matrix/addon/commands/Tools/BuilderProfilePlacer.md). Dùng chuột và bàn phím Windows qua tự động hóa trên cửa sổ LAMYNUS 1600 × 1024. Đọc trạng thái chỉ để đối chiếu kết quả. Bỏ qua SubD, Art, Render và các nút tắt sang SubD.

- Mở Ring Rail tại Tools ô 1, nhập CMD và bấm Icon History sau Undo. Cả ba lượt tạo đường tròn tâm gốc, bán kính 8 mm trong mặt phẳng XZ, mỗi lượt một bước Undo. Sau khi đóng Library, một lần đầu xác nhận ở giá trị mặc định 18 mm. Thử lại nhận 17,25 mm rồi 16 mm khi chưa tạo hình. Chưa tái hiện được lỗi nhận phím ở lần đầu.
- Chọn đỉnh vòng trong Through Finger và mở Profile Placer tại Tools ô 2. Trước khi sửa, CMD nhận Count=4 dù nhãn giới hạn 3 hoặc 5. Giá trị 4 tạo cùng bố cục với 3. Dùng Count=5 và bấm hình Flat. Menu, CMD và Icon History cho cùng tọa độ các điểm điều khiển và phép đặt của sáu đường kín. Hoàn tác về tài liệu rỗng.
- Bố cục 5 gồm các vị trí 0°, 45°, 90°, 180°, 270° và 315°. Kích thước rộng × cao tương ứng lần lượt là 4 × 2, 3,5 × 1,9, 3 × 1,8, 2,5 × 1,5, 3 × 1,8 và 3,5 × 1,9 mm. Bố cục 3 có bốn vị trí do lặp hai bên đối xứng.

## Lỗi phát hiện và thay đổi

1. [Builder dùng chung](../../crates/lamynus-app/src/session/addon_builder.rs) từ chối Count=4 trước khi thay giá trị hoặc tăng phiên bản xem trước. Bản cũ đã lưu 4 được đọc thành 3 vì hai giá trị từng cho cùng hình. Các giá trị 3 và 5 vẫn dùng thuật toán cũ.
2. Khi để Count trong bảng tham số dưới thư viện, bài thử tại 200% không tìm thấy nút 5 đang hiển thị. [Bảng Profile Placer](../../crates/lamynus-app/src/ui/builder_panel.rs) đưa hai nút cạnh Ring Set. Mỗi nút rộng 30, cao 20 điểm logic. Ở Free Place không hiện hai nút này.
3. Sau khi thử lại trên bản Windows, CMD từ chối cách viết `Mode=FreePlace` trong hướng dẫn. Bộ đọc Mode, Shape và Orientation của Profile Placer nhận thêm tên ghép viết liền và cách viết có khoảng trắng. Tên nội bộ có gạch dưới vẫn dùng được.
4. Gõ tùy chọn lỗi rồi bấm Cancel để lại văn bản lỗi ở CMD. Ctrl+Z không hoàn tác hình cho đến khi bấm Esc. Khi bảng Builder đóng sau Cancel hoặc Apply, ứng dụng xóa dòng nhập và trả tiêu điểm. Nếu bảng vẫn mở sau lỗi thì giữ nguyên nội dung cho người dùng sửa.
5. Phần tóm tắt của Free Place hiển thị Count=5 dù lệnh chỉ tạo hai tiết diện. Bộ tạo dòng tóm tắt đã lọc các tùy chọn không hoạt động. Khi đã chọn vòng, ba dòng đầu là Mode, Shape và Position.

### Thử lại trên Windows

Chạy bản debug từ `cargo-20261231-091848-723622-15496.log` với DLL Matrix đã đóng gói. Lượt này diễn ra trước khi sửa riêng dòng tóm tắt Free Place.

- Chọn đỉnh vòng 16 mm bằng chuột. CMD nhận `Mode=FreePlace`, `Position=45`, `Mirror=Yes`. Trước khi xác nhận có một vòng, một bước Undo. Sau khi xác nhận có thêm đúng hai đường kín và thêm một bước Undo.
- Undo, bấm Tools ô 2 và xác nhận, sau đó Undo và bấm mục vừa tạo trong Icon History ở mức phóng ứng dụng 150%. Tăng lên 200% khi bảng đang mở và bấm Apply. Ba lượt có cùng tọa độ, góc 45° và 315°, bề rộng 4 mm, chiều cao 2 mm, bán kính trong 8 mm, ngoài 10 mm. Có thể kiểm lại từ các tệp v3-mirror-cmd.json, v3-mirror-menu.json và v3-mirror-history.json trong build/logs/lamynus-ui-20261231-0859.
- Undo, mở lại Profile Placer và nhập `Mode=RingSet` ở mức 200%. Bấm nút 3 mà không cuộn, bản xem trước đổi từ sáu xuống bốn vị trí. CMD từ chối `Count=4`, giữ lựa chọn 3. Bấm Cancel rồi Ctrl+Z một lần đưa tài liệu về 0 đối tượng, 0 lượt Undo. Khôi phục mức phóng 100%.
- Dùng sự kiện chuột và phím Windows qua SendInput. Không đổi cấu hình DPI của hệ điều hành hoặc màn hình. Chưa thử chuột phần cứng, chuyển màn hình, tất cả lựa chọn của từng lệnh hoặc mọi tổ hợp kéo tay nắm.

## Phạm vi tự động hóa

[Danh sách từng vị trí và đường gọi](2026-12-31-routes.csv) đối chiếu với [danh mục ngày 30/12](2026-12-30-command-routes.md). Chỉ tính một lần cho mỗi vị trí có kiểm tra kết quả hình học hoặc trạng thái qua CMD, menu và lần bấm Icon History do menu tạo ra. Cột cuối ghi riêng các lệnh đã thử trực tiếp bằng sự kiện chuột Windows trong lượt này.

| Nhóm | Vị trí đã kiểm tra qua ba đường |
|---|---:|
| Curve | 59 |
| Surface | 40 |
| Solid | 43 |
| Transform | 40 |
| Builder | 18 |
| Tools | 29 |
| Gems | 35 |
| Setting | 11 |
| Cutters | 11 |
| **Tổng** | **286** |

Có 282 mã lệnh vì bốn mã có hai vị trí. Loại ba nút tắt TSClaySignetRing, TSClayRing và TSClayBezel khỏi 289 vị trí của danh mục cũ. Không suy rộng kết quả sang mọi lựa chọn hoặc mọi trạng thái.

- `lamynus-1231-routes-1.log` đạt 288/288 bài ở 100%, ứng với 262 vị trí và 258 mã. Dùng bản kiểm thử từ `cargo-20261231-091010-756834-44996.log` sau sửa Count ban đầu, trước khi chuyển hai nút và sửa CMD. Lọc bỏ các bài clay và nhóm dò từng tùy chọn.
- `lamynus-1231-supplement-1.log` đạt 3/3 bài bổ sung ở 100% trên mã cuối. Đã so 13 trường hợp nhập điểm, hai lệnh dựng đường từ hai hình chiếu và chín khối cơ bản. Không có vị trí trùng với 262 vị trí trên.
- Nhật ký `lamynus-1231-dpi-2.log` ghi lỗi đầu tiên khi hàng Count còn nằm dưới thư viện. [Bài thử hồi quy](../../crates/lamynus-app/tests/addon_session/menu_finish/tools.rs) kiểm tra khả năng bấm, tọa độ, khổ tiết diện, giữ nguyên vòng, Undo, History và trạng thái sau Cancel.
- Bản cuối đạt 6/6 bài ở mỗi mức 100%, 125%, 150%, 200%. Ở từng mức đã thử 14 mẫu của Profile và 14 mẫu đối xứng của Profile Placer với hai vị trí 45° và 315°, xác nhận mỗi biên khác nhau và đối chiếu với CMD. Free Place có Position trong ba tùy chọn đang hiện và không có Count. Mô phỏng egui dùng cửa sổ 1600 × 1000 pixel.
- Mức 200% chạy thêm hai bài dò sau chọn vòng, tổng cộng đạt 8/8. Có 21 lượt bấm cho Ring Rail và 51 cho Profile Placer. Hai bài dò dựng riêng một mục History để tách từng tùy chọn. Các bài đo hình học sử dụng mục History thật của lần chạy menu trước đó. Nhật ký ở build/logs gồm lamynus-1231-final-dpi-1.log, lamynus-1231-final-dpi-1.25.log, lamynus-1231-final-dpi-1.5.log và cargo-20261231-092606-358365-42276.log.
- Lượt cargo-20261231-092905-034679-32004.log gặp lỗi chia sẻ tệp Windows 32 khi thay lamynus.exe. Build debug thông thường sau đó thành công trong cargo-20261231-092951-670930-17612.log, còn cảnh báo trình biên dịch. Chạy lại chính sách giữ 10 lượt validation mới nhất, bảo vệ 262 lượt cũ có trích dẫn. Không còn lượt nào đủ điều kiện xóa.
- Trên bản debug cuối, xác nhận lại bằng chuột Windows ở 100%. Sau khi chọn vòng và mở Profile Placer, bảng Free Place hiển thị Position=45. Bấm Ring Set chuyển sang Count. Nhập Count=3, bấm 5 và Enter cho đúng sáu tập tọa độ đã đo trước đó. Hoàn tác hai lần về tài liệu rỗng và đóng cửa sổ thử. Bản Release không được triển khai lại.
