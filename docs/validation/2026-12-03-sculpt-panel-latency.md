# Bảng Sculpt và độ trễ khi thả cọ

Bảng phải của **Art → Sculpt** dùng palette và cỡ chữ chung của LAMYNUS. Giá trị số ở cột phải và các nút tác vụ cùng chiều rộng. Vùng cuộn chứa tùy chọn của mesh. Undo và Redo dùng hai cột ở chân bảng, phía trên vùng thông báo có chiều cao cố định.

Thanh trên cùng dành hàng tiêu đề cho tên mesh, cấp lưới, số tam giác và Exit Sculpt. Các điều khiển ZAdd/ZSub, đường kính, lực và Mirror nằm trong dải màu nền công cụ. Ở cửa sổ hẹp, các nhóm xuống hàng theo chiều rộng của cửa sổ.

Khi làm việc trên một mesh, la bàn góc dưới dùng cùng ma trận đặt vật thể với Mirror. Nhìn từ phía trước của cầu ở thế giới, X chỉ sang phải, Z lên trên và +Y đi vào màn hình. Dấu chéo trong vòng tròn biểu diễn chiều đi vào, dấu chấm biểu diễn chiều đi ra. Khi chưa có mesh làm việc, chú thích chuyển sang **World axes**.

## Kiểm tra tương tác

### Bấm trục để đổi góc nhìn

Nhấn **X** để nhìn từ phải (Right, +X), **Y** để nhìn từ trước (Front, −Y) hoặc **Z** để nhìn từ trên (Top, +Z) theo hệ trục thế giới. Camera giữ tâm xoay và tỷ lệ hiển thị tại tâm, chuyển sang phép chiếu song song và dùng lưới YZ, XZ hoặc XY tương ứng. Các nhánh của la bàn vẫn hiển thị hướng Mirror cục bộ của mesh. Kéo chuột phải để xoay tự do.

Kiểm thử gửi sự kiện chuột vào từng chữ trên một ellipsoid xoay 35° quanh Y, có tịnh tiến và tỷ lệ khác nhau theo trục. Ở cả ba mặt chuẩn, các cạnh lưới chiếu đúng ngang và dọc. Hai điểm lệch nhau theo chiều sâu có cùng tọa độ màn hình. Kéo từ nhãn ra mặt mesh giữ nguyên hình học và lịch sử Undo. Kéo trên bề mặt cạnh la bàn tạo một bước Undo. Bài kiểm tra từ camera phối cảnh xác nhận tỷ lệ tại tâm khi chuyển sang Top, thao tác orbit và khôi phục workspace khi thoát Sculpt. [Kiểm thử giao diện Sculpt](../../crates/lamynus-app/tests/sculpt_workspace.rs)

Trong lần kiểm tra mặt chuẩn trên Windows, cả 13 bài Sculpt đều đạt. Bài GPU ngoài màn hình dựng ba mốc màu ở các vị trí bất đối xứng và so từng pixel giữa camera sau khi chọn mặt và camera CAD chuẩn ở cùng tỷ lệ. Ba cặp ảnh đều khớp. Hình đối chiếu dùng chính mesh xoay 35° và ba mặt CAD chuẩn. [Ảnh ba mặt của ellipsoid](../../implementation/evidence/AFTER/sculpt-world-views-20261203/Right-Front-Top.png)

### Thanh công cụ và hướng trục

Mười kiểm thử tương tác đã đạt. Bài kiểm tra thanh trên dùng cửa sổ 1280 × 720 và 800 × 600. Bài kiểm tra la bàn dùng mesh đã quay 90°, có tỷ lệ khác nhau theo trục, camera đã pan xa gốc và nhìn từ ba hướng. Chữ trục được kiểm ngay trong viewport, kể cả dấu chấm ở trục hướng về người xem. Undo và Redo giữ cùng tọa độ khi đổi Multires/Dyntopo và khôi phục đúng số đối tượng. [Kiểm thử giao diện](../../crates/lamynus-app/tests/sculpt_workspace.rs)

Phim ghi cửa sổ LAMYNUS Windows 1600 × 1000. Tám cọ liên tiếp trên cầu 9 mm đều dịch chuyển các đỉnh ở cả hai phía Mirror X và mỗi nét tạo đúng một bước Undo. Đoạn cuối tạo bản sao Dyntopo, Undo, Redo và xoay góc nhìn. [Clip Windows](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/toolbar-compass/Sculpt-bang-cong-cu.mp4) · [Trục trước và sau khi orbit](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/toolbar-compass/compass-comparison.png) · [Số đo từng cọ](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/toolbar-compass/states.jsonl)

## Bản Release trong target, Mirror X trên mesh đã xoay

Cửa sổ thực chạy từ `target/release/lamynus.exe`, SHA-256 `d58d9ba2f98202e656fa61353e325fa4093939ec7519c55045caf4681054247b`. Clip 19,36 giây giữ camera đứng yên ở (0, −43, 0). Mesh ellipsoid đã xoay +35° quanh Y ngay trong ma trận đặt vật thể. Người xem thấy thanh Sculpt, bật X và kéo một nét Brush. 17 đỉnh ở mỗi bên đổi vị trí, độ dịch chuyển lớn nhất 0,502 mm, sai số cặp phản chiếu lớn nhất 1,36 × 10⁻¹⁴ mm. Giao dịch tạo một bước Undo. Bản Release mở lại được tài liệu với cả hai vệt và cùng ma trận xoay. [Clip](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/mirror-x-35deg-release/Sculpt-Mirror-X-mesh-xoay-35.mp4) · [Mesh đã lưu](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/mirror-x-35deg-release/Ellipsoid-Y35-Mirror-X.lamx) · [Log build](../../build/logs/cargo-20261203-133236-671574-48916.log)

