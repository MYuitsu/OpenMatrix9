// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::sculpt_catalog::{self, PRESETS, Preset};
use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize)]
struct Preferences {
    library: bool,
    pins: Vec<String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            library: false,
            pins: chrome::toolbar_palette("Sculpt")[1..]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }
}

/// Owned by MatrixApp so switching workspaces never drops the user's pins.
#[derive(Default)]
pub(in crate::ui) struct BrushShelf {
    prefs: Preferences,
    path: Option<PathBuf>,
    search: String,
    category: usize,
}

impl BrushShelf {
    pub(in crate::ui) fn load(&mut self, path: PathBuf) -> Result<()> {
        self.path = Some(path.clone());
        let file = match std::fs::File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(Error::Io(e.to_string())),
        };
        use std::io::Read;
        let mut prefs: Preferences = serde_json::from_reader(file.take(16384))
            .map_err(|_| Error::Invalid("sculpt preferences"))?;
        let mut seen = std::collections::BTreeSet::new();
        prefs
            .pins
            .retain(|s| sculpt_catalog::enabled().any(|(id, _)| s == id) && seen.insert(s.clone()));
        self.prefs = prefs;
        Ok(())
    }

    fn save(&self) -> Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let bytes =
            serde_json::to_vec(&self.prefs).map_err(|_| Error::Invalid("sculpt preferences"))?;
        let temp = path.with_file_name(format!(".sculpt-{}.tmp", uuid::Uuid::new_v4()));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Io(e.to_string()))?;
        }
        std::fs::write(&temp, bytes)
            .and_then(|_| std::fs::rename(&temp, path))
            .map_err(|e| {
                let _ = std::fs::remove_file(&temp);
                Error::Io(e.to_string())
            })
    }

    fn search_id() -> egui::Id {
        egui::Id::new("lamynus-sculpt-search")
    }

    pub(super) fn reset_search(&mut self) {
        self.search.clear();
    }

    pub(super) fn escape(&mut self, ctx: &egui::Context) -> bool {
        if !ctx.memory(|m| m.has_focus(Self::search_id())) && self.search.is_empty() {
            return false;
        }
        self.reset_search();
        ctx.memory_mut(|m| m.surrender_focus(Self::search_id()));
        true
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        studio: &mut Studio,
        icons: &mut crate::icons::Icons,
        frame: egui::Frame,
        busy: bool,
    ) {
        let wide = self.prefs.library || !self.search.is_empty();
        let width = if wide {
            (ui.available_width() * 0.24).clamp(170., 228.)
        } else {
            136.
        };
        egui::Panel::left("sculpt-brushes")
            .exact_size(width)
            .frame(frame)
            .show(ui, |ui| {
                theme::readable_tool_style(ui);
                ui.label(egui::RichText::new("Brushes").strong().color(theme::TITLE));
                if busy || studio.active.is_some() {
                    ui.disable();
                }
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.;
                    ui.spacing_mut().button_padding.x = 4.;
                    for (label, library) in [("Pinned", false), ("Library", true)] {
                        if ui
                            .selectable_label(library == self.prefs.library, label)
                            .clicked()
                        {
                            self.prefs.library = library;
                            self.category = 0;
                            self.reset_search();
                            changed = true;
                        }
                    }
                });
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .id(Self::search_id())
                        .desired_width(ui.available_width())
                        .char_limit(64)
                        .hint_text("Find a brush"),
                );
                let key = sculpt_catalog::normalize(&self.search);
                let full = self.prefs.library || !key.is_empty();
                if full && wide && key.is_empty() {
                    egui::ComboBox::from_id_salt("sculpt-domain")
                        .width(ui.available_width())
                        .selected_text(
                            ["All brushes", "Mesh", "Curves", "Grease Pencil"][self.category],
                        )
                        .show_ui(ui, |ui| {
                            for (index, label) in [
                                "All brushes (85)",
                                "Mesh (64)",
                                "Curves (12)",
                                "Grease Pencil (9)",
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                ui.selectable_value(&mut self.category, index, label);
                            }
                        });
                }
                let pinned = self.prefs.pins.iter().position(|p| p == studio.brush);
                if shelf_button(
                    ui,
                    if pinned.is_some() {
                        "Unpin brush"
                    } else {
                        "Pin brush"
                    },
                )
                .on_hover_text(studio.brush)
                .clicked()
                {
                    if let Some(i) = pinned {
                        self.prefs.pins.remove(i);
                    } else {
                        self.prefs.pins.push(studio.brush.into());
                    }
                    changed = true;
                }
                if changed && let Err(err) = self.save() {
                    studio.hint = format!("Could not save brushes. {err}");
                }
                ui.separator();
                let mut next = None;
                let mut list = egui::ScrollArea::vertical()
                    .id_salt(("sculpt-brush-list", full, self.category))
                    .auto_shrink([false, false]);
                if response.changed() {
                    list = list.vertical_scroll_offset(0.);
                }
                list.show(ui, |ui| {
                    let mut group = "";
                    let mut count = 0;
                    if full {
                        for p in PRESETS.iter().filter(|p| {
                            if !key.is_empty() {
                                return p.matches(&key);
                            }
                            match self.category {
                                1 => !matches!(p.group, "Curves" | "Grease Pencil"),
                                2 => p.group == "Curves",
                                3 => p.group == "Grease Pencil",
                                _ => true,
                            }
                        }) {
                            if p.group != group {
                                group = p.group;
                                ui.label(
                                    egui::RichText::new(group)
                                        .small()
                                        .strong()
                                        .color(theme::MUTED),
                                );
                            }
                            count += 1;
                            if row(ui, icons, p, studio.brush, true) {
                                next = p.action;
                            }
                        }
                    } else {
                        for pin in &self.prefs.pins {
                            if let Some(p) = PRESETS
                                .iter()
                                .find(|p| p.action.is_some_and(|a| a.0 == pin))
                            {
                                count += 1;
                                if row(ui, icons, p, studio.brush, false) {
                                    next = p.action;
                                }
                            }
                        }
                    }
                    if count == 0 {
                        ui.label(if full {
                            "No matching brushes."
                        } else {
                            "Pick a brush in Library, then pin it here."
                        });
                    }
                });
                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && !key.is_empty()
                {
                    next = PRESETS
                        .iter()
                        .filter(|p| p.matches(&key))
                        .find_map(|p| p.action);
                }
                if let Some((name, _)) = next {
                    studio.select_preset(name);
                    self.reset_search();
                    ui.ctx()
                        .memory_mut(|m| m.surrender_focus(Self::search_id()));
                }
            });
    }
}

