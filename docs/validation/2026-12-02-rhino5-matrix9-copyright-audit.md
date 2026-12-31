# Rà soát nguồn Rhino 5 và Matrix 9 trong Lamynus

Ngày 02/12/2026. Mốc Git `a84c1ffc7` cùng các sửa đổi và tệp mới đang có trên máy. Phạm vi kiểm kê ban đầu gồm 25.981 đường dẫn tracked và 12 untracked không bị ignore. Matrix 8 Book 1 và Book 2 nằm trong phạm vi vì chính dự án dùng hai sách này làm tài liệu cho giao diện và lệnh Matrix 9. Các con số tệp bên dưới đếm đường dẫn, kể cả bản trùng ở nhiều chức năng.

## Tóm tắt sau khi chỉnh nguồn

| Phần | Cách LAMYNUS sử dụng | Điểm cần xét khi phân phối |
|---|---|---|
| Hình và chữ trong manual | Nhóm phát triển xem nội bộ để hiểu chức năng. | 5.877 hình và 1.130 tệp văn bản nằm trong cây Git. Người nhận bản sao cây nguồn có thể nhận cả tài liệu. |
| Main Menu và F6 | LAMYNUS giữ vị trí lệnh và phím tắt quen thuộc. Danh mục cho bản build mới nằm tại `Resources/menu/layout.json`. | Sự giống nhau về cách gọi lệnh tự nó chưa đủ để kết luận vi phạm. Riêng F6 có những macro nhiều bước và cả tập hợp nhãn, macro, điều kiện nhóm được đối chiếu bên dưới. |
| Đá và dữ liệu Gem Loader | Số đo và mô hình do người dùng tự thiết kế có thể được dùng để dựng đá. | Với mẫu tự thiết kế, quyền chia sẻ phụ thuộc vào tác giả và các thành phần đưa vào mẫu. Đối với 57 bộ dữ liệu của thư viện hãng, kiểm quyền sử dụng tập hợp đó. Việc xuất sang 3DM hoặc để công chúng tải xuống tự nó chưa chứng minh quyền của người phân phối. |
| Style LAMYNUSS | Metadata nhận diện container và phân biệt recipe lưu trong LAMYNUS với dữ liệu được chuyển từ MSS. | Style chuyển đổi tiếp tục mang hash của MSS nguồn. Cần xét nguồn của từng thư viện khi đưa vào gói. |

