// SPDX-License-Identifier: LGPL-2.1-or-later
//! `docs/matrix9-commands.md` lists every command of the Matrix-style menus with its menu
//! position, icon, name and what runs it today. It is a checked artifact: the commands come
//! from `Resources/menu/layout.json` and the status from the same resolution an icon click
//! uses (`Controller::icon_target`) with the bundled add-ons installed.
//!
//! Regenerate after adding commands:
//! `LAMYNUS_UPDATE_CATALOG=1 cargo test -p lamynus-app --test command_catalog`
use lamynus_addons::host::{Host, HostConfig, InstallOptions, Startup, build_package};
use lamynus_addons::manifest::RuntimeKind;
use lamynus_addons::runtime::{LoadRequest, Runtime};
use lamynus_app::addons::FeatureName;
use lamynus_app::session::Controller;
use lamynus_core::budget::Limits;
use lamynus_core::model::Document;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The groups the catalog covers, in menu order (`Clayoo` is the SubD menu).
const MENUS: &[(&str, &str)] = &[
    ("Curve", "Curve"),
    ("Surface", "Surface"),
    ("Solid", "Solid"),
    ("Transform", "Transform"),
    ("Clayoo", "SubD (Clayoo)"),
    ("Builder", "Builder"),
    ("Tools", "Tools"),
    ("Gems", "Gems"),
    ("Settings", "Settings"),
    ("Cutters", "Cutters"),
];
/// Bundled add-ons whose commands count as available.
const ADDONS: &[&str] = &["matrix"];

