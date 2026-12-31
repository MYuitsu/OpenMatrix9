# Kết quả kiểm tra 35 lệnh Gems trên mã hiện tại

Lượt chạy các bộ kiểm thử tích hợp ứng dụng Gem, với OCCT mặc định, `-j 2`, hai luồng test. Log: `L:/lamynus-gems-35-current.log`. Mỗi hàng ghi kết quả của đúng ca được nêu; một ca đạt không chứng minh toàn bộ lệnh, giao diện desktop hay tương đương Matrix. Những ca bị bỏ qua, không được chạy do lỗi biên dịch hoặc do bộ test dừng sớm được ghi chưa chạy.

Theo chỉ dẫn người dùng ngày 29/11, Gem Loader, Gem on Curve và Gem on Surface đã được kiểm tra trước đó và không chạy lại ba lệnh này; dùng bằng chứng hiện có. Không lặp thao tác kéo dock trong clip.

Lượt Pavé (`L:/lamynus-pave-batch-20261129.log`) chạy 77 ca: 74 đạt, 3 lỗi.
Hai lỗi preview do fixture không dọn texture egui; lỗi thứ ba do Spring Resize
đổi đường kính nhưng không đổi chiều sâu tương ứng. Đã sửa; lượt nhóm Springs
đạt 27/28 (`L:/lamynus-springs-fixes-batch.log`), còn lỗi làm tròn khi hệ số bằng 1.
Ca đó đạt sau sửa (`L:/lamynus-springs-bezel-fix.log`). Chưa chạy lại toàn bộ
77 ca trên mã cuối; các kết quả này không chứng minh nghiệm thu desktop.

Sau khi tách hàm dùng chung cho Springs, ca Gem Flow mang Bezel, Scallop và
Head đạt trên mã hiện tại (`L:/lamynus-flow-setting-shared-route.log`).

Đã thao tác desktop tạo đá oval, xếp 51 đá trên đường tròn và đặt hai đá
trên mặt. File quay thử `L:/lamynus-gems-demo-20261129.mp4` không dùng được: các
khung hình trích xuất đều giữ cảnh ban đầu dù thao tác đã thay đổi viewport.
Cần quay lại bằng phương pháp thu được nội dung cửa sổ cập nhật; không tính
file này là clip bàn giao. Đã đóng instance LAMYNUS dùng cho lượt quay.

Đã tạo `L:/lamynus-gems-steps-20261129.mp4` (35 giây) từ các ảnh cửa sổ chụp
sau từng thao tác thực tế, thể hiện Loader, Curve và Surface; các khung hình
đã được kiểm tra có thay đổi. Đây là video từng bước bằng ảnh tĩnh, chưa phải
clip ghi chuyển động liên tục. Phiên LAMYNUS dùng để chụp đã được đóng.

Thử ghi liên tục bằng Windows Graphics Capture trong lúc điều khiển từ một
phiên khác không thành công: helper báo đang xử lý yêu cầu khác. Không có clip
liên tục từ lượt thử này; phiên LAMYNUS đã đóng. Public source audit trên cây mã
hiện tại báo 0 lỗi (16.374 source files, 602 icon bindings, 601 SVG).

Lượt sau thu trực tiếp cửa sổ bằng Windows Graphics Capture trong tiến trình
độc lập; `L:/lamynus-gems-motion-demo.mp4` là clip H.264 113,9 giây, tăng tốc
1,5 lần sau khi cắt 12 giây chờ đầu. Đã kiểm các khung hình ở ba phần Loader,
Curve và Surface, gồm kết quả hai viên trên mặt. Không lặp kéo dock; clip là
minh họa thao tác, không thay thế nghiệm thu hình học. Đã đóng phiên LAMYNUS quay clip.

Bản standalone cục bộ `L:/lamynus-gems-private-20261129-r7/packages/Lamynus-0.3.6-202610211407-Standalone-Windows-x64.zip` chứa 443 file `.lamstyle` chuyển sẵn. ZIP được kiểm tra toàn vẹn; receipt ghi không chạy test khi đóng gói. Gói được dựng trước thay đổi Gem Follow bên dưới. Đây là ZIP chạy độc lập, chưa phải bộ cài; chuyển định dạng không chứng minh mọi style đã được LAMYNUS áp dụng hay cho phép phân phối lại dữ liệu Matrix. Log: `L:/lamynus-gems-package-r7.log`.

Gói nội bộ mới `L:/lamynus-gems-private-current/packages/Lamynus-0.3.6-202610211407-Standalone-Windows-x64.zip` được dựng sau các thay đổi Gem Springs, Channel, CMD và báo cáo liên kết trong checkout hiện tại. ZIP kiểm tra toàn vẹn và chứa 443 file `.lamstyle`; SHA-256 `9f0df69cae66c823183c5c4805e11a1c7bf4cea3d2194eabe4f9fba585048edf`. Log `L:/lamynus-gems-package-current.log`. Sau giải nén, executable trong gói đã khởi động và mở bản vẽ mẫu; có 443 file trong cây tài nguyên cạnh executable, instance kiểm thử đã đóng. Đây là ZIP portable chưa cài; chưa kiểm picker hay áp dụng style từ gói, và việc chuyển định dạng không chứng minh quyền phân phối lại.

Sau khi dựng ZIP, Object Info được sửa để đo bounding box thế giới của mesh nguồn theo placement thay vì hiện thông báo chưa đo. Ca mesh đã xoay và dời đạt (`L:/lamynus-gem-mesh-info.log`). Bản debug trên desktop đã hiển thị `5.000 × 5.000 × 3.250` cho viên mesh mẫu; instance kiểm thử đã đóng. ZIP trên chưa chứa sửa này.

Tổng cộng 443 ca đạt, 2 ca lỗi và 13 ca bỏ qua. Hai lỗi thuộc Gem on Curve (clearance trên một phần đường tròn) và Gem Springs (chọn lại mặt khi đang chọn đá). Mỗi lệnh có ít nhất một ca đại diện đạt, nhưng hai lệnh có ca khác thất bại nên không được coi là đạt toàn bộ. Sau lỗi Gem Springs, bộ Gem Placement được chạy tiếp riêng và phát hiện lỗi Curve.

Sau lượt trên, mã Gem Springs được sửa để tiếp tục chọn đá đang dở sau khi chọn lại mặt. Ca `springs_selects_surface_and_gems_after_open_and_undoes_as_one_edit` chạy riêng đã đạt (`L:/lamynus-gem-springs-fix.log`); chưa chạy lại toàn bộ bộ Pavé hoặc kiểm desktop. Với Gem on Curve, lựa chọn Start trung gian từng tạo phạm vi gần trọn vòng không đủ khe ở hai đầu trước khi End được thay đổi.

Sau đó Gem on Curve được sửa để giữ tham số trong khi cảnh báo hai đầu quá gần, xóa preview cũ và chặn Apply; thay End hợp lệ sẽ dựng lại preview. Ca `partial_circle_row_preview_and_commit_keep_round_clearance` đã đạt khi chạy riêng, bao gồm kiểm Apply bị chặn và Undo (`L:/lamynus-gem-curve-fix.log`). Chưa chạy lại toàn bộ bộ Gem Placement hoặc kiểm desktop.

