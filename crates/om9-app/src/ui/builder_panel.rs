// SPDX-License-Identifier: LGPL-2.1-or-later
//! The add-on builder in the BUILDERS area below the Project Manager, and its viewport preview.
//!
//! The layout follows a Matrix builder: the name and picture, the Input it is built on (Ring
//! Rail size), the Options list (toggles, choices, typed text), the Editing Dimensions (one
//! row per dimension, each typable) with one full-width slider for the dimension picked, and
//! Enter / Esc / Reset. The same values are on the command line (`TopWidth=12 …`); both edit
//! the one builder state owned by the controller.
use super::MatrixApp;
use super::chrome::PANEL_INK;
use crate::session::{AddonBuilder, display_value};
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

/// Pixels of drag for one step of a value: whole numbers (segments, counts) move slower so
/// one count is easy to hit; Shift is five times finer, Ctrl five times coarser.
fn pixels_per_step(step: f64, modifiers: egui::Modifiers) -> f32 {
    let base = if step >= 1.0 { 8.0 } else { 3.0 };
    if modifiers.shift {
        base * 5.0
    } else if modifiers.ctrl || modifiers.command {
        base / 5.0
    } else {
        base
    }
}

/// Where the knob sits for `v` (0..=1): logarithmic when the range is wide for its step (a
/// 0.1 mm step up to 1000 mm), so small values do not all sit at the left end.
fn knob_fraction(v: f64, lo: f64, hi: f64, step: f64) -> f32 {
    if hi <= lo {
        return 0.0;
    }
    let wide = lo >= 0.0 && (hi - lo) / step > 600.0 && hi / lo.max(step) >= 50.0;
    let t = if wide {
        let floor = lo.max(step);
        (v.max(floor) / floor).ln() / (hi / floor).ln()
    } else {
        (v - lo) / (hi - lo)
    };
    t.clamp(0.0, 1.0) as f32
}

/// The panel slider of a value, dragged like a Blender field: the value moves by its step for
/// every few pixels the pointer travels (Shift finer, Ctrl coarser) and never jumps to where
/// the pointer is, however short the slider; a click without a drag changes nothing. The knob
/// only shows where the value sits in its range.
pub(super) fn range_slider(ui: &mut egui::Ui, v: &mut f64, lo: f64, hi: f64, step: f64) -> egui::Response {
    let size = egui::vec2(ui.spacing().slider_width, ui.spacing().interact_size.y);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::drag());
    let carry_id = response.id.with("drag-carry");
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(carry_id, 0.0f32));
    }
    if response.dragged() {
        let modifiers = ui.input(|i| i.modifiers);
        let per = pixels_per_step(step, modifiers);
        let carry = ui.data(|d| d.get_temp::<f32>(carry_id).unwrap_or(0.0)) + response.drag_delta().x;
        let steps = (carry / per).trunc();
        ui.data_mut(|d| d.insert_temp(carry_id, carry - steps * per));
        if steps != 0.0 {
            let next = (*v + steps as f64 * step).clamp(lo, hi);
            if next != *v {
                *v = next;
                response.mark_changed();
            }
        }
    }
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let rail = egui::Rect::from_center_size(rect.center(), egui::vec2(rect.width() - 8.0, 4.0));
        ui.painter().rect_filled(rail, 2.0, ui.visuals().widgets.inactive.bg_fill);
        let x = egui::lerp(rail.left()..=rail.right(), knob_fraction(*v, lo, hi, step));
        let radius = (rect.height() * 0.3).max(4.0);
        ui.painter().circle(egui::pos2(x, rect.center().y), radius, visuals.bg_fill, visuals.fg_stroke);
    }
    response.on_hover_text("Kéo trái/phải để đổi giá trị từng bước · giữ Shift: chậm hơn · giữ Ctrl: nhanh hơn")
}

