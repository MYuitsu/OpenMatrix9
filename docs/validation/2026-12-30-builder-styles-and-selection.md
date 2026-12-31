# Thư viện Builder và tùy chọn sau khi chọn nguồn · 30/12/2026

## Kết quả và cách tái hiện

1. Mở Signet, Eternity hoặc Knot. Lưu mẫu qua bảng Styles hoặc nhập `StyleSave=Mẫu 01`. Thay thông số rồi mở lại qua Open hoặc `Style=Mẫu 01`. Mỗi lệnh có tệp riêng, vẫn đọc được định dạng cũ. Khi đã chọn rail, mở mẫu giữ cỡ của rail. Khi chưa có rail, khôi phục đồng thời hệ cỡ và trị số. Nếu mẫu cũ chỉ đổi hệ, dùng phép chuyển cỡ như khi sửa trực tiếp. Không lấy hình học tạm khi rê chuột. Mở mẫu chỉ cập nhật một lần khi thông số đổi. Bấm lại cùng mẫu không tăng số lần cập nhật. Apply tạo một bước Undo.
2. Chọn đường thẳng rồi mở Scale từ History. Sau khi đổi Copy, nhãn cũ từng hiện cho đến sự kiện tiếp theo. Bấm lần nữa theo nhãn cũ có thể tắt Copy và biến đổi đường gốc. Bài kiểm thử đọc phản hồi ngay sau lần bấm đầu đã tái hiện lỗi. Scale 3D, 2D, 1D, Rotate, Rotate3D và Mirror giờ hiển thị giá trị hiện tại ngay trong phản hồi đó.
3. Chọn đường kín bất đối xứng qua (1,2), (9,2), (9,4), (8,5), (1,5). Trong Profile, đặt Width=4, Height=2, Fit=Yes, Origin=Yes. Trước sửa, biên ngang từ −1,7 đến 2,3 mm do phép co giãn lấy trung bình điểm mẫu làm tâm. Sau sửa, biên từ −2 đến 2 mm và đáy ở y=0. Khi Origin=No, tâm đáy vẫn ở (5,2). Phép co giãn dùng chung tâm với Origin và tính các hệ số một lần trước vòng lặp.
4. Profile nằm tại Tools ô 19 theo mã BuilderProfile. Đã điều chỉnh trợ giúp trong gói và bổ sung hướng dẫn lưu, mở cho ba Builder. Lệnh Bail Creator vẫn dùng Style để chọn kiểu móc. Thư viện Rail Profile giữ cơ chế riêng.

Nguồn đối chiếu gồm [bảng chức năng theo manual](2026-12-12-builder-manual.md), [danh mục lệnh](2026-12-30-command-routes.md), trợ giúp LAMYNUS cho [Signet](../../addons/matrix/addon/commands/Builder/BuilderSignet.md), [Eternity](../../addons/matrix/addon/commands/Builder/BuilderEternity.md), [Knot](../../addons/matrix/addon/commands/Builder/BuilderKnot.md), [Profile](../../addons/matrix/addon/commands/Tools/BuilderProfile.md) và [Scale 3D](../../addons/matrix/addon/commands/Transform/TransformScaleScale3D.md).

## Cửa sổ Windows

Cửa sổ thử dùng tài liệu Untitled, tệp bố cục và cấu hình riêng trong build/logs/builder-mouse-20261230-1640. Dùng con trỏ hệ điều hành qua Windows SendInput. Kiểm tra hình học của phiên Scale bằng lamynus_state qua cầu nối chỉ đọc. Không ghi vào tài liệu làm việc của người dùng. Chưa kiểm phần cứng chuột hoặc chuyển DPI giữa hai màn hình.

