// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix 9 Addendum pp. 91–92. The current model stays live while browsing.
use super::*;
use crate::{
    file_lifecycle::FileKind,
    object_library::{self, LibraryItem},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::mpsc,
};

pub(super) fn command(id: &str) -> Option<bool> {
    match id
        .trim()
        .trim_start_matches('_')
        .to_ascii_lowercase()
        .as_str()
    {
        "fileuserlibrary" | "userlibrary" | "gvuserlibrary" => Some(false),
        "fileuserlibraryadd" | "userlibraryadd" | "gvsavecurrentmodellibraryformat" => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests;

fn io(e: std::io::Error) -> Error {
    Error::Io(e.to_string())
}
fn component(name: &str) -> Result<&str> {
    let name = name.trim();
    let prefix = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if name.is_empty()
        || name.len() > 180
        || name.ends_with('.')
        || name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        || matches!(prefix.as_str(), "CON" | "AUX" | "PRN" | "NUL")
        || ["COM", "LPT"].iter().any(|p| {
            prefix
                .strip_prefix(p)
                .is_some_and(|s| s.len() == 1 && s.as_bytes()[0].is_ascii_digit())
        })
    {
        return Err(Error::Invalid("library name"));
    }
    Ok(name)
}

fn save_copy(c: &Controller, folder: &Path, name: &str) -> Result<PathBuf> {
    if c.document().entities.is_empty() {
        return Err(Error::Missing("objects for User Library"));
    }
    let name = component(name)?;
    let destination = folder.join(format!("{name}.lamx"));
    if destination.try_exists().map_err(io)? {
        return Err(Error::Invalid("library model already exists"));
    }
    fs::create_dir_all(folder).map_err(io)?;
    if !fs::symlink_metadata(folder).map_err(io)?.is_dir() {
        return Err(Error::Invalid("library folder"));
    }
    // Publish a complete archive without replacing a conflicting name, even
    // if another process creates the destination during the save.
    let temporary = folder.join(format!(".lamynus-library-{}.tmp", uuid::Uuid::new_v4()));
    c.save_archive_for_batch(&temporary)?;
    let cancel = lamynus_core::transaction::Cancellation::default();
    let publish = lamynus_native_owner::VerifiedFile::open(
        &temporary,
        c.coordinator().limits().max_bytes,
        &cancel,
    )
    .and_then(|file| file.publish_new(&destination, &cancel));
    if let Err(error) = publish {
        let _ = fs::remove_file(&temporary);
        return Err(Error::Io(format!("library publication: {error:?}")));
    }
    Ok(destination)
}

struct Preview {
    lines: Vec<([f64; 2], [f64; 2])>,
    evicted: bool,
    gems: String,
    count: usize,
}
impl Preview {
    fn read(item: &LibraryItem, limits: Limits) -> Result<Self> {
        item.check_fresh()?;
        let LibraryItem::Object { path, .. } = item else {
            return Err(Error::Missing("model"));
        };
        let c = Controller::open_archive_for_batch(path, limits)?;
        item.check_fresh()?;
        let mut labels = BTreeSet::new();
        let mut count = 0;
        let mut label_bytes = 0;
        for &id in c.document().entities.keys() {
            if let Some(record) = lamynus_core::gem::gem_record_in(c.document(), id) {
                let spec = &record.spec;
                let label = format!(
                    "{} {} {} × {} mm {}",
                    spec.shape.label(),
                    spec.cut.label(),
                    spec.length_mm,
                    spec.width_mm,
                    record.material
                );
                if !labels.contains(&label) && label_bytes + label.len() <= 4096 {
                    label_bytes += label.len();
                    labels.insert(label);
                }
                count += 1;
            }
        }
        let mut lines =
            gem::library_lines(c.scene().ok_or(Error::Missing("model preview"))?, 0, |_| {
                true
            });
        let step = lines.len().div_ceil(1024).max(1);
        if step > 1 {
            lines = lines.into_iter().step_by(step).collect();
        }
        Ok(Self {
            lines,
            evicted: false,
            count,
            gems: labels.into_iter().collect::<Vec<_>>().join(", "),
        })
    }
}

#[derive(Default)]
pub(super) struct Browser {
    open: bool,
    add: bool,
    picker: bool,
    root: PathBuf,
    folder: PathBuf,
    items: Vec<LibraryItem>,
    selected: Option<usize>,
    search: String,
    gem: String,
    category: String,
    name: String,
    size: f32,
    error: Option<String>,
    // At most one detached model in flight. Current page owns only preview strokes.
    previews: BTreeMap<usize, Result<Preview>>,
    worker: Option<mpsc::Receiver<(LibraryItem, Result<Preview>)>>,
}

impl Browser {
    fn load(&mut self, path: PathBuf, limits: &Limits) -> Result<()> {
        if !path.starts_with(&self.root) {
            return Err(Error::Invalid("library root"));
        }
        self.previews.clear();
        self.selected = None;
        self.items.clear();
        self.error = None;
        self.folder = path;
        if self.folder.try_exists().map_err(io)? {
            self.items = object_library::list_models(&self.folder, limits, true)?;
        }
        Ok(())
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let Some(worker) = self.worker.as_ref() else {
            return;
        };
        match worker.try_recv() {
            Ok((item, result)) => {
                self.worker = None;
                if let Some(index) = self.items.iter().position(|i| *i == item) {
                    self.previews.insert(index, result);
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.worker = None;
                self.error = Some("Preview worker stopped".into());
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(70))
            }
        }
    }
    fn request(&mut self, index: usize, ctx: &egui::Context, limits: Limits) {
        if self.worker.is_some()
            || self
                .previews
                .get(&index)
                .is_some_and(|p| !p.as_ref().is_ok_and(|p| p.evicted))
        {
            return;
        }
        let item = self.items[index].clone();
        let (tx, rx) = mpsc::sync_channel(1);
        let wake = ctx.clone();
        let task = std::thread::Builder::new()
            .name("lamynus-user-library".into())
            .stack_size(8 << 20)
            .spawn(move || {
                let result = Preview::read(&item, limits);
                let _ = tx.send((item, result));
                wake.request_repaint();
            });
        match task {
            Ok(_) => self.worker = Some(rx),
            Err(e) => {
                self.previews.insert(index, Err(io(e)));
            }
        }
    }
}

enum Action {
    Folder(PathBuf),
    Create,
    Save,
    Open,
    Import,
}

fn tracked(response: egui::Response, key: &str) -> egui::Response {
    #[cfg(test)]
    response
        .ctx
        .data_mut(|d| d.insert_temp(egui::Id::new(("user-library", key)), response.rect));
    let _ = key;
    response
}

impl MatrixApp {
    pub(super) fn user_library_ui(&mut self, ctx: &egui::Context) {
        if !self.user_library.open {
            return;
        }
        let idle = self.library_idle();
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let tr = |en, local| if vi { local } else { en };
        let limits = *self.controller.coordinator().limits();
        let b = &mut self.user_library;
        b.poll(ctx);
        let mut open = true;
        let mut action = None;
        let mut request = None;
        theme::editor_window(ctx, "user-library", tr("User Library", "Thư viện cá nhân"))
            .default_width(485.)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(380.);
                ui.horizontal(|ui| {
                    if ui.button(tr("Folder…", "Thư mục…")).clicked() {
                        b.picker = true;
                    }
                    if ui
                        .add_enabled(b.folder != b.root, egui::Button::new("↑"))
                        .clicked()
                        && let Some(parent) = b.folder.parent()
                    {
                        action = Some(Action::Folder(parent.into()));
                    }
                    if ui.button(tr("Refresh", "Tải lại")).clicked() {
                        action = Some(Action::Folder(b.folder.clone()));
                    }
                    if ui
                        .selectable_label(b.add, tr("Add current model", "Thêm mẫu hiện tại"))
                        .clicked()
                    {
                        b.add = !b.add;
                    }
                });
                ui.add(egui::Label::new(b.folder.display().to_string()).truncate());
                if b.add {
                    ui.horizontal(|ui| {
                        tracked(
                            ui.add(
                                egui::TextEdit::singleline(&mut b.category)
                                    .hint_text(tr("New category", "Tên danh mục mới"))
                                    .desired_width(230.),
                            ),
                            "category",
                        );
                        if tracked(
                            ui.add_enabled(
                                idle && !b.category.trim().is_empty(),
                                egui::Button::new(tr("Create folder", "Tạo thư mục")),
                            ),
                            "create",
                        )
                        .clicked()
                        {
                            action = Some(Action::Create);
                        }
                    });
                    ui.horizontal(|ui| {
                        tracked(
                            ui.add(
                                egui::TextEdit::singleline(&mut b.name)
                                    .hint_text(tr("Model name", "Tên mẫu"))
                                    .desired_width(230.),
                            ),
                            "name",
                        );
                        if tracked(
                            ui.add_enabled(
                                idle && !b.name.trim().is_empty(),
                                theme::apply_button(tr("Save copy", "Lưu bản sao")),
                            ),
                            "save",
                        )
                        .clicked()
                        {
                            action = Some(Action::Save);
                        }
                    });
                }
                ui.separator();
                ui.horizontal(|ui| {
                    let name = tracked(
                        ui.add(
                            egui::TextEdit::singleline(&mut b.search)
                                .desired_width(185.)
                                .hint_text(tr("Search models", "Tìm mẫu")),
                        ),
                        "search",
                    );
                    let gem = tracked(
                        ui.add(
                            egui::TextEdit::singleline(&mut b.gem)
                                .desired_width(185.)
                                .hint_text(tr("Gem filter", "Lọc theo đá")),
                        ),
                        "gem",
                    );
                    if name.changed() || gem.changed() {
                        b.selected = None;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Size", "Kích thước"));
                    tracked(
                        ui.add(egui::Slider::new(&mut b.size, 48.0..=165.).show_value(false)),
                        "size",
                    );
                });
                let term = b.search.trim().to_lowercase();
                let gem = b.gem.trim().to_lowercase();
                let rows: Vec<_> = b
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, item)| {
                        if matches!(item, LibraryItem::Folder { .. }) {
                            return Some(i);
                        }
                        if !item.name().to_lowercase().contains(&term) {
                            return None;
                        }
                        if !gem.is_empty() {
                            match b.previews.get(&i) {
                                None => {
                                    request.get_or_insert(i);
                                    return None;
                                }
                                Some(Ok(p))
                                    if p.count != 0 && p.gems.to_lowercase().contains(&gem) => {}
                                _ => return None,
                            }
                        }
                        Some(i)
                    })
                    .collect();
                if rows.is_empty() {
                    ui.weak(if request.is_some() {
                        tr("Reading models…", "Đang đọc mẫu…")
                    } else {
                        tr("No matching models", "Không có mẫu phù hợp")
                    });
                }
                let mut visible = BTreeSet::new();
                egui::ScrollArea::vertical()
                    .id_salt("user-models")
                    .max_height(330.)
                    .show_rows(ui, b.size, rows.len(), |ui, range| {
                        for &index in &rows[range] {
                            visible.insert(index);
                            let item = &b.items[index];
                            let (rect, response) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), b.size),
                                Sense::click(),
                            );
                            let response = tracked(response, item.name());
                            let painter = ui.painter_at(rect);
                            if b.selected == Some(index) || response.hovered() {
                                painter.rect_filled(rect, 2., theme::HOVER);
                            }
                            let frame =
                                Rect::from_min_size(rect.min, Vec2::splat(b.size)).shrink(3.);
                            painter.rect_filled(frame, 2., theme::BODY);
                            let text_pos = egui::pos2(frame.right() + 10., rect.center().y);
                            match item {
                                LibraryItem::Folder { name, path } => {
                                    painter.text(
                                        frame.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "▸",
                                        egui::FontId::proportional(24.),
                                        theme::ACCENT,
                                    );
                                    painter.text(
                                        text_pos,
                                        egui::Align2::LEFT_CENTER,
                                        name,
                                        egui::FontId::proportional(14.),
                                        ui.visuals().text_color(),
                                    );
                                    if response.clicked() {
                                        action = Some(Action::Folder(path.clone()));
                                    }
                                }
                                LibraryItem::Object { path, .. } => {
                                    if response.clicked() {
                                        b.selected = Some(index);
                                    }
                                    let title =
                                        path.file_name().unwrap_or_default().to_string_lossy();
                                    painter.text(
                                        text_pos - egui::vec2(0., 10.),
                                        egui::Align2::LEFT_CENTER,
                                        &title,
                                        egui::FontId::proportional(14.),
                                        ui.visuals().text_color(),
                                    );
                                    let info = match b.previews.get(&index) {
                                        None => {
                                            request.get_or_insert(index);
                                            tr("Loading…", "Đang đọc…").to_owned()
                                        }
                                        Some(Err(e)) => e.to_string(),
                                        Some(Ok(p)) => {
                                            if p.evicted {
                                                request = Some(index);
                                            }
                                            gem::paint_library_lines(&painter, frame, &p.lines);
                                            format!(
                                                "{} {}  {}",
                                                p.count,
                                                tr("gems", "viên đá"),
                                                p.gems
                                            )
                                        }
                                    };
                                    painter.text(
                                        text_pos + egui::vec2(0., 10.),
                                        egui::Align2::LEFT_CENTER,
                                        &info,
                                        egui::FontId::proportional(12.),
                                        ui.visuals().text_color(),
                                    );
                                    response.on_hover_text(info);
                                }
                            }
                        }
                    });
                // Retain searchable gem metadata, but only keep wire previews for
                // the visible rows. Filtering a whole folder must not pin its scenes.
                for (index, preview) in &mut b.previews {
                    if !visible.contains(index)
                        && let Ok(p) = preview
                        && !p.lines.is_empty()
                    {
                        p.lines = Vec::new();
                        p.evicted = true;
                    }
                }
                if let Some(reason) = &b.error {
                    ui.colored_label(ui.visuals().error_fg_color, reason);
                }
                let enabled = idle && b.selected.is_some_and(|i| rows.contains(&i));
                ui.horizontal(|ui| {
                    if tracked(
                        ui.add_enabled(
                            enabled,
                            theme::apply_button(tr("Import", "Nhập vào bản vẽ")),
                        ),
                        "import",
                    )
                    .clicked()
                    {
                        action = Some(Action::Import);
                    }
                    if tracked(
                        ui.add_enabled(enabled, egui::Button::new(tr("Open", "Mở bản vẽ"))),
                        "open",
                    )
                    .clicked()
                    {
                        action = Some(Action::Open);
                    }
                });
            });
        b.open = open;
        if !open {
            b.previews.clear();
            return;
        }
        if let Some(action) = action {
            if let Err(e) = self.library_action(ctx, action) {
                self.user_library.error = Some(e.to_string());
            }
            ctx.request_repaint();
        } else if let Some(index) = request {
            b.request(index, ctx, limits);
        }
    }
}

