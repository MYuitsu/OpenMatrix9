# Gem Loader, Gem on Curve và Gem on Surface

## Pending: preserve manual surface placements

After manual clicks, `U=` and `V=` now reject the switch to a single-point
grid just as `Grid=` already does, retaining the staged stones and materials.
A controller fixture covers refusal, Apply and Undo; it has not yet run in the
requested final batch. Desktop feedback remains unverified.

## Open-curve corner snapping and spacing

For an open curve, corner snapping now keeps snapped gems fixed while
redistributing free gems when necessary to preserve their minimum arc-space
footprint clearance. Spacing and Size Gems retain their end stations and reject
a snapped result that would violate their respective spacing constraints; Fixed
shifts the entire row to preserve its pitches and rejects incompatible corners
or range bounds. A no-default integration selection passed five corner tests,
including a straight-sided open corner, preview/commit/Undo, Fixed, and refusal
without replacing the prior preview. This is an arc-space constraint: actual
3D clearance across a bend, closed curves, Object mode, Matrix's exact snap
solver and desktop interaction remain open. Size Gems and tapered rows were
not separately exercised in this run.

Follow-up in code: Object and Browser patterns now use the same open-row
reflow, based on the source width already used to plan their stations. A
line-pattern preview/commit/Undo fixture has been added but not yet run. The
stored width is an X-axis measurement and does not prove clearance after an
arbitrary object rotation; curved-space clearance and desktop remain open.
The source-width helper also accepts a projection transform, including for
nested definitions and B-rep source bounds. Object rows now use that measurement
for their common Roll angle while preserving the source scale. Fixtures for
rotated line sources and row editing have been added but not run. Browser now
also measures the staged source at the common Roll angle and uses it for both
preview and Apply; a source without measurable projected bounds is rejected for
nonzero Roll. A planning fixture has been added but not run. Individual station
rotations and curved-space clearance remain open, as does desktop behavior.
Native B-rep bounds may require synchronous work when the Roll angle changes.

## Stale placement previews

Gem on Surface and Gem Count/List on Curve now hide staged geometry and
viewport handles when their source stamp changes, and their panels show the
existing reopen warning. Apply continues to reject the stale source. Two
default-feature egui fixtures with `test-fixtures` passed: moving a selected
planar surface suppresses the three material-colored click/hover previews;
moving the line suppresses Count and List previews. Each refuses Apply without
changing the post-move document. Physical desktop, trimmed faces and other
source changes were not checked by these fixtures.

## Gem Loader custom style follow-up

Newly saved custom-outline styles retain the builder's facet, crown, girdle,
pavilion and bulge parameters as well as the outline. Loader restores them,
uses the outline for preview and commit, resizes the outline when dimensions
change, and returns to a standard outline when a standard shape is selected.
The custom-style menu now draws a gem thumbnail. One controller fixture passed
style-store serialization, preview/mesh commit, Undo, the CMD shape switch and
replacement with Keep Original Size;
the 17-test core Gem Edits integration target passed. Older style files remain
readable but cannot recover builder parameters they never stored. Menu click,
docking, B-rep output and visual Matrix parity remain unverified.

When Loader opens on an existing custom gem, it now retains the recorded
outline and builder parameters and does not replace its girdle or corner
values with new-gem defaults. A source stamp guards replacement; if the gem
changes, its old preview disappears, the panel explains the stale state and
Apply is refused. The focused mesh fixture passed preservation of a rotated
gem, Undo, stale-source refusal and headless panel feedback. The existing
Keep Original Size fixture also passed. Desktop and B-rep replacement were not
verified in this follow-up.

## Grid trên mặt B-rep (2026-11-29)

`Grid=` lấy miền UV của mặt B-rep đã chọn và phân loại từng điểm theo trim
của nguồn trong một lượt gọi OCCT. Fixture controller trên mặt hộp kiểm bốn
viên, link mặt và Undo; fixture mặt cong có lỗ kiểm lưới 3×3 bỏ điểm trong lỗ,
Flip, Offset theo pháp tuyến mặt, vị trí preview/Apply, Undo và từ chối ghi khi
nguồn đổi sau preview. Hai fixture tập trung đã đạt. Chưa nghiệm thu seam tuần
hoàn, các phép đặt tổng quát, desktop hoặc đối chiếu Matrix9.

## Gem on Surface — mặt cong trim, 2026-11-28

- Mỗi station đặt trên mặt giữ Angle và Flip tại thời điểm bấm; link ghi hai giá trị này cùng UV. Fixture B-rep kiểm hai viên khác Angle/Flip trong cùng lượt; fixture mặt NURBS lưu/mở bản vẽ và đọc lại Angle. Link cũ thiếu các trường mới vẫn đọc được. Chưa triển khai Follow theo các trường này, chưa chứng nhận archive B-rep.
- `Grid=` trên mặt NURBS dùng hướng trim, Flip và Vertical Offset thống nhất với nhánh đặt từng viên. Fixture grid kiểm Flip/Offset, preview/Apply/Undo và normal trim đảo; không áp dụng cho Grid B-rep vốn chưa hỗ trợ.
- Một fixture OCCT dùng mặt NURBS bậc hai có lỗ trim: hai tia từ hướng khác nhau đến cùng UV, từ chối tia vào lỗ, kiểm normal và offset 0,4 mm so với phép đánh giá nguồn, Apply hai viên và Undo một bước. Toàn bộ 107 kiểm thử integration `gem_placement` bật OCCT đạt trên Windows (`L:/lamynus-target`, `-j 2`). Đây là kiểm thử controller, chưa chứng minh chuột/viewport GPU hoặc mặt trong B-rep nhiều mặt.
- Vòng Spacing của Gems tham chiếu giữ ID và đọc vị trí, cỡ từ document đang mở, thay vì giữ snapshot cũ; nhãn đếm theo nguồn còn tồn tại. Fixture CMD `Gems=On` kiểm hai viên trùng vị trí, thay placement và xóa một viên trong document thử. Bộ integration `gem_placement` bật OCCT sau thay đổi đạt 108 kiểm thử. Chưa kiểm thao tác chuột, GPU hay quy luật hiện vòng theo khoảng cách của Matrix.
- API kernel lấy giao điểm, UV, tiếp tuyến và normal có hướng trên một mặt B-rep có ID; witness không khớp bị từ chối, tia không chạm trả `None`. Phép giao chạy trên mặt nguồn; khung được đưa về thế giới và normal dùng nghịch đảo chuyển vị. Fixture cầu kiểm UV không đổi với scale không đều, shear và phản chiếu; hộp kiểm hai mặt và witness thực từ scene. Dung sai nguồn được chọn bảo thủ theo một cận trên của độ co giãn placement, có thể từ chối điểm sát biên.
- Builder Gem on Surface đã nối một mặt canonical B-rep qua chọn viewport và witness scene; giữ stamp nguồn, preview và Apply cùng frame, ghi ID mặt và UV, Undo một bước. Fixture controller kiểm witness sai, Offset, preview/Apply và từ chối khi nguồn bị xóa; fixture egui kiểm hai lần click trên hộp. Snap và constraint Curve dùng phép tìm điểm gần nhất trên mặt trim nguồn để lấy UV và frame, không cần bắn lại tia qua điểm snap; fixture hộp kiểm snap đúng/sai mặt và curve phẳng. Fixture controller mặt B-rep cong với lỗ trim kiểm snap tới điểm hợp lệ, từ chối snap trong lỗ, normal, từ chối tia vào lỗ và Undo. Nghiệm ở biên trim, nhiều nghiệm hoặc ngoài dung sai bảo thủ có thể bị từ chối. Link cũ không có `surface_face` vẫn đọc được; fixture kiểm roundtrip extension và Flip. Chưa kiểm desktop/GPU, B-rep nhập dạng NativeBrep, các placement và trim tổng quát; Grid B-rep chưa hỗ trợ. Thử lưu/mở bản vẽ chứa B-rep bị từ chối vì môi trường test thiếu fingerprint worker đóng gói, nên chưa chứng nhận archive hoặc Follow mặt sau mở lại.

## Gem on Curve — tay nắm viewport, 2026-11-28

- Object on Curve nay tính cực trị X từ nguồn cho NURBS bậc một có trọng số
  dương, không periodic/seam; polycurve chứa các đoạn này cũng dùng nguồn. Mỗi
  đoạn hữu tỉ bậc một nằm đơn điệu trên đoạn nối hai cực điều khiển, nên tính
  hai đầu của từng khoảng nút đã cắt và hai phía nút lặp, kể cả đảo chiều và
  phép biến đổi affine. Cực trị lấy bao đóng một phía ở gián đoạn; điểm do bộ
  đánh giá trả về tại hai đầu miền cũng được tính. Fixture có đỉnh rất hẹp, miền
  cắt, đảo chiều và placement kiểm độ rộng, các trạm preview so với placement
  đã ghi và Undo. Periodic, seam, bậc cao hoặc trường hợp số học không thể
  đánh giá ổn định vẫn dùng đường lấy mẫu hiển thị cũ. Chưa kiểm độ mịn
  viewport thực hay Matrix9.
- Nếu Object nguồn mang recipe hoặc frame Pavé, bản sao được bỏ liên kết Pavé
  cũ và phát cảnh báo trong command event; không sửa nguồn. Fixture đá nguồn
  kiểm record, ID bản sao và cảnh báo, chưa kiểm vị trí cảnh báo trên desktop.

- Gem on Curve cơ bản có thêm tay nắm Size, End Size khi bật taper, Spacing, Z Offset và Roll, nối với cùng tùy chọn của panel và CMD. Fixture egui qua workbench kéo cả năm tay nắm trên hai viewport, kiểm transform preview trùng kết quả Apply và Undo; 15 fixture `ui::gem::preview_tests` đạt. Chưa kiểm chuột thật trên Windows hoặc đối chiếu hình thức và hành vi với Matrix9.
- Object cho phép bấm chọn một đối tượng hoặc dùng các đối tượng đang chọn; CMD nhận `ObjectType=Object`. Preview vẽ hình nguồn theo các trạm; Apply sao chép hình học và placement trong một transaction, lưu recipe để gọi Edit Gem on Curve sau lưu/mở. Fixture kiểm hai curve nguồn, scale, Undo, lưu/mở và sửa lại; một fixture kiểm định danh và thông số cục bộ khi nguồn là gem, và một fixture egui kiểm các đoạn preview. Nguồn có stamp, Apply từ chối nếu nguồn bị xóa. Độ rộng đo theo trục X thế giới: B-rep khi bật OCCT, đoạn thẳng, cung tròn và polycurve chỉ gồm các đoạn này dùng hình học nguồn; các loại còn lại dùng các điểm hiển thị đã biến đổi, nên vẫn phụ thuộc lấy mẫu. Fixture đường chéo xoay kiểm lỗi phóng đại do biến đổi hộp bao; fixture OCCT tạo cầu B-rep, đo, sao chép và Undo đã đạt. Chưa chứng nhận instance lồng, mọi topology, viewport Windows hay đối chiếu Matrix. Browser và Show Prongs cho Object chưa có.
- `cargo check -p lamynus-app --lib -j 2` với OCCT đã đạt. Bộ unit `--lib` với OCCT chưa biên dịch do nhiều fixture B-rep cũ không khớp API hiện tại; kết quả này không được tính là kiểm thử đạt.
- Nguồn Object dạng đoạn thẳng, cung tròn hoặc polycurve chỉ gồm các đoạn này nay đo trực tiếp cực trị X từ hình học và placement, thay vì phụ thuộc các điểm render. Bảy unit fixture không bật OCCT đạt, gồm đoạn xoay, cung một phần có miền góc riêng, phép shear và polycurve lồng đảo chiều; NURBS và polycurve chứa NURBS vẫn dùng điểm hiển thị. Các fixture này chưa xác nhận kết quả đối chiếu Matrix9 hoặc mọi placement.