- Trước sửa, dùng menu mở Signet, lưu style-1 rộng 12 mm, đổi sang 9 mm, mở lại và xem 12 mm trong CMD và bảng. Sau Apply và Undo, dùng Icon History mở Signet, đổi rộng thành 8 mm, lưu style-2. Hủy, nhập Signet trong CMD, mở style-2, Start và xác nhận. Xem trước có đường kính 17,3196 mm, đỉnh 21,7196 × 8 mm. Hai mẫu có 17 thông số mỗi mẫu.
- Trước sửa, menu Scale với đường chọn sau khi mở lệnh giữ bản gốc và tạo bản sao ×2. Khi lặp qua History với nguồn chọn sẵn, bấm lại theo nhãn chậm đã làm thay đổi đường gốc. So sánh với Copy=Yes nhập từ CMD cho thấy hai thực thể dù nhãn còn hiện No. Đã Undo về tài liệu trống.
- Sau sửa, bấm hai điểm trong hình chiếu bằng để tạo đường 10,10078387458 mm. Dùng menu mở Scale rồi chọn nguồn, bật Copy bằng chuột, chọn gốc ở pixel (624,331) và nhập 2. Undo rồi dùng Icon History với nguồn đã chọn. Undo rồi nhập Scale và Copy=Yes ở CMD. Cả ba lần đều giữ đường gốc và có thêm đường 20,20156774916 mm. Nhãn đổi ngay sau thao tác, số bước Undo tăng một. So sánh ba tệp fixed-menu.json, fixed-history.json và fixed-cmd.json cho cùng phép đặt và tỉ lệ. Gốc chọn gần điểm 0 nên độ dời x, y lần lượt là 0,05452 và −0,02296 mm.
- Sau sửa, ở CMD mở Signet, nạp style-2 và lưu bằng `StyleSave=LAMYNUS 8 mm`. Tệp mẫu mới khớp toàn bộ 17 giá trị. Bấm Start và xác nhận. Undo, bấm Icon History, nhập TopWidth=11 rồi bấm Open và chọn LAMYNUS 8 mm. Đỉnh trở về 8 mm. Undo, vào bằng menu, mở style-1 rồi Start. Chuyển 12 → 8 mm khi đang xem trước chưa tạo đối tượng hoặc Undo. Cả ba lần xác nhận đều có một đối tượng, một bước Undo, cùng phép đặt, 5.120 đỉnh và 10.240 mặt theo signet-final.json, signet-history-final.json và signet-menu-final.json. Số đỉnh và mặt chưa cho biết từng tọa độ đỉnh có trùng nhau hay không.
- Sau Undo, dán Signet khi không có ô nhập nào giữ tiêu điểm từng để CMD trống và Enter lặp lại lệnh trước. Bài idle_paste_after_undo trong pinned_command.rs tái hiện đúng bản nháp rỗng. Đã sửa để nhận một dòng không rỗng trong giới hạn bản nháp khi CMD đang rảnh. Chỉ Enter mới chạy lệnh. Giữ đường dán hình học và cơ chế nhập trong các ô đang chỉnh.
- Kiểm lại trên Windows sau khi dựng lại. Ctrl+Z sau Knot, dán Signet mà chưa bấm vào CMD. Có chữ và gợi ý trong bản nháp. Enter mở đúng lệnh, không lặp Knot. Mở lại mẫu LAMYNUS 8 mm từ phiên trước, xác nhận đỉnh rộng 8 mm và đường kính 17,3196 mm. Hủy về tài liệu trống. Xem paste-signet.json và reopen-signet.json.
- Mở Knot qua menu Builder ô 11. Bấm phải ô giữa hàng trên, lưu knot-1 với lưới `XLX/XXX` rồi xác nhận. Undo, bấm Icon History, bấm trái đổi L về X. Open chỉ hiện mẫu Knot. Bấm knot-1, ô L và hình xem trước được khôi phục. Bấm Apply. Undo, nhập Knot từ CMD, đổi SizeX thành 22 rồi nạp `Style=knot-1`. Kích thước trở về 15 × 10 mm, chưa có đối tượng hoặc Undo. Khi xác nhận, cả ba đường đều có một mesh, 1.566 đỉnh, 3.132 mặt và một bước Undo. Xem knot-menu.json, knot-history.json, knot-size22.json, knot-restored.json và knot-cmd.json.
- Lỗi Reset Grid của Knot trước sửa. Sau khi đổi ô, bấm Reset Grid hiện toàn X, lưu giá trị `XXX/XXX` và tạo hai mesh riêng với 606 và 1.020 đỉnh trong knot-before-reset.json. Lưới mặc định trống dùng một dây liên tục. Đã sửa nút để xóa giá trị như `Grid=` và giữ lại kích thước. Chỉ mã hóa các hàng khi sửa ô. Mẫu có chuỗi X tường minh vẫn dùng thuật toán lưới chỉnh tay để giữ hình đã lưu.
- Sau sửa, nạp knot-1, bấm Reset Grid rồi Apply ở cùng kích thước 15 × 10 mm. Hình xem trước trở lại dạng mặc định khi nhả chuột. LAMYNUS tạo một BRep có 88 mặt, 176 cạnh, 88 đỉnh và một bước Undo trong knot-after-reset.json. CMD thông báo đã điều chỉnh bề rộng dây từ 1 xuống 0,95 mm để tránh chồng dây. Kích thước lưới vẫn giữ nguyên.
- Mở Eternity ở menu Builder ô 1. Đặt Sizes=2, bấm Styles rồi Save. Mẫu style-1 có 13 giá trị, tách với style-1 rộng 12 mm của Signet. Sau xác nhận và Undo, bấm biểu tượng History rồi thử Sizes=1.5. Xem trước thay đổi từ 37 viên 1,5 mm thành 29 viên 2 mm sau khi nhập `Style=style-1`, giữ đường kính nhẫn 17,3196 mm. Undo sau khi tạo, gọi Eternity bằng CMD, đổi cỡ sang US 9 rồi bấm Open và style-1. Xác nhận lại ở cỡ US 7.
- So sánh et-menu.json, et-history.json và et-cmd.json sau khi bỏ các mã định danh được tạo riêng cho từng đối tượng, đá và thành phần BRep. Khớp phép đặt, thông số đá, nhãn, loại và số phần tử hình học của 59 đối tượng. 29 viên tròn 2 mm có bước góc 2π/29, sai số dưới 10⁻⁹ radian. Mỗi lần có 30 BRep, 29 mesh, một bước Undo. Đã hoàn tác và đóng cửa sổ thử. Trạng thái cuối empty-final.json có 0 đối tượng và 0 bước Undo.

