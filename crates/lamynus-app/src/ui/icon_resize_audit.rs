// SPDX-License-Identifier: LGPL-2.1-or-later
//! Native held-audit observations for live resize; inactive in normal sessions.
use super::*;

impl MatrixApp {
    // The main title marks the utility strip. In the compact dock the
    // category list below settings marks the actual start of its icon grid.
    pub(super) fn sidebar_icon_band(&self, section: SectionId, next: SectionId) -> (f32, f32) {
        let top = self.section_rect(section.key()).map_or(0., |r| r.bottom());
        let bottom = self.section_rect(next.key()).map_or(0., |r| r.top());
        let Some(start) = self.main_category_rects.values().map(|r| r.top()).reduce(f32::min) else {
            return (top, bottom);
        };
        let info = self.section_rect(SectionId::InfoSettings.key());
        let layers = self.section_rect(SectionId::Layers.key());
        if let (Some(info), Some(layers)) = (info, layers)
            && start > info.bottom() && start < layers.top()
        {
            match section {
                SectionId::MainMenu => return (start, layers.top()),
                SectionId::InfoSettings => return (top, start),
                _ => {}
            }
        }
        (top, bottom)
    }

    pub(super) fn audit_icon_resize(&self, ctx: &egui::Context) {
        let Some(audit) = self.audit.as_ref().filter(|a| a.hold && a.receipt_written) else {
            return;
        };
        let directory = &audit.directory;
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    let pixels: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    let _ = image::save_buffer(
                        directory.join(format!("resize-{}x{}.png", image.size[0], image.size[1])),
                        &pixels,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    );
                }
            }
        });
        let window = ctx.content_rect().size();
        let path = directory.join(format!("resize-{:.0}x{:.0}.json", window.x, window.y));
        if path.exists() {
            return;
        }
        let slots = |section: SectionId, next: SectionId| {
            let (top, bottom) = self.sidebar_icon_band(section, next);
            self.rail_icon_rects
                .iter()
                .filter(|r| r.top() >= top && r.bottom() <= bottom)
                .map(|r| [r.left(), r.top(), r.width(), r.height()])
                .collect::<Vec<_>>()
        };
        let receipt = serde_json::json!({
            "window_points": [window.x, window.y],
            "pixels_per_point": ctx.pixels_per_point(),
            "screen_icon_scale": self.screen_icon_scale,
            "toolbar_slot_pt": self.toolbar_icon_edge,
            "main": slots(SectionId::MainMenu, SectionId::IconHistory),
            "display": slots(SectionId::Display, SectionId::Snaps),
            "snaps": slots(SectionId::Snaps, SectionId::InfoSettings),
            "info": slots(SectionId::InfoSettings, SectionId::Layers),
            "dock": self.dock_receipt(ctx),
        });
        if let Ok(bytes) = serde_json::to_vec_pretty(&receipt) {
            let _ = std::fs::write(path, bytes);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
    }
}