## Gem on Curve Multi — kiểm tra nguồn, 2026-11-28

- Panel dock có ô Primary/Secondary và cho chọn lần lượt sau khi mở. Square và Hex tính vị trí hàng phụ từ các tiết diện vuông góc với tiếp tuyến hàng trước; nguồn phụ được phân phía và sắp gần–xa. Hex luân phiên các hàng xen kẽ. Fixture kiểm các đường thẳng song song ở hai phía, một đường phụ dài hơn và thứ tự chọn gần–xa đảo ngược; kiểm Apply/Undo.
- Arrow thu dần hàng đá ở cả hai đầu. Fixture đường thẳng song song kiểm một hàng chính năm viên và ba hàng phụ mỗi phía lần lượt có bốn, ba, hai viên, cùng vị trí và Undo. Chưa xác nhận tương đương Matrix trên đường cong.
- Đối chiếu `CalcGems` trong bản decompile cho thấy các tham số giao với curve phụ được giữ đầy đủ để tính hàng tiếp theo, độc lập số đá thực sự hiển thị. LAMYNUS đã tách các điểm tham chiếu này khỏi hàng hiển thị: Hex trả lại năm viên ở hàng thứ hai trong fixture năm viên. ArrowPos và ArrowNeg căn về hai đầu đối nhau; fixture bốn hàng phụ kiểm số viên 4/4/3/3, vị trí đầu và Undo. Nội suy và offset vẫn là xấp xỉ, chưa xác nhận parity trên curve cong hay Matrix desktop.
- SquarePinched bỏ hai viên hai đầu hàng chính nhưng vẫn dùng các điểm đó làm tham chiếu. Hàng phụ dịch hai viên đầu về phía hàng chính, với offset cuối khác nhau theo phía như nhánh decompile. Fixture đường thẳng kiểm hàng chính ba viên, hai hàng phụ mỗi phía năm viên, offset và Undo. Độ chính xác trên curve cong và cỡ biến thiên chưa được xác nhận.
- Hàng phụ tính đường kính từ khoảng cách dây cung giữa các tiết diện kề, tỷ số khoảng cách thực tế/nguồn của hàng chính và khe thực tế theo công thức đã đọc trong `CalcGems`; viên chia giữa hai điểm dùng cỡ trung bình. Tham số giao trên curve nguồn được giữ riêng với điểm đặt lệch khi chuyển sang hàng kế. Fixture đường phụ thẳng nghiêng kiểm đường kính theo công thức. Ánh xạ offset và nội suy giữa các tiết diện vẫn xấp xỉ, chưa đối chiếu Matrix với hàng cong hoặc thay đổi cỡ liên tục.
- Liên kết placement có thêm offset tiếp tuyến tùy chọn, mặc định bằng 0 khi đọc dữ liệu cũ. Điều này cho phép lưu viên có điểm gần nhất nằm ở đầu mút curve và giữ vị trí khi Follow. Fixture đường phụ nghiêng có đầu mút trùng giới hạn hàng kiểm offset khác 0 và Follow giữ nguyên transform; chưa xác nhận cách tái tính cả hàng sau khi nguồn thay đổi.
- Với viên xen giữa hai tiết diện, điểm chia theo bán kính và được chiếu lại từng curve theo `GetParamSplit`; offset được nội suy giữa hai tiết diện. Fixture Hex trên một đoạn của hai đường tròn đồng tâm kiểm bán kính, Z Offset và Undo. Chưa kiểm curve 3D tổng quát.
- Panel và CMD hỗ trợ Placement = Culet/Girdle/Table, mặc định Girdle theo constructor Matrix. Shift được tính theo chiều cao của từng viên sau khi chia hàng; fixture kiểm cả ba chế độ, Z Offset và Follow cho hai hàng thẳng. Chưa đối chiếu trực tiếp hình dáng viên Matrix hoặc orientation trên mặt cong.
- Taper Diameter, End Size và Taper Spacing được nối vào panel và CMD. Fixture đường thẳng kiểm hàng chính 2–4 mm, cỡ tính lại ở hàng phụ, khe tăng dần và Undo. Các chế độ chia, curve cong và kết quả so với Matrix vẫn cần kiểm thêm; `Step=` là tùy chọn tương thích LAMYNUS theo bước tâm.
- Mirror chia đôi khoảng đang chọn khi bật và khôi phục khoảng khi tắt; hàng tạo thêm giữ một viên giữa và phản chiếu cỡ. Fixture hai đường thẳng kiểm trường hợp viên giữa không trùng điểm cuối yêu cầu, hai hàng, bật/tắt và Undo. Vị trí phản chiếu hiện tính theo chiều dài cung; Matrix dò khoảng cách giữa các viên, nên curve cong và các chế độ chia chưa được xác nhận tương đương.
- Close reseam đường chính tại Start, tạo hàng khép kín và bổ sung viên xen qua seam cho Hex; fixture hai đường tròn đồng tâm kiểm số viên, điểm bắt đầu 25%, không trùng, tổng chiều dài các khoảng và Follow. Chưa xác nhận seam của Arrow/SquarePinched, các NURBS kín, clearance ở seam hoặc đối chiếu Matrix.
- Viewport có tay nắm Start/End, Size/End Size, Spacing, Row Spacing, Z Offset và Roll dùng cùng tùy chọn của panel; End ẩn khi Close. Fixture egui qua toàn workbench kéo Start, Size và Row Spacing, kiểm preview và Undo; các tay nắm còn lại chưa được kiểm tương tác đầu-cuối trên Multi hay viewport Windows.
- Reset khôi phục các tham số mặc định của Multi và giữ các curve đã chọn. Fixture thay đổi cỡ, pattern, taper, mirror, hướng và offset rồi xóa guide, kiểm Reset trả preview về ban đầu, sau đó Apply/Undo.
- Bộ tìm giao tiết diện xét thêm cực trị có đổi dấu đạo hàm giữa các mẫu, rồi tinh chỉnh tiếp xúc và các giao điểm hai bên cực trị; các biên đoạn polycurve và knot NURBS cũng được thêm vào tập mẫu. Unit test kiểm tiếp xúc và hai giao điểm gần nhau trên đường tròn, cùng giao trên polycurve 256 đoạn ở cả hai chiều. Bộ lấy mẫu vẫn hữu hạn nên chưa bảo đảm mọi cực trị, đặc biệt trên NURBS phức tạp.
- Panel và CMD hỗ trợ Culet = Down/F4/YAxis cùng Flip; YAxis là mặc định theo constructor Matrix. Có thể chọn guide Curve/Point/Surface để xác định hướng; fixture dùng hai hàng thẳng kiểm từng loại guide và Follow, xóa guide sau preview thì Apply từ chối. Surface có Pull: fixture mặt phẳng kiểm vị trí sau chiếu, Z Offset và Follow cả hàng. Orientation và phép chiếu hiện được đánh giá tại trạm trên curve nguồn; Matrix dùng vị trí tạo đá nên chưa xác nhận tương đương khi hàng bị offset, trên mặt cong hoặc mặt trim.
- Row Spacing hiện dịch hàng phụ theo hướng giữa hai curve; offset được biểu diễn trong frame nguồn để Follow giữ vị trí. Fixture Square kiểm hai đường thẳng song song, đường phụ nghiêng theo không gian, Z Offset và Follow. Size Multi mặc định 1,5 mm, Row Spacing 0,1 mm theo constructor đã đọc.
- Start/End mặc định 20%/80%; Spacing mặc định 0,1 mm và dùng làm khe dọc hàng chính. Panel có Spacing, Size Gems và Fixed; `Step=` là cách gọi LAMYNUS cũ theo bước tâm. Spacing âm chỉ được chấp nhận với overlap tường minh và bước tâm dương. Fixture đường thẳng có phần dư phân biệt ba chế độ và kiểm Spacing âm.
- Đây là bước đầu, chưa phải parity Matrix: bộ tìm giao đường cong phi tuyến lấy mẫu hữu hạn và không bảo đảm bắt mọi giao tiếp xúc hoặc nhiều cực trị trong một khoảng; từ chối nếu không tìm thấy giao hoặc curve nằm trong tiết diện. Follow giữ offset tương đối từng curve, chưa chứng minh liên kết lại các hàng khi primary đổi. Bộ chia dùng khoảng cách cung/đường bao chiếu, chưa kiểm clearance tổng quát. Chưa kiểm đường cong 3D, seam của các mẫu khác, thay đổi placement, panel desktop hay đối chiếu Matrix.
- Các curve đều có stamp. Nếu một curve bị xóa sau preview, cả đổi tham số lẫn Apply đều bị từ chối, không tạo đá; không nhận cùng một curve hai lần khi chọn trong phiên. `cargo test -p lamynus-app --no-default-features --test gem_placement -j 2`: 100 kiểm thử đạt; `cargo test -p lamynus-core --test gem_placement -j 2`: 28 kiểm thử đạt ở lượt trước, gồm đọc liên kết cũ và ghi offset mới. Hai fixture kéo tay nắm Start của Advanced và Multi qua workbench đạt; fixture Multi cũng kéo Size.
- Lọc rộng `--lib multi_` từng lỗi ở ca Split do fixture tìm nút Undo trong toolbar thử nghiệm cũ, trong khi workspace dùng Icon History. Đã chuyển fixture sang click Undo/Redo thật của Icon History; ca Split chạy riêng và cả năm ca trong bộ lọc `multi_` đều đạt. Đây chưa phải nghiệm thu toàn bộ giao diện.

## Gem on Curve Advanced — panel từng phần, 2026-11-28

- Panel được đăng ký với dock và dùng các ô hình cho vị trí đầu/cuối, khe, cỡ đầu/cuối, Z Offset và Rotate. Start/End mặc định 20%/80%; cỡ tròn 2 mm, khe 0,2 mm và Taper Diameter tắt theo các giá trị constructor đã đọc. Có ba chế độ Spacing, Size Gems và Fixed; `Step=` giữ lời gọi LAMYNUS cũ theo bước giữa tâm.
- Đã nối hướng F4/Down/Y Axis và point/curve/surface guide, Flip, Pull mặt, Placement, Tilt/Roll và Y/Z offset biến thiên. Preview và Follow lưu cùng khung đặt; stamp ngăn ghi khi guide bị xóa.
- Mirror dùng End làm điểm giữa, đảo thứ tự cỡ/offset và chỉ giữ một viên giữa; khi tắt khôi phục End. Fixture đường thẳng kiểm taper, Follow và Fixed với khoảng dư. Phần đối xứng theo cung chưa chứng minh tương đương thuật toán Matrix tìm khoảng cách 3D, nhất là trên đường cong và qua seam.
- Close dùng curve kín, bắt đầu tại Start và tính một vòng; mapping kết quả trở lại thông số curve nguồn để Follow hoạt động. End bị khóa trong Close, Mirror và Close loại trừ nhau; đường hở bị từ chối. Fixture đường tròn tại Start 25% và polycurve/NURBS bậc một đảo chiều tại Start 12,5% kiểm seam, lưu/mở và Follow. Sửa miền fit theo độ dài của curve sau reseam để tránh bỏ khoảng khép kín do sai lệch số học nhỏ.
- Viewport có tay nắm Start/End, cỡ, khe, offset và góc; End bị ẩn khi Close, và các tay nắm end taper dùng viên giữa khi Mirror bật. Một fixture egui kéo Start qua workbench, kiểm preview, Apply và Undo.
- Copy ghi một hàng và giữ builder mở; Reset giữ curve, khôi phục tham số mặc định và không sửa hàng đã ghi. Fixture kiểm hai hàng Undo/Redo riêng.
- Panel có catalog Cut–Shape và ảnh xem trước tái dùng Gem Loader. Khi đổi Start/End Size, hình và tỉ lệ đá được giữ; fixture kiểm Oval taper từ preview đến commit và Undo, và egui click chọn Oval/cỡ trong catalog.
- Có thể mở lệnh trước rồi chọn curve; preview giữ stamp nguồn và từ chối Apply khi nguồn bị xóa. `cargo test -p lamynus-app --no-default-features --test gem_placement -j 2`: 80 kiểm thử đạt. `cargo test -p lamynus-app --no-default-features --lib -j 2 advanced_`: năm kiểm thử đạt trước thay đổi reseam, gồm mount panel, click catalog và kéo Start qua workbench.
- Bộ chia tái dùng hiện tính theo chiều dài cung và đường bao chiếu trước khi áp định hướng/offset; chưa chứng minh khe thực khi đường cong đổi hướng hoặc sau offset, cũng chưa chứng minh parity thuật toán Matrix. Close chưa kiểm NURBS bậc cao, taper qua seam; các tay nắm khác Start chưa kiểm đầu-cuối cho Advanced. Chưa kiểm thực tế desktop hay đối chiếu Matrix; không coi panel này là nghiệm thu Advanced.