fn row(
    ui: &mut egui::Ui,
    icons: &mut crate::icons::Icons,
    preset: &Preset,
    current: &str,
    full: bool,
) -> bool {
    let Some((name, _)) = preset.action else {
        let why = match preset.group {
            "Curves" => "Requires Curves Sculpt support.",
            "Grease Pencil" => "Requires Grease Pencil Sculpt support.",
            _ => "This brush is not available in this build.",
        };
        ui.add_enabled(false, egui::Button::new(preset.name).frame(false).wrap())
            .on_disabled_hover_text(why);
        return false;
    };
    let selected = name == current;
    let short = name.trim_start_matches("Sculpt ");
    let label = if full { preset.name } else { short };
    let text = ui.painter().layout(
        label.to_owned(),
        egui::FontId::proportional(13.),
        theme::INK,
        (ui.available_width() - 32.).max(40.),
    );
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), (text.size().y + 6.).max(30.)),
        Sense::click(),
    );
    if selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            3,
            if selected {
                theme::SELECTED
            } else {
                theme::HOVER
            },
        );
    }
    let icon = Rect::from_center_size(rect.left_center() + Vec2::new(15., 0.), Vec2::splat(24.));
    let original = chrome::toolbar_palette("Sculpt").contains(&name);
    if original {
        icons.paint_with_opacity(ui, icon, name, 255);
    } else {
        // Compact profile of the tool, using only Lamynus vector primitives.
        let c = icon.center();
        let stroke = Stroke::new(
            1.5,
            if selected {
                theme::ACCENT
            } else {
                theme::MUTED
            },
        );
        let y = match name {
            "Sculpt Draw Sharp" => [4., 3., -7., 3., 4.],
            "Sculpt Crease Sharp" => [-4., -3., 7., -3., -4.],
            "Sculpt Clay" | "Sculpt Clay Strips" => [6., -4., -4., -4., 6.],
            "Sculpt Fill" => [-5., 4., 4., 4., -5.],
            "Sculpt Scrape" | "Sculpt Plateau" | "Sculpt Trim" => [5., -2., -2., -2., 5.],
            "Sculpt Blob" => [5., -4., -6., -4., 5.],
            _ => [4., 4., -1., -4., -4.],
        };
        for i in 0..4 {
            let a = c + Vec2::new(i as f32 * 5. - 10., y[i]);
            let b = c + Vec2::new(i as f32 * 5. - 5., y[i + 1]);
            ui.painter().line_segment([a, b], stroke);
        }
    }
    #[cfg(feature = "test-fixtures")]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::new(("sculpt-film", short)), rect.center()));
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            rect.left_center() + Vec2::new(30., -text.size().y * 0.5),
            text,
            theme::INK,
        );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    response
        .on_hover_text(format!("{}  ·  {}\n{}", preset.name, preset.keywords, name))
        .clicked()
}
