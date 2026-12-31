# Mẫu cầu và Mirror trong Sculpt

Mẫu dùng trong clip ngày 2/12 chứa 4.514 đỉnh và 4.608 mặt. Đo khoảng cách từ tâm đến từng đỉnh của mesh trước nét đầu cho khoảng 8,84–9,16 mm. Mẫu mới cùng mật độ được tạo bằng cách xoay biên dạng nửa đường tròn 48 khoảng quanh trục với 96 phân đoạn. Bán kính từng đỉnh bằng 9 mm trong sai số dưới 10⁻¹² mm. Đường viền vật liệu ở hai lát cắt ngang và dọc gần tâm ảnh GPU chính diện đo được 626 và 627 pixel.

Thanh trên của Sculpt có ba nút **Mirror X**, **Y** và **Z**, mặc định tắt. Chọn một hoặc nhiều trục rồi kéo chuột trên mesh. Mặt phẳng X = 0, Y = 0 và Z = 0 đi qua gốc hệ tọa độ cục bộ của đối tượng. Các vùng tác động chồng lên nhau dùng trung bình có trọng số để mặt phẳng giữa nhận một lần lực. Khi dùng Drag, chuyển động phản chiếu theo trục tương ứng. Khi dùng Twist, hai vùng đối xứng quay ngược chiều. Undo hoặc Esc trong lúc kéo áp dụng cho cả nét.

Bài kiểm tương tác trên cầu đã tịnh tiến, xoay và đổi tỷ lệ thử độc lập tám cọ với X, rồi thử Brush với XY và XYZ. Tọa độ dịch chuyển của từng cặp đỉnh đối xứng khớp trong 0,0000001 mm. Bài kiểm cũng đối chiếu lực một nét ngay trên mặt phẳng X khi bật/tắt Mirror, kiểm Undo, Redo và hủy nét bằng Esc. Miền đã đo là mesh cỡ vài nghìn đỉnh.

Ở lần quay kiểm tra nét chồng, các nét mạnh ban đầu gây sai lệch 0,0225 mm khi hai phía gặp đường chéo hiển thị khác nhau. Phiên bản cuối ghép cặp các đỉnh trùng vị trí phản chiếu và truyền chuyển động của nét gốc cho từng cặp. Với đỉnh thiếu cặp duy nhất, cọ dò vùng mặt ở phía đối xứng. Có bài kiểm riêng cho mesh có một nửa lệch 0,12 mm.

Trong clip cuối, tám nét tích lũy lần lượt tác động tới 78, 67, 79, 67, 48, 57, 58 và 23 đỉnh **mỗi bên**. Cả tám lần đối chiếu tất cả các cặp đều cho sai số tối đa dưới 0,000000000001 mm và mỗi nét thêm một bước Undo. [Clip Windows 36,6 giây](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/Sculpt-Mirror-8-co.mp4) · [Số đo theo nét](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/states.jsonl) · [Ảnh so sánh](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/truoc-sau.png)

Hai bộ `sculpt_workspace` và `viewport_layout` đạt 10/10 trên bản Windows. SHA-256 của `lamynus.exe` là `8DD276DDBAF53099C7A34C301880F1A76582D6DC8734F5F801BDF6A0AE0E8C9C`. Bản này mở lại được tệp sau tám nét và hiển thị bốn viewport. [Tệp kết quả](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/Mirror-X-8.lamx) · [Receipt mở lại](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/reopened/ui-receipt.json)

[Tải cầu ban đầu 9 mm](../../build/standalone-validation/ui-artifacts/sculpt-mirror-20261203/Cau-tron-9mm.lamx) · [Đối chiếu với mẫu của clip cũ](2026-12-02-sculpt-workspace.md)
