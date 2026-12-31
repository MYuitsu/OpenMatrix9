# Tương tác viewport và CMD

**Four Rail Profile.** Dùng Set Plane (L do Lamynus gán) để đặt lại mặt cắt đang chỉnh. Sau A, Set Plane đặt bản sao. U khôi phục mặt phẳng vừa thay.

**Four Rail Profile và Sweep 4.** Khi ray có nhiều giao điểm, chọn nhánh gần trung điểm hai lần nhấp. Với ray hở uốn ngược, Sweep 4 dựng mặt giữa các tiết diện trên nhánh đã chọn.

**Four Rail Profile.** Khi dòng nhập trống, A thêm tiết diện và U lùi một bước. Move đặt lại góc xoay của riêng tiết diện đang chỉnh. A và U là phím tắt do Lamynus gán.

**Profile End Cap.** Giữ Shift khi kéo tay nắm để chỉnh theo bước 0,10 mm. Lấy trạng thái Shift tại thời điểm thả chuột.

**Chọn đối tượng.** Ctrl+quét bỏ chọn các đối tượng trong vùng, kể cả khi lệnh đang nhận thêm đối tượng. Shift thêm đối tượng và giữ thứ tự đã chọn.

**Profile Placer – Free Place.** Khi dòng nhập trống, C bật hoặc tắt Mirror. B gọi Break Mirror khi có cặp đối xứng. Đây là phím tắt do Lamynus gán.

**Ring Resizer.** Lấy đường kính rail đang chọn làm cỡ gốc. Khi chuyển giữa US và VNM (đường kính trong tính bằng mm), đổi cả danh sách cỡ. Ctrl+nhấp để thêm hoặc bỏ một cỡ.

**Profile Placer.** Chọn một tiết diện đã đặt còn nguồn hợp lệ rồi dùng F6 → MSR để chỉnh tại chỗ. Enter hoặc nhấp phải xác nhận, Esc hủy. Một lần Undo khôi phục tiết diện trước khi chỉnh.

**Boolean Builder.** Chọn dao trước rồi dùng F6 → Boolean, chọn vật cần cắt và nhấn Enter hoặc nhấp phải để xác nhận. One by One xử lý theo thứ tự chọn và giữ lại dao cắt thất bại.

**Cylinder Supports, Tapered Supports và Surface Inset.** Trong khi nhập, nhấn U để lùi từng bước và khôi phục điểm tham chiếu tương ứng.

**Profile Placer.** Với cặp đối xứng có liên kết hai chiều, chọn một trong hai tiết diện rồi dùng F6 → MSR để chỉnh cả cặp. Break Mirror tách hai phía để chỉnh riêng. Ctrl+Z sau khi xác nhận khôi phục liên kết.

**Four Rail Profile.** Move và Rotate Z chỉ điều chỉnh tiết diện cuối, giữ các tiết diện đã đặt trước. Khi còn đủ bốn rail nguồn, lưu tham chiếu để có thể chọn riêng các tiết diện rồi gọi Sweep 4.

**Blend Supports.** Khi dòng nhập trống, C chuyển giữa nối tiếp và dùng chung điểm đầu, L chuyển kiểu nối, U lùi một điểm. Esc hủy, Enter hoặc nhấp phải tạo nhóm chân đỡ. C, L và U là phím tắt do Lamynus gán.

**Undo Boolean.** Chỉ hoàn tác nếu giao dịch Boolean Builder vừa thực hiện vẫn đứng đầu lịch sử Undo. Đối chiếu mã giao dịch để tránh hoàn tác nhầm khi số bước bằng nhau.

**Smart Tools.** Smart Target Add chọn tay nắm rồi chọn hướng. Smart Blend ghi nhớ hai phía được click. Smart MSR cho phép xoay riêng từng tay nắm và gọi lại để tắt.

**Tapered Supports.** Chọn đầu chạm rồi chọn chân. Tắt AutoProject để dùng chung điểm đầu. Enter tạo cả nhóm trong một lần Undo.

**Object on Curve.** F4 hướng vật về tâm thế giới (0, 0, 0). Gem Tops đặt mặt bàn đá trên đường dẫn. Khi tắt Gem Tops, đai đá nằm trên đường dẫn. Đã kiểm với một đá Lamynus dựng thẳng tại gốc.

**Edit Outside.** Khi chọn rail ngoài, F6 → Edit Outside mở History của chính rail đã chọn, không tạo rail mới. Xem `docs/validation/tools-matrix8-9-input-audit.md` trong dự án.