impl MatrixApp {
    fn library_idle(&self) -> bool {
        !self.controller.is_running()
            && self.controller.file_operation().is_none()
            && self.controller.addon_session().is_none()
            && self.controller.addon_builder().is_none()
            && self.controller.layer_dialog().is_none()
            && self.rhino_units.is_none()
    }
    pub(super) fn open_user_library(&mut self, add: bool) {
        if !self.library_idle() {
            self.feedback(Err(Error::Busy));
            return;
        }
        let b = &mut self.user_library;
        if b.root.as_os_str().is_empty() {
            let Some(path) = crate::project_catalog::default_path() else {
                self.feedback(Err(Error::Missing("user data folder")));
                return;
            };
            b.root = path.with_file_name("User Library");
            b.folder = b.root.clone();
            b.size = 90.;
        }
        b.open = true;
        b.add = add;
        let result = b.load(b.folder.clone(), self.controller.coordinator().limits());
        if let Err(e) = result {
            b.error = Some(e.to_string());
        }
    }
    pub(super) fn service_library_folder(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let b = &mut self.user_library;
        if !std::mem::take(&mut b.picker) || !b.open {
            return;
        }
        let result = crate::native_picker::pick_project_folder(frame).and_then(|path| {
            if let Some(path) = path {
                b.root = path.clone();
                b.load(path, self.controller.coordinator().limits())?;
            }
            Ok(())
        });
        if let Err(e) = result {
            b.error = Some(e.to_string());
        }
        ctx.request_repaint();
    }
    fn library_action(&mut self, ctx: &egui::Context, action: Action) -> Result<()> {
        if !self.library_idle() {
            return Err(Error::Busy);
        }
        let b = &mut self.user_library;
        let limits = *self.controller.coordinator().limits();
        match action {
            Action::Folder(folder) => b.load(folder, &limits),
            Action::Create => {
                let folder = b.folder.join(component(&b.category)?);
                fs::create_dir_all(&b.folder).map_err(io)?;
                fs::create_dir(&folder).map_err(io)?;
                b.category.clear();
                b.load(folder, &limits)
            }
            Action::Save => {
                let path = save_copy(&self.controller, &b.folder, &b.name)?;
                b.load(b.folder.clone(), &limits)?;
                b.add = false;
                b.name.clear();
                b.search.clear();
                b.gem.clear();
                b.selected = b
                    .items
                    .iter()
                    .position(|i| matches!(i,LibraryItem::Object{path:p,..} if *p==path));
                Ok(())
            }
            Action::Import | Action::Open => {
                let item = b
                    .selected
                    .and_then(|i| b.items.get(i))
                    .ok_or(Error::Missing("select a library model"))?
                    .clone();
                item.check_fresh()?;
                let LibraryItem::Object { path, bytes, .. } = &item else {
                    return Err(Error::Invalid("library model"));
                };
                if matches!(action, Action::Open) {
                    let result = self.controller.begin_file_operation(FileKind::Open);
                    self.file_feedback(ctx, result)?;
                    let op = self
                        .controller
                        .file_operation()
                        .ok_or(Error::Missing("library Open"))?;
                    self.pending_library_open = Some((op.initial_token, item));
                    self.user_library.open = false;
                } else if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("3dm"))
                {
                    b.open = false;
                    self.run_rhino_import(ctx, path.clone(), Default::default());
                } else {
                    let size =
                        usize::try_from(*bytes).map_err(|_| Error::Budget("library model"))?;
                    let physical = lamynus_native_owner::physical_memory()
                        .map(|m| (m.total_bytes, m.available_bytes));
                    let reservation = self
                        .controller
                        .coordinator()
                        .reserve_external_memory_with_held(
                            lamynus_core::budget::memory::MemoryClass::CpuCache,
                            *bytes,
                            physical,
                            self.controller.scene_cache_usage()?,
                        )?;
                    let mut data = Vec::new();
                    data.try_reserve_exact(size)
                        .map_err(|_| Error::Budget("library model"))?;
                    data.resize(size, 0);
                    fs::File::open(path)
                        .and_then(|mut f| f.read_exact(&mut data))
                        .map_err(io)?;
                    item.check_fresh()?;
                    drop(reservation);
                    let ids = self.controller.paste_lamynus(&data)?;
                    b.open = false;
                    self.status.info(&format!("Imported {} objects", ids.len()));
                }
                Ok(())
            }
        }
    }
}
