// SPDX-License-Identifier: LGPL-2.1-or-later
//! Add-on integration (Preferences › Add-ons).
//!
//! `lamynus-addons` owns packages, manifests, enable state, settings and keymap. This module
//! opens the host at startup and derives the name table the controller uses so menu,
//! sidebar icons, F6 and CMD light up the commands add-ons provide. A typed Matrix command
//! name (`gvGemOnCrv`), its feature id (`LAMYNUS-GEM-002`) and its catalog code
//! (`BuilderGemOnCrv`) all resolve to the same code. Commands no add-on provides keep the
//! existing rule: visible and disabled.

use eframe::egui;
use lamynus_addons::catalog::Catalog;
use lamynus_addons::host::{Host, HostConfig, Startup, default_config_dir};
use lamynus_addons::manifest::RuntimeKind;
use lamynus_addons::native::NativeRuntime;
use lamynus_addons::semver::Version;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub type SharedHost = Arc<Mutex<Host>>;

/// A feature row's id and typed command name (from `assets/features.json`).
#[derive(Clone, Copy)]
pub struct FeatureName<'a> {
    pub id: &'a str,
    pub command: Option<&'a str>,
}

/// lowercase name (catalog code, feature id or typed command) → catalog code.
pub fn provided_names<'a>(host: &Host, features: &[FeatureName<'a>]) -> BTreeMap<String, String> {
    // A command the add-on marks `builtin` is Lamynus's own: while Lamynus's command for its catalog
    // code is available, the add-on does not take its names, so menus, icons and typed names
    // run Lamynus's command (exact solids). Without it (a build without the kernel) the add-on's
    // own handler stands in.
    let bound: Vec<_> = host
        .bound_commands()
        .into_iter()
        .filter(|(code, _, _)| !defers_to_builtin(host, code))
        .collect();
    // A command's own code always names it, whatever feature or alias another command has.
    let mut map: BTreeMap<String, String> = bound
        .iter()
        .map(|(code, _, _)| (code.to_ascii_lowercase(), code.clone()))
        .collect();
    for (code, _owner, _label) in &bound {
        if let Some(info) = host.command_info(code) {
            for alias in &info.command.aliases {
                let alias = alias.to_ascii_lowercase();
                map.entry(alias).or_insert_with(|| code.clone());
            }
        }
    }
    // Prefer editable TSClay cages for ring icons when SubD is installed. Keep the
    // standalone Builders package and its legacy settings usable without SubD.
    for (code, aliases) in [
        ("TSClayRing", &["ClayooCreationRing", "ClayRing", "ClayooRing", "SubDRing"][..]),
        ("TSClaySignetRing", &["ClayooCreationSignetRing", "ClaySignetRing", "ClayooSignet", "SubDSignet"][..]),
    ] {
        if map.contains_key(&code.to_ascii_lowercase()) {
            for alias in aliases {
                map.insert(alias.to_ascii_lowercase(), code.to_owned());
            }
        }
    }
    // Explicit command IDs and manifest aliases outrank inferred feature names.
    let reserved: std::collections::BTreeSet<String> = map.keys().cloned().collect();
    for (code, _owner, _label) in &bound {
        if let Some(feature) = crate::icons::feature_for(code) {
            let mut names = vec![feature.to_ascii_lowercase()];
            for f in features {
                if f.id == feature
                    && let Some(cmd) = f.command
                    && !cmd.trim().is_empty()
                {
                    names.push(cmd.trim().to_ascii_lowercase());
                }
            }
            for name in names {
                if !reserved.contains(&name) {
                    map.insert(name, code.clone());
                }
            }
        }
    }
    map
}

/// Whether an add-on command hands over to Lamynus's own command of the same catalog code.
pub fn defers_to_builtin(host: &Host, code: &str) -> bool {
    host.command_info(code).is_some_and(|info| info.command.builtin)
        && crate::icons::feature_for(code)
            .is_some_and(|feature| crate::session::Controller::availability(feature).is_ok())
}

/// The Lamynus command catalog shipped in the binary.
pub fn catalog() -> Result<Catalog, String> {
    Catalog::builtin()
}

pub fn lamynus_version() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(0, 1, 0))
}

/// A host with the runtimes this build supports.
pub fn new_host(config: HostConfig) -> Host {
    let mut host = Host::new(config);
    host.register_runtime(RuntimeKind::Native, Box::new(NativeRuntime::new()));
    host
}

/// Open the add-on host for the interactive application.
///
/// - user repository and `userprefs.toml`: `LAMYNUS_CONFIG_DIR` or the per-version config folder;
/// - system repository: `addons/` beside the executable or in macOS bundle Resources;
/// - `LAMYNUS_SAFE_MODE=1` starts without enabling any add-on and without rewriting preferences.
pub fn open_host() -> Result<(SharedHost, Vec<String>), String> {
    open_host_in(None)
}

/// Open the add-on host using an explicit user configuration directory when supplied.
pub fn open_host_in(config_dir: Option<std::path::PathBuf>) -> Result<(SharedHost, Vec<String>), String> {
    let version = lamynus_version();
    let dir = config_dir.unwrap_or_else(|| default_config_dir(version));
    let mut config = HostConfig::new(version, catalog()?, dir);
    config.system_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let directory = exe.parent()?;
            #[cfg(target_os = "macos")]
            if directory.ends_with("Contents/MacOS") {
                return Some(directory.parent()?.join("Resources/addons"));
            }
            Some(directory.join("addons"))
        })
        .filter(|dir| dir.is_dir());
    let mut host = new_host(config);
    let safe_mode = std::env::var("LAMYNUS_SAFE_MODE").is_ok_and(|v| v.trim() == "1");
    host.startup(&Startup {
        safe_mode,
        only: None,
    });
    let log = std::mem::take(&mut host.log);
    Ok((Arc::new(Mutex::new(host)), log))
}

/// Parse a normalized Lamynus shortcut (`Ctrl+Shift+G`) into egui terms.
pub fn egui_shortcut(keys: &str) -> Option<(egui::Modifiers, egui::Key)> {
    let mut mods = egui::Modifiers::NONE;
    let mut key = None;
    for part in keys.split('+') {
        match part {
            "Ctrl" => mods.ctrl = true,
            "Alt" => mods.alt = true,
            "Shift" => mods.shift = true,
            "Meta" => mods.mac_cmd = true,
            other => key = egui::Key::from_name(if other == "Esc" { "Escape" } else { other }),
        }
    }
    key.map(|k| (mods, k))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipped_catalog_has_gem_commands() {
        let c = catalog().unwrap();
        assert_eq!(c.group_of("BuilderGemOnCrv"), Some("Gems"));
        assert_eq!(c.group_of("BuilderGemCountOnCrv"), Some("Gems"));
    }
    #[test]
    fn shortcuts_map_to_egui() {
        let (m, k) = egui_shortcut("Ctrl+Shift+G").unwrap();
        assert!(m.ctrl && m.shift && !m.alt);
        assert_eq!(k, egui::Key::G);
        assert_eq!(egui_shortcut("Alt+F4").unwrap().1, egui::Key::F4);
        assert!(egui_shortcut("Ctrl+Nope").is_none());
    }
}
