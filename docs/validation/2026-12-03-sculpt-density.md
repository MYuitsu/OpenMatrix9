# Sculpt theo cấp và Dyntopo trong LAMYNUS

**Bản Release giao ngày 03/12/2026**, SHA-256 `30CA637F0DDD76B24E17ED1AD80E9D2B75B4F9A5968225C5CEDFC633ED2DC5CD`. Sau khi Dyntopo hoàn tất, LAMYNUS giữ lại cây bounds và danh sách mặt kề từ worker cho nét sau, đồng thời đăng ký bộ nhớ làm việc theo kích thước mới. Cả ba dự án lưu từ hai clip đã được mở lại bằng lệnh `--inspect` của bản Release này. [Clip tám cọ với Mirror X](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Sculpt-Mirror-8-co.mp4) · [Clip Multires, Dyntopo và Coarse base](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Sculpt-do-chi-tiet.mp4)

### Nhẫn 102.400 tam giác trên bản giao

100 nét Brush, Mirror X, Undo giữa các nét. Các cột texture đo từ sự kiện của egui tới khi bộ phát lại quan sát texture mới. Cột Windows dùng các Present thực sự hiển thị theo ETW và cho biết số mẫu ghép được. Tất cả số đo dưới đây là p95, tính bằng ms.

| Chế độ | Nhấn → texture | Kéo → texture | Thả → texture đã ghi | Kéo → Windows | Số mẫu kéo Windows |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mesh cấp gốc | 17,237 | 16,997 | 149,756 | 56,844 | 100/100 |
| Dyntopo | 22,081 | 20,957 | 383,031 | 59,021 | 98/100 |

Trên mesh cấp gốc, p95 từ sự kiện kéo tới lúc vẽ texture vào giao diện là 2,129 ms. Từ dấu vẽ đó đến khi Windows hiển thị, p95 là 55,139 ms. Đây là hai phân vị tính độc lập. Mốc p95 đầu vào tới màn hình dưới 33 ms chưa đạt. So với bản Dyntopo đồng bộ, p95 khi kéo tới texture giảm từ 216,316 xuống 20,957 ms. P95 khi thả Dyntopo vẫn cao hơn đối chứng đồng bộ 332,164 ms. [Texture Multires](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-fixed.csv) · [Texture Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-dyntopo.csv) · [ETW Multires](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-fixed.screen.csv) · [ETW Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-dyntopo.screen.csv)

Trong lượt đo bổ sung, bộ phát lại giữ mỗi revision 220 ms trước khi gửi pha tiếp. Độ trễ ETW vẫn tính từ lúc chèn sự kiện tới khung có hình mới. Trong 135 nét mỗi chế độ, ghép được 121 mẫu kéo trên mesh cấp gốc (p95 137,738 ms) và 104 mẫu kéo trên Dyntopo (p95 278,310 ms). Cách giãn nhịp này dùng để khảo sát các khung bị compositor bỏ. [ETW khi giãn nhịp trên mesh cấp gốc](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-windows-fixed.screen.csv) · [ETW khi giãn nhịp trên Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/shipped-windows-dyntopo.screen.csv)

## Ma trận 48 cấu hình trên cùng nhẫn

**Multires có hai cấp lưu trong tệp.** Dùng một cửa sổ Release với cùng đường khởi động và stack 8 MiB như ứng dụng, mở nhẫn 25.600 → 102.400 tam giác và sculpt ở cấp 1. Cả 100 nét hoàn tất ở 102.400 tam giác. P95 tới texture là 17,310 ms khi nhấn, **16,971 ms khi kéo** và 200,120 ms khi thả. Windows ghép được 95/100 mẫu kéo, p95 128,354 ms. Bộ đếm foreground ghi 0/144 lần lấy mẫu trong lượt này. Hai phép đo mesh cấp gốc và tệp có cấp lưu dùng chung đường cập nhật GPU. Tệp có chuỗi cấp còn kiểm được chi phí ghi tài liệu chứa cấp thô. [Dữ liệu tệp hai cấp](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/saved-level-1.csv) · [Khung đã hiển thị](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/saved-level-1.screen.csv)

