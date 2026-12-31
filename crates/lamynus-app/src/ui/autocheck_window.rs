// SPDX-License-Identifier: LGPL-2.1-or-later
//! The AutoCheckMenu window: runs the check when the command is given, then shows the table
//! (one row per command: result, times, note) and where the full report was written.
use super::MatrixApp;
use crate::autocheck::{CheckRow, Outcome};
use eframe::egui::{self, Color32, RichText};

pub struct AutoCheckView {
    pub rows: Vec<CheckRow>,
    pub report: Option<std::path::PathBuf>,
    pub open: bool,
}

/// A check running on its own thread: the window stays live, shows "command i of n" and
/// can stop it.
pub struct AutoCheckJob {
    progress: Arc<Mutex<(usize, usize, String)>>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<Vec<CheckRow>>>,
    started: std::time::Instant,
}

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Where the report goes: the Desktop (as the user asked), else the settings folder.
fn report_path() -> Option<std::path::PathBuf> {
    let name = format!("Lamynus-AutoCheckMenu-{}.md", chrono_stamp());
    let desktop = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|h| std::path::PathBuf::from(h).join("Desktop"))
        .filter(|d| d.is_dir());
    desktop
        .or_else(|| crate::dock_layout::DockLayout::default_store_path().and_then(|p| p.parent().map(|d| d.to_path_buf())))
        .map(|d| d.join(name))
}

impl MatrixApp {
    /// The check's result, for tests.
    pub fn autocheck_rows(&self) -> Option<&[CheckRow]> {
        self.autocheck.as_ref().map(|v| v.rows.as_slice())
    }

    /// True while a check runs in the background.
    pub fn autocheck_running(&self) -> bool {
        self.autocheck_job.is_some()
    }

    /// Runs every Builder and TSClay command in scratch documents and keeps the result
    /// (blocking: the command-line `lamynus --autocheck-menu` and tests).
    pub fn run_autocheck(&mut self) {
        let Some(host) = self.controller.addon_host().cloned() else {
            self.transcript.append_history("AutoCheckMenu: chưa có add-on nào được nạp");
            return;
        };
        let features = self.features.clone();
        let names: Vec<crate::addons::FeatureName<'_>> = features
            .iter()
            .map(|f| crate::addons::FeatureName { id: &f.id, command: f.command.as_deref() })
            .collect();
        let rows = crate::autocheck::run(&host, &names, |_, _, _| {});
        self.finish_autocheck(rows, false);
    }

    /// Starts the check on its own thread (the AutoCheckMenu command).
    pub fn start_autocheck(&mut self) {
        if self.autocheck_job.is_some() {
            return;
        }
        let Some(host) = self.controller.addon_host().cloned() else {
            self.transcript.append_history("AutoCheckMenu: chưa có add-on nào được nạp");
            return;
        };
        let features = self.features.clone();
        let progress = Arc::new(Mutex::new((0usize, 0usize, String::new())));
        let stop = Arc::new(AtomicBool::new(false));
        let (p, s) = (progress.clone(), stop.clone());
        let handle = std::thread::Builder::new().name("lamynus-autocheck".into()).spawn(move || {
            let names: Vec<crate::addons::FeatureName<'_>> = features
                .iter()
                .map(|f| crate::addons::FeatureName { id: &f.id, command: f.command.as_deref() })
                .collect();
            crate::autocheck::run_until(&host, &names, |i, n, code| {
                if let Ok(mut g) = p.lock() {
                    *g = (i, n, code.to_owned());
                }
            }, &s)
        });
        match handle {
            Ok(handle) => {
                self.transcript.append_history("AutoCheckMenu: đang chạy mọi lệnh Builder và TSClay (cửa sổ vẫn dùng được, có nút Huỷ)");
                self.autocheck_job = Some(AutoCheckJob { progress, stop, handle: Some(handle), started: std::time::Instant::now() });
            }
            Err(e) => self.transcript.append_history(&format!("AutoCheckMenu: {e}")),
        }
    }

