// SPDX-License-Identifier: LGPL-2.1-or-later
//! Local user styles. No document ids, geometry or temporary hover values.
use super::{AddonBuilder, SettingValue, egui};
use crate::dock_layout::DockLayout;
use std::{collections::BTreeMap, path::Path};

type Values = BTreeMap<String, String>;
type Styles = BTreeMap<String, Values>;

#[derive(Default)]
pub(super) struct Library {
    entries: Styles,
    name: String,
    error: Option<String>,
}

fn load(path: &Path) -> Result<Styles, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|err| err.to_string()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Styles::new()),
        Err(err) => Err(err.to_string()),
    }
}

impl Library {
    pub(super) fn open(&mut self, path: Option<&Path>, code: &str) {
        self.error = None;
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

    fn save(&mut self, path: Option<&Path>, b: &AddonBuilder) -> Result<(), String> {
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
        entries.insert(self.name.trim().to_owned(), values);
        if let Some(path) = path {
            let text = serde_json::to_string_pretty(&entries).map_err(|err| err.to_string())?;
            DockLayout::write_json(path, &text).map_err(|err| err.to_string())?;
        }
        self.entries = entries;
        Ok(())
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        path: Option<&Path>,
        b: &AddonBuilder,
        changes: &mut Vec<(String, SettingValue)>,
        vi: bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(72.));
            if ui
                .add_enabled(
                    !self.name.trim().is_empty(),
                    egui::Button::new(if vi { "Lưu mẫu" } else { "Save" }),
                )
                .clicked()
            {
                self.error = self.save(path, b).err();
            }
            egui::ComboBox::from_id_salt(("builder-style", &b.code))
                .selected_text(if vi { "Mở mẫu" } else { "Open" })
                .width(70.)
                .show_ui(ui, |ui| {
                    for (name, values) in &self.entries {
                        if ui.selectable_label(false, name).clicked() {
                            // Validate the complete style before changing any field. Apply
                            // in declaration order (size system before its numeric size).
                            let result: Result<Vec<_>, _> = b
                                .specs
                                .iter()
                                .filter_map(|spec| {
                                    let raw = values.get(&spec.key)?;
                                    Some(spec.parse_user(raw).map(|v| (spec.key.clone(), v)))
                                })
                                .collect();
                            match result {
                                Ok(values) => {
                                    self.name.clone_from(name);
                                    self.error = None;
                                    changes.extend(values);
                                }
                                Err(err) => self.error = Some(err),
                            }
                        }
                    }
                });
        });
        if let Some(err) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, err);
        }
    }
}
