# Chuột và phím nhập của menu Tools

**Hiển thị từ 29/12/2026** · Tools có 29 biểu tượng. Trang đầu giữ 3D Printing ở hàng 2, cột 8. Trang sau có 9 biểu tượng. Bermark Library và Stuller Findings Library tạm ẩn. Các lượt kiểm tra 31 lệnh bên dưới bao gồm cả hai thư viện.

Hai bài kiểm tra trong `build/logs/cargo-20261229-105410-739951-4136.log` đã xác nhận đúng hai mã bị ẩn, vị trí 3D Printing, 20 và 9 ô trên hai trang cùng 11 nút Top 11. Phép đo dùng khung hình egui 1600 × 1000 trên Windows. Chưa kiểm tra bằng chuột vật lý.

**Release Windows 29/12/2026** · Bản dựng tối ưu trong `target/release` dùng hai worker BRep đã đối chiếu SHA-256. Xem nhật ký `build/logs/cargo-20261229-110010-187060-26800.log` và `build/logs/cargo-20261229-110158-936735-34876.log`. Gói `addons/lamynus_matrix` bên cạnh tệp thực thi được biên dịch từ mã nguồn LAMYNUS. Kiểm bảng xuất có đủ 353 mã, 31 Tools, không trùng mã. Tạo và đọc lại mẫu `ToolsRelease.lamx` có cùng mã kiểm tra tài liệu. Trên Windows, tiến trình thử 22292 dùng cấu hình và catalog riêng. Bấm Tools thấy 20 biểu tượng, nhấp hàng 2 cột 8 mở 3D Printing Supports, Esc về Command, chuyển trang thấy 9 biểu tượng. Đóng cửa sổ được mã 0. Chưa tạo chân đỡ trong lượt kiểm tra này.

Phạm vi: 31 mục trong `menu_catalog::TOOLS`, trên checkout L:\Lamynus. Nguồn đối chiếu là các đoạn trích Matrix 8 Book 2, chương Tools, dưới `LAMYNUS_Milestones/**/reference/text`, cùng [bảng đối chiếu theo trang](2026-12-14-tools-manual.md). Matrix 9 Addendum phần Matrix Tools không thay thế toàn bộ chương Tools của Book 2. Chữ gạch dưới do LAMYNUS phân bổ khi manual không quy định chữ tắt; không coi đó là phím gốc Matrix.

## Luồng nhập chung vừa sửa

- Tham số Tools đang hoạt động hiện ngay trong prompt. Click hoặc nhấn chữ gạch dưới: cờ bật/tắt một lần, danh sách chuyển lựa chọn, số/độ dài/tệp/chữ mở bản nháp `Name=` để nhập. Full name và assignment vẫn dùng owner hiện hành.
- Không quảng bá tham số đang bị điều kiện `enabled_when` vô hiệu hóa. Mỗi chữ tắt là duy nhất trong danh sách hiện hành; nhãn dịch thiếu chữ tương ứng được thêm `[K]`.
- Khi CMD có bản nháp, nhấp phải gửi bản nháp đúng một lần. Khi trống, xác nhận stage hiện tại. Kéo phải tiếp tục điều hướng, giữ bản nháp. Nhấn ở phiên này rồi thả ở phiên khác không được xác nhận phiên mới.
- Giữ editor, popup, IME và bản nháp đang gõ. Phím nhập của Tools có ưu tiên hơn End/Mid snap khi chúng dùng cùng chữ. Ring Rail giữ giao diện nhập riêng đã có.

## Đối chiếu theo lệnh

Đây là danh sách phạm vi và điểm cần nghiệm thu, không phải chứng nhận đã thử tay mọi mode. Những thiếu sót về thuật toán trong bản ghi 14/12 vẫn còn hiệu lực.

| Lệnh | Trang Book 2 | Thao tác riêng cần giữ hoặc kiểm tiếp |
|---|---|---|
| Ring Rail | 134–135 | Chọn ni, vùng, hình; dùng chung Top11/Tools; preview, Enter, Esc và thay rail. |
| Profile Placer | 135–139 | F6 → MSR chỉnh cặp đối xứng mới từ cả hai phía. Break Mirror và Undo đã kiểm trên Windows. Chưa tự ghép cặp cho hồ sơ cũ. |
| Outside Ring Rail | 139–140 | Đã kiểm kéo Top/Side/Bottom, Reset, Enter/Undo. F6 Edit Outside mở History của rail ngoài đã chọn. Còn kiểm Shape và Lock với nhiều nguồn. |
| Custom Rail | 140–141 | Chọn rail và đường dáng theo thứ tự, xác nhận, giữ/xóa đúng nguồn. |
| Four Rail Profile | 141–142 | Set Plane (L) chỉnh mặt cắt hiện tại bằng hai điểm, A thêm bản sao, U lùi bước. Đã thử Move, Rotate Z/Y và Sweep 4 trên hai mặt cắt cùng nhánh của ray uốn ngược. Còn kiểm liên kết khi sửa từng điểm điều khiển. |
| Metal Weights | 142–143 | Chọn khối, bộ lọc kim loại, Calculate và đơn vị; bảng chuyên dụng. |
| Ring Resizer | 143–144 | Chọn nhẫn và rail, cỡ mới, vùng bảo vệ, preview và xuất. |
| Surface Pullback | 144–145 | Chọn hình/mặt theo stage, DropDepth, Bevel, Cap; BRep chính xác còn hạn chế. |
| Bermark Library | 145 | Chọn thư mục/mẫu, preview, Add; dữ liệu cục bộ. |
| Stuller Findings Library | 145–146 | Chọn thư mục/mẫu, góc preview, Add; mẫu không nhập được phải báo lỗi. |
| Smart Target | 146 | Hai click: điểm blend, hướng tay nắm. |
| Smart Target Add | 147 | Chọn điểm/target hiện có rồi click hướng mới. |
| Smart Target on Curve End | 147 | **Đã sửa:** click chọn gần đầu đường dùng luôn vị trí hit; đường kín bị từ chối. Đường gõ tọa độ vẫn có. |
| Smart Blend | 147–148 | Chọn hai tay nắm gần đầu, chỉnh bulge, giữ History; mạng nhiều nhánh chưa nghiệm thu đầy đủ. |
| Smart MSR | 148–149 | Lọc điểm/target, dời/xoay/co; gọi lại để tắt bộ lọc. |
| Join History | 149 | **Đã sửa:** gọi trước/chọn sau, xác nhận; thiếu đường thì giữ stage. Giữ nguồn và một transaction; chọn trước giữ luồng cũ. |
| Image Trace | 149–150 | Tệp, thông số ảnh, click gốc; Esc giữ nguyên tài liệu. |
| Object Checker | 150–151 | Chọn đối tượng và các cạnh lỗi; không tự sửa tài liệu. |
| Mesh Repair | 151 | Chọn nguồn, preview, xác nhận; giữ nguồn nếu sửa thất bại. |
| 3D Printing | 151–160 | Cylinder, Tapered và Blend Supports có U lùi từng điểm. Đã thử đổi kiểu nối, dùng chung điểm đầu, Quad Mirror và Undo trên Windows. Còn kiểm giao, tiếp xúc trên mặt cong và quy trình xuất in. |
| Profile | 160–162 | Chọn profile hoặc thư viện, kích thước/gốc; không thay đường nguồn trong preview. |
| Profile Merge | 162 | Chọn hai biên chồng lấn đồng phẳng; giữ hai nguồn. |
| Profile End Cap | 162–163 | **Đã sửa:** số trần đổi Amount; VCH trắng theo pháp tuyến, Flip đổi hướng; Shift kéo bước 0,10 mm; Enter tạo, Esc hủy. |
| Custom Rail Advanced | 163–164 | Chọn rail và các đường dáng; History/control point vẫn cần nghiệm thu sâu. |
| Object on Curve | 164–167 | Đã kiểm F6 Object on Curve Sel, F4/Down, Flip, GemTops, đích đường và mặt, EndScale và TaperSpacing. Còn Browser, mặt trim và kiểm Gem Size trên nhiều dạng đá. |
| Surface Inset | 167 | Chọn mặt, đặt Direction bằng hai điểm, chọn biên kín. Undo lùi từng điểm hướng trước khi tạo mặt. |
| Mesh Reducer | 168 | Chọn mesh, mức giảm, preview/Enter, giữ nguồn theo tùy chọn. |
| Mesh Mapper | 168–169 | Chọn mesh rồi guide đúng thứ tự; xác nhận từng bước. |
| Curve Transform Tool | 169–171 | Chọn đường, thông số biến đổi và mặt phẳng; preview trước commit. |
| Center Line | 171 | Chọn cặp đường/mép hợp lệ, xác nhận và giữ nguồn. |
| Boolean Builder | 171–173 | Trong bảng chọn vật trước, sau đó chọn dao. F6 → Boolean nhận dao trước rồi hỏi vật cần cắt. One by One theo thứ tự chọn. Đã thử Undo Boolean bằng nút, phím U và CMD. BRep còn mở. |

## Kiểm chứng

Các bài bổ sung trong `addon_session.rs` kiểm 31 đường mở trên gói Matrix không thay tài liệu/Undo, schema prompt, và thao tác egui thật của End Cap: click token, phím A, kéo Shift theo 0,10 mm, bản nháp + nhấp phải, orbit + bản nháp, commit và Undo. Bài Tools kiểm hit chọn Curve End và từ chối đường kín.

- Nhóm ứng dụng Tools: **7 đạt, 2 bỏ qua** do cần DLL/thư viện riêng; log `build/logs/cargo-20261227-155006-967868-37728.log`. Ba ca mới bao gồm vòng lặp 31 mục, End Cap và Join History chọn sau. Mở lệnh không phải chứng minh từng mode.
- Add-on Tools: **33/33 đạt**; log `build/logs/cargo-20261227-155311-963059-27280.log`.
- Đợt `addon_session` rộng: **40 đạt, 43 lỗi admission RAM, 10 bỏ qua**, log `build/logs/cargo-20261227-154729-358627-56136.log`. Đợt này không đạt, không dùng làm bằng chứng nghiệm thu.
- Lượt điều hướng đầu tiên: **18/18 bị từ chối khi khởi tạo vì RAM**, log `build/logs/cargo-20261227-155250-755379-62632.log`; chưa thể kết luận hồi quy điều hướng đạt.
- Sau khi build kết thúc, chạy trực tiếp executable kiểm thử trong tiến trình riêng vẫn bị admission RAM ở cả 18 ca: `build/logs/tools-input-navigation-final.log`. Không tắt guard hoặc đóng ứng dụng của người dùng để ép kết quả đạt. Ca Ring Rail trực tiếp mới vì vậy chưa được kiểm chứng runtime.

### Tiếp tục: đủ RAM và kiểm tra tên tham số đầy đủ

Mẫu Windows mới báo tổng RAM 68.632.666.112 byte, khả dụng 12.454.285.312 byte, commit khả dụng 9.266.221.056 byte. Guard dự phòng RAM vẫn giữ nguyên `max(total/10, 256 MiB)`. Không đổi pagefile, tắt guard hay đóng ứng dụng khác. Khi headroom đã đủ, chạy executable kiểm thử trong tiến trình riêng, không build đồng thời: **18/18 ca điều hướng đạt**, log `build/logs/tools-input-navigation-resume.log`, 59,79 giây. Bao gồm Ring Rail trực tiếp: nhấp phải gửi Diameter=19 rồi xác nhận đúng một đối tượng và một Undo. Các lượt từ chối RAM phía trên là kết quả lịch sử, không phải trạng thái cuối của nhóm này.

