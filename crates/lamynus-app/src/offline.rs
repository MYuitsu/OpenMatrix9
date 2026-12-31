// SPDX-License-Identifier: LGPL-2.1-or-later
//! Session-local CPU studio. Snapshot the displayed meshes before starting a worker.
mod alpha;
mod trace;
use crate::{session::Controller, viewport_capture};
use eframe::egui;
use glam::DVec3 as V;
use lamynus_core::{Error, Result, transaction::Cancellation};
use std::{path::Path, sync::mpsc};

const ALPHA: &str = "gvAlphaErase";
const EDIT: &str = "BuilderRenderEditor";
const FOUR: &str = "BuilderFourViewCapture";
const SAVE: &str = "RenderSaveRenderWindowAs";
const AIM: &str = "RenderSetSpotLighttoView";
const ENGINE: &str = "RenderSetRenderer";
const LIGHTS: [(&str, &str); 5] = [
    ("RenderCreateSpotlight", "Spot"),
    ("RenderCreatePointLight", "Point"),
    ("RenderCreateDirectionalLight", "Directional"),
    ("RenderCreateRectangularLight", "Rectangle"),
    ("RenderCreateLinearLight", "Linear"),
];

pub(crate) fn command(s: &str) -> Option<&'static str> {
    if s.eq_ignore_ascii_case("Render") {
        return Some(EDIT);
    }
    if s.eq_ignore_ascii_case("SaveRenderWindowAs") {
        return Some(SAVE);
    }
    [EDIT, FOUR, SAVE, AIM, ENGINE, ALPHA]
        .into_iter()
        .chain(LIGHTS.map(|x| x.0))
        .find(|id| {
            id.eq_ignore_ascii_case(s)
                || (s.starts_with("LAMYNUS-RENDER-") && crate::icons::feature_for(id) == Some(s))
        })
}
#[derive(Clone)]
struct Light {
    kind: &'static str,
    position: V,
    power: f64,
}
#[derive(Clone)]
struct Options {
    metal: V,
    lights: Vec<Light>,
    ior: f64,
    exposure: f64,
    size: [u32; 2],
    four: bool,
    views: [(V, V); 4],
    draft: bool,
}
impl Default for Options {
    fn default() -> Self {
        let (s, c) = 15f64.to_radians().sin_cos();
        Self {
            metal: V::splat(0.96),
            lights: vec![],
            ior: 2.42,
            exposure: 1.,
            size: [800, 800],
            four: false,
            views: [(V::new(0., s, -c), V::Y); 4],
            draft: false,
        }
    }
}
struct Frame {
    size: [u32; 2],
    pixels: Vec<u8>,
    texture: Option<egui::TextureHandle>,
}
impl Frame {
    fn save(&self, path: &Path) -> Result<()> {
        viewport_capture::save(
            path,
            self.size,
            self.pixels.clone(),
            false,
            &Cancellation::default(),
        )
    }
}
struct Job {
    rx: mpsc::Receiver<Result<Frame>>,
    cancel: Cancellation,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
#[derive(Default)]
pub(crate) struct Studio {
    alpha: alpha::Dialog,
    options: Options,
    open: bool,
    picker: bool,
    status: String,
    image: Option<Frame>,
    job: Option<Job>,
}
fn camera(c: &lamynus_scene::camera::Camera) -> (V, V) {
    (
        (V::from_array(c.target) - V::from_array(c.eye)).normalize(),
        V::from_array(c.up).normalize(),
    )
}
impl Controller {
    fn render_scene(&mut self, path: Option<&Path>) -> Result<()> {
        let mut opts = self.offline.options.clone();
        if opts.four {
            let views = self.view_cameras();
            if views.len() != 4 {
                return Err(Error::Missing("four workspace views"));
            }
            for (slot, (_, cam, _)) in opts.views.iter_mut().zip(views) {
                *slot = camera(&cam);
            }
        }
        let model = trace::Model::capture(self)?;
        let cancel = Cancellation::default();
        let token = cancel.clone();
        let task = move || {
            model.render(&opts, &token).map(|pixels| Frame {
                size: opts.size,
                pixels,
                texture: None,
            })
        };
        if let Some(path) = path {
            let image = task()?;
            image.save(path)?;
            self.offline.image = Some(image);
        } else {
            let (tx, rx) = mpsc::channel();
            std::thread::Builder::new()
                .name("lamynus-studio".into())
                .spawn(move || {
                    let _ = tx.send(task());
                })
                .map_err(|e| Error::Io(e.to_string()))?;
            self.offline.job = Some(Job { rx, cancel });
        }
        Ok(())
    }
    pub(crate) fn studio_action(&mut self, id: &str, args: &str) -> Result<()> {
        if self.is_running() || self.offline.job.is_some() {
            return Err(Error::Busy);
        }
        if id == ALPHA {
            return self.offline.alpha.start(args);
        }
        let args = args.trim().trim_matches('"');
        let path = (!args.is_empty()).then(|| Path::new(args));
        if let Some(path) = path {
            if !matches!(id, EDIT | FOUR | SAVE) {
                return Err(Error::Invalid("render options"));
            }
            viewport_capture::format(path)?;
            if path.try_exists().map_err(|e| Error::Io(e.to_string()))? {
                return Err(Error::Invalid("render file exists"));
            }
        }
        let studio = &mut self.offline;
        studio.status.clear();
        match id {
            EDIT | FOUR => {
                studio.options.four = id == FOUR;
                if path.is_some() {
                    return self.render_scene(path);
                }
            }
            SAVE => {
                let image = studio
                    .image
                    .as_ref()
                    .ok_or(Error::Missing("render image"))?;
                if let Some(path) = path {
                    return image.save(path);
                }
                studio.picker = true;
            }
            AIM => {
                let active = self
                    .view_cameras()
                    .into_iter()
                    .find(|v| v.0 == self.active_view_title())
                    .ok_or(Error::Missing("active view"))?;
                let light = self
                    .offline
                    .options
                    .lights
                    .iter_mut()
                    .rev()
                    .find(|l| l.kind == "Spot")
                    .ok_or(Error::Missing("spotlight"))?;
                light.position = -camera(&active.1).0 * 1.5;
            }
            ENGINE => {}
            _ => {
                let (_, kind) = LIGHTS
                    .into_iter()
                    .find(|l| l.0 == id)
                    .ok_or(Error::Invalid("studio command"))?;
                if studio.options.lights.len() >= 16 {
                    return Err(Error::Budget("studio lights"));
                }
                studio.options.lights.push(Light {
                    kind,
                    position: V::new(-0.7, -0.6, 1.),
                    power: 1.,
                });
            }
        }
        self.offline.open = true;
        Ok(())
    }
    pub(crate) fn studio_picker(&mut self, frame: &eframe::Frame) {
        if !std::mem::take(&mut self.offline.picker) {
            return;
        }
        let result =
            crate::native_picker::pick_view_image(frame, self.active_file_path(), &mut false)
                .and_then(|path| {
                    if let Some(path) = path {
                        self.offline
                            .image
                            .as_ref()
                            .ok_or(Error::Missing("render image"))?
                            .save(&path)
                    } else {
                        Ok(())
                    }
                });
        if let Err(e) = result {
            self.offline.status = e.to_string();
        }
    }
}

pub(crate) fn show(c: &mut Controller, ctx: &egui::Context) {
    let s = &mut c.offline;
    s.alpha.show(ctx);
    if !s.open {
        return;
    }
    if let Some(job) = &s.job {
        match job.rx.try_recv() {
            Ok(result) => {
                match result {
                    Ok(image) => s.image = Some(image),
                    Err(e) => s.status = e.to_string(),
                }
                s.job = None;
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(80))
            }
            Err(_) => {
                s.status = "Render worker stopped".into();
                s.job = None;
            }
        }
    }
    let mut render = false;
    crate::ui::theme::editor_window(ctx, "lamynus-cpu-render-editor", "Render Editor · Lamynus CPU")
        .open(&mut s.open)
        .resizable(true)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.add_enabled_ui(s.job.is_none(), |ui| {
                let o = &mut s.options;
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut o.draft, true, "Draft");
                    ui.selectable_value(&mut o.draft, false, "Studio");
                    ui.checkbox(&mut o.four, "Four views");
                });
                ui.horizontal(|ui| {
                    ui.label("Pixels");
                    for v in &mut o.size {
                        ui.add(egui::DragValue::new(v).range(64..=2048));
                        if o.four {
                            *v &= !1;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Metal");
                    ui.selectable_value(&mut o.metal, V::splat(0.96), "White");
                    ui.selectable_value(&mut o.metal, V::new(1., 0.69, 0.24), "Gold");
                    ui.selectable_value(&mut o.metal, V::new(1., 0.55, 0.41), "Rose");
                });
                ui.add(egui::Slider::new(&mut o.ior, 1.0..=3.0).text("Gem IOR"));
                ui.add(egui::Slider::new(&mut o.exposure, 0.25..=2.).text("Exposure"));
                o.lights.retain_mut(|l| {
                    ui.horizontal(|ui| {
                        ui.label(l.kind);
                        for v in l.position.as_mut() {
                            ui.add(egui::DragValue::new(v).range(-5.0..=5.).speed(0.01));
                        }
                        ui.add(
                            egui::DragValue::new(&mut l.power)
                                .range(0.0..=20.)
                                .speed(0.01)
                                .prefix("Power "),
                        );
                        !ui.button("Remove").clicked()
                    })
                    .inner
                });
            });
            ui.horizontal(|ui| {
                if s.job.is_some() {
                    ui.spinner();
                    if ui.button("Cancel").clicked() {
                        s.job = None;
                    }
                } else {
                    render = ui.button("Render").clicked();
                    if ui
                        .add_enabled(s.image.is_some(), egui::Button::new("Save as…"))
                        .clicked()
                    {
                        s.picker = true;
                    }
                }
            });
            if !s.status.is_empty() {
                ui.label(&s.status);
            }
            if let Some(img) = &mut s.image {
                let texture = img.texture.get_or_insert_with(|| {
                    ctx.load_texture(
                        "Lamynus render",
                        egui::ColorImage::from_rgba_unmultiplied(
                            img.size.map(|v| v as usize),
                            &img.pixels,
                        ),
                        Default::default(),
                    )
                });
                ui.add(egui::Image::new(&*texture).max_size(egui::vec2(520., 480.)));
            }
        });
    if !s.open {
        s.job = None;
    }
    if render && let Err(e) = c.render_scene(None) {
        c.offline.status = e.to_string();
    }
}
