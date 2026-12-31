// SPDX-License-Identifier: LGPL-2.1-or-later
//! The archive loader, builder and background source editor use the same
//! command declarations. Kernel and resource-owning pipe producers are
//! installed by their respective worker environments.
use crate::session::{
    curve_blend_history, mirror_history, pipe_history, ring_sweep, smart_blend, two_view_history,
};
use lamynus_core::{Result, producers::ProducerRegistry};
use lamynus_core::{gem_pave, gem_placement, producers};

struct Command {
    name: &'static str,
    solver: &'static str,
    update: bool,
    register: Option<fn(&mut ProducerRegistry) -> Result<()>>,
}

const fn builtin(name: &'static str, solver: &'static str, update: bool) -> Command {
    Command {
        name,
        solver,
        update,
        register: None,
    }
}
const fn app(
    name: &'static str,
    register: fn(&mut ProducerRegistry) -> Result<()>,
    update: bool,
) -> Command {
    Command {
        name,
        solver: "lamynus-app",
        update,
        register: Some(register),
    }
}
const COMMANDS: &[Command] = &[
    builtin(gem_placement::GEM_CONTROL_HISTORY_COMMAND, "lamynus", true),
    builtin(gem_pave::PAVE_PRONG_HISTORY_COMMAND, "lamynus", true),
    builtin(producers::GEM_CONTROL_SETTING_HISTORY_COMMAND, "lamynus", true),
    builtin(producers::RAIL_PROFILE_COMMAND, "lamynus-builder", true),
    builtin(producers::RING_RAIL_COMMAND, "lamynus-builder", false),
    builtin(producers::OUTSIDE_RAIL_COMMAND, "lamynus-builder", false),
    builtin(producers::JOIN_HISTORY_COMMAND, "lamynus-app", false),
    app(ring_sweep::COMMAND, ring_sweep::register, false),
    app(smart_blend::COMMAND, smart_blend::register, true),
    app(
        curve_blend_history::COMMAND,
        curve_blend_history::register,
        true,
    ),
    app(two_view_history::COMMAND, two_view_history::register, true),
    app(mirror_history::COMMAND, mirror_history::register, true),
    #[cfg(feature = "occt-brep")]
    builtin(pipe_history::COMMAND, "lamynus-app", true),
];

pub(crate) fn replay_keys() -> std::collections::BTreeSet<lamynus_archive::ReplayKey> {
    COMMANDS
        .iter()
        .map(|c| lamynus_archive::ReplayKey {
            solver: c.solver.into(),
            solver_version: if c.solver == "lamynus" {
                "1"
            } else {
                env!("CARGO_PKG_VERSION")
            }
            .into(),
            schema_version: 1,
            command: c.name.into(),
            command_version: 1,
        })
        .collect()
}
pub(in crate::session) fn follows_source(name: &str) -> bool {
    matches!(
        name,
        producers::GEM_FLOW_HISTORY_COMMAND | producers::GEM_FLOW_SETTING_HISTORY_COMMAND
    ) || COMMANDS.iter().any(|c| c.name == name && c.update)
}
pub(in crate::session) fn register(registry: &mut ProducerRegistry) -> Result<()> {
    for command in COMMANDS {
        if let Some(add) = command.register {
            add(registry)?;
        }
    }
    Ok(())
}