## Gem on Curve — Snap to Corners, 2026-11-28

- Chỗ nối polycurve được xem là góc khi hai tiếp tuyến một phía khác nhau vượt dung sai góc của tài liệu. Các điểm nối lồng nhau được quy về tham số đường ngoài, kể cả chiều đảo; chỗ nối tiếp tuyến không làm dịch viên đá.
- Seam của polycurve kín được xét khi tiếp tuyến hai phía tạo góc và khi seam nằm tại đầu hoặc cuối phạm vi đang chọn; seam trơn không làm dịch viên. Fixture vuông kín xác nhận preview, commit và Undo khi seam ở cuối phạm vi.
- Knot nội tại NURBS cũng là điểm ứng viên; tham số được quy đổi theo miền, chiều đảo và seam trước khi so sánh tiếp tuyến. Fixture NURBS bậc một kiểm góc, knot thẳng, miền khác `[0,1]`, chiều đảo, commit và Undo.
- Sau snap, danh sách khoảng cách cung giữa các tâm được tính lại theo các vị trí mới, gồm cả khoảng khép kín; fixture kiểm từng khoảng đường mở và tổng chu vi đường kín. Khoảng cách cung không phải kiểm chứng khe giữa hai đường bao đá.
- Windows, `CARGO_TARGET_DIR=L:/lamynus-target`, `cargo test -p lamynus-app --no-default-features --test gem_placement -j 2`: 69 kiểm thử đạt. Fixture kiểm nối thẳng, hai góc lồng nhau và chiều đảo, seam góc/trơn, commit và Undo. Một fixture riêng kiểm hàng Sphere sau lưu/mở, sửa F6 và Undo. Public source audit không báo lỗi.
- Tiếp tuyến một phía được lấy gần điểm nối; chưa kiểm NURBS bậc cao, NURBS lồng hoặc đổi seam, clearance sau khi dời viên, desktop/GPU và đối chiếu trực tiếp Matrix9. Object và Browser vẫn chưa triển khai.

## Gem List on Curve — tiến độ 2026-11-27

- Session nhận danh sách GemSpec theo thứ tự từ các viên được chọn, cho phép chọn đường trước hoặc sau khi mở lệnh. Panel có ô hình Cut–Shape, cỡ và các nút đổi thứ tự, xóa, thêm mẫu từ catalog hoặc thêm đá đang chọn. Danh sách rỗng không tạo preview.
- Theo `GemListOnCurveBuilder.UpdateBuilder`, Spacing cộng với hai phần kích thước theo trục X để tìm khoảng cách thẳng giữa tâm các viên. Bộ giải dùng điểm trên đường nguồn và tìm giao đầu tiên theo chiều đã chọn. Position mặc định 50%, Spacing mặc định 0,2 mm theo constructor gốc. Đường kín có thể đi qua mối nối. Còn cần so sánh sai số lấy mẫu và các trục Tilt/Y Offset/Z Offset với Matrix9 chạy thật.
- Windows, MSVC, `CARGO_TARGET_DIR=L:/lamynus-target`, `cargo test -p lamynus-core -p lamynus-app --no-default-features --test gem_placement -j 2`: 24 ca core và 21 ca app đạt. Có kiểm Oval–Baguette trên đường thẳng, cung tròn theo khoảng cách giữa tâm, đổi hướng, qua điểm nối đường kín, đổi thứ tự, hủy và Undo. Chưa kiểm panel bằng desktop, OCCT, các chế độ hướng/nắn, F6 sau lưu mở và các trường hợp đường cong của Matrix9.
- `python tools/public_source_audit.py`: 16.326 tệp, 602 icon binding, không lỗi. `git diff --check` đạt. Đây là bằng chứng từng phần, trạng thái nghiệm thu M05 chưa thay đổi.

## Gem Profile và Gem Guides — tiến độ 2026-11-27

- Gem Profile lấy đường girdle của một viên đã chọn, kể cả viên độc lập.
  Preview và kết quả dùng placement của viên. Width, Height, Tilt, Twist,
  Roll và XYZ Offset chỉnh profile trong hệ tọa độ viên. Chọn viên sau khi
  mở lệnh và Reset cũng được nối vào session.
- Gem Guides nhận một hoặc nhiều viên độc lập, tạo đường bezel profile và
  cung cấp overlay Culet, North và kích thước. Điểm nguồn được kiểm lại trước
  khi Apply. Hình profile được tạo từ đường bao LAMYNUS và hiện là polycurve.
- `cargo test -p lamynus-app --no-default-features --test gem_placement -j 2`
  đạt 24 ca trên Windows MSVC. Ca mới kiểm viên Oval xoay, kích thước profile,
  chọn sau khi mở lệnh, tùy chọn guides, Apply và Undo.
- Chưa đối chiếu runtime Matrix9 hoặc kiểm UI desktop. Profile Placer, Edit,
  tay nắm viewport, chế độ Offset/Scale, thông tin trọng lượng, prong points
  và các đường prong vẫn còn mở. F6 macro guides và overlay tồn tại sau khi
  đóng lệnh cũng chưa hoàn thiện.

## Phạm vi triển khai

| Lệnh | Đường xử lý và hình học |
| --- | --- |
| Gem Loader | Menu, CMD và F6 dùng phiên đặt đá của Controller. F4 là gốc thế giới khi không có điểm hay đá đích. Phiên nhận nhiều điểm trong viewport hoặc CMD, hỗ trợ Undo của điểm, Percentage, mẫu từ kho Gem Styles và chuyển sang Gem on Surface. Apply dồn các điểm vào một giao dịch. Thay đá giữ định danh, vị trí và hướng của đối tượng trong các trường hợp hỗ trợ. |
| Gem on Curve | Chọn đường trước hoặc sau khi mở lệnh. Tham số Start/End biểu diễn phần trăm chiều dài cung. Spacing là khe dọc theo đường giữa các biên girdle chiếu lên khung đặt đá. Step nhận bước tâm rõ ràng. Ba cách chia Spacing, Size Gems và Fixed chia lại hàng theo quy tắc tương ứng. Tay nắm Start/End dùng cùng bộ tham số với CMD. Recipe của hàng lưu nguồn và tham số để F6 sửa sau khi mở lại tệp. Đá còn lại giữ ID theo thứ tự hàng. |
| Gem on Surface | `gvOrientGems` vào phiên đặt đá trên mặt. Điểm hover và click dùng tia từ camera, UV của bề mặt NURBS nguồn, biên trim và pháp tuyến có hướng. Click giữ đá trong preview cho đến Apply, trừ Copy=No kết thúc tại lần đặt đầu. Có chế độ Grid và U/V khi yêu cầu. Phiên kiểm lại dấu nguồn trước khi ghi. |

## Đối chiếu Matrix9

Manual Matrix 8 Book 2 tr. 176–177, 177–181, 208–209 mô tả ba lệnh. Bản cài Matrix9 có menu Gems ở các vị trí 1, 2, 11 và gọi `_gvBuilderGemLoader`, `_gvGemOnCrv`, `_gvOrientGems` từ F6. Form VB6 và định nghĩa Ghidra được đối chiếu theo địa chỉ.

| Thành phần VB6 | Thủ tục | VA Ghidra | Phạm vi bằng chứng |
| --- | --- | --- | --- |
| frmICBuilderGemLoader | Form_Load | `0175F0F0` | Cấu hình Builder Gem Loader. |
| frmICBuilderGemOnCrv | Proc_97_15_16FD1E0 | `016FD1E0` | Nhánh gọi Gem on Curve và macro Browser. |
| frmICBuilderGemOnSurface | ctrInSurface_UnknownEvent_B | `016C3250` | Sự kiện nhận mặt và gọi `_gvOrientGems`. |

Đọc 57 tệp 3DM cục bộ trong `Library/ICGems`. Mỗi tệp chứa một B-rep. Có 22 Diamond, 14 Simple, 11 Gem, 9 Cabochon và 1 Pearl. Tám Diamond và mẫu Pearl dùng đơn vị None. So sánh 29 tổ hợp mà thư viện LAMYNUS dựng được sau khi cấp cùng kích thước bao, sắp lại XY theo chiều dài và chiều rộng, và lấy trung bình XY cho mẫu ghi là tròn. Cả 29 thân LAMYNUS kín. Sai lệch kích thước bao lớn nhất là 1,8 × 10⁻¹⁵ theo số đo đã chuẩn hóa. Cao độ hai đầu theo Z lệch tới khoảng 0,934 đơn vị trên mẫu nguồn. So sánh này kiểm kích thước bao và mốc Z, chưa đo đồng dạng toàn bộ đường bao, mặt table hay topology facet. Các mẫu thương mại nằm ở thư viện cục bộ. LAMYNUS dựng và phân phối tài sản của dự án.

Kiểm tra tiếp metadata RhinoScript trong 57 tệp xác nhận có 1.476 cặp kích thước preset. COM GetGemSizeList đọc các cặp này theo kiểu cắt và dáng đá. [Đối chiếu cấu trúc và số lượng](2026-11-22-matrix9-gem-catalog.md).


## Wireframe Round Diamond

