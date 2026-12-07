// SPDX-License-Identifier: LGPL-2.1-or-later
//! The add-on builder in the BUILDERS area below the Project Manager, and its viewport preview.
//!
//! The layout follows the Matrix builder idea (thumbnail on top, parameters below, one slider
//! for the parameter being tuned) but every parameter stays visible as a draggable/typable
//! field, so no parameter is hidden behind an icon. The same values are on the command line
//! (`Size=1.5 …`); both edit the one builder state owned by the controller.
use super::MatrixApp;
use super::chrome::PANEL_INK;
use crate::session::{
    AddonBuilder, display_value_tr, humanize_ident, localize_choice_label,
    localize_command_title, localize_description, localize_field_label,
};
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Vec2};
use om9_addons::settings::{Kind, SettingSpec, SettingValue, Unit};
use om9_scene::camera::{Camera, Viewport};

/// Preview outline colour (cyan, readable on the dark viewport and over white grids).
const PREVIEW: [u8; 4] = [64, 200, 255, 230];
/// Rubber band from the last point to the cursor.
const RUBBER: [u8; 4] = [255, 220, 90, 230];
const WARN: Color32 = Color32::from_rgb(255, 150, 120);

#[derive(Default)]
pub(crate) struct BuilderUi {
    pub rail_toolbar: Option<super::ring_rail_toolbar::RailToolbar>,
    pub rail_library_open: bool,
    pub rail_name: String,
    pub rail_edit_curve: Option<om9_core::geometry::Curve>,
    pub rail_edit_point: usize,
    pub rail_error: Option<String>,
    /// The parameter the slider is tuning (a numeric setting key).
    pub focus: Option<String>,
    /// The builder code last seen, to notice a builder opening or closing.
    pub seen: Option<String>,
    /// The prompt last written by the builder, so it is rewritten only when it changes.
    pub prompt: Option<String>,
    pub seen_metal: bool,
    pub metal_user_id: String,
    pub metal_user_name: String,
    pub metal_user_density: String,
    pub metal_user_provenance: String,
    pub metal_user_uncertainty: String,
    pub metal_editing: Option<String>,
    /// Active step (0..=2) for Award Ring Builder.
    pub award_step: u8,
    /// Quick-add stone size text for Eternity Band Gem List.
    pub et_add_size: String,
    /// Quick-add stone shape for Eternity Band Gem List.
    pub et_add_cut: String,
    /// Named preset buffer & store for Knot Builder grid Save/Open.
    pub knot_preset_name: String,
    pub knot_presets: std::collections::BTreeMap<String, (i64, i64, String)>,
}

fn numeric_range(spec: &SettingSpec) -> Option<(f64, f64, f64, Unit)> {
    match &spec.kind {
        Kind::Float {
            min,
            max,
            step,
            unit,
        } => {
            let (lo, hi) = (min.unwrap_or(0.0), max.unwrap_or(100.0));
            Some((lo, hi, step.unwrap_or((hi - lo) / 200.0).max(1e-4), *unit))
        }
        Kind::Int { min, max } => Some((
            min.unwrap_or(0) as f64,
            max.unwrap_or(100) as f64,
            1.0,
            Unit::None,
        )),
        _ => None,
    }
}

fn as_f64(v: &SettingValue) -> f64 {
    match v {
        SettingValue::Float(f) => *f,
        SettingValue::Int(i) => *i as f64,
        _ => 0.0,
    }
}

fn decimals(step: f64) -> usize {
    if step >= 1.0 {
        0
    } else if step >= 0.1 {
        1
    } else if step >= 0.01 {
        2
    } else {
        3
    }
}

