<h1 align="center">
  <img src="Resources/branding/Lamynus-Gold-Icon.png" width="96" height="96" alt=""><br>
  Lamynus
</h1>

<p align="center">
  <strong>Phần mềm CAD 3D nguồn mở cho thiết kế trang sức</strong><br>
  Dựng nhẫn, bố trí đá, ước tính khối lượng kim loại và chuẩn bị mẫu để in 3D.
</p>

<p align="center">
  <a href="https://github.com/MYuitsu/Lamynus/releases"><strong>Bản phát hành</strong></a> ·
  <a href="README.md">English</a> ·
  <a href="#progress">Tiến độ</a> ·
  <a href="#contributors">Người xây dựng</a> ·
  <a href="#donate">Ủng hộ</a>
</p>

<a id="release-notes"></a>
<a id="installation"></a>

## Bắt đầu

**Lamynus dùng định dạng dự án `.lamx`.** Ứng dụng kiểm tra cả đuôi tệp và chữ ký LAMX. Đổi đuôi tệp của một dự án cũ không chuyển đổi được dữ liệu.

**Bản phát triển trên Windows x64** đã được thử với thao tác lưu, mở lại và trao đổi dữ liệu 3DM. Giải nén toàn bộ gói Lamynus, sau đó chạy `Start-Lamynus.cmd` hoặc `lamynus.exe` trong thư mục `Lamynus`.

