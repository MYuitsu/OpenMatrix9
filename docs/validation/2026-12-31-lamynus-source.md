# Kiểm thử mã nguồn Lamynus trên Windows x64

Bản ghi này thuộc [lần tích hợp đầu tiên](https://github.com/MYuitsu/Lamynus/commit/7d2802815dffe8e42be9ab7dd270d4cd445bea3f). Xem [mã định danh và kết quả hiện tại](2026-12-31-lamynus-identifiers.md) để dùng bản mới.

Ngày 31/12/2026. Chủ dự án duyệt công bố toàn bộ bản phát triển cùng [ba tệp icon Gold](../../Resources/branding/README.md) và xác nhận quyền phân phối. Bản kiểm tra này dùng cấu hình phát triển. Các gói đã gắn thẻ trước đó giữ nguyên.

## Tên và dữ liệu

- Cả 34 gói trong [Cargo workspace](../../Cargo.toml) dùng tiền tố `lamynus-`. Thư mục mã, SDK, thư viện native, add-on, công cụ dòng lệnh và CI dùng tên tương ứng. Lệnh MCP dùng `lamynus_` và biến môi trường dùng `LAMYNUS_`.
- Thư mục thiết lập của bản dựng từ mã là `.lamynus/settings/`. Thiết lập cục bộ và bộ mẫu riêng không thuộc kho công khai.
- Dự án dùng `.lamx` cùng chữ ký `4c 41 4d 58 0d 0a 1a 0a`. Mẫu dùng `.lamstyle`, danh mục dùng `.lamproject` và plugin dùng `.lamplugin`.
- Ở lần tích hợp đầu tiên, các lệnh vẫn dùng mã gốc. Lần cập nhật kế tiếp đã chuyển cả danh mục và mã yêu cầu sang tiền tố LAMYNUS-.
- Đã kiểm tra SHA-256 của 7.901 tệp tham khảo riêng trước và sau khi đổi tên thư mục kế hoạch. Cả 7.901 tệp khớp và đều nằm ngoài cây công khai. Danh mục Rhino 5 giữ thông tin ghi công tác giả và liên kết tới PDF của nhà phát hành.

## Kết quả

| Hạng mục | Kết quả |
| --- | --- |
| Rust | `cargo check --locked --workspace --all-targets -j 2` qua. Các nhóm kiểm thử được chọn có 319 bài đạt và 5 bài bỏ qua theo cấu hình kiểm thử. |
| Phạm vi Rust | 163 bài ứng dụng, 105 bài thư viện, 39 bài lưu trữ và 12 bài gói plugin. |
| Menu và MCP | 14/14 bài đạt. Trong 378 lượt gọi trên hồ sơ cô lập, 367 lượt được chấp nhận và 11 lượt báo đúng điều kiện còn thiếu. Đã kiểm tra lại lệnh xem hướng đường cong với mã gốc. |
| Cửa sổ và Gold | Mở bản vẽ có tên Unicode. Kiểm tra thanh bên rộng 240, 300 và 460 px. Sáu cỡ icon nhúng 16, 32, 48, 64, 128 và 256 px trùng dữ liệu ICO đầu vào. |
| Gói Windows | Đối chiếu 825 tệp. Đã lưu và mở lại BRep, xuất và nhập lại 3DM, từ chối sai đuôi hoặc sai chữ ký, bật Lamynus Jewelry và Ring Sizes. |
| Công cụ | 39/39 bài kiểm tra phát hành, lưu trữ và mã công khai đạt. Ba nhóm kiểm tra trình khởi động có 27, 31 và 24 phép kiểm đạt. Đã kiểm tra 19 skill trong kho và 19 bản cài đặt. |
| Tài sản | `python tools/public_source_audit.py --publication` trên cây chuẩn bị đăng không phát hiện đường dẫn tham khảo riêng hoặc lỗi. 603 liên kết dùng 602 SVG lệnh. |

Gói kiểm tra cục bộ `Lamynus-Gold-Windows-x64-dev.zip` có SHA-256 `ecd6d2434eb7067fb42f0a02c7049c00ea01bf584aac69b16ce51d533d290cee`.

## Giới hạn

Đợt quét rộng `tools/tests` báo 5 lỗi do thiếu hồ sơ Rhino 5 lưu từ 07/10/2026 và `3dm-preserve-native/coverage-runtime.json`. Một lỗi xảy ra lúc chuẩn bị cả lớp kiểm thử. Chưa xác minh lại các kết quả lịch sử đó. Kiểm tra mở cửa sổ và trao đổi 3DM trong đợt này chạy trên Windows. Cần kiểm tra bản đóng gói Linux và macOS trên hệ điều hành tương ứng trước khi phát hành.

Xem [kế hoạch chuyển đổi](../lamynus-migration.vi.md) và [rà soát nguồn gốc tài sản cùng phụ thuộc](2026-12-31-lamynus-lamx.md).
