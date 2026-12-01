// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gem Map overlay and Gem Reporter key window (`OM9-L2-04-13`, L3-007/L3-008).
//!
//! The map rows are typed data in the open session (`om9_core::gem_edits::GemMapEntry`); this
//! module only projects them. The viewport paints one numbered marker per stone with its girdle
//! size, and the key window lists the same numbers so the drawing can be read off the screen.
//! The reporter key window prints the count/weight rows with the material density and the
//! trade-formula cross-check, and never presents the computed mass as a certificate.

use eframe::egui;

use super::MatrixApp;
use crate::session::gem_edits::GemEditsTool;
use om9_core::gem_edits::GemMapEntry;
use om9_scene::camera::{Camera, Viewport};

/// Small snapshot for a style-panel frame. Preview meshes stay in the session.
struct GemStylePanelState {
    id: uuid::Uuid,
    tool: GemEditsTool,
    targets: Vec<om9_core::identity::ObjectId>,
    style_pick_more: bool,
    style_path: std::path::PathBuf,
    style_name: Option<String>,
    style_choices: Vec<om9_core::gem_edits::GemStyle>,
    builtin_setting_style: Option<om9_core::gem_edits::GemStyle>,
    matrix_bezel_preview: Option<std::sync::Arc<om9_exchange::matrix_style::MatrixBezelParameters>>,
    matrix_style_inspection: Option<std::sync::Arc<crate::session::gem_edits::MatrixStyleInspection>>,
    setting_choices: Vec<crate::session::gem_edits::GemSettingReference>,
    selected_settings: std::collections::BTreeSet<String>,
    status: Option<String>,
    preview_count: usize,
    setting_plan_count: usize,
    preview_current: bool,
}

/// One projected map label: the stone anchor and the screen position of its caption.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GemMapLabel {
    /// The projected stone centre.
    pub anchor: egui::Pos2,
    /// The top-left of the caption.
    pub label: egui::Pos2,
    /// `#n  L × W`.
    pub text: String,
    /// The key line shown in the window: `#n Shape Cut · L × W mm @ (x, y, z)`.
    pub key: String,
}

/// Project the map rows into numbered labels inside the viewport rectangle.
///
/// A stone behind the camera or outside the rectangle is skipped instead of being pinned to the
/// edge, so a caption never points at an empty part of the screen. Captions try nearby rows to
/// avoid obscuring one another; very crowded views may still need a closer zoom.
pub(crate) fn gem_map_labels(
    rows: &[GemMapEntry],
    camera: &Camera,
    viewport: Viewport,
    rect: egui::Rect,
) -> Vec<GemMapLabel> {
    let mut labels = Vec::new();
    let mut occupied = std::collections::HashSet::<(i32, i32)>::new();
    for row in rows {
        let Ok(Some(projected)) = camera.project(row.point, viewport) else {
            continue;
        };
        let anchor = egui::pos2(projected.screen[0] as f32, projected.screen[1] as f32);
        if !rect.contains(anchor) {
            continue;
        }
        let text = format!(
            "#{}  {:.2} × {:.2}",
            row.number, row.length_mm, row.width_mm
        );
        // A small occupancy grid keeps the work bounded per stone even for dense pavé.
        let width = (text.chars().count() as f32 * 6.7 + 4.0).min(rect.width().max(1.0));
        let height = 15.0_f32.min(rect.height().max(1.0));
        let clamp_x = |x: f32| x.clamp(rect.left(), (rect.right() - width).max(rect.left()));
        let clamp_y = |y: f32| y.clamp(rect.top(), (rect.bottom() - height).max(rect.top()));
        let cells = |pos: egui::Pos2| {
            let lo = ((pos.x - rect.left()) / 16.0).floor() as i32;
            let hi = ((pos.x + width - rect.left()) / 16.0).floor() as i32;
            let top = ((pos.y - rect.top()) / 16.0).floor() as i32;
            let bottom = ((pos.y + height - rect.top()) / 16.0).floor() as i32;
            (lo, hi, top, bottom)
        };
        let fallback = egui::pos2(clamp_x(anchor.x + 18.0), clamp_y(anchor.y - 22.0));
        let mut label = fallback;
        for step in 0..17 {
            let dy = if step == 0 { 0.0 } else if step % 2 == 1 {
                -((step + 1) / 2) as f32 * 16.0
            } else { (step / 2) as f32 * 16.0 };
            let candidate = egui::pos2(fallback.x, clamp_y(fallback.y + dy));
            let (left, right, top, bottom) = cells(candidate);
            if (left..=right).all(|x| (top..=bottom).all(|y| !occupied.contains(&(x, y)))) {
                label = candidate;
                break;
            }
        }
        let (left, right, top, bottom) = cells(label);
        for x in left..=right { for y in top..=bottom { occupied.insert((x, y)); } }
        let key = format!(
            "#{} {} {} · {:.2} × {:.2} mm @ ({:.2}, {:.2}, {:.2})",
            row.number,
            row.shape.label(),
            row.cut.label(),
            row.length_mm,
            row.width_mm,
            row.point[0],
            row.point[1],
            row.point[2]
        );
        labels.push(GemMapLabel {
            anchor,
            label,
            text,
            key,
        });
    }
    labels
}

/// Top-view thumbnail derived from the actual linked setting meshes.
fn setting_thumbnail(ui: &mut egui::Ui, controller: &crate::session::Controller,
    style: &crate::session::gem_edits::GemSettingReference) {
    let document = controller.document();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3., egui::Color32::from_rgb(25, 35, 31));
    let mut edges = Vec::new();
    // Bound the work per object so a large bezel does not hide the other parts.
    for entity in style.objects.iter().filter_map(|id| document.entities.get(id)) {
        let mut push = |a, b| {
            if let (Ok(a), Ok(b)) = (entity.placement.point(a), entity.placement.point(b)) {
                edges.push([a, b]);
            }
        };
        match &entity.geometry {
            om9_core::geometry::Geometry::Brep(source) => {
                if let Ok(representation) = controller.coordinator().brep_representation(source) {
                    let display = representation.display();
                    let stride = display.segments.len().div_ceil(1024).max(1);
                    for &[a, b, _] in display.segments.iter().step_by(stride) {
                        if let (Some(a), Some(b)) = (display.points.get(a as usize), display.points.get(b as usize)) {
                            push(*a, *b);
                        }
                    }
                }
            }
            om9_core::geometry::Geometry::Mesh(mesh) => {
                let stride = mesh.faces.len().div_ceil(256).max(1);
                for face in mesh.faces.iter().step_by(stride) {
                    for index in 0..face.len() {
                        if let (Some(a), Some(b)) = (mesh.vertices.get(face[index] as usize), mesh.vertices.get(face[(index + 1) % face.len()] as usize)) {
                            push(*a, *b);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for point in edges.iter().flatten() {
        for axis in 0..2 { lo[axis] = lo[axis].min(point[axis]); hi[axis] = hi[axis].max(point[axis]); }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if !span.is_finite() || span <= 1e-12 {
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, "—", egui::FontId::proportional(14.), egui::Color32::LIGHT_GRAY);
        return;
    }
    let project = |point: [f64; 3]| egui::pos2(
        rect.center().x + ((point[0] - (lo[0] + hi[0]) * 0.5) / span * 40.) as f32,
        rect.center().y - ((point[1] - (lo[1] + hi[1]) * 0.5) / span * 40.) as f32);
    for [a, b] in edges {
        painter.line_segment([project(a), project(b)], egui::Stroke::new(0.7, egui::Color32::from_rgb(155, 218, 187)));
    }
}

/// Use the already-retained B-rep display rather than rebuilding its geometry.
fn setting_brep_thumbnail(ui: &mut egui::Ui, display: &om9_core::brep::BrepDisplay,
    placement: om9_core::geometry::Transform) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3., egui::Color32::from_rgb(25, 35, 31));
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for vertex in &display.points {
        if let Ok(point) = placement.point(*vertex) {
            for axis in 0..2 { lo[axis] = lo[axis].min(point[axis]); hi[axis] = hi[axis].max(point[axis]); }
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if span.is_finite() && span > 1e-12 {
        let project = |point: [f64; 3]| egui::pos2(
            rect.center().x + ((point[0] - (lo[0] + hi[0]) * 0.5) / span * 40.) as f32,
            rect.center().y - ((point[1] - (lo[1] + hi[1]) * 0.5) / span * 40.) as f32);
        for &[a, b, _] in display.segments.iter().take(4096) {
            let (Some(a), Some(b)) = (display.points.get(a as usize), display.points.get(b as usize)) else { continue };
            if let (Ok(a), Ok(b)) = (placement.point(*a), placement.point(*b)) {
                painter.line_segment([project(a), project(b)], egui::Stroke::new(0.7, egui::Color32::from_rgb(155, 218, 187)));
            }
        }
    }
}

/// Draw the selected setting's staged or committed meshes without rebuilding them.
fn setting_mesh_thumbnail<'a>(ui: &mut egui::Ui, entities: impl Iterator<Item = &'a om9_core::model::Entity>) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(48., 48.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3., egui::Color32::from_rgb(25, 35, 31));
    let meshes: Vec<_> = entities.filter_map(|entity| {
        let om9_core::geometry::Geometry::Mesh(mesh) = &entity.geometry else { return None };
        Some((entity, mesh))
    }).collect();
    let mut lo = [f64::INFINITY; 2]; let mut hi = [f64::NEG_INFINITY; 2];
    for (entity, mesh) in &meshes {
        for vertex in &mesh.vertices {
            if let Ok(point) = entity.placement.point(*vertex) {
                for axis in 0..2 { lo[axis] = lo[axis].min(point[axis]); hi[axis] = hi[axis].max(point[axis]); }
            }
        }
    }
    let span = (hi[0]-lo[0]).max(hi[1]-lo[1]);
    if !span.is_finite() || span <= 1e-12 {
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, "—", egui::FontId::proportional(14.), egui::Color32::LIGHT_GRAY);
        return;
    }
    let project = |p: [f64; 3]| egui::pos2(
        rect.center().x + ((p[0] - (lo[0]+hi[0])*0.5) / span * 40.) as f32,
        rect.center().y - ((p[1] - (lo[1]+hi[1])*0.5) / span * 40.) as f32,
    );
    for (entity, mesh) in meshes {
        for face in &mesh.faces {
            for index in 0..face.len() {
                let (Some(a), Some(b)) = (mesh.vertices.get(face[index] as usize), mesh.vertices.get(face[(index+1)%face.len()] as usize)) else { continue };
                if let (Ok(a), Ok(b)) = (entity.placement.point(*a), entity.placement.point(*b)) {
                    painter.line_segment([project(a), project(b)], egui::Stroke::new(0.7, egui::Color32::from_rgb(155, 218, 187)));
                }
            }
        }
    }
}

/// Draw an actual stored NURBS profile; it is an inspection view, not a rebuilt setting.
fn style_curve_thumbnail(ui: &mut egui::Ui, curve: &om9_core::geometry::NurbsCurve, limits: &om9_core::budget::Limits) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(120., 96.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4., egui::Color32::from_rgb(25, 35, 31));
    let geometry = om9_core::geometry::Curve::Nurbs(curve.clone());
    let points: Vec<_> = (0..=64).filter_map(|i| {
        om9_core::curve_ops::point_at(&geometry, i as f64 / 64., limits).ok()
    }).collect();
    if points.len() < 2 { return; }
    let mut lo = [f64::INFINITY; 3]; let mut hi = [f64::NEG_INFINITY; 3];
    for p in &points { for axis in 0..3 { lo[axis] = lo[axis].min(p[axis]); hi[axis] = hi[axis].max(p[axis]); } }
    let mut axes = [0, 1, 2];
    axes.sort_by(|a, b| (hi[*b] - lo[*b]).total_cmp(&(hi[*a] - lo[*a])));
    let mut visible = [axes[0], axes[1]];
    visible.sort_unstable();
    let [x, y] = visible;
    let span = (hi[x]-lo[x]).max(hi[y]-lo[y]);
    if !span.is_finite() || span <= 1e-12 { return; }
    let path: Vec<_> = points.iter().map(|p| egui::pos2(rect.center().x + ((p[x]-(lo[x]+hi[x])*0.5)/span*80.) as f32,
        rect.center().y - ((p[y]-(lo[y]+hi[y])*0.5)/span*80.) as f32)).collect();
    painter.add(egui::Shape::line(path, egui::Stroke::new(1.5, egui::Color32::from_rgb(155, 218, 187))));
}

/// Cached surface samples from the selected archive, drawn in an isometric view.
fn archived_bezel_face_thumbnail(ui: &mut egui::Ui, points: &[[f64; 3]]) {
    const U: usize = 9;
    const V: usize = 33;
    if points.len() != U * V { return; }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(160., 112.), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4., egui::Color32::from_rgb(25, 35, 31));
    let projected: Vec<[f64; 2]> = points.iter().map(|p| [p[0] - p[1], p[2] + 0.35 * (p[0] + p[1])]).collect();
    let lo = std::array::from_fn::<_, 2, _>(|axis| projected.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min));
    let hi = std::array::from_fn::<_, 2, _>(|axis| projected.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max));
    let span = (hi[0]-lo[0]).max(hi[1]-lo[1]);
    if !span.is_finite() || span <= 1e-12 { return; }
    let screen = |index: usize| egui::pos2(rect.center().x + ((projected[index][0]-(lo[0]+hi[0])*0.5)/span*96.) as f32,
        rect.center().y - ((projected[index][1]-(lo[1]+hi[1])*0.5)/span*96.) as f32);
    let stroke = egui::Stroke::new(1., egui::Color32::from_rgb(155, 218, 187));
    for i in 0..U {
        painter.add(egui::Shape::line((0..V).map(|j| screen(i*V+j)).collect(), stroke));
    }
    for j in (0..V).step_by(4) {
        painter.add(egui::Shape::line((0..U).map(|i| screen(i*V+j)).collect(), stroke));
    }
}