Lượt chạy lại hai bộ sau sửa (`L:/lamynus-gems-35-after-fixes.log`) cho Pavé 62/62 đạt; Placement 230 đạt, 1 lỗi, 7 bỏ qua. Lỗi mới cho thấy đổi fit mode không khả thi không còn bị từ chối. Đã giới hạn việc giữ tham số tạm thời vào Start/End; hai ca cung tròn, gồm ca lỗi mới, đã đạt khi chạy riêng (`L:/lamynus-gem-circle-regression.log`). Chưa chạy lại toàn bộ Placement sau chỉnh sửa cuối hoặc kiểm desktop.

Gem Reporter: tổng carat theo công thức thương mại chỉ được cung cấp khi mọi dòng có công thức; nếu một loại không có, tổng là `None` thay vì cộng thiếu. Ca lõi với đá faceted và cabochon đã đạt (`L:/lamynus-gem-report-formula-retry.log`). Lần đầu fixture dùng cabochon không hợp lệ và thất bại; fixture đã được sửa đúng thông số, không tính lần đó là kết quả đạt. Chưa kiểm xuất báo cáo hoặc desktop có đá sau thay đổi này.

CMD: đã sửa tám ID lệnh giao diện không được nhận qua CMD; ca alias và macro đạt (`L:/lamynus-gem-cmd-ids.log`). Trên desktop, `BuilderGemReporter` đã mở được sau khi trước đó báo lệnh không hợp lệ. Bản vẽ trống hiện báo 0 viên và 0.000 ct/g (`L:/lamynus-reporter-empty-final.jpg`); ca đếm bản vẽ trống và hai viên đạt (`L:/lamynus-reporter-count.log`). Bảy ID còn lại mới được kiểm tự động. Public source audit: 16.374 file, không lỗi.

CMD nhóm Cluster/Pavé: bổ sung nhận ID menu cho Halo, Cluster, Channel, Tapered, Between, Orient và sáu lệnh Pavé; ca mở năm builder Cluster và ca sáu macro Pavé có tham số đều đạt (`L:/lamynus-canonical-0.log`, `L:/lamynus-canonical-1.log`). Orient mới kiểm ánh xạ tên. Các ID của nhóm Gem cơ bản cũng được nối cùng cách nhưng chưa kiểm riêng trong lượt này; chưa kiểm desktop các ID mới.

Gem Flow desktop: nhập `BuilderGVDGemFlow` trong bản vẽ trống đã mở panel Gem Flow. Trên `L:/lamynus-flow-desktop-fixture.lamx`, dùng `gvGemFlow`, bấm chọn một viên mesh, Base và Target là hai đường thẳng, thấy preview ở đường đích, bấm Apply và Ctrl+Z đưa viên về vị trí cũ. Đây là một ca desktop không Copy; mặt cong, setting, F6 và đối chiếu Matrix chưa kiểm. Cửa sổ kiểm thử đã đóng.

Viewport Cluster: một lượt egui mô phỏng click kiểm Halo/Cluster chọn đá giữa và Channel/Tapered/Between chọn hai đường, đều có preview (`L:/lamynus-cluster-viewport-valid.log`). Mẫu đầu có khoảng cách hai đường lớn hơn chiều dài đá mặc định nên Channel từ chối khi dựng preview (`L:/lamynus-cluster-viewport-batch.log`); desktop cũng hiện `invalid gem width exceeds length` và giữ mới một đường. Mẫu hợp lệ cách nhau 3 mm đã đạt. Desktop chưa kiểm Apply/Undo của nhóm này.

Sau phát hiện trên, Channel giữ hai đường khi preview không hợp lệ, báo lỗi trong panel và chặn Apply; sửa kích thước sẽ dựng lại preview. Ca controller chọn cả trước và sau lệnh, sửa kích thước, Apply và Undo đạt (`L:/lamynus-channel-invalid-retain.log`). Trên desktop với mẫu hai đường cách nhau 12 mm, đã chọn cả hai, thấy lỗi và Apply bị khóa, nhập chiều dài 14 mm, thấy preview hai viên, Apply và Ctrl+Z xóa hai viên vừa tạo. Cửa sổ kiểm thử đã đóng; chưa đối chiếu Matrix.

Channel CMD: có thể nhập Length và Spacing khi còn chờ chọn đường, giống panel; Enter trước khi đủ nguồn vẫn bị từ chối. Ca chọn hai đường sau khi nhập thông số và hiện preview đạt (`L:/lamynus-channel-options-before-selection.log`). Khi hai đường đã chọn mà kích thước vẫn sai, CMD giữ giá trị trung gian, tiếp tục báo lỗi đến khi kích thước hợp lệ; ca sửa từng bước, Apply và Undo đạt (`L:/lamynus-channel-incremental-cmd.log`). Các sửa CMD có sau ZIP nội bộ đã nêu.

Auto/Manual Pavé: việc đổi preset giờ chỉ thay phiên làm việc sau khi tính
preview mới thành công. Ca thử preset quá dày vượt giới hạn đã đạt: tham số,
preview và tên preset trước đó được giữ nguyên (`L:/lamynus-pave-preview-atomic.log`).
Chưa kiểm trên desktop hoặc chạy lại toàn bộ bộ Pavé sau sửa.

Halo, Cluster, Baguette Channel, Tapered Baguette Between Two Curves và Gems
Between Two Curves: preview bị ẩn và Apply bị từ chối khi đá giữa hoặc đường
nguồn thay đổi. Khi sửa một Halo cũ, viên con đổi sau preview cũng chặn Apply.
Ca controller gồm sáu tình huống đạt (`L:/lamynus-gem-layout-stale-r2.log`); chưa
kiểm cảnh báo trên desktop hoặc mọi dạng geometry nguồn.

Ba builder Baguette Channel, Tapered Baguette Between Two Curves và Gems Between
Two Curves nay cho mở trước khi chọn đủ hai curve; bảng hiển thị sơ đồ và số
curve đã chọn, viewport có đường nhận pick. Ca controller kiểm ba lệnh với không
chọn trước hoặc chọn trước một đường, từ chối chọn trùng, preview, Apply và
Undo (`L:/lamynus-channel-pick-after-open.log`). `cargo check` đạt sau phần sơ đồ
(`L:/lamynus-channel-pick-ui-check.log`). Ca egui qua cây workbench đã click hai
đường cho Tapered và xác nhận preview (`L:/lamynus-channel-pick-egui.log`); click
desktop thật và hai lệnh còn lại chưa được kiểm riêng.

Halo và Cluster hiện mở được khi chưa chọn đá giữa; người dùng có thể chọn
hoặc thay đá trong viewport, preview mới theo nguồn và Apply/Undo. Ca controller
kiểm cả hai lệnh và ca egui click viewport kiểm Halo. Bộ `gem_cluster_panel`
sau thay đổi đạt 30 ca, 1 ca worker bỏ qua (`L:/lamynus-gem-cluster-after-picks-r2.log`).
Lượt đầu có một ca cũ thất bại vì vẫn kỳ vọng thiếu selection bị từ chối ngay;
ca đó đã được cập nhật để kiểm tra nguồn sai và đường chọn trùng. Click Cluster
và thao tác desktop chưa kiểm.

