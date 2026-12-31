// SPDX-License-Identifier: LGPL-2.1-or-later
//! The add-on builder in the BUILDERS area below the Project Manager, and its viewport preview.
//!
//! The layout follows the Matrix builder idea (thumbnail on top, parameters below, one slider
//! for the parameter being tuned) but every parameter stays visible as a draggable/typable
//! field, so no parameter is hidden behind an icon. The same values are on the command line
//! (`Size=1.5 …`); both edit the one builder state owned by the controller.
mod styles;
use super::MatrixApp;
#[path="tools_catalog.rs"]
mod tools_catalog;
use super::chrome::PANEL_INK;
use crate::session::{
    AddonBuilder, display_value_tr, humanize_ident, localize_choice_label,
    localize_command_title, localize_description, localize_field_label,
};
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Vec2};
use lamynus_addons::settings::{Kind, SettingSpec, SettingValue, Unit};
use lamynus_scene::camera::{Camera, Viewport};

/// Preview outline colour (cyan, readable on the dark viewport and over white grids).
const PREVIEW: [u8; 4] = [64, 200, 255, 230];
/// Rubber band from the last point to the cursor.
const RUBBER: [u8; 4] = [255, 220, 90, 230];
const WARN: Color32 = Color32::from_rgb(255, 150, 120);

