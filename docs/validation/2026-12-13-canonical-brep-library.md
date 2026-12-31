# Canonical BRep library tests on Windows

## Verified follow-up on 2026-12-13

The unfiltered Windows run of `lamynus-app --lib` passed 1,020 tests with zero failures and the original nine ignored tests. The log is `build/logs/cargo-20261213-160903-444353-27012.log`. It finished in 462.81 seconds using four test threads and two Cargo jobs. Both local worker executables were pinned by SHA-256. Comparing the full test name sets with the 15:17 run accounts for every case. Of 95 former failures, 93 passed under the original name. Two tests now describe current behavior.

- `typed_command_tab_completes_and_enter_submits` checks Tab completion followed by Enter submission.
- `topology_cache_skips_absent_proof_and_keeps_rebuild_proof_before_undo` checks that an evicted display can be reconstructed for Undo.

The checks cover source and display ownership, remesh publication, history, Boolean output profiles and save proofs, whole-object Native BRep wire extraction, GPU picking, toolbar layouts and asynchronous command completion. The surface sampler uses the exact upper endpoint on split domains. The native reader printed a topology version diagnostic after the test summary. The Rust harness returned success.

The [integration inventory](2026-12-13-integration-inventory.md) tracks a separate compile barrier. It prevents describing the whole workspace as passing.

## Release and library verification

- The optimized Windows executable at `target/release/lamynus.exe` is 64,775,680 bytes. Its SHA-256 is `fe85ce7c3b2116eb8f34bfb6f7da4a9dbc7783170d84a66069f7abdc62c1d3e4`. The locked build used two jobs and the local worker hashes. Log `build/logs/cargo-20261213-160446-861404-42532.log`. The running Live process kept its existing binary under `lamynus-running-13584.exe`.
- Nine headless MCP menu tests passed on that executable. Of 374 dispatch probes, 362 were accepted and 12 reported missing prerequisites. Log `build/logs/lamynus-release-live-menu-20261213-1624.log`. No interactive viewport acceptance was performed.
- Library totals across three separate Cargo runs were 2,126 passed, zero failed and 19 ignored. In addition to the app, 1,105 passed with ten ignored in `build/logs/cargo-20261213-162125-987190-47352.log` using `--workspace --exclude lamynus-app --exclude lamynus-addon-matrix --features lamynus-kernel/3dm-brep --lib`. The Matrix library passed its one test in `build/logs/cargo-20261213-160659-941902-31292.log`. Separate runs avoid duplicate DLL exports.
- The Matrix integration tests passed six cases with one ignored. The four kernel associative history integration cases passed in `build/logs/cargo-20261213-161844-423187-38944.log`. The workspace check still identified 447 compiler diagnostics in 43 integration test targets.
- Public source audit passed with 16,484 source files, 602 icon bindings and 601 SVG files. Pruning removed no runs.

## Earlier compiler migration and baseline

The previous lamynus-app library build stopped with 315 compiler diagnostics. Rust tests now pass canonical source handles into document geometry. Test controllers adopt the matching display allocations before first scene capture. Display-specific checks use scene pins or coordinator materialization. Legacy reopen fixtures serialize their actual test display in a V4 document entry so deliberately reordered edges survive loading. Native source-only fixtures tessellate their own payloads. The corrupt-input case prepares a good display before corrupting the payload.

Signet preview publication now releases the producer's redundant source alias before binding the split reservations. The builder keeps its leased source while the representation is registered separately. Stale-scene refusal was verified. Memory accounting over the whole lifetime still needs work.

## Execution

- Full lamynus-app library with default features, 925 passed, 95 failed, 9 ignored, zero filtered. The test binary compiled, linked and ran all 1,029 cases. The first executable run during migration had 644 passes, 375 failures and nine ignored cases. The initial and final environments differ in worker provisioning and concurrency.
- Nine focused probes with test-fixtures passed, including the fixture round trip, legacy edge selection, history worker, remesh, corrupt payload rejection, preview staleness and the live prompt gate.
- Local logs are `build/logs/cargo-20261213-151753-538336-19100.log` and `build/logs/cargo-20261213-151405-832081-42548.log`. The native workers used the locally verified images with lowercase SHA-256 pins. The default test harness resolves both workers in target/debug/deps. The test-fixtures variant uses target/debug.
- Earlier runs used overlapping test builds, including a Windows linker lock. The final default run started after the other test process exited. No Release rebuild or interactive desktop acceptance was performed for this change.

```powershell
rtk proxy python tools/cargo_logged.py test --locked -j 2 -p lamynus-app --lib -- --test-threads=4
```

No execution failure in this run reported a missing BRep representation requiring rebuild or a blocked v5 fixture save. Five tests reported missing BRep save topology proof.

## Historical failures before repair

The following list records the final run only. Preserve the failure conditions for investigation. Prioritize missing topology evidence when saving Boolean and Fillet results, followed by retained memory, Undo during remesh, MCP asynchronous save completion and UI regressions.

