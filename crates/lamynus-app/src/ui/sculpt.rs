// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::session::sculpt::{Active, DensityAction, Target};
use lamynus_core::gumball::Axis;
use lamynus_core::identity::SourceStamp;
use lamynus_scene::camera::{CPlanePreset, Projection};
use lamynus_scene::sculpt::{MaskShape, MaskRegion, FaceMode};
mod face_sets;
mod create_set;
pub(super) use create_set::{CREATE_COMMANDS, SetAction};
mod visibility;
use visibility::PickSet;
mod shelf;
pub(super) use shelf::BrushShelf;
use lamynus_scene::workspace::{DisplayMode, Workspace};
mod toolbar;
mod group;
mod mask;
mod grid;

fn compass_id(ui: &egui::Ui, axis: Axis) -> egui::Id {
    ui.id().with(("sculpt-compass", axis))
}

pub(super) fn compass_ui(
    ui: &egui::Ui,
    painter: &egui::Painter,
    camera: &Camera,
    placement: Option<lamynus_core::geometry::Transform>,
    mirror: [bool; 3],
    rect: Rect,
) -> Option<CPlanePreset> {
    let axes = lamynus_scene::sculpt::compass_axes(camera, placement.unwrap_or_default()).ok()?;
    let mut clicked = None;
    let origin = egui::pos2(rect.left() + 48., rect.bottom() - 53.);
    let labels = ["X", "Y", "Z"];
    let local_axes = [Axis::X, Axis::Y, Axis::Z];
    let colors = local_axes.map(axis_colour);
    let tips = axes.map(|v| origin + egui::vec2(v[0] as f32, v[1] as f32) * 30.);
    for (i, tip) in tips.iter().enumerate() {
        painter.line_segment(
            [origin, *tip],
            Stroke::new(if mirror[i] { 2.4 } else { 1.4 }, colors[i]),
        );
    }
    // Lettered tips stay visible when an axis is seen end-on. A dot points
    // toward the viewer and a cross points into the screen.
    let mut label_positions = [origin; 3];
    for (i, tip) in tips.into_iter().enumerate() {
        let end_on = tip.distance_sq(origin) < 36.;
        let label = if end_on {
            painter.circle_filled(tip, 5.5, theme::TOOL_FIELD);
            painter.circle_stroke(tip, 5.5, Stroke::new(1.5, colors[i]));
            if axes[i][2] < 0. {
                painter.circle_filled(tip, 2., colors[i]);
            } else {
                for dy in [-2.3, 2.3] {
                    let d = egui::vec2(2.3, dy);
                    painter.line_segment([tip - d, tip + d], Stroke::new(1.3, colors[i]));
                }
            }
            tip + egui::vec2(-11., 11.)
        } else {
            tip
        };
        let offset = (tip - origin).normalized().rot90() * 18.;
        let label = [label, label + offset, label - offset, label + 2. * offset]
            .into_iter()
            .find(|p| {
                label_positions[..i]
                    .iter()
                    .all(|q| p.distance_sq(*q) >= 17. * 17.)
            })
            .unwrap_or(label);
        label_positions[i] = label;
        let axis = local_axes[i];
        let response = ui
            .interact(
                Rect::from_center_size(label, Vec2::splat(17.)).intersect(rect),
                compass_id(ui, axis),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let (preset, name) = match axis {
            Axis::X => (CPlanePreset::Right, "Right view (world +X)"),
            Axis::Y => (CPlanePreset::Front, "Front view (world −Y)"),
            Axis::Z => (CPlanePreset::Top, "Top view (world +Z)"),
        };
        if response.clicked() {
            clicked = Some(preset);
        }
        let highlighted = response.hovered() || response.has_focus();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
        response.on_hover_text(name);
        if !end_on && label != tip {
            painter.line_segment([tip, label], Stroke::new(1., colors[i]));
        }
        let fill = if highlighted { theme::SELECTED } else { theme::TOOL_FIELD };
        painter.circle_filled(label, 8., fill);
        painter.circle_stroke(
            label,
            8.,
            Stroke::new(if mirror[i] { 2. } else { 1. }, colors[i]),
        );
        painter.text(
            label,
            egui::Align2::CENTER_CENTER,
            labels[i],
            egui::FontId::monospace(11.),
            theme::INK,
        );
    }
    painter.text(
        egui::pos2(origin.x, rect.bottom() - 3.),
        egui::Align2::CENTER_BOTTOM,
        if placement.is_some() {
            "Mesh axes"
        } else {
            "World axes"
        },
        egui::FontId::proportional(11.),
        theme::MUTED,
    );
    clicked
}

fn shelf_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let response = ui.add_sized([ui.available_width(), 26.], egui::Button::new(label));
    #[cfg(feature = "test-fixtures")]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::new(("sculpt-film", label)),
            response.rect.center(),
        )
    });
    response
}