Điều 15 và Điều 22 của Luật Sở hữu trí tuệ Việt Nam phân biệt phương pháp hoạt động, số liệu và sự sáng tạo trong tuyển chọn, sắp xếp dữ liệu. Điều này giải thích vì sao việc giữ F6 hay vị trí quen thuộc của một lệnh có cơ sở khác với việc phát lại nguyên một tài liệu hoặc toàn bộ nội dung một thư viện. [Luật Sở hữu trí tuệ, bản hợp nhất](https://vanban.chinhphu.vn/?classid=2629&docid=219876&orggroupid=1&pageid=27160)

## Kiểm chứng sau khi sửa

Đối chiếu thứ tự cho kết quả trùng cả 441 vị trí lệnh trong 18 menu và 11 vị trí truy cập nhanh. Bản Windows debug mới nhúng layout JSON cùng bảng F6. Kiểm tra dữ liệu nhị phân không tìm thấy nội dung nguyên byte của INI cũ. Các bộ kiểm thử danh mục lệnh, phím tắt, F6 và menu Transform đều đạt. Bộ kiểm thử gói add-on Matrix đạt 4/5. Tại HEAD, manifest đã có alias `gvBuilderGemLoader` nhưng trang hướng dẫn Gem Loader còn thiếu alias này, khiến phép đối chiếu trang sinh tự động thất bại.

Sáu recipe đi kèm và 886 style chuyển đổi trên máy đã có metadata. Bộ đọc hiện tại vẫn đọc được tệp cũ. Kiểm thử chuyển đổi đọc và xuất lại đúng từng byte của 443 MSS đã cài. Bản sao 886 tệp LAMYNUSS trước khi thêm metadata nằm ở [bản sao lưu cục bộ](../../build/rhino-matrix-ip-20261202/styles-before-metadata.zip).

## Hồ sơ kỹ thuật tại thời điểm rà ban đầu

Các đường dẫn và số dòng dưới đây ghi lại checkout trước khi bỏ INI. Bản ZIP được nêu thuộc lần build tháng 11.

**`Resources/menu/MainMenu.ini:1`, `tools/export_menu_assets.py:217`, `crates/lamynus-app/src/addons.rs:85`** — Exporter ghi lại INI đầu vào sau khi chuẩn hóa khoảng trắng cuối dòng. So với `Config/MainMenu.ini` của bản Matrix90 đã cài, 531 dòng khớp theo thứ tự trong 592 dòng nguồn và 625 dòng LAMYNUS. Bảng chứa cách chọn và sắp xếp cả bộ menu. Rust nhúng INI. Các bản thể hiện liên quan gồm `crates/lamynus-app/src/menu_catalog.rs:2`, `rust/src/ffi.rs:48`, manifest add-on Matrix và `docs/matrix9-commands.md:3`.

**`crates/lamynus-app/assets/f6_actions.json:2`, `crates/lamynus-app/src/f6/catalog.rs:147`** — So trực tiếp với `ContextMenu.xml` của Matrix90, SHA-256 bắt đầu bằng `50eda7d08b26`. JSON có 250 nhóm, 2.281 vị trí. Trong 430 cặp nhãn/macro phân biệt của LAMYNUS, 424 cặp trùng nguyên văn khi giữ nguyên cả khoảng trắng. Một số macro có nhiều bước và tham số. Chương trình nhúng toàn bộ JSON. Tệp `Resources/menu/ContextMenu.xml` của FreeCAD là bảng riêng nhỏ hơn, có 8 nhóm và 27 mục. Xem thêm [nguồn gốc bảng F6](../plans/2026-11-22-f6-matrix9.md).

**`crates/lamynus-core/src/gem/matrix_sizes.rs:2`, `crates/lamynus-core/src/gem.rs:1149`, `crates/lamynus-app/src/ui/gem.rs:3597`** — Tác giả ghi rõ đã chép lại số đo từ metadata của thư viện đá Matrix9 và giữ thứ tự. Bảng chứa dãy kích thước, tỉ lệ độ sâu, hệ số khối lượng và biến thể đo theo góc. Gem Loader dùng bảng này. Hồ sơ đo thư viện gốc ghi 57 bộ, 1.476 dòng. Cần xem xét việc lấy toàn bộ cách tuyển chọn/sắp xếp và điều khoản sử dụng dữ liệu. Hình học facet do LAMYNUS dựng theo thủ tục ở một phần mã khác. [Hồ sơ nguồn số đo](matrix9-gem-loader-size-evidence.md)

**`crates/lamynus-exchange/src/matrix_style.rs:148` và dòng 389, `crates/lamynus-app/src/session/gem_edits.rs:168`, `addons/setting_tools/src/lib.rs:144`, `crates/lamynus-app/src/ui/clay_bezel.rs:46`** — Mã Bezel/Prong dùng dữ liệu style và các phép tính lần theo bộ xử lý style Matrix. Với Clayoo Bezel, hồ sơ ghi nhận đọc decompiler của Clay4Rhino và ClayKernel để dựng tiết diện, mặc định và tay nắm. Clayoo còn có bên cấp quyền riêng. Chưa xác lập bản sao nguyên văn của thân hàm. Cần đánh giá nguồn của biểu thức triển khai và điều khoản đúng phiên bản. [Style và hình học](2026-11-27-matrix-style-archive.md) · [Bằng chứng Clayoo](2026-12-02-clayoo-bezel.md)

**`crates/lamynus-app/src/dock_layout.rs:10`, `crates/lamynus-app/src/ui/chrome.rs:12`, `crates/lamynus-core/src/layers/category.rs:5`, `crates/lamynus-core/src/layers/preset.rs:5`** — Bố cục dock, thứ tự nhóm, palette và một số màu được mô tả theo sách hoặc ảnh Matrix. Có cả câu trong manual ở comment. Kiểm từng yếu tố đồ họa, phần diễn đạt và tổng thể màn hình. Các tên thao tác ngắn hay một màu riêng lẻ là bằng chứng yếu hơn so với toàn bộ bảng F6 hoặc một hình chép nguyên.

**Bằng chứng đóng gói thực tế.** Trong ZIP All-in-One Windows cục bộ của lượt `all-in-one-windows-final-20261123-085122`, cả tệp INI và JSON F6 ở lần rà ban đầu xuất hiện nguyên byte trong `Lamynus/lamynus.exe`, lần lượt ở offset 47.967.352 và 46.586.536. Đây là một gói cụ thể. Bảng cỡ đá được xác nhận qua đường gọi của source hiện tại. Ngày của các artifact khác nhau.

## 2. Tài liệu thương mại đang được Git theo dõi

Trong 7.901 đường dẫn `LAMYNUS_Milestones/**/reference/**`, có **5.877 PNG** và **1.130 tệp trong thư mục text**. Còn lại 894 đường dẫn gồm mục lục, liên kết, ghi chú và các vật liệu tham chiếu khác. Một mục lục chỉ trang và một ảnh nguyên bản có mức phơi lộ khác nhau. [Chỉ mục theo 785 chức năng](../../LAMYNUS_Milestones/MANUALS_REFERENCE_INDEX.md)

| Nguồn ghi trên tên tệp | PNG tracked | Tệp text tracked |
|---|---:|---:|
| Matrix 8 Book 1 | 1.960 | 473 |
| Matrix 8 Book 2 | 2.004 | 385 |
| Matrix 9 Addendum | 1.020 | 115 |
| Rhino 5 User’s Guide | 893 | 157 |

Đối chiếu các PNG với đối tượng ảnh trong bốn PDF, rồi render trang ở 150 DPI với các trường hợp cần đối chiếu cả trang. **Cả 5.877 đường dẫn đều khớp dữ liệu pixel**, tương ứng 2.354 nội dung PNG phân biệt theo SHA-256. Trong đó 5.777 đường dẫn khớp đối tượng ảnh và 100 khớp trang render. Đối chiếu từ liên tiếp xác nhận **1.129/1.130 tệp text** có ít nhất một cụm 10 từ khớp PDF sau chuẩn hóa. Tệp còn lại mang tên `m9addendum__p85-85__matrix-tools.md`. Các trích đoạn xuất hiện trong Git từ commit `7349d4ae4`. Khi chia sẻ cây nguồn hoặc lịch sử cần tính cả các tệp này. [Ví dụ truy được sách, trang và 20 hình ở một chức năng](<../../LAMYNUS_Milestones/ZAFTER - Extensions/L2-09-09 - 09-febe-clayoo-jewelry-subd-builders/L3-003 - Clayoo Bezel Around Gem/reference/REFERENCE.md>)

**Ngoài thư mục milestone** cũng có nội dung của sách. `.agents/tasks/manuals-split/sections.json` có trường xem trước văn bản. Bốn `staging/*/index.json` có mục lục, tiêu đề hoặc văn bản. `docs/core-requirements.json` chứa các bước hướng dẫn. Một số `implementation/design/M01/*/source_crosswalk.json` và `docs/validation/2026-10-16-m01-l2-01-01-docking-implementation.md` dẫn nguyên câu. Script tạo tệp có cả bước lấy text, tách hình và render trang. [Quy trình trích xuất](../../.agents/tasks/manuals-split/extract_pdf.py) · [Ghi nhận ban đầu về phạm vi sao chép](../../.agents/tasks/manuals-split/review.md)

Phép tìm cụm 12 từ ngoài các thư mục tham chiếu milestone phát hiện 25 tệp. Trong mã và bản dịch, các vị trí sau có câu mô tả, chú thích, prompt hoặc chuỗi tên lệnh giống sách. Các số dòng là điểm mở đầu để kiểm tra.

| Phần | Vị trí |
|---|---|
| Hướng dẫn và lệnh | `addons/curve_tools/src/extend.rs:4`, `addons/surfaces/src/lib.rs:4164`, `addons/matrix/addon/lang/vi.toml:1327` |
| Giao diện và chọn đối tượng | `crates/lamynus-app/src/dock_layout.rs:13`, `crates/lamynus-app/src/ui/chrome.rs:144` (danh sách nhãn), `crates/lamynus-app/tests/acceptance_viewport_selection.rs:6`, `crates/lamynus-core/src/layers/category.rs:6`, `crates/lamynus-core/src/object_info.rs:6` |
| Cutters | `crates/lamynus-core/src/cutters/boolean.rs:5`, `gem.rs:15` và dòng 137, `mod.rs:50` trong cùng thư mục |
| Settings | `crates/lamynus-core/src/settings/bead.rs:292`, `metal_piece.rs:385` và dòng 483, `prong.rs:285` và dòng 353 trong cùng thư mục |

Các trích dẫn ngắn hơn còn xuất hiện ở `crates/lamynus-app/src/superselect.rs:4`, `crates/lamynus-core/src/settings/mod.rs:34`, `settings/head.rs:1242` và `cutters/bezel.rs:27` dưới `crates/lamynus-core/src/` đối với hai mục cuối. Comment đi theo bản mã nguồn. Prompt, bản dịch và nhãn có thể còn hiển thị cho người dùng. Việc cùng xuất hiện 12 từ là tiêu chí tìm kiếm kỹ thuật, không phải ngưỡng vi phạm.

## 3. Dữ liệu riêng trên máy và đường có thể lọt vào gói

| Nơi | Nội dung và đường phát tán |
|---|---|
| `Resources/user-converted-styles/` | Có **886 tệp .lamstyle**. SHA-256 nguồn trong cả 886 tệp khớp với thư viện `Defaults/Styles` của Matrix90 đã cài, gồm 443 tên tệp .mss và 364 nội dung phân biệt. Converter giữ các trường đã giải mã và digest nguồn tại `crates/lamynus-exchange/src/lamynus_style.rs:23`. Thư mục bị Git ignore. Sáu tệp dưới `Resources/styles/` có hồ sơ do LAMYNUS tự tạo. [Mô tả hai nguồn style](../../Resources/styles/README.md) |
| Build FreeCAD cũ | `CMakeLists.txt:45` lấy đệ quy `Resources/*`, dòng 62 cài nguyên thư mục. `tools/ci/package_release.py:37` nén các tệp thực có trong plugin staging. Nếu build legacy từ checkout này với thư mục style hiện diện, các dữ liệu riêng có đường vào gói dù Git ignore. |
| Standalone và hình xem trước | `tools/ci/package_standalone.py:23` sao chép các .lamstyle khi chỉ định `--local-style-dir`; dòng 153 chặn tùy chọn trong GitHub Actions. `crates/lamynus-app/src/ui/gem_edits.rs:1565` còn đọc BMP cạnh style để hiển thị khi có. Ảnh màn hình hoặc video chụp phiên có mở style riêng vì thế cần xét nguồn ảnh đang hiển thị. |
| `ref/matrix/`, `ref/rhino5/`, `manuals/` | Matrix có 1.044 tệp trong decompiled-ui, 441 trong vb6-lite và một bản xuất C trong ghidra. Rhino có 3.525 tệp trong dnspy và 5 trong ghidra. Bốn PDF ở manuals và bản `ref/rhino5/rhino5.pdf` thuộc dữ liệu cục bộ hiện tại. Git hiện theo dõi ba tệp metadata dưới ref/rhino5. **Lịch sử** vẫn có bản đầy đủ Rhino Guide ở đường dẫn `ref/rhino5/windows_pdf_user_s_guide.pdf` (commit `5011bab58`, blob `321b2f84`, 13.533.999 byte), cùng SHA-256 với PDF trên máy. Quyết định nội bộ cho phép đúng tệp PDF không xác lập quyền tái phân phối ảnh hoặc trích đoạn của hãng. [Metadata và notice](../../ref/rhino5/SOURCES.json) |
| Icon cũ, công cụ và chứng cứ | `tools/export_menu_assets.py:263`, dòng 272 và 292 có nhánh ghi PNG đổi RGB +5, BMP gốc hoặc atlas từ Matrix.rui. `tools/extract_matrix90_reference_images.py` và `tools/shift_reference_rgb.py` tạo đầu vào. Lịch sử thử nghiệm ghi rõ từng dùng ảnh gốc và đổi màu. Catalog hiện có 602 binding trỏ tới 601 SVG, qua kiểm tra cấu trúc và hash. Việc kiểm tra SVG không đo độ giống nét vẽ với icon gốc. [Ghi nhận theo thời kỳ](../menu-execution.md) · [Đợt thay ảnh](../public-source-review.md) |

Đã xem danh sách thành viên của 65 ZIP cục bộ trong `build/` có tên khớp Lamynus, lamynus_matrix hoặc ring_sizes, gồm 48 gói tên SDK, 11 gói Standalone/All-in-One và 6 gói khác. Không thấy mục tên PDF, .mss, .lamstyle, .3dm, .rhp, thư mục manual/reference/style riêng hay các binary thương mại được tìm theo tên. Phép kiểm này chỉ đọc danh sách thành viên, ngoại trừ phép tìm hai bảng nhúng trong bản Windows nói trên. Chưa kiểm toàn bộ nội dung tải từ máy chủ phát hành, gói định dạng khác hoặc mọi gói lịch sử.

## 4. Những điểm cần phân biệt khi xử lý

- Các hồ sơ truy ngược Matrix như `tools/write_algorithm_notes.py:3`, `tools/matrix_ref_crosswalk.py`, các source map Solid và hồ sơ Rhino Undo, Sphere, Mesh trong `docs/validation/` chứa tên phương thức, địa chỉ hoặc mô tả hành vi. Danh mục chi tiết đánh dấu 79 tệp theo chỉ dấu thủ tục để kiểm lại khi phân phối source. Một địa chỉ hay một tên API tự nó không chứng minh sao chép thân hàm. So sánh các cặp dòng mã đủ dài với 4.512 tệp xuất Rhino/Matrix trên máy chưa tìm được cặp trùng theo bộ lọc. Phép này bỏ sót chuyển ngôn ngữ, viết lại, đổi tên hoặc đoạn ngắn.
- `bridge/rhino5/LamynusLayerTransfer/` tham chiếu RhinoCommon. Hai tệp .rhp tracked trong `tests/bin/` có script build probe của dự án, biên dịch C# với SDK trên máy. Có thể đối chiếu nguồn và binary trước khi phân phối probes. Với openNURBS dùng trong 3DM, kiểm đúng revision và notices của toolkit được phân phối. [Script build probe](../../tools/build-rhino5-layer-command-probe.ps1) · [Notice của revision trong repo](../../Resources/licenses/openNURBS.txt) · [Giấy phép developer tools của McNeel](https://developer.rhino3d.com/en/license/)
- Fixture `tests/fixtures/3dm/rhino5-source-ring-orientation.json:6` chứa số đo, UUID và bounding box từ mô hình do người dùng cung cấp. Nguồn quyền đối với mô hình thuộc một câu hỏi riêng. Chữ Rhino trên định dạng tệp chưa xác định chủ sở hữu mẫu trang sức. [Nguồn fixture](../../tests/fixtures/3dm/README.md)
- Tên sản phẩm **Lamynus**, tên add-on **LAMYNUS Matrix**, các tên Rhino, Gemvision, Clayoo và cách trình bày nhận diện có vấn đề nhãn hiệu riêng. Hai PNG branding do chủ dự án cung cấp và ICO được chuyển từ một trong hai. Hồ sơ này xác định người cung cấp, còn quyền với thiết kế bên trong cần chứng từ riêng. [Nguồn branding](../../Resources/branding/README.md) · [Hướng dẫn nhãn hiệu McNeel](https://www.rhino3d.com/mcneel/trademarks/)
- Xác định quyền phân phối cần giấy phép áp dụng khi mua Matrix 9, hồ sơ cho phép sử dụng tài liệu/asset và thị trường phát hành. EULA công khai của Gemvision ghi bản áp dụng khi mua có thể khác bản hiện đăng. McNeel ghi notice trên User’s Guide. Tài liệu của US Copyright Office phân biệt phần diễn đạt có thể được bảo hộ với thuật toán và chức năng theo luật Mỹ. [Gemvision EULA](https://www.gemvision.io/wp-content/uploads/2019/06/EULA-EN_website-gemvision.pdf) · [Rhino 5 User’s Guide](https://docs.mcneel.com/rhino/5/usersguide/en-us/html/webtitlepage.htm) · [Copyright Office, Circular 61](https://www.copyright.gov/circs/circ61.pdf)

## Phạm vi tái kiểm

Hai lệnh Git dưới đây liệt kê lại toàn bộ đường dẫn ảnh và văn bản milestone mà không cần đọc nội dung riêng.

```sh
git ls-files -- ':(glob)LAMYNUS_Milestones/**/reference/images/**'
git ls-files -- ':(glob)LAMYNUS_Milestones/**/reference/text/**'
```

Lúc đầu `python tools/public_source_audit.py` trả 16.387 tệp, 602 binding, 601 SVG, 0 lỗi. Hàm `public_candidates` loại đường dẫn milestone chứa `/reference/` và thư mục manuals trước khi kiểm tệp. Snapshot sạch theo công cụ này vẫn có thể chứa toàn bộ PNG và text kể trên. Đã rà tên tệp Git, mã và resource của LAMYNUS, nội dung text có thể đọc, đầu vào riêng liên quan, cấu hình cài đặt, đường nhúng và đóng gói. Cây QymCAD/vendor-research được kiểm kê đường dẫn và loại khỏi đối chiếu nội dung theo phạm vi mã LAMYNUS. Các phép dò không xác minh được thiết kế độc lập của mọi module hoặc quyền theo hợp đồng của từng người đóng góp. [Bộ lọc audit](../../tools/public_source_audit.py#L77)

Kết quả tra từng tệp nằm ở [inventory.json](../../build/rhino-matrix-ip-20261202/inventory.json). Danh mục chỉ chứa đường dẫn, trang PDF, số dòng, hash và kết quả đối chiếu. Khi chuẩn bị công bố, ưu tiên xác minh quyền đối với tài liệu tracked và hai catalog từng nhúng trong EXE tháng 11, tiếp đến bảng Gem Loader và các đường đóng gói style. Phạm vi lần rà này là xác định vị trí và bằng chứng.
