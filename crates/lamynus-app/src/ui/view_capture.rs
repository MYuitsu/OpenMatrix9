// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{MatrixApp, paint_axis_triad};
use crate::{
    gpu_viewport::{self, GpuViewport, SharedResourcePool, ViewportRenderRequest},
    viewport_capture::{self, Session, Stage},
};
use eframe::{egui, egui_wgpu, wgpu};
use lamynus_core::{
    Error, Result,
    budget::memory::MemoryClass,
    transaction::{Cancellation, ExternalMemoryReservation},
};
use lamynus_scene::camera::Viewport;
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

pub(super) struct CaptureJob {
    id: uuid::Uuid,
    state: egui_wgpu::RenderState,
    port: GpuViewport,
    pool: SharedResourcePool,
    ctx: egui::Context,
    size: [u32; 2],
    frame: u64,
    dpi: f32,
    reservation: Option<ExternalMemoryReservation>,
    writing: Option<mpsc::Receiver<Result<()>>>,
    print_pixels: Option<Vec<u8>>,
    cancel: Cancellation,
}
impl Drop for CaptureJob {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[cfg(all(test, windows))]
#[test]
#[ignore = "uses an offscreen GPU, stops before the OS print dialog"]
fn file_print_gpu_window_and_extents_prepare_raster_without_changing_camera() {
    use lamynus_scene::workspace::ViewId;
    use viewport_capture::PrintArea;
    let mut app = MatrixApp::new(lamynus_core::model::Document::with_template_tolerance("Print")).unwrap();
    let id = ViewId::LookingDown;
    app.controller.workspace.active = id;
    for cmd in ["Line", "-8,0,0", "8,0,0"] {
        app.controller.submit(cmd).unwrap();
    }
    let ctx = egui::Context::default();
    super::test_mouse::settle(&mut app, &ctx);
    app.view_rects.insert(id, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(256.,256.)));
    app.gpu_state = Some(crate::ui_replay::offscreen_gpu().unwrap());
    let revision = app.controller.workspace.views[&id].camera.revision;
    for (area, expected) in [(PrintArea::Window([0.25,0.25,0.75,0.75]), 128), (PrintArea::Extents, 256)] {
        app.controller.submit("FilePrint").unwrap();
        let s = app.controller.view_capture.as_mut().unwrap();
        s.print_options.area = area;
        s.print_options.grayscale = true;
        app.controller.submit("Print").unwrap();
        let capture = app.controller.view_capture.as_ref().unwrap();
        assert!(capture.stage == Stage::Render);
        let mut job = CaptureJob::new(&app, capture, 1.).unwrap();
        for _ in 0..100 {
            assert!(!job.step(&app, capture).unwrap());
            job.state.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            if job.print_pixels.is_some() { break; }
            std::thread::sleep(Duration::from_millis(5));
        }
        let rgba = job.print_pixels.as_ref().expect("image ready");
        assert_eq!(job.size, [expected;2]);
        assert_eq!(rgba.len(), (expected*expected*4) as usize);
        assert!(rgba.chunks_exact(4).all(|p| p[0]==p[1] && p[1]==p[2]));
        let ink = rgba.chunks_exact(4).filter(|p| p[3]>0).count();
        eprintln!("print {area:?} {expected}x{expected}, {ink} covered pixels");
        assert!(ink > 2 && ink < rgba.len()/8);
        app.controller.cancel();
        assert_eq!(app.controller.workspace.views[&id].camera.revision, revision);
    }
}
impl CaptureJob {
    fn new(app: &MatrixApp, capture: &Session, dpi: f32) -> Result<Self> {
        let gpu = app
            .gpu_state
            .as_ref()
            .ok_or(Error::Missing("viewport GPU"))?;
        let rect = app
            .view_rects
            .get(&capture.view_id)
            .ok_or(Error::Missing("viewport dimensions"))?;
        let size = capture.settings.size(
            [
                (rect.width() * dpi).round() as u32,
                (rect.height() * dpi).round() as u32,
            ],
            capture.scripted,
        )?;
        let [w, h] = size;
        let limits = gpu.device.limits();
        if w.max(h) > limits.max_texture_dimension_2d
            || u64::from(w).div_ceil(64) * 256 * u64::from(h) > limits.max_buffer_size
        {
            return Err(Error::Budget(
                "capture exceeds GPU texture or transfer limit",
            ));
        }
        let bytes = u64::from(w) * u64::from(h) * 32 + u64::from(h) * 256;
        let reservation = app
            .controller
            .coordinator()
            .reserve_external_memory_with_held(
                MemoryClass::Export,
                bytes,
                lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes)),
                app.controller.scene_cache_usage()?,
            )?;
        // The private painter owns its font atlas and viewport texture IDs. The
        // live window keeps its own registrations on the same device and queue.
        let mut state = gpu.clone();
        state.target_format = wgpu::TextureFormat::Rgba8Unorm;
        state.renderer = Arc::new(egui::mutex::RwLock::new(egui_wgpu::Renderer::new(
            &state.device,
            state.target_format,
            Default::default(),
        )));
        let pool = SharedResourcePool::default();
        let mut port = GpuViewport::new(&state, pool.clone());
        let used =
            gpu_viewport::window_target_diagnostics(&app.shared_scene, app.gpu_viewports.values())
                .and_then(|d| {
                    d.unique_bytes
                        .checked_add(gpu_viewport::window_known_buffer_bytes(
                            &app.shared_scene,
                            app.gpu_viewports.values(),
                        )?)
                });
        port.set_window_known_gpu_bytes(used);
        port.set_display_mode(capture.view.mode);
        if !capture.settings.transparent { port.set_background(app.options.preferences.viewport_background); }
        port.set_grid_visibility(crate::display::GridVisibility {
            lines: capture.settings.grid,
            axes: capture.settings.cplane_axes,
        });
        port.set_transparent_background(capture.settings.transparent);
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(dpi);
        Ok(Self {
            id: capture.id,
            state,
            port,
            pool,
            ctx,
            size,
            dpi,
            frame: 0,
            reservation: Some(reservation),
            writing: None,
            print_pixels: None,
            cancel: capture.cancel.clone(),
        })
    }

    fn step(&mut self, app: &MatrixApp, capture: &Session) -> Result<bool> {
        if self.print_pixels.is_some() { return Ok(false); }
        if let Some(rx) = &self.writing {
            return match rx.try_recv() {
                Ok(r) => r.map(|_| true),
                Err(mpsc::TryRecvError::Empty) => Ok(false),
                Err(_) => Err(Error::Io("Viewport image writer stopped".into())),
            };
        }
        let c = &app.controller;
        if capture.stamp != (c.document().id, c.document().revision)
            || capture.selection != c.selection_state().revision
        {
            return Err(Error::Stale(
                "document or selection changed during viewport capture",
            ));
        }
        if capture.gem_map && !c.gem_edits_session().is_some_and(|session|
            session.tool == crate::session::gem_edits::GemEditsTool::Map && session.report_is_current(c.document())) {
            return Err(Error::Stale("gem map changed during capture"));
        }
        self.reservation.as_ref().unwrap().recheck_pending()?;
        self.frame += 1;
        self.port.set_render_request(ViewportRenderRequest {
            frame_id: self.frame,
            ..Default::default()
        });
        let [w, h] = self.size;
        let rect = egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(w as f32 / self.dpi, h as f32 / self.dpi),
        );
        let mut fitted;
        let camera = if capture.print && capture.print_options.area == viewport_capture::PrintArea::Extents {
            fitted = capture.view.camera.clone();
            let (center, radius) = c.world_bounds(false)?;
            fitted.fit_bounds(center, radius, f64::from(w)/f64::from(h), 1.02)?;
            &fitted
        } else {
            &capture.view.camera
        };
        let mut output = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| {
                self.port.show(
                    ui,
                    rect,
                    &self.state,
                    c,
                    gpu_viewport::scene_camera(camera),
                    camera.revision,
                    camera,
                    c.scene(),
                    capture.view.cplane,
                    c.selected(),
                    c.selection_state().revision,
                    c.preview_revision(),
                    c.display_hidden_sources(),
                    false,
                );
                if capture.settings.world_axes && !capture.settings.transparent {
                    paint_axis_triad(
                        ui.painter(),
                        camera,
                        Viewport {
                            origin: [0.; 2],
                            size: [rect.width() as f64, rect.height() as f64],
                        },
                        rect,
                    );
                }
                if capture.gem_map {
                    app.gem_map_overlay_ui(ui, &capture.view, Viewport {
                        origin: [0.; 2], size: [rect.width() as f64, rect.height() as f64],
                    }, rect, capture.print);
                }
            },
        );
        gpu_viewport::submit_window(&self.pool, &self.state);
        self.port.window_submitted(&self.state.queue);
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas.iter() {
                self.state.renderer.write().update_texture(
                    &self.state.device,
                    &self.state.queue,
                    *id,
                    delta,
                );
            }
        }
        let free = std::mem::take(&mut output.textures_delta.free);
        output.textures_delta.set.clear();
        if let Some(error) = self.port.preparation_error() {
            return Err(Error::Io(error.to_owned()));
        }
        if !self.port.final_complete() || !c.scene().is_some_and(|s| self.port.displays_scene(s)) {
            for id in free {
                self.state.renderer.write().free_texture(&id);
            }
            return Ok(false);
        }
        let transparent = capture.settings.transparent;
        let clear = if transparent {
            wgpu::Color::TRANSPARENT
        } else {
            wgpu::Color::BLACK
        };
        let mut pixels = crate::ui_replay::paint_frame_pixels(
            &self.ctx,
            &self.state,
            output,
            self.size,
            self.dpi,
            clear,
        )?;
        for id in free {
            self.state.renderer.write().free_texture(&id);
        }
        if capture.print {
            self.size = capture.print_options.prepare(self.size, &mut pixels)?;
            self.print_pixels = Some(pixels);
            return Ok(false);
        }
        let path = capture
            .path
            .clone()
            .ok_or(Error::Missing("viewport image file name"))?;
        let (tx, rx) = mpsc::channel();
        let size = self.size;
        let cancel = self.cancel.clone();
        let held = self.reservation.take().unwrap();
        std::thread::Builder::new()
            .name("lamynus-viewport-image".into())
            .spawn(move || {
                let _held = held;
                let _ = tx.send(viewport_capture::save(
                    &path,
                    size,
                    pixels,
                    transparent,
                    &cancel,
                ));
            })
            .map_err(|e| Error::Io(e.to_string()))?;
        self.writing = Some(rx);
        Ok(false)
    }
}
impl MatrixApp {
    pub(super) fn service_view_capture_picker(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
    ) {
        #[cfg(windows)]
        if self.capture_job.as_ref().is_some_and(|job| job.print_pixels.is_some()) {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let job = self.capture_job.as_ref().expect("ready print job");
            if !self.controller.view_capture.as_ref().is_some_and(|s| s.id == job.id && s.print && s.stage == Stage::Render) {
                self.capture_job = None;
                return;
            }
            let result = (|| {
                let capture = self.controller.view_capture.as_ref().ok_or(Error::Missing("print capture"))?;
                if capture.stamp != (self.controller.document().id, self.controller.document().revision)
                    || capture.selection != self.controller.selection_state().revision
                    || (capture.gem_map && !self.controller.gem_edits_session().is_some_and(|map|
                        map.tool == crate::session::gem_edits::GemEditsTool::Map && map.report_is_current(self.controller.document()))) {
                    return Err(Error::Stale("document, selection or Gem Map changed during print preparation"));
                }
                let RawWindowHandle::Win32(handle) = frame.window_handle().map_err(|e| Error::Io(e.to_string()))?.as_raw()
                    else { return Err(Error::Unsupported("Win32 print dialog parent")); };
                let job = self.capture_job.as_mut().expect("ready print job");
                let pixels = job.print_pixels.take().expect("ready print pixels");
                lamynus_native_owner::print_image::print_rgba(handle.hwnd.get() as usize, job.size, pixels).map_err(Error::Io)
            })();
            match result {
                Ok(true) => self.capture_finished(Ok(())),
                Ok(false) => { self.controller.cancel(); self.capture_job = None; self.status.info("Print canceled"); },
                Err(error) => self.capture_finished(Err(error)),
            }
            self.transcript.set_prompt(&self.live_command_prompt());
            self.focus_cmd = true;
            ctx.request_repaint();
            return;
        }
        let Some(capture) = self
            .controller
            .view_capture
            .as_ref()
            .filter(|s| s.stage == Stage::Dialog)
        else {
            return;
        };
        let mut alpha = capture.settings.transparent;
        let picked = crate::native_picker::pick_view_image(
            frame,
            self.controller.active_file_path(),
            &mut alpha,
        );
        if let Err(error) =
            picked.and_then(|path| self.controller.accept_view_capture_file(path, alpha))
        {
            self.capture_finished(Err(error));
        }
        self.focus_cmd = true;
        ctx.request_repaint();
    }
    pub(super) fn service_view_capture(&mut self, ctx: &egui::Context) {
        if let Some(capture) = self.controller.view_capture.as_mut()
            && capture.scripted
            && let Some(rect) = self.view_rects.get(&capture.view_id)
        {
            let dpi = ctx.pixels_per_point();
            capture
                .settings
                .width
                .get_or_insert((rect.width() * dpi).round().max(1.) as u32);
            capture
                .settings
                .height
                .get_or_insert((rect.height() * dpi).round().max(1.) as u32);
        }
        let Some(capture) = self
            .controller
            .view_capture
            .as_ref()
            .filter(|s| s.stage == Stage::Render)
            .cloned()
        else {
            self.capture_job = None;
            return;
        };
        let result = (|| {
            let mut job = match self.capture_job.take() {
                Some(job) if job.id == capture.id => job,
                _ => CaptureJob::new(self, &capture, ctx.pixels_per_point())?,
            };
            let complete = job.step(self, &capture)?;
            if !complete {
                self.capture_job = Some(job);
            }
            Ok(complete)
        })();
        match result {
            Ok(false) => ctx.request_repaint_after(Duration::from_millis(16)),
            Ok(true) => self.capture_finished(Ok(())),
            Err(e) => self.capture_finished(Err(e)),
        }
    }
    fn capture_finished(&mut self, result: Result<()>) {
        let Some(session) = self.controller.view_capture.take() else {
            return;
        };
        self.capture_job = None;
        match result {
            Ok(()) => {
                if !session.print { self.controller.capture_settings = session.settings; }
                let message = if session.print {
                    if session.gem_map { "Gem Map sent to printer" } else { "Viewport sent to printer" }.to_owned()
                } else {
                    format!("{} saved to {}", if session.gem_map { "Gem Map" } else { "Viewport" }, session.path.unwrap().display())
                };
                self.transcript.append_history(&message);
                self.status.info(&message);
            }
            Err(e) => {
                let message = e.to_string();
                self.transcript.append_history(&message);
                self.status.error(&message);
            }
        }
        self.transcript.set_prompt(&self.live_command_prompt());
    }
}