## Kiểm thử giao diện và hình học

Bộ kiểm thử dùng kích thước vật lý giả lập 1600 × 1000. Lần gọi từ History trong bài hình học dùng đúng mục do thao tác menu đã tạo sau đó Undo. Mỗi lượt xác nhận số bước Undo, Redo và nguồn. Các ô Profile được bấm theo vị trí chữ hiển thị sau khi đặt một mẫu khác, so sánh đường kín và 65 điểm lấy mẫu giữa ba đường gọi. Kiểm tra kích thước 4 × 2 mm, vị trí đặt, không trùng đường giữa 14 kiểu. Kiểm tra rail 20 mm với mẫu Signet có cỡ lưu 14 mm. Kiểm tra tệp hỏng, mẫu trống, thiếu trường, không tương thích, trường sai và lỗi chuyển hệ không để lại thay đổi dở dang.

| DPI mô phỏng | Bài đạt | Lượt hoàn tất | Nhật ký trong build/logs |
|---|---|---|---|
| 100% | 12/12 | 93 | menu-dpi-library100-20261230-170641.log |
| 125% | 12/12 | 93 | menu-dpi-library125-20261230-170651.log |
| 150% | 12/12 | 93 | menu-dpi-library150-20261230-170557.log |
| 200% | 12/12 | 93 | menu-dpi-library200-20261230-170444.log |

Mỗi mức có 31 kịch bản qua ba đường gọi. Đó là các lần lặp trên cùng bộ kịch bản. 14 mẫu gồm Flat, D-Shape, Comfort, Court, Knife, Dbl Knife, Round, Bevel, Concave, Cathedral, Cushion, Euro, Channel và Signet. Kiểm tra Scale có nguồn chọn trước và sau, tập gồm đường và điểm, Rotate3D, ArrayPolar và Profile Placer. Các bài theo đường gọi kiểm tra tọa độ và trạng thái. Kiểm tra trong Rust riêng cho Rotate và Mirror kiểm tra nhãn và mặc định.

### Bấm tùy chọn khi có đối tượng đã chọn

Tại 200% mô phỏng, 21/21 nhóm đạt trong menu-dpi-selectedfinal200-20261230-172148.log. Bộ kiểm chọn sẵn hình mẫu trước khi mở từng lệnh. Dùng chuột egui trên khung nhìn cho menu và History, dùng chọn theo ID cho CMD. Từng nút được thử độc lập ở ba cửa sổ mới. Riêng lượt quét này tạo sẵn mục History và dùng mã lệnh ở CMD. Kiểm nút nhận sự kiện và đối chiếu lời nhắc, bản nháp, giá trị, số đối tượng và trạng thái lệnh. Không bao gồm SubD, Art, Render.

