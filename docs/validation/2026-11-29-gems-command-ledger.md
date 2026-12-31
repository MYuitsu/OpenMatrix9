# Đối chiếu 35 lệnh Gems — 2026-11-29

Đối chiếu mới nhất ngày 02/12 cho đủ 35 lệnh ghi rõ thao tác đã chạy, kết quả và các điểm còn khác manual. [Bảng kiểm UI Gems](2026-12-02-gems-manual-gestures.md)

## Trạng thái cập nhật

- **35/35 có mã UI**, theo kiểm kê tĩnh; không suy ra đã hoàn thiện giao diện.
- **35/35 có ít nhất một ca tự động đại diện từng đạt** trong các log được
  dẫn dưới đây hoặc trong bảng chạy hiện tại. Một ca đạt không đồng nghĩa
  toàn bộ chức năng hoặc tương đương Matrix đã được nghiệm thu.
- **Loader, Gem on Curve và Gem on Surface:** giữ kết quả trước, theo yêu cầu
  không chạy lại ba lệnh này. Clip thao tác desktop đã quay lại, không dùng
  clip thay cho kiểm kích thước hay nghiệm thu hình học.
- **Pavé:** lượt mới 74/77, ba lỗi đã sửa; nhóm Springs chạy lại 27/28 rồi
  ca còn lại đạt riêng. Chưa có kết quả 77/77 trên mã cuối.
- **Links, History, Pavé Refresh:** là ba chức năng cần theo dõi riêng ngoài
  số 35; mỗi chức năng đã có ca đại diện đạt, nghiệm thu đầy đủ còn mở.

[Bảng cập nhật theo từng lệnh và giới hạn hiện tại](2026-11-29-gems-current-run.md)
là nguồn trạng thái chi tiết mới nhất; bảng dưới đây lưu đối chiếu log cũ,
không ghi đè kết quả mới bằng bằng chứng ngày 28/11.

Bảng này đối chiếu từng lệnh trong `docs/matrix9-commands.md` với một ca tự động đã có kết quả `ok` trong hai log ngày 28/11. Đây là bằng chứng cho **ca được nêu**, không phải chứng nhận lệnh hoàn chỉnh hoặc tương đương Matrix9. Toàn bộ 35 lệnh đã có mã UI theo `2026-11-28-gems-ui-inventory.md`; kiểm tra giao diện và nghiệm thu Matrix còn mở. Sau các thay đổi mới chưa có lượt test tổng thể cuối cùng.

Nguồn log: `L:/lamynus-gems-desktop-20261128/gems-batch-app-20261128-final.log` và `L:/lamynus-gems-desktop-20261128/gems-placement-browser-20261128.log`. Xem thêm `2026-11-28-gem-command-batch.md` và `command-source-viewport-checklist.md` để biết phạm vi và hạn chế.

