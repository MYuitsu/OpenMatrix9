# Menu Builder và TSClay (SubD): bản người dùng đã test và duyệt (12/2026)

Nhánh `test-om9-0.9.25` trở đi (gói OM9 Matrix 0.9.25+). Đây là hành vi người dùng đã chạy thử trên
máy Windows của họ và duyệt. Ghi đè mọi ghi chú cũ về menu Builder 16 lệnh và menu Clayoo.

## Menu Builder: 15 lệnh

- 13 builder Matrix 9 theo thứ tự `Resources/menu/layout.json`: Eternity, Signet, TSClay Signet Ring,
  TSClay Ring, Text on Curve, Raised Band, Award Ring, Rope, Jump Ring, Free Form Knot, Knot,
  Pattern, Nautilus.
- Thêm 2 lệnh Matrix Gold do add-on đưa lên menu (`new = true`): `BuilderBailCreator` (làm khoen) và
  `BuilderGallery` (giác lòng).
- Ba lệnh Revo Mill (`BuilderMillWork`, `BuilderMillArea`, `BuilderMillWorkC`) **không** có trên
  menu.
- Code: add-on `addons/builders` (một `lib.rs` cùng `admin_gem.rs`, `body.rs`, `extra.rs`,
  `gallery.rs`). Bản viết lại song song chia thành `rings/knots/patterns/text_rope/fonts` **không**
  được dùng; đừng thêm lại.
- Kết quả là khối B-Rep chính xác và đá là đá OM9 (bản ghi `om9.gem` có kiểu), không dùng
  voxel/SDF.
- Bảng Builder (`crates/om9-app/src/ui/builder_panel.rs`), bố cục Matrix: Input (Ring Rail/cỡ) →
  Gem Picker (cut + vòng cỡ, carat) → Options → Editing Dimensions với một thanh trượt → Enter/Esc/
  Reset.
- Thanh trượt và ô số kéo kiểu Blender (`ui/value_drag.rs`): nhấn rồi kéo, con trỏ quay vòng, Shift
  mịn, Ctrl thô, Esc/nhấp phải huỷ. Knob logarit khi khoảng giá trị rộng so với bước.
- Ô giá trị trong viewport (`builder_view_values_ui`) không hiện khi session có tay cầm riêng
  (`clay_bezel_handles`, `builder_handles`).
- Ring Rail: các ring builder của menu Builder chỉ dùng Ring Rail khi người dùng đã chọn nó. Không
  tự lấy Ring Rail của bản vẽ, khi đó dùng Ring Size của bảng.

## Menu SubD là TSClay

- Mọi lệnh SubD có mã `TSClay*` (add-on `addons/subd`, 69 lệnh, kể cả `TSClayHub`). Các mã Clayoo
  (`ClayooPrimitivesBox`, `ClayooCreationRing`, `ClayooCreationClayooBezel`, …) chỉ còn là mã icon và
  tên phụ để gõ. Chúng luôn chạy lệnh `TSClay*` tương ứng. So mã session thì dùng mã `TSClay*`.
  Ví dụ: `TSClayBezel` (alias `ClayooCreationClayooBezel`).
- Menu và nhãn không dùng chữ "Clayoo".
- Vật TSClay là lồng quad (`Geo::Cage`, `TSPLINE_BOX_CAGE_SLOT`). Không bao giờ vẽ đường chéo tam giác.
  Có chế độ Smooth (mặt giới hạn) và Box, phím Tab để chuyển.
- TSClayHub giống T-Splines 4.0:
  - Panel nổi hoặc dock (`ui/clay_toolbar.rs`).
  - Chọn Điểm/Cạnh/Mặt/Vật (A/S/D/F).
  - Gumball mỗi lúc một mode: Move W, Rotate E, Scale R, Multiple T.
  - Trục World/Object/Normal/View/CPlane/Shape/Custom.
  - Tâm Bounds/Median/Active/Individual.
  - Ctrl nhấn rồi thả rồi kéo để dời tâm gumball, nhấp đúp để về tâm mặc định.
  - Giữ Ctrl khi kéo mặt để đùn mặt.
  - Loop/Ring/Grow/Shrink, Points on Surface.
  - TSClay Smooth có thanh Độ mượt xem trước trực tiếp.
- Tắt Hub: lồng chỉ còn đường cong mặt mượt, kể cả ở Wireframe, và bỏ phần đang chọn.
- Lệnh tạo khối (Box, Plane, Sphere, Cylinder, Cone, Torus, Ring, Signet Ring) mở bảng kích thước và
  độ phân giải, có tay cầm trong viewport: mũi tên đỏ cho kích thước, đĩa vàng cho vị trí, nhấp đúp
  để gõ số.

## Kiểm tra trước khi gửi bản

- `om9 --autocheck-menu out.md` (hoặc lệnh AutoCheckMenu) chạy mọi lệnh Builder và TSClay. CI Windows
  (`release.yml`) chạy bước này và dừng build nếu có lệnh lỗi.
- Gói `addons/matrix/addon` được sinh lại:
  `OM9_UPDATE_PACKAGE=1 cargo test -p om9-addon-matrix --test package`.
- Danh mục `docs/matrix9-commands.md` được sinh lại:
  `OM9_UPDATE_CATALOG=1 cargo test -p om9-app --test command_catalog`.
- Ứng dụng và add-on phải build từ cùng một nhánh. Bảng TSClay/Builder nằm trong `om9-app`, nên gói
  add-on đứng riêng sẽ không đủ.
