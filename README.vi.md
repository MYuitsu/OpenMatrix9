<h1 align="center">
  Lamynus
</h1>

<p align="center">
  <strong>Phần mềm CAD 3D nguồn mở cho thiết kế trang sức</strong><br>
  Dựng nhẫn, bố trí đá, ước tính khối lượng kim loại và chuẩn bị mẫu để in 3D.
</p>

<p align="center">
  <a href="https://github.com/MYuitsu/Lamynus/releases"><strong>Tải về</strong></a> ·
  <a href="README.md">English</a> ·
  <a href="#progress">Tiến độ</a> ·
  <a href="#contributors">Người xây dựng</a> ·
  <a href="#donate">Ủng hộ</a>
</p>

<a id="release-notes"></a>
<a id="installation"></a>

## Bắt đầu

**OpenMatrix9 đã đổi tên thành Lamynus.** Các gói đã phát hành vẫn mang tên cũ. Bạn có thể tiếp tục dùng tệp `.om9` hiện có mà không cần đổi tên. Nếu bạn dùng launcher FreeCAD cũ, hãy kiểm tra bản cập nhật trên trang phát hành.

Chọn gói **All-in-One** phù hợp trên [trang phát hành](https://github.com/MYuitsu/Lamynus/releases). Giải nén rồi mở tệp tương ứng.

| Windows x64 | macOS 15+ · Apple Silicon | Ubuntu 24.04 x64 |
| :--- | :--- | :--- |
| `Start-OM9.cmd` | `OpenMatrix9.app` | `OpenMatrix9/om9` |

Trên Ubuntu, hãy chạy ứng dụng trong môi trường đồ họa có GPU tương thích và cài `zenity` để dùng hộp thoại chọn tệp.

<details>
<summary>Biên dịch từ mã nguồn</summary>

Sau khi cài Rust và [các thư viện cần thiết](tools/ci/README.md#windows-standalone-build), chạy lệnh sau tại thư mục gốc của dự án.

```sh
python tools/cargo_logged.py build --release -p om9-app --bin om9 -j 2
```

Tệp thực thi nằm trong `target/release/`, nhật ký trong `build/logs/` và tùy chọn cá nhân trong `.om9/settings/`.

</details>

<a id="progress"></a>

## Tiến độ kỹ thuật

Xem [hướng dẫn chuột và phím tắt Surface](addons/matrix/addon/surface-input.md) để nhập số, xác nhận bằng Enter hoặc chuột phải và kéo tay nắm. [Bảng đối chiếu từng lệnh](docs/validation/surface-matrix8-9-input-audit.md) ghi các trang manual Matrix 8/9 và phần cần thử tay.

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
| [Hiển thị viewport](docs/validation/2026-12-13-grid-ghosted.md) | F7 bật/tắt lưới ở ô hiện hành. Display → Show Grid áp dụng cho cả bốn ô. Ghosted cho thấy cạnh phía sau mặt bán trong suốt. Đã kiểm bằng ảnh GPU ngoài màn hình với hai khối mesh chồng nhau. |
| [Thiết kế nhẫn](addons/tools/src/tests.rs) | Chọn từ 14 kiểu tiết diện, chỉnh đường dẫn và đổi ni nhẫn mà vẫn giữ phần đầu nhẫn và chấu. |
| [Bố trí đá](docs/validation/2026-11-29-gems-current-run.md) | Đặt từng viên đá, xếp đá dọc đường cong hoặc trên bề mặt. |
| [Điêu khắc](docs/validation/2026-12-03-sculpt-panel-latency.md) | Phản chiếu nét cọ theo trục của vật thể và hoàn tác cả nét trong một bước. Khi kéo cọ liên tục, độ trễ hiển thị vẫn vượt mục tiêu 33 ms. |
| [Chuẩn bị sản xuất](addons/tools/src/tests.rs) | [Metal Weights](crates/om9-app/tests/metal_weights.rs) ước tính khối lượng theo vật liệu. Mesh Repair hợp nhất các phần giao nhau và 3D Printer tạo trụ đỡ. |
| [Trao đổi dữ liệu](docs/validation/2026-11-13-large-trim-support.md) | Mẫu mặt NURBS đã cắt vẫn giữ được lỗ khi lưu và mở lại `.om9`, xuất STL và xuất rồi nhập lại 3DM. |

**Kiểm thử trên máy phát triển** · Đạt 32/32 ca [kiểm thử Tools](docs/validation/2026-12-14-tools-manual.md) và 10/10 ca cho [bảng Builder](crates/om9-app/tests/builder_panel.rs). [Kiểm thử tích hợp Builder và TSClay](docs/validation/2026-12-17-pr11-integration.md) bao gồm 18 lệnh Builder, trong đó có cả hai lệnh MillWork, MillArea, Bail Creator và Gallery. Năm lệnh TSClay cần chọn thêm đầu vào. Chưa xác nhận bố cục trên màn hình và vận hành máy Revo.

<a id="development-checkpoints"></a>

[Đối chiếu chuột và phím menu Tools](docs/validation/tools-matrix8-9-input-audit.md) · 31 mục; đã kiểm đăng ký/hủy và một số luồng desktop, còn các mode nâng cao. [Phục hồi Projects sau lỗi RAM lúc khởi động](docs/validation/2026-12-27-project-catalog-memory-recovery.md).

[Báo cáo kiểm thử](docs/validation/) · [Join History khi mở lại tệp](docs/validation/2026-12-16-join-history-restore.md) · [Nhật ký phát triển](docs/openmatrix9-progress.json)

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

Lamynus là dự án độc lập, tham khảo chức năng của Matrix9. Dự án không liên kết với nhà cung cấp và không tuyên bố đã phát triển theo quy trình phòng sạch hay được thẩm định pháp lý.