Chống ghi đè bố trí: khi nguồn đã có feature Halo/Cluster hoặc channel, lệnh
từ chối builder khác hay cặp đường khác thay vì thay feature và bỏ lại viên cũ.
Feature channel mới ghi loại builder để phân biệt Channel, Tapered và Between;
feature cũ thiếu thông tin loại bị từ chối sửa vì không thể phân biệt an toàn.
Ca controller kiểm mở lại đúng builder, từ chối hai builder khác, đường khác và
feature cũ (`L:/lamynus-gem-layout-owner-r3.log`). Chưa có luồng khôi phục/chuyển
đổi feature cũ hoặc kiểm lưu/mở và desktop cho trường mới.

Follow-up: với feature cũ chưa có loại builder, LAMYNUS thử dựng lại bằng lệnh
người dùng đã chọn và chỉ cho sửa nếu số lượng, GemSpec và placement của tất
cả viên khớp dữ liệu cũ. Channel và Between hiện dùng cùng solver nên kết quả
khớp không chứng minh được lệnh gốc; lệnh người dùng chọn được ghi khi Apply.
Ca mesh kiểm áp dụng, giữ GemId, Undo, lưu/mở và từ chối Tapered không khớp đã
đạt (`L:/lamynus-gem-layout-legacy-final.log`). Feature rỗng, thiếu viên hoặc không
khớp vẫn bị từ chối; B-rep, desktop và đối chiếu Matrix chưa kiểm.

| # | Lệnh | Ca đại diện | Nội dung ca | Kết quả lượt này |
|---|---|---|---|---|
| 1 | Gem Loader | `applying_the_loader_inserts_one_gem_in_one_transaction_and_undo_restores` | Tạo một viên và Undo. | Đạt ca tự động |
| 2 | Gem on Curve | `the_row_previews_without_an_object_and_applies_in_one_transaction` | Preview hàng đá, Apply và Undo; hai ca cung tròn đã đạt sau sửa. | Hai ca cung tròn đạt khi chạy riêng sau sửa; chưa chạy lại cả bộ sau sửa cuối |
| 3 | Gem on Curve Advanced | `advanced_builder_uses_percent_range_and_clearance_modes` | Phạm vi phần trăm và các chế độ chia theo khe. | Đạt ca tự động |
| 4 | Gem Count on Curve | `count_places_an_exact_number_of_stones_between_the_range_ends` | Đặt đúng số viên giữa hai đầu phạm vi. | Đạt ca tự động |
| 5 | Gem List on Curve | `list_preserves_selected_shapes_and_uses_girdle_clearance` | Giữ thứ tự hình dạng và khe giữa các viên. | Đạt ca tự động |
| 6 | Gem on Curve Multi | `the_multi_tool_places_one_run_per_curve_in_one_transaction` | Tạo một hàng trên mỗi đường trong một giao dịch. | Đạt ca tự động |
| 7 | Gem Profile | `gem_profile_uses_one_independent_rotated_gem_and_commits_one_curve` | Tạo một đường profile từ một viên đã xoay. | Đạt ca tự động |
| 8 | Gem Guides | `gem_guides_offset_scale_preview_commit_and_undo` | Điều chỉnh guide, preview, Apply và Undo. | Đạt ca tự động |
| 9 | Orient to Gem | `orient_to_gem_aligns_the_object_and_undo_restores_it` | Căn đối tượng theo đá và Undo. | Đạt ca tự động |
| 10 | Halo | `the_halo_builder_previews_and_commits_one_transaction` | Chọn/thay đá sau mở, preview, Apply/Undo; chặn nguồn hoặc viên con đã đổi. | Controller và click viewport egui đạt; chưa kiểm desktop |
| 11 | Gem on Surface | `gem_on_surface_uses_forward_source_ray_and_trim_and_commits_one_batch` | Chọn mặt bằng tia, xét trim và ghi nhóm viên. | Đạt ca tự động |
| 12 | Custom Gem | `the_custom_builder_uses_a_closed_planar_profile` | Tạo đá từ profile phẳng khép kín. | Đạt ca tự động |
| 13 | Emerald Builder | `the_emerald_builder_commits_the_requested_dimensions` | Apply và kiểm Length, Width, Corner, Depth, Girdle. | Đạt ca tự động |
| 14 | Baguette Builder | `the_baguette_builder_refuses_a_degenerate_girdle_and_an_oversized_corner` | Từ chối Girdle/Corner sai; tạo Baguette hợp lệ và kiểm Corner. | Đạt ca tự động |
| 15 | Baguette Channel | `the_baguette_channel_commits_between_two_curves` | Tạo kênh giữa hai đường; chọn sau mở và chặn nguồn đã đổi. | Controller, click viewport egui và một ca desktop sửa kích thước, preview, Apply/Undo đạt; chưa đối chiếu Matrix |
| 16 | Tapered Baguette Between Two Curves | `the_tapered_baguette_between_two_curves_is_one_stone` | Tạo tapered baguette; chọn sau mở và chặn nguồn đã đổi. | Controller và click viewport qua egui đạt; chưa kiểm desktop |
| 17 | Gems Between Two Curves | `gems_between_curves_uses_the_round_section_and_touches_both_walls` | Tạo đá giữa hai đường; chọn sau mở và chặn nguồn đã đổi. | Controller và click viewport egui đạt; chưa kiểm desktop |
| 18 | Cluster Builder | `the_cluster_builder_places_a_ring_with_offsets` | Chọn/thay đá sau mở, tạo vòng đá với offset; chặn đá giữa đã đổi. | Controller và click viewport egui đạt; chưa kiểm desktop |
| 19 | Gem Reporter | `the_reporter_aggregates_count_and_calculated_mass`; `gem_reporter_selects_row_sets_material_and_refreshes_after_undo` | Tổng hợp số lượng và khối lượng; chọn nhóm, đổi vật liệu, cập nhật, xuất `.txt` và Undo được kiểm bằng fixture nhiều viên. | Desktop đã hiển thị các nút mới với một viên; hộp thoại lưu, thao tác desktop và đối chiếu Matrix chưa được nghiệm thu |
| 20 | Gem Map | `the_map_numbers_the_selected_stones_without_touching_the_document` | Đánh số đá được chọn mà không sửa bản vẽ; ca egui xác nhận ẩn nhãn và cảnh báo khi bản vẽ thay đổi. | Tự động đạt; desktop hiển thị nhãn và dòng tương ứng cho một viên mesh. Chưa kiểm xuất file, nhiều viên hoặc đối chiếu Matrix |
| 21 | Auto Pavé | `auto_pave_previews_and_commits_one_feature` | Preview và ghi một feature pavé. | Đạt ca tự động |
| 22 | Manual Pavé | `manual_pave_honours_the_exact_quantity` | Tạo đúng số lượng đá yêu cầu. | Đạt ca tự động |
| 23 | Pavé Azure | `azure_builder_commits_the_closed_preview_body` | Ghi khối azure từ preview khép kín. | Đạt ca tự động |
| 24 | Pavé Prong | `prong_builder_previews_closed_bodies_and_prompts_without_selection` | Preview khối chấu và nhắc chọn đá. | Đạt ca tự động |
| 25 | Gem Springs | `gem_springs_move_stones_and_undo_restores_them` | Di chuyển, đổi cỡ, preview, Undo và liên kết: các ca nhóm Springs đạt trong phạm vi ghi bên dưới. Đổi cỡ với Bezel, Scallop, Head và chấu LAMYNUS có ca tự động; chấu B-rep có ca lưu/mở. | Desktop đã đổi cỡ và Undo một viên mesh không chấu; chưa kiểm nhiều viên, kéo tay nắm hoặc chấu trên desktop. Chưa đối chiếu phép scale setting với Matrix; các setting và History không được hỗ trợ vẫn bị từ chối |
| 26 | Gem Follow | `gem_follow_aligns_unlinked_gems_with_preview_and_single_undo` | Chấu thường theo đá, chọn trước/sau khi mở (`L:/lamynus-follow-select-prongs.log`); chấu Pavé trên mặt và Undo (`L:/lamynus-follow-pave-prongs-final.log`); Bezel, Scallop và Head theo đá (`L:/lamynus-follow-settings.log`). Ca setting của đá con Pavé đạt trong lượt 77 ca (`L:/lamynus-pave-batch-20261129.log`); ca Gem Control History tương thích đạt riêng (`L:/lamynus-follow-control-history-final.log`). | Các ca tự động đạt trong phạm vi nêu trên; setting nhập, replay History sau thay đổi mặt, desktop và Matrix chưa nghiệm thu |
| 27 | Gem Control | `gem_control_stages_point_and_curve_directions_and_undoes_together` | Điều khiển hướng theo điểm/đường và Undo; ca riêng xác nhận mặt đỡ chấu đổi sau preview sẽ chặn Apply. Có nút Clear cho từng guide; ca controller kiểm bỏ một hoặc cả hai guide mà không sửa bản vẽ (`L:/lamynus-control-clear-guide.log`). | Các ca tự động đạt; nút Clear chưa kiểm desktop, chưa nghiệm thu Matrix |
| 28 | Match Attributes | `match_attributes_rebuilds_a_linked_bezel_on_the_target_and_undoes` | Tạo lại bezel liên kết trên đá đích và Undo. | Đạt ca tự động |
| 29 | Save Style | `save_and_load_style_roundtrip_through_the_style_file` | Lưu style rồi mở lại trong cùng ca round-trip. | Đạt ca tự động |
| 30 | Load Style | `save_and_load_style_roundtrip_through_the_style_file` | Mở style đã lưu trong cùng ca round-trip. | Đạt ca tự động |
| 31 | Gem Flow | `flow_unlinked_gem_uses_picked_base_and_target` | Năm ca History kiểm dời nguồn và nhóm đá/setting, đổi cỡ và scale, chỉnh qua Gem Control, từ chối lỗ trim và đổi cỡ oval theo một trục đã đạt (`L:/lamynus-flow-history-final-batch.log`). Chấu nhập có ca dời và đổi cỡ nguồn đạt (`L:/lamynus-flow-imported-resize-r2.log`). Desktop đã chọn đá và hai đường, preview, Apply và Undo. | Đạt các ca nêu trên; desktop mới kiểm một viên mesh trên đường thẳng không Copy. Scale setting là phép biến đổi affine, chưa chứng minh tương đương builder Matrix |
| 32 | Gem Splop | `splop_scales_brep_gem_source_for_copy_and_move_with_undo` | Scale nguồn B-rep cho Copy/Move và Undo. | Đạt ca tự động |
| 33 | Pavé Sphere | `sphere_builder_previews_and_commits_without_a_surface` | Preview và ghi pavé cầu không cần mặt chọn trước. | Đạt ca tự động |
| 34 | Gem Update | `gem_update_batches_regular_rebuild_and_nonrigid_replay_in_one_undo` | Gộp rebuild và replay trong một bước Undo. | Đạt ca tự động |
| 35 | Gem Positioner | `the_positioner_moves_and_rotates_the_instance_in_place` | Di chuyển và xoay; ca riêng kiểm bản sao mesh dùng chung definition, biến đổi, lưu/mở, danh tính, chỉnh tiếp và Undo. Trên executable release từ gói nội bộ, chọn viên mesh, mở `BuilderGemPositioner`, nhập Move X=8 mm, thấy preview, Apply và Ctrl+Z. | Các ca tự động và một ca desktop nêu trên đạt; B-rep lưu/mở, các tay nắm desktop và đối chiếu Matrix chưa kiểm |