/// `v` on the value's step (from `lo`).
fn on_step(v: f64, lo: f64, step: f64) -> f64 {
    if step <= 0.0 { v } else { lo + ((v - lo) / step).round() * step }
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
        shaded: bool,
    ) {
        if self.builder_ui.rail_toolbar.is_some() && self.controller.ring_rail_is_open() { return; }
        if shaded {
            let session = self.controller.addon_session().map(|s| s.tris.as_slice()).unwrap_or_default();
            let builder = self.controller.addon_builder().map(|b| b.preview.triangles.as_slice()).unwrap_or_default();
            paint_shaded(painter, camera, viewport, session.iter().chain(builder), [110, 190, 235]);
        }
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
        let mut binding = self.controller.bound_metal_material(id).map(str::to_owned);
        let selected = binding.as_ref().and_then(|value|
            materials.iter().find(|(candidate, _)| candidate.eq_ignore_ascii_case(value)))
            .map(|(_, name)| name.as_str()).unwrap_or("Unassigned");
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{name} [{id}]"));
            egui::ComboBox::from_id_salt(("metal-render-binding", id))
                .selected_text(selected).show_ui(ui, |ui| {
                    ui.selectable_value(&mut binding, None, "Unassigned");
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
            ui.label(RichText::new("Metal Weights").strong().color(PANEL_INK));
            ui.label("Select closed solids, then calculate.");
            let materials: Vec<_> = self.controller.metal_registry().iter()
                .map(|material| (material.id.clone(), material.name.clone())).collect();
            let mut use_object_materials = self.controller.metal_panel_object_materials();
            if ui.checkbox(&mut use_object_materials, "Use Object Materials").changed() {
                self.controller.set_metal_panel_object_materials(use_object_materials);
            }
            if use_object_materials {
                ui.label(if self.metal_catalog_path.is_some() {
                    "Assign a density to each render material (saved for this document)."
                } else { "Assign a density to each render material (this session)." });
                let render_materials: Vec<_> = self.controller.document().exchange.materials.values()
                    .map(|material| (material.id, material.name.clone())).collect();
                if render_materials.is_empty() { ui.label("No render materials in this document."); }
                for (id, name) in render_materials {
                    self.metal_binding_ui(ui, id, &name, &materials);
                }
            } else {
            let (mut reference, mut user) = self.controller.metal_panel_filters();
            ui.horizontal_wrapped(|ui| {
                let mut gv = false;
                ui.add_enabled(false, egui::Checkbox::new(&mut gv, "GV"))
                    .on_disabled_hover_text("Gemvision material catalog is not available");
                ui.checkbox(&mut reference, "OM9 reference");
                ui.checkbox(&mut user, "User");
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
            let selected = material.as_ref()
                .and_then(|id| visible.iter().find(|(candidate, _)| candidate.eq_ignore_ascii_case(id)))
                .map(|(_, name)| name.as_str()).unwrap_or("All visible materials");
            egui::ComboBox::from_id_salt("metal-weight-material")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut material, None, "All visible materials");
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
            egui::CollapsingHeader::new("Add user material").show(ui, |ui| {
                for entry in &entries {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{} ({})", entry.name, entry.id));
                        let edit = ui.small_button("Edit");
                        let delete = ui.small_button("Delete");
                        ui.ctx().memory_mut(|memory| {
                            memory.data.insert_temp(egui::Id::new(("metal-user-edit", &entry.id)), edit.rect);
                            memory.data.insert_temp(egui::Id::new(("metal-user-delete", &entry.id)), delete.rect);
                        });
                        if edit.clicked() { edit_user = Some(entry.clone()); }
                        if delete.clicked() { delete_user = Some(entry.id.clone()); }
                    });
                }
                ui.label("ID"); let id = ui.add_enabled(self.builder_ui.metal_editing.is_none(), egui::TextEdit::singleline(&mut self.builder_ui.metal_user_id));
                ui.label("Name"); let name = ui.text_edit_singleline(&mut self.builder_ui.metal_user_name);
                ui.label("Density (g/cm³)"); let density = ui.text_edit_singleline(&mut self.builder_ui.metal_user_density);
                ui.label("Density source"); let provenance = ui.text_edit_singleline(&mut self.builder_ui.metal_user_provenance);
                ui.label("Uncertainty (%)"); ui.text_edit_singleline(&mut self.builder_ui.metal_user_uncertainty);
                for (key, rect) in [("id", id.rect), ("name", name.rect), ("density", density.rect), ("provenance", provenance.rect)] {
                    ui.ctx().memory_mut(|memory| memory.data.insert_temp(egui::Id::new(("metal-user-field", key)), rect));
                }
                if self.metal_catalog_path.is_none() { ui.label("Available for this session only"); }
                add_user = ui.button(if self.builder_ui.metal_editing.is_some() { "Save changes" } else { "Save material" }).clicked();
                if self.builder_ui.metal_editing.is_some() { cancel_edit = ui.button("Cancel edit").clicked(); }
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
            ui.horizontal_wrapped(|ui| {
                #[cfg(feature = "occt-brep")]
                { calculate = ui.add_enabled(!self.controller.metal_worker_pending() && !self.controller.metal_worker_active(), egui::Button::new("Calculate")).clicked(); }
                #[cfg(not(feature = "occt-brep"))]
                { calculate = ui.button("Calculate").clicked(); }
                #[cfg(feature = "occt-brep")]
                if self.controller.metal_worker_pending() { cancel_calculation = ui.button("Cancel calculation").clicked(); }
                close = ui.button("Close").clicked();
            });
            #[cfg(feature = "occt-brep")]
            if cancel_calculation { self.controller.cancel_metal_worker(); }
            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_pending() { ui.label("Calculating…"); }
            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_active() && !self.controller.metal_worker_pending() { ui.label("Canceling…"); }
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
        if matches!(
            b.code.as_str(),
            "TSClayRing" | "TSClaySignetRing" | "TSClayBox" | "TSClayPlane" | "TSClaySphere" | "TSClayCylinder" | "TSClayCone" | "TSClayTorus" | "TSClayHub"
        ) {
            self.clayoo_panel_ui(ui, &b);
            return true;
        }
        let mut changes: Vec<(String, SettingValue)> = Vec::new();
        let (mut accept, mut cancel, mut reset) = (false, false, false);
        // Matrix builder layout (Matrix 8 Book 1 ch. 5, Book 2 ch. 25): the builder's name, its
        // Input (what it is built on), the Options list (toggles, styles, Reset), the Editing
        // Dimensions (one row per dimension) with one slider below for the dimension picked,
        // and Enter / Esc to end it.
        ui.label(RichText::new(&b.label).strong().color(PANEL_INK))
            .on_hover_text(format!("Add-on: {}", b.addon_name));
        self.builder_thumbnail(ui, &b);
        if matches!(b.code.as_str(), "BuilderRingRail" | "TopIconRingRail") { self.ring_rail_shape_ui(ui); }
        let value_of = |k: &str| {
            b.value(k).cloned().or_else(|| b.specs.iter().find(|s| s.key == k).map(|s| s.default.clone()))
        };
        let is_input = |s: &SettingSpec| matches!(s.option.as_str(), "SizeSystem" | "RingSize" | "Size" | "Region")
            && (s.key.ends_with("size_system") || s.key.ends_with("ring_size"));
        let inputs: Vec<&SettingSpec> = b.specs.iter().filter(|s| is_input(s)).collect();
        let options: Vec<&SettingSpec> =
            b.specs.iter().filter(|s| !is_input(s) && numeric_range(s).is_none() && !s.key.ends_with("_font_other")).collect();
        let dimensions: Vec<&SettingSpec> =
            b.specs.iter().filter(|s| !is_input(s) && numeric_range(s).is_some()).collect();
        // Enter / Esc / Reset stay at the top, visible however short the column is.
        ui.horizontal_wrapped(|ui| {
            let can = b.preview.count > 0;
            accept = ui
                .add_enabled(can, egui::Button::new(RichText::new("✔ Enter").strong()))
                .on_hover_text("Create the result shown in the viewports (Enter)")
                .on_disabled_hover_text("Nothing to create yet: see the message above")
                .clicked();
            cancel = ui.button("✖ Esc").on_hover_text("Close the builder without creating anything (Esc)").clicked();
            reset = ui.button("↺ Reset").on_hover_text("Return the builder to its default settings").clicked();
        });
        // Status line: what Enter makes for these values, or why it cannot.
        match &b.preview.error {
            Some(e) => { ui.colored_label(WARN, RichText::new(e).small()); }
            None => { ui.label(RichText::new(b.preview.messages.join("\n")).small()); }
        }
        let mut row = |ui: &mut egui::Ui, spec: &SettingSpec, changes: &mut Vec<(String, SettingValue)>| {
            let value = value_of(&spec.key).unwrap_or_else(|| spec.default.clone());
            let enabled = spec.enabled(|k| value_of(k));
            ui.add_enabled(enabled, egui::Label::new(RichText::new(&spec.label).small()))
                .on_hover_text(spec_hover(spec));
            if let Some(change) = ui.add_enabled_ui(enabled, |ui| param_widget(ui, &b, spec, &value)).inner {
                changes.push((spec.key.clone(), change));
            }
            ui.end_row();
        };
        if !inputs.is_empty() {
            section(ui, "Input", |ui| {
                ui.label(RichText::new("Ring Rail: select one before starting, or set the size here").small().weak());
                egui::Grid::new(("builder-input", &b.code)).num_columns(2).spacing([4., 2.]).show(ui, |ui| {
                    for spec in &inputs { row(ui, spec, &mut changes); }
                });
            });
        }
        // Matrix's Gem Picker: the cut as OM9 gem pictures, the sizes of OM9's gem library on a
        // dial around the stone (click = that size, Shift+click = add it), its carats and size.
        let cut_spec = b.specs.iter().find(|s| s.key.ends_with("_cut") && matches!(s.kind, Kind::Enum { .. }));
        let sizes_spec = b.specs.iter().find(|s| s.key.ends_with("_sizes") && matches!(s.kind, Kind::Str { .. }));
        if let (Some(cs), Some(ss)) = (cut_spec, sizes_spec) {
            let cut = match value_of(&cs.key) { Some(SettingValue::Str(c)) => c, _ => "round".into() };
            let sizes = match value_of(&ss.key) { Some(SettingValue::Str(c)) => c, _ => String::new() };
            section(ui, "Gem Picker", |ui| {
                if let Some((k, v)) = gem_picker_ui(ui, &b.code, cs, &cut, &ss.key, &sizes) {
                    changes.push((k, v));
                }
            });
        }
        let options: Vec<&SettingSpec> = options.into_iter()
            .filter(|s| !(s.key.ends_with("_cut") && sizes_spec.is_some() && cut_spec.is_some_and(|c| c.key == s.key)))
            .collect();
        if !options.is_empty() {
            section(ui, "Options", |ui| {
                egui::Grid::new(("builder-options", &b.code)).num_columns(2).spacing([4., 2.]).show(ui, |ui| {
                    for spec in &options { row(ui, spec, &mut changes); }
                });
            });
        }
        let focus = self.builder_ui.focus.clone()
            .filter(|k| dimensions.iter().any(|s| &s.key == k))
            .or_else(|| dimensions.first().map(|s| s.key.clone()));
        if !dimensions.is_empty() {
            section(ui, "Editing Dimensions", |ui| {
                egui::Grid::new(("builder-dims", &b.code)).num_columns(2).spacing([4., 1.]).show(ui, |ui| {
                    for spec in &dimensions {
                        let value = value_of(&spec.key).unwrap_or_else(|| spec.default.clone());
                        let enabled = spec.enabled(|k| value_of(k));
                        let selected = focus.as_deref() == Some(spec.key.as_str());
                        let pick = ui
                            .add_enabled(enabled, egui::Button::selectable(selected, RichText::new(&spec.label).small()))
                            .on_hover_text(spec_hover(spec));
                        if pick.clicked() { self.builder_ui.focus = Some(spec.key.clone()); }
                        if let Some(change) = ui.add_enabled_ui(enabled, |ui| param_widget(ui, &b, spec, &value)).inner {
                            self.builder_ui.focus = Some(spec.key.clone());
                            changes.push((spec.key.clone(), change));
                        }
                        ui.end_row();
                    }
                });
                // One slider, full width, for the dimension picked above.
                if let Some(spec) = focus.as_deref().and_then(|k| dimensions.iter().find(|s| s.key == k))
                    && let Some((lo, hi, step, _)) = numeric_range(spec)
                {
                    let mut v = as_f64(b.value(&spec.key).unwrap_or(&spec.default));
                    ui.add_space(2.);
                    ui.label(RichText::new(format!("{}  {}", spec.label, display_value(spec, &number_value(spec, v)))).small().strong());
                    ui.spacing_mut().slider_width = (ui.available_width() - 8.).max(60.);
                    let r = range_slider(ui, &mut v, lo, hi, step);
                    if r.changed() { changes.push((spec.key.clone(), number_value(spec, on_step(v, lo, step)))); }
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
        }
        if cancel {
            // Closes the builder and, for an interactive command, its session.
            self.controller.cancel();
            self.transcript
                .append_history(&format!("{}: đã huỷ", b.label));
            self.feedback(Ok(()));
        } else if accept {
            let result = self.controller.accept_addon_builder();
            self.feedback(result);
        }
        true
    }

    /// Clayoo's own panel (Clayoo Ring, Clayoo Signet Ring): one row per value, its name, a
    /// box to type it and a slider beside it; OK and Cancel under the rows. The viewport shows
    /// the smooth ring with its cage while the values change.
    fn clayoo_panel_ui(&mut self, ui: &mut egui::Ui, b: &AddonBuilder) {
        let mut changes: Vec<(String, SettingValue)> = Vec::new();
        ui.label(RichText::new(&b.label).strong().color(PANEL_INK))
            .on_hover_text(format!("Add-on: {}", b.addon_name));
        // Name, box and slider share the column; the slider takes what is left.
        let slider_w = (ui.available_width() - 230.).clamp(50., 160.);
        egui::Grid::new(("clayoo-params", &b.code))
            .num_columns(3)
            .spacing([6., 4.])
            .show(ui, |ui| {
                for spec in b.specs.iter().filter(|s| !b.hidden(s)) {
                    let value = b.value(&spec.key).unwrap_or(&spec.default).clone();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&spec.label).color(PANEL_INK)).on_hover_text(format!(
                            "{}  ·  CMD: {}=…",
                            spec.description.as_deref().unwrap_or(&spec.label),
                            spec.option
                        ));
                    });
                    if let Some(change) = param_widget(ui, b, spec, &value) {
                        changes.push((spec.key.clone(), change));
                    }
                    if let Some((lo, hi, step, _)) = numeric_range(spec) {
                        let mut v = as_f64(&value);
                        ui.spacing_mut().slider_width = slider_w;
                        if range_slider(ui, &mut v, lo, hi, step).changed() {
                            changes.push((spec.key.clone(), number_value(spec, on_step(v, lo, step))));
                        }
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        if let Some(e) = &b.preview.error {
            ui.colored_label(WARN, RichText::new(e).small());
        }
        let (mut ok, mut cancel) = (false, false);
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            cancel = ui.add_sized([60., 22.], egui::Button::new("Cancel")).on_hover_text("Esc").clicked();
            ok = ui
                .add_enabled(b.preview.count > 0, egui::Button::new("OK").min_size(Vec2::new(60., 22.)))
                .on_hover_text("Enter")
                .clicked();
        });
        for (key, value) in changes {
            if let Err(e) = self.controller.set_builder_value(&key, value) {
                self.status.error(&e.to_string());
            }
        }
        if cancel {
            self.controller.cancel();
            self.transcript.append_history(&format!("{}: đã huỷ", b.label));
            self.feedback(Ok(()));
        } else if ok {
            let result = self.controller.accept_addon_builder();
            self.feedback(result);
        }
    }

    /// The thumbnail: the command's menu picture and a live sketch of the current layout.
    fn builder_thumbnail(&mut self, ui: &mut egui::Ui, b: &AddonBuilder) {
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
        paint_layout_sketch(&painter, sketch, b);
        response.on_hover_text(
            "Xem trước hiện trong khung nhìn. Chỉnh thông số ở đây hoặc trên thanh Command.",
        );
    }
}

/// A titled group of the builder (Input, Options, Editing Dimensions).
fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(3.);
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).small().strong().color(Color32::from_rgb(240, 200, 90)));
            body(ui);
        });
}

