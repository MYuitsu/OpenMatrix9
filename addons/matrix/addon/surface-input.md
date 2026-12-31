# Chuột và phím tắt trong Surface

**Enter và nhấp phải trong vùng vẽ gửi cùng một nội dung.** Nếu đang gõ số, tọa độ hoặc tên tùy chọn, thao tác này gửi nội dung đang gõ đúng một lần. Khi dòng lệnh trống, đọc lời nhắc để biết bước tiếp theo. Có lúc cần xác nhận danh sách đã chọn trước khi chỉnh thông số. Một số lệnh tạo mặt ngay khi đã nhận điểm cuối.

- Nhấp trái để chọn vật thể, cạnh hoặc điểm theo lời nhắc. Chọn ray và tiết diện theo thứ tự. Khi đang thu thập đối tượng, nhấp tiếp để thêm, Ctrl + nhấp để bỏ một đối tượng đã chọn. Dùng Ctrl + Shift + nhấp khi cần chọn cạnh con được hỗ trợ.
- Rê chuột để xem trước. Kéo chuột phải để điều hướng. Thả chuột sau khi kéo không gửi giá trị.
- Nhấp tùy chọn trên dòng lệnh hoặc gõ tên tiếng Anh. Chỉ dùng chữ cái viết tắt khi lời nhắc hiện phím tương ứng. Ví dụ, trong Plane dùng `C` cho `Center`. Khi nhiều tên trùng chữ đầu, dùng tên đầy đủ như `Bulge1=1.5`. Đây là cách nhập nhanh của Lamynus.
- Esc hủy lệnh đang chờ. `Undo` trong lời nhắc bỏ bước vừa chọn khi lệnh cung cấp tùy chọn đó. Sau khi hoàn tất, dùng Undo của tài liệu.
- Khi không chạy lệnh, Enter hoặc nhấp phải có thể lặp lệnh gần nhất. Đừng nhấp thêm khi hình đã được tạo.

## Vẽ và chỉnh mặt

| Lệnh | Thao tác |
|---|---|
| Plane | Nhấp trái biểu tượng để đặt góc đầu. Nhấp phải **trên biểu tượng** để đặt tâm. Giữ Shift khi chọn góc đối diện để tạo hình vuông. Thử `Plane` → `20,20` → `10` → `6`. Xác nhận từng giá trị bằng Enter hoặc nhấp phải. Nhấn Enter khi hỏi chiều rộng để dùng chiều dài. |
| Sweep 1, Sweep 2, Loft | Chọn ray nếu có, rồi chọn tiết diện. Với tiết diện kín, kéo điểm nối dọc đường cong hoặc nhấp đầu mũi tên để đảo chiều. `Natural` khôi phục điểm nối gốc, `Automatic` căn lại. Xác nhận sau khi xem trước. Sweep 2 còn cho phép đặt cặp điểm bằng `AddSlash`. |
| Sweep 1 History, Sweep 2 History | Dùng lệnh History tương ứng. Chọn ray trước, tiết diện sau rồi xác nhận để chuyển sang tùy chọn. Dùng `F` để đảo, `C` khi có Closed hoặc `S` cho Slash với hai ray. |
| Sweep Multi | Mở lệnh trước, chọn 2–4 ray, xác nhận, chọn ít nhất hai tiết diện rồi xác nhận. Khi mở với từ ba đường đã chọn sẵn, Lamynus giữ chế độ quét qua các ray đã chọn. |
| Blend Surface | Nhấp cạnh của từng mặt rồi chỉnh độ phồng. Kéo tay nắm, giữ Shift để chỉnh hai đầu cùng lúc hoặc Alt để thay đổi góc. Nhấp tay nắm để nhập độ phồng. |
| Variable Fillet, Variable Blend, Variable Chamfer | Nhập bán kính hoặc khoảng cách trước khi chọn nếu cần. Chọn phía muốn giữ của mỗi mặt. Kéo tay nắm để đổi giá trị, kéo chân tay nắm đã thêm để đổi vị trí. Nhấp để gõ số, dùng `FromCurve` hoặc `FromTwoPoints`. |
| Offset Surface | Chọn mặt, xác nhận rồi nhấp từng mặt để đổi phía. `FlipAll` đảo tất cả. Nhập khoảng cách hoặc dùng `Distance` rồi xác nhận. |
| Variable Offset | Nhấp hoặc kéo tay nắm để thay đổi khoảng cách. `SetAll`, `LinkHandles`, `UnlinkHandles`, `AddHandle`, `CopyHandle` và `RemoveHandle` quản lý các điểm. Bốn góc ban đầu được giữ lại. |
| Tween Surfaces | Chọn hai mặt. Đặt `NumberOfSurfaces`, `MatchMethod` hoặc `SampleNumber` rồi xác nhận. |
| Drape | Kéo khung bằng chuột trái hoặc nhấp hai góc. Chọn trước đối tượng nếu muốn giới hạn vùng lấy mẫu. |
| Heightfield | Chọn ảnh trong BUILDERS. Chọn hai góc hoặc gõ chiều dài. Giữ Shift để khóa tỉ lệ ảnh. |
| Revolve | Chọn đầu trục. Nhấn Enter ở bước chọn cuối trục để dùng hướng Z của CPlane. Chỉnh `StartAngle` nếu cần, sau đó chọn hoặc nhập góc xoay. |
| Split at Isocurve | Xác nhận một mặt, đặt `Direction` hoặc dùng `Toggle` để đổi U/V. Nhấp nhiều đường cắt. `Undo` bỏ lần nhấp cuối. Xác nhận để cắt. |
| Soft Edit | Chọn mặt, điểm gốc và đích. Đặt `DirConstraint` thành `None`, `SrfNormal`, `UTangent` hoặc `VTangent`. Xác nhận để áp dụng. |
| CutPlane | Chọn đối tượng, xác nhận. Lặp từng cặp điểm hoặc dùng `3Point`. Xác nhận khi đã đặt xong các mặt cắt. |
| SrfSeam, Set Surface Tangent | Di chuyển chuột rồi nhấp vị trí nối mới trên mặt kín. Với Set Surface Tangent, chọn cạnh rồi chọn hai điểm xác định hướng. |

Các bước riêng của từng lệnh có trong [danh sách Surface](README.md#surface-40-lệnh).
