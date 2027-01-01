// SPDX-License-Identifier: LGPL-2.1-or-later
//! Shared palette for egui panels, dialogs, anchored menus and their detached children.
use eframe::egui::{self, Color32, FontId, Stroke};

pub(crate) fn editor_window<'a>(ctx: &egui::Context, id: &'static str, title: impl Into<egui::WidgetText>) -> egui::Window<'a> {
    egui::Window::new(title)
        .id(egui::Id::new(id))
        .frame(egui::Frame::window(&ctx.style_of(egui::Theme::Light)))
}

pub(super) const DOCK: Color32 = super::command::COMMAND_BG;
pub(super) const STATUS: Color32 = Color32::from_rgb(8, 11, 15);
pub(super) const BODY: Color32 = Color32::from_rgb(23, 51, 40);
pub(super) const HEADER: Color32 = Color32::from_rgb(0, 81, 38);
pub(super) const EDGE: Color32 = Color32::from_rgb(71, 124, 94);
pub(super) const INK: Color32 = Color32::from_rgb(255, 244, 214);
pub(super) const MUTED: Color32 = Color32::from_rgb(190, 209, 195);
pub(super) const TITLE: Color32 = Color32::from_rgb(253, 216, 128);
/// Established active marker shared by the expanded and collapsed Snap controls.
pub(super) const SNAP_ON: Color32 = Color32::from_rgb(90, 190, 245);
pub(super) const ACCENT: Color32 = Color32::from_rgb(95, 224, 184);
pub(super) const SELECTED: Color32 = Color32::from_rgb(31, 104, 75);
pub(super) const HOVER: Color32 = Color32::from_rgb(51, 91, 71);
pub(super) const ERROR: Color32 = Color32::from_rgb(255, 168, 158);
pub(super) const TOOL_FIELD: Color32 = Color32::from_rgb(13, 36, 26);
pub(super) const TOOL_TITLE_SIZE: f32 = 15.;

/// Fixed landmarks in the rail. Selection, focus and active snaps retain their
/// usual colors, independently of the section's resting background.
#[derive(Clone, Copy)]
pub(super) struct MenuBand {
    pub background: Color32,
    pub header: Color32,
    pub tile: Color32,
    pub edge: Color32,
}

pub(super) const DISPLAY: MenuBand = MenuBand {
    background: DOCK,
    header: HEADER,
    tile: BODY,
    edge: EDGE,
};
pub(super) const SNAPS: MenuBand = MenuBand {
    background: Color32::from_rgb(14, 40, 63),
    header: Color32::from_rgb(28, 74, 104),
    tile: Color32::from_rgb(25, 55, 77),
    edge: Color32::from_rgb(71, 116, 147),
};
pub(super) const INFO: MenuBand = MenuBand {
    background: Color32::from_rgb(46, 32, 61),
    header: Color32::from_rgb(78, 53, 100),
    tile: Color32::from_rgb(58, 44, 77),
    edge: Color32::from_rgb(117, 93, 144),
};
pub(super) const COMMANDS: MenuBand = MenuBand {
    background: Color32::from_rgb(8, 50, 49),
    header: Color32::from_rgb(15, 79, 74),
    tile: Color32::from_rgb(19, 64, 61),
    edge: Color32::from_rgb(61, 128, 119),
};
pub(super) const SHORTCUTS: MenuBand = MenuBand {
    background: Color32::from_rgb(56, 40, 23),
    header: Color32::from_rgb(91, 66, 33),
    tile: Color32::from_rgb(71, 53, 33),
    edge: Color32::from_rgb(144, 111, 63),
};

impl MenuBand {
    // Draw after the icon tiles, without consuming layout or pointer space.
    pub fn outline(self, ui: &egui::Ui, rect: egui::Rect) {
        ui.painter().rect_stroke(rect, 3, Stroke::new(1., self.edge), egui::StrokeKind::Inside);
    }

    pub fn style(self, ui: &egui::Ui) -> std::sync::Arc<egui::Style> {
        let mut style = ui.style().clone();
        let visuals = &mut std::sync::Arc::make_mut(&mut style).visuals;
        visuals.panel_fill = self.background;
        for widget in [&mut visuals.widgets.noninteractive, &mut visuals.widgets.inactive] {
            widget.bg_fill = self.tile;
            widget.weak_bg_fill = self.tile;
            widget.bg_stroke.color = self.edge;
        }
        style
    }
}