Sửa bổ sung: gõ/paste tên tham số số hoặc chữ đầy đủ rồi xác nhận, ví dụ `Amount`, mở `Amount=` qua cùng luồng với phím tắt và token. Không gửi assignment thiếu giá trị vào parser, không thêm Undo khi chọn tham số. Nhóm ba ca Tools input đạt lại: `build/logs/cargo-20261227-164035-204752-50236.log`, gồm vòng lặp 31 mục và egui End Cap/Join History.

**Lỗi công cụ desktop ở lượt trước:** helper báo `The directory name is invalid (os error 267)` vì chat vẫn dùng H:\Lamynus còn checkout ở L:\Lamynus. Lượt tiếp tục đã tạo ánh xạ tương thích H: tới thư mục tạm riêng có junction Lamynus → L:\Lamynus. Không sao chép hoặc di chuyển source. Computer Use đã hoạt động; ánh xạ tạm vẫn cần thiết cho cwd của chat này.

Đã có các lượt chuột thật ở checkpoint tiếp tục. Không dùng kết quả mở 31 lệnh để kết luận toàn bộ các thao tác riêng trong bảng đã hoàn thiện.

## Bản dựng

Build chương trình LAMYNUS đạt tại `build/logs/cargo-20261227-155324-105355-2972.log`; build add-on lệnh LAMYNUS có export đạt tại `build/logs/cargo-20261227-155509-936914-51308.log`. Tệp `lamynus_matrix.dll` được biên dịch từ mã Rust của LAMYNUS tại `addons/matrix`, không phải DLL thương mại của Matrix9. Dùng target hiện có trong checkout, `-j 2`.

- `L:\Lamynus\target\debug\lamynus.exe`: SHA-256 `93b525363d173f9995df1e1b4e2de3a746c85925e09123ec298f2c40e9c6c081`.
- `L:\Lamynus\target\debug\lamynus_matrix.dll`: SHA-256 `8c8e88a7d833d4ccfb5afb0256352667e8f8e2a4f676f358af4d4e5e0ddc22ad`.

Chưa thay gói release hoặc tự đóng/mở lại phiên desktop của người dùng. Public source audit: 16.662 source files, 603 icon bindings, 602 SVG, không có lỗi. `git diff --check` đạt. Prune xóa 0 run; giữ 255 run cũ còn được bản ghi trích dẫn và 10 run mới nhất.

## Tiếp tục: bảng lệnh native và cửa sổ desktop thật

Run riêng: `build/standalone-validation/ui-artifacts/tools-desktop-20261227`. Không thay profile hoặc catalog Projects thông thường của người dùng.

- DLL lỗi thực sự chỉ export `BuilderGemOnCrv` và `BuilderGemCountOnCrv`. Feature export của dependency khi liên kết các provider trong integration test làm bảng export sai. Đã tắt export của Gem On Curve ở dev-dependency; package builder dựng riêng add-on với `--lib --features export` và từ chối đóng gói nếu bảng native thiếu lệnh. Verifier thực thi với DLL cục bộ đáng tin cậy.
- Kiểm tra âm: DLL cũ bị verifier từ chối (2 export, 0/31 Tools), log `build/logs/tools-native-old-rejected.log`. DLL dựng riêng sau sửa có **353/353 export, 31/31 Tools, không trùng hoặc thiếu**; receipt `native-exports-fixed.json` trong run riêng. Đây là kiểm chứng đăng ký, chưa phải đầy đủ hình học.
- Kiểm tra cửa sổ thật phát hiện `Cancel` qua CMD/API trước đây có thể trả về thành công nhưng phiên Tools vẫn còn. Đã nối active Tools và bảng Metal Weights vào `Controller::cancel()`. Vòng lặp live mới kiểm cả prompt trở về `Command:`, đối tượng và Undo: **31/31 đạt**, `live-tools-start-cancel.json`. Lượt đầu chỉ kiểm đối tượng/Undo không đủ chứng minh hủy; nhận xét ban đầu đã được sửa.
- Nhóm Tools sau sửa Cancel **3/3 đạt**, `build/logs/cargo-20261227-172237-071209-55300.log`. Lượt trước thiếu `RUST_MIN_STACK` bị stack overflow ở test egui, `build/logs/cargo-20261227-172123-507251-36580.log`; chạy lại với stack 32 MiB cho test thread đạt. Không thay stack hay guard của sản phẩm để né lỗi RAM.
- GUI riêng có `LAMYNUS_PROJECT_CATALOG` và profile riêng, `LAMYNUS_MAX_BYTES=1 GiB`; các guard RAM giữ nguyên. Bản mới mở sạch và MCP live hoạt động. Hai cảnh báo RAM khi dùng catalog mặc định chưa được khẳng định đã sửa cho catalog của người dùng. Không tăng pagefile hoặc đóng ứng dụng khác.
- Ring Rail: click icon Tools, quan sát preview 18 mm, nhấp phải tạo một Circle và một Undo; Ctrl+Z bỏ Circle. Cùng owner với Top11.
- Smart Target: icon Tools → hai click ở Looking Down; live state xác nhận một Point và một Line tay nắm 2 mm, một Undo (`smart-target-desktop.json`). Ctrl+Z bỏ cả hai.
- End Cap trên Circle mẫu: A mở `Amount=`, gõ 2.5, nhấp phải đổi preview 2.5 mm mà vẫn một đối tượng nguồn/một Undo của fixture; F đảo hướng; nhấp đúp tay nắm mở editor. `end-cap-before-desktop.json` và `end-cap-preview-desktop.json`. Hai lượt kéo chưa đổi giá trị trên desktop; đang kiểm tra xử lý tọa độ cuối lúc thả. Chưa đánh dấu kéo hoặc Shift kéo đạt trên desktop.

Tổng còn thiếu các mode nâng cao chưa có số lượng batch cố định. Điểm tiếp theo: xác minh kéo/thả End Cap trên desktop, rồi luồng Shift Cylinder Supports theo trang 157–158. Không nâng human gate hoặc đánh dấu cả 31 lệnh hoàn tất.

Checkpoint kéo/thả nhanh: bổ sung xử lý vị trí cuối khi thả và gesture nhấn/di chuyển/thả trong cùng một frame. Ca egui giữ Shift kiểm cả release ở tọa độ mới và gesture ngắn, nhóm **3/3 đạt**, `build/logs/cargo-20261227-173337-542522-63572.log`. Lượt phát triển trước đó phát hiện khóa input lồng nhau; đã chuyển kiểm tra layer ra ngoài khóa, không đưa bản lỗi vào GUI. Đây chưa thay thế nghiệm thu desktop. Mẫu OS tại `physical-memory-latest.json`: RAM tổng 68.632.666.112 byte, khả dụng 22.101.442.560 byte, dự phòng vật lý 6.863.266.611 byte; còn phải trừ các reservation đang chờ. Không suy ra nguyên nhân catalog thông thường chỉ từ mẫu hiện tại.


### Kết quả desktop cuối của End Cap

Sau sửa gesture cùng frame, kéo từ (624,324) tới (624,275) trên Looking Down đã đổi Amount từ **2.5 → 7.1344 mm**. Live state xác nhận vẫn chỉ có đường nguồn và Undo của fixture (`end-cap-drag-desktop.json`). Nhấn Enter trên cửa sổ tạo **một Surface**, tổng hai đối tượng/hai Undo gồm fixture (`end-cap-commit-desktop.json`). Ctrl+Z thực trên cửa sổ bỏ Surface, giữ đúng Curve nguồn (`end-cap-undo-desktop.json`). Hoàn tác nốt fixture; tài liệu trống, Undo=0 (`final-empty-state.json`). Các lượt kéo chưa đạt phía trên là lịch sử đã được sửa ở checkpoint này. Shift kéo 0.10 mm có bằng chứng egui, chưa thử giữ Shift qua Computer Use.

Bản dựng cuối: host `build/logs/cargo-20261227-173442-430579-42260.log`, add-on có export `build/logs/cargo-20261227-173542-449298-17928.log`; đều đạt. Nhóm Tools cuối **3/3 đạt** tại `build/logs/cargo-20261227-173337-542522-63572.log`; không chạy lại suite rộng. Public source audit cuối: 16.663 source files, 603 icon bindings, 602 SVG, 0 lỗi; `git diff --check` đạt. Prune theo chính sách xóa 1 run không được trích dẫn (1 MiB), giữ 255 run cũ được trích dẫn và 10 run mới nhất.

SHA-256 host: `93be2575239ea4f1a8401ffe43a92a58dc5e85e00b034d827a0d871787709be1`; add-on: `b303693b4e9bdfa413bd4e8f64f4a2264be875c6b00d9ec28afed8b63cb07a18`. Cửa sổ kiểm thử còn mở, profile/catalog riêng; chưa thay package release hoặc profile mặc định của người dùng.

Bước kế tiếp: triển khai Shift Cylinder Supports chọn gốc → đường kính → chiều cao theo manual 157–158 và tiếp tục các mode nâng cao trong bảng 31 lệnh. Chưa có tổng số batch còn lại cố định.

## Tiếp tục: catalog mặc định và Cylinder Supports

Lỗi Projects lúc khởi động và cơ chế phục hồi sau admission tạm thời được ghi riêng tại [Projects memory recovery](2026-12-27-project-catalog-memory-recovery.md). Đã mở catalog mặc định trên cửa sổ thật với giới hạn thông thường, không override catalog hoặc max bytes; hash dữ liệu giữ nguyên. Các run mới ở `build/standalone-validation/ui-artifacts/tools-project-ram-20261227`.

Luồng Cylinder riêng nằm trong add-on Tools, dùng cùng `Builder3dPrinting`: nút Cylinder Supports hoặc alias manual `gvRPSupportCylinder` đặt SupportType=Cylinder, AutoSupports=No. Shift ở click gốc mở hai bước Diameter/Height; checkbox ba click cung cấp cùng luồng. Không giữ Shift dùng lại kích thước, một click tạo trụ. Chiều cao có dấu theo world Z; mouse-up/down trong Top dùng CPlane Y làm chiều cao, Front/Side dùng Z. Các lựa chọn giới hạn hiện hữu của LAMYNUS là Diameter 0,3–5 mm, |Height| 0,5–30 mm. Đây là nguồn mesh kín 48 cạnh quanh trục, không tuyên bố là BRep hoặc cylinder analytic exact. Workflow auto/tapered/tree/base cũ giữ riêng.

Hai ca provider mới đạt (`build/logs/cargo-20261227-202440-212657-53644.log`): stage/hover/Mirror bốn phía, bounds và closed mesh, nhớ kích thước có dấu và từ chối điểm đường kính không hợp lệ. Chúng không thay bằng chứng desktop.

