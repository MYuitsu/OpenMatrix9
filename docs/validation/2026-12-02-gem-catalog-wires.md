# Đường lưới các kiểu đá trong Gem Loader

Đối chiếu chỉ đọc 57 mô hình 3DM của thư viện ICGems cài cùng Matrix 9. Có 22 tệp Diamond, 14 Simple, 11 Gem, 9 Cabochon và 1 Pearl. Một số hình có hai tệp biến thể. Danh mục procedural của LAMYNUS có 59 tổ hợp, gồm cả những tổ hợp tương thích với lệnh cũ.

| Nhóm | Tổ hợp LAMYNUS đã kiểm | Quan sát từ mẫu Matrix |
|---|---:|---|
| Diamond | 21 | Oval có 93 mặt, Emerald có 65. Các cạnh giác và vành phụ thuộc hình cắt. |
| Simple | 15 | Round và Oval chỉ có 4 mặt mỗi viên. |
| Gem | 12 | Heart có 141 mặt, Square có 25. |
| Cabochon | 10 | Oval và Round có 2 mặt mỗi viên. Cushion có 12 mặt. Cả 9 mẫu đều có một mặt phẳng. |
| Pearl | 1 | Một mặt cong và một cạnh đường nối. |

LAMYNUS dùng biên giác và đường giữa mặt ở Wireframe. Đường giữa được cắt theo các tam giác nằm trong mặt. Với mặt bàn hoặc đáy có khe lõm, phép chia tam giác giữ đúng miền bên trong. Round Diamond tiếp tục dùng trục giác đã đo riêng. B-rep đa diện dùng các đường tham số của mặt CAD khi dữ liệu hiển thị sẵn sàng.

Với mặt vòm procedural, LAMYNUS nhận diện các vòng tiết diện của thân hiện có, cắt theo hai mặt phẳng dọc và một mặt phẳng ngang, và giữ đường đáy hay đường gãy tại các góc. Chế độ Shaded dùng pháp tuyến chung trên mặt vòm và giữ đáy phẳng. Các nét chỉ dẫn này thuộc phần hiển thị. Khối và các điểm dùng cho chọn, bắt điểm và xuất vẫn thuộc hình học nguồn.

Ca `catalog_face_wires_cover_the_mesh_and_the_editable_body` dựng mesh và B-rep ở một cỡ cho mỗi tổ hợp. Với đá có giác, ca kiểm từng cạnh bàn trong mesh và đếm cạnh CAD vòng ngoài. Với vòm và ngọc trai, ca chạy chung thuật toán trên tam giác từ hai nguồn. Hai ca riêng kiểm phần lõm của Heart, Pearl được chỉnh đỉnh, pháp tuyến và vị trí các góc tam giác khi tô mặt.

[Video Wireframe và Shaded của 59 tổ hợp](../../build/gem-wire-catalog-20261202/LAMYNUS-Wireframe-Shaded-59.mp4) · [Ảnh so sánh](../../build/gem-wire-catalog-20261202/LAMYNUS-gem-wires.png) · [Cabochon tạo qua Gem Loader ở chế độ B-rep](../../build/gem-wire-catalog-20261202/CAD-Cabochon.png) · [Pearl ở chế độ B-rep](../../build/gem-wire-catalog-20261202/CAD-Pearl.png).

Các trang trong video dùng mesh từ danh mục LAMYNUS, cùng camera và kích thước chuẩn hóa cho mỗi cặp Wireframe/Shaded. Các tệp Matrix chỉ dùng để kiểm kê mặt và cạnh. Số giác, hướng tham số và độ cong của từng mẫu nhà sản xuất có thể khác hình thủ tục LAMYNUS. Đối chiếu ảnh cùng camera trên Rhino 5 cho từng kiểu vẫn mở.

Ba bộ tích hợp `gem_assets`, `gem_brep` và `gem_panel` đạt 78 ca. FFmpeg giải mã toàn bộ 864 khung hình trong video 72 giây với 5 chương. Bộ unit test rộng hơn `lamynus-app --lib` còn lỗi biên dịch ở các fixture dùng API cũ của `CanonicalBrep`. Ca kiểm pháp tuyến của Pearl chạy qua Gem Loader trong `gem_panel`. [Giới hạn của bộ unit test](2026-11-17-snaps-p07.md).