Gem Profile có thêm Add trên panel và CMD: ghi một curve từ preview hiện tại, giữ builder mở để chỉnh và Add tiếp. Ca hai lần Add với thay đổi Width, sau đó Cancel và Undo từng curve đạt (`L:/lamynus-profile-add.log`). Chưa kiểm desktop; Edit sweep points và Select Rail/Profile Placer theo manual vẫn chưa được nối.

Gem Profile có chế độ Edit points/Move: các điểm của profile polycurve được kéo trong mặt phẳng profile, chỉnh cả hai đầu tại mỗi mối nối. Điểm chỉnh lưu theo frame profile để giữ khi đổi Width/Height/rotation; Reset hoặc chọn viên khác xóa chỉnh sửa. Ca controller kiểm kéo điểm, đổi Width, giữ mối nối, Add cùng curve preview và Undo đạt (`L:/lamynus-profile-edit-test.log`). Chưa kiểm kéo chuột thực tế, shape/transform khác hay đối chiếu sweep edit points của Matrix; Select Rail/Profile Placer vẫn chưa nối.

Orient to Gem có nút Show Guide tạo viên tham chiếu độc lập, khóa tại F4; Scale to Gem bật tạo viên 10 mm, tắt giữ kích thước gốc. Ca controller kiểm cả hai chế độ, khóa, F4, chống tạo trùng và Undo đạt (`L:/lamynus-orient-show-guide-r2.log`); lần biên dịch đầu lỗi kiểu ở thông báo UI (`L:/lamynus-orient-show-guide.log`). Chưa kiểm desktop, lưu/mở hoặc thay đổi Scale to Gem sau khi viên đã được tạo; thay đổi này hiện không cập nhật viên đã tạo.

Khi Scale, viên nguồn hoặc hình học guide không còn khớp, Orient nay cảnh báo và chặn Apply thay vì áp kết quả dựa trên một viên tham chiếu sai; đổi lại Scale ban đầu cho phép tiếp tục. Ca controller kiểm cả hai chiều qua CMD đạt (`L:/lamynus-orient-guide-stale.log`). Đây chưa phải cập nhật tự động: guide khóa vẫn phải được mở khóa/xóa và tạo lại để đổi kích thước; chưa kiểm desktop.

Gem Springs với chấu LAMYNUS: đổi cỡ đá cập nhật hình chấu, thông số và điểm neo theo tỷ lệ, giữ placement cứng để các lệnh chỉnh tiếp đọc được. Fixture mesh kiểm tái dựng từng đỉnh, vị trí neo và Undo (`L:/lamynus-springs-prong-resize.log`); fixture B-rep kiểm kích thước nguồn, điểm neo, Undo, lưu/mở và topology với worker đã ghim SHA (`L:/lamynus-springs-brep-prong-pinned-final.log`). Lượt lưu/mở đầu thất bại do thiếu fingerprint worker (`L:/lamynus-springs-brep-prong-reopen.log`). Chấu nhập, desktop và so sánh Matrix chưa kiểm.