impl MatrixApp {
    pub(super) fn ring_rail_confirmation_ui(&mut self, ctx: &egui::Context) {
        use crate::{command_options::CommandOptionInterface, session::ring_rail::ReplaceChoice};
        let Some(label) = self.controller.ring_rail_confirmation_label().map(str::to_owned) else { return; };
        let unavailable = self.controller.ring_rail_replace_unavailable();
        let mut choice = None;
        let mut painted = false;
        super::theme::modal(ctx, egui::Id::new("ring-rail-replace"))
            .show(ctx, |ui| {
                painted = !ui.is_sizing_pass();

                ui.set_width(340.);
                ui.heading(self.controller.tr().text("Replace Ring Rail?"));
                ui.label(format!("{}: {label}", self.controller.tr().text("Current Ring Rail")));
                ui.label(self.controller.tr().text("Yes replaces it. No creates an additional rail."));
                if let Some(reason) = unavailable { ui.colored_label(WARN, self.controller.tr().text(reason)); }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.add_enabled(unavailable.is_none(), egui::Button::new(self.controller.tr().text("Yes"))).clicked() { choice = Some(ReplaceChoice::Yes); }
                    if ui.button(self.controller.tr().text("No")).clicked() { choice = Some(ReplaceChoice::No); }
                    if ui.button(self.controller.tr().text("Cancel")).clicked() { choice = Some(ReplaceChoice::Cancel); }
                });
            });
        if !painted { return; }
        let composing = self.cmd_ime_composing || ctx.input(|input| input.events.iter().any(|event| matches!(event, egui::Event::Ime(_))));
        if !composing && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) { choice = Some(ReplaceChoice::Cancel); }
        if choice.is_none() && !composing && self.transcript.draft().is_empty() {
            for option in self.controller.command_options() {
                if option.id.name() == "Yes" && unavailable.is_some() { continue; }
                if let Some(shortcut) = option.shortcut && super::command::consume_command_shortcut(ctx, shortcut) {
                    self.submit_command_option(option.id);
                    ctx.request_repaint();
                    return;
                }
            }
        }
        if let Some(choice) = choice {
            let result = self.controller.decide_ring_rail_replace(choice);
            self.feedback(result);
            ctx.request_repaint();
        }
    }

    /// Load a complete validated user catalog; a corrupt file never replaces the active one.
    pub fn load_user_metal_catalog(&mut self, path: &std::path::Path) -> om9_core::Result<()> {
        let catalog = if path.exists() { crate::session::metal_catalog::load(path)? } else { Default::default() };
        self.controller.restore_user_metal_catalog(&catalog)?;
        self.user_metal_catalog = catalog;
        self.metal_catalog_path = Some(path.to_path_buf());
        Ok(())
    }

    /// Persist the validated candidate before exposing it to calculations.
    pub fn add_user_metal(&mut self, material: om9_core::metal_weight::MetalMaterial) -> om9_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        candidate.materials.push(material);
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    pub fn update_user_metal(&mut self, material: om9_core::metal_weight::MetalMaterial) -> om9_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        let old = candidate.materials.iter_mut().find(|item| item.id.trim().eq_ignore_ascii_case(material.id.trim()))
            .ok_or(om9_core::Error::Missing("user metal material"))?;
        *old = material;
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    pub fn delete_user_metal(&mut self, id: &str) -> om9_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        let index = candidate.materials.iter().position(|item| item.id.trim().eq_ignore_ascii_case(id.trim()))
            .ok_or(om9_core::Error::Missing("user metal material"))?;
        if self.controller.metal_density_in_use(id)
            || candidate.bindings.iter().any(|binding| binding.density_id.trim().eq_ignore_ascii_case(id.trim())) {
            return Err(om9_core::Error::Invalid("metal material still bound"));
        }
        candidate.materials.remove(index);
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    /// Save the candidate before changing the controller's effective binding.
    pub fn set_user_metal_binding(&mut self, render: om9_core::identity::MaterialId, density: Option<&str>) -> om9_core::Result<()> {
        self.controller.validate_metal_material_binding(render, density)?;
        let document = self.controller.document().id;
        let mut candidate = self.user_metal_catalog.clone();
        candidate.bindings.retain(|entry| entry.document != document || entry.render_material != render);
        if let Some(id) = density {
            let density_id = self.controller.metal_registry().get(id)?.id.clone();
            candidate.bindings.push(crate::session::metal_catalog::MetalDensityBinding { document, render_material: render, density_id });
        }
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.bind_metal_material(render, density)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    /// Per frame while the application runs: keep the preview and the prompt current, and
    /// echo the command name when a builder opens from a menu or icon.
    pub(super) fn builder_frame(&mut self) {
        let metal_open = self.controller.metal_panel_open();
        if metal_open && !self.builder_ui.seen_metal {
            self.sidebar_scroll = self.sidebar_content_size.map_or(10_000.0, |size| size.y + 200.0);
        }
        self.builder_ui.seen_metal = metal_open;
        self.controller.refresh_addon_session();
        self.controller.refresh_builder_preview();
        let code = self
            .controller
            .addon_builder()
            .map(|b| b.code.clone())
            .or_else(|| self.controller.addon_session().map(|s| s.code.clone()));
        if code != self.builder_ui.seen {
            if code.is_some() {
                self.builder_ui.focus = None;
                self.builder_ui.award_step = 0;
                self.builder_ui.et_add_size.clear();
                // Enter ends the builder wherever the command was started from (icon, menu):
                // the command line takes the keyboard, as after typing the command.
                self.focus_cmd = true;
            }
            self.builder_ui.seen = code.clone();
        }
        if code.is_some() || self.builder_ui.prompt.is_some() {
            let prompt = self.controller.prompt_text();
            if self.builder_ui.prompt.as_deref() != Some(prompt.as_str()) {
                self.transcript.set_prompt(&prompt);
            }
            self.builder_ui.prompt = code.is_some().then_some(prompt);
        }
    }

    /// The command name echoed into the history when a builder opens without typing.
    pub(super) fn echo_builder_start(&mut self, before: Option<String>) {
        let started = self
            .controller
            .addon_session()
            .map(|s| (s.code.clone(), s.typed.clone(), s.label.clone()))
            .or_else(|| {
                self.controller
                    .addon_builder()
                    .map(|b| (b.code.clone(), b.typed.clone(), b.label.clone()))
            });
        let Some((code, typed, label)) = started else {
            return;
        };
        if before.as_deref() == Some(code.as_str()) {
            return;
        }
        let name = typed.unwrap_or(label);
        self.transcript.append_history(&format!("Command: {name}"));
    }

    /// Draw the open builder's preview over one viewport.
    pub(super) fn paint_builder_preview(
        &self,
        painter: &egui::Painter,
        camera: &Camera,
        viewport: Viewport,
    ) {
        if self.builder_ui.rail_toolbar.is_some() && self.controller.ring_rail_is_open() { return; }
        if let Some(preview) = self.controller.builder()
            .and_then(|session| session.preview_for_document(self.controller.document()))
            && let om9_core::geometry::Geometry::Curve(curve) = &preview.geometry {
            fn draw_curve(painter: &egui::Painter, camera: &Camera, viewport: Viewport,
                curve: &om9_core::geometry::Curve, limits: &om9_core::budget::Limits) {
                use om9_core::geometry::Curve;
                match curve {
                    Curve::Line { start, end, .. } => super::paint_line(painter, camera, viewport, *start, *end, PREVIEW, 1.4),
                    Curve::Polycurve { segments, .. } => for segment in segments {
                        draw_curve(painter, camera, viewport, segment, limits);
                    },
                    _ => {
                        let mut previous = None;
                        for step in 0..=128 {
                            let point = om9_core::curve_ops::point_at(curve, step as f64 / 128., limits).ok();
                            if let (Some(a), Some(b)) = (previous, point) {
                                super::paint_line(painter, camera, viewport, a, b, PREVIEW, 1.4);
                            }
                            previous = point;
                        }
                    }
                }
            }
            draw_curve(painter, camera, viewport, curve, self.controller.coordinator().limits());
        }
        if let Some(preview) = self.controller.builder()
            .and_then(|session| session.preview_for_document(self.controller.document()))
            && let om9_core::geometry::Geometry::Brep(brep) = &preview.geometry {
            use om9_core::brep::BrepSourceAccess;
            let stored = self.controller.coordinator().brep_representation(brep).ok();
            let candidate = preview.brep_candidates.iter().find(|candidate| candidate.to_canonical().identity() == brep.identity());
            let display = stored.as_ref().map(|entry| entry.display()).or_else(|| candidate.map(|entry| entry.display()));
            if let Some(display) = display {
                for [a, b, _] in &display.segments {
                    if let (Some(a), Some(b)) = (display.points.get(*a as usize), display.points.get(*b as usize)) {
                        super::paint_line(painter, camera, viewport, *a, *b, PREVIEW, 1.0);
                    }
                }
            }
        }
        if let Some(session) = self.controller.addon_session() {
            let color = if let Some(profiles) = self.controller.extrude_profile_wires() {
                for [a,b] in profiles {
                    super::paint_line(painter,camera,viewport,a,b,[241,176,28,255],1.2);
                }
                [60,180,93,255]
            } else { PREVIEW };
            for [a, c] in session.lines.iter().chain(&session.hover_lines) {
                super::paint_line(painter, camera, viewport, *a, *c, color, 1.2);
            }
            if let (Some(from), Some(to)) = (session.rubber_from, self.preview_hover_point()) {
                super::paint_line(painter, camera, viewport, from, to, RUBBER, 1.0);
            }
        }
        let Some(b) = self.controller.addon_builder() else {
            return;
        };
        for [a, c] in &b.preview.edges {
            super::paint_line(painter, camera, viewport, *a, *c, PREVIEW, 1.0);
        }
    }

    pub(super) fn metal_binding_ui(&mut self, ui: &mut egui::Ui, id: om9_core::identity::MaterialId, name: &str, materials: &[(String,String)]) {
        let vi = self.controller.tr().lang() == om9_addons::i18n::Lang::Vi;
        let unassigned = if vi { "Chưa gán" } else { "Unassigned" };
        let mut binding = self.controller.bound_metal_material(id).map(str::to_owned);
        let selected = binding.as_ref().and_then(|value|
            materials.iter().find(|(candidate, _)| candidate.eq_ignore_ascii_case(value)))
            .map(|(_, name)| name.as_str()).unwrap_or(unassigned);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{name} [{id}]"));
            egui::ComboBox::from_id_salt(("metal-render-binding", id))
                .selected_text(selected).show_ui(ui, |ui| {
                    ui.selectable_value(&mut binding, None, unassigned);
                    for (material_id, material_name) in materials {
                        ui.selectable_value(&mut binding, Some(material_id.clone()), material_name);
                    }
                });
        });
        if binding.as_deref() != self.controller.bound_metal_material(id) {
            let result = self.set_user_metal_binding(id, binding.as_deref());
            self.feedback(result);
        }
    }

    /// The builder panel. Returns false when no builder is open (the reserved slot shows).
    pub(super) fn builder_panel_ui(&mut self, ui: &mut egui::Ui) -> bool {
        if self.controller.metal_panel_open() {
            let vi = self.controller.tr().lang() == om9_addons::i18n::Lang::Vi;
            ui.label(RichText::new(if vi { "Cân nặng kim loại" } else { "Metal Weights" }).strong().color(PANEL_INK));
            ui.label(if vi { "Chọn khối kín rồi bấm Tính toán." } else { "Select closed solids, then calculate." });
            let materials: Vec<_> = self.controller.metal_registry().iter()
                .map(|material| (material.id.clone(), material.name.clone())).collect();
            let mut use_object_materials = self.controller.metal_panel_object_materials();
            if ui.checkbox(&mut use_object_materials, if vi { "Dùng vật liệu đối tượng" } else { "Use Object Materials" }).changed() {
                self.controller.set_metal_panel_object_materials(use_object_materials);
            }
            if use_object_materials {
                ui.label(if self.metal_catalog_path.is_some() {
                    if vi {
                        "Gán khối lượng riêng cho từng vật liệu kết xuất (lưu cho tài liệu này)."
                    } else {
                        "Assign a density to each render material (saved for this document)."
                    }
                } else if vi {
                    "Gán khối lượng riêng cho từng vật liệu kết xuất (trong phiên này)."
                } else {
                    "Assign a density to each render material (this session)."
                });
                let render_materials: Vec<_> = self.controller.document().exchange.materials.values()
                    .map(|material| (material.id, material.name.clone())).collect();
                if render_materials.is_empty() {
                    ui.label(if vi { "Chưa có vật liệu kết xuất trong tài liệu." } else { "No render materials in this document." });
                }
                for (id, name) in render_materials {
                    self.metal_binding_ui(ui, id, &name, &materials);
                }
            } else {
            let (mut reference, mut user) = self.controller.metal_panel_filters();
            ui.horizontal_wrapped(|ui| {
                let mut gv = false;
                ui.add_enabled(false, egui::Checkbox::new(&mut gv, "GV"))
                    .on_disabled_hover_text(if vi {
                        "Danh mục vật liệu Gemvision không khả dụng"
                    } else {
                        "Gemvision material catalog is not available"
                    });
                ui.checkbox(&mut reference, if vi { "Tham chiếu OM9" } else { "OM9 reference" });
                ui.checkbox(&mut user, if vi { "Người dùng" } else { "User" });
            });
            self.controller.set_metal_panel_filters(reference, user);
            let visible: Vec<_> = materials.iter().filter(|(id, _)| {
                if self.controller.metal_registry().is_reference(id) { reference } else { user }
            }).collect();
            let mut material = self.controller.metal_panel_material().map(str::to_owned);
            if material.as_ref().is_some_and(|id|
                !visible.iter().any(|(candidate, _)| candidate.eq_ignore_ascii_case(id))) {
                material = None;
                let _ = self.controller.set_metal_panel_material(None);
            }
            let all_materials = if vi { "Tất cả vật liệu hiển thị" } else { "All visible materials" };
            let selected = material.as_ref()
                .and_then(|id| visible.iter().find(|(candidate, _)| candidate.eq_ignore_ascii_case(id)))
                .map(|(_, name)| name.as_str()).unwrap_or(all_materials);
            egui::ComboBox::from_id_salt("metal-weight-material")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut material, None, all_materials);
                    for (id, name) in visible {
                        ui.selectable_value(&mut material, Some(id.clone()), name);
                    }
                });
            if material.as_deref() != self.controller.metal_panel_material() {
                let result = self.controller.set_metal_panel_material(material.as_deref());
                self.feedback(result);
            }
            let mut add_user = false;
            let mut cancel_edit = false;
            let mut edit_user = None;
            let mut delete_user = None;
            let entries = self.user_metal_catalog.materials.clone();
            egui::CollapsingHeader::new(if vi { "Thêm vật liệu riêng" } else { "Add user material" }).show(ui, |ui| {
                for entry in &entries {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{} ({})", entry.name, entry.id));
                        let edit = ui.small_button(if vi { "Sửa" } else { "Edit" });
                        let delete = ui.small_button(if vi { "Xoá" } else { "Delete" });
                        ui.ctx().memory_mut(|memory| {
                            memory.data.insert_temp(egui::Id::new(("metal-user-edit", &entry.id)), edit.rect);
                            memory.data.insert_temp(egui::Id::new(("metal-user-delete", &entry.id)), delete.rect);
                        });
                        if edit.clicked() { edit_user = Some(entry.clone()); }
                        if delete.clicked() { delete_user = Some(entry.id.clone()); }
                    });
                }
                ui.label("ID"); let id = ui.add_enabled(self.builder_ui.metal_editing.is_none(), egui::TextEdit::singleline(&mut self.builder_ui.metal_user_id));
                ui.label(if vi { "Tên" } else { "Name" }); let name = ui.text_edit_singleline(&mut self.builder_ui.metal_user_name);
                ui.label(if vi { "Khối lượng riêng (g/cm³)" } else { "Density (g/cm³)" }); let density = ui.text_edit_singleline(&mut self.builder_ui.metal_user_density);
                ui.label(if vi { "Nguồn" } else { "Density source" }); let provenance = ui.text_edit_singleline(&mut self.builder_ui.metal_user_provenance);
                ui.label(if vi { "Sai số (%)" } else { "Uncertainty (%)" }); ui.text_edit_singleline(&mut self.builder_ui.metal_user_uncertainty);
                for (key, rect) in [("id", id.rect), ("name", name.rect), ("density", density.rect), ("provenance", provenance.rect)] {
                    ui.ctx().memory_mut(|memory| memory.data.insert_temp(egui::Id::new(("metal-user-field", key)), rect));
                }
                if self.metal_catalog_path.is_none() {
                    ui.label(if vi { "Chỉ lưu trong phiên làm việc này" } else { "Available for this session only" });
                }
                add_user = ui.button(if self.builder_ui.metal_editing.is_some() {
                    if vi { "Lưu thay đổi" } else { "Save changes" }
                } else if vi {
                    "Lưu vật liệu"
                } else {
                    "Save material"
                }).clicked();
                if self.builder_ui.metal_editing.is_some() {
                    cancel_edit = ui.button(if vi { "Huỷ sửa" } else { "Cancel edit" }).clicked();
                }
            });
            if let Some(entry) = edit_user {
                self.builder_ui.metal_user_id = entry.id.clone();
                self.builder_ui.metal_user_name = entry.name;
                self.builder_ui.metal_user_density = entry.density_g_cm3.to_string();
                self.builder_ui.metal_user_provenance = entry.provenance;
                self.builder_ui.metal_user_uncertainty = entry.uncertainty_percent.to_string();
                self.builder_ui.metal_editing = Some(entry.id);
            }
            if let Some(id) = delete_user {
                let result = self.delete_user_metal(&id);
                if result.is_ok() && self.builder_ui.metal_editing.as_deref() == Some(id.as_str()) { cancel_edit = true; }
                self.feedback(result);
            }
            if cancel_edit {
                self.builder_ui.metal_user_id.clear(); self.builder_ui.metal_user_name.clear();
                self.builder_ui.metal_user_density.clear(); self.builder_ui.metal_user_provenance.clear();
                self.builder_ui.metal_user_uncertainty.clear(); self.builder_ui.metal_editing = None;
            }
            if add_user {
                let editing = self.builder_ui.metal_editing.is_some();
                let result = self.builder_ui.metal_user_density.parse::<f64>()
                    .map_err(|_| om9_core::Error::Invalid("metal material density"))
                    .and_then(|density| om9_core::metal_weight::MetalMaterial::new(
                        &self.builder_ui.metal_user_id, &self.builder_ui.metal_user_name, density,
                        om9_core::metal_weight::DensityUnit::GramsPerCubicCentimeter,
                        &self.builder_ui.metal_user_provenance))
                    .and_then(|material| {
                        let text = self.builder_ui.metal_user_uncertainty.trim();
                        let uncertainty = if text.is_empty() { Ok(0.) } else {
                            text.parse::<f64>().map_err(|_| om9_core::Error::Invalid("metal material uncertainty"))
                        }?;
                        material.with_uncertainty_percent(uncertainty)
                    })
                    .and_then(|material| if editing { self.update_user_metal(material) } else { self.add_user_metal(material) });
                if result.is_ok() {
                    self.builder_ui.metal_user_id.clear(); self.builder_ui.metal_user_name.clear();
                    self.builder_ui.metal_user_density.clear(); self.builder_ui.metal_user_provenance.clear();
                    self.builder_ui.metal_user_uncertainty.clear(); self.builder_ui.metal_editing = None;
                }
                self.feedback(result);
            }
            }
            let mut calculate = false;
            let mut close = false;
            #[cfg(feature = "occt-brep")]
            let mut cancel_calculation = false;
            let calc_label = if vi { "Tính toán" } else { "Calculate" };
            let cancel_calc_label = if vi { "Huỷ tính" } else { "Cancel calculation" };
            let close_label = if vi { "Đóng" } else { "Close" };
            ui.horizontal_wrapped(|ui| {
                #[cfg(feature = "occt-brep")]
                { calculate = ui.add_enabled(!self.controller.metal_worker_pending() && !self.controller.metal_worker_active(), egui::Button::new(calc_label)).clicked(); }
                #[cfg(not(feature = "occt-brep"))]
                { calculate = ui.button(calc_label).clicked(); }
                #[cfg(feature = "occt-brep")]
                if self.controller.metal_worker_pending() { cancel_calculation = ui.button(cancel_calc_label).clicked(); }
                close = ui.button(close_label).clicked();
            });
            #[cfg(feature = "occt-brep")]
            if cancel_calculation { self.controller.cancel_metal_worker(); }
            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_pending() { ui.label(if vi { "Đang tính…" } else { "Calculating…" }); }
            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_active() && !self.controller.metal_worker_pending() { ui.label(if vi { "Đang huỷ…" } else { "Canceling…" }); }
            if calculate {
                let result = self.controller.calculate_metal_panel();
                self.feedback(result);
                ui.ctx().request_repaint();
            }
            if close { self.controller.close_metal_panel(); }
            return true;
        }
        let Some(b) = self.controller.addon_builder().cloned() else {
            return false;
        };
        let tr = self.controller.tr().clone();
        let vi = tr.lang() == om9_addons::i18n::Lang::Vi;
        let title = localize_command_title(&tr, &b.code, &b.label);
        let mut changes: Vec<(String, SettingValue)> = Vec::new();
        let (mut accept, mut cancel, mut reset) = (false, false, false);
        ui.label(RichText::new(&title).strong().color(PANEL_INK))
            .on_hover_text(if vi {
                format!("Tiện ích: {}", b.addon_name)
            } else {
                format!("Add-on: {}", b.addon_name)
            });
        self.builder_thumbnail(ui, &b, &tr);
        if matches!(b.code.as_str(), "BuilderRingRail" | "TopIconRingRail") { self.ring_rail_shape_ui(ui); }
        // Accept / Cancel stay at the top so they are visible however short the column is.
        ui.horizontal_wrapped(|ui| {
            let can = b.preview.count > 0;
            let accept_label = if vi { "✔ Tạo" } else { "✔ Apply" };
            let accept_hover = if vi {
                "Tạo đối tượng theo bản xem trước (Enter)"
            } else {
                "Create geometry from preview (Enter)"
            };
            let disabled_hover = self
                .controller
                .addon_session()
                .map(|s| s.reply.prompt.clone())
                .unwrap_or_else(|| {
                    if vi {
                        "Chọn đầu vào để có bản xem trước"
                    } else {
                        "Select input to preview"
                    }
                    .into()
                });
            accept = ui
                .add_enabled(can, egui::Button::new(RichText::new(accept_label).strong()))
                .on_hover_text(accept_hover)
                .on_disabled_hover_text(disabled_hover)
                .clicked();
            cancel = ui
                .button(if vi { "✖ Huỷ" } else { "✖ Cancel" })
                .on_hover_text(if vi { "Đóng builder (Esc)" } else { "Close builder (Esc)" })
                .clicked();
            reset = ui
                .button("↺")
                .on_hover_text(if vi { "Về thông số gốc của add-on" } else { "Reset to defaults" })
                .clicked();
        });
        let mut select_last_knot = false;
        let mut select_last_ffk = false;
        if b.code == "BuilderEternity" {
            eternity_gem_list_ui(
                ui,
                &tr,
                &b,
                &mut self.builder_ui.et_add_size,
                &mut self.builder_ui.et_add_cut,
                &mut changes,
            );
        } else if b.code == "BuilderKnot" {
            let has_last = self.controller.has_last_addon_created("BuilderKnot");
            select_last_knot = knot_grid_ui(
                ui,
                &b,
                &mut self.builder_ui.knot_preset_name,
                &mut self.builder_ui.knot_presets,
                has_last,
                &mut changes,
                vi,
            );
        } else if b.code == "BuilderPatternBuilder" {
            let mut sel_ids: Vec<String> = self
                .controller
                .selected()
                .iter()
                .map(|id| id.to_string())
                .collect();
            sel_ids.sort();
            pattern_triangles_ui(ui, &b, &sel_ids, &mut changes, vi);
        } else if b.code == "BuilderFreeFormKnot" {
            let (split_count, crossing_count) = self
                .controller
                .addon_session()
                .map(|s| {
                    (
                        s.reply.state["ffk_split_count"].as_u64().unwrap_or(0) as usize,
                        s.reply.state["ffk_crossing_count"].as_u64().unwrap_or(0) as usize,
                    )
                })
                .unwrap_or((0, 0));
            let has_last = self.controller.has_last_addon_created("BuilderFreeFormKnot");
            select_last_ffk =
                freeform_knot_ui(ui, &b, split_count, crossing_count, has_last, &mut changes, vi);
        } else if b.code == "BuilderAwardRingBuilder" {
            award_steps_ui(ui, &mut self.builder_ui.award_step, vi);
        }
        if select_last_knot {
            let _ = self.controller.select_last_addon_created("BuilderKnot");
        }
        if select_last_ffk {
            let _ = self.controller.select_last_addon_created("BuilderFreeFormKnot");
        }
        match &b.preview.error {
            Some(e) => {
                ui.colored_label(WARN, RichText::new(tr.text(e)).small());
            }
            None => {
                let summary: String = b
                    .preview
                    .messages
                    .iter()
                    .map(|m| tr.text(m))
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.label(RichText::new(summary).small());
            }
        }
        ui.separator();
        let focus = self.builder_ui.focus.clone().or_else(|| {
            b.specs
                .iter()
                .find(|s| numeric_range(s).is_some())
                .map(|s| s.key.clone())
        });
        egui::Grid::new(("builder-params", &b.code))
            .num_columns(2)
            .spacing([4., 2.])
            .show(ui, |ui| {
                for spec in &b.specs {
                    if b.code == "BuilderAwardRingBuilder"
                        && award_step_for(&spec.key) != self.builder_ui.award_step
                    {
                        continue;
                    }
                    if b.code == "BuilderKnot" && spec.key == "knot_grid" {
                        continue;
                    }
                    if b.code == "BuilderPatternBuilder"
                        && matches!(spec.key.as_str(), "pat_set1_ids" | "pat_set2_ids")
                    {
                        continue;
                    }
                    if b.code == "BuilderFreeFormKnot"
                        && matches!(
                            spec.key.as_str(),
                            "ffk_cross_segs" | "ffk_loop_x_segs" | "ffk_loop_y_segs"
                        )
                    {
                        continue;
                    }
                    let value = b.value(&spec.key).unwrap_or(&spec.default).clone();
                    // Greyed out while it means nothing (Fillet radius with Create=Curves).
                    let enabled = spec.enabled(|k| {
                        b.value(k)
                            .cloned()
                            .or_else(|| b.specs.iter().find(|s| s.key == k).map(|s| s.default.clone()))
                    });
                    let selected = focus.as_deref() == Some(spec.key.as_str());
                    let field_label = localize_field_label(&tr, spec);
                    let field_desc = localize_description(&tr, spec);
                    let cmd_opt = if vi { tr.option(&spec.option) } else { spec.option.clone() };
                    let label = ui
                        .add_enabled(enabled, egui::Button::selectable(selected, RichText::new(&field_label).small()))
                        .on_hover_text(format!(
                            "{}{}  ·  CMD: {}=…",
                            field_label,
                            field_desc
                                .as_deref()
                                .map(|d| format!(" — {d}"))
                                .unwrap_or_default(),
                            cmd_opt
                        ));
                    if label.clicked() && numeric_range(spec).is_some() {
                        self.builder_ui.focus = Some(spec.key.clone());
                    }
                    if let Some(change) = ui.add_enabled_ui(enabled, |ui| param_widget(ui, &tr, &b, spec, &value)).inner {
                        if numeric_range(spec).is_some() {
                            self.builder_ui.focus = Some(spec.key.clone());
                        }
                        changes.push((spec.key.clone(), change));
                    }
                    ui.end_row();
                }
            });
        // One slider for the parameter being tuned, full width (Matrix-style quick tuning).
        if let Some(spec) = focus
            .as_deref()
            .and_then(|k| b.specs.iter().find(|s| s.key == k))
            && let Some((lo, hi, step, _)) = numeric_range(spec)
        {
            let mut v = as_f64(b.value(&spec.key).unwrap_or(&spec.default));
            ui.horizontal(|ui| {
                ui.label(RichText::new(localize_field_label(&tr, spec)).small());
                ui.spacing_mut().slider_width = (ui.available_width() - 8.).max(60.);
                let r = ui.add(
                    egui::Slider::new(&mut v, lo..=hi)
                        .step_by(step)
                        .show_value(false),
                );
                if r.changed() {
                    changes.push((spec.key.clone(), number_value(spec, v)));
                }
            });
        }
        for (key, value) in changes {
            if let Err(e) = self.controller.set_builder_value(&key, value) {
                self.status.error(&e.to_string());
            }
        }
        if reset {
            self.controller.reset_builder_defaults();
            self.controller.refresh_builder_preview();
        }
        if cancel {
            // Closes the builder and, for an interactive command, its session.
            self.controller.cancel();
            let msg = if vi {
                format!("{title}: đã huỷ")
            } else {
                format!("{title}: canceled")
            };
            self.transcript.append_history(&msg);
            self.feedback(Ok(()));
        } else if accept {
            let result = self.controller.accept_addon_builder();
            self.feedback(result);
        }
        true
    }

    /// The thumbnail: the command's menu picture and a live sketch of the current layout.
    fn builder_thumbnail(&mut self, ui: &mut egui::Ui, b: &AddonBuilder, tr: &om9_addons::i18n::Tr) {
        let vi = tr.lang() == om9_addons::i18n::Lang::Vi;
        let width = ui.available_width().clamp(120., 220.);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 52.), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 2, Color32::from_gray(48));
        let icon = Rect::from_min_size(rect.min + Vec2::new(3., 3.), Vec2::splat(46.));
        if let Some(name) = crate::icons::icon_name(&b.code) {
            self.icons.paint(ui, icon, name);
        }
        let sketch = Rect::from_min_max(
            egui::pos2(icon.max.x + 6., rect.min.y + 6.),
            rect.max - Vec2::new(6., 6.),
        );
        paint_layout_sketch(&painter, sketch, b, tr);
        response.on_hover_text(if vi {
            "Xem trước hiện trong khung nhìn. Chỉnh thông số ở đây hoặc trên thanh Command."
        } else {
            "Preview is shown in the viewport. Adjust parameters here or in the Command bar."
        });
    }
}