Tám cọ × Mirror tắt/X/XYZ × lưới cố định/Dyntopo. Mỗi cấu hình phát 100 nét và kiểm tra một bước Undo sau mỗi lần thả. Tất cả 4.800 nét hoàn tất. Bảng ghi p95 khi kéo tới **texture**, đơn vị ms, làm tròn một chữ số thập phân. Cột lưới cố định dùng mesh cấp gốc 102.400 tam giác. [CSV đầy đủ gồm nhấn, kéo, thả, p50/p95, số mẫu Windows và bộ nhớ](2026-12-03-sculpt-brush-matrix.csv)

| Cọ | Cố định, tắt | Cố định, X | Cố định, XYZ | Dyntopo, tắt | Dyntopo, X | Dyntopo, XYZ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Brush | 17,3 | 17,0 | 17,1 | 18,1 | 21,0 | 17,1 |
| Crease | 17,3 | 17,2 | 17,0 | 32,2 | 26,3 | 22,3 |
| Flatten | 17,4 | 17,1 | 17,2 | 33,1 | 27,3 | 24,1 |
| Inflate | 17,3 | 17,2 | 17,1 | 28,8 | 26,3 | 28,6 |
| Pinch | 17,1 | 16,9 | 17,3 | 33,6 | 33,1 | 28,3 |
| Smooth | 17,1 | 17,0 | 17,0 | 33,4 | 31,4 | 27,7 |
| Twist | 17,0 | 17,1 | 16,8 | 33,7 | 31,3 | 27,9 |
| Drag | 17,2 | 17,3 | 17,1 | 33,5 | 31,5 | 28,9 |

Theo số đo chưa làm tròn, 42/48 cấu hình đạt dưới 33 ms tới texture. ETW ghép được 3.259/4.800 pha kéo với khung thật. P95 của các tập mẫu ghép được nằm trong khoảng 48,808–153,089 ms. CSV ghi số lượng ở từng cấu hình để đọc cùng phân vị. Mức RAM thường trú cực đại của tiến trình LAMYNUS nằm trong khoảng 369–468 MiB trên 46 cấu hình có bộ đếm bộ nhớ. Các lượt gồm khởi động, tạo cảnh, kéo, thả và Undo. Cửa sổ Windows có thể mất foreground trong ma trận tự động.

**Ảnh hưởng của foreground.** Trong lượt thử kích hoạt cửa sổ, chương trình chỉ nhấp khi điểm đích thuộc đúng PID LAMYNUS. Các lần lấy mẫu focus cách nhau 50 ms. Trên 100 sự kiện kéo cho mỗi chế độ, có 28 sự kiện mesh cấp gốc, 18 sự kiện Dyntopo và 0 sự kiện trên tệp Multires có focus ở cả hai mẫu kề. Windows ghi được lần lượt 89, 43 và 74 khung kéo, với p95 110,630 / 57,586 / 150,682 ms. Các phân vị này gồm cả thời gian cửa sổ ở nền. Phiên đo chưa xác nhận được 100 nét liên tục trong foreground. [Bộ đếm focus mesh cấp gốc](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/owned-window-fixed.memory.json) · [Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/owned-window-dyntopo.memory.json) · [Tệp hai cấp](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/owned-window-level-1.memory.json)

## Thao tác và kết quả

Để thử trực tiếp, mở tệp nhẫn có **hai cấp đã lưu**, chọn Art → Sculpt rồi bấm −/+ trên thanh ngang. Cấp thấp có 25.600 tam giác, cấp cao có 102.400. Tệp 6.172.980 byte đã qua `--inspect` trên bản giao. [Tải nhẫn Multires](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Nhan-Multires-25600-102400.lamx)

Mở **Art → Sculpt** hoặc nhập `Sculpt`. Thanh ngang hiển thị mesh, cấp hiện hành, cấp cao nhất và số tam giác thực. Nút **+** mở lại cấp kế hoặc chia mỗi mặt thành bốn khi đang ở cấp cao nhất. **−** hạ cấp để dựng dáng. **Round new level** cho phép bo cấp mới. Mặc định giữ tọa độ đỉnh gốc, biên và hình dạng. Các cấp lưu kèm mesh cao nhất trong tệp LAMYNUS. **Coarse base** cho xem lưới giảm của mesh nhập trước khi Apply hoặc Cancel. Sửa dáng ở cấp thấp vận chuyển độ lệch chi tiết cấp cao theo hệ tiếp tuyến của mặt cha.