Desktop Gem Springs: `BuilderGemSprings` mở panel và yêu cầu chọn mặt; các nút chọn mặt, chọn đá và điều chỉnh thông số được hiển thị. Bản vẽ mẫu dùng trong lượt này không có mặt nên chưa kiểm chọn nguồn, preview, Apply hay Undo trên desktop. Instance kiểm thử đã đóng.

Lượt desktop tiếp theo tạo mặt phẳng 20 × 20 mm qua lệnh Plane, chọn mặt và một viên mesh sau khi mở Gem Springs, đổi Resize từ 1,00 lên 1,20 và nhấn Enter. Viên được ghi với kích thước hiển thị 6,000 × 6,000 × 3,900 mm; Ctrl+Z trả lại 5,000 × 5,000 × 3,250 mm. Đây là ca một viên không chấu, chưa kiểm nhiều viên, thao tác kéo hoặc đối chiếu Matrix; Enter đã kết thúc lệnh nên chưa quan sát riêng preview trước khi ghi. Instance kiểm thử đã đóng và không lưu bản vẽ mẫu.

Gem Map và Gem Reporter trên desktop: với bản vẽ chứa một viên mesh và không chọn đối tượng, Map hiển thị dòng số 1, kích thước 5,00 × 5,00 mm và nhãn tương ứng trên viewport; đóng Map làm nhãn biến mất. Reporter hiển thị một viên 5,00 × 5,00 × 3,25 mm, 0,472 ct và nêu cơ sở là thể tích nguồn nhân mật độ. Đây là một ca hiển thị, chưa kiểm xuất file, nhiều viên hay so sánh Matrix; instance đã đóng.

Hai bảng Map và Reporter sau đó được thêm hình minh họa cut/shape ở mỗi dòng, chữ xuống dòng theo chiều rộng panel. `cargo check -p lamynus-app -j 2` và dựng debug đạt; đã xem cả hai bảng với viên tròn mẫu trên desktop, đủ hình và chữ. Reporter vẫn dùng hình minh họa thủ tục. Instance kiểm thử đã đóng.

Gem Map tiếp tục được sửa để hình thu nhỏ dùng thông số và profile gốc của từng viên, thay vì tự tạo lại hình từ kích thước. Ca đá Custom kiểm profile dùng cho hình đúng với nguồn (`L:/lamynus-gem-map-custom-outline.log`). Chưa kiểm ảnh Custom trên desktop; biến đổi không đồng đều của instance chưa phản ánh trong thumbnail.

Gem Map trường hợp không có đá: sửa panel trống thành thông báo `No gems found.` cùng nút đóng. `cargo check -p lamynus-app -j 2` đạt (`L:/lamynus-empty-gem-map-check.log`); chưa kiểm desktop sau sửa.

Gem Reporter bổ sung chọn đá theo dòng, Update, Set material và Save report `.txt`. Fixture nhiều viên kiểm nhóm, đổi vật liệu, xuất nội dung, làm mới và Undo đạt (`L:/lamynus-reporter-ui-export-final.log`); build Windows đạt (`L:/lamynus-reporter-ui-build.log`). Desktop đã xem giao diện với một viên, chưa thao tác hộp thoại lưu. Đổi vật liệu hiện từ chối instance và đá có History phụ thuộc đang hoạt động. Instance kiểm thử đã đóng.

Sau đó Set material hỗ trợ instance có đúng một viên bằng metadata riêng trên instance, giữ definition dùng chung. Ca hai instance cùng nguồn kiểm chỉ một viên đổi sang ruby và Undo phục hồi cả hai về diamond (`L:/lamynus-report-instance-material.log`). Instance chứa nhiều viên và đá có History phụ thuộc đang hoạt động vẫn bị từ chối; chưa kiểm desktop hoặc lưu/mở.

Gem Reporter bổ sung tổng số viên bên cạnh tổng carat/gram ở đầu bảng và hiển thị tỷ trọng trong danh sách vật liệu theo manual. `cargo check -p lamynus-app -j 2` đạt (`L:/lamynus-reporter-count-ui-check.log`); chưa kiểm giao diện desktop sau thay đổi.

Hình thu nhỏ Gem Reporter dùng profile nguồn đại diện của từng dòng thay vì dựng lại từ kích thước; ca Custom kiểm profile cho cả Map và Reporter đạt (`L:/lamynus-map-report-custom-thumbnail.log`). Các profile Custom khác nhau nhưng cùng thông số có thể nằm chung một dòng; thumbnail chỉ đại diện viên đầu tiên. Chưa kiểm thumbnail mới trên desktop. Manual Gem Map yêu cầu lưu ảnh PNG/JPEG/BMP, in và tạo Layout; các chức năng này chưa được xác nhận trong LAMYNUS.

Gem Map có thêm Update để tính lại phạm vi ban đầu sau khi bản vẽ đổi. Ca egui di chuyển viên, xác nhận ẩn nhãn cũ, cập nhật tọa độ và hiện lại nhãn đạt (`L:/lamynus-map-refresh.log`). Nút Update chưa kiểm trên desktop; việc lưu ảnh, in và tạo Layout vẫn chưa triển khai trong panel Gem Map.

Sau đó bổ sung Save image cho Gem Map: tái dùng render GPU và bộ chọn ảnh của viewport, vẽ thêm nhãn Gem Map trong ảnh; PNG, JPEG và BMP nằm trong các định dạng bộ lưu hiện có. `cargo check` đạt (`L:/lamynus-map-image-check.log`); ca tích hợp kiểm hủy picker giữ panel, chặn dữ liệu cũ và cho phép chụp sau Update đạt (`L:/lamynus-map-capture-integration.log`). Chưa kiểm picker, ảnh xuất hoặc render GPU thực tế; đây là ảnh viewport có nhãn, chưa chứng minh tương đương cửa sổ Gem Map riêng của Matrix. In và tạo Layout chưa triển khai. Lượt thử `cargo test --lib` không biên dịch do 315 lỗi test B-rep hiện có (`L:/lamynus-map-capture-test.log`), nên không tính là đạt.

Kiểm desktop tiếp theo: với một viên mesh, mở Gem Map, nhấn Save image và lưu PNG qua hộp thoại Windows. Ảnh GPU `L:/lamynus-gem-map-capture-check-20261130.png` chứa viên cùng nhãn `#1 5.00 × 5.00`; panel vẫn mở và phiên kiểm thử đã đóng. Mới kiểm một ảnh PNG trong viewport Perspective; JPEG/BMP, nhiều đá, cửa sổ sơ đồ riêng, in và Layout chưa nghiệm thu.

Nhãn Gem Map nay thử các vị trí lân cận để giảm chồng chữ và giữ chúng trong viewport; fixture egui với hai viên cùng vị trí đạt (`L:/lamynus-map-labels-r2.log`). Lượt đầu fixture bỏ texture delta nên lỗi (`L:/lamynus-map-labels.log`). Số vị trí thử có giới hạn; khi quá nhiều đá nhãn vẫn có thể chồng nhau, và chưa kiểm ảnh nhiều viên trên desktop.

