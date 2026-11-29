# Kết quả kiểm tra 35 lệnh Gems trên mã hiện tại

Lượt chạy các bộ kiểm thử tích hợp ứng dụng Gem, với OCCT mặc định, `-j 2`, hai luồng test. Log: `L:/om9-gems-35-current.log`. Mỗi hàng ghi kết quả của đúng ca được nêu; một ca đạt không chứng minh toàn bộ lệnh, giao diện desktop hay tương đương Matrix. Những ca bị bỏ qua, không được chạy do lỗi biên dịch hoặc do bộ test dừng sớm được ghi chưa chạy.

Theo chỉ dẫn người dùng ngày 29/11, Gem Loader, Gem on Curve và Gem on Surface đã được kiểm tra trước đó và không chạy lại ba lệnh này; dùng bằng chứng hiện có. Không lặp thao tác kéo dock trong clip.

Bản standalone cục bộ `L:/om9-gems-private-20261129-r7/packages/OpenMatrix9-0.3.6-202610211407-Standalone-Windows-x64.zip` chứa 443 file `.om9s` chuyển sẵn. ZIP được kiểm tra toàn vẹn; receipt ghi không chạy test khi đóng gói. Gói được dựng trước thay đổi Gem Follow bên dưới. Đây là ZIP chạy độc lập, chưa phải bộ cài; chuyển định dạng không chứng minh mọi style đã được OM9 áp dụng hay cho phép phân phối lại dữ liệu Matrix. Log: `L:/om9-gems-package-r7.log`.

Tổng cộng 443 ca đạt, 2 ca lỗi và 13 ca bỏ qua. Hai lỗi thuộc Gem on Curve (clearance trên một phần đường tròn) và Gem Springs (chọn lại mặt khi đang chọn đá). Mỗi lệnh có ít nhất một ca đại diện đạt, nhưng hai lệnh có ca khác thất bại nên không được coi là đạt toàn bộ. Sau lỗi Gem Springs, bộ Gem Placement được chạy tiếp riêng và phát hiện lỗi Curve.

Sau lượt trên, mã Gem Springs được sửa để tiếp tục chọn đá đang dở sau khi chọn lại mặt. Ca `springs_selects_surface_and_gems_after_open_and_undoes_as_one_edit` chạy riêng đã đạt (`L:/om9-gem-springs-fix.log`); chưa chạy lại toàn bộ bộ Pavé hoặc kiểm desktop. Với Gem on Curve, lựa chọn Start trung gian từng tạo phạm vi gần trọn vòng không đủ khe ở hai đầu trước khi End được thay đổi.

Sau đó Gem on Curve được sửa để giữ tham số trong khi cảnh báo hai đầu quá gần, xóa preview cũ và chặn Apply; thay End hợp lệ sẽ dựng lại preview. Ca `partial_circle_row_preview_and_commit_keep_round_clearance` đã đạt khi chạy riêng, bao gồm kiểm Apply bị chặn và Undo (`L:/om9-gem-curve-fix.log`). Chưa chạy lại toàn bộ bộ Gem Placement hoặc kiểm desktop.

Lượt chạy lại hai bộ sau sửa (`L:/om9-gems-35-after-fixes.log`) cho Pavé 62/62 đạt; Placement 230 đạt, 1 lỗi, 7 bỏ qua. Lỗi mới cho thấy đổi fit mode không khả thi không còn bị từ chối. Đã giới hạn việc giữ tham số tạm thời vào Start/End; hai ca cung tròn, gồm ca lỗi mới, đã đạt khi chạy riêng (`L:/om9-gem-circle-regression.log`). Chưa chạy lại toàn bộ Placement sau chỉnh sửa cuối hoặc kiểm desktop.

Gem Reporter: tổng carat theo công thức thương mại chỉ được cung cấp khi mọi dòng có công thức; nếu một loại không có, tổng là `None` thay vì cộng thiếu. Ca lõi với đá faceted và cabochon đã đạt (`L:/om9-gem-report-formula-retry.log`). Lần đầu fixture dùng cabochon không hợp lệ và thất bại; fixture đã được sửa đúng thông số, không tính lần đó là kết quả đạt. Chưa kiểm xuất báo cáo hoặc desktop sau thay đổi này.