fn shelf_value(ui: &mut egui::Ui, label: &str, value: egui::DragValue<'_>) -> egui::Response {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).color(theme::MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_sized([82., 24.], value)
        })
        .inner
    })
    .inner
}

pub(super) struct Studio {
    pub(super) previous: Workspace,
    pub(super) brush: &'static str,
    diameter: f32,
    intensity: f32,
    subtract: bool,
    set_pick: Option<PickSet>,
    face_mode: FaceMode,
    mask_cutoff: u8,
    auto_split: bool,
    edge_panel: create_set::EdgePanel,
    pub(super) split_angle: u16,
    last_shaping_brush: &'static str,
    mask_smooth: bool,
    mask_shape: MaskShape,
    mask_through: bool,
    before_mask: (&'static str, bool),
    pub(super) mirror_axes: [bool; 3],
    pub(super) active: Option<Active>,
    cad: Option<SourceStamp>,
    hint: String,
    rounded: bool,
    edge_mm: f64,
    coarse_target: usize,
    pick_target: bool,
    group: group::GroupControls,
    grid: grid::GridControls,
}

pub(super) fn brush_command(name: &str) -> Option<&'static str> {
    crate::sculpt_catalog::command(name).map(|(name, _)| name)
}

pub(super) fn is_command(name: &str) -> bool {
    let name = name.trim().trim_start_matches('_');
    ["Sculpt", "EmbossSculpt", "ClayooSculpt"]
        .iter()
        .any(|alias| name.eq_ignore_ascii_case(alias))
        || create_set::command(name).is_some()
        || brush_command(name).is_some()
}

impl Studio {
    pub(super) fn history_finished(&mut self, result: &Result<()>) {
        self.hint = match result {
            Ok(()) => "History updated.".into(),
            Err(error) => error.to_string(),
        };
    }
    pub(super) fn paint_cursor(&self, painter: &egui::Painter, response: &egui::Response) {
        if matches!(self.brush,"Sculpt Mask"|"Sculpt Face Set Paint") && self.mask_shape != MaskShape::Brush {
            if let Some(region) = self.active.as_ref().and_then(|a| a.region.as_ref()) {
                mask::outline(painter, region);
            }
            return;
        }
        if response.hovered()
            && let Some(pos) = response.hover_pos()
        {
            let color = if self.subtract {
                theme::SNAP_ON
            } else {
                theme::ACCENT
            };
            let radius = self.diameter / 2.;
            painter.circle_stroke(pos, radius, Stroke::new(1.5, color));
            painter.circle_stroke(
                pos,
                radius * self.intensity / 100.,
                Stroke::new(1., color.gamma_multiply(0.7)),
            );
        }
    }
}

impl MatrixApp {
    pub(super) fn can_open_sculpt(&self) -> bool {
        !self.controller.is_running()
            && self.controller.addon_session().is_none()
            && self.controller.file_operation().is_none()
            && self.controller.layer_dialog().is_none()
    }