Trên desktop, bật ba click rồi chọn gốc/đường kính/chiều cao trong Through Finger: tạo một Mesh đường kính 2,2699 mm, cao 4,729 mm, một Undo. Trước click cuối không có đối tượng/Undo. Ctrl+Z bỏ trụ. Evidence: `cylinder-diameter-desktop.json`, `cylinder-commit-desktop.json`, `cylinder-undo-desktop.json`. Lượt đầu của fixture Shift bị Builder nổi che toàn vùng click Looking Down; đã chuyển fixture xuống Through Finger, không bỏ qua guard vật che. Cửa sổ thật cũng phát hiện Enter idle chưa repeat Tools và panel chưa đồng bộ ngay kích thước click; các sửa này đang ở checkpoint cuối, chưa lấy kết quả tạo trụ ban đầu để coi repeat đã đạt.

Lượt kiểm package toàn bộ trước đó thất bại vì hai trang End Cap/Join History đã được sửa hướng dẫn nhưng generator/source steps chưa đồng bộ (`build/logs/cargo-20261227-203242-198497-36492.log`). Đã giữ các hướng dẫn và đưa nội dung tương ứng về source steps/generator, không xóa rồi tạo lại thư mục commands hoặc ghi đè các menu khác. Kiểm riêng Tools sẽ là bằng chứng package của batch này.

### Cylinder Supports trên cửa sổ Windows

Lượt tiếp theo đã sửa Enter khi viewport đang rảnh và lỗi khôi phục kích thước trước khi Builder được khởi tạo. Các ca tích hợp Tools đạt 4/4 trong `cargo-20261227-204305-578231-58508.log`, gồm sự kiện Shift ở điểm gốc. Hai ca provider đạt ở `cargo-20261227-204453-517324-3536.log`. Kiểm tra gói Tools đạt ở `cargo-20261227-204451-474092-21772.log`. Các log nằm trong `build/logs/`.

Host `39f48fc1578acf7d43b14c3dd2652c48285b14ef780bc812be1347f3df3aa072` và add-on `0544f35cd0752fdd55d22d3b6c5fb78fd5e6a5c977d1438f8ab2ccfbfcced234` được dựng lần lượt ở `cargo-20261227-204456-309084-38820.log` và `cargo-20261227-204604-350892-22676.log`. Trong cửa sổ thử dùng catalog mặc định, gọi `gvRPSupportCylinder` rồi bật chế độ ba click ở Through Finger. Ba điểm ảnh (700,860), (712,860), (700,800) tạo trụ Ø2,2699 mm cao 5,6747 mm. Enter trên cửa sổ mở lại Builder và tắt chế độ ba click. Một click tại (750,900) tạo trụ thứ hai có cùng kích thước hiển thị. Mỗi mesh gồm 98 đỉnh và 192 mặt. Hai lần Ctrl+Z đưa tài liệu về 0 đối tượng, Undo 0 và Redo 2. Các bản ghi nằm trong `cylinder-final-{commit,repeat,one-click,undo}-desktop.json`. Shift kết hợp click có bằng chứng egui. Kiểm tra desktop dùng checkbox tương đương.

### Outside Ring Rail và Profile Placer trên Windows

Trên rail Ø18 mm đã chọn, Outside Ring Rail và Profile Placer Free Place lấy kích thước từ rail. Đã bỏ trường cỡ mặc định gây nhầm khi đã có nguồn và bỏ Lock trùng ở Outside Ring Rail. Trong Through Finger, kéo Side từ 1,8 lên 4,5428 mm, Top từ 3 lên 6,4994 mm, Bottom từ 1,5 lên 5,8506 mm. Nhấp đúp mở ô số, Enter trong ô đóng editor. Reset đưa Top/Side/Bottom về 3/1,8/1,5. Trước khi xác nhận vẫn chỉ có rail nguồn và một Undo. Enter tạo Outside Rail, Ctrl+Z trả về một rail. Bản ghi gồm `outside-side-hover-final.json`, `outside-top-long.json`, `outside-bottom-long.json`, `outside-reset.json`, `outside-commit.json` và `outside-undo.json`.

Trong Profile Placer Free Place, đã dùng dòng lệnh của cửa sổ thử đặt Comfort 45°, Tilt 12°, XOffset 1 mm, Mirror Yes. Nhấp nút Break Mirror giữ tiết diện Comfort 315°, Tilt −12°, XOffset −1 mm khi đổi tiết diện chính sang Flat 72°. Enter tạo hai polyline cùng một lượt. Ctrl+Z trả về rail nguồn. Xem `profile-break-desktop.json`, `profile-after-change.json`, `profile-commit-desktop.json` và `profile-undo-desktop.json`. Hai ca provider đạt trong `cargo-20261227-210640-182051-58344.log`, kiểm riêng gói Tools đạt trong `cargo-20261227-210644-807363-29372.log`. Các ca tích hợp kiểm thêm MirrorRotate và hình học của bản sao sau khi tách. Chưa xác nhận F6, History sau commit hay mọi cấu hình hai rail.

Các thao tác trên dùng host `046b58d5c8438b59b22b5ea2250ae036fbba94f88c102f086a0b17ad77ef958a` và add-on `f542c02fd002817561c015ef27b21db5c6f370837c038f28e061981cf0e49e15`, log `cargo-20261227-210659-905645-4456.log` và `cargo-20261227-210811-202624-63588.log`. Cả 6 ca tích hợp đạt trong `cargo-20261227-210514-563036-61024.log`. Tuy vậy, kéo nhanh 15 pixel trên Windows sau Reset có lúc giữ nguyên độ dày đáy. Đã tái hiện trong egui khi sự kiện di chuyển đi cùng lần nhấn, xem `outside-short-after-reset.json` và `cargo-20261227-211444-745048-29792.log`.

### Kiểm lại kéo ngắn và gói cuối

Khi sự kiện di chuyển đi cùng lần nhấn, vị trí cuối khung hình có thể nằm ngoài ô tương tác. Bản sửa dùng điểm nhấn gốc trên đúng lớp, phiên và viewport, sau đó áp dụng độ dời theo trục tại lúc nhấn. Sáu ca tích hợp đạt trong `build/logs/cargo-20261227-211515-394108-37488.log`, gồm di chuyển cùng lần nhấn, toàn bộ thao tác trong một khung hình và di chuyển cùng lần thả.

Host `c2b187c2ca91bfefecfd7a59369b0ea7402163b3624a5b74ce76b9ddb4cac83d` và add-on Rust LAMYNUS `09687ca808e29ab51c82ba5ddb1fe243fd124fb62ff9165a8681c9d6114d46d5` được dựng trong `cargo-20261227-211646-164838-32048.log` và `cargo-20261227-211648-070169-61216.log`. Gói trong cấu hình thử khớp 353/353 lệnh, đủ 31/31 Tools. Cả 31 lệnh mở từ đường gọi menu qua MCP live rồi Cancel trở về Command, 0 đối tượng và 0 Undo. Đây là kiểm tra đăng ký, mở và hủy. Các chế độ hình học và phím riêng vẫn cần kiểm từng lệnh.

Trên Windows, kéo ra ngoài 15 pixel ở từng tay nắm Bottom, Side, Top đều tăng 1,4187 mm ở mức zoom thử nghiệm. Sau Reset, kéo từ (624,897) tới (624,912) tăng đáy từ 1,5 lên 2,9187 mm. Nhấp Euro rồi tắt Lock giữ số đo. Enter tạo một Outside Rail, Ctrl+Z giữ lại rail nguồn. Thêm một lần Ctrl+Z trả tài liệu thử về trống. Các bản ghi trong cùng run gồm `outside-short-fixed.json`, `outside-side-short-fixed.json`, `outside-top-short-fixed.json`, `outside-short-after-reset-fixed.json`, `outside-euro-final.json`, `outside-lock-final.json`, `outside-euro-commit-final.json`, `outside-euro-undo-final.json`, `live-tools-start-cancel.json` và `native-exports.json`. Catalog mặc định vẫn nguyên SHA-256. Chưa kiểm mọi tổ hợp Shape/Lock hay chỉnh History sau khi tạo.

### F6, Object on Curve và History của rail ngoài

Đối chiếu Book 2 trang 135–139 và 164–167. F6 ở chế độ Gem có hai mục riêng cho vật đang có và thư viện. Chỉ mục chọn vật được nối với `BuilderObjectOnCrv`. Giữ nguyên lệnh Gem on Curve và nhánh Browser chưa hỗ trợ. F4 trong phần hướng của manual chỉ gốc thế giới. LAMYNUS thêm phím F4 khi đang chạy Object on Curve và CMD trống để chọn cùng giá trị với `Direction=F4`. Phím M và F là chữ tắt của LAMYNUS. CPlane giữ mặc định tương thích, F4 và Down dùng trục âm Z của vật dựng tại gốc thế giới. Nếu một vị trí trùng gốc, F4 báo không có hướng và cho điều chỉnh đoạn. GemTops áp dụng cho một đá LAMYNUS dựng thẳng ở gốc có dữ liệu mặt bàn. Bản sao đá mang mã đối tượng riêng.

Trong `build/logs/`, 3 ca provider đạt ở `cargo-20261227-215243-720249-24908.log`. Đã kiểm ma trận preview và kết quả, hướng F4/Down, Flip, tỷ lệ, điểm đặt mặt bàn hoặc đai, tay nắm, hướng không xác định và giới hạn số bản sao tính cả điểm cuối. Lượt tích hợp đầu vướng hủy texture của khung thử egui. Sau khi giải phóng texture đúng cách, 8 ca đạt ở `cargo-20261227-215522-753599-52544.log`. Kiểm tra riêng gói Tools đạt ở `cargo-20261227-215541-272507-63976.log`.

Cửa sổ thử dùng host `74f0e25ebac8f3574805f60c26a45623dfed6b51ca29b274c7efda08854f96d4` và add-on Rust `e2d445b35a9469354d85643ee6f7e9ad3828f87e28cd5b9d88fc311ccac063b8` theo `cargo-20261227-215556-693533-14936.log` và `cargo-20261227-215707-011797-59080.log`. Bản ghi tại `build/standalone-validation/ui-artifacts/tools-ooc-f6-20261227`. Tạo đường 24 mm, đá tròn 6 mm và chọn trước đường qua MCP. Trên Windows bấm F6 → Gem → Object on Curve Sel, click đá trong Through Finger, bấm F4, bật Gem Tops rồi nhập Count=3 qua CMD. Hai tay nắm hồng đổi đoạn thành 7,882–92,118%. Kéo khối đỏ đổi Z Offset thành 1,324 mm, kéo nút trắng đổi Roll thành 37,933°. Phím M chuyển sang Spacing. Kéo tay nắm tím từ 2 lên 7,675 mm giảm số bản xem trước từ 11 xuống 3. Phím F bật Flip. Trước Enter vẫn chỉ có 2 đối tượng và 2 Undo. Enter tạo 3 đá, Ctrl+Z khôi phục dữ liệu đối tượng trùng bản ghi nguồn. Xem `ooc-*.json` và `gem.json`.

Preview mesh trên desktop hiện khung bao đã biến đổi. Đã kiểm tọa độ mặt bàn qua ca tích hợp, chưa xác nhận trực quan bề mặt đá ở mọi góc. Kéo Start/End được quy đổi theo tiếp tuyến cục bộ và chiều dài đường lấy mẫu. Chưa nghiệm thu đường xoắn, đá nằm trong block, vật đích, trình duyệt, khoảng cách biến thiên hoặc tay nắm tỷ lệ. MSR sau khi tạo tiết diện bằng Profile Placer còn mở.