- Mã RhinoCommon của Rhino5 và bản decompile cục bộ xác nhận `DisplayPipeline.DrawBrepWires` chuyển B-rep và `wireDensity` vào wrapper `CRhinoDisplayPipeline_DrawBrep` (RVA `0x44E70` của `rhcommon_c.dll`), rồi đến `CRhinoDisplayPipeline::DrawBrep` (RVA `0x4D33D0` của `Rhino.exe`). `DrawMeshWires` dùng API khác. `ON_3dmObjectAttributes::m_wire_density` phân biệt cạnh biên với đường đẳng tham số theo nút và mật độ nội bộ. Kiểm đọc `Library/ICGems/Diamond/Round.3dm` cục bộ cho thấy `WireDensity = 1`, 127 mặt B-rep và 286 cạnh. Lượt nhập tệp đối chiếu giữ nguyên nguồn riêng vì có userdata thương mại. Số đếm và mật độ được đo trực tiếp bằng bộ đọc 3DM. [Mã RhinoCommon 5](https://github.com/mcneel/rhinocommon/blob/master/dotnet/rhino/rhinosdkdisplaypipeline.cs#L1080-L1117) · [Tài liệu API](https://developer.rhino3d.com/api/rhinocommon/rhino.display.displaypipeline/drawbrepwires)
- Bản LAMYNUS trước sửa tạo đường bao 16 đoạn và chia mặt bàn thành quạt tam giác. Chuyển sang OCCT từng tam giác làm đường chéo mặt bàn trở thành cạnh B-rep. Bản mới sinh thân Round Diamond đối xứng tám hướng từ các mặt cắt do LAMYNUS dựng, với đai 32 đoạn và 89 mặt nguồn. Mặt bàn bát giác là một mặt B-rep. Preview và mesh bỏ các đường chéo dùng để biểu diễn mặt bàn, trong khi các cạnh B-rep đến từ chính mặt nguồn. Giữ logic hình học trong Rust. C++ chỉ nhận các vòng cạnh phẳng và dùng lại phép may vỏ OCCT thành khối kín. Lưới CPlane tiếp tục có bước phụ 1 mm, vạch chính 5 mm và biên ±20 mm.
- Dựng trên `L:/lamynus-target` với `-j 2`. Có 98 ca đạt trong `gem_panel` (28), placement app (21), `gem_assets` (24), placement core (22) và `gem_brep` (3). Kiểm ba cỡ Ø1,00, Ø3,10 và Ø11,20 mm đều có tám cạnh thật ở mặt bàn trên cả hai đường hiển thị. Kiểm thêm thể tích B-rep theo mesh, từ chối mesh mở, F4, preview, Apply và Undo.
- Ảnh Windows góc Top của viên LAMYNUS Ø3,10 mm cho thấy chùm đường chéo một phía đã biến mất. So với ảnh Matrix9 được cung cấp, đai LAMYNUS vẫn chia đoạn khác và các đường đẳng tham số còn phụ thuộc cách tham số hóa mặt. Bản dựng chụp sau sửa có SHA-256 `275b31f592a80803ea17b7607dbf3733a788b86fb6c618b4636202fa66d875a3`. [LAMYNUS trước sửa](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/round-wireframe/lamynus-before.jpg) · [LAMYNUS sau sửa](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/round-wireframe/lamynus-after.jpg)

## Kiểm chứng Windows

- Dùng Cargo target `L:/lamynus-target` và `-j 2` với cấu hình sản phẩm OCCT. Bốn bộ `gem_panel`, `gem_placement` cấp app, `gem_assets` và `gem_placement` cấp core lần lượt đạt 25, 19, 21 và 22 ca trong lượt tích hợp. Lượt app placement cuối đạt 20 ca sau khi bổ sung replay viewport. Ca app gồm Loader với CPlane đã dời, macro đặt hàng, sửa F6 sau lưu/mở `.lamx`, hai tia đặt cùng vị trí trên mặt có lỗ trim và Undo cả lượt.
- Hai cửa sổ Windows riêng dùng profile standalone và profile bật add-on Matrix. Mỗi profile chạy một Loader qua feature ID, Gem on Curve qua macro có dấu gạch dưới, sửa hàng bằng action F6 và Gem on Surface qua `_gvOrientGems _Grid=2`. Mỗi Loader thêm 1 thân, hàng Curve từ 6 còn 4 thân sau sửa, Grid thêm 4 thân. Các lần tạo tăng đúng một mục Undo. Receipt đi qua cầu nối của cửa sổ đang chạy. [Standalone](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/profile-standalone/coverage.json) · [Matrix](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/profile-matrix/coverage.json)
- Replay egui chọn mặt NURBS trong viewport, bấm đặt một viên, xác nhận chưa có đá trong document trước Enter rồi so tọa độ sau commit với giao điểm tia camera và mặt phẳng. Ca replay kiểm widget và đường gọi hình học.
- Cargo check chạy thành công khi tắt feature mặc định. Lệnh audit nguồn công khai trả 0 lỗi. Công cụ giữ artifact tìm thấy 0 run cũ đủ điều kiện xóa.

## Giao diện Builder

- Gem Loader mở lưới Gem Shape từ nút đầu nhóm Gems. Mũi tên và danh sách đổi giữa Diamond, Simple, Gem, Cabochon và Pearl. Chọn hình mở trang Size và cập nhật preview. Ô hình lấy đường bao từ hình học LAMYNUS. Bảng giữ Length, Width, Depth, Percentage và Keep Original Size. Pearl tròn có hai vòm đối xứng. Đường bao Cushion, Pear và Marquise được sửa ở bộ sinh hình.
- Gem on Curve có chọn đường, các nút chọn tham số, chế độ chia hàng, taper và hướng culet. Gem on Surface có chọn mặt, đường dẫn và đá, các nút chọn thông số cùng Copy, Snap, Flip, Start và Reset. LAMYNUS-GEM-002 và LAMYNUS-GEM-011 mở Builder từ nhóm Gems. Hai lệnh dùng dịch vụ Rust khi có hoặc không có add-on.
- Tạo nhiều viên B-rep trong một lần Apply cấp nguồn và định danh riêng cho từng viên. Undo và Redo dành cho cả lượt.
- Windows standalone: bấm menu Gems rồi Gem Loader, đổi qua cả năm kiểu cắt, chọn Round trong Pearl, chọn 8 mm và Apply. Cửa sổ ghi đúng một thân B-rep Round Pearl tại gốc thế giới và một mục Undo. Bấm trực tiếp biểu tượng Curve và Surface đều mở bảng Builder. [Video Loader](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/gallery-video/LAMYNUS-Gem-Loader.mp4) · [Ảnh bảng chọn](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/gallery-video/LAMYNUS-Gem-Loader.png) · [Trạng thái sau Apply](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/gallery-video/pearl-desktop-state.json).
- Clip Windows standalone ghi ba lượt trên cùng cảnh mẫu. Gem Loader chọn Oval Diamond 6 × 4 mm trên trang cỡ và đặt tại F4. Gem on Curve hiện Builder và rải 9 viên cỡ 3,50 mm với khe 0,65 mm khi điều khiển qua cầu nối của ứng dụng. Gem on Surface chọn mặt NURBS nghiêng bằng chuột rồi bấm đặt 4 viên Oval với góc 20°. Trạng thái cuối có 14 viên, 2 đối tượng nguồn và 3 lượt Undo. [Clip thao tác](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/combined-video/Lamynus-Gem-Loader-Curve-Surface.mp4) · [Trạng thái cuối](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/combined-video/video-result.json).


- Lượt kiểm tra giao diện và catalog đạt 119 ca Rust trong bảy bộ, gồm Loader, Curve, Surface, asset, edit và định tuyến menu khi bật hoặc tắt add-on. Bản không bật feature mặc định qua cargo check. Audit nguồn công khai trả 0 lỗi.

## Ô hình trong bảng đặt đá

- Gem on Curve dùng nút hình Curve để chọn đường nguồn và ô minh họa cho Start, End, Spacing, Z Offset, Roll, Start Size và End Size khi bật taper. Gem on Surface dùng nút hình Surface để chọn mặt và ô minh họa cho Angle, Offset, Scale và Spacing. Hình đá, nguồn và mũi tên do LAMYNUS vẽ. Ô hiện hành giữ viền sáng và chọn thanh giá trị ngay bên dưới khi đổi vị trí bảng.
- Windows standalone ở 100% DPI. Mở cả hai lệnh qua menu Gems và dùng nút hình để chọn nguồn. Curve đổi khe từ 0,20 lên 0,75 mm ở dock phải, preview đổi từ 22 còn 16 viên và Apply ghi cả hàng. Surface giữ ô Offset khi thả nổi, nhận 0,4 mm và đặt một viên trên mặt nghiêng. Sau Apply tài liệu có 19 đối tượng và hai bước Undo. Undo gỡ lượt Surface. [Curve dock trái](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/curve-left.jpg) · [Curve dock phải](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/curve-right.jpg) · [Curve dạng nổi](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/curve-floating.jpg) · [Surface dock trái](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/surface-left.jpg) · [Surface dạng nổi](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/surface-floating.jpg) · [Trạng thái sau Apply](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/placement-graphics/desktop-applied.json).
- Dựng target `L:/lamynus-target` với `cargo test -j 2 -p lamynus-app --test gem_placement`. Hai cửa sổ đang mở giữ executable chính nên chạy trực tiếp test binary vừa liên kết, cùng DLL từ thư mục debug. Cả 21 ca đạt, gồm giữ nguồn và preview của cả hai bảng ở dock trái, phải và nổi tại 100%, 125%, 150% qua egui, cùng Apply, Undo và Cancel. Desktop chạy executable song song có SHA-256 `d007f004dbffc18e811e064c81e1a0f7bab14b231a2a1623b48c6c75d6e20f2d`.
- Clip 54 giây trên cùng bản dựng và một profile Windows riêng. Kéo tiêu đề Gem Loader trái → phải → trái → nổi, giữ preview trong suốt các lượt thả. Chọn Oval 6 × 4 mm và Apply tại F4. Curve chọn nguồn và chỉnh bằng các ô hình, ghi 9 viên cỡ 3,50 mm với khe 0,65 mm. Surface chọn mặt qua ô hình, chỉnh Scale thành 4,40 mm rồi bấm bốn vị trí trên mặt nghiêng. Trạng thái cuối có 14 viên, hai nguồn và ba mục Undo. [Clip kéo dock và đặt đá](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/docking-video/Lamynus-Gem-Dock-Curve-Surface.mp4) · [Khung kiểm tra](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/docking-video/review.jpg) · [Trạng thái cuối](../../build/standalone-validation/ui-artifacts/2026-11-22-gems/docking-video/final-state.json).

## Còn mở

- Gem on Curve còn Object và Browser. Tay nắm viewport hiện có cho hai đầu hàng. Cần kiểm các tay nắm còn lại, clearance trong không gian 3D trên đường cong gắt và thao tác Style cho cấu hình cả hàng.
- Gem on Surface dùng NURBS và NURBS có trim. Cần hỗ trợ chọn và lưu nhận dạng từng mặt trong B-rep nhiều mặt, kiểm nghiệm trên mặt cong có trim, hai mức hiển thị, phím tắt và thao tác chuột trong profile bật add-on Matrix.
- Thư viện LAMYNUS còn thiếu một số biến thể dáng riêng của Matrix9. Nghiệm thu M05-UI cho cả ba lệnh còn mở.
## Thay đổi đang chờ lượt test tổng thể

`RefreshGemPlacementLinks` đã được nối để dựng lại viên liên kết mặt NURBS hoặc
mặt canonical B-rep theo UV, Angle, Flip và Offset đã lưu; preview được đưa vào
danh sách station hiển thị và Apply kiểm stamp nguồn/viên. Thiếu mặt, UV hoặc
frame không khôi phục được sẽ được đánh dấu conflict thay vì thay vị trí. Link
đời cũ thiếu frame có thể được nâng cấp khi revision nguồn chưa đổi và frame
suy ra khớp toàn bộ tư thế viên trong dung sai. Có fixture mới cho mặt phẳng
đã xoay/dịch, nguồn đổi sau preview, link cũ và một mặt B-rep. **Chưa chạy các
fixture này hoặc xác nhận preview GPU/desktop**; đây là mã đang chờ lượt test
theo yêu cầu, không phải bằng chứng lệnh đã đạt. NativeBrep, link cũ không đủ
căn cứ khôi phục và round-trip B-rep còn mở.

Gem Splop hiện dựng và lưu frame tương đối với UV mặt từ đúng tư thế preview;
nếu không thể tái dựng frame hoặc điểm nằm ngoài trim thì giữ vị trí viên và
báo conflict. Fixture Splop được bổ sung để kiểm lưu frame, dời mặt và refresh,
nhưng **chưa chạy**. Chưa chứng nhận các mặt cong, desktop hoặc tương đương Matrix9.

Gem Flow sang mặt hiện không dùng UV mặt cũ thay cho UV đích khi phép chiếu
thất bại. Nếu frame trên mặt đích tái dựng được tư thế đã flow thì ghi Angle và
Flip; nếu không, vẫn giữ kết quả flow nhưng đánh dấu liên kết conflict. Fixture
flow hai mặt phẳng đã bổ sung refresh sau dời mặt và Undo, **chưa chạy**; chưa
chứng nhận flow lên mặt cong, trim, desktop hay tương đương Matrix9.

Flow và Splop đã bổ sung stamp viên và nguồn/đích được dùng để dựng preview;
Apply từ chối nếu một input thay đổi sau preview. Fixture mới bao gồm dời viên,
mặt nguồn và mặt đích, **chưa chạy** theo yêu cầu để dành lượt test tổng thể.

Splop đã nhận cả viên độc lập chưa có placement link, chọn sẵn hoặc chọn sau khi
gọi lệnh, và chọn mặt NURBS sau khi gọi lệnh; panel có ô chọn đá/mặt. Với một
viên, có code rê chuột preview và bấm điểm trên mặt NURBS qua tia viewport và
trim. Copy mặc định bật, có lựa chọn trong panel/CMD: các lần bấm được gom để
tạo bản sao có định danh và link riêng trong một transaction; Copy tắt di
chuyển viên nguồn tới điểm cuối. Có code chọn mặt canonical B-rep bằng witness,
bấm trên mặt và lưu face ID/UV. Preview vẽ cầu tham chiếu ước lượng theo kích
thước viên và hướng X lấy từ tư thế nguồn khi chọn một viên. Các fixture mới
**chưa chạy**. Có điều khiển bán kính nguồn/đích trong CMD/panel; tỉ lệ được
áp vào spec/preview và hình học mesh, carat theo lập phương tỉ lệ. Instance có
một gem member được tạo definition mới với member placement đã scale, giữ
definition dùng chung ban đầu; definition có nhiều gem member bị từ chối.
Có ô/CMD nhập offset tâm cầu theo ba trục viên nguồn và tay nắm viewport cho
tâm, bán kính nguồn và bán kính đích; nút chọn tâm dùng object snap 3D khi có
điểm hợp lệ, hoặc CPlane khi không bắt điểm, link mặt giữ offset để refresh.
Với instance chưa có gem record ở cấp đối tượng, code dùng ID của instance
cho record và link mới; fixture Copy=No cũng chờ test. Fixture instance, tâm cầu,
osnap và tay nắm **chưa chạy**. Đã xác định thêm đường gọi Rhino Splop và
cấu trúc biến dạng UV theo ghi chú phân tích nội bộ.
Rigid=No đã nối bước đầu cho mesh hoặc instance một mesh member trên mặt NURBS:
với trim polygon, kiểm topology, đỉnh, cạnh và lỗ nằm trọn trong face;
tiếp xúc mơ hồ và seam bị từ chối. Preview khi rê, sau chọn điểm và Apply dùng
cùng phép biến dạng. Dữ liệu lưu kèm mesh nguồn, thông số và dấu kiểm mesh/placement;
Refresh có code dựng lại từ nguồn này, và báo conflict nếu dữ liệu thiếu hoặc đầu ra
đã bị sửa. Flow sang mặt NURBS có code dựng lại từ cùng dữ liệu nguồn,
và từ chối cập nhật nếu replay thất bại. Fixture replay, Flow và lưu/mở
**chưa chạy**; chưa có bằng chứng kiểm thử end-to-end cho replay. Chưa nghiệm thu trim đảo, dấu/scale so Rhino, NativeBrep và desktop.
Đã nối pháp tuyến trim đảo cho cả Rigid=Yes/No; fixture preview/Apply/Undo
được viết nhưng **chưa chạy**.
Đã nối API OCCT đọc theo lô đạo hàm UV/normal và kiểm tra tam giác UV với
đường trim gốc của mặt B-rep vào Rigid=No. API kiểm tra đỉnh, giao cạnh với
biên và biên nằm trong tam giác, có giới hạn công việc. Code mở rộng phép kiểm tra sang các biểu đồ UV kề nhau trên mặt tuần hoàn đủ
một chu kỳ, cho phép qua seam và vẫn kiểm các bản sao của biên và lỗ trim.
Cạnh suy biến có pcurve cũng được kiểm như biên UV; nếu thiếu pcurve thì từ chối.
Fixture seam, lỗ gần seam và cực mặt cầu chưa chạy. Fixture kernel và controller **chưa chạy**; chưa nghiệm thu topology
phức tạp, dung sai, đối chiếu Rhino hoặc desktop.

# Gem Guides — Offset và Scale (2026-11-28)

Gem Guides có điều khiển Offset theo mm và Scale theo phần trăm cho đường
bezel profile. Preview và Apply dùng cùng đường đã biến đổi theo hệ tọa độ
của viên đá; Reset trả về Offset 0. Offset hiện xử lý đường bao lồi dạng
polyline bằng giao các cạnh offset và từ chối đường lõm hoặc offset làm sụp
cạnh. Chưa chứng minh tương đương Matrix9 với đường cong chính xác, góc nối,
đường lõm hoặc prong guides. Các tùy chọn không áp dụng cho Profile/Guides
được từ chối thay vì nhận rồi bỏ qua.

`cargo test -p lamynus-app --no-default-features --test gem_placement -j 2`
đạt 25 ca trước thay đổi tối ưu kiểm tra offset; sau thay đổi đó hai ca
Gem Guides được chạy lại và đạt, gồm kiểm kích thước preview, từ chối đầu
vào không hợp lệ, Reset, Apply và Undo. Public source audit không báo lỗi.
Chưa kiểm desktop, viewport thực hay đối chiếu kết quả với Matrix9.


# Lượt test nhóm Gems sau Splop (2026-11-28)

Bộ ứng dụng Gem Placement đạt 140/140 sau khi sửa fixture B-rep và chạy lại;
ca integration mới cho Splop biến dạng, Refresh, Flow, conflict và Undo đạt riêng.
Bộ trim OCCT đạt 13/13 sau khi sửa lỗi seam; Gem Edits đạt 13/13, Pavé đạt
40/40 và Positioner đạt 4 ca lọc. Bộ core Placement/Pavé/Edits đạt 62 ca.
Unit test ứng dụng chưa biên dịch do các fixture B-rep khác; đây không phải
nghiệm thu desktop hoặc đối chiếu Matrix9. Chi tiết và log: [lượt test nhóm](2026-11-28-gem-command-batch.md).


# Object on Curve — nguồn NURBS bậc cao (2026-11-28)

Trong cấu hình OCCT, các curve không periodic/seam, kể cả NURBS bậc cao và
polycurve gồm các đoạn được hỗ trợ, được đo bounds từ hình học nguồn sau
placement thay vì đỉnh lưới hiển thị. OCCT `AddOptimal` cung cấp bounds nguồn;
đây không phải chứng nhận sai số cho mọi NURBS. Hai fixture kernel kiểm cực trị
giữa miền của NURBS bậc hai qua affine và cung tròn hữu tỉ có miền cắt; cả
hai đạt. Bộ integration Object on Curve đạt 6/6, gồm preview kích thước nguồn,
Apply và Undo của NURBS bậc hai. Log `L:/lamynus-curve-bounds-kernel-final-20261128.log`
và `L:/lamynus-object-curve-bounds-20261128.log`. NURBS periodic/seam, instance chứa các loại hình học chưa hỗ trợ,
cấu hình không OCCT, kiểm desktop và đối chiếu Matrix vẫn mở.


# Object on Curve — block lồng nhau (2026-11-28)

Block có các thành viên Point, Mesh và Curve được đo theo hình học nguồn sau
khi hợp nhất phép biến đổi của từng cấp. NURBS bậc cao được hỗ trợ khi bật
OCCT; nếu một thành viên không được hỗ trợ thì toàn block tiếp tục dùng dữ liệu
hiển thị. Test integration block lồng nhau với NURBS bậc hai, preview, Apply và
Undo đạt 1/1; `cargo check -p lamynus-app --no-default-features -j 2` và public
source audit đạt. Chưa kiểm block có B-rep/surface, periodic/seam, thay đổi
definition sau preview, desktop hoặc đối chiếu Matrix9.


# Object on Curve — B-rep trong block (2026-11-28)

Cấu hình OCCT đo B-rep canonical trong block từ nguồn, hợp nhất placement từng
cấp. Với trục X thẳng hàng, cực trị nguồn được biến đổi trực tiếp để tránh sai
số do GTransform xấp xỉ mặt giải tích. Hai fixture integration block lồng nhau
(curve và cầu B-rep) đạt; fixture cầu kiểm hai độ mịn, preview, Apply và Undo.
cargo check -p lamynus-app --no-default-features -j 2 và public source audit đạt.
Sau đó, đường đo X cho B-rep canonical trực tiếp và trong block được thay bằng
phép quay cứng hướng đo, rồi áp dụng độ lớn và dịch chuyển của hàng affine;
không dùng GTransform để biến dạng mặt. Test kernel kiểm cầu và hộp qua shear,
phản chiếu và đổi trục; 1/1 đạt. Bốn ca integration Object on Curve đạt, gồm
block cầu bị shear và Apply/Undo. `AddOptimal` là cận OCCT, chưa chứng nhận
sai số toàn cục cho mọi B-rep. Surface, freshness khi definition thay đổi,
desktop và đối chiếu Matrix còn mở.

NativeBrep trực tiếp hoặc trong block nay được chuyển tạm từ payload 3DM sang
nguồn OCCT với giới hạn và đặt trước bộ nhớ, rồi đo theo cùng hướng X. Fixture
block cầu NativeBrep bị shear đã kiểm preview, Apply và Undo; đây chưa chứng
nhận mọi file 3DM, topology hoặc roundtrip archive. Surface trong block,
freshness definition, viewport desktop và đối chiếu Matrix vẫn mở.

## Gem Guides: dấu hiển thị và macro F6 (2026-11-28)

- Các dấu Culet, North và Information được giữ theo từng viên trong phiên tài liệu sau Apply; mở lại Gem Guides khôi phục trạng thái tương ứng. Dấu được lấy theo vị trí hiện tại của viên và chỉ hiển thị khi nguồn còn tồn tại và quyền hiển thị hiệu dụng cho phép; kiểm thử logic ẩn/hiện layer đã đạt.
- Macro F6 `_gvGemGuides _Information=_On _Enter` bật thông tin mà không tự tạo thêm profile; bật profile rõ ràng vẫn tạo đường và Undo được.
- Kiểm thử tự động: toàn bộ `gem_placement` 145/145 đạt, gồm các kiểm thử Gem Guides và macro F6; public source audit không có lỗi. Đây là kiểm thử logic, chưa xác nhận giao diện thực tế sau thay đổi này.
- Cần tiếp tục đối chiếu giá trị và mặc định với Matrix9; trạng thái dấu hiện chỉ tồn tại trong phiên và chưa được kiểm chứng sau lưu/mở bản vẽ. Không xem đây là nghiệm thu hoàn chỉnh Gem Guides.


# Object on Curve — Browser import staging (2026-11-28)

The object catalog can now prepare a selected 3DM with the isolated native
importer as a private, budget-accounted transaction candidate. It checks the
selection metadata before and after import, identifies imported root objects,
and dropping the candidate leaves the live document and history unchanged.
The `object_library` integration suite passed 3/3 with the local `Box Link`
sample, including a stale selection refusal. This is staging infrastructure:
Browser remains disabled until candidate rendering, selection, atomic Apply,
persistent source data and edit-after-reopen are implemented and tested.
No Matrix sample is bundled.


The staged candidate can also build a private, accounted render scene. The
`object_library` suite passed 3/3 with the local 3DM sample, checking visible
scene objects, unchanged live document, released CPU-cache reservation on drop,
and refusal after the document epoch changes. This provides render data only;
it is not yet connected to an on-screen Browser or curve-station preview.


Staged Browser scene occurrences now expose per-station transforms using the
same composition as the existing Object on Curve preview. The local 3DM
integration test checks transformed coordinates, scaling, invalid width and
private-scene lifetime; all 3 catalog tests passed. Eight existing Object on
Curve integration tests passed. The targeted egui `--lib` test could not run:
the lib-test target fails compilation with 315 errors, beginning with missing
`CanonicalBrep::display_liveness` in `gpu_viewport.rs`; it is not a passing
GUI regression. Browser still lacks its UI, Apply and reopen/edit flow.


A subsequent `--no-default-features` egui run compiled without the older
OCCT-only fixtures. It first exposed a Splop snap test that had not set the
viewport/camera witness required by current snap validation. After the fixture
was updated to model the hovered viewport, all 18 `ui::gem::preview_tests`
passed, including the existing Object on Curve preview. This does not repair
the default-feature lib-test compilation failure or validate a desktop window.


# Object Browser window (2026-11-28)

The previously disabled Browser button opens a directory window for user-owned
3DM files. Selecting a file imports it privately and displays a bounded wire
projection; closing it releases the preview, and the builder Apply button is
disabled while the window is open. The window explicitly says placement is not
yet available. The no-OCCT egui preview suite passed 19/19, including a window
smoke fixture; it does not exercise a real file selection or desktop pointer.
Actual station preview, atomic Apply and editing after reopen remain open.


The Browser candidate is now drawn at the current curve stations while its
window is open, using the same occurrence transforms as Object on Curve. Its
width is measured from display vertices, so this is explicitly approximate
and must not be used as evidence for final CAD dimensions. The window reports
when display width is unavailable. The no-OCCT egui preview suite passed 19/19
and the native/local-sample object library suite passed 3/3, including sampled
width and transform checks. These tests do not yet exercise the Browser's
curve preview as a real desktop pointer interaction. Apply and persistence
remain unavailable.


Browser placement width now uses the same source measurement as Object on
Curve for supported lines, arcs, degree-one and supported higher-order NURBS,
meshes, B-reps and nested instances. When any source leaf cannot be measured,
the whole candidate uses display samples and the window labels that fallback.
The local Box Link fixture confirms source measurement is selected; the library
suite passed 3/3 and the existing Object on Curve measurement/replay suite
passed 8/8. These checks do not establish general OCCT geometric accuracy or
cover every source type. Browser Apply and persistence remain unavailable.


# Browser atomic import groundwork (2026-11-28)

The import capture can prepare a native import together with dependent inserted
entities in one transaction. Native preparation exposes the immutable imported
roots for planning, while the existing source/cancellation guards and B-rep
representation handoff remain in place. The 14 import-capture tests passed,
including one-step Undo/Redo and late cancellation. The object-library suite
passed 3/3, including import and dependent copy of the local Box Link 3DM with
one Undo. This is not yet wired to Browser Apply: curve-row recipes, linked
source identity, save/reopen editing and desktop interaction remain open.


# Browser row prototype and save performance (2026-11-28)

A controller-level prototype imports the selected source and inserts a linked
curve row in one transaction, rechecking source hash and session stamps. With
two copies of the local Box Link sample, the test passed Apply, one-step Undo,
save/reopen, Edit Gem on Curve and Undo using pinned BRep workers. It took
89.72 seconds in a debug build; an 18-station diagnostic was stopped after
several minutes. The Browser UI still keeps placement disabled while larger
rows, resource admission and desktop behavior are investigated.

Tracing found that archive JSON preflight repeatedly increased the pending
memory reservation by tiny increments and sampled the system for every increase.
The document decode path now admits bounded blocks (falling back to the exact
request near a limit), still checking cancellation. This removed the apparent
stall in preflight, but several native display restores and verifications still
contribute substantially to total time. The archive lib tests passed 9/9; the
full archive suite did not compile because the `project_codec_acceptance` test
has outdated `Brep`/`CanonicalBrep` fixture types.


Browser now exposes `Apply to curve` when source bounds are available. It
reimports the selected file into one transaction with the row, rechecks the
source hash, selection metadata, imported root count and session stamps, and
retains source objects for subsequent row edits. Output and recipe allocation
is admitted before construction. The no-OCCT egui preview suite passed 19/19.
The pinned-worker local Box Link test passed a two-station Apply, stale-file
refusal, Undo, save/reopen and row edit/Undo in 90.57 seconds in debug. The
button and viewport have not yet been exercised with a real desktop pointer;
larger-row performance, all library source types and Matrix parity remain open.


# Shared native BRep restoration (2026-11-28)

During v7 mixed-document restoration, byte-identical native BRep payloads are
now interned in the private decoded candidate after SHA-256 and full-byte
comparison. Restoration builds one display per shared source, with the map
scratch charged and cancellation checked during hashing. Document values remain
unchanged. Archive lib tests passed 10/10, including identical/non-identical
payloads and cancellation. On the same local Box Link test, two stations took
33.39 seconds versus 90.57 seconds before this change; an 18-station row
passed Apply, save/reopen, Edit and Undo in 43.21 seconds. A repeated 18-station
run with an extra independent restore asserted fewer native displays than
outputs and passed in 52.61 seconds. Times are debug-build fixture timings,
not desktop benchmarks; other source types and the real UI remain unverified.


# Non-rigid Splop on a cylinder seam (2026-11-28)

A cylinder fixture exposed rejection of a clicked point exactly on the face's
seam: OCCT reports the closest support as an edge rather than face interior.
Point-frame resolution now accepts an edge only if it is a closed seam of a
full-period chart, its pcurve evaluates on that seam, and the parameter is away
from its endpoints. Other trim edges and ambiguous closest solutions remain
rejected. The new fixture passes deformation across the cylinder seam and
rejects a placement crossing the cap boundary without mutating the document.
The Splop-filtered controller suite passed 16 tests (one pinned-worker case
ignored in this run); trimmed-face kernel tests passed 13/13. This does not
cover every periodic topology, degenerate seam vertex, non-rigid save/reopen
or desktop interaction.


The cylinder seam fixture was extended to Refresh the non-rigid result and
verify identical geometry, placement and active link, followed by Undo. A
separate pinned-worker fixture saved and reopened that result, then refreshed
and undid it while preserving geometry and placement. Both passed. This covers
one cylinder seam, not other periodic surfaces, degenerate vertices, NativeBrep
or desktop interaction.


A second non-rigid Splop fixture exercises a spherical B-rep at its equatorial
seam. It verifies that vertices span both sides and retain their original
height relative to the radius, Refresh reproduces geometry and placement, and
a near-pole placement crossing the parameter boundary is rejected without
changing the document. This fixture passed with OCCT. It does not establish
behavior exactly at a degenerate pole, for all curved/trimmed surfaces, after
save/reopen, or through the Windows viewport.
# Object Browser dock host (2026-11-28)

The dock-host integration path was exercised with actual egui pointer and text
events: open Browser from Gem on Curve, dock right and float, enter the local
Matrix LinksEtc directory, select Box Link, then Apply to curve and Undo. The
document is unchanged before Apply and restored by Undo. The ignored fixture
`docked_browser_selects_and_applies_local_object` passed explicitly with
`test-fixtures`, OCCT and locally pinned native workers; the ordinary
`object_library` suite passed one test and ignored four fixture-dependent tests.
The Matrix sample is used locally only and is not distributed. These are
synthetic egui events, not a Windows desktop, GPU, actual drag gesture, profile
restart, exhaustive model import or Matrix parity test. Import remains
synchronous; this result does not establish interactive latency.

The same fixture now copies the local sample to a temporary directory, changes
the copy after selection, and checks that Apply reports `stale object library
file` without modifying the document. Reloading the folder and selecting the
restored file permits Apply and Undo. The UI routes Browser import, folder and
Apply failures through the shared status/transcript feedback; the previous
controller warning could be dropped when there was no generic command session.
The fixture passed with the native workers (`L:/lamynus-browser-panel-stale-20261128.log`).
The freshness assertion covers a file-length change, not every possible file
replacement or desktop interaction.

The Gem on Curve Object Browser now uses a stable `ToolPanel` in the shared
host instead of an independent egui window. It starts floating, supports the
same left/right/floating placement and profile serialization, and its catalog
uses a vertical layout for narrow docks. Closing the parent Gem on Curve
session releases the browser and staged selection. Two no-default egui tests
passed (`L:/lamynus-object-browser-dock-final-20261128.log`), including dock moves,
serialized right placement and unchanged document. With default OCCT and
`test-fixtures`, the Object Library target passed one non-ignored test and
skipped three local-installation/native-exchange tests
(`L:/lamynus-browser-dock-fixtures-occt-20261128.log`). Native mouse dragging,
profile restart, actual Browser import through the new panel and Matrix visual
comparison remain unverified by this change.

# Desktop smoke: Loader, Curve, Surface (2026-11-28)

In a separate Windows test window built with default OCCT, Gem Loader created a
round stone. A 30 mm line created through CMD was selected in the top viewport;
the Gems menu opened Gem on Curve with an 18-stone preview and Apply produced
the visible row. A planar NURBS surface was then created using the Surface menu,
selected, and passed to Gem on Surface from the Gems menu. Two viewport clicks
produced two preview stones; Apply committed both, a single Undo removed both,
and Redo restored both. Screenshot:
`L:/lamynus-gems-desktop-20261128/loader-curve-surface-redo.jpg`.

This is a visible automated-pointer smoke test, not a geometric measurement or
full acceptance: it does not cover curved or trimmed surfaces, two camera rays,
all controls, F6, persistence, add-on profile or Matrix comparisons. No combined
recording was made. An unrelated direct attempt to invoke the internal feature
ID `LAMYNUS-SURFACE-015` through CMD was refused as an unknown command; the Surface
menu was used to create the plane. The internal feature ID was not established
as a supported public command alias.

# Desktop demonstration recording — 2026-11-28

`L:/lamynus-gems-desktop-20261128/gem-demo-final.mp4` records the OCCT-enabled
standalone window: Gem Loader moves left to right and back, creates a round
gem, Gem on Curve previews and applies 18 gems to a line, and Gem on Surface
places two gems on a newly created planar face. Desktop Duplication and NVENC
were used; extracted frames at 30 s and 145 s confirmed changing UI content.
The 149 s video has no audio. This demonstration is not acceptance coverage
for all commands, curved/trimmed surfaces, or Matrix9 parity.

\n
# Browser object spacing (2026-11-29)

Source review found that `gem_browser_apply` took `session.plans` before it
sets `row.object_width` to the selected library object's measured width.
Those plans are calculated from `session.spec` by `fit_gem_row`; the Browser
viewport preview also iterates the same existing stations. Unlike the regular
Object option, selecting a Browser object does not update that spec or recompute
the plans. Consequently a library object of different width could be placed with
incorrect clearance. Preview and Apply now derive the same plan using measured
source width; the preview caches plans by session identity and revision. The
original gem session remains unchanged. A unit fixture checks spacing and the
session/revision keys; four OCCT integration fixtures using a local 3DM sample
passed, including stale-source refusal, rejecting an overlapping fixed count,
Apply, save/reopen/edit and Undo (`L:/lamynus-gems-desktop-20261128/browser-width-cache-final.log`).
The unit fixture passed without default features; the OCCT Gem Placement
integration target passed 174 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/browser-width-placement-regression.log`). Desktop/GPU presentation,
varied source shapes, precise clearance after reopening, and the full range of
curve/fit modes remain unverified. An attempt to run the entire default-feature
library unit target failed to compile unrelated B-rep fixtures against
`CanonicalBrep`; the separate OCCT integration target compiled and passed.

The Box Link fixture was extended to measure corresponding occurrence origins:
two copies lie 30 mm apart on the 30 mm source line both before and after
archive reopening, after `Size=1`, and after Undo. It also checks the source
width is under 30 mm (`L:/lamynus-gems-desktop-20261128/browser-width-measure-20261129.log`).
This establishes centre spacing for that straight-line, fixed-count fixture;
it does not independently measure the actual gap between object boundaries.

The Browser panel now displays the plan error and disables Apply if the chosen
object count cannot fit. An OCCT egui fixture selected a local Box Link, chose
18 objects on a 30 mm line, checked the message and a disabled click without a
document change, then chose two objects and completed the stale-source and
Apply/Undo path (`L:/lamynus-gems-desktop-20261128/browser-width-disabled-20261129.log`).
This uses synthetic egui input; native desktop presentation remains open.

On Windows, the earlier build exposed a keyboard issue: pressing Enter while
the Browser was open committed the default gem row. Enter, `Apply`, and `Enter`
in the command line now use the same Browser apply path as the button. A unit
fixture checks empty selection; an OCCT egui fixture checks invalid and valid
Enter, linked output, and Undo (`L:/lamynus-gems-desktop-20261128/browser-enter-valid-20261129.log`).
In the separately built `L:/lamynus-target/debug/lamynus-browser-enter-20261129.exe`
(PID 11916), a Windows pointer run observed a refusal with no selection, then
selected the locally installed Box Link and used Enter to commit the visible
object row. One Undo removed the row and imported source. The 18-count invalid
case was checked in egui, not on desktop; no Matrix geometry equivalence is
implied.

Browser preview also caches an `Invalid` planning result for the current
session revision, avoiding repeated planning in each viewport while the same
invalid count remains. Changing the session invalidates the entry; source
freshness is checked before using it, and budget/I/O/stale failures are not
cached. The OCCT egui fixture passed through invalid count, repeated frames,
valid count, Enter and Undo (`L:/lamynus-gems-desktop-20261128/browser-invalid-cache-20261129.log`);
the no-default app check passed. This is a code-path and functional check, not
a measured CPU or frame-time benchmark.

## Curve prong parameters (2026-11-29)

Multiple-gem Object follow-up: a pattern containing multiple direct gems can
select one verified Round anchor via a thumbnail, label and source coordinates.
The source ID is saved in the row recipe. A fixture checks ambiguous selection
rejection, switching between two displaced gems, preview and archive/F6; an
egui pointer fixture clicks the thumbnail. Gem Placement passed 188 tests with
six ignored before the final label-only change; the pointer fixture passed
again after it (`L:/lamynus-gems-desktop-20261128/object-anchor-final-suite-20261129.log`,
`L:/lamynus-gems-desktop-20261128/object-anchor-ui-final-20261129.log`). Nested
instances, Browser, desktop and Matrix comparison remain open.

Multiple-object follow-up: a pattern may contain one verified procedural Round
gem and other direct non-gem objects. The gem's own transform supplies the
prong centre and axis; every selected source is still stamped. A fixture covers
a displaced gem plus a curve, preview, Apply, F6, save/reopen and Undo; two
recorded gems are rejected until an anchor selection exists. Nested instances
are also rejected rather than silently ignoring possible additional gems.
Gem Placement passed 187 tests with six ignored, and the no-default app check
passed (`L:/lamynus-gems-desktop-20261128/object-multiple-prong-suite-20261129.log`).
Browser, desktop and Matrix comparison remain open.

Loader B-rep Object follow-up: Show Prongs accepts a single Round B-rep only
if its native source exactly matches a newly generated body for its GemRecord;
the verified result is cached by source stamp. This strict check can reject
equivalent sources generated by another version and performs native CPU work
once per changed source. An OCCT fixture creates the source with Gem Loader,
applies the row and reopens it for F6. A separate pinned-worker fixture checks
archive save/reopen and F6; its entire run took about 69 seconds, not a
measurement of verification alone. A mismatched B-rep/GemRecord is refused.
Default Gem Placement passed 185 with six ignored before the final rejection
fixture was added; that fixture passed separately, and no-default app check and
public-source audit passed. Logs:
`L:/lamynus-gems-desktop-20261128/object-prong-loader-brep-suite-20261129.log`,
`L:/lamynus-gems-desktop-20261128/object-prong-loader-brep-pinned-final-20261129.log`,
`L:/lamynus-gems-desktop-20261128/object-prong-brep-reject-20261129.log`.
Browser, imported or edited B-reps and desktop interaction remain open.

Curve preview freshness caching: the builder panel and viewport passes reuse
the source-check result for the same coordinator authority, document, epoch
and preview revision. A new publication or recompute requires another check;
Apply still runs the uncached source check. The egui fixture moves the object
source away and back and confirms that the stale preview stays hidden. Gem
Placement passed 184 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/curve-freshness-cache-suite-20261129.log`).
This is evidence of cache behavior and invalidation, not a measured CPU/GPU
speedup or desktop benchmark; Undo is blocked while the builder is active.