#[derive(Default)]
pub(crate) struct BuilderUi {
    catalog: Option<tools_catalog::Catalog>,
    pub rail_toolbar: Option<super::ring_rail_toolbar::RailToolbar>,
    pub rail_library_open: bool,
    pub rail_name: String,
    pub rail_edit_curve: Option<lamynus_core::geometry::Curve>,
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
    /// Quick-add stone size text for Eternity Band Gem List.
    pub et_add_size: String,
    /// Quick-add stone shape for Eternity Band Gem List.
    pub et_add_cut: String,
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
        // The ring set has two discrete layouts. No intermediate slider position is valid.
        Kind::Int { .. } if spec.key == "pp_count" => None,
        Kind::Int { min, max } => Some((
            min.unwrap_or(0) as f64,
            max.unwrap_or(100) as f64,
            1.0,
            Unit::None,
        )),
        _ => None,
    }
}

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
    pub fn load_user_metal_catalog(&mut self, path: &std::path::Path) -> lamynus_core::Result<()> {
        let catalog = if path.exists() { crate::session::metal_catalog::load(path)? } else { Default::default() };
        self.controller.restore_user_metal_catalog(&catalog)?;
        self.user_metal_catalog = catalog;
        self.metal_catalog_path = Some(path.to_path_buf());
        Ok(())
    }

    /// Persist the validated candidate before exposing it to calculations.
    pub fn add_user_metal(&mut self, material: lamynus_core::metal_weight::MetalMaterial) -> lamynus_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        candidate.materials.push(material);
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    pub fn update_user_metal(&mut self, material: lamynus_core::metal_weight::MetalMaterial) -> lamynus_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        let old = candidate.materials.iter_mut().find(|item| item.id.trim().eq_ignore_ascii_case(material.id.trim()))
            .ok_or(lamynus_core::Error::Missing("user metal material"))?;
        *old = material;
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    pub fn delete_user_metal(&mut self, id: &str) -> lamynus_core::Result<()> {
        let mut candidate = self.user_metal_catalog.clone();
        let index = candidate.materials.iter().position(|item| item.id.trim().eq_ignore_ascii_case(id.trim()))
            .ok_or(lamynus_core::Error::Missing("user metal material"))?;
        if self.controller.metal_density_in_use(id)
            || candidate.bindings.iter().any(|binding| binding.density_id.trim().eq_ignore_ascii_case(id.trim())) {
            return Err(lamynus_core::Error::Invalid("metal material still bound"));
        }
        candidate.materials.remove(index);
        candidate.validate()?;
        if let Some(path) = &self.metal_catalog_path { crate::session::metal_catalog::save(path, &candidate)?; }
        self.controller.apply_user_metal_catalog(&candidate)?;
        self.user_metal_catalog = candidate;
        Ok(())
    }

    /// Save the candidate before changing the controller's effective binding.
    pub fn set_user_metal_binding(&mut self, render: lamynus_core::identity::MaterialId, density: Option<&str>) -> lamynus_core::Result<()> {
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
        self.builder_ui.seen_metal = self.controller.metal_panel_open();
        self.controller.refresh_addon_session();
        self.controller.refresh_builder_preview();
        let code = self
            .controller
            .addon_builder()
            .map(|b| b.code.clone())
            .or_else(|| self.controller.addon_session().map(|s| s.code.clone()));
        if code != self.builder_ui.seen {
            self.builder_ui.catalog=None;
            if code.is_some() {
                self.builder_ui.focus = None;
                self.builder_ui.et_add_cut.clear();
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
            && let lamynus_core::geometry::Geometry::Curve(curve) = &preview.geometry {
            fn draw_curve(painter: &egui::Painter, camera: &Camera, viewport: Viewport,
                curve: &lamynus_core::geometry::Curve, limits: &lamynus_core::budget::Limits) {
                use lamynus_core::geometry::Curve;
                match curve {
                    Curve::Line { start, end, .. } => super::paint_line(painter, camera, viewport, *start, *end, PREVIEW, 1.4),
                    Curve::Polycurve { segments, .. } => for segment in segments {
                        draw_curve(painter, camera, viewport, segment, limits);
                    },
                    _ => {
                        let mut previous = None;
                        for step in 0..=128 {
                            let point = lamynus_core::curve_ops::point_at(curve, step as f64 / 128., limits).ok();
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
            && let lamynus_core::geometry::Geometry::Brep(brep) = &preview.geometry {
            use lamynus_core::brep::BrepSourceAccess;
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

    pub(super) fn metal_binding_ui(&mut self, ui: &mut egui::Ui, id: lamynus_core::identity::MaterialId, name: &str, materials: &[(String,String)]) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let unassigned = if vi { "Chưa gán" } else { "Unassigned" };
        let mut binding = self.controller.bound_metal_material(id).map(str::to_owned);
        let selected = binding.as_ref().and_then(|value|
            materials.iter().find(|(candidate, _)| candidate.eq_ignore_ascii_case(value)))
            .map(|(_, name)| name.as_str()).unwrap_or(unassigned);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{name} [{id}]"));
            egui::ComboBox::from_id_salt(("metal-render-binding", id))
                .selected_text(selected)
                .height(360.)
                .show_ui(ui, |ui| {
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
        let Some(mut b) = self.controller.addon_builder().cloned() else {
            return false;
        };
        if matches!(
            b.code.as_str(),
            "TSClayRing" | "TSClaySignetRing" | "TSClayBox" | "TSClayPlane" | "TSClaySphere" | "TSClayCylinder" | "TSClayCone" | "TSClayTorus" | "TSClayHub"
        ) {
            self.clayoo_panel_ui(ui, &b);
            return true;
        }
        let tr = self.controller.tr().clone();
        let vi = tr.lang() == lamynus_addons::i18n::Lang::Vi;
        let title = localize_command_title(&tr, &b.code, &b.label);
        let mut changes: Vec<(String, SettingValue)> = Vec::new();
        let (mut accept, mut cancel, mut reset) = (false, false, false);
        let mut undo_boolean = false;
        ui.label(RichText::new(&title).strong().color(PANEL_INK))
            .on_hover_text(if vi {
                format!("Tiện ích: {}", b.addon_name)
            } else {
                format!("Add-on: {}", b.addon_name)
            });
        if matches!(b.code.as_str(),"BuilderBermarkLibrary"|"BuilderStullerFindingsLibrary") {
            let procedural=b.value("lib_procedural")==Some(&SettingValue::Bool(true));
            if !procedural {
                self.tool_catalog_ui(ui,&b.code,vi);
                return true;
            }
            self.builder_ui.catalog=None;
        }
        self.builder_thumbnail(ui, &b, &tr);
        if matches!(b.code.as_str(), "BuilderRingRail" | "TopIconRingRail") { self.ring_rail_shape_ui(ui); }
        let waiting = self.controller.addon_session().is_some_and(|s| s.reply.state["awaiting_start"] == true);
        // Accept / Cancel stay at the top so they are visible however short the column is.
        ui.horizontal_wrapped(|ui| {
            let boolean = b.code == "BuilderBooleanBuilder";
            let first_group = boolean && self.controller.addon_session()
                .is_some_and(|s| s.reply.state["objects"].as_array().is_none_or(Vec::is_empty));
            let can = b.preview.count > 0 || (first_group && !self.controller.selected().is_empty())
                || (boolean && self.controller.boolean_builder_worker_preview());
            let accept_label = match (b.code.as_str(), vi) {
                ("BuilderResize", true) => "Đổi cỡ",
                ("BuilderResize", false) => "Resize",
                ("BuilderCustomRail" | "BuilderCustomRailAdvanced", true) => "Tạo rail",
                ("BuilderCustomRail" | "BuilderCustomRailAdvanced", false) => "Make Rail",
                ("BuilderMeshReducer", true) => "Giảm lưới",
                ("BuilderMeshReducer", false) => "Reduce",
                ("BuilderBooleanBuilder", true) if first_group => "Nhận vật",
                ("BuilderBooleanBuilder", false) if first_group => "Set objects",
                ("BuilderBooleanBuilder", true) => "Thực hiện Boolean",
                ("BuilderBooleanBuilder", false) => "Do Boolean",
                ("BuilderCenterLine", true) => "Bắt đầu",
                ("BuilderCenterLine", false) => "Start",
                ("BuilderMesh", true) => "Ánh xạ",
                ("BuilderMesh", false) => "Transform",
                ("BuilderJump", false) => "✔ Make Ring",
                ("BuilderJump", true) => "✔ Tạo vòng",
                ("ClayooCreationRing" | "ClayooCreationSignetRing", _) => "✔ OK",
                (_, true) => "✔ Tạo",
                _ => "✔ Apply",
            };
            let accept_hover = if first_group {
                if vi { "Chọn vật cần cắt (Enter)" } else { "Accept objects to cut (Enter)" }
            } else if vi {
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
            if waiting {
                if ui.button(if vi { "Bắt đầu" } else { "Start" }).clicked()
                    && let Err(e) = self.controller.start_ring_preview()
                {
                    self.status.error(&e.to_string());
                }
            } else {
                accept = ui
                    .add_enabled(can, egui::Button::new(RichText::new(accept_label).strong()))
                    .on_hover_text(accept_hover)
                    .on_disabled_hover_text(disabled_hover)
                    .clicked();
            }
            cancel = ui
                .button(if vi { "✖ Huỷ" } else { "✖ Cancel" })
                .on_hover_text(if vi { "Đóng builder (Esc)" } else { "Close builder (Esc)" })
                .clicked();
            reset = ui
                .button("↺")
                .on_hover_text(if vi { "Về thông số gốc của add-on" } else { "Reset to defaults" })
                .clicked();
            if boolean {
                undo_boolean = ui.add_enabled(self.controller.can_undo_boolean(),
                    egui::Button::new(if vi { "Hoàn tác Boolean" } else { "Undo Boolean" }))
                    .on_disabled_hover_text(if vi { "Chỉ áp dụng khi Boolean là thao tác cuối." }
                        else { "Available when the last edit was a Builder Boolean." }).clicked();
            }
        });
        if matches!(b.code.as_str(), "BuilderMesh" | "BuilderSurfacePullback" | "BuilderCenterLine")
            && self.controller.has_last_addon_created(&b.code)
            && ui.button(if vi { "Chọn kết quả trước" } else { "Select last result" }).clicked()
        {
            let result = self.controller.select_last_addon_created(&b.code);
            match result {
                Ok(n) if n > 0 => self.controller.cancel(),
                Err(e) => { self.status.error(&e.to_string()); }
                _ => {}
            }
            return true;
        }
        if b.code == "BuilderRaised" {
            ui.horizontal_wrapped(|ui| {
                if ui.button(if vi { "Cập nhật chữ" } else { "Update Text" }).clicked()
                    && let Err(e) = self.controller.update_raised(true)
                {
                    self.status.error(&e.to_string());
                }
                let button = egui::Button::new(if vi { "Cập nhật nhẫn" } else { "Update Ring" });
                if ui.add_enabled(b.raised_update != Some("text"), button).clicked()
                    && let Err(e) = self.controller.update_raised(false)
                {
                    self.status.error(&e.to_string());
                }
            });
            if b.value("rb_pick_surface") == Some(&SettingValue::Bool(true)) {
                ui.label(if vi { "Chọn một mặt NURBS chưa cắt. Chiều cao âm tạo khối cắt riêng." }
                         else { "Select one untrimmed NURBS surface. Negative height creates a separate cutter." });
            }
        }
        if matches!(b.code.as_str(), "BuilderEternity" | "BuilderSignet" | "BuilderRaised")
            && b.value("rb_pick_surface") != Some(&SettingValue::Bool(true))
        {
            if let Some(d) = b.rail_diameter {
                ui.label(format!("Ring Rail   Ø {d:.2} mm"));
            } else {
                ui.menu_button("+ Ring Rail", |ui| {
                    for spec in b.specs.iter().filter(|s| s.key.ends_with("_size_system") || s.key.ends_with("_ring_size")) {
                        ui.horizontal(|ui| {
                            ui.label(localize_field_label(&tr, spec));
                            if let Some(change) = param_widget(ui, &tr, &b, spec, b.value(&spec.key).unwrap_or(&spec.default), &mut None) {
                                changes.push((spec.key.clone(), change));
                            }
                        });
                    }
                });
            }
        }
        if matches!(b.code.as_str(), "BuilderSignet" | "BuilderEternity") {
            ui.collapsing(if vi { "Mẫu nhẫn" } else { "Styles" }, |ui| {
                styles::show(ui, &mut self.controller, &b, vi);
            });
        }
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
                &mut self.controller,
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
            award_steps_ui(ui, &mut b.award_step, vi);
            // Mode switches stay above their dependent values in a short dock.
            b.specs.sort_by_key(|s| match s.key.as_str() {
                "aw_artwork_mode" => 0,
                "aw_text" => 1,
                "aw_font" => 2,
                "aw_mirror_angle" => 3,
                "aw_start_angle" => 4,
                "aw_end_angle" => 5,
                _ => 6,
            });
            self.controller.set_award_step(b.award_step);
            if b.award_step == 2 && b.value("aw_artwork_mode") == Some(&SettingValue::Bool(true)) {
                ui.label(if vi { "Họa tiết · Chọn đường kín phẳng ở hình chiếu trên" }
                         else { "Artwork · Select closed planar curves in Top view" });
            }
        } else if b.code == "BuilderResize" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            resize_panel_ui(ui, &b, &state, &mut changes, vi);
        } else if b.code == "BuilderMeshRepair" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            mesh_repair_panel_ui(ui, &b, &state, &mut changes, vi);
        } else if b.code == "Builder3dPrinting" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            printing_panel_ui(ui, &b, &state, &mut changes, vi);
        } else if b.code == "BuilderProfilePlacer" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            if b.editing_profile {
                if state["pp_detached"].is_string() {
                    ui.label(if vi { "MSR · Chỉnh cặp đối xứng" } else { "MSR · Edit mirrored pair" });
                } else {
                    ui.label(if vi { "MSR · Chỉnh tiết diện đã chọn" } else { "MSR · Edit selected profile" });
                }
            } else {
                profile_placer_panel_ui(ui, &b, &state, &mut changes, vi);
            }
            if state["pp_detached"].is_string()
                && ui.button(if vi { "Tách đối xứng" } else { "Break Mirror" }).clicked() {
                let result = self.controller.submit("BreakMirror");
                self.feedback(result);
            }
        } else if b.code == "BuilderOutsideRingRail" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            outside_rail_panel_ui(ui, &b, &state, &mut changes, vi);
            self.ring_rail_shape_ui(ui);
        } else if b.code == "BuilderCustomRail" || b.code == "BuilderCustomRailAdvanced" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            custom_rail_panel_ui(ui, &b, &state, &mut changes, vi);
        } else if b.code == "BuilderFourProfile" {
            let state = self
                .controller
                .addon_session()
                .map(|s| s.reply.state.clone())
                .unwrap_or(serde_json::Value::Null);
            let available = |name: &str| self.controller.addon_session().is_some_and(|s|
                s.reply.options.iter().any(|o| o.name == name));
            if let Some(action) = four_profile_panel_ui(ui, &b, &state, &mut changes, available, vi) {
                let result = self.controller.submit(action);
                self.feedback(result);
            }
        } else if b.code == "BuilderSurfacePullback" {
            surface_pullback_panel_ui(ui, &b, &mut changes, vi);
        } else if b.code == "BuilderProfile" {
            let selected_shape = match b.values.get("prof_shape") {
                Some(SettingValue::Str(s)) => s.as_str(),
                _ => "comfort",
            };
            profile_shape_grid_ui(ui, "prof_shape", selected_shape, &mut changes, vi);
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
        let mut hovered_profile = None;
        let focus = self.builder_ui.focus.clone()
            .filter(|key| b.specs.iter().any(|s| s.key == *key && b.on_page(s) && !b.hidden(s)))
            .or_else(|| {
                b.specs.iter()
                    .find(|s| b.on_page(s) && !b.hidden(s) && numeric_range(s).is_some())
                    .map(|s| s.key.clone())
            });
        egui::Grid::new(("builder-params", &b.code))
            .num_columns(2)
            .spacing([4., 2.])
            .show(ui, |ui| {
                for spec in &b.specs {
                    if !b.on_page(spec) || b.hidden(spec) {
                        continue;
                    }
                    if b.code == "Builder3dPrinting" && matches!(spec.key.as_str(), "pr_manual_points" | "pr_define_dimensions") {
                        continue;
                    }
                    if b.code == "BuilderOutsideRingRail" && spec.key == "orr_lock" {
                        continue; // The shape picker already contains Lock.
                    }
                    if b.code == "BuilderProfilePlacer" && matches!(spec.key.as_str(), "pp_added_stations" | "pp_count") {
                        continue;
                    }
                    if b.code == "BuilderFourProfile" && spec.key == "frp_extra_positions" {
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
                    let field_label = if b.mirrored_angle(spec) {
                        if vi { "Góc chữ đối xứng" } else { "Text Angle Mirrored" }.to_owned()
                    } else { localize_field_label(&tr, spec) };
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
                    if matches!(spec.key.as_str(), "toc_font" | "aw_font" | "rb_font") {
                        let families = self.controller.addon_session()
                            .and_then(|s| s.reply.state["font_families"].as_array());
                        font_picker(ui, &tr, &b, spec, families, &mut changes);
                    } else if let Some(change) = ui.add_enabled_ui(enabled, |ui| {
                        param_widget(ui, &tr, &b, spec, &value, &mut hovered_profile)
                    }).inner {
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
                        // An idle frame must not snap CMD/MCP input to the slider step.
                        .clamping(egui::SliderClamping::Edits)
                        .step_by(step)
                        .show_value(false),
                );
                if r.changed() {
                    changes.push((spec.key.clone(), number_value(spec, v)));
                }
            });
        }
        self.controller.preview_profile(hovered_profile);
        let grid_changed = b.code == "BuilderKnot" && changes.iter().any(|(key, _)| key == "knot_grid");
        for (key, value) in changes {
            if let Err(e) = self.controller.set_builder_value(&key, value) {
                self.status.error(&e.to_string());
            }
        }
        if reset {
            self.controller.reset_builder_defaults();
        }
        if reset || grid_changed {
            // The viewport can be painted in this same pointer-release frame.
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
        } else if undo_boolean {
            let result = self.controller.request_undo_boolean();
            self.feedback(result);
            ui.ctx().request_repaint();
        } else if accept {
            let result = self.controller.accept_addon_builder();
            self.feedback(result);
        }
        if cancel || accept {
            self.clear_closed_builder_input(ui.ctx());
        }
        true
    }

    /// The thumbnail: the command's menu picture and a live sketch of the current layout.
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
                    if let Some(change) = param_widget(ui, self.controller.tr(), b, spec, &value, &mut None) {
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
        if cancel || ok {
            self.clear_closed_builder_input(ui.ctx());
        }
    }

    // A failed CMD option stays editable while its builder is open. Once the user
    // closes the panel it must not intercept Undo or leak into the next command.
    fn clear_closed_builder_input(&mut self, ctx: &egui::Context) {
        if self.controller.addon_builder().is_none() {
            self.transcript.set_draft("");
            self.release_command_editor_focus(ctx);
        }
    }

    fn builder_thumbnail(&mut self, ui: &mut egui::Ui, b: &AddonBuilder, tr: &lamynus_addons::i18n::Tr) {
        let vi = tr.lang() == lamynus_addons::i18n::Lang::Vi;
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

fn profile_icon(ui: &mut egui::Ui, kind: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(38., 26.), Sense::click());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 2, Color32::from_gray(17));
    let shape = match kind {
        "oval" | "curved_oval" | "curved_round" => "round",
        "bevel" => "beveled",
        "half_round" | "dome" => "d",
        _ => kind,
    };
    let outline = match shape {
        "octagonal" => vec![[-0.5,0.], [0.5,0.], [1.,0.25], [1.,0.75], [0.5,1.], [-0.5,1.], [-1.,0.75], [-1.,0.25]],
        "shield" => vec![[0.,0.], [0.85,0.35], [1.,1.], [-1.,1.], [-0.85,0.35]],
        _ => thumb_profile_points(shape),
    };
    let width = if kind.ends_with("round") && kind != "half_round" { 10. } else { 15. };
    let points = outline.iter().map(|[x,y]| {
        let bend = if kind.starts_with("curved_") { 6. * (x*x-0.5) } else { 0. };
        rect.center() + egui::vec2(width*x, (0.5-y)*16. + bend)
    }).collect();
    p.add(egui::Shape::closed_line(points, Stroke::new(1.3, Color32::GOLD)));
    response
}

fn font_picker(
    ui: &mut egui::Ui, tr: &lamynus_addons::i18n::Tr, b: &AddonBuilder, spec: &SettingSpec,
    families: Option<&Vec<serde_json::Value>>, changes: &mut Vec<(String, SettingValue)>,
) {
    let Kind::Enum { choices } = &spec.kind else { return };
    let other = format!("{}_other", spec.key);
    let selected = match b.value(&other) {
        Some(SettingValue::Str(s)) if !s.is_empty() => s.clone(),
        _ => display_value_tr(tr, spec, b.value(&spec.key).unwrap_or(&spec.default)),
    };
    egui::ComboBox::from_id_salt(("builder-font", &spec.key))
        .selected_text(&selected).width(110.).show_ui(ui, |ui| {
            for (i, name) in choices.iter().enumerate() {
                let label = localize_choice_label(tr, spec, i, name);
                if ui.selectable_label(selected == label, label).clicked() {
                    changes.push((spec.key.clone(), SettingValue::Str(name.clone())));
                    changes.push((other.clone(), SettingValue::Str(String::new())));
                }
            }
            for name in families.into_iter().flatten().filter_map(|v| v.as_str()) {
                if !choices.iter().any(|c| c.eq_ignore_ascii_case(name))
                    && ui.selectable_label(name == selected, name).clicked()
                {
                    changes.push((other.clone(), SettingValue::Str(name.into())));
                }
            }
        });
}

/// A row's editor. Returns the new value when the user changed it.
fn param_widget(
    ui: &mut egui::Ui,
    tr: &lamynus_addons::i18n::Tr,
    b: &AddonBuilder,
    spec: &SettingSpec,
    value: &SettingValue,
    hovered_profile: &mut Option<(String, String)>,
) -> Option<SettingValue> {
    match (&spec.kind, value) {
        (_, SettingValue::Int(n)) if spec.key == "pat_pattern" => {
            let mut id = *n;
            egui::ComboBox::from_id_salt("pattern-number")
                .selected_text(id.to_string()).width(84.).show_ui(ui, |ui| {
                    for i in 1..=40 { ui.selectable_value(&mut id, i, i.to_string()); }
                });
            (id != *n).then_some(SettingValue::Int(id))
        }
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
                        if matches!(spec.key.as_str(), "et_edge_profile" | "sg_top_profile" | "sg_edge_profile"
                            | "sg_middle_profile" | "jr_rail_profile" | "jr_profile" | "aw_inner_rail"
                            | "aw_outer_rail" | "rb_shank_profile" | "rb_text_profile") {
                            ui.horizontal(|ui| {
                                let icon = profile_icon(ui, c);
                                let row = ui.selectable_value(&mut chosen, c.clone(), text);
                                if icon.clicked() { chosen = c.clone(); ui.close(); }
                                if (icon.hovered() || row.hovered()) && chosen == *current && c != current {
                                    *hovered_profile = Some((spec.key.clone(), c.clone()));
                                }
                            });
                        } else {
                            ui.selectable_value(&mut chosen, c.clone(), text);
                        }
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
                    .min_decimals(decimals(step))
                    .max_decimals(6)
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
    tr: &lamynus_addons::i18n::Tr,
) {
    let vi = tr.lang() == lamynus_addons::i18n::Lang::Vi;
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
    tr: &lamynus_addons::i18n::Tr,
    b: &AddonBuilder,
    add_size: &mut String,
    add_cut: &mut String,
    changes: &mut Vec<(String, SettingValue)>,
) {
    let vi = tr.lang() == lamynus_addons::i18n::Lang::Vi;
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
    controller: &mut crate::session::Controller,
    has_last: bool,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) -> bool {
    let cols = match b.values.get("knot_columns") {
        Some(SettingValue::Int(n)) => (*n).clamp(1, 12) as usize,
        _ => 4,
    };
    let rows = match b.values.get("knot_rows") {
        Some(SettingValue::Int(n)) => (*n).clamp(1, 12) as usize,
        _ => 3,
    };
    let raw = match b.values.get("knot_grid") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "",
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
                .on_hover_text(if vi { "Grid=   Khôi phục lưới mặc định" } else { "Grid=   Restore the default grid" })
                .clicked()
                && !raw.is_empty()
            {
                // An explicit all-X grid is a custom pattern. Only an empty grid
                // restores the regular strand, just like the CMD option Grid=.
                for row in &mut row_strs {
                    row.fill('X');
                }
                changes.push(("knot_grid".to_owned(), SettingValue::Str(String::new())));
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
        egui::ScrollArea::both().id_salt("knot-grid-scroll")
            .max_height(180.).auto_shrink([false, true]).show(ui, |ui| {
                for r in 0..rows {
                    ui.horizontal(|ui| {
                        for c in 0..cols {
                            let ch = row_strs[r][c];
                            let fill = match ch {
                                'X' => egui::Color32::from_rgb(56, 128, 196),
                                'L' => egui::Color32::from_rgb(196, 140, 56),
                                _ => egui::Color32::WHITE,
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(ch.to_string())
                                    .color(if ch == '.' { Color32::BLACK } else { Color32::WHITE })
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
            });
        if changed {
            let encoded = row_strs
                .iter()
                .map(|row| row.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("/");
            changes.push(("knot_grid".to_owned(), SettingValue::Str(encoded)));
        }

        styles::show(ui, controller, b, vi);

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
        ["1. Biên dạng và kích thước", "2. Tiết diện, tia và viền", "3. Chữ và họa tiết"]
    } else {
        ["1. Rail Shapes and Dimensions", "2. Profile, Starburst & Bezel", "3. Text and Artwork"]
    };
    ui.vertical(|ui| {
        for (idx, label) in labels.iter().enumerate() {
            ui.selectable_value(step, idx as u8, *label);
        }
    });
    ui.horizontal(|ui| {
        if ui.add_enabled(*step > 0, egui::Button::new(if vi { "◀ Trước" } else { "◀ Back" })).clicked() {
            *step -= 1;
        }
        if ui.add_enabled(*step < 2, egui::Button::new(if vi { "Tiếp ▶" } else { "Next ▶" })).clicked() {
            *step += 1;
        }
    });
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

fn resize_selection(raw: &str, size: f64, multiple: bool) -> String {
    let mut values: Vec<_> = if multiple {
        raw.split([',',';',' ']).filter(|s| !s.is_empty()).map(str::to_string).collect()
    } else { Vec::new() };
    if values.iter().any(|v| v.parse::<f64>() == Ok(size)) {
        values.retain(|v| v.parse::<f64>() != Ok(size));
    } else {
        values.push(size.to_string());
    }
    values.join(", ")
}

fn resize_size_button(ui: &mut egui::Ui, sizes: &str, size: f64) -> (egui::Rect, Option<String>) {
    let selected = sizes.split([',', ';', ' ']).any(|v| v.parse::<f64>() == Ok(size));
    let button = ui.selectable_label(selected, size.to_string());
    let next = button.clicked().then(|| {
        let (_, multi) = super::selection_modifiers(ui);
        resize_selection(sizes, size, multi)
    });
    (button.rect, next)
}

fn resize_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let protect = match b.values.get("rs_protect_head") {
        Some(SettingValue::Bool(v)) => *v,
        _ => true,
    };
    let detected = state.get("rs_detected_diameter").and_then(|v| v.as_f64());
    let skipped_gems = state.get("rs_skipped_gems").and_then(|v| v.as_u64()).unwrap_or(0);
    ui.group(|ui| {
        let system = match b.value("rs_size_system") {
            Some(SettingValue::Str(v)) => v.as_str(),
            _ => "us",
        };
        let sizes = match b.value("rs_sizes") {
            Some(SettingValue::Str(v)) => v.as_str(),
            _ => "",
        };
        let (range,label) = match system {
            "iso" => ((41,80,1.),"ISO · mm"),
            "diameter"|"vnm" => ((48,100,0.25),"Ø mm"),
            _ => ((4,60,0.25),"US"),
        };
        ui.small(format!("{label} · {}",if vi { "Giữ Ctrl để chọn nhiều cỡ" } else { "Ctrl+click for multiple sizes" }));
        egui::ScrollArea::vertical().id_salt("rs_output_sizes").max_height(78.).show(ui,|ui| {
            ui.horizontal_wrapped(|ui| {
                for i in range.0..=range.1 {
                    let size = i as f64 * range.2;
                    if let (_, Some(next)) = resize_size_button(ui, sizes, size) {
                        changes.push(("rs_sizes".into(), SettingValue::Str(next)));
                    }
                }
            });
        });
        if let Some(d) = detected {
            ui.label(
                RichText::new(if vi {
                    format!("Vòng ni phát hiện: Ø{d:.2} mm")
                } else {
                    format!("Detected Ring Rail: Ø{d:.2} mm")
                })
                .small()
                .color(super::theme::ACCENT),
            );
        }
        if skipped_gems > 0 {
            ui.label(
                RichText::new(if vi {
                    format!("Đã tự bỏ qua {skipped_gems} viên đá quý")
                } else {
                    format!("Auto-excluded {skipped_gems} gem(s)")
                })
                .small()
                .color(super::theme::MUTED),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(protect, if vi { "Bảo vệ chấu / đầu" } else { "Protect Head" })
                .clicked()
                && !protect
            {
                changes.push(("rs_protect_head".to_owned(), SettingValue::Bool(true)));
            }
            if ui
                .selectable_label(!protect, if vi { "Đai trơn đều" } else { "Plain Band" })
                .clicked()
                && protect
            {
                changes.push(("rs_protect_head".to_owned(), SettingValue::Bool(false)));
            }
        });
    });
}

#[test]
fn resize_click_ctrl_pointer_adds_removes_and_replaces() {
    use egui::{Event, Modifiers, PointerButton};
    let ctx = egui::Context::default();
    let mut sizes = "16.51, 18.13".to_owned();
    let mut pos = egui::Pos2::ZERO;
    let mut frame = |events: Vec<Event>| {
        let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            let (rect, change) = resize_size_button(ui, &sizes, 19.25);
            pos = rect.center();
            if let Some(next) = change { sizes = next; }
        });
        output.textures_delta.clear();
        (pos, sizes.clone())
    };
    let (pos, _) = frame(vec![]);
    for (ctrl, expected) in [(true,"16.51, 18.13, 19.25"),(true,"16.51, 18.13"),(false,"19.25")] {
        let modifiers = Modifiers { ctrl, command: ctrl, ..Modifiers::NONE };
        let click = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers };
        frame(vec![Event::ModifiersChanged(modifiers),Event::PointerMoved(pos),click(true)]);
        let (_, actual) = frame(vec![Event::ModifiersChanged(modifiers), click(false),
            Event::ModifiersChanged(Modifiers::NONE)]);
        assert_eq!(actual, expected);
    }
}

#[test]
fn resize_click_replaces_ctrl_click_toggles_without_losing_custom_sizes() {
    assert_eq!(resize_selection("6, 8",7.25,false),"7.25");
    assert_eq!(resize_selection("7.25",8.,true),"7.25, 8");
    assert_eq!(resize_selection("17.13; 18.00",18.,true),"17.13");
    assert_eq!(resize_selection("7,7.0",7.,true),"");
}

fn mesh_repair_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let mode = match b.values.get("mr_mode") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "auto",
    };
    let preset = match b.values.get("mr_preset") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "standard",
    };
    let in_parts = state.get("mr_input_parts").and_then(|v| v.as_u64()).unwrap_or(0);
    let in_tris = state.get("mr_input_tris").and_then(|v| v.as_u64()).unwrap_or(0);
    let will_merge = state.get("mr_will_merge").and_then(|v| v.as_bool()).unwrap_or(false);
    ui.group(|ui| {
        if in_parts > 0 {
            ui.label(
                RichText::new(if vi {
                    format!("Đầu vào: {in_parts} khối ({in_tris} tam giác)")
                } else {
                    format!("Input: {in_parts} part(s) ({in_tris} tris)")
                })
                .small()
                .color(super::theme::INK),
            );
        }
        ui.horizontal_wrapped(|ui| {
            let modes = if vi {
                [("auto", "Tự động"), ("voxel_union", "Gộp 1 khối"), ("clean_each", "Sửa từng lưới")]
            } else {
                [("auto", "Auto"), ("voxel_union", "Merge 1 Solid"), ("clean_each", "Clean Each")]
            };
            for (val, lbl) in modes {
                if ui.selectable_label(mode == val, lbl).clicked() && mode != val {
                    changes.push(("mr_mode".to_owned(), SettingValue::Str(val.to_owned())));
                }
            }
        });
        if mode != "clean_each" {
            ui.horizontal_wrapped(|ui| {
                let presets = if vi {
                    [("fast", "Nhanh 0.15"), ("standard", "Chuẩn 0.08"), ("fine", "Mịn 0.05")]
                } else {
                    [("fast", "Fast 0.15"), ("standard", "Standard 0.08"), ("fine", "Fine 0.05")]
                };
                for (val, lbl) in presets {
                    if ui.selectable_label(preset == val, lbl).clicked() && preset != val {
                        changes.push(("mr_preset".to_owned(), SettingValue::Str(val.to_owned())));
                    }
                }
            });
        }
        if will_merge {
            ui.label(
                RichText::new(if vi {
                    "Xem trước nhanh bằng lưới thô — nhấn ✔ Tạo để gộp kín độ phân giải đầy đủ."
                } else {
                    "Coarse preview active — click ✔ Apply to fuse at full resolution."
                })
                .small()
                .color(super::theme::ACCENT),
            );
        }
    });
}

fn printing_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let support_type = match b.values.get("pr_support_type") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "tapered",
    };
    let manual_cylinder = support_type == "cylinder" && b.value("pr_auto_supports") == Some(&SettingValue::Bool(false));
    if ui.button(if vi { "Cylinder Supports · đặt trụ" } else { "Cylinder Supports" }).clicked() {
        changes.push(("pr_support_type".into(), SettingValue::Str("cylinder".into())));
        changes.push(("pr_auto_supports".into(), SettingValue::Bool(false)));
    }
    ui.horizontal_wrapped(|ui| {
        for (label, tip, foot) in [("Medium Tapered", 0.55, 1.2), ("Large Tapered", 0.8, 1.8)] {
            if ui.button(label).clicked() {
                changes.push(("pr_support_type".into(), SettingValue::Str("tapered_line".into())));
                changes.push(("pr_start_diameter".into(), SettingValue::Float(tip)));
                changes.push(("pr_end_diameter".into(), SettingValue::Float(foot)));
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (label, chain, large) in [("Blend Supports", true, false), ("Shared Start", false, false),
            ("Large Shared Start", false, true)] {
            if ui.button(label).clicked() {
                changes.push(("pr_support_type".into(), SettingValue::Str("blend".into())));
                changes.push(("pr_chain".into(), SettingValue::Bool(chain)));
                changes.push(("pr_start_diameter".into(), SettingValue::Float(if large { 1.2 } else { 0.55 })));
                changes.push(("pr_end_diameter".into(), SettingValue::Float(0.55)));
            }
        }
    });
    if support_type == "blend" {
        let mut quad = ["pr_mirror_x", "pr_mirror_y"].iter().all(|k| b.value(k) == Some(&SettingValue::Bool(true)));
        if ui.checkbox(&mut quad, "Quad Mirror").changed() {
            for key in ["pr_mirror_x", "pr_mirror_y"] {
                changes.push((key.into(), SettingValue::Bool(quad)));
            }
        }
        ui.label(if vi { "Chọn điểm đầu và các điểm nối. U lùi một điểm. Enter để tạo chân đỡ." }
            else { "Pick start and endpoints. U removes the last pick. Enter creates supports." });
        return;
    }
    if support_type == "tapered_line" {
        ui.label(if vi { "Chọn đầu chạm rồi chọn chân. Tắt AutoProject để dùng chung điểm đầu. Enter để hoàn tất." }
            else { "Pick tip then foot. Turn off AutoProject to share the tip. Enter to finish." });
        return;
    }
    if manual_cylinder {
        ui.label(if vi { "Giữ Shift khi chọn gốc để đặt đường kính và chiều cao. Không giữ Shift: dùng lại kích thước." }
            else { "Hold Shift at the base to set diameter and height. Otherwise, reuse the dimensions." });
        let mut define = b.value("pr_define_dimensions") == Some(&SettingValue::Bool(true));
        if ui.checkbox(&mut define, if vi { "Đặt kích thước bằng ba click" } else { "Set dimensions with three clicks" }).changed() {
            changes.push(("pr_define_dimensions".into(), SettingValue::Bool(define)));
        }
        return;
    }
    let mut auto_repair = match b.values.get("pr_auto_repair") {
        Some(SettingValue::Bool(v)) => *v,
        _ => false,
    };
    let health = state.get("pr_health");
    let ready = health.and_then(|h| h.get("ready")).and_then(|v| v.as_bool()).unwrap_or(false);
    let open = health.and_then(|h| h.get("open_edges")).and_then(|v| v.as_u64()).unwrap_or(0);
    let nm = health.and_then(|h| h.get("non_manifold")).and_then(|v| v.as_u64()).unwrap_or(0);
    let parts = health.and_then(|h| h.get("parts")).and_then(|v| v.as_u64()).unwrap_or(0);
    let auto_c = health.and_then(|h| h.get("auto_count")).and_then(|v| v.as_u64()).unwrap_or(0);
    let manual_c = health.and_then(|h| h.get("manual_count")).and_then(|v| v.as_u64()).unwrap_or(0);
    let overhang_c = health.and_then(|h| h.get("overhang_faces")).and_then(|v| v.as_u64()).unwrap_or(0);

    let manual_pts: Vec<[f64; 3]> = state
        .get("pr_manual_list")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    ui.group(|ui| {
        if parts > 0 {
            ui.horizontal_wrapped(|ui| {
                if ready {
                    ui.label(
                        RichText::new(if vi {
                            "File đạt chuẩn in (1 khối kín)"
                        } else {
                            "Print Ready (1 watertight solid)"
                        })
                        .small()
                        .strong()
                        .color(super::theme::ACCENT),
                    );
                } else {
                    ui.label(
                        RichText::new(if vi {
                            format!("Cảnh báo: {parts} khối · {open} cạnh hở · {nm} phi đa tạp")
                        } else {
                            format!("Check: {parts} parts · {open} open · {nm} non-manifold")
                        })
                        .small()
                        .color(WARN),
                    );
                    if ui
                        .checkbox(
                            &mut auto_repair,
                            if vi { "Tự sửa & gộp" } else { "Auto-Fix & Merge" },
                        )
                        .changed()
                    {
                        changes.push(("pr_auto_repair".to_owned(), SettingValue::Bool(auto_repair)));
                    }
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            let kinds = if vi {
                [
                    ("tapered", "Côn BelSupport"),
                    ("cylinder", "Trụ"),
                    ("tree", "Cây Tree"),
                    ("ring_sprue", "Sprue MT9"),
                ]
            } else {
                [
                    ("tapered", "Tapered"),
                    ("cylinder", "Cylinder"),
                    ("tree", "Tree"),
                    ("ring_sprue", "Ring Sprue"),
                ]
            };
            for (val, lbl) in kinds {
                if ui.selectable_label(support_type == val, lbl).clicked() && support_type != val {
                    changes.push(("pr_support_type".to_owned(), SettingValue::Str(val.to_owned())));
                }
            }
        });
        if parts > 0 {
            ui.label(
                RichText::new(if vi {
                    format!("Tự động: {auto_c} trụ · Thủ công: {manual_c} trụ · Vùng treo: {overhang_c} mặt")
                } else {
                    format!("Auto: {auto_c} · Manual: {manual_c} · Overhangs: {overhang_c} faces")
                })
                .small()
                .color(super::theme::MUTED),
            );
        }
        ui.horizontal_wrapped(|ui| {
            let serialize_pts = |pts: &[[f64; 3]]| -> String {
                let body = pts
                    .iter()
                    .map(|p| format!("{:.4},{:.4},{:.4}", p[0], p[1], p[2]))
                    .collect::<Vec<_>>()
                    .join(";");
                format!("set:{body}")
            };
            if ui
                .add_enabled(
                    !manual_pts.is_empty(),
                    egui::Button::new(if vi { "Xoá trụ tay cuối" } else { "Undo Manual" }).small(),
                )
                .clicked()
            {
                let trimmed = &manual_pts[..manual_pts.len() - 1];
                changes.push((
                    "pr_manual_points".to_owned(),
                    SettingValue::Str(serialize_pts(trimmed)),
                ));
            }
            if ui
                .add_enabled(
                    !manual_pts.is_empty(),
                    egui::Button::new(if vi { "Xoá hết trụ tay" } else { "Clear Manual" }).small(),
                )
                .clicked()
            {
                changes.push((
                    "pr_manual_points".to_owned(),
                    SettingValue::Str("set:".to_owned()),
                ));
            }
        });
        ui.label(
            RichText::new(if vi {
                "Bấm lên mẫu trong khung nhìn để cắm thêm trụ tay."
            } else {
                "Click model in viewport to place extra manual supports."
            })
            .small()
            .color(super::theme::MUTED),
        );
    });
}

fn thumb_profile_points(kind: &str) -> Vec<[f32; 2]> {
    let n = 12usize;
    match kind {
        "d" => {
            let mut p = vec![[1.0, 0.0]];
            for k in 0..=n {
                let a = std::f32::consts::PI * k as f32 / n as f32;
                p.push([a.cos(), a.sin()]);
            }
            p.push([-1.0, 0.0]);
            p
        }
        "comfort" => (0..2 * n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / (2 * n) as f32;
                let (c, s) = (a.cos(), a.sin());
                let y = if s >= 0.0 { 0.15 + 0.85 * s } else { 0.15 * (1.0 + s) };
                [c.signum() * c.abs().powf(0.6), y]
            })
            .collect(),
        "court" => (0..2 * n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / (2 * n) as f32;
                let (c, s) = (a.cos(), a.sin());
                let y = if s >= 0.0 { 0.25 + 0.75 * s } else { 0.25 * (1.0 + s) };
                [c, y]
            })
            .collect(),
        "knife" => vec![[1.0, 0.0], [1.0, 0.4], [0.0, 1.0], [-1.0, 0.4], [-1.0, 0.0]],
        "double_knife" => vec![[1.0, 0.0], [1.0, 0.35], [0.52, 1.0], [0.0, 0.62], [-0.52, 1.0], [-1.0, 0.35], [-1.0, 0.0]],
        "round" => (0..2 * n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / (2 * n) as f32;
                [a.cos(), 0.5 + 0.5 * a.sin()]
            })
            .collect(),
        "beveled" => vec![[1.0, 0.0], [1.0, 0.68], [0.72, 1.0], [-0.72, 1.0], [-1.0, 0.68], [-1.0, 0.0]],
        "concave" => vec![[1.0, 0.0], [1.0, 1.0], [0.55, 0.78], [0.0, 0.62], [-0.55, 0.78], [-1.0, 1.0], [-1.0, 0.0]],
        "cathedral" => vec![[1.0, 0.0], [1.0, 0.26], [0.68, 0.38], [0.42, 0.90], [0.0, 1.0], [-0.42, 0.90], [-0.68, 0.38], [-1.0, 0.26], [-1.0, 0.0]],
        "cushion" => (0..2 * n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / (2 * n) as f32;
                let (c, s) = (a.cos(), a.sin());
                [c.signum() * c.abs().powf(0.55), 0.5 + 0.5 * s.signum() * s.abs().powf(0.55)]
            })
            .collect(),
        "euro_shank" => (0..2 * n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / (2 * n) as f32;
                let (c, s) = (a.cos(), a.sin());
                let y = if s < -0.55 { 0.0 } else { 0.5 + 0.5 * s.signum() * s.abs().powf(0.45) };
                [c.signum() * c.abs().powf(0.42), y]
            })
            .collect(),
        "channel" => vec![[1.0, 0.0], [1.0, 1.0], [0.54, 1.0], [0.54, 0.50], [-0.54, 0.50], [-0.54, 1.0], [-1.0, 1.0], [-1.0, 0.0]],
        "signet" => vec![[0.70, 0.0], [1.0, 0.72], [0.80, 0.92], [0.0, 1.0], [-0.80, 0.92], [-1.0, 0.72], [-0.70, 0.0]],
        _ => vec![[1.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, 0.0]],
    }
}

fn profile_shape_grid_ui(
    ui: &mut egui::Ui,
    setting_key: &str,
    selected: &str,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let catalog: &[(&str, &str, &str)] = &[
        ("flat", "Phẳng", "Flat"),
        ("d", "Chữ D", "D-Shape"),
        ("comfort", "Comfort", "Comfort"),
        ("court", "Court", "Court"),
        ("knife", "Knife", "Knife"),
        ("double_knife", "Knife Đôi", "Dbl Knife"),
        ("round", "Tròn", "Round"),
        ("beveled", "Vát", "Bevel"),
        ("concave", "Lõm", "Concave"),
        ("cathedral", "Nhà thờ", "Cathedral"),
        ("cushion", "Cushion", "Cushion"),
        ("euro_shank", "Euro", "Euro"),
        ("channel", "Rãnh", "Channel"),
        ("signet", "Signet", "Signet"),
    ];
    ui.group(|ui| {
        ui.label(
            RichText::new(if vi { "Thư viện biên dạng (14 mẫu)" } else { "Profile Library (14 shapes)" })
                .small()
                .color(super::theme::MUTED),
        );
        ui.horizontal_wrapped(|ui| {
            for &(key, label_vi, label_en) in catalog {
                let active = selected == key;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(40., 36.), Sense::click());
                let painter = ui.painter_at(rect);
                let fill = if active {
                    Color32::from_rgb(56, 76, 98)
                } else {
                    Color32::from_gray(42)
                };
                let stroke = if active {
                    Stroke::new(1.5, super::theme::ACCENT)
                } else {
                    Stroke::new(1.0, super::theme::EDGE)
                };
                painter.rect(rect, 3, fill, stroke, egui::StrokeKind::Inside);
                let cx = rect.center().x;
                let base_y = rect.top() + 20.;
                let pts: Vec<egui::Pos2> = thumb_profile_points(key)
                    .into_iter()
                    .map(|[x, y]| egui::pos2(cx + x * 12.0, base_y - y * 14.0))
                    .collect();
                painter.add(egui::Shape::closed_line(
                    pts,
                    Stroke::new(1.5, Color32::from_rgb(240, 210, 120)),
                ));
                let lbl = if vi { label_vi } else { label_en };
                painter.text(
                    egui::pos2(rect.center().x, rect.bottom() - 3.),
                    egui::Align2::CENTER_BOTTOM,
                    lbl,
                    egui::FontId::proportional(8.5),
                    if active { Color32::WHITE } else { super::theme::MUTED },
                );
                if resp.on_hover_text(lbl).clicked() && !active {
                    changes.push((setting_key.to_owned(), SettingValue::Str(key.to_owned())));
                }
            }
        });
    });
}

fn profile_placer_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let mode = match b.values.get("pp_mode") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "ring_set",
    };
    let shape = match b.values.get("pp_shape") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "comfort",
    };
    let added = match b.values.get("pp_added_stations") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "",
    };
    let rails = state.get("pp_detected_rails").and_then(|v| v.as_u64()).unwrap_or(0);
    let has_second = state.get("pp_has_second_rail").and_then(|v| v.as_bool()).unwrap_or(false);
    ui.group(|ui| {
        ui.horizontal_wrapped(|ui| {
            let modes = if vi {
                [("ring_set", "Bộ quanh ni"), ("free_place", "Đặt tự do")]
            } else {
                [("ring_set", "Ring Set"), ("free_place", "Free Place")]
            };
            for (val, lbl) in modes {
                if ui.selectable_label(mode == val, lbl).clicked() && mode != val {
                    changes.push(("pp_mode".to_owned(), SettingValue::Str(val.to_owned())));
                }
            }
            // Keep the two layouts beside Ring Set, above the library even at high DPI.
            if mode == "ring_set" && let Some(SettingValue::Int(count)) = b.value("pp_count") {
                ui.horizontal(|ui| {
                    ui.label(if vi { "Số mẫu" } else { "Count" });
                    for n in [3, 5] {
                        let button = egui::Button::selectable(*count == n, n.to_string());
                        if ui.add_sized([30., 20.], button).clicked() && *count != n {
                            changes.push(("pp_count".to_owned(), SettingValue::Int(n)));
                        }
                    }
                });
            }
            if rails > 0 {
                ui.label(
                    RichText::new(if vi {
                        format!("Ray: {rails}{}", if has_second { " (2 ray)" } else { "" })
                    } else {
                        format!("Rails: {rails}{}", if has_second { " (2nd rail)" } else { "" })
                    })
                    .small()
                    .color(super::theme::ACCENT),
                );
            }
        });
        if mode == "free_place" {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if vi { "+ Ghim profile" } else { "+ Add Profile" })
                    .clicked() && let Some(entry) = state["pp_pin"].as_str()
                {
                    let next = if added.trim().is_empty() {
                        entry.to_owned()
                    } else {
                        format!("{added};{entry}")
                    };
                    changes.push(("pp_added_stations".to_owned(), SettingValue::Str(next)));
                }
                if !added.trim().is_empty()
                    && ui
                        .button(if vi { "Xoá điểm đã ghim" } else { "Clear Added" })
                        .clicked()
                {
                    changes.push(("pp_added_stations".to_owned(), SettingValue::Str(String::new())));
                }
            });
        }
        ui.label(
            RichText::new(if vi {
                "Kéo trực tiếp mũi tên/chấm trên khung nhìn để chỉnh Rộng, Cao, Vị trí, Nghiêng."
            } else {
                "Drag viewport handles directly to resize width/height, slide position, or tilt."
            })
            .small()
            .color(super::theme::MUTED),
        );
    });
    profile_shape_grid_ui(ui, "pp_shape", shape, changes, vi);
}