Gem Map Windows có nút Print: render GPU ảnh viewport kèm nhãn, mở hộp thoại Windows rồi gửi một trang qua GDI khi được xác nhận. Bản ứng dụng build đạt (`L:/lamynus-map-print-build-current.log`); desktop đã mở hộp thoại và hủy, panel vẫn mở, không gửi lệnh in, phiên kiểm thử đã đóng. Sau đó sửa prompt bị giữ ở trạng thái chuẩn bị sau hủy; `cargo check` đạt (`L:/lamynus-map-print-prompt-check.log`), chưa kiểm lại desktop sau sửa. Chưa kiểm bản in/PDF, nhiều viên hay giao diện in trên hệ điều hành khác; Windows báo không có print preview. Layout và cửa sổ sơ đồ riêng vẫn thiếu.

Kiểm desktop tiếp theo gửi một trang tới Microsoft Print to PDF, tạo `L:/lamynus-gem-map-print-check-20261130.pdf`; trang render `L:/lamynus-gem-map-print-page-20261130.png` có viên và nhãn #1, panel còn mở và prompt đã trở về Gem Map. Trang hiện giữ nền đen viewport trên vùng lớn, chưa phù hợp in tiết kiệm mực; chưa kiểm máy in giấy, nhiều viên, print preview, Layout hoặc đối chiếu Matrix. Phiên thử đã đóng.

Chế độ in tiếp theo dùng nền trong suốt từ GPU, ghép lên giấy trắng và đổi màu nhãn để đọc trên nền sáng. Build đạt (`L:/lamynus-map-white-print-build.log`); in một viên qua Microsoft Print to PDF đã tạo `L:/lamynus-gem-map-print-white-20261130.pdf`, trang render `L:/lamynus-gem-map-print-white-page-20261130.png` cho thấy nền trắng, đá và nhãn. Đây chỉ là một ca PDF, chưa kiểm in giấy, nhiều viên hoặc Layout; phiên thử đã đóng.

Gem Control setting History: đã thêm producer đặt setting theo frame viên đá và từ chối khi thông số đá thay đổi; ca lõi theo dời và giữ kết quả cũ khi size đổi đạt (`L:/lamynus-control-setting-producer.log`). Đây mới là nền tảng History: panel, preview và Apply chưa tạo recipe này, nên chưa thể dùng tính năng đó trong Gem Control.

Gem Guides có View Gem và View Reset: với đúng một viên, bốn camera xoay theo frame viên. Ca controller ban đầu với viên đã xoay đạt (`L:/lamynus-guides-view-test.log`); hành vi View Reset đã được sửa tiếp theo bằng chứng bên dưới. Chưa kiểm desktop, camera với transform không trực giao hoặc đối chiếu Matrix; View Reset hiện chỉ có trong phiên Gem Guides đang mở.

Đối chiếu lại bố cục trang manual cho thấy View Reset yêu cầu các góc nhìn mặc
định. Đã sửa để trả bốn camera về mặc định thay vì trạng thái trước Gem View;
ca với camera ban đầu đã dời kiểm hướng Gem View, reset và bản vẽ không đổi
đạt (`L:/lamynus-guides-default-view.log`). Chưa kiểm desktop hoặc Matrix runtime.

Gem Control bổ sung mũi tên Culet vàng và North đỏ trên viên đầu tiên, dùng frame đang preview và trục North đã chọn; hướng chiếu gần vuông góc màn hình không vẽ mũi tên suy biến. `cargo check` đạt (`L:/lamynus-control-axis-arrows-check.log`), chưa kiểm desktop/GPU hoặc đối chiếu Matrix. Viên có liên kết hàng theo curve vẫn bị từ chối: chỉ cập nhật góc quay quanh trục đá là không đủ để bảo toàn hướng culet tùy ý và History của hàng.

Panel có thêm chú giải màu Culet/North và phím Z/X; thay đổi hiển thị qua `cargo check` (`L:/lamynus-control-arrow-legend-check.log`), chưa kiểm desktop. History của viên điều khiển và recipe hàng dùng cùng đầu ra; cần ghép hai hành vi và replay cả hướng ba chiều trước khi bỏ chặn đá liên kết curve.

Rà preview phát hiện đường vẽ cũ còn thêm North theo +Y bất kể trục đã chọn. Đã bỏ hai mũi tên cũ để dùng một cặp theo frame/trục đã chọn; `cargo check` đạt (`L:/lamynus-control-duplicate-arrows-check.log`). Chưa kiểm màu và hướng trên desktop.

Follow-up: Gem Control đã nối preview, Apply và History cho các setting được hàm Follow hỗ trợ. Ca bezel LAMYNUS xác nhận preview bằng vị trí đã ghi, Undo, di chuyển guide làm đá và bezel cùng cập nhật, và Undo lần di chuyển (`L:/lamynus-control-setting-history.log`). Lượt đầu bị lỗi source stamp khi tạo History cùng transaction (`L:/lamynus-control-setting-app-test.log`); preflight đã được sửa để kiểm stamp của đối tượng được sửa trong staged world. Chưa kiểm các loại setting còn lại, chỉnh lại recipe, lưu/mở, desktop hoặc đối chiếu Matrix.

Ca bezel được mở rộng: chỉnh lại hướng trên cùng recipe, lưu/mở bản vẽ, rồi di chuyển guide để chạy lại History đã đạt (`L:/lamynus-control-setting-reopen.log`). Preview đá và setting B-rep đã được nối với dữ liệu hiển thị của scene và qua `cargo check` (`L:/lamynus-control-brep-preview-check.log`); chưa kiểm B-rep trên viewport. Các loại setting khác và desktop chưa được nghiệm thu.

Gem Follow với setting đã có Gem Control History: đã nối preview và cập nhật recipe setting trong cùng transaction. Ca hai viên và một bezel LAMYNUS kiểm Follow, sau đó dời guide để History cập nhật đá cùng bezel, rồi Undo cả hai bước (`L:/lamynus-follow-control-setting-replay.log`). Các kiểu setting khác và Gem Flow sau Gem Control chưa kiểm.

Gem Flow nhận viên đá và setting có Gem Control History sạch, không khóa cho cả Copy và di chuyển. Hai ca đá tròn với bezel LAMYNUS kiểm History sau khi dời guide và Undo (`L:/lamynus-flow-control-both.log`). Khi hướng do Flow tính không khớp hướng từ guide, preview báo xung đột và Apply bị từ chối; ca xung đột điểm guide cũng đạt. Các kiểu setting khác và desktop chưa được kiểm.

Khi Gem Control sửa viên gốc đã có bản sao Gem Flow phụ thuộc, transaction cập nhật cả recipe nguồn và các bản sao qua worker, tránh dựng lại những output đã được transaction chuẩn bị. Ca ứng dụng kiểm viên sao, bezel sao và Undo đạt (`L:/lamynus-control-flow-dependent-final.log`). Ca đầu chờ sai loại worker nên thất bại; đã sửa ca kiểm. Ca kiểm lõi từng kỳ vọng từ chối thay đồng thời geometry và placement, trái với nhánh `GeometryPlacement` đã có từ HEAD; kỳ vọng được cập nhật để kiểm đúng mutation và đạt (`L:/lamynus-history-dependent-corrected.log`).

Matrix add-on: khi add-on bật, dispatch menu của Gem Count on Curve, Halo, Pavé Sphere, Gem Map và Emerald đã mở panel host LAMYNUS trong ca tích hợp (`L:/lamynus-matrix-addon-gem-menu-final.log`). Tên `BuilderEmerald` trong manifest cũng đã được ánh xạ; trước sửa, các lệnh nhóm Gem Edits, Cluster và một số Gem cơ bản có thể bị add-on chiếm đường menu. API `run_addon_command` vẫn chủ ý gọi trực tiếp add-on cũ; riêng add-on Gem Count cũ chỉ báo số lượng, không tương đương builder host. Chưa kiểm F6/CMD hoặc desktop cho toàn bộ 35 lệnh trong cấu hình add-on.