impl MatrixApp {
    /// Paint the open Gem Map: one numbered marker and girdle size per stone.
    pub(super) fn gem_map_overlay_ui(
        &self,
        ui: &mut egui::Ui,
        view: &om9_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
        printing: bool,
    ) {
        if !self.controller.gem_edits_session().is_some_and(|session|
            session.tool == GemEditsTool::Map && session.report_is_current(self.controller.document())) {
            return;
        }
        let rows = self.controller.gem_map_rows();
        let painter = ui.painter().with_clip_rect(rect);
        let accent = if printing { egui::Color32::from_rgb(105, 65, 0) } else { egui::Color32::from_rgb(255, 196, 92) };
        for label in gem_map_labels(&rows, &view.camera, viewport, rect) {
            painter.line_segment(
                [label.anchor, label.label],
                egui::Stroke::new(1.0, accent.gamma_multiply(0.85)),
            );
            painter.circle_filled(label.anchor, 3.4, accent);
            painter.circle_stroke(
                label.anchor,
                6.2,
                egui::Stroke::new(1.0, accent.gamma_multiply(0.7)),
            );
            painter.text(
                label.label,
                egui::Align2::LEFT_TOP,
                label.text,
                egui::FontId::monospace(11.0),
                if printing { egui::Color32::from_rgb(55, 35, 0) } else { egui::Color32::from_rgb(255, 226, 170) },
            );
        }
    }