fn outside_rail_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let shape = match b.values.get("orr_shape") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "smooth",
    };
    let mut lock = match b.values.get("orr_lock") {
        Some(SettingValue::Bool(v)) => *v,
        _ => true,
    };
    let d = state.get("orr_rail_diameter").and_then(|v| v.as_f64());
    let shapes: &[(&str, &str, &str)] = &[
        ("smooth", "Trơn", "Smooth"),
        ("cathedral", "Cathedral", "Cathedral"),
        ("euro_shank", "Euro", "Euro"),
        ("square", "Vuông", "Square"),
        ("peaked", "Nhọn", "Peaked"),
        ("oval", "Oval", "Oval"),
        ("bypass_taper", "Bypass", "Bypass"),
    ];
    ui.group(|ui| {
        ui.horizontal_wrapped(|ui| {
            if let Some(d) = d {
                ui.label(
                    RichText::new(if vi {
                        format!("Ni trong: Ø{d:.2} mm")
                    } else {
                        format!("Inner Rail: Ø{d:.2} mm")
                    })
                    .small()
                    .color(super::theme::ACCENT),
                );
            }
            if ui
                .checkbox(
                    &mut lock,
                    if vi { "Khóa vùng chỉnh" } else { "Lock" },
                )
                .changed()
            {
                changes.push(("orr_lock".to_owned(), SettingValue::Bool(lock)));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for &(key, lbl_vi, lbl_en) in shapes {
                let active = shape == key;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(42., 38.), Sense::click());
                let painter = ui.painter_at(rect);
                let fill = if active { Color32::from_rgb(56, 76, 98) } else { Color32::from_gray(42) };
                let stroke = if active { Stroke::new(1.5, super::theme::ACCENT) } else { Stroke::new(1.0, super::theme::EDGE) };
                painter.rect(rect, 3, fill, stroke, egui::StrokeKind::Inside);
                let c = egui::pos2(rect.center().x, rect.top() + 14.);
                painter.circle_stroke(c, 5.5, Stroke::new(1.0, Color32::from_rgb(200, 90, 90)));
                let outer_pts: Vec<egui::Pos2> = (0..24)
                    .map(|k| {
                        let t = std::f32::consts::TAU * k as f32 / 24.0;
                        let (cs, sn) = (t.cos(), t.sin());
                        let th = match key {
                            "cathedral" if cs > 0.0 => 3.0 + 4.5 * cs,
                            "euro_shank" if cs < 0.0 => 3.0 + 3.2 * (cs.abs() * sn.abs()),
                            "square" => {
                                let p = (cs.abs().powf(3.2) + sn.abs().powf(3.2)).powf(-1.0 / 3.2);
                                return egui::pos2(c.x + sn * (8.5 * p), c.y - cs * (8.5 * p));
                            }
                            "peaked" if cs > 0.0 => 2.5 + 5.0 * cs.powf(3.0),
                            "oval" => 2.2 + 4.2 * cs.abs(),
                            "bypass_taper" => 3.2 * (1.0 + 0.25 * sn),
                            _ => if cs > 0.0 { 2.5 + 3.5 * cs * cs } else { 2.5 + 1.2 * cs * cs },
                        };
                        egui::pos2(c.x + sn * (5.5 + th), c.y - cs * (5.5 + th))
                    })
                    .collect();
                painter.add(egui::Shape::closed_line(
                    outer_pts,
                    Stroke::new(1.4, Color32::from_rgb(120, 230, 150)),
                ));
                let lbl = if vi { lbl_vi } else { lbl_en };
                painter.text(
                    egui::pos2(rect.center().x, rect.bottom() - 2.5),
                    egui::Align2::CENTER_BOTTOM,
                    lbl,
                    egui::FontId::proportional(8.5),
                    if active { Color32::WHITE } else { super::theme::MUTED },
                );
                if resp.on_hover_text(lbl).clicked() && !active {
                    changes.push(("orr_shape".to_owned(), SettingValue::Str(key.to_owned())));
                }
            }
        });
        ui.label(
            RichText::new(if vi {
                "Kéo mũi tên đỉnh/bên/đáy trên khung nhìn Front để chỉnh độ dày."
            } else {
                "Drag Top / Side / Bottom arrows directly in the Front viewport."
            })
            .small()
            .color(super::theme::MUTED),
        );
    });
}