[Mã nguồn và kết quả kiểm thử Windows](docs/validation/2026-12-31-lamynus-identifiers.md) đã có trên nhánh chính. Bản này chưa có trên [trang phát hành](https://github.com/MYuitsu/Lamynus/releases). Nếu dùng gói đã công bố, hãy làm theo hướng dẫn đi kèm đúng phiên bản.

| Hệ điều hành | Tệp khởi động trong gói Lamynus |
| --- | --- |
| Windows x64 | `Start-Lamynus.cmd` |
| macOS 15+ · Apple Silicon | `Lamynus.app` |
| Ubuntu 24.04 x64 | `Lamynus/lamynus` |

Ubuntu cần phiên đồ họa, GPU được hỗ trợ và `zenity` để hiển thị hộp thoại tệp. [Kết quả kiểm thử Lamynus](docs/validation/2026-12-31-lamynus-lamx.md).

<details>
<summary>Biên dịch từ mã nguồn</summary>

Sau khi cài Rust và [các thư viện cần thiết](tools/ci/README.md#windows-standalone-build), chạy lệnh sau tại thư mục gốc của dự án.

```sh
python tools/cargo_logged.py build --release --bin lamynus -j 2
```

Tệp thực thi nằm trong `target/release/`, nhật ký trong `build/logs/`.

</details>

**Menu trái mặc định** mở với Menu chính phía trên Lịch sử. Hàng File–Reset nằm trên cùng. Lịch sử giữ tối đa chín lệnh gần nhất cùng Undo và Redo trên một hàng. Chọn độ chi tiết và chế độ hiển thị ngay trên thanh Display. Dưới Info & Settings, 12 nhóm xếp thành hai cột, mỗi cột sáu nút. Tên dài được viết tắt khi thiếu chỗ. Rê chuột lên nút để xem tên đầy đủ, rồi chọn lệnh trong lưới 5 × 4 bên phải. Hai hàng trải hết chiều ngang phía trên Layers chứa 11 lệnh nhanh và nút F6. Thu gọn Main Menu để ẩn cả hàng trên và khối lệnh. Nếu bạn đã lưu bố cục riêng, ứng dụng giữ bố cục đó. Dùng **View → Lamynus Menus → Reset Menus** để trở về mặc định.

**Bố cục menu** · Mở **Main Menu → ≡ → Cổ điển** (Classic) để đưa Lịch sử lên trước và đặt 12 nhóm ngang trên lưới 10 × 2. Chọn **Lamynus** để trở lại bố cục gọn. Cũng có thể chọn trong **View → Lamynus Menus**. Cả hai bố cục dùng [bốn màu nền](docs/validation/2026-12-31-lamynus-menu-layouts.md) cho Snaps, Info & Settings, lưới lệnh và lệnh nhanh.

**Mặt nhẫn tròn** · Lamynus [tự chia lưới theo độ cong](docs/validation/2026-12-31-adaptive-surface-display.md) khi hiển thị mặt NURBS chưa cắt. Mở lại mẫu cũ để xem đường tròn mượt hơn mà vẫn giữ nguyên kích thước.

**Ring Rail** · Vào **Options → View → Ring Rail**. **Always on top** mặc định vẽ đường rail màu cam lên trước khối. **Normal depth** để khối gần hơn che đường rail. Các lớp ẩn vẫn được giữ ẩn. Có thể [chuyển Light và High detail](docs/validation/2026-12-31-archive-detail-rail.md) sau khi mở lại tệp chứa BRep.

**Màu mặc định** · Mặc định, bốn góc nhìn dùng nền gần đen (#020202). Hai thanh bên và lịch sử Command dùng xanh lá đậm (#01391C), dòng nhập dùng xanh lá (#005126). Chọn **Near black** trong **Options → View** để khôi phục nền gần đen. Lamynus giữ các màu riêng đã lưu.

**Màu nền vùng vẽ** · Mở **Options → View → Viewport background**. Chọn một trong 12 tông dịu hoặc nhấn ô màu cạnh **Custom**. Xem thử trên bốn góc nhìn, chọn **OK** để lưu hoặc **Cancel** để bỏ thay đổi. **Original** khôi phục nền mặc định theo chế độ hiển thị.

**Màu và phông theo vùng** · Vào **Options → Colors & fonts** rồi chọn một trong 16 vùng. Đổi nền, màu chữ và phông cho từng vùng có chữ. Hai cột dock chỉ chọn nền. Nhập tên, chọn **Save profile** rồi **OK** để lưu cả nền vùng vẽ. Dùng **Profile** để đổi bộ màu mà vẫn giữ bố cục. **Reset region** chỉ khôi phục vùng đang chọn. **Cancel** bỏ mọi thay đổi chưa xác nhận.

**Bảng màu Sanzo Wada** · Trong **Colors & fonts**, chọn [Indigo 139](https://www.haishokusokan.com/palettes/139), [Jade 202](https://www.haishokusokan.com/palettes/202) hoặc [Amber 192](https://www.haishokusokan.com/palettes/192). Lamynus đã điều chỉnh độ sáng và độ bão hòa cho nền tối. Mỗi lựa chọn phối lại nền vùng vẽ, menu, Command và màu chữ, giữ nguyên phông.

**Phân biệt các khung** · Display có nền xanh lam, Snaps xanh lục, Info & Settings tím, Main Menu xám đậm, phím tắt và F6 nâu hổ phách. Nếu đang dùng profile cũ, hãy chọn lại theme để áp dụng màu mới. Các nút từ Builder đến Render cao 26 px, cách nhau 3 px. Cuộn thanh bên để xem các bảng phía dưới.

<a id="progress"></a>

## Tiến độ kỹ thuật

**01/01/2027 · Biểu tượng lệnh.** [Bộ biểu tượng mảng khối](docs/images/lamynus-faceted-icons.svg) gồm 602 SVG chính và 16 mẫu tiện ích. [Kiểm tra trên Windows và cách xuất lại](docs/validation/2027-01-01-faceted-icons.md) chỉ áp dụng cho hình vẽ và hiển thị.

[Thao tác chuột trong Main Menu](docs/validation/2026-12-30-menu-mouse.md) đã đối chiếu 289 vị trí biểu tượng với CMD và kiểm nhấp phải ở 273 lời nhắc đầu. Có kiểm kết quả riêng cho 11 thao tác Transform, gọi lại cạnh Fillet Edge, điều khiển khung nhìn, Custom, Reset, Utilities, Measure và Cluster. Chưa kiểm đủ các bước chọn và kéo của mọi lệnh.

[Kiểm tra File và Utilities](docs/validation/2026-12-30-menu-mouse.md#user-library) gồm thư viện, sửa mesh, áp mesh lên mặt, độ sâu GPU, Make2D, yêu cầu mở Stuller, chuẩn bị ảnh in, sửa cạnh và tách mặt lỗi. Khi bật tiện ích trang sức trên Windows, 65/66 biểu tượng hàng trên thuộc phạm vi có xử lý. Còn System 6 HD 3 View, máy in và kiểm đủ thao tác trên desktop.

[Kiểm tra hình học bằng chuột và CMD](docs/validation/2026-12-30-menu-mouse.md#curve-surface-solid) đối chiếu tọa độ mẫu của 13 lệnh Curve, lớp và kết quả của Rebuild và FitCrv, ba lệnh Surface và thể tích chín khối cơ bản, kể cả Undo và Redo.

[Blend và BlendCrv](docs/validation/2026-12-30-menu-mouse.md#blend-và-blendcrv) đã được thử bằng menu và CMD, gồm kéo tay nắm, chọn cạnh, cắt và nối. Đường nối riêng giữa hai đường nguồn chính xác có thể cập nhật theo nguồn sau khi mở lại dự án.

[Phím Enter trong vùng vẽ và dòng lệnh](docs/validation/2026-12-29-default-enter.md) đã được kiểm tra ở bước nhập đầu tiên của 349 lệnh thuộc 11 nhóm công cụ.

[Kiểm thử Enter cho Polyline](docs/validation/2026-12-29-polyline-enter.md) gồm mở từ biểu tượng Curve, chọn đỉnh và kết thúc đường mở khi nhận sự kiện nhả phím hoặc ký tự xuống dòng đi kèm Enter.

Xem [hướng dẫn chuột và phím tắt Surface](addons/matrix/addon/surface-input.md) để nhập số, xác nhận bằng Enter hoặc chuột phải và kéo tay nắm. [Bảng đối chiếu từng lệnh](docs/validation/surface-matrix8-9-input-audit.md) ghi tài liệu tham khảo và các bước cần kiểm tra thủ công.

Lamynus chạy độc lập. Rust quản lý tài liệu, lịch sử hoàn tác và giao diện. OCCT xử lý hình khối, còn openNURBS đảm nhiệm việc đọc và ghi tệp 3DM.

Với [tệp Rhino 5–9](docs/validation/2026-12-25-rhino-compatibility.md), **Open** tạo dự án mới chưa lưu, còn **Import** thêm vào dự án hiện tại và cho phép hoàn tác một lần. Nếu tệp thiếu đơn vị mô hình hoặc trang, Lamynus yêu cầu chọn đơn vị gốc. Báo cáo nhập tệp ghi rõ lưới thay thế, mặt phẳng cắt và đối tượng chưa dựng được. Rhino 9 mới được thử bằng tệp do SDK tạo. Lamynus vẫn xuất 3DM theo định dạng Rhino 5.

Nếu block thiếu đơn vị riêng, hãy chọn đơn vị gốc của từng block hoặc áp dụng cùng một đơn vị cho cả danh sách. Lamynus giữ định nghĩa chưa đặt và chuyển TextDot thành chú thích chữ. Mặt phẳng cắt dùng chung các góc nhìn mô hình của phần vừa nhập. Xem [kết quả khôi phục 44 đối tượng trên 93 tệp](docs/validation/2026-12-27-rhino-import-recovery.md).

Khi đọc hình học, Lamynus có thể [khôi phục mô hình Rhino 5](docs/validation/2026-12-25-rhino5-import-recovery.md) dù thiếu liên kết lịch sử hoặc có sai số làm tròn ở vị trí block. Với BRep lỗi, Lamynus chỉ dùng lưới thay thế khi mọi mặt đều có lưới hợp lệ trong tệp. Lưới này không có khả năng chỉnh sửa như BRep.

Lamynus có thể dựng song song các đường hiển thị trên những BRep độc lập khi đủ RAM và CPU. Xem [số đo tốc độ nhập và kiểm tra hình học](docs/validation/2026-12-25-rhino5-wire-performance.md).

Trên Windows, Open và Import dùng lại dữ liệu biên khi dựng nhiều đường trên cùng mặt BRep. Xem [tốc độ Release và kiểm tra đường hiển thị](docs/validation/2026-12-26-rhino-brep-display-wires.md). BRep lớn được ưu tiên chuyển đổi và đưa vào tài liệu theo thứ tự gốc. Xem [thời gian nhập trên Release và kiểm tra hình học](docs/validation/2026-12-25-rhino-priority-release.md) và [cách đọc song song dữ liệu lưới](docs/validation/2026-12-25-rhino-release-parallel-import.md).

Open và Import cắt đường hiển thị BRep theo biên trên mặt và tính lại trong không gian 3D nếu kết quả chưa chắc chắn. Xem [thời gian nhập sáu tệp và kiểm tra hình học](docs/validation/2026-12-25-rhino5-display-wire-speed.md).

Lamynus có thể tách đỉnh bị gộp nhầm trên cạnh biên ngắn và giữ nguyên đường cong, mặt gốc. Xem [kết quả phục hồi tám vỏ hở và kiểm tra sáu tệp](docs/validation/2026-12-25-rhino5-open-brep-recovery.md).

Khi gặp lỗi ghép cạnh tại đường nối hoặc lỗi nội suy đường cắt trên mặt phẳng, Lamynus thử dựng lại BRep từ dữ liệu gốc. Xem [kiểm tra 56 khối và hiệu năng lưới lớn](docs/validation/2026-12-25-rhino5-editable-recovery.md).

| Hạng mục | Tiến độ đến 13/12/2026 |
| :--- | :--- |
| [Thử xoay nhẫn pavé](docs/validation/2026-12-30-pave-orbit.md) | Phóng lớn Perspective với 15 đá. Shaded làm mịn lưới thân nhẫn và chấu, giữ mặt cắt đá và cạnh sắc. Wireframe vẫn hiện cạnh đa giác. |
| [Xoay và hiển thị viewport](docs/validation/2026-12-29-viewport-motion-materials.md) | Light giữ độ phân giải gốc và MSAA 4× khi xoay. Menu từng ô có Ghosted, X-Ray, Plastic, Shiny Plastic, Artistic, Ice, Render View với bóng OptiX khi khả dụng và False Object để tìm mặt hoặc khối hở. |
| [Hiển thị viewport](docs/validation/2026-12-13-grid-ghosted.md) | F7 bật/tắt lưới ở ô hiện hành. Display → Show Grid áp dụng cho cả bốn ô. Ghosted cho thấy cạnh phía sau mặt bán trong suốt. Đã kiểm bằng ảnh GPU ngoài màn hình với hai khối mesh chồng nhau. |
| [Thiết kế nhẫn](addons/tools/src/tests.rs) | Chọn từ 14 kiểu tiết diện, chỉnh đường dẫn và đổi ni nhẫn mà vẫn giữ phần đầu nhẫn và chấu. |
| [Bố trí đá](docs/validation/2026-11-29-gems-current-run.md) | Đặt từng viên đá, xếp đá dọc đường cong hoặc trên bề mặt. |
| [Điêu khắc](docs/validation/2026-12-03-sculpt-panel-latency.md) | Phản chiếu nét cọ theo trục của vật thể và hoàn tác cả nét trong một bước. Khi kéo cọ liên tục, độ trễ hiển thị vẫn vượt mục tiêu 33 ms. |
| [Chuẩn bị sản xuất](addons/tools/src/tests.rs) | [Metal Weights](docs/validation/2026-11-17-metal-weights-source-routing.md) ước tính khối lượng theo vật liệu. Mesh Repair hợp nhất các phần giao nhau và 3D Printer tạo trụ đỡ. |
| [Trao đổi dữ liệu](docs/validation/2026-12-31-lamynus-lamx.md) | Đã lưu và mở lại khối hộp trong `.lamx`, xuất `.3dm` rồi nhập lại thành dự án mới. |

**Kiểm thử trên máy phát triển** · Đạt 32/32 ca [kiểm thử Tools](docs/validation/2026-12-14-tools-manual.md) và 10/10 ca cho bảng Builder. [Kiểm thử tích hợp Builder và TSClay](docs/validation/2026-12-17-pr11-integration.md) bao gồm 18 lệnh Builder, trong đó có cả hai lệnh MillWork, MillArea, Bail Creator và Gallery. Năm lệnh TSClay cần chọn thêm đầu vào. Chưa xác nhận bố cục trên màn hình và vận hành máy Revo.

<a id="development-checkpoints"></a>

[Đối chiếu chuột và phím menu Tools](docs/validation/tools-matrix8-9-input-audit.md) · 31 mục; đã kiểm đăng ký/hủy và một số luồng desktop, còn các mode nâng cao. [Phục hồi Projects sau lỗi RAM lúc khởi động](docs/validation/2026-12-27-project-catalog-memory-recovery.md).

[Báo cáo kiểm thử](docs/validation/) · [Join History khi mở lại tệp](docs/validation/2026-12-16-join-history-restore.md) · [Lịch sử thay đổi của Lamynus](https://github.com/MYuitsu/Lamynus/commits/main/)

<a id="contributors"></a>

## Người xây dựng

**CrimsonJCAD** · [nguyenthaiduy277](https://www.facebook.com/nguyenthaiduy277) · [Jayhuynh](https://linktr.ee/Jayhuynh)

<a id="donate"></a>

## Ủng hộ dự án

Mọi đóng góp đều tự nguyện. Cảm ơn bạn đã hỗ trợ phát triển CAD, 3DM và các công cụ trang sức!

- **PayPal** · `nguyenthaiduy277@gmail.com`
- **MoMo** · Quét mã bên dưới, người nhận **NGUYEN THAI DUY**.

<img src="docs/images/donate/momo-qr.png" width="180" alt="Mã MoMo của NGUYEN THAI DUY">

<a id="license"></a>

---

[LGPL-2.1-or-later](LICENSE) · [Thông báo của bên thứ ba](THIRD_PARTY_NOTICES.md) · [Nguồn tham khảo](docs/public-source-review.md)

Lamynus là dự án độc lập. Tài liệu rà soát nguồn ghi rõ các sản phẩm được dùng để tham khảo chức năng. Dự án không liên kết với các nhà cung cấp đó và không tuyên bố đã phát triển theo quy trình phòng sạch hay được thẩm định pháp lý.