// Muted screen adaptations of Sanzo Wada's three-color combinations.
// The references and measured contrasts are in docs/validation/2027-01-01-wada-palettes.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Scheme {
    Indigo,
    Jade,
    Amber,
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub label: &'static str,
    pub app: Color32,
    pub menu: Color32,
    pub command: Color32,
    pub ink: Color32,
    pub accent: Color32,
    // Background and label ink. Keep the hue of each landmark stable across schemes.
    pub display: (Color32, Color32),
    pub snaps: (Color32, Color32),
    pub info: (Color32, Color32),
    pub main: (Color32, Color32),
    pub shortcuts: (Color32, Color32),
}

impl Scheme {
    pub const ALL: [Self; 3] = [Self::Indigo, Self::Jade, Self::Amber];

    pub fn palette(self) -> Palette {
        match self {
            Self::Indigo => Palette {
                label: "Indigo · 139",
                app: Color32::from_rgb(48, 57, 70),
                menu: Color32::from_rgb(33, 45, 63),
                command: Color32::from_rgb(24, 35, 52),
                ink: Color32::from_rgb(191, 203, 214),
                accent: Color32::from_rgb(169, 198, 229),
                display: (Color32::from_rgb(29, 56, 81), Color32::from_rgb(174, 214, 246)),
                snaps: (Color32::from_rgb(21, 62, 61), Color32::from_rgb(160, 223, 207)),
                info: (Color32::from_rgb(57, 41, 70), Color32::from_rgb(219, 193, 239)),
                main: (Color32::from_rgb(34, 43, 64), Color32::from_rgb(195, 205, 225)),
                shortcuts: (Color32::from_rgb(71, 51, 36), Color32::from_rgb(242, 206, 156)),
            },
            Self::Jade => Palette {
                label: "Jade · 202",
                app: Color32::from_rgb(48, 61, 64),
                menu: Color32::from_rgb(32, 53, 52),
                command: Color32::from_rgb(24, 41, 40),
                ink: Color32::from_rgb(193, 210, 203),
                accent: Color32::from_rgb(161, 216, 189),
                display: (Color32::from_rgb(33, 60, 80), Color32::from_rgb(183, 217, 236)),
                snaps: (Color32::from_rgb(23, 65, 53), Color32::from_rgb(163, 225, 190)),
                info: (Color32::from_rgb(58, 48, 68), Color32::from_rgb(223, 198, 232)),
                main: (Color32::from_rgb(32, 49, 49), Color32::from_rgb(195, 214, 206)),
                shortcuts: (Color32::from_rgb(71, 56, 32), Color32::from_rgb(239, 210, 154)),
            },
            Self::Amber => Palette {
                label: "Amber · 192",
                app: Color32::from_rgb(57, 57, 65),
                menu: Color32::from_rgb(53, 45, 45),
                command: Color32::from_rgb(37, 33, 39),
                ink: Color32::from_rgb(214, 204, 192),
                accent: Color32::from_rgb(237, 196, 142),
                display: (Color32::from_rgb(45, 57, 78), Color32::from_rgb(190, 214, 242)),
                snaps: (Color32::from_rgb(37, 62, 55), Color32::from_rgb(182, 223, 200)),
                info: (Color32::from_rgb(69, 43, 61), Color32::from_rgb(236, 192, 214)),
                main: (Color32::from_rgb(50, 43, 41), Color32::from_rgb(222, 207, 190)),
                shortcuts: (Color32::from_rgb(75, 49, 28), Color32::from_rgb(247, 205, 144)),
            },
        }
    }
}

impl Palette {
    fn apply(self, v: &mut egui::Visuals) {
        v.window_fill = self.menu;
        v.panel_fill = self.app;
        v.extreme_bg_color = self.command;
        v.override_text_color = Some(self.ink);
        v.weak_text_color = Some(self.menu.lerp_to_gamma(self.ink, 0.80));
        v.window_stroke.color = self.menu.lerp_to_gamma(self.ink, 0.30);
        v.hyperlink_color = self.accent;
        v.selection.bg_fill = self.menu.lerp_to_gamma(self.accent, 0.23);
        v.selection.stroke.color = self.accent;
        v.text_cursor.stroke.color = self.accent;
        for (widget, amount) in [
            (&mut v.widgets.noninteractive, 0.0),
            (&mut v.widgets.inactive, 0.065),
            (&mut v.widgets.hovered, 0.15),
            (&mut v.widgets.active, 0.20),
            (&mut v.widgets.open, 0.18),
        ] {
            widget.bg_fill = self.menu.lerp_to_gamma(self.accent, amount);
            widget.weak_bg_fill = widget.bg_fill;
            widget.bg_stroke.color = if amount >= 0.15 {
                self.accent
            } else {
                v.window_stroke.color
            };
            widget.fg_stroke.color = self.ink;
        }
    }
}

