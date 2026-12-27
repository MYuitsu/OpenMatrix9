// SPDX-License-Identifier: LGPL-2.1-or-later
#![forbid(unsafe_code)]
pub mod addons;
pub mod autocheck;

/// Replay modules implemented by every supported OM9 runtime configuration.
pub fn supported_replay_modules() -> std::collections::BTreeSet<om9_archive::ReplayKey> {
    [om9_archive::ReplayKey {
        solver: "om9".into(), solver_version: "1".into(), schema_version: 1,
        command: om9_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9".into(), solver_version: "1".into(), schema_version: 1,
        command: om9_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9".into(), solver_version: "1".into(), schema_version: 1,
        command: om9_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-builder".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: om9_core::producers::RAIL_PROFILE_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-builder".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: om9_core::producers::RING_RAIL_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-builder".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: om9_core::producers::OUTSIDE_RAIL_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-app".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: session::ring_sweep::COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-app".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: session::smart_blend::COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-app".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: om9_core::producers::JOIN_HISTORY_COMMAND.into(), command_version: 1,
    }, om9_archive::ReplayKey {
        solver: "om9-app".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: session::mirror_history::COMMAND.into(), command_version: 1,
    },
    #[cfg(feature = "occt-brep")]
    om9_archive::ReplayKey {
        solver: "om9-app".into(), solver_version: env!("CARGO_PKG_VERSION").into(), schema_version: 1,
        command: session::pipe_history::COMMAND.into(), command_version: 1,
    }].into_iter().collect()
}
mod brep_bridge;
#[cfg(all(feature = "occt-brep", not(feature = "test-fixtures")))]
mod brep_restore_host;
#[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
pub mod brep_restore_host;
pub mod command_events;
pub mod command_options;
pub mod curve_menu;
pub mod display;
pub mod dock_layout;
pub mod layout_profiles;
pub mod tool_panel;
pub mod f6;
pub mod fonts;
pub mod file_lifecycle;
pub mod gpu_viewport;
pub mod gpu_budget;
pub mod headless;
mod rhino_sections;
pub mod icons;
pub mod interaction_log;
pub mod layer_command;
pub mod layer_dialog;
pub mod mcp;
pub mod menu_catalog;
mod native_picker;
pub mod object_library;
pub use om9_command_options as option_parser;
pub mod panel_ops;
pub mod pictureframe;
pub mod polyline_options;
pub mod project_manager;
#[cfg(not(feature = "test-fixtures"))]
mod project_catalog;
#[cfg(feature = "test-fixtures")]
pub mod project_catalog;
pub mod report;
pub mod sculpt_catalog;
pub mod session;
pub mod solid_menu;
pub mod startup;
pub mod status_surface;
pub mod superselect;
pub mod surface_menu;
pub mod three_dm_host;
pub mod transform_menu;
pub mod transcript;
pub mod ui;
pub mod ui_replay;
mod offline;
mod viewport_capture;
pub mod utilities;
pub mod viewport_menu;
mod window_identity_guard;
pub mod workbench_regions;

/// Admission limits for an interactive document. Structural limits remain
/// independent of the hardware-derived managed byte ceiling.
pub fn document_limits() -> om9_core::budget::Limits {
    document_limits_with_memory_status().0
}

pub(crate) fn document_limits_with_memory_status() -> (om9_core::budget::Limits, bool) {
    fn env_u64(name: &str) -> Option<u64> {
        std::env::var(name).ok()?.trim().parse::<u64>().ok()
    }
    let total = om9_native_owner::physical_memory_bytes().filter(|&bytes| bytes > 0);
    let mut limits = document_limits_for_memory(total, env_u64("OM9_MAX_BYTES"));
    // Named stress level: 500k objects and the matching point budget. Individual variables still win.
    if std::env::var("OM9_STRESS_LEVEL").is_ok_and(|value| value.eq_ignore_ascii_case("500k")) {
        limits.max_objects = 500_000;
        limits.max_points = 500_000_000;
    }
    if let Some(value) = env_u64("OM9_MAX_OBJECTS") {
        limits.max_objects = value.clamp(1, 2_000_000);
    }
    if let Some(value) = env_u64("OM9_MAX_POINTS") {
        limits.max_points = value.clamp(1, 500_000_000);
    }
    (limits, total.is_some())
}

fn document_limits_for_memory(total: Option<u64>, requested_bytes: Option<u64>) -> om9_core::budget::Limits {
    let mut limits = om9_core::budget::Limits::default();
    if let Some(total) = total.filter(|&bytes| bytes > 0) {
        limits.max_bytes = (u128::from(total) * 3 / 5) as u64;
    }
    if let Some(value) = requested_bytes {
        limits.max_bytes = limits.max_bytes.min(value.clamp(1 << 20, 64 << 30));
    }
    // Imported meshes, editable BRep displays and their staged scene buffers
    // coexist during publication. Keep small machines and explicit memory
    // limits conservative. The byte and live commit checks still apply.
    if limits.max_bytes >= 6 << 30 {
        let capacity = (limits.max_bytes / 1024).min(32_000_000);
        limits.max_points = capacity;
        limits.max_nodes = capacity;
    }
    limits
}

#[cfg(test)]
mod interactive_limit_tests {
    use super::document_limits_for_memory;
    const MIB: u64 = 1024 * 1024;

    #[test]
    fn managed_limit_uses_physical_ram_with_conservative_fallback_and_lower_override() {
        let limits = document_limits_for_memory(Some(8 * 1024 * MIB), None);
        assert_eq!(limits.max_bytes, 8 * 1024 * MIB * 3 / 5);
        assert_eq!(limits.max_points, om9_core::budget::Limits::default().max_points);
        let large = document_limits_for_memory(Some(64 << 30), None);
        assert_eq!((large.max_points, large.max_nodes), (32_000_000, 32_000_000));
        let limited = document_limits_for_memory(Some(64 << 30), Some(512 * MIB));
        assert_eq!(limited.max_points, om9_core::budget::Limits::default().max_points);
        assert_eq!(document_limits_for_memory(None, None).max_bytes, 256 * MIB);
        assert_eq!(document_limits_for_memory(Some(512 * MIB), None).max_bytes, 512 * MIB * 3 / 5);
        assert_eq!(document_limits_for_memory(Some(8 * 1024 * MIB), Some(512 * MIB)).max_bytes, 512 * MIB);
        assert_eq!(document_limits_for_memory(Some(512 * MIB), Some(1024 * MIB)).max_bytes, 512 * MIB * 3 / 5);
        assert_eq!(document_limits_for_memory(None, Some(1024 * MIB)).max_bytes, 256 * MIB);
    }
}

pub mod camera_rig;
pub mod frame_scheduler;
pub mod navigation;
mod navigation_audit;