fn custom_rail_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let status = state.get("cr_status");
    let has_inner = status.and_then(|s| s.get("has_inner_rail")).and_then(|v| v.as_bool()).unwrap_or(false);
    let has_outer = status.and_then(|s| s.get("has_outside_rail")).and_then(|v| v.as_bool()).unwrap_or(false);
    let has_top = status.and_then(|s| s.get("has_top_shape")).and_then(|v| v.as_bool()).unwrap_or(false);
    let has_side = status.and_then(|s| s.get("has_side_profile")).and_then(|v| v.as_bool()).unwrap_or(false);
    let advanced = status.and_then(|s| s.get("advanced")).and_then(|v| v.as_bool()).unwrap_or(b.code == "BuilderCustomRailAdvanced");

    ui.group(|ui| {
        ui.horizontal_wrapped(|ui| {
            let chip = |ui: &mut egui::Ui, ok: bool, txt: &str| {
                let col = if ok { super::theme::ACCENT } else { super::theme::MUTED };
                ui.label(RichText::new(txt).small().color(col));
            };
            chip(ui, has_inner, if vi { if has_inner { "✓ Ray trong" } else { "• Chưa có ray" } } else if has_inner { "✓ Inner Rail" } else { "• Need Rail" });
            if advanced {
                chip(ui, has_outer, if vi { if has_outer { "✓ Ray ngoài" } else { "○ Ray ngoài" } } else if has_outer { "✓ Outside Rail" } else { "○ Outside Rail" });
            }
            chip(ui, has_top, if vi { if has_top { "✓ Dáng Top" } else { "• Chưa có dáng Top" } } else if has_top { "✓ Top Shape" } else { "• Need Top Curve" });
            if advanced {
                chip(ui, has_side, if vi { if has_side { "✓ Dáng Side" } else { "○ Dáng Side" } } else if has_side { "✓ Side Curve" } else { "○ Side Curve" });
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut size_ref = match b.values.get("cr_ring_size_ref") {
                Some(SettingValue::Bool(v)) => *v,
                _ => true,
            };
            let mut mirror = match b.values.get("cr_mirror") {
                Some(SettingValue::Bool(v)) => *v,
                _ => false,
            };
            let mut rotate = match b.values.get("cr_rotate") {
                Some(SettingValue::Bool(v)) => *v,
                _ => false,
            };
            let mut split = match b.values.get("cr_split_halves") {
                Some(SettingValue::Bool(v)) => *v,
                _ => false,
            };
            if ui.checkbox(&mut size_ref, if vi { "Gióng ni" } else { "Size Ref" }).changed() {
                changes.push(("cr_ring_size_ref".to_owned(), SettingValue::Bool(size_ref)));
            }
            if ui.checkbox(&mut mirror, if vi { "Đối xứng Y" } else { "Mirror" }).changed() {
                changes.push(("cr_mirror".to_owned(), SettingValue::Bool(mirror)));
            }
            if ui.checkbox(&mut rotate, if vi { "Xoay 180°" } else { "Rotate 180°" }).changed() {
                changes.push(("cr_rotate".to_owned(), SettingValue::Bool(rotate)));
            }
            if !advanced && ui.checkbox(&mut split, if vi { "Tách 2 nửa" } else { "Split Halves" }).changed() {
                changes.push(("cr_split_halves".to_owned(), SettingValue::Bool(split)));
            }
        });
    });
}

