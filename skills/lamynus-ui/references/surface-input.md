# Chuột và phím tắt của Surface trong Lamynus

Người dùng duyệt ngày 27/12/2026. Áp dụng khi thêm, sửa hoặc kiểm tra lệnh Surface qua biểu tượng, menu, CMD, F6 và khi bật hoặc tắt gói Matrix. Giữ cùng cách nhập cho các đường gọi cùng biến thể. Khi có lệnh mới, bổ sung dòng và ca kiểm thử tương ứng.

## Ưu tiên Enter và nhấp phải

1. **Khi lệnh đang chờ, nhấp phải trong vùng vẽ phải tương đương Enter.** Gửi nguyên bản nháp hiện tại đúng một lần qua cùng bộ xử lý. Giữ cả dấu, phần thập phân, dấu phẩy tọa độ, tên tùy chọn và giá trị. Không gửi dòng trống trước dữ liệu, không ghép số giữa hai bước.
2. Dòng trống xác nhận danh sách chọn, nhận mặc định, chuyển bước hoặc tạo kết quả theo lời nhắc. Nếu thiếu dữ liệu bắt buộc hoặc giá trị sai, giữ bước và dữ liệu hợp lệ để nhập lại. Khi điểm cuối đã tạo kết quả, kết thúc ngay. Không thêm một bước xác nhận hay lặp lệnh do cùng lần thả chuột.
3. Chỉ nhận nhấp phải khi nhấn và thả trong cùng vùng vẽ, cùng phiên lệnh, không kéo và không giữ phím bổ trợ. Lamynus dùng ngưỡng 4 điểm giao diện. Đã vượt ngưỡng rồi quay lại vẫn là kéo. Không lấy thao tác từ tiêu đề, menu, hộp thoại, IME hay công cụ nhập điểm lồng nhau. Khi rời vùng, mất tiêu điểm, đổi lệnh hoặc nguồn thay đổi, bỏ thao tác đang kéo và ngăn kết quả cũ ghi vào tài liệu.
4. **Trên biểu tượng**, nhấp trái mở lệnh mặc định. Riêng ô 5, nhấp phải mở Plane From Center trước điểm đầu. Các ô khác chưa có biến thể nhấp phải riêng được xác nhận. Không suy biến thể từ nội dung cột bên cạnh trong manual. Sweep History dùng lệnh riêng dù chung biểu tượng.
5. Khi rảnh, một lần xác nhận mới trong vùng vẽ có thể lặp lệnh gần nhất được phép lặp. Space chỉ lặp khi vùng vẽ giữ bàn phím và không có bản nháp. Trong ô nhập, giữ chức năng gõ khoảng trắng.

## Phép thử bắt buộc cho Plane

- Nhấp trái biểu tượng để đặt góc đầu hoặc chọn `C` khi có `Center` để đặt tâm. Nhấp phải biểu tượng phải vào thẳng bước đặt tâm. Nhấp phải trong vùng vẽ vẫn xác nhận dữ liệu.
- Ở chế độ góc, nhập điểm đầu rồi chọn góc đối diện hoặc nhập lần lượt chiều dài và chiều rộng. Trên CPlane XY mặc định, `20,20` → `10` → `6` cho mặt 10 × 6 tới (30, 26). Thay `6` bằng `10` hoặc xác nhận trống tại lời nhắc chiều rộng đều cho mặt 10 × 10 tới (30, 30). Kiểm từng chuỗi bằng Enter, nhấp phải và xen kẽ. Không biến hai giá trị `10` thành `1010`.
- Giữ Shift khi chọn góc đối diện để vẽ vuông. Thả Shift bỏ khóa tạm. Kiểm hướng kéo trong bốn góc phần tư, CPlane xoay và sự trùng khớp giữa xem trước với mặt tạo ra. Kiểm riêng `3Point` và `Deformable` khi bước đó cho phép.

## Chọn, kéo, nhập phím và điều hướng