/// A row's editor. Returns the new value when the user changed it.
fn param_widget(
    ui: &mut egui::Ui,
    tr: &om9_addons::i18n::Tr,
    b: &AddonBuilder,
    spec: &SettingSpec,
    value: &SettingValue,
) -> Option<SettingValue> {
    match (&spec.kind, value) {
        (Kind::Bool, SettingValue::Bool(v)) => {
            let mut on = *v;
            ui.checkbox(&mut on, "")
                .changed()
                .then_some(SettingValue::Bool(on))
        }
        (Kind::Enum { choices }, SettingValue::Str(current)) => {
            let mut chosen = current.clone();
            egui::ComboBox::from_id_salt(("builder-enum", &b.code, &spec.key))
                .selected_text(display_value_tr(tr, spec, value))
                .width(84.)
                .show_ui(ui, |ui| {
                    for (i, c) in choices.iter().enumerate() {
                        let text = localize_choice_label(tr, spec, i, c);
                        ui.selectable_value(&mut chosen, c.clone(), text);
                    }
                });
            (&chosen != current).then_some(SettingValue::Str(chosen))
        }
        (Kind::Str { max_len }, SettingValue::Str(current)) => {
            let mut text = current.clone();
            let r = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .id_salt(("builder-str", &b.code, &spec.key))
                    .desired_width(110.0),
            );
            if r.changed() {
                if *max_len > 0 && text.chars().count() > *max_len {
                    text = text.chars().take(*max_len).collect();
                }
                Some(SettingValue::Str(text))
            } else {
                None
            }
        }
        _ => {
            let (lo, hi, step, unit) = numeric_range(spec)?;
            let mut v = as_f64(value);
            let r = ui.add(
                egui::DragValue::new(&mut v)
                    .range(lo..=hi)
                    .speed(step)
                    .fixed_decimals(decimals(step))
                    .suffix(unit.suffix()),
            );
            r.changed().then(|| number_value(spec, v))
        }
    }
}

