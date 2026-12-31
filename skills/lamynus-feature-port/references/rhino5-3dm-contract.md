# LAMYNUS-FILE-012 — quy tắc 3DM đã được duyệt

## Open và Import Rhino 5–9 · duyệt ngày 2026-12-24

Quy tắc này áp dụng cho Lamynus hiện tại và thay thế cách bung block bắt buộc trong phần lịch sử bên dưới.

- Open và Import hỗ trợ tệp Rhino 5–9. Ưu tiên giữ tối đa mô hình và hình học CAD có thể chỉnh sửa. Khi chỉ giữ được lưới thay thế hoặc phải thay đổi tham số, báo rõ phần chuyển đổi và dữ liệu bị mất.
- Nếu block nhúng thiếu chi tiết, giữ phần đọc được trong một định nghĩa dùng chung. Giữ liên kết và phép biến đổi riêng của từng bản sao, kể cả sau khi lưu và mở lại. Báo rõ thành viên thiếu. Kiểm tra cấu trúc, chu trình và phép biến đổi trước khi thay đổi tài liệu.
- Kiểm tra riêng Open và Import. Ghi số đối tượng nguồn, phần giữ được, phần thay bằng lưới và phần chưa dựng được. Phân biệt tệp do SDK tạo với tệp lưu trực tiếp từ Rhino. Quy tắc này không mở rộng phiên bản xuất.

## Phục hồi dữ liệu Rhino 6–9 · duyệt ngày 2026-12-27

- Khi Open hoặc Import gặp định nghĩa block nhúng có hình học nhưng thiếu đơn vị, hỏi theo ID và tên từng block. Cho phép áp dụng cùng một lựa chọn cho tất cả block còn thiếu. Không suy đoán từ đơn vị mô hình hay trang, không ghi đè đơn vị đã khai báo. Giữ lựa chọn trước đó khi hỏi tiếp. Hủy phải giữ nguyên tài liệu và lịch sử.
- Giữ định nghĩa block nhúng hợp lệ kể cả khi chưa có bản sao nào trong mô hình. Không tự tạo bản sao tại gốc tọa độ. Giữ các bản sao dùng chung định nghĩa khi có thành viên chỉ đọc được một phần.
- Giữ tọa độ, màu, pháp tuyến và dãy giá trị vô hướng tương ứng của đám mây điểm. Giá trị vô hướng không đổi theo đơn vị chiều dài. Khi số phần tử không khớp, giữ kênh gốc trong nguồn và báo giới hạn. Đưa TextDot vào chú thích chữ có thể chỉnh sửa tại đúng tâm, giữ kiểu màn hình và nội dung phụ trong nguồn.
- Mặt phẳng cắt đang bật và đã gán góc nhìn tác động lên phần hiển thị của cùng lần nhập. Tôn trọng danh sách chọn, loại trừ, độ sâu và phép biến đổi. Khi chưa ánh xạ được ID camera Rhino, dùng chung các góc nhìn mô hình Lamynus. Không cắt hình học lưu trong tài liệu. Đây là cách hiển thị của Lamynus, chưa xác nhận tương đương bố cục Rhino.
- Với SubD, giữ lồng và cạnh sắc có thể chỉnh sửa. Đối chiếu các đỉnh hiển thị sau cùng số bước chia nhỏ với openNURBS tính lại từ lồng, tách kết quả khỏi xác nhận bề mặt giới hạn. Khi kiểm PolyCurve có khoảng tham số không đều, so cả miền, nút và tọa độ theo tham số nguồn.
- Khi thay đổi tốc độ đọc và chuyển đổi, kiểm riêng hai lệnh, lần lưu và mở lại, Undo/Redo Import, mã băm hình học, đường hiển thị và kênh lưới. Chỉ tăng song song khi ngân sách RAM cho phép. Đối chiếu 93 tệp Rhino 6–9 và sáu tệp Rhino 5 riêng. Không dùng số lượt chạy thay số tệp.

## Khôi phục hình học khi Open và Import · duyệt ngày 2026-12-25

