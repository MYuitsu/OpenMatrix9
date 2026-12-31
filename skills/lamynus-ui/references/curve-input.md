# Chuột và phím tắt của Curve trong Lamynus

Người dùng đã duyệt quy tắc nhấp phải ngày 28/10/2026, nhập kích thước Rectangle ngày 01/11/2026 và bộ quy tắc dưới đây ngày 27/12/2026. Áp dụng cho mọi lệnh Curve thuộc `LAMYNUS-L2-03-16`, cả 58 ô menu và `MeanCurve`, qua menu, CMD, F6 và khi bật hoặc tắt add-on Matrix. Khi thêm lệnh Curve, áp dụng quy tắc chung và bổ sung dòng tương ứng vào bảng.

## Ưu tiên Enter và nhấp phải

1. **Khi lệnh đang chờ, nhấp phải trong vùng vẽ tương đương Enter.** Cùng gửi nguyên nội dung đang gõ đúng một lần qua bộ xử lý của bước hiện tại. Áp dụng cho toạ độ, số, tên tuỳ chọn, chữ tắt và giá trị như `Length=10`. Không thay chữ đang nhập bằng dòng trống.
2. Nếu dòng trống, theo đúng lời nhắc để xác nhận tập chọn, nhận mặc định, sang bước kế hoặc hoàn tất. Thiếu dữ liệu bắt buộc thì giữ bước và các giá trị hợp lệ đã nhận để người dùng sửa. Lệnh tự tạo khi nhận đủ dữ liệu kết thúc ngay. Không thêm bước xác nhận hoặc dùng lại lần thả chuột đó để lặp lệnh.
3. Chỉ xác nhận bằng chuột phải khi nhấn và thả trong cùng vùng vẽ, cùng phiên lệnh, không kéo và không giữ phím bổ trợ. Loại thao tác trên tiêu đề, menu, hộp thoại, lúc ghép chữ IME hoặc khi công cụ nhập điểm lồng nhau đang giữ quyền nhập. Ngưỡng phân biệt nhấp với kéo hiện tại của Lamynus là 4 điểm giao diện. Đã kéo rồi quay về chỗ cũ vẫn là kéo.
4. **Trên biểu tượng**, nhấp trái mở lệnh mặc định, nhấp phải mở biến thể trong bảng. Dùng mã biểu tượng trong `crates/lamynus-app/src/curve_menu.rs` để tra lệnh và hiện gợi ý. Số ô và số ID có thể khác nhau. Dấu — ở cột nhấp phải nghĩa là chưa quy định biến thể riêng.
5. Khi đã thoát lệnh, nhấp phải mới trong vùng vẽ hoặc Space khi vùng vẽ giữ bàn phím lặp lệnh gần nhất có thể lặp. Space trong ô soạn thảo vẫn là khoảng trắng. Không lặp khi người dùng đang nhập liệu.

### Ca bắt buộc cho Rectangle Corners

- Bước đầu cần một điểm, ví dụ `20,20`. Muốn đặt góc trên trục X tại 40 thì nhập `40,0`. Số `40` dùng làm chiều dài sau khi đã đặt góc.
- Xác nhận từng giá trị bằng Enter, nhấp phải hoặc xen kẽ. `20,20` → `10` → `10` cho hình 10 × 10 có góc đối diện (30, 30). Để trống chiều rộng rồi xác nhận cũng lấy chiều dài làm chiều rộng. Thay giá trị cuối bằng `6` phải cho góc (30, 26). Không ghép hai số liên tiếp thành `1010`.
- Giữ Shift khi đặt góc đối diện để vẽ vuông. Thả Shift bỏ ràng buộc tạm. Giữ dấu của hướng kéo trong hệ trục CPlane, kể cả góc âm và CPlane xoay. Xem trước và kết quả phải trùng nhau. Giữ `Square` làm bí danh gõ tay. Kiểm tra riêng Center, 3Point và Vertical theo từng lời nhắc.

## Bàn phím, lựa chọn và điều hướng