    pub(super) fn open_sculpt(&mut self, command: &str) {
        let preset = brush_command(command);
        let create = create_set::command(command);
        if let Some(studio) = self.sculpt.as_mut() {
            if let Some(action) = create {
                studio.create_set(&mut self.controller, action);
                return;
            }
            if studio.active.is_none()
                && let Some(brush) = preset
            {
                studio.select_preset(brush);
            }
            return;
        }
        if !self.can_open_sculpt() {
            self.status
                .info("Finish the current operation to enter Sculpt");
            return;
        }
        let workspace = &mut self.controller.workspace;
        let previous = workspace.clone();
        let id = ViewId::Perspective;
        if workspace.maximized != Some(id)
            && let Err(err) = workspace.toggle_maximize(id)
        {
            self.feedback(Err(err));
            return;
        }
        workspace.active = id;
        let view = workspace
            .views
            .get_mut(&id)
            .expect("Perspective workspace view");
        if matches!(view.camera.projection, Projection::Orthographic { .. }) {
            view.camera.projection = Workspace::default_camera(id).projection;
            view.camera.revision = view.camera.revision.wrapping_add(1);
        }
        view.mode = DisplayMode::Shaded;
        self.sculpt_shelf.reset_search();
        self.controller.set_sculpt_view(true);
        self.sculpt = Some(Studio {
            set_pick: None,
            previous,
            brush: preset.unwrap_or("Sculpt Brush"),
            diameter: 64.,
            intensity: 50.,
            subtract: false,
            face_mode: FaceMode::New,
            mask_cutoff: 50,
            auto_split: false,
            edge_panel: Default::default(),
            split_angle: 30,
            last_shaping_brush: "Sculpt Brush",
            mask_smooth: false,
            mask_shape: MaskShape::Brush,
            mask_through: false,
            before_mask: ("Sculpt Brush", false),
            mirror_axes: [false; 3],
            active: None,
            cad: None,
            hint: "Drag on a mesh to sculpt.".into(),
            rounded: false,
            edge_mm: 0.35,
            coarse_target: 2000,
            pick_target: false,
            group: group::GroupControls::new(&self.controller),
            grid: grid::GridControls::default(),
        });
        if let Some(action) = create && let Some(studio) = self.sculpt.as_mut() {
            studio.select_preset("Sculpt Face Set Paint");
            studio.create_set(&mut self.controller, action);
        }
        self.reset_sculpt_navigation();
        if let Some(ctx) = self.current_ui_context.clone() {
            self.release_command_editor_focus(&ctx);
            ctx.request_repaint();
        }
    }

    fn reset_sculpt_navigation(&mut self) {
        self.navigation.cancel();
        self.nav_cameras.clear();
        self.nav_camera_sources.clear();
        self.primary_press_scene = None;
        self.view_menu_capture = None;
        self.viewport_menu_owns_frame = false;
        self.viewport_menu_pointer_guard = false;
    }

    pub(super) fn close_sculpt(&mut self) {
        if let Some(studio) = self.sculpt.take() {
            self.controller.set_sculpt_view(false);
            self.controller.end_sculpt_work();
            if studio.previous.layout_owner() == self.controller.workspace.layout_owner() {
                self.controller.workspace = studio.previous;
            }
            self.reset_sculpt_navigation();
            if let Some(ctx) = &self.current_ui_context {
                ctx.request_repaint();
            }
        }
    }

