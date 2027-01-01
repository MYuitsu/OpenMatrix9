// SPDX-License-Identifier: LGPL-2.1-or-later
//! Compact Lamynus workspace chrome. Buttons keep the shared command dispatcher;
//! decorative icon identity is separate from accepted operation availability.
use super::*;
use crate::dock_layout::MenuLayout;
use egui::{Align2, FontId, RichText};

#[cfg(test)]
const GREEN: Color32 = Color32::from_rgb(130, 180, 140);
pub(super) use super::theme::{DOCK as PANEL_BG, INK as PANEL_INK, MUTED as PANEL_MUTED};
use super::theme::{HEADER as PANEL_ALT, EDGE as PANEL_EDGE, TITLE as PANEL_TITLE, SELECTED as SELECTED_CARD};
// Catalog indices remain stable for saved palettes, scripts and keyboard actions.
// In compact mode each group fills two rows of two buttons.
const FORM: Color32 = Color32::from_rgb(82, 201, 185);
const JEWELRY: Color32 = Color32::from_rgb(231, 179, 86);
const FINISH: Color32 = Color32::from_rgb(152, 166, 234);
const CATEGORY_GROUPS: [([usize; 4], Color32); 3] = [
    ([6, 8, 9, 10], JEWELRY),    // Builder, Gems, Setting, Cutters
    ([0, 1, 2, 4], FORM),        // Curve, Surface, Solid, SubD
    ([3, 5, 7, 11], FINISH),     // Transform, Art, Tools, Render
];
const TOP_MENUS: [&str; 5] = ["File", "View", "Utilities", "Measure", "Custom"];
const TOP_ORDER: [usize; 6] = [0, 1, 3, 2, 4, TOP_MENUS.len()];
fn gem_menu_tooltip(name: &str) -> Option<&'static str> {
    match name {
        "BuilderGemProfile" => Some("Gem Profile"),
        "BuilderHalo" => Some("Halo Builder"),
        "BuilderCustomGem" => Some("Custom Gem Builder"),
        "BuilderTaperBagBetweenTwoCurves" => Some("Tapered Baguette Between Two Curves"),
        "BuilderGemBetweenTwoCurves" => Some("Gems Between 2 Curves"),
        "BuilderClusterBuilderOld" => Some("Cluster Builder"),
        "BuilderGemReporter" => Some("Gem Reporter"),
        "BuilderPaveDialog" => Some("Auto Pavé Builder"),
        "BuilderPaveBuilder" => Some("Pavé Builder"),
        "BuilderPaveAzureBuilder" => Some("Pavé Azure Builder"),
        "BuilderPaveProngBuilder" => Some("Pavé Prong Builder"),
        "BuilderGemSprings" => Some("Gem Springs"),
        "OthersSaveStyle" => Some("Save Styles"),
        "OthersLoadStyle" => Some("Load Styles"),
        "BuilderPaveSphere" => Some("Pavé Sphere"),
        "BuilderGemUpdate" => Some("Gem Update"),
        "BuilderGemCutter" => Some("Gem Cutter"),
        "BuilderGemCutterLibrary" => Some("Gem Cutter Library"),
        "BuilderChannelBuilder" => Some("Channel Builder"),
        "BuilderMicroProngCutter" => Some("Micro Prong Cutter"),
        "BuilderBrightCutChannel" => Some("Bright Cut Channel"),
        "BuilderBrightCutter" => Some("Bright Cutter"),
        "BuilderBezelCutter" => Some("Scallop Bezel Cutter"),
        "OthersCuttoFingerRail" => Some("Cut to Finger Rail"),
        "BuilderPlaneandCubeCutters" => Some("Plane & Cube Cutters"),
        "BuilderQuadFlip" => Some("Quad Flip"),
        "BuilderBooleanBuilder" => Some("Boolean Builder"),
        "BuilderHead" => Some("Head Builder"),
        "BuilderBezel" => Some("Bezel Builder"),
        "BuilderPullToRail" => Some("Pull Object to Rail"),
        "BuilderProngAdder" => Some("Prong Builder"),
        "BuilderProngEditor" => Some("Prong Editor"),
        "BuilderProngOnSurface" => Some("Prong on Surface"),
        "BuilderBeadOnSurface" => Some("Bead on Surface"),
        "BuilderMetalPiece" => Some("Metal from Gems"),
        "BuilderBeadOnCrv" => Some("Bead on Curve"),
        "BuilderChannelBorderCurve" => Some("Channel Border Curve"),
        _ => None,
    }
}
const CATEGORIES: [&str; 12] = [
    "Curve",
    "Surface",
    "Solid",
    "Transform",
    "SubD",
    "Art",
    "Builder",
    "Tools",
    "Gems",
    "Setting",
    "Cutters",
    "Render",
];

// Only the painted label changes. Tooltips, palette keys and command IDs stay intact.
fn compact_category_label(label: &str) -> &str {
    match label {
        "Builder" => "Build",
        "Setting" => "Set",
        "Cutters" => "Cut",
        "Surface" => "Surf",
        "Transform" => "Trans",
        "Render" => "Rend",
        "Dựng mẫu" => "Dựng",
        "Dao cắt" => "Cắt",
        "Đường cong" => "Cong",
        "Bề mặt" => "Mặt",
        "Biến đổi" => "Đổi",
        "Công cụ" => "C.cụ",
        "Kết xuất" => "Xuất",
        _ => label,
    }
}

fn category_caption<'a>(
    painter: &egui::Painter, label: &'a str, font: &mut FontId, width: f32, compact: bool,
) -> &'a str {
    let measure = |s: &str| painter.layout_no_wrap(s.to_owned(), font.clone(), PANEL_INK).size().x;
    let mut measured = measure(label);
    if measured <= width {
        return label;
    }
    let caption = if compact { compact_category_label(label) } else { label };
    if caption != label {
        measured = measure(caption);
    }
    font.size *= (width / measured.max(1.)).clamp(if compact { 0.6 } else { 0.8 }, 1.);
    caption
}

#[cfg(test)]
const TABS: [&str; 21] = [
    "Standard",
    "CPlanes",
    "Set View",
    "Display",
    "Select",
    "Viewport Layout",
    "Visibility",
    "Transform",
    "Curve Tools",
    "Surface Tools",
    "Solid Tools",
    "Mesh Tools",
    "Render Tools",
    "Drafting",
    "SubD",
    "New in V5",
    "Emboss",
    "Sculpt",
    "Tools",
    "Settings",
    "Top 11",
];

#[derive(Clone, Copy)]
pub(super) enum ProfileEditor { Create, Rename, Duplicate }

impl ProfileEditor {
    fn title(self) -> &'static str {
        match self { Self::Create => "Create profile", Self::Rename => "Rename profile", Self::Duplicate => "Duplicate profile" }
    }
}

impl MatrixApp {
    pub(super) fn configure_style(&mut self, ctx: &egui::Context) {
        let scheme = self.options.preview_appearance().scheme;
        if !self.style_ready {
            super::typography::configure_fonts(ctx);
        }
        if !self.style_ready || scheme != self.installed_scheme {
            theme::install(ctx, scheme);
            self.style_ready = true;
            self.installed_scheme = scheme;
        }
    }
    pub(super) fn menu_ui(&mut self, ui: &mut egui::Ui) {
        let menu_paint = self.options.paint(Region::Menu);
        menu_paint.apply(ui);
        self.menu_rects.clear();
        egui::MenuBar::new().ui(ui, |ui| {
            for name in [
                "File",
                "Edit",
                "View",
                "Curve",
                "Surface",
                "Solid",
                "Mesh",
                "Dimension",
                "Transform",
                "Tools",
                "Analyze",
                "Render",
                "Help",
            ] {
                let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
                let top_label = self.controller.tr().menu(name);
                let menu=ui.menu_button(top_label, |ui| match name {
                    "Dimension"=>{
                        for (label,feature) in ["Horizontal Dimension","Vertical Dimension","Angle Dimension","Rotated Dimension","Aligned Dimension","Diameter Dimension","Radial Dimension","Leader","Text Block","Edit Dimension","Edit Text","Dimension Options","Recenter Dimension Text"].into_iter().zip(crate::session::annotation::FEATURES){
                            if ui.button(label).clicked(){self.invoke(feature,InvocationOrigin::Menu);ui.close();}
                        }
                    }
                    "Analyze" => {
                        for (label,feature) in [("Area",crate::session::measure::AREA),("Volume",crate::session::measure::VOLUME),("Object Summary",crate::session::measure::OBJECT_SUMMARY)] {
                            if ui.button(label).clicked(){self.invoke(feature,InvocationOrigin::Menu);ui.close();}
                        }
                    }
                    "Tools" => {
                        // Super Select (LAMYNUS-L3-03-14-006): typed filters, the manual's tool.
                        for (label, key, filter) in [
                            ("Super Select: Gems", "super-gems", crate::superselect::SelectFilter::Gems),
                            ("Super Select: Bad geometry", "super-bad", crate::superselect::SelectFilter::BadGeometry),
                            ("Super Select: Open surfaces", "super-open", crate::superselect::SelectFilter::OpenGeometry),
                        ] {
                            let response = ui.button(label);
                            self.menu_rects.insert(key, response.rect);
                            if response.clicked() {
                                let count = self.controller.apply_superselect(filter);
                                self.status.info(&format!("{label}: {count} selected"));
                                self.focus_cmd = true;
                                ui.close();
                            }
                        }
                        ui.separator();
                        let has_host = self.controller.addon_host().is_some();
                        if ui
                            .add_enabled(
                                has_host,
                                egui::Button::new(if vi { "Tiện ích bổ sung…" } else { "Add-ons…" }),
                            )
                            .on_hover_text(if vi {
                                "Cài đặt, bật và tuỳ chỉnh các tiện ích Lamynus"
                            } else {
                                "Install, enable and configure Lamynus add-ons"
                            })
                            .clicked()
                        {
                            self.addons_ui.open = true;
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                has_host,
                                egui::Button::new(if vi {
                                    "Cài tiện ích từ máy…"
                                } else {
                                    "Install Add-on from Disk…"
                                }),
                            )
                            .on_hover_text(if vi {
                                "Chọn tệp .zip tiện ích Lamynus (hoặc kéo thả vào cửa sổ)"
                            } else {
                                "Choose a Lamynus add-on .zip (or drag it onto the window)"
                            })
                            .clicked()
                        {
                            self.addons_ui.install_request = true;
                            ui.close();
                        }
                        // Four Rail Profile (LAMYNUS-TOOLS-004): tag profiles with the
                        // four selected rails so Sweep 4 can resolve them later.
                        if ui
                            .button(if vi { "Mặt cắt 4 ray" } else { "Four Rail Profile" })
                            .clicked()
                        {
                            self.invoke("LAMYNUS-TOOLS-004", InvocationOrigin::Menu);
                            ui.close();
                        }
                        if ui
                            .button(if vi {
                                "Báo cáo kiểm tra vật"
                            } else {
                                "Object Health Report"
                            })
                            .clicked()
                        {
                            let summary = self.controller.health_summary();
                            self.status.info(&summary);
                            ui.close();
                        }
                        if ui
                            .button(if vi { "Chọn vật lỗi" } else { "Select Bad Objects" })
                            .clicked()
                        {
                            match self.controller.select_bad_objects() {
                                Ok(count) => self.status.info(&format!("{count} bad objects selected")),
                                Err(error) => self.status.error(&error.to_string()),
                            };
                            ui.close();
                        }
                        if ui
                            .button(if vi { "Tìm cạnh hở" } else { "Detect Naked Edges" })
                            .clicked()
                        {
                            match self.controller.select_naked_edges() {
                                Ok(count) => self.status.info(&format!("{count} open objects selected")),
                                Err(error) => self.status.error(&error.to_string()),
                            };
                            ui.close();
                        }
                    }
                    "File" => {
                        use crate::file_lifecycle::FileKind;
                        // Empty labels mark the same groups as the Matrix File menu.
                        let rows = [
                            ("New", "FileNew", "Ctrl+N", Some(FileKind::New), 0),
                            ("Open...", "FileOpen", "Ctrl+O", Some(FileKind::Open), 0),
                            ("Open RVOC...", "", "", None, 0),
                            ("", "", "", None, 0),
                            ("Save", "FileSave", "Ctrl+S", Some(FileKind::Save), 0),
                            ("Save As...", "FileSaveAs", "", Some(FileKind::SaveAs), 0),
                            ("", "", "", None, 0),
                            ("Save Small", "FileSaveSmall", "", Some(FileKind::Save), 7),
                            ("Save Small As...", "FileSaveSmallAs", "", Some(FileKind::SaveAs), 7),
                            ("", "", "", None, 0),
                            ("Incremental Save", "", "", None, 0),
                            ("User Library", "FileUserLibrary", "", None, 6),
                            ("User Library Add...", "FileUserLibraryAdd", "", None, 6),
                            ("Submit to CAD/CAM", "FileStullerSubmit", "", None, 6),
                            ("Export and Zip", "", "", None, 0),
                            ("Insert...", "", "Ctrl+I", None, 0),
                            ("Import...", "FileImport", "", None, 1),
                            ("Export Selected...", "FileExportSelected", "", None, 2),
                            ("Export with Origin...", "", "", None, 0),
                            ("Notes", "FileNotes", "", None, 6),
                            ("", "", "", None, 0),
                            ("Properties...", "", "", None, 5),
                            ("Print...", "FilePrint", "Ctrl+P", None, if cfg!(windows) { 6 } else { 0 }),
                            ("", "", "", None, 0),
                            ("Send...", "", "", None, 0),
                            ("Exit", "", "", None, 3),
                            ("", "", "", None, 0),
                            ("Export 3DM...", "FileExportSelected", "", None, 4),
                        ];
                        ui.set_min_width(285.);
                        let max_height = (ui.ctx().content_rect().height() - 45.).max(100.);
                        egui::ScrollArea::vertical().max_height(max_height).show(ui, |ui| {
                        for (label, icon, shortcut, kind, action) in rows {
                            if label.is_empty() { ui.separator(); continue; }
                            let enabled = kind.is_some() || action == 3 || (action != 0 && !self.controller.is_running());
                            let (rect, response) = ui.allocate_exact_size(egui::vec2(285., 29.), egui::Sense::click());
                            if enabled && response.hovered() { ui.painter().rect_filled(rect, 0., menu_paint.tone(theme::HOVER, 0.16)); }
                            if !icon.is_empty() {
                                let icon_rect = egui::Rect::from_min_size(rect.min + egui::vec2(2., 2.), egui::vec2(25., 25.));
                                self.icons.paint_with_opacity(ui, icon_rect, icon, if enabled {255} else {100});
                            }
                            let color = if enabled { menu_paint.ink(PANEL_INK) } else { menu_paint.tone(PANEL_MUTED, 0.5) };
                            ui.painter().text(rect.left_center() + egui::vec2(38., 0.), Align2::LEFT_CENTER, label, menu_paint.font(ui, FontId::proportional(11.)), color);
                            ui.painter().text(rect.right_center() - egui::vec2(8., 0.), Align2::RIGHT_CENTER, shortcut, menu_paint.font(ui, FontId::proportional(11.)), color);
                            if let Some(kind) = kind && action != 7 { self.file_menu_items.insert(kind, rect); }
                            let response = match action {
                                1 => response.on_hover_text("Import Rhino 3DM"),
                                2 => response.on_hover_text("Export selected objects as STL"),
                                4 => response.on_hover_text("Export Rhino 3DM"),
                                7 => response.on_hover_text("Native .lamx files already omit the viewport render mesh cache"),
                                _ if !enabled => response.on_hover_text("Not yet supported"),
                                _ => response,
                            };
                            if enabled && response.clicked() {
                                if let Some(kind) = kind { self.invoke(kind.feature_id(), InvocationOrigin::Menu); }
                                else { match action {
                                    1 | 6 => self.invoke(icon, InvocationOrigin::Menu),
                                    2 => self.invoke("LAMYNUS-FILE-001", InvocationOrigin::Menu),
                                    3 => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                                    4 => self.three_dm_request = Some(true),
                                    5 => self.invoke("DocumentProperties", InvocationOrigin::Menu),
                                    _ => {}
                                }}
                                ui.close();
                            }
                        }
                        });
                    }
                    "Edit" => {
                        let can_copy = !self.controller.is_running() && !self.controller.selected().is_empty();
                        for (action, enabled) in [
                            (super::clipboard::ClipboardAction::Copy, can_copy),
                            (super::clipboard::ClipboardAction::Copy3dm, can_copy),
                            (super::clipboard::ClipboardAction::Paste, !self.controller.is_running()),
                        ] {
                            if ui.add_enabled(enabled, egui::Button::new(action.menu_label())).clicked() {
                                self.clipboard_action(action);
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui
                            .add_enabled(
                                self.controller.coordinator().undo_len() > 0
                                    && !self.controller.is_running(),
                                egui::Button::new("Undo"),
                            )
                            .clicked()
                        {
                            self.request_history_ui(ui.ctx(), false);
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                self.controller.coordinator().redo_len() > 0
                                    && !self.controller.is_running(),
                                egui::Button::new("Redo"),
                            )
                            .clicked()
                        {
                            self.request_history_ui(ui.ctx(), true);
                            ui.close();
                        }
                        // The property editor (LAMYNUS-L3-03-14-007): the six editable
                        // fields for the single selected object, applied through the
                        // adapter so each toggle is one transaction.
                        let selected: Vec<_> = self.controller.selected().iter().copied().collect();
                        if selected.len() == 1 {
                            let id = selected[0];
                            let attributes = self.controller.document().entities[&id].attributes.clone();
                            ui.separator();
                            for (key, label, edit) in [
                                (
                                    "prop-visible",
                                    format!("Visible: {}", if attributes.visible { "on" } else { "off" }),
                                    crate::session::PropertyEdit::Visible(!attributes.visible),
                                ),
                                (
                                    "prop-hidden",
                                    format!("Hidden: {}", if attributes.hidden { "on" } else { "off" }),
                                    crate::session::PropertyEdit::Hidden(!attributes.hidden),
                                ),
                                (
                                    "prop-selectable",
                                    format!("Selectable: {}", if attributes.selectable { "on" } else { "off" }),
                                    crate::session::PropertyEdit::Selectable(!attributes.selectable),
                                ),
                                (
                                    "prop-locked",
                                    format!("Locked: {}", if attributes.locked { "on" } else { "off" }),
                                    crate::session::PropertyEdit::Locked(!attributes.locked),
                                ),
                                (
                                    "prop-color-red",
                                    "Colour: red".to_owned(),
                                    crate::session::PropertyEdit::Color(Some([220, 40, 40, 255])),
                                ),
                                (
                                    "prop-color-default",
                                    "Colour: layer".to_owned(),
                                    crate::session::PropertyEdit::Color(None),
                                ),
                            ] {
                                let response = ui.button(label);
                                self.menu_rects.insert(key, response.rect);
                                if response.clicked() {
                                    let outcome = self.edit_selected_property(edit);
                                    self.feedback(outcome);
                                    ui.close();
                                }
                            }
                        }
                    }
                    "Curve" => {
                        egui::ScrollArea::vertical().max_height(620.0).show(ui, |ui| {
                            for binding in crate::curve_menu::BINDINGS {
                                let response = ui.add_enabled(
                                    binding.enabled(),
                                    egui::Button::new(binding.label),
                                );
                                if !binding.enabled() {
                                    response.clone().on_hover_text(binding.disabled_reason);
                                }
                                if response.clicked() {
                                    self.invoke(binding.feature, InvocationOrigin::Menu);
                                    ui.close();
                                }
                            }
                        });
                    }
                    "View" => {
                        for id in [
                            ViewId::Perspective,
                            ViewId::ThroughFinger,
                            ViewId::SideView,
                            ViewId::LookingDown,
                        ] {
                            if ui.button(id.title()).clicked() {
                                self.activate_view(id);
                                ui.close();
                            }
                        }
                        ui.separator();
                        ui.menu_button("Layout Profiles", |ui| self.layout_profiles_menu(ui));
                        ui.menu_button("Workspace panels", |ui| {
                            for id in SectionId::ALL {
                                if id.is_reserved() { continue; }
                                let mut visible = self.dock.section(id).visible;
                                if ui.checkbox(&mut visible, id.title()).changed() {
                                    self.set_workspace_panel_visible(id, visible);
                                }
                            }
                        });
                        // Documented menu configuration commands.
                        ui.menu_button("Lamynus Menus", |ui| {
                            self.menu_layout_options(ui);
                            if ui
                                .button("Set as Default")
                                .on_hover_text("Keep this menu configuration for the next start")
                                .clicked()
                            {
                                self.set_menus_as_default();
                                ui.close();
                            }
                            if ui
                                .button("Reset Menus")
                                .on_hover_text("Return to the documented Lamynus default mode")
                                .clicked()
                            {
                                let ctx = self.current_ui_context.clone();
                                self.reset_menus(ctx.as_ref());
                                ui.close();
                            }
                            if ui
                                .button("Reload Menus")
                                .on_hover_text("Load the configuration the program opens with")
                                .clicked()
                            {
                                self.reload_menus();
                                ui.close();
                            }
                        });
                        let right_column = !self.dock.right_sections().is_empty();
                        if ui
                            .button(if right_column {
                                "Close Right Menu Column"
                            } else {
                                "Open Right Menu Column"
                            })
                            .on_hover_text("Mirror column for menus docked to the right")
                            .clicked()
                        {
                            self.toggle_right_dock();
                            ui.close();
                        }
                    }
                    "Help" => {
                        if ui
                            .button(if vi { "Trợ giúp lệnh" } else { "Command help" })
                            .clicked()
                        {
                            self.transcript.append_history(
                                "Commands: Line, Point, Undo, Redo. Enter accepts input; Esc cancels the draft. F6 opens command search.",
                            );
                            self.focus_cmd = true;
                            ui.close();
                        }
                        if ui
                            .button(if vi {
                                "Giới thiệu Lamynus"
                            } else {
                                "About Lamynus"
                            })
                            .clicked()
                        {
                            self.transcript.append_history(concat!("Lamynus ", env!("CARGO_PKG_VERSION"), " — standalone modeling workspace."));
                            self.focus_cmd = true;
                            ui.close();
                        }
                    }
                    _ => {
                        egui::ScrollArea::vertical()
                            .max_height(480.)
                            .show(ui, |ui| {
                                let items: Vec<_> = self
                                    .features
                                    .iter()
                                    .filter(|f| feature_category(f) == name)
                                    .cloned()
                                    .collect();
                                for f in items {
                                    let available = self.controller.is_available(&f.id);
                                    if ui
                                        .add_enabled(available, egui::Button::new(&f.name))
                                        .on_hover_text(if available {
                                            f.id.clone()
                                        } else {
                                            format!("{}: operation unavailable", f.id)
                                        })
                                        .clicked()
                                    {
                                        self.invoke(&f.id, InvocationOrigin::Menu);
                                        ui.close();
                                    }
                                }
                            });
                    }
                });
                if name=="File" {self.file_menu_rect=Some(menu.response.rect);}
                self.menu_rects.insert(name, menu.response.rect);
            }
        });
    }
    fn layout_profiles_menu(&mut self, ui: &mut egui::Ui) {
        use crate::layout_profiles::ProfileAction;
        let names: Vec<_> = self.layout_profiles.layouts.keys().cloned().collect();
        let mut action = None;
        for name in &names {
            if ui.selectable_label(name == &self.layout_profiles.active, name).clicked() {
                action = Some(ProfileAction::Switch(name));
            }
        }
        ui.separator();
        for edit in [ProfileEditor::Create, ProfileEditor::Rename, ProfileEditor::Duplicate] {
            if ui.button(edit.title()).clicked() {
                self.profile_name_input.clear();
                self.profile_editor = Some(edit);
                ui.close();
            }
        }
        ui.menu_button("Startup profile", |ui| {
            for name in &names {
                if ui.selectable_label(name == &self.layout_profiles.startup, name).clicked() {
                    action = Some(ProfileAction::Startup(name));
                }
            }
        });
        if ui.button("Reset Layout").clicked() { action = Some(ProfileAction::Reset); }
        if let Some(action) = action {
            match self.edit_layout_profile(action) {
                Ok(()) => { self.profile_name_input.clear(); ui.close(); }
                Err(e) => { ui.colored_label(theme::ERROR, e.to_string()); self.status.warning(&e.to_string()); }
            }
        }
    }

    pub(super) fn profile_editor_ui(&mut self, ctx: &egui::Context) {
        let Some(edit) = self.profile_editor else { return; };
        let mut accepted = false;
        let mut cancelled = false;
        let modal = theme::modal(ctx, egui::Id::new("layout-profile-editor")).show(ctx, |ui| {
            ui.heading(edit.title());
            ui.label("Profile name");
            let field = ui.text_edit_singleline(&mut self.profile_name_input);
            field.request_focus();
            ui.horizontal(|ui| {
                accepted = ui.add_enabled(!self.profile_name_input.trim().is_empty(), theme::apply_button("Save")).clicked();
                cancelled = ui.button("Cancel").clicked();
            });
        });
        if modal.is_top_modal {
            accepted |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            cancelled |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        if cancelled { self.profile_editor = None; }
        else if accepted {
            use crate::layout_profiles::ProfileAction;
            let name = self.profile_name_input.trim().to_owned();
            let action = match edit { ProfileEditor::Create => ProfileAction::Create(&name),
                ProfileEditor::Rename => ProfileAction::Rename(&name), ProfileEditor::Duplicate => ProfileAction::Duplicate(&name) };
            match self.edit_layout_profile(action) {
                Ok(()) => self.profile_editor = None,
                Err(e) => { self.status.warning(&e.to_string()); }
            }
        }
    }

    fn menu_layout_options(&mut self, ui: &mut egui::Ui) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        ui.strong(if vi { "Bố cục menu" } else { "Menu layout" });
        for (layout, label, hint) in [
            (MenuLayout::Compact, "Lamynus", if vi {
                "Nhóm dọc, lưới 5 × 4 phía trên Lớp"
            } else { "Vertical categories and a 5 × 4 grid above Layers" }),
            (MenuLayout::Classic, if vi { "Cổ điển" } else { "Classic" }, if vi {
                "Lịch sử ở trên, nhóm ngang và lưới 10 × 2 trước Hiển thị"
            } else { "History first, horizontal categories and a 10 × 2 grid above Display" }),
        ] {
            let selected = self.dock.menu_layout == layout;
            if ui.radio(selected, label).on_hover_text(hint).clicked() {
                if !selected {
                    self.change_menu_layout(layout);
                    ui.ctx().request_repaint();
                }
                ui.close();
            }
        }
        ui.separator();
    }

    fn change_menu_layout(&mut self, layout: MenuLayout) {
        self.dock.set_menu_layout(layout);
        if self.named_layouts {
            self.dock_dirty = true;
            let _ = self.save_dock_layout();
        } else if let Some(path) = &self.dock_path {
            // A single-layout workspace keeps other edits in the session until
            // Set as Default. Persist just the choice against the saved layout.
            let (mut saved, diagnostics) = DockLayout::load(path, &Limits::default());
            if !diagnostics.is_empty() {
                self.note_dock_diagnostics(&diagnostics);
                return;
            }
            saved.set_menu_layout(layout);
            if let Err(error) = saved.save(path) {
                self.status.warning(&format!("Menu layout not saved ({error})"));
            }
        }
    }

    fn workspace_position_menu(&mut self, ui: &mut egui::Ui, id: SectionId) {
        if id == SectionId::MainMenu {
            self.menu_layout_options(ui);
        }
        for (side, label) in [(DockSide::Left, "Dock left"), (DockSide::Right, "Dock right")] {
            if ui.button(label).clicked() { self.dock_menu_section(id, side); ui.close(); }
        }
        if self.dock.section(id).dock == DockSide::Floating && ui.button("Dock home").clicked() {
            self.close_float_menu(id); ui.close();
        }
        if ui.button("Float").clicked() {
            if self.dock.section(id).dock != DockSide::Floating {
                let center = ui.ctx().content_rect().center();
                let rect = self.dock.section(id).float.unwrap_or_else(|| crate::panel_ops::float_drop_rect([center.x, center.y]));
                self.float_menu_section(id, rect);
            }
            ui.close();
        }
    }

    fn set_workspace_panel_visible(&mut self, id: SectionId, visible: bool) {
        let _ = self.apply_panel_op(crate::panel_ops::PanelOp::SetVisible { section: id, visible });
    }

    fn activate_view(&mut self, id: ViewId) {
        self.controller.workspace.active = id;
        if self.controller.workspace.maximized.is_some() {
            self.controller.workspace.maximized = Some(id);
        }
        // A view switch retains pending numeric input and returns subsequent
        // keyboard input to CMD instead of leaving focus on a view button.
        self.focus_cmd = true;
    }
    /// Title bar of one Matrix menu section. Left-click rolls it up, dragging
    /// reorders it inside its column, docks it to the right mirror column or
    /// floats it over the model — the documented Matrix menu behavior.
    pub(super) fn section(&mut self, ui: &mut egui::Ui, id: SectionId) -> bool {
        let state = self.dock.section(id);
        let inline_display = id == SectionId::Display && self.inline_display_options(ui);
        let height = if inline_display { 18. } else { 14. };
        let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let mut rect = row;
        if id.is_movable() {
            rect.max.x -= 36.;
            let menu = ui.place(Rect::from_min_max(rect.right_top(), row.right_bottom() - Vec2::new(17., 0.)),
                egui::Button::new("≡").small());
            theme::menu(&menu).show(|ui| self.workspace_position_menu(ui, id));
            if ui.place(Rect::from_min_max(row.right_top() - Vec2::new(16., 0.), row.right_bottom()), egui::Button::new("×").small()).clicked() {
                self.set_workspace_panel_visible(id, false);
            }
        }
        if inline_display {
            // Keep the drag handle and the two selectors disjoint.
            let right = rect.right() - 2.;
            rect.max.x = rect.left() + 65.;
            let detail = Rect::from_min_size(
                rect.right_top() + Vec2::new(2., 0.),
                Vec2::new(((right - rect.right()) * 0.4).min(78.), height),
            );
            let mode = Rect::from_min_max(
                detail.right_top() + Vec2::new(2., 0.), egui::pos2(right, row.bottom()),
            );
            self.display_options(ui, detail, mode);
        }
        let response = ui.interact(rect, ui.id().with(("workspace-title",id.key())), Sense::click_and_drag());
        let paint = self.options.section_paint(id);
        let accent = match id {
            SectionId::Display | SectionId::Snaps | SectionId::InfoSettings | SectionId::MainMenu =>
                paint.tone(section_accent(id), 0.68),
            _ => section_accent(id),
        };
        let header = match id {
            SectionId::Snaps => theme::SNAPS.header,
            SectionId::InfoSettings => theme::INFO.header,
            SectionId::MainMenu => theme::COMMANDS.header,
            _ => PANEL_ALT,
        };
        ui.painter().rect_filled(rect, 4, paint.tone(header, 0.09));
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(3., rect.height())),
            2,
            accent,
        );
        ui.painter().text(
            rect.left_center() + Vec2::new(8., 0.),
            Align2::LEFT_CENTER,
            id.bar_title(),
            paint.font(ui, FontId::proportional(11.)),
            paint.ink(PANEL_TITLE),
        );
        // The reserved BUILDER area carries no close box (design review NIT 7):
        // it cannot be rolled up, so a +/− would promise something it refuses.
        // A click still reports why nothing happens (fixture N21).
        if id.is_movable() {
            ui.painter().text(
                rect.right_center() - Vec2::new(6., 0.),
                Align2::CENTER_CENTER,
                if state.collapsed { "+" } else { "−" },
                paint.font(ui, FontId::proportional(12.)),
                paint.ink(category_text(accent)),
            );
        }
        self.section_rects.insert(id.key(), rect);
        if let Some(column) = crate::panel_ops::ColumnSide::from_dock_side(state.dock) {
            self.panel_bars.push((id, column, rect));
        }
        if response.clicked() {
            self.toggle_menu_section(id);
        }
        if response.drag_started() {
            self.begin_section_drag(id);
        }
        let collapsed = self.dock.section(id).collapsed;
        if collapsed && id.keeps_controls_while_collapsed() {
            self.section_bar_controls(ui, id);
        }
        !collapsed
    }
    /// Snaps and Layers keep important controls on their closed title bar.
    fn section_bar_controls(&mut self, ui: &mut egui::Ui, id: SectionId) {
        self.closed_bar_controls.insert(id.key());
        ui.horizontal_wrapped(|ui| match id {
            SectionId::Snaps => {
                for icon in ["GridSnapON", "OrthoSnapON", "PlanarSnapON", "ProjectSnapON"] {
                    self.snap_constraint_icon(ui, icon);
                }
            }
            SectionId::Layers => {
                if let Some(current) = self
                    .controller
                    .document()
                    .current_layer
                    .and_then(|layer| self.controller.document().layers.get(&layer))
                {
                    ui.label(RichText::new(current.name.clone()).size(10.));
                }
            }
            _ => {}
        });
    }
    fn icon(&mut self, ui: &mut egui::Ui, name: &str, enabled: bool, help: &str) -> egui::Response {
        self.icon_slot(ui, name, enabled, help, None)
    }