- Nhấp trái theo lời nhắc để chọn vật thể, mặt, cạnh hoặc điểm. Rê chuột để xem trước. Giữ thứ tự ray, tiết diện, cạnh, hướng và phía muốn giữ. Khi đang thu thập nhiều đối tượng, nhấp tiếp để thêm. Shift thêm vào tập chọn, Ctrl bỏ chọn, Ctrl+Shift và nhấp chọn thành phần khi lệnh hỗ trợ. Quét trái sang phải lấy đối tượng nằm trọn trong khung, phải sang trái lấy cả đối tượng cắt khung.
- Khi lệnh nhận tay nắm, phân biệt nhấp để sửa số hoặc đổi hướng với kéo để di chuyển. Bắt tay nắm theo vị trí hiển thị, giữ đúng tay nắm, phiên và vùng nhìn từ lúc nhấn đến lúc thả. Trong khi kéo tay nắm hay khung Drape/Heightfield, vô hiệu hóa khung chọn vật thể. Không để lần thả làm mất mặt nguồn hoặc tạo thêm một điểm.
- Lăn chuột để phóng thu quanh con trỏ. Kéo phải dịch hình chiếu phẳng, xoay phối cảnh. Shift+kéo phải dịch phối cảnh. Không gửi hoặc xóa bản nháp khi điều hướng.
- F2 mở lịch sử lệnh, F4 nhập gốc thế giới ở bước tọa độ, F5 đưa tâm nhìn về gốc và giữ mức phóng, F6 tìm lệnh, F7 bật/tắt lưới, F8 bật/tắt Ortho. Khi đặt điểm thông thường, Shift tạm đảo Ortho. Ưu tiên chức năng Shift riêng khi vẽ Plane, chỉnh Blend hoặc đặt Heightfield. E kích hoạt bắt điểm cuối một lần khi bước nhập cho phép.
- Chỉ hiện tùy chọn hợp lệ của bước hiện tại trong lời nhắc. Khi dòng trống, nhấp tùy chọn hoặc gõ tên hay chữ gạch chân rồi xác nhận. Nhận cả chữ hoa và thường. Giữ đúng phím khi dịch nhãn. Ưu tiên phím riêng của lệnh, sau đó mới suy từ chữ đầu tiếng Anh nếu duy nhất. Khi trùng chữ, dùng tên đầy đủ như `Bulge1=1.5`. Không chiếm phím khi đang gõ, dán, ghép chữ hoặc có ô nhập khác giữ bàn phím.
- Đưa tiêu điểm về CMD khi cần nhập tham số và về vùng vẽ khi cần chọn. Esc hủy lệnh đang chờ, bỏ xem trước, giữ nguyên tài liệu. Nếu bước có `Undo`, dùng tùy chọn đó hoặc `U` rồi xác nhận để lùi một bước. Sau khi tạo, Ctrl+Z hoàn tác và Ctrl+Y làm lại khi dòng nhập trống. Một lần hoàn tất tạo một giao dịch, kể cả khi tạo nhiều mặt.
- Xem [quyền bàn phím và chọn nguồn](viewport-interaction.md) và [tùy chọn theo bước](command-option-visibility.md). Các chữ tắt, ngưỡng kéo và cách chuyển tiêu điểm là quy ước Lamynus. Chỉ ghi nhận là hành vi của Matrix khi có bằng chứng tương ứng.

## Tra thao tác từng lệnh

Số ô theo gói Matrix. Cột lệnh dùng tên gọi của gói, kèm tên trong danh mục Lamynus nếu khác. `LAMYNUS-L2-03-17` có 38 mục gồm 36 ô chung và hai lệnh History. Các ô 16, 30, 35 và 40 bổ sung cho gói. Đối chiếu mã lệnh và nguồn gọi trước khi xử lý tên trùng giữa các menu. Trong bảng, **xác nhận** luôn cho phép Enter hoặc nhấp phải trong vùng vẽ.