| Nhóm | Ô đã mở | Có nút trong lượt quét | Số tùy chọn theo ô | Lượt bấm |
|---|---:|---:|---:|---:|
| Curve | 39 | 17 | 62 | 186 |
| Surface | 24 | 15 | 39 | 117 |
| Solid | 27 | 19 | 114 | 342 |
| Transform | 40 | 21 | 29 | 87 |
| Builder | 10 | 10 | 92 | 276 |
| Tools | 3 | 3 | 27 | 81 |
| Gems | 11 | 10 | 92 | 276 |
| Setting | 6 | 2 | 13 | 39 |
| Cutters | 11 | 8 | 34 | 102 |
| Tổng | 171 | 105 | 502 | 1506 |

Có 36 lượt theo tùy chọn mà trạng thái đối chiếu không đổi. Trong đó 7 trường hợp báo thiếu đầu vào hoặc chưa có thao tác để hoàn tác. Không tính những lượt đó là kết quả hình học. Ở lượt riêng menu-dpi-lastwithsources-20261230-173111.log, đã chọn đúng nguồn và hoàn tất GemOnCrvMulti, GemOnSurface, OrientToGem, TaperBagChannel, TaperBagBetweenTwoCurves và Shell qua cả ba đường gọi. Kiểm tọa độ và hình học sau xác nhận. Đã kiểm thêm ChangeStart và Undo trên đúng đầu vào bên dưới. Số nút không đại diện cho toàn bộ tổ hợp giá trị hoặc mọi bước của từng lệnh.

Sau khi chọn hai đường thẳng 10 mm làm thành rãnh cách nhau 3 mm, thử ChangeStart. Bấm trượt giữ chế độ chọn, bấm thành thứ hai tại 10% đặt mép đầu ở x = −4 mm. Viên đầu dài 4 mm có tâm x = −2 mm cả ở xem trước và sau khi tạo. Lượt đầu ở 25% nhầm mép với tâm trong cargo-20261230-173738-767468-16180.log. Đã sửa bài kiểm và dùng 10% để đủ chỗ cho nhiều viên. Trong Shell, Undo bỏ đúng mặt đang chọn và giữ nguyên tài liệu. Chọn lại rồi tạo vỏ dày 0,5 mm từ khối lập phương cạnh 4 mm cho thể tích 32,5 mm³. Cả hai bài đạt trong cargo-20261230-173826-161037-44360.log.

Cả bốn bài Channel, ChangeStart, FilletEdge và Shell đều đạt qua ba đường gọi với DLL đã cài ở từng mức DPI mô phỏng. Xem menu-dpi-postpick100-20261230-173847.log, menu-dpi-postpick125-20261230-173857.log, menu-dpi-postpick150-20261230-173907.log và menu-dpi-postpick200-20261230-173917.log.

Lượt đầu trong menu-dpi-source200-20261230-170747.log dùng mặt phẳng cho SrfSeam và giả định Direction luôn khởi đầu bằng U. Đã đổi sang mặt trụ và so trạng thái trước và sau khi bấm. Bài hình học SrfSeam và hai nhóm nút Surface đạt trong menu-dpi-surfacefix-20261230-172113.log.

<details>
<summary>Đối chiếu mã lệnh và tùy chọn theo ô có nút</summary>

