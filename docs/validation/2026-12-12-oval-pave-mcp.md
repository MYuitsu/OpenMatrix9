# Nhẫn oval bốn chấu và hai hàng đá vai · Kiểm tra bằng MCP ngày 12/12/2026

**Kết luận.** LAMYNUS dựng được mẫu CAD gồm 56 đối tượng, lưu và mở lại được. Mẫu chưa dùng để sản xuất. Cả 14 viên vai còn giao với thân nhẫn, chưa khoét ổ. Chưa có đường render ảnh trang sức qua 23 mã lệnh Render đã thử.

## Phạm vi

Windows x64, bản Release từ checkout có thay đổi cục bộ trên nền `d5eb3cadc`, add-on `lamynus_matrix` 0.9.5 biên dịch cùng checkout, cấu hình thử riêng. Dùng `lamynus --mcp` qua `tools/lamynus_mcp_client.py`. Gọi lệnh bằng `lamynus_command` hoặc `lamynus_dispatch(origin=menu)`, cấp điểm và chọn theo ID, đọc `lamynus_state`. Dispatch kiểm tra đường gọi, chưa kiểm chuột trên cửa sổ thật. Các kích thước dưới đây là giả định của mẫu thử, ảnh tham chiếu không có tỷ lệ.

## Các lệnh đã dùng

| Lệnh | Đầu vào và kết quả quan sát |
|---|---|
| SubD Ring | `SubDRing`, hệ diameter, cỡ 17.4, Comfort, 144 đoạn. Rộng đỉnh/giữa/đáy 1.82/1.80/1.75 mm, dày 1.42/1.42/1.45 mm. Xuất một mesh thân nhẫn, đường kính trong đo được 17.400 mm. |
| Ring Rail | Hệ VNM, `RingSize=20.42` tạo đường tròn bán kính 10.21 mm trên XZ. Có lỗi khi nhập Diameter, xem bên dưới. |
| Gem on Curve | Chọn rail, gọi `gvGemOnCrv` hai lần, Size 1.55, Spacing 0.10, Count 7. Dải Start/End lần lượt 5.55/21.30 và 78.70/94.45 phần trăm. 7 viên mỗi bên, pháp tuyến hướng ra ngoài. Khoảng hở theo dây cung nhỏ nhất 0.132 mm khi cố định số viên. Sai lệch đối xứng tâm dưới 0.000001 mm. |
| Prong Builder | Chọn riêng mỗi hàng theo thứ tự từ đỉnh xuống, gọi `BuilderProngAdder`, Family Flow, Diameter 0.42, Height 0.27, Drop 0.68, Nudge 0.25, Spacing 0.64. Có 32 chấu vai. Với Spacing tự động, các chấu trong từng cặp giao nhau trong mẫu thử. Đặt 0.64 mm thì hết giao giữa các chấu, 24 chấu chạm hai viên và 8 chấu đầu hàng chạm một viên. |
| Delete | Xóa rail sau khi đặt đá. Hình học đá và chấu vẫn còn. Chưa kiểm sửa hàng bằng rail đã xóa. |
| Gem Loader, Rotate | `BuilderGemLoader`, Cut oval, Length 7.6, Width 5.8, Depth 3.5, BRep No, điểm (0,0,12.6). Xoay 90° quanh tâm đá. Biên XY sau xoay là 5.8 × 7.6 mm. Mesh oval có 94 tam giác khi xuất STL, đường viền còn rõ cạnh. |
| Head Builder | `BuilderHead`, Prongs 4, ProngAngle 45, Drop 2.05, Size 1.78, Height 0.78, HeadAngleX 2, Nudge 0.04, Rails 2, Dome Yes. Chọn Level 2 trước RailOffset −0.20 và RailSize 0.40. Đã tạo bốn chấu chéo và hai vòng đỡ. Undo bỏ phần ổ, Redo phục hồi số đối tượng. |
| Line, SubD Pipe | Dựng hai đoạn từ (±1.72,0,9.58) đến (±2.89,0,11.29), cùng dấu ở mỗi bên. Chọn từng đường, `ClayooCreationPipe`, nhập số 0.37 rồi xóa đường dựng. Cả hai thanh đỡ giao thân và hai vòng đỡ, không giao đá. |
| ZoomExtents, lưu, mở, xuất STL | Mở lại và so sánh toàn bộ danh sách đối tượng MCP với trước khi lưu. 56 đối tượng trùng khớp. STL gồm 14.138 tam giác, 56 thành phần riêng biệt. Kiểm tra đóng lưới của từng thành phần không chứng minh đã hợp nhất kim loại hay đã xử lý giao khối. |
| Render | Thử từng mã trong nhóm Render của `Resources/menu/layout.json` ở tài liệu mới, Matrix bật. 23/23 bị từ chối cả qua dispatch menu và nhập mã vào CMD. `--render-4` xuất được ảnh viewport kỹ thuật. Chưa xác minh vật liệu, ánh sáng hoặc ảnh quang thực. |

## Lỗi cần ưu tiên sửa

### 1. Dữ liệu đá giữa các lệnh không tương thích

| Đá đầu vào | Prong Builder | Gem Cutter | Gem Cutter Library |
|---|---|---|---|
| Eternity Band, 7 viên, Matrix bật | `invalid settings need gem objects` qua menu và CMD | Tạo 7 dao | Tạo 7 dao |
| Gem on Curve, Matrix bật | Thành công từng hàng 7 viên | Từ chối cả 14 viên với `No gems selected` | Bỏ qua 14 viên, tạo 0 dao |
| Mở lại 14 viên Gem on Curve, Matrix tắt | Chưa thử ở cấu hình này | `invalid cutter pavilion clearance` khi khởi động | Tạo đủ 14 dao, tổng 70 đối tượng |

