// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix 9 Addendum pp. 92–93. One camera catalog per document.
use super::{CommandContext, Controller};
use lamynus_core::{Error, Result, resource::ResourceKind};
use lamynus_scene::camera::Camera;
use std::collections::BTreeMap;

const KEY: &str = "lamynus.named-views.v1";
const MAX_VIEWS: usize = 256;

pub(crate) struct Manager {
    pub context: CommandContext,
    pub cameras: BTreeMap<String, Camera>,
    pub selected: Option<String>,
    pub draft: String,
    pub loading: bool,
}
pub(super) fn is_manager(input: &str) -> bool {
    ["ViewManager", "gvViewManager", "LAMYNUS-MATRIXTOOLS-008"]
        .iter()
        .any(|n| n.eq_ignore_ascii_case(input))
}
pub(super) fn is_action(input: &str) -> bool {
    let name = input.split_once('=').map_or(input, |v| v.0);
    ["AddCurrentView", "LoadView", "DeleteView", "RenameView"]
        .iter()
        .any(|n| n.eq_ignore_ascii_case(name))
}
fn check_name(name: &str) -> Result<()> {
    if name.trim().is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
        return Err(Error::Invalid("view name"));
    }
    Ok(())
}

impl Controller {
    pub(super) fn open_named_views(&mut self) -> Result<()> {
        if self.is_running()
            || self.addon_session().is_some()
            || self.addon_builder().is_some()
            || self.file_operation().is_some()
        {
            return Err(Error::Busy);
        }
        if self
            .view_manager
            .as_ref()
            .is_some_and(|m| self.validate_context(&m.context).is_ok())
        {
            return Ok(());
        }
        let mut entries = self.document().resources.values().filter(|r| r.name == KEY);
        let cameras = if let Some(r) = entries.next() {
            if entries.next().is_some() || !matches!(r.kind, ResourceKind::OpaqueBinary) {
                return Err(Error::Invalid("named view resource"));
            }
            let bytes = r.payload()?;
            if bytes.len() > 512 * 1024 {
                return Err(Error::Budget("named views"));
            }
            let map = serde_json::from_slice::<BTreeMap<String, Camera>>(bytes)
                .map_err(|_| Error::Invalid("named views"))?;
            if map.len() > MAX_VIEWS {
                return Err(Error::Budget("named views"));
            }
            for (name, camera) in &map {
                check_name(name)?;
                camera.validate()?;
            }
            map
        } else {
            BTreeMap::new()
        };
        self.view_manager = Some(Manager {
            context: self.context(),
            selected: None,
            draft: String::new(),
            loading: false,
            cameras,
        });
        Ok(())
    }

    pub(crate) fn named_view_action(&mut self, text: &str) -> Result<()> {
        if self.is_running() || self.addon_session().is_some() || self.file_operation().is_some() {
            return Err(Error::Busy);
        }
        let m = self
            .view_manager
            .as_ref()
            .ok_or(Error::Missing("View Manager"))?;
        self.validate_context(&m.context)?;
        let (action, argument) = text.split_once('=').unwrap_or((text, ""));
        let action = action.to_ascii_lowercase();
        let argument = argument.trim();
        let active = self.workspace.active;
        if action == "loadview" && argument.is_empty() {
            self.view_manager.as_mut().unwrap().loading = true;
            return Ok(());
        }
        let chosen = if argument.is_empty() {
            m.selected.as_deref().unwrap_or("")
        } else {
            argument
        };
        if matches!(action.as_str(), "loadview" | "ok") {
            let mut camera = m
                .cameras
                .get(chosen)
                .ok_or(Error::Missing("select a view"))?
                .clone();
            camera.validate()?;
            let view = self
                .workspace
                .views
                .get_mut(&active)
                .ok_or(Error::Missing("active view"))?;
            camera.revision = view
                .camera
                .revision
                .checked_add(1)
                .ok_or(Error::Budget("camera revision"))?;
            view.camera = camera;
            self.view_manager = None;
            return Ok(());
        }
        let mut next = m.cameras.clone();
        let selected = match action.as_str() {
            "addcurrentview" | "renameview" => {
                let mut name = if argument.is_empty() {
                    m.draft.trim().to_owned()
                } else {
                    argument.to_owned()
                };
                if name.is_empty() && action == "addcurrentview" {
                    name = (1..=MAX_VIEWS + 1)
                        .map(|n| format!("View {n}"))
                        .find(|n| !next.contains_key(n))
                        .unwrap();
                }
                check_name(&name)?;
                if next.contains_key(&name) {
                    return Err(Error::Invalid("duplicate view name"));
                }
                let camera = if action == "renameview" {
                    next.remove(
                        m.selected
                            .as_deref()
                            .ok_or(Error::Missing("select a view"))?,
                    )
                    .ok_or(Error::Missing("view"))?
                } else {
                    self.workspace
                        .views
                        .get(&active)
                        .ok_or(Error::Missing("active view"))?
                        .camera
                        .clone()
                };
                camera.validate()?;
                next.insert(name.clone(), camera);
                Some(name)
            }
            "deleteview" => {
                next.remove(chosen).ok_or(Error::Missing("select a view"))?;
                None
            }
            _ => return Err(Error::Invalid("view manager action")),
        };
        if next.len() > MAX_VIEWS {
            return Err(Error::Budget("named views"));
        }
        let bytes = serde_json::to_vec(&next).map_err(|_| Error::Invalid("named views"))?;
        self.store_ui_manifest(KEY, "View Manager", &bytes, true)?;
        self.view_manager = Some(Manager {
            context: self.context(),
            selected,
            draft: String::new(),
            loading: false,
            cameras: next,
        });
        Ok(())
    }
}