/// Declares the manifest's commands; the catalog never runs them.
struct Declared;
impl Runtime for Declared {
    fn load(&mut self, req: &LoadRequest) -> Result<Vec<String>, String> {
        Ok(req.manifest.commands.iter().map(|c| c.id.clone()).collect())
    }
    fn unload(&mut self, _id: &str) {}
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn host(tmp: &Path) -> Arc<Mutex<Host>> {
    let catalog = lamynus_app::addons::catalog().unwrap();
    let mut h = Host::new(HostConfig::new(
        lamynus_app::addons::lamynus_version(),
        catalog.clone(),
        tmp.join("config"),
    ));
    h.register_runtime(RuntimeKind::Python, Box::new(Declared));
    h.startup(&Startup::default());
    for name in ADDONS {
        let stage = tmp.join(name);
        fs::create_dir_all(&stage).unwrap();
        let manifest =
            fs::read_to_string(repo().join(format!("addons/{name}/addon/lamynus_addon.toml")))
                .unwrap()
                .replace("@PLATFORM@", "any")
                .replace("runtime = \"native\"", "runtime = \"python\"")
                .replace("@ENTRY@", "entry.bin");
        fs::write(stage.join("lamynus_addon.toml"), manifest).unwrap();
        fs::write(stage.join("entry.bin"), b"declared").unwrap();
        copy_tree(&repo().join(format!("addons/{name}/addon/icons")), &stage.join("icons"));
        copy_tree(&repo().join(format!("addons/{name}/addon/commands")), &stage.join("commands"));
        copy_tree(&repo().join(format!("addons/{name}/addon/lang")), &stage.join("lang"));
        let (_, zip) = build_package(&stage, Some(&catalog)).unwrap_or_else(|e| panic!("{e:?}"));
        let path = tmp.join(format!("{name}.zip"));
        fs::write(&path, zip).unwrap();
        let r = h
            .install_zip(
                &path,
                &InstallOptions {
                    enable: true,
                    grant_permissions: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(r.enabled, "{name}: {:?}", r.warnings);
    }
    Arc::new(Mutex::new(h))
}

fn copy_tree(from: &Path, to: &Path) {
    if !from.is_dir() {
        return;
    }
    fs::create_dir_all(to).unwrap();
    for f in fs::read_dir(from).unwrap() {
        let f = f.unwrap().path();
        let dst = to.join(f.file_name().unwrap());
        if f.is_dir() {
            copy_tree(&f, &dst);
        } else {
            fs::copy(&f, dst).unwrap();
        }
    }
}

/// `Resources/icons/<group>-minimal/<code>.svg`, relative to `Resources/icons`.
fn svg(code: &str) -> Option<String> {
    let root = repo().join("Resources/icons");
    let mut dirs: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    dirs.sort();
    dirs.into_iter().find_map(|d| {
        let f = d.join(format!("{code}.svg"));
        f.is_file()
            .then(|| format!("{}/{code}.svg", d.file_name().unwrap().to_string_lossy()))
    })
}

fn render() -> String {
    let tmp = std::env::temp_dir().join(format!("lamynus-catalog-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let features: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../assets/features.json")).unwrap();
    let names: Vec<FeatureName> = features
        .iter()
        .map(|f| FeatureName {
            id: f["id"].as_str().unwrap(),
            command: f["command"].as_str(),
        })
        .collect();
    let by_id: BTreeMap<&str, &str> = features
        .iter()
        .filter_map(|f| Some((f["id"].as_str()?, f["name"].as_str()?)))
        .collect();
    let host = host(&tmp);
    let mut c = Controller::new(Document::new("catalog"), Limits::default()).unwrap();
    c.attach_addons(host.clone(), &names);
    // Lamynus alone: what an icon runs without the add-on.
    let plain = Controller::new(Document::new("catalog"), Limits::default()).unwrap();
    let layout: lamynus_addons::catalog::MenuLayout =
        serde_json::from_str(lamynus_addons::catalog::BUILTIN_LAYOUT).unwrap();
    let mut groups = vec![("Top 11 buttons", "—", &layout.quick)];
    for (name, title) in MENUS {
        let menu = layout.menus.iter().find(|m| m.name == *name).unwrap();
        groups.push((*title, menu.color.as_str(), &menu.commands));
    }
    let mut sections = Vec::new();
    let mut summary = Vec::new();
    for (title, color, commands) in groups {
        let count = commands.len();
        let (mut core, mut addon, mut neither) = (0, 0, 0);
        let mut rows = Vec::new();
        for (index, command) in commands.iter().enumerate() {
            let code = command.as_str();
            let i = index + 1;
            let icon = lamynus_app::icons::icon_for_command(code).unwrap_or(code);
            let target = c.icon_target(icon, None);
            let feature = lamynus_app::icons::feature_for(icon);
            let name = lamynus_app::curve_menu::by_icon(icon)
                .map(|b| b.label)
                .or_else(|| lamynus_app::surface_menu::by_icon(icon).map(|b| b.label))
                .or_else(|| feature.and_then(|f| by_id.get(f).copied()))
                .filter(|n| !n.is_empty())
                .unwrap_or(icon);
            // The Top 11 buttons run Lamynus's own Top 11 actions (Move, Join, Ring Rail …).
            let top11 = [
                icon,
                code.trim_start_matches("TopIcon").trim_end_matches("On"),
            ]
            .into_iter()
            .any(|n| lamynus_core::top11::Top11Action::from_icon(n).is_some());
            let builtin = top11 || plain.icon_target(icon, None).is_some_and(|t| t.enabled);
            let by_addon = target.as_ref().is_some_and(|t| t.addon);
            if builtin {
                core += 1;
            }
            if by_addon {
                addon += 1;
            }
            if !builtin && !by_addon {
                neither += 1;
            }
            let status = match (&target, builtin) {
                (Some(t), b) if t.addon => {
                    let owner = host
                        .lock()
                        .unwrap()
                        .command_info(&t.command)
                        .map(|i| i.owner)
                        .unwrap_or_default();
                    if b {
                        format!("add-on `{owner}` (Lamynus also has it)")
                    } else {
                        format!("add-on `{owner}`")
                    }
                }
                (_, true) => if top11 { "Lamynus (Top 11)".to_owned() } else { "Lamynus".to_owned() },
                _ => "—".to_owned(),
            };
            let svg = svg(code).map_or("—".to_owned(), |s| format!("`{s}`"));
            rows.push(format!("| {i} | `{code}` | {name} | {svg} | {status} |"));
        }
        summary.push(format!(
            "| {title} | {core} | {addon} | {neither} | {count} |"
        ));
        sections.push(format!(
            "## {title}\n\nMenu colour: {}. Lamynus built in: {core}, Lamynus Matrix add-on: {addon}, neither: {neither} of {count}.\n\n\
             | Position | Code | Name | Icon | Runs |\n|---|---|---|---|---|\n{}\n",
            color,
            rows.join("\n")
        ));
    }
    fs::remove_dir_all(&tmp).unwrap();
    format!(
        "# Matrix-style command catalog\n\n\
         Generated by `crates/lamynus-app/tests/command_catalog.rs` from `Resources/menu/layout.json`,\n\
         the icon table and the bundled add-on manifests. Do not edit by hand; regenerate with\n\
         `LAMYNUS_UPDATE_CATALOG=1 cargo test -p lamynus-app --test command_catalog`.\n\n\
         - **Position**: the slot in the menu palette, counted left to right and top to bottom.\n\
         - **Icon**: the authored SVG under `Resources/icons/`.\n\
         - **Runs**: what a click on the icon runs.\n\
         \x20 - add-on `lamynus_matrix`: the Lamynus Matrix add-on package runs it while the package is\n\
         \x20   installed and enabled (icon, typed name and F6 alike).\n\
         \x20 - `Lamynus`: Lamynus's own command, when the add-on is not enabled (or does not have it).\n\
         \x20 - `—`: neither has it yet.\n\
         - With the add-on enabled, its command takes the icon; disabling the add-on gives the\n\
         \x20 icon back to Lamynus's own command.\n\n\
         ## Summary\n\n| Group | Lamynus built in | Lamynus Matrix add-on | Neither | Commands |\n|---|---|---|---|---|\n{}\n\n{}",
        summary.join("\n"),
        sections.join("\n")
    )
}

#[test]
fn catalog_matches_menus_icons_and_addons() {
    let path = repo().join("docs/matrix9-commands.md");
    let text = render();
    if std::env::var_os("LAMYNUS_UPDATE_CATALOG").is_some() {
        fs::write(&path, &text).unwrap();
        return;
    }
    let current = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        current == text,
        "docs/matrix9-commands.md is out of date: LAMYNUS_UPDATE_CATALOG=1 cargo test -p lamynus-app --test command_catalog"
    );
}