    pub(super) fn display_icon(&mut self, ui: &mut egui::Ui, key: &str) {
        use lamynus_scene::workspace::DisplayMode;
        let workspace = &self.controller.workspace;
        let mode = workspace.views[&workspace.active].mode;
        let (command, active) = match key {
            "GridON" => ("ShowGrid", workspace.views.values().all(|v| !v.grid_hidden)),
            "Wireframe" | "Dial_Wireframe" => ("Wireframe", mode == DisplayMode::Wireframe),
            "Shaded" | "Dial_Shaded" => ("Shaded", mode == DisplayMode::Shaded),
            "Dial_Ghosted" => ("Ghosted", mode == DisplayMode::Ghosted),
            _ => return,
        };
        let help = if key == "GridON" { "Show Grid (all views) · F7 for active view" } else { command };
        let response = if key != "GridON" && self.controller.is_running() {
            self.icon(ui, key, false, help)
        } else {
            self.icon_toggle(ui, key, active, help, false)
        };
        if response.clicked() {
            let result = self.controller.display_command(command);
            self.feedback(result);
        }
    }

    fn top11_icon(&mut self, ui: &mut egui::Ui, name: &str) -> egui::Response {
        let action = lamynus_core::top11::Top11Action::from_icon(name).expect("Top 11 icon");
        let state = self
            .controller
            .top11_availability()
            .into_iter()
            .find(|state| state.action == action)
            .expect("Top 11 state");
        let tooltip = if state.enabled {
            action.label().to_string()
        } else {
            format!("{}: {}", action.label(), state.reason)
        };
        let secondary = match action {
            lamynus_core::top11::Top11Action::Mirror => Some("Mirror World Center"),
            lamynus_core::top11::Top11Action::Rotate => Some("Rotate Copy"),
            lamynus_core::top11::Top11Action::Split => Some("Split with Point"),
            _ => None,
        };
        let tooltip = secondary.map_or(tooltip.clone(), |label| format!("{tooltip}\nRight-click: {label}"));
        let response = self.icon(ui, name, state.enabled, &tooltip);
        if response.secondary_clicked() && secondary.is_some() {
            let result = self.controller.top11_alternate(action);
            self.top11_feedback(action, result);
        }
        if response.clicked() {
            self.top11_action(name);
        }
        response
    }

    #[cfg(test)]
    fn subd_flyout(&mut self, ui: &mut egui::Ui, name: &str) {
        let response = self.icon(ui, name, true, name);
        theme::menu(&response).width(260.).show(|ui| {
            ui.set_max_height(360.);
            egui::ScrollArea::vertical()
                .id_salt(("subd-flyout", name))
                .max_height(350.)
                .show(ui, |ui| {
                    for icon in subd_flyout_items(name) {
                        ui.horizontal(|ui| {
                            self.feature_icon(ui, "", icon);
                            ui.label(subd_label(icon));
                        });
                    }
                });
        });
    }

    /// Toggle state changes the frame and, for SNAPS, icon opacity.
    /// The off state remains clickable.
    pub(super) fn icon_toggle(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        active: bool,
        help: &str,
        dim_when_off: bool,
    ) -> egui::Response {
        let opacity = if dim_when_off && !active { 140 } else { 255 };
        let response = self.icon_slot_with_opacity(ui, name, true, help, None, opacity);
        if active {
            ui.painter().rect_stroke(
                response.rect.shrink(1.5),
                4,
                Stroke::new(1.5, theme::SNAP_ON),
                egui::StrokeKind::Inside,
            );
        }
        response
    }
    pub(super) fn icon_slot(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        enabled: bool,
        help: &str,
        right_click: Option<&str>,
    ) -> egui::Response {
        self.icon_slot_with_opacity(ui, name, enabled, help, right_click, 255)
    }