### gpu_viewport (7)

- `gpu_viewport::presentation_snapshot_tests::first_incremental_edit_registers_buffers_without_viewport_work`
- `gpu_viewport::presentation_snapshot_tests::new_document_keeps_old_snapshot_buffers_charged_until_worker_releases`
- `gpu_viewport::presentation_snapshot_tests::open_registers_new_buffers_before_viewport_and_preserves_old_worker_owner`
- `gpu_viewport::presentation_snapshot_tests::presentation_metadata_excludes_source_pick_cache_and_stays_allocated_until_last_owner`
- `gpu_viewport::presentation_snapshot_tests::scene_and_worker_share_buffer_charge_until_last_owner`
- `gpu_viewport::presentation_snapshot_tests::snapshot_and_master_restore_keep_old_worker_and_register_new_scene`
- `gpu_viewport::presentation_snapshot_tests::undo_redo_register_buffers_before_viewport_and_keep_old_snapshot_alive`

### mcp (1)

- `mcp::live::tests::live_controller_uses_window_document_and_file_lifecycle`

### session (48)

- `session::files::file_memory_tests::candidate_diagnostic_buffers_transfer_to_file_owner_before_replacement`
- `session::files::file_memory_tests::detached_capture_observes_file_destination_growth_and_cancel_release`
- `session::files::file_memory_tests::save_snapshot_restore_and_open_keep_only_live_file_storage`
- `session::files::replacement_budget_tests::detached_buffers_keep_old_and_replacement_reservations`
- `session::files::replacement_budget_tests::new_replacement_refuses_competing_reservation_without_losing_redo`
- `session::files::replacement_budget_tests::open_replacement_refuses_competing_reservation_without_losing_redo`
- `session::files::replacement_budget_tests::open_scene_planning_checks_fresh_physical_headroom_and_preserves_redo`
- `session::files::replacement_budget_tests::save_reserves_only_its_phases_and_allows_competing_work`
- `session::history_worker_tests::history_worker_memory_refusal_preserves_world_and_releases_barrier`
- `session::incremental_scene_memory_tests::detached_ordinary_scene_buffer_keeps_registered_owner`
- `session::incremental_scene_memory_tests::detached_ordinary_sphere_object_pins_display_without_document`
- `session::incremental_scene_memory_tests::full_candidate_scene_reconciles_actual_capacity_before_commit`
- `session::incremental_scene_memory_tests::incremental_scene_reserves_before_build_and_cancellation_preserves_redo`
- `session::incremental_scene_memory_tests::long_scene_buffer_lease_chain_releases_without_recursive_drop`
- `session::ring_preview_worker::tests::leased_candidate_applies_with_undo_and_external_clone`
- `session::ring_preview_worker::tests::leased_candidate_respects_history_record_off`
- `session::ring_preview_worker::tests::published_candidate_source_releases_display_reservation_after_last_display`
- `session::solid_input_regressions::boolean_union_common_affine_placement_after_reopen`
- `session::solid_input_regressions::boolean_union_of_three_breps_is_atomic_and_preserves_disconnected_solids`
- `session::solid_input_regressions::fillet_centimeter_radius_matches_source_in_direct_and_picked_paths`
- `session::solid_input_regressions::intersection_reopened_rotated_sphere_must_not_publish_wrong_volume`
- `session::stl::cancellation_tests::captured_stl_peers_share_current_registry_after_history_changes`
- `session::stl::cancellation_tests::detached_stl_sees_live_root_selection_storage`
- `session::stl::cancellation_tests::instance_source_capture_matches_document_after_edit`
- `session::stl::cancellation_tests::mixed_brep_and_authored_mesh_capture_does_not_retain_document_display`
- `session::stl::cancellation_tests::mixed_native_and_brep_capture_matches_document_and_releases_displays`
- `session::stl::cancellation_tests::source_only_capture_matches_document_capture_and_does_not_keep_display`
- `session::stl::cancellation_tests::staged_stl_growth_refusal_preserves_destination_history_and_permit`
- `session::subobjects::memory_tests::detached_capture_observes_subselection_slots_and_nested_path_capacity`
- `session::topology_owner_tests::boolean_output_profile_comes_from_scene_and_survives_remesh`
- `session::topology_owner_tests::candidate_scene_pin_admission_failure_keeps_world_and_redo`
- `session::topology_owner_tests::current_remesh_profile_does_not_bypass_stale_document_validation`
- `session::topology_owner_tests::extract_wireframe_multiple_roots_respects_each_published_representation`
- `session::topology_owner_tests::face_verification_source_and_display_outlive_document_without_pinning_it`
- `session::topology_owner_tests::grouped_extract_worker_does_not_retain_document`
- `session::topology_owner_tests::ordinary_scene_pin_survives_document_and_releases_after_last_reader`
- `session::topology_owner_tests::pending_remesh_cache_hit_is_canceled_by_undo`
- `session::topology_owner_tests::registered_source_keeps_proof_alive_after_history_branch_is_discarded`
- `session::topology_owner_tests::remesh_rebinds_attested_source_without_trusting_replaced_display`
- `session::topology_owner_tests::shell_worker_does_not_retain_document`
- `session::topology_owner_tests::source_wire_worker_commits_only_when_polled_and_keeps_history`
- `session::topology_owner_tests::topology_cache_insert_reclaims_an_idle_entry_under_pressure`
- `session::topology_owner_tests::topology_cache_insert_respects_a_pinned_proof_and_can_retry`
- `session::topology_owner_tests::topology_cache_skips_absent_proof_and_can_reclaim_it_before_undo`
- `session::topology_owner_tests::topology_remesh_pressure_reclaims_only_idle_other_proofs`
- `session::topology_owner_tests::topology_remesh_recomputes_gumball_pivot_for_new_scene`
- `session::topology_owner_tests::topology_remesh_releases_replaced_scene_buffer_lease_after_last_snapshot`
- `session::topology_owner_tests::topology_remesh_scheduler_undo_cancels_pending_job`