fn number_value(spec: &SettingSpec, v: f64) -> SettingValue {
    match spec.kind {
        Kind::Int { .. } => SettingValue::Int(v.round() as i64),
        _ => SettingValue::Float((v * 1e6).round() / 1e6),
    }
}

/// Three stones on a rail, drawn to the current diameter/spacing ratio, with the values.
fn paint_layout_sketch(
    painter: &egui::Painter,
    rect: Rect,
    b: &AddonBuilder,
    tr: &om9_addons::i18n::Tr,
) {
    let vi = tr.lang() == om9_addons::i18n::Lang::Vi;
    let num = |key: &str| b.value(key).map(as_f64);
    let (Some(d), gap) = (num("diameter"), num("spacing").unwrap_or(0.0)) else {
        // Not a gem layout: show the option summary instead.
        let text = b
            .tokens_tr(tr)
            .into_iter()
            .take(3)
            .map(|(_, t)| t)
            .collect::<Vec<_>>()
            .join("\n");
        painter.text(
            rect.left_top(),
            egui::Align2::LEFT_TOP,
            text,
            egui::FontId::proportional(10.),
            PANEL_INK,
        );
        return;
    };
    let rail_y = rect.center().y + 4.;
    painter.line_segment(
        [
            egui::pos2(rect.left(), rail_y),
            egui::pos2(rect.right(), rail_y),
        ],
        Stroke::new(1.0, Color32::from_rgb(120, 200, 140)),
    );
    // Scale so three stones and two gaps fill the width.
    let span = 3.0 * d + 2.0 * gap;
    let scale = (rect.width() as f64 / span.max(1e-6)).min(rect.height() as f64 * 0.55 / d);
    let r = (d * scale / 2.0) as f32;
    let step = ((d + gap) * scale) as f32;
    let x0 = rect.center().x - step;
    for i in 0..3 {
        let c = egui::pos2(x0 + step * i as f32, rail_y);
        painter.circle(
            c,
            r,
            Color32::from_rgb(200, 220, 240),
            Stroke::new(1.0, Color32::from_rgb(40, 60, 80)),
        );
        painter.circle_stroke(
            c,
            r * 0.55,
            Stroke::new(0.8, Color32::from_rgb(90, 110, 130)),
        );
    }
    let font = egui::FontId::proportional(10.);
    painter.text(
        egui::pos2(rect.left(), rect.top()),
        egui::Align2::LEFT_TOP,
        format!("Ø {}", trim(d)),
        font.clone(),
        PANEL_INK,
    );
    painter.text(
        egui::pos2(rect.right(), rect.top()),
        egui::Align2::RIGHT_TOP,
        if vi {
            format!("khe {}", trim(gap))
        } else {
            format!("gap {}", trim(gap))
        },
        font.clone(),
        PANEL_INK,
    );
    painter.text(
        egui::pos2(rect.left(), rect.bottom()),
        egui::Align2::LEFT_BOTTOM,
        if vi {
            format!("{} viên", b.preview.count)
        } else {
            format!("{} stones", b.preview.count)
        },
        font,
        PANEL_INK,
    );
}

