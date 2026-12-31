# Lamynus trên Windows và định dạng dự án LAMX

**Ngày kiểm tra 31/12/2026** · [Kế hoạch](../lamynus-migration.vi.md) · [Kho mã nguồn](https://github.com/MYuitsu/Lamynus) · [Danh mục phụ thuộc](2026-12-31-lamynus-dependencies.csv)

Bản ghi này mô tả giai đoạn thử định dạng dự án trước khi đổi tên các thành phần nội bộ. Xem [bản kiểm tra mã nguồn Lamynus và Gold](2026-12-31-lamynus-source.md) để biết kết quả mới. Các gói đã phát hành giữ nguyên.

## Gói phát triển đã kiểm tra

Gói Windows x64 cục bộ `build/packages/Lamynus-Gold-Windows-x64-dev.zip` có 73.051.496 byte. SHA-256 là `6de8c246bd3bbf1315b8ac2133e6ca34e440a20e4d03506e2989147047b9af8b`. Sau khi giải nén, đã kiểm tra 825 mục trong danh sách mã băm. Tệp `Lamynus/lamynus.exe` có SHA-256 `6f3a644e4ec969f017b98ad27464dc8a691fef45ac5e5a5a1efd314cee4b3cde`. Gói kèm Lamynus Jewelry 0.9.26 và Ring Sizes 1.0.0.

Gói dùng ứng dụng Windows và hai worker ở chế độ phát triển, tiện ích native được tối ưu hóa. Bản `target/release/lamynus.exe` được biên dịch trước yêu cầu đổi menu. Hãy dùng bản trong gói để thấy menu mới. Lượt kiểm thử giao diện mới có 97 ca đạt trong sáu bộ kiểm thử ứng dụng, 10 ca về biểu tượng, bảng chức năng và cuộn, sáu ca về lệnh và một ca đối chiếu vị trí biểu tượng với CMD. Kiểm thử đóng gói đã mở ứng dụng, tạo và đọc dự án, thử đổi định dạng và kiểm tra biểu tượng Gold. Kết quả 172 ca đạt trong 12 bộ kiểm thử và một ca bỏ qua thuộc bản hai cột trước khi thu gọn thêm.

## Tệp và cách mở

| Thành phần | Quy ước hiện tại |
| --- | --- |
| Dự án gốc | `.lamx`, không phân biệt chữ hoa và chữ thường, 8 byte đầu `4C 41 4D 58 0D 0A 1A 0A`. Phải qua cả kiểm tra đường dẫn và bộ giải mã. |
| Tệp cũ | Từ chối `.lamx`, kể cả khi đổi tên thành `.lamx`. Lỗi mở giữ nguyên bản vẽ và đường dẫn hiện tại. Không tự động sửa hay chuyển đổi dữ liệu cũ. |
| Mẫu và danh mục | Mẫu dùng `.lamstyle`, danh mục dự án dùng `.lamproject`. Giữ các tệp cũ của người dùng tại chỗ. |
| Dữ liệu trao đổi | Vẫn hỗ trợ thao tác 3DM độc lập với định dạng gốc. Kiểm tra đã chạy với một khối hộp. |
| Công cụ | Chạy `lamynus.exe`, tệp có thể được truyền trực tiếp cho ứng dụng. Không sửa liên kết đuôi tệp trên máy người dùng. |

Đuôi `.lam` đã được dùng trong [GGU-SLICE](https://manuals.ggu-software.com/ggu-slice/GGU-SLICE-manual.pdf#page=14) và được liệt kê cho [Netscape LiveAudio](https://en.filedesc.com/file/lam). Tra cứu web về đuôi tệp và CAD chưa cho thấy xung đột rõ ràng với `.lamx`. Tên [xlited/lamx](https://root.packagist.org/packages/xlited/lamx) chỉ một gói phần mềm.

Đã đọc [dữ liệu chữ ký PRONOM](https://pronom.nationalarchives.gov.uk/binary-signature.xml) bản 125 của [The National Archives](https://pronom.nationalarchives.gov.uk/about), 2.571 định dạng, 1.730 đuôi phân biệt sau khi chuyển thành chữ thường. Số mục cho `lamx`, `lamstyle`, `lamproject` đều bằng 0. Mẫu đối chứng `3dm` có 8 mục, `dwg` có 20. Danh mục cũng thiếu `lam` nên chưa thể kết luận một đuôi là duy nhất. SHA-256 của dữ liệu đã kiểm tra là `c7c328dd0e131947667e9b94294c5d47e0b6ec8ec3040b7fd542ac605ecc6ec5`.

## Tên, hình ảnh và quyền phân phối

- **Tên và nhãn hiệu.** Ghi nhận tên doanh nghiệp Lamynus Nigeria Limited trong [danh sách của PenCom, trang 7](https://www.pencom.gov.ng/wp-content/uploads/2023/01/18-DECEMBER-2023.pdf#page=7). Chưa có kết luận về đăng ký nhãn hiệu cho sản phẩm CAD. Cần đối chiếu tên, phát âm và logo ở từng lãnh thổ trong [WIPO](https://www.wipo.int/en/web/global-brand-database) và [nguồn tra cứu của Cục Sở hữu trí tuệ](https://ipvietnam.gov.vn/hot-news-tisc_ip-hub/-/asset_publisher/OVX2E6EdHTmH/content/huong-dan-su-dung-thu-vien-so-ve-so-huu-cong-nghiep-tren-nen-tang-wipo-publish-e-tra-cuu-nhan-hieu-nop-on-tai-viet-nam). [Quyền tác giả](https://www.wipo.int/en/web/copyright/faq-copyright) đối với từng mã nguồn, tác phẩm và tài liệu vẫn cần được xét riêng.
- **Lamynus Gold.** Chủ dự án yêu cầu dùng bộ Icon. Ba bản [ICO, PNG, SVG](../../Resources/branding/README.md) khớp tệp đầu vào từng byte. Tệp ZIP không kèm văn bản cấp phép. Chủ dự án đã xác nhận có quyền phân phối và duyệt đưa icon lên nhánh chính. Danh mục có 602 SVG lệnh và 603 liên kết.
- **Tài liệu tham khảo.** Từ cây `main` ở `11ec101a` đã gỡ 7.901 tệp trong 790 thư mục `reference`, gồm 5.877 PNG. Tên tệp gợi liên hệ tới Matrix và Rhino, chưa đánh giá độc lập quyền với từng ảnh. Chỉ xóa mục được theo dõi trong cây công khai và thêm một quy tắc bỏ qua. Kiểm tra lại cây `d96a23b5` còn 0 đường dẫn thuộc nhóm này. Không viết lại lịch sử, xóa nhánh, thẻ, bản phát hành hoặc bản sao trên máy. Các bản cũ vẫn có thể truy cập. Bản ZIP riêng đã kiểm tra CRC và so sánh nội dung của cả 7.901 tệp, SHA-256 `02b411fe7086cb2f11edf082b2b0cb296831068faf9aa8fb001953634c94547d`.
- **Mã tham khảo.** [Hồ sơ M01](../../implementation/design/M01/LAMYNUS-L3-01-01-001/source_crosswalk.json) ghi không sao chép mã, nhưng [startup.rs](../../crates/lamynus-app/src/startup.rs) và [window_identity_guard.rs](../../crates/lamynus-app/src/window_identity_guard.rs) có chú thích chuyển thể từ QymCAD. Tệp thứ hai dùng trong kiểm thử. Thiếu cây nguồn đối chiếu tại chỗ. Cần xác minh phiên bản và phần thực sự sử dụng trước khi kết luận về giấy phép. Giữ nguyên các chú thích xuất xứ, ghi công và thông báo cũ.
- **Phụ thuộc.** Dùng `cargo metadata --locked --offline --format-version 1 --filter-platform` cho Windows x64 MSVC, Linux x64 GNU và macOS ARM64. Tổng hợp 309 gói ngoài workspace, gồm cả phụ thuộc build và kiểm thử. Đối chiếu SHA-256 với Cargo.lock. Có văn bản cho 308 gói, gồm 37 gói lấy từ kho nguồn theo revision trong `.cargo_vcs_info.json`. [Bản thông báo](../../Resources/licenses/Lamynus-Rust-notices.txt) chứa 188 văn bản sau khi gộp bản trùng, có ghi công phông chữ. Riêng [dispatch 0.2.0](https://crates.io/crates/dispatch/0.2.0) trên macOS khai báo MIT nhưng thiếu tệp giấy phép riêng, cần xác nhận ghi công trước phát hành.
- **Thư viện native.** Giữ [thông báo về OCCT, openNURBS, zlib và FreeType](../../THIRD_PARTY_NOTICES.md), bổ sung [FTL của FreeType 2.6.3](https://github.com/freetype/freetype/blob/VER-2-6-3/docs/FTL.TXT). Việc phân phối còn cần kiểm tra từng DLL, mã nguồn tương ứng, cách thay thế thư viện và điều kiện áp dụng của từng thành phần.

## Bố cục trái của Lamynus

Bố cục đã được chủ dự án duyệt và ghi vào [lamynus-ui](../../skills/lamynus-ui/SKILL.md) trong kho lẫn bản cài. Bản thu gọn theo ảnh do chủ dự án cung cấp tách hàng File–Reset khỏi lưới lệnh. **Main Menu** nằm trên **Icon History** trong bố cục mặc định. Thứ tự panel đã lưu được giữ nguyên. **View → Lamynus Menus → Reset Menus** phục hồi bố cục mặc định trong phiên hiện tại. Dùng **Set as Default** nếu muốn lưu lại.

Thanh trên cùng giữ File, View, Measure, Utilities, Custom và Reset. Sau đó là Icon History, Display, Snaps và Info & Settings. Ngay dưới Info & Settings, cột trái gồm 12 nút. Màu nền đặc đánh dấu nhóm đang mở. Khi khởi động, lưới vẫn hiển thị Curve.

| Từ trên xuống | Nhóm lệnh | Màu |
| --- | --- | --- |
| Trang sức | Builder · Gems · Setting · Cutters | Vàng |
| Dựng hình | Curve · Surface · Solid · SubD | Xanh ngọc |
| Hoàn thiện | Transform · Art · Tools · Render | Tím nhạt |

Bên phải có tên nhóm và số trang phía trên lưới 5 × 4. Mỗi nhóm nhớ trang được chọn trong phiên. Hai hàng trải hết chiều ngang ngay phía trên Layers chứa 11 lệnh nhanh và nút F6 dùng chung hàm xử lý với phím F6. Thu gọn hoặc ẩn Main Menu tác động lên cả hai phần. Ẩn hoặc thu gọn Info & Settings vẫn giữ khối lệnh. Khi chuyển Main Menu sang phải hoặc sang cửa sổ nổi, hàng File–Reset và khối lệnh đi cùng nhau. Các nút giữ nguyên vị trí khi trang cuối chỉ có ít lệnh. Bố cục mới giữ mã lệnh và thứ tự xử lý của các biểu tượng. Việc bố trí lại giao diện không xác nhận quyền phân phối.

Ở thanh trái, chọn độ chi tiết và chế độ hiển thị ngay trên hàng Display. Khi thiếu chiều ngang, ô chỉ hiện một phần tên. Mở danh sách để xem các lựa chọn. Tối đa chín biểu tượng gần đây cùng Undo và Redo nằm trên một hàng cố định. Giảm khoảng cách dọc của Snaps và Info & Settings. Hai hàng lệnh nhanh dùng nút nhỏ hơn. Kích thước 20 nút lệnh chính được giữ nguyên.

Đã nhấp lần lượt 12 nhóm, Measure, số trang và F6, kiểm tra hai danh sách Display, chuyển vị trí Lịch sử, thu gọn, rồi khôi phục mặc định ở cả ba độ rộng. Ảnh và biên nhận trong `build/logs/lamynus-slim-final-{240,300,460}/` ghi nhận 84 biểu tượng nằm trong bề ngang thanh bên, không có cảnh báo bố cục. Gói trước dùng tiền tố `lamynus-compact-final-`. Tại cửa sổ 1600 × 1000, toàn bộ thanh đến hết Builders hiện trọn vẹn ở cả ba độ rộng.

| Chiều rộng (px) | Chiều cao trước (px) | Chiều cao mới (px) | Thu gọn (px) | Layers lên cao (px) |
| ---: | ---: | ---: | ---: | ---: |
| 240 | 976.8 | 917.3 | 59.5 | 53.5 |
| 300 | 1013.7 | 947.3 | 66.4 | 60.4 |
| 460 | 1027.7 | 963.6 | 64.1 | 58.1 |

Đã đối chiếu 289 vị trí biểu tượng với cách gọi lệnh trực tiếp trong chín nhóm (Curve 59/59, Surface 40/40, Solid 43/43, Transform 40/40, Builder 20/20, Tools 29/29, Gems 35/35, Setting 12/12, Cutters 11/11). Kết quả này kiểm tra đường gọi và trạng thái khi bắt đầu lệnh. Các ca riêng đã kiểm tra bảy tình huống về kích thước, cuộn và lệnh nhanh, bốn tình huống về menu tiện ích, mở rồi thoát Sculpt và gọi phép đo trên bản vẽ mở lại.

289 vị trí tương ứng 285 lệnh khác nhau trong phép đối chiếu. Bảy lệnh trong danh mục chưa được chạm tới qua chín nhóm này gồm `TopIconMove`, `TopIconDuplicate`, `TopIconRotate`, `TopIconMirror`, `BuilderBermarkLibrary`, `BuilderStullerFindingsLibrary` và `MeshFromNURBSObject`. Kết quả không bao quát toàn bộ danh mục hoặc các bước thao tác hình học sau khi gọi lệnh.

## Đánh giá độ tiện dụng của menu

**Độ rộng khuyến nghị là 300 px.** Ở 1280 × 720, 100%, các nút lệnh chính rộng 34 đơn vị giao diện. Ở thanh 240, con số này giảm còn 27. Mở rộng thanh lên 460 không làm tăng kích thước các nút đó. Cả ba độ rộng hiện đủ 17 tên lớp trong cùng cửa sổ.

Ở 1600 × 1000, thanh 300 px giữ nguyên ô lệnh 37 × 37 và chiều cao tên nhóm khoảng 13,2 đơn vị. Nút nhanh giảm từ 35 xuống 31. Chiều cao nhỏ của tên nhóm vẫn đòi hỏi độ chính xác khi nhấp. Trên bản trước, khi Lịch sử có đủ chín lệnh, lưới bị đẩy xuống 33 đơn vị. Bản này không dịch chuyển ở cả sáu cấu hình đã đo khi nạp đầy lịch sử.

### Mức hiển thị trước khi cuộn

Dữ liệu dưới đây áp dụng cho thanh rộng 300 và các vùng bấm nằm trọn trong phần nhìn thấy. Tất cả 11 cấu hình đã kiểm tra đều hiện đủ 12 nhóm và 20 lệnh đầu của Curve. Dòng 1366 × 768, 150% đã hiện cả F6 và hai hàng lệnh nhanh ngay khi mở.

| Cửa sổ và tỷ lệ | Lệnh nhanh trong 11 | Nút F6 | Tên lớp trong 17 |
| --- | ---: | --- | ---: |
| 1600 × 1000, 100% | 11 | Có | 17 |
| 1366 × 768, 100% | 11 | Có | 17 |
| 1280 × 720, 100% | 11 | Có | 17 |
| 1920 × 1080, 125% hoặc 150% | 11 | Có | 17 |
| 1366 × 768, 125% | 11 | Có | 11 |
| 1366 × 768, 150% | 11 | Có | 0 |
| 1024 × 600, 100% | 11 | Có | 9 |
| 720 × 480, 100% | 6 | Cần cuộn | 0 |

**Màn hình thấp.** Với 1366 × 768 ở 125% hoặc 1024 × 600 ở 100%, nếu cần đọc đủ 17 tên lớp, có thể thu gọn Icon History và Info & Settings. Ở 720 × 480, thu gọn một trong hai phần đó để thấy nút F6, hoặc dùng phím F6. Vẫn có thể cuộn đến cuối thanh.

**Phạm vi đo.** Hai bài kiểm tra trong `crates/lamynus-app/tests/chrome_actions.rs` xét 11 cấu hình và 30 trường hợp thay đổi trạng thái thu gọn khi có chín lệnh lịch sử. Dùng `build/logs/lamynus-slim-confirm.log` và `build/logs/lamynus-compact-history.log` để đối chiếu. Đo trên khung egui với tỷ lệ mô phỏng và quan sát ảnh Windows. Chưa đo thời gian thao tác hoặc tần suất bấm nhầm của người dùng.

## Kết quả kỹ thuật

- Dựng SDK openNURBS Windows tại revision `3f83e25d9f65bae2bf2a476ad73d7161796f2e6c` và adapter trao đổi 3DM. Thay đổi C++ giới hạn ở adapter native, nhận diện dữ liệu xuất và thông báo. Rust kiểm tra đường dẫn, chữ ký, tài liệu và giao diện. Python dùng cho đóng gói và xác minh. Thư mục biên dịch duy nhất của đợt này là `target/`, các lệnh Cargo dùng `tools/cargo_logged.py` và `-j 2`.
- Windows đọc trực tiếp nhóm icon số 1 từ tài nguyên EXE và so khớp sáu ảnh 16, 32, 48, 64, 128, 256 px. Dùng hồ sơ tạm để mở `Thử vàng.LAMX`, cửa sổ hiển thị `Lamynus — Thử vàng.LAMX`. Đã thử đọc sai phần mở rộng, giả chữ ký, lưu vào tệp cũ, đuôi `.lam` và tên thiếu đuôi. Tất cả bị từ chối. Tệp có sẵn giữ nguyên byte.
- Kiểm thử gói đã tạo một BRep Box qua MCP, lưu và mở lại `.lamx`, kiểm tra chữ ký, từ chối hai tệp sai, xuất `.3dm`, nhập lại thành dự án mới và bật Lamynus Jewelry cùng Ring Sizes. Chưa kiểm tra toàn bộ lệnh thiết kế.
- Rust đã qua 87 ca archive, bỏ qua 2 ca được đánh dấu ignore. Đã qua 6 ca đóng gói lệnh và 3 ca gói SDK. Kiểm thử ứng dụng sử dụng `RUST_MIN_STACK=33554432` vì một số bài kiểm tra debug vượt stack mặc định trên Windows. Dùng `test-fixtures` để tiến trình trong thư mục deps tìm worker được xác thực. Kiểm thử Python đã qua 29 ca đóng gói và kiểm tra nguồn, 18 ca về skill. Đã chạy bộ kiểm thử cả khi thiếu PDF trong bản sao công khai lẫn khi có đúng bản Rhino 5 được cho phép từ lịch sử. Bộ kiểm thử dùng dữ liệu tổng hợp tạm khi thiếu PDF và kiểm tra riêng mã băm cùng kích thước theo SOURCES.json. Đã dọn bản tạm.
- Đã đổi tên 19 thư mục skill trong kho và 19 bản cài, cập nhật trường name, hiển thị, lời gọi, bảng định tuyến, tệp SDK và kiểm thử. Đã xác minh bằng quick_validate trên cả 38 bản và chạy 22 tuyến cho từng bộ. Bản cài riêng giữ các tài nguyên riêng. Xem [bộ skill](../lamynus-skills.md). Mã lệnh, tên crate, ABI, công cụ MCP, đường dẫn `.lamynus/settings/`, các ID kỹ thuật và bản ghi lịch sử giữ nguyên.
- Đã kiểm tra cú pháp script Linux và macOS, nạp các workflow YAML, chạy phần tạo Info.plist và ICNS với PNG Gold gốc trên máy phát triển. Chưa dựng hay chạy trên Linux và macOS. [Lần CI cũ](https://github.com/MYuitsu/Lamynus/actions/runs/52888832087) dùng mã trước các bản sửa cục bộ.
- `tools/public_source_audit.py` đếm tệp tham khảo kể cả khi chúng nằm trong thư mục bỏ qua nhưng vẫn được Git theo dõi. Bốn workflow phát hành dùng chế độ kiểm tra bắt buộc này. Index nhánh đang phát triển còn 7.901 mục. Dùng index tạm từ `origin/main` với mã nguồn đang làm việc để chạy `--publication` cho kết quả 0 mục riêng và 0 lỗi. Phải kiểm tra lại trên commit thực tế trước khi phát hành.

Nhật ký trên máy nằm ở `build/logs/lamynus-*`. Những kết quả này chỉ áp dụng cho các bài kiểm tra và phạm vi được ghi ở trên. Việc xác minh quyền phân phối, nhãn hiệu và phát hành chính thức vẫn còn mở.