- Khi thiếu tham chiếu lịch sử, giữ hình học đọc được, bỏ qua liên kết không giải quyết được và cảnh báo. Vẫn kiểm tra các tham chiếu cần thiết để dựng đối tượng và block.
- Chỉ hiệu chỉnh hàng cuối ma trận block khi sai lệch nằm trong giới hạn làm tròn trên toàn miền của định nghĩa. Báo rõ khi hiệu chỉnh. Từ chối phép chiếu phối cảnh thật và ma trận suy biến.
- Ưu tiên BRep có thể chỉnh sửa. Nếu chưa chuyển được BRep hợp lệ, giữ dữ liệu gốc và phần hiển thị có sẵn. Với BRep lỗi, chỉ dùng lưới lưu trong tệp khi mọi mặt đều có lưới hợp lệ. Báo số đối tượng thay thế và giới hạn chỉnh sửa.
- Điều chỉnh giới hạn nhập theo ngân sách RAM, tôn trọng giới hạn người dùng đã đặt và kiểm tra bộ nhớ trước khi cấp phát. Khi tối ưu tốc độ, đối chiếu số đối tượng, BRep chỉnh sửa được, bản sao block và số đỉnh, mặt lưới. Không giảm chi tiết để cải thiện số đo.

## Phục hồi cạnh nối và biên phẳng ngày 2026-12-25

- Khi hai đầu cạnh nối không khớp, thử dựng lại trên bản sao với đỉnh dùng chung. Dùng dung sai đỉnh Rhino đã ghi, tối đa bằng dung sai tài liệu.
- Khi OCCT không đồng bộ được tham số biên phẳng, thử đổi thang tham số đồng thời trên spline cạnh và đường cắt dẫn xuất. Giữ nguyên điểm điều khiển, trọng số và bội nút.
- Giữ nguyên dữ liệu nguồn. Chỉ dùng BRep phục hồi khi qua các kiểm tra hình học và khả năng chỉnh sửa. Nếu không đạt, tiếp tục giữ biểu diễn dự phòng và báo rõ giới hạn.

## Lịch sử triển khai ngày 2026-10-06

`LAMYNUS-FILE-012` là ID nội bộ legacy, không thuộc catalog607 và không có trang FILE-012 trong v2. Đọc RCORE-10 v2 và exact Import/Export IDs LAMYNUS-FILE-004/001; không yêu cầu router tìm một trang FILE-012 không tồn tại.


Người dùng đồng ý ghi quy tắc này vào skill ngày 2026-10-06, sau khi đã triển khai và kiểm chứng. Đây là quyết định nghiệp vụ Lamynus. Trước đây importer từ chối block; hành vi hiện tại bung block nhúng thành hình học CAD/mesh tương ứng.

- Import block nhúng bằng cách giải định nghĩa và bung đệ quy các instance, kể cả block lồng nhau. Ghép transform theo thứ tự cha * con; áp dụng đúng vị trí, xoay, scale không đều và phản chiếu. Giữ hình học CAD, không tự chuyển CAD thành mesh để né lỗi chuyển đổi.
- Hình học thuộc định nghĩa chỉ được nhập thông qua các instance đang sử dụng nó. Không nhập thêm bản gốc của định nghĩa vào cấp trên cùng và không làm mất các bản đặt khác nhau của cùng một block.
- Giữ màu kế thừa từ block cha khi đối tượng dùng màu từ parent; kết hợp trạng thái hiển thị/khóa của cha và con. Xuất hình học đã bung; chưa giữ cấu trúc định nghĩa/tham chiếu block của Rhino. Phải nêu rõ giới hạn này khi người dùng cần chỉnh sửa block tiếp trong Rhino.
- Định nghĩa hoặc thành viên bị thiếu, block ngoài không có hình học nhúng, vòng lặp định nghĩa và transform không hợp lệ phải báo lỗi trước khi sửa document. Không bỏ qua block lỗi rồi báo import thành công.
- Nghiệm thu phải có import → export Rhino 5 → import lại trong Lamynus standalone, kiểm tra số đối tượng, metadata, topology hợp lệ, bounds hình học và độ lệch diện tích/thể tích. Kiểm tra thêm lưu, đóng và mở lại .lamx giữ đủ hình học CAD hợp lệ. Dùng các file 3DM người dùng cung cấp làm fixture bất biến; lưu output ở thư mục test/build riêng.
- Với NURBS phức tạp, dùng tích phân thích nghi cho diện tích/thể tích và bounds hình học thay vì chỉ dựa vào `Shape.Volume` hoặc bounds từ tessellation. Không nới ngưỡng nghiệm thu chỉ để làm test qua. Bằng chứng archive version 5/50 không thay thế việc kiểm tra trong ứng dụng Rhino 5.

