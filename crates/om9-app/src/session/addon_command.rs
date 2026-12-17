// SPDX-License-Identifier: LGPL-2.1-or-later
//! Running commands provided by add-ons (Preferences › Add-ons).
//!
//! The add-on receives copies only: the selected curves sampled to polylines in world
//! millimetres, the active CPlane normal and its validated settings. It returns meshes
//! through the host, which are checked again and inserted in **one transaction**, so one
//! Undo removes everything the command created. Gems are tagged with the `om9.gem`
//! extension so Tools › Super Select: Gems finds them.
use super::Controller;
use crate::addons::{FeatureName, SharedHost};
use om9_addons::runtime::{CommandInput, CommandOutput, CurveInput};
use om9_addons::settings::SettingValue;
use om9_core::{
    Error, Result,
    geometry::{Geometry, Mesh},
    model::{Entity, Extension, GEM_EXTENSION_SLOT},
    transaction::{Mutation, TransactionRequest},
};
use std::collections::BTreeMap;

/// Samples per selected curve. 1025 = 2^10 + 1 keeps polycurve seams exact for
/// power-of-two segment counts; the tangent error at this density is far below 0.01°.
pub const CURVE_SAMPLES: usize = 1025;

fn is_join_history(name: &str) -> bool {
    ["gvJoinHistory", "JoinHistory", "OM9-TOOLS-017"]
        .iter()
        .any(|candidate| name.trim().eq_ignore_ascii_case(candidate))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A new add-on command on an OM9 menu page: shown while its add-on is enabled, with the
/// icon the add-on ships (an SVG inside its package).
#[derive(Debug, Clone)]
pub struct AddonMenuCommand {
    pub code: String,
    pub label: String,
    /// The OM9 menu page (`Builder`, `SubD` …).
    pub menu: &'static str,
    pub svg: std::sync::Arc<[u8]>,
}

/// The OM9 menu page of an add-on command's manifest `group`.
fn menu_page(group: &str) -> Option<&'static str> {
    const PAGES: [&str; 12] = [
        "Curve", "Surface", "Solid", "Transform", "SubD", "Art", "Builder", "Tools", "Gems",
        "Setting", "Cutters", "Render",
    ];
    let g = group.trim();
    match g.to_ascii_lowercase().as_str() {
        "clayoo" | "tsclay" => Some("SubD"),
        "settings" => Some("Setting"),
        "gem" => Some("Gems"),
        "cutter" => Some("Cutters"),
        _ => PAGES.iter().copied().find(|p| p.eq_ignore_ascii_case(g)),
    }
}

