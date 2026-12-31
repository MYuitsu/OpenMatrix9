# Integration test compilation inventory

The Windows workspace check used `cargo check --locked --workspace --tests --keep-going -j 2`. These are compiler diagnostics, not failed assertions. The check is separate from the 1,029 lamynus-app library cases. Local log `build/logs/cargo-20261213-161127-293202-47352.log`.

| Rust source | Diagnostics |
|---|---:|
| [crates/lamynus-app/tests/native_brep_worker.rs](../../crates/lamynus-app/tests/native_brep_worker.rs) | 97 |
| [crates/lamynus-app/tests/solid_difference_ui.rs](../../crates/lamynus-app/tests/solid_difference_ui.rs) | 94 |
| [crates/lamynus-app/tests/solid_workflows.rs](../../crates/lamynus-app/tests/solid_workflows.rs) | 30 |
| [crates/lamynus-app/tests/wireframe.rs](../../crates/lamynus-app/tests/wireframe.rs) | 28 |
| [crates/lamynus-app/tests/isocurve.rs](../../crates/lamynus-app/tests/isocurve.rs) | 27 |
| [crates/lamynus-app/tests/stl_export.rs](../../crates/lamynus-app/tests/stl_export.rs) | 19 |
| [crates/lamynus-core/tests/retained_entity_baselines.rs](../../crates/lamynus-core/tests/retained_entity_baselines.rs) | 16 |
| [crates/lamynus-app/tests/dup_border.rs](../../crates/lamynus-app/tests/dup_border.rs) | 12 |
| [crates/lamynus-app/tests/measure_extended.rs](../../crates/lamynus-app/tests/measure_extended.rs) | 10 |
| [crates/lamynus-app/tests/solid.rs](../../crates/lamynus-app/tests/solid.rs) | 10 |
| [crates/lamynus-archive/tests/project_codec_acceptance.rs](../../crates/lamynus-archive/tests/project_codec_acceptance.rs) | 9 |
| [crates/lamynus-app/tests/l2_01_13.rs](../../crates/lamynus-app/tests/l2_01_13.rs) | 8 |
| [crates/lamynus-app/tests/solid_fit_source.rs](../../crates/lamynus-app/tests/solid_fit_source.rs) | 7 |
| [crates/lamynus-app/tests/stress_instances.rs](../../crates/lamynus-app/tests/stress_instances.rs) | 7 |
| [crates/lamynus-app/tests/sphere_gumball_source.rs](../../crates/lamynus-app/tests/sphere_gumball_source.rs) | 6 |
| [crates/lamynus-kernel/tests/ring_family_brep.rs](../../crates/lamynus-kernel/tests/ring_family_brep.rs) | 5 |
| [crates/lamynus-kernel/tests/l2_02_05.rs](../../crates/lamynus-kernel/tests/l2_02_05.rs) | 5 |
| [crates/lamynus-core/tests/atomic_transactions.rs](../../crates/lamynus-core/tests/atomic_transactions.rs) | 5 |
| [crates/lamynus-app/tests/measure.rs](../../crates/lamynus-app/tests/measure.rs) | 4 |
| [crates/lamynus-app/tests/command_options_interface.rs](../../crates/lamynus-app/tests/command_options_interface.rs) | 4 |
| [crates/lamynus-app/tests/sphere_history_measurement.rs](../../crates/lamynus-app/tests/sphere_history_measurement.rs) | 3 |
| [crates/lamynus-app/tests/preview_picking_bench.rs](../../crates/lamynus-app/tests/preview_picking_bench.rs) | 3 |
| [crates/lamynus-app/tests/trimmed_surface_3dm_export.rs](../../crates/lamynus-app/tests/trimmed_surface_3dm_export.rs) | 3 |
| [crates/lamynus-app/tests/stl_memory_probe.rs](../../crates/lamynus-app/tests/stl_memory_probe.rs) | 3 |
| [crates/lamynus-app/tests/three_dm_brep_pick.rs](../../crates/lamynus-app/tests/three_dm_brep_pick.rs) | 3 |
| [crates/lamynus-exchange/tests/current_overlay_review.rs](../../crates/lamynus-exchange/tests/current_overlay_review.rs) | 3 |
| [crates/lamynus-exchange/tests/export_authority.rs](../../crates/lamynus-exchange/tests/export_authority.rs) | 3 |
| [crates/lamynus-app/tests/selection_overlay.rs](../../crates/lamynus-app/tests/selection_overlay.rs) | 2 |
| [crates/lamynus-app/tests/curve_shape_audit.rs](../../crates/lamynus-app/tests/curve_shape_audit.rs) | 2 |
| [crates/lamynus-app/tests/accuracy_fixture.rs](../../crates/lamynus-app/tests/accuracy_fixture.rs) | 2 |
| [crates/lamynus-app/tests/sphere_history_correctness.rs](../../crates/lamynus-app/tests/sphere_history_correctness.rs) | 2 |
| [crates/lamynus-kernel/tests/brep_shared_validation_probe.rs](../../crates/lamynus-kernel/tests/brep_shared_validation_probe.rs) | 2 |
| [crates/lamynus-core/tests/undo_inventory_bench.rs](../../crates/lamynus-core/tests/undo_inventory_bench.rs) | 2 |
| [crates/lamynus-core/tests/brep_source_capture_bench.rs](../../crates/lamynus-core/tests/brep_source_capture_bench.rs) | 2 |
| [crates/lamynus-app/tests/curve_menu.rs](../../crates/lamynus-app/tests/curve_menu.rs) | 1 |
| [crates/lamynus-app/tests/navigation_drag.rs](../../crates/lamynus-app/tests/navigation_drag.rs) | 1 |
| [crates/lamynus-app/tests/three_dm_native_roundtrip.rs](../../crates/lamynus-app/tests/three_dm_native_roundtrip.rs) | 1 |
| [crates/lamynus-app/tests/surface_memory_probe.rs](../../crates/lamynus-app/tests/surface_memory_probe.rs) | 1 |
| [crates/lamynus-app/tests/object_info_overlay.rs](../../crates/lamynus-app/tests/object_info_overlay.rs) | 1 |
| [crates/lamynus-app/tests/headless_render.rs](../../crates/lamynus-app/tests/headless_render.rs) | 1 |
| [crates/lamynus-kernel/tests/face_nurbs.rs](../../crates/lamynus-kernel/tests/face_nurbs.rs) | 1 |
| [crates/lamynus-scene/tests/surface_broad_phase.rs](../../crates/lamynus-scene/tests/surface_broad_phase.rs) | 1 |
| [crates/lamynus-core/tests/rhino_semantics.rs](../../crates/lamynus-core/tests/rhino_semantics.rs) | 1 |
| **Total** | **447** |