Trong checkout Lamynus, đọc `docs/features/3dm-support-matrix.md` để xác định loại dữ liệu đã hỗ trợ và giới hạn còn lại; đọc `docs/validation/2026-10-06-3dm-blocks.md` để đối chiếu bằng chứng. Không suy từ hai fixture đạt test rằng mọi chức năng openNURBS đã được hỗ trợ. Các tài liệu này là đường dẫn tương đối với checkout, không phải thư mục skill đã cài.

## Phase 1 — Copy/Paste và worker

Người dùng đồng ý lưu bổ sung này ngày 2026-10-09, sau kiểm chứng trong Rhino 5 và FreeCAD. Phase 1 trước đây ưu tiên Import/Export Selected qua file 3DM; nay có thêm clipboard hai chiều để chuyển hình học rồi vẽ tiếp, không cần lịch sử Rhino hay render. Đây là lựa chọn Lamynus trong phạm vi hình học Phase 1 đã nghiệm thu.

- Copy/Paste Rhino 5 ↔ Lamynus dùng hình học đang chọn. Copy lấy trạng thái hiện tại, kể cả đối tượng đã chỉnh sửa hoặc mới vẽ; không dùng lại hình học nguồn cũ thay cho kết quả hiện tại. Ctrl+C/V trong viewport/model tree gọi lệnh hình học; ô nhập chữ giữ shortcut văn bản thông thường.
- Paste tạo các đối tượng độc lập, có thể chỉnh sửa, trong một transaction Undo. Một lần Undo gỡ toàn bộ lần Paste; Redo khôi phục lần đó. Không yêu cầu tái tạo lịch sử Rhino hoặc render để vẽ tiếp.
- Worker mặc định là `max(1, floor(0.60 * N))`, với `N` là số luồng CPU logic khả dụng cho tiến trình. Giảm theo số task độc lập và RAM khả dụng; không áp trần cố định 4 worker. Ví dụ 24 luồng khả dụng cho mục tiêu 14 worker trước các giới hạn task/RAM. Đây là ngân sách số worker, không bảo đảm dành đúng 40% CPU/RAM cho phần mềm khác.
- CAD có display mesh vẫn được phân loại là CAD; không biến CAD thành mesh để copy hoặc để né xử lý hình học. Mesh thực và point cloud là các loại dữ liệu riêng. Xét khả dụng/phân loại bằng metadata, không đọc toàn bộ point arrays hoặc tessellation chỉ để bật lệnh. Khi thực sự Copy mesh/cloud, vẫn phải tuần tự hóa dữ liệu hình học cần thiết.

Khi bảo trì hoặc kiểm tra, đọc `docs/validation/2026-10-09-modeling-phase-1-clipboard.md` và bộ bằng chứng tại `docs/validation/modeling-phase-1-clipboard/` trong checkout. Bằng chứng này chỉ nghiệm thu phần mở rộng Phase 1; không đóng Phase 2–5 hay chứng minh full openNURBS.

## Scope v2

Các kết quả Phase1/FreeCAD và flatten-only limits kể trên là historical baseline. V2 RCORE-10/LAMYNUS-FILE-012 quyết định read/edit/retain/export và block instance representation mới; không giới hạn target bằng old importer chỉ để tái dùng code. Replay current-state 3DM, cold .lamx, clipboard và metadata semantics trên executable mới.

## Int sau khi nhập 3DM