### Kiểm lại F6 General và Edit Outside

Bản thử đầu nhận rail ngoài là đường phẳng vì bộ phân loại chỉ biết tên OutsideRingRail trong khi History ghi OutsideRail. F6 General trên một đường thông thường cũng đặt mục chọn vật dưới vùng đang thấy và để mục Browser bị mờ phía trên. Đã nhận cả hai tên rail, đưa lựa chọn vật cạnh Browser, dùng chung thứ tự khi sửa menu, và giữ nguyên macro thư viện. Edit Outside chỉ mở History cho rail ngoài hợp lệ, có quyền chỉnh sửa.

Ba ca F6 đạt ở `cargo-20261227-220552-026870-32120.log`, kiểm nhóm menu mặc định đạt ở `cargo-20261227-220727-752952-14348.log`. Bản cuối gồm host `ef0514dde775d329bfe72075385ffbd62b183d6db628e6b7fd38d24dc31ad43f` và add-on `6a596dae0c82b4c71968e02e6ff5eb9af8384d318a63be2ae15ec50ad0cc2a16`, log `cargo-20261227-220737-173796-17516.log` và `cargo-20261227-220738-742411-13396.log`. Gói kiểm thử có đủ 353/353 lệnh, 31/31 Tools mở qua menu bằng MCP và Cancel về Command với 0 đối tượng, 0 Undo.

Trên Windows chọn Outside Rail bằng MCP rồi nhấn F6, click Edit Outside ở đầu nhóm. Builder khôi phục độ dày hông 2,1 mm. Nhập SideThickness=2.5 qua CMD rồi nhấn Enter. Hai rail giữ nguyên mã và số Undo tăng từ 2 lên 3. Ctrl+Z khôi phục đúng dữ liệu trước khi sửa. Với Ring Rail Ø18 mm, F6 → Add Profiles mở Profile Placer. Esc giữ hai rail, 2 Undo. Bản ghi `rail-{before,edit,changed,undo}.json`, `f6-add-profiles.json`, `f6-add-cancel.json`, `final-empty.json`. Catalog mặc định giữ nguyên hash. Có một cảnh báo về giới hạn tính snap điểm giữa NURBS khi mở History, chưa xác minh mọi kiểu snap. Chưa kiểm Profile Between 2 Rails hoặc chỉnh MSR sau tạo.

## Kiểm tra ngày 28/12/2026 trên Windows

### Điểm giữa NURBS của Outside Rail

Ca hồi quy Ø18 mm tái hiện lỗi `NURBS midpoint work` trước khi sửa trong `cargo-20261228-104741-781690-57856.log`. Với NURBS bậc ba không tuần hoàn, không có seam và có các trọng số 1, LAMYNUS dựng từng đoạn Bézier từ tiếp tuyến một phía tại nút rồi chia đôi để giới hạn sai số chiều dài trong không gian. Giữ ngân sách tính, kiểm tra hủy và giới hạn bộ nhớ. Các dạng khác giữ luồng cũ. 35/35 ca osnap đạt trong `cargo-20261228-105626-743342-14788.log`, gồm smooth và Euro Shank, đường đảo chiều có góc và phép co giãn không đều.

Thư mục `build/standalone-validation/ui-artifacts/tools-mid-taper-20261228`. Host và add-on do LAMYNUS biên dịch theo `cargo-20261228-105614-082223-32588.log` và `cargo-20261228-105616-119014-27220.log`. Dùng MCP tạo Ring Rail Ø18 và Outside Rail hông 2,1 mm, chọn rail ngoài. Bấm F6 → Edit Outside trên Windows, không thấy cảnh báo khi mở History. Esc rồi Line, nhập Mid và click lệch đáy trong Through Finger. Đầu đường xấp xỉ (0,000126 mm, 0 mm, −10,5 mm), trong dung sai 0,001 mm. Xem `rail-history.json` và `mid-line.json`.

### Chân đỡ côn hai điểm, Book 2 trang 158–159

Trong 3D Printing, chọn Large Tapered, click đầu chạm rồi chân. AutoProject chiếu tâm chân xuống cao độ mặt trên của Support base nằm ngang đã chọn, hoặc BaseZ mặc định 0 mm. Chuyển sang Medium, nhấn A tắt AutoProject, bật Shared Start Point bằng chuột, nhấn M bật Mirror X. Hai click chân kế tiếp dùng chung một đầu lệch trục. Trước Enter có 0 đối tượng, 0 Undo. Enter tạo 5 mesh, mỗi mesh 66 đỉnh và 128 mặt. Ctrl+Z trả về 0 đối tượng. Gọi lại gvRPSupportLine, đặt một cặp rồi Esc vẫn 0 Undo. Xem `large-*.json`, `medium-*.json`, `supports-*.json`, `repeat-*.json`. A và M là chữ tắt theo ngữ cảnh LAMYNUS. Đường kính đầu và chân là lựa chọn ban đầu của LAMYNUS, Medium 0,55 và 1,2 mm, Large 0,8 và 1,8 mm. Manual không cho số mặc định. Chưa hỗ trợ chiếu lên bề mặt bất kỳ. Mỗi lượt tối đa 32 nhóm chân. Quad Mirror và đế được chọn có kiểm tra ở cấp add-on.

### Join History và Smart Target on Curve End, Book 2 trang 147–149

Tạo hai đường có một đầu chung. Gọi Join History, click một đường rồi Enter vẫn chờ chọn. Click thêm đường còn lại rồi nhấp phải để tạo đường nối, giữ cả hai nguồn. Ctrl+Z trả lại dữ liệu hai đường trùng bản ghi ban đầu. Smart Target on Curve End nhận một click gần đầu đường xiên, đặt điểm tại (10, 0, 4) mm và tay nắm 2 mm theo tiếp tuyến. Xem `join-*.json` và `smart-end.json`. Lần thử đầu của Smart Target Add cần thêm Enter sau khi chọn tay nắm.

### Smart Target Add, Smart Blend và Smart MSR

Bản tại `build/standalone-validation/ui-artifacts/tools-smart-ends-20261228` dùng host `cargo-20261228-110421-680650-43692.log`, add-on `cargo-20261228-110431-761222-42412.log`. Đối chiếu gói Tools đạt trong `cargo-20261228-110212-497987-43500.log`. 11 ca nhập và History đạt trong `cargo-20261228-110242-935939-14792.log`, 39 ca add-on đạt trong `cargo-20261228-110423-228566-56656.log`.

- Tạo hai Smart Target có tay nắm 6 mm qua MCP. Trên Windows, click một tay nắm rồi click hướng mới đã thêm một tay nắm, không cần Enter ở giữa. Ctrl+Z trả lại hai điểm và hai tay nắm. Xem `add-picked.json`, `add-done.json`, `add-undo.json`.
- Chạy Smart Blend trước khi chọn. Click đầu trái của tay nắm bên trái rồi đầu phải của tay nắm bên phải. Click thứ hai tạo một đường, Undo tăng từ 2 lên 3. Tọa độ X của bốn điểm điều khiển lần lượt là −8, −13,96285, 13,96285 và 8 mm. Xem `blend-first.json` và `blend-out.json`. Chọn sẵn hai tay nắm vẫn dùng hướng tự động và Enter. Ca tích hợp kiểm ghi tệp, mở lại, đổi Bulge và dựng lại với hai phía đã chọn. Chưa thử tệp từ phiên bản phát hành cũ.
- Smart MSR bỏ qua thân đường nối, nhận tay nắm. Kéo cung xoay trong Looking Down thay đổi tay nắm bên trái và cực điều khiển liền kề của đường nối, giữ nguyên phía phải. Gọi lại qua menu tắt bộ lọc. Ctrl+Z khôi phục toàn bộ dữ liệu đối tượng. Xem `msr-curve.json`, `msr-handle.json`, `msr-rebuild.json`, `rotate-undo.json`. Lần đầu gõ lại tên Smart MSR lại mở giai đoạn nhập góc do lệnh cũ bị hủy trước khi xét bật/tắt. Cần kiểm thêm thao tác với nhiều tay nắm cùng một điểm và mạng nhiều nhánh.

### Kết quả kiểm lại Smart MSR

Đã sửa đường nhập lệnh để gọi lại Smart MSR sẽ tắt bộ lọc như menu. Kiểm cả gvSmartMSR và SmartMSR. Trong `build/standalone-validation/ui-artifacts/tools-msr-toggle-20261228`, so sánh `on.json` với `off.json` cho cùng đối tượng và cùng số Undo. Dùng Smart Target Add tạo hai tay nắm chung điểm. Kéo cung xoay của tay nắm ngang chỉ làm thay đổi đúng mã đối tượng đã chọn. Ctrl+Z khôi phục hai tay nắm và điểm. Xem `one-of-two.json`, `independent-rotation.json`, `independent-undo.json`.

Bản cuối có 11/11 ca tích hợp đạt trong `cargo-20261228-110653-636228-35740.log`. Host và add-on theo `cargo-20261228-110816-765568-38612.log`, `cargo-20261228-110818-383186-64348.log`. Mã SHA-256 lưu trong `docs/lamynus-progress.json`. Gói thử đăng ký 353 lệnh. 31/31 mục Tools mở qua menu bằng MCP và Cancel về Command, không thay tài liệu hoặc Undo. Ba lần chạy dùng cấu hình thử riêng, giữ giới hạn RAM, catalog mặc định giữ nguyên SHA-256. Tính cả các lượt trước đã thử trực tiếp ít nhất một thao tác riêng ở 12/31 mục gồm Ring Rail, Outside Ring Rail, Profile Placer, Profile End Cap, Object on Curve, 3D Printing, Smart Target, Smart Target Add, Smart Target on Curve End, Smart Blend, Smart MSR và Join History. Chưa nghiệm thu đủ mọi chế độ.

## Thử thêm 19 mục trên Windows ngày 28/12/2026

Bộ mẫu 14 đối tượng từ `crates/lamynus-app/tests/tools_desktop_fixture.rs`. Dữ liệu kiểm tra nằm trong `build/standalone-validation/ui-artifacts/tools-remaining-19-20261228`. Bản đầu dùng `cargo-20261228-113346-746765-15888.log` và `cargo-20261228-113503-202910-33712.log`. MCP mở lệnh qua menu, chọn sẵn đối tượng theo tên, đặt một số tham số và đọc kết quả. Cột thao tác ghi các phím, cú nhấp và nút đã thử bằng Windows. Với 17 thay đổi hình học, mỗi lần Undo qua MCP khôi phục danh sách đối tượng trùng `base.json`. Hai lệnh báo cáo không sinh Undo. Tổng cộng 31/31 mục có ít nhất một thao tác riêng trên Windows qua các lượt thử.