Để tái hiện hàng đầu, chạy `EternityBand` với SizeSystem diameter, RingSize 17.4, Sizes 1.55, CuletToFinger 0.82, GemSpacing 0.10 và DrawBand No. Xác nhận bước bắt đầu rồi xác nhận tạo hình. Có 38 viên và 38 dao. Chỉ chọn 7 viên liền kề, bỏ toàn bộ dao khỏi lựa chọn.

**Điểm kiểm tra đầu tiên** là cách đọc và ghi `lamynus.gem`. Bản ghi từ Eternity có `cut`, `diameter_mm`, `center`, `axis` tại cấp ngoài. Bản ghi từ Gem on Curve có `gem_id`, `spec.shape`, `spec.width_mm` và vị trí qua placement. Xem [ghi và đọc phía add-on](../../addons/geom/src/gems.rs), [đọc đá LAMYNUS](../../crates/lamynus-core/src/gem.rs), [lập hàng đá](../../crates/lamynus-app/src/session/settings_commands.rs) và [Gem Cutter](../../addons/gem_cutter/src/lib.rs). Kiểm cả hai chiều, tránh áp dụng placement hai lần. Với lỗi khoảng hở pavilion, đo riêng tham số mặc định và khoảng hở thực trước khi thay đổi điều kiện kiểm tra.

### 2. Khoét ổ đá chưa thành công

Mở mẫu 56 đối tượng với `load_addons=false`, chọn 14 viên tròn, chạy Gem Cutter Library rồi Enter. Lưu bản 70 đối tượng. Với MeshBooleanDifference, chọn thân, Enter, chọn dao, Enter. Mở lại cùng bản 70 đối tượng trước mỗi phép thử riêng.

| Phép thử | Kết quả |
|---|---|
| Trừ 14 dao trong một lần | `invalid CSG work budget exceeded` |
| 14 phép thử độc lập, mỗi lần một dao | 7 lỗi `CSG requires closed consistently oriented mesh`, 6 lỗi `CSG feature below tolerance`, 1 lỗi `CSG degenerate output triangle` |
| Gem Cutter Library, chọn cả thân và đá, Boolean On | Mặc định báo lỗi hướng/độ kín. Preset Brite báo `CSG output still intersects`. Cả hai đều thất bại với một viên và với 14 viên. |

Không có thay đổi danh sách đối tượng sau các phép thử lỗi. STL tách riêng của thân và 14 dao có thể tích dương, kín và hướng mặt nhất quán khi kiểm bằng trimesh. Cần đo ở cả đầu vào, kết quả trung gian và đầu ra trong [mesh CSG](../../crates/lamynus-core/src/mesh_csg.rs) và [Boolean của cutter](../../crates/lamynus-core/src/cutters/boolean.rs). Không quy kết lưới nguồn hở chỉ dựa vào thông báo. Điều kiện nghiệm thu nên gồm giảm thể tích đúng vị trí, không giao đá ngoài dự kiến, lưới kín, Undo và mở lại.

### 3. Ring Rail nhận tham số nhưng giữ nguyên cỡ trước

Trong cấu hình Matrix bật, hệ VNM, tạo rail với `RingSize=18`. Trên tài liệu mới cùng cấu hình, gọi RingRail rồi `Diameter=20.42mm` hoặc `Diameter=20.42`. CMD trả thành công nhưng bán kính vẫn 9.00 mm. Nhập `RingSize=20.42` cho bán kính 10.21 mm. Cần kiểm tra [định tuyến Ring Rail](../../addons/tools/src/lib.rs) và cách xử lý tùy chọn chưa hỗ trợ. Tối thiểu phải báo rõ khi bỏ qua giá trị.

## Các trường hợp cần phân biệt

- `Pipe` tạo được BRep. Bản build riêng ứng dụng báo `unsupported packaged BRep worker fingerprint` khi lưu. Sau khi build hai worker và biên dịch lại ứng dụng với SHA-256 theo [quy trình Windows](../../tools/ci/build-standalone-windows.ps1), worker báo `NativeExit(3221225781)` khi thiếu DLL. Đặt các DLL OCCT, TBB và jemalloc cùng thư mục với ứng dụng và worker đã khắc phục. Kiểm lại bằng một Line và Pipe hai bán kính 0.39/0.34 mm, lưu và mở lại đúng đối tượng. Mẫu nhẫn vẫn dùng SubD Pipe.
- `BooleanDifference` yêu cầu BRep khi chọn thân mesh. Đường dành cho mesh là `MeshBooleanDifference`. Hai trường hợp có lỗi khác nhau.
- Nhập Width lớn hơn Length bị từ chối. Dùng đúng kích thước dài/rộng và Rotate. Head Builder từ chối Drop quá sâu dưới đáy đá hoặc đổi RailOffset ở Level 1. SubD Pipe nhận số tại prompt bán kính. Các trường hợp này có đầu vào thay thế đã kiểm chứng.
- Khi không nạp Matrix, các tên SubDRing, BuilderHead và BuilderProngAdder trong phép thử không được nhận diện. Trạng thái add-on ảnh hưởng kết quả. Không suy rộng thành mọi cách gọi của lệnh đều thiếu.
- Kiểm tra giao bề mặt dùng tam giác xuất qua MCP. Phép kiểm này chưa chứng nhận dung sai chế tác, độ giữ đá hoặc khả năng đúc. Không đưa ảnh tham chiếu hoặc mô hình cá nhân vào nguồn công khai.