- Nhấp trái để chọn hoặc đặt điểm, rê để xem trước. Shift thêm vào tập chọn, Ctrl bỏ đối tượng đã chọn. Quét trái sang phải lấy đối tượng nằm trọn trong khung, phải sang trái lấy cả đối tượng cắt khung. Ctrl+Shift và nhấp chọn thành phần khi lệnh hỗ trợ. Giữ đúng đối tượng, thứ tự chọn và phía gần điểm bấm.
- Lăn để phóng hoặc thu quanh con trỏ. Kéo phải để dịch hình chiếu phẳng hoặc xoay phối cảnh. Shift+kéo phải dịch phối cảnh. Điều hướng không gửi dữ liệu hay làm mất số vừa gõ.
- F2 mở lịch sử lệnh. F4 đặt gốc thế giới khi đang chờ toạ độ. F5 đưa tâm nhìn về gốc và giữ mức phóng. F6 tìm lệnh. F7 bật/tắt lưới. F8 bật/tắt Ortho. Shift tạm đảo Ortho khi đặt điểm thông thường. Ưu tiên ý nghĩa riêng của Shift ở Rectangle và Blend. E bắt đầu mút một lần khi bước lấy điểm cho phép.
- Hiện tuỳ chọn hợp lệ ngay trong ngoặc của dòng nhắc. Nhấp vào tuỳ chọn khi dòng trống hoặc gõ chữ gạch chân rồi xác nhận. Nhận tên đầy đủ và chữ tắt không phân biệt hoa thường. Khi dịch, giữ đúng phím và chỉ rõ chữ đó nếu nhãn dịch không có. Dùng phím do lệnh công bố cho bước hiện tại, ưu tiên phím chuyên biệt. Chỉ suy từ chữ đầu tiếng Anh khi duy nhất. Không chiếm phím khi có nội dung đang gõ, dán, IME, hộp thoại hay ô nhập khác giữ bàn phím.
- Esc huỷ thao tác, bỏ xem trước và giữ nguyên tài liệu. Khi có `Undo`, chọn nó hoặc gõ `U` rồi xác nhận để lùi một bước trong lệnh. Sau khi tạo, Ctrl+Z hoàn tác và Ctrl+Y làm lại khi dòng nhập trống. Một lần hoàn tất tạo một giao dịch, kể cả nhóm điểm hoặc nhiều đường. Rê chuột chỉ thay xem trước, không ghi lịch sử tài liệu.
- Sau khi chọn, trả quyền nhập cho vùng vẽ hoặc CMD theo bước tiếp theo. Kéo nét hay tay nắm phải thuộc đúng phiên và vùng nhìn ban đầu. Không ghi nhầm khi mất tiêu điểm, thả ngoài vùng, chuyển lệnh hoặc nguồn đã thay đổi. Xem thêm [quyền bàn phím và chọn nguồn](viewport-interaction.md) và [tuỳ chọn theo bước](command-option-visibility.md).

## Tra thao tác từng lệnh

“Xác nhận” trong bảng luôn cho phép Enter hoặc nhấp phải trong vùng vẽ theo quy tắc trên. Với 10 ô có biến thể, nhấp phải biểu tượng phải mở trực tiếp đúng lệnh hoặc bật sẵn tuỳ chọn ghi trong cột thứ ba.