pub(super) fn install(ctx: &egui::Context, scheme: Option<Scheme>) {
    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.spacing.item_spacing = egui::vec2(2., 2.);
    style.spacing.button_padding = egui::vec2(3., 1.);
    style.spacing.interact_size = egui::vec2(18., 17.);
    for (key, font) in [
        (egui::TextStyle::Body, FontId::proportional(11.)),
        (egui::TextStyle::Button, FontId::proportional(11.)),
        (egui::TextStyle::Small, FontId::proportional(10.)),
        (egui::TextStyle::Monospace, FontId::monospace(12.)),
    ] {
        style.text_styles.insert(key, font);
    }
    let mut v = egui::Visuals::dark();
    v.window_fill = BODY;
    v.panel_fill = DOCK;
    v.extreme_bg_color = TOOL_FIELD;
    v.faint_bg_color = Color32::from_white_alpha(12);
    v.override_text_color = Some(INK);
    v.weak_text_color = Some(MUTED);
    v.warn_fg_color = TITLE;
    v.error_fg_color = ERROR;
    v.hyperlink_color = ACCENT;
    v.disabled_alpha = 0.62;
    v.window_corner_radius = 6.into();
    v.window_stroke = Stroke::new(1., EDGE);
    v.selection.bg_fill = SELECTED;
    v.selection.stroke = Stroke::new(1., ACCENT);
    for (widget, fill, border) in [
        (&mut v.widgets.noninteractive, BODY, EDGE),
        (&mut v.widgets.inactive, Color32::from_rgb(38, 68, 52), EDGE),
        (&mut v.widgets.hovered, HOVER, ACCENT),
        (&mut v.widgets.active, SELECTED, TITLE),
        (&mut v.widgets.open, SELECTED, ACCENT),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1., border);
        widget.fg_stroke = Stroke::new(1., INK);
        widget.corner_radius = 4.into();
    }
    v.text_options.font_hinting = true;
    v.text_options.subpixel_binning = true;
    if let Some(scheme) = scheme {
        scheme.palette().apply(&mut v);
    }
    style.visuals = v;
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.set_style_of(egui::Theme::Light, style);
}

pub(super) fn apply_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(label).color(INK).strong()).fill(SELECTED)
}

/// Readable controls for modeless tool panels in either dock and on the canvas.
pub(super) fn readable_tool_style(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    style.spacing.item_spacing = egui::vec2(5., 5.);
    style.spacing.button_padding = egui::vec2(6., 3.);
    style.spacing.interact_size.y = 23.;
    style.spacing.slider_width = 96.;
    for (key, size) in [
        (egui::TextStyle::Body, 13.),
        (egui::TextStyle::Button, 13.),
        (egui::TextStyle::Small, 12.),
        (egui::TextStyle::Monospace, 13.),
    ] {
        let font = if key == egui::TextStyle::Monospace {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        };
        style.text_styles.insert(key, font);
    }
    style.visuals.selection.bg_fill = SELECTED;
    style.visuals.selection.stroke = Stroke::new(1.5, ACCENT);
}

pub(super) fn primary_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(label).strong().color(TOOL_FIELD))
        .fill(ACCENT)
        .stroke(Stroke::new(1., ACCENT))
        .min_size(egui::vec2(66., 26.))
}

pub(super) fn modal(ctx: &egui::Context, id: egui::Id) -> egui::Modal {
    egui::Modal::new(id).frame(egui::Frame::popup(&ctx.style_of(egui::Theme::Light)))
}

pub(super) fn menu(response: &egui::Response) -> egui::Popup<'_> {
    egui::Popup::menu(response).frame(egui::Frame::popup(
        &response.ctx.style_of(egui::Theme::Light),
    ))
}
