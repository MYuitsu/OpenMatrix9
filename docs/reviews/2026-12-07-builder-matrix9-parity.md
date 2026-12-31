# Menu Builder: đối chiếu Lamynus với Matrix 9 (2026-12-07)

Nguồn đọc (chỉ đọc, không chép vào repo): Matrix 8 Book 1 ch. 5 "Builders vs. Commands",
Matrix 8 Book 2 ch. 25 "Builders" (tr. 114–131), Matrix 9 Addendum (Clayoo Ring / Signet tr. 22–26,
Rope / Text on Curve tr. 88–91), trích trong `reference/text/` của repo gốc. Mọi mô tả dưới đây là lời của Lamynus.

## Bố cục một builder của Matrix

1. **Input**: ô nhận đối tượng (Ring Rail, curve, Closed curve …). Không có Ring Rail thì builder tự đặt theo Region + Size.
2. **Options**: công tắc bật/tắt, lựa chọn kiểu (Signet Type, Shank Profile …), Styles, Reset.
3. **Editing Dimensions**: danh sách kích thước (Matrix vẽ bằng biểu tượng), chọn một mục thì **một thanh trượt** bên dưới chỉnh mục đó; gõ số cũng được. Cùng giá trị có trên dòng lệnh và tay nắm trong khung nhìn.
4. **Enter** tạo kết quả, **Esc / Reset** bỏ.

Panel BUILDERS của Lamynus nay theo đúng thứ tự này (Input → Options → Editing Dimensions + 1 thanh trượt; Enter / Esc / Reset ở trên cùng). Ô chữ (Text, Font khác) giờ gõ được trong panel.

## Menu

Matrix 9 có đúng 16 lệnh Builder (thứ tự trong `crates/lamynus-app/src/menu_catalog.rs::BUILDER`).
Năm lệnh Lamynus tự thêm (Mesh Pattern, Bail Creator, Milgrain Cutter, Knurl Cutter, Florentine Area) **không có trong Matrix 9** và dựng khối bằng lưới voxel (khối "cục mesh" méo, lỗ rỗ trong ảnh người dùng gửi) → đã bỏ khỏi menu và khỏi code. Award "Union With Signet" không còn gộp bằng lưới voxel: phần đầu giữ là khối chính xác, nối bằng Solid > Boolean Union.

## Từng lệnh (A = sai/không ra, B = thiếu tính năng của Matrix, C = khác chữ/mặc định)

| # | Lệnh | Kết quả Enter (mặc định) | Còn lệch so với Matrix 9 | Mức |
|---|---|---|---|---|
| 1 | Eternity Band Builder | 1 khối B-rep + 37 viên đá (Gem Loader) | Chưa có thư viện Edge Profile; danh sách đá là ô chữ kích thước (chưa có Gem List xoá/đổi thứ tự) | B |
| 2 | Signet Builder | 1 khối B-rep | Chưa có thư viện Top / Edge / Middle Profile (chỉ hình mặc định); Styles chưa có | B |
| 3 | Clayoo Signet Ring | lồng SubD | Thiếu Diameter, Top Width, Corner Width/Depth, Shoulder Width/Thickness, Middle Width/Height/Thickness, Bottom Height | B |
| 4 | Clayoo Ring | lồng SubD | Thiếu Diameter và số đoạn (Segments, Right/Left/Outer/Inner Segments); có thêm "Profile" mà Matrix không có | B/C |
| 5 | Text on Curve | chữ font cài sẵn, mỗi chữ 1 khối B-rep (hoặc chỉ curve) | Gần đủ; chưa có User Library / Styles | C |
| 6 | Raised Band Builder | thân B-rep + chữ B-rep riêng | Thiếu các kích thước ray (Top Width/Depth, góc, Top/Middle/Bottom Thickness), Show Guide, Text Profile | B |
| 7 | Award Ring Builder | đầu award B-rep | Thiếu thư viện Bezel Shape / Flute Shape / Base Profile, Show Guide | B |
| 8 | Rope | các sợi B-rep | Có thêm Region/Ring Size/Pitch mà Matrix không có (Matrix chỉ nhận curve) | C |
| 9 | Jump Ring Builder | 1 khối B-rep | Matrix dùng thư viện Rail Profile + Shape Profile; Lamynus chỉ có tròn/oval và kiểu dây | B |
| 10 | Freeform Knot Builder | khối B-rep (cần curve tự cắt) | Thiếu Center Height at Input Curves, Keep Curve, Cap Height | B |
| 11 | Knot Builder | 1 khối B-rep | Đủ kích thước; thiếu Nurbs Profile, Open/Save | C |
| 12 | Pattern Builder | bản sao lặp | Matrix nhận **hai** ô (hai tam giác) và chọn mẫu 1–40; Lamynus một ô + Mirror Tile | B |
| 13 | Nautilus Builder | xoắn ốc từ curve kín | Đủ Amount / Length / Rotation / Flip; thêm Copies, Shrink, Start Radius | C |
| 14–16 | Mill Work / Mill Area / Mill Work C | báo "Revo toolpath chưa hỗ trợ" | Lệnh của mô-đun Revo (phay), chưa làm | B |

## Đã kiểm

- `cargo test -p lamynus-addon-builders`: 36 test qua.
- `cargo test -p lamynus-addon-matrix --test package`: 5 qua (gói 0.9.12 sinh lại).
- `cargo test -p lamynus-app --test addon_session`: qua, gồm test mới `builder_menu_is_matrix_9s_sixteen_commands`.
- Ảnh chụp panel qua cửa sổ thật: `LAMYNUS_SHOT_DIR=<thư mục> cargo test -p lamynus-app --test addon_session builder_panel_pictures`.

## Việc tiếp theo đề xuất (theo thứ tự)

1. Clayoo Ring / Clayoo Signet: thêm Diameter và đủ kích thước của Matrix 9.
2. Pattern Builder: hai ô Input và các mẫu ghép.
3. Thư viện profile (Edge/Top/Middle cho Signet, Eternity; Rail/Shape cho Jump Ring).
4. Raised Band: kích thước ray.