| Lệnh | Thao tác Windows | Kết quả và tệp JSON |
|---|---|---|
| Custom Rail | M, Enter | Từ 2 lên 4 rail, `cr-done` |
| Custom Rail Advanced | R, nhấp phải | Rotate bật, 3 đường mới, `adv-done` |
| Four Rail Profile | Hai cú nhấp trong Through Finger, Enter | Đổi RotateY qua CMD trước khi tạo một tiết diện, `four-done` |
| Curve Transform | M, Enter | Mirror, đổi Rotate qua CMD, sửa đúng đường Top, `ct-done` |
| Center Line | Nhấp Start | Thêm một đường từ Sheet và hai biên, `center-done` |
| Surface Inset | D, F4, nhấp điểm hướng, Enter | Chọn thêm biên qua MCP, thêm mặt nghiêng 15°, `in-done` |
| Surface Pullback | B, Enter | Insert Only với Bevel, khối 172 mặt, `pull-done` |
| Profile | Nhấp trong Looking Down | Thêm tiết diện rộng 6 mm, `profile-done` |
| Profile Merge | Nhấp đường thứ hai, chọn Overlap từ danh sách chồng hình | Tạo ngay một đường, `merge-picked` |
| Image Trace | S, nhấp gốc | Tắt Smooth, tạo đường từ ảnh PGM tự sinh, `trace-done` |
| Object Checker | Enter | Phát hiện cạnh hở trên mẫu 11 mặt, `check` |
| Mesh Repair | Enter | Clean Each giữ nguồn, bản sửa 12 mặt qua Object Checker, `repair-done`, `rechecked` |
| Mesh Reducer | D, Enter | Thay Band từ 1152 xuống 568 mặt, `reduce-done` |
| Mesh Mapper | M, nhấp Transform | Tắt Maintain Z, thêm mesh 12 mặt, `map-done` |
| Boolean Builder | Enter ở hai giai đoạn | Difference giữ Cutter, Block 122 mặt, `bool-done` |
| Ring Resizer | Nhấp 19,25 mm, Enter | Thêm một nhẫn 1152 mặt, `resize-done` |
| Metal Weights | Calculate, Close | Bảng hiển thị 240 mm³ và 3,720 g cho vàng vàng 18K theo bộ mật độ LAMYNUS. `weight-calc` ghi trạng thái tài liệu |
| Bermark Library | Ctrl+A trong ô đường dẫn, mở thư mục, chọn mẫu, Top, Add to document | Thêm 14 đối tượng, `bermark-done` |
| Stuller Findings Library | Ctrl+A, mở thư mục, chọn mẫu, Side, Add to document | Thêm 14 đối tượng, `stuller-done` |

Hai thư viện dùng cùng tệp 3DM do LAMYNUS xuất từ tài liệu thử. Khả năng nhập toàn bộ thư viện thương mại chưa được xác nhận. Chữ tắt M, R, S, B và D phụ thuộc vào tùy chọn LAMYNUS đang hiện.

### Kiểm lại cấu hình cũ

Bản `cargo-20261228-114442-042273-15916.log` và `cargo-20261228-114443-707297-58376.log` đổi US 6, 8 qua ISO về VNM 16,51 và 18,13 mm bằng hai lần nhấn S. Enter tạo hai mesh và một Undo. Xem `us-valid`, `us-key`, `iso-key`, `batch-done`. Phát hiện cấu hình VNM cũ lưu cỡ gốc 7 dù đã chọn rail Ø18 mm. Chọn US trên menu thả xuống bị từ chối, xem `legacy-us`.

### Kiểm tra nâng cao ngày 28/12 trên Windows

Dùng cùng bộ mẫu 14 đối tượng, hồ sơ tùy chọn thử riêng và catalog Projects mặc định. Không đặt biến tăng ngân sách bộ nhớ. Các tên ngắn bên dưới chỉ tệp JSON trong thư mục kiểm tra trên. Mở lệnh và chọn trước qua cầu nối của tiến trình thử. Bàn phím, chuột và kéo tay nắm trên cửa sổ Windows được ghi riêng.

- Ring Resizer, trang 143–144. Trước khi mở, hồ sơ lưu `rs_ring_size = 7.0`, hệ VNM, danh sách 16,51 và 18,13 mm. Chọn Rail và Band, bảng nhận Ø18 mm. Nhấp US / Canada được 6 và 8. Nhấn S sang ISO được 51,867695 và 56,957075 mm chu vi, S lần nữa trở về đúng hai đường kính VNM. Tắt Symmetrical, kéo tay nắm phải trong Through Finger từ 35° tới 56,665°, bên trái vẫn 35°. Nhấp Resize tạo hai mesh 1.152 mặt mỗi chiếc, giữ nguồn. Một Undo phục hồi đủ 14 đối tượng. Xem `saved-size`, `legacy-fixed`, `iso-fixed`, `vnm-fixed`, `rs-right` và `rs-result`. US làm tròn theo bước ¼ cỡ nên một đường kính tùy ý có thể thay đổi khi qua US.
- Kiểm Ctrl+nhấp bằng sự kiện con trỏ egui với modifier trong `cargo-20261228-140850-277077-36636.log`, hai ca đạt. Thao tác này chưa thử bằng Ctrl kết hợp chuột trên desktop.
- Bản `cargo-20261228-194058-083192-24552.log` với gói `cargo-20261228-194108-504054-39776.log` đã qua phần Resizer. Trên bản này chọn một tiết diện rồi nhấp dòng MSR đầu tiên trong F6 lại mở Profile mới, xem `msr-open`. Kiểm thử cũ tìm theo mã nội bộ nên bỏ sót trường hợp trùng nhãn trong menu. Đã sửa phân giải dòng `_gvProfile` có nhãn MSR và kiểm duy nhất một dòng MSR có thể bấm.

#### Chuột và phím dùng chung

- `cargo-20261228-194951-068489-13216.log` đạt 13 ca tích hợp. Ca `tools_input_first_inline_action_matches_mouse_and_keyboard` mở từng lệnh với hai phiên egui độc lập, nhấp tùy chọn CMD đầu tiên ở một phiên và phát phím tương ứng ở phiên còn lại. Cả 25 cặp cho cùng prompt và bản nháp, không tạo đối tượng hay Undo. Đây là sự kiện egui trên giao diện 1280 × 900. Sáu mục không có cùng cơ chế đầu vào là Ring Rail, Metal Weights, Smart MSR, Join History, Object Checker và Profile Merge. Xem thao tác riêng của sáu mục ở các lượt Windows phía trên.
- `cargo-20261228-194700-654982-12276.log` xác nhận vùng nhấp của Sizes kéo sang hàng thứ hai mà không ăn sang tùy chọn kế tiếp. Trước đây trình vẽ chỉ đăng ký hàng đầu. Ca tích hợp chung InterpCrv trong `cargo-20261228-194819-891514-24584.log` đòi Cancel trên giao diện dùng provider Curves. Đối chiếu `addons/curves/src/variants_tests.rs` xác nhận hàng này dùng StartTangent. Kiểm thử mới phân biệt hai đường gọi và xác nhận gõ Cancel vẫn hủy.
- `cargo-20261228-140351-080403-33176.log` đạt 45 ca của gói Tools. Các chữ tắt do LAMYNUS gán theo tùy chọn hiện hành được kiểm theo nhãn gạch dưới. Không quy các chữ này cho manual khi nguồn chỉ mô tả thao tác.

#### Kết quả bản Windows sau sửa

Bản debug `cargo-20261228-195538-132680-51236.log` và add-on LAMYNUS biên dịch từ mã nguồn với `--features export` trong `cargo-20261228-195539-604142-58640.log`. Gói xuất 353 lệnh, đủ 31 mục Tools, không trùng. Mở và hủy 31 mục qua menu, sau mỗi lượt so sánh đủ 14 đối tượng và số Undo bằng 0. Có cảnh báo biên dịch về mã chưa dùng. Khi biên dịch kiểm thử không có export, cần build lại thư viện với export trước lúc đóng gói và kiểm tra bằng `tools/verify_addon_exports.py`.

| Lệnh và trang Book 2 | Thao tác Windows, tham số và kết quả | Bản ghi |
|---|---|---|
| Ring Rail 134–135 | S mở SizeSystem, nhập us và Enter. Ø18 thành US 7,75. Gửi RingSize=7 và SizeSystem=vnm qua CMD. Enter tạo đường tròn bán kính 8,66 mm. | rr-us, rr-us7, rr-vnm, rr-enter |
| Ring Resizer 143–144 | Nhấp SizeSystem ở CMD, nhấn S qua US, ISO và VNM. Với cấu hình cũ, kết quả vẫn là US 6, 8 và VNM 16,51, 18,13. Enter thêm hai mesh, Undo phục hồi. | final-rs, final-dia, final-us, final-iso, final-vnm, final-batch |
| Profile Placer 135–139 | Enter đặt cặp đối xứng, chọn một tiết diện, F6 rồi nhấp MSR. Mở đúng vị trí 315° và Tilt −12°. CMD TopWidth=6 thay 4 mm. Preview giữ nguyên tài liệu. Nhấp phải thay một tiết diện tại cùng ID, Ctrl+Z phục hồi cả hai. | final-placed, msr-fixed, msr-preview, msr-commit, msr-restored |
| Four Rail Profile 141–142 | Hai nhấp Through Finger. U bỏ điểm đang chờ sau cặp trùng hình chiếu. Nhập cặp thứ hai theo tọa độ CPlane, U giảm từ hai mặt cắt về một. Enter tạo một NURBS bậc 3. | frp-first, frp-cancelpick, frp-second-ok, frp-undo, frp-result |
| Smart Blend và Smart MSR 147–149 | Tạo ba target bằng CMD. Nhấp hai phía của tay nắm giữa cho hai nhánh, chọn Line trong danh sách chồng hình. Kéo cung xoay tay nắm chung cập nhật đúng hai đường và một tay nắm. Gọi lại MSR để tắt. Ctrl+Z phục hồi cả hai nhánh. | smart-pair, smart-dual, smart-back |
| Object on Curve 164–167 | T đổi sáu bản cách đều thành bốn bản với tỷ lệ 100–200%. Chọn Bottom làm đích và nhấn F đảo hướng. X sau Enter là −5, −2,4074, 0,9259 và 5 mm. Với đích Sheet và Fixed 3 mm, kéo tay nắm EndScale xanh lên 326,989%. X sau Enter là −5, −2, 1 và 4 mm. | taper, ooc-flip, ooc-out, fixed-surf, blue-drag, fixed-out |
| Mesh Mapper 168–169 | Enter tạo mesh 12 mặt. Mở lại, nhấp Select last result chọn đúng mesh và đóng lệnh, không thêm Undo. | mapper-out, mapper-select |
| Curve Transform 169–171 | Hold 20, Bend 70, Angle 0, Mirror tắt. Nhấn S, gõ −50, Enter cập nhật Scale, Enter ghi. Viewport hiển thị 7,500 mm từ đường thẳng 10 mm. | ct-input, ct-scale, ct-done |
| Boolean Builder 171–173 | O bật OneByOne, F bật ForceBoolean. Enter xác nhận Block, chọn Cutter rồi Enter. Difference cho Block 122 mặt, giữ dao. | bool-one, bool-force, bool-one-result |