Auto/Manual Pavé: việc đổi preset giờ chỉ thay phiên làm việc sau khi tính
preview mới thành công. Ca thử preset quá dày vượt giới hạn đã đạt: tham số,
preview và tên preset trước đó được giữ nguyên (`L:/om9-pave-preview-atomic.log`).
Chưa kiểm trên desktop hoặc chạy lại toàn bộ bộ Pavé sau sửa.

Halo, Cluster, Baguette Channel, Tapered Baguette Between Two Curves và Gems
Between Two Curves: preview bị ẩn và Apply bị từ chối khi đá giữa hoặc đường
nguồn thay đổi. Khi sửa một Halo cũ, viên con đổi sau preview cũng chặn Apply.
Ca controller gồm sáu tình huống đạt (`L:/om9-gem-layout-stale-r2.log`); chưa
kiểm cảnh báo trên desktop hoặc mọi dạng geometry nguồn.

Ba builder Baguette Channel, Tapered Baguette Between Two Curves và Gems Between
Two Curves nay cho mở trước khi chọn đủ hai curve; bảng hiển thị sơ đồ và số
curve đã chọn, viewport có đường nhận pick. Ca controller kiểm ba lệnh với không
chọn trước hoặc chọn trước một đường, từ chối chọn trùng, preview, Apply và
Undo (`L:/om9-channel-pick-after-open.log`). `cargo check` đạt sau phần sơ đồ
(`L:/om9-channel-pick-ui-check.log`). Ca egui qua cây workbench đã click hai
đường cho Tapered và xác nhận preview (`L:/om9-channel-pick-egui.log`); click
desktop thật và hai lệnh còn lại chưa được kiểm riêng.

Halo và Cluster hiện mở được khi chưa chọn đá giữa; người dùng có thể chọn
hoặc thay đá trong viewport, preview mới theo nguồn và Apply/Undo. Ca controller
kiểm cả hai lệnh và ca egui click viewport kiểm Halo. Bộ `gem_cluster_panel`
sau thay đổi đạt 30 ca, 1 ca worker bỏ qua (`L:/om9-gem-cluster-after-picks-r2.log`).
Lượt đầu có một ca cũ thất bại vì vẫn kỳ vọng thiếu selection bị từ chối ngay;
ca đó đã được cập nhật để kiểm tra nguồn sai và đường chọn trùng. Click Cluster
và thao tác desktop chưa kiểm.

Chống ghi đè bố trí: khi nguồn đã có feature Halo/Cluster hoặc channel, lệnh
từ chối builder khác hay cặp đường khác thay vì thay feature và bỏ lại viên cũ.
Feature channel mới ghi loại builder để phân biệt Channel, Tapered và Between;
feature cũ thiếu thông tin loại bị từ chối sửa vì không thể phân biệt an toàn.
Ca controller kiểm mở lại đúng builder, từ chối hai builder khác, đường khác và
feature cũ (`L:/om9-gem-layout-owner-r3.log`). Chưa có luồng khôi phục/chuyển
đổi feature cũ hoặc kiểm lưu/mở và desktop cho trường mới.