### ui (37)

- `ui::chrome::chrome_tests::command_toolbar_slots_are_75_percent_of_previous_responsive_size`
- `ui::chrome::chrome_tests::display_toolbar_new_unavailable_buttons_are_inert`
- `ui::chrome::chrome_tests::display_toolbar_switches_only_active_view_with_existing_view_owner`
- `ui::chrome::chrome_tests::emboss_toolbar_unsupported_buttons_do_not_dispatch`
- `ui::chrome::chrome_tests::sculpt_toolbar_retains_reference_separator`
- `ui::chrome::chrome_tests::set_view_partial_toolbar_renders_and_unavailable_buttons_do_not_dispatch`
- `ui::chrome::chrome_tests::split_isocurve_picks_selected_surface_in_viewport`
- `ui::chrome::chrome_tests::standard_toolbar_new_unavailable_icons_render_without_dispatch`
- `ui::chrome::chrome_tests::subd_flyouts_preserve_catalog_and_open_from_toolbar`
- `ui::chrome::chrome_tests::top11_inactive_view_projected_snap_matches_preview_and_commit`
- `ui::chrome::chrome_tests::top11_move_preview_uses_projected_snap_point`
- `ui::chrome::chrome_tests::top11_move_uses_hovered_view_cplane_before_and_after_click`
- `ui::chrome::chrome_tests::top11_rotation_and_mirror_preview_use_hovered_view_plane`
- `ui::chrome::chrome_tests::visibility_toolbar_keeps_reference_order_and_unavailable_commands_inert`
- `ui::files::tests::stl_background_same_uuid_open_suppresses_old_completion`
- `ui::gumball_gpu_tests::certified_intersection_reopened_result_renders_and_undoes_in_gpu_viewport`
- `ui::gumball_gpu_tests::extract_wireframe_reopened_box_uses_published_gpu_viewport_and_one_undo`
- `ui::gumball_gpu_tests::point_command_waits_for_the_current_preview_to_be_published`
- `ui::gumball_gpu_tests::shared_world_lines_match_legacy_perspective_pixels`
- `ui::icon_size_audit::icon_size_audit_all_categories_at_common_resolutions_and_scales`
- `ui::icon_size_audit::icons_resize_in_the_same_window_and_restore_without_changing_slots`
- `ui::sidebar_palettes::tests::reference_slots_keep_counts_rows_and_group_gaps_at_every_dock_width`
- `ui::tests::box_preview_uses_the_current_pointer_on_the_same_frame`
- `ui::tests::box_second_click_does_not_jump_before_pointer_moves`
- `ui::tests::hover_metadata_materializes_but_pick_scratch_stays_pending_across_new`
- `ui::tests::hover_shares_viewport_buffers_under_pressure_and_across_new_document`
- `ui::tests::hover_source_preparation_worker_releases_document_after_new_or_cancel`
- `ui::tests::menu_and_cmd_start_background_brep_wireframe`
- `ui::tests::stationary_hover_retries_after_temporary_memory_pressure`
- `ui::tests::typed_command_offers_available_suggestions_and_enter_completes`
- `ui::tests::ui_polls_explicit_source_wire_worker_without_blocking_frame`
- `ui::undo_settings::tests::background_wireframe_memory_recovery_preserves_context`
- `ui::undo_settings::tests::extractwire_brep_retry_reclaims_history_owned_mesh`
- `ui::undo_settings::tests::mixed_extractwire_memory_recovery_keeps_selection_and_undo`
- `ui::undo_settings::tests::native_brep_wireframe_memory_recovery_retries_from_menu`
- `ui::undo_settings::tests::sphere_fit_direct_point_recovery_keeps_input_and_redo`
- `ui::undo_settings::tests::sphere_fit_selection_append_recovers_without_losing_existing_points`

### window_identity_guard (1)

- `window_identity_guard::every_window_of_the_application_carries_an_identity`

### workbench_regions (1)

- `workbench_regions::tests::narrow_window_yields_right_dock_with_note`
