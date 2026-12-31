# Kiểm tra chuột và bàn phím Surface trên LAMYNUS

## Phạm vi ngày 27/12/2026

Đã rà 38 mục của LAMYNUS-L2-03-17 trong [danh mục Surface](../../crates/lamynus-app/src/surface_menu.rs). Hai mục History dùng chung biểu tượng với Sweep 1 và Sweep 2. Gói Matrix có 36 mã tương ứng và bốn mã bổ sung. Bảng dưới là các thao tác cần kiểm tra, không phải chứng nhận đã thử tay từng bước.

Nguồn chính là 40 đoạn trích trong các thư mục L3 từ [Matrix 8 Book 1](../../manuals/matrix8_book_1.pdf), trang PDF 180–218. Các trang giáp ranh có hai cột, có mục lặp. [Matrix 9 Addendum](../../manuals/matrix9.0_addendum.pdf) trang 69–70 có ví dụ Revolve. Phần Emboss trang 81–82 và Clayoo trang 42 không quy định phím tắt thay thế cho Surface. Khi manual không nêu chữ tắt, chữ gạch dưới là phím nhập nhanh của LAMYNUS.

## Thử chung

- Chạy từng ca với gói Matrix bật và tắt khi có lệnh tích hợp. Thử chọn trước và chọn sau. Chạy lại trên cùng dữ liệu bằng Enter rồi bằng nhấp phải trong vùng vẽ. So sánh lời nhắc, số mặt, lựa chọn, Undo và thông số.
- Khi đang gõ, gửi bản nháp một lần. Khi trống, xác nhận bước hiện tại nếu hợp lệ. Thiếu dữ liệu phải tiếp tục hỏi. Kéo phải để điều hướng, giữ nội dung đang gõ. Không xác nhận thêm sau khi lệnh đã tạo kết quả.
- Kiểm tra nhấp trái, Ctrl bỏ chọn trong danh sách, Ctrl + Shift chọn cạnh con được hỗ trợ, rê xem trước, Esc để hủy. Xem [hướng dẫn thao tác](../../addons/matrix/addon/surface-input.md).