    pub(super) fn sculpt_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.enforce_min_window(&ctx);
        self.sidebar_rect = None;
        self.right_dock_rect = None;
        self.rail_icon_rects.clear();
        self.right_dock_icon_rects.clear();
        self.main_category_rects.clear();
        self.section_rects.clear();
        self.panel_bars.clear();
        self.view_rects.clear();
        self.viewport_title_arrows.clear();
        self.menu_rects.clear();
        let shelf = egui::Frame::new().fill(theme::BODY).inner_margin(7);
        let mut exit = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        let mut history = None;
        let history_busy = self.controller.history_worker_pending();
        if !history_busy
            && !self.controller.sculpt_finishing()
            && !ctx.egui_wants_keyboard_input()
            && self.sculpt.as_ref().is_some_and(|s| s.active.is_none())
        {
            history = ui.input_mut(|i| {
                if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
                    || i.consume_key(Modifiers::COMMAND, Key::Y)
                {
                    Some(true)
                } else if i.consume_key(Modifiers::COMMAND, Key::Z) {
                    Some(false)
                } else {
                    None
                }
            });
        }
        let studio = self.sculpt.as_mut().expect("active Sculpt workspace");
        if exit && studio.set_pick.take().is_some() {
            studio.hint="Visibility selection cancelled.".into();
            exit=false;
        }
        if exit && studio.pick_target {
            studio.pick_target = false;
            studio.hint = "Selection cancelled.".into();
            exit = false;
        }
        if exit && (studio.active.take().is_some() || self.controller.cancel_sculpt_finish()) {
            self.controller.clear_sculpt_preview();
            studio.hint = "Stroke cancelled.".into();
            exit = false;
        }
        if exit && self.sculpt_shelf.escape(&ctx) {
            exit = false;
        }
        if self.controller.sculpt_finishing() {
            match self.controller.poll_sculpt_finish() {
                Ok(Some(true)) => studio.hint = "Stroke applied.".into(),
                Ok(Some(false)) => studio.hint = "No vertices moved.".into(),
                Ok(None) => ctx.request_repaint_after(std::time::Duration::from_millis(8)),
                Err(e) => studio.hint = e.to_string(),
            }
        }
        let finishing = self.controller.sculpt_finishing();
        if studio.active.is_none() && !studio.pick_target && !finishing && !history_busy {
            if let Err(err) = self.controller.prepare_sculpt_candidate() {
                studio.hint = err.to_string();
            }
        }
        match self.controller.poll_sculpt_density() {
            Ok(true) => ctx.request_repaint(),
            Err(e) => studio.hint = e.to_string(),
            _ => {}
        }
        let mut copy = None;
        let (close, mut density) = studio.toolbar(ui, &self.controller, finishing);
        exit |= close;
        self.sculpt_shelf.show(
            ui,
            studio,
            &mut self.icons,
            shelf,
            finishing || history_busy,
        );
        egui::Panel::right("sculpt-tools")
            .exact_size(220.)
            .frame(egui::Frame::new().fill(theme::BODY).inner_margin(10))
            .show(ui, |ui| {
                theme::readable_tool_style(ui);
                // Keep history and feedback anchored when a mesh, mode or message changes.
                egui::Panel::bottom("sculpt-feedback")
                    .exact_size(86.)
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        ui.separator();
                        ui.columns(2, |cols| {
                            let idle = studio.active.is_none() && !finishing && !history_busy;
                            let counts = [self.controller.coordinator().undo_len(), self.controller.coordinator().redo_len()];
                            for ((col, count), (label, redo)) in cols.iter_mut().zip(counts).zip([("Undo", false), ("Redo", true)]) {
                                col.add_enabled_ui(idle && count > 0, |ui| {
                                    if shelf_button(ui, label).clicked() {
                                        history = Some(redo);
                                    }
                                });
                            }
                        });
                        egui::ScrollArea::vertical().id_salt("sculpt-status").show(ui, |ui| {
                            ui.label(egui::RichText::new(&studio.hint).small().color(theme::MUTED));
                        });
                    });