impl Controller {
    /// New add-on commands (`new = true` with an `icon`) for an OM9 menu page, in manifest
    /// order of their add-on. A command OM9 already draws an icon for is left out.
    pub fn addon_menu_commands(&self, menu: &str) -> impl Iterator<Item = &AddonMenuCommand> {
        self.addon_menu.iter().filter(move |c| c.menu == menu)
    }
    fn refresh_addon_menu(&mut self) {
        let commands = match self.addons.as_ref().map(|h| h.lock()) {
            Some(Ok(host)) => host.menu_commands(),
            _ => Vec::new(),
        };
        let mut menu = Vec::new();
        for c in commands {
            let Some(page) = menu_page(&c.group) else { continue };
            if crate::icons::icon_for_command(&c.code).is_some() {
                continue;
            }
            // Icons are small SVGs; a missing or oversized file leaves the command typed only.
            match std::fs::metadata(&c.icon) {
                Ok(m) if m.len() <= 256 * 1024 => {}
                _ => continue,
            }
            let Ok(bytes) = std::fs::read(&c.icon) else { continue };
            menu.push(AddonMenuCommand { code: c.code, label: c.label, menu: page, svg: bytes.into() });
        }
        self.addon_menu = menu;
    }
    /// Attach the add-on host and the feature rows used to resolve typed command names.
    pub fn attach_addons(&mut self, host: SharedHost, features: &[FeatureName<'_>]) {
        self.addons = Some(host);
        self.refresh_addon_names(features);
    }
    /// Carry the add-on host and its name table onto a replacement controller
    /// (File › New / Open / Revert). Messages not yet shown move with them.
    pub(super) fn adopt_addons(&mut self, previous: &mut Self) {
        if self.addons.is_none() {
            self.addons = previous.addons.take();
            self.addon_names = std::mem::take(&mut previous.addon_names);
            self.addon_typed = std::mem::take(&mut previous.addon_typed);
            self.addon_typeable = std::mem::take(&mut previous.addon_typeable);
            self.addon_menu = std::mem::take(&mut previous.addon_menu);
            self.tr = std::mem::take(&mut previous.tr);
        }
        self.addon_messages
            .append(&mut std::mem::take(&mut previous.addon_messages));
    }
    pub fn addon_host(&self) -> Option<&SharedHost> {
        self.addons.as_ref()
    }
    /// The interface language of add-on commands: menus, command names, sub-options and
    /// prompts. English keeps every text as written.
    pub fn tr(&self) -> &om9_addons::i18n::Tr {
        &self.tr
    }
    /// Rebuild the command-name table after an add-on was installed, enabled or disabled.
    pub fn refresh_addon_names(&mut self, features: &[FeatureName<'_>]) {
        let (tr, errors) = match self.addons.as_ref().map(|h| h.lock()) {
            Some(Ok(host)) => host.translator(),
            _ => (om9_addons::i18n::Tr::english(), Vec::new()),
        };
        self.tr = tr;
        self.addon_messages
            .extend(errors.into_iter().map(|e| format!("Add-ons: {e}")));
        self.addon_names = match &self.addons {
            Some(host) => match host.lock() {
                Ok(host) => crate::addons::provided_names(&host, features),
                Err(_) => Default::default(),
            },
            None => Default::default(),
        };
        // code → the Matrix name typed in CMD, echoed when the command starts from a menu.
        self.addon_typed = self
            .addon_names
            .values()
            .filter_map(|code| {
                let feature = crate::icons::feature_for(code)?;
                features
                    .iter()
                    .find(|f| f.id == feature)
                    .and_then(|f| f.command)
                    .map(|cmd| (code.clone(), cmd.trim().to_owned()))
            })
            .collect();
        // Names to suggest while typing: each command's code and aliases. OM9's menu codes
        // (MainMenu.ini keys such as `CurvePolylinePolyline`) name icons, not typed commands, and
        // a renamed command keeps its old code only so the icon still reaches it.
        self.addon_typeable = match self.addons.as_ref().map(|h| h.lock()) {
            Some(Ok(host)) => {
                let menu_codes = crate::addons::catalog().map(|c| c.codes).unwrap_or_default();
                let codes: std::collections::BTreeSet<&String> = self.addon_names.values().collect();
                let mut names = std::collections::BTreeSet::new();
                for code in codes {
                    let aliases = host.command_info(code).map(|i| i.command.aliases).unwrap_or_default();
                    for name in std::iter::once(code.clone()).chain(aliases) {
                        if !menu_codes.contains(&name) {
                            names.insert(name);
                        }
                    }
                }
                names.into_iter().collect()
            }
            _ => Vec::new(),
        };
        self.refresh_addon_menu();
        // A builder whose command is no longer provided (add-on disabled) closes.
        if let Some(b) = &self.addon_builder
            && !self.addon_names.contains_key(&b.code.to_ascii_lowercase())
        {
            self.addon_builder = None;
        }
    }
    /// The names enabled add-on commands are typed by, for the command-line suggestions.
    pub fn addon_typeable_names(&self) -> &[String] {
        &self.addon_typeable
    }
    /// The Matrix command name an add-on command is typed as (`gvGemOnCrv`).
    pub fn addon_typed_name(&self, code: &str) -> Option<&str> {
        self.addon_typed.get(code).map(String::as_str)
    }
    /// The catalog code an add-on provides for a typed name, feature id or code.
    pub fn addon_code(&self, name: &str) -> Option<String> {
        let key = name
            .trim()
            .trim_start_matches(['!', '_'])
            .trim()
            .to_ascii_lowercase();
        let code = (!key.is_empty())
            .then(|| self.addon_names.get(&key).cloned())
            .flatten()?;
        if code == "TopIconRingRail" {
            return self.addon_names.get("builderringrail").cloned().or(Some(code));
        }
        Some(code)
    }
    /// The add-on command an OM9 icon names: by the icon's catalog code (OM9 layout ID),
    /// else by its name as a manifest alias (`Circle`).
    pub fn icon_addon(&self, icon: &str) -> Option<String> {
        crate::icons::command_key_for(icon)
            .and_then(|key| self.addon_code(key))
            .or_else(|| self.addon_code(icon))
    }
    /// What an OM9 icon runs and whether it is enabled. An enabled add-on that provides the
    /// icon's catalog code runs; otherwise OM9's own command (its feature available and its
    /// menu catalog row implemented). `fallback` is a feature the caller found for the icon
    /// by other means.
    /// An add-on command's own label (its menu name, translated), e.g. "TSClay Signet Ring".
    pub fn addon_command_label(&self, code: &str) -> Option<String> {
        let label = self.addons.as_ref()?.lock().ok()?.command_info(code)?.command.label;
        (!label.trim().is_empty()).then(|| self.tr().command(code, &label).to_string())
    }

    pub fn icon_target(&self, icon: &str, fallback: Option<&str>) -> Option<IconTarget> {
        if let Some(code) = self.icon_addon(icon) {
            return Some(IconTarget {
                command: code,
                enabled: true,
                addon: true,
            });
        }
        let curve = crate::curve_menu::by_icon(icon);
        let surface = crate::surface_menu::by_icon(icon);
        let builtin = curve
            .map(|binding| binding.feature)
            .or_else(|| surface.map(|binding| binding.feature))
            .or_else(|| crate::icons::feature_for(icon))
            .or(fallback)
            .or_else(|| {
                let candidate = crate::icons::command_key_for(icon).unwrap_or(icon);
                (crate::offline::command(candidate).is_some()
                    || super::gem_cutters::CutterTool::handles(candidate)
                    || super::channel_cutters::RowTool::handles(candidate)
                    || super::ring_cutters::RingCutterTool::handles(candidate)
                    || candidate == super::head_commands::BEZEL_CUTTER)
                    .then_some(candidate)
            })?;
        let catalog_enabled = curve.is_none_or(crate::curve_menu::CurveMenuBinding::enabled)
            && surface.is_none_or(crate::surface_menu::SurfaceMenuBinding::enabled);
        Some(IconTarget::builtin(
            builtin,
            Self::availability(builtin).is_ok()
                && catalog_enabled
                && icon != "BuilderProfile",
        ))
    }
    /// Menu/icon/F6 gate: a built-in operation or a command an enabled add-on provides.
    pub fn is_available(&self, feature: &str) -> bool {
        if feature == "OM9-UTIL-001" && self.curve_direction_unavailable().is_some() {
            return false;
        }
        let addon = self.addon_code(feature);
        Self::availability(feature).is_ok() || is_join_history(feature) || addon.is_some()
    }
    pub fn take_addon_messages(&mut self) -> Vec<String> {
        std::mem::take(&mut self.addon_messages)
    }

    /// Extra add-on commands (`new = true, group = ...`) appended to the end of a menu.
    pub fn extra_menu_commands(&self, group: &str) -> Vec<String> {
        let Some(host) = self.addons.as_ref() else {
            return Vec::new();
        };
        host.lock()
            .map(|h| {
                h.extra_menu_commands(group)
                    .into_iter()
                    .map(|(code, _)| code)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Use the same interactive geometry owner for the packaged menu and the standalone CMD.
    /// The add-on still handles its multi-guide, multi-head and untagged mesh inputs.
    pub(super) fn start_settings_with_handles(&mut self, code:&str) -> Result<bool> {
        use super::{head_commands as head,settings_commands as setting};
        let ids=self.selected_ordered();
        let ready=match code {
            head::HEAD_BUILDER | head::BEZEL_BUILDER => ids.len()==1 && om9_core::gem::gem_record_in(self.document(),ids[0]).is_some(),
            // SDK stones keep their own per-gem style and Match Attributes
            // contract. Only native records are handled by the native builder.
            setting::PRONG_BUILDER => !ids.iter().any(|id| self.document().entities.get(id)
                .is_some_and(|e| e.extension(om9_core::model::GEM_EXTENSION_SLOT).is_some()
                    && om9_core::gem::gem_record_in(self.document(), *id).is_none())),
            head::BEZEL_CUTTER | setting::PRONG_ON_SURFACE=>true,
            setting::PRONG_EDITOR=>ids.iter().all(|id| self.document().entities.get(id).is_some_and(|e|e.extension(setting::PRONG_SLOT).is_some())),
            setting::CHANNEL_BORDER | setting::METAL_PIECE=>ids.iter().filter(|id|om9_core::gem::gem_record_in(self.document(),**id).is_some()).count()>=2,
            setting::PULL_TO_RAIL=>!ids.is_empty() && self.document().entities.values().any(|e|{
                let label=e.label.to_ascii_lowercase();
                (label.contains("ring rail") || label.contains("finger rail") || e.extensions.keys().any(|k|k.contains("ring_rail")))
                    && matches!(e.geometry,om9_core::geometry::Geometry::Curve(om9_core::geometry::Curve::Circle{..}))
            }),
            setting::BEAD_ON_CURVE=>ids.len()==1 && self.document().entities.get(&ids[0]).is_some_and(|e|matches!(e.geometry,Geometry::Curve(_))),
            _=>false,
        };
        if !ready {return Ok(false);}
        if head::handles_command(code) {self.dispatch_head_tool(code)?;} else {self.dispatch_settings_tool(code)?;}
        self.cancel_addon_builder();
        self.cancel_addon_session();
        Ok(true)
    }

    /// Run an add-on command: a builder command opens its builder, any other runs at once
    /// with the add-on's remembered values.
    pub fn run_addon_command(&mut self, code: &str) -> Result<()> {
        let ring_rail = (code == "TopIconRingRail").then(|| self.addon_code(code)).flatten();
        let code = ring_rail.as_deref().unwrap_or(code);
        if code=="gvSmartMSR" && self.addon_session().is_some_and(|s|s.code==code) {
            self.cancel_addon_session();
            self.cancel_addon_builder();
            return Ok(());
        }
        if is_join_history(code) {
            self.cancel_addon_builder();
            self.cancel_addon_session();
            return self.create_join_history();
        }
        if self.is_running() {
            return Err(Error::Busy);
        }
        // On an OM9 that keeps TSClay cages as its own T-Spline cages, Edit Item / Edit Points
        // are OM9's T-Spline manipulator (gumball) on the picked points, edges or faces.
        if matches!(code, "TSClayEditItem" | "TSClayEditPoints")
            && self.selected().iter().any(|id| self.document().entities.get(id).is_some_and(om9_core::model::is_tspline_box_cage))
        {
            use om9_scene::scene::PickKind;
            let kind = match (code, self.tspline_component_kind()) {
                (_, Some(k)) => k,
                ("TSClayEditPoints", _) => PickKind::Vertex,
                _ => PickKind::Object,
            };
            self.cancel_addon_builder();
            self.cancel_addon_session();
            return self.start_cage_manipulator(om9_scene::gumball_view::Mode::Move, kind);
        }
        if super::metal::handles_command(code) {
            self.cancel_addon_builder();
            self.cancel_addon_session();
            return self.dispatch_metal_tool(code);
        }
        self.metal_panel_open = false;
        let host = self
            .addons
            .clone()
            .ok_or(Error::Unsupported("add-on host"))?;
        let info = host
            .lock()
            .map_err(|_| Error::Io("add-on host poisoned".into()))?
            .command_info(code);
        // The Matrix library only creates cutter objects. A preselected metal
        // mesh together with native gems needs the host's interactive Boolean
        // session (also used by gvGemCutterLibrary). Keep SDK gems on their
        // own handler: their world-space mesh is not a native cutter target.
        if code == super::gem_cutters::GEM_CUTTER_LIBRARY
            && info.as_ref().is_some_and(|i| matches!(i.owner.as_str(), "om9_matrix" | "om9_cutters"))
            && self.native_library_selection()
        {
            self.cancel_addon_builder();
            self.cancel_addon_session();
            return self.dispatch_gem_cutter(code);
        }
        if info.as_ref().is_some_and(|i|matches!(i.owner.as_str(),"om9_matrix"|"om9_settings"|"om9_setting_tools"))
            && self.start_settings_with_handles(code)? {
            return Ok(());
        }
        if let Some(i) = info.as_ref().filter(|i| i.command.interactive) {
            let label = i.command.label.clone();
            let panel = i.command.builder;
            self.start_addon_session(code, &label)?;
            // A command with its own menu panel (Gem Cutter …) also opens the builder; its
            // values travel with every step and Enter goes to the session.
            // A session the preselection already finished (Select Coplanar on picked faces)
            // has nothing left for a panel to drive.
            if panel && self.addon_session.as_ref().is_some_and(|s| s.code == code) {
                self.start_addon_builder(code)?;
                if let Some(b) = self.addon_builder.as_mut() {
                    b.interactive = true;
                }
                if matches!(code, "TSClayBezel" | "ClayooCreationClayooBezel" | "BuilderMillArea" | "BuilderPatternBuilder") {
                    self.session_step(om9_addon_abi::session::Input::Selection)?;
                }
            }
            return Ok(());
        }
        if info.as_ref().is_some_and(|i| i.command.builder) {
            return self.start_addon_builder(code);
        }
        // Any other command closes an open builder first: one command at a time.
        self.cancel_addon_builder();
        let label = info
            .map(|i| i.command.label)
            .unwrap_or_else(|| code.to_owned());
        self.run_addon_with(code, &BTreeMap::new(), &label)
            .map(|_| ())
    }

    /// The selected curves sampled in world millimetres, the active CPlane normal, and the
    /// add-on's answer for `values` (overriding its stored settings for this call only).
    pub(super) fn addon_invocation(
        &self,
        code: &str,
        values: &BTreeMap<String, SettingValue>,
    ) -> Result<CommandOutput> {
        let host = self
            .addons
            .clone()
            .ok_or(Error::Unsupported("add-on host"))?;
        let to_mm = self.document().page_unit.factor();
        let limits = *self.coordinator.limits();
        let mut curves = Vec::new();
        for id in &self.selection {
            let Some(entity) = self.document().entities.get(id) else {
                continue;
            };
            let Geometry::Curve(curve) = &entity.geometry else {
                continue;
            };
            let samples = om9_core::surface_kernel::sample_curve(curve, CURVE_SAMPLES, &limits)?;
            let mut points = Vec::with_capacity(samples.len());
            for p in samples {
                let q = entity.placement.point(p)?;
                points.push([q[0] * to_mm, q[1] * to_mm, q[2] * to_mm]);
            }
            let closed = points.len() > 2 && {
                let (a, b) = (points[0], points[points.len() - 1]);
                let span = (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]);
                span <= 1e-6
            };
            if closed {
                points.pop();
            }
            curves.push(CurveInput { points, closed });
        }
        let plane = self.workspace.views[&self.workspace.active].cplane;
        let input = CommandInput {
            command: code.to_owned(),
            curves,
            plane_normal: cross(plane.x, plane.y),
            settings: Default::default(),
        };
        host.lock()
            .map_err(|_| Error::Io("add-on host poisoned".into()))?
            .invoke_with(code, input, values)
            .map_err(Error::Io)
    }

    /// Invoke and insert the result in one transaction. Returns the number of objects created.
    pub(super) fn run_addon_with(
        &mut self,
        code: &str,
        values: &BTreeMap<String, SettingValue>,
        label: &str,
    ) -> Result<usize> {
        self.events.emit(
            crate::command_events::EventKind::Started,
            code,
            "add-on command",
            None,
        );
        let output = match self.addon_invocation(code, values) {
            Ok(output) => output,
            Err(error) => {
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    code,
                    "add-on refused",
                    Some(crate::command_events::EventOutcome::Refused),
                );
                return Err(error);
            }
        };
        let to_mm = self.document().page_unit.factor();
        self.addon_messages.extend(output.messages.iter().cloned());
        if output.meshes.is_empty() {
            self.events.emit(
                crate::command_events::EventKind::Finished,
                code,
                "reported",
                None,
            );
            return Ok(0);
        }
        let layer = self.document().current_layer;
        let mut mutations = Vec::with_capacity(output.meshes.len());
        for m in output.meshes {
            let mesh = Mesh {
                vertices: m
                    .vertices
                    .iter()
                    .map(|v| [v[0] / to_mm, v[1] / to_mm, v[2] / to_mm])
                    .collect(),
                faces: m.triangles.iter().map(|t| t.to_vec()).collect(),
                normals: Vec::new(),
                colors: Vec::new(),
                corner_uvs: Vec::new(),
            };
            let mut entity = Entity::new(&m.name, Geometry::Mesh(mesh), layer);
            if entity.attributes.layer.is_some() {
                entity.attributes.color = None;
            }
            if let Ok(extension) = Extension::new(1, m.meta_json.clone()) {
                entity
                    .extensions
                    .insert(GEM_EXTENSION_SLOT.to_owned(), extension);
            }
            mutations.push(Mutation::Insert {
                document: self.document,
                entity,
            });
        }
        let scene = self.scene.as_ref().ok_or(Error::Missing("command scene"))?;
        if scene.epoch != self.coordinator.epoch() { return Err(Error::Stale("command scene")); }
        let created = mutations.len();
        self.route_gem_inserts(&mut mutations, &Default::default())?;
        let held = self.scene_cache_usage()?;
        let undo_label = crate::icons::icon_name(code).unwrap_or(label).to_owned();
        let prepared = self
            .coordinator
            .prepare_with_held_usage(TransactionRequest::new(&undo_label, mutations), held)?;
        let receipt = self.commit_with_candidate_scene(prepared, held)?;
        if receipt.published {
            self.sync_published(om9_core::changes::ChangeCause::Edit);
            self.addon_messages.push(format!(
                "{label}: đã đặt {created} viên (một lần Undo gỡ tất cả)"
            ));
        }
        self.events.emit(
            crate::command_events::EventKind::Finished,
            code,
            &format!("created {created} objects"),
            Some(if receipt.published {
                crate::command_events::EventOutcome::Committed
            } else {
                crate::command_events::EventOutcome::Refused
            }),
        );
        Ok(created)
    }
}

/// The command an icon runs (see [`Controller::icon_target`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconTarget {
    pub command: String,
    pub enabled: bool,
    /// Provided by an installed add-on rather than built into OM9.
    pub addon: bool,
}
impl IconTarget {
    fn builtin(feature: &str, enabled: bool) -> Self {
        Self {
            command: feature.to_owned(),
            enabled,
            addon: false,
        }
    }
}