| Ô | Lệnh | Thao tác cần giữ |
|---|---|---|
| 1 | Sweep 1 Rail · `Sweep1` | Chọn ray rồi tiết diện theo thứ tự. Dùng Point nếu cần đầu hoặc cuối là điểm. Xác nhận danh sách, chỉnh điểm nối và tùy chọn trong xem trước rồi xác nhận tạo mặt. |
| 1 · History | Sweep 1 History · `gvSweepHistory` | Chọn ray rồi tiết diện, xác nhận để chuyển sang tùy chọn History. F đảo Flip, C đổi Closed khi khả dụng. Xác nhận để tạo và giữ liên kết nguồn. |
| 2 | Sweep 2 Rails · `Sweep2` | Chọn hai ray theo thứ tự, chọn tiết diện và xác nhận. Chỉnh điểm nối. AddSlash nhận một cặp điểm căn hai ray. Dùng RemoveSlashes khi cần xóa, xác nhận khi xong. |
| 2 · History | Sweep 2 History · `gvSweep2History` | Chọn hai ray rồi tiết diện, xác nhận để vào tùy chọn. F đảo hướng, C đổi Closed khi hợp lệ, S vào Slash để chọn cặp điểm. Giữ quyền xác nhận bằng nhấp phải sau khi chuyển bước. |
| 3 | Profile Sweep · `ProfileSweep` / `gvProfileSweep` | Chọn ring rail và các profile, kiểm thứ tự và hướng rồi xác nhận. Kiểm riêng thay đổi nguồn từ Profile Placer. |
| 4 | Planar Curves · `PlanarSrf` | Chọn các đường kín đồng phẳng rồi xác nhận. Kiểm cả vòng ngoài và vòng trong. |
| 5 | Plane from Corners · `Plane` | Nhấp trái lấy góc, nhấp phải biểu tượng lấy tâm. Chọn góc đối diện hoặc nhập hai kích thước. Áp dụng phép thử Plane ở trên. |
| 6 | Rebuild Surface · `RebuildSrf` / `Rebuild` | Chọn mặt NURBS, đặt bậc và số điểm U/V rồi xác nhận. Phân biệt Rebuild của Curve bằng loại nguồn và lệnh đang chạy. |
| 7 | Blend Surface · `BlendSrf` | Nhấp hai cạnh theo thứ tự. Chỉnh Continuity và Bulge mỗi đầu. Nhấp tay nắm để nhập độ phồng hoặc kéo để chỉnh. Shift chỉnh hai đầu cùng lúc, Alt chỉnh góc. Xác nhận khi vừa ý. |
| 8 | Variable Blend Surface · `VariableBlendSrf` | Nhấp phía giữ của hai mặt. Nhập bán kính hoặc kéo tay nắm biến thiên rồi xác nhận. |
| 9 | Loft · `Loft` | Chọn các tiết diện theo thứ tự, chỉnh Style, vị trí nối và chiều trên đường kín rồi xác nhận. |
| 10 | Curve Network · `NetworkSrf` | Chọn đường của cả hai họ, kiểm việc sắp xếp, chỉnh dung sai và xác nhận. |
| 11 | Shrink Trimmed Surface · `ShrinkTrimmedSrf` | Chọn mặt đã cắt và xác nhận. Kiểm lại biên cắt thật sau khi thu mặt nền. |
| 12 | Patch · `Patch` | Chọn điểm, đường biên và đường bên trong. Chỉnh lấy mẫu, số nhịp và độ cứng rồi xác nhận. |
| 13 | Edge Curves · `EdgeSrf` | Chọn các đường mép và xác nhận. Không gán Plane From Center cho ô này. |
| 14 | Untrim · `Untrim` | Chọn mặt có biên cắt rồi xác nhận. Kiểm hình gốc và Undo. |
| 15 | Extrude All · `ExtrudeCrvAll` / `ExtrudeCrv` | Chọn đường, đặt khoảng đùn và kiểm hướng trước khi xác nhận. |
| 16 | Revolve · `Revolve` | Chọn profile, đặt đầu trục. Chọn cuối trục hoặc xác nhận trống để dùng Z của CPlane. Đặt StartAngle nếu cần, nhấp hoặc nhập góc xoay. |
| 17 | Rail Revolve · `RailRevolve` | Chọn profile, ray, điểm đầu và điểm cuối trục theo thứ tự. |
| 18 | Four Profile Sweep · `FourProfileSweep` / `gvFourProfileSweep` | Chọn ring rail và bốn profile rồi xác nhận. Giữ đúng thứ tự và liên kết nguồn. |
| 19 | Sweep Multi Rail · `SweepMultiRail` / `gvfourSweep` | Mở lệnh, chọn 2–4 ray theo thứ tự rồi xác nhận. Chọn ít nhất hai tiết diện và xác nhận. Khi đã chọn sẵn từ ba đường, giữ cách quét qua các ray đã chọn của Lamynus. |
| 20 | Tween Surfaces · `TweenSrf` / `TweenSurfaces` | Chọn mặt đầu và cuối. Đặt NumberOfSurfaces, MatchMethod và SampleNumber khi cần rồi xác nhận. Kiểm số mặt sinh ra. |
| 21 | Fillet Surfaces · `FilletSrf` | Đặt bán kính khi cần, nhấp phía muốn giữ trên từng mặt. Nếu lần nhấp thứ hai đã tạo mặt thì dừng. |
| 22 | Variable Fillet · `VariableFilletSrf` | Chọn phía giữ, nhập hoặc kéo để chỉnh bán kính ở từng tay nắm, xác nhận. |
| 23 | Chamfer Surfaces · `ChamferSrf` | Đặt khoảng vát trên từng mặt và nhấp hai phía muốn giữ. Kiểm kết quả ngay khi đủ dữ liệu. |
| 24 | Variable Chamfer · `VariableChamferSrf` | Chọn hai phía giữ. Nhấp tay nắm để nhập một khoảng hoặc hai khoảng theo thứ tự mặt, hoặc kéo để chỉnh. Xác nhận. |
| 25 | Offset Surface · `OffsetSrf` | Chọn mặt và xác nhận danh sách. Xem mũi tên, nhấp từng mặt để đảo riêng hoặc FlipAll để đảo tất cả. Nhập số, chọn Distance bằng D hoặc nhận mặc định. Kiểm BothSides và DeleteInput nếu dùng. |
| 26 | Variable Offset Surface · `VariableOffsetSrf` | Nhấp để nhập khoảng hoặc kéo đầu tay nắm. SetAll đổi đồng loạt. LinkHandles liên kết mức thay đổi, UnlinkHandles tách ra. AddHandle, CopyHandle và RemoveHandle quản lý điểm bổ sung. Giữ bốn góc ban đầu. Xác nhận để tạo. |
| 27 | Merge Surfaces · `MergeSrf` | Chọn mặt thứ nhất rồi mặt thứ hai. Khi hợp lệ, gộp ngay, không yêu cầu xác nhận thêm. |
| 28 | Match Surface · `MatchSrf` | Nhấp gần cạnh cần sửa rồi cạnh đích. Chọn Continuity khi xem trước, xác nhận. Không đảo nguồn và đích. |
| 29 | Drape · `Drape` | Chọn trước để giới hạn nguồn hoặc dùng vật thể đang hiện và có thể chọn. Kéo khung bằng chuột trái hoặc nhấp hai góc. Chỉ tạo một lần khi nhận góc cuối. |
| 30 | Heightfield from Image · `Heightfield` | Chọn ảnh trong BUILDERS. Kéo khung, chọn hai góc hoặc nhập chiều dài sau điểm đầu. Shift giữ tỉ lệ ảnh. |
| 31 | Split at Isocurve · `SplitSrf` / `Split` | Chọn một mặt rồi xác nhận. Chọn Direction hoặc dùng Toggle để đổi U/V. Nhấp nhiều đường cắt. Undo bỏ lần chọn cuối. Xác nhận để cắt trong một giao dịch. |
| 32 | Extend Surface · `ExtendSrf` | Nhấp gần cạnh cần kéo dài. Nhập độ dài hoặc xác nhận để dùng mặc định. |
| 33 | Extrude Curve Normal to Surface · `ExtrudeCrvNormal` / `Fin` | Chọn đường trên mặt rồi mặt, nhập chiều cao, nhấp điểm hoặc nhận mặc định. Kiểm hướng theo pháp tuyến. |
| 34 | Unroll Developable Surface · `UnrollSrf` | Chọn mặt có thể trải, xác nhận và kiểm hình trải. |
| 35 | Smash · `Smash` | Chọn mặt và xác nhận. Đây là phép trải gần đúng. |
| 36 | Soft Edit Surface · `SoftEditSrf` | Chọn mặt, điểm gốc và đích. Chỉnh DirConstraint bằng None, SrfNormal, UTangent hoặc VTangent. Kiểm UDistance, VDistance, FixEdges và Copy trước khi xác nhận. |
| 37 | Cutting Plane · `CutPlane` | Chọn vật thể rồi xác nhận. Đặt từng cặp điểm hoặc dùng 3Point. Xác nhận khi đã đặt đủ mặt cắt. |
| 38 | Adjust Closed Surface Seam · `SrfSeam` | Chọn mặt kín, rê chuột xem đường nối di chuyển và nhấp vị trí mới. |
| 39 | Set Surface Tangent · `SetSrfTangent` / `SetSurfaceTangent` | Nhấp giữa mặt chỉ chọn mặt, cần chọn thêm cạnh. Nhấp trúng biên chọn luôn cạnh. Đặt điểm gốc và điểm thứ hai xác định hướng. |
| 40 | Refit to Tolerance · `RefitSrf` | Chọn mặt, đặt Tolerance, UDegree, VDegree và DeleteInput theo nhu cầu rồi xác nhận. Kiểm sai số và tình trạng mặt nguồn. |