fn trim(v: f64) -> String {
    let t = format!("{v:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn eternity_gem_list_ui(
    ui: &mut egui::Ui,
    tr: &om9_addons::i18n::Tr,
    b: &AddonBuilder,
    add_size: &mut String,
    add_cut: &mut String,
    changes: &mut Vec<(String, SettingValue)>,
) {
    let vi = tr.lang() == om9_addons::i18n::Lang::Vi;
    let cut_label = |cut: &str| {
        if vi {
            let v = tr.value(cut);
            if v != cut {
                return v;
            }
        }
        humanize_ident(cut)
    };
    let default_cut = match b.values.get("et_cut") {
        Some(SettingValue::Str(s)) => s.clone(),
        _ => "round".to_owned(),
    };
    if add_cut.is_empty() {
        *add_cut = default_cut.clone();
    }
    let raw = match b.values.get("et_sizes") {
        Some(SettingValue::Str(s)) => s.clone(),
        _ => "2.5,2.5,2.5,2.5".to_owned(),
    };
    let mut items: Vec<String> = raw
        .split([',', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();

    ui.group(|ui| {
        ui.label(
            egui::RichText::new(if vi { "Danh sách đá (mm)" } else { "Gem List (mm)" }).strong(),
        );
        let mut modified = false;
        let len = items.len();
        let mut i = 0;
        while i < items.len() {
            let mut removed = false;
            ui.horizontal(|ui| {
                let display = if let Some((cut_s, size_s)) = items[i].split_once(':') {
                    format!("#{}  {} {} mm", i + 1, cut_label(cut_s.trim()), size_s.trim())
                } else {
                    format!("#{}  {} mm", i + 1, items[i])
                };
                ui.label(display);
                if ui
                    .push_id(("eternity-gem-up", i), |ui| ui.add_enabled(i > 0, egui::Button::new("↑").small()))
                    .inner
                    .clicked()
                {
                    items.swap(i, i - 1);
                    modified = true;
                }
                if ui
                    .push_id(
                        ("eternity-gem-down", i),
                        |ui| ui.add_enabled(i + 1 < len, egui::Button::new("↓").small()),
                    )
                    .inner
                    .clicked()
                {
                    items.swap(i, i + 1);
                    modified = true;
                }
                if ui
                    .push_id(
                        ("eternity-gem-del", i),
                        |ui| ui.add_enabled(items.len() > 1, egui::Button::new("×").small()),
                    )
                    .inner
                    .clicked()
                {
                    items.remove(i);
                    removed = true;
                    modified = true;
                }
            });
            if !removed {
                i += 1;
            }
        }
        ui.horizontal(|ui| {
            let cuts = [
                "round",
                "princess",
                "oval",
                "emerald",
                "cushion",
                "asscher",
                "baguette",
                "marquise",
                "pear",
                "radiant",
                "heart",
            ];
            egui::ComboBox::from_id_salt("eternity-gem-cut-picker")
                .selected_text(cut_label(add_cut.as_str()))
                .width(74.0)
                .show_ui(ui, |ui| {
                    for c in cuts {
                        ui.selectable_value(add_cut, c.to_owned(), cut_label(c));
                    }
                });
            ui.add(egui::TextEdit::singleline(add_size).desired_width(52.0));
            if ui
                .push_id("eternity-gem-add", |ui| {
                    ui.button(if vi { "+ Thêm đá" } else { "+ Add Gem" })
                })
                .inner
                .clicked()
            {
                let parsed = add_size.trim().parse::<f64>().unwrap_or(2.5).clamp(0.4, 20.0);
                items.push(format!("{}:{}", add_cut.trim(), trim(parsed)));
                modified = true;
            }
        });
        if modified {
            changes.push(("et_sizes".to_owned(), SettingValue::Str(items.join(","))));
        }
    });
}

fn knot_grid_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    preset_name: &mut String,
    presets: &mut std::collections::BTreeMap<String, (i64, i64, String)>,
    has_last: bool,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) -> bool {
    let cols = match b.values.get("knot_columns") {
        Some(SettingValue::Int(n)) => (*n).clamp(2, 16) as usize,
        _ => 4,
    };
    let rows = match b.values.get("knot_rows") {
        Some(SettingValue::Int(n)) => (*n).clamp(2, 16) as usize,
        _ => 3,
    };
    let raw = match b.values.get("knot_grid") {
        Some(SettingValue::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let mut row_strs: Vec<Vec<char>> = raw
        .split('/')
        .map(|r| r.chars().collect())
        .collect();
    row_strs.resize_with(rows, || vec!['X'; cols]);
    for r in &mut row_strs {
        r.resize(cols, 'X');
    }
    let corner_scale = b.values.get("knot_corner_scale").map_or(0.35, as_f64).clamp(0.05, 1.0);
    let corner_angle = b.values.get("knot_corner_angle").map_or(45.0, as_f64);
    let mut select_last = false;

    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(if vi { "Lưới nút thắt (Trái: X, Phải: L)" } else { "Knot Grid (Left: X, Right: L)" })
                    .strong(),
            );
            if ui
                .button(if vi { "Mặc định lưới" } else { "Reset Grid" })
                .clicked()
            {
                for r in &mut row_strs {
                    for c in r.iter_mut() {
                        *c = 'X';
                    }
                }
                let encoded: String = row_strs
                    .iter()
                    .map(|r| r.iter().collect::<String>())
                    .collect::<Vec<_>>()
                    .join("/");
                changes.push(("knot_grid".to_owned(), SettingValue::Str(encoded)));
            }
            if ui
                .add_enabled(
                    has_last,
                    egui::Button::new(if vi { "Chọn nút vừa tạo" } else { "Select" }).small(),
                )
                .clicked()
            {
                select_last = true;
            }
        });

        let mut changed = false;
        for r in 0..rows {
            ui.horizontal(|ui| {
                for c in 0..cols {
                    let ch = row_strs[r][c];
                    let fill = match ch {
                        'X' => egui::Color32::from_rgb(56, 128, 196),
                        'L' => egui::Color32::from_rgb(196, 140, 56),
                        _ => egui::Color32::from_rgb(56, 58, 64),
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(ch.to_string())
                            .color(egui::Color32::WHITE)
                            .strong(),
                    )
                    .fill(fill)
                    .min_size(egui::vec2(24.0, 24.0))
                    .sense(egui::Sense::click());
                    let resp = ui.push_id(("knot-grid-cell", c, r), |ui| ui.add(btn)).inner;
                    if resp.clicked() {
                        row_strs[r][c] = if ch == 'X' { '.' } else { 'X' };
                        changed = true;
                    } else if resp.secondary_clicked() {
                        row_strs[r][c] = if ch == 'L' { '.' } else { 'L' };
                        changed = true;
                    }
                }
            });
        }
        let encoded: String = row_strs
            .iter()
            .map(|r| r.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("/");
        if changed {
            changes.push(("knot_grid".to_owned(), SettingValue::Str(encoded.clone())));
        }

        // Save / Open grid pattern presets
        ui.horizontal(|ui| {
            if preset_name.is_empty() {
                *preset_name = "knot-1".to_owned();
            }
            ui.add(
                egui::TextEdit::singleline(preset_name)
                    .id_salt("knot-preset-name")
                    .desired_width(72.0),
            );
            if ui.button(if vi { "Lưu mẫu" } else { "Save" }).clicked() {
                let name = preset_name.trim().to_owned();
                if !name.is_empty() {
                    presets.insert(name, (cols as i64, rows as i64, encoded.clone()));
                }
            }
            egui::ComboBox::from_id_salt("knot-open-preset")
                .selected_text(if vi { "Mở mẫu" } else { "Open" })
                .width(74.0)
                .show_ui(ui, |ui| {
                    for (name, (pc, pr, pg)) in presets.clone() {
                        if ui.selectable_label(false, &name).clicked() {
                            changes.push(("knot_columns".to_owned(), SettingValue::Int(pc)));
                            changes.push(("knot_rows".to_owned(), SettingValue::Int(pr)));
                            changes.push(("knot_grid".to_owned(), SettingValue::Str(pg)));
                        }
                    }
                });
        });

        // Compact 2D strand + corner bevel preview box below grid (Matrix 8 p.127-128)
        ui.horizontal(|ui| {
            let (corner_rect, _) = ui.allocate_exact_size(egui::vec2(52.0, 44.0), Sense::hover());
            let p = ui.painter_at(corner_rect);
            p.rect_filled(corner_rect, 3.0, egui::Color32::from_rgb(28, 30, 34));
            let rad = (corner_angle as f32).to_radians();
            let cs = corner_scale as f32 * 16.0;
            let o = corner_rect.left_bottom() + egui::vec2(8.0, -8.0);
            let p1 = o + egui::vec2(0.0, -26.0);
            let p2 = o + egui::vec2(cs * rad.cos().abs(), -26.0 + cs * rad.sin().abs());
            let p3 = o + egui::vec2(32.0, 0.0);
            p.line_segment([o, p1], Stroke::new(1.5, egui::Color32::LIGHT_BLUE));
            p.line_segment([p1, p2], Stroke::new(1.5, egui::Color32::YELLOW));
            p.line_segment([p2, p3], Stroke::new(1.5, egui::Color32::LIGHT_BLUE));

            let (prev_rect, _) = ui.allocate_exact_size(egui::vec2(140.0, 44.0), Sense::hover());
            let pp = ui.painter_at(prev_rect);
            pp.rect_filled(prev_rect, 3.0, egui::Color32::from_rgb(24, 26, 30));
            let cw = (prev_rect.width() - 8.0) / cols as f32;
            let ch = (prev_rect.height() - 8.0) / rows as f32;
            let x0 = prev_rect.min.x + 4.0;
            let y0 = prev_rect.min.y + 4.0;
            for r in 0..rows {
                for c in 0..cols {
                    let cx0 = x0 + c as f32 * cw;
                    let cy0 = y0 + r as f32 * ch;
                    match row_strs[r][c] {
                        'X' => {
                            pp.line_segment(
                                [egui::pos2(cx0, cy0), egui::pos2(cx0 + cw, cy0 + ch)],
                                Stroke::new(1.3, egui::Color32::from_rgb(96, 175, 250)),
                            );
                            pp.line_segment(
                                [egui::pos2(cx0, cy0 + ch), egui::pos2(cx0 + cw, cy0)],
                                Stroke::new(1.3, egui::Color32::from_rgb(96, 175, 250)),
                            );
                        }
                        'L' => {
                            pp.rect_stroke(
                                egui::Rect::from_min_size(egui::pos2(cx0 + 1.0, cy0 + 1.0), egui::vec2(cw - 2.0, ch - 2.0)),
                                3.0,
                                Stroke::new(1.2, egui::Color32::from_rgb(245, 180, 90)),
                                egui::StrokeKind::Inside,
                            );
                        }
                        _ => {}
                    }
                }
            }
        });
    });
    select_last
}