Follow-up: với feature cũ chưa có loại builder, OM9 thử dựng lại bằng lệnh
người dùng đã chọn và chỉ cho sửa nếu số lượng, GemSpec và placement của tất
cả viên khớp dữ liệu cũ. Channel và Between hiện dùng cùng solver nên kết quả
khớp không chứng minh được lệnh gốc; lệnh người dùng chọn được ghi khi Apply.
Ca mesh kiểm áp dụng, giữ GemId, Undo, lưu/mở và từ chối Tapered không khớp đã
đạt (`L:/om9-gem-layout-legacy-final.log`). Feature rỗng, thiếu viên hoặc không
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
| 15 | Baguette Channel | `the_baguette_channel_commits_between_two_curves` | Tạo kênh giữa hai đường; chọn sau mở và chặn nguồn đã đổi. | Các ca controller đạt; chưa kiểm click viewport/desktop |
| 16 | Tapered Baguette Between Two Curves | `the_tapered_baguette_between_two_curves_is_one_stone` | Tạo tapered baguette; chọn sau mở và chặn nguồn đã đổi. | Controller và click viewport qua egui đạt; chưa kiểm desktop |
| 17 | Gems Between Two Curves | `gems_between_curves_uses_the_round_section_and_touches_both_walls` | Tạo đá giữa hai đường; chọn sau mở và chặn nguồn đã đổi. | Các ca controller đạt; chưa kiểm click viewport/desktop |
| 18 | Cluster Builder | `the_cluster_builder_places_a_ring_with_offsets` | Chọn/thay đá sau mở, tạo vòng đá với offset; chặn đá giữa đã đổi. | Controller đạt; chưa kiểm click viewport/desktop |
| 19 | Gem Reporter | `the_reporter_aggregates_count_and_calculated_mass` | Tổng hợp số lượng và khối lượng; hai ca riêng đo thể tích mesh đã sửa và B-rep nguồn cũng đạt. Cảnh báo báo cáo cũ được kiểm bằng egui. | Đạt ca tự động; nhãn nguồn đo/ước lượng mới chỉ kiểm biên dịch, chưa kiểm desktop |
| 20 | Gem Map | `the_map_numbers_the_selected_stones_without_touching_the_document` | Đánh số đá được chọn mà không sửa bản vẽ; ca egui xác nhận ẩn nhãn và cảnh báo khi bản vẽ thay đổi. | Đạt ca tự động; chưa kiểm desktop |
| 21 | Auto Pavé | `auto_pave_previews_and_commits_one_feature` | Preview và ghi một feature pavé. | Đạt ca tự động |
| 22 | Manual Pavé | `manual_pave_honours_the_exact_quantity` | Tạo đúng số lượng đá yêu cầu. | Đạt ca tự động |
| 23 | Pavé Azure | `azure_builder_commits_the_closed_preview_body` | Ghi khối azure từ preview khép kín. | Đạt ca tự động |
| 24 | Pavé Prong | `prong_builder_previews_closed_bodies_and_prompts_without_selection` | Preview khối chấu và nhắc chọn đá. | Đạt ca tự động |
| 25 | Gem Springs | `gem_springs_move_stones_and_undo_restores_them` | Di chuyển đá, Undo; bộ Pavé chạy lại 62/62 đạt. | Bộ Pavé 62/62 đạt sau sửa; chưa kiểm desktop |
| 26 | Gem Follow | `gem_follow_aligns_unlinked_gems_with_preview_and_single_undo` | Chấu thường theo đá, chọn trước/sau khi mở (`L:/om9-follow-select-prongs.log`). Một ca Pavé không chấu kiểm giữ hướng sau Refresh (`L:/om9-follow-pave-frame.log`). Ca hai đá và chấu Pavé trên mặt kiểm xoay, trạng thái History chấu và Undo (`L:/om9-follow-pave-prongs-final.log`). Bezel, Scallop và Head theo đá và Undo trong ca riêng (`L:/om9-follow-settings.log`); phần dùng chung Gem Flow có ca hồi quy đạt (`L:/om9-follow-settings-flow.log`). Đã nối setting cho đá con Pavé và cập nhật Gem Control History tương thích; biên dịch đạt (`L:/om9-follow-control-history-check.log`), hai ca mới chưa chạy. | Các ca tự động đạt trong phạm vi nêu trên; setting trên đá Pavé, setting nhập và Gem Control History chưa kiểm qua Follow; chưa kiểm replay History sau thay đổi mặt, desktop và Matrix |
| 27 | Gem Control | `gem_control_stages_point_and_curve_directions_and_undoes_together` | Điều khiển hướng theo điểm/đường và Undo; ca riêng xác nhận mặt đỡ chấu đổi sau preview sẽ chặn Apply. Có nút Clear cho từng guide; ca controller kiểm bỏ một hoặc cả hai guide mà không sửa bản vẽ (`L:/om9-control-clear-guide.log`). | Các ca tự động đạt; nút Clear chưa kiểm desktop, chưa nghiệm thu Matrix |
| 28 | Match Attributes | `match_attributes_rebuilds_a_linked_bezel_on_the_target_and_undoes` | Tạo lại bezel liên kết trên đá đích và Undo. | Đạt ca tự động |
| 29 | Save Style | `save_and_load_style_roundtrip_through_the_style_file` | Lưu style rồi mở lại trong cùng ca round-trip. | Đạt ca tự động |
| 30 | Load Style | `save_and_load_style_roundtrip_through_the_style_file` | Mở style đã lưu trong cùng ca round-trip. | Đạt ca tự động |
| 31 | Gem Flow | `flow_unlinked_gem_uses_picked_base_and_target` | Năm ca History kiểm dời nguồn và nhóm đá/setting, đổi cỡ và scale, chỉnh qua Gem Control, từ chối lỗ trim và đổi cỡ oval theo một trục đã đạt (`L:/om9-flow-history-final-batch.log`). Chấu nhập có ca dời và đổi cỡ nguồn đạt (`L:/om9-flow-imported-resize-r2.log`). Lượt đầu lỗi thiếu snapshot đã sửa (`L:/om9-flow-history-batch-r2.log`). | Ca tự động đạt trong phạm vi nêu trên; scale setting là phép biến đổi affine, chưa chứng minh tương đương builder Matrix hoặc kiểm desktop |
| 32 | Gem Splop | `splop_scales_brep_gem_source_for_copy_and_move_with_undo` | Scale nguồn B-rep cho Copy/Move và Undo. | Đạt ca tự động |
| 33 | Pavé Sphere | `sphere_builder_previews_and_commits_without_a_surface` | Preview và ghi pavé cầu không cần mặt chọn trước. | Đạt ca tự động |
| 34 | Gem Update | `gem_update_batches_regular_rebuild_and_nonrigid_replay_in_one_undo` | Gộp rebuild và replay trong một bước Undo. | Đạt ca tự động |
| 35 | Gem Positioner | `the_positioner_moves_and_rotates_the_instance_in_place` | Di chuyển và xoay; ca riêng kiểm bản sao mesh dùng chung definition, biến đổi, lưu/mở, danh tính, chỉnh tiếp và Undo. | Hai ca tự động đạt; desktop và B-rep lưu/mở chưa kiểm |