Đối chiếu cuối `advanced-final` trùng danh sách đối tượng ban đầu, không còn Undo hay lựa chọn. SHA-256 catalog mặc định không đổi. Không thấy lỗi ngân sách bộ nhớ trong stderr. Kiểm tra lại 13 ca Tools trong `cargo-20261228-195354-330493-24652.log` và 9 ca CMD trong `cargo-20261228-195531-991114-45008.log` đều đạt. Đã sửa Cancel dạng chữ cho InterpCrv sau khi phát hiện phiên vẫn mở.

**Phạm vi còn lại** gồm liên kết đối xứng sau khi đặt, profile cũ thiếu dữ liệu nguồn, Sweep 4 History, mạng Smart lớn hơn, nhiều dao và BRep, thư viện thương mại, phần in 3D và kiểm thử Ctrl+chuột vật lý. Đích Object mới hỗ trợ điểm, đường lấy mẫu và mặt NURBS chưa trim. Gem Size ước tính theo bề rộng X của một nguồn. Phép phân bố theo tỷ lệ là quy ước LAMYNUS khi manual không đưa công thức. Lời nhắc tạo mới khi sửa MSR đã được thay ở bản dưới.

#### Kiểm lại sau sửa lời nhắc MSR

Bản `cargo-20261228-200550-547695-58228.log` và gói `cargo-20261228-200552-010169-35164.log`. Ca tập trung `cargo-20261228-200439-706535-62004.log` đạt. Kiểm lại 31/31 lượt mở và hủy. Trên Windows, chọn rail Ø18 với cấu hình VNM cũ lưu 7, chuyển thẳng VNM → US → VNM qua CMD. Nhấn Enter tạo hai mesh đúng nhãn, Undo về dữ liệu gốc. Mở lại MSR qua mã F6, CMD hiện hướng dẫn cập nhật tiết diện. Esc giữ nguyên hai đối tượng, mở lại thấy đúng 4 mm, Enter ghi 6 mm trên một tiết diện, Ctrl+Z khôi phục. Xem `last-us`, `last-vnm`, `last-rs-out`, `last-msr-esc`, `last-msr-enter`, `last-msr-undo`, `last-final`. Catalog mặc định giữ nguyên mã băm. Lượt này báo khôi phục bố cục mặc định vì bản ghi Object on Curve trong thư mục thử trùng tên layout.json. Đã đổi tên bản ghi thành ooc-layout.json. Bố cục người dùng nằm ngoài thư mục thử.

## Boolean, lùi bước và đổi ni trên Windows ngày 28/12/2026

Bản thử dùng `cargo-20261228-204735-236364-13216.log` và gói LAMYNUS tự biên dịch `cargo-20261228-204736-731941-52772.log`, cấu hình riêng, catalog mặc định, không điều chỉnh giới hạn RAM. Đối chiếu 353 lệnh đăng ký, đủ 31 Tools. Gọi 31 lệnh qua giao diện kiểm thử của tiến trình với nguồn menu, kiểm tra lời nhắc, hủy từng lệnh và so sánh đủ 14 đối tượng. Không phát sinh Undo. Các thao tác sau dùng chuột và bàn phím Windows. Khi ghi chọn theo tên, bộ thử chuẩn bị lựa chọn qua kết nối cục bộ.

| Lệnh và trang Book 2 | Thao tác và kết quả | Bản ghi trong tools-remaining-19-20261228 |
|---|---|---|
| Boolean Builder 171–173 | Nhấp dao, F6 → Boolean, nhấp vật, chọn Block trong danh sách chồng Sheet, nhấp phải. Difference cho 122 mặt và thể tích 208 mm³. Ctrl+Z khôi phục. CMD `_gvReverseInputBoolean` và Enter cũng cho cùng kết quả. Cài đặt Union lưu trước đó vẫn giữ khi mở lại bảng. | pick-again, picked-reverse, picked-block, picked-cut, picked-undo, reverse-done, bb-reverse-right, bb-reopened |
| Boolean Builder 171–173 | Nhấp Set objects, chọn Band và Cutter theo tên. Reset xóa hai nhóm, đưa tùy chọn về mặc định. Lặp lại với OneByOne bật, KeepCutters tắt và nhấp Do Boolean. Band không giao được giữ, Cutter được dùng và xóa, Block 122 mặt. Union cho 182 mặt. M chuyển sang Intersection, Enter cho 56 mặt và 32 mm³. Mỗi lần một Undo. | bb-set, bb-2tools, bb-reset, bb-2ready, bb-2done, bb-union-out, bb-intersection-out |
| Surface Inset 167 | Chọn Sheet theo tên, bật Direction. Nhấp hai điểm, U hai lần trở về điểm đầu. Chọn lại hai điểm, thêm Outline theo tên rồi nhấp phải. Tạo một mặt với Length 0,5 mm, Angle 15°. | dir-1, dir-2, dir-u, dir-u2, dir-wall, dir-finish |
| Cylinder Supports 157–158 | Bật DefineDimensions. Nhấp gốc và đường kính, U từ chiều cao về đường kính rồi U về gốc. Chọn lại ba điểm cho một trụ gồm 192 mặt. | cyl-height, cyl-undo-height, cyl-undo-diameter, cyl-new-h, cyl-out |
| Tapered Supports 158–159 | Tắt AutoProject, bật SharedStartPoint và Mirror X. Nhấp đầu và hai chân. U rút nhóm cuối, chọn lại chân rồi Enter cho bốn mesh, mỗi mesh 128 mặt. | tap-pair2, tap-undo, tap-redo, tap-out |
| Ring Resizer 143–144 | Chọn Band và Rail theo tên. S chuyển từ US 6 và 8 qua ISO đến VNM 16,51 và 18,13 mm. Enter tạo hai mesh 1.152 mặt mỗi chiếc. | rs-real-us, rs-real-iso, rs-real-next, rs-real-created |

U và Set objects là cách LAMYNUS đưa thao tác ra giao diện. Manual mô tả các bước nhập, không xác nhận U là phím gốc. Ca Rust dùng hai dao trùng nhau, chọn ID lớn trước và xác nhận dao thứ hai được giữ khi không cắt thêm được. Ca Shift+nhấp của Cylinder từng thất bại vì điểm cũ vẫn khóa hướng sau Undo. Sau sửa, kiểm tra lại điểm tham chiếu, Shift+nhấp, 25 cặp chuột/phím và các ca Tools khác đều đạt trong 14 ca của `cargo-20261228-204601-251917-65136.log`. Ca riêng Surface Inset đạt trong `cargo-20261228-204349-672840-48296.log`.

Cuối lượt `advanced2-final` trùng 14 đối tượng ban đầu, không còn lựa chọn hay Undo. Đã đóng bản thử. Mã băm catalog không đổi, stderr trống. Còn kiểm chứng BRep, nút Undo Boolean riêng, Shift chọn nhiều dao trên desktop, các chế độ chân đỡ khác, Ctrl+nhấp vật lý, liên kết profile và Sweep 4 History.

## Liên kết Profile Placer và Four Rail ngày 28/12/2026

Máy Windows chạy bản `cargo-20261228-211308-950853-58332.log` và gói `cargo-20261228-211310-388513-57780.log` với cấu hình thử riêng. Bộ thử chọn theo ID hoặc tên và đọc trạng thái qua kết nối cục bộ gắn với tiến trình. Chuột và bàn phím tương tác trực tiếp trong cửa sổ LAMYNUS. Gọi từ menu và hủy đủ 31 mục, kiểm tra 14 đối tượng sau từng lần hủy.

**Profile Placer, Book 2 trang 135–139.** Chọn Rail Ø18, đặt hai tiết diện tại 45° và 315°. Chọn tiết diện 315°, nhấn F6 và nhấp MSR. Kéo tay nắm đỏ của phía đối diện, nhấn S chuyển Comfort sang Court. Đổi TopWidth thành 6 mm và Tilt thành 15°. Preview không ghi đối tượng. Nhấp phải cập nhật đúng hai ID cùng lúc, vị trí 302,227° và 57,773°, độ nghiêng +15° và −15°. Mở MSR từ phía 57,773°, nhấn B rồi đặt rộng 5 mm, Enter để tách. Đối tác vẫn rộng 6 mm và hình học không đổi. Ctrl+Z khôi phục đủ hai liên kết. Thử riêng nút Break Mirror và Esc giữ nguyên cặp. Xem `pair-created`, `pair-msr`, `pair-drag`, `pair-before`, `pair-after`, `pair-opposite`, `pair-click-break`, `pair-esc-idle`, `pair-split`, `pair-undo`. Chỉ liên kết cặp có tham chiếu hai chiều hợp lệ. Tiết diện độc lập và dữ liệu cũ không tự ghép. Chặn ghi cặp trùng trên trục đối xứng. Phím B do LAMYNUS gán cho Break Mirror.

**Four Rail Profile, Book 2 trang 141–142.** Chọn Top, Bottom, Upper, Lower. Nhấp hai cặp điểm trong Through Finger. Kéo khối vàng đưa vị trí tiết diện cuối từ 71,192% sang 81,595%, kéo tay nắm trắng để Rotate Z đạt 11,349°. Enter ghi hai đường NURBS bậc 3 kèm bốn mã rail. Tiết diện đầu vẫn ở 26,739%. Chọn riêng hai tiết diện và gọi Surface → Sweep 4 qua giao diện kiểm thử, thu được BRep, một lần Undo trở về hai đường, thêm một lần về bộ mẫu. Xem `frp3-a` đến `frp3-d`, `frp3-move`, `frp3-rotate`, `frp3-commit`, `frp3-sweep`. Không gắn mã rail khi DeleteCurves xóa nguồn.

**History và giới hạn.** Kiểm thử tích hợp Rust dùng sáu nguồn và dịch cả nhóm 10 mm theo X. Sau khi gọi replay, vị trí X nhỏ nhất của lưới hiển thị BRep cũng dịch 10 mm với sai số dưới 0,0001 mm. Kiểm tra riêng ba ca Sweep 4 trong `cargo-20261228-211032-062807-54492.log` đều đạt. Phép thử này dùng rail thẳng và lệnh Sweep 4 riêng. Chưa xác minh tự cập nhật khi sửa từng rail cong hoặc History cho tùy chọn Create Sweep 4 trong bảng. Còn chỉnh điểm biên dạng, Boolean BRep, Blend Supports và kiểm thử tổ hợp Ctrl+chuột trên desktop.

**Esc trên Windows sau phím tắt.** Khi thử MSR sau B, Windows gửi Backspace, ký tự lặp và sự kiện nhả Esc mà thiếu sự kiện nhấn. Trước sửa phải nhấn Esc lần thứ hai. Với dòng nhập rỗng, LAMYNUS nhận lại lần nhả phím vật lý và chỉ bỏ ký tự lặp khi trùng phím tắt vừa dùng. Không can thiệp vào bản nháp, bộ gõ đang soạn hoặc lần chuyển tiêu điểm. Cả 16 ca Tools đạt trong `cargo-20261228-212228-790394-49472.log`. Sau khi bổ sung chuỗi Backspace và ký tự lặp vào ca Esc, chạy riêng ca đó đạt trong `cargo-20261228-212731-345757-48096.log`.