| Ô | Lệnh | Nhấp phải biểu tượng | Thao tác cần giữ |
|---|---|---|---|
| 1 | Polyline | — | Đặt đỉnh, nhập `x,y`, `@dx,dy` hoặc chiều dài. Khi được hiển thị, P chọn PersistentClose, M đổi Mode, H bật Helpers, L đặt Length, D đặt Direction, U lùi. C chọn Center ở bước chọn tâm cung, Close khi được phép khép. Bấm gần đầu để khép, giữ Alt để tạm ngừng tự khép. Xác nhận để kết thúc đường mở. |
| 2 | Single Line | Line Both Sides (`BothSides`) | Bấm hai đầu hoặc nhập chiều dài rồi chọn hướng. B bật BothSides trước điểm đầu, bấm trung điểm rồi một đầu. Giữ `Length=` làm bí danh nhập tay. |
| 3 | Interpolate Points | Continue Interp Curve (`ContinueInterpCrv`, ô 35) | Bấm các điểm nội suy. Từ ba điểm, C rồi xác nhận khép trơn, S rồi xác nhận khép góc. Giữ Alt gần đầu để giữ mở, thả Alt để khôi phục tự khép. |
| 4 | Rectangle | Rectangle Rounded Corners (`Rounded`) | Dùng quy tắc Corners ở trên. Với Rounded, đặt kích thước rồi bấm vị trí bo hoặc nhập bán kính. |
| 5 | Circle | Circle 2Points (`2Point`) | Bấm tâm rồi một điểm hoặc nhập số theo kiểu đo đang chọn. Với 2Point, bấm hai đầu đường kính. Với Tangent, rê để xem nghiệm rồi bấm chọn. |
| 6 | Ellipse | Ellipse Diameter (`Diameter`) | Bấm tâm và hai đầu trục. Với Diameter, bấm hai đầu trục thứ nhất rồi đặt trục thứ hai. |
| 7 | Arc | Arc Extension (`Extension`) | Bấm tâm, điểm đầu rồi điểm cuối hoặc nhập góc hay chiều dài cung. Extension chọn gần đầu đường cần nối. Kiểm tra Shift với Ortho và rê chọn hướng ở Tangent. |
| 8 | Arc Start End Direction | — | Bấm điểm đầu, điểm cuối rồi chọn hướng tại đầu cung bằng điểm thứ ba. |
| 9 | Rebuild Curve | — | Chọn đường, xác nhận, chỉnh PointCount và Degree hoặc chọn đường mẫu bằng SelectMasterCurve. Kiểm tra Preview, độ lệch và DeleteInput trước khi xác nhận. |
| 10 | Refit to Tolerance | — | Chọn đường rồi xác nhận. Nhập trực tiếp dung sai hoặc dùng FittingTolerance. Có thể nhận mặc định theo lời nhắc. |
| 11 | Quick Curve Blend | — | Bật AtAngle trước khi chọn đủ hai đường nếu muốn tự đặt hướng. Chọn gần hai đầu, bấm điểm trên đường thứ nhất rồi điểm chỉ hướng. Shift chọn tiếp tuyến hoặc vuông góc. Khi không bật AtAngle, có thể tạo ngay sau lần chọn thứ hai. |
| 12 | Adjustable Curve Blend | — | Chọn gần hai đầu rồi kéo tay nắm. Shift chỉnh đối xứng độ phình hai phía, Alt đổi hướng tiếp tuyến. Giữ Bulge1 và Bulge2 cho nhập số. Xem trước rồi xác nhận. |
| 13 | Curve from 2 Views | — | Chọn hai đường hình chiếu. Muốn định hướng, bật Direction trước khi chọn đủ hai đường, sau đó bấm hai điểm khác nhau. |
| 14 | Curve from 2 Views Builder | — | Chọn hai hình chiếu. Full=True lấy cả hai nhánh nếu có, Full=False lấy một nhánh. Xem trước rồi xác nhận. |
| 15 | Pullback | — | Chọn đường hoặc điểm nguồn, xác nhận, chọn mặt hoặc lưới đích rồi xác nhận. |
| 16 | Project | — | Chọn nguồn, xác nhận, chọn mặt hoặc lưới đích rồi xác nhận. Kiểm tra hướng chiếu theo vùng nhìn. |
| 17 | Intersection | — | Chọn các đối tượng giao nhau, thêm hoặc bỏ đối tượng trước khi xác nhận. |
| 18 | Offset Curve | Offset Through Point (`ThroughPoint`) | Bấm phía cần tạo đường cách đều hoặc bật ThroughPoint và đặt điểm đường mới phải đi qua. Giữ cách nhập Distance. |
| 19 | Offset Curve on Surface | Offset on Surface Through Point (`ThroughPoint`) | Chọn đường và mặt đỡ. Giữ ThroughPoint đã bật từ biểu tượng qua cả hai bước chọn. Bấm các vị trí đi qua, dùng Flip để đảo phía, Number để đặt số đường, Undo để lùi rồi xác nhận. |
| 20 | Extract Isocurve | — | Chọn mặt, bấm nhiều vị trí. Toggle đổi U/V, ExtractAll lấy các đường nút. Xác nhận để kết thúc. |
| 21 | Fillet Curves | — | Bấm gần hai đầu về phía muốn giữ. Tạo cung bo khi đủ dữ liệu, không đòi thêm lần nhấp. |
| 22 | Fillet Corners | — | Chọn các đường, xác nhận rồi nhập bán kính bo theo lời nhắc. |
| 23 | Chamfer Curves | — | Bấm phía cần giữ của từng đường. Đổi hai khoảng vát trước khi chọn đường thứ hai. |
| 24 | Create UV Curves | — | Chọn mặt và các đường trên mặt nếu cần rồi xác nhận. |
| 25 | Apply UV Curves | — | Chọn đường phẳng XY và mặt đích. Giữ đúng vai trò nguồn và đích khi xác nhận. |
| 26 | Curve Through Points | — | Chọn các điểm theo thứ tự, chọn mở hoặc khép theo tuỳ chọn rồi xác nhận. |
| 27 | Extend Curve | — | Chọn biên rồi xác nhận, nhập chiều dài hoặc xác nhận trống để kéo tự do. Chọn gần đầu cần kéo, đặt điểm cuối nếu cần. Thử bấm lại cùng đầu để tới biên kế tiếp. Xác nhận để áp dụng. |
| 28 | Polygon | — | Đổi số cạnh trước khi đặt, bấm tâm rồi đỉnh hoặc trung điểm cạnh, hoặc nhập bán kính. |
| 29 | Spiral | — | Chọn trục hoặc tâm khi dùng Flat. Đặt bán kính đầu và điểm bắt đầu, rồi bán kính thứ hai. Rê kiểm tra chiều xoắn. |
| 30 | Helix | — | Chọn hai đầu trục, bán kính và điểm đầu. Thử Diameter, Radius và ReverseTwist khi rê. |
| 31 | Point | Multiple Points (`Multiple`) | Nhấp trái đặt một điểm rồi kết thúc. Multiple cho đặt liên tiếp, Undo bỏ điểm cuối, xác nhận tạo cả nhóm một lần. |
| 32 | Mark Curve Start | — | Chọn các đường rồi xác nhận để đánh dấu đầu theo chiều từng đường. |
| 33 | Mark Curve End | — | Chọn các đường rồi xác nhận để đánh dấu cuối. Kiểm tra cả đường khép kín. |
| 34 | Adjust Closed Curve Seam | — | Chọn đường kín rồi xác nhận. Kéo riêng từng dấu nối. Flip đảo chiều đường đang chỉnh, Natural khôi phục ban đầu, Automatic căn nhóm theo đường hiện hành. Xem hướng rồi xác nhận. |
| 35 | Continue Interp Curve | — | Chọn gần đầu đường mở muốn nối, thêm điểm nội suy rồi xác nhận. |
| 36 | Divide Curve | — | Chọn đường rồi xác nhận. Nhập số đoạn hoặc chọn Length. Trong Length, bấm từng đường để đổi đầu đo hoặc dùng Flip, rồi nhập chiều dài. Kiểm tra đoạn dư, Split và MarkEnds. |
| 37 | Curve Boolean | — | Chọn các đường giao nhau, xác nhận rồi bấm vùng cần giữ. Bấm lại để bỏ vùng, xác nhận để tạo. |
| 38 | Tween Curves | — | Chọn hai đường. Chỉnh Number, MatchMethod, SampleNumber và Flip theo lời nhắc. Kiểm tra hướng và vị trí nối trước khi xác nhận. |
| 39 | Duplicate Edge | — | Bấm các cạnh BRep cần sao chép rồi xác nhận. Chỉ lấy cạnh được chọn. Với lưới, phân biệt thao tác trích cạnh đặc trưng của cả lưới. |
| 40 | Duplicate Border | — | Chọn mặt hoặc khối ghép, xác nhận để lấy biên. Phân biệt với chọn từng cạnh. |
| 41 | Control Point Curve | Continue Curve (`ContinueCurve`, ô 42) | Đặt điểm điều khiển. Giữ Alt khi bấm gần đầu để tránh tự khép. Bấm lại điểm đầu hoặc dùng Close khi đủ điểm. Xác nhận để kết thúc đường mở. |
| 42 | Continue Control Point Curve | — | Bấm gần đầu đường muốn tiếp tục, thêm điểm điều khiển rồi xác nhận. |
| 43 | Extract Angle Isocurve | — | Chọn mặt, xác nhận và nhập góc. Khi đang chờ vị trí và dòng trống, A giảm, D tăng 1° mỗi lần nhấn. Xem trước rồi bấm vị trí cần trích. |
| 44 | Cross Section Profiles | — | Chọn các đường dọc đúng thứ tự rồi xác nhận. Lặp các cặp điểm đầu và cuối mặt cắt, xác nhận để dừng. |
| 45 | Sketch | — | Chọn Closed trước khi vẽ nếu muốn khép. Giữ trái, rê và thả để kết thúc một nét. Cũng hỗ trợ nhấp bắt đầu, rê rồi nhấp lần hai hoặc xác nhận. |
| 46 | Sketch on Surface | — | Chọn mặt, giữ trái, rê trên mặt rồi thả để kết thúc. Kiểm tra các điểm bám mặt. |
| 47 | Sketch on Polygon Mesh | — | Chọn lưới, giữ trái, rê qua các tam giác rồi thả để kết thúc. |
| 48 | Polyline on Surface | — | Chọn mặt, đặt từng đỉnh, Undo lùi điểm, xác nhận để kết thúc. Kiểm tra bắt điểm và đường nối mặt. |
| 49 | Interpolate on Surface | — | Chọn mặt, đặt điểm nội suy, Undo lùi điểm, xác nhận để kết thúc. Kiểm tra bắt điểm và đường nối mặt. |
| 50 | Curve to Lines | — | Chọn đường, chỉnh kiểu đầu ra và thông số chuyển đổi rồi xác nhận. |
| 51 | Section | — | Chọn vật rồi xác nhận. Lặp cặp điểm đầu và cuối từng mặt cắt, xác nhận để dừng. |
| 52 | Match Curve | — | Bấm gần đầu đường cần đổi, rồi gần đầu đường đích. Chỉnh tuỳ chọn, xem trước rồi xác nhận. |
| 53 | Silhouette | — | Chọn mặt hoặc khối rồi xác nhận. Kiểm tra đường bao theo hướng nhìn. |
| 54 | Extract Wireframe | — | Chọn một hoặc nhiều mặt, khối hoặc lưới rồi xác nhận để trích khung dây. |
| 55 | Soft Edit Curve | — | Chọn đường và điểm cần sửa. Chọn Distance, nhập khoảng tác động hoặc bấm điểm thứ hai trên đường để đo. Bấm đích, xem trước rồi xác nhận. |
| 56 | Offset Curve Normal to Surface | — | Chọn đường và mặt đỡ. Dùng SetBasePoint để đặt gốc, nhập khoảng hoặc bấm đo. Thêm vị trí và khoảng khác hoặc xác nhận để giữ đều. Flip đảo phía, Undo lùi bước. |
| 57 | Arc Blend | — | Chọn hai đầu, kéo điểm nối hai cung hoặc nhập số 0 để giảm chênh lệch bán kính. Kiểm tra bắt đầu mút, RadiusDifference, AlternateSolution và Join trước khi xác nhận. |
| 58 | Intersect Two Sets | — | Chọn tập thứ nhất, xác nhận rồi chọn tập thứ hai và xác nhận. Giữ hai tập tách biệt. |
| — | Mean Curve | — | Gọi MeanCurve qua F6 hoặc CMD. Chọn hai đường hoặc chọn sẵn cả hai trước khi gọi. Tạo khi đủ dữ liệu. Không gán thêm ô menu. |