**Create Dyntopo copy** tạo một mesh tam giác độc lập. Đặt kích thước cạnh bằng mm. Với cạnh đủ dài, Dyntopo thêm tam giác ngay trong vùng cọ. Với cạnh đủ ngắn, nó thử gộp sau khi kiểm tra liên kết, pháp tuyến, cạnh biên, cạnh sắc và UV. Undo việc tạo bản sao khôi phục nguồn. Khi bật Mirror, vị trí và hướng nét phản chiếu quanh trục cục bộ của đối tượng.

| Kiểm tra | Kết quả đã quan sát |
| --- | --- |
| Chia mặt, UV và normals | Hai mặt kề dùng chung đỉnh cạnh. Tọa độ đỉnh gốc và UV riêng từng góc mặt được giữ khi chia ở chế độ mặc định. |
| Chi tiết ở cấp cao | Sau khi xoay mặt thô 90°, đỉnh nổi 0,125 mm xoay đúng theo mặt. Kiểm tra lại sau mã hóa và đọc cấu trúc cấp. |
| Thành mỏng | Với hai lớp cách nhau 0,05 mm, tất cả đỉnh của mỗi lớp liên kết vào đúng phía sau khi giảm mặt. |
| Dyntopo | Ca một cạnh trong chứng minh chia thêm hai mặt, gộp bớt hai mặt, cạnh hở được bảo vệ. Ca Mirror X đối chiếu cả tọa độ đỉnh và bộ ba đỉnh của từng mặt ở hai kích thước cạnh. |
| Undo gọn cho nét chỉ đổi vị trí | 100 nét thưa trên mesh 960 đỉnh, sau 100 Undo và 100 Redo, toàn bộ tài liệu khớp bản đầu và bản cuối. Dữ liệu delta trong fixture dưới 100.000 byte. Nét đổi topology hoặc metadata dùng transaction đầy đủ. |

[Kiểm thử hình học](../../crates/lamynus-core/src/sculpt_levels/tests.rs) · [Kiểm thử lịch sử](../../crates/lamynus-core/src/transaction/sculpt_undo.rs) · [Kiểm thử qua giao diện](../../crates/lamynus-app/tests/sculpt_workspace.rs)

## Phim Windows

Ngày 03/12, bản Debug ghi 189 khung hình trong cửa sổ native 1600 × 1000 trên cầu bán kính 9 mm. Đường kính vật liệu đo ngang và dọc đều bằng 614 pixel. Tám nét tích lũy dùng Mirror X. Bảng ghi số đỉnh thực di chuyển trên **mỗi phía** và khoảng dịch chuyển lớn nhất của nét đó.

| Cọ | Đỉnh mỗi bên | Dịch chuyển lớn nhất (mm) |
| --- | ---: | ---: |
| Brush | 46 | 0,574 |
| Crease | 40 | 0,477 |
| Flatten | 44 | 0,063 |
| Inflate | 47 | 0,767 |
| Pinch | 39 | 0,287 |
| Smooth | 39 | 0,266 |
| Twist | 42 | 0,478 |
| Drag | 14 | 1,846 |

Sai số cặp phản chiếu dưới 1,3 × 10⁻¹⁴ mm. Mỗi nét thêm đúng một Undo. Tệp sau nét thứ tám đã được mở lại bằng LAMYNUS Release và render ra bốn viewport. Phim chứng minh tám cọ trên mesh cố định. [Phim 36,6 giây](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Sculpt-Mirror-8-co.mp4) · [Ảnh đối chiếu](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/truoc-sau.png) · [Số đo từng nét](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/states.jsonl) · [Lưới sau tám nét](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Mirror-X-8.lamx) · [Ảnh khi mở lại](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/reopened.png)

### Phim thay đổi mật độ

