# Gem Loader · kiểm tra mặt giác

Ngày 13/12/2026, LAMYNUS standalone trên Windows x64. Phạm vi gồm LAMYNUS-L3-04-09-001, 002, 003, 005 và 008. Các tỉ lệ là lựa chọn dựng hình của LAMYNUS. Mỗi hình dáng có thể có nhiều cách cắt.

## Đối chiếu thư viện

Mỗi dòng kích thước trong `GemCut::loader_shapes` và `sizes_for_axis` được kiểm một lần cho từng chế độ đo. Có 1.369 dòng chính và 108 dòng đo chéo. Một cặp kích thước có thể xuất hiện ở nhiều lựa chọn.

| Nhóm | Mẫu | Cấu hình | Lỗi tham chiếu mặt dưới đầu tiên trước sửa | Sau sửa |
|---|---:|---:|---:|---:|
| Diamond | 20 | 582 | 493 | 0 |
| Simple | 12 | 323 | 306 | 0 |
| Gem | 10 | 269 | 0 | 0 |
| Cabochon | 9 | 280 | Không áp dụng | Không áp dụng |
| Pearl | 1 | 23 | Không áp dụng | Không áp dụng |

Đá một hàng từng trả về hai đỉnh trùng tại chóp, làm phép tính pháp tuyến thất bại. Tham chiếu này giờ trả về tam giác. Các dạng mới tra trực tiếp vòng đỉnh của mặt nguồn. Kiểm thử bao phủ mặt đầu tiên của cả 1.174 cấu hình có giác, hướng các mặt và sự trùng khớp giữa cạnh hiển thị và vòng đỉnh nguồn.

## Những thay đổi quan sát được

Số mặt trên đã gồm mặt bàn. Số mặt dưới không gồm đai. Các số dưới đây mô tả bộ dựng hình hiện tại.

| Diamond Cut | Trên và dưới trước sửa | Trên và dưới sau sửa |
|---|---|---|
| Princess | 5 + 4 | 17 + 44 |
| Emerald và Emerald Square | 9 + 8 | 25 + 24 |
| Baguette | 5 + 4 | 13 + 12 |
| Radiant và Radiant Square | 9 + 8 | 33 + 56 |
| Pear | 27 + 26 | 51 + 42 |
| Heart | 33 + 32 | 69 + 56 |

Các kiểu bậc thang có tầng trên và dưới riêng. Sống đáy nằm theo trục dài và thu về điểm khi hai chiều bằng nhau. Princess có hai dải chữ V, Radiant có một dải. Heart chia thêm khu vực sát mũi để tránh mặt gập. Simple Emerald có hai hàng mặt đáy khác góc. Bullet dùng tiết diện nhọn. Round và Oval mặc định giữ mặt bàn tám cạnh và 57 giác ngoài đai. Đá SDK đã xoay loại đường chéo nội bộ của các tam giác đồng phẳng trong bộ đệm hiển thị.

## Lặp lại kiểm thử

```powershell
python tools/cargo_logged.py test --locked -j 2 -p lamynus-core --test gem_loader_facets --test gem_assets --test gem_cluster --test gem_edits --test gem_placement --test gem_pave --test cutters
python tools/cargo_logged.py test --locked -j 2 -p lamynus-addon-geom -p lamynus-addon-gems -p lamynus-addon-gem-on-curve --lib
$env:PATH = (Resolve-Path target/release).Path + ';' + $env:PATH
python tools/cargo_logged.py test --locked -j 2 -p lamynus-kernel --features 3dm-brep --test gem_brep -- --include-ignored --nocapture
```

Tình huống Tapered Baguette dùng tỉ lệ thuôn 0,8 để kiểm biên dạng thuôn thực. Hai vị trí lấy mẫu là (2, 0) và (8, 2,8), nên trung điểm có Y bằng 1,4 mm. Kiểm thử Oval phân biệt mặt bàn tám cạnh mặc định với biến thể tùy chọn 4 và 128 trạm.

Chưa xác minh chất lượng cắt quang học, tiêu chuẩn chế tác hay mọi thao tác chuột. Mở lại tệp đã lưu giữ nguyên hình học cũ. Muốn dùng các mặt mới cần dựng lại viên tương ứng.
