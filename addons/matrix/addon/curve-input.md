# Chuột và phím tắt trong Curve

[Danh sách lệnh](README.md#curve-59-lệnh) · [Ví dụ Rectangle](commands/Curve/CurveRectangleCornertoCorner.md) · [Vẽ tự do](commands/Curve/CurveFreeFormSketch.md)

Các số trang bên dưới là số trang PDF của Matrix 8 Book 1. Hướng dẫn mô tả giao diện Lamynus cùng phiên bản add-on Matrix tương ứng. Nhấp phải trong vùng vẽ và trên biểu tượng có hai tác dụng khác nhau.

## Khi đang vẽ trong Lamynus

- **Nhấp trái** để chọn đối tượng hoặc đặt điểm theo lời nhắc. Di chuột để xem trước nếu lệnh có hỗ trợ.
- **Enter hoặc nhấp phải trong vùng vẽ** gửi giá trị đang gõ. Nếu dòng nhập trống, thao tác này xác nhận bước hiện tại, dùng giá trị mặc định hoặc kết thúc lệnh khi đã đủ dữ liệu. Một số lệnh tự kết thúc khi nhận đủ điểm.
- **Kéo chuột phải** để dịch hoặc xoay góc nhìn. Khi không chạy lệnh, nhấp phải hoặc nhấn Space ở vùng vẽ để lặp lại lệnh có thể lặp gần nhất.
- **Esc** huỷ lệnh đang chạy. Dùng `Undo` hoặc `U` rồi Enter khi có tuỳ chọn này để lùi một bước. Khi đã kết thúc, dùng **Ctrl+Z** để hoàn tác và **Ctrl+Y** để làm lại.
- **F4** đặt điểm tại gốc thế giới khi chờ tọa độ. **F5** đưa góc nhìn về tâm. **F6** tìm lệnh. **F7** bật hoặc tắt lưới. **F8** bật hoặc tắt Ortho. **Shift** tạm đảo Ortho khi chọn điểm thông thường.
- Nhấp vào tuỳ chọn hoặc gõ tên rồi xác nhận. Với lệnh Matrix, có thể dùng chữ cái đầu của tên tiếng Anh khi chỉ có một tuỳ chọn phù hợp. Ví dụ `C` và `S` trong Interp Curve được nêu bên dưới.

### Ví dụ nhập kích thước Rectangle

Mở `Rectangle`. Xác nhận riêng từng giá trị bằng Enter hoặc nhấp phải trong vùng vẽ.

| Góc đầu | Chiều dài | Chiều rộng | Kết quả |
|---|---|---|---|
| `20,20` | `10` | `6` | Hình chữ nhật 10 × 6 |
| `20,20` | `10` | `10` | Hình vuông 10 × 10 |
| `20,20` | `10` | Enter khi ô trống | Lấy chiều dài làm chiều rộng |

Ở bước đầu cần một điểm. Để đặt góc trên trục X tại 40, nhập `40,0`. Muốn cạnh dài 40, hãy đặt góc trước rồi nhập `40` ở bước chiều dài.

## Nhấp phải trên biểu tượng Curve

Nhấp phải trên một trong 10 biểu tượng sau để gọi trực tiếp biến thể ở cột thứ ba. Cột cuối chỉ cách gọi từ lệnh chính hoặc từ dòng lệnh.

| Ô | Biểu tượng | Nhấp phải trong Matrix 8 | Trang | Cách làm trong Lamynus |
|---|---|---|---|---|
| 2 | Line | Line Both Sides | 133 | Bật `BothSides` trước điểm đầu, bấm trung điểm rồi bấm một đầu. |
| 3 | Interp Curve | Continue Interp Curve | 135 | Gọi `ContinueInterpCrv` (ô 35) rồi chọn gần đầu cần nối. |
| 4 | Rectangle | Rectangle Rounded Corners | 137 | Bật `Rounded`, dựng hình rồi đặt bán kính bo. |
| 5 | Circle | Circle 2Points | 138 | Chọn `2Point` rồi bấm hai đầu đường kính. |
| 6 | Ellipse | Ellipse Diameter | 140 | Chọn `Diameter`, bấm hai đầu trục thứ nhất rồi đặt trục thứ hai. |
| 7 | Arc | Arc Extension | 142 | Chọn `Extension`, bấm gần đầu đường cần nối rồi đặt điểm cuối cung. |
| 18 | Offset Curve | Offset Through Point | 152 | Bật `ThroughPoint` rồi bấm điểm đường mới phải đi qua. |
| 19 | Offset Curve on Surface | Offset on Surface ThroughPoint | 154 | Chọn đường và mặt đỡ. Bật `ThroughPoint` trước khi đặt điểm trên mặt. |
| 31 | Point | Multiple Points | 162 | Chọn `Multiple`, bấm từng điểm rồi xác nhận. |
| 41 | Curve | Continue Curve | 166 | Gọi `ContinueCurve` (ô 42) rồi chọn gần đầu đường điều khiển cần nối. |

## Các thao tác cần phân biệt

| Lệnh | Matrix 8 | Cách dùng trong Lamynus khi bật add-on |
|---|---|---|
| Polyline, Interp Curve, Curve | Giữ **Alt** gần điểm đầu để tạm ngừng tự khép (132, 135, 166).  | Giữ **Alt** lúc đặt điểm gần đầu rồi thả Alt. Xác nhận để kết thúc đường mở. |
| Interp Curve | **C rồi Enter** khép trơn, **S rồi Enter** khép góc (136–137).  | Sau ít nhất ba điểm, gõ `C` hoặc `S` rồi Enter. Cũng có thể chọn `Close` hoặc `Sharp`. |
| Rectangle | Giữ **Shift** khi chọn góc đối diện để tạo hình vuông (137).  | Giữ **Shift** khi bấm góc đối diện hoặc nhấn Enter khi ô chiều rộng trống. |
| Adjustable Curve Blend | **Shift** để chỉnh đối xứng (147).  | Kéo tay nắm. Giữ Shift để chỉnh cả hai phía hoặc Alt để đổi hướng. Xác nhận sau khi chỉnh. |
| Extract Angle Isocurve | **A** và **D** chỉnh góc trực quan (167).  | Chọn mặt, xác nhận rồi nhập góc. Khi chờ điểm, nhấn A để giảm hoặc D để tăng 1° rồi bấm vị trí cần trích. |
| Sketch, Sketch on Surface, Sketch on Mesh | Giữ chuột trái, rê để vẽ, thả để kết thúc (168–169).  | Chọn mặt hoặc lưới nếu cần. Giữ chuột trái, rê và thả trong cùng vùng nhìn. Cũng có thể nhấp, di chuột rồi nhấp lần nữa. |
| Polyline và Interp trên mặt | Bấm từng điểm, dùng `Undo` để lùi, Enter để kết thúc (169–170). | Chọn mặt trước, đặt từng điểm. Khi đang vẽ có thể chọn `Undo`. |
| Arc Blend | Kéo điểm điều chỉnh hoặc nhập `0` để cân bằng hai bán kính nếu có thể (175).  | Kéo điểm giữa hai cung hoặc nhập `0` để giảm chênh lệch bán kính. Xác nhận để tạo. |