fn spec_hover(spec: &SettingSpec) -> String {
    format!(
        "{}{}  ·  CMD: {}=…",
        spec.label,
        spec.description.as_deref().map(|d| format!(" — {d}")).unwrap_or_default(),
        spec.option
    )
}

/// A row's editor. Returns the new value when the user changed it.
fn param_widget(
    ui: &mut egui::Ui,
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
        (Kind::Enum { choices }, SettingValue::Str(current)) if spec.key.ends_with("_font") => {
            // Every font installed on this computer (Matrix lists them all); one outside the
            // add-on's list goes in its "other installed font" value (see set_builder_value).
            let other = b.value(&format!("{}_other", spec.key)).and_then(|v| match v {
                SettingValue::Str(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
                _ => None,
            });
            let shown = other.clone().unwrap_or_else(|| current.clone());
            let installed = crate::fonts::installed_families();
            let mut list: Vec<&str> = if installed.is_empty() {
                choices.iter().map(String::as_str).collect()
            } else {
                installed.iter().map(String::as_str).collect()
            };
            if !list.iter().any(|f| f.eq_ignore_ascii_case(&shown)) {
                list.insert(0, shown.as_str());
            }
            let mut chosen = shown.clone();
            egui::ComboBox::from_id_salt(("builder-font", &b.code, &spec.key))
                .selected_text(&shown)
                .width(120.)
                .height(360.)
                .show_ui(ui, |ui| {
                    for f in &list {
                        ui.selectable_value(&mut chosen, (*f).to_owned(), *f);
                    }
                });
            (chosen != shown).then_some(SettingValue::Str(chosen))
        }
        (Kind::Enum { choices }, SettingValue::Str(current)) => {
            let mut chosen = current.clone();
            egui::ComboBox::from_id_salt(("builder-enum", &b.code, &spec.key))
                .selected_text(display_value(spec, value))
                .width(84.)
                .show_ui(ui, |ui| {
                    for (i, c) in choices.iter().enumerate() {
                        let text = spec.choice_labels.get(i).unwrap_or(c);
                        ui.selectable_value(&mut chosen, c.clone(), text);
                    }
                });
            (&chosen != current).then_some(SettingValue::Str(chosen))
        }
        (Kind::Str { max_len }, SettingValue::Str(current)) => {
            // Typed text (Raised Band, Award and Text on Curve letters).
            let mut text = current.clone();
            let r = ui.add(egui::TextEdit::singleline(&mut text).char_limit((*max_len).max(1)).desired_width(110.));
            (r.changed() && &text != current).then_some(SettingValue::Str(text))
        }
        _ => {
            let (lo, hi, step, unit) = numeric_range(spec)?;
            let int = matches!(spec.kind, Kind::Int { .. });
            super::value_drag::value_field(
                ui,
                ("builder-value", &b.code, &spec.key),
                as_f64(value),
                lo,
                hi,
                step,
                int,
                decimals(step),
                unit.suffix(),
                84.,
            )
            .map(|v| number_value(spec, v))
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
fn paint_layout_sketch(painter: &egui::Painter, rect: Rect, b: &AddonBuilder) {
    let num = |key: &str| b.value(key).map(as_f64);
    let (Some(d), gap) = (num("diameter"), num("spacing").unwrap_or(0.0)) else {
        // Not a gem layout: the preview is in the viewports; say how many objects Enter makes.
        let text = match b.preview.count {
            0 => "No preview yet".to_owned(),
            1 => "Preview: 1 object".to_owned(),
            n => format!("Preview: {n} objects"),
        };
        painter.text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(11.),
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
        format!("khe {}", trim(gap)),
        font.clone(),
        PANEL_INK,
    );
    painter.text(
        egui::pos2(rect.left(), rect.bottom()),
        egui::Align2::LEFT_BOTTOM,
        format!("{} viên", b.preview.count),
        font,
        PANEL_INK,
    );
}

fn trim(v: f64) -> String {
    let t = format!("{v:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// OM9's gem (shape, cut) for a builder cut name.
fn builder_gem(cut: &str) -> (om9_core::gem::GemShape, om9_core::gem::GemCut) {
    use om9_core::gem::{GemCut as C, GemShape as S};
    match cut {
        "oval" => (S::Oval, C::Diamond),
        "princess" => (S::Princess, C::Diamond),
        "cushion" => (S::CushionSquare, C::Diamond),
        "emerald" => (S::Emerald, C::Diamond),
        "asscher" => (S::EmeraldSquare, C::Diamond),
        "baguette" => (S::Baguette, C::Diamond),
        "marquise" => (S::Marquise, C::Diamond),
        "pear" => (S::Pear, C::Diamond),
        "heart" => (S::Heart, C::Diamond),
        "trillion" => (S::Trillion, C::Diamond),
        "radiant" => (S::RadiantSquare, C::Diamond),
        "cabochon_round" => (S::Round, C::Cabochon),
        "cabochon_oval" => (S::Oval, C::Cabochon),
        _ => (S::Round, C::Diamond),
    }
}

/// The Gem Picker of a builder with a cut and a size list. Returns the setting it changed.
fn gem_picker_ui(
    ui: &mut egui::Ui,
    code: &str,
    cut_spec: &SettingSpec,
    cut: &str,
    sizes_key: &str,
    sizes: &str,
) -> Option<(String, SettingValue)> {
    let library = crate::session::gem::gem_library();
    let mut out = None;
    let Kind::Enum { choices } = &cut_spec.kind else { return None };
    // Cut type: ◀ name ▶ and the cuts as pictures.
    let at = choices.iter().position(|c| c == cut).unwrap_or(0);
    let label = |i: usize| cut_spec.choice_labels.get(i).cloned().unwrap_or_else(|| choices[i].clone());
    ui.horizontal(|ui| {
        ui.label(RichText::new("Cut Type").small());
        if ui.small_button("◀").clicked() {
            out = Some((cut_spec.key.clone(), SettingValue::Str(choices[(at + choices.len() - 1) % choices.len()].clone())));
        }
        ui.label(RichText::new(label(at)).small().strong());
        if ui.small_button("▶").clicked() {
            out = Some((cut_spec.key.clone(), SettingValue::Str(choices[(at + 1) % choices.len()].clone())));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(2.);
        for (i, c) in choices.iter().enumerate() {
            let (shape, gcut) = builder_gem(c);
            let Some(asset) = library.asset(shape, gcut) else { continue };
            let Some(size) = asset.sizes.iter().min_by(|a, b| (a.span_mm() - 2.0).abs().total_cmp(&(b.span_mm() - 2.0).abs())) else { continue };
            let Ok(spec) = asset.spec_for(size) else { continue };
            let r = super::gem::select_gem_thumbnail(ui, &spec, 26., i == at).on_hover_text(label(i));
            if r.clicked() { out = Some((cut_spec.key.clone(), SettingValue::Str(c.clone()))); }
        }
    });
    // The size dial: the library's sizes up to 4.5 mm span around the stone.
    let (shape, gcut) = builder_gem(cut);
    let Some(asset) = library.asset(shape, gcut) else {
        ui.label(RichText::new("OM9 has no gem of this cut").small().weak());
        return out;
    };
    let current: Vec<f64> = sizes.split([',', ';', ' ']).filter_map(|t| t.trim().parse().ok()).collect();
    let mut ladder: Vec<_> = asset.sizes.iter().copied().filter(|g| g.span_mm() <= 4.5 + 1e-9).collect();
    ladder.dedup_by(|a, b| (a.span_mm() - b.span_mm()).abs() < 1e-6);
    if ladder.len() > 32 {
        let step = ladder.len().div_ceil(32);
        ladder = ladder.into_iter().step_by(step).collect();
    }
    let side = ui.available_width().clamp(150., 230.);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let painter = ui.painter_at(rect);
    let c = rect.center();
    let radius = side * 0.40;
    let first = current.first().copied().unwrap_or(1.5);
    let chosen = asset.sizes.iter().min_by(|a, b| (a.span_mm() - first).abs().total_cmp(&(b.span_mm() - first).abs())).copied();
    if let Some(Ok(spec)) = chosen.map(|g| asset.spec_for(&g)) {
        painter.circle_stroke(c, side * 0.22, Stroke::new(3., Color32::from_rgb(150, 160, 230)));
        let ct = super::gem::estimate_carats(&spec);
        painter.text(c - Vec2::new(0., side * 0.08), egui::Align2::CENTER_CENTER, format!("{ct:.3} ct"),
            egui::FontId::proportional(13.), PANEL_INK);
        let dims = if (spec.length_mm - spec.width_mm).abs() < 1e-6 { format!("{:.2} D", spec.width_mm) }
            else { format!("{:.2} × {:.2}", spec.length_mm, spec.width_mm) };
        painter.text(c + Vec2::new(0., side * 0.05), egui::Align2::CENTER_CENTER, dims, egui::FontId::proportional(11.), PANEL_INK);
    }
    let n = ladder.len().max(1);
    for (i, g) in ladder.iter().enumerate() {
        // From 7 o'clock clockwise round to 5 o'clock, like Matrix's dial.
        let t = i as f32 / (n.max(2) - 1) as f32;
        let a = std::f32::consts::PI * (2. / 3. + t * 5. / 3.);
        let p = c + Vec2::new(a.cos(), a.sin()) * radius;
        let span = g.span_mm();
        let on = current.iter().any(|v| (v - span).abs() < 1e-3);
        let dot = 3. + 5. * (span / 4.5) as f32;
        let r = ui.interact(Rect::from_center_size(p, Vec2::splat(dot * 2. + 4.)), ui.id().with((code, "gem-size", i)), Sense::click());
        let col = if on { Color32::from_rgb(110, 130, 230) } else if r.hovered() { Color32::from_gray(200) } else { Color32::from_gray(150) };
        painter.circle(p, dot, if on { col } else { Color32::TRANSPARENT }, Stroke::new(1.2, col));
        let lp = c + Vec2::new(a.cos(), a.sin()) * (radius + dot + 9.);
        let text = format!("{}", (span * 100.).round() / 100.);
        painter.text(lp, egui::Align2::CENTER_CENTER, &text, egui::FontId::proportional(9.),
            if on { Color32::from_rgb(240, 200, 90) } else { PANEL_INK });
        let tip = if (g.length_mm - g.width_mm).abs() < 1e-6 { format!("{:.2} mm", span) } else { format!("{:.2} × {:.2} mm", g.length_mm, g.width_mm) };
        let r = r.on_hover_text(format!("{tip}  (Shift+click: add to the list)"));
        if r.clicked() {
            let shift = ui.input(|i| i.modifiers.shift);
            let v = if shift && !sizes.trim().is_empty() { format!("{}, {}", sizes.trim(), text) } else { text };
            out = Some((sizes_key.to_owned(), SettingValue::Str(v)));
        }
    }
    out
}

/// A shaded preview body: flat, two-sided Lambert shading lit from the eye, painted far to
/// near so it reads as a solid while the panel values change.
pub(super) fn paint_shaded<'a>(
    painter: &egui::Painter,
    camera: &Camera,
    viewport: Viewport,
    triangles: impl Iterator<Item = &'a [[f64; 3]; 3]>,
    base: [u8; 3],
) {
    let forward = [camera.target[0] - camera.eye[0], camera.target[1] - camera.eye[1], camera.target[2] - camera.eye[2]];
    let reach = (forward[0] * forward[0] + forward[1] * forward[1] + forward[2] * forward[2]).sqrt();
    if !(reach > 1e-12) {
        return;
    }
    let forward = forward.map(|v| v / reach);
    let Ok(projector) = camera.projector(viewport) else { return };
    let mut faces: Vec<(f64, [egui::Pos2; 3], Color32)> = Vec::new();
    for t in triangles {
        let [a, b, c] = *t;
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if !(length > 1e-18) {
            continue;
        }
        let light = ((n[0] * forward[0] + n[1] * forward[1] + n[2] * forward[2]) / length).abs();
        let p = |q: [f64; 3]| projector.project(q).ok().flatten();
        let (Some(pa), Some(pb), Some(pc)) = (p(a), p(b), p(c)) else { continue };
        let shade = 0.32 + 0.68 * light as f32;
        let tint = |base: f32| (base * shade).clamp(0.0, 255.0) as u8;
        let colour = Color32::from_rgba_unmultiplied(tint(base[0] as f32), tint(base[1] as f32), tint(base[2] as f32), 235);
        let pos = |q: om9_scene::camera::Projected| egui::pos2(q.screen[0] as f32, q.screen[1] as f32);
        faces.push(((pa.depth + pb.depth + pc.depth) / 3.0, [pos(pa), pos(pb), pos(pc)], colour));
    }
    if faces.is_empty() {
        return;
    }
    faces.sort_by(|x, y| y.0.total_cmp(&x.0));
    let mut mesh = egui::Mesh::default();
    for (_, [a, b, c], colour) in faces {
        let i = mesh.vertices.len() as u32;
        for p in [a, b, c] {
            mesh.colored_vertex(p, colour);
        }
        mesh.add_triangle(i, i + 1, i + 2);
    }
    painter.add(egui::Shape::mesh(mesh));
}

impl MatrixApp {
    /// Quick values in the active view while an add-on builder's preview is up (Blender's
    /// way): the builder's dimensions as small value chips in the view's corner. Press on a
    /// chip and drag left/right (the pointer wraps round the window, Ctrl: round steps,
    /// Shift: fine, Esc/right click: back), or click to type; the preview follows at once.
    pub(super) fn builder_view_values_ui(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let Some(b) = self.controller.addon_builder() else { return };
        if b.specs.is_empty() || b.code.starts_with("TSClayHub") {
            return;
        }
        // A session with its own viewport handles (TSClay Bezel's discs and arrows) edits its
        // values there; the value chips would cover them.
        if self.controller.addon_session().is_some_and(|s| {
            s.reply.state.get("clay_bezel_handles").is_some() || s.reply.state.get("builder_handles").is_some()
        }) {
            return;
        }
        let b = b.clone();
        let is_input = |s: &SettingSpec| s.key.ends_with("size_system") || s.key.ends_with("ring_size");
        let dims: Vec<&SettingSpec> = b.specs.iter().filter(|s| !is_input(s) && numeric_range(s).is_some()).take(12).collect();
        if dims.is_empty() {
            return;
        }
        let focus = self.builder_ui.focus.clone();
        let mut changes: Vec<(String, SettingValue)> = Vec::new();
        egui::Area::new(egui::Id::new(("builder-view-values", &b.code)))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.left_top() + Vec2::new(8., 26.))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).fill(Color32::from_black_alpha(170)).inner_margin(4.).show(ui, |ui| {
                    ui.label(RichText::new(&b.label).small().strong());
                    egui::Grid::new(("builder-view-grid", &b.code)).num_columns(2).spacing([4., 2.]).show(ui, |ui| {
                        for spec in &dims {
                            let value = b.value(&spec.key).cloned().unwrap_or_else(|| spec.default.clone());
                            let enabled = spec.enabled(|k| b.value(k).cloned());
                            let lit = focus.as_deref() == Some(spec.key.as_str());
                            let text = RichText::new(&spec.label).small();
                            ui.add_enabled(enabled, egui::Label::new(if lit { text.color(Color32::from_rgb(255, 120, 110)) } else { text }));
                            let Some((lo, hi, step, unit)) = numeric_range(spec) else { continue };
                            let int = matches!(spec.kind, Kind::Int { .. });
                            let changed = ui
                                .add_enabled_ui(enabled, |ui| {
                                    super::value_drag::value_field(
                                        ui,
                                        ("builder-view-value", &b.code, &spec.key),
                                        as_f64(&value),
                                        lo,
                                        hi,
                                        step,
                                        int,
                                        decimals(step),
                                        unit.suffix(),
                                        72.,
                                    )
                                })
                                .inner;
                            if let Some(v) = changed {
                                changes.push((spec.key.clone(), number_value(spec, v)));
                            }
                            ui.end_row();
                        }
                    });
                });
            });
        for (key, value) in changes {
            self.builder_ui.focus = Some(key.clone());
            if let Err(e) = self.controller.set_builder_value(&key, value) {
                self.status.error(&e.to_string());
            }
        }
    }
}