Bản Windows `cargo-20261228-212839-131170-2328.log`, add-on LAMYNUS `cargo-20261228-212840-782333-59832.log` đăng ký 353 lệnh, gồm đủ 31 Tools. Gọi và hủy qua kênh kiểm thử menu thành công 31/31. Chọn từng phía 45° và 315°, gọi MSR qua kênh F6. Thử phím B rồi Esc một lần trên cửa sổ ở mỗi phía. Cả hai lần chỉ ghi nhận nhả Esc, trở về Command, còn chọn đúng tiết diện ban đầu, giữ nguyên dữ liệu và số bước Undo. Mở lại cặp, Enter ghi 300° và 60°, Tilt +10° và −10° trong một lần. Undo khôi phục đủ cặp, hoàn tác tiếp và bỏ chọn trở về 14 đối tượng, 0 Undo. Xem `esc-in`, `e-result`, `last-b`, `last-e`, `last-pair-preview`, `last-pair-commit`, `mirror-final`. Đã đóng cửa sổ thử.

## Blend Supports trong 3D Printing ngày 29/12/2026

Theo Matrix 8 Book 2 trang 156–157 và LAMYNUS-L3-10-03-004. Bảng 3D Printing và `gvRPSupport` chạy cùng phiên Rust. LAMYNUS gán C cho ChainSupports, L cho BlendContinuity và U cho Undo khi có điểm. Manual nêu các tùy chọn, chưa xác nhận chữ tắt gốc. Large Shared Start dùng đường kính 1,2 mm và 0,55 mm theo lựa chọn mặc định của LAMYNUS, cả hai đều sửa được.

- Trong `cargo-20261229-003010-462016-54172.log` ca hình học đạt với ba kiểu nối. Kiểm tra lưới kín, thể tích dương, đường kính đầu, nhánh đối xứng, điểm trùng, hover, Undo và ArmLength quá giới hạn. Bản thử `cargo-20261229-003341-094697-65680.log` và gói `cargo-20261229-003343-104775-38864.log` đã qua 17/17 ca Tools trong `cargo-20261229-003044-092344-39840.log`.
- Trên Windows, mở bằng CMD, nhấn C tắt ChainSupports, chọn ba điểm trong Through Finger, U giảm từ hai nhánh xuống một, chọn lại điểm rồi nhấn C bật nối tiếp. Nhấp phải ghi hai lưới, mỗi lưới 650 đỉnh và 1.296 tam giác. Ctrl+Z khôi phục 14 đối tượng. Xem `bs-cmd`, `bs-c-key`, `bs-end2`, `bs-u2`, `bs-chain-on`, `bs-right`, `bs-undo`.
- Trên bảng, nhấp Large Shared Start và Quad Mirror, chọn ba điểm trong Looking Down. Đổi BlendContinuity bằng nhấp vào tùy chọn CMD từ Continuity sang Position. Chọn Tangency rồi Enter ghi tám lưới cùng một bước Undo. Ctrl+Z khôi phục nguyên bộ mẫu. Xem `bs-large`, `bs-quad`, `bs-t1` đến `bs-t3`, `bs-pos`, `bs-tangency`, `bs-enter`, `bs-undo8`.
- Kết quả là lưới lấy mẫu đường tâm với đoạn nối thẳng, Bézier bậc ba hoặc bậc năm. Hướng lấy theo pháp tuyến trung bình tại điểm chạm tam giác của lưới đã chọn, chiếu vuông góc dây cung, hoặc trục Z làm tham chiếu khi thiếu hướng. Phép thử viewport dùng các điểm trên mặt phẳng dựng. Chưa xác minh tiếp xúc chính xác trên mọi bề mặt, tự giao khi uốn gắt, va chạm với mẫu hay khả năng in.

**Kiểm tra cửa sổ đóng và Esc.** Lượt 38304 mất kết nối sau khi ghi trạng thái của lần nhấn L đầu, chưa có sự kiện Esc trong nhật ký. Không có mã thoát đã lưu hay lỗi trên stderr. Chưa xác định nguyên nhân lần đóng này. Đã bổ sung theo dõi mã thoát riêng cho cửa sổ thử. Cùng tệp thực thi SHA-256 `e30573000227a9df06b8e3a182ad6cb832b6b25a6379f510b40fc366c1e8ae0a` ở lượt 27580, thử L ba lần rồi Esc trước và sau khi mở và hủy đủ 31 lệnh, sau đó lặp lại khi đang xem trước 8 chân. Cả ba lần chỉ nhận sự kiện nhả Esc, trở lại Command với đúng 14 đối tượng và 0 Undo. L giữ nguyên khi BlendTension bị ẩn. LAMYNUS chỉ nhận lại chuỗi ký tự khớp phần cuối các phím tắt vừa xử lý trong dòng nhập rỗng, có kiểm tra tiêu điểm và bộ gõ. Cửa sổ vẫn mở đến khi chủ động đóng, mã thoát 0. Xem `bs-final-l1` đến `bs-final-l3`, `bs-final-esc`, `bs-menu-esc`, `bs-preview-esc` và `process-27580.json`. Bản thử dùng `cargo-20261229-004323-859424-62452.log` và `cargo-20261229-004327-249393-65440.log`, 17/17 ca đạt trong `cargo-20261229-004004-294844-14872.log`.

## Undo Boolean ngày 29/12/2026

Book 2 trang 173, LAMYNUS-L3-04-18-004 và LAMYNUS-L3-01-02-007. Trước đây bảng Tools thiếu Undo Boolean. Nay có nút trên bảng mở lại, U khi CMD trống và tùy chọn đang hiện, cùng lệnh `UndoBoolean` khi rảnh. Chữ U là lựa chọn LAMYNUS. Xác minh mã giao dịch của phép Boolean vừa ghi trùng với mục kế tiếp trên ngăn Undo trước khi gọi tác vụ hoàn tác. Chặn khi đang tính hoặc đã có giao dịch khác. Ca Rust `tools_input_boolean_reverse_and_ordered_worker` đã qua trong `cargo-20261229-005321-257694-58764.log`, bao gồm nhánh F6 và hai dao, nhánh sau Undo có cùng số bước nhưng là một giao dịch khác.

Bản Windows `cargo-20261229-005920-916990-4040.log`. Chọn Block, Cutter qua kênh kiểm thử gắn tiến trình, Enter xác nhận Difference với KeepCutters. Block từ 12 lên 122 tam giác, thể tích báo 208 mm³. Với gói trước, nhấp Undo Boolean ở bảng bên trái khôi phục đủ 14 đối tượng (`ub-1-done`, `ub-button`, `ub-click`). Gói biên dịch lại `cargo-20261229-005922-920948-15544.log` đăng ký 353 lệnh, 31/31 Tools mở và hủy không đổi mẫu. Lặp lại bằng phím U trong bảng và bằng CMD khi rảnh, cả hai khôi phục đủ 14 đối tượng và 0 Undo (`ub-2-done`, `ub-u`, `ub-3-done`, `ub-cmd`). Thêm Point (11,12,13) rồi gọi UndoBoolean bị từ chối đúng, còn nguyên 15 đối tượng và một Undo (`ub-added`, `ub-refused`). Ctrl+Z bỏ điểm. Thử L ba lần rồi Esc lần thứ tư trên bản mới, nhận đúng ba trạng thái và thoát lệnh sau một Esc. Xem `ub-recheck-l1` đến `ub-recheck-l3`, `ub-recheck-esc`, `ub-clean`. Đóng chủ động mã 0, stderr trống, catalog Projects không đổi. Chưa kiểm Boolean BRep, History phụ thuộc và Shift chọn nhiều dao trực tiếp.

## Phím kết hợp với chuột và chữ tắt Tools ngày 29/12/2026

Đối chiếu Book 2 trang 135–139, 143–144 và 171–173, cùng LAMYNUS-L3-01-07-002 và 004 về tập chọn. Các chữ tắt là quy ước LAMYNUS. Khi các chữ trong tên đã được dùng, LAMYNUS hiện phím còn trống trong ngoặc vuông ngay trước tên. Phần giá trị sau dấu bằng không dùng để xác định vị trí gạch dưới.

- Trên Windows, bản thử đầu cho thấy khi tắt Mirror, phím tắt đổi từ C sang B. Trong Free Place đã cố định C cho Mirror, B cho Break Mirror khi có cặp. Bản cuối dùng `cargo-20261229-015021-499845-64524.log`. Trên rail Ø18, vị trí 45°, nhấn C hai lần chuyển 2 → 1 → 2 tiết diện, Enter tạo hai đường NURBS và Ctrl+Z phục hồi 14 đối tượng. Xem `mirror-on`, `mirror-off`, `mirror-on-again`, `mirror-applied` và `mirror-restored`.
- Qua kênh kiểm thử gắn với tiến trình 35224, mở 31/31 mục theo mã menu rồi hủy từng lệnh. Không đổi dữ liệu hoặc số bước Undo. Trong Blend Supports, dùng bàn phím Windows nhấn L ba lần, Tangency → Continuity → Position → Tangency. Esc trả về CMD. Đối chiếu lại 14 đối tượng gốc trước khi đóng chủ động, mã 0, stderr trống, catalog Projects không đổi. Xem `mod-l0` đến `mod-l3`, `mod-esc`, `mod-clean` và `process-35224.json`. Chưa xác định nguyên nhân cửa sổ cũ từng đóng.
- [Bản thử cửa sổ riêng](../../crates/lamynus-app/examples/tools_modifier_replay.rs) dùng cùng MatrixApp và hồ sơ add-on thử. Phát sự kiện egui trên Windows, nhả phím ngay sau nút chuột trong cùng khung hình. Không phát tổ hợp chuột và phím vật lý. Đọc cờ tại lúc thả chuột. Ctrl+nhấp 12,25 mm hai lần thêm rồi bỏ cỡ đó mà vẫn giữ 16,51 và 18,13 mm. Chuyển về US 6 và 8, xác nhận thêm hai đối tượng rồi Undo. Với Boolean Builder, chọn dao trái rồi Shift+nhấp dao phải. Ctrl+quét từ phải qua trái bỏ dao phải và bỏ đánh dấu vật bị cắt. Vật đã xác nhận ở bước trước vẫn được cắt bởi dao trái, thể tích từ 72 còn 64 mm³ và một Undo. Lặp L ba lần và Esc, vẫn nhận thêm khung hình trước khi đóng. Xem `tools-remaining-19-20261228/modifiers.log`. Bản thử dùng ngăn xếp 8 MiB như ứng dụng trên Windows MSVC.
- Hai kiểm thử chọn cỡ nhẫn trong `cargo-20261229-013239-947879-26256.log` và 8 kiểm thử chọn trong viewport ở `cargo-20261229-015206-128528-53260.log` đã đạt. Chưa xác nhận toàn bộ chế độ phụ, thao tác kết hợp trên thiết bị vật lý, Boolean BRep và sửa tiết diện riêng trên rail cong phức tạp.

### Đối chiếu phím với nút tương ứng

Lượt đầu `cargo-20261229-014809-963241-20096.log` đạt 158 cặp trong 25 lệnh. Ca `tools_input_inline_actions_match_mouse_and_keyboard` đọc chữ gạch dưới từ chính dòng lệnh egui, phát chữ đó và so sánh với lần nhấp vào tham số cùng tên ở phiên lệnh khác. So sánh prompt, bản nháp, số đối tượng và Undo trên cửa sổ egui 1280 × 900 với cấu hình mặc định và thêm Free Place của Profile Placer. Sáu lệnh có cách nhập riêng là Ring Rail, Metal Weights, Smart MSR, Join History, Object Checker và Profile Merge. Kết quả 158 cặp chỉ bao gồm các trạng thái trên. Khi nhấp vào trường số, kiểm tra dừng ở bản nháp chờ giá trị.