Quy tắc Lamynus được người dùng duyệt ghi vào skill ngày 2026-11-21, áp dụng cho các cặp Line thiếu thứ tự tạo khi bật giao biểu kiến. Khi các điểm giao trùng vị trí chiếu, Int ưu tiên ứng viên có Line nguồn gần con trỏ hơn trên màn hình. Giao biểu kiến dùng khoảng cách tới Line nguồn đã chọn. Giao thật dùng khoảng cách tới Line gần hơn trong cặp. Khi khoảng cách bằng nhau, ưu tiên giao thật. Project chiếu điểm đã chọn lên CPlane sau bước chọn nguồn.

Khi kiểm hồi quy, nhập cả hai mẫu Rhino 5 ba Line có thứ tự lưu ngang–dọc và dọc–ngang. Trong Looking Down, giữ cả ba Line hiển thị và tắt Project. Cả hai mẫu phải lưu World `(0,0,2)` mm khi click đúng tâm, `(0,0,8)` khi lệch 4 pixel về Line dọc, và `(0,0,2)` khi lệch 4 pixel về Line ngang. Bật Project rồi click đúng tâm phải lưu `(0,0,0)`. Kiểm tra nguồn của Int, điểm Line đã lưu và một lần Undo. Xem bằng chứng và đường dẫn hai tệp trong checkout Lamynus tại `docs/validation/2026-11-17-snaps-p07.md#lamynus-int-after-repeated-import-of-the-two-rhino-5-archives`.

## Xuất mặt trim nhiều cạnh

- Xuất mặt trim nhiều cạnh: trong fixture đã lưu/mở, mặt phẳng và trụ có lỗ với tổng 1.024 cạnh xuất STL theo nguồn; mặt phẳng 1.024 cạnh xuất/nhập lại 3DM. Mẫu STL 1.025 cạnh hoặc thiếu bộ nhớ mô phỏng bị từ chối và giữ tệp đích, bản vẽ, Redo. Người dùng duyệt ghi đúng phạm vi đã kiểm; không suy rộng sang mọi trim, Rhino hay desktop. Bằng chứng: `docs/validation/2026-11-12-trimmed-surface-stl-gap.md#export-up-to-1024-polygon-edges`.

- Xuất STL/3DM mặt trim trên 128 cạnh: trong fixture đã kiểm, bộ chuyển xin dự phòng bộ nhớ ước tính trước khi gọi OCCT; thiếu ngân sách mô phỏng thì từ chối, giữ tệp đích, bản vẽ và Redo. Dự phòng không phải giới hạn cứng bộ nhớ native. Người dùng duyệt ghi phạm vi đã kiểm; không suy rộng sang mọi hình học hoặc OOM thật. Bằng chứng: `docs/validation/2026-11-12-trimmed-surface-stl-gap.md#estimated-native-headroom-for-large-trim-export`.

## Xuất mặt trim nhiều cạnh

- Xuất mặt trim nhiều cạnh: trong fixture đã lưu/mở, mặt phẳng và trụ có lỗ với tổng 1.024 cạnh xuất STL theo nguồn; mặt phẳng 1.024 cạnh xuất/nhập lại 3DM. Mẫu STL 1.025 cạnh hoặc thiếu bộ nhớ mô phỏng bị từ chối và giữ tệp đích, bản vẽ, Redo. Người dùng duyệt ghi đúng phạm vi đã kiểm; không suy rộng sang mọi trim, Rhino hay desktop. Bằng chứng: `docs/validation/2026-11-12-trimmed-surface-stl-gap.md#export-up-to-1024-polygon-edges`.

- Xuất STL/3DM mặt trim trên 128 cạnh: trong fixture đã kiểm, bộ chuyển xin dự phòng bộ nhớ ước tính trước khi gọi OCCT; thiếu ngân sách mô phỏng thì từ chối, giữ tệp đích, bản vẽ và Redo. Dự phòng không phải giới hạn cứng bộ nhớ native. Người dùng duyệt ghi phạm vi đã kiểm; không suy rộng sang mọi hình học hoặc OOM thật. Bằng chứng: `docs/validation/2026-11-12-trimmed-surface-stl-gap.md#estimated-native-headroom-for-large-trim-export`.