    /// Draw the same staged setting meshes that Apply will insert.
    pub(super) fn gem_edits_preview_ui(&self, ui: &mut egui::Ui,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        let Some(session) = self.controller.gem_edits_session() else { return };
        if !session.preview_sources_current(self.controller.document()) { return; }
        if session.tool == GemEditsTool::Update {
            let painter = ui.painter().with_clip_rect(rect);
            for preview in &session.attribute_previews {
                for [a, b] in super::gem::gem_preview_segments(&preview.mesh, &preview.placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
                }
            }
            for plan in &session.update_morphs {
                for [a, b] in super::gem::gem_preview_segments(&plan.mesh, &plan.placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
                }
            }
            return;
        }
        if !matches!(session.tool, GemEditsTool::Match | GemEditsTool::LoadStyle | GemEditsTool::Control) { return; }
        let painter = ui.painter().with_clip_rect(rect);
        if session.tool == GemEditsTool::Control {
            use om9_core::gem_placement::GemNorthAxis;
            if let Some(entity) = session.targets.first().and_then(|id| self.controller.document().entities.get(id))
                && let Some(record) = om9_core::gem::gem_record(entity) {
                let frame = session.control_frames.iter().find(|(stamp, _)| stamp.object == entity.id)
                    .map_or(entity.placement, |(_, frame)| *frame);
                let length = record.spec.length_mm.max(record.spec.width_mm) * 0.9;
                let north = match session.control_axis {
                    GemNorthAxis::XPositive => [length, 0., 0.], GemNorthAxis::XNegative => [-length, 0., 0.],
                    GemNorthAxis::YPositive => [0., length, 0.], GemNorthAxis::YNegative => [0., -length, 0.],
                };
                let project = |point| frame.point(point).ok()
                    .and_then(|point| view.camera.project(point, viewport).ok().flatten())
                    .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32));
                if let Some(center) = project([0., 0., 0.]) {
                    for (end, color) in [([0., 0., -length], egui::Color32::YELLOW), (north, egui::Color32::LIGHT_RED)] {
                        if let Some(end) = project(end) && (end - center).length_sq() >= 4. {
                            painter.arrow(center, end - center, egui::Stroke::new(2., color));
                        }
                    }
                }
            }
        }
        for preview in &session.attribute_previews {
            if self.controller.document().resolve(&preview.source).is_err() { continue; }
            for [a, b] in super::gem::gem_preview_segments(&preview.mesh, &preview.placement, &view.camera, viewport) {
                painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
            }
        }
        if session.tool == GemEditsTool::Match && session.match_stage != crate::session::gem_edits::GemMatchStage::Styles {
            for (index, id) in session.targets.iter().enumerate() {
                let Some(entity) = self.controller.document().entities.get(id) else { continue };
                let Ok(point) = entity.placement.point([0., 0., 0.]) else { continue };
                if let Ok(Some(projected)) = view.camera.project(point, viewport) {
                    let position = egui::pos2(projected.screen[0] as f32, projected.screen[1] as f32);
                    let colour = egui::Color32::from_rgb(110, 235, 170);
                    painter.circle_stroke(position, 9., egui::Stroke::new(1.5, colour));
                    painter.text(position + egui::vec2(10., -8.), egui::Align2::LEFT_BOTTOM,
                        format!("{}", index + 1), egui::FontId::proportional(13.), colour);
                }
            }
        }
        #[cfg(feature = "occt-brep")]
        let finger_ready = self.controller.finger_cut_display().is_some();
        #[cfg(not(feature = "occt-brep"))]
        let finger_ready = false;
        let requires_finger = session.matrix_bezel_preview.as_ref().is_some_and(|params| params.boolean);
        for seat in session.setting_seat_edits.iter().filter(|_| !requires_finger || finger_ready) {
            if let Some(entity) = self.controller.document().entities.get(&seat.target) {
                for [a, b] in super::gem::gem_preview_segments(&seat.mesh, &entity.placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
                }
            }
        }
        for entity in session.setting_plans.iter().filter(|_| !requires_finger) {
            let om9_core::geometry::Geometry::Mesh(mesh) = &entity.geometry else { continue };
            for [a, b] in super::gem::gem_preview_segments(mesh, &entity.placement, &view.camera, viewport) {
                painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
            }
        }
        #[cfg(feature = "occt-brep")]
        if let Some(displays) = self.controller.finger_cut_displays() {
          for display in displays {
            for &[a, b, _] in &display.segments {
                let (Some(a), Some(b)) = (display.points.get(a as usize), display.points.get(b as usize)) else { continue };
                if let (Ok(Some(a)), Ok(Some(b))) = (view.camera.project(*a, viewport), view.camera.project(*b, viewport)) {
                    painter.line_segment([egui::pos2(a.screen[0] as f32, a.screen[1] as f32),
                        egui::pos2(b.screen[0] as f32, b.screen[1] as f32)],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
                }
            }
          }
        }
        #[cfg(feature = "occt-brep")]
        if let Some(extras) = self.controller.finger_cut_extras() {
            for entity in extras {
                let om9_core::geometry::Geometry::Mesh(mesh) = &entity.geometry else { continue };
                for [a, b] in super::gem::gem_preview_segments(mesh, &entity.placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::from_rgb(110, 235, 170)));
                }
            }
        }
    }

    /// The key window of an open Gem Map or Gem Reporter.
    pub(super) fn gem_edits_panel_ui(&mut self, ui: &mut egui::Ui) {
        let tool = self
            .controller
            .gem_edits_session()
            .map(|session| session.tool);
        match tool {
            Some(GemEditsTool::Map) => self.gem_map_window(ui),
            Some(GemEditsTool::Reporter) => self.gem_report_window(ui),
            Some(GemEditsTool::History | GemEditsTool::Links) => self.gem_history_window(ui),
            Some(GemEditsTool::Match) => self.gem_match_window(ui),
            Some(GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) => self.gem_style_window(ui),
            Some(GemEditsTool::Update) => self.gem_update_window(ui),
            Some(GemEditsTool::Control) => self.gem_control_window(ui),
            _ => {}
        }
    }

    fn gem_control_window(&mut self, ui: &mut egui::Ui) {
        use crate::session::gem_edits::GemControlPick;
        use om9_core::gem_placement::{GemControlDirection, GemNorthAxis};
        let Some(session) = self.controller.gem_edits_session().cloned() else { return };
        if !session.plans.is_empty() {
            ui.label("Gem attribute preview");
            egui::ScrollArea::vertical().max_height(260.).show(ui, |ui| {
                for plan in &session.plans {
                    ui.horizontal(|ui| {
                        super::gem::paint_gem_thumbnail(ui, &plan.record.spec, 44.);
                        ui.vertical(|ui| {
                            ui.label(self.controller.document().entities.get(&plan.target)
                                .map(|entity| entity.label.as_str()).unwrap_or("Gem"));
                            ui.small(format!("{} · {:.2} × {:.2} mm", plan.record.spec.shape.label(),
                                plan.record.spec.length_mm, plan.record.spec.width_mm));
                        });
                    });
                }
            });
            let current = session.preview_sources_current(self.controller.document());
            if !current { ui.colored_label(super::theme::TITLE, "Source changed; reopen Gem Control."); }
            if ui.add_enabled(current, super::theme::primary_button("Apply")).clicked()
                && let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
            if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
            return;
        }
        let mut request = None;
        let mut culet = session.control_culet;
        let mut north = session.control_north;
        let mut axis = session.control_axis;
        let mut changed = false;
        let mut finish_gems = false;
        let mut pick_guide = None;
        let mut cancel_pick = false;
        if session.control_pick.is_none() && !ui.ctx().egui_wants_keyboard_input() {
            let (z, x) = ui.input(|input| {
                let plain = !input.modifiers.ctrl && !input.modifiers.alt && !input.modifiers.command;
                (plain && input.key_pressed(egui::Key::Z), plain && input.key_pressed(egui::Key::X))
            });
            if z && let Some(guide) = &mut culet { guide.away = !guide.away; changed = true; }
            if x && let Some(guide) = &mut north { guide.away = !guide.away; changed = true; }
        }
        egui::ScrollArea::vertical()
            .id_salt("gem-control-body")
            .max_height((ui.available_height() - 42.).max(140.))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(record) = session.targets.first().and_then(|id|
                        self.controller.document().entities.get(id)).and_then(|entity|
                        crate::session::gem::entity_record(self.controller.document(), entity)) {
                        super::gem::paint_gem_thumbnail(ui, &record.spec, 54.);
                    }
                    ui.vertical(|ui| {
                        ui.label(format!("{} gem(s)", session.targets.len()));
                        if ui.selectable_label(session.control_pick == Some(GemControlPick::Gems), "Select gems…").clicked() {
                            request = Some(GemControlPick::Gems);
                        }
                        if session.control_pick == Some(GemControlPick::Gems)
                            && ui.add_enabled(!session.targets.is_empty(), egui::Button::new("Done selecting")).clicked()
                        {
                            finish_gems = true;
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(egui::Color32::YELLOW, "Culet · Z");
                    ui.colored_label(egui::Color32::LIGHT_RED, "North · X");
                });
                for (label, pick, guide, color) in [
                    ("Culet", GemControlPick::Culet, &mut culet, egui::Color32::YELLOW),
                    ("North", GemControlPick::North, &mut north, egui::Color32::LIGHT_RED),
                ] {
                    ui.separator();
                    let mut clear = false;
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(38., 38.), egui::Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.circle_stroke(rect.center(), 13., egui::Stroke::new(1., super::theme::INK));
                        painter.arrow(rect.center(), egui::vec2(12., -12.), egui::Stroke::new(2., color));
                        ui.vertical(|ui| {
                            if ui.add_enabled(!session.targets.is_empty(), egui::Button::new(format!("{label} object…"))).clicked() {
                                pick_guide = Some(pick);
                            }
                            let text = guide.as_ref().and_then(|g| self.controller.document().entities.get(&g.object))
                                .map(|entity| entity.label.as_str()).unwrap_or("Not selected");
                            ui.small(text);
                            if guide.is_some() && ui.small_button("Clear").clicked() { clear = true; }
                        });
                    });
                    if clear { *guide = None; changed = true; }
                    if let Some(guide) = guide {
                        ui.horizontal_wrapped(|ui| {
                            if ui.selectable_label(!guide.away, "Toward").clicked() && guide.away { guide.away = false; changed = true; }
                            if ui.selectable_label(guide.away, "Away").clicked() && !guide.away { guide.away = true; changed = true; }
                            let curve = self.controller.document().entities.get(&guide.object)
                                .is_some_and(|entity| matches!(entity.geometry, om9_core::geometry::Geometry::Curve(_)));
                            if curve {
                                if ui.selectable_label(guide.mode == GemControlDirection::Toward, "Closest").clicked()
                                    && guide.mode != GemControlDirection::Toward { guide.mode = GemControlDirection::Toward; changed = true; }
                                if ui.selectable_label(guide.mode == GemControlDirection::Tangent, "Tangent").clicked()
                                    && guide.mode != GemControlDirection::Tangent { guide.mode = GemControlDirection::Tangent; changed = true; }
                            }
                        });
                    }
                }
                ui.add_enabled_ui(north.is_some(), |ui| { ui.horizontal_wrapped(|ui| {
                    ui.label("North axis");
                    for (value, label) in [(GemNorthAxis::XPositive, "X+"), (GemNorthAxis::XNegative, "X−"),
                        (GemNorthAxis::YPositive, "Y+"), (GemNorthAxis::YNegative, "Y−")] {
                        if ui.selectable_label(axis == value, label).clicked() && axis != value { axis = value; changed = true; }
                    }
                }); });
                if session.control_pick.is_some() {
                    ui.horizontal(|ui| {
                        ui.label("Pick an object in a viewport.");
                        if !session.targets.is_empty() && ui.button("Back").clicked() {
                            cancel_pick = true;
                        }
                    });
                }
                ui.small("Curve-linked gems and unsupported setting types cannot be controlled.");
            });
        if let Some(pick) = request.or(pick_guide)
            && let Err(error) = self.controller.gem_control_request_pick(pick) { self.feedback(Err(error)); }
        if finish_gems
            && let Err(error) = self.controller.gem_control_finish_gems() { self.feedback(Err(error)); }
        if cancel_pick
            && let Err(error) = self.controller.gem_control_cancel_pick() { self.feedback(Err(error)); }
        if changed && let Err(error) = self.controller.gem_control_set_guides(culet, north, axis) {
            self.feedback(Err(error));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.add_enabled(!session.control_frames.is_empty() && session.control_pick.is_none()
                && session.preview_sources_current(self.controller.document()), super::theme::primary_button("Apply")).clicked()
                && let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
            if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
        });
    }

    fn gem_update_window(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_edits_session().cloned() else { return };
        let current = session.preview_sources_current(self.controller.document());
        if !current { ui.colored_label(super::theme::TITLE, "Source changed; reopen Gem Update."); }
        ui.label(if session.update_scanned { "Entire document" } else { "Selected gems" });
        ui.label(format!("{} to rebuild · {} unchanged · {} skipped",
            session.preview_count(), session.targets.len().saturating_sub(session.preview_count()), session.update_skipped));
        egui::ScrollArea::vertical().max_height((ui.available_height() - 55.).max(56.)).show(ui, |ui| {
            for plan in &session.plans {
                ui.horizontal(|ui| {
                    let spec = &plan.record.spec;
                    super::gem::paint_gem_thumbnail(ui, spec, 44.);
                    ui.vertical(|ui| {
                        ui.label(self.controller.document().entities.get(&plan.target).map(|entity| entity.label.as_str()).unwrap_or("Gem"));
                        ui.small(format!("{:.2} × {:.2} × {:.2} mm", spec.length_mm, spec.width_mm, spec.depth_mm()));
                    });
                });
            }
            for plan in &session.update_morphs {
                if let Some(entity) = self.controller.document().entities.get(&plan.source.object)
                    && let Some(record) = om9_core::gem::gem_record(entity) {
                    ui.horizontal(|ui| {
                        super::gem::paint_gem_thumbnail(ui, &record.spec, 44.);
                        ui.vertical(|ui| { ui.label(&entity.label); ui.small("Rebuild surface deformation"); });
                    });
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(current, super::theme::primary_button("Apply")).clicked()
                && let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
            if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
        });
    }

    /// Execute an OS file dialog only after the current egui frame is complete.
    pub(crate) fn service_matrix_style_picker(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if std::mem::take(&mut self.save_style_picker_requested) {
            if let Some(session) = self.controller.gem_edits_session()
                && session.tool == GemEditsTool::SaveStyle {
                let current = session.style_path.with_extension("om9s");
                let session_id = session.id;
                match crate::native_picker::pick_converted_style(frame, Some(&current)) {
                    Ok(Some(path)) => match self.controller.gem_save_choose_path(path) {
                        Ok(()) => ctx.data_mut(|data| { data.remove::<String>(egui::Id::new(("om9-gem-style-path", session_id))); }),
                        Err(error) => self.feedback(Err(error)),
                    },
                    Ok(None) => {},
                    Err(error) => self.feedback(Err(error)),
                }
                ctx.request_repaint();
            }
        }
        if !std::mem::take(&mut self.matrix_style_picker_requested) { return; }
        let Some(session) = self.controller.gem_edits_session() else { return };
        if session.tool != GemEditsTool::LoadStyle { return; }
        let current = if session.style_path.exists() {
            session.style_path.clone()
        } else {
            std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir|
                dir.join("Resources").join("user-converted-styles")))
                .filter(|dir| dir.is_dir())
                // The platform picker uses the parent of the suggested path.
                .map(|dir| dir.join("style.om9s"))
                .unwrap_or_else(|| session.style_path.clone())
        };
        let session_id = session.id;
        match crate::native_picker::pick_matrix_style(frame, Some(&current)) {
            Ok(Some(path)) => match self.controller.gem_inspect_matrix_style(path) {
                Ok(()) => ctx.data_mut(|data| {
                    data.remove::<String>(egui::Id::new(("om9-gem-style-path", session_id)));
                    data.remove::<String>(egui::Id::new(("om9-gem-style-name", session_id)));
                }),
                Err(error) => self.feedback(Err(error)),
            },
            Ok(None) => {},
            Err(error) => self.feedback(Err(error)),
        }
        ctx.request_repaint();
    }

    fn gem_style_window(&mut self, ui: &mut egui::Ui) {
        let Some(source) = self.controller.gem_edits_session() else { return };
        let session = GemStylePanelState {
            id: source.id, tool: source.tool, targets: source.targets.clone(), style_pick_more: source.style_pick_more,
            style_path: source.style_path.clone(), style_name: source.style_name.clone(), style_choices: source.style_choices.clone(),
            builtin_setting_style: source.builtin_setting_style.clone(), matrix_bezel_preview: source.matrix_bezel_preview.clone(),
            matrix_style_inspection: source.matrix_style_inspection.clone(), setting_choices: source.setting_choices.clone(),
            selected_settings: source.selected_settings.clone(), status: source.status.clone(), preview_count: source.preview_count(),
            setting_plan_count: source.setting_plans.len(), preview_current: source.preview_sources_current(self.controller.document()),
        };
        if session.targets.is_empty() {
            if session.tool == GemEditsTool::SaveStyle {
                ui.label("Select a gem in the viewport.");
                if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
                return;
            }
            ui.label("Choose a style or select a gem in the viewport.");
        }
        if session.tool == GemEditsTool::LoadStyle {
            ui.horizontal(|ui| {
                ui.label(format!("{} gems", session.targets.len()));
                if session.style_pick_more {
                    if ui.button("Done selecting").clicked() {
                        if let Err(error) = self.controller.gem_style_finish_targets() { self.feedback(Err(error)); }
                    }
                } else if ui.button("Add or remove gems…").clicked() {
                    if let Err(error) = self.controller.gem_style_request_more_targets() { self.feedback(Err(error)); }
                }
            });
            if session.style_pick_more {
                ui.label("Click gems to add or remove; Enter finishes selection.");
                ui.label("Preview updates when selection is finished.");
                if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
                return;
            }
        }
        let name_id = egui::Id::new(("om9-gem-style-name", session.id));
        let path_id = egui::Id::new(("om9-gem-style-path", session.id));
        let shown_path = ui.data(|data| data.get_temp::<String>(path_id)).unwrap_or_else(|| session.style_path.to_string_lossy().into_owned());
        if matches!(session.tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) {
            let name = ui.data(|data| data.get_temp::<String>(name_id))
                .unwrap_or_else(|| session.style_name.clone().unwrap_or_default());
            #[cfg(feature = "occt-brep")]
            let finger_ready = self.controller.finger_cut_display().is_some();
            #[cfg(not(feature = "occt-brep"))]
            let finger_ready = false;
            let ready = (session.builtin_setting_style.is_some() || shown_path == session.style_path.to_string_lossy())
                && (session.builtin_setting_style.is_some() || name.is_empty() || session.style_name.as_deref() == Some(name.as_str()))
                && (session.tool == GemEditsTool::SaveStyle || !session.targets.is_empty() && (session.preview_count > 0 || finger_ready))
                && !session.style_pick_more
                && session.preview_current;
            let (apply, cancel) = ui.horizontal(|ui| {
                (ui.add_enabled(ready, egui::Button::new("Apply")).clicked(), ui.button("Cancel").clicked())
            }).inner;
            if cancel { self.controller.gem_edits_cancel(); return; }
            if apply {
                if let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
                return;
            }
            if session.tool == GemEditsTool::LoadStyle && ui.button("Browse style files…").clicked() {
                self.matrix_style_picker_requested = true;
            }
        }
        if session.tool == GemEditsTool::LoadStyle {
            // Matrix 9 Style Library browser controls: Category, Search, Sort, Zoom.
            let lib_cat_id = egui::Id::new(("om9-style-lib-cat", session.id));
            let lib_search_id = egui::Id::new(("om9-style-lib-search", session.id));
            let lib_sort_id = egui::Id::new(("om9-style-lib-sort", session.id));
            let lib_zoom_id = egui::Id::new(("om9-style-lib-zoom", session.id));
            let mut cat_filter = ui
                .data(|d| d.get_temp::<String>(lib_cat_id))
                .unwrap_or_else(|| "All".to_owned());
            let mut search = ui
                .data(|d| d.get_temp::<String>(lib_search_id))
                .unwrap_or_default();
            let mut sort_mode = ui
                .data(|d| d.get_temp::<u8>(lib_sort_id))
                .unwrap_or(0);
            let mut zoom = ui
                .data(|d| d.get_temp::<f32>(lib_zoom_id))
                .unwrap_or(44.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("om9-style-category")
                    .width(86.0)
                    .selected_text(&cat_filter)
                    .show_ui(ui, |ui| {
                        for c in ["All", "Gems", "Bezels", "Scallops", "Heads", "Prongs"] {
                            ui.selectable_value(&mut cat_filter, c.to_owned(), c);
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut search)
                        .hint_text("Search styles…")
                        .desired_width(110.0),
                );
                egui::ComboBox::from_id_salt("om9-style-sort")
                    .width(68.0)
                    .selected_text(match sort_mode {
                        1 => "Z→A",
                        2 => "Kind",
                        _ => "A→Z",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut sort_mode, 0, "A→Z");
                        ui.selectable_value(&mut sort_mode, 1, "Z→A");
                        ui.selectable_value(&mut sort_mode, 2, "Kind");
                    });
            });
            ui.horizontal(|ui| {
                ui.small("Zoom");
                ui.add(egui::Slider::new(&mut zoom, 32.0..=80.0).show_value(false));
            });
            ui.data_mut(|d| {
                d.insert_temp(lib_cat_id, cat_filter.clone());
                d.insert_temp(lib_search_id, search.clone());
                d.insert_temp(lib_sort_id, sort_mode);
                d.insert_temp(lib_zoom_id, zoom);
            });
            let search_lower = search.trim().to_ascii_lowercase();
            let matches_filter = |name: &str, kind: &str, custom_cat: Option<&str>| -> bool {
                let cat_ok = match cat_filter.as_str() {
                    "All" => true,
                    "Gems" => kind == "Gem",
                    "Bezels" => kind.contains("Bezel"),
                    "Scallops" => kind.contains("Scallop"),
                    "Heads" => kind.contains("Head"),
                    "Prongs" => kind.contains("Prong"),
                    other => custom_cat.is_some_and(|c| c.eq_ignore_ascii_case(other)),
                };
                if !cat_ok {
                    return false;
                }
                search_lower.is_empty()
                    || name.to_ascii_lowercase().contains(&search_lower)
                    || kind.to_ascii_lowercase().contains(&search_lower)
                    || custom_cat.is_some_and(|c| c.to_ascii_lowercase().contains(&search_lower))
            };
            if shown_path == session.style_path.to_string_lossy() && !session.style_choices.is_empty() {
                ui.label("Saved styles");
                let mut filtered: Vec<&om9_core::gem_edits::GemStyle> = session
                    .style_choices
                    .iter()
                    .filter(|style| {
                        let kind = match &style.setting {
                            Some(om9_core::gem_edits::GemSettingStyle::Bezel { .. }) => "Bezel",
                            Some(om9_core::gem_edits::GemSettingStyle::ImportedRoundBezel { .. }) => "Imported Bezel",
                            Some(om9_core::gem_edits::GemSettingStyle::Scallop { .. }) => "Scallop",
                            Some(om9_core::gem_edits::GemSettingStyle::Head { .. }) => "Head",
                            Some(om9_core::gem_edits::GemSettingStyle::Prong { .. }) => "Prong",
                            Some(om9_core::gem_edits::GemSettingStyle::ImportedRoundProng { .. }) => "Imported Prong",
                            None => "Gem",
                        };
                        matches_filter(&style.name, kind, style.category.as_deref())
                    })
                    .collect();
                match sort_mode {
                    1 => filtered.sort_by(|a, b| b.name.cmp(&a.name)),
                    2 => filtered.sort_by_key(|s| (s.setting.is_some(), s.name.as_str())),
                    _ => filtered.sort_by(|a, b| a.name.cmp(&b.name)),
                }
                egui::ScrollArea::vertical().id_salt("om9-saved-style-choices").max_height(180.).show(ui, |ui| {
                    for style in filtered {
                        ui.horizontal(|ui| {
                            let selected = session.style_name.as_deref() == Some(style.name.as_str());
                            let mut image_clicked = false;
                            let target = session.targets.first().and_then(|id| om9_core::gem::gem_record_in(self.controller.document(), *id));
                            let sample = target.or_else(|| om9_core::gem::GemSpec::round(3., 1.86).ok().map(om9_core::gem::GemRecord::new));
                            if let Some(record) = sample {
                                let preview = if style.setting.is_none() { style.apply(&record).unwrap_or(record) } else { record };
                                let image = super::gem::select_gem_thumbnail(ui, &preview.spec, zoom, selected);
                                if let Some(setting) = &style.setting {
                                    use om9_core::gem_edits::GemSettingStyle;
                                    let painter = ui.painter_at(image.rect);
                                    let center = image.rect.center();
                                    let color = super::theme::ACCENT;
                                    let r = zoom * (19.0 / 44.0);
                                    let (ring, dots) = match setting {
                                        GemSettingStyle::Bezel { .. } | GemSettingStyle::ImportedRoundBezel { .. } => (true, 0),
                                        GemSettingStyle::Scallop { .. } => (true, 6),
                                        GemSettingStyle::Head { .. } => (true, 4),
                                        GemSettingStyle::Prong { sites, .. } => (false, sites.len().min(16)),
                                        GemSettingStyle::ImportedRoundProng { .. } => (false, 4),
                                    };
                                    if ring { painter.circle_stroke(center, r, egui::Stroke::new(1.5, color)); }
                                    for index in 0..dots {
                                        let angle = std::f32::consts::TAU * index as f32 / dots as f32;
                                        painter.circle_filled(center + egui::vec2(angle.cos(), angle.sin()) * r, 2., color);
                                    }
                                }
                                let hover = style.description.as_deref().unwrap_or(if style.setting.is_some() {
                                    "Setting style; click to preview"
                                } else {
                                    "Select gem style"
                                });
                                image_clicked = image.on_hover_text(hover).clicked();
                            }
                            let kind = match &style.setting {
                                Some(om9_core::gem_edits::GemSettingStyle::Bezel { .. }) => "Bezel",
                                Some(om9_core::gem_edits::GemSettingStyle::ImportedRoundBezel { .. }) => "Imported Bezel",
                                Some(om9_core::gem_edits::GemSettingStyle::Scallop { .. }) => "Scallop",
                                Some(om9_core::gem_edits::GemSettingStyle::Head { .. }) => "Head",
                                Some(om9_core::gem_edits::GemSettingStyle::Prong { .. }) => "Prong",
                                Some(om9_core::gem_edits::GemSettingStyle::ImportedRoundProng { .. }) => "Imported Prong",
                                None => "Gem",
                            };
                            let text_clicked = ui.vertical(|ui| {
                                let clicked = ui.selectable_label(selected, &style.name).clicked();
                                let meta = match &style.category {
                                    Some(cat) if !cat.is_empty() => format!("{kind} · {cat}"),
                                    _ => kind.to_owned(),
                                };
                                ui.small(meta);
                                if let Some(desc) = &style.description
                                    && !desc.is_empty()
                                {
                                    ui.small(egui::RichText::new(desc).italics());
                                }
                                clicked
                            }).inner;
                            if image_clicked || text_clicked {
                                match self.controller.gem_load_select_style(&style.name) {
                                    Ok(()) => { ui.data_mut(|data| data.insert_temp(name_id, style.name.clone())); },
                                    Err(error) => self.feedback(Err(error)),
                                }
                            }
                        });
                    }
                });
            }
            let _ = matches_filter("", "", None);
        }
        #[cfg(feature = "occt-brep")]
        let finger_display = self.controller.finger_cut_display();
        #[cfg(not(feature = "occt-brep"))]
        let finger_display: Option<&om9_core::brep::BrepDisplay> = None;
        if session.tool == GemEditsTool::LoadStyle && (session.setting_plan_count > 0 || finger_display.is_some()) && session.preview_current {
            ui.horizontal(|ui| {
                if let Some(display) = finger_display {
                    setting_brep_thumbnail(ui, display, om9_core::geometry::Transform::identity());
                } else if let Some(current) = self.controller.gem_edits_session() {
                    setting_mesh_thumbnail(ui, current.setting_plans.iter());
                }
                ui.vertical(|ui| {
                    ui.label("Selected setting preview");
                    #[cfg(feature = "occt-brep")]
                    let count = self.controller.finger_cut_progress().map(|(_, total)| total
                        + self.controller.finger_cut_extras().map_or(0, <[_]>::len)).unwrap_or(session.setting_plan_count);
                    #[cfg(not(feature = "occt-brep"))]
                    let count = session.setting_plan_count;
                    ui.small(format!("{count} object(s)"));
                });
            });
        }
        if session.tool == GemEditsTool::LoadStyle {
            egui::CollapsingHeader::new("OM9 presets").id_salt(("om9-builtin-setting-presets", session.matrix_style_inspection.is_some()))
                .default_open(session.matrix_style_inspection.is_none()).show(ui, |ui| {
            static BUILTIN_GEMS: std::sync::OnceLock<Vec<(String, om9_core::gem::GemSpec)>> = std::sync::OnceLock::new();
            let gems = BUILTIN_GEMS.get_or_init(|| {
                let Ok(store) = om9_core::gem_edits::GemStyleStore::from_json(
                    include_str!("../../../../Resources/styles/gem-defaults.om9s")) else { return Vec::new() };
                let Ok(spec) = om9_core::gem::GemSpec::round(3., 1.86) else { return Vec::new() };
                let record = om9_core::gem::GemRecord::new(spec);
                store.styles.into_iter().filter_map(|style| style.apply(&record).ok()
                    .map(|result| (style.name, result.spec))).collect()
            });
            ui.label("Gems");
            let columns = if ui.available_width() >= 230. { 2 } else { 1 };
            let cell_width = ((ui.available_width() - ui.spacing().item_spacing.x * (columns - 1) as f32)
                / columns as f32).max(72.);
            egui::Grid::new("om9-builtin-gem-presets").num_columns(columns).show(ui, |ui| {
                for (index, (name, spec)) in gems.iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.set_width(cell_width);
                        let chosen = session.builtin_setting_style.as_ref().is_some_and(|style| style.name == *name);
                        let picture = super::gem::select_gem_thumbnail(ui, spec, 42., chosen).on_hover_text(name);
                        let label = ui.add_sized([cell_width, 0.], egui::Button::selectable(chosen, name).wrap());
                        if picture.clicked() || label.clicked() {
                            match self.controller.gem_load_builtin_setting(name) {
                                Ok(()) => ui.data_mut(|data| { data.remove::<String>(name_id); }),
                                Err(error) => self.feedback(Err(error)),
                            }
                        }
                    });
                    if index % columns == columns - 1 { ui.end_row(); }
                }
            });
            ui.separator();
            ui.label("Settings");
            for (name, dots, oval, prong) in [("OM9 Round Bezel", 0, false, false), ("OM9 Round Scallop", 6, false, false),
                ("OM9 Round Head", 4, false, false), ("OM9 Round Prong", 4, false, true),
                ("OM9 Oval Bezel", 0, true, false), ("OM9 Oval Scallop", 6, true, false), ("OM9 Oval Head", 4, true, false)] {
                let shape = if oval { om9_core::gem::GemShape::Oval } else { om9_core::gem::GemShape::Round };
                let compatible = session.targets.iter().all(|id| self.controller.document().entities.get(id)
                    .and_then(om9_core::gem::gem_record).is_some_and(|record| record.spec.shape == shape));
                ui.horizontal(|ui| {
                    let (rect, image) = ui.allocate_exact_size(egui::vec2(42., 42.), egui::Sense::click());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 3., super::theme::SELECTED);
                    let outline = |radius: f32| (0..=48).map(|index| {
                        let angle = std::f32::consts::TAU * index as f32 / 48.;
                        rect.center() + egui::vec2(angle.cos() * radius * if oval { 0.68 } else { 1. }, angle.sin() * radius)
                    }).collect::<Vec<_>>();
                    if !prong { painter.add(egui::Shape::line(outline(16.), egui::Stroke::new(1.5, super::theme::ACCENT))); }
                    painter.add(egui::Shape::line(outline(11.), egui::Stroke::new(1., super::theme::INK)));
                    for index in 0..dots {
                        let angle = std::f32::consts::TAU * index as f32 / dots as f32;
                        let direction = egui::vec2(angle.cos() * if oval { 0.68 } else { 1. }, angle.sin());
                        if prong { painter.line_segment([rect.center() + direction * 11., rect.center() + direction * 17.], egui::Stroke::new(2., super::theme::ACCENT)); }
                        painter.circle_filled(rect.center() + direction * 16., 2., super::theme::ACCENT);
                    }
                    let chosen = session.builtin_setting_style.as_ref().is_some_and(|style| style.name == name);
                    let label = ui.add_enabled(compatible, egui::Button::selectable(chosen, name));
                    if !compatible { label.clone().on_hover_text("Choose gems with the matching shape"); }
                    if compatible && (label.clicked() || image.clicked()) {
                        match self.controller.gem_load_builtin_setting(name) {
                            Ok(()) => ui.data_mut(|data| { data.remove::<String>(name_id); }),
                            Err(error) => self.feedback(Err(error)),
                        }
                    }
                });
            }
            });
        }
        if session.tool == GemEditsTool::SaveStyle && !session.setting_choices.is_empty() {
            ui.label("Save from the selected gem");
            if ui.selectable_label(session.selected_settings.is_empty(), "Gem attributes").clicked()
                && let Err(error) = self.controller.gem_save_select_style(None) { self.feedback(Err(error)); }
            for (index, style) in session.setting_choices.iter().enumerate() {
                let key = style.key();
                ui.horizontal(|ui| {
                    setting_thumbnail(ui, &self.controller, style);
                    let enabled = style.savable();
                    let label = format!("{} {}", style.kind, index + 1);
                    if ui.add_enabled(enabled, egui::Button::selectable(session.selected_settings.contains(&key), label)).clicked()
                        && let Err(error) = self.controller.gem_save_select_style(Some(&key)) { self.feedback(Err(error)); }
                });
            }
        }
        let id = path_id;
        let mut path = ui.data(|data| data.get_temp::<String>(id)).unwrap_or_else(|| session.style_path.to_string_lossy().into_owned());
        ui.label("Style file");
        if session.tool == GemEditsTool::SaveStyle && ui.button("Choose .om9s destination…").clicked() {
            self.save_style_picker_requested = true;
        }
        if ui.text_edit_singleline(&mut path).changed() { ui.data_mut(|data| data.insert_temp(id, path.clone())); }
        let load = ui.button(if session.tool == GemEditsTool::LoadStyle { "Open / inspect" } else { "Use path" }).clicked();
        if load && let Err(error) = self.controller.submit(&format!("File={path}")) { self.feedback(Err(error)); }
        let path_applied = session.builtin_setting_style.is_some() || path == session.style_path.to_string_lossy();
        if !path_applied { ui.label("Use the path above before applying."); }
        if path_applied && (session.matrix_bezel_preview.is_some() || session.matrix_style_inspection.is_some()) {
            style_sidecar_thumbnail(ui, &session.style_path, self.controller.coordinator().limits());
        }
        if let Some(bezel) = session.matrix_bezel_preview.as_ref().filter(|_| path_applied) {
            ui.separator();
            let mode = match bezel.mode() {
                Ok(om9_exchange::matrix_style::MatrixBezelMode::Bezel) => "Bezel",
                Ok(om9_exchange::matrix_style::MatrixBezelMode::UnderBezel) => "Under Bezel",
                Ok(om9_exchange::matrix_style::MatrixBezelMode::GalleryRail) => "Gallery Rail",
                Err(_) => "Unknown",
            };
            let source = if session.matrix_style_inspection.is_some() { "Matrix style" } else { "Saved imported style" };
            ui.label(egui::RichText::new(format!("{source} · {mode}")).strong());
            ui.label(format!("Height {:.2} mm · top {:.2} mm · base {:.2} mm", bezel.height, bezel.top_thickness, bezel.base_thickness));
            ui.label(format!("Scale {:.1}% · seat {:.2} mm", bezel.scale_percent, bezel.seat_depth));
            #[cfg(feature = "occt-brep")]
            if bezel.boolean {
                let active = self.controller.finger_cut_active();
                if ui.add_enabled(!active && !session.targets.is_empty() && !session.style_pick_more,
                    egui::Button::new("Calculate finger-cut preview")).clicked()
                    && let Err(error) = self.controller.start_finger_cut_preview() { self.feedback(Err(error)); }
                if active && ui.button("Discard finger-cut preview").clicked() {
                    self.controller.discard_finger_cut_preview();
                }
                if self.controller.finger_cut_running() {
                    if let Some((done, total)) = self.controller.finger_cut_progress() {
                        ui.label(format!("Calculating preview… {done}/{total}"));
                    }
                }
                else if self.controller.finger_cut_display().is_some() { ui.label("Finger-cut preview ready · sampled approximation"); }
            }
            if let Some(grid) = session.matrix_style_inspection.as_ref().and_then(|inspection| inspection.bezel_outer_grid.as_ref()) {
                ui.label("Archived outer face");
                archived_bezel_face_thumbnail(ui, grid);
            }
        }
        if let Some(inspection) = session.matrix_style_inspection.as_ref().filter(|_| path_applied) {
            ui.separator();
            if session.matrix_bezel_preview.is_none() {
                ui.label(egui::RichText::new(format!("Matrix style · {}", if inspection.kinds.is_empty() { "Unidentified".to_owned() } else { inspection.kinds.join(", ") })).strong());
            }
            if !inspection.prong_summary.is_empty() {
                ui.label(egui::RichText::new("Prong dimensions · inspection").strong());
                for (name, value) in &inspection.prong_summary {
                    ui.label(format!("{name}: {value}"));
                }
            }
            if let Some(angles) = &inspection.prong_single_layout {
                ui.label("One-gem layout · schematic");
                let (rect, _) = ui.allocate_exact_size(egui::vec2(94., 94.), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.circle_stroke(rect.center(), 25., egui::Stroke::new(1.5, ui.visuals().text_color()));
                for &angle in angles {
                    let radians = (angle as f32).to_radians();
                    let point = rect.center() + egui::vec2(radians.cos(), -radians.sin()) * 30.;
                    painter.circle_filled(point, 4., super::theme::ACCENT);
                }
            }
            if let Some(grid) = &inspection.prong_surface_grid {
                ui.label("Prong surface · local preview");
                archived_bezel_face_thumbnail(ui, grid);
            }
            if !inspection.curves.is_empty() {
                let id = egui::Id::new(("matrix-style-profile", &session.style_path));
                let mut selected = ui.data(|data| data.get_temp::<usize>(id)).unwrap_or(0).min(inspection.curves.len() - 1);
                egui::ComboBox::from_id_salt(id).selected_text(&inspection.curves[selected].0).show_ui(ui, |ui| {
                    for (index, (name, _)) in inspection.curves.iter().enumerate() {
                        ui.selectable_value(&mut selected, index, name);
                    }
                });
                ui.data_mut(|data| data.insert_temp(id, selected));
                style_curve_thumbnail(ui, &inspection.curves[selected].1, self.controller.coordinator().limits());
            }
            egui::ScrollArea::vertical().max_height(220.).show(ui, |ui| {
                for (name, value) in &inspection.fields { ui.label(format!("{name}: {value}")); }
            });
            ui.label(session.status.as_deref().unwrap_or("Inspection only — applying this Matrix style is not yet available."));
        } else {
            let mut name = ui.data(|data| data.get_temp::<String>(name_id)).unwrap_or_else(|| session.style_name.clone().unwrap_or_default());
            ui.label("Style name");
            if ui.text_edit_singleline(&mut name).changed() { ui.data_mut(|data| data.insert_temp(name_id, name.clone())); }
            if ui.button("Use name").clicked() && let Err(error) = self.controller.submit(&format!("Name={name}")) { self.feedback(Err(error)); }
            if session.tool == GemEditsTool::SaveStyle {
                let cat_id = egui::Id::new(("om9-gem-style-cat", session.id));
                let desc_id = egui::Id::new(("om9-gem-style-desc", session.id));
                let mut cat = ui.data(|d| d.get_temp::<String>(cat_id)).unwrap_or_else(|| {
                    self.controller
                        .gem_edits_session()
                        .map(|s| s.style_category.clone())
                        .unwrap_or_default()
                });
                let mut desc = ui.data(|d| d.get_temp::<String>(desc_id)).unwrap_or_else(|| {
                    self.controller
                        .gem_edits_session()
                        .map(|s| s.style_description.clone())
                        .unwrap_or_default()
                });
                ui.horizontal(|ui| {
                    ui.label("Category");
                    if ui.add(egui::TextEdit::singleline(&mut cat).hint_text("e.g. Gems, Rings").desired_width(140.0)).changed() {
                        ui.data_mut(|d| d.insert_temp(cat_id, cat.clone()));
                        let _ = self.controller.submit(&format!("Category={cat}"));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Notes");
                    if ui.add(egui::TextEdit::singleline(&mut desc).hint_text("Description").desired_width(160.0)).changed() {
                        ui.data_mut(|d| d.insert_temp(desc_id, desc.clone()));
                        let _ = self.controller.submit(&format!("Description={desc}"));
                    }
                });
            }
            if let Some(status) = &session.status { ui.label(status); }
            let current = session.preview_current;
            if !current { ui.colored_label(super::theme::TITLE, "Source changed; choose the style again."); }
        }
    }

    fn gem_match_window(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_edits_session().cloned() else { return };
        use crate::session::gem_edits::GemMatchStage;
        match session.match_stage {
            GemMatchStage::Targets => {
                ui.label(format!("Select target gems in the viewport; click again to remove ({} selected).", session.targets.len()));
                if ui.add_enabled(!session.targets.is_empty(), egui::Button::new("Choose source gem")).clicked() {
                    if let Err(error) = self.controller.gem_match_finish_targets() { self.feedback(Err(error)); }
                }
                if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
                return;
            }
            GemMatchStage::Source => {
                ui.label("Select the gem whose settings you want to copy.");
                if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
                return;
            }
            GemMatchStage::Styles => {}
        }
        if session.matching_gem_attributes() {
            ui.label("Match gem attributes from the first selected gem.");
            egui::ScrollArea::vertical().max_height(260.).show(ui, |ui| {
                for plan in &session.plans {
                    ui.horizontal(|ui| {
                        super::gem::paint_gem_thumbnail(ui, &plan.record.spec, 44.);
                        ui.vertical(|ui| {
                            ui.label(self.controller.document().entities.get(&plan.target)
                                .map(|entity| entity.label.as_str()).unwrap_or("Gem"));
                            ui.small(format!("{} · {:.2} × {:.2} mm", plan.record.spec.shape.label(),
                                plan.record.spec.length_mm, plan.record.spec.width_mm));
                        });
                    });
                }
            });
            let current = session.preview_sources_current(self.controller.document());
            if !current { ui.colored_label(super::theme::TITLE, "Source changed; reopen Match."); }
            if ui.add_enabled(!session.plans.is_empty() && current, super::theme::apply_button("Apply")).clicked()
                && let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
            if ui.button("Cancel").clicked() { self.controller.gem_edits_cancel(); }
            return;
        }
        ui.label("Choose the source gem's setting styles to create on the target gems.");
        let mut changed = Vec::new();
        egui::ScrollArea::vertical().max_height(260.).show(ui, |ui| {
            if session.setting_choices.is_empty() { ui.label("No linked setting styles on the source gem."); }
            for style in &session.setting_choices {
                let key = style.key();
                let mut selected = session.selected_settings.contains(&key);
                ui.horizontal(|ui| {
                    setting_thumbnail(ui, &self.controller, style);
                    ui.vertical(|ui| {
                        let response = ui.add_enabled(style.supported(), egui::Checkbox::new(&mut selected, style.kind));
                        if response.changed() { changed.push((key, selected)); }
                        ui.small(format!("{} · {} object(s)", style.feature_id, style.objects.len()));
                        if !style.supported() { ui.small("Not available yet"); }
                    });
                });
            }
        });
        for (key, selected) in changed {
            if let Err(error) = self.controller.gem_match_select_style(&key, selected) {
                self.feedback(Err(error));
            }
        }
        ui.separator();
        if session.setting_plans.is_empty() && let Some(message) = &session.status {
            ui.colored_label(super::theme::TITLE, message);
        }
        ui.label(format!("{} preview object(s)", session.setting_plans.len()));
        let current = session.preview_sources_current(self.controller.document());
        if !current { ui.colored_label(super::theme::TITLE, "Source changed; choose the style again."); }
        let requires_finger = session.matrix_bezel_preview.as_ref().is_some_and(|params| params.boolean);
        #[cfg(feature = "occt-brep")]
        let finger_ready = self.controller.finger_cut_display().is_some();
        #[cfg(not(feature = "occt-brep"))]
        let finger_ready = false;
        #[cfg(feature = "occt-brep")]
        if requires_finger {
            let active = self.controller.finger_cut_active();
            if ui.add_enabled(!active && current, egui::Button::new("Calculate finger-cut preview")).clicked()
                && let Err(error) = self.controller.start_finger_cut_preview() { self.feedback(Err(error)); }
            if active && ui.button("Discard finger-cut preview").clicked() { self.controller.discard_finger_cut_preview(); }
            if self.controller.finger_cut_running() && let Some((done, total)) = self.controller.finger_cut_progress() {
                ui.label(format!("Calculating preview… {done}/{total}"));
            }
        }
        let ready = if requires_finger { finger_ready } else { !session.setting_plans.is_empty() };
        let apply = ui.add_enabled(ready && current, super::theme::apply_button("Create" )).clicked();
        let cancel = ui.button("Cancel").clicked();
        if apply { if let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); } }
        if cancel { self.controller.gem_edits_cancel(); }
    }

    fn gem_map_window(&mut self, ui: &mut egui::Ui) {
        const MAP_PALETTE: [egui::Color32; 8] = [
            egui::Color32::from_rgb(70, 180, 255),
            egui::Color32::from_rgb(255, 195, 75),
            egui::Color32::from_rgb(115, 225, 145),
            egui::Color32::from_rgb(245, 120, 155),
            egui::Color32::from_rgb(190, 140, 255),
            egui::Color32::from_rgb(255, 145, 85),
            egui::Color32::from_rgb(95, 225, 225),
            egui::Color32::from_rgb(225, 225, 120),
        ];
        let rows = self.controller.gem_map_rows();
        let specs = self
            .controller
            .gem_edits_session()
            .map(|s| s.map_specs.clone())
            .unwrap_or_default();

        let exporting = self.controller.gem_edits_session().is_some_and(|session| session.file.is_some());
        let current = self.controller.gem_edits_session().is_some_and(|session| session.report_is_current(self.controller.document()));
        let mut close = false;
        let mut refresh = false;
        let mut save_image = false;
        let mut print = false;
        let mut create_layout = false;
        let paper_id = egui::Id::new("om9-gem-map-light-bg");
        let mut light_paper = ui.data(|d| d.get_temp::<bool>(paper_id)).unwrap_or(true);
        ui.scope(|ui| {
                if current && rows.is_empty() { ui.label("No gems found."); }
                else if current { ui.label("Color-coded 2D Gem Map & legend (girdle L × W in mm)."); }
                else { ui.colored_label(super::theme::TITLE, "Document changed; update Gem Map for current data."); }
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Update").clicked() { refresh = true; }
                    if ui.add_enabled(current && !rows.is_empty(), egui::Button::new("Create Layout")).clicked() {
                        create_layout = true;
                    }
                    if ui.add_enabled(current && !rows.is_empty(), egui::Button::new("Save image…")).clicked() { save_image = true; }
                    #[cfg(windows)]
                    if ui.add_enabled(current && !rows.is_empty(), egui::Button::new("Print…")).clicked() { print = true; }
                    if ui.add_enabled(!exporting || current, egui::Button::new(if exporting { "Export (Enter)" } else { "Close (Enter)" })).clicked() { close = true; }
                });
                if current && !rows.is_empty() {
                    // Assign deterministic color per (shape, cut, L x W) group for the 2D diagram + legend.
                    let mut group_order: Vec<(String, egui::Color32, String, usize, f64)> = Vec::new();
                    let mut row_colors: Vec<egui::Color32> = Vec::with_capacity(rows.len());
                    for (idx, row) in rows.iter().enumerate() {
                        let key = format!("{}|{}|{:.2}x{:.2}", row.shape.label(), row.cut.label(), row.length_mm, row.width_mm);
                        let cts = specs.get(idx).map_or(0.0, super::gem::estimate_carats);
                        let color = if let Some(entry) = group_order.iter_mut().find(|g| g.0 == key) {
                            entry.3 += 1;
                            entry.4 += cts;
                            entry.1
                        } else {
                            let c = MAP_PALETTE[group_order.len() % MAP_PALETTE.len()];
                            let label = format!("{} ({:.2}×{:.2})", row.shape.label(), row.length_mm, row.width_mm);
                            group_order.push((key, c, label, 1, cts));
                            c
                        };
                        row_colors.push(color);
                    }
                    ui.horizontal(|ui| {
                        ui.strong("2D Gem Map Diagram");
                        if ui.checkbox(&mut light_paper, "White paper").changed() {
                            ui.data_mut(|d| d.insert_temp(paper_id, light_paper));
                        }
                    });
                    let canvas_w = ui.available_width().max(220.0);
                    let canvas_h = 190.0_f32;
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(canvas_w, canvas_h), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    let bg = if light_paper {
                        egui::Color32::from_rgb(248, 249, 250)
                    } else {
                        egui::Color32::from_rgb(22, 32, 28)
                    };
                    let outline_ink = if light_paper {
                        egui::Color32::from_rgb(35, 38, 42)
                    } else {
                        egui::Color32::from_rgb(230, 238, 234)
                    };
                    painter.rect(
                        rect,
                        4.0,
                        bg,
                        egui::Stroke::new(1.0, super::theme::ACCENT.gamma_multiply(0.6)),
                        egui::StrokeKind::Inside,
                    );
                    let mut min_x = f64::INFINITY;
                    let mut max_x = f64::NEG_INFINITY;
                    let mut min_y = f64::INFINITY;
                    let mut max_y = f64::NEG_INFINITY;
                    for row in &rows {
                        let pad = row.length_mm.max(row.width_mm) * 0.65 + 0.5;
                        min_x = min_x.min(row.point[0] - pad);
                        max_x = max_x.max(row.point[0] + pad);
                        min_y = min_y.min(row.point[1] - pad);
                        max_y = max_y.max(row.point[1] + pad);
                    }
                    let span_x = (max_x - min_x).max(1.0);
                    let span_y = (max_y - min_y).max(1.0);
                    let scale = (((rect.width() - 24.0) as f64 / span_x)
                        .min((rect.height() - 24.0) as f64 / span_y))
                        .max(0.5);
                    let cx_w = (min_x + max_x) * 0.5;
                    let cy_w = (min_y + max_y) * 0.5;
                    let to_2d = |x: f64, y: f64| {
                        egui::pos2(
                            rect.center().x + ((x - cx_w) * scale) as f32,
                            rect.center().y - ((y - cy_w) * scale) as f32,
                        )
                    };
                    for (idx, row) in rows.iter().enumerate() {
                        let color = row_colors[idx];
                        let poly: Vec<egui::Pos2> = if let Some(spec) = specs.get(idx)
                            && let Ok(outline) = om9_core::gem::girdle_outline(spec)
                        {
                            outline
                                .into_iter()
                                .map(|p| to_2d(row.point[0] + p[0], row.point[1] + p[1]))
                                .collect()
                        } else {
                            let rx = (row.length_mm * 0.5).max(0.3);
                            let ry = (row.width_mm * 0.5).max(0.3);
                            (0..24)
                                .map(|i| {
                                    let a = std::f64::consts::TAU * i as f64 / 24.0;
                                    to_2d(row.point[0] + rx * a.cos(), row.point[1] + ry * a.sin())
                                })
                                .collect()
                        };
                        if poly.len() >= 3 {
                            painter.add(egui::Shape::convex_polygon(
                                poly,
                                color.gamma_multiply(0.65),
                                egui::Stroke::new(1.2, outline_ink),
                            ));
                        }
                        let center = to_2d(row.point[0], row.point[1]);
                        painter.text(
                            center,
                            egui::Align2::CENTER_CENTER,
                            format!("{}", row.number),
                            egui::FontId::monospace(10.0),
                            outline_ink,
                        );
                    }
                    ui.separator();
                    let total_cts: f64 = group_order.iter().map(|g| g.4).sum();
                    ui.strong(format!("Legend · {} stone(s) · {total_cts:.2} Cts", rows.len()));
                    for (_, color, label, count, cts) in &group_order {
                        ui.horizontal(|ui| {
                            let (swatch, _) = ui.allocate_exact_size(egui::vec2(12., 12.), egui::Sense::hover());
                            ui.painter().rect_filled(swatch, 2.0, *color);
                            ui.add(egui::Label::new(format!("{count}× {label} · {cts:.2} Cts")).wrap());
                        });
                    }
                    ui.separator();
                }
                let list_height = ui.available_height().clamp(40., 180.);
                egui::ScrollArea::vertical()
                    .max_height(list_height)
                    .show(ui, |ui| {
                        for (index, row) in rows.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if let Some(spec) = specs.get(index) {
                                    super::gem::paint_gem_thumbnail(ui, spec, 36.);
                                }
                                ui.add_sized([ui.available_width(), 0.], egui::Label::new(
                                    egui::RichText::new(om9_core::gem_edits::map_line(row)).monospace(),
                                ).wrap());
                            });
                        }
                    });
            });
        if refresh { if let Err(error) = self.controller.gem_map_refresh() { self.feedback(Err(error)); } }
        if create_layout {
            match self.controller.gem_map_create_layout() {
                Ok(n) => { self.status.info(&format!("Created 2D Gem Map layout ({n} curves)")); }
                Err(error) => self.feedback(Err(error)),
            }
        }
        if save_image { if let Err(error) = self.controller.start_gem_map_capture() { self.feedback(Err(error)); } }
        if print { if let Err(error) = self.controller.start_gem_map_print() { self.feedback(Err(error)); } }
        if close {
            if let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
        }
    }

    fn gem_history_window(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_edits_session() else { return };
        let targets = session.targets.clone();
        let lines = session.lines.clone();
        let exporting = session.file.is_some();
        let current = session.report_is_current(self.controller.document());
        if !current { ui.colored_label(super::theme::TITLE, "Document changed; reopen this report for current data."); }
        ui.label(if session.tool == GemEditsTool::Links {
            "Recorded placement sources for the selected stones."
        } else { "Selected stones, recorded placement, settings and History recipes." });
        egui::ScrollArea::vertical().max_height(280.).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for id in targets {
                    if let Some(record) = om9_core::gem::gem_record_in(self.controller.document(), id) {
                        super::gem::paint_gem_thumbnail(ui, &record.spec, 44.);
                    }
                }
            });
            for line in lines { ui.label(line); }
        });
        if ui.add_enabled(!exporting || current, egui::Button::new(if exporting { "Export (Enter)" } else { "Close (Enter)" })).clicked() {
            if let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
        }
    }

    pub(crate) fn service_gem_report_picker(&mut self, frame: &eframe::Frame) {
        if !std::mem::take(&mut self.gem_report_picker_requested) { return; }
        match crate::native_picker::pick_gem_report(frame) {
            Ok(Some(path)) => match self.controller.gem_report_export(path) {
                Ok(()) => { self.status.info("Gem report saved"); },
                Err(error) => self.feedback(Err(error)),
            },
            Ok(None) => {},
            Err(error) => self.feedback(Err(error)),
        }
    }

    fn gem_report_window(&mut self, ui: &mut egui::Ui) {
        let Some(report) = self.controller.gem_report_data() else {
            return;
        };

        let exporting = self.controller.gem_edits_session().is_some_and(|session| session.file.is_some());
        let current = self.controller.gem_edits_session().is_some_and(|session| session.report_is_current(self.controller.document()));
        let mut close = false;
        let mut select_row = None;
        let mut refresh = false;
        let mut set_material = false;
        let material_id = egui::Id::new("gem-reporter-material");
        let mut material = ui.ctx().data_mut(|data| data.get_temp::<String>(material_id)).unwrap_or_else(|| "diamond".to_owned());
        ui.scope(|ui| {
            if !current { ui.colored_label(super::theme::TITLE, "Document changed; update Gem Reporter for current data."); }
            if report.total_count == 0 { ui.label("No gems found."); }
            let mut total = format!("Total: {} stone(s) · {:.3} ct · {:.3} g", report.total_count, report.total_carat, report.total_grams);
            if report.worst_delta_percent.is_some() {
                total.push_str(&format!(" · tolerance ±{:.0}% vs available trade formulas", report.tolerance_percent));
            }
            ui.label(total);
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    for (index, row) in report.rows.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.add_enabled(current, egui::Button::new("Select")).clicked() { select_row = Some(index); }
                            if let Some(spec) = self.controller.gem_edits_session()
                                .and_then(|session| session.report_specs.get(index)).and_then(Option::as_ref) {
                                super::gem::paint_gem_thumbnail(ui, spec, 40.);
                            }
                            ui.add_sized([ui.available_width(), 0.], egui::Label::new(
                                egui::RichText::new(om9_core::gem_edits::report_line(row)).monospace(),
                            ).wrap());
                        });
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Update").clicked() { refresh = true; }
                if ui.add_enabled(current, egui::Button::new("Save report…")).clicked() {
                    self.gem_report_picker_requested = true;
                }
                let selected_material = om9_core::gem_edits::material_density(&material)
                    .map(|density| format!("{material} ({density:.2} g/cm³)"))
                    .unwrap_or_else(|| material.clone());
                egui::ComboBox::from_id_salt("gem-reporter-material").selected_text(selected_material).show_ui(ui, |ui| {
                    for &(name, density) in om9_core::gem_edits::MATERIAL_DENSITIES {
                        ui.selectable_value(&mut material, name.to_owned(), format!("{name} ({density:.2} g/cm³)"));
                    }
                });
                if ui.add_enabled(current && !self.controller.selected().is_empty(), egui::Button::new("Set material")).clicked() {
                    set_material = true;
                }
            });
            ui.separator();
            if report.assumed_density > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(230, 180, 90),
                    format!(
                        "{} stone(s) use the diamond basis: their material density is unknown.",
                        report.assumed_density
                    ),
                );
            }
            if report.outside_tolerance > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(230, 140, 110),
                    format!(
                        "{} row(s) outside ±{:.0}% of the trade formula — inspect the model.",
                        report.outside_tolerance, report.tolerance_percent
                    ),
                );
            }
            if report.total_count > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(160, 190, 210),
                    format!("Basis: {}. Not a gemological certificate.", report.basis),
                );
            }
            if ui.add_enabled(!exporting || current, egui::Button::new(if exporting { "Export (Enter)" } else { "Close (Enter)" })).clicked() {
                close = true;
            }
        });
        ui.ctx().data_mut(|data| data.insert_temp(material_id, material.clone()));
        if let Some(index) = select_row {
            if let Err(error) = self.controller.gem_report_select_row(index) { self.feedback(Err(error)); }
        } else if refresh {
            if let Err(error) = self.controller.gem_report_refresh() { self.feedback(Err(error)); }
        } else if set_material {
            if let Err(error) = self.controller.gem_report_set_material(&material) { self.feedback(Err(error)); }
        }
        if close {
            if let Err(error) = self.controller.gem_edits_apply() { self.feedback(Err(error)); }
        }
    }
}