Object edit/stale follow-up: after saving and reopening, a fixture changes the
prong diameter through F6, checks committed meshes against preview and checks
Undo/Redo. Changing the source before Apply is refused without writing the
row. Basic, Advanced and Multi curve overlays and handles now hide when their
stamped inputs are stale, with a builder warning; an egui fixture verifies
that the object prong overlay disappears after a source move. Gem Placement
passed 184 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/object-prong-stale-suite-20261129.log`). The
egui fixture does not establish Windows GPU rendering or desktop interaction.

Object follow-up: Show Prongs now supports a single procedural Round mesh gem
whose stored record matches the mesh and whose source transform is uniform.
Prong centres and axes come from the actual copied-object transform; preview
and Apply share the resulting meshes and transaction. Fixtures check translated
source, F6, save/reopen, Undo and refusal of modified meshes or non-uniform
source transforms. Gem Placement passed 183 tests with six ignored; the
additional save/reopen fixture passed separately
(`L:/lamynus-gems-desktop-20261128/object-round-prongs-suite-20261129.log`,
`L:/lamynus-gems-desktop-20261128/object-round-prongs-reopen-20261129.log`).
Other object geometry, multi-object patterns, Browser, desktop and Matrix
comparison remain open.

Latest update: new rows use an optional linear blend of diameter and height by
stone size, including end prongs and junctions (junctions use the mean of the
adjacent stone diameters). The UI identifies this as approximate and can turn
it off. Recipes missing the flag retain the old two-level behavior; other
Prong Builder callers remain on the legacy path. Tests check intermediate
stones, ends and junctions, toggling, F6, and a simulated older recipe. The
Settings Family suite passed 15 tests and Gem Placement passed 181 with six
ignored (`L:/lamynus-gems-desktop-20261128/prong-linear-settings-20261129.log`,
`L:/lamynus-gems-desktop-20261128/prong-linear-app-20261129.log`). This is an LAMYNUS
approximation; Matrix's interpolation and Windows UI remain unverified.

The basic Gem on Curve builder exposes prong diameter, height and drop; these
parameters are stored in the curve-row recipe with defaults for older rows. A
fixture verifies that preview changes, invalid height is refused, F6 regenerates
the same preview and a single Undo removes the row. Default-feature Gem
Placement passed 178 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/curve-prong-params-suite-20261129.log`).
The existing prong solver treats each stone as round and the UI labels fancy
stones as approximate. Object/Browser prongs, the full Prong Builder,
desktop interaction and Matrix parity are not established. Preview remains
capped at 128 prong meshes.

