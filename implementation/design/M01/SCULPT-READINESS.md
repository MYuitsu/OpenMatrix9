# Sculpt readiness — nhiều mesh và tiến tới sculpt kiểu ZBrush

[Kế hoạch tối ưu Sculpt ngày 03/12/2026](SCULPT-PERFORMANCE.md) ghi số đo CPU Release của Lamynus và đối chiếu đường chạy của tám cọ với mã Blender 5.3.0.

Mục tiêu: viewport chịu được **nhiều mesh** ngay bây giờ, và có đường rõ ràng để sau này sculpt mật độ cao
(5–20 triệu tam giác) mà không phải viết lại kiến trúc.

## 1. Đã đo (release, RTX 3060, 960×540)

| Cảnh | Tam giác trong arena | Hiển thị | ms/khung |
| --- | --- | --- | --- |
| 2000 cube (12 tri/object) | 24 000 | 1 673 | **1,04** |
| 200 sphere (5008 tri/object) | **1 001 600** | 71 (cull 129) | **0,31** |
| 400 sphere (5008 tri/object) | **2 003 200** | 86 (cull 314) | **0,32** |

Ghi chú trung thực: hai dòng sphere bị **frustum culling** cắt phần lớn object, nên số tam giác *được vẽ*
nhỏ hơn số tam giác *trong arena*. Muốn đo thông lượng thô cần tắt culling — việc đó chưa làm.

## 2. Sculpt khác gì "nhiều object"

| Khía cạnh | Nhiều object (hiện tại) | Sculpt |
| --- | --- | --- |
| Đơn vị nặng | 2000 object × ít tam giác | **1 object × 5–20 triệu tam giác** |
| Cập nhật mỗi frame | đổi transform | **đổi hàng nghìn đỉnh** trong một object |
| Upload | một lần khi thêm mesh | **từng phần** (dirty range) mỗi nét cọ |
| Chọn điểm | ray vs mesh (tương lai) | **BVH** + bán kính cọ, chạy song song |
| Hình học | tĩnh | **subdivision động** (thêm đỉnh khi cần) |
| Undo | transaction | **delta theo tile đỉnh** |

Kiến trúc hiện tại đã đủ cho phần lớn khía cạnh này: arena chung, `update_vertices(object, first, &positions)`
chỉ ghi đúng dải đỉnh bị sửa, và một draw call/object.

## 3. Khoảng trống và thứ tự lấp

| # | Việc | Vì sao cần | Chi phí |
| --- | --- | --- | --- |
| 1 | **BVH theo object** cho ray/brush | brush cần "đỉnh trong bán kính" trong vài ms trên 5M đỉnh | 1 phiên |
| 2 | **Staging belt + write_buffer theo nét** | mỗi nét cọ 50–500 KB; hiện ghi trực tiếp từng dải là đủ nhưng nên gom lô | 0,5 phiên |
| 3 | **Undo delta theo dải đỉnh** | 5M đỉnh không thể snapshot mỗi nét | 1 phiên |
| 4 | **Normals cache + cập nhật cục bộ** | shading cần normal đúng sau khi kéo đỉnh | 0,5 phiên |
| 5 | **Subdivision động** | ZBrush tăng mật độ tại nét cọ | 2–3 phiên |
| 6 | **LOD / proxy** | nhiều object sculpt cùng lúc | 1 phiên |
| 7 | **Multi-draw indirect** | chỉ cần khi > ~5000 lệnh | 1 phiên |
| 8 | **Displacement bằng texture (tuỳ chọn)** | preview mượt khi mật độ rất cao | 1–2 phiên |

## 4. Ngân sách đề ra

| Hạng mục | Mục tiêu |
| --- | --- |
| Một object sculpt | 5–10 triệu tam giác |
| Tổng cảnh | 20–30 triệu tam giác |
| Bộ nhớ | position f16 6 B/đỉnh + index u32 4 B → 10M đỉnh ≈ 100 MB |
| Nét cọ | < 8 ms/khung, upload < 1 MB/nét |
| BVH query bán kính | < 2 ms cho 5M đỉnh (song song) |

## 5. Điều **không** làm

- Không dùng CPU tessellation mỗi khung: sculpt sẽ giật; mọi thứ tĩnh phải ở arena GPU.
- Không cấp phát buffer mỗi nét: chỉ `write_buffer` vào arena.
- Không chuyển toàn bộ mesh mỗi nét: chỉ dải đỉnh bị sửa.
- Không dựa vào egui để vẽ hình học: egui chỉ overlay (chữ, con trỏ cọ).

## 6. Kế hoạch sản phẩm ngày 2026-12-02 · Sculpt trong Lamynus

