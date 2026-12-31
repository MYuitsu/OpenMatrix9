// SPDX-License-Identifier: LGPL-2.1-or-later
//! Local add-on presets shared by the Styles panel and the command line.
//! Geometry, selection and hover previews never belong to a style.
use super::{AddonBuilder, Controller};
use crate::dock_layout::DockLayout;
use lamynus_addons::settings::SettingValue;
use lamynus_core::{Error, Result as OmResult};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(crate) struct Libraries {
    path: Option<PathBuf>,
    by_code: BTreeMap<String, Library>,
}

pub(crate) enum Action {
    Save(String),
    Open(String),
}

impl Libraries {
    pub(crate) fn set_path(&mut self, path: Option<&Path>) {
        if self.path.as_deref() != path {
            self.path = path.map(Path::to_owned);
            self.by_code.clear();
        }
    }

    fn file(&self, code: &str) -> Option<PathBuf> {
        self.path
            .as_ref()
            .map(|p| p.with_file_name(format!("{code}-styles.json")))
    }

    pub(crate) fn start(&mut self, code: &str) {
        if matches!(code, "BuilderSignet" | "BuilderEternity" | "BuilderKnot") {
            let file = self.file(code);
            self.by_code
                .entry(code.into())
                .or_default()
                .open(file.as_deref(), code);
        }
    }

    pub(crate) fn get(&mut self, code: &str) -> Option<&mut Library> {
        self.by_code.get_mut(code)
    }
}

type Values = BTreeMap<String, String>;
type Styles = BTreeMap<String, Values>;

#[derive(Default)]
pub(crate) struct Library {
    pub(crate) entries: Styles,
    pub(crate) name: String,
    pub(crate) error: Option<String>,
    pub(crate) saved_revision: Option<u64>,
}

fn load(path: &Path) -> Result<Styles, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|err| err.to_string()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Styles::new()),
        Err(err) => Err(err.to_string()),
    }
}

impl Library {
    fn open(&mut self, path: Option<&Path>, code: &str) {
        self.error = None;
        self.saved_revision = None;
        if let Some(path) = path {
            match load(path) {
                Ok(entries) => self.entries = entries,
                Err(err) => {
                    self.entries.clear();
                    self.error = Some(err);
                }
            }
        }
        let prefix = if code == "BuilderKnot" {
            "knot"
        } else {
            "style"
        };
        let mut n = 1;
        while self.entries.contains_key(&format!("{prefix}-{n}")) {
            n += 1;
        }
        self.name = format!("{prefix}-{n}");
    }

    fn save(&mut self, path: Option<&Path>, b: &AddonBuilder, name: &str) -> Result<(), String> {
        // Re-read before replacing so another window's saved styles are retained.
        let mut entries = match path {
            Some(path) => load(path)?,
            None => self.entries.clone(),
        };
        let values = b
            .values
            .iter()
            .map(|(k, v)| (k.clone(), v.display()))
            .collect();
        entries.insert(name.to_owned(), values);
        if let Some(path) = path {
            let text = serde_json::to_string_pretty(&entries).map_err(|err| err.to_string())?;
            DockLayout::write_json(path, &text).map_err(|err| err.to_string())?;
        }
        self.entries = entries;
        Ok(())
    }

    fn apply(&self, b: &mut AddonBuilder, name: &str) -> OmResult<()> {
        let values = self
            .entries
            .get(name)
            .ok_or(Error::Missing("builder style"))?;
        // Stage only the settings. The preview meshes can be large. A saved pair
        // of system and size is already in the target units, so never convert
        // the old size through an intermediate system.
        let mut next = b.values.clone();
        let mut found = false;
        for spec in &b.specs {
            let Some(raw) = values.get(&spec.key) else {
                continue;
            };
            let value = spec
                .parse_user(raw)
                .map_err(|e| Error::Io(format!("{}: {e}", spec.label)))?;
            found = true;
            if b.rail_diameter.is_some()
                && matches!(
                    spec.key.as_str(),
                    "et_ring_size" | "et_size_system" | "sg_ring_size" | "sg_size_system"
                )
            {
                continue;
            }
            next.insert(spec.key.clone(), value);
        }
        if !found {
            return Err(Error::Invalid("incompatible builder style"));
        }
        let pair = match b.code.as_str() {
            "BuilderSignet" => Some(("sg_size_system", "sg_ring_size")),
            "BuilderEternity" => Some(("et_size_system", "et_ring_size")),
            _ => None,
        };
        if let Some((system, size)) = pair
            && b.rail_diameter.is_none()
            && !values.contains_key(size)
            && let Some(value) = next.get(system)
            && b.values.get(system) != Some(value)
        {
            // Older partial styles use the ordinary size conversion.
            let (converted, _, _) = b.converted_size(system, size, value)?;
            next.insert(size.into(), SettingValue::Float(converted));
        }
        if b.values != next {
            b.values = next;
            b.revision += 1;
        }
        Ok(())
    }
}

impl Controller {
    pub(super) fn submit_addon_style(&mut self, text: &str) -> OmResult<bool> {
        let Some((key, name)) = text.split_once('=') else {
            return Ok(false);
        };
        let Some(b) = &self.addon_builder else {
            return Ok(false);
        };
        if !self.addon_styles.by_code.contains_key(&b.code) {
            return Ok(false);
        }
        let action = if key.trim().eq_ignore_ascii_case("StyleSave") {
            Action::Save(name.to_owned())
        } else if key.trim().eq_ignore_ascii_case("Style") {
            Action::Open(name.to_owned())
        } else {
            return Ok(false);
        };
        self.addon_style(action)?;
        Ok(true)
    }

    pub(crate) fn addon_style(&mut self, action: Action) -> OmResult<()> {
        let b = self
            .addon_builder
            .as_mut()
            .ok_or(Error::Missing("builder"))?;
        let path = self.addon_styles.file(&b.code);
        let library = self
            .addon_styles
            .get(&b.code)
            .ok_or(Error::Missing("builder library"))?;
        let save = matches!(action, Action::Save(_));
        let name = match &action {
            Action::Save(s) | Action::Open(s) => s.trim(),
        };
        let before = b.revision;
        let result = if name.is_empty() {
            Err(Error::Invalid("empty builder style name"))
        } else if save {
            library.save(path.as_deref(), b, name).map_err(Error::Io)
        } else {
            library.apply(b, name)
        };
        library.saved_revision = (save && result.is_ok()).then_some(before);
        library.error = result.as_ref().err().map(ToString::to_string);
        result?;
        library.name = name.to_owned();
        if b.revision != before {
            self.refresh_builder_preview();
        }
        Ok(())
    }
}