| Nhóm | Ô | Mã lệnh | Tùy chọn |
|---|---:|---|---|
| Builder | 1 | BuilderEternity | et_band, et_channel, et_channel_depth, et_culet_to_finger, et_cut, et_edge_profile, et_extra_height, et_material, et_sizes, et_spacing, et_width |
| Builder | 2 | BuilderSignet | sg_bottom_cut_angle, sg_bottom_length_scale, sg_bottom_thickness, sg_bottom_width, sg_bottom_width_scale, sg_cut_bottom, sg_edge_profile, sg_mode, sg_shank_thickness, sg_top_length, sg_top_profile, sg_top_thickness, sg_top_width |
| Builder | 5 | TextOnCurve | toc_align, toc_angle, toc_bold, toc_both_sides, toc_end_frac, toc_extrusion, toc_facing, toc_font, toc_font_other, toc_height, toc_italic, toc_mirror_x, toc_mirror_y, toc_orientation, toc_spacing, toc_start_frac, toc_text |
| Builder | 8 | Builder_Rope | rope_cap, rope_ring, rope_spacing, rope_strands, rope_twists, rope_wire |
| Builder | 13 | BuilderNautilusBuilder | nau_amount, nau_chambers, nau_flip, nau_length, nau_mode, nau_rotation, nau_shrink |
| Builder | 14 | BuilderMillWork | mw_depth, mw_mode, mw_shape, mw_size, mw_spacing |
| Builder | 15 | BuilderMillArea | mla_angle, mla_cross, mla_depth, mla_mode, mla_spacing, mla_width |
| Builder | 16 | BuilderMillWorkC | mw_depth, mw_length, mw_mode, mw_size, mw_spacing |
| Builder | 18 | BuilderGallery | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |
| Builder | 20 | BuilderGallery | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |
| Curve | 21 | CurveFilletCurves | Radius, Join, Trim, ExtendArcsBy, Undo |
| Curve | 23 | CurveChamferCurves | Distances, Join, Trim, ExtendArcsBy, Undo |
| Curve | 26 | CurveFreeFormThroughPoints | Degree, CurveType, Knots |
| Curve | 27 | CurveExtendCurveExtendCurve | Type |
| Curve | 28 | CurvePolygonCenterRadius | NumSides, Mode, Edge, Star, Vertical, AroundCurve |
| Curve | 29 | CurveSpiral | Flat, Vertical, AroundCurve |
| Curve | 30 | CurveHelix | Vertical, AroundCurve |
| Curve | 31 | CurvePointObjectSinglePoint | Multiple |
| Curve | 36 | OthersCurveDivideCurve | Length, Split, MarkEnds |
| Curve | 38 | CurveTweenCurves | Number, MatchMethod, SampleNumber, Flip, Undo |
| Curve | 41 | CurveFreeFormControlPoints | Degree, PersistentClose |
| Curve | 45 | CurveFreeFormSketch | Closed, Planar, OnSurface, OnMesh |
| Curve | 50 | CurveConvertCurveToLines | Output, DeleteInput, Angle, Tolerance, MinimumLength, MaximumLength |
| Curve | 52 | CurveCurveEditToolsMatch | Continuity, PreserveOtherEnd, AverageCurves, Join, Merge, Undo |
| Curve | 55 | CurveCurveEditToolsSoftEdit | Distance, Copy, FixEnds, Undo |
| Curve | 57 | CurveBlendCurvesArcBlend | AlternateSolution, RadiusDifference, Join, Undo |
| Curve | 59 | CurveMeanCurve | AdjustCurveDirections, Undo |
| Cutters | 1 | BuilderGemCutter | cutter_z_offset, girdle_scale, girdle_width, lower_depth, lower_taper, seat_size, top_height |
| Cutters | 2 | BuilderGemCutterLibrary | lib_scale_xy, lib_scale_z, lib_style |
| Cutters | 3 | BuilderChannelBuilder | ch_bottom, ch_extension, ch_top, ch_width, ch_zoffset |
| Cutters | 4 | BuilderMicroProngCutter | mp_depth, mp_height, mp_overlap, mp_width |
| Cutters | 5 | BuilderBrightCutChannel | bcc_width, ch_bottom, ch_extension, ch_top, ch_zoffset |
| Cutters | 6 | BuilderBrightCutter | bc_depth, bc_extension, bc_height, bc_offset, bc_width |
| Cutters | 8 | OthersCuttoFingerRail | ftr_length |
| Cutters | 9 | BuilderPlaneandCubeCutters | cube_mode, cube_x, cube_y, cube_z |
| Gems | 6 | BuilderGemOnCrvMulti | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel |
| Gems | 7 | BuilderGemProfile | Width, Height, Add, Reset, Enter, Cancel |
| Gems | 8 | BuilderGemGuides | BezelProfile, ProngPoints, Culet, North, Reset, Enter, Cancel |
| Gems | 9 | BuilderOrientToGem | ScaleToGem, Apply, Cancel |
| Gems | 10 | BuilderHalo | Length, Width, Spacing, Count, FromCenter, Height, Angle, Metal, ProngsMeshed, BRep, Reset, Apply, Cancel |
| Gems | 11 | BuilderGemOnSurface | Size, Spacing, Angle, VerticalOffset, Flip, Reset, Enter, Cancel |
| Gems | 13 | BuilderEmerald | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel |
| Gems | 14 | BuilderBaguette | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel |
| Gems | 15 | BuilderTaperBagChannel | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Lengths, Aspect, Angles, ChangeStart, Apply, Cancel |
| Gems | 16 | BuilderTaperBagBetweenTwoCurves | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Apply, Cancel |
| Setting | 3 | TSClayBezel | sdb_angle, sdb_base, sdb_boolean, sdb_dome_height, sdb_height, sdb_lip, sdb_placement, sdb_scale, sdb_seat_angle, sdb_seat_length, sdb_top |
| Setting | 4 | BuilderPullToRail | ptr_gap, ptr_zone |
| Solid | 17 | SolidTube | Tangent, AroundCurve, FitPoints, 3Point, 2Point, BothSides, Diameter, Undo, Cancel |
| Solid | 18 | SolidPyramid | Circumscribed, Star, Edge, AroundCurve, NumSides, Solid, Undo, Cancel |
| Solid | 19 | SolidCone | Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel |
| Solid | 20 | SolidTruncatedCone | Tangent, AroundCurve, FitPoints, 2Point, 3Point, Solid, Diameter, Undo, Cancel |
| Solid | 21 | SolidBoss | Undo, Cancel |
| Solid | 29 | SolidShell | Thickness, Undo, Cancel |
| Solid | 31 | SolidBooleanSplit | DeleteInput, Undo, Cancel |
| Solid | 32 | SolidCreateSolid | DeleteInput, Undo, Cancel |
| Solid | 33 | SolidGVDMultiPipe | ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel |
| Solid | 34 | SolidBoxDiagonal | Diagonal, 3Point, Vertical, Center |
| Solid | 35 | SolidBox3PointsHeight | Diagonal, 3Point, Vertical, Center |
| Solid | 36 | SolidBoxVerticalBase | Diagonal, 3Point, Vertical, Center |
| Solid | 37 | SolidBoxCenterofBaseCornerHeight | Diagonal, 3Point, Vertical, Center |
| Solid | 38 | SolidSphere2Points | Center, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 39 | SolidSphere3Points | Center, 2Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 40 | SolidSphere4Points | Center, 2Point, 3Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel |
| Solid | 41 | SolidSphereAroundCurve | Center, 2Point, 3Point, 4Point, Vertical, FitPoints, Tangent, Cancel |
| Solid | 42 | SolidSphereTangenttoCurves | Point, Undo, Cancel |
| Solid | 43 | SolidSphereFitSpheretoPoints | Center, 2Point, 3Point, 4Point, Vertical, AroundCurve, Tangent, Cancel |
| Surface | 17 | SurfaceRailRevolve | ScaleHeight |
| Surface | 20 | SurfaceTweenSurfaces | NumberOfSurfaces, MatchMethod, SampleNumber |
| Surface | 21 | SurfaceFilletSurfaces | Radius, Extend, Trim, Split |
| Surface | 22 | SurfaceVariableFilletBlendChamferVariableFilletSurfaces | Radius |
| Surface | 23 | SurfaceChamferSurfaces | Distances, Extend, Trim, Split |
| Surface | 24 | SurfaceVariableFilletBlendChamferVariableChamferSurfaces | Distance |
| Surface | 25 | SurfaceOffsetSurface | FlipAll, Loose, Tolerance, BothSides, DeleteInput, Distance |
| Surface | 26 | SurfaceVariableOffsetSurface | SetAll, AddHandle, Flip, CopyHandle, LinkHandles |
| Surface | 27 | SurfaceSurfaceEditToolsMerge | Smooth, Tolerance, RoundnessFactor |
| Surface | 31 | SurfaceSurfaceEditToolsSplitatIsocurve | Direction, Toggle |
| Surface | 32 | SurfaceExtendSurface | Type |
| Surface | 33 | SurfaceExtrudeCurveNormalToSurface | Direction |
| Surface | 36 | SurfaceSurfaceEditToolsSoftEdit | DirConstraint, UDistance, VDistance, FixEdges, Copy |
| Surface | 37 | SurfacePlaneCuttingPlane | 3Point |
| Surface | 38 | SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam | Direction |
| Tools | 2 | BuilderProfilePlacer | Mode, Shape, Count, TopWidth, TopHeight, SideWidth, SideHeight, BottomWidth, BottomHeight, Tilt, Twist, Roll, XOffset, YOffset, Orientation, AddedStations, ZOffset |
| Tools | 3 | BuilderOutsideRingRail | Shape, TopThickness, SideThickness, BottomThickness, Lock |
| Tools | 19 | BuilderProfile | Shape, Width, Height, Fit, Origin |
| Transform | 1 | TransformScaleScale3D | Copy |
| Transform | 2 | TransformScaleScale2D | Copy |
| Transform | 3 | TransformScaleScale1D | Copy |
| Transform | 4 | TransformScaleNonUniformScale | Copy |
| Transform | 5 | TransformOrient2Points | Copy, Scale |
| Transform | 6 | TransformOrient3Points | Copy, Scale |
| Transform | 7 | TransformRotate3D | Copy |
| Transform | 8 | TransformBend | Symmetric |
| Transform | 9 | TransformArrayPolar | Angle, NumberOfItems, Origin |
| Transform | 11 | gvSmartFlow | Stretch |
| Transform | 12 | gvSmartFlowRigid | Stretch |
| Transform | 15 | TransformSmartPattern | Orient |
| Transform | 18 | TransformSymmetry | Axis |
| Transform | 21 | TransformArrayAlongCurve | Orient |
| Transform | 26 | TransformFlowAlongCurve | Rigid, Stretch |
| Transform | 29 | TransformSetPoints | X, Y, Z |
| Transform | 30 | TransformScaleScaleByPlane | Copy |
| Transform | 32 | TransformTaper | Flat, Infinite |
| Transform | 33 | TransformShear | Copy |
| Transform | 37 | TransformOrientRemaptoCPlane | Copy |
| Transform | 38 | TransformMoveUVN | Copy |

