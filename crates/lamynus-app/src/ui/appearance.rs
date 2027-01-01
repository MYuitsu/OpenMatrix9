// SPDX-License-Identifier: LGPL-2.1-or-later
//! UI-only style overrides. Regions follow the panel when it is moved.
use super::{options, theme, typography};
use crate::dock_layout::SectionId;
use eframe::egui::{self, Color32, FontFamily, FontId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub(super) enum Region {
    #[default]
    Menu,
    History,
    Input,
    Tabs,
    Main,
    Shortcuts,
    Recent,
    Display,
    Snaps,
    Info,
    Layers,
    Projects,
    Tools,
    Left,
    Right,
    Status,
}

impl Region {
    const ALL: [(Self, &'static str); 16] = [
        (Self::Menu, "Menu bar"),
        (Self::History, "Command history"),
        (Self::Input, "Command input"),
        (Self::Tabs, "Menu tabs"),
        (Self::Main, "Main menu"),
        (Self::Shortcuts, "Shortcuts · F6"),
        (Self::Recent, "Icon history"),
        (Self::Display, "Display"),
        (Self::Snaps, "Snaps"),
        (Self::Info, "Info & Settings"),
        (Self::Layers, "Layers"),
        (Self::Projects, "Projects"),
        (Self::Tools, "Builders & tools"),
        (Self::Left, "Left dock"),
        (Self::Right, "Right dock"),
        (Self::Status, "Status bar"),
    ];
    pub(super) fn section(id: SectionId) -> Self {
        match id {
            SectionId::MainMenu => Self::Main,
            SectionId::IconHistory => Self::Recent,
            SectionId::Display => Self::Display,
            SectionId::Snaps => Self::Snaps,
            SectionId::InfoSettings => Self::Info,
            SectionId::Layers => Self::Layers,
            SectionId::Projects => Self::Projects,
            SectionId::BuilderSlot | SectionId::Tool(_) => Self::Tools,
        }
    }
    fn base(self) -> (Color32, Color32) {
        let bg = match self {
            Self::Menu | Self::Input => theme::HEADER,
            Self::Tabs => Color32::from_rgb(19, 27, 36),
            Self::Main => theme::COMMANDS.background,
            Self::Shortcuts => theme::SHORTCUTS.background,
            Self::Snaps => theme::SNAPS.background,
            Self::Info => theme::INFO.background,
            Self::Projects | Self::Tools => theme::BODY,
            Self::Status => theme::STATUS,
            _ => theme::DOCK,
        };
        (
            bg,
            if matches!(self, Self::History | Self::Input) {
                theme::TITLE
            } else {
                theme::INK
            },
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum Face {
    #[default]
    Original,
    Sans,
    Semibold,
    Mono,
    Arial,
    Tahoma,
    Georgia,
    Verdana,
}

impl Face {
    const ALL: [(Self, &'static str); 8] = [
        (Self::Original, "Original"),
        (Self::Sans, "Segoe UI / Sans"),
        (Self::Semibold, "Segoe UI Semibold"),
        (Self::Mono, "Consolas / Mono"),
        (Self::Arial, "Arial"),
        (Self::Tahoma, "Tahoma"),
        (Self::Georgia, "Georgia"),
        (Self::Verdana, "Verdana"),
    ];
    fn label(self) -> &'static str {
        Self::ALL.iter().find(|v| v.0 == self).unwrap().1
    }
    fn family(self, ctx: &egui::Context) -> Option<FontFamily> {
        match self {
            Self::Original => None,
            Self::Sans => Some(FontFamily::Proportional),
            Self::Mono => Some(FontFamily::Monospace),
            Self::Semibold => Some(typography::semibold(ctx, 12.).family),
            _ => {
                let family = FontFamily::Name(self.label().into());
                ctx.fonts_mut(|f| f.definitions().families.contains_key(&family))
                    .then_some(family)
            }
        }
    }
}

type Rgb = [u8; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Paint {
    background: Option<Rgb>,
    text: Option<Rgb>,
    face: Face,
}

fn color([r, g, b]: Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn contrast(a: Color32, b: Color32) -> f32 {
    let luminance = |c: Color32| {
        let rgb = egui::Rgba::from(c);
        0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b() + 0.05
    };
    let (a, b) = (luminance(a), luminance(b));
    a.max(b) / a.min(b)
}

impl Paint {
    pub(super) fn bg(self, default: Color32) -> Color32 {
        self.background.map_or(default, color)
    }
    pub(super) fn ink(self, default: Color32) -> Color32 {
        if let Some(rgb) = self.text {
            return color(rgb);
        }
        if let Some(rgb) = self.background {
            let bg = color(rgb);
            if contrast(bg, default) < 4.5 {
                return if contrast(bg, Color32::BLACK) > 4.5 {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                };
            }
        }
        default
    }
    pub(super) fn tone(self, default: Color32, amount: f32) -> Color32 {
        self.background.map_or(default, |c| {
            color(c).lerp_to_gamma(self.ink(theme::INK), amount)
        })
    }
    pub(super) fn band(self, base: theme::MenuBand) -> theme::MenuBand {
        theme::MenuBand {
            background: self.bg(base.background),
            header: self.tone(base.header, 0.09),
            tile: self.tone(base.tile, 0.055),
            edge: self.tone(base.edge, 0.28),
        }
    }
    pub(super) fn font(self, ui: &egui::Ui, mut font: FontId) -> FontId {
        if let Some(family) = self.face.family(ui.ctx()) {
            font.family = family;
        }
        font
    }
    pub(super) fn apply(self, ui: &mut egui::Ui) {
        if self == Self::default() {
            return;
        }
        if let Some(family) = self.face.family(ui.ctx()) {
            for font in ui.style_mut().text_styles.values_mut() {
                font.family = family.clone();
            }
        }
        let v = ui.visuals_mut();
        let ink = self.ink(v.text_color());
        v.override_text_color = Some(ink);
        if self.background.is_none() {
            return;
        }
        v.panel_fill = self.bg(v.panel_fill);
        v.window_fill = v.panel_fill;
        v.extreme_bg_color = v.panel_fill;
        v.weak_text_color = Some(v.panel_fill.lerp_to_gamma(ink, 0.78));
        v.selection.bg_fill = self.tone(theme::SELECTED, 0.24);
        for (widget, amount) in [
            (&mut v.widgets.noninteractive, 0.04),
            (&mut v.widgets.inactive, 0.07),
            (&mut v.widgets.hovered, 0.16),
            (&mut v.widgets.active, 0.23),
            (&mut v.widgets.open, 0.21),
        ] {
            widget.bg_fill = v.panel_fill.lerp_to_gamma(ink, amount);
            widget.weak_bg_fill = widget.bg_fill;
            widget.bg_stroke.color = v.panel_fill.lerp_to_gamma(ink, 0.3);
            widget.fg_stroke.color = ink;
        }
    }
}

type Regions = BTreeMap<Region, Paint>;
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Appearance {
    #[serde(default)]
    pub(super) scheme: Option<theme::Scheme>,
    regions: Regions,
    profiles: BTreeMap<String, Profile>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Profile {
    #[serde(default)]
    scheme: Option<theme::Scheme>,
    regions: Regions,
    viewport: Option<Rgb>,
}

#[derive(Clone, Default)]
pub(super) struct Editor {
    region: Region,
    name: String,
}

const MAX_PROFILES: usize = 24;
impl Appearance {
    pub(super) fn new_workspace() -> Self {
        let mut appearance = Self::default();
        let palette = theme::Scheme::Indigo.palette();
        for (region, (background, text)) in [
            (Region::Display, palette.display),
            (Region::Snaps, palette.snaps),
            (Region::Info, palette.info),
            (Region::Main, palette.main),
            (Region::Shortcuts, palette.shortcuts),
        ] {
            let paint = appearance.regions.entry(region).or_default();
            paint.background = Some([background.r(), background.g(), background.b()]);
            paint.text = Some([text.r(), text.g(), text.b()]);
        }
        appearance
    }

    pub(super) fn apply_scheme(&mut self, scheme: theme::Scheme, viewport: &mut Option<Rgb>) {
        let palette = scheme.palette();
        let rgb = |c: Color32| [c.r(), c.g(), c.b()];
        *viewport = Some(rgb(palette.app));
        self.scheme = Some(scheme);
        for (region, _) in Region::ALL {
            let (background, text) = match region {
                Region::History | Region::Status => (palette.command, palette.ink),
                Region::Input => (
                    palette.command.lerp_to_gamma(palette.accent, 0.12),
                    palette.accent,
                ),
                Region::Menu | Region::Projects | Region::Layers | Region::Tools => {
                    (palette.menu, palette.ink)
                }
                Region::Left | Region::Right => (palette.app, palette.ink),
                Region::Main => palette.main,
                Region::Display => palette.display,
                Region::Snaps => palette.snaps,
                Region::Info => palette.info,
                Region::Shortcuts => palette.shortcuts,
                Region::Recent | Region::Tabs => (palette.command, palette.ink),
            };
            let paint = self.regions.entry(region).or_default();
            paint.background = Some(rgb(background));
            paint.text = (!matches!(region, Region::Left | Region::Right)).then_some(rgb(text));
        }
    }

    pub(super) fn get(&self, r: Region) -> Paint {
        self.regions.get(&r).copied().unwrap_or_default()
    }
    pub(super) fn valid(&self) -> bool {
        self.profiles.len() <= MAX_PROFILES && self.profiles.keys().all(|s| valid_name(s))
    }
    fn store(&mut self, name: &str, viewport: Option<Rgb>) -> bool {
        if !valid_name(name)
            || (self.profiles.len() >= MAX_PROFILES && !self.profiles.contains_key(name))
        {
            return false;
        }
        self.profiles.insert(
            name.to_owned(),
            Profile {
                scheme: self.scheme,
                regions: self.regions.clone(),
                viewport,
            },
        );
        true
    }
    fn restore(&mut self, name: &str, viewport: &mut Option<Rgb>) {
        if let Some(p) = self.profiles.get(name) {
            self.scheme = p.scheme;
            self.regions.clone_from(&p.regions);
            *viewport = p.viewport;
        }
    }
}
fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && s.chars().count() <= 48 && !s.chars().any(char::is_control)
}

const INKS: [(&str, Rgb); 8] = [
    ("Ivory", [255, 244, 214]),
    ("Gold", [253, 216, 128]),
    ("Silver", [204, 211, 219]),
    ("White", [255, 255, 255]),
    ("Ice", [165, 214, 255]),
    ("Mint", [155, 238, 205]),
    ("Rose", [251, 186, 193]),
    ("Charcoal", [27, 32, 40]),
];

fn swatches(
    ui: &mut egui::Ui,
    title: &str,
    choices: &[(&str, Rgb)],
    value: &mut Option<Rgb>,
    base: Color32,
) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(title);
        let [r, g, b, _] = value.map_or(base, color).to_array();
        let mut rgb = [r, g, b];
        if ui
            .color_edit_button_srgb(&mut rgb)
            .on_hover_text("Custom RGB")
            .changed()
        {
            *value = Some(rgb);
        }
        ui.monospace(format!("#{r:02X}{g:02X}{b:02X}"));
        if ui.small_button("Original").clicked() {
            *value = None;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let cols = if ui.available_width() < choices.len() as f32 * 28. {
            choices.len() / 2
        } else {
            choices.len()
        };
        let width = (ui.available_width() / cols as f32 - 4.)
            .floor()
            .clamp(23., 58.);
        for &(label, rgb) in choices {
            let active = *value == Some(rgb);
            let stroke = if active {
                egui::Stroke::new(2., theme::ACCENT)
            } else {
                egui::Stroke::new(1., Color32::from_white_alpha(70))
            };
            let response = ui
                .add_sized(
                    [width, 24.],
                    egui::Button::new("").fill(color(rgb)).stroke(stroke),
                )
                .on_hover_text(label);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, active, label)
            });
            if active {
                let ink = if contrast(color(rgb), Color32::WHITE) > 3. {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                };
                ui.painter().circle_filled(response.rect.center(), 3., ink);
            }
            if response.clicked() {
                *value = Some(rgb);
            }
        }
    });
}

pub(super) fn page(
    ui: &mut egui::Ui,
    appearance: &mut Appearance,
    editor: &mut Editor,
    viewport: &mut Option<Rgb>,
) {
    ui.strong("Sanzo Wada  ·  Three-color themes");
    ui.horizontal_wrapped(|ui| {
        let width = ((ui.available_width() - 2. * ui.spacing().item_spacing.x) / 3.)
            .floor()
            .max(118.);
        for scheme in theme::Scheme::ALL {
            let palette = scheme.palette();
            let selected = appearance.scheme == Some(scheme);
            let label = egui::RichText::new(palette.label).color(palette.ink);
            let outline = if selected {
                egui::Stroke::new(2., palette.accent)
            } else {
                egui::Stroke::new(1., palette.ink.gamma_multiply(0.46))
            };
            let button = egui::Button::new(label).fill(palette.menu).stroke(outline);
            let response = ui
                .add_sized([width, 40.], button)
                .on_hover_text("Apply to the viewport, menus and Command. Keeps current fonts.");
            let strip = response.rect.shrink(4.);
            for (i, shade) in [palette.app, palette.command, palette.accent]
                .into_iter()
                .enumerate()
            {
                let span = strip.width() / 3.;
                let start = strip.left_bottom() + egui::vec2(i as f32 * span, -5.);
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(start, egui::vec2(span, 5.)),
                    0,
                    shade,
                );
            }
            if response.clicked() {
                appearance.apply_scheme(scheme, viewport);
                editor.name.clear();
            }
        }
    });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.strong("Profile");
        let current = appearance.profiles.iter().find(|(_, p)| {
            p.scheme == appearance.scheme
                && p.regions == appearance.regions
                && p.viewport == *viewport
        });
        let mut load = None;
        egui::ComboBox::from_id_salt("appearance-profile")
            .width(138.)
            .selected_text(current.map_or("Custom", |(name, _)| name.as_str()))
            .show_ui(ui, |ui| {
                if appearance.profiles.is_empty() {
                    ui.weak("No saved profiles");
                }
                for name in appearance.profiles.keys() {
                    if ui
                        .selectable_label(current.is_some_and(|(n, _)| n == name), name)
                        .clicked()
                    {
                        load = Some(name.clone());
                    }
                }
            });
        if let Some(name) = load {
            appearance.restore(&name, viewport);
            editor.name = name;
        }
        if ui
            .button("Reset all")
            .on_hover_text("Restore original interface and viewport colors. Keeps saved profiles.")
            .clicked()
        {
            appearance.scheme = None;
            appearance.regions.clear();
            *viewport = None;
            editor.name.clear();
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut editor.name)
                .char_limit(48)
                .hint_text("Profile name")
                .desired_width(180.),
        );
        let name = editor.name.trim();
        let exists = appearance.profiles.contains_key(name);
        let full = !exists && appearance.profiles.len() >= MAX_PROFILES;
        if ui
            .add_enabled(
                valid_name(name) && !full,
                egui::Button::new(if exists {
                    "Update profile"
                } else {
                    "Save profile"
                }),
            )
            .clicked()
        {
            appearance.store(name, *viewport);
        }
        if exists && ui.button("Delete").clicked() {
            appearance.profiles.remove(name);
            editor.name.clear();
        }
        if full {
            ui.weak("24 profiles saved");
        }
    });
    ui.weak("Profiles include viewport color. Click OK to keep changes.");
    ui.separator();
    let cols = if ui.available_width() >= 484. { 4 } else { 2 };
    let width = (ui.available_width() + 8.) / cols as f32 - 8.;
    for row in Region::ALL.chunks(cols) {
        ui.horizontal(|ui| {
            for &(region, label) in row {
                let p = appearance.get(region);
                let (bg, fg) = region.base();
                let selected = editor.region == region;
                let mut button = egui::Button::new(egui::RichText::new(label).color(p.ink(fg)))
                    .fill(p.bg(bg))
                    .truncate();
                if selected {
                    button = button.stroke(egui::Stroke::new(2., theme::ACCENT));
                }
                if ui
                    .add_sized([width, 24.], button)
                    .on_hover_text(label)
                    .clicked()
                {
                    editor.region = region;
                }
            }
        });
    }
    ui.separator();
    let region = editor.region;
    let (bg, fg) = region.base();
    let mut p = appearance.get(region);
    ui.push_id(region, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.strong(Region::ALL.iter().find(|v| v.0 == region).unwrap().1);
            if ui.small_button("Reset region").clicked() {
                p = Paint::default();
            }
            if !matches!(region, Region::Left | Region::Right) {
                ui.label("Font");
                egui::ComboBox::from_id_salt("font")
                    .width(144.)
                    .selected_text(p.face.label())
                    .show_ui(ui, |ui| {
                        for (face, label) in Face::ALL {
                            if face == Face::Original || face.family(ui.ctx()).is_some() {
                                ui.selectable_value(&mut p.face, face, label);
                            }
                        }
                    });
            }
        });
        swatches(
            ui,
            "Background",
            &options::BACKGROUNDS,
            &mut p.background,
            bg,
        );
        if !matches!(region, Region::Left | Region::Right) {
            let auto = Paint { text: None, ..p }.ink(fg);
            swatches(ui, "Text", &INKS, &mut p.text, auto);
            let (bg, ink) = (p.bg(bg), p.ink(fg));
            let font = p.font(
                ui,
                if matches!(region, Region::History | Region::Input) {
                    FontId::monospace(14.)
                } else {
                    FontId::proportional(14.)
                },
            );
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.), egui::Sense::hover());
            ui.painter().rect_filled(rect, 4, bg);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Lamynus   ·   Ring Rail   Ø 18 mm",
                font,
                ink,
            );
            if contrast(bg, ink) < 4.5 {
                ui.colored_label(
                    theme::TITLE,
                    "Low contrast. Try a lighter or darker text color.",
                );
            }
        }
    });
    if p == Paint::default() {
        appearance.regions.remove(&region);
    } else {
        appearance.regions.insert(region, p);
    }
}