fn four_profile_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    state: &serde_json::Value,
    changes: &mut Vec<(String, SettingValue)>,
    available: impl Fn(&str) -> bool,
    vi: bool,
) -> Option<&'static str> {
    let mut action = None;
    let shape = match b.values.get("frp_shape") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "comfort",
    };
    let mut create_sweep = match b.values.get("frp_create_sweep") {
        Some(SettingValue::Bool(v)) => *v,
        _ => false,
    };
    let extra = match b.values.get("frp_extra_positions") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "",
    };
    let stations = state.get("frp_stations").and_then(|v| v.as_u64()).unwrap_or(0);
    ui.group(|ui| {
        ui.horizontal_wrapped(|ui| {
            if ui
                .checkbox(&mut create_sweep, if vi { "Tạo mặt Sweep 4" } else { "Create Sweep 4" })
                .changed()
            {
                changes.push(("frp_create_sweep".to_owned(), SettingValue::Bool(create_sweep)));
            }
            for (name, label) in [
                ("AddProfile", if vi { "+ Thêm mặt cắt (A)" } else { "+ Add Profile (A)" }),
                ("SetPlane", if vi { "Đặt mặt phẳng (L)" } else { "Set Plane (L)" }),
            ] {
                if ui.add_enabled(available(name), egui::Button::new(label)).clicked() {
                    action = Some(name);
                }
            }
            if !extra.trim().is_empty()
                && ui
                    .button(if vi { "Xoá điểm thêm" } else { "Clear Added" })
                    .clicked()
            {
                changes.push(("frp_extra_positions".to_owned(), SettingValue::Str(String::new())));
            }
            if stations > 0 {
                ui.label(
                    RichText::new(if vi {
                        format!("{stations} mặt cắt")
                    } else {
                        format!("{stations} profile(s)")
                    })
                    .small()
                    .color(super::theme::ACCENT),
                );
            }
        });
        ui.label(
            RichText::new(if vi {
                "Kéo tay nắm Move / Rotate Z / Rotate Y trên khung nhìn hoặc bấm 2 điểm xác định mặt cắt."
            } else {
                "Drag Move / Rotate Z / Rotate Y viewport handles, or click 2 points to set section plane."
            })
            .small()
            .color(super::theme::MUTED),
        );
    });
    profile_shape_grid_ui(ui, "frp_shape", shape, changes, vi);
    action
}