</details>

## Bản dựng và nhật ký

- LAMYNUS debug trong target/debug, gói Matrix trong target/debug/addons/lamynus_matrix. SHA-256 của DLL dùng để kiểm thử là `2060C13D7032BFFC79EDEDC1E4AACD703CD087EDFDE262F8DB929B05AD47D1CE`. Không thay bản release.
- Các tệp sau nằm trong build/logs với tiền tố `cargo-20261230-`. Builder Commands và Styles 10 + 9 bài đạt ở lượt đầu `164840-205744-9076.log`. Bài Copy thất bại `165524-752566-7716.log`, sau sửa 7 đạt `165540-317691-30192.log`. Profile lệch tâm `170205-159218-16368.log`, sau sửa 49 đạt `170238-206997-37852.log`. Bộ 12 bài liên kết trực tiếp `170302-630354-8796.log`. Gói Matrix `170341-267966-35424.log`. LAMYNUS debug `170739-059041-33336.log`.
- Dán văn bản sau Undo thất bại ở `171944-896526-34400.log`, đạt ở `172002-324762-45496.log`. 8 bài CMD và 22 bài clipboard đạt ở `172120-789125-41192.log`. 3 bài 3DM với helper native đạt ở `172140-552917-26576.log`. Kiểm tra phân luồng clipboard đạt ở `172125-794053-39472.log`. Bản debug sau sửa CMD ở `172145-064370-18596.log`.
- Reset Grid thất bại do giá trị XXX/XXX ở `172709-697954-44040.log`. Giá trị đã đúng nhưng xem trước chậm ở `172743-237005-13820.log` và `172806-021068-3240.log`. Sau khi đồng bộ ngay lúc nhả chuột, bài đối chiếu dữ liệu xem trước cả trước và sau khi mở lại mẫu, Reset và Grid= ở chiều rộng 23 mm đạt trong `172953-850061-46476.log`.
- Lượt cuối ở `173012-871416-3240.log` có 10 bài builder_commands, 9 bài builder_styles, 8 bài pinned_command đạt. Trong bộ builder_commands có một bài SubD tự động đi kèm, không tính vào phạm vi yêu cầu. Không mở các menu SubD, Art và Render trong cửa sổ thử. Bản debug kiểm bằng chuột trên Windows `173016-262026-45708.log`.
- Sau sửa Reset Grid, 4 bài mẫu qua ba đường gọi đạt ở từng mức 100%, 125% và 150% trong menu-dpi-grid100-20261230-173153.log, menu-dpi-grid125-20261230-173133.log và menu-dpi-grid150-20261230-173203.log. Ở 200%, 12 bài ban đầu và 6 bài bổ sung với đủ nguồn đều đạt trong menu-dpi-lastwithsources-20261230-173111.log.
- Sau khi định dạng bài kiểm, hai bài ChangeStart và Shell đạt lại trong `173940-181459-45612.log`. Đã dựng lại LAMYNUS debug với cấu hình thông thường sau lượt thử ở `174001-122659-42740.log`. Không đổi mã ứng dụng kể từ lần kiểm Windows cuối.