Ba chức năng anh yêu cầu nhưng bị thiếu khỏi bảng 35 ở trên được theo dõi riêng,
không tự gộp vào một lệnh khác:

| Chức năng | Ca đại diện đã chạy | Phạm vi kết quả |
|---|---|---|
| Gem Links | `gem_links_opens_dockable_report_and_exports_selected_link` | Đạt: mở panel và xuất liên kết được chọn. Chưa nghiệm thu desktop và mọi loại nguồn. |
| Gem History | `gem_history_panel_renders_report_and_closes_without_mutating_document` | Đạt: hiện panel, báo cáo và đóng mà không sửa bản vẽ. Đây vẫn là bảng tra các liên kết/setting đã ghi, chưa chứng minh đầy đủ hành vi History của Matrix. |
| Pavé Refresh | `pave_refresh_reloads_a_surface_moved_while_the_builder_is_open` | Đạt: nạp lại mặt đã dời, từ chối preview cũ, giữ ID viên và Undo. Chưa nghiệm thu desktop hoặc mọi trường hợp nguồn. |

Ba ca trên đều có trong `L:/om9-gems-35-current.log`; Links và Refresh cũng
có trong `L:/om9-gems-35-after-fixes.log`. Đây là bằng chứng cho các ca cụ thể,
không phải xác nhận hoàn thành toàn bộ hành vi từng chức năng.

Lệnh chạy:

```text
cargo test -p om9-app --test gem_panel --test gem_placement --test gem_cluster_panel --test gem_pave_panel --test gem_edits -j 2 -- --test-threads=2
cargo test -p om9-app --test gem_placement -j 2 -- --test-threads=2
```