#[cfg(test)]
#[test]
fn appearance_profiles_switch_independent_regions_and_viewport() {
    let mut appearance = Appearance::default();
    let mut viewport = Some([40, 44, 48]);
    let menu = Paint {
        face: Face::Georgia,
        background: Some([244, 240, 220]),
        text: None,
    };
    assert_eq!(menu.ink(theme::INK), Color32::BLACK);
    appearance.regions.insert(Region::Menu, menu);
    assert!(appearance.store("Sáng", viewport));
    appearance.regions.clear();
    appearance.regions.insert(Region::Input, menu);
    assert!(appearance.store("Tối", None));
    appearance.restore("Sáng", &mut viewport);
    assert_eq!(appearance.get(Region::Menu), menu);
    assert_eq!(appearance.get(Region::Input), Paint::default());
    assert_eq!(viewport, Some([40, 44, 48]));
    appearance.restore("Tối", &mut viewport);
    assert_eq!(appearance.get(Region::Input), menu);
    assert_eq!(appearance.get(Region::Menu), Paint::default());
    assert!(viewport.is_none());
    assert!(!appearance.store("  ", None));
    for i in 2..MAX_PROFILES {
        assert!(appearance.store(&i.to_string(), None));
    }
    assert!(!appearance.store("Extra", None));
    assert!(appearance.store("Tối", Some([1, 2, 3])));
    assert!(appearance.valid());
}