## Điểm nối và tay nắm

- **Sweep 1, Sweep 2 và Loft** với tiết diện kín cho phép kéo điểm nối dọc đường và nhấp đầu mũi tên để đảo chiều. Natural khôi phục vị trí nối gốc, Automatic căn lại tự động. Với Sweep 1 và 2, F chọn Flip, A chọn Automatic khi các tùy chọn này đang hiện. Mỗi lần xem trước phải tính từ nguồn, tránh cộng dồn sai lệch. Không áp dụng thao tác này thay cho Slash hoặc lệnh History.
- **Variable Blend, Variable Fillet và Variable Chamfer** cho phép nhập giá trị trước khi chọn nếu lời nhắc hỗ trợ. Nhấp tay nắm để gõ số, kéo đầu để đổi giá trị, kéo chân tay nắm đã thêm để đổi vị trí dọc giao tuyến. Dùng SetAll để đặt chung, AddHandle để thêm, CopyHandle để chọn tay nắm rồi đặt bản sao, RemoveHandle để bỏ điểm bổ sung. Khi bước nhập cung cấp FromCurve, chọn đường để lấy bán kính. Với FromTwoPoints, đặt hai điểm để lấy khoảng cách. Chỉ xác nhận tạo mặt sau khi xử lý xong thao tác con.
- **Variable Offset** phải giữ mặt gốc được chọn khi thả tay nắm. Kiểm giá trị đã đổi trong xem trước, số đối tượng chưa tăng, sau đó nhấp phải để áp dụng và Undo để trở lại trạng thái đầu.