    fn icon_slot_with_opacity(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        enabled: bool,
        help: &str,
        right_click: Option<&str>,
        opacity: u8,
    ) -> egui::Response {
        // Menu columns draw at the width-driven edge; every other caller (the
        // toolbars) keeps the responsive base because `column_icon_edge` is reset after
        // each column.
        let (rect, response) = ui.allocate_exact_size(
            Vec2::splat(self.column_icon_edge),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        paint_icon_tile(ui, &response, enabled);
        // The icon fills more of its existing slot; no extra rows or dock
        // height are needed. A lit edge separates each card from the menu.
        ui.painter().line_segment(
            [
                rect.left_top() + Vec2::new(4., 1.5),
                rect.right_top() + Vec2::new(-4., 1.5),
            ],
            Stroke::new(1., Color32::from_white_alpha(if enabled { 65 } else { 28 })),
        );
        let inset = if self.toolbar_drawing { 1.125 } else { 1.5 };
        self.icons.paint_with_opacity(ui, rect.shrink(inset), name, opacity);
        match self.icon_column {
            IconColumn::Left => self.rail_icon_rects.push(rect),
            IconColumn::Right => self.right_dock_icon_rects.push(rect),
            IconColumn::None => {}
        }
        let mut tooltip = if enabled {
            help.to_owned()
        } else {
            format!("{help} — operation unavailable")
        };
        let drawing_action = crate::curve_menu::secondary(name).or_else(|| {
            (name == lamynus_surfaces::PLANE).then_some(("Plane From Center", lamynus_surfaces::PLANE, Some("Center")))
        });
        let transform_action = crate::transform_menu::secondary(name);
        let previous_fillet = name == "SolidFilletEdgeFilletEdge" && cfg!(feature = "occt-brep");
        if enabled && previous_fillet {
            tooltip.push_str("\nRight-click: Fillet Edge — Previous Edge Selection");
        } else if enabled && let Some((label, _)) = transform_action {
            tooltip.push_str(&format!("\nRight-click: {label}"));
        } else if enabled && let Some((label, _, _)) = drawing_action {
            tooltip.push_str(&format!("\nRight-click: {label}"));
        } else if enabled && let Some(command) = right_click {
            tooltip.push_str(&format!("\nRight-click: {command}"));
        }
        let response = response.on_hover_text(tooltip);
        if enabled && response.secondary_clicked() {
            let variant = if previous_fillet {
                Some(self.controller.submit("FilletEdge PreviousEdgeSelection"))
            } else if let Some((_, option)) = transform_action {
                Some(self.controller.start_transform_variant(name, option))
            } else {
                drawing_action.map(|(_, code, option)| self.controller.start_drawing_variant(code, option))
            };
            if let Some(result) = variant {
                if result.is_ok() {
                    self.transcript.set_draft("");
                    self.append_running_prompt();
                    self.focus_cmd = true;
                }
                self.feedback(result);
            } else if let Some(command) = right_click {
                self.invoke(command, InvocationOrigin::Menu);
            }
        }
        response
    }
    /// A new add-on command on its menu page, drawn with the icon its add-on ships.
    fn addon_menu_icon(&mut self, ui: &mut egui::Ui, entry: &crate::session::addon_command::AddonMenuCommand) {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.column_icon_edge), Sense::click());
        match self.icon_column {
            IconColumn::Left => self.rail_icon_rects.push(rect),
            IconColumn::Right => self.right_dock_icon_rects.push(rect),
            IconColumn::None => {}
        }
        paint_icon_tile(ui, &response, true);
        ui.painter().line_segment(
            [rect.left_top() + Vec2::new(4., 1.5), rect.right_top() + Vec2::new(-4., 1.5)],
            Stroke::new(1., Color32::from_white_alpha(65)),
        );
        let inset = if self.toolbar_drawing { 1.125 } else { 1.5 };
        self.icons.paint_addon(ui, rect.shrink(inset), &entry.code, &entry.svg, 255);
        let label = self.controller.tr().command(&entry.code, &entry.label);
        if response.on_hover_text(label).clicked() {
            self.invoke(&entry.code, InvocationOrigin::Menu);
        }
    }
    fn feature_icon(&mut self, ui: &mut egui::Ui, id: &str, name: &str) {
        if super::sculpt::is_command(name) {
            let response = self.icon(ui, name, self.can_open_sculpt(), super::sculpt::brush_command(name).unwrap_or("Sculpt"));
            if response.clicked() {
                self.invoke(name, InvocationOrigin::Menu);
            }
            return;
        }
        // Ring Rail shares its artwork with the Top 11 shortcut. A stored
        // History key must keep the builder's own settings and defaults.
        if id.is_empty()
            && let Some(action) = lamynus_core::top11::Top11Action::from_catalog(name)
                .or_else(|| lamynus_core::top11::Top11Action::from_icon(name))
        {
            self.top11_icon(ui, action.icon());
            return;
        }
        if name == "RhinoOptions" {
            if self.icon(ui, name, true, "Options").clicked() {
                self.invoke(name, InvocationOrigin::Menu);
            }
            return;
        }
        if matches!(name, "SolidBooleanSplit" | "SolidCreateSolid") {
            let enabled = Controller::availability(name).is_ok();
            let label = if name == "SolidBooleanSplit" {
                "Boolean Split"
            } else {
                "Create Solid"
            };
            if self.icon(ui, name, enabled, label).clicked() {
                self.invoke(name, InvocationOrigin::Menu);
            }
            return;
        }
        let catalog_reason = crate::curve_menu::by_icon(name)
            .map(|binding| binding.disabled_reason)
            .or_else(|| crate::surface_menu::by_icon(name).map(|binding| binding.disabled_reason));
        let fallback = self.feature_by_icon.get(name)
            .map(|&i| self.features[i].id.as_str())
            .or_else(|| (!id.is_empty()).then_some(id));
        // History retains the command key. The decorative name can be shared
        // by several commands and must never select a different variant.
        let key = if id.is_empty() { name } else { id };
        if let Some(target) = self.controller.icon_target(key, fallback) {
            let actual = target.command;
            let feature = self.feature_by_id.get(&actual)
                .or_else(|| fallback.and_then(|id| self.feature_by_id.get(id)))
                .map(|&i| &self.features[i]);
            let enabled = target.enabled;
            let tr = self.controller.tr();
            let vi = tr.lang() == lamynus_addons::i18n::Lang::Vi;
            let addon_label = target.addon.then(|| self.controller.addon_command_label(&actual)).flatten();
            let help = if enabled && let Some(label) = addon_label {
                // The add-on's own name for the command it runs (not the catalog row the
                // icon was first drawn for).
                label
            } else if enabled {
                if actual == "LAMYNUS-FILE-001" {
                    if vi {
                        "Xuất STL vật đang chọn…".to_owned()
                    } else {
                        "Export Selected STL…".to_owned()
                    }
                } else {
                    let raw = feature
                        .as_ref()
                        .map(|f| f.name.clone())
                        .or_else(|| {
                            target
                                .addon
                                .then(|| self.controller.addon_command_label(&actual))
                                .flatten()
                        })
                        .unwrap_or_else(|| {
                            if name == "SolidGVDMultiPipe" {
                                "Solid Multi Pipe".to_owned()
                            } else {
                                gem_menu_tooltip(name).unwrap_or(name).to_owned()
                            }
                        });
                    if vi {
                        let by_icon = tr.command(name, &raw);
                        if by_icon != raw {
                            by_icon
                        } else {
                            tr.command(&actual, &raw)
                        }
                    } else {
                        crate::session::localize_command_title(tr, &actual, &raw)
                    }
                }
            } else {
                let raw = catalog_reason
                    .filter(|reason| !reason.is_empty())
                    .unwrap_or("operation unavailable");
                tr.text(raw)
            };
            let right = if name == "SolidExtractSurface" {
                Some("SolidExtractSurfaceCopy")
            } else if name == "SolidPipe" {
                Some("SolidPipeChain")
            } else {
                feature
                    .as_ref()
                    .and_then(|f| f.right_click.as_deref())
                    .filter(|command| Controller::availability(command).is_ok())
            };
            let right = right.map(str::to_owned);
            let response = self.icon_slot(ui, name, enabled, &help, right.as_deref());
            if name.starts_with("FileSaveSmall") {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("file-small", name)), response.rect));
            }
            if !name.starts_with("FileSaveSmall")
                && let Some(kind) = name.strip_prefix("File").and_then(crate::file_lifecycle::FileKind::from_command) {
                ui.ctx().memory_mut(|memory| memory.data.insert_temp(
                    egui::Id::new(("file-sidebar", kind.feature_id())), response.rect));
            }
            if response.clicked() {
                self.invoke(&actual, InvocationOrigin::Menu);
            }
        } else {
            self.icon(ui, name, false, name);
        }
    }
    pub fn top_menu_rect(&self, index: usize) -> Option<Rect> {
        self.current_ui_context.as_ref().and_then(|context| {
            context.memory(|memory| {
                memory
                    .data
                    .get_temp::<Rect>(egui::Id::new(("main-top-menu-rect", index)))
            })
        })
    }
    pub fn top_menu_selected(&self) -> Option<usize> {
        self.current_ui_context.as_ref().and_then(|context| {
            context.memory(|memory| {
                memory
                    .data
                    .get_temp::<Option<usize>>(egui::Id::new("main-top-menu"))
                    .flatten()
            })
        })
    }
    pub(super) fn sidebar_ui(&mut self, ui: &mut egui::Ui) {
        ui.visuals_mut().panel_fill = self.options.paint(Region::Left).bg(PANEL_BG);
        // Reserve a narrow gutter: a floating bar covers the far-right menu
        // page buttons, Grid Snap and layer controls on narrow docks.
        ui.spacing_mut().scroll = egui::style::ScrollStyle {
            bar_width: 4.,
            bar_inner_margin: 2.,
            bar_outer_margin: 0.,
            ..egui::style::ScrollStyle::solid()
        };
        // The column order, visibility and roll-up state come from the typed
        // layout, so the documented Matrix order survives a session.
        let sections = self.dock.left_sections();
        if let Some((tool, before, revealed)) = self.tool_host.rail_return {
            if (self.sidebar_scroll - revealed).abs() > 0.5 {
                self.tool_host.rail_return = None;
            } else if !self.tool_host.active.contains(&tool)
                || self.dock.section(SectionId::Tool(tool)).dock != DockSide::Left
            {
                self.sidebar_scroll = before;
                self.tool_host.rail_return = None;
            }
        }
        let scroll = std::mem::take(&mut self.sidebar_scroll);
        self.rail_icon_rects.clear();
        self.main_category_rects.clear();
        // In the factory stack, the utility strip stays at the top and the
        // command palette follows the fixed settings. Keep a moved Main Menu
        // together when there is no matching anchor in the left column.
        let index = |id| sections.iter().position(|&item| item == id);
        let split = self.dock.menu_layout == MenuLayout::Compact
            && index(SectionId::MainMenu).zip(index(SectionId::InfoSettings))
            .is_some_and(|(menu, info)| {
                menu < info && index(SectionId::Layers).is_none_or(|layers| info < layers)
            });
        let scrolled = egui::ScrollArea::vertical()
            .id_salt("matrix-sidebar-sections")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .vertical_scroll_offset(scroll)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut palette_pending = false;
                let mut history_len = 0;
                for id in sections {
                    if self.dock.section(id).visible {
                        if let SectionId::Tool(tool) = id {
                            self.tool_panel_ui(ui, tool, DockSide::Left);
                        } else if self.section(ui, id) {
                            if id == SectionId::MainMenu && split {
                                self.main_menu_strip(ui);
                                palette_pending = true;
                            } else {
                                let start = self.rail_icon_rects.len();
                                self.sidebar_section_ui(ui, id);
                                if id == SectionId::IconHistory {
                                    history_len = self.rail_icon_rects.len() - start;
                                    self.rail_icon_rects.rotate_left(start);
                                }
                            }
                        }
                    }
                    // A collapsed or hidden settings section is still a valid anchor.
                    if id == SectionId::InfoSettings && palette_pending {
                        let start = self.rail_icon_rects.len();
                        self.main_menu_palette(ui);
                        // Automation addresses history, then commands, then settings,
                        // independently of their visual positions.
                        self.rail_icon_rects[history_len..].rotate_left(start - history_len);
                        palette_pending = false;
                    }
                }
            });
        self.sidebar_content_size = Some(scrolled.content_size);
        self.sidebar_content_rect = Some(scrolled.inner_rect);
        self.sidebar_scrollbar_rect = Some(Rect::from_min_size(
            scrolled.inner_rect.right_top() + Vec2::new(2., 0.),
            Vec2::new(4., scrolled.inner_rect.height()),
        ));
        self.left_content_bottom = (scrolled.inner_rect.top() + scrolled.content_size.y - scrolled.state.offset.y)
            .min(scrolled.inner_rect.bottom());
        self.sidebar_scroll = scrolled.state.offset.y;
        let max_scroll = (scrolled.content_size.y - scrolled.inner_rect.height()).max(0.);
        // A shorter preview or option list can clamp the offset on its own.
        // Only a move away from that reachable position is manual scrolling.
        if let Some((_, _, revealed)) = &mut self.tool_host.rail_return {
            *revealed = revealed.min(max_scroll);
        }
        if let Some((tool, remaining)) = self.tool_host.dock_reveal {
            if !self.tool_host.active.contains(&tool) || self.dock.section(SectionId::Tool(tool)).dock != DockSide::Left {
                self.tool_host.dock_reveal = None;
            } else if let Some(bar) = self.section_rect(tool.key()) {
                self.sidebar_scroll = (self.sidebar_scroll + bar.top() - scrolled.inner_rect.top()).clamp(0., max_scroll);
                self.tool_host.dock_reveal = (remaining > 1).then_some((tool, remaining - 1));
                ui.ctx().request_repaint();
            }
        }
        if let Some((tool, bar)) = self.tool_host.reveal.iter().filter(|tool|
            self.dock.section(SectionId::Tool(**tool)).dock == DockSide::Left
        ).find_map(|tool| self.section_rect(tool.key()).map(|bar| (*tool, bar))) {
            let before = self.sidebar_scroll;
            let revealed = (before + bar.top() - scrolled.inner_rect.top()).clamp(0., max_scroll);
            if (revealed - before).abs() > 0.5 {
                self.tool_host.rail_return = Some((tool, before, revealed));
                self.sidebar_scroll = revealed;
                ui.ctx().request_repaint();
            }
        }
    }
    fn main_menu_strip(&mut self, ui: &mut egui::Ui) {
        let tabs = self.options.paint(Region::Tabs);
        let top_id = egui::Id::new("main-top-menu");
        let mut top = ui
            .ctx()
            .memory(|memory| memory.data.get_temp::<Option<usize>>(top_id).flatten());
        let top_gap = 1.0;
        let slot_count = TOP_MENUS.len() + 1;
        let top_width = ((ui.available_width() - top_gap * (slot_count - 1) as f32)
            / slot_count as f32)
            .floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = top_gap;
            let order = match self.dock.menu_layout {
                MenuLayout::Compact => TOP_ORDER,
                MenuLayout::Classic => [0, 1, 2, 3, 4, TOP_MENUS.len()],
            };
            for index in order {
                let label = TOP_MENUS.get(index).copied().unwrap_or("Reset");
                let selected = top == Some(index);
                // Give longer labels room without changing the width of the strip.
                let slot_width = top_width + match label {
                    "File" | "View" => -5.,
                    "Measure" => 6.,
                    "Custom" => 4.,
                    _ => 0.,
                };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(slot_width, 18.), Sense::click());
                let shown = self.controller.tr().menu(label);
                let reset = index == TOP_MENUS.len();
                let caption = match (label, self.controller.tr().lang()) {
                    ("Custom", lamynus_addons::i18n::Lang::Vi) => "Riêng",
                    ("Utilities", _) if top_width < 42. && shown == "Utilities" => "Utils",
                    _ => shown.as_str(),
                };
                let response = if reset {
                    response.on_hover_text(if self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi {
                        "Hủy lệnh, khôi phục bốn khung nhìn, hiện và mở khóa các lớp và đối tượng"
                    } else {
                        "Cancel command, restore four wireframe views, show and unlock layers and objects"
                    })
                } else if matches!(label, "Custom" | "View") {
                    response.on_hover_text(if self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi {
                        "Nhấp phải để sắp xếp biểu tượng"
                    } else { "Right-click to edit menu" })
                } else { response.on_hover_text(shown.clone()) };
                let painter = ui.painter().with_clip_rect(rect);
                painter.rect_filled(rect, 4, tabs.bg(Color32::from_rgb(19, 27, 36)));
                if selected {
                    painter.rect_filled(rect, 4, tabs.tone(PANEL_ALT, 0.22));
                }
                painter.rect_stroke(
                    rect.shrink(0.5),
                    4,
                    Stroke::new(1., if selected { PANEL_EDGE } else { PANEL_TITLE }),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    caption,
                    tabs.font(ui, FontId::proportional(if top_width < 45. { 9.5 } else { 10.5 })),
                    tabs.ink(PANEL_INK),
                );
                ui.ctx().memory_mut(|memory| {
                    memory
                        .data
                        .insert_temp(egui::Id::new(("main-top-menu-rect", index)), rect);
                });
                if response.secondary_clicked() && matches!(label, "Custom" | "View") {
                    top = Some(index);
                    self.menu_editor = Some(super::menu_editor::MenuEditor::new(label));
                    self.focus_cmd = false;
                } else if reset && response.clicked() {
                    self.invoke("ResetTools", InvocationOrigin::Menu);
                } else if response.clicked() {
                    top = Some(index);
                    self.focus_cmd = true;
                }
            }
        });
        ui.ctx()
            .memory_mut(|memory| memory.data.insert_temp(top_id, top));
    }

    fn main_menu_palette(&mut self, ui: &mut egui::Ui) {
        let main = self.options.paint(Region::Main);
        let quick = self.options.paint(Region::Shortcuts);
        let main_band = main.band(theme::COMMANDS);
        let quick_band = quick.band(theme::SHORTCUTS);
        let top_id = egui::Id::new("main-top-menu");
        let mut top = ui
            .ctx()
            .memory(|memory| memory.data.get_temp::<Option<usize>>(top_id).flatten());
        self.main_category_rects.clear();
        // Both arrangements address the same 20 commands per page.
        const PAGE_SIZE: usize = 20;
        let classic = self.dock.menu_layout == MenuLayout::Classic;
        let width = ui.available_width();
        let scale = self.palette_icon_scale();
        let (nav_cols, cols, quick_cols) = if classic {
            (if width >= 278. { 6 } else { 4 }, 10, 12)
        } else {
            (2, 5, 6)
        };
        let nav_x_gap = if classic { 1. } else { 3. };
        let nav_width = if classic {
            (width + 1.) / nav_cols as f32 - 1.
        } else {
            // Keep five 25 px command icons alongside the narrowest dock.
            let grid_reserve = 5. * 25. + 4. * 2. + 6.;
            let room = (width - grid_reserve - nav_x_gap) / 2.;
            (width * 0.195).min(room).floor().clamp(36., 74.)
        };
        let tools_width = (width - if classic { 24. } else { 2. * nav_width + nav_x_gap + 6. }).max(5.);
        let edge = if classic {
            (((tools_width - 9.) / 10.).min(34.) * scale).floor().max(1.)
        } else {
            let available = ((tools_width - 8.) / 5.).clamp(1., 36.);
            (available * scale).max(available.min(25.)).floor()
        };
        let quick_edge = if classic {
            (((width - 11.) / 12.).min(32.) * scale).floor().max(1.)
        } else {
            (((width - 15.) / 6.).min(29.) * scale).floor().max(1.)
        };
        let quick_height = if classic { quick_edge } else { quick_edge * 2. + 2. };
        // Category targets have their own minimum pitch, independent of icon scaling.
        let page_height = if ui.ctx().content_rect().height() < 800. { 20. } else { 22. };
        let nav_height = if classic { page_height } else { 26. };
        let nav_gap = if classic { 2. } else { 3. };
        let nav_rows = CATEGORIES.len().div_ceil(nav_cols);
        let nav_total = nav_rows as f32 * (nav_height + nav_gap) - nav_gap;
        let title_height = page_height + 2.;
        let grid_height = if classic {
            (2. * edge + 2.).max(48.)
        } else {
            (title_height + 4. * edge + 3.).max(nav_total)
        };
        let nav_space = if classic { nav_total + 3. } else { 0. };
        let height = nav_space + grid_height + 4. + quick_height;
        let (panel, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let quick_top = panel.bottom() - quick_height;
        let (commands, shortcuts) = panel.split_top_bottom_at_y(quick_top - 2.);
        ui.painter().rect_filled(commands, 3, main_band.background);
        ui.painter().rect_filled(shortcuts, 3, quick_band.background);
        let command_style = main_band.style(ui);
        let shortcut_style = quick_band.style(ui);
        let mut active_color = JEWELRY;
        for (group, (categories, accent)) in CATEGORY_GROUPS.into_iter().enumerate() {
            for (slot, i) in categories.into_iter().enumerate() {
                let pos = if classic { i } else { group * 4 + slot };
                let rect = Rect::from_min_size(
                    panel.left_top() + Vec2::new(
                        (pos % nav_cols) as f32 * (nav_width + nav_x_gap),
                        (pos / nav_cols) as f32 * (nav_height + nav_gap),
                    ),
                    Vec2::new(nav_width, nav_height),
                );
                self.main_category_rects.insert(i, rect);
                let label = self.controller.tr().menu(CATEGORIES[i]);
                let response = ui.interact(rect, ui.id().with(("category", i)), Sense::click())
                    .on_hover_text(label.clone());
                if response.clicked() {
                    self.main_category = i;
                    top = None;
                    self.focus_cmd = true;
                }
                let selected = top.is_none() && self.main_category == i;
                if selected {
                    active_color = accent;
                }
                let painter = ui.painter().with_clip_rect(rect);
                painter.rect_filled(rect, 3, if selected {
                    accent
                } else if response.hovered() {
                    main.tone(SELECTED_CARD, 0.15)
                } else {
                    main.tone(Color32::from_rgb(19, 27, 36), 0.045)
                });
                if !selected && !classic {
                    painter.vline(rect.left() + 1., (rect.top() + 3.)..=(rect.bottom() - 3.), Stroke::new(2., accent));
                }
                let mut font = main.font(ui, super::typography::semibold(ui.ctx(), if classic { 10. } else { 13. }));
                let padding = if classic { 3. } else { 8. };
                let caption = category_caption(&painter, &label, &mut font, nav_width - padding, !classic);
                painter.text(
                    if classic { rect.center() } else { rect.center() + Vec2::new(1., 0.) },
                    Align2::CENTER_CENTER,
                    caption,
                    font,
                    if selected { Color32::from_rgb(15, 24, 31) } else { main.ink(category_text(accent)) },
                );
            }
        }
        let category = CATEGORIES[self.main_category];
        let palette_name = top.map_or(category, |index| TOP_MENUS[index]);
        let base_palette = if top.is_some() {
            crate::menu_catalog::category(palette_name).unwrap_or(&[])
        } else {
            category_palette(category)
        };
        let mut palette = self.dock.menu_icons.get(palette_name).cloned().unwrap_or_else(||
            base_palette.iter().map(|s| (*s).to_owned()).collect());
        for extra in self.controller.extra_menu_commands(palette_name) {
            if !palette.iter().any(|existing| existing == &extra) {
                palette.push(extra);
            }
        }
        palette.retain(|code| menu_icon_visible(palette_name, code));
        // New add-on commands that ship their own icon follow the authored icons of
        // their menu page while the add-on is enabled.
        let extras: Vec<crate::session::addon_command::AddonMenuCommand> = if top.is_some() {
            Vec::new()
        } else {
            self.controller.addon_menu_commands(category)
                .filter(|entry| menu_icon_visible(category, &entry.code))
                .cloned().collect()
        };
        let count = palette.len() + extras.len();
        let pages = count.div_ceil(PAGE_SIZE).max(1);
        let page_id = egui::Id::new(("main-menu-page", palette_name));
        let mut page = ui.ctx().memory(|m| m.data.get_temp::<usize>(page_id))
            .unwrap_or(0).min(pages - 1);
        let left = if classic { panel.left() } else { panel.right() - tools_width };
        let grid_top = panel.top() + if classic { nav_space } else { title_height };
        let page_width = (tools_width * 0.6 / pages as f32).min(23.);
        if !classic {
            let title = Rect::from_min_max(
                egui::pos2(left, panel.top()),
                egui::pos2(panel.right() - page_width * pages as f32 - 3., panel.top() + page_height),
            );
            let painter = ui.painter().with_clip_rect(title);
            let label = self.controller.tr().menu(palette_name);
            let mut font = main.font(ui, super::typography::semibold(ui.ctx(), 12.));
            let caption = category_caption(&painter, &label, &mut font, title.width(), true);
            painter.text(title.left_center(), Align2::LEFT_CENTER, caption, font, main.ink(category_text(active_color)));
        }
        for index in 0..pages {
            let rect = if classic {
                let step = ((grid_height + 1.) / pages as f32).min(23.);
                Rect::from_min_size(
                    egui::pos2(panel.right() - 21., grid_top + index as f32 * step),
                    Vec2::new(21., (step - 1.).max(1.)),
                )
            } else {
                let x = panel.right() - (pages - index) as f32 * page_width;
                Rect::from_min_size(egui::pos2(x, panel.top()), Vec2::new((page_width - 2.).max(1.), page_height))
            };
            let button = ui.interact(rect, page_id.with(index), Sense::click());
            #[cfg(any(test, feature = "test-fixtures"))]
            ui.ctx().data_mut(|d| d.insert_temp(page_id.with(index), rect));
            if button.clicked() {
                page = index;
            }
            menu_key(ui, &button, &(index + 1).to_string(), page == index, active_color, main_band.header, main);
        }
        ui.ctx().memory_mut(|m| m.data.insert_temp(page_id, page));
        let saved_edge = self.column_icon_edge;
        self.column_icon_edge = edge;
        let start = page * PAGE_SIZE;
        let row_step = if classic { grid_height - edge } else { (grid_height - title_height) / 4. };
        let row_inset = if classic { 0. } else { ((row_step - edge) * 0.5).round() };
        for index in start..(start + PAGE_SIZE).min(count) {
            let slot = index - start;
            let x = left + (slot % cols) as f32 * (tools_width - edge) / (cols - 1) as f32;
            let y = grid_top + row_inset + (slot / cols) as f32 * row_step;
            let mut cell = menu_cell(ui, ("command", palette_name, index), x, y, edge);
            cell.set_style(command_style.clone());
            if let Some(name) = palette.get(index) {
                self.feature_icon(&mut cell, "", name);
            } else {
                self.addon_menu_icon(&mut cell, &extras[index - palette.len()]);
            }
        }
        if count == 0 {
            let hint = if self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi {
                "Chưa ghim lệnh"
            } else {
                "No pinned commands"
            };
            ui.painter().text(egui::pos2(left, grid_top + 4.), Align2::LEFT_TOP,
                hint, main.font(ui, FontId::proportional(11.)), main.ink(PANEL_MUTED));
        }
        main_band.outline(ui, commands);
        self.column_icon_edge = quick_edge;
        let step = (width - quick_edge) / (quick_cols - 1) as f32;
        for (index, name) in toolbar_palette("Top 11").iter().enumerate() {
            let x = panel.left() + (index % quick_cols) as f32 * step;
            let y = quick_top + (index / quick_cols) as f32 * (quick_edge + 2.);
            let mut cell = menu_cell(ui, ("quick", name), x, y, quick_edge);
            cell.set_style(shortcut_style.clone());
            let response = self.top11_icon(&mut cell, name);
            ui.ctx().memory_mut(|memory| {
                memory.data.insert_temp(egui::Id::new(("top11-sidebar", name)), response.rect);
            });
        }
        self.column_icon_edge = saved_edge;
        let f6_rect = Rect::from_min_size(
            panel.right_bottom() - Vec2::splat(quick_edge), Vec2::splat(quick_edge),
        );
        let f6 = ui.interact(f6_rect, ui.id().with("quick-f6"), Sense::click())
            .on_hover_text(if self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi {
                "F6 · Thao tác theo vùng chọn"
            } else {
                "F6 · Context actions"
            });
        if f6.clicked() {
            self.open_context_actions(ui.ctx());
        }
        menu_key(ui, &f6, "F6", self.f6_open, JEWELRY, quick_band.header, quick);
        quick_band.outline(ui, shortcuts);
        ui.ctx()
            .memory_mut(|memory| memory.data.insert_temp(top_id, top));
    }

    /// Body of one Matrix menu section. Builders open in the reserved area below
    /// Projects; the slot itself never owns a builder model.
    pub(super) fn sidebar_section_ui(&mut self, ui: &mut egui::Ui, id: SectionId) {
        let paint = self.options.section_paint(id);
        let original = ui.style().clone();
        let start = ui.available_rect_before_wrap().left_top();
        let backdrop = (paint.bg(Color32::TRANSPARENT) != Color32::TRANSPARENT)
            .then(|| ui.painter().add(egui::Shape::Noop));
        paint.apply(ui);
        match id {
            SectionId::IconHistory => {
                // Reserve the same height for an empty or full history. Nine
                // recent commands and both undo controls fit without wrapping.
                let saved_edge = self.column_icon_edge;
                self.column_icon_edge = ((ui.available_width() - 10.) / 11.)
                    .floor().max(1.).min(saved_edge);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.;
                    let recent: Vec<_> = self.controller.recent().iter().cloned().collect();
                    for id in recent {
                        if let Some(entry) = self.controller.recent_addon_icon(&id).cloned() {
                            self.addon_menu_icon(ui, &entry);
                            continue;
                        }
                        let name = self.controller.recent_icon_name(&id).unwrap_or("Unavailable");
                        self.feature_icon(ui, &id, name);
                    }
                    let undo = self
                        .icon(
                            ui,
                            "Undo",
                            self.controller.coordinator().undo_len() > 0
                                && !self.controller.is_running(),
                            "Undo",
                        );
                    #[cfg(test)]
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("icon-history-test", "Undo")), undo.rect));
                    if undo.clicked() {
                        self.request_history_ui(ui.ctx(), false);
                    }
                    let redo = self
                        .icon(
                            ui,
                            "Redo",
                            self.controller.coordinator().redo_len() > 0
                                && !self.controller.is_running(),
                            "Redo",
                        );
                    #[cfg(test)]
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("icon-history-test", "Redo")), redo.rect));
                    if redo.clicked() {
                        self.request_history_ui(ui.ctx(), true);
                    }
                });
                self.column_icon_edge = saved_edge;
            }
            SectionId::MainMenu => {
                self.main_menu_strip(ui);
                self.main_menu_palette(ui);
            }
            SectionId::Display | SectionId::Snaps | SectionId::InfoSettings => {
                self.fixed_sidebar_palette(ui, id);
            }
            SectionId::Layers => {
                self.layers_ui(ui);
            }
            SectionId::Projects => {
                self.projects_ui(ui);
            }

            SectionId::Tool(_) => unreachable!("tool bodies use the shared host"),
            SectionId::BuilderSlot => {
                self.builder_slot_rect = Some(ui.available_rect_before_wrap());
            }
        }
        if let Some(index) = backdrop {
            let end = egui::pos2(ui.max_rect().right(), ui.min_rect().bottom().max(start.y));
            ui.painter().set(index, egui::Shape::rect_filled(Rect::from_min_max(start, end), 3, paint.bg(PANEL_BG)));
        }
        ui.set_style(original);
    }
    /// PROJECTS: the Project Manager area of the left column.
    /// BUILDERS: the builder panel in the space below the Project Manager. The tab row
    /// switches modes and each tab keeps its own parameters; the active tab paints its typed
    /// fields, the preview summary, Apply/Reset/Cancel, the profile library button and the
    /// handle read-outs.
    pub(super) fn builder_slot_ui(&mut self, ui: &mut egui::Ui) {
        if self.ring_rail_toolbar_ui(ui) || self.builder_panel_ui(ui) {
            self.builder_slot_rect = Some(ui.min_rect());
            return;
        }
        self.builder_slot_rect = Some(ui.available_rect_before_wrap());
        if self.controller.builder().is_none() { return; }
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(if vi { "DỰNG MẪU" } else { "BUILDERS" }).strong());
            for (kind, active) in self.controller.builder_tabs() {
                let response = ui
                    .add(
                        egui::Button::new(kind.title())
                            .selected(active)
                            .min_size(Vec2::new(0., 18.)),
                    )
                    .on_hover_text(match kind {
                        lamynus_core::builder::BuilderKind::RingRail => {
                            "Ring rail from a finger diameter"
                        }
                        lamynus_core::builder::BuilderKind::RailProfile => {
                            "Profile on the selected rail"
                        }
                        lamynus_core::builder::BuilderKind::RailSweep => {
                            "Sweep the selected profile along the rail"
                        }
                        lamynus_core::builder::BuilderKind::OutsideRail => {
                            "Offset rail outside the selected rail"
                        }
                        lamynus_core::builder::BuilderKind::RingResizer => {
                            "Resize a ring rail to a new diameter"
                        }
                        _ => "Ring builder mode",
                    });
                #[cfg(test)]
                ui.ctx().memory_mut(|memory| memory.data.insert_temp(egui::Id::new(("builder-tab-test", kind.tag())), response.rect));
                if response.clicked() && !active {
                    let result = self.controller.switch_builder(kind);
                    self.feedback(result);
                }
            }
        });
        let fields = self.controller.builder_field_views();
        if fields.is_empty() {
            ui.label(if vi {
                "Chọn đường ray và chọn tab dựng mẫu"
            } else {
                "Select a rail curve and choose a builder tab"
            });
            return;
        }
        if let Some(summary) = self.controller.builder_summary() {
            ui.label(summary);
        }
        if self.controller.rail_library_is_open() {
            self.ring_rail_shape_ui(ui);
        }
        if !self.controller.builder_editable() {
            ui.label(
                egui::RichText::new("Read-only: the builder input is on a locked layer")
                    .color(Color32::from_rgb(235, 170, 80)),
            );
        }
        // A read-only session paints its values but no enabled edit control, so a typed edit
        // cannot even be attempted (`LAMYNUS-L3-03-11-005`).
        let editable = self.controller.builder_editable();
        let linked_profile = self.controller.builder().is_some_and(|builder|
            builder.kind() == lamynus_core::builder::BuilderKind::RailProfile
                && builder.inputs().iter().any(|(role, _)| role == "source_profile"));
        let selected_profile_field = if linked_profile {
            use super::gem::placement_art::{self, Illustration};
            let id = ui.id().with("linked-profile-field");
            let mut selected = ui.data(|data| data.get_temp::<usize>(id)).unwrap_or(0).min(3);
            let options = [(Illustration::ProfileWidth, "Width", "width_mm"),
                (Illustration::ProfileHeight, "Height", "height_mm"),
                (Illustration::Curve, "Position", "position"),
                (Illustration::ProfileRoll, "Roll", "roll_deg")];
            let width = ((ui.available_width() - 3. * ui.spacing().item_spacing.x) / 4.).clamp(38., 70.);
            ui.horizontal(|ui| {
                for (index, (art, label, _)) in options.iter().enumerate() {
                    if placement_art::tile(ui, *art, label, width, selected == index).clicked() { selected = index; }
                }
            });
            ui.data_mut(|data| data.insert_temp(id, selected));
            Some(options[selected].2)
        } else { None };
        for field in fields {
            if selected_profile_field.is_some_and(|name| field.name != name) { continue; }
            ui.push_id(field.name, |ui| {
            if let Some((selected, choices)) = field.choice {
                ui.horizontal_wrapped(|ui| {
                    ui.label(field.label);
                    let mut chosen = selected.clone();
                    ui.add_enabled_ui(editable, |ui| { egui::ComboBox::from_id_salt(("builder-choice", field.name))
                        .selected_text(self.controller.builder_choice_label(field.name, &chosen))
                        .show_ui(ui, |ui| {
                            for choice in &choices {
                                ui.selectable_value(&mut chosen, choice.clone(), self.controller.builder_choice_label(field.name, choice));
                            }
                        }); });
                    if chosen != selected {
                        let result = self.controller.builder_set_field(
                            field.name,
                            lamynus_core::request::Value::Choice(chosen),
                        );
                        self.feedback(result);
                    }
                    if field.name == "preset" && ui.button("Library…").clicked() {
                        self.builder_profile_window = true;
                    }
                });
            } else if let Some(mut value) = field.boolean {
                if ui
                    .add_enabled(editable, egui::Checkbox::new(&mut value, field.label))
                    .changed()
                {
                    let result = self
                        .controller
                        .builder_set_field(field.name, lamynus_core::request::Value::Boolean(value));
                    self.feedback(result);
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    let mut value = field.value;
                    let revision = self.controller.builder_revision();
                    let step = field.step.unwrap_or(0.1);
                    let suffix = match field.dimension {
                        lamynus_core::request::Dimension::Length => " mm",
                        lamynus_core::request::Dimension::Angle => " deg",
                        lamynus_core::request::Dimension::Ratio => "",
                        lamynus_core::request::Dimension::Count => "",
                    };
                    let response = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut value)
                            .speed(step)
                            .range(field.min..=field.max)
                            .suffix(suffix),
                    );
                    // Enter commits the value editor; it must not also submit
                    // an empty command and apply the whole builder.
                    if response.lost_focus() && ui.input_mut(|input|
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                        self.focus_cmd = false;
                    }
                    ui.label(field.label);
                    if response.changed() {
                        // A panel edit is refused if a handle drag already moved the same
                        // field since this widget was painted (`LAMYNUS-L3-03-11-006`).
                        let editing = lamynus_core::request::Value::Quantity {
                            value,
                            dimension: field.dimension,
                        };
                        let result = match revision {
                            Some(revision) => self
                                .controller
                                .builder_set_field_at(field.name, editing, revision),
                            None => self.controller.builder_set_field(field.name, editing),
                        };
                        self.feedback(result);
                        // Keep keyboard ownership in the edited field. The
                        // generic command feedback otherwise refocuses CMD
                        // and can send the same value to a different field.
                        self.focus_cmd = false;
                    }
                    // A slider moves in whole steps of the field's own step, so 2.0 -> 2.5
                    // lands on 2.5 mm in the widget, the model and the preview
                    // (`LAMYNUS-L3-03-11-003`).
                    if let (Some(ratio), Some(_step)) = (field.ratio, field.step) {
                        let span = (field.max - field.min).max(1.0e-9);
                        let mut ratio = ratio;
                        let response = ui.add_enabled(
                            editable,
                            egui::Slider::new(&mut ratio, 0.0..=1.0)
                                .step_by(step / span)
                                .show_value(false),
                        );
                        if response.changed() {
                            let result = self.controller.builder_set_slider(field.name, ratio);
                            self.feedback(result);
                        }
                    }
                });
            }
            });
        }
        ui.horizontal_wrapped(|ui| {
            #[cfg(feature = "occt-brep")]
            let ready = self.controller.background_ring_preview_pending()
                || self.controller.builder().is_some_and(|session| session.preview_for_document(self.controller.document()).is_some());
            #[cfg(not(feature = "occt-brep"))]
            let ready = true;
            let apply = ui.add_enabled(editable && ready, super::theme::apply_button("Apply"));
            #[cfg(test)]
            ui.ctx().memory_mut(|memory| {
                memory
                    .data
                    .insert_temp(egui::Id::new("builder-apply-test"), apply.rect)
            });
            if apply.clicked() {
                let result = self.controller.builder_apply();
                self.feedback(result);
            }
            if ui
                .add_enabled(editable, egui::Button::new("Reset"))
                .clicked()
            {
                let result = self.controller.builder_reset();
                self.feedback(result);
            }
            if ui.button("Cancel").clicked() {
                self.controller.builder_cancel();
            }
            if ui.button("Styles…").clicked() {
                self.builder_style_window = true;
            }
        });
        #[cfg(feature = "occt-brep")]
        if self.controller.background_ring_preview_pending() {
            ui.label(if self.controller.background_ring_apply_queued() { "Updating preview; Apply queued…" } else { "Updating preview…" });
        }
        if let Some(applied) = self.controller.builder_applied_style() {
            ui.label(format!("style: {applied}"));
        }
        ui.horizontal_wrapped(|ui| {
            for handle in self.controller.builder_handles() {
                ui.label(format!("{} {:.2} mm", handle.label, handle.value));
            }
        });
    }

    /// The Matrix History report (`LAMYNUS-L3-03-13-003`, `-004`, `-005`): the recorded
    /// features, their state, the broken rows, and per-row Edit/Clear actions.
    pub(super) fn history_panel_ui(&mut self, ui: &mut egui::Ui) {
        if !self.history_window {
            return;
        }
        let entries = self.controller.history_entries();
        let mut record = self.controller.history_record_enabled();
        let mut update = self.controller.history_update_enabled();
        let mut chosen_record: Option<bool> = None;
        let mut chosen_update: Option<bool> = None;
        let mut edit: Option<lamynus_core::identity::ObjectId> = None;
        let mut clear: Option<lamynus_core::identity::ObjectId> = None;

        ui.scope(|ui| {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut record, "Record").changed() {
                        chosen_record = Some(record);
                    }
                    if ui.checkbox(&mut update, "Update").changed() {
                        chosen_update = Some(update);
                    }
                    ui.label(format!("{} features", entries.len()));
                });
                if entries.is_empty() {
                    ui.label("No recorded feature in this document");
                } else {
                    ui.label(
                        "Edit rebuilds the selected feature from its recorded recipe; Clear detaches \
                         its history but keeps the geometry.",
                    );
                }
                egui::Grid::new("lamynus-history-grid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("Feature");
                        ui.label("Recipe");
                        ui.label("State");
                        ui.label("Problem");
                        ui.label("");
                        ui.end_row();
                        for entry in &entries {
                            ui.label(&entry.command);
                            ui.label(entry.recipe.to_string());
                            ui.label(format!("{:?}", entry.state));
                            ui.label(&entry.detail);
                            ui.horizontal(|ui| {
                                if ui.small_button("Edit").clicked() {
                                    edit = entry.outputs.first().copied();
                                }
                                if ui.small_button("Clear").clicked() {
                                    clear = entry.outputs.first().copied();
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
        if let Some(value) = chosen_record {
            let result = self.controller.set_history_record(value).map(|_| ());
            self.feedback(result);
        }
        if let Some(value) = chosen_update {
            let result = self.controller.set_history_update(value).map(|_| ());
            self.feedback(result);
        }
        if let Some(object) = edit {
            let result = self
                .controller
                .begin_builder_from_history(object)
                .map(|_| ());
            self.feedback(result);
        }
        if let Some(object) = clear {
            let result = self.controller.clear_object_history(object).map(|_| ());
            self.feedback(result);
        }
    }

    /// The builder style browser (`LAMYNUS-L3-03-12-002` … `-006`).
    ///
    /// One row per style: a thumbnail (or its placeholder), the name, an Apply that loads the
    /// parameters into the preview only, and a save field that snapshots the current session
    /// under a new user name. An entry for another mode stays visible but disabled, so the
    /// list explains a refusal instead of hiding it.
    pub(super) fn builder_style_panel_ui(&mut self, ui: &mut egui::Ui) {
        if !self.builder_style_window {
            return;
        }
        let rows = self.controller.builder_styles();
        let let_editable = self.controller.builder_editable();
        let source = self
            .controller
            .builder_style_path()
            .map(|path| path.display().to_string());
        let mut chosen: Option<String> = None;
        let mut saved: Option<String> = None;
        let mut matched = false;

        ui.scope(|ui| {
                for row in &rows {
                    ui.horizontal(|ui| {
                        // A missing or corrupt thumbnail paints the placeholder square with
                        // its fallback icon; the row is never dropped for it.
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(14., 14.), egui::Sense::hover());
                        let fill = if row.fallback {
                            Color32::from_gray(205)
                        } else {
                            Color32::from_rgb(214, 238, 228)
                        };
                        ui.painter().rect_filled(rect, 2.0, fill);
                        let label = if row.applied {
                            format!("{} *", row.name)
                        } else {
                            row.name.clone()
                        };
                        let hover = if row.enabled {
                            format!("Load {} into the preview", row.name)
                        } else {
                            format!("{} is not compatible with this builder", row.name)
                        };
                        let button = egui::Button::new(label).selected(row.applied);
                        if ui
                            .add_enabled(let_editable && row.enabled, button)
                            .on_hover_text(hover)
                            .clicked()
                        {
                            chosen = Some(row.name.clone());
                        }
                        if row.builtin {
                            ui.small("-");
                        } else {
                            ui.small("user");
                        }
                    });
                }
                if rows.is_empty() {
                    ui.label("Open a builder to list its styles");
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Save as");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.builder_style_name)
                            .desired_width(120.0)
                            .hint_text("Classic 2.5"),
                    );
                    if ui
                        .add_enabled(let_editable, egui::Button::new("Save"))
                        .clicked()
                    {
                        saved = Some(self.builder_style_name.clone());
                    }
                });
                if ui
                    .button("Match selected attributes")
                    .on_hover_text("Copy width/height/material from the selected design entity")
                    .clicked()
                {
                    matched = true;
                }
                match &source {
                    Some(path) => {
                        ui.label(format!("user file: {path}"));
                    }
                    None => {
                        ui.label("user styles: this session (set LAMYNUS_STYLE_LIBRARY to persist)");
                    }
                }
                if let Some(error) = self.controller.builder_style_error() {
                    ui.colored_label(Color32::from_rgb(200, 120, 40), error);
                }
            });
        if let Some(name) = chosen {
            let result = self.controller.builder_apply_style(&name);
            self.feedback(result.map(|_| ()));
        }
        if let Some(name) = saved
            && !name.trim().is_empty()
        {
            let result = self.controller.builder_save_style(&name);
            match result {
                Ok(summary) => {
                    self.builder_style_name.clear();
                    self.feedback(Ok(()));
                    self.status.info(&summary);
                }
                Err(error) => {
                    self.feedback(Err(error));
                }
            }
        }
        if matched {
            let result = self.controller.builder_match_attributes();
            match result {
                Ok(summary) => {
                    self.feedback(Ok(()));
                    self.status.info(&summary);
                }
                Err(error) => {
                    self.feedback(Err(error));
                }
            }
        }
    }

    /// The profile library window: one row per preset with the selected state and a Remove
    /// action. Choosing only changes the builder preview; the document is untouched.
    pub(super) fn builder_profile_panel_ui(&mut self, ui: &mut egui::Ui) {
        if !self.builder_profile_window {
            return;
        }
        let presets = self.controller.builder_presets();
        let selected = self.controller.builder_selected_preset();
        let mut chosen: Option<String> = None;
        let mut removed: Option<String> = None;

        ui.scope(|ui| {
                for preset in &presets {
                    ui.horizontal(|ui| {
                        let is_selected = selected == Some(*preset);
                        if ui
                            .add(egui::Button::new(preset.label()).selected(is_selected))
                            .clicked()
                        {
                            chosen = Some(preset.name().to_string());
                        }
                        if ui.small_button("Remove").clicked() {
                            removed = Some(preset.name().to_string());
                        }
                    });
                }
                if presets.is_empty() {
                    ui.label("No profile left in this library");
                }
            });
        if let Some(name) = chosen {
            let result = self.controller.builder_set_preset(&name);
            self.feedback(result);
        }
        if let Some(name) = removed {
            let result = self.controller.builder_remove_preset(&name);
            self.feedback(result);
        }
    }
    /// Historical component fixtures; the workspace uses the left MAIN MENU.
    #[cfg(test)]
    pub(super) fn toolbars_ui(&mut self, ui: &mut egui::Ui) {
        self.toolbar_icon_edge = (dock_layout::ICON_BASE_EDGE * self.screen_icon_scale)
            .clamp(dock_layout::ICON_MIN_EDGE, 32.)
            .round()
            * 0.75;
        self.column_icon_edge = self.toolbar_icon_edge;
        self.file_toolbar_rects.clear();
        self.toolbar_rect = Some(ui.max_rect());
        egui::ScrollArea::horizontal()
            .id_salt("standard-toolbar-tabs")
            .max_height(18.)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, name) in TABS.iter().enumerate() {
                        if ui
                            .add(
                                egui::Button::new(*name)
                                    .selected(self.toolbar_tab == i)
                                    .min_size(Vec2::new(0., 16.)),
                            )
                            .clicked()
                        {
                            self.toolbar_tab = i;
                            self.focus_cmd = true;
                        }
                    }
                });
            });
        let row = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 26.));
        gradient(
            ui.painter(),
            row,
            Color32::from_rgb(226, 232, 240),
            Color32::from_rgb(248, 250, 252),
        );
        let tab = TABS[self.toolbar_tab];
        self.toolbar_drawing = true;
        egui::ScrollArea::horizontal()
            .id_salt(("toolbar-palette", tab))
            .max_height(self.toolbar_icon_edge + 2.)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(self.toolbar_icon_edge);
                    let palette = toolbar_palette(tab);
                    if palette.is_empty() {
                        ui.weak(format!("{tab} tools unavailable"));
                    }
                    for name in palette {
                        if !menu_icon_visible(tab, name) {
                            continue;
                        }
                        if matches!(
                            (tab, *name),
                            ("Emboss", "Emboss Resources")
                                | ("Sculpt", "Sculpt Brush")
                                | ("SubD", "SubD Primitives")
                                | ("SubD", "SubD Hotkeys Settings")
                                | ("SubD", "SubD Elements")
                                | ("Visibility", "Visibility Lock Objects")
                                | ("Visibility", "Visibility Invert and Hide Control Points")
                                | ("Visibility", "Visibility Add Clipping Plane")
                                | ("Visibility", "Visibility Hide A")
                                | ("Display", "Display Render Mesh Settings")
                        ) {
                            ui.add_space(6.);
                        }
                        #[cfg(test)]
                        {
                            let rect = Rect::from_min_size(
                                ui.next_widget_position(),
                                Vec2::splat(self.column_icon_edge),
                            );
                            ui.ctx().memory_mut(|memory| {
                                memory
                                    .data
                                    .insert_temp(egui::Id::new(("toolbar-test", tab, name)), rect);
                            });
                        }
                        match *name {
                            "Standard Copy" | "Standard Paste" if tab == "Standard" => {
                                let copying = *name == "Standard Copy";
                                let enabled = !self.controller.is_running()
                                    && (!copying || !self.controller.selected().is_empty());
                                if self.icon(ui, name, enabled, if copying { "Copy Lamynus objects" } else { "Paste objects" }).clicked() {
                                    self.clipboard_action(if copying { super::clipboard::ClipboardAction::Copy } else { super::clipboard::ClipboardAction::Paste });
                                }
                            }
                            "New" | "Open" | "Save" => {
                                let kind = crate::file_lifecycle::FileKind::from_command(name)
                                    .expect("File control");
                                let response =
                                    self.icon(ui, name, true, "Native Lamynus document (.lamx)");
                                self.file_toolbar_rects.insert(kind, response.rect);
                                if response.clicked() {
                                    self.invoke(kind.feature_id(), InvocationOrigin::Menu);
                                }
                            }
                            "Undo" | "Redo" => {
                                let undo = *name == "Undo";
                                let available = !self.controller.is_running()
                                    && if undo {
                                        self.controller.coordinator().undo_len() > 0
                                    } else {
                                        self.controller.coordinator().redo_len() > 0
                                    };
                                if self.icon(ui, name, available, name).clicked() {
                                    self.request_history_ui(ui.ctx(), !undo);
                                }
                            }
                            "Line" | "Point" if tab == "Standard" || tab == "Curve Tools" => {
                                self.feature_icon(
                                    ui,
                                    if *name == "Line" { LINE } else { POINT },
                                    name,
                                );
                            }
                            "Wireframe" | "Shaded" | "Dial_Ghosted" if tab == "Display" => {
                                self.display_icon(ui, name);
                            }
                            // Toolbar slots (Move, Rotate, Mirror …) run the installed
                            // add-on that provides the command, ahead of Lamynus's own.
                            _ if self.controller.icon_addon(name).is_some() => {
                                self.feature_icon(ui, "", name);
                            }
                            _ if tab == "Top 11" => {
                                self.top11_icon(ui, name);
                            }
                            _ if tab == "SubD" && subd_flyout_items(name).next().is_some() => {
                                self.subd_flyout(ui, name);
                            }
                            _ => {
                                self.feature_icon(ui, "", name);
                            }
                        }
                    }
                });
            });
        self.toolbar_drawing = false;
        egui::ScrollArea::horizontal()
            .id_salt("workspace-view-tabs")
            .max_height(19.)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for id in [
                        ViewId::Perspective,
                        ViewId::ThroughFinger,
                        ViewId::SideView,
                        ViewId::LookingDown,
                    ] {
                        let active = self.controller.workspace.active == id;
                        if ui
                            .add(
                                egui::Button::new(id.title())
                                    .fill(if active {
                                        GREEN
                                    } else {
                                        Color32::from_rgb(197, 208, 213)
                                    })
                                    .min_size(Vec2::new(0., 17.)),
                            )
                            .clicked()
                        {
                            self.activate_view(id);
                        }
                    }
                });
            });
    }
    /// Mirror a user-resized dock panel into the typed layout so the size can be
    /// persisted. Only a real change marks the layout dirty, so a clamped frame
    /// cannot loop.
    pub(super) fn sync_panel_size(&mut self, id: PanelId, size: f32) {
        // While the region check has no usable plan (window below the minimum),
        // the panels are squeezed by the window and must not rewrite the stored
        // sizes: the layout stays exactly as it was.
        if self.region_error.is_some() {
            return;
        }
        let before = self.dock.state(id).size;
        self.dock.set_size(id, size);
        if (self.dock.state(id).size - before).abs() > 0.5 {
            self.dock_dirty = true;
        }
    }
    /// Far-right menu column: a ~300-pixel mirror of the left one holding the
    /// menus the user docked there. Each menu keeps the same title bar behavior
    /// (roll up, reorder, re-dock, float).
    pub(super) fn right_dock_ui(&mut self, ui: &mut egui::Ui) {
        ui.visuals_mut().panel_fill = self.options.paint(Region::Right).bg(PANEL_BG);
        ui.set_min_width(ui.available_width());
        self.right_dock_icon_rects.clear();
        let sections: Vec<_> = self.dock.right_sections().into_iter()
            .filter(|id| self.dock.section(*id).visible && self.tool_visible(*id)).collect();
        if sections.is_empty() {
            ui.label(
                RichText::new("Drag a menu title bar here to dock it")
                    .size(10.)
                    .color(PANEL_MUTED),
            );
            return;
        }
        egui::ScrollArea::vertical().id_salt("right-dock-scroll").show(ui, |ui| {
        for (index, id) in sections.iter().enumerate() {
            if let SectionId::Tool(tool) = *id {
                self.tool_panel_ui(ui, tool, DockSide::Right);
                continue;
            }
            let state = self.dock.section(*id);
            let mut move_by: Option<i32> = None;
            let mut toggle = false;
            let mut dock_left = false;
            let mut float = false;
            let mut drag_started = false;
            ui.horizontal(|ui| {
                self.options.section_paint(*id).apply(ui);
                let arrow = if state.collapsed { "+" } else { "−" };
                let response = ui
                    .add(
                        egui::Button::selectable(
                            !state.collapsed,
                            RichText::new(format!("{arrow} {}", id.bar_title())).color(self.options.section_paint(*id).ink(PANEL_TITLE)),
                        )
                        .sense(Sense::click_and_drag()),
                    )
                    .on_hover_text("Collapse or expand this menu; drag it to move it");
                self.section_rects.insert(id.key(), response.rect);
                self.panel_bars
                    .push((*id, crate::panel_ops::ColumnSide::Right, response.rect));
                toggle = response.clicked();
                drag_started = response.drag_started();
                let up = ui
                    .add_enabled(index > 0, egui::Button::new("▲").small())
                    .on_hover_text("Move this menu up");
                if up.clicked() {
                    move_by = Some(-1);
                }
                let down = ui
                    .add_enabled(index + 1 < sections.len(), egui::Button::new("▼").small())
                    .on_hover_text("Move this menu down");
                if down.clicked() {
                    move_by = Some(1);
                }
                ui.menu_button("≡", |ui| self.workspace_position_menu(ui, *id));
                if ui.small_button("×").clicked() { self.set_workspace_panel_visible(*id, false); }
                dock_left = ui
                    .small_button("◀")
                    .on_hover_text("Dock this menu back in the left column")
                    .clicked();
                float = ui
                    .small_button("⧉")
                    .on_hover_text("Float this menu over the model")
                    .clicked();
            });
            if toggle {
                self.toggle_menu_section(*id);
            }
            if drag_started {
                self.begin_section_drag(*id);
            }
            if let Some(delta) = move_by {
                self.move_menu_section(*id, delta);
            }
            if dock_left {
                self.dock_menu_section(*id, DockSide::Left);
                continue;
            }
            if float {
                let pointer = ui.max_rect().center() + Vec2::new(-40. * index as f32, 40.);
                self.float_menu_section(
                    *id,
                    FloatRect {
                        x: pointer.x - crate::panel_ops::FLOAT_DROP_GRAB[0],
                        y: pointer.y - crate::panel_ops::FLOAT_DROP_GRAB[1],
                        width: crate::panel_ops::FLOAT_DROP_SIZE[0],
                        height: crate::panel_ops::FLOAT_DROP_SIZE[1],
                    },
                );
                continue;
            }
            if self.dock.section(*id).collapsed {
                if id.keeps_controls_while_collapsed() {
                    self.section_bar_controls(ui, *id);
                }
                continue;
            }
            self.sidebar_section_ui(ui, *id);
        }
        self.right_content_bottom = ui.min_rect().bottom();
        });
    }
    /// Always-visible status/error line. It shows the current state, keeps an
    /// unacknowledged failure on screen and never consumes Escape.
    pub(super) fn status_bar_ui(&mut self, ui: &mut egui::Ui) {
        let status = self.options.paint(Region::Status);
        status.apply(ui);
        let (kind, message) = self.presented_status();
        let color = match kind {
            StatusKind::Ready => status.ink(Color32::from_rgb(206, 228, 206)),
            StatusKind::Info => status.ink(Color32::WHITE),
            StatusKind::Warning => Color32::from_rgb(255, 226, 150),
            StatusKind::Error => Color32::from_rgb(255, 168, 158),
        };
        let summary = self.dock_summary();
        // Width budget, left to right: message (priority), summary (elided to
        // what is left), Dismiss (fixed, only for a failure). Both labels are
        // truncated to their allotted width and keep the full text on hover.
        const MIN_SUMMARY_WIDTH: f32 = 48.;
        let row = ui.available_rect_before_wrap();
        let spacing = ui.spacing().item_spacing.x;
        let mut right_edge = row.max.x;
        if kind.is_failure() {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(row)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                |ui| {
                    let dismiss = ui.small_button("Dismiss");
                    right_edge = dismiss.rect.min.x - spacing;
                    self.status_dismiss_rect = Some(dismiss.rect);
                    if dismiss.clicked() {
                        self.status.acknowledge();
                    }
                },
            );
        }
        let message_max_x = (right_edge - MIN_SUMMARY_WIDTH).max(row.min.x);
        let message_text = format!("{}: {message}", kind.label());
        // The line shows the current state; hovering it shows the recent ones, so
        // a diagnostic the user did not read at the moment it appeared is not lost
        // (LAMYNUS-L3-01-01-007: status_tail).
        let hover_text = {
            let tail = self.status.tail();
            let mut text = message_text.clone();
            if tail.len() > 1 {
                text.push_str("\n\nrecent:");
                for line in tail.iter().take(tail.len().saturating_sub(1)).rev() {
                    text.push('\n');
                    text.push_str(line);
                }
            }
            text
        };
        let message_rect = Rect::from_min_max(row.min, egui::pos2(message_max_x, row.max.y));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(message_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| {
                let response = ui
                    .add(
                        egui::Label::new(RichText::new(&message_text).color(color).size(11.))
                            .truncate(),
                    )
                    .on_hover_text(&hover_text);
                self.status_message_rect = Some(response.rect);
            },
        );
        let message_end = self
            .status_message_rect
            .map_or(message_max_x, |rect| rect.max.x);
        let summary_rect = Rect::from_min_max(
            egui::pos2((message_end + spacing).min(right_edge), row.min.y),
            egui::pos2(right_edge.max(row.min.x), row.max.y),
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(summary_rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                let response = ui
                    .add(
                        egui::Label::new(
                            RichText::new(&summary)
                                .color(status.ink(Color32::from_gray(205)))
                                .size(10.),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&summary);
                self.status_summary_rect = Some(response.rect);
            },
        );
    }
}
// Temporary display preference. Keep the full Tools catalog for CMD and add-on dispatch.
fn menu_icon_visible(menu: &str, code: &str) -> bool {
    menu != "Tools" || !matches!(code, "BuilderBermarkLibrary" | "BuilderStullerFindingsLibrary")
}