Nhóm Halo/Cluster/Channel nay nhận alias CMD và macro có dấu gạch dưới trước add-on; F6 qua cùng dispatcher. Ca tích hợp với Matrix bật kiểm CMD `_gvHaloBuilder _Spacing=_0.45` và F6 `_gvTaperBagChannel` mở đúng builder host (`L:/lamynus-matrix-addon-gem-routes.log`). Chưa kiểm mọi macro hay desktop.

Emerald, Baguette, Custom Gem và Gem Positioner cũng được định tuyến alias CMD/F6 trước add-on. Ca với Matrix bật kiểm `_gvEmerald _Length=_8` và F6 `_gvGemPositioner` dùng session host (`L:/lamynus-matrix-basic-gem-routes.log`); Baguette/Custom và desktop chưa kiểm riêng.

Macro Gem Edits nhận `_Enter`/`_Apply` hoặc `_Cancel` ở cuối; từ chối lệnh kết thúc nằm giữa macro trước khi mở phiên. Ca Matrix bật kiểm `_gvGemMap _Enter` đóng báo cáo không sửa bản vẽ và từ chối `_Enter` theo sau tham số (`L:/lamynus-matrix-gem-edit-macro.log`).

Ba chức năng anh yêu cầu nhưng bị thiếu khỏi bảng 35 ở trên được theo dõi riêng,
không tự gộp vào một lệnh khác:

| Chức năng | Ca đại diện đã chạy | Phạm vi kết quả |
|---|---|---|
| Gem Links | `gem_links_opens_dockable_report_and_exports_selected_link` | Mở panel, xuất liên kết, báo nguồn thiếu/đổi, sai loại hình học hoặc GemId không khớp; ba ca đạt (`L:/lamynus-gem-links-identity.log`). Block liệt kê link của từng viên trong definition, kiểm nguồn cùng definition và nguồn đã đổi (`L:/lamynus-gem-links-definition.log`); ca block có GemRecord riêng kiểm cả link instance lẫn member (`L:/lamynus-gem-links-instance-root.log`). Chưa nghiệm thu desktop và mọi loại instance. |
| Gem History | `gem_history_panel_renders_report_and_closes_without_mutating_document` | Panel hiển thị liên kết/setting và các recipe History của thực thể, vai trò, trạng thái, revision và tình trạng nguồn; cảnh báo link sai GemId hoặc không đọc được (`L:/lamynus-gem-links-invalid-final2.log`). Ca Gem Control kiểm recipe và nguồn hiện tại, đóng không sửa tài liệu (`L:/lamynus-gem-history-recipes-fixed.log`); lượt đầu fixture thiếu tolerance và thất bại. Các loại recipe khác, desktop và hành vi Matrix chưa nghiệm thu. |
| Pavé Refresh | `pave_refresh_reloads_a_surface_moved_while_the_builder_is_open` | Đạt: nạp lại mặt đã dời, từ chối preview cũ, giữ ID viên và Undo. Chưa nghiệm thu desktop hoặc mọi trường hợp nguồn. |

Ba ca trên đều có trong `L:/lamynus-gems-35-current.log`; Links và Refresh cũng
có trong `L:/lamynus-gems-35-after-fixes.log`. Đây là bằng chứng cho các ca cụ thể,
không phải xác nhận hoàn thành toàn bộ hành vi từng chức năng.

Gem Profile Edit: điểm điều khiển hiển thị trên desktop, nhưng hai thao tác kéo
thử ở mức zoom mặc định và phóng to chưa làm đường thay đổi. Điểm cũng quá dày
ở zoom mặc định. Chưa nghiệm thu kéo chuột; cần kiểm đường nhận sự kiện viewport.
Ca controller `gem_profile_edit_point_survives_resize_and_add` đạt
(`L:/lamynus-profile-edit-test.log`) không chứng minh thao tác kéo UI. Ảnh sau thử:
`L:/lamynus-profile-zoom-drag.png`. Phiên ứng dụng thử đã đóng.

Đã điều chỉnh để tay nắm có thể tiếp tục nhận kéo khi preview đang cập nhật,
và chỉ áp dụng khi camera vẫn như lúc bắt đầu kéo. Build đạt
(`L:/lamynus-profile-grip-build.log`), nhưng lần kéo desktop tự động sau sửa vẫn
chưa cho thấy đường thay đổi (`L:/lamynus-profile-after-fixed.png`); nguyên nhân
chưa được xác nhận, không coi Edit trên viewport là hoàn thành. Phiên thử đã đóng.
Ca egui mô phỏng nhấn, kéo qua nhiều frame và nhả trên tay nắm đạt, gồm tiếp tục
kéo khi preview không còn current (`L:/lamynus-profile-ui-drag-test.log`). Ca này gọi
trực tiếp lớp tay nắm với viewport giả; chưa chứng minh đường nhận sự kiện và
hiển thị trên cửa sổ thật. Lượt `cargo test --lib` để tạo fixture ban đầu không
biên dịch do nhiều lỗi test thư viện hiện hữu (`L:/lamynus-profile-ui-drag-test.log`
đã được ghi lại bằng kết quả ca integration sau đó).