Đường nối hai tâm vùng biến dạng trên màn hình nghiêng 35,0° xuống phải. Tâm mỗi vùng là trung bình tọa độ chiếu của các đỉnh đã sửa, lấy độ dịch chuyển làm trọng số. Vị trí hai vòng tròn ở đầu và gốc chỉ báo X được đo trực tiếp trên ảnh, cho góc 36,1°. Chênh lệch khoảng 1,1° ở chỉ báo dài 30 pixel. Năm giây cuối phim thêm đường nối hai tâm và phóng to la bàn để đối chiếu. [Khung đối chiếu](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/mirror-x-35deg-release/Doi-chieu-Mirror-X.png) · [Ảnh giao diện gốc](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/mirror-x-35deg-release/Sculpt-Mirror-X.png) · [Số đo](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/mirror-x-35deg-release/verification.json)

## Worker và cập nhật topology

Blender 5.3.0 giải phóng dữ liệu gốc của các lá PBVH sau nét, chia những lá quá lớn và đánh dấu các nút có thay đổi trước khi cập nhật. Nhật ký BMesh ghi trạng thái trước lần sửa đầu tiên của đỉnh. LAMYNUS giữ giao dịch và Undo của tài liệu Rust. Worker lấy bản sao đầu nét từ snapshot bất biến và chuyển mesh cuối nét về luồng giao diện. Khi chia cạnh, worker chuyển quyền sở hữu các mặt ngoài vùng cọ sang mesh kế tiếp. Bảng mặt kề liên tục theo đỉnh được dùng chung cho cập nhật pháp tuyến và cây giới hạn. [PBVH của Blender](https://github.com/blender/blender/blob/02f0899d78e374b63e7181d9061e1f7ab03419cc/source/blender/blenkernel/intern/pbvh_bmesh.cc#L2365-L2392) · [Nhật ký BMesh](https://github.com/blender/blender/blob/02f0899d78e374b63e7181d9061e1f7ab03419cc/source/blender/bmesh/intern/bmesh_log.cc#L656) · [Worker LAMYNUS](../../crates/lamynus-app/src/session/sculpt/dynamic_worker.rs)

## Đo trên Windows

Phép đo dùng nhẫn 102.400 tam giác, cọ Brush, Mirror X và một lần Undo sau mỗi nét. P95 dùng phương pháp nearest rank. PresentMon thu sự kiện hiển thị theo PID. Bộ đo lưu mốc đồng hồ QPC, revision của từng lần vẽ và thời điểm chèn sự kiện chuột vào egui. Pha kéo có hai mốc hiển thị. Mốc đầu là lần Windows trình bày kết quả biến dạng sớm nhất của pha đó. Mốc sau là lần trình bày revision đã xử lý xong Dyntopo. Pha thả chỉ ghép revision của mesh đã ghi vào tài liệu. [Phương pháp và số đo bản trước](2026-12-03-sculpt-density.md) · [Bộ đo](../../tools/benchmark_sculpt_viewport.py)

Lượt chẩn đoán với worker mới, backend mặc định và khoảng giữ 64 ms giữa các pha đã ghi đủ 100/100 nét. P95 từ kéo đến biến dạng đầu tiên là 31,312 ms, đến revision sau khi cập nhật topology là 81,369 ms và từ thả đến hiển thị mesh đã ghi là 181,292 ms. Windows xác nhận cửa sổ ở tiền cảnh quanh 98/100 sự kiện kéo. Khoảng giữ được dùng để bảo đảm đủ thời gian trình bày mỗi revision. [Biến dạng đầu tiên](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/worker-default-held.first-screen.csv) · [Revision cuối từng pha](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/worker-default-held.screen.csv) · [Trạng thái cửa sổ](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/worker-default-held.memory.json)

Các lượt trên chính bản Release của clip dùng backend mặc định. Mỗi lượt chạy 100 nét Dyntopo. Bảng ghi số sự kiện thực sự ghép được với một khung hình Windows và p95 trên các mẫu đó.

| Nhịp phát | Kéo tới hiển thị đầu tiên | Thả tới hiển thị mesh đã ghi |
| --- | ---: | ---: |
| Liên tiếp | 50,865 ms (68/100) | 278,936 ms (88/100) |
| Giữ 64 ms giữa các pha | 143,669 ms (63/100) | 295,836 ms (64/100) |
| Liên tiếp, yêu cầu kích hoạt cửa sổ bằng chuột | 56,493 ms (45/100) | 294,455 ms (81/100) |

Mốc dưới 33 ms khi kéo liên tiếp vẫn mở. Trong lượt đầu, p95 từ kéo tới texture là 17,946 ms và từ thả đến texture của mesh đã ghi là 216,434 ms. Các lần chuyển giữa chế độ trình bày và trạng thái cửa sổ làm thay đổi số mẫu quan sát được. [Liên tiếp](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/target-release-dyntopo-burst.first-screen.csv) · [Có khoảng giữ](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/target-release-dyntopo-held.first-screen.csv) · [Kích hoạt cửa sổ](../../build/standalone-validation/ui-artifacts/sculpt-panel-latency-20261203/target-release-dyntopo-active.first-screen.csv)