                egui::Frame::new().fill(theme::HEADER).corner_radius(4).inner_margin(6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Tool").strong().size(theme::TOOL_TITLE_SIZE).color(theme::TITLE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong(studio.brush);
                        });
                    });
                });
                ui.add_space(2.);
                egui::ScrollArea::vertical().id_salt("sculpt-settings")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                    let idle = studio.active.is_none() && !finishing && !history_busy
                        && !self.controller.sculpt_density_info().is_some_and(|s|s.6);
                    ui.add_enabled_ui(idle, |ui| {
                        if studio.group.show(ui) {
                            studio.set_pick=None;
                            studio.pick_target = false;
                            studio.cad = None;
                            studio.hint = if studio.group.enabled {
                                "Start on any mesh in the group. One Undo restores the group."
                            } else { "Drag on the active mesh." }.into();
                        }
                    });
                    ui.add_enabled_ui(idle && !studio.pick_target, |ui| {
                        if studio.brush=="Sculpt Mask" {
                            studio.mask_controls(ui,&mut self.controller);
                            if studio.brush=="Sculpt Mask" {
                                studio.face_controls(ui,&mut self.controller);
                            }
                        } else {
                            studio.face_controls(ui,&mut self.controller);
                            studio.mask_controls(ui,&mut self.controller);
                        }
                    });
                    if !studio.group.enabled {
                    if let Some((name, level, max, tris, dynamic, edge, busy, ready)) = self.controller.sculpt_density_info() {
                        ui.add(egui::Label::new(egui::RichText::new(name).strong()).truncate())
                            .on_hover_text("Locked mesh");
                        ui.add_enabled_ui(studio.active.is_none() && !finishing, |ui| {
                            if busy {
                                if ready {
                                    if shelf_button(ui, "Apply coarse level").clicked() {
                                        density = Some(DensityAction::Apply);
                                    }
                                } else {
                                    ui.label("Preparing mesh…");
                                }
                                if shelf_button(ui, "Cancel").clicked() { density = Some(DensityAction::Cancel); }
                            } else if self.controller.sculpt_has_edge_marks() {
                                ui.small("Clear marks in Auto split → Edges before changing density.");
                            } else if self.controller.sculpt_has_face_materials() {
                                ui.small("Auto split → Face slots → Use mesh on all before changing density.");
                            } else if self.controller.sculpt_has_sets() {
                                ui.small("Clear Face Sets to change mesh density.");
                            } else if self.controller.sculpt_has_mask() {
                                ui.small("Clear the mask to change mesh density.");
                            } else if dynamic {
                                let mut enabled = edge.is_some();
                                if let Some(size) = edge { studio.edge_mm = size; }
                                if ui.checkbox(&mut enabled, "Dyntopo").changed() {
                                    density = Some(if enabled { DensityAction::Dynamic(studio.edge_mm) } else { DensityAction::Pause });
                                }
                                if shelf_value(ui, "Edge length", egui::DragValue::new(&mut studio.edge_mm).range(0.001..=1000.).speed(0.01).suffix(" mm")).changed() && enabled {
                                    density = Some(DensityAction::Dynamic(studio.edge_mm));
                                }
                            } else {
                                if level == max {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Next level").color(theme::MUTED));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(format!("{} triangles", tris.saturating_mul(4)));
                                        });
                                    });
                                    ui.checkbox(&mut studio.rounded, "Round new level").on_hover_text("Off preserves the original shape");
                                }
                                if level == 0 {
                                    shelf_value(ui, "Target triangles", egui::DragValue::new(&mut studio.coarse_target).range(1..=tris.saturating_sub(1).max(1)).speed(20.));
                                    if shelf_button(ui, "Coarse base").clicked() {
                                        density = Some(DensityAction::Coarse(studio.coarse_target));
                                    }
                                }
                                if shelf_button(ui, "Create Dyntopo copy").clicked() { density = Some(DensityAction::Dynamic(studio.edge_mm)); }
                            }
                            if !busy && shelf_button(ui, if studio.pick_target { "Cancel pick" } else { "Pick another mesh" }).clicked() {
                                studio.set_pick=None;
                                studio.pick_target = !studio.pick_target;
                                studio.hint = if studio.pick_target {
                                    "Click a mesh to lock it. Esc keeps the previous mesh."
                                } else { "Selection cancelled." }.into();
                            }
                        });
                        if !dynamic && level == max && !busy {
                            ui.add_enabled_ui(idle && !studio.pick_target, |ui| {
                                match studio.grid.show(ui, &mut self.controller) {
                                    Ok(true) => {
                                        studio.hint = "NURBS copy created. Source mesh hidden. Undo restores it.".into();
                                        ctx.request_repaint();
                                    }
                                    Err(e) => studio.hint = e.to_string(),
                                    _ => {}
                                }
                            });
                        }
                    } else { ui.label("Pick a mesh in the viewport."); }
                    if let Some(source) = studio.cad && shelf_button(ui, "Create mesh copy")
                        .on_hover_text("Hide the CAD original and sculpt a polygon copy. Undo restores the original.").clicked() {
                        copy = Some(source);
                    }
                    }
                    ui.add_space(4.);
                    ui.separator();
                    ui.collapsing("Geometry", |ui| {
                        ui.label(format!("Objects: {}", self.controller.document().entities.len()));
                        ui.label(format!("Selected: {}", self.controller.selected().len()));
                        if ui.add_enabled(idle,egui::Button::new("Reveal all face sets"))
                            .on_hover_text("Show every group on all editable meshes, even if the entire mesh is hidden in Sculpt.")
                            .clicked() {
                            studio.set_pick=None;
                            studio.hint=match self.controller.reveal_sculpt_sets(){
                                Ok(true)=>"All editable meshes revealed.".into(),
                                Ok(false)=>"No hidden groups.".into(),
                                Err(e)=>e.to_string(),
                            };
                            ctx.request_repaint();
                        }
                        ui.small("To sculpt a group, select two or more meshes before entering Sculpt.");
                    });
                    ui.collapsing("Navigation", |ui| {
                        ui.label("Orbit · right drag");
                        ui.label("Pan · middle drag");
                        ui.label("Zoom · wheel");
                    });
                });
            });
        if let Some(action) = density {
            match self.controller.sculpt_density(action) {
                Ok(()) => ctx.request_repaint(),
                Err(e) => studio.hint = e.to_string(),
            }
        }
        if let Some(source) = copy {
            match self.controller.sculpt_mesh_copy(source) {
                Ok(()) => {
                    studio.cad = None;
                    studio.hint = "Mesh copy ready. Drag on the surface.".into();
                }
                Err(e) => {
                    studio.hint = e.to_string();
                }
            }
        }
        if let Some(redo) = history {
            if self.request_history_ui(&ctx, redo)
                && let Some(studio) = self.sculpt.as_mut()
            {
                studio.hint = if redo {
                    "Preparing Redo…"
                } else {
                    "Preparing Undo…"
                }
                .into();
            }
        }
        egui::Panel::bottom("sculpt-command")
            .exact_size(54.)
            .frame(egui::Frame::new().fill(command::COMMAND_BG).inner_margin(3))
            .show(ui, |ui| self.command_ui(ui));
        if exit || self.sculpt.is_none() {
            self.close_sculpt();
            return;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::BLACK))
            .show(ui, |ui| {
                let rect = ui.available_rect_before_wrap();
                let id = ViewId::Perspective;
                self.view_rects.insert(id, rect);
                let response = ui.allocate_rect(rect, Sense::click_and_drag());
                self.navigation_frame(ui, &[(id, rect, response.clone())]);
                let started = std::time::Instant::now();
                self.viewport_ui(ui, id, rect, response);
                self.navigation_frame_finished(ui, started);
            });
        self.update_file_title(&ctx);
    }

    pub(super) fn sculpt_pointer(
        &mut self,
        ui: &egui::Ui,
        camera: &lamynus_scene::camera::Camera,
        viewport: lamynus_scene::camera::Viewport,
        rect: Rect,
        current: bool,
    ) {
        let studio = self.sculpt.as_mut().expect("sculpt canvas");
        let (focused, events) = ui.input(|i| (i.focused, i.events.clone()));
        if !focused
            || studio
                .active
                .as_ref()
                .is_some_and(|a| a.stroke.camera != *camera || a.stroke.viewport != viewport)
        {
            if studio.active.take().is_some() {
                studio.hint = "Stroke cancelled.".into();
            }
            self.controller.clear_sculpt_preview();
            return;
        }
        use crate::session::sculpt::Sample;
        let controller = &mut self.controller;
        if controller.sculpt_finishing() || controller.history_worker_pending() {
            return;
        }
        let result = (|| -> Result<()> {
            let mut refresh = false;
            if let Some(active) = studio.active.as_mut() {
                let (changed, waiting) = active.sync_dynamic()?;
                refresh = changed;
                if waiting {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(8));
                }
            }
            for event in events {
                match event {
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    } if rect.contains(pos) && ui.ctx().layer_id_at(pos) == Some(ui.layer_id()) => {
                        // Brush input reads raw events. Give the visible compass buttons their
                        // original press, even when a move arrives in the same frame.
                        if [Axis::X, Axis::Y, Axis::Z].iter().any(|&axis| {
                            ui.ctx()
                                .read_response(compass_id(ui, axis))
                                .is_some_and(|r| r.interact_rect.contains(pos))
                        }) {
                            continue;
                        }
                        studio.cad = None;
                        if controller.sculpt_density_info().is_some_and(|s| s.6) {
                            continue;
                        }
                        if !current {
                            studio.hint = "Viewport updating. Try the stroke again.".into();
                            continue;
                        }
                        let pos = [pos.x as f64, pos.y as f64];
                        if studio.polyline().is_some() {
                            studio.polyline_click(controller, Some(pos))?;
                            ui.ctx().request_repaint();
                            continue;
                        }
                        if let Some(pick)=studio.set_pick.take() {
                            studio.hint=match controller.pick_face_visibility(camera,viewport,pos,pick==PickSet::Isolate,studio.group.settings().map(|(_,ids)|ids))?{
                                true=>"Visibility updated. Show all restores every group.".into(),
                                false=>"Visibility unchanged.".into(),
                            };
                            ui.ctx().request_repaint();
                            continue;
                        }
                        if studio.pick_target {
                            controller.pick_sculpt_mesh(camera, viewport, pos)?;
                            studio.pick_target = false;
                            studio.hint = "Mesh locked. Drag to sculpt.".into();
                            ui.ctx().request_repaint();
                            continue;
                        }
                        let (_, brush) = crate::sculpt_catalog::enabled()
                            .find(|(name, _)| *name == studio.brush)
                            .ok_or(Error::Invalid("sculpt brush"))?;
                        let brush = if brush.paints_mask()
                            && studio.mask_smooth
                            && studio.mask_shape == MaskShape::Brush
                        {
                            lamynus_scene::sculpt::Brush::MaskSmooth
                        } else {
                            brush
                        };
                        let strength =
                            studio.intensity as f64 / 100. * if studio.subtract { -1. } else { 1. };
                        match controller.sculpt_start(
                            camera,
                            viewport,
                            pos,
                            studio.brush,
                            brush,
                            studio.diameter as f64 / 2.,
                            strength,
                            studio.mirror_axes,
                            studio.group.settings(),
                        )? {
                            Target::Mesh(mut a) => {
                                studio.pick_target = false;
                                if a.stroke.paints_sets() {controller.show_face_sets(true);}
                                controller.prepare_face_stroke(&mut a, studio.face_mode)?;
                                if (brush.paints_mask() || a.stroke.paints_sets()) && studio.mask_shape != MaskShape::Brush {
                                    a.region = Some(MaskRegion::new(
                                        studio.mask_shape,
                                        studio.mask_through,
                                        pos,
                                    ));
                                }
                                refresh = a.sample(Sample::Press(pos))?;
                                studio.active = Some(a);
                                studio.hint = if studio.polyline().is_some() {
                                    "Click corners. Enter closes. Esc cancels.".into()
                                } else {
                                    "Sculpting… Esc cancels.".into()
                                };
                            }
                            Target::Cad(source) => {
                                studio.cad = Some(source);
                                studio.hint="CAD surface. Create a mesh copy to sculpt it. The original will be hidden.".into();
                            }
                        }
                    }
                    egui::Event::Key { key, pressed: true, .. }
                        if studio.polyline().is_some() && !ui.ctx().egui_wants_keyboard_input() => {
                        match key {
                            Key::Enter => studio.polyline_click(controller, None)?,
                            Key::Backspace => {
                                if let Some(region) = studio.polyline() && region.path.len() > 1 {
                                    region.path.pop();
                                    studio.hint = format!("{} points · Enter closes · Esc cancels", region.path.len());
                                }
                            }
                            _ => {}
                        }
                        ui.ctx().request_repaint();
                    }
                    egui::Event::PointerMoved(pos) if rect.contains(pos) => {
                        if studio.polyline().is_some() {
                            ui.ctx().request_repaint();
                            continue;
                        }
                        if let Some(a) = studio.active.as_mut() {
                            refresh |=
                                a.sample(Sample::Move([pos.x as f64, pos.y as f64], false))?;
                            if a.region.is_some() {
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    } => {
                        if studio.polyline().is_some() {
                            continue;
                        }
                        if let Some(mut a) = studio.active.take() {
                            if a.region.is_some() && !rect.contains(pos) {
                                studio.hint =
                                    "Mask selection cancelled outside the viewport.".into();
                                controller.clear_sculpt_preview();
                                continue;
                            }
                            if rect.contains(pos) {
                                a.sample(Sample::Move([pos.x as f64, pos.y as f64], true))?;
                            }
                            let mask = a.stroke.paints_mask();
                            let sets = a.stroke.paints_sets();
                            studio.hint = match controller.release_sculpt(a)? {
                                None => "Finishing Dyntopo stroke… Esc cancels.".into(),
                                Some(true) if sets => "Face Sets updated.".into(),
                                Some(false) if sets => "No faces changed. Check mode, selection and mask.".into(),
                                Some(true) if mask => {
                                    "Mask updated. Switch to a shaping brush to sculpt.".into()
                                }
                                Some(false) if mask => "Mask unchanged.".into(),
                                Some(true) => "Stroke applied.".into(),
                                Some(false) => {
                                    "No vertices moved. Try a larger brush or a denser mesh.".into()
                                }
                            };
                            ui.ctx().request_repaint();
                        }
                    }
                    egui::Event::PointerGone => {
                        if studio.active.take().is_some() {
                            studio.hint = "Stroke cancelled.".into();
                        }
                        controller.clear_sculpt_preview();
                    }
                    _ => {}
                }
            }
            if refresh && let Some(a) = &studio.active {
                controller.sculpt_publish(a)?;
                ui.ctx().request_repaint();
            }
            Ok(())
        })();
        if let Err(e) = result {
            studio.active = None;
            controller.clear_sculpt_preview();
            studio.hint = e.to_string();
            ui.ctx().request_repaint();
        }
    }
}