| L3 | Mục và trợ giúp | Lệnh | Trang PDF | Thao tác cần kiểm tra |
|---|---|---|---|---|
| 001 | [Sweep 1](../../addons/matrix/addon/commands/Surface/SurfaceSweepSweep1Rail.md) | `Sweep1` | 180–183 | Chọn ray rồi các tiết diện. Xác nhận danh sách. Kéo điểm nối hoặc nhấp mũi tên trên tiết diện kín. Chỉnh tùy chọn và xác nhận. |
| 002 | [Sweep 1 History](../../addons/matrix/addon/commands/Surface/SurfaceSweepSweep1Rail.md) | `gvSweepHistory` | 183 | Chọn ray rồi tiết diện. Xác nhận để chuyển sang Flip và Closed nếu có. F đảo chiều. Xác nhận để tạo. |
| 003 | [Sweep 2](../../addons/matrix/addon/commands/Surface/SurfaceSweepSweep2Rails.md) | `Sweep2` | 184–186 | Chọn hai ray theo thứ tự rồi các tiết diện. Xác nhận, chỉnh điểm nối hoặc AddSlash và xác nhận lại. |
| 004 | [Sweep 2 History](../../addons/matrix/addon/commands/Surface/SurfaceSweepSweep2Rails.md) | `gvSweep2History` | 186 | Chọn hai ray rồi tiết diện. Xác nhận. Dùng F, C khi cho phép hoặc S để chọn cặp điểm Slash. |
| 005 | [Profile Sweep](../../addons/matrix/addon/commands/Surface/SurfaceSweepProfileSweep.md) | `gvProfileSweep` | 187–188 | Chọn ring rail và các profile rồi xác nhận. Cần kiểm tra riêng liên kết với Profile Placer. |
| 006 | [Rebuild](../../addons/matrix/addon/commands/Surface/OthersSurfaceRebuild.md) | `Rebuild` | 188–189 | Chọn mặt NURBS. Đặt bậc và số điểm rồi xác nhận. |
| 007 | [Blend Surface](../../addons/matrix/addon/commands/Surface/SurfaceBlendSurface.md) | `BlendSrf` | 189–192 | Nhấp hai cạnh. Kéo tay nắm, Shift chỉnh cả hai đầu, Alt chỉnh góc. Xác nhận. |
| 008 | [Variable Blend Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceVariableFilletBlendChamferVariableBlendSurfaces.md) | `VariableBlendSrf` | 192–193 | Chọn phía giữ trên mỗi mặt. Nhấp để nhập số, kéo để chỉnh, thêm hoặc bỏ tay nắm. Xác nhận. |
| 009 | [Loft](../../addons/matrix/addon/commands/Surface/SurfaceLoft.md) | `Loft` | 193–195 | Chọn tiết diện theo thứ tự. Đặt kiểu, kéo điểm nối, nhấp mũi tên đảo chiều. Thử Natural và Automatic. |
| 010 | [Curve Network](../../addons/matrix/addon/commands/Surface/SurfaceCurveNetwork.md) | `NetworkSrf` | 195–196 | Chọn hai họ đường, chỉnh dung sai rồi xác nhận. |
| 011 | [Shrink Trimmed Surface](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsShrinkTrimmedSurface.md) | `ShrinkTrimmedSrf` | 196 | Chọn mặt đã cắt rồi xác nhận. Cần mẫu có biên cắt thật. |
| 012 | [Patch](../../addons/matrix/addon/commands/Surface/SurfacePatch.md) | `Patch` | 196 | Chọn điểm và đường biên, chỉnh tham số rồi xác nhận. |
| 013 | [Planar Curves](../../addons/matrix/addon/commands/Surface/SurfacePlanarCurves.md) | `PlanarSrf` | 197 | Chọn đường kín đồng phẳng và xác nhận. [Đã kiểm hai biên lồng nhau và diện tích còn lại](2026-12-30-menu-mouse.md#curve-surface-solid). |
| 014 | [Edge Curves](../../addons/matrix/addon/commands/Surface/SurfaceEdgeCurves.md) | `EdgeSrf` | 198 | Chọn các đường mép rồi xác nhận. Nhấp phải từ tâm thuộc Plane ở cột kế bên. |
| 015 | [Plane from Corners](../../addons/matrix/addon/commands/Surface/SurfacePlaneCornertoCorner.md) | `Plane` | 198–199 | Nhấp trái biểu tượng để đặt góc, nhấp phải biểu tượng để đặt tâm. Shift khóa hình vuông. Thử nhập 20,20 → 10 → 6 và 20,20 → 10 → Enter. |
| 016 | [Untrim](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsUntrim.md) | `Untrim` | 199 | Chọn mặt có biên cắt rồi xác nhận. Cần mẫu có biên cắt thật. |
| 017 | [Surface Extrude All](../../addons/matrix/addon/commands/Surface/SurfaceGVDExtrudeAll.md) | `ExtrudeCrv` | 199–201 | Chọn đường, đặt khoảng đùn rồi xác nhận. |
| 018 | [Rail Revolve](../../addons/matrix/addon/commands/Surface/SurfaceRailRevolve.md) | `RailRevolve` | 202–203 | Chọn profile, ray và hai đầu trục theo thứ tự. |
| 019 | [Sweep 4](../../addons/matrix/addon/commands/Surface/BuilderFourProfileSweep.md) | `gvFourProfileSweep` | 203 | Chọn ring rail và bốn profile, xác nhận. |
| 020 | [Fillet Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceFilletSurfaces.md) | `FilletSrf` | 203–204 | Chỉnh bán kính, chọn phía giữ trên mỗi mặt. Kiểm tra khi nhấp thứ hai đã tạo kết quả. |
| 021 | [Variable Fillet Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceVariableFilletBlendChamferVariableFilletSurfaces.md) | `VariableFilletSrf` | 204–205 | Chọn phía giữ, nhấp hoặc kéo tay nắm. Thử FromCurve và FromTwoPoints rồi xác nhận. |
| 022 | [Chamfer Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceChamferSurfaces.md) | `ChamferSrf` | 205–206 | Chỉnh khoảng vát, nhấp phía giữ trên hai mặt. |
| 023 | [Variable Chamfer Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceVariableFilletBlendChamferVariableChamferSurfaces.md) | `VariableChamferSrf` | 206–207 | Chọn hai phía giữ, nhập khoảng vát hoặc kéo tay nắm và xác nhận. |
| 024 | [Offset Surface](../../addons/matrix/addon/commands/Surface/SurfaceOffsetSurface.md) | `OffsetSrf` | 207 | Chọn các mặt và xác nhận. Nhấp để đảo từng mặt hoặc FlipAll. D nhập khoảng cách. |
| 025 | [Variable Offset Surface](../../addons/matrix/addon/commands/Surface/SurfaceVariableOffsetSurface.md) | `VariableOffsetSrf` | 207–208 | Nhấp để nhập, kéo để chỉnh khoảng cách. Thử LinkHandles, UnlinkHandles, CopyHandle và RemoveHandle. |
| 026 | [Tween Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceTweenSurfaces.md) | `TweenSurfaces` | 208–209 | Chọn hai mặt, chỉnh NumberOfSurfaces, MatchMethod và SampleNumber, xác nhận. |
| 027 | [Merge Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsMerge.md) | `MergeSrf` | 209 | Chọn lần lượt hai mặt. Kiểm tra kết quả ngay sau lần chọn thứ hai. |
| 028 | [Match Surfaces](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsMatch.md) | `MatchSrf` | 209–211 | Nhấp gần cạnh sửa rồi cạnh đích. Chỉnh Continuity và xác nhận. |
| 029 | [Drape](../../addons/matrix/addon/commands/Surface/SurfaceDrape.md) | `Drape` | 211–212 | Kéo khung hoặc nhấp hai góc. Thử với vật thể hiện và với danh sách chọn trước. Undo một lần. |
| 030 | [Sweep Multi](../../addons/matrix/addon/commands/Surface/SurfaceSweepSweepMultiRail.md) | `gvfourSweep` | 212–213 | Mở lệnh, chọn 2–4 ray và xác nhận, chọn ít nhất hai tiết diện và xác nhận. Kiểm tra riêng trường hợp đã chọn sẵn từ ba đường. |
| 031 | [Split at Isocurve](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsSplitatIsocurve.md) | `Split` | 214 | Chọn mặt và xác nhận. Toggle đổi U/V, nhấp nhiều đường, Undo bỏ bước cuối, xác nhận. |
| 032 | [Extend Surface](../../addons/matrix/addon/commands/Surface/SurfaceExtendSurface.md) | `ExtendSrf` | 214–215 | Nhấp cạnh, nhập độ dài hoặc nhận mặc định. |
| 033 | [Extrude Normal to Surface](../../addons/matrix/addon/commands/Surface/SurfaceExtrudeCurveNormalToSurface.md) | `Fin` | 215 | Chọn đường trên mặt, chọn mặt, nhập chiều cao hoặc nhấp điểm. |
| 034 | [Unroll Surface](../../addons/matrix/addon/commands/Surface/SurfaceUnrollDevelopableSrf.md) | `UnrollSrf` | 215 | Chọn mặt và xác nhận. |
| 035 | [Soft Edit](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsSoftEdit.md) | `SoftEditSrf` | 216–217 | Chọn mặt và hai điểm. Đặt DirConstraint và xác nhận. Thử FixEdges và Copy. |
| 036 | [Cutting Plane](../../addons/matrix/addon/commands/Surface/SurfacePlaneCuttingPlane.md) | `CutPlane` | 217 | Chọn vật và xác nhận. Đặt các cặp điểm hoặc 3Point. Xác nhận khi xong. |
| 037 | [Adjust Closed Surface Seam](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam.md) | `SrfSeam` | 217 | Chọn mặt kín. Rê và nhấp vị trí nối mới. |
| 038 | [Set Surface Tangent](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsSetSurfaceTangent.md) | `SetSurfaceTangent` | 218 | Nhấp cạnh hoặc chọn mặt rồi chọn cạnh. Đặt hai điểm xác định hướng. |
| Gói | [Revolve](../../addons/matrix/addon/commands/Surface/SurfaceRevolve.md) | `SurfaceRevolve` | 200–201 | Chọn đầu trục, Enter dùng hướng Z của CPlane. Nhập góc hoặc nhấp. |
| Gói | [Heightfield from Image](../../addons/matrix/addon/commands/Surface/SurfaceHeightfieldfromImage.md) | `SurfaceHeightfieldfromImage` | 212–213 | Chọn ảnh rồi kéo khung hoặc nhập chiều dài. Shift giữ tỉ lệ. |
| Gói | [Smash](../../addons/matrix/addon/commands/Surface/SurfaceSmash.md) | `SurfaceSmash` | Chưa có trích đoạn riêng | Chọn mặt, xác nhận và đối chiếu kết quả trải gần đúng. |
| Gói | [Refit to Tolerance](../../addons/matrix/addon/commands/Surface/SurfaceSurfaceEditToolsRefittoTolerance.md) | `SurfaceSurfaceEditToolsRefittoTolerance` | Chưa có trích đoạn riêng | Chọn mặt, đặt dung sai và bậc rồi xác nhận. |

## Bằng chứng và giới hạn

Đã chạy trên Windows x64 ở bản debug, mốc ban đầu `3d386294d`. Có 177 ca đạt sau khi loại các lượt chạy trùng. Không tính benchmark tốc độ Curve.

| Nhóm | Ca đạt | Nhật ký cục bộ trong build/logs |
|---|---:|---|
| Tương tác add-on, thanh công cụ, điều hướng | 15 + 16 + 17 | cargo-20261227-132708-177821-56764.log |
| Toàn bộ surface_menu, surface_aliases, sweep2_cmd | 63 + 2 + 1 | cargo-20261227-133008-674687-49748.log |
| Sweep 2 qua DLL đã đóng gói | 1 | cargo-20261227-132812-661244-16100.log |
| Thư viện Surface, gói Matrix | 56 + 6 | cargo-20261227-131324-066280-64500.log và cargo-20261227-131344-033658-58048.log |

Để chạy lại ca DLL, đặt LAMYNUS_NATIVE_ADDON trỏ tới lamynus_matrix.dll đã giải nén từ gói Matrix có bật export, rồi dùng `python tools/cargo_logged.py test -j 2 -p lamynus-app --test addon_session -- sweep2_through_the_native_library --ignored --test-threads=1`. Đã kiểm tra 375 tệp ZIP và đối chiếu DLL trong cấu hình riêng với ZIP. SHA-256 của DLL là `15e01b678c2f49b8f4d7a39a5b09829e82a68ad3fa0edace04083966be215361`.

- [Kiểm thử cửa sổ](../../crates/lamynus-app/tests/addon_session.rs) so sánh Enter và nhấp phải ngay lời nhắc đầu của 40 mã Matrix Surface và kiểm tra lại 59 mã Curve. Bài chạy tạo hình Surface/Solid trừ Shrink, Untrim và Heightfield bên Surface. Heightfield có mẫu PGM riêng ở thư viện.
- [Sự kiện vùng vẽ](../../crates/lamynus-app/tests/navigation_drag.rs) kiểm tra khởi động 38 mục khi chưa chọn gì, gửi kích thước Plane, kéo phải, Sweep History, kéo Drape và kéo Variable Offset. Trước khi sửa, khung chọn bỏ chọn mặt gốc lúc thả tay nắm. Sau khi sửa, khoảng cách thay đổi trong bản xem trước, chuột phải áp dụng và Undo khôi phục. [Thanh công cụ](../../crates/lamynus-app/tests/chrome_actions.rs) kiểm tra Plane từ tâm.
- [Thư viện Surface](../../addons/surfaces/src/tests.rs) có 56 ca đạt. [Đóng gói Matrix](../../addons/matrix/tests/package.rs) có 6 ca đạt. Thử DLL có xuất giao diện native lấy từ ZIP đã cài trong thư mục cấu hình riêng. Không dùng bản DLL do kiểm thử liên kết tĩnh tạo lại.
- Chạy lamynus.exe --mcp với gói đã bật. Plane tạo ba mặt 10 × 10, 10 × 6 và chiều rộng mặc định. Số đối tượng sau Undo, Redo và lưu lần lượt là 2, 3 và 3.
- Cần thử tay với chuột thật, DPI, GPU, snap và cạnh trên BRep đã trim. Cần kiểm tra lại từng bước của lệnh có chọn sẵn khi tắt gói. Chưa tái hiện đủ chỉnh đồng thời các điểm đối xứng trong Profile Placer, cập nhật toàn bộ liên kết History hay Add Shapes và các điều khiển mặt phẳng nâng cao của Blend Surface. Các phép chỉnh góc, Refit lấy mẫu và hướng tay nắm cần so hình với Matrix.