## Recheck after the API migration

All 447 compiler diagnostics above cleared. Cargo metadata lists 491 integration targets. The inventory of files in the temporary runners matched that set exactly. Default checks use the product features. The worker target requires both OCCT and test controls. The second check enables those controls explicitly.

The run used the existing target directory and two Cargo build jobs. Integration modules were grouped by crate to limit linking and disk use. The groups have shared process state, so their timings and failures can differ from individual binaries. Exchange, render, allocator probes, DLL tests and selected app tests also ran as independent targets. Render was rerun serially after the grouped process stalled. Matrix doctests ran separately to prevent conflicting DLL exports. Counts replace overlapping runs and include the ordinary ignored status of opt-in probes. The extra worker and performance runs below are separate.

| Scope | Passed | Failed | Ignored |
|---|---:|---:|---:|
| 43 affected targets | 954 | 52 | 128 |
| Remaining Rust tests including doctests | 6064 | 51 | 195 |
| Total | 7018 | 103 | 323 |

The 43 targets initially reported 181 runtime failures after compilation was restored. The latest run reported 52. The integration helpers preserve paired source and display data for legacy input, including instance definitions. A synthesized v4 test input exercises the reader only. It does not certify the production writer. The box oracle verifies 12 edges and 12 face centre lines independently with five world samples per segment in either direction. Checks for layers, placement, Undo and Redo remain active.

Open issues include legacy v4 creation order on reopen, unsupported BRep writes through old archive paths, wire counts for curved solids, command prompts, worker refusals and memory admission. Five Exchange staging tests require H drive on a checkout using L. No desktop acceptance or manufacturing validation was performed.

## Release performance