| # | Lệnh | Ca tự động đã đạt trong log cũ | Nghiệm thu đầy đủ bản hiện tại |
|---|---|---|---|
| 1 | Gem Loader | `applying_the_loader_inserts_one_gem_in_one_transaction_and_undo_restores` | Chưa có bằng chứng hoàn tất |
| 2 | Gem on Curve | `the_row_previews_without_an_object_and_applies_in_one_transaction` | Chưa có bằng chứng hoàn tất |
| 3 | Gem on Curve Advanced | `advanced_builder_uses_percent_range_and_clearance_modes` | Chưa có bằng chứng hoàn tất |
| 4 | Gem Count on Curve | `count_places_an_exact_number_of_stones_between_the_range_ends` | Chưa có bằng chứng hoàn tất |
| 5 | Gem List on Curve | `list_preserves_selected_shapes_and_uses_girdle_clearance` | Chưa có bằng chứng hoàn tất |
| 6 | Gem on Curve Multi | `the_multi_tool_places_one_run_per_curve_in_one_transaction` | Chưa có bằng chứng hoàn tất |
| 7 | Gem Profile | `gem_profile_uses_one_independent_rotated_gem_and_commits_one_curve` | Chưa có bằng chứng hoàn tất |
| 8 | Gem Guides | `gem_guides_offset_scale_preview_commit_and_undo` | Chưa có bằng chứng hoàn tất |
| 9 | Orient to Gem | `orient_to_gem_aligns_the_object_and_undo_restores_it` | Chưa có bằng chứng hoàn tất |
| 10 | Halo | `the_halo_builder_previews_and_commits_one_transaction` | Chưa có bằng chứng hoàn tất |
| 11 | Gem on Surface | `gem_on_surface_uses_forward_source_ray_and_trim_and_commits_one_batch` | Chưa có bằng chứng hoàn tất |
| 12 | Custom Gem | `the_custom_builder_uses_a_closed_planar_profile` | Chưa có bằng chứng hoàn tất |
| 13 | Emerald Builder | `the_emerald_builder_commits_the_requested_dimensions` | Chưa có bằng chứng hoàn tất |
| 14 | Baguette Builder | `the_baguette_builder_refuses_a_degenerate_girdle_and_an_oversized_corner` | Chưa có bằng chứng hoàn tất |
| 15 | Baguette Channel | `the_baguette_channel_commits_between_two_curves` | Chưa có bằng chứng hoàn tất |
| 16 | Tapered Baguette Between Two Curves | `the_tapered_baguette_between_two_curves_is_one_stone` | Chưa có bằng chứng hoàn tất |
| 17 | Gems Between Two Curves | `gems_between_curves_uses_the_round_section_and_touches_both_walls` | Chưa có bằng chứng hoàn tất |
| 18 | Cluster Builder | `the_cluster_builder_places_a_ring_with_offsets` | Chưa có bằng chứng hoàn tất |
| 19 | Gem Reporter | `the_reporter_aggregates_count_and_calculated_mass` | Chưa có bằng chứng hoàn tất |
| 20 | Gem Map | `the_map_numbers_the_selected_stones_without_touching_the_document` | Chưa có bằng chứng hoàn tất |
| 21 | Auto Pavé | `auto_pave_previews_and_commits_one_feature` | Chưa có bằng chứng hoàn tất |
| 22 | Manual Pavé | `manual_pave_honours_the_exact_quantity` | Chưa có bằng chứng hoàn tất |
| 23 | Pavé Azure | `azure_builder_commits_four_profiles_per_stone` | Chưa có bằng chứng hoàn tất |
| 24 | Pavé Prong | `prong_builder_commits_markers_and_refuses_no_gem` | Chưa có bằng chứng hoàn tất |
| 25 | Gem Springs | `gem_springs_move_stones_and_undo_restores_them` | Chưa có bằng chứng hoàn tất |
| 26 | Gem Follow | `gem_follow_aligns_unlinked_gems_with_preview_and_single_undo` | Chưa có bằng chứng hoàn tất |
| 27 | Gem Control | `gem_control_stages_point_and_curve_directions_and_undoes_together` | Chưa có bằng chứng hoàn tất |
| 28 | Match Attributes | `match_attributes_rebuilds_a_linked_bezel_on_the_target_and_undoes` | Chưa có bằng chứng hoàn tất |
| 29 | Save Style | `save_and_load_style_roundtrip_through_the_style_file` | Chưa có bằng chứng hoàn tất |
| 30 | Load Style | `save_and_load_style_roundtrip_through_the_style_file` | Chưa có bằng chứng hoàn tất |
| 31 | Gem Flow | `flow_unlinked_gem_uses_picked_base_and_target` | Chưa có bằng chứng hoàn tất |
| 32 | Gem Splop | `splop_scales_brep_gem_source_for_copy_and_move_with_undo` | Chưa có bằng chứng hoàn tất |
| 33 | Pavé Sphere | `sphere_builder_previews_and_commits_without_a_surface` | Chưa có bằng chứng hoàn tất |
| 34 | Gem Update | `gem_update_batches_regular_rebuild_and_nonrigid_replay_in_one_undo` | Chưa có bằng chứng hoàn tất |
| 35 | Gem Positioner | `the_positioner_moves_and_rotates_the_instance_in_place` | Chưa có bằng chứng hoàn tất |

**Giới hạn:** Ca Baguette Builder kiểm tra từ chối kích thước không hợp lệ rồi tạo một viên Baguette hợp lệ và kiểm Corner, chưa chứng minh đầy đủ các tùy chọn. Pavé Prong chỉ chứng minh trường hợp marker của ca test. Save Style và Load Style dùng chung một ca round-trip. Các thay đổi Save/Load, Match và Flow mới hơn log chưa được chứng minh bởi các kết quả cũ này.

Bảng không đếm Gem Links, History hoặc Pavé Refresh là lệnh menu riêng trong 35 mục; các chức năng đó vẫn thuộc phạm vi người dùng yêu cầu và cần được nghiệm thu riêng. Không chạy test mới khi lập bảng.