fn award_steps_ui(ui: &mut egui::Ui, step: &mut u8, vi: bool) {
    let labels = if vi {
        ["1. Thân nhẫn", "2. Mặt & Khía", "3. Chữ & Đá"]
    } else {
        ["1. Ring Shank", "2. Top & Flutes", "3. Text & Stone"]
    };
    ui.horizontal(|ui| {
        for (idx, label) in labels.iter().enumerate() {
            let idx_u8 = idx as u8;
            if ui.selectable_label(*step == idx_u8, *label).clicked() {
                *step = idx_u8;
            }
        }
        if ui.add_enabled(*step > 0, egui::Button::new("◀").small()).clicked() {
            *step -= 1;
        }
        if ui.add_enabled(*step < 2, egui::Button::new("▶").small()).clicked() {
            *step += 1;
        }
    });
}

fn award_step_for(key: &str) -> u8 {
    match key {
        "aw_outer_rail" | "aw_inner_rail" | "aw_x" | "aw_y" | "aw_z" | "aw_z_offset"
        | "aw_inner_x" | "aw_inner_y" | "aw_inner_z" | "aw_bevel" | "aw_bevel_height" => 0,
        "aw_top_mode" | "aw_base_profile" | "aw_star_count" | "aw_star_inner_h"
        | "aw_star_outer_h" | "aw_bezel" | "aw_bezel_shape" | "aw_bezel_width"
        | "aw_bezel_height" | "aw_flutes" | "aw_flute_shape" | "aw_flutes_count"
        | "aw_flutes_width" | "aw_flutes_height" | "aw_flutes_z_angle"
        | "aw_flutes_x_angle" | "aw_flutes_z_offset" => 1,
        "aw_artwork_mode" | "aw_text" | "aw_font" | "aw_font_other" | "aw_bold"
        | "aw_italic" | "aw_text_profile" | "aw_text_orient" | "aw_text_height"
        | "aw_mirror_angle" | "aw_start_angle" | "aw_end_angle" | "aw_text_top_offset"
        | "aw_text_bottom_offset" | "aw_text_left_offset" | "aw_text_right_offset"
        | "aw_stone" | "aw_union" => 2,
        _ => 0,
    }
}