Follow-up: a save/reopen fixture verifies the restored preview, changing the
diameter, Undo/Redo and F6. The builder also exposes separate smaller-stone
diameter/height and nudge, fillet, taper and rotate. The existing solver uses
the large values on the largest stone and small values on other stones; it does
not interpolate continuously. End/junction behavior and Matrix parity remain
open. Logs: `L:/lamynus-gems-desktop-20261128/curve-prong-archive-20261129.log`
and `L:/lamynus-gems-desktop-20261128/curve-prong-taper-suite-20261129.log`.

The builder now selects among the existing ProngMode presets; a schematic of
three round stones uses the LAMYNUS placement solver for each menu entry. A
four-prong style fixture checks invalid-name rejection, save/reopen, F6,
Undo/Redo and preview reproduction. Gem Placement passed 180 tests with six
ignored (`L:/lamynus-gems-desktop-20261128/curve-prong-style-suite-20261129.log`).
The subsequent schematic UI compiled with `cargo check`; its appearance and
pointer interactions have not been checked on desktop.

Follow-up: the schematic itself is clickable as well as its label. An egui
pointer fixture opens the style menu, clicks the first illustration, verifies
the selected label and observes changed prong preview. Gem Placement passed
181 tests with six ignored
(`L:/lamynus-gems-desktop-20261128/curve-prong-thumbnail-suite-20261129.log`).
Desktop appearance and mouse interaction still require Windows validation.
# Object pattern definition freshness — 2026-11-29