**Profile Placer · Break Mirror.** Khi Break Mirror, giữ nguyên hình dạng, vị trí, góc xoay và độ lệch của tiết diện đã tách. Xem ca kiểm tra Free Place trong `docs/validation/tools-matrix8-9-input-audit.md`.

**Quyền bàn phím của viewport và CMD (2026-11-18, cập nhật 2026-11-23).** Viewport xử lý phím tắt trước. Khi cửa sổ có focus và không có ô nhập hoặc hộp thoại giữ bàn phím, văn bản từ phím chưa gán đi vào CMD. Ô nhập đang hoạt động giữ phím và dữ liệu ghép chữ IME. Bấm `E` gọi End Snap một lần cho điểm kế tiếp, kể cả khi End thường trực đang tắt. Đổi nhóm icon, chuyển viewport, đóng menu tiêu đề và chọn đối tượng thông thường vẫn giữ phím tắt. Icon hoặc phím tắt khởi động lệnh đưa focus vào CMD theo prompt. Nếu lệnh yêu cầu chọn đối tượng rồi nhập tham số, chuyển focus sang CMD khi chọn xong đối tượng và tới bước nhập. Sau click nhận điểm trong viewport, kể cả điểm trả từ worker, trả bàn phím cho viewport trừ bước đang yêu cầu nhập như Elevator height. Khi lệnh kết thúc hoặc bị hủy, trả bàn phím cho viewport. Người dùng vẫn có thể bấm trực tiếp vào ô CMD để chủ động nhập lệnh hoặc tham số.

Riêng nhóm Curve, áp dụng [quy tắc chuột và phím tắt theo từng lệnh](curve-input.md) để phân biệt xác nhận trong vùng vẽ, kéo điều hướng và nhấp phải trên biểu tượng.

Với Surface, áp dụng [chuột, phím tắt và thao tác từng lệnh](surface-input.md). Tách nhấp phải để xác nhận khỏi kéo phải để điều hướng và nhấp phải trên biểu tượng Plane. Khi kéo tay nắm hoặc khung Drape/Heightfield, giữ quyền nhận chuột cho lệnh tới khi thả.

## Viewport GPU đã duyệt

Người dùng duyệt ngày 2026-10-19: viewport desktop chỉ dùng GPU, không giữ nhánh render CPU/software dự phòng. Thiếu GPU phù hợp phải báo lỗi renderer. Model, picking và chuẩn bị dữ liệu vẫn do Rust xử lý; các lớp UI/Gumball qua egui không phải một renderer viewport CPU riêng. Bản mặc định phải dùng GPU mà không cần cờ bật; native OCCT là capability độc lập.

Khi sửa backend hoặc startup, xem bằng chứng trong checkout `implementation/evidence/M02/2026-10-19-gpu-only.md`; kiểm cả bốn viewport và trường hợp thiếu adapter, không dùng kết quả của renderer CPU cũ để nghiệm thu.

## Tốc độ điều hướng viewport

Khi sửa renderer hoặc điều hướng, áp dụng [quy tắc xoay viewport và False Object](../../lamynus-workspace-contract/references/grid-and-viewports.md#xoay-viewport-và-false-object) đã duyệt ngày 30-12-2026. Kiểm tra độ phân giải gốc, MSAA 4× và mục tiêu 60 FPS ngay khi xoay.

Người dùng đồng ý ghi quy tắc ngày 2026-11-01: orbit Perspective mặc định dùng π/600 radian mỗi điểm logic; một nấc bánh xe làm span nhân 0,81, nấc ngược nhân 1/0,81; pan theo span hiển thị tại độ sâu target. Giữ zoom neo con trỏ và input phân đoạn tỉ lệ. Đây là lựa chọn Lamynus suy ra từ native Rhino 5, không phải chứng nhận giống Matrix9; chuột thật, DPI và cảm giác desktop còn cần kiểm tra. Xem `docs/validation/2026-11-01-rhino-inspired-navigation.md`.

## Selection BRep đã duyệt

Người dùng duyệt ngày 2026-10-19 cho Lamynus: pick BRep giữ root, đầy đủ member path, UUID face/edge/vertex và SourceStamp/publication. Không chọn đường chéo tessellation như cạnh BRep. Publication mới làm pick cũ mất hiệu lực; Undo không làm pick cũ hợp lệ trở lại. Đây là quy tắc Lamynus đã duyệt, không tự coi là hành vi Matrix gốc được chứng minh.

Khi triển khai hoặc kiểm tra selection BRep, đối chiếu bằng chứng trong checkout: `implementation/evidence/M02/2026-10-19-brep-selection.md` và các test/runtime được dẫn tại đó. Bằng chứng tự động không thay chữ ký reviewer UI.