## Nguồn và kiểm thử hồi quy

- Tra `crates/lamynus-app/src/surface_menu.rs`, `lamynus_surfaces::Surfaces::SESSION_COMMANDS`, `addons/matrix/addon/commands/Surface/` và `addons/matrix/addon/surface-input.md` trong checkout. Đối chiếu từng bước với trích đoạn L3 trong `Lamynus_Milestones` và `docs/validation/surface-matrix8-9-input-audit.md`. Matrix 8 Book 1 trang PDF 180–218 là nguồn chính. Trang 198 ghi Plane từ tâm. Phụ lục Matrix 9 trang 69–70 có ví dụ Revolve. Smash và Refit chưa có trích đoạn riêng trong nhóm này.
- Thử từng bước với Enter, nhấp phải và xen kẽ, khi dòng trống và đang gõ. So sánh lời nhắc, tùy chọn, giá trị, thứ tự chọn, hình xem trước, số mặt và hình học sau khi tạo. Thử nhập sai rồi sửa, chọn trước và sau, thả phím bổ trợ, kéo phải, đổi vùng nhìn, hủy, Undo và Redo. Kiểm cả nguồn có cạnh con, mặt đã cắt và trường hợp đổi nguồn lúc đang xem trước. Không dùng lưới hiển thị để thay hình học nguồn.
- Dùng các ca trong `crates/lamynus-app/tests/{addon_session,chrome_actions,navigation_drag,surface_menu,surface_aliases,sweep2_cmd}.rs`, `addons/surfaces/src/tests.rs` và `addons/matrix/tests/package.rs`. Với gói cài, thử đúng DLL có xuất giao diện native. Khi sửa phần nhập dùng chung, chạy lại [các ca Curve](curve-input.md).
- **Giới hạn bằng chứng**. So sánh Enter và chuột phải ở 40 lời nhắc đầu và mở 38 mục trước khi chọn chỉ xác minh các bước đó. Còn cần kiểm tra chuột thật, GPU, DPI, snap, biên BRep đã cắt, Shrink và Untrim trên mẫu thật, cùng các nhánh chọn trước khi tắt gói. Chưa xác nhận đầy đủ chỉnh điểm đối xứng trong Profile Placer, cập nhật liên kết History, Add Shapes và điều khiển mặt phẳng nâng cao của Blend, hướng kéo và sai số Refit. Lưu quy tắc không thay cho kiểm chứng từng thao tác.