The final locked Release build completed on 2026-12-13 at 18:54 local time. The 64,775,680-byte executable at `target/release/lamynus.exe` has SHA-256 `38235cf89cc532d294056df1dcf1533b842d28e3925d471a41e0ec7877f9c927`. The final MCP checks used this executable. See `build/logs/lamynus-447-menu-final.log` and `build/logs/perf447-final.json`.

Run `python tools/benchmark_lamynus_brep_mcp.py` after building the release executable. Each sample measures the MCP round trip. The separate state read checks object count and command completion. Measurements exclude startup, two warmups and viewport presentation.

| Operation | Samples | Median ms | P95 ms |
|---|---:|---:|---:|
| New | 20 | 0.514 | 0.631 |
| Sphere 5 | 20 | 21.226 | 21.756 |
| Undo | 20 | 2.957 | 3.123 |
| Redo | 20 | 20.188 | 20.601 |
| SelAll | 40 | 0.16 | 0.217 |
| Sphere wireframe | 20 | 3.03 | 3.253 |
| Reset | 20 | 0.503 | 0.533 |
| Box 4 5 6 | 20 | 13.182 | 13.406 |
| Box wireframe | 20 | 9.189 | 9.544 |

All seven opt-in Release probes passed. Picking index rebuild for 2,001 objects had median 0.947 ms and P95 0.993 ms. For 200 instances of a shared BRep those values were 0.071 and 0.097 ms. Capturing 128 distinct sources took a median 11,193 µs serially and 23 µs in a batch in the same probe. The Undo inventory for 512 distinct objects with eight steps took a median 861 µs. These are current measurements without a prior release baseline.

Nine opt-in worker tests and nine MCP menu tests passed separately. The menu probe recorded 362 accepted dispatches and 12 requiring preconditions. Acceptance alone does not validate geometry.

## Local evidence

Local logs are under `build/logs/`. Grouped test runner files were temporary. Use the original target names with Cargo for individual reproduction.

- final43 · `cargo-20261213-183907-370500-7776.log`
- appfull · `cargo-20261213-182650-059830-48548.log`
- apptail · `cargo-20261213-184815-348268-20320.log`
- ex2 · `cargo-20261213-182252-992136-2152.log`
- other2 · `cargo-20261213-182219-763676-36196.log`
- isolated · `cargo-20261213-184237-108401-32984.log`
- matrixRun · `cargo-20261213-182441-701307-44712.log`
- plugins · `cargo-20261213-183055-963192-2152.log`
- alloc · `cargo-20261213-183114-114243-47596.log`
- renderRun · `cargo-20261213-183038-484233-1616.log`
- bins · `cargo-20261213-184010-195990-42884.log`
- doctests · `cargo-20261213-183224-271554-12484.log`
- docs3 · `cargo-20261213-184137-753011-41484.log`
- matrixdoc · `cargo-20261213-184114-053198-27988.log`
- workers · `cargo-20261213-183207-106862-12672.log`
- auditcurve · `cargo-20261213-184352-793268-44052.log`
- perfjob · `cargo-20261213-182321-519473-36368.log`
- lastnormal · `cargo-20261213-184916-509876-37876.log`
- lastfeatures · `cargo-20261213-184934-538301-13820.log`
- lastrelease · `cargo-20261213-185003-300650-28196.log`

## Remaining runtime failures