#[derive(Clone)]
struct StyleSidecarCache {
    path: std::path::PathBuf,
    signature: Option<(u64, std::time::SystemTime)>,
    texture: Option<egui::TextureHandle>,
}

// Matrix factory styles may have a same-name BMP; it is an optional visual
// reference, never a source of builder parameters.
fn style_sidecar_thumbnail(ui: &mut egui::Ui, style: &std::path::Path, limits: &om9_core::budget::Limits) {
    let path = style.with_extension("bmp");
    let signature = std::fs::metadata(&path).ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
    let id = egui::Id::new("om9-matrix-style-sidecar");
    let cached = ui.ctx().data(|data| data.get_temp::<StyleSidecarCache>(id));
    let cache = if let Some(cache) = cached.filter(|entry| entry.path == path && entry.signature == signature) {
        cache
    } else {
        let texture = signature.and_then(|(size, _)| {
            if size == 0 || size > limits.max_bytes.min(4 * 1024 * 1024) { return None; }
            let mut file_limits = *limits;
            file_limits.max_bytes = file_limits.max_bytes.min(4 * 1024 * 1024);
            let bytes = om9_archive::read_bounded_file(&path, &file_limits).ok()?;
            let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Bmp);
            let mut image_limits = image::Limits::default();
            image_limits.max_image_width = Some(1024);
            image_limits.max_image_height = Some(1024);
            image_limits.max_alloc = Some(limits.max_bytes.min(8 * 1024 * 1024));
            reader.limits(image_limits);
            let image = reader.decode().ok()?.to_rgba8();
            let dimensions = [image.width() as usize, image.height() as usize];
            if dimensions.contains(&0) { return None; }
            Some(ui.ctx().load_texture("om9-matrix-style-sidecar", egui::ColorImage::from_rgba_unmultiplied(dimensions, image.as_raw()), egui::TextureOptions::LINEAR))
        });
        let cache = StyleSidecarCache { path, signature, texture };
        ui.ctx().data_mut(|data| data.insert_temp(id, cache.clone()));
        cache
    };
    if let Some(texture) = cache.texture {
        let size = texture.size_vec2();
        let factor = (ui.available_width().min(180.) / size.x).min(150. / size.y).min(1.);
        ui.add(egui::Image::new((texture.id(), size * factor))).on_hover_text("Preview image supplied with the Matrix style");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use om9_core::{gem::GemId, identity::ObjectId};

    fn camera() -> Camera {
        Camera::orthographic([0.0, 0.0, 100.0], [0.0; 3], [0.0, 1.0, 0.0], 20.0).expect("camera")
    }

    fn viewport() -> Viewport {
        Viewport {
            origin: [0.0, 0.0],
            size: [800.0, 600.0],
        }
    }

    fn rect() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))
    }

    fn entry(number: usize, x: f64) -> GemMapEntry {
        GemMapEntry {
            member_path: Vec::new(),
            gem: GemId(ObjectId::new()),
            number,
            shape: om9_core::gem::GemShape::Round,
            cut: om9_core::gem::GemCut::Diamond,
            length_mm: 6.0,
            width_mm: 6.0,
            point: [x, 0.0, 0.0],
        }
    }

    #[test]
    fn every_visible_stone_gets_a_numbered_caption_inside_the_viewport() {
        let rows = vec![entry(1, -4.0), entry(2, 0.0), entry(3, 4.0)];
        let labels = gem_map_labels(&rows, &camera(), viewport(), rect());
        assert_eq!(labels.len(), 3);
        assert_eq!(labels[0].text, "#1  6.00 × 6.00");
        assert_eq!(labels[2].text, "#3  6.00 × 6.00");
        assert!(
            labels[0]
                .key
                .starts_with("#1 Round Diamond Cut · 6.00 × 6.00 mm @ (-4.00,")
        );
        for label in &labels {
            assert!(rect().contains(label.anchor), "anchor on screen");
            assert!(rect().contains(label.label), "caption stays on screen");
        }
        assert!(labels[0].anchor.x < labels[1].anchor.x);
        assert!(labels[1].anchor.x < labels[2].anchor.x);
    }

    #[test]
    fn a_stone_outside_the_view_is_skipped_instead_of_pinned_to_the_edge() {
        let rows = vec![entry(1, 0.0), entry(2, 400.0)];
        let labels = gem_map_labels(&rows, &camera(), viewport(), rect());
        assert_eq!(labels.len(), 1, "the far stone has no marker");
        assert_eq!(labels[0].text, "#1  6.00 × 6.00");
        let empty: Vec<GemMapEntry> = Vec::new();
        assert!(gem_map_labels(&empty, &camera(), viewport(), rect()).is_empty());
    }

    #[test]
    fn a_round_stone_with_a_custom_profile_still_maps_its_girdle() {
        let mut tall = entry(1, 0.0);
        tall.length_mm = 6.0;
        tall.width_mm = 6.0;
        let labels = gem_map_labels(&[tall], &camera(), viewport(), rect());
        assert_eq!(labels.len(), 1);
        assert!(labels[0].text.contains("6.00"));
    }
}
