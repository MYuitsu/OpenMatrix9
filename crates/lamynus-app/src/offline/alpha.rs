// SPDX-License-Identifier: LGPL-2.1-or-later
//! Alpha Erase operates on saved PNGs, independently of the current render.
use eframe::egui;
use lamynus_core::{Error, Result};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Dialog {
    open: bool,
    files: Vec<PathBuf>,
    input: String,
    folder: String,
    flatten: bool,
    color: [u8; 3],
    status: String,
}
fn convert(src: &Path, dst: &Path, bg: Option<[u8; 3]>) -> Result<()> {
    if [src, dst]
        .iter()
        .any(|f| !f.extension().is_some_and(|s| s.eq_ignore_ascii_case("png")))
    {
        return Err(Error::Invalid("PNG files only"));
    }
    let mut reader = image::ImageReader::open(src).map_err(|e| Error::Io(e.to_string()))?;
    reader.set_format(image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|e| Error::Io(e.to_string()))?;
    if !image.color().has_alpha() {
        return Err(Error::Invalid("PNG requires alpha"));
    }
    let mut rgb = image.to_rgb8();
    if let Some(bg) = bg {
        for (p, a) in rgb.pixels_mut().zip(image.into_rgba8().pixels()) {
            let opacity = u32::from(a[3]);
            for k in 0..3 {
                p[k] = ((u32::from(p[k]) * opacity + u32::from(bg[k]) * (255 - opacity) + 127)
                    / 255) as u8;
            }
        }
    }
    let mut bytes = std::io::Cursor::new(Vec::new());
    rgb.write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| Error::Io(e.to_string()))?;
    let mut file = std::fs::File::create_new(dst).map_err(|e| Error::Io(e.to_string()))?;
    file.write_all(bytes.get_ref())
        .map_err(|e| Error::Io(e.to_string()))
}
impl Dialog {
    pub(super) fn start(&mut self, args: &str) -> Result<()> {
        if args.trim().is_empty() {
            self.open = true;
            return Ok(());
        }
        let fields: Vec<_> = args
            .split('|')
            .map(|s| s.trim().trim_matches('"'))
            .collect();
        let bg = match &fields[..] {
            [_, _] => None,
            [_, _, color] if color.len() == 6 && color.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let v = u32::from_str_radix(color, 16).map_err(|_| Error::Invalid("RGB"))?;
                Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
            }
            _ => {
                return Err(Error::Invalid(
                    "gvAlphaErase source.png | output.png [| RRGGBB]",
                ));
            }
        };
        convert(Path::new(fields[0]), Path::new(fields[1]), bg)
    }
    pub(super) fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        crate::ui::theme::editor_window(ctx, "lamynus-alpha-erase", "Alpha Erase")
            .open(&mut self.open)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label("Files to fix · PNG with alpha");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.input);
                    if ui.button("+").clicked() && !self.input.trim().is_empty() {
                        self.files
                            .push(PathBuf::from(self.input.trim().trim_matches('"')));
                        self.input.clear();
                    }
                });
                self.files.retain(|file| {
                    ui.horizontal(|ui| {
                        ui.label(file.display().to_string());
                        !ui.button("−").clicked()
                    })
                    .inner
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.flatten, false, "Remove");
                    ui.selectable_value(&mut self.flatten, true, "Flatten");
                    if self.flatten {
                        ui.color_edit_button_srgb(&mut self.color);
                    }
                });
                ui.label("Save location · existing files are preserved");
                ui.text_edit_singleline(&mut self.folder);
                if ui
                    .add_enabled(
                        !self.files.is_empty() && Path::new(&self.folder).is_dir(),
                        egui::Button::new("Run"),
                    )
                    .clicked()
                {
                    let mut errors = vec![];
                    self.files.retain(|src| {
                        let Some(name) = src.file_name() else {
                            errors.push("Missing name".to_string());
                            return true;
                        };
                        if let Err(e) = convert(
                            src,
                            &Path::new(&self.folder).join(name),
                            self.flatten.then_some(self.color),
                        ) {
                            errors.push(format!("{} — {e}", src.display()));
                            true
                        } else {
                            false
                        }
                    });
                    self.status = if errors.is_empty() {
                        "Finished".into()
                    } else {
                        errors.join("\n")
                    };
                }
                ui.label(&self.status);
            });
    }
}