Nhật ký desktop cho thấy viewport nhận nhấn nhưng widget điểm không nhận kéo
(`L:/lamynus-profile-interaction-20261130.jsonl`). Đã chuyển chọn điểm gần nhất
sang luồng nhận chuột của viewport; ca egui qua response viewport, gồm tiếp tục
kéo khi preview cập nhật, đạt (`L:/lamynus-profile-viewport-drag-test.log`), build đạt
(`L:/lamynus-profile-viewport-drag-build.log`). Lần kiểm desktop sau sửa bị lỗi công
cụ điều khiển nên chưa chứng minh thao tác thực; phiên thử đã đóng.
Điểm Edit hiện giảm chồng hình ở zoom thấp và làm sáng điểm gần con trỏ; toàn bộ
điểm vẫn được xét khi chọn. `cargo check` đạt (`L:/lamynus-profile-handles-visibility-check.log`),
chưa kiểm độ dễ nhìn hoặc kéo trên desktop sau thay đổi. Select Rail vẫn thiếu:
Profile Placer hiện tạo preset, chưa nhận và giữ curve profile từ Gem.
Đã bổ sung hàm lõi đưa curve profile theo frame nguồn lên rail mà giữ hình,
vị trí theo rail và roll; từ chối frame nguồn có scale/shear. Ca tam giác không
đối xứng và chuỗi preset rail/profile/sweep đạt (`L:/lamynus-existing-profile-rail-retry.log`).
Lượt đầu chuỗi preset thất bại do danh sách producer trong fixture chưa cập nhật
bốn producer đã đăng ký (`L:/lamynus-existing-profile-rail-test.log`); fixture đã
đồng bộ. Hàm mới chưa nối picker, builder, preview hay History, nên Select Rail
vẫn chưa sử dụng được.
`RailProfileProducer` đã nhận input `source_profile` tùy chọn và dựng từ curve
nguồn theo Width/Height, position, roll; giữ nhánh preset cũ. Ca lõi kiểm profile
không đối xứng, resize và từ chối profile suy biến đạt cùng ca preset
(`L:/lamynus-linked-profile-producer-final.log`). Nhánh mới hiện chỉ nhận linework
phẳng theo frame XY; chưa nối BuilderSession, pick, giao diện hay History từ Gem.
BuilderSession nay nhận cặp rail/profile, dùng kích thước profile làm mặc định,
không hiện preset/corner không áp dụng, và ghi cả hai nguồn trong recipe. Ca lõi
kiểm preview, plan, phục hồi session từ recipe và từ chối thứ tự vai trò sai
đạt (`L:/lamynus-linked-profile-builder-final.log`). Chưa kiểm commit/replay thực,
chưa có tay nắm cho profile nguồn, chưa nối Gem Profile hoặc picker vào luồng này.
Controller có điểm vào Profile Placer với rail và profile đã tồn tại; ca ứng
dụng kiểm kết quả bằng preview, recipe tham chiếu profile, Undo xóa kết quả và
giữ hai nguồn (`L:/lamynus-linked-profile-app.log`). Chưa nối nút Select Rail,
chưa tạo profile nguồn từ preview Gem hoặc kiểm History sau thay đổi nguồn.
Đã thêm đường dựng với profile nguồn tạm: Cancel không ghi đối tượng; Apply ghi
nguồn ẩn và profile đã đặt cùng giao dịch, Undo xóa cả hai và giữ rail. Ca ứng
dụng đạt (`L:/lamynus-pending-profile-app.log`). Chưa nối picker Gem Profile, chưa
kiểm redo, replay khi nguồn đổi hoặc desktop.
Gem Profile có nút Select Rail và CMD `SelectRail`/`SelectRailCurve`: chọn rail
chuyển profile preview sang Profile Placer với nguồn tạm; giữ chỉnh sửa, ghi
nguồn và kết quả cùng giao dịch. Ca controller dùng profile đã sửa và rail có
placement, kiểm preview, Apply và Undo đạt (`L:/lamynus-profile-select-rail-retry.log`).
Lượt đầu bị từ chối vì cỡ profile chỉnh tay không khớp bước 0,1 mm; đã cho phép
cỡ thực trong builder (`L:/lamynus-profile-select-rail.log`). Chưa kiểm nút/pick trên
desktop, redo, History khi rail đổi, tay nắm Profile Placer hoặc curve nguồn cong.
Profile Placer cho profile nguồn hiện có tay nắm Width, Height và Position theo
frame rail; ca lõi kiểm ba tay nắm và tỉ lệ Position cho rail tròn đạt
(`L:/lamynus-profile-linked-handles-final.log`). Ca chuyển Gem Profile sang rail vẫn
đạt sau khi thêm tay nắm (`L:/lamynus-profile-select-rail-handles.log`). Chưa kiểm
kéo tay nắm desktop hoặc đối chiếu Matrix.
Sau lưu/mở, RailProfile trước đây bị báo thiếu replay module; đã đăng ký module
và nối recipe RailProfile vào worker cập nhật khi nguồn đổi. Ca cấu hình
MatrixApp kiểm Redo, lưu/mở, dời rail, profile dựng lại và Undo đạt
(`L:/lamynus-profile-select-rail-history-ui-worker.log`). Hai lượt đầu phát hiện
module thiếu và sau đó kiểm bằng Controller headless chưa bật worker
(`L:/lamynus-profile-select-rail-history-debug.log`,
`L:/lamynus-profile-select-rail-history-worker.log`). Controller headless không tự
bật worker; chưa kiểm desktop, scale/rotate rail hoặc source profile thay đổi.
Panel Profile Placer khi dùng profile nguồn có bốn nút hình Width, Height,
Position và Roll; chọn hình sẽ hiện trường tương ứng. `cargo check` đạt
(`L:/lamynus-profile-placer-illustrations-check.log`); chưa kiểm hiển thị, click
hoặc dock trên desktop sau thay đổi.
Desktop: mở Gem Profile, chọn Select Rail và một đường thẳng, Profile Placer
hiện bốn nút hình và các tay nắm (`L:/lamynus-profile-rail-panel.png`). Thử nhập
Position phát hiện giá trị có thể vào CMD/Width và Enter tự Apply. Đã tách ID
từng trường, giữ focus và chặn Enter lan ra CMD; thử lại Position=0,5 giữ
Width=5 và builder còn mở (`L:/lamynus-profile-field-enter-fixed.png`), rồi bấm
Apply và Undo (`L:/lamynus-profile-rail-applied.png`, `L:/lamynus-profile-rail-undo.png`).
Phiên thử đã đóng. Nhãn tay nắm từng chồng nhau; đã chỉ hiện nhãn gần con trỏ
hoặc đang kéo và ẩn tay nắm theo trục nhìn, qua `cargo check`
(`L:/lamynus-profile-handle-legibility-check.log`), chưa kiểm desktop sau sửa nhãn.
Rà ảnh desktop xác nhận builder chỉ vẽ tay nắm, chưa vẽ curve preview trước
Apply. Đã nối vẽ preview curve Builder (đoạn thẳng giữ nguyên, curve cong lấy
mẫu giới hạn để hiển thị); `cargo check` đạt (`L:/lamynus-builder-curve-preview-check.log`).
Đây là hình dẫn xuất để hiển thị, không thay hình học nguồn; chưa kiểm desktop
và độ chính xác hiển thị của các curve phức tạp. Gem Map Create Layout còn thiếu
vì workspace chưa có page layout/tab tương ứng.

Gem Map panel nổi nay dùng ảnh GPU đã xuất bản của viewport đang active và vẽ
nhãn Map lên ảnh, nên có sơ đồ ngay trong panel. Desktop với một viên xác nhận
ảnh và nhãn (`L:/lamynus-gem-map-panel-image.png`); lượt đầu nút thao tác bị khuất,
đã chuyển nút lên trên (`L:/lamynus-gem-map-panel-image-fixed.png`). Danh sách
còn bị cắt ở kích thước panel cũ, sau đó đã giảm chiều cao ảnh và tăng kích
thước mặc định; `cargo check` đạt (`L:/lamynus-gem-map-panel-final-check.log`),
chưa kiểm lại desktop sau điều chỉnh cuối. Tại lượt này panel dock chưa có ảnh
riêng; Create Layout vẫn chưa có và ảnh panel không phải Layout. Các phiên thử đã đóng.
Đã nối ảnh GPU cho cả panel dock: tạo đăng ký texture riêng từ ảnh viewport đã
publish và trì hoãn giải phóng qua frame sau để panel vẽ trước viewport không
dùng texture vừa bị thu hồi. `cargo check` đạt (`L:/lamynus-gem-map-dock-lifetime-check.log`);
chưa kiểm runtime khi đóng Map, đổi viewport, resize hoặc nhiều đá. Không thử lại
kéo dock theo yêu cầu của người dùng.

Lệnh chạy:

```text
cargo test -p lamynus-app --test gem_panel --test gem_placement --test gem_cluster_panel --test gem_pave_panel --test gem_edits -j 2 -- --test-threads=2
cargo test -p lamynus-app --test gem_placement -j 2 -- --test-threads=2
```