## Bảo toàn nguồn và kiểm thử

- Với Blend và Curve from 2 Views, cho phép Ctrl+Shift và nhấp để dùng cạnh BRep có đường hình học nguồn. Khi Join có đầu vào là cạnh, tạo đường mới và giữ nguyên khối. Không thay hoặc xoá khối gốc. Khi đổi nguồn, huỷ kết quả cũ. Thử cả hai cạnh thuộc cùng một khối.
- Kiểm tra lời nhắc, tuỳ chọn gạch chân, xem trước, hình sau tạo, Esc, Undo và Redo. Thử riêng Enter, nhấp phải khi dòng trống và khi đang gõ, kéo phải, đổi vùng nhìn, nhả phím bổ trợ, nhập sai rồi sửa, chọn trước và sau khi gọi. Với lệnh trên mặt, thử End, Center, Mid, Near, Knot và Intersect khi khả dụng.
- Đối chiếu các bước với trích đoạn theo lệnh, `addons/matrix/addon/curve-input.md`, `addons/matrix/addon/commands/Curve/` và `docs/validation/curve-matrix8-9-input-audit.md` trong checkout Lamynus. Bảng kiểm dẫn tới Matrix 8 Book 1, trang PDF 132–175, Book 2 và phụ lục Matrix 9. Ví dụ Rectangle theo ảnh Matrix 9 của người dùng. Giữ riêng các quy ước Lamynus như bước A/D 1° và ngưỡng kéo.
- Kiểm thử hồi quy nằm trong `crates/lamynus-app/tests/{addon_session,chrome_actions,navigation_drag}.rs`, `addons/curves/src/variants_tests.rs` và `addons/curve_tools/src/tests.rs`. So sánh 59 lời nhắc đầu với add-on chỉ xác minh bước đầu. Chưa xác minh mọi bước bằng chuột thật, DPI, snap qua đường nối mặt hay mọi dạng BRep. AtAngle hiện dùng mặt phẳng dựng. Full tính nhánh theo mẫu hình chiếu, chưa chứng minh cập nhật History khi đổi nguồn. Không dùng việc lưu skill để đánh dấu các kiểm tra đó đã đạt.