#[cfg(test)]
#[test]
fn appearance_wada_contrast_and_profile_round_trip() {
    let mut settings = Appearance::default();
    settings.regions.entry(Region::Menu).or_default().face = Face::Verdana;
    let mut viewport = None;
    for scheme in theme::Scheme::ALL {
        let palette = scheme.palette();
        settings.apply_scheme(scheme, &mut viewport);
        assert_eq!(settings.get(Region::Menu).face, Face::Verdana);
        assert_eq!(settings.regions.len(), Region::ALL.len());
        assert_eq!(viewport.map(color), Some(palette.app));
        assert_eq!(
            settings.get(Region::Menu).background.map(color),
            Some(palette.menu)
        );
        assert_eq!(
            settings.get(Region::History).background.map(color),
            Some(palette.command)
        );
        assert!(contrast(palette.app, palette.ink) >= 7.);
        let landmarks = [
            (Region::Display, theme::DISPLAY),
            (Region::Snaps, theme::SNAPS),
            (Region::Info, theme::INFO),
            (Region::Main, theme::COMMANDS),
            (Region::Shortcuts, theme::SHORTCUTS),
        ];
        let mut bands = Vec::new();
        for (region, base) in landmarks {
            let paint = settings.get(region);
            let band = paint.band(base);
            assert!(contrast(band.header, paint.ink(theme::TITLE)) >= 6.);
            for other in &bands {
                let other: &theme::MenuBand = other;
                assert_ne!(band.background, other.background);
                assert_ne!(band.header, other.header);
                assert_ne!(band.edge, other.edge);
                assert_ne!(band.tile, other.tile);
            }
            bands.push(band);
        }
        for (region, _) in Region::ALL {
            let paint = settings.get(region);
            if let Some(text) = paint.text {
                let bg = color(paint.background.unwrap());
                let ink = color(text);
                assert!(contrast(bg, ink) >= 6., "{scheme:?} {region:?}");
                assert!(
                    contrast(bg.lerp_to_gamma(ink, 0.16), ink) >= 4.5,
                    "{scheme:?} {region:?} hover"
                );
            }
        }
        assert!(settings.store(palette.label, viewport));
    }
    let mut loaded: Appearance =
        serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
    for scheme in theme::Scheme::ALL {
        loaded.restore(scheme.palette().label, &mut viewport);
        assert_eq!(loaded.scheme, Some(scheme));
        assert_eq!(viewport.map(color), Some(scheme.palette().app));
    }
}