fn pattern_triangles_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    selected_ids: &[String],
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let cur1 = match b.values.get("pat_set1_ids") {
        Some(SettingValue::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let cur2 = match b.values.get("pat_set2_ids") {
        Some(SettingValue::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let joined = selected_ids.join(",");
    ui.group(|ui| {
        ui.label(
            RichText::new(if vi {
                "2 Tập vật tam giác (Pattern)"
            } else {
                "Two Guide Triangles (Set 1 & Set 2)"
            })
            .strong(),
        );
        ui.horizontal(|ui| {
            ui.label(if vi { "Tam giác 1:" } else { "Triangle 1:" });
            let count1 = cur1.split(',').filter(|s| !s.trim().is_empty()).count();
            ui.label(RichText::new(if vi { format!("{count1} vật") } else { format!("{count1} obj") }).small());
            if ui
                .add_enabled(
                    !selected_ids.is_empty(),
                    egui::Button::new(if vi { "+ Gán" } else { "+ Assign" }).small(),
                )
                .clicked()
            {
                changes.push(("pat_set1_ids".to_owned(), SettingValue::Str(joined.clone())));
            }
            if ui
                .add_enabled(!cur1.trim().is_empty(), egui::Button::new("×").small())
                .clicked()
            {
                changes.push(("pat_set1_ids".to_owned(), SettingValue::Str(String::new())));
            }
        });
        ui.horizontal(|ui| {
            ui.label(if vi { "Tam giác 2:" } else { "Triangle 2:" });
            let count2 = cur2.split(',').filter(|s| !s.trim().is_empty()).count();
            ui.label(RichText::new(if vi { format!("{count2} vật") } else { format!("{count2} obj") }).small());
            if ui
                .add_enabled(
                    !selected_ids.is_empty(),
                    egui::Button::new(if vi { "+ Gán" } else { "+ Assign" }).small(),
                )
                .clicked()
            {
                changes.push(("pat_set2_ids".to_owned(), SettingValue::Str(joined)));
            }
            if ui
                .add_enabled(!cur2.trim().is_empty(), egui::Button::new("×").small())
                .clicked()
            {
                changes.push(("pat_set2_ids".to_owned(), SettingValue::Str(String::new())));
            }
        });
    });
}

fn freeform_knot_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    split_count: usize,
    crossing_count: usize,
    has_last: bool,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) -> bool {
    let parse_idx = |key: &str| -> Vec<usize> {
        let raw = match b.values.get(key) {
            Some(SettingValue::Str(s)) => s.trim().to_owned(),
            _ => String::new(),
        };
        if raw.eq_ignore_ascii_case("all") {
            return (1..=split_count).collect();
        }
        raw.split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|t| t.trim().parse::<usize>().ok())
            .filter(|&n| n >= 1 && n <= split_count.max(1))
            .collect()
    };
    let mut cross_list = parse_idx("ffk_cross_segs");
    let mut lx_list = parse_idx("ffk_loop_x_segs");
    let mut ly_list = parse_idx("ffk_loop_y_segs");
    let mut select_last = false;

    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if vi {
                    format!("Phân đoạn giao ({split_count} đoạn, {crossing_count} điểm cắt)")
                } else {
                    format!("Split Curves ({split_count} segs, {crossing_count} crossings)")
                })
                .strong(),
            );
            if ui
                .button(if vi { "Tất cả Cross" } else { "All Cross" })
                .clicked()
            {
                changes.push(("ffk_cross_segs".to_owned(), SettingValue::Str("all".into())));
                changes.push(("ffk_loop_x_segs".to_owned(), SettingValue::Str(String::new())));
                changes.push(("ffk_loop_y_segs".to_owned(), SettingValue::Str(String::new())));
            }
            if ui
                .add_enabled(
                    has_last,
                    egui::Button::new(if vi { "Chọn nút" } else { "Select" }).small(),
                )
                .clicked()
            {
                select_last = true;
            }
        });
        if split_count > 0 {
            let shown = split_count.min(12);
            for idx in 1..=shown {
                let role = if lx_list.contains(&idx) {
                    1
                } else if ly_list.contains(&idx) {
                    2
                } else if cross_list.contains(&idx) {
                    0
                } else {
                    3
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("#{idx}")).small());
                    let roles = if vi {
                        [(0, "Giao"), (1, "Vòng X"), (2, "Vòng Y"), (3, "Tắt")]
                    } else {
                        [(0, "Cross"), (1, "Loop X"), (2, "Loop Y"), (3, "Off")]
                    };
                    for (code, lbl) in roles {
                        if ui.selectable_label(role == code, lbl).clicked() && role != code {
                            cross_list.retain(|&v| v != idx);
                            lx_list.retain(|&v| v != idx);
                            ly_list.retain(|&v| v != idx);
                            match code {
                                0 => cross_list.push(idx),
                                1 => lx_list.push(idx),
                                2 => ly_list.push(idx),
                                _ => {}
                            }
                            let fmt_list = |v: &Vec<usize>| {
                                let mut s = v.clone();
                                s.sort_unstable();
                                s.dedup();
                                s.iter()
                                    .map(ToString::to_string)
                                    .collect::<Vec<_>>()
                                    .join(",")
                            };
                            changes.push(("ffk_cross_segs".to_owned(), SettingValue::Str(fmt_list(&cross_list))));
                            changes.push(("ffk_loop_x_segs".to_owned(), SettingValue::Str(fmt_list(&lx_list))));
                            changes.push(("ffk_loop_y_segs".to_owned(), SettingValue::Str(fmt_list(&ly_list))));
                        }
                    }
                });
            }
        }
    });
    select_last
}