Gem on Curve now records the revision of each definition reachable from the
selected Object pattern, including nested definitions. The existing preview
and Apply source check rejects a missing or revised definition; switching back
to a gem clears the captured definition list. Collection observes the same
depth and node limits as instance traversal, and F6 captures the current
definitions when reopening the row.

The focused `gem_pattern_definitions` integration test passed for nested
revision change and removal; the existing nested-curve Object placement test
passed for selection, Apply and Undo. These do not exercise a live definition
edit through the desktop: no such edit path was identified here. The check
depends on definition revisions changing when their content changes. Nested-instance
prong anchors remain open. `cargo test -p lamynus-app --lib` could not build because of existing
unrelated B-rep test compilation errors; the two focused integration targets
build and run independently. Public source audit: 16,362 files, 602 bindings,
zero errors.

F6 now remeasures the current Object source width while preserving the row's
configured size. Nine `object_on_curve_` integration tests passed, including
a scaled source saved and reopened before editing and a scaled nested instance;
both check the resulting placement and Undo. Desktop interaction, arbitrary
definition edits, broader geometry and Matrix parity remain unverified.

## Large Object previews (2026-11-29)

Object and Object Browser curve previews previously marked stations after the
first 128 with points. They now choose the detailed count from the number of
source edges, with a per-viewport budget of 32,768 primitives and a ceiling of
4,096 detailed stations. A simple line can therefore show more than 128 complete
occurrences; remaining stations use points and the panel states the cutoff.
Individual source objects still have their own 10,000-primitive cap. Headless
workbench fixtures cover a simple row over 128 stations, stale preview removal,
and a dense source that falls back to points. This still uses CPU preparation
and egui drawing: browser pixels, responsiveness and GPU performance or native
desktop interaction are not established by those fixtures.

## Object curve prongs in nested instances (2026-11-29)