fn category_palette(category: &str) -> &'static [&'static str] {
    crate::menu_catalog::category(category).unwrap_or(&[])
}
#[cfg(test)]
fn subd_flyout_items(name: &str) -> impl Iterator<Item = &'static &'static str> {
    let items: &'static [&'static str] = match name {
        "SubD Primitives" => &[
            "ClayooPrimitivesPlane",
            "ClayooPrimitivesBox",
            "ClayooPrimitivesTorus",
            "ClayooPrimitivesSphere",
            "ClayooPrimitivesCylinder",
            "ClayooPrimitivesCone",
        ],
        "SubD Creation" => &[
            "ClayooCreationAppendFace",
            "ClayooCreationFromCurve",
            "ClayooCreationFrom2Curves",
            "ClayooCreationLoft",
            "ClayooCreationSweep1Rail",
            "ClayooCreationSweep2Rails",
            "ClayooCreationPipe",
            "ClayooCreationRevolve",
            "ClayooCreateIsocurves",
            "ClayooCreationRing",
            "ClayooCreationSignetRing",
            "ClayooCreationClayooBezel",
            "ClayooCreationFromSurface",
            "ClayooCreationFromMesh",
            "ClayooCreationFromTSplines",
            "ClayooCreationToNurbs",
            "ClayooEditRebuild",
        ],
        "SubD Edition" => &[
            "ClayooEditDivide",
            "ClayooEditSplitSides",
            "ClayooEditMatch",
            "ClayooEditExtract",
            "ClayooEditOffset",
            "ClayooEditInset",
            "ClayooEditExtrude",
            "ClayooEditWeld",
            "ClayooEditCollapse",
            "ClayooEditBridge",
            "ClayooEditFill",
            "ClayooEditShell",
            "ClayooEditKnife",
            "ClayooEditWrap",
            "ClayooEditSymmetry",
            "ClayooEditFlipNormals",
            "ClayooEditCrease",
            "ClayooEditProjectToPlane",
            "ClayooEditSubdivisionLevel",
            "ClayooEditItem",
        ],
        "SubD Selection" => &[
            "ClayooSelectionSelectAll",
            "ClayooSelectionSelectNone",
            "ClayooSelectionInvertSelection",
            "ClayooSelectionSelectCreased",
            "ClayooSelectionSelectNaked",
            "ClayooSelectionSelectCoplanar",
            "ClayooSelectionPaintSelection",
            "ClayooSelectionGrowSelection",
            "ClayooSelectionShrink",
            "ClayooSelectUV",
            "ClayooSelectionSelectRing",
            "ClayooSelectionSelectLoop",
            "ClayooSelectionSetPlane",
            "ClayooSelectionResetPlane",
            "ClayooSelectionSelectionSets",
        ],
        _ => &[],
    };
    items.iter()
}
#[cfg(test)]
fn subd_label(icon: &str) -> String {
    let name = icon
        .strip_prefix("ClayooPrimitives")
        .or_else(|| icon.strip_prefix("ClayooCreation"))
        .or_else(|| icon.strip_prefix("ClayooSelection"))
        .or_else(|| icon.strip_prefix("ClayooEdit"))
        .or_else(|| icon.strip_prefix("Clayoo"))
        .unwrap_or(icon);
    let mut result = String::new();
    for ch in name.chars() {
        if ch.is_ascii_uppercase() && !result.is_empty() {
            result.push(' ');
        }
        result.push(ch);
    }
    result
}
pub(super) fn toolbar_palette(tab: &str) -> &'static [&'static str] {
    match tab {
        "Standard" => &[
            "New",
            "Open",
            "Save",
            "FilePrint",
            "Standard Document Properties",
            "Standard Cut",
            "Standard Copy",
            "Standard Paste",
            "Undo",
            "Standard Pan",
            "Standard Rotate View",
            "ViewZoomZoomDynamic",
            "ViewZoomZoomWindow",
            "Fit",
            "ViewZoomZoomSelected",
            "Standard Undo View",
            "Standard Four Views",
            "Standard Right View",
            "Standard CPlane Origin",
            "Standard Object Snaps",
            "Standard Select All",
            "Standard Hide Objects",
            "Standard Lock Objects",
            "Layers",
            "ObjectProperties",
            "Standard Shade",
            "Shaded",
            "Standard Render",
            "Standard Spotlight",
            "RhinoOptions",
            "Standard Linear Dimension",
            "Standard Help",
            "Redo",
            "Line",
            "Point",
            "Circle",
            "Rectangle",
        ],
        "Set View" => &[
            "ViewZoomZoomDynamic",
            "Fit",
            "ViewZoomZoomWindow",
            "ViewZoomZoomSelected",
            "ViewZoomZoom1To1",
            "ViewManager",
        ],
        "Display" => &[
            "Wireframe",
            "Shaded",
            "Standard Shade",
            "Display Rendered Viewport",
            "Dial_Ghosted",
            "Display X-Ray Viewport",
            "Dial_Tech Shade",
            "Display Pen Viewport",
            "Display Artistic Viewport",
            "Display Render Mesh Settings",
            "Display Flat Shade",
            "ShadeSelectedOnlyON",
            "Display Object Shading",
            "ViewCaptureToFile",
            "Visibility Add Clipping Plane",
            "Visibility Disable Clipping Plane",
            "Display Panel",
        ],
        "Visibility" => &[
            "Visibility Hide Objects",
            "Visibility Show Objects",
            "Visibility Show Selected Objects",
            "Visibility Invert Selection and Hide",
            "Visibility Swap Hidden Objects",
            "Visibility Lock Objects",
            "Visibility Unlock Objects",
            "Visibility Unlock Selected Objects",
            "Visibility Invert Selection and Lock",
            "Visibility Swap Locked Objects",
            "Visibility Invert and Hide Control Points",
            "Visibility Hide Control Points",
            "Visibility Add Clipping Plane",
            "Visibility Disable Clipping Plane",
            "Visibility Hide A",
            "Visibility Hide B",
            "Visibility Hide C",
            "Visibility Hide Custom",
        ],
        "Transform" => category_palette("Transform"),
        "Curve Tools" => category_palette("Curve"),
        "Surface Tools" => category_palette("Surface"),
        "Solid Tools" => category_palette("Solid"),
        "Mesh Tools" => &[
            "MeshMeshRepairToolsAlignMeshVertices",
            "MeshMeshRepairToolsFillHole",
            "MeshMeshRepairToolsFillHoles",
            "MeshApplyMeshUVN",
            "MeshMeshEditToolsCollapseReduceVertexCount",
            "MeshMeshEditToolsExtractRenderMesh",
            "MeshFromNURBSObject",
        ],
        "Render Tools" => category_palette("Render"),
        "Drafting" => &[
            "OthersMeasureDimHorizontal",
            "OthersMeasureDimVertical",
            "DimensionAlignedDimension",
            "DimensionRotatedDimension",
            "DimensionAngleDimension",
            "DimensionRadialDimension",
            "DimensionDiameterDimension",
            "DimensionTextBlock",
            "DimensionLeader",
            "DimensionRecenterDimensionText",
            "DimensionMake2DDrawing",
        ],
        "SubD" => &[
            "SubD Edit Mode",
            "SubD Primitives",
            "SubD Creation",
            "SubD Edition",
            "SubD Selection",
            "SubD Hotkeys Settings",
            "SubD Settings",
            "SubD Help",
            "SubD Report Feedback",
            "SubD Elements",
        ],
        "Emboss" => &[
            "Clay Emboss",
            "Emboss Resources",
            "Emboss Texture Creator",
            "Emboss Raster to Vector",
            "Emboss Text on Curve",
            "Emboss Decimator",
        ],
        "Sculpt" => &[
            "Sculpt",
            "Sculpt Brush",
            "Sculpt Crease",
            "Sculpt Flatten",
            "Sculpt Inflate",
            "Sculpt Pinch",
            "Sculpt Smooth",
            "Sculpt Twist",
            "Sculpt Drag",
        ],
        "Tools" => category_palette("Tools"),
        "Settings" => category_palette("Setting"),
        "Top 11" => &[
            "Duplicate",
            "EditPoints",
            "ControlPoints",
            "Mirror",
            "Move",
            "Rotate",
            "Explode",
            "Join",
            "Split",
            "Trim",
            "RingRail",
        ],
        _ => &[],
    }
}
fn feature_category(f: &Feature) -> &str {
    if f.id.starts_with("LAMYNUS-CURVE-") {
        "Curve"
    } else if f.id.starts_with("LAMYNUS-SURFACE-") {
        "Surface"
    } else if f.id.starts_with("LAMYNUS-SOLID-") {
        "Solid"
    } else if f.id.starts_with("LAMYNUS-TRANSFORM-") {
        "Transform"
    } else if f.id.starts_with("LAMYNUS-MESH-") {
        "Mesh"
    } else if f.id.starts_with("LAMYNUS-RENDER-") {
        "Render"
    } else if f.id.starts_with("LAMYNUS-INFO-") {
        "Analyze"
    } else {
        "Tools"
    }
}
fn menu_cell(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, x: f32, y: f32, edge: f32) -> egui::Ui {
    let rect = Rect::from_min_size(egui::pos2(x, y), Vec2::splat(edge));
    ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect)
        .layout(egui::Layout::top_down(egui::Align::Min)))
}

fn paint_icon_tile(ui: &egui::Ui, response: &egui::Response, enabled: bool) {
    let base = &ui.visuals().widgets.noninteractive;
    let fill = if !enabled {
        ui.visuals().panel_fill
    } else if response.hovered() {
        theme::HOVER
    } else {
        base.bg_fill
    };
    let edge = if response.has_focus() { theme::ACCENT } else { base.bg_stroke.color };
    ui.painter().rect_filled(response.rect, 4, fill);
    ui.painter().rect_stroke(
        response.rect.shrink(0.5), 4, Stroke::new(1., edge), egui::StrokeKind::Inside,
    );
}

fn menu_key(ui: &egui::Ui, button: &egui::Response, text: &str, active: bool, accent: Color32, idle: Color32, paint: appearance::Paint) {
    let painter = ui.painter().with_clip_rect(button.rect);
    let bg = if active {
        accent
    } else if button.hovered() {
        paint.tone(SELECTED_CARD, 0.16)
    } else {
        idle
    };
    painter.rect_filled(button.rect, 4, bg);
    painter.text(button.rect.center(), Align2::CENTER_CENTER, text,
        paint.font(ui, super::typography::semibold(ui.ctx(), 11.)),
        if active { Color32::from_rgb(15, 24, 31) } else { paint.ink(category_text(accent)) },
    );
}

fn category_text(accent: Color32) -> Color32 {
    let luminance =
        (0.2126 * accent.r() as f32 + 0.7152 * accent.g() as f32 + 0.0722 * accent.b() as f32)
            / 255.;
    let mix = if luminance < 0.42 { 0.65 } else { 0.40 };
    let channel = |value: u8| (value as f32 * (1. - mix) + 255. * mix) as u8;
    Color32::from_rgb(
        channel(accent.r()),
        channel(accent.g()),
        channel(accent.b()),
    )
}

fn section_accent(id: SectionId) -> Color32 {
    match id {
        SectionId::MainMenu | SectionId::Projects | SectionId::BuilderSlot => JEWELRY,
        SectionId::IconHistory | SectionId::InfoSettings | SectionId::Tool(_) => FINISH,
        SectionId::Display | SectionId::Snaps | SectionId::Layers => FORM,
    }
}

