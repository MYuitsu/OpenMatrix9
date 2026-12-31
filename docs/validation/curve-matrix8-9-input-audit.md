# Đối chiếu chuột và bàn phím của menu Curve với Matrix 8/9

[Hướng dẫn chuột và phím tắt](../../addons/matrix/addon/curve-input.md) · [Danh mục 59 lệnh](../../addons/matrix/addon/README.md#curve-59-lệnh)

## Phạm vi

Đã đối chiếu 58 ô Curve và lệnh Mean Curve. Kiểm thử giao diện bằng sự kiện egui so sánh nhấp phải với Enter ở lời nhắc đầu tiên của cả 59 lệnh Matrix. Kiểm tra các bước tiếp theo theo từng nhóm đưa ra bên dưới. Đây chưa phải kết quả thử tay toàn bộ trên Matrix và LAMYNUS.

- Mốc ban đầu là `3d386294d` trong thư mục làm việc. Tài liệu chính là [Matrix 8 Book 1](../../manuals/matrix8_book_1.pdf), trang PDF 132–175 (trang in 122–165) và trang PDF 12, 14, 19–26, 72, 75 về tương tác chung.
- [Matrix 8 Book 2](../../manuals/matrix_8_book_2.pdf) và [Matrix 9 Addendum](../../manuals/matrix9.0_addendum.pdf) không cung cấp bảng thay thế cho chương Curve trong phần đã rà. Text on Curve ở phụ lục 9, PDF 88–89 thuộc nhóm khác. Ví dụ Rectangle nhập lần lượt góc đầu, chiều dài và chiều rộng dựa trên ảnh Matrix 9 của người dùng.

## Cách kiểm tra

1. Tại [vùng vẽ](../../crates/lamynus-app/src/ui.rs), nhập lần lượt `20,20`, `10`, `6` trong Rectangle. Dùng Enter, nhấp phải và xen kẽ hai cách. Hình phải đi qua (30, 26) và khép ở (20, 20). Dùng `10` lần hai hoặc để trống chiều rộng để tạo hình vuông. Không nhầm thao tác kéo phải để điều hướng với xác nhận. Thử huỷ, nhập sai rồi sửa, lặp lệnh và hoàn tác.
2. Thử [10 biến thể nhấp phải trên biểu tượng](../../crates/lamynus-app/src/curve_menu.rs) khi bật và tắt Matrix. Ô menu và mã tính năng có thể khác nhau. Ví dụ ô Point là 31, mã 034. Xác nhận Multiple Points tạo cả nhóm trong một lần. So sánh với nhấp trái đặt một điểm.
3. Kiểm tra [tuỳ chọn trong dòng lệnh](../../crates/lamynus-app/src/ui/command.rs) khi đổi ngôn ngữ. Dùng C hoặc S rồi Enter sau ba điểm của Interp Curve. Thử Alt gần điểm đầu, Shift với Rectangle và Blend, A/D sau khi nhập góc, F4 khi đợi toạ độ, F5 để đưa tâm nhìn về gốc, Ctrl+Z và Ctrl+Y sau khi kết thúc. Bước 1° cho A/D là lựa chọn của LAMYNUS vì sách không ghi bước tăng.
4. Thử Shift thêm, Ctrl bỏ chọn, quét hai hướng, Ctrl+Shift chọn cạnh. Kiểm tra cùng một nguồn ở lúc chọn, xem trước và sau khi tạo. Thử kéo tay nắm, thả ngoài khung, đổi góc nhìn và Esc giữa nét theo [bộ xử lý kéo](../../crates/lamynus-app/src/ui/curve_pointer.rs). Kiểm tra một Undo cho mỗi lần hoàn tất.
5. Kiểm tra riêng BRep thật, snap trên mặt cong có đường nối, điểm giao của nhiều cạnh và chuyển khung nhìn. Thử nhiều mức DPI và cấu hình GPU. Đối chiếu từng bước còn ghi “Cần thử” với sách và bản Matrix chạy thực tế.

## Bảng kiểm từng lệnh

ID là ba chữ số cuối của mã tính năng tích hợp. Số trang là trang PDF. “Đã bổ sung” chỉ phần thao tác được nêu. “Có bước tương ứng” dựa trên luồng trong mã. “Cần thử” chỉ ca cần đối chiếu thêm ngoài kiểm tra chung Enter và chuột phải.

| Ô | ID | Hướng dẫn LAMYNUS | PDF | Đánh giá | Thao tác cần đối chiếu |
|---|---|---|---|---|---|
| 1 | 001 | [Polyline](../../addons/matrix/addon/commands/Curve/CurvePolylinePolyline.md) | 132–133 | Đã bổ sung Alt | Đặt các đỉnh, đổi Line/Arc, lùi một đỉnh, giữ Alt sát điểm đầu, thả Alt rồi khép hoặc Enter để mở. |
| 2 | 002 | [Single Line](../../addons/matrix/addon/commands/Curve/CurveLineSingleLine.md) | 133–135 | Đã bổ sung BothSides | BothSides lấy điểm bấm đầu làm trung điểm. Đổi hướng sau khi nhập chiều dài. |
| 3 | 003 | [Interpolate Points](../../addons/matrix/addon/commands/Curve/CurveFreeFormInterpolatePoints.md) | 135–137 | Đã bổ sung Alt, C/S, tiếp nối | So sánh Close và Sharp sau ba điểm. Thử cả nối tiếp từ đầu đường. |
| 4 | 004 | [Rectangle](../../addons/matrix/addon/commands/Curve/CurveRectangleCornertoCorner.md) | 137–138 | Đã bổ sung Rounded, Shift và nhập số | Bo góc, nhập hai kích thước, giữ Shift ở góc thứ hai và kiểm tra khi thả. |
| 5 | 005 | [Circle](../../addons/matrix/addon/commands/Curve/CurveCircleCenterRadius.md) | 138–140 | Đã bổ sung 2Point | Đặt hai đầu đường kính. Rê chuột xem nghiệm tiếp xúc khi dùng Tangent. |
| 6 | 006 | [Ellipse](../../addons/matrix/addon/commands/Curve/CurveEllipseFromCenter.md) | 140–141 | Đã bổ sung Diameter | Đặt hai đầu trục lớn rồi trục kia. Kiểm tra cách nhập Diameter. |
| 7 | 007 | [Arc](../../addons/matrix/addon/commands/Curve/CurveArcCenterStartAngle.md) | 142–144 | Đã bổ sung Extension | Extension chọn gần đầu đường, Shift giữ hướng Ortho. Với Tangent, rê rồi bấm chọn hướng cung. |
| 8 | 008 | [Arc Start End Direction](../../addons/matrix/addon/commands/Curve/CurveArcStartEndDirection.md) | 144 | Cần thử | Bấm đầu, cuối, rồi đặt hướng đầu cung bằng điểm thứ ba. |
| 9 | 009 | [Rebuild Curve](../../addons/matrix/addon/commands/Curve/OthersCurveRebuild.md) | 144–145 | [Đã thử hộp thoại](2026-12-30-menu-mouse.md#rebuild-và-fitcrv) | Nhập Degree và Point Count, kiểm dấu lệch 5 mm, Preview, Cancel, OK và nhấp phải ngoài hộp thoại. |
| 10 | 010 | [Refit to Tolerance](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsRefitToTolerance.md) | 145–146 | [Đã thử nhập dung sai và chọn lớp](2026-12-30-menu-mouse.md#rebuild-và-fitcrv) | Chọn sau khi gọi lệnh, so số trần với FittingTolerance. Còn nhấp phải chấp nhận mặc định và Angle Tolerance. |
| 11 | 011 | [Quick Curve Blend](../../addons/matrix/addon/commands/Curve/CurveBlendCurvesBlendCurves.md) | 146 | [Đã kiểm góc và History](2026-12-30-menu-mouse.md#blend-và-blendcrv) | Nhấp gần hai đầu, AtAngle tự do và Shift, lưu rồi mở lại và di chuyển nguồn. Perpendicular đã thử trên một mặt phẳng ở lớp hình học. Còn kiểm mặt cong. |
| 12 | 012 | [Adjustable Curve Blend](../../addons/matrix/addon/commands/Curve/CurveBlendCurvesBlendCrv.md) | 147–149 | [Đã kiểm kéo và chọn cạnh](2026-12-30-menu-mouse.md#blend-và-blendcrv) | Thử Shift, Alt, Reset, Flip1, Trim, Join, ShowCurvature, Edges, Curves, Point và History. Còn kiểm xoay nguồn và các đạo hàm trên đường cong hữu tỉ. |
| 13 | 013 | [Curve from 2 Views](../../addons/matrix/addon/commands/Curve/CurveCurveFrom2Views.md) | 149–150 | Đã bổ sung Direction | Chọn hai đường ở hai hình chiếu. Sách còn cho đặt hướng bằng hai điểm. |
| 14 | 014 | [Curve from 2 Views Builder](../../addons/matrix/addon/commands/Curve/BuilderCrv2ViewHistory.md) | 150 | Đã bổ sung Full | Chọn hai đường, đổi Full rồi Enter. Kiểm tra cả trường hợp có hai nhánh. |
| 15 | 015 | [Pullback](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsPullback.md) | 150–151 | Cần thử | Chọn đường nguồn, xác nhận, rồi chọn mặt đích. Kiểm tra chọn trước và sau khi gọi. |
| 16 | 016 | [Project](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsProject.md) | 151–152 | Cần thử | Chọn đường rồi mặt đích. Kiểm tra hướng chiếu theo vùng nhìn đang hoạt động. |
| 17 | 017 | [Intersection](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsIntersection.md) | 152 | Có bước tương ứng | Chọn nhóm đối tượng rồi Enter. Thử chọn thêm, bỏ chọn trước khi xác nhận. |
| 18 | 018 | [Offset Curve](../../addons/matrix/addon/commands/Curve/CurveOffsetCurve.md) | 152–154 | Đã bổ sung ThroughPoint | Bấm phía cần offset hoặc bật ThroughPoint rồi đặt điểm. So sánh với nhập Distance. |
| 19 | 020 | [Offset Curve on Surface](../../addons/matrix/addon/commands/Curve/CurveOffsetOffsetCrvOnSrf.md) | 154 | Đã bổ sung ThroughPoint liên tiếp | Chọn đường và mặt đỡ rồi đặt điểm qua. Kiểm tra tuỳ chọn có hiệu lực sau bước chọn mặt. |
| 20 | 019 | [Extract Isocurve](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsExtractIsocurve.md) | 154–155 | Có bước tương ứng | Chọn mặt, bấm nhiều vị trí, Toggle đổi U/V, ExtractAll lấy các đường nút, Enter kết thúc. |
| 21 | 021 | [Fillet Curves](../../addons/matrix/addon/commands/Curve/CurveFilletCurves.md) | 155–156 | Cần thử | Bấm gần hai đầu cần bo. Thử cả hai phía của giao điểm. |
| 22 | 023 | [Fillet Corners](../../addons/matrix/addon/commands/Curve/CurveFilletCorners.md) | 156 | Có bước tương ứng | Chọn nhiều đường rồi Enter, nhập bán kính bo. |
| 23 | 022 | [Chamfer Curves](../../addons/matrix/addon/commands/Curve/CurveChamferCurves.md) | 156–157 | Cần thử | Chọn phía giữ lại trên từng đường. Đổi hai khoảng vát trước lần chọn thứ hai. |
| 24 | 025 | [Create UV Curves](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsCreateUVCurves.md) | 157 | Cần thử | Chọn mặt, kiểm tra có cần xác nhận thêm khi chỉ có một mặt. |
| 25 | 024 | [Apply UV Curves](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsApplyUVCurves.md) | 157 | Cần thử | Chọn đường phẳng XY rồi mặt đích. Kiểm tra có giữ đúng hai vai trò. |
| 26 | 026 | [Curve Through Points](../../addons/matrix/addon/commands/Curve/CurveFreeFormThroughPoints.md) | 157–158 | Cần thử | Chọn điểm theo thứ tự, thử đường mở và khép rồi xác nhận. |
| 27 | 027 | [Extend Curve](../../addons/matrix/addon/commands/Curve/CurveExtendCurveExtendCurve.md) | 158–159 | Cần thử | Chọn biên hoặc nhập chiều dài, Enter trống để kéo tự do. Bấm lại cùng đầu để đi tới biên kế tiếp. |
| 28 | 028 | [Polygon](../../addons/matrix/addon/commands/Curve/CurvePolygonCenterRadius.md) | 159–160 | Cần thử | Bấm tâm rồi đỉnh hoặc trung điểm cạnh, kiểm tra đổi số cạnh trước khi đặt. |
| 29 | 029 | [Spiral](../../addons/matrix/addon/commands/Curve/CurveSpiral.md) | 160–161 | Cần thử | Chọn trục và bán kính, đổi tuỳ chọn rồi rê để cập nhật xem trước. |
| 30 | 030 | [Helix](../../addons/matrix/addon/commands/Curve/CurveHelix.md) | 161–162 | Cần thử | Đặt trục, đổi Diameter/Radius và ReverseTwist, rê chuột xem hướng xoắn. |
| 31 | 034 | [Point](../../addons/matrix/addon/commands/Curve/CurvePointObjectSinglePoint.md) | 162 | Đã bổ sung Multiple | Một lần bấm tạo một điểm. Chế độ Multiple Points cần giữ phiên qua nhiều lần bấm. |
| 32 | 033 | [Mark Curve Start](../../addons/matrix/addon/commands/Curve/CurvePointObjectMarkCurveStart.md) | 162 | Có bước tương ứng | Chọn các đường rồi xác nhận, đối chiếu điểm đầu theo chiều từng đường. |
| 33 | 032 | [Mark Curve End](../../addons/matrix/addon/commands/Curve/CurvePointObjectMarkCurveEnd.md) | 162 | Có bước tương ứng | Chọn các đường rồi xác nhận, đối chiếu điểm cuối và đường khép kín. |
| 34 | 031 | [Adjust Closed Curve Seam](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsAdjustClosedCurveSeam.md) | 162–163 | Đã bổ sung từng điểm nối | Di chuyển dấu nối từng đường, thử Flip, xem mũi tên và Enter. Chỉ đường được kéo được đổi vị trí. |
| 35 | 035 | [Continue Interp Curve](../../addons/matrix/addon/commands/Curve/CurveFreeFormContinueInterpCurve.md) | 163 | Có bước tương ứng | Bấm gần đầu đường mở, thêm điểm nội suy rồi xác nhận. |
| 36 | 036 | [Divide Curve](../../addons/matrix/addon/commands/Curve/OthersCurveDivideCurve.md) | 163–164 | Đã bổ sung đảo đầu đo | Trong Length, bấm lên đường để đổi đầu đo. So sánh khi chiều dài còn dư. |
| 37 | 037 | [Curve Boolean](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsCurveBoolean.md) | 164 | Có bước tương ứng | Chọn từ hai đường giao nhau, bấm vùng giữ, bấm lại để bỏ rồi Enter. |
| 38 | 038 | [Tween Curves](../../addons/matrix/addon/commands/Curve/CurveTweenCurves.md) | 164–165 | Cần thử | Chọn hai đường, chỉnh điểm nối khi cần, đổi số lượng và hướng trước khi tạo. |
| 39 | 040 | [Duplicate Edge](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsDuplicateEdge.md) | 165 | Đã bổ sung chọn cạnh BRep | Chọn cạnh thay vì cả mặt, thêm cạnh rồi xác nhận. |
| 40 | 039 | [Duplicate Border](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsDuplicateBorder.md) | 165 | Cần thử | Chọn mặt hoặc khối ghép, xác nhận, kiểm tra phân biệt với lấy cạnh. |
| 41 | 042 | [Control Point Curve](../../addons/matrix/addon/commands/Curve/CurveFreeFormControlPoints.md) | 166 | Đã bổ sung Alt và tiếp nối | Bấm điểm điều khiển, giữ Alt gần đầu để ngăn tự khép rồi kết thúc. |
| 42 | 041 | [Continue Control Point Curve](../../addons/matrix/addon/commands/Curve/CurveFreeFormContinueCurve.md) | 166–167 | Có bước tương ứng | Bấm gần đầu đường muốn tiếp tục rồi thêm điểm điều khiển và xác nhận. |
| 43 | 044 | [Extract Angle Isocurve](../../addons/matrix/addon/commands/Curve/CurveGVExtractIsocurve.md) | 167 | Đã bổ sung A/D | Chọn mặt, nhập góc, thử A/D để điều chỉnh trực quan rồi bấm vị trí trích. |
| 44 | 043 | [Cross Section Profiles](../../addons/matrix/addon/commands/Curve/CurveCrossSectionProfiles.md) | 167–168 | Cần thử | Chọn các đường dọc theo thứ tự, Enter, lặp cặp điểm mặt cắt rồi Enter. |
| 45 | 045 | [Sketch](../../addons/matrix/addon/commands/Curve/CurveFreeFormSketch.md) | 168 | Đã bổ sung kéo nét | Nhấn giữ trái, rê, thả để kết thúc. Thử Closed trước khi vẽ. |
| 46 | 046 | [Sketch on Surface](../../addons/matrix/addon/commands/Curve/CurveFreeFormSketchonSurface.md) | 168 | Đã bổ sung kéo trên mặt | Chọn mặt rồi giữ, rê, thả. Kiểm tra các điểm bám mặt. |
| 47 | 049 | [Sketch on Polygon Mesh](../../addons/matrix/addon/commands/Curve/CurveFreeFormSketchonPolygonMesh.md) | 169 | Đã bổ sung kéo trên lưới | Chọn lưới rồi giữ, rê, thả. Kiểm tra nét đi qua nhiều tam giác. |
| 48 | 048 | [Polyline on Surface](../../addons/matrix/addon/commands/Curve/BuilderPolylineOnSurface.md) | 169 | Cần thử snap | Chọn mặt, đặt điểm, Undo rồi Enter. Kiểm tra bắt điểm và giới hạn đường nối mặt. |
| 49 | 047 | [Interpolate on Surface](../../addons/matrix/addon/commands/Curve/CurveFreeFormInterpolateonSurface.md) | 169–170 | Cần thử snap | Chọn mặt, đặt điểm nội suy, Undo rồi Enter. Kiểm tra gần đường nối mặt. |
| 50 | 050 | [Curve to Lines](../../addons/matrix/addon/commands/Curve/CurveConvertCurveToLines.md) | 170 | Cần thử | Chọn đường, thay đổi thông số chuyển sang đoạn thẳng, xác nhận. |
| 51 | 051 | [Section](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsSection.md) | 170–171 | Có bước tương ứng | Chọn vật, lặp điểm đầu và cuối từng mặt cắt, Enter để dừng. |
| 52 | 052 | [Match Curve](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsMatch.md) | 171–172 | Cần thử | Chọn gần đầu đường cần đổi rồi chọn đường đích. Kiểm tra xem trước trước khi nhận. |
| 53 | 053 | [Silhouette](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsSilhouette.md) | 172 | Cần thử | Chọn mặt hoặc khối ghép, đổi hướng nhìn và đối chiếu đường bao. |
| 54 | 054 | [Extract Wireframe](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsExtractWireframe.md) | 173 | Cần thử | Chọn đối tượng rồi xác nhận. Kiểm tra chọn nhiều mặt. |
| 55 | 055 | [Soft Edit Curve](../../addons/matrix/addon/commands/Curve/CurveCurveEditToolsSoftEdit.md) | 173–174 | Đã bổ sung đo và xác nhận | Chọn điểm sửa, khoảng tác động và đích. Đo khoảng bằng chuột rồi xác nhận bằng Enter. |
| 56 | 057 | [Offset Curve Normal to Surface](../../addons/matrix/addon/commands/Curve/CurveOffsetOffsetCrvNormalToSurface.md) | 174 | Đã bổ sung nhiều khoảng | Chọn đường trên mặt, chọn mặt, đặt khoảng đầu rồi thêm vị trí hoặc Enter để giữ đều. |
| 57 | 056 | [Arc Blend](../../addons/matrix/addon/commands/Curve/CurveBlendCurvesArcBlend.md) | 174–175 | Đã bổ sung kéo điểm và số 0 | Chọn hai đầu, kéo điểm chỉnh tỉ lệ. Thử nhập 0, bắt đầu mút và xác nhận. |
| 58 | 058 | [Intersect Two Sets](../../addons/matrix/addon/commands/Curve/CurveCurveFromObjectsIntersectTwoSets.md) | 175 | Có bước tương ứng | Chọn nhóm một, xác nhận, chọn nhóm hai, xác nhận. Kiểm tra thứ tự và tách hai tập. |
| — | - | [Mean Curve](../../addons/matrix/addon/commands/Curve/CurveMeanCurve.md) | — | Ngoài 58 ô | MeanCurve gọi qua F6 hoặc dòng lệnh. Chọn hai đường. Không gán phím riêng theo suy đoán. |

## Kết quả kiểm tra ngày 27/12/2026

Windows x64, Rust 1.98.1, checkout `L:/Lamynus` tại `3d386294d` cùng thay đổi trong thư mục làm việc. Dùng `L:/lamynus-target`, tính năng mặc định OCCT, DLL phụ thuộc trong `target/release`, ngăn xếp luồng kiểm thử 16 MiB. Chạy riêng các gói để tránh xuất trùng ký hiệu DLL của Matrix và Curves. Dùng một tiến trình biên dịch sau khi gặp giới hạn bộ nhớ với hai tiến trình.

| Nhóm | Kết quả | Phạm vi |
|---|---|---|
| `lamynus-addon-curves`, `lamynus-addon-curve-tools` | 87/87 | 43 ca dựng đường và 44 ca công cụ. Có kiểm tra nhiều điểm, Shift, Alt, chỉnh riêng vị trí nối, chia đảo chiều, kéo tay nắm, A/D, đo Soft Edit, nhiều khoảng offset, hai hình chiếu và cạnh BRep qua dữ liệu mẫu. |
| `lamynus-addon-matrix` · `package` | 6/6 | Khớp nguồn, manifest, hướng dẫn và bảng dịch. Kiểm tra thêm liên kết của 59 trang. |
| `lamynus-app` · `navigation_drag` | 11/11 | Điều hướng, Enter và nhấp phải với lệnh tích hợp đang chạy, từ chối khi thiếu điểm, gõ số, kéo Sketch và một Undo. |
| `lamynus-app` · `chrome_actions` | 5 ca chọn lọc | 10 biến thể nhấp phải trên menu khi không gắn Matrix. Kiểm tra thêm lịch sử dòng lệnh, F2, Between và snap. |
| `lamynus-app` · `addon_session` | 6 ca chọn lọc | So sánh lời nhắc, trạng thái và lỗi của 59 lệnh với Matrix nạp trong tiến trình. Rectangle 10 × 6 qua nhấp phải và Undo, kéo phải không gửi số, C và nhấp Sharp, chọn đường, Sketch, Sweep2. Thử riêng DLL native bằng `native_addon_polyline_commits_viewport_end_snap_preview`. |

### Kiểm tra ứng dụng và gói thử

- Tạo DLL bằng `cargo build --locked -p lamynus-addon-matrix --lib`, công cụ đóng gói bằng `cargo build --locked -p lamynus-addons --features native --bin lamynus-addon`. Công cụ release cũ từ chối một số tuỳ chọn trùng tên thuộc lệnh khác. Công cụ cùng mã nguồn xác nhận gói Matrix 0.9.26 có 374 tệp và 353 lệnh.
- Thư mục thử riêng `L:/lamynus-target/curve-preview-20261227` có `LAMYNUS-Curve.cmd`, `lamynus.exe`, cấu hình Matrix, `rectangles.lamx`, `replies.jsonl`, `curve-preview.lamx` và `curve-preview.png`. Chạy ứng dụng bằng `--mcp` với cấu hình thử. Đọc lại bằng `--inspect` thấy ba đường khép bậc 1. Các góc đối diện lần lượt là (30,30), (10,6), (30,10) ứng với góc đầu (20,20), (0,0), (20,0). Ca cuối dùng chiều rộng trống. Undo và Redo cho số đối tượng 3 → 2 → 3. Dùng `--render-4` với ba hình đặt lại gần gốc, thấy đủ ba hình ở góc nhìn trên và phối cảnh.
- SHA-256 của EXE là `a767c337beccdbf388c567b2cb2b38fc0adc43939e01ad53ac6f36fa311637d2`. DLL là `09637c43792c37fcfed483a93249e65b36435af54329f17cfc983747d3edc5e1`. ZIP là `70f3ce2e15f1eb80711f7bc84c07b3851a79f9e66c267b9542aa40875b1a1c66`.
- Bản thử debug chưa thay bản cài. Chưa kiểm tra trực tiếp cửa sổ desktop với chuột thật. Chưa chứng minh tương đương BRep trên mọi mặt, đặc biệt hướng AtAngle hiện tính theo mặt phẳng dựng. Full tính hai nhánh từ các mẫu hình chiếu, chưa có kiểm chứng liên kết History khi đổi nguồn. Cần thử tay hướng mũi tên, snap qua đường nối, quét chọn và từng bước ngoài bộ ca trên.