Bản cuối `cargo-20261229-015443-643206-27488.log` đạt 17/17 ca tích hợp, gồm 158 cặp trên 25 lệnh và kiểm tra phím C của Mirror. Mỗi lần phát thao tác đều mở lại lệnh, đối chiếu prompt ban đầu và dùng ngữ cảnh egui mới.

Cùng bản Windows ở tiến trình 19936, nhấn S rồi nhập us và vnm trong Ring Rail đổi Ø17,32 mm → US 7 → Ø17,32 mm. Nhấp Apply tạo đường tròn bán kính 8,66 mm. Ctrl+Z phục hồi mẫu. Nhấp phải xác nhận Object Checker trên mesh hở. Với Profile Merge, chọn Outline và Overlap rồi nhấp phải tạo một đường, giữ hai nguồn. Ctrl+Z phục hồi mẫu. Với Join History, hai đường song song rời nhau Top và Bottom giữ nguyên bước chọn sau khi nhấp phải. Esc hủy. Smart MSR đã thử Esc khi chờ chọn. Metal Weights đã mở với Block rồi nhấn Esc, chỉ xác nhận tập chọn trống, không kiểm lại trọng lượng ở lượt này. Xem `mod-us`, `mod-vnm`, `mod-rail-apply`, `mod-oc`, `mod-oc-result`, `mod-merge-right`, `mod-join-result`, `mod-smart-cancel`, `mod-weights-esc` và `mod-final`. Đóng chủ động mã 0, catalog không đổi.

## Four Rail Profile trên rail cong ngày 29/12/2026

Đối chiếu Matrix 8 Book 2 trang 141 và phần tiếp ở trang 142. Add Profile từng lưu một vị trí làm tròn nên có thể trùng với tiết diện chính hoặc mất góc nghiêng. Nút và tùy chọn CMD `AddProfile` nay cùng tạo một bản đang chờ đặt. A là phím LAMYNUS. Kéo Move hoặc chọn hai điểm để tách tiết diện. Enter khi chưa đặt không ghi hai đường trùng. Phím U bỏ lượt thêm hoặc khôi phục dữ liệu của tiết diện trước. Move theo tiếp tuyến tại vị trí mới và đặt lại hai góc xoay của riêng tiết diện di chuyển. Rotate Y dùng tay nắm trắng. Các đường đã đặt giữ mặt phẳng, kiểu và góc riêng.

Windows, hồ sơ thử riêng `tools-four-20261229`. Mẫu `curved-four.lamx` có bốn NURBS bậc 2, hai đường đảo chiều. Mở lệnh qua kênh kiểm thử gắn tiến trình 48652, đặt Knife tại 32%, Rotate Z 8°, Rotate Y 25°. Nhấp Add Profile rồi Enter khi chưa di chuyển vẫn còn 4 nguồn và 0 Undo. U hủy lượt thêm. Nhấn A rồi kéo khối vàng trong Through Finger tới 70,511%, hai góc về 0°. Đặt D và Rotate Y −35° qua CMD. Nhấn Enter trên cửa sổ tạo hai đường NURBS bậc 3, mỗi đường mang bốn mã nguồn, một Undo. So sánh tiết diện Knife với lần tạo riêng, cả 23 điểm điều khiển trùng nhau. Một lần Undo phục hồi đủ bốn nguồn. Kiểm lại bằng CMD với vị trí 72%, U trả về Knife 32%, 8° và 25°. Thử thêm bằng hai tọa độ cho mặt phẳng x = 3 rồi xác nhận. Thử kéo Rotate Y bằng điều khiển Windows bị gián đoạn nên chỉ ghi nhận giá trị nhập qua CMD. Chưa kiểm đầy đủ mặt Sweep 4 trên các rail có nhiều giao điểm.

Xem `curved-start`, `curved-add`, `curved-block`, `curved-back`, `curved-a`, `curved-drag`, `curved-d`, `curved-commit`, `single-commit`, `restore-again`, `plane-commit`, `curved-closed` và `process-48652.json`. Cửa sổ đóng chủ động mã 0. Kiểm thử 4 ca Four Rail ở `cargo-20261229-021144-924405-65880.log`, lưu và mở lại mẫu cong ở `cargo-20261229-021414-306899-46508.log`, tích hợp Sweep 4 và History trên rail thẳng ở `cargo-20261229-021417-606365-40480.log`. Bản cửa sổ `cargo-20261229-021440-658327-60632.log` và add-on từ mã nguồn LAMYNUS `cargo-20261229-021442-655047-63228.log`.

### Rotate Y và Profile End Cap trên bản cuối

Trên bản Windows `cargo-20261229-022200-501560-53192.log`, tiến trình 55928 mở và hủy 31/31 lệnh theo mã menu, không đổi 14 đối tượng và số bước Undo. Gói thử khai báo và đăng ký đủ 353 lệnh, gồm 31 Tools. Trên bốn đường thẳng, đặt Knife tại 30%, Rotate Y 15°, Add Profile và chuyển bản mới tới 74%. Kéo tay nắm trắng Rotate Y trong Side View thành −33,838°. Enter tạo hai NURBS bậc 3 ở x = −2 và 2,4 mm. Undo khôi phục đủ mẫu. Xem `straight-two`, `straight-rotate-y`, `straight-commit`, `straight-clean` và `process-55928.json`. Đóng chủ động mã 0, catalog không đổi.

Book 2 trang 162–163 yêu cầu Shift khi kéo Profile End Cap cho bước 0,10 mm. Đã sửa trường hợp nhả Shift sau nút chuột trong cùng khung hình. Phát sự kiện egui trong cửa sổ Windows, kéo từ 2,50 tới 4,26 mm cho Amount 4,30 mm, xác nhận tạo một đối tượng, giữ nguồn và Undo về 5 đối tượng. Trong cùng lần thử, Ring Resizer đổi hai cỡ về US 6 và 8, Boolean còn 64 mm³, Blend Supports L ba lần rồi Esc không đóng cửa sổ. Xem `modifiers.log` và `cargo-20261229-022031-667142-25104.log`. Chưa thử Shift kèm chuột trên thiết bị vật lý. Lượt `cargo-20261229-021941-868163-62252.log` đạt 16/16 ca tích hợp đã chọn, gồm kéo nhanh đến 5,18 mm cho 5,20 mm. Không chạy lại toàn bộ 158 cặp trong lượt này.

## Set Plane và Sweep 4 trên ray uốn ngược ngày 29/12/2026

**Đối chiếu.** Matrix 8 Book 2 trang 141–142 mô tả cách định mặt phẳng bằng hai điểm trong Through Finger và đặt bản sao bằng Set Plane. Book 1 trang 203 mô tả chọn riêng tiết diện để chạy Sweep 4. LAMYNUS gán L cho Set Plane khi dòng nhập trống. Việc dùng trung điểm của đoạn bấm để chọn nhánh và giới hạn mặt giữa các tiết diện trên ray hở uốn ngược là cách triển khai của LAMYNUS. Manual không ấn định các chi tiết này.

**Thử trên Windows.** Hồ sơ riêng `tools-branches-20261229`, mẫu `hairpin.lamx` gồm bốn NURBS bậc 2, hai ray đảo chiều. Dùng kênh điều khiển gắn tiến trình để chọn ray, mở mã menu và đọc trạng thái. Nhấp nút Set Plane trong bảng, bấm hai điểm trên viewport được 85,224%. Nhấn L và bấm hai điểm trên nhánh dưới ở cùng hoành độ được 14,776%. U đưa về 85,224%. A rồi L, bấm theo chiều ngược lại. Enter khi thiếu điểm giữ 4 nguồn và 0 Undo. Điểm thứ hai đặt bản sao tại 69,81%. Enter thêm 2 đường bậc 3 kèm đủ mã bốn ray trong 1 Undo. Z của điểm điều khiển nằm trong khoảng 6,542–9,553 và 4,608–7,620 mm. Xem `final-panel`, `final-upper`, `final-key`, `final-lower`, `final-restore`, `final-incomplete`, `final-two`, `final-commit`.

**Lỗi và kiểm tra lại.** Tiến trình 24220 trả về `unsupported Sweep 4 builder` khi nhận toàn bộ ray gập. Tiến trình 41380 dùng cùng hình học hai tiết diện. Chọn riêng hai tiết diện và gọi `LAMYNUS-SURFACE-119` qua kênh menu, nhận BRep 4 mặt, 12 cạnh, 8 đỉnh. Hai lần Undo trả về nguyên bốn nguồn. Xem `sweep-fail`, `final-sweep`, `final-clean`. Rust nội suy theo các mẫu trên đoạn đã chọn, dùng chung tham số dọc đường ghép và gọi API dựng mặt, ghép mặt hiện có. Trên mẫu này đã kiểm toàn bộ đỉnh lưới hiển thị sau khi chạy lại History đều có Z trên 4 mm. Chưa chứng minh sai số liên tục dọc ray, trường hợp nhiều nếp gập, ray kín hoặc tự cập nhật sau khi kéo từng điểm điều khiển. Phép thử dùng lệnh Sweep 4 riêng, không kiểm hộp Create Sweep 4.

**Kiểm tra chung.** Tiến trình 27680 mở và hủy 31/31 mục theo mã menu, giữ 14 đối tượng và 0 Undo. Cả ba cửa sổ đều đóng chủ động với mã 0. Catalog Projects giữ nguyên SHA-256. Lần phát sự kiện egui Windows cần thêm `target/debug` vào PATH riêng của tiến trình thử để tìm thư viện. Đạt đổi 16,51 và 18,13 mm sang US 6 và 8, Ctrl quét bỏ dao Boolean còn 64 mm³, L ba lần rồi Esc trong Blend Supports và Shift kéo End Cap tới 4,30 mm. Xem `modifiers.log`. Chưa xác minh Shift kèm chuột vật lý.

**Nhật ký trong build/logs.** Các tệp dưới đây có tiền tố `cargo-20261229-` và đuôi `.log`.

- `025206-044450-54884` mở lại mẫu, `025445-964234-59652` đạt 5 ca Four Rail, `025454-066017-21520` kiểm nhánh gần và đoạn cuối ray kín.
- `030552-399072-56732` đạt 18/18 ca tích hợp, gồm 158 cặp chuột và phím trên 25 lệnh. Sáu giao diện riêng nằm ngoài số cặp trên. `030721-135111-63476` đạt 4/4 ca Sweep 4, gồm đảo chiều tiết diện và chạy lại History. `030933-611097-47632` đạt 110/110 ca hình học.
- `030637-800395-37488` và `030645-667914-64900` tạo bản thử nhánh và gói add-on riêng. Sau khi chạy kiểm thử, `031050-798376-11436` và `031100-212891-56960` dựng lại ứng dụng và thư viện xuất lệnh. Kiểm tra bảng đăng ký được 353 mã, đủ 31 Tools, không trùng mã. Chưa cài vào cấu hình làm việc của người dùng.