The Object row can resolve a single procedural Round gem occurrence inside
nested definitions and compose all occurrence transforms before generating its
prongs. A root and member path identify a gem even among repeated occurrences
of one definition inside a single root. Metadata on an instance is supported
when it resolves to one verified procedural body; matching metadata on its body
is accepted, while conflicting metadata or multiple bodies are refused.
Nonuniform placements remain unsupported. Definition revisions participate in
the existing stale-source check and invalidate procedural verification caches.
Fixtures compare nested and direct placements, verify preview and F6 after
save/reopen, Undo, invalid-path refusal and root/member selection, including
egui thumbnail selection and instance metadata. A further OCCT fixture compared
nested B-rep prongs with a direct B-rep, using metadata on the body and on the
instance, then checked Apply, F6 and Undo. A separate `test-fixtures` run used
Gem Loader B-reps, definition transactions and SHA-256-pinned workers to test
save/reopen, F6, parameter edits and Undo for both metadata placements; it
passed in 84.70 seconds. An earlier legacy archive fixture could not be saved
because it did not contain the required topology proof, so it was retained only
for the in-session check. Other B-reps, full Matrix parity and native desktop
interaction remain open.

The procedural-prong verification cache now includes the full member path.
This matters when two instance members share the same body but carry different
gem records: a prior verification of one member cannot authorize the other.
An integration fixture selects the matching member, then rejects a member with
conflicting size metadata while retaining the prior preview and document.
This source-validation change does not move preview wire rendering to the GPU.

## Instanced preview-wire renderer groundwork (2026-11-29)

The renderer has an experimental GPU line-list batch that uploads one set of
source vertices and one row-major transform per instance. An offscreen wgpu
fixture rendered two translated occurrences, one rotated, verified their
pixels and absence of an extra origin occurrence, preserved the previous batch
after invalid input, and checked single-sample and 4x MSAA. It ran on an NVIDIA
RTX 3060 using Vulkan. This offscreen fixture alone establishes no application
performance claim.

An application-side snapshot now converts a current Object-on-Curve preview
to local source edges and row-major instance transforms, sharing line data when
scene occurrences share a buffer. Its key includes session authority, document,
coordinator epoch, scene publication, preview identity and revision. Point
sources are rejected for the existing fallback; invalid floats, indices and
declared output budgets are checked. A planning reservation and a retained CPU
reservation cover snapshot construction and lifetime; a lightweight key check
does not allocate that snapshot.
Two controller fixtures passed: shared nested source lines were stored once
and their transforms matched committed instances; changed sources and point
sources were rejected without changing the document.

An upload bridge now rechecks the snapshot key, verifies the declared buffer
size against the actual groups, admits the allocation against a caller-provided
GPU allowance, reserves temporary CPU upload memory, and shares the pipeline
across source groups. The caller must still inventory existing GPU resources,
account for per-view uniforms, and retain submitted buffers until GPU work has
finished. Three `object_curve_gpu_snapshot` tests passed on an RTX 3060 Vulkan:
the controller snapshot cases and an offscreen pixel test using the upload
bridge, including insufficient budget, altered size and stale snapshot refusal.
Log: `L:/lamynus-gems-desktop-20261128/object-gpu-upload-final-20261129.log`.

The application now queues a separate GPU paint callback for eligible Object
previews over each current viewport; the CPU path remains the fallback when
inventory or dedicated-memory accounting is unavailable, the browser is open,
or GPU admission fails. It limits total submitted vertices, accounts for current
and retained frame buffers when allocating viewport targets, and invalidates old
callbacks if their preview key changes. One integration test on this machine
checked callback enqueue, fallback with unavailable inventory, revision
invalidation and retention until queue completion. The callback itself drew
visible GPU pixels before invalidation and none afterward. Log:
`L:/lamynus-gems-desktop-20261128/object-gpu-callback-pixels-20261129.log`.
The Object-on-Curve regression subset passed 19 tests:
`L:/lamynus-gems-desktop-20261128/object-curve-gpu-viewport-regression-20261129.log`.
On a newly built Windows standalone window, a 30 mm line and a separate short
line were created through CMD. Gem on Curve picked the first line and Object
picked the second; the visible preview changed from 14 to 11 occurrences after
`Spacing=1`, and Escape removed the preview. The source object was deliberately
5–6 mm away from F4, so the preview was offset from the path; the Matrix manual
requires the Object source to be positioned around F4. A second standalone
session with opt-in `LAMYNUS_OBJECT_PREVIEW_TRACE` confirmed that a GPU callback
was queued for the visible Object row (984 bytes) and again after `Spacing=1`
(728 bytes); the row changed from 15 to 11 occurrences and Escape removed it.
Log: `L:/lamynus-gems-desktop-20261128/object-gpu-desktop-trace-20261129.log`.
The trace proves enqueue, while the separate offscreen test verifies callback
pixels. The run does not establish four-viewport visual alignment, frame time
or Matrix9 equivalence; those remain open.
# Gem on Surface viewport keyboard focus (2026-11-29)

After a viewport shortcut, generic command feedback was giving focus back to
CMD, so a following shortcut could be typed instead of adjusting the preview.
The handler now consumes the matching text event and restores viewport focus
after feedback. A headless egui fixture sends A/D, W/S and Q/E as key plus text
events, checks each intermediate angle, offset and scale, and verifies that
typing A into a focused command editor does not rotate the gem. The default
OCCT `gem_placement` target filtered by `surface_` passed 30 tests, with one
ignored (`L:/lamynus-gems-desktop-20261128/surface-shortcut-regression-20261129.log`).
The default-feature app `--lib` test target could not compile because numerous
other unit tests use incompatible B-rep APIs; the integration target above
compiled and passed. Windows physical keyboard, key repeat, other editors,
GPU presentation and Matrix comparison remain unverified.

Windows follow-up: in a separate debug instance the first attempt showed that
clicking the surface still left CMD focused. The common Gem viewport click path
now releases focus after feedback rather than before it. A viewport replay checks
face click, A, point click, W, commit and the staged point's unchanged height.
On a rebuilt Windows instance, clicking a box face then A/D changed the angle
from 0 to -5 and back; after placing a point, A and W worked, W/S changed Offset
from 0 to 0.1 and back, and Q/E changed size from 1.3 to 1.235 to 1.297 mm.
Apply displayed the gem and Ctrl+Z removed it. Both isolated test instances
were closed. Full default-feature Gem Placement passed 210 tests with six
ignored (`L:/lamynus-gems-desktop-20261128/surface-focus-gem-placement-full-20261129.log`).
This is a Windows SendInput observation on one box face, not a physical-keyboard,
key-repeat, curved-face or Matrix comparison.

## Gem on Curve center step at a closed seam (2026-11-29)

For the legacy `Step=` center-step route, an end station on a closed curve is
now dropped only when it duplicates a starting station at the seam. A partial
range starting elsewhere keeps its distinct end station. The shared placement
owner also checks the arc gap between last and first stones on a closed curve,
including partial ranges, using the same conservative larger-girdle-dimension
footprint as its existing adjacent-station check. Explicit `allow_overlap`
continues to permit overlap. This is an arc-distance check, not a proof of 3D
girdle clearance; fitted Spacing/Size Gems/Fixed, rotated fancy gems, offset
rows and Matrix parity are not established by these fixtures.

Two core regressions failed before the fix and passed afterwards. The 40-test
core Gem Placement suite passed. A command-level fixture checks the distinct
end station in preview, source-linked commit and Undo on a closed square, and
checks that an overlapping seam refuses a new Step without replacing the prior
preview. The full default-feature app Gem Placement suite passed 211 tests with
six ignored (`L:/lamynus-gems-desktop-20261128/curve-seam-app-final-20261129.log`).
Desktop, save/reopen for this new case and actual 3D shape separation are not
verified.

2026-11-29 closed-circle clearance follow-up: for a complete horizontal true circle with equal unprofiled round gems, upright orientation and a constant offset, Spacing, Size Gems and Fixed now use the chord distance between centres and the nominal circular girdle diameter. A radius-3 mm circle with 3 mm gems and a 0.1 mm requested gap previously produced six stations; it now produces five. The circumscribed circular footprint is conservative for faceted girdles; this does not establish exact polygon-to-polygon gaps or Matrix9 parity. Other curve types, partial circles, fancy stones and tilted axes retain the previous solver and require separate verification. Core placement tests: 41 passed; default-feature app placement tests: 212 passed, six ignored. The app fixture covers CMD preview, all three modes, commit, save/reopen, editing via F6 dispatch, Undo, Redo and Refresh of the unchanged source. The expanded scenario passed separately; it does not exercise source edits, desktop or physical F6 input.

Follow-up: the station quota now checks the actual result count, including the single-stone case when the nominal pitch exceeds the circle diameter. A failing-before quota fixture covers both the single permitted output and refusal of a multi-stone result. The complete core placement target passed 42 tests; the default-feature app placement target passed 212 tests with six ignored after the expanded archive, F6-dispatch and Refresh fixture.

Partial-range follow-up: on a horizontal full circle, a selected range no
longer than half its circumference uses chord clearance for equal, upright,
unprofiled round gems. Spacing fits the row over the selected range, Size Gems
scales stones to the requested gap, and Fixed centers the row. A targeted core
test passed for all three modes with a nonzero start; a targeted app test passed
CMD preview, commit and Undo for the same modes. This uses a conservative
circular footprint, not exact faceted-girdle separation. Longer partial ranges,
other curves, variable/fancy gems, Matrix parity, save/reopen of this specific
case and desktop rendering remain open.

Circular-arc follow-up: the same chord calculation also handles a horizontal
arc source with a selected range of at most half a circle and a total angular
extent of at most one turn. Targeted core and app fixtures passed for a
semicircle with a non-angle parameter domain: all three fitting modes preserve
the nominal round clearance, and the app fixture checks preview, commit and
Undo. Longer selected ranges, other shapes, Matrix comparison, archive/reopen
and desktop behavior for this arc fixture remain open.

Long circular range follow-up: for equal, upright round gems on horizontal
circles/arcs of at most one turn, LAMYNUS now checks separation across the unused
arc as well as adjacent stations. Spacing rejects an impossible pair of fixed
endpoints, Fixed limits the used arc and centers the row, and Size Gems may
increase the stone count to retain endpoint positions and clearance. This is
an LAMYNUS interpretation of the documented constraints, not a verified Matrix
algorithm. A targeted core fixture passed all-pair clearance on a 90% circle;
an app fixture passed the Spacing refusal, retained preview, Fixed commit and
Undo. This supersedes the earlier limitation on long circular ranges only for
this round-gem case; other shapes, desktop and Matrix comparison remain open.

Gem on Surface trim validation: when a NURBS surface is selected before or
after opening the command, its trim topology is checked before use and the
trim's underlying surface must match its owner. Splop uses the same check.
Grid placement also propagates trim-classification errors instead of silently
discarding them. The eight `gem_on_surface_` integration tests passed,
including refusal of overlapping holes in both selection orders and the
existing valid-hole ray/commit fixture. Splop, mismatched source payloads,
desktop interaction and Matrix comparison were not separately verified in
this run.

Gem on Surface multi-click materials: each clicked station now retains the
material selected when that stone was placed. Undo Point removes the matching
material, and Grid regenerates its material list along with its stations. The
nine `gem_on_surface_` tests passed, including Ruby, Sapphire, Undo Point,
Emerald, grouped commit and Undo. The preview remains a single-color wire
preview; desktop interaction and Matrix parity were not checked by this run.

Custom-profile taper: changing a custom gem's length or width now rescales
its stored profile to those dimensions about its existing center, so the
girdle used by the row solver and the resulting mesh agree with the record.
A focused core fixture checked a 6×4 to 3×2 taper and straight-line clearance;
an app fixture checked the tapered preview specifications, committed mesh
dimensions and grouped Undo. This does not establish curved-path clearance,
Matrix parity, desktop rendering or other callers' complete behavior.