- `object_info_overlay::i1_to_i5_the_info_is_sourced_from_the_model`
- `solid::solid_ellipsoid_from_foci_marker_limit_retries_without_partial_commit`
- `solid::solid_extrude_pipe_extract_and_fillet_dispatch`
- `solid::direct_solid_dimensions_follow_centimeter_document_units`
- `solid_difference_ui::viewport_click_collects_create_solid_surface_and_rejects_open_set`
- `solid_difference_ui::viewport_dupedge_reports_candidate_budget_error_and_keeps_session`
- `solid_difference_ui::viewport_dupedge_reopened_trimmed_arc_keeps_source_geometry`
- `solid_difference_ui::viewport_pipe_global_station_on_arc`
- `solid_difference_ui::viewport_pipe_global_varying_radius_on_arc`
- `solid_difference_ui::viewport_pipe_mixed_chain_accepts_endpoint_and_station_points`
- `solid_difference_ui::viewport_pipe_multiple_global_station_on_mixed_rails`
- `solid_difference_ui::viewport_slab_development_selects_arc_and_creates_sector`
- `solid_difference_ui::viewport_slab_development_selects_circle_and_creates_annulus`
- `solid_difference_ui::viewport_slab_development_selects_nurbs_and_creates_sector`
- `solid_difference_ui::viewport_slab_development_selects_reversed_nurbs`
- `solid_fit_source::sphere_fit_native_source_failures_preserve_pending_and_redo`
- `command_options_interface::cylinder_returns_to_center_from_other_base_modes`
- `command_options_interface::cylinder_tangent_uses_shared_option_routes`
- `command_options_interface::truncated_cone_tangent_and_point_use_shared_option_routes`
- `command_options_interface::tube_tangent_uses_shared_option_routes`
- `stl_export::native_brep_snapshot_roundtrip_preserves_sphere_source_geometry`
- `wireframe::extract_wireframe_closed_curves_are_exact_for_both_display_profiles`
- `wireframe::extract_wireframe_mixed_reopened_sources_are_one_transaction`
- `wireframe::extract_wireframe_multiple_affine_cylinder_and_box_match_world_geometry`
- `wireframe::extract_wireframe_multiple_reopened_box_and_cylinder_shell_preserves_edges`
- `wireframe::extract_wireframe_multiple_reopened_box_and_sphere_are_atomic`
- `wireframe::extract_wireframe_nested_blocks_reopened_instances_and_undo`
- `wireframe::extract_wireframe_native_brep_failure_after_other_source_keeps_redo`
- `wireframe::extract_wireframe_nested_invalid_native_after_valid_leaf_keeps_redo`
- `wireframe::extract_wireframe_reopened_compound_keeps_box_and_sphere_edges`
- `wireframe::extract_wireframe_reopened_sphere_skips_poles_and_keeps_source_seam`
- `wireframe::extract_wireframe_trimmed_arcs_keep_geometry_for_two_profiles`
- `wireframe::extract_wireframe_trimmed_plane_preserves_loops_and_undo`
- `wireframe::extract_wireframe_scaled_sphere_single_curve_keeps_placement`
- `dup_border::dupborder_multiple_brep_and_surface_boundaries_after_reopen`
- `dup_border::native_border_mixed_selection_and_invalid_source_are_atomic`
- `headless_render::mirrored_nested_mesh_and_brep_render_and_pick_at_expected_positions`
- `isocurve::native_brep_isocurve_preserves_trim_and_history_after_reopen`
- `project_codec_acceptance::container_states_schema_document_id_layers_and_brep_payload`
- `project_codec_acceptance::damaged_container_is_refused_before_any_document_is_published`
- `project_codec_acceptance::brep_source_and_display_round_trip_without_mesh_substitution`
- `project_codec_acceptance::existing_v4_brep_keeps_source_and_topology_after_roundtrip`
- `project_codec_acceptance::history_and_feature_placeholders_reopen_without_recompute_support`
- `project_codec_acceptance::replay_key_matches_are_not_required_for_plain_document_reopen`
- `project_codec_acceptance::layer_visibility_and_lock_state_round_trip_with_stable_ids`
- `project_codec_acceptance::roundtrip_fixture_keeps_two_layers_box_instance_group_and_jobbag_reference`
- `atomic_transactions::malformed_brep_is_rejected_without_losing_existing_redo`
- `retained_entity_baselines::legacy_brep_baseline_keeps_original_display_sensitive_interpretation`
- `retained_entity_baselines::legacy_definition_keeps_display_sensitive_baseline`
- `current_overlay_review::shared_definition_overlay_ignores_member_display_change_after_snapshot`
- `ring_family_brep::ring_feasibility_uses_source_not_viewport_triangles`
- `ring_family_brep::ring_producer_admission_covers_staging_and_retained_output`
- `join_history_ui::downstream_join_failure_keeps_parent_and_both_children_unchanged`
- `layer_controller::nested_scene_metadata_and_new_point_refuse_aggregate_budget_without_mutation`
- `left_stack_layers::icon_edge_follows_the_rail_width`
- `left_stack_layers::max_rail_keeps_the_canvas_minimum`
- `mcp_stdio::executable_reopens_certified_box_intersection_and_undoes`
- `mcp_stdio::executable_reopens_mixed_wire_sources_and_saves_one_undo_transaction`
- `mcp_stdio::executable_reopens_native_fit_selection_and_undoes`
- `mcp_stdio::executable_reopens_box_extracts_source_wireframe_and_undoes_as_one_step`
- `migrate_cli_memory::legacy_cli_respects_ram_override_and_preserves_source_before_retry`
- `panel_ops::n34_menu_placement_has_exactly_one_door_in_the_ui`
- `boolean_request_capture::batch_capture_preserves_requested_order_and_refuses_atomically_without_losing_redo`
- `preview_drag::shift_pick_makes_the_rectangle_square`
- `polyline_options_interface::every_polyline_parameter_has_the_same_keyboard_pointer_and_typed_behavior`
- `ui_events::click_factory_extrude_lines_hover_then_pick_through_finger_matches_cmd`
- `ui_replay::delete_removes_the_selected_line`
- `workbench_regions_sizes::left_rail_max_justification_table`
- `chrome_actions::main_menu_category_tabs_switch_palette_without_document_mutation`
- `chrome_actions::view_menu_switches_active_and_maximized_view`
- `cold_layers::actual_cli_explicitly_migrates_v3_then_fresh_process_reopens_v4_without_inferred_slot`
- `cold_layers::fresh_owned_process_restores_actual_dialog_commits_and_rejects_the_old_handle`
- `cold_layers::independent_owned_process_restores_layer_current_and_explicit_object_preferences`
- `cold_layers::independent_process_restores_unicode_preset_and_independent_hidden_flags`
- `cold_reopen::actual_process_requires_explicit_v1_upgrade_and_preserves_durable_identity`
- `cold_reopen::actual_schema2_upgrade_preserves_embedded_bytes_and_does_not_invent_native_sources`
- `command_transactions::u1_to_u4_a_failure_writes_nothing`
- `addon_session::every_addon_command_has_an_icon_that_calls_it`
- `addon_session::general_options_persist_matrix_language_and_change_line_summary`
- `addon_session::jewelry_flow_through_the_controller`
- `addon_session::styles_follow_stones_through_the_controller`
- `addon_session::surface_and_solid_menus_run_end_to_end`
- `delete_box::a_box_selected_by_click_then_delete_leaves_an_empty_document`
- `delete_box::a_selected_box_deletes_through_the_controller`
- `document_contract::snapshot_and_master_pressure_keep_history_and_observers_then_retry`
- `file_lifecycle_cold::controller_saved_documents_survive_new_open_and_independent_cold_inspection`
- `gem_cluster_panel::cluster_construction_curve_viewport_pick_commits_and_reopens_for_edit`
- `annotation_ui::hovering_distance_draws_a_value_before_commit_and_keeps_the_document_unchanged`
- `scene_allocation_peak.rs  moving_reallocation_cannot_exceed_admitted_nested_scene_or_cloud_peak`
- `retained_stage_review.rs  cancellation_after_request_materialization_closes_created_inputs_and_removes_private_directory`
- `retained_stage_review.rs  child_cancel_union_retains_all_three_owners_and_refuses_fifth_flag_before_growth`
- `retained_stage_review.rs  equal_counter_foreign_authority_and_closed_target_reject_without_changing_staged_bytes`
- `retained_stage_review.rs  request_sha_matches_guarded_bytes_and_handle_denies_rename_or_replacement`
- `retained_stage_review.rs  stage_packet_allocation_peak_is_bounded_with_all_prior_and_external_owners`
- `definition_units::definition_units_roundtrip_preserves_native_and_source_identity_in_schema4`
- `layer_schema::schema3_requires_explicit_migration_and_invents_no_slots_from_names`
- `layer_schema::schema4_roundtrip_keeps_preset_hidden_explicit_permissions_and_uuid`
- `resource_chunks::legacy_schema1_requires_explicit_migration_with_empty_resources_and_unchanged_ids`
- `resource_chunks::schema2_migration_preserves_binary_resources_without_inventing_source_provenance`
- `resource_chunks::schema4_resources_are_binary_chunks_and_hydrated_exactly_without_external_paths`
- `history_source_hash::streamed_hash_matches_the_previous_length_prefixed_json_format`
- `retained_storage_receipts::admission_peers_observe_reclaim_and_release_the_primary_projection_charge`
- `l2_01_10::boolean_accounts_for_both_live_input_displays`