fn surface_pullback_panel_ui(
    ui: &mut egui::Ui,
    b: &AddonBuilder,
    changes: &mut Vec<(String, SettingValue)>,
    vi: bool,
) {
    let mode = match b.values.get("sp_mode") {
        Some(SettingValue::Str(s)) => s.as_str(),
        _ => "insert_only",
    };
    let mut bevel = match b.values.get("sp_bevel_edge") {
        Some(SettingValue::Bool(v)) => *v,
        _ => false,
    };
    ui.group(|ui| {
        ui.horizontal_wrapped(|ui| {
            let modes = if vi {
                [("insert_only", "Khoét hốc"), ("cap", "Khoét + Nắp Cap"), ("project", "Chiếu phẳng")]
            } else {
                [("insert_only", "Insert Only"), ("cap", "Insert + Cap"), ("project", "Project")]
            };
            for (val, lbl) in modes {
                if ui.selectable_label(mode == val, lbl).clicked() && mode != val {
                    changes.push(("sp_mode".to_owned(), SettingValue::Str(val.to_owned())));
                }
            }
        });
        if mode != "project" {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .checkbox(&mut bevel, if vi { "Vát cạnh (Bevel Edge)" } else { "Bevel Edge" })
                    .changed()
                {
                    changes.push(("sp_bevel_edge".to_owned(), SettingValue::Bool(bevel)));
                }
            });
            ui.label(
                RichText::new(if vi {
                    "Chọn đường cong kín trên/gần mặt + khối đích, kéo mũi tên Drop Depth hoặc bấm Tạo."
                } else {
                    "Select closed curve + target solid, drag Drop Depth arrow or click Apply."
                })
                .small()
                .color(super::theme::MUTED),
            );
        }
    });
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
        let pos = |q: lamynus_scene::camera::Projected| egui::pos2(q.screen[0] as f32, q.screen[1] as f32);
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
        // In a narrow tiled view even one value field plus its label can
        // cover the centre pick. Keep the same controls in the builder and
        // CMD while collecting the input, before allocating the overlay.
        if rect.width() < 360. && self.controller.addon_session().is_some() {
            return;
        }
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
        let dims: Vec<&SettingSpec> = b.specs.iter().filter(|s| !is_input(s) && b.active(s) && !b.hidden(s) && numeric_range(s).is_some()).take(12).collect();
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
                    ui.label(RichText::new(localize_command_title(self.controller.tr(), &b.code, &b.label)).small().strong());
                    egui::Grid::new(("builder-view-grid", &b.code)).num_columns(2).spacing([4., 2.]).show(ui, |ui| {
                        for spec in &dims {
                            let value = b.value(&spec.key).cloned().unwrap_or_else(|| spec.default.clone());
                            let enabled = spec.enabled(|k| b.value(k).cloned());
                            let lit = focus.as_deref() == Some(spec.key.as_str());
                            let text = RichText::new(localize_field_label(self.controller.tr(), spec)).small();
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