    fn finish_autocheck(&mut self, rows: Vec<CheckRow>, stopped: bool) {
        let text = crate::autocheck::report_markdown(&rows);
        let report = report_path()
            .filter(|p| p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(p, &text).is_ok());
        if stopped {
            self.transcript.append_history(&format!("AutoCheckMenu: đã huỷ sau {} lệnh", rows.len()));
        }
        if let Some(first) = text.lines().nth(2) {
            self.transcript.append_history(&format!("AutoCheckMenu: {first}"));
        }
        for r in rows.iter().filter(|r| r.outcome != Outcome::Pass || r.slow()) {
            self.transcript.append_history(&format!("  {} – {:?}: {}", r.code, r.outcome, r.detail));
        }
        if let Some(p) = &report {
            self.transcript.append_history(&format!("AutoCheckMenu: báo cáo ở {}", p.display()));
        }
        self.autocheck = Some(AutoCheckView { rows, report, open: true });
    }

    fn autocheck_job_ui(&mut self, ctx: &egui::Context) {
        let Some(job) = self.autocheck_job.as_mut() else { return };
        if job.handle.as_ref().is_some_and(|h| h.is_finished()) {
            let stopped = job.stop.load(Ordering::Relaxed);
            let rows = job.handle.take().and_then(|h| h.join().ok()).unwrap_or_default();
            self.autocheck_job = None;
            self.finish_autocheck(rows, stopped);
            return;
        }
        let (i, n, code) = job.progress.lock().map(|g| g.clone()).unwrap_or_default();
        let secs = job.started.elapsed().as_secs();
        let mut cancel = false;
        egui::Window::new("AutoCheckMenu – đang chạy").collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(format!("Lệnh {} / {}: {code}", (i + 1).min(n.max(1)), n));
            ui.add(egui::ProgressBar::new(if n == 0 { 0.0 } else { i as f32 / n as f32 }).show_percentage());
            ui.label(format!("{} phút {:02} giây", secs / 60, secs % 60));
            if job.stop.load(Ordering::Relaxed) {
                ui.label("Đang dừng sau lệnh hiện tại…");
            } else if ui.button("Huỷ").clicked() {
                cancel = true;
            }
        });
        if cancel {
            job.stop.store(true, Ordering::Relaxed);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    pub(super) fn autocheck_ui(&mut self, ctx: &egui::Context) {
        if self.controller.take_autocheck_request() {
            self.start_autocheck();
        }
        self.autocheck_job_ui(ctx);
        let Some(view) = self.autocheck.as_mut() else { return };
        if !view.open {
            return;
        }
        let mut open = true;
        egui::Window::new("AutoCheckMenu – Builder + TSClay")
            .open(&mut open)
            .default_size([760.0, 480.0])
            .show(ctx, |ui| {
                let pass = view.rows.iter().filter(|r| r.outcome == Outcome::Pass).count();
                ui.label(format!("{} lệnh, {pass} đạt", view.rows.len()));
                if let Some(p) = &view.report {
                    ui.label(format!("Báo cáo: {}", p.display()));
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Grid::new("autocheck-grid").striped(true).show(ui, |ui| {
                        for h in ["Lệnh", "Kết quả", "Khởi động ms", "Preview ms", "Enter ms", "Ghi chú"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for r in &view.rows {
                            ui.label(&r.code);
                            let (text, colour) = match (&r.outcome, r.slow()) {
                                (Outcome::Pass, false) => ("Đạt", Color32::from_rgb(90, 200, 110)),
                                (Outcome::Pass, true) => ("Đạt (chậm)", Color32::from_rgb(230, 190, 60)),
                                (Outcome::NeedsInput, _) => ("Cần thao tác", Color32::from_rgb(230, 190, 60)),
                                (Outcome::Fail, _) => ("LỖI", Color32::from_rgb(235, 80, 70)),
                            };
                            ui.label(RichText::new(text).color(colour));
                            ui.label(format!("{:.0}", r.start_ms));
                            ui.label(format!("{:.0}", r.preview_ms));
                            ui.label(format!("{:.0}", r.finish_ms));
                            ui.label(&r.detail);
                            ui.end_row();
                        }
                    });
                });
            });
        view.open = open;
    }
}

fn chrono_stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("{secs}")
}