Clip mật độ 36,5 giây ghi hai lượt trong cửa sổ Release. Cầu ban đầu có 9.024 tam giác, **+** đưa lên 36.096, **−** về 9.024, **+** mở lại 36.096. Sau khi hạ về cấp gốc, bản sao Dyntopo có 17.856 tam giác vì mỗi mặt tứ giác được chia quanh tâm để hai phía đối xứng. Với cạnh 0,35 mm, một nét Brush đưa bản sao lên 17.896 tam giác. Ở 1,10 mm, nét sau giảm còn 17.860. Tạm dừng Dyntopo và kéo tiếp giữ nguyên số tam giác. Lượt thứ hai dùng một cầu độc lập 2.208 tam giác, hủy bản xem trước lần đầu, rồi áp dụng cấp thô 2.000 tam giác. [Clip tăng, giảm và tạm dừng mật độ](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/Sculpt-do-chi-tiet.mp4)

Kiểm trả dữ liệu trực tiếp từ bộ đệm GPU xác nhận các đỉnh ngoài vùng ghi, dữ liệu index và normals giữ đúng giá trị. Ca tương tác Dyntopo xác nhận Esc sau khi thả chuột và trước khi worker công bố kết quả tạo 0 Undo. Một nét hoàn tất được kiểm sau Undo, Redo và mở lại archive. [Kiểm thử bộ đệm GPU](../../crates/lamynus-render/tests/sculpt_patch_gpu.rs)

## Đối chứng hiệu năng

Nhẫn bán kính lớn 8 mm, tiết diện 1,5 mm, 320 × 160 ô, 102.400 tam giác. Brush + Mirror X, đường kéo 29 × 8 điểm giao diện, Dyntopo 0,13 mm. Phát 100 nét độc lập cho mỗi chế độ, Undo sau từng nét. Cấu hình máy AMD Ryzen 9 5900X, NVIDIA RTX 3060. Mỗi pha kết thúc khi bộ phát lại quan sát đúng revision của **texture viewport**. P95 tính theo nearest rank. Bản đối chứng Release SHA-256 `6FD69E727A2228BD31AD084391279D9EF8697AD265FA4D5BA177C47CB326CEFA` dùng Dyntopo đồng bộ.

| Chế độ | Số nét | Nhấn p95 (ms) | Kéo p50 / p95 (ms) | Thả p95 (ms) |
| --- | ---: | ---: | ---: | ---: |
| Mesh cấp gốc | 100 | 51,294 | 49,973 / 50,511 | 183,277 |
| Dyntopo | 100 | 147,304 | 183,252 / 216,316 | 332,164 |

Ở một triệu tam giác, ba nét mesh cố định cho thời gian kéo 48,075 / 50,043 / 47,391 ms. Lần thử tạo thêm bản sao Dyntopo chạm hạn mức nodes của cấu hình. [100 nét mesh cố định](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/multires-release.csv) · [100 nét Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/dyntopo-release.csv) · [Ba nét một triệu tam giác](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/million-multires-release.csv) · [Kế hoạch và mã nguồn Blender 5.3 tham chiếu](../../implementation/design/M01/SCULPT-PERFORMANCE.md)

## Bản Release có Dyntopo chạy nền

Bản đo có SHA-256 `1BA2CBAF7C6F1D49CB913A87131802CF641C832A2E9C4E3D3530E7DFC96A8334`. Khi kéo, LAMYNUS cập nhật trước vị trí và normals của vùng cọ trên GPU. Worker Dyntopo xử lý các điểm đầu vào theo thứ tự, chuyển lưới chính xác cho viewport khi đã bắt kịp và ghi toàn bộ nét trong một transaction khi thả. Nếu nhấn Esc trong lúc còn chờ, kết quả bị hủy. Tối ưu tính normals lưu trong mesh và kiểm chỉ số GPU cuối cùng được kiểm riêng trong bản Debug sau bản đo này.

| Chế độ · 100 nét Brush + Mirror X | Nhấn p95 (ms) | Kéo p50 / p95 (ms) | Thả đến lưới đã ghi p95 (ms) | Tam giác sau nét |
| --- | ---: | ---: | ---: | ---: |
| Mesh cấp gốc | 17,350 | 16,632 / 17,039 | 166,654 | 102.400 |
| Dyntopo | 20,410 | 16,650 / 26,985 | 416,381 | 102.832 |