**Cập nhật 2026-12-03.** Mirror X/Y/Z chạy trong vòng đời nét của cả tám cọ. Các bản đối xứng dùng cùng giao dịch và cùng hình học trước mỗi lần đặt cọ. Ca kiểm đã bao gồm mặt phẳng giữa và phối hợp ba trục. [Kiểm chứng](../../../docs/validation/2026-12-03-sculpt-mirror.md)

**Ca sử dụng đầu tiên.** Người thiết kế chọn thân nhẫn, mở `Sculpt`, đắp một đường gân nổi trên vai nhẫn, giữ Shift để vuốt mép rồi kiểm tra mặt trong. Có thể hoàn tác riêng nét vuốt, lưu `.lamynus` và tiếp tục sửa chiếc nhẫn khi mở lại. Với đầu vào BRep/NURBS, Lamynus đề nghị tạo một đối tượng mesh điêu khắc, hiển thị đơn vị, dung sai chia lưới và số tam giác dự kiến. Bản CAD gốc vẫn dùng được cho các phép dựng chính xác. Kết quả Sculpt là mesh.

### Phạm vi và cơ sở hiện có

- Palette Lamynus đã có lệnh `Sculpt` và tám cọ Brush, Crease, Flatten, Inflate, Pinch, Smooth, Twist, Drag trong `crates/lamynus-app/src/ui/chrome.rs`. Giữ các tên này trên icon và CMD. Đối chiếu hành vi liên quan với `LAMYNUS-L3-09-14-003` (ClayEmboss Brush Sculpt) và `LAMYNUS-L3-09-14-005` (Brush Settings and Preview). Sculpt tự do trên mesh là phạm vi mở rộng. Việc nghiệm thu riêng cho ClayEmboss còn phụ thuộc đầu vào và hành vi Emboss gốc.
- Lấy thao tác Draw, Smooth, Grab và Mask của Blender làm tham chiếu khi thiết kế cọ Rust. Brush tương ứng Draw, Drag tương ứng Grab. Thêm Clay Strips để đắp gờ bằng nhiều lượt và Mask để bảo vệ vùng đã tạo hình. [Blender Manual – Sculpt Brushes](https://docs.blender.org/manual/en/latest/sculpt_paint/sculpting/brushes/index.html)
- Bố cục đề xuất chỉ kích hoạt trong phiên Sculpt. Viewport đang chọn chiếm phần lớn cửa sổ. Thanh trên đặt kích thước, lực, độ mềm biên và đắp/khắc cạnh nhau. Dải trái cho chọn cọ bằng icon Lamynus và tên. Khay phải thu gọn được, chứa đối tượng đích, mặt nạ, đối xứng và thông tin mesh. Giữ vùng CMD Matrix9 sẵn dùng. Khi thoát, trả lại bố cục viewport trước đó. [ZBrush – Interface Overview](https://help.maxon.net/zbr/en-us/Content/html/reference-guide/interface-overview/interface-overview.html)
- Vòng cọ bám mặt được chọn. Kéo trên mặt để vẽ, giữ Shift để vuốt, Alt để đảo chiều cho cọ có hai chiều, Ctrl để tô mặt nạ khi đã hỗ trợ. Hiện các thao tác này ngay trên UI cho người dùng bút. Phím tắt chỉ có hiệu lực khi viewport nhận input. Giữ thao tác camera Lamynus và kiểm xung đột điều hướng trước khi gán phím. Đề xuất bán kính theo mm cho chi tiết trang sức và tùy chọn theo màn hình cho nét tự do. [ZBrush – Shortcuts by Category](https://help.maxon.net/zbr/en-us/Content/html/user-guide/keyboard-shortcuts/shortcuts-by-category/shortcuts-by-category.html)

### Thứ tự triển khai và điều kiện nghiệm thu

| Mốc | Phần bàn giao | Phép thử quyết định |
| --- | --- | --- |
| 1. Một nét Brush chạy xuyên suốt | Dùng một mesh nhẫn có sẵn. Icon và CMD mở chung phiên. Bắt mặt dưới con trỏ, tìm đỉnh thuộc vùng mặt liên thông trong bán kính, giảm lực từ tâm ra biên, cập nhật preview. Thả bút ghi một bước Undo. Esc trong lúc kéo hủy nét. | Trên nhẫn mỏng đã xoay và tịnh tiến, nét đi đúng vị trí, mặt trong giữ tọa độ ban đầu. Đối chiếu đỉnh trước/sau, Undo, Redo và lưu mở lại. |
| 2. Bản đầu dùng được để tạo hình | Hoàn thiện bố cục Sculpt, Brush, Smooth, Drag, lực bút và điều khiển tương đương bằng chuột. Có nút tăng/hạ cấp Sculpt và số tam giác của lưới đang làm việc. Thêm tạo bản mesh từ BRep với placement đúng, xem trước mật độ và chọn lớp đích theo hợp đồng Layers. | Hoàn thành ca vai nhẫn từ đầu đến cuối bằng chuột và bút thật. So biên dạng nguồn CAD trước/sau, kiểm lớp khóa, Undo từng nét, Esc, đổi camera, nhập CMD và khôi phục bố cục. |
| 3. Bộ cọ và kiểm soát vùng | Bổ sung Crease, Flatten, Inflate, Pinch, Twist để đủ tám cọ Matrix. Thêm Clay Strips, Mask và đối xứng theo mặt phẳng gắn với đối tượng. Chỉ bật từng công cụ sau khi kiểm hình học tương ứng. | Inflate làm phồng theo pháp tuyến, Pinch thu mép, Crease tạo rãnh; vùng mask 100% đứng yên. Khắc hai vai nhẫn đối xứng, nét trên mặt phẳng giữa nhận lực đúng một lần. Lưu mở lại kiểm cả mesh và mask. |
| 4. Mật độ cao và chi tiết nhỏ | Tăng/hạ cấp trực tiếp trong Sculpt và hiện số tam giác thực. Cho phép trở lại cấp cao để tiếp tục khắc sau khi kéo dáng ở cấp thấp. Đưa điều khiển này vào bản tạo hình ở mốc 2, rồi mở rộng mật độ hỗ trợ theo kết quả đo. | Khắc vân, hạ cấp, sửa dáng, tăng lại và đo hình học, độ trễ, RAM. Kiểm riêng mesh nhập dày, Undo và lưu mở. [Thiết kế và ca nghiệm thu](SCULPT-PERFORMANCE.md) |

### Điểm nối kỹ thuật cho mốc 1

1. Document và transaction M01 sở hữu mesh, ID và phiên bản. Phiên cọ Rust giữ vị trí ban đầu của từng đỉnh chạm lần đầu và vị trí cuối. Nội suy mẫu theo quãng đường kéo để mật độ nét ổn định khi tốc độ gửi sự kiện bút thay đổi. Esc bỏ phần đang kéo; thao tác kết thúc phiên giữ các nét đã hoàn tất.
2. Dùng chỉ mục không gian của scene để lọc đối tượng. Đánh giá BVH tam giác trong `crates/lamynus-core/src/mesh_csg/spatial.rs` cho truy vấn bên trong mesh, rồi bổ sung lấy vùng quanh điểm chạm và cập nhật bounds sau biến dạng. Kiểm kết quả với phép duyệt toàn bộ trên mesh nhỏ, kể cả hai mặt nhẫn ở gần nhau.
3. `SceneBatch::update_vertices` trong `crates/lamynus-render/src/scene.rs` đã ghi được dải đỉnh lên GPU và hiện xóa smooth normals trong dải vừa ghi. Khi dựng nét mẫu, cập nhật cả pháp tuyến các mặt kề, bounds và dữ liệu picking để nét kế tiếp bám đúng bề mặt mới. Tái dùng mesh hình học trong document cho lưu mở, tách khỏi buffer hiển thị.
4. Chạy lại phép đo trên bản build dùng để nghiệm thu. Bảng ở mục 1 là số đo cảnh nhiều đối tượng có culling. Mục tiêu thử cho bản đầu là p95 từ input tới hiển thị dưới 33 ms trên một mesh 100 nghìn tam giác, với cấu hình, độ phân giải và cỡ cọ ghi trong biên bản. Ngân sách ở mục 4 của tài liệu là mục tiêu dài hạn. Chọn ngưỡng mật độ hỗ trợ chính thức theo kết quả đo.

**Cập nhật ngày 2026-12-02.** Tám cọ đã sửa được đỉnh mesh qua viewport. Clip Windows kiểm trên 4.514 đỉnh, còn bài kiểm hai lớp sát nhau đối chiếu mặt sau, Undo, Redo và lưu mở. Cầu CAD có thao tác tạo bản mesh riêng. Bước kế tiếp là đo độ trễ nét cọ và bộ nhớ trên nhẫn đã xoay ở mật độ sản xuất. Phiên bản hiện tại dò tam giác và tạo lại buffer hiển thị cho preview. Các mục tiêu 5–20 triệu tam giác ở trên vẫn cần đo riêng. [Kết quả](../../../docs/validation/2026-12-02-sculpt-workspace.md)
