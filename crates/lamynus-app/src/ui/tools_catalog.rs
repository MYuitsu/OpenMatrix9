// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{MatrixApp, SettingValue, egui};
use crate::object_library::{self, LibraryItem, LibraryPreview};
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct Catalog {
    path: String,
    items: Vec<LibraryItem>,
    search: String,
    model: Option<(LibraryItem, LibraryPreview)>,
    view: u8,
    size: f32,
    error: Option<String>,
}

impl Catalog {
    fn load(&mut self, path: PathBuf, limits: &lamynus_core::budget::Limits) {
        self.path = path.to_string_lossy().into_owned();
        self.model = None;
        self.search.clear();
        self.items.clear();
        self.error = None;
        match object_library::list(&path, limits) {
            Ok(items) => self.items = items,
            Err(e) => self.error = Some(e.to_string()),
        }
    }
}

impl MatrixApp {
    pub(super) fn tool_catalog_ui(&mut self, ui: &mut egui::Ui, code: &str, vi: bool) {
        let category = if code == "BuilderBermarkLibrary" {
            "Bermark"
        } else {
            "StullerFindings"
        };
        let limits = *self.controller.coordinator().limits();
        let catalog = self.builder_ui.catalog.get_or_insert_with(|| {
            let mut catalog = Catalog {
                size: 156.,
                ..Default::default()
            };
            let root = std::env::var_os("ProgramFiles(x86)")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
            catalog.load(
                root.join("Matrix90").join("Library").join(category),
                &limits,
            );
            catalog
        });
        if catalog
            .model
            .as_ref()
            .is_some_and(|(_, preview)| !preview.staged.is_current(self.controller.coordinator()))
        {
            catalog.model = None;
        }
        ui.label(if vi {
            "Thư viện 3DM trên máy"
        } else {
            "Local 3DM library"
        });
        if ui.text_edit_singleline(&mut catalog.path).changed() {
            catalog.model = None;
            catalog.items.clear();
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if vi { "Mở thư mục" } else { "Open folder" })
                .clicked()
            {
                catalog.load(PathBuf::from(&catalog.path), &limits);
            }
            if ui.button("↑").clicked()
                && let Some(path) = std::path::Path::new(&catalog.path)
                    .parent()
                    .map(PathBuf::from)
            {
                catalog.load(path, &limits);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut catalog.search).hint_text(if vi {
                "Tìm mã mẫu"
            } else {
                "Find item"
            }),
        );
        let term = catalog.search.trim().to_lowercase();
        let mut selected = None;
        egui::ScrollArea::vertical()
            .id_salt(code)
            .max_height(155.)
            .show(ui, |ui| {
                for item in &catalog.items {
                    if !item.name().to_lowercase().contains(&term) {
                        continue;
                    }
                    let label = match item {
                        LibraryItem::Folder { name, .. } => format!("▸ {name}"),
                        LibraryItem::Object { name, .. } => format!("◇ {name}"),
                    };
                    if ui
                        .selectable_label(
                            catalog
                                .model
                                .as_ref()
                                .is_some_and(|(m, _)| m.name() == item.name()),
                            label,
                        )
                        .clicked()
                    {
                        selected = Some(item.clone());
                    }
                }
            });
        if let Some(item) = selected {
            match item {
                LibraryItem::Folder { path, .. } => catalog.load(path, &limits),
                item @ LibraryItem::Object { .. } => {
                    catalog.model = None;
                    catalog.error = None;
                    let coordinator = self.controller.coordinator();
                    let result = crate::three_dm_host::ThreeDmHost::configured()
                        .and_then(|host| {
                            object_library::stage_object(
                                &item,
                                &host,
                                coordinator,
                                self.controller.document().id,
                                &lamynus_core::transaction::Cancellation::default(),
                            )
                        })
                        .and_then(|stage| stage.into_catalog_preview(coordinator));
                    match result {
                        Ok(model) => catalog.model = Some((item, model)),
                        Err(lamynus_core::Error::Missing("object library geometry")) => {
                            catalog.error=Some(if vi {"Không có hình học 3DM mà Lamynus có thể thêm. Chọn tệp hoặc thư mục khác."} else {"No importable 3DM geometry. Choose another file or folder."}.into());
                        }
                        Err(e) => catalog.error = Some(e.to_string()),
                    }
                }
            }
        }
        if catalog.items.is_empty() {
            ui.label(if vi {
                "Chọn thư mục có tệp 3DM."
            } else {
                "Choose a folder with 3DM files."
            });
        }
        if let Some((item, preview)) = &catalog.model {
            ui.label(item.name());
            if let Some(w) = preview.width {
                ui.small(format!("X ≈ {w:.3}"));
            }
            ui.horizontal_wrapped(|ui| {
                for (i, name) in ["3D", "Top", "Front", "Side"].iter().enumerate() {
                    ui.selectable_value(&mut catalog.view, i as u8, *name);
                }
            });
            ui.add(egui::Slider::new(&mut catalog.size, 80.0..=280.0).show_value(false));
            let size = catalog.size.min(ui.available_width().max(1.));
            let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
            super::super::gem::draw_library_view(&ui.painter_at(rect), rect, preview, catalog.view);
        }
        if let Some(reason) = &catalog.error {
            ui.colored_label(super::WARN, reason);
        }
        if ui
            .add_enabled(
                catalog.model.is_some(),
                egui::Button::new(if vi {
                    "Thêm vào bản vẽ"
                } else {
                    "Add to document"
                }),
            )
            .clicked()
            && let Some((item, preview)) = catalog.model.take()
        {
            let result = self.controller.insert_tool_library_preview(&item, preview);
            self.feedback(result);
            return;
        }
        if ui
            .button(if vi {
                "Dùng mẫu tham số Lamynus"
            } else {
                "Use Lamynus parametric items"
            })
            .clicked()
        {
            if let Err(e) = self
                .controller
                .set_builder_value("lib_procedural", SettingValue::Bool(true))
            {
                self.feedback(Err(e));
            }
        }
    }
}