So với bản đối chứng, p95 khi kéo tới **texture viewport** giảm từ 50,511 xuống 17,039 ms trên mesh cấp gốc và từ 216,316 xuống 26,985 ms trên Dyntopo. Riêng p95 khi thả Dyntopo tăng từ 332,164 lên 416,381 ms. Khoảng này bao gồm thời gian worker hoàn tất topology, ghi vào tài liệu và dựng lại cảnh. [Số đo mesh cấp gốc](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/final-fixed.csv) · [Số đo Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/final-dyntopo.csv)

### Khung hình thực sự xuất hiện trên Windows

Công cụ phát lại đặt mẫu chuột trong vòng lặp sự kiện egui của cửa sổ thật. Thời gian bắt đầu là lúc chèn sự kiện. PresentMon 2.6.0 lấy ETW theo PID, bỏ các Present bị Windows đánh dấu dropped và ghép lần Present được hiển thị đầu tiên với khoảng thời gian LAMYNUS vẽ đúng revision của viewport. Phép đo này gồm thời gian compositor, chưa gồm phần cứng chuột và quét vật lý của màn hình. Chỉ tính mẫu ghép được và báo mẫu thiếu riêng. [Công cụ đo Windows](../../tools/benchmark_sculpt_viewport.py)

Với nhịp phát liên tiếp và VSync mặc định, ETW ghép được 77/100 mẫu kéo trên mesh cấp gốc, p95 156,311 ms, và 48/100 trên Dyntopo, p95 61,655 ms. Các số này mô tả tập mẫu quan sát được. Trong phép đo mesh cấp gốc, 1.021/1.496 Present bị bỏ. Trên 475 khung đi tới compositor, p95 từ Present tới hiển thị là 46,76 ms còn p95 tới hoàn tất render là 0,39 ms. [ETW mesh cấp gốc](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/final-fixed.screen.csv) · [ETW Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/final-dyntopo.screen.csv)

### Kiểm tra bổ sung

Lượt chẩn đoán `LAMYNUS_PRESENT_MODE=auto-no-vsync` trên cùng cửa sổ chuyển sang chế độ `Composed: Copy with GPU GDI`. Windows báo hiển thị 105 trong 31.109 Present trên mesh cấp gốc. Bản giao dùng cấu hình trình bày mặc định. Một lượt đối chiếu ba nét chỉ gửi sự kiện kế tiếp sau khi nhận xác nhận khung hình đã hiển thị qua ETW, ghép đủ cả 9 pha. [Dấu vết Present khi tắt VSync](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/paced-fixed.present.csv) · [Đối chiếu có xác nhận màn hình](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/display-feedback-pilot.screen.csv)

Bộ tương tác Dyntopo phát tám cọ ở cả ba cấu hình Mirror tắt/X/XYZ, tổng cộng 24 tổ hợp. Mỗi tổ hợp đổi hình học và số mặt, rồi hoàn tác về đúng mesh ban đầu. Trên mesh cố định đã xoay và đổi tỷ lệ, bộ kiểm đối chiếu từng cặp đỉnh phản chiếu với cả tám cọ ở X và XYZ. Ca có normals nhập sẵn còn kiểm normals trên lớp phía sau giữ nguyên. Bản Debug qua đủ 9 bài Sculpt và 3 bài viewport. Năm bài hình học Multires/Dyntopo, bài 100 lần Undo/Redo và bài đọc lại GPU được chạy riêng. Bộ unit test toàn thư viện app/scene hiện gặp lỗi biên dịch ở các fixture BRep của checkout. Kết quả nêu ở đây chỉ tính các bộ đã thực thi.

Ở 1.000.000 tam giác, ba nét cố định trên bản Release có worker cho thời gian kéo tới texture 16,337 / 12,593 / 13,865 ms, thời gian thả 719 / 1.039 / 1.060 ms. Tạo bản sao Dyntopo trả về `budget exceeded: nodes` trước nét đầu. [Dữ liệu một triệu tam giác](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/million-worker-fixed.csv) · [Kết quả tạo bản sao Dyntopo](../../build/standalone-validation/ui-artifacts/sculpt-density-20261203/million-worker-dyntopo.csv)