fn gradient(p: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    for i in 0..12 {
        let t = i as f32 / 11.;
        let c = Color32::from_rgb(
            (top.r() as f32 * (1. - t) + bottom.r() as f32 * t) as u8,
            (top.g() as f32 * (1. - t) + bottom.g() as f32 * t) as u8,
            (top.b() as f32 * (1. - t) + bottom.b() as f32 * t) as u8,
        );
        let y = rect.top() + rect.height() * i as f32 / 12.;
        p.rect_filled(
            Rect::from_min_max(
                egui::pos2(rect.left(), y),
                egui::pos2(
                    rect.right(),
                    rect.top() + rect.height() * (i + 1) as f32 / 12.,
                ),
            ),
            0,
            c,
        );
    }
}
fn bevel(p: &egui::Painter, rect: Rect) {
    p.line_segment(
        [rect.left_bottom(), rect.left_top()],
        Stroke::new(1., Color32::from_gray(175)),
    );
    p.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1., Color32::from_gray(175)),
    );
    p.line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1., Color32::from_gray(38)),
    );
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1., Color32::from_gray(38)),
    );
}
#[cfg(test)]
mod chrome_tests {
    use super::*;

    fn narrow_frame(app: &mut MatrixApp, sidebar: bool) -> egui::FullOutput {
        let context = egui::Context::default();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(240., 900.))),
                ..Default::default()
            },
            |ui| {
                app.configure_style(&context);
                ui.set_style(context.style_of(egui::Theme::Light));
                let right = ui.max_rect().right();
                if sidebar {
                    app.sidebar_ui(ui);
                } else {
                    app.toolbars_ui(ui);
                }
                assert!(
                    ui.min_rect().right() <= right + 0.5,
                    "chrome escaped narrow allocation: {:?}",
                    ui.min_rect()
                );
            },
        );
        output.textures_delta.clear();
        output
    }

    #[test]
    fn sidebar_wrapping_and_toolbar_scrolling_keep_a_240px_allocation() {
        let mut app = MatrixApp::new(Document::new("narrow chrome")).unwrap();
        narrow_frame(&mut app, true);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Curve Tools").unwrap();
        narrow_frame(&mut app, false);
        assert!(!app.controller.is_running());
        assert!(app.controller.document().entities.is_empty());
    }

    // Exercise the toolbar separately from the current left-rail workspace.
    fn toolbar_frame(app: &mut MatrixApp, ctx: &egui::Context, size: Vec2, events: Vec<egui::Event>) {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
            events, ..Default::default()
        }, |ui| {
            app.configure_style(ctx);
            app.screen_icon_scale = crate::ui::responsive_icon_scale(ui.ctx().content_rect());
            app.toolbars_ui(ui);
        });
        output.textures_delta.clear();
    }

    fn window_frame(
        app: &mut MatrixApp,
        context: &egui::Context,
        size: Vec2,
        events: Vec<egui::Event>,
    ) {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
    }

    fn settle_history(app: &mut MatrixApp, context: &egui::Context, size: Vec2) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while app.controller.history_worker_pending() {
            window_frame(app, context, size, vec![]);
            assert!(std::time::Instant::now() < deadline, "history worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn history_shortcut_runs_in_background_and_escape_cancels() {
        let mut app = MatrixApp::new(Document::with_template_tolerance("history UI")).unwrap();
        app.controller.submit("Point").unwrap();
        app.controller.submit("1,2,3").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 { window_frame(&mut app, &context, size, vec![]); }
        app.band_start = Some(egui::pos2(10., 10.));
        assert!(!app.request_history_ui(&context, false));
        assert!(!app.controller.history_worker_pending());
        app.band_start = None;
        let modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
        window_frame(&mut app, &context, size, vec![egui::Event::ModifiersChanged(modifiers), egui::Event::Key {
            key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers,
        }]);
        assert!(app.controller.history_worker_pending());
        assert_eq!(app.controller.document().entities.len(), 1);
        settle_history(&mut app, &context, size);
        assert!(app.controller.document().entities.is_empty());
        assert!(app.request_history_ui(&context, true));
        window_frame(&mut app, &context, size, vec![egui::Event::ModifiersChanged(Modifiers::NONE), egui::Event::Key {
            key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE,
        }]);
        settle_history(&mut app, &context, size);
        assert!(app.controller.document().entities.is_empty());
        assert_eq!(app.controller.coordinator().redo_len(), 1);
    }

    #[test]
    fn native_brep_top11_buttons_follow_kernel_capability() {
        use lamynus_core::{
            geometry::{Geometry, Mesh, NativeBrep},
            model::Entity,
        };
        let (source, representation) = NativeBrep {
                display: std::sync::Arc::new(Mesh {
                    vertices: vec![[0., 0., 0.], [2., 0., 0.], [0., 2., 0.]],
                    faces: vec![vec![0, 1, 2]],
                    normals: vec![],
                    colors: vec![],
                    corner_uvs: vec![],
                }),
                payload: vec![1, 2, 3].into(),
                crc: 0,
            }.into_source_and_representation();
        let entity = Entity::new("native", Geometry::NativeBrep(source.clone()), None);
        let id = entity.id;
        let mut doc = Document::new("native toolbar");
        doc.entities.insert(id, entity);
        let displays = lamynus_core::legacy_v4::LegacyDisplays { occt: vec![], native: vec![(source, representation)] };
        let controller = crate::session::Controller::test_with_legacy_displays(doc, lamynus_core::budget::Limits::default(), displays).unwrap();
        let mut app = MatrixApp::from_controller(controller).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        let context = egui::Context::default();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(600., 400.))),
                ..Default::default()
            },
            |ui| {
                let split = app.top11_icon(ui, "Split");
                assert!(split.rect.is_positive());
                assert_eq!(split.sense, if cfg!(feature = "occt-brep") { egui::Sense::click() } else { egui::Sense::hover() });
                let explode = app.top11_icon(ui, "Explode");
                assert!(explode.rect.is_positive());
                assert_eq!(
                    explode.sense,
                    if cfg!(feature = "occt-brep") {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    }
                );
                let mirror = app.top11_icon(ui, "Mirror");
                assert_eq!(mirror.sense, egui::Sense::click());
            },
        );
        output.textures_delta.clear();
    }

    #[test]
    fn top11_transform_preview_is_painted_by_egui() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        for action in [Top11Action::Mirror, Top11Action::Rotate] {
            let source = Entity::new("point", Geometry::Point([2., 1., 0.]), None);
            let id = source.id;
            let mut doc = Document::new("preview paint");
            doc.entities.insert(id, source);
            let mut app = MatrixApp::new(doc).unwrap();
            let context = egui::Context::default();
            window_frame(&mut app, &context, Vec2::new(1400., 900.), vec![]);
            app.controller.select_objects(&[id]).unwrap();
            app.controller.top11_invoke(action).unwrap();
            app.controller.accept_world_point([0.; 3]).unwrap();
            if action == Top11Action::Rotate {
                app.controller.accept_world_point([1., 0., 0.]).unwrap();
            }
            app.hover = Some([0., 3., 0.]);
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1400., 900.),
                    )),
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            let painted = output.shapes.iter().any(|shape| {
                matches!(&shape.shape,
                egui::Shape::Circle(circle) if circle.fill == egui::Color32::from_rgb(0, 200, 130))
            });
            output.textures_delta.clear();
            assert!(painted, "missing {action:?} preview paint");
        }
    }

    #[test]
    fn top11_move_preview_uses_projected_snap_point() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        use lamynus_scene::{camera::Viewport, workspace::ViewId};
        for project in [false, true] {
            for [x, y] in [[3., 2.], [-3., 2.], [3., -2.], [-3., -2.]] {
                let entity = Entity::new("source", Geometry::Point([-4., -4., 0.]), None);
                let id = entity.id;
                let target = Entity::new("snap", Geometry::Point([x, y, 5.]), None);
                let target_id = target.id;
                let mut doc = Document::with_template_tolerance("projected preview");
                doc.entities.insert(id, entity);
                doc.entities.insert(target_id, target);
                let mut app = MatrixApp::new(doc).unwrap();
                app.controller.select_objects(&[id]).unwrap();
                app.controller.workspace.active = ViewId::LookingDown;
                app.set_object_snaps_enabled(true);
                app.set_snap_enabled(lamynus_scene::osnap::SnapKind::Point, true);
                app.controller.set_project(project);
                app.controller.top11_invoke(Top11Action::Move).unwrap();
                app.controller.accept_world_point([0.; 3]).unwrap();
                let context = egui::Context::default();
                let size = Vec2::new(1400., 900.);
                for _ in 0..3 {
                    window_frame(&mut app, &context, size, vec![]);
                }
                let top_rect = app.view_rects[&ViewId::LookingDown];
                let top_viewport = Viewport {
                    origin: [top_rect.min.x as f64, top_rect.min.y as f64],
                    size: [top_rect.width() as f64, top_rect.height() as f64],
                };
                let top_camera = app
                    .controller
                    .view_cameras()
                    .into_iter()
                    .find(|(title, _, _)| *title == "Looking Down")
                    .unwrap()
                    .1;
                let cursor = top_camera
                    .project([x, y, 5.], top_viewport)
                    .unwrap()
                    .unwrap()
                    .screen;
                let cursor = egui::pos2(cursor[0] as f32, cursor[1] as f32);
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(cursor)],
                );
                assert_eq!(app.snap.as_ref().and_then(|s| s.root), Some(target_id));
                let rect = app.view_rects[&ViewId::ThroughFinger];
                let viewport = Viewport {
                    origin: [rect.min.x as f64, rect.min.y as f64],
                    size: [rect.width() as f64, rect.height() as f64],
                };
                let camera = app
                    .controller
                    .view_cameras()
                    .into_iter()
                    .find(|(title, _, _)| *title == "Through Finger")
                    .unwrap()
                    .1;
                let expected = camera
                    .project([x - 4., y - 4., if project { 0. } else { 5. }], viewport)
                    .unwrap()
                    .unwrap()
                    .screen;
                let mut output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| app.show(ui),
                );
                let painted = output.shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.fill == egui::Color32::from_rgb(0, 200, 130)
                    && (circle.center.x as f64 - expected[0]).abs() < 0.1
                    && (circle.center.y as f64 - expected[1]).abs() < 0.1)
                });
                output.textures_delta.clear();
                assert!(
                    painted,
                    "preview is not at projected snap point, Project={project}"
                );
                window_frame(&mut app, &context, size, pointer(cursor, true));
                window_frame(&mut app, &context, size, pointer(cursor, false));
                let entity = &app.controller.document().entities[&id];
                let Geometry::Point(point) = entity.geometry else {
                    panic!("point")
                };
                let actual = entity.placement.point(point).unwrap();
                let wanted = [x - 4., y - 4., if project { 0. } else { 5. }];
                assert!(
                    (0..3).all(|i| (actual[i] - wanted[i]).abs() < 1e-8),
                    "Project={project}: {actual:?}"
                );
            }
        }
    }

    #[test]
    fn top11_move_uses_hovered_view_cplane_before_and_after_click() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        use lamynus_scene::{camera::Viewport, workspace::ViewId};
        for action in [Top11Action::Move, Top11Action::Duplicate] {
            for [x, z] in [[3., 2.], [-3., 2.], [3., -2.], [-3., -2.]] {
                let entity = Entity::new("source", Geometry::Point([0.; 3]), None);
                let id = entity.id;
                let mut doc = Document::with_template_tolerance("inactive viewport move");
                doc.entities.insert(id, entity);
                let mut app = MatrixApp::new(doc).unwrap();
                app.controller.workspace.active = ViewId::LookingDown;
                app.controller.select_objects(&[id]).unwrap();
                app.controller.top11_invoke(action).unwrap();
                app.controller.accept_world_point([0.; 3]).unwrap();
                app.snap_state.settings.enabled = 0;
                let context = egui::Context::default();
                let size = Vec2::new(1400., 900.);
                for _ in 0..3 {
                    window_frame(&mut app, &context, size, vec![]);
                }
                let rect = app.view_rects[&ViewId::ThroughFinger];
                let viewport = Viewport {
                    origin: [rect.min.x as f64, rect.min.y as f64],
                    size: [rect.width() as f64, rect.height() as f64],
                };
                let camera = app
                    .controller
                    .view_cameras()
                    .into_iter()
                    .find(|(title, _, _)| *title == "Through Finger")
                    .unwrap()
                    .1;
                let target = [x, 0., z];
                let p = camera.project(target, viewport).unwrap().unwrap().screen;
                let cursor = egui::pos2(p[0] as f32, p[1] as f32);
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(cursor)],
                );
                let hover = app
                    .hover
                    .expect("hover point on the pointed viewport CPlane");
                assert!(
                    (0..3).all(|i| (hover[i] - target[i]).abs() < 1e-4),
                    "hover={hover:?}, target={target:?}"
                );
                assert_eq!(app.controller.workspace.active, ViewId::LookingDown);
                let mut output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| app.show(ui),
                );
                let painted = output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.fill == egui::Color32::from_rgb(0, 200, 130) && circle.center.distance(cursor) < 0.1));
                output.textures_delta.clear();
                assert!(painted, "preview must be under the pointer: {target:?}");
                window_frame(&mut app, &context, size, pointer(cursor, true));
                window_frame(&mut app, &context, size, pointer(cursor, false));
                if action == Top11Action::Duplicate {
                    app.controller.submit("").unwrap();
                }
                let result = if action == Top11Action::Duplicate {
                    app.controller
                        .document()
                        .entities
                        .values()
                        .find(|entity| entity.id != id)
                        .unwrap()
                } else {
                    &app.controller.document().entities[&id]
                };
                let actual = result.placement.point([0.; 3]).unwrap();
                assert!(
                    (0..3).all(|i| (actual[i] - target[i]).abs() < 1e-4),
                    "actual={actual:?}, target={target:?}"
                );
                assert_eq!(app.controller.workspace.active, ViewId::ThroughFinger);
            }
        }
    }

    #[test]
    fn top11_rotation_and_mirror_preview_use_hovered_view_plane() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        use lamynus_scene::{camera::Viewport, workspace::ViewId};
        for action in [Top11Action::Mirror, Top11Action::Rotate] {
            let entity = Entity::new("source", Geometry::Point([1., 0., 0.]), None);
            let id = entity.id;
            let mut doc = Document::with_template_tolerance("inactive view transform");
            doc.entities.insert(id, entity);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.workspace.active = ViewId::LookingDown;
            app.controller.select_objects(&[id]).unwrap();
            app.controller.top11_invoke(action).unwrap();
            app.controller.submit("Copy=No").unwrap();
            app.controller.accept_world_point([0.; 3]).unwrap();
            if action == Top11Action::Rotate {
                app.controller.accept_world_point([1., 0., 0.]).unwrap();
            }
            app.snap_state.settings.enabled = 0;
            let context = egui::Context::default();
            let size = Vec2::new(1400., 900.);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let rect = app.view_rects[&ViewId::ThroughFinger];
            let viewport = Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(title, _, _)| *title == "Through Finger")
                .unwrap()
                .1;
            let screen = |p| {
                let q = camera.project(p, viewport).unwrap().unwrap().screen;
                egui::pos2(q[0] as f32, q[1] as f32)
            };
            let cursor = screen([0., 0., 3.]);
            let expected = if action == Top11Action::Mirror {
                [-1., 0., 0.]
            } else {
                [0., 0., 1.]
            };
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(cursor)],
            );
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            let painted = output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.fill == egui::Color32::from_rgb(0, 200, 130) && circle.center.distance(screen(expected)) < 0.1));
            output.textures_delta.clear();
            assert!(painted, "{action:?} preview");
            window_frame(&mut app, &context, size, pointer(cursor, true));
            window_frame(&mut app, &context, size, pointer(cursor, false));
            let entity = &app.controller.document().entities[&id];
            let Geometry::Point(point) = entity.geometry else {
                panic!("point")
            };
            let actual = entity.placement.point(point).unwrap();
            assert!(
                (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-4),
                "{action:?} {actual:?}"
            );
        }
    }

    #[test]
    fn top11_parallel_view_ray_cannot_reuse_stale_hover() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        use lamynus_scene::{
            camera::{CPlane, CPlanePreset},
            workspace::ViewId,
        };
        let entity = Entity::new("source", Geometry::Point([0.; 3]), None);
        let id = entity.id;
        let mut doc = Document::new("parallel view");
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app.controller
            .workspace
            .views
            .get_mut(&ViewId::ThroughFinger)
            .unwrap()
            .cplane = CPlane::preset(CPlanePreset::Top);
        app.controller.top11_invoke(Top11Action::Move).unwrap();
        app.controller.accept_world_point([0.; 3]).unwrap();
        app.snap_state.settings.enabled = 0;
        let before = app.controller.document().clone();
        let context = egui::Context::default();
        let size = Vec2::new(1400., 900.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        app.hover = Some([5., 5., 0.]);
        app.hover_view = Some(ViewId::LookingDown);
        let cursor = app.view_rects[&ViewId::ThroughFinger].center();
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::PointerMoved(cursor)],
        );
        assert!(app.hover.is_none(), "hover={:?} snap={:?} view={:?}", app.hover, app.snap, app.hover_view);
        window_frame(&mut app, &context, size, pointer(cursor, true));
        window_frame(&mut app, &context, size, pointer(cursor, false));
        assert_eq!(app.controller.document(), &before);
        assert!(app.controller.is_running());
    }

    #[test]
    fn top11_inactive_view_projected_snap_matches_preview_and_commit() {
        use lamynus_core::{geometry::Geometry, model::Entity, top11::Top11Action};
        use lamynus_scene::{camera::Viewport, workspace::ViewId};
        for project in [false, true] {
            let source = Entity::new("source", Geometry::Point([-4., 0., -4.]), None);
            let id = source.id;
            let snap = Entity::new("snap", Geometry::Point([3., 2., 5.]), None);
            let snap_id = snap.id;
            let mut doc = Document::with_template_tolerance("inactive view project snap");
            doc.entities.insert(id, source);
            doc.entities.insert(snap_id, snap);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.workspace.active = ViewId::LookingDown;
            app.set_object_snaps_enabled(true);
                app.set_snap_enabled(lamynus_scene::osnap::SnapKind::Point, true);
                app.controller.set_project(project);
            app.controller.select_objects(&[id]).unwrap();
            app.controller.top11_invoke(Top11Action::Move).unwrap();
            app.controller.accept_world_point([0.; 3]).unwrap();
            let context = egui::Context::default();
            let size = Vec2::new(1400., 900.);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let screen = |app: &MatrixApp, view: ViewId, p| {
                let rect = app.view_rects[&view];
                let viewport = Viewport {
                    origin: [rect.min.x as f64, rect.min.y as f64],
                    size: [rect.width() as f64, rect.height() as f64],
                };
                let camera = app
                    .controller
                    .view_cameras()
                    .into_iter()
                    .find(|(title, _, _)| *title == view.title())
                    .unwrap()
                    .1;
                let q = camera.project(p, viewport).unwrap().unwrap().screen;
                egui::pos2(q[0] as f32, q[1] as f32)
            };
            let cursor = screen(&app, ViewId::ThroughFinger, [3., 2., 5.]);
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(cursor)],
            );
            assert_eq!(app.snap.as_ref().and_then(|s| s.root), Some(snap_id));
            let expected = [-1., if project { 0. } else { 2. }, 1.];
            let expected_screen = screen(&app, ViewId::SideView, expected);
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            let painted = output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.fill == egui::Color32::from_rgb(0, 200, 130) && circle.center.distance(expected_screen) < 0.1));
            output.textures_delta.clear();
            assert!(painted, "Project={project} preview");
            window_frame(&mut app, &context, size, pointer(cursor, true));
            window_frame(&mut app, &context, size, pointer(cursor, false));
            let entity = &app.controller.document().entities[&id];
            let Geometry::Point(point) = entity.geometry else {
                panic!("point")
            };
            let actual = entity.placement.point(point).unwrap();
            assert!(
                (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-8),
                "Project={project}: {actual:?}"
            );
        }
    }

    fn pointer(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]
    }

    #[test]
    fn dragging_a_menu_to_the_right_edge_docks_it_and_shows_the_hidden_dock() {
        let size = Vec2::new(1280., 720.);
        let context = egui::Context::default();
        let mut app = MatrixApp::new(Document::new("drop zone")).unwrap();
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        assert!(app.right_dock_rect.is_none());
        assert!(app.drop_preview.is_none());
        let before = app.view_rects.clone();
        let canvas = before.values().copied().reduce(|a, b| a.union(b)).unwrap();
        let at = egui::pos2(canvas.max.x - 6., canvas.center().y);

        // Drag in progress: the preview offers the right column without moving
        // any viewport.
        app.begin_section_drag(dock_layout::RIGHT_DOCK_FIXTURE);
        window_frame(&mut app, &context, size, pointer(at, true));
        let preview = app.drop_preview.expect("preview while dragging");
        assert_eq!(
            preview.target,
            crate::panel_ops::DropTarget::Place {
                side: crate::panel_ops::ColumnSide::Right,
                index: 0
            }
        );
        assert!(preview.indicator.is_some(), "the drop shows an indicator");
        assert!(app.right_dock_rect.is_none());
        assert_eq!(app.view_rects, before, "the overlay must not reflow");

        // Release inside the strip docks the menu right.
        window_frame(&mut app, &context, size, pointer(at, false));
        assert_eq!(
            app.dock.right_sections(),
            vec![dock_layout::RIGHT_DOCK_FIXTURE]
        );
        assert!(app.drop_preview.is_none());
        assert!(app.section_drag().is_none());
        window_frame(&mut app, &context, size, vec![]);
        assert!(app.right_dock_rect.is_some(), "dock appears the next frame");

        // The last menu leaving hides the dock again.
        assert!(app.dock_menu_section(dock_layout::RIGHT_DOCK_FIXTURE, DockSide::Left));
        window_frame(&mut app, &context, size, vec![]);
        window_frame(&mut app, &context, size, vec![]);
        assert!(app.right_dock_rect.is_none());
        assert!(app.dock.right_sections().is_empty());
    }

    #[test]
    fn a_window_under_1200_points_offers_no_dock_strip_and_floats_instead() {
        let size = Vec2::new(1100., 720.);
        let context = egui::Context::default();
        let mut app = MatrixApp::new(Document::new("narrow drop")).unwrap();
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let right_view = app
            .view_rects
            .values()
            .copied()
            .max_by(|a, b| a.max.x.total_cmp(&b.max.x))
            .unwrap();
        let at = egui::pos2(right_view.max.x - 6., right_view.center().y);
        app.begin_section_drag(dock_layout::RIGHT_DOCK_FIXTURE);
        window_frame(&mut app, &context, size, pointer(at, true));
        let preview = app.drop_preview.expect("preview while dragging");
        assert!(
            matches!(preview.target, crate::panel_ops::DropTarget::Float { .. }),
            "no strip under 1200 points: {:?}",
            preview.target
        );
        window_frame(&mut app, &context, size, pointer(at, false));
        assert!(app.dock.right_sections().is_empty());
        assert_eq!(
            app.dock.floating_sections(),
            vec![dock_layout::RIGHT_DOCK_FIXTURE]
        );
    }

    #[test]
    fn view_selection_requests_cmd_focus_without_erasing_numeric_input() {
        let mut app = MatrixApp::new(Document::new("view focus")).unwrap();
        app.controller
            .dispatch(LINE, InvocationOrigin::Cmd)
            .unwrap();
        app.transcript.set_draft("12.5,3,");
        app.focus_cmd = false;
        app.controller.workspace.maximized = Some(ViewId::LookingDown);
        app.activate_view(ViewId::SideView);
        assert!(app.focus_cmd);
        assert_eq!(app.transcript.draft(), "12.5,3,");
        assert_eq!(app.controller.workspace.active, ViewId::SideView);
        assert_eq!(app.controller.workspace.maximized, Some(ViewId::SideView));
        assert!(app.controller.document().entities.is_empty());
        assert_eq!(app.controller.coordinator().undo_len(), 0);
    }

    #[test]
    fn tools_menu_hides_only_vendor_libraries_and_keeps_printing_on_page_one() {
        let tools = category_palette("Tools");
        assert_eq!(tools.len(), 31);
        let visible: Vec<_> = tools.iter().copied()
            .filter(|code| menu_icon_visible("Tools", code))
            .collect();
        assert_eq!(visible.len(), 29);
        assert!(!visible.contains(&"BuilderBermarkLibrary"));
        assert!(!visible.contains(&"BuilderStullerFindingsLibrary"));
        assert_eq!(visible[17], "Builder3dPrinting");
        assert!(menu_icon_visible("File", "FileStullerSubmit"));
    }

    #[test]
    fn top11_tab_lists_the_eleven_action_icons() {
        assert!(TABS.contains(&"Top 11"));
        let palette = toolbar_palette("Top 11");
        assert_eq!(palette.len(), 11);
        for action in lamynus_core::top11::Top11Action::ALL {
            assert!(palette.contains(&action.icon()), "{action:?}");
        }
    }

    #[test]
    fn added_toolbar_groups_use_real_authored_icon_bindings() {
        let mut app = MatrixApp::new(Document::new("toolbar groups")).unwrap();
        for tab in [
            "Set View",
            "Display",
            "Visibility",
            "Mesh Tools",
            "Drafting",
            "SubD",
            "Emboss",
            "Sculpt",
        ] {
            let palette = toolbar_palette(tab);
            assert!(!palette.is_empty(), "{tab}");
            for icon in palette {
                assert!(crate::icons::icon_name(icon).is_some(), "{tab}: {icon}");
            }
            app.toolbar_tab = TABS.iter().position(|item| *item == tab).unwrap();
            narrow_frame(&mut app, false);
        }
        assert_eq!(
            toolbar_palette("Emboss"),
            &[
                "Clay Emboss",
                "Emboss Resources",
                "Emboss Texture Creator",
                "Emboss Raster to Vector",
                "Emboss Text on Curve",
                "Emboss Decimator",
            ]
        );
        assert_eq!(
            crate::icons::feature_for("Emboss Resources"),
            Some("LAMYNUS-EMBOSS-014")
        );
        assert_eq!(
            crate::icons::feature_for("Emboss Decimator"),
            Some("LAMYNUS-EMBOSS-015")
        );
        assert_eq!(
            toolbar_palette("Sculpt"),
            &[
                "Sculpt",
                "Sculpt Brush",
                "Sculpt Crease",
                "Sculpt Flatten",
                "Sculpt Inflate",
                "Sculpt Pinch",
                "Sculpt Smooth",
                "Sculpt Twist",
                "Sculpt Drag",
            ]
        );
        assert!(
            toolbar_palette("Sculpt")
                .iter()
                .all(|name| crate::icons::feature_for(name).is_none())
        );
        assert!(app.controller.document().entities.is_empty());
        assert_eq!(app.controller.coordinator().undo_len(), 0);
    }

    #[test]
    fn top11_tab_renders_without_mutating_the_document() {
        let mut app = MatrixApp::new(Document::new("top11 chrome")).unwrap();
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Top 11").unwrap();
        narrow_frame(&mut app, false);
        assert!(app.controller.document().entities.is_empty());
        assert_eq!(app.controller.coordinator().undo_len(), 0);
    }

    #[test]
    fn command_toolbar_slots_are_75_percent_of_previous_responsive_size() {
        let mut app = MatrixApp::new(Document::new("toolbar size")).unwrap();
        let context = egui::Context::default();
        for size in [Vec2::new(1280., 720.), Vec2::new(1920., 1080.)] {
            for _ in 0..3 {
                toolbar_frame(&mut app, &context, size, vec![]);
            }
            let previous = (dock_layout::ICON_BASE_EDGE * app.screen_icon_scale)
                .clamp(dock_layout::ICON_MIN_EDGE, 32.)
                .round();
            assert!((app.toolbar_icon_edge - previous * 0.75).abs() < 0.01);
            let new = app.file_toolbar_rects[&crate::file_lifecycle::FileKind::New];
            assert!((new.width() - previous * 0.75).abs() < 0.01);
            assert!(((new.width() - 2.25) - (previous - 3.) * 0.75).abs() < 0.01);
        }
    }

    #[test]
    fn standard_toolbar_new_unavailable_icons_render_without_dispatch() {
        assert_eq!(
            &toolbar_palette("Standard")[..32],
            &[
                "New",
                "Open",
                "Save",
                "FilePrint",
                "Standard Document Properties",
                "Standard Cut",
                "Standard Copy",
                "Standard Paste",
                "Undo",
                "Standard Pan",
                "Standard Rotate View",
                "ViewZoomZoomDynamic",
                "ViewZoomZoomWindow",
                "Fit",
                "ViewZoomZoomSelected",
                "Standard Undo View",
                "Standard Four Views",
                "Standard Right View",
                "Standard CPlane Origin",
                "Standard Object Snaps",
                "Standard Select All",
                "Standard Hide Objects",
                "Standard Lock Objects",
                "Layers",
                "ObjectProperties",
                "Standard Shade",
                "Shaded",
                "Standard Render",
                "Standard Spotlight",
                "RhinoOptions",
                "Standard Linear Dimension",
                "Standard Help",
            ]
        );
        for name in &toolbar_palette("Standard")[..32] {
            assert!(
                crate::icons::icon_name(name).is_some(),
                "missing icon for {name}"
            );
        }
        let mut app = MatrixApp::new(Document::new("standard toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Standard").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        for name in [
            "Standard Document Properties",
            "Standard Cut",
            "Standard Copy",
            "Standard Paste",
            "Standard Pan",
            "Standard Rotate View",
            "Standard Undo View",
            "Standard Four Views",
            "Standard Right View",
            "Standard CPlane Origin",
            "Standard Object Snaps",
            "Standard Select All",
            "Standard Hide Objects",
            "Standard Lock Objects",
            "Standard Shade",
            "Standard Render",
            "Standard Spotlight",
            "Standard Linear Dimension",
            "Standard Help",
        ] {
            assert!(crate::icons::icon_name(name).is_some(), "{name}");
            assert!(crate::icons::feature_for(name).is_none(), "{name}");
            let rect: Rect = context.memory(|m| {
                m.data
                    .get_temp(egui::Id::new(("toolbar-test", "Standard", &name)))
                    .unwrap()
            });
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            assert!(!app.controller.is_running(), "{name}");
            assert!(app.controller.document().entities.is_empty(), "{name}");
        }
    }

    #[test]
    fn visibility_toolbar_keeps_reference_order_and_unavailable_commands_inert() {
        let names = toolbar_palette("Visibility");
        assert_eq!(
            names,
            &[
                "Visibility Hide Objects",
                "Visibility Show Objects",
                "Visibility Show Selected Objects",
                "Visibility Invert Selection and Hide",
                "Visibility Swap Hidden Objects",
                "Visibility Lock Objects",
                "Visibility Unlock Objects",
                "Visibility Unlock Selected Objects",
                "Visibility Invert Selection and Lock",
                "Visibility Swap Locked Objects",
                "Visibility Invert and Hide Control Points",
                "Visibility Hide Control Points",
                "Visibility Add Clipping Plane",
                "Visibility Disable Clipping Plane",
                "Visibility Hide A",
                "Visibility Hide B",
                "Visibility Hide C",
                "Visibility Hide Custom",
            ]
        );
        let mut app = MatrixApp::new(Document::new("visibility toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Visibility").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        for name in names {
            assert!(crate::icons::icon_name(name).is_some(), "{name}");
            assert!(crate::icons::feature_for(name).is_none(), "{name}");
            let rect: Rect = context.memory(|m| {
                m.data
                    .get_temp(egui::Id::new(("toolbar-test", "Visibility", name)))
                    .unwrap()
            });
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            assert!(!app.controller.is_running(), "{name}");
            assert!(app.controller.document().entities.is_empty(), "{name}");
        }
    }

    #[test]
    fn display_toolbar_switches_only_active_view_with_existing_view_owner() {
        use lamynus_scene::workspace::DisplayMode;
        assert_eq!(
            toolbar_palette("Display"),
            &[
                "Wireframe",
                "Shaded",
                "Standard Shade",
                "Display Rendered Viewport",
                "Dial_Ghosted",
                "Display X-Ray Viewport",
                "Dial_Tech Shade",
                "Display Pen Viewport",
                "Display Artistic Viewport",
                "Display Render Mesh Settings",
                "Display Flat Shade",
                "ShadeSelectedOnlyON",
                "Display Object Shading",
                "ViewCaptureToFile",
                "Visibility Add Clipping Plane",
                "Visibility Disable Clipping Plane",
                "Display Panel",
            ]
        );
        let mut app = MatrixApp::new(Document::new("display toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Display").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        let target = app.controller.workspace.active;
        let original = app.controller.workspace.views.clone();
        for (name, mode) in [
            ("Shaded", DisplayMode::Shaded),
            ("Dial_Ghosted", DisplayMode::Ghosted),
            ("Wireframe", DisplayMode::Wireframe),
        ] {
            let rect: Rect = context.memory(|m| {
                m.data
                    .get_temp(egui::Id::new(("toolbar-test", "Display", &name)))
                    .unwrap()
            });
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            assert_eq!(app.controller.workspace.views[&target].mode, mode, "{name}");
            for (id, view) in &original {
                if *id != target {
                    assert_eq!(app.controller.workspace.views[id], *view);
                }
            }
            assert_eq!(app.controller.coordinator().undo_len(), 0);
        }
    }

    #[test]
    fn display_toolbar_new_unavailable_buttons_are_inert() {
        let mut app = MatrixApp::new(Document::new("display disabled")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Display").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        for name in [
            "Display Rendered Viewport",
            "Display X-Ray Viewport",
            "Display Pen Viewport",
            "Display Artistic Viewport",
            "Display Render Mesh Settings",
            "Display Flat Shade",
            "Display Object Shading",
            "Display Panel",
        ] {
            assert!(crate::icons::feature_for(name).is_none(), "{name}");
            let rect: Rect = context.memory(|m| {
                m.data
                    .get_temp(egui::Id::new(("toolbar-test", "Display", &name)))
                    .unwrap()
            });
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            assert!(!app.controller.is_running(), "{name}");
            assert!(app.controller.document().entities.is_empty(), "{name}");
        }
    }

    #[test]
    fn solid_unimplemented_rib_and_slab_remain_unavailable() {
        for name in ["SolidRib", "SolidSlab"] {
            assert!(crate::menu_catalog::SOLID.contains(&name), "{name}");
            let feature = crate::icons::feature_for(name).expect("palette binding");
            assert!(Controller::availability(feature).is_err(), "{name}");
        }
    }

    #[test]
    fn emboss_toolbar_unsupported_buttons_do_not_dispatch() {
        let mut app = MatrixApp::new(Document::new("emboss toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Standard").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Emboss").unwrap();
        toolbar_frame(&mut app, &context, size, vec![]);
        let rects: Vec<Rect> = toolbar_palette("Emboss")
            .iter()
            .map(|name| {
                context.memory(|m| {
                    m.data
                        .get_temp(egui::Id::new(("toolbar-test", "Emboss", name)))
                        .unwrap()
                })
            })
            .collect();
        assert!(rects[1].left() - rects[0].right() > rects[2].left() - rects[1].right());
        for (name, rect) in toolbar_palette("Emboss").iter().zip(rects) {
            if let Some(feature) = crate::icons::feature_for(name) {
                assert!(Controller::availability(feature).is_err(), "{name}");
            }
            let at = rect.center();
            toolbar_frame(&mut app, &context, size, pointer(at, true));
            toolbar_frame(&mut app, &context, size, pointer(at, false));
            assert!(
                !app.controller.is_running(),
                "{name} dispatched unexpectedly"
            );
            assert!(app.controller.document().entities.is_empty(), "{name}");
            assert_eq!(app.controller.coordinator().undo_len(), 0, "{name}");
        }
    }

    #[test]
    fn sculpt_toolbar_retains_reference_separator() {
        let mut app = MatrixApp::new(Document::new("sculpt toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Sculpt").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        let rects: Vec<Rect> = toolbar_palette("Sculpt")
            .iter()
            .map(|name| {
                context.memory(|m| {
                    m.data
                        .get_temp(egui::Id::new(("toolbar-test", "Sculpt", name)))
                        .unwrap()
                })
            })
            .collect();
        assert!(rects[1].left() - rects[0].right() > rects[2].left() - rects[1].right());
    }

    #[test]
    fn subd_flyouts_preserve_catalog_and_open_from_toolbar() {
        let names = [
            "SubD Primitives",
            "SubD Creation",
            "SubD Edition",
            "SubD Selection",
        ];
        let all: Vec<_> = names
            .iter()
            .flat_map(|name| subd_flyout_items(name).copied())
            .collect();
        let original: std::collections::BTreeSet<_> =
            crate::menu_catalog::SUBD.iter().copied().collect();
        let grouped: std::collections::BTreeSet<_> = all.iter().copied().collect();
        assert_eq!(grouped, original);
        assert_eq!(
            all.len(),
            grouped.len(),
            "every original icon appears exactly once"
        );

        let mut app = MatrixApp::new(Document::new("subd toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "SubD").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        for name in names {
            let rect: Rect = context.memory(|m| {
                m.data
                    .get_temp(egui::Id::new(("toolbar-test", "SubD", &name)))
                    .unwrap()
            });
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            assert!(egui::Popup::is_any_open(&context), "{name} opens a flyout");
            assert!(!app.controller.is_running());
            egui::Popup::close_all(&context);
            toolbar_frame(&mut app, &context, size, vec![]);
        }
    }

    #[test]
    fn set_view_toolbar_matches_zoom_prompts_and_preserves_the_document() {
        let mut app = MatrixApp::new(Document::new("set view toolbar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.toolbar_tab = TABS.iter().position(|tab| *tab == "Set View").unwrap();
        for _ in 0..3 {
            toolbar_frame(&mut app, &context, size, vec![]);
        }
        let rects: Vec<Rect> = toolbar_palette("Set View")
            .iter()
            .map(|name| {
                context.memory(|m| {
                    m.data
                        .get_temp(egui::Id::new(("toolbar-test", "Set View", name)))
                        .unwrap()
                })
            })
            .collect();
        let before = app.controller.document().clone();
        for (name, rect) in toolbar_palette("Set View").iter().zip(rects) {
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), true));
            toolbar_frame(&mut app, &context, size, pointer(rect.center(), false));
            if matches!(*name, "ViewZoomZoomDynamic" | "ViewZoomZoomWindow") {
                let mut cmd = MatrixApp::new(before.clone()).unwrap();
                cmd.controller.submit(name).unwrap();
                assert!(app.controller.is_running(), "{name}");
                assert_eq!(app.controller.prompt_text(), cmd.controller.prompt_text(), "{name}");
                app.controller.cancel();
            } else {
                assert!(!app.controller.is_running(), "{name}");
            }
            assert_eq!(app.controller.document(), &before, "{name}");
            assert_eq!(app.controller.coordinator().undo_len(), 0, "{name}");
        }
    }

    #[test]
    fn top11_ringrail_sidebar_click_builds_and_undoes_a_rail() {
        use lamynus_core::geometry::{Curve, Geometry};
        let mut app =
            MatrixApp::new(Document::with_template_tolerance("ring rail sidebar")).unwrap();
        let before = app.controller.document().clone();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let ring = context.memory(|memory| {
            memory
                .data
                .get_temp::<Rect>(egui::Id::new(("top11-sidebar", &"RingRail")))
                .expect("ring rail icon")
                .center()
        });
        window_frame(&mut app, &context, size, pointer(ring, true));
        window_frame(&mut app, &context, size, pointer(ring, false));
        assert!(app.controller.builder().is_some());
        app.controller.submit("Diameter=20").unwrap();
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let sidebar = app.sidebar_content_rect.unwrap().center();
        window_frame(
            &mut app,
            &context,
            size,
            vec![
                egui::Event::PointerMoved(sidebar),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -600.),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..4 {
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(sidebar)],
            );
        }
        let apply = context.memory(|memory| {
            memory
                .data
                .get_temp::<Rect>(egui::Id::new("builder-apply-test"))
                .expect("builder Apply")
                .center()
        });
        window_frame(&mut app, &context, size, pointer(apply, true));
        window_frame(&mut app, &context, size, pointer(apply, false));
        let after = app.controller.document().clone();
        assert_eq!(after.entities.len(), 1);
        assert_eq!(after.history.recipes.len(), 1);
        let Geometry::Curve(Curve::Circle { radius, .. }) =
            &after.entities.values().next().unwrap().geometry
        else {
            panic!("ring rail circle")
        };
        assert_eq!(*radius, 10.);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document(), &after);
    }

    #[test]
    fn compact_category_captions_fit_and_keep_short_names_in_both_languages() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter();
            for names in [CATEGORIES, [
                "Đường cong", "Bề mặt", "Khối", "Biến đổi", "SubD", "Chạm",
                "Dựng mẫu", "Công cụ", "Đá", "Ổ đá", "Dao cắt", "Kết xuất",
            ]] {
                for width in [35., 48., 66., 110.] {
                    let mut seen = std::collections::HashSet::new();
                    for name in names {
                        let mut font = FontId::proportional(13.);
                        let full_width = painter.layout_no_wrap(name.to_owned(), font.clone(), PANEL_INK).size().x;
                        let caption = category_caption(painter, name, &mut font, width, true);
                        assert!(seen.insert(caption));
                        if full_width <= width {
                            assert_eq!(caption, name);
                        }
                        if name == "Transform" && width == 35. {
                            assert_eq!(caption, "Trans");
                        }
                        let actual = painter.layout_no_wrap(caption.to_owned(), font, PANEL_INK).size().x;
                        assert!(actual <= width + 1., "{name}: {caption} {actual} > {width}");
                    }
                }
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn main_menu_category_targets_are_separated_and_clickable_at_the_edges() {
        for height in [720., 1000.] {
            let mut app = MatrixApp::new(Document::new("category targets")).unwrap();
            let context = egui::Context::default();
            let size = Vec2::new(1280., height);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let mut targets: Vec<_> = (0..CATEGORIES.len())
                .map(|i| (i, app.main_category_rect(i).unwrap()))
                .collect();
            targets.sort_by(|a, b| a.1.top().total_cmp(&b.1.top())
                .then(a.1.left().total_cmp(&b.1.left())));
            for row in targets.chunks_exact(2) {
                assert_eq!(row[0].1.top(), row[1].1.top());
                assert!(row[1].1.left() - row[0].1.right() >= 3.);
            }
            assert!(targets.windows(3).all(|w| w[2].1.top() - w[0].1.bottom() >= 3.));
            for (i, rect) in targets {
                assert!(rect.width() >= 43. && rect.height() >= 26.);
                let at = if i % 2 == 0 {
                    rect.left_top() + Vec2::splat(2.)
                } else {
                    rect.right_bottom() - Vec2::splat(2.)
                };
                window_frame(&mut app, &context, size, pointer(at, true));
                window_frame(&mut app, &context, size, pointer(at, false));
                assert_eq!(app.main_category, i, "{}", CATEGORIES[i]);
            }
        }
    }

    #[test]
    fn top11_sidebar_uses_two_rows_under_the_palette() {
        let mut app = MatrixApp::new(Document::new("top11 sidebar")).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let names = toolbar_palette("Top 11");
        assert_eq!(names.len(), 11);
        let rects: Vec<Rect> = names
            .iter()
            .map(|name| {
                context.memory(|memory| {
                    memory
                        .data
                        .get_temp(egui::Id::new(("top11-sidebar", name)))
                        .expect("sidebar icon")
                })
            })
            .collect();
        let sidebar = app.sidebar_content_rect.unwrap();
        let layers = app.section_rect("layers").unwrap();
        let nav = app.main_category_rect(11).unwrap();
        assert!(rects[0].left() <= nav.left() + 0.5);
        for rect in &rects {
            assert!(rect.left() >= sidebar.left() && rect.right() <= sidebar.right());
            assert!(rect.top() > nav.bottom() && rect.bottom() <= layers.top());
        }
        for row in rects.chunks(6) {
            assert!(row.iter().all(|r| (r.top() - row[0].top()).abs() < 0.1));
            assert!(row.windows(2).all(|p| p[0].right() <= p[1].left()));
        }
        assert!(rects[5].bottom() < rects[6].top());
        assert_eq!(
            names[..6],
            [
                "Duplicate",
                "EditPoints",
                "ControlPoints",
                "Mirror",
                "Move",
                "Rotate"
            ]
        );
        assert!(app.controller.document().entities.is_empty());
    }

    #[test]
    fn trim_many_viewport_click_targets_a_curve() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        let mut doc = Document::with_template_tolerance("trim viewport");
        let line = |name, start, end| {
            Entity::new(
                name,
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 20.],
                }),
                None,
            )
        };
        let first = line("first", [-10., 0., 0.], [10., 0., 0.]);
        let second = line("second", [-10., 4., 0.], [10., 4., 0.]);
        let cutter = line("cutter", [0., -5., 0.], [0., 10., 0.]);
        let (first_id, second_id, cutter_id) = (first.id, second.id, cutter.id);
        for entity in [first, second, cutter] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller
            .select_objects(&[first_id, second_id, cutter_id])
            .unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([5., 0., 0.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        let Geometry::Curve(first_curve) = &app.controller.document().entities[&first_id].geometry
        else {
            panic!("curve")
        };
        let Geometry::Curve(second_curve) =
            &app.controller.document().entities[&second_id].geometry
        else {
            panic!("curve")
        };
        assert!(
            (lamynus_core::curve_ops::arc_length(first_curve, app.controller.coordinator().limits())
                .unwrap()
                - 10.)
                .abs()
                < 1e-7
        );
        assert!(
            (lamynus_core::curve_ops::arc_length(second_curve, app.controller.coordinator().limits())
                .unwrap()
                - 20.)
                .abs()
                < 1e-7
        );
        let screen = camera
            .project([-5., 0., 0.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        assert!(!app.controller.document().entities.contains_key(&first_id));
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        let Geometry::Curve(curve) = &app.controller.document().entities[&first_id].geometry else {
            panic!("curve")
        };
        assert!(
            (lamynus_core::curve_ops::arc_length(curve, app.controller.coordinator().limits())
                .unwrap()
                - 10.)
                .abs()
                < 1e-7
        );
        app.controller.undo().unwrap();
        let Geometry::Curve(curve) = &app.controller.document().entities[&first_id].geometry else {
            panic!("curve")
        };
        assert!(
            (lamynus_core::curve_ops::arc_length(curve, app.controller.coordinator().limits())
                .unwrap()
                - 20.)
                .abs()
                < 1e-7
        );
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn split_isocurve_picks_selected_surface_in_viewport() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        let limits = lamynus_core::budget::Limits::default();
        let surface = lamynus_core::surface_kernel::plane(
            [0., 0., 3.],
            [1., 0., 0.],
            [0., 1., 0.],
            10.,
            20.,
            &limits,
        )
        .unwrap();
        let target = Entity::new("surface", Geometry::Surface(surface), None);
        let id = target.id;
        let mut doc = Document::with_template_tolerance("isocurve viewport");
        doc.entities.insert(id, target);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller
            .top11_invoke(lamynus_core::top11::Top11Action::Split)
            .unwrap();
        app.controller.submit("Isocurve").unwrap();
        app.controller.submit("V").unwrap();
        app.controller.submit("Shrink=Yes").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([2., 6., 3.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while app.controller.isocurve_face_verification_pending() || app.controller.isocurve_build_worker_pending() {
            assert!(std::time::Instant::now() < deadline);
            window_frame(&mut app, &context, size, vec![]);
        }
        assert!(!app.controller.document().entities.contains_key(&id), "{} / {}",app.status_line(),app.controller.prompt());
        assert_eq!(app.controller.document().entities.len(), 2);
        for entity in app.controller.document().entities.values() {
            let Geometry::Surface(surface) = &entity.geometry else {
                panic!("surface")
            };
            let [low, high] = surface.domain[0];
            assert!(high <= 0.21 || low >= 0.19, "{low} {high}");
            assert!((surface.knots[0][0] - low).abs() < 1e-8);
            assert!((*surface.knots[0].last().unwrap() - high).abs() < 1e-8);
        }
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.contains_key(&id));
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn split_isocurve_picks_brep_face_in_viewport() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let profile = Profile::new(vec![
            [0., 0., 3.],
            [10., 0., 3.],
            [10., 20., 3.],
            [0., 20., 3.],
        ])
        .unwrap();
        let face = creation::planar(&profile, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("face", fixtures.body(face), None);
        let id = target.id;
        let mut doc = Document::with_template_tolerance("brep isocurve viewport");
        doc.entities.insert(id, target);
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller
            .top11_invoke(lamynus_core::top11::Top11Action::Split)
            .unwrap();
        app.controller.submit("Isocurve").unwrap();
        app.controller.submit("Both").unwrap();
        app.controller.submit("Shrink=Yes").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([2., 6., 3.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        assert!(!app.controller.document().entities.contains_key(&id));
        assert_eq!(app.controller.document().entities.len(), 4);
        let area: f64 = app
            .controller
            .document()
            .entities
            .values()
            .map(|e| {
                let Geometry::Brep(brep) = &e.geometry else {
                    panic!("BRep")
                };
                let bounds =
                    lamynus_kernel::measurement::face_underlying_bounds(brep, &limits).unwrap();
                assert!((bounds[1] - bounds[0]) < 10.0001 && (bounds[3] - bounds[2]) < 20.0001);
                creation::measure(brep, &limits).unwrap().area_mm2
            })
            .sum();
        assert!((area - 200.).abs() < 1e-6);
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.contains_key(&id));
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn split_isocurve_picks_curved_face_in_viewport() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Primitive};
        let limits = lamynus_core::budget::Limits::default();
        let body = creation::primitive(
            Primitive::Cylinder {
                radius_mm: 5.,
                height_mm: 10.,
            },
            creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .unwrap();
        let side = (0..creation::measure(&body, &limits).unwrap().faces)
            .map(|i| {
                lamynus_kernel::editing::extract_face(
                    &body,
                    i,
                    creation::DEFAULT_DEFLECTION_MM,
                    &limits,
                )
                .unwrap()
            })
            .find(|face| {
                (creation::measure(face, &limits).unwrap().area_mm2 - 100. * std::f64::consts::PI)
                    .abs()
                    < 1e-5
            })
            .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("cylinder side", fixtures.body(side), None);
        let id = target.id;
        let mut doc = Document::with_template_tolerance("curved isocurve viewport");
        doc.entities.insert(id, target);
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("Split").unwrap();
        app.controller.submit("Isocurve").unwrap();
        app.controller.submit("U").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Through Finger")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Through Finger")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([0., 5., 5.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        assert!(!app.controller.document().entities.contains_key(&id));
        assert_eq!(app.controller.document().entities.len(), 2);
        for entity in app.controller.document().entities.values() {
            let Geometry::Brep(brep) = &entity.geometry else {
                panic!("BRep")
            };
            assert!(
                (creation::measure(brep, &limits).unwrap().area_mm2 - 50. * std::f64::consts::PI)
                    .abs()
                    < 0.5
            );
        }
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.contains_key(&id));
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn split_surface_select_cutter_via_viewport() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let profile = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let face = creation::planar(&profile, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("face", fixtures.body(face), None);
        let cutter = Entity::new(
            "cutter",
            Geometry::Curve(Curve::Line {
                start: [0., -15., 0.],
                end: [0., 15., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let ids = [target.id, cutter.id];
        let mut doc = Document::with_template_tolerance("split surface viewport");
        for entity in [target, cutter] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&[ids[0]]).unwrap();
        app.controller.submit("Split").unwrap();
        app.controller.submit("Shrink=Yes").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([0., 13., 0.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        app.controller.submit("").unwrap();
        assert!(!app.controller.document().entities.contains_key(&ids[0]));
        assert_eq!(app.controller.document().entities.len(), 3);
        for entity in app
            .controller
            .document()
            .entities
            .values()
            .filter(|e| e.id != ids[1])
        {
            let Geometry::Brep(brep) = &entity.geometry else {
                panic!("BRep")
            };
            let bounds = lamynus_kernel::measurement::face_underlying_bounds(brep, &limits).unwrap();
            assert!(
                (bounds[1] - bounds[0]).abs() <= 20.0001
                    && (bounds[3] - bounds[2]).abs() <= 20.0001
            );
        }
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.contains_key(&ids[0]));
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn split_polysurface_select_cutter_via_viewport() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        for along_seam in [false, true] {
            let face = |points| {
                creation::planar(
                    &Profile::new(points).unwrap(),
                    creation::DEFAULT_DEFLECTION_MM,
                    &limits,
                )
                .unwrap()
            };
            let left = face(vec![
                [-10., -10., 0.],
                [0., -10., 0.],
                [0., 10., 0.],
                [-10., 10., 0.],
            ]);
            let right = face(vec![
                [0., -10., 0.],
                [10., -10., 0.],
                [10., 10., 0.],
                [0., 10., 0.],
            ]);
            let joined = lamynus_kernel::editing::sew(
                &left,
                &right,
                0.001,
                creation::DEFAULT_DEFLECTION_MM,
                &limits,
            )
            .unwrap();
            let mut fixtures = crate::session::TestBreps::default();
            let target = Entity::new("joined", fixtures.body(joined), None);
            let (start, end, pick) = if along_seam {
                ([0., -15., 0.], [0., 15., 0.], [0., 13., 0.])
            } else {
                ([-15., 0., 0.], [15., 0., 0.], [13., 0., 0.])
            };
            let cutter = Entity::new(
                "cutter",
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                None,
            );
            let ids = [target.id, cutter.id];
            let mut doc = Document::with_template_tolerance("split polysurface viewport");
            for entity in [target, cutter] {
                doc.entities.insert(entity.id, entity);
            }
            let mut app = fixtures.app(doc).unwrap();
            app.controller.select_objects(&[ids[0]]).unwrap();
            app.controller
                .top11_invoke(lamynus_core::top11::Top11Action::Split)
                .unwrap();
            app.controller.submit("Shrink=Yes").unwrap();
            let context = egui::Context::default();
            let size = Vec2::new(1280., 720.);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let rect = app
                .view_rects
                .iter()
                .find(|(id, _)| id.title() == "Looking Down")
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(title, _, _)| *title == "Looking Down")
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = camera.project(pick, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
            app.controller.submit("").unwrap();
            assert!(!app.controller.document().entities.contains_key(&ids[0]));
            let pieces: Vec<_> = app
                .controller
                .document()
                .entities
                .values()
                .filter(|e| e.id != ids[1])
                .collect();
            assert_eq!(pieces.len(), 2);
            for piece in pieces {
                let Geometry::Brep(brep) = &piece.geometry else {
                    panic!("expected BRep")
                };
                let m = creation::measure(brep, &limits).unwrap();
                assert_eq!(m.faces, if along_seam { 1 } else { 2 });
                assert!((m.area_mm2 - 200.).abs() < 1e-6);
                for i in 0..m.faces {
                    let face = lamynus_kernel::editing::extract_face(
                        brep,
                        i,
                        creation::DEFAULT_DEFLECTION_MM,
                        &limits,
                    )
                    .unwrap();
                    let bounds =
                        lamynus_kernel::measurement::face_underlying_bounds(&face, &limits).unwrap();
                    assert!(
                        (bounds[1] - bounds[0]) <= 20.0001 && (bounds[3] - bounds[2]) <= 20.0001
                    );
                }
            }
            app.controller.undo().unwrap();
            assert!(app.controller.document().entities.contains_key(&ids[0]));
        }
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_surface_regions_via_viewport_clicks() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let profile = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let face = creation::planar(
            &profile,
            creation::DEFAULT_DEFLECTION_MM,
            &lamynus_core::budget::Limits::default(),
        )
        .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("face", fixtures.body(face), None);
        let line = |name, start, end| {
            Entity::new(
                name,
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                None,
            )
        };
        let a = line("vertical", [0., -12., 0.], [0., 12., 0.]);
        let b = line("horizontal", [-12., 0., 0.], [12., 0., 0.]);
        let ids = [target.id, a.id, b.id];
        let mut doc = Document::with_template_tolerance("trim surface viewport");
        for entity in [target, a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for (point, area) in [([-5., -5., 0.], 300.), ([5., 5., 0.], 200.)] {
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
            let Geometry::Brep(brep) = &app.controller.document().entities[&ids[0]].geometry else {
                panic!("face")
            };
            let actual = creation::measure(brep, app.controller.coordinator().limits())
                .unwrap()
                .area_mm2;
            assert!((actual - area).abs() < 1e-6, "{actual}");
        }
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        app.controller.undo().unwrap();
        let Geometry::Brep(brep) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("face")
        };
        assert!(
            (creation::measure(brep, app.controller.coordinator().limits())
                .unwrap()
                .area_mm2
                - 400.)
                .abs()
                < 1e-6
        );
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_surface_and_curve_via_viewport_clicks() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let profile = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let face = creation::planar(
            &profile,
            creation::DEFAULT_DEFLECTION_MM,
            &lamynus_core::budget::Limits::default(),
        )
        .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("face", fixtures.body(face), None);
        let line = |name, start, end| {
            Entity::new(
                name,
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                None,
            )
        };
        let a = line("vertical", [0., -12., 0.], [0., 12., 0.]);
        let b = line("horizontal", [-12., 0., 0.], [12., 0., 0.]);
        let ids = [target.id, a.id, b.id];
        let mut doc = Document::with_template_tolerance("trim mixed viewport");
        for entity in [target, a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for point in [[0., -5., 0.], [-5., -5., 0.]] {
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        let Geometry::Brep(brep) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("face")
        };
        let actual = creation::measure(brep, app.controller.coordinator().limits())
            .unwrap()
            .area_mm2;
        assert!((actual - 200.).abs() < 1e-6, "{actual}");
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        app.controller.undo().unwrap();
        let Geometry::Brep(brep) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("face")
        };
        assert!(
            (creation::measure(brep, app.controller.coordinator().limits())
                .unwrap()
                .area_mm2
                - 400.)
                .abs()
                < 1e-6
        );
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_two_surfaces_via_viewport_clicks() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let horizontal = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let vertical = Profile::new(vec![
            [-10., 0., -10.],
            [10., 0., -10.],
            [10., 0., 10.],
            [-10., 0., 10.],
        ])
        .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let a = Entity::new(
            "horizontal",
            fixtures.body(
                creation::planar(&horizontal, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap(),
            ),
            None,
        );
        let b = Entity::new(
            "vertical",
            fixtures.body(
                creation::planar(&vertical, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap(),
            ),
            None,
        );
        let ids = [a.id, b.id];
        let mut doc = Document::with_template_tolerance("mutual surfaces viewport");
        for entity in [a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        for (title, point, id) in [
            ("Looking Down", [0., -5., 0.], ids[0]),
            ("Through Finger", [0., 0., -5.], ids[1]),
        ] {
            let rect = app
                .view_rects
                .iter()
                .find(|(view, _)| view.title() == title)
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(view, _, _)| *view == title)
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
            let Geometry::Brep(face) = &app.controller.document().entities[&id].geometry else {
                panic!("face")
            };
            assert!((creation::measure(face, &limits).unwrap().area_mm2 - 200.).abs() < 1e-6);
        }
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        app.controller.undo().unwrap();
        for id in ids {
            let Geometry::Brep(face) = &app.controller.document().entities[&id].geometry else {
                panic!("face")
            };
            assert!((creation::measure(face, &limits).unwrap().area_mm2 - 400.).abs() < 1e-6);
        }
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_multiple_surfaces_and_curve_via_viewport_clicks() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let horizontal = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let vertical = Profile::new(vec![
            [-10., 0., -10.],
            [10., 0., -10.],
            [10., 0., 10.],
            [-10., 0., 10.],
        ])
        .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let a = Entity::new(
            "horizontal",
            fixtures.body(
                creation::planar(&horizontal, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap(),
            ),
            None,
        );
        let b = Entity::new(
            "vertical",
            fixtures.body(
                creation::planar(&vertical, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap(),
            ),
            None,
        );
        let curve = Entity::new(
            "curve",
            Geometry::Curve(Curve::Line {
                start: [0., -12., 0.],
                end: [0., 12., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let ids = [a.id, b.id, curve.id];
        let mut doc = Document::with_template_tolerance("mixed mutual viewport");
        for entity in [a, b, curve] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        for (title, point) in [
            ("Looking Down", [0., -5., 0.]),
            ("Looking Down", [-5., -5., 0.]),
            ("Through Finger", [5., 0., -5.]),
        ] {
            let rect = app
                .view_rects
                .iter()
                .find(|(view, _)| view.title() == title)
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(view, _, _)| *view == title)
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        for id in &ids[..2] {
            let Geometry::Brep(face) = &app.controller.document().entities[id].geometry else {
                panic!("face")
            };
            assert!((creation::measure(face, &limits).unwrap().area_mm2 - 200.).abs() < 1e-6);
        }
        app.controller.submit("").unwrap();
        for _ in 0..3 {
            app.controller.undo().unwrap();
        }
        for id in &ids[..2] {
            let Geometry::Brep(face) = &app.controller.document().entities[id].geometry else {
                panic!("face")
            };
            assert!((creation::measure(face, &limits).unwrap().area_mm2 - 400.).abs() < 1e-6);
        }
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_multiface_brep_and_curve_via_viewport_clicks() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let left = Profile::new(vec![
            [-10., -10., 0.],
            [0., -10., 0.],
            [0., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let right = Profile::new(vec![
            [0., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [0., 10., 0.],
        ])
        .unwrap();
        let left = creation::planar(&left, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let right = creation::planar(&right, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let joined = lamynus_kernel::editing::sew(
            &left,
            &right,
            1e-6,
            creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let target = Entity::new("face", fixtures.body(joined), None);
        let line = |name, start, end| {
            Entity::new(
                name,
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                None,
            )
        };
        let a = line("vertical", [-6., -12., 0.], [-6., 12., 0.]);
        let b = line("horizontal", [-12., 0., 0.], [12., 0., 0.]);
        let ids = [target.id, a.id, b.id];
        let mut doc = Document::with_template_tolerance("multiface trim viewport");
        for entity in [target, a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for point in [[-8., -5., 0.], [-6., 5., 0.], [-8., 5., 0.]] {
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        let Geometry::Brep(face) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("face")
        };
        let measure = creation::measure(face, &limits).unwrap();
        assert_eq!(measure.faces, 2);
        assert!(
            (measure.area_mm2 - 260.).abs() < 1e-6,
            "{}",
            measure.area_mm2
        );
        app.controller.submit("").unwrap();
        for _ in 0..3 {
            app.controller.undo().unwrap();
        }
        let Geometry::Brep(face) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("face")
        };
        assert!((creation::measure(face, &limits).unwrap().area_mm2 - 400.).abs() < 1e-6);
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_two_multiface_breps_and_curve_via_viewport_clicks() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let face = |points| {
            creation::planar(
                &Profile::new(points).unwrap(),
                creation::DEFAULT_DEFLECTION_MM,
                &limits,
            )
            .unwrap()
        };
        let join = |a, b| {
            lamynus_kernel::editing::sew(&a, &b, 1e-6, creation::DEFAULT_DEFLECTION_MM, &limits)
                .unwrap()
        };
        let a = join(
            face(vec![
                [-10., -10., 0.],
                [0., -10., 0.],
                [0., 10., 0.],
                [-10., 10., 0.],
            ]),
            face(vec![
                [0., -10., 0.],
                [10., -10., 0.],
                [10., 10., 0.],
                [0., 10., 0.],
            ]),
        );
        let b = join(
            face(vec![
                [-10., 0., -10.],
                [0., 0., -10.],
                [0., 0., 10.],
                [-10., 0., 10.],
            ]),
            face(vec![
                [0., 0., -10.],
                [10., 0., -10.],
                [10., 0., 10.],
                [0., 0., 10.],
            ]),
        );
        let mut fixtures = crate::session::TestBreps::default();
        let a = Entity::new("horizontal", fixtures.body(a), None);
        let b = Entity::new("vertical", fixtures.body(b), None);
        let curve = Entity::new(
            "curve",
            Geometry::Curve(Curve::Line {
                start: [-6., -12., 0.],
                end: [-6., 12., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let ids = [a.id, b.id, curve.id];
        let mut doc = Document::with_template_tolerance("two multiface trim viewport");
        for entity in [a, b, curve] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        for (title, point) in [
            ("Through Finger", [-5., 0., -5.]),
            ("Looking Down", [-8., -5., 0.]),
            ("Looking Down", [-6., 5., 0.]),
            ("Looking Down", [-8., 5., 0.]),
        ] {
            let rect = app
                .view_rects
                .iter()
                .find(|(view, _)| view.title() == title)
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(view, _, _)| *view == title)
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        for (id, area) in [(ids[0], 260.), (ids[1], 300.)] {
            let Geometry::Brep(face) = &app.controller.document().entities[&id].geometry else {
                panic!("face")
            };
            let measured = creation::measure(face, &limits).unwrap();
            assert_eq!(measured.faces, 2);
            assert!(
                (measured.area_mm2 - area).abs() < 1e-6,
                "{}",
                measured.area_mm2
            );
        }
        app.controller.submit("").unwrap();
        for _ in 0..4 {
            app.controller.undo().unwrap();
        }
        for id in &ids[..2] {
            let Geometry::Brep(face) = &app.controller.document().entities[id].geometry else {
                panic!("face")
            };
            assert!((creation::measure(face, &limits).unwrap().area_mm2 - 400.).abs() < 1e-6);
        }
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_solid_boundary_via_viewport_click() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Primitive, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let solid = creation::primitive(
            Primitive::Box {
                x_mm: 10.,
                y_mm: 10.,
                z_mm: 10.,
            },
            creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .unwrap();
        let profile = Profile::new(vec![
            [5., -5., -5.],
            [5., 15., -5.],
            [5., 15., 15.],
            [5., -5., 15.],
        ])
        .unwrap();
        let cutter = creation::planar(&profile, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let a = Entity::new("solid", fixtures.body(solid), None);
        let b = Entity::new("cutter", fixtures.body(cutter), None);
        let ids = [a.id, b.id];
        let mut doc = Document::with_template_tolerance("solid trim viewport");
        for entity in [a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([2., 2., 10.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        let Geometry::Brep(face) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("BRep")
        };
        let measured = creation::measure(face, &limits).unwrap();
        assert_eq!(measured.solids, 0);
        assert!(
            (measured.area_mm2 - 550.).abs() < 1e-6,
            "{}",
            measured.area_mm2
        );
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        let Geometry::Brep(solid) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("BRep")
        };
        assert_eq!(creation::measure(solid, &limits).unwrap().solids, 1);
    }

    #[cfg(feature = "occt-brep")]
    #[test]
    fn trim_sphere_boundary_via_viewport_click() {
        use lamynus_core::geometry::Geometry;
        use lamynus_core::model::Entity;
        use lamynus_kernel::creation::{self, Primitive, Profile};
        let limits = lamynus_core::budget::Limits::default();
        let sphere = creation::primitive(
            Primitive::Sphere { radius_mm: 5. },
            creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .unwrap();
        let profile = Profile::new(vec![
            [-10., -10., 0.],
            [10., -10., 0.],
            [10., 10., 0.],
            [-10., 10., 0.],
        ])
        .unwrap();
        let cutter = creation::planar(&profile, creation::DEFAULT_DEFLECTION_MM, &limits).unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let a = Entity::new("sphere", fixtures.body(sphere), None);
        let b = Entity::new("cutter", fixtures.body(cutter), None);
        let ids = [a.id, b.id];
        let mut doc = Document::with_template_tolerance("sphere trim viewport");
        for entity in [a, b] {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = fixtures.app(doc).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.submit("Trim").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = camera
            .project([0., 3., 4.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        let Geometry::Brep(result) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("BRep")
        };
        let measure = creation::measure(result, &limits).unwrap();
        assert_eq!(measure.solids, 0);
        assert!(
            (measure.area_mm2 - 50. * std::f64::consts::PI).abs() < 1e-5,
            "{}",
            measure.area_mm2
        );
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        let Geometry::Brep(result) = &app.controller.document().entities[&ids[0]].geometry else {
            panic!("BRep")
        };
        assert_eq!(creation::measure(result, &limits).unwrap().solids, 1);
    }

    #[test]
    fn copy_and_mirror_cmd_widget_accept_typed_coordinates() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        for mirror in [false, true] {
            let entity = Entity::new(
                "source",
                Geometry::Curve(Curve::Line {
                    start: [2., 0., 0.],
                    end: [3., 0., 0.],
                    domain: [0., 1.],
                }),
                None,
            );
            let id = entity.id;
            let mut doc = Document::with_template_tolerance("typed cmd widget");
            doc.entities.insert(id, entity);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.select_objects(&[id]).unwrap();
            let before = app.controller.document().clone();
            let ctx = egui::Context::default();
            let size = Vec2::new(1280., 720.);
            app.focus_cmd = true;
            for _ in 0..3 {
                window_frame(&mut app, &ctx, size, vec![]);
            }
            let enter = || egui::Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            let words = if mirror {
                vec!["Mirror", "Copy=No", "W1,2,0", "@0,3,0"]
            } else {
                vec!["Copy", "W1,2,0", "@0,3,0"]
            };
            for word in words {
                window_frame(&mut app, &ctx, size, vec![egui::Event::Text(word.into())]);
                window_frame(&mut app, &ctx, size, vec![enter()]);
            }
            if !mirror {
                window_frame(&mut app, &ctx, size, vec![enter()]);
                let copy = app
                    .controller
                    .document()
                    .entities
                    .values()
                    .find(|e| e.id != id)
                    .unwrap();
                let p = copy.placement.point([0.; 3]).unwrap();
                assert!((p[1] - 3.).abs() < 1e-9, "{p:?}");
            } else {
                let Geometry::Curve(Curve::Line { start, end, .. }) =
                    &app.controller.document().entities[&id].geometry
                else {
                    panic!("line")
                };
                assert!(
                    start[0].abs() < 1e-9 && (end[0] + 1.).abs() < 1e-9,
                    "{start:?} {end:?}"
                );
            }
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document(), &before);
        }
    }

    #[test]
    fn split_point_cmd_widget_preserves_mode_after_object_selection() {
        let mut document = Document::with_template_tolerance("split point cmd");
        let entity = lamynus_core::model::Entity::new(
            "line",
            lamynus_core::geometry::Geometry::Curve(lamynus_core::geometry::Curve::Line {
                start: [0., 0., 0.],
                end: [10., 0., 0.],
                domain: [0., 10.],
            }),
            None,
        );
        let id = entity.id;
        document.entities.insert(id, entity);
        let mut app = MatrixApp::new(document).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        app.focus_cmd = true;
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let enter = || egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::Text("Split Point".into())],
        );
        window_frame(&mut app, &context, size, vec![enter()]);
        assert!(app.controller.top11_needs_object());
        let pos = app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Perspective")
            .expect("perspective viewport")
            .1
            .center();
        window_frame(&mut app, &context, size, pointer(pos, true));
        window_frame(&mut app, &context, size, pointer(pos, false));
        assert!(
            app.controller.selected().contains(&id),
            "viewport pick selects the line"
        );
        app.focus_cmd = true;
        window_frame(&mut app, &context, size, vec![]);
        window_frame(&mut app, &context, size, vec![enter()]);
        assert_eq!(
            app.controller.top11_prompt(),
            Some("pick a point on the curve")
        );
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::Text("W4,0,0".into())],
        );        window_frame(&mut app, &context, size, vec![enter()]);
        eprintln!(
            "DBG prompt={:?} with_options={:?} running={} entities={} transcript={:?}",
            app.controller.top11_prompt(),
            app.controller.prompt_with_options(),
            app.controller.is_running(),
            app.controller.document().entities.len(),
            app.transcript.text()
        );
        assert_eq!(app.controller.document().entities.len(), 2);
        let mut lengths: Vec<_> = app
            .controller
            .document()
            .entities
            .values()
            .map(|entity| {
                let lamynus_core::geometry::Geometry::Curve(curve) = &entity.geometry else {
                    panic!("curve")
                };
                lamynus_core::curve_ops::arc_length(curve, app.controller.coordinator().limits())
                    .unwrap()
            })
            .collect();
        lengths.sort_by(f64::total_cmp);
        assert!((lengths[0] - 4.).abs() < 1e-8 && (lengths[1] - 6.).abs() < 1e-8);
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.contains_key(&id));
    }

    #[test]
    fn top11_multi_split_cmd_undo_redo_from_clean_document() {
        let mut app =
            MatrixApp::new(Document::with_template_tolerance("split ui history")).unwrap();
        let mut ids = Vec::new();
        for (start, end) in [
            ("-10,0,0", "10,0,0"),
            ("-10,4,0", "10,4,0"),
            ("0,-5,0", "0,10,0"),
        ] {
            let before = app
                .controller
                .document()
                .entities
                .keys()
                .copied()
                .collect::<std::collections::BTreeSet<_>>();
            app.controller.submit("Line").unwrap();
            app.controller.submit(start).unwrap();
            app.controller.submit(end).unwrap();
            ids.push(
                *app.controller
                    .document()
                    .entities
                    .keys()
                    .find(|id| !before.contains(id))
                    .unwrap(),
            );
        }
        app.controller.select_objects(&ids[..2]).unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let split = context.memory(|memory| {
            memory
                .data
                .get_temp::<Rect>(egui::Id::new(("top11-sidebar", &"Split")))
                .expect("sidebar Split icon")
                .center()
        });
        window_frame(&mut app, &context, size, pointer(split, true));
        window_frame(&mut app, &context, size, pointer(split, false));
        assert!(app.controller.top11_needs_object(), "Split sidebar click");
        app.controller.top11_accept_object(ids[2]).unwrap();
        app.controller.submit("").unwrap();
        assert_eq!(app.controller.document().entities.len(), 5);
        assert_eq!(app.controller.coordinator().undo_len(), 4);

        app.focus_cmd = true;
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let enter = || egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::Text("Undo".into())],
        );
        window_frame(&mut app, &context, size, vec![enter()]);
        assert!(app.controller.history_worker_pending());
        settle_history(&mut app, &context, size);
        assert_eq!(
            app.controller.document().entities.len(),
            3,
            "CMD Undo restores both original targets"
        );
        assert!(
            ids.iter()
                .all(|id| app.controller.document().entities.contains_key(id))
        );
        assert_eq!(app.controller.coordinator().undo_len(), 3);
        assert_eq!(app.controller.coordinator().redo_len(), 1);
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::Text("Redo".into())],
        );
        window_frame(&mut app, &context, size, vec![enter()]);
        assert!(app.controller.history_worker_pending());
        settle_history(&mut app, &context, size);
        assert_eq!(
            app.controller.document().entities.len(),
            5,
            "CMD Redo restores all split pieces"
        );
        assert_eq!(app.controller.coordinator().undo_len(), 4);
        assert_eq!(app.controller.coordinator().redo_len(), 0);

        // Use the workspace's Icon History controls, independent of icon order or scaling.
        window_frame(&mut app, &context, size, vec![]);
        let undo: Rect = context.memory(|m| {
            m.data
                .get_temp(egui::Id::new(("icon-history-test", "Undo")))
                .unwrap()
        });
        let undo = undo.center();
        window_frame(&mut app, &context, size, pointer(undo, true));
        window_frame(&mut app, &context, size, pointer(undo, false));
        assert!(app.controller.history_worker_pending());
        assert_eq!(app.controller.document().entities.len(), 5);
        settle_history(&mut app, &context, size);
        assert_eq!(app.controller.document().entities.len(), 3, "toolbar Undo");
        assert_eq!(app.controller.coordinator().redo_len(), 1);
        let redo: Rect = context.memory(|m| {
            m.data
                .get_temp(egui::Id::new(("icon-history-test", "Redo")))
                .unwrap()
        });
        let redo = redo.center();
        window_frame(&mut app, &context, size, pointer(redo, true));
        window_frame(&mut app, &context, size, pointer(redo, false));
        assert!(app.controller.history_worker_pending());
        settle_history(&mut app, &context, size);
        assert_eq!(app.controller.document().entities.len(), 5, "toolbar Redo");
        assert_eq!(app.controller.coordinator().redo_len(), 0);
    }
    #[test]
    fn control_surface_grips_pointer_shift_delete_and_undo() {
        use lamynus_core::geometry::{Geometry, NurbsSurface};
        use lamynus_core::model::Entity;
        let surface = NurbsSurface {
            degree: [2, 2],
            size: [4, 4],
            poles: (0..4)
                .flat_map(|u| (0..4).map(move |v| [u as f64 * 10. - 15., v as f64 * 10. - 15., 0.]))
                .collect(),
            weights: vec![1.; 16],
            knots: [
                vec![0., 0., 0., 0.5, 1., 1., 1.],
                vec![0., 0., 0., 0.5, 1., 1., 1.],
            ],
            domain: [[0., 1.], [0., 1.]],
            periodic: [false, false],
            reversed: false,
        };
        let entity = Entity::new("surface", Geometry::Surface(surface), None);
        let id = entity.id;
        let mut doc = Document::with_template_tolerance("surface pointer delete");
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("PointsOn").unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(id, _)| id.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let handles = app.controller.top11_grip_handles().unwrap();
        let before = app.controller.document().clone();
        for index in 4..8 {
            let screen = camera
                .project(handles[index].point, viewport)
                .unwrap()
                .unwrap()
                .screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            assert!(rect.contains(pos));
            let modifiers = if index == 4 {
                Modifiers::NONE
            } else {
                Modifiers {
                    shift: true,
                    ..Modifiers::NONE
                }
            };
            for pressed in [true, false] {
                let events = vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers,
                    },
                ];
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                    events,
                    ..Default::default()
                };
                let _ = context.run_ui(raw, |ui| app.show(ui));
            }
            assert_eq!(app.selected_grips.len(), index - 3, "grip {index}");
        }
        let mut raw = egui::RawInput {
            events: vec![egui::Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        app.delete_selection_from_input(&context, &mut raw);
        let Geometry::Surface(edited) = &app.controller.document().entities[&id].geometry else {
            panic!("surface lost")
        };
        assert_eq!(edited.size, [3, 4]);
        let after = app.controller.document().clone();
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document(), &after);
    }

    #[test]
    fn mixed_object_selection_still_allows_pointer_grip_edit() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_scene::workspace::ViewId;
        for mode in ["PointsOn", "EditPtOn"] {
            let line = Entity::new(
                "line",
                Geometry::Curve(Curve::Line {
                    start: [0., 0., 0.],
                    end: [2., 0., 0.],
                    domain: [0., 1.],
                }),
                None,
            );
            let point = Entity::new("point", Geometry::Point([8., 0., 0.]), None);
            let ids = [line.id, point.id];
            let mut doc = Document::with_template_tolerance("mixed grip viewport");
            doc.entities.insert(ids[0], line);
            doc.entities.insert(ids[1], point);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.select_objects(&ids).unwrap();
            app.controller.submit(mode).unwrap();
            app.controller.workspace.active = ViewId::LookingDown;
            let context = egui::Context::default();
            let size = Vec2::new(1280., 720.);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let rect = *app
                .view_rects
                .iter()
                .find(|(v, _)| **v == ViewId::LookingDown)
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(title, _, _)| *title == "Looking Down")
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = |p| {
                let q = camera.project(p, viewport).unwrap().unwrap().screen;
                egui::pos2(q[0] as f32, q[1] as f32)
            };
            let start = screen([2., 0., 0.]);
            let end = screen([4., 1., 0.]);
            let before = app.controller.document().clone();
            assert_eq!(app.controller.top11_grip_handles().unwrap().len(), 2);
            window_frame(&mut app, &context, size, pointer(start, true));
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(end)],
            );
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(end)],
            );
            window_frame(&mut app, &context, size, pointer(end, false));
            let Geometry::Curve(Curve::Line { end, .. }) =
                &app.controller.document().entities[&ids[0]].geometry
            else {
                panic!("line")
            };
            assert!(
                (end[0] - 4.).abs() < 1e-4 && (end[1] - 1.).abs() < 1e-4,
                "{mode} {end:?}"
            );
            assert_eq!(
                app.controller.document().entities[&ids[1]],
                before.entities[&ids[1]]
            );
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document(), &before);
        }
    }

    #[test]
    fn grip_drag_cancels_on_context_change_and_escape() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_scene::workspace::ViewId;
        for scenario in [
            "selection",
            "geometry",
            "camera",
            "view",
            "plane",
            "maximize",
            "resize",
            "mode",
            "focus",
            "escape",
        ] {
            let make = |name, start, end| {
                Entity::new(
                    name,
                    Geometry::Curve(Curve::Line {
                        start,
                        end,
                        domain: [0., 1.],
                    }),
                    None,
                )
            };
            let first = make("first", [0., 0., 0.], [2., 0., 0.]);
            let second = make("second", [6., 0., 0.], [8., 0., 0.]);
            let ids = [first.id, second.id];
            let mut doc = Document::with_template_tolerance("grip lifecycle");
            doc.entities.insert(ids[0], first);
            doc.entities.insert(ids[1], second);
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.select_objects(&[ids[0]]).unwrap();
            app.controller.submit("PointsOn").unwrap();
            app.controller.workspace.active = ViewId::LookingDown;
            let context = egui::Context::default();
            let size = Vec2::new(1280., 720.);
            for _ in 0..3 {
                window_frame(&mut app, &context, size, vec![]);
            }
            let rect = *app
                .view_rects
                .iter()
                .find(|(v, _)| **v == ViewId::LookingDown)
                .unwrap()
                .1;
            let camera = app
                .controller
                .view_cameras()
                .into_iter()
                .find(|(title, _, _)| *title == "Looking Down")
                .unwrap()
                .1;
            let viewport = lamynus_scene::camera::Viewport {
                origin: [rect.min.x as f64, rect.min.y as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let screen = |p| {
                let v = camera.project(p, viewport).unwrap().unwrap().screen;
                egui::pos2(v[0] as f32, v[1] as f32)
            };
            let start = screen([2., 0., 0.]);
            let end = screen([4., 1., 0.]);
            window_frame(&mut app, &context, size, pointer(start, true));
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(end)],
            );
            window_frame(
                &mut app,
                &context,
                size,
                vec![egui::Event::PointerMoved(end)],
            );
            assert!(app.grip_drag.is_some(), "{scenario}");
            match scenario {
                "selection" => app.controller.select_objects(&[ids[1]]).unwrap(),
                "geometry" => {
                    let h = app.grip_drag.as_ref().unwrap().handle;
                    app.controller.top11_move_grip(h, [3., 0., 0.]).unwrap();
                }
                "camera" => app
                    .controller
                    .workspace
                    .views
                    .get_mut(&ViewId::LookingDown)
                    .unwrap()
                    .camera
                    .zoom(2.)
                    .unwrap(),
                "view" => app.controller.workspace.active = ViewId::ThroughFinger,
                "plane" => app
                    .controller
                    .set_cplane_preset(lamynus_scene::camera::CPlanePreset::Front)
                    .unwrap(),
                "maximize" => app.controller.workspace.maximized = Some(ViewId::Perspective),
                "resize" => window_frame(&mut app, &context, size + egui::vec2(50., 0.), vec![]),
                "mode" => {
                    app.controller.submit("PointsOn").unwrap();
                }
                "focus" => {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                        focused: false,
                        ..Default::default()
                    };
                    let mut output = context.run_ui(raw, |ui| app.show(ui));
                    output.textures_delta.clear();
                }
                "escape" => window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }],
                ),
                _ => unreachable!(),
            }
            let expected = app.controller.document().clone();
            let undo = app.controller.coordinator().undo_len();
            window_frame(&mut app, &context, size, pointer(end, false));
            assert_eq!(
                app.controller.document(),
                &expected,
                "{scenario} committed a stale grip drag"
            );
            assert_eq!(app.controller.coordinator().undo_len(), undo, "{scenario}");
            assert!(app.grip_drag.is_none(), "{scenario}");
        }
    }

    #[test]
    fn grip_drag_parallel_construction_plane_reports_failure_without_losing_selection() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_scene::{
            camera::{CPlane, CPlanePreset},
            workspace::ViewId,
        };
        let entity = Entity::new(
            "line",
            Geometry::Curve(Curve::Line {
                start: [0.; 3],
                end: [2., 0., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let id = entity.id;
        let mut doc = Document::with_template_tolerance("parallel grip");
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("PointsOn").unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app.controller
            .workspace
            .views
            .get_mut(&ViewId::ThroughFinger)
            .unwrap()
            .cplane = CPlane::preset(CPlanePreset::Top);
        let handle = app
            .controller
            .top11_grip_handles()
            .unwrap()
            .into_iter()
            .find(|h| h.index == 1)
            .unwrap();
        app.selected_grips
            .push((handle, app.controller.document().revision));
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(v, _)| **v == ViewId::ThroughFinger)
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Through Finger")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let p = camera
            .project(handle.point, viewport)
            .unwrap()
            .unwrap()
            .screen;
        let start = egui::pos2(p[0] as f32, p[1] as f32);
        let end = start + egui::vec2(0., -25.);
        let before = app.controller.document().clone();
        window_frame(&mut app, &context, size, pointer(start, true));
        window_frame(
            &mut app,
            &context,
            size,
            vec![egui::Event::PointerMoved(end)],
        );
        window_frame(&mut app, &context, size, pointer(end, false));
        assert_eq!(app.controller.document(), &before);
        assert_eq!(app.controller.coordinator().undo_len(), 0);
        assert_eq!(app.controller.workspace.active, ViewId::LookingDown);
        assert_eq!(app.selected_grips.len(), 1);
        assert!(
            app.status.message().contains("construction plane"),
            "{}",
            app.status.message()
        );
    }

    #[test]
    fn grip_drag_uses_the_clicked_view_plane_when_another_view_is_active() {
        use lamynus_core::geometry::{Curve, Geometry, NurbsSurface};
        use lamynus_core::model::Entity;
        use lamynus_scene::{camera::CPlane, workspace::ViewId};
        let q = std::f64::consts::FRAC_1_SQRT_2;
        for surface in [false, true] {
            for mode in ["PointsOn", "EditPtOn"] {
                for (view_id, start, target, active, tilted) in [
                    (
                        ViewId::ThroughFinger,
                        [2., 0., 0.],
                        [2., 0., 2.],
                        ViewId::LookingDown,
                        false,
                    ),
                    (
                        ViewId::SideView,
                        [0., 2., 0.],
                        [0., 2., 2.],
                        ViewId::LookingDown,
                        false,
                    ),
                    (
                        ViewId::Perspective,
                        [2., 0., 0.],
                        [2., 2., 0.],
                        ViewId::LookingDown,
                        false,
                    ),
                    (
                        ViewId::LookingDown,
                        [2., 0., 2.],
                        [2. + 2. * q, -2., 2. + 2. * q],
                        ViewId::ThroughFinger,
                        true,
                    ),
                ] {
                    let offset = if tilted { [0., -3., 0.] } else { [0., 0., -3.] };
                    let geometry = if surface {
                        Geometry::Surface(NurbsSurface {
                            degree: [1, 1],
                            size: [2, 2],
                            poles: vec![
                                [0.; 3],
                                start,
                                offset,
                                std::array::from_fn(|i| start[i] + offset[i]),
                            ],
                            weights: vec![1.; 4],
                            knots: [vec![0., 0., 1., 1.], vec![0., 0., 1., 1.]],
                            domain: [[0., 1.], [0., 1.]],
                            periodic: [false, false],
                            reversed: false,
                        })
                    } else {
                        Geometry::Curve(Curve::Line {
                            start: [0.; 3],
                            end: start,
                            domain: [0., 1.],
                        })
                    };
                    let entity = Entity::new("view geometry", geometry, None);
                    let id = entity.id;
                    let mut doc = Document::with_template_tolerance("inactive view grip");
                    doc.entities.insert(id, entity);
                    let mut app = MatrixApp::new(doc).unwrap();
                    app.controller.select_objects(&[id]).unwrap();
                    app.controller.submit(mode).unwrap();
                    app.controller.workspace.active = active;
                    if tilted {
                        app.controller
                            .workspace
                            .views
                            .get_mut(&view_id)
                            .unwrap()
                            .cplane = CPlane {
                            origin: [0.; 3],
                            x: [q, 0., q],
                            y: [0., 1., 0.],
                            revision: 1,
                        };
                    }
                    let context = egui::Context::default();
                    let size = Vec2::new(1280., 720.);
                    for _ in 0..3 {
                        window_frame(&mut app, &context, size, vec![]);
                    }
                    let rect = *app
                        .view_rects
                        .iter()
                        .find(|(v, _)| **v == view_id)
                        .unwrap()
                        .1;
                    let camera = app
                        .controller
                        .view_cameras()
                        .into_iter()
                        .find(|(title, _, _)| *title == view_id.title())
                        .unwrap()
                        .1;
                    let viewport = lamynus_scene::camera::Viewport {
                        origin: [rect.min.x as f64, rect.min.y as f64],
                        size: [rect.width() as f64, rect.height() as f64],
                    };
                    let screen = |p| {
                        let a = camera.project(p, viewport).unwrap().unwrap().screen;
                        egui::pos2(a[0] as f32, a[1] as f32)
                    };
                    let from = screen(start);
                    let to = screen(target);
                    assert!(rect.contains(from) && rect.contains(to));
                    let before = app.controller.document().clone();
                    window_frame(&mut app, &context, size, pointer(from, true));
                    window_frame(
                        &mut app,
                        &context,
                        size,
                        vec![egui::Event::PointerMoved(to)],
                    );
                    window_frame(
                        &mut app,
                        &context,
                        size,
                        vec![egui::Event::PointerMoved(to)],
                    );
                    let preview = app
                        .grip_drag
                        .as_ref()
                        .expect("grip drag in clicked view")
                        .current;
                    assert!(
                        (0..3).all(|i| (preview[i] - target[i]).abs() < 1e-4),
                        "{view_id:?} {preview:?}"
                    );
                    assert_eq!(app.controller.document(), &before);
                    window_frame(&mut app, &context, size, pointer(to, false));
                    let point = match &app.controller.document().entities[&id].geometry {
                        Geometry::Curve(Curve::Line { end, .. }) => *end,
                        Geometry::Surface(s) => s.poles[1],
                        _ => panic!("geometry"),
                    };
                    assert!(
                        (0..3).all(|i| (point[i] - target[i]).abs() < 1e-4),
                        "{view_id:?} {mode} surface={surface} {point:?}"
                    );
                    assert_eq!(app.controller.workspace.active, view_id);
                    let after = app.controller.document().clone();
                    let path = std::env::temp_dir()
                        .join(format!("lamynus-view-grip-{}.lamx", uuid::Uuid::new_v4()));
                    lamynus_archive::Archive::save(
                        &path,
                        &after,
                        &lamynus_core::budget::Limits::default(),
                        &lamynus_core::transaction::Cancellation::default(),
                    )
                    .unwrap();
                    assert_eq!(
                        lamynus_archive::Archive::open(&path, &lamynus_core::budget::Limits::default())
                            .unwrap(),
                        after
                    );
                    std::fs::remove_file(path).unwrap();
                    app.controller.undo().unwrap();
                    assert_eq!(app.controller.document(), &before);
                    app.controller.redo().unwrap();
                    assert_eq!(app.controller.document(), &after);
                }
            }
        }
    }

    #[test]
    fn control_grip_pointer_drag_preserves_small_visible_motion() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        use lamynus_scene::{camera::Projection, workspace::ViewId};
        for mode in ["PointsOn", "EditPtOn"] {
            for delta in [[5e-10, 0.], [-5e-10, 0.], [0., 5e-10], [0., -5e-10]] {
                let entity = Entity::new(
                    "small line",
                    Geometry::Curve(Curve::Line {
                        start: [-2e-9, 0., 0.],
                        end: [2e-9, 0., 0.],
                        domain: [0., 1.],
                    }),
                    None,
                );
                let id = entity.id;
                let mut doc = Document::with_template_tolerance("small grip drag");
                doc.tolerance.as_mut().unwrap().absolute_mm = 1e-13;
                doc.entities.insert(id, entity);
                let mut app = MatrixApp::new(doc).unwrap();
                app.controller.select_objects(&[id]).unwrap();
                app.controller.submit(mode).unwrap();
                app.controller.workspace.active = ViewId::LookingDown;
                app.controller
                    .workspace
                    .views
                    .get_mut(&ViewId::LookingDown)
                    .unwrap()
                    .camera
                    .projection = Projection::Orthographic {
                    vertical_span_mm: 1e-8,
                };
                let context = egui::Context::default();
                let size = Vec2::new(1280., 720.);
                for _ in 0..3 {
                    window_frame(&mut app, &context, size, vec![]);
                }
                let rect = *app
                    .view_rects
                    .iter()
                    .find(|(v, _)| **v == ViewId::LookingDown)
                    .unwrap()
                    .1;
                let camera = app
                    .controller
                    .view_cameras()
                    .into_iter()
                    .find(|(title, _, _)| *title == "Looking Down")
                    .unwrap()
                    .1;
                let viewport = lamynus_scene::camera::Viewport {
                    origin: [rect.min.x as f64, rect.min.y as f64],
                    size: [rect.width() as f64, rect.height() as f64],
                };
                let target = [2e-9 + delta[0], delta[1], 0.];
                let from = camera
                    .project([2e-9, 0., 0.], viewport)
                    .unwrap()
                    .unwrap()
                    .screen;
                let to = camera.project(target, viewport).unwrap().unwrap().screen;
                let start = egui::pos2(from[0] as f32, from[1] as f32);
                let end = egui::pos2(to[0] as f32, to[1] as f32);
                assert!((end - start).length() > 8.);
                let before = app.controller.document().clone();
                window_frame(&mut app, &context, size, pointer(start, true));
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(end)],
                );
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(end)],
                );
                let preview = app.grip_drag.as_ref().expect("active grip preview").current;
                assert!((0..3).all(|i| (preview[i] - target[i]).abs() < 1e-11));
                assert_eq!(app.controller.document(), &before);
                window_frame(&mut app, &context, size, pointer(end, false));
                let Geometry::Curve(Curve::Line { end: line_end, .. }) =
                    &app.controller.document().entities[&id].geometry
                else {
                    panic!("line")
                };
                assert!(
                    (0..3).all(|i| (line_end[i] - target[i]).abs() < 1e-11),
                    "{mode} {line_end:?}"
                );
                let after = app.controller.document().clone();
                let file = std::env::temp_dir()
                    .join(format!("lamynus-small-grip-{}.lamx", uuid::Uuid::new_v4()));
                lamynus_archive::Archive::save(
                    &file,
                    &after,
                    &lamynus_core::budget::Limits::default(),
                    &lamynus_core::transaction::Cancellation::default(),
                )
                .unwrap();
                assert_eq!(
                    lamynus_archive::Archive::open(&file, &lamynus_core::budget::Limits::default())
                        .unwrap(),
                    after
                );
                std::fs::remove_file(file).unwrap();
                app.controller.undo().unwrap();
                assert_eq!(app.controller.document(), &before);
                app.controller.redo().unwrap();
                assert_eq!(app.controller.document(), &after);
                app.controller.undo().unwrap();
                let undo_depth = app.controller.coordinator().undo_len();
                let off_center = start + egui::vec2(1., 0.);
                window_frame(&mut app, &context, size, pointer(off_center, true));
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(end)],
                );
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(off_center)],
                );
                window_frame(&mut app, &context, size, pointer(off_center, false));
                assert_eq!(
                    app.controller.document(),
                    &before,
                    "returning the pointer to its press point must not edit the grip"
                );
                assert_eq!(app.controller.coordinator().undo_len(), undo_depth);
                let off_end = end + egui::vec2(1., 0.);
                window_frame(&mut app, &context, size, pointer(off_center, true));
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(off_end)],
                );
                window_frame(
                    &mut app,
                    &context,
                    size,
                    vec![egui::Event::PointerMoved(off_end)],
                );
                window_frame(&mut app, &context, size, pointer(off_end, false));
                let Geometry::Curve(Curve::Line { end: line_end, .. }) =
                    &app.controller.document().entities[&id].geometry
                else {
                    panic!("line")
                };
                assert!(
                    (0..3).all(|i| (line_end[i] - target[i]).abs() < 1e-11),
                    "off-center {mode} {line_end:?}"
                );
                app.controller.undo().unwrap();
                assert_eq!(app.controller.document(), &before);
            }
        }
    }

    /// A grip dragged onto a point of its own curve (the start of the polyline) lands on it
    /// through the End snap, so a curve can be closed by its grips; the gumball of the
    /// selected curve does not take the press on the grip.
    #[test]
    fn control_grip_drag_snaps_to_an_end_of_its_own_curve() {
        use lamynus_core::geometry::{Curve, Geometry, NurbsCurve};
        use lamynus_core::model::Entity;
        use lamynus_scene::workspace::ViewId;
        let curve = NurbsCurve {
            degree: 1,
            poles: vec![[0., 0., 0.], [10., 0., 0.], [10., 10., 0.]],
            weights: vec![1.; 3],
            knots: vec![0., 0., 1., 2., 2.],
            domain: [0., 2.],
            periodic: false,
            reversed: false,
            seam: None,
        };
        let entity = Entity::new("open polyline", Geometry::Curve(Curve::Nurbs(curve)), None);
        let id = entity.id;
        let mut doc = Document::with_template_tolerance("grip end snap");
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("PointsOn").unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app.snap_state.settings.enabled = lamynus_scene::osnap::SnapKind::End.bit();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app.view_rects.iter().find(|(v, _)| **v == ViewId::LookingDown).unwrap().1;
        let camera = app.controller.view_cameras().into_iter()
            .find(|(title, _, _)| *title == "Looking Down").unwrap().1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let screen = |p| {
            let v = camera.project(p, viewport).unwrap().unwrap().screen;
            egui::pos2(v[0] as f32, v[1] as f32)
        };
        // Press the last grip, let go 3 px from the first point.
        let start = screen([10., 10., 0.]);
        let near_first = screen([0., 0., 0.]) + egui::vec2(3., -2.);
        window_frame(&mut app, &context, size, pointer(start, true));
        for _ in 0..2 {
            window_frame(&mut app, &context, size, vec![egui::Event::PointerMoved(near_first)]);
        }
        assert!(app.grip_drag.is_some(), "the press on the grip drags it, not the gumball");
        window_frame(&mut app, &context, size, pointer(near_first, false));
        let Geometry::Curve(Curve::Nurbs(n)) = &app.controller.document().entities[&id].geometry
        else {
            panic!("curve")
        };
        assert_eq!(n.poles.last().copied(), Some([0., 0., 0.]), "{:?}", n.poles);
    }

    #[test]
    fn control_grip_pointer_drag_does_not_trigger_selection_band() {
        control_grip_drag(false);
    }

    #[test]
    fn control_grip_drag_with_press_and_motion_in_one_frame() {
        control_grip_drag(true);
    }

    fn control_grip_drag(fast: bool) {
        use lamynus_core::geometry::{Curve, Geometry, NurbsCurve};
        use lamynus_core::model::Entity;
        let curve = NurbsCurve {
            degree: 2,
            poles: vec![[-10., 0., 0.], [-5., 5., 0.], [5., 5., 0.], [10., 0., 0.]],
            weights: vec![1.; 4],
            knots: vec![0., 0., 0., 0.5, 1., 1., 1.],
            domain: [0., 1.],
            periodic: false,
            reversed: false,
            seam: None,
        };
        let entity = Entity::new("curve", Geometry::Curve(Curve::Nurbs(curve.clone())), None);
        let id = entity.id;
        let mut doc = Document::with_template_tolerance("grip drag viewport");
        doc.entities.insert(id, entity);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("PointsOn").unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let from = camera
            .project(curve.poles[1], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let to = camera
            .project([-3., 7., 0.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let start = egui::pos2(from[0] as f32, from[1] as f32);
        let end = egui::pos2(to[0] as f32, to[1] as f32);
        let mut down = pointer(start, true);
        if fast {
            app.controller.workspace.active = lamynus_scene::workspace::ViewId::ThroughFinger;
            down.push(egui::Event::PointerMoved(end));
        }
        window_frame(&mut app, &context, size, down);
        if !fast {
            for _ in 0..2 {
                window_frame(&mut app, &context, size, vec![egui::Event::PointerMoved(end)]);
            }
        }
        assert_eq!(app.controller.coordinator().undo_len(), 0);
        window_frame(&mut app, &context, size, pointer(end, false));
        assert!(app.controller.selected().contains(&id));
        let Geometry::Curve(Curve::Nurbs(result)) =
            &app.controller.document().entities[&id].geometry
        else {
            panic!("curve lost")
        };
        assert!(
            (0..3).all(|i| (result.poles[1][i] - [-3., 7., 0.][i]).abs() < 1e-4),
            "{:?}",
            result.poles[1]
        );
        app.controller.undo().unwrap();
        let Geometry::Curve(Curve::Nurbs(result)) =
            &app.controller.document().entities[&id].geometry
        else {
            panic!("curve lost")
        };
        assert_eq!(result, &curve);
    }

    #[test]
    fn duplicate_invalid_viewport_point_keeps_prompt_for_retry() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        let source = Entity::new(
            "line",
            Geometry::Curve(Curve::Line {
                start: [0., 0., 0.],
                end: [1., 0., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let id = source.id;
        let mut doc = Document::with_template_tolerance("duplicate retry pointer");
        doc.entities.insert(id, source);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("Copy UseLastDistance=Yes").unwrap();
        app.controller.accept_world_point([0.; 3]).unwrap();
        app.controller.accept_world_point([10., 0., 0.]).unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let pick = |world| {
            let p = camera.project(world, viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let invalid = pick([0., 0., 0.]);
        let before = app.controller.document().clone();
        window_frame(&mut app, &context, size, pointer(invalid, true));
        window_frame(&mut app, &context, size, pointer(invalid, false));
        assert_eq!(app.controller.document(), &before);
        assert!(app.controller.is_running());
        let valid = pick([0., 5., 0.]);
        window_frame(&mut app, &context, size, pointer(valid, true));
        window_frame(&mut app, &context, size, pointer(valid, false));
        assert_eq!(app.controller.document().entities.len(), 3);
        assert!(
            app.controller.document().entities.values().any(|e| (e
                .placement
                .point([0.; 3])
                .unwrap()[1]
                - 10.)
                .abs()
                < 1e-3)
        );
        app.controller.submit("").unwrap();
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
    }

    #[test]
    fn mirror_invalid_viewport_point_keeps_first_point_for_retry() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        let source = Entity::new(
            "line",
            Geometry::Curve(Curve::Line {
                start: [1., 0., 0.],
                end: [2., 0., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let id = source.id;
        let mut doc = Document::with_template_tolerance("mirror retry pointer");
        doc.entities.insert(id, source);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("Mirror").unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let pick = |world| {
            let p = camera.project(world, viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let origin = pick([0.; 3]);
        for _ in 0..2 {
            window_frame(&mut app, &context, size, pointer(origin, true));
            window_frame(&mut app, &context, size, pointer(origin, false));
        }
        assert!(app.controller.is_running());
        assert_eq!(app.controller.document().entities.len(), 1);
        let end = pick([0., 5., 0.]);
        window_frame(&mut app, &context, size, pointer(end, true));
        window_frame(&mut app, &context, size, pointer(end, false));
        assert_eq!(app.controller.document().entities.len(), 2);
        assert!(!app.controller.is_running());
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn mirror_block_with_viewport_points_keeps_definition() {
        use lamynus_core::{
            geometry::{Geometry, Transform},
            model::{Definition, Entity},
        };
        let leaf = Entity::new("point", Geometry::Point([1., 2., 0.]), None);
        let leaf_id = leaf.id;
        let def = Definition::new("block", vec![leaf]);
        let def_id = def.id;
        let mut block = Entity::new("instance", Geometry::Instance(def_id), None);
        block.placement = Transform::translation([4., 0., 0.]);
        let id = block.id;
        let mut doc = Document::with_template_tolerance("mirror block pointer");
        doc.definitions.insert(def_id, def);
        doc.entities.insert(id, block);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller
            .top11_invoke(lamynus_core::top11::Top11Action::Mirror)
            .unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for p in [[0., -5., 0.], [0., 5., 0.]] {
            let screen = camera.project(p, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        assert!(!app.controller.is_running());
        let doc = app.controller.document();
        assert_eq!(doc.entities.len(), 2);
        assert_eq!(doc.definitions.len(), 1);
        let copy = *app.controller.selected().iter().next().unwrap();
        let p = doc
            .member_transform(copy, &[leaf_id])
            .unwrap()
            .point([1., 2., 0.])
            .unwrap();
        assert!(
            (p[0] + 5.).abs() < 1e-3 && (p[1] - 2.).abs() < 1e-3,
            "{p:?}"
        );
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn join_loop_and_tail_selects_curves_via_viewport() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        let ends = [
            ([-15., -10., 0.], [-5., -10., 0.]),
            ([-5., -10., 0.], [5., -10., 0.]),
            ([-5., -10., 0.], [-5., 0., 0.]),
            ([-5., 0., 0.], [-15., 0., 0.]),
            ([-15., 0., 0.], [-5., -10., 0.]),
        ];
        let mut entities: Vec<_> = (0..5)
            .map(|_| {
                Entity::new(
                    "edge",
                    Geometry::Curve(Curve::Line {
                        start: [0.; 3],
                        end: [1., 0., 0.],
                        domain: [0., 1.],
                    }),
                    None,
                )
            })
            .collect();
        entities.sort_by_key(|e| e.id);
        for (e, (start, end)) in entities.iter_mut().zip(ends) {
            e.geometry = Geometry::Curve(Curve::Line {
                start,
                end,
                domain: [0., 1.],
            });
        }
        let mut doc = Document::with_template_tolerance("join pointer");
        for entity in entities {
            doc.entities.insert(entity.id, entity);
        }
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        app.controller.submit("Join").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for (i, (a, b)) in ends.iter().enumerate() {
            let point = std::array::from_fn(|j| (a[j] + b[j]) * 0.5);
            let screen = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(screen[0] as f32, screen[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
            assert_eq!(app.controller.selected().len(), i + 1, "selection {i}");
        }
        let before = app.controller.document().clone();
        app.controller.submit("").unwrap();
        let joined = app.controller.document().entities.values().next().unwrap();
        let Geometry::Curve(Curve::Polycurve { segments, .. }) = &joined.geometry else {
            panic!("polycurve")
        };
        assert_eq!(segments.len(), 5);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
    }

    #[test]
    fn join_toleranced_gap_uses_midpoint_after_viewport_selection() {
        use lamynus_core::geometry::{Curve, Geometry};
        use lamynus_core::model::Entity;
        let edge = |start, end| {
            Entity::new(
                "edge",
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                None,
            )
        };
        let a = edge([-10., 0., 0.], [0., 0., 0.]);
        let b = edge([0.0008, 0., 0.], [10., 0., 0.]);
        let mut doc = Document::with_template_tolerance("join midpoint pointer");
        doc.entities.insert(a.id, a);
        doc.entities.insert(b.id, b);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.workspace.active = lamynus_scene::workspace::ViewId::LookingDown;
        app.controller.submit("Join").unwrap();
        let context = egui::Context::default();
        let size = Vec2::new(1280., 720.);
        for _ in 0..3 {
            window_frame(&mut app, &context, size, vec![]);
        }
        let rect = *app
            .view_rects
            .iter()
            .find(|(view, _)| view.title() == "Looking Down")
            .unwrap()
            .1;
        let camera = app
            .controller
            .view_cameras()
            .into_iter()
            .find(|(title, _, _)| *title == "Looking Down")
            .unwrap()
            .1;
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        for point in [[-5., 0., 0.], [5., 0., 0.]] {
            let p = camera.project(point, viewport).unwrap().unwrap().screen;
            let pos = egui::pos2(p[0] as f32, p[1] as f32);
            window_frame(&mut app, &context, size, pointer(pos, true));
            window_frame(&mut app, &context, size, pointer(pos, false));
        }
        assert_eq!(app.controller.selected().len(), 2);
        let before = app.controller.document().clone();
        app.controller.submit("").unwrap();
        let Geometry::Curve(Curve::Polycurve { segments, .. }) = &app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap()
            .geometry
        else {
            panic!("polycurve")
        };
        let a = lamynus_core::curve_ops::curve_endpoints(
            &segments[0],
            &lamynus_core::budget::Limits::default(),
        )
        .unwrap()[1];
        let b = lamynus_core::curve_ops::curve_endpoints(
            &segments[1],
            &lamynus_core::budget::Limits::default(),
        )
        .unwrap()[0];
        assert!((a[0] - 0.0004).abs() < 1e-12 && (a[0] - b[0]).abs() < 1e-12);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
    }
}
