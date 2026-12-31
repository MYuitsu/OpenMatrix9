// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating panels, procedural mode icon grids, viewport previews, and 3D VCH handles
//! for Prong Builder (`gvProngAdder`), Prong Editor (`gvProngEditor`), and
//! Prong on Surface (`gvProngOnSurface`) (`LAMYNUS-L3-04-15-001/002/003/009`).

use eframe::egui;
use lamynus_core::{
    geometry::Transform,
    settings::prong::{EndMode, ProngEdit, ProngFamily, ProngMode, ProngSite, ProngSiteKind},
};
use lamynus_scene::camera::Viewport;

use super::MatrixApp;
use crate::session::settings_commands::SettingsDraft;

const PRONG_WIRE: egui::Color32 = egui::Color32::from_rgb(186, 130, 235);
const PRONG_ACTIVE_WIRE: egui::Color32 = egui::Color32::from_rgb(255, 220, 96);
const PRONG_HOVER_WIRE: egui::Color32 = egui::Color32::from_rgb(225, 160, 255);

fn drag_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    speed: f64,
    suffix: &str,
    decimals: usize,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::DragValue::new(value)
                    .range(range)
                    .speed(speed)
                    .suffix(suffix)
                    .max_decimals(decimals),
            )
            .changed()
        })
        .inner
    })
    .inner
}

fn percent_row(
    ui: &mut egui::Ui,
    label: &str,
    fraction: &mut f64,
    pct_range: std::ops::RangeInclusive<f64>,
) -> bool {
    let mut pct = *fraction * 100.0;
    let changed = drag_row(ui, label, &mut pct, pct_range, 0.5, "%", 1);
    if changed {
        *fraction = pct / 100.0;
    }
    changed
}

fn draw_prong_hud(ui: &egui::Ui, rect: egui::Rect, text: String, accent: egui::Color32) {
    let painter = ui.painter_at(rect);
    let pos = egui::pos2(rect.right() - 36.0, rect.top() + 10.0);
    let galley = ui.fonts_mut(|f| {
        f.layout_no_wrap(text, egui::FontId::proportional(11.5), accent)
    });
    let bg = egui::Rect::from_min_size(
        egui::pos2(pos.x - galley.size().x - 14.0, pos.y),
        galley.size() + egui::vec2(14.0, 8.0),
    );
    painter.rect_filled(bg, 4.0, egui::Color32::from_rgba_unmultiplied(24, 20, 30, 205));
    painter.rect_stroke(
        bg,
        4.0,
        egui::Stroke::new(1.0, accent.gamma_multiply(0.5)),
        egui::StrokeKind::Inside,
    );
    painter.galley(bg.min + egui::vec2(7.0, 4.0), galley, accent);
}

/// Procedural mode preview tile: two blue-grey round stones + yellow prong dots.
fn draw_mode_tile(ui: &mut egui::Ui, mode: ProngMode, selected: bool) -> bool {
    let size = egui::vec2(50.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        let bg = if selected {
            egui::Color32::from_rgb(44, 42, 54)
        } else if response.hovered() {
            egui::Color32::from_rgb(38, 38, 44)
        } else {
            egui::Color32::from_rgb(28, 28, 32)
        };
        let border = if selected {
            egui::Stroke::new(1.8, egui::Color32::from_rgb(245, 210, 55))
        } else {
            egui::Stroke::new(1.0, egui::Color32::from_rgb(64, 66, 74))
        };
        p.rect(rect, 3.0, bg, border, egui::StrokeKind::Inside);

        let c = rect.center();
        let gem_r = 6.2_f32;
        let left_c = c + egui::vec2(-8.2, 0.0);
        let right_c = c + egui::vec2(8.2, 0.0);
        let gem_fill = egui::Color32::from_rgb(138, 162, 188);
        let gem_stroke = egui::Stroke::new(0.8, egui::Color32::from_rgb(205, 222, 240));
        for gc in [left_c, right_c] {
            p.circle_filled(gc, gem_r, gem_fill);
            p.circle_stroke(gc, gem_r, gem_stroke);
        }

        let dot_r = 2.0_f32;
        let dot_color = egui::Color32::from_rgb(245, 215, 65);
        let dot = |pos: egui::Pos2| {
            p.circle_filled(pos, dot_r, dot_color);
        };
        let north_dot = |gc: egui::Pos2, deg: f32| -> egui::Pos2 {
            // 0° is top (North = -Y), +90° is right (+X).
            let rad = deg.to_radians();
            gc + egui::vec2(rad.sin() * (gem_r + 1.4), -rad.cos() * (gem_r + 1.4))
        };

        match mode {
            ProngMode::EndsOnly => {
                for dy in [-3.0, 3.0] {
                    dot(left_c + egui::vec2(-gem_r - 1.5, dy));
                    dot(right_c + egui::vec2(gem_r + 1.5, dy));
                }
            }
            ProngMode::TwoProngs => {
                dot(left_c + egui::vec2(-gem_r - 1.5, 0.0));
                dot(c + egui::vec2(-1.6, 0.0));
                dot(c + egui::vec2(1.6, 0.0));
                dot(right_c + egui::vec2(gem_r + 1.5, 0.0));
            }
            ProngMode::TwoProngs90 => {
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, 0.0));
                    dot(north_dot(gc, 180.0));
                }
            }
            ProngMode::TwoProngs45 => {
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, 45.0));
                    dot(north_dot(gc, 225.0));
                }
            }
            ProngMode::FourProngs => {
                for gc in [left_c, right_c] {
                    for a in [-25.0, 25.0, 155.0, 205.0] {
                        dot(north_dot(gc, a));
                    }
                }
            }
            ProngMode::OneShared => {
                dot(left_c + egui::vec2(-gem_r - 1.5, 0.0));
                dot(c);
                dot(right_c + egui::vec2(gem_r + 1.5, 0.0));
            }
            ProngMode::TwoShared => {
                for dy in [-2.8, 2.8] {
                    dot(left_c + egui::vec2(-gem_r - 1.5, dy));
                    dot(c + egui::vec2(0.0, dy));
                    dot(right_c + egui::vec2(gem_r + 1.5, dy));
                }
            }
            ProngMode::OneSharedOneSide => {
                dot(left_c + egui::vec2(-gem_r - 1.5, 0.0));
                dot(c);
                dot(right_c + egui::vec2(gem_r + 1.5, 0.0));
                dot(north_dot(left_c, 0.0));
                dot(north_dot(right_c, 0.0));
            }
            ProngMode::OneSharedTwoSide => {
                dot(left_c + egui::vec2(-gem_r - 1.5, 0.0));
                dot(c);
                dot(right_c + egui::vec2(gem_r + 1.5, 0.0));
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, -22.0));
                    dot(north_dot(gc, 22.0));
                }
            }
            ProngMode::LeftTwoRight => {
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, 0.0));
                    dot(north_dot(gc, 158.0));
                    dot(north_dot(gc, 202.0));
                }
            }
            ProngMode::TwoProngsAt(deg) => {
                let d = deg as f32;
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, d));
                    dot(north_dot(gc, d + 180.0));
                }
            }
            ProngMode::ThreeProngsAt(deg) => {
                let d = deg as f32;
                for gc in [left_c, right_c] {
                    dot(north_dot(gc, d));
                    dot(north_dot(gc, d + 155.0));
                    dot(north_dot(gc, d + 205.0));
                }
            }
            ProngMode::FourProngsAt(deg) => {
                let d = deg as f32;
                for gc in [left_c, right_c] {
                    for off in [-25.0, 25.0, 155.0, 205.0] {
                        dot(north_dot(gc, d + off));
                    }
                }
            }
            ProngMode::FourProngsClose => {
                for gc in [left_c, right_c] {
                    for a in [-14.0, 14.0, 166.0, 194.0] {
                        dot(north_dot(gc, a));
                    }
                }
            }
            ProngMode::SixProngsAt(deg) => {
                let (s0, s1) = if deg.abs() < 1.0 {
                    ([90.0, 270.0], [0.0, 180.0])
                } else {
                    ([0.0, 180.0], [90.0, 270.0])
                };
                for gc in [left_c, right_c] {
                    for a in s0 {
                        dot(north_dot(gc, a));
                    }
                    for b in s1 {
                        dot(north_dot(gc, b - 14.0));
                        dot(north_dot(gc, b + 14.0));
                    }
                }
            }
        }
    }
    let label = mode.name();
    response.on_hover_text(label).clicked()
}

fn draw_vch_handle(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    view: &lamynus_scene::workspace::ViewState,
    viewport: Viewport,
    rect: egui::Rect,
    world: [f64; 3],
    axis: [f64; 3],
    gain: f64,
    targets:&mut Vec<egui::Rect>,
    id_tag: (&str, usize),
    tip: &str,
    color: egui::Color32,
    square: bool,
) -> Option<f64> {
    let Ok(Some(proj)) = view.camera.project(world, viewport) else {
        return None;
    };
    let pos = egui::pos2(proj.screen[0] as f32, proj.screen[1] as f32);
    if !rect.contains(pos) {
        return None;
    }
    let anchor=pos;
    let mut pos=anchor;
    let shift=match id_tag.0 {"fillet"=>egui::vec2(-10.,-13.),"drop"=>egui::vec2(0.,16.),"taper"=>egui::vec2(14.,9.),_=>egui::vec2(14.,-8.)};
    for _ in 0..8 {
        let bounds=egui::Rect::from_center_size(pos,egui::vec2(15.,15.));
        if targets.iter().all(|r|!r.intersects(bounds)){break;}
        pos+=shift;
    }
    targets.push(egui::Rect::from_center_size(pos,egui::vec2(14.,14.)));
    if pos!=anchor {painter.line_segment([anchor,pos],egui::Stroke::new(1.,color));}
    let resp = ui.interact(
        egui::Rect::from_center_size(pos, egui::vec2(14.0, 14.0)),
        egui::Id::new(("prong_vch", view.id.title(), id_tag.0, id_tag.1)),
        egui::Sense::drag(),
    );
    let fill = if resp.hovered() || resp.dragged() {
        egui::Color32::WHITE
    } else {
        color
    };
    let stroke = egui::Stroke::new(1.4, egui::Color32::from_rgb(18, 22, 26));
    if square {
        let r = egui::Rect::from_center_size(pos, egui::vec2(9.0, 9.0));
        painter.rect_filled(r, 1.5, fill);
        painter.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Inside);
    } else {
        painter.circle_filled(pos, 5.0, fill);
        painter.circle_stroke(pos, 5.4, stroke);
    }
    let drag = if resp.dragged() {
        let end=view.camera.project(std::array::from_fn(|i|world[i]+axis[i]),viewport).ok()??;
        let direction=egui::pos2(end.screen[0] as f32,end.screen[1] as f32)-anchor;
        (direction.length_sq()>0.01).then(|| f64::from(ui.input(|i|i.pointer.delta()).dot(direction)/direction.length_sq())*gain)
    } else {
        None
    };
    resp.on_hover_text(tip);
    drag
}

fn draw_site_vch_handles(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    view: &lamynus_scene::workspace::ViewState,
    viewport: Viewport,
    rect: egui::Rect,
    site: &ProngSite,
    drop_mm: f64,
    fillet: f64,
    taper: f64,
    group_id: usize,
    allow_angle: bool,
    small_prong: bool,
) -> Vec<(&'static str, f64)> {
    let r = site.diameter_mm * 0.5;
    let top_pt = site
        .frame
        .point([0.0, 0.0, site.height_mm])
        .unwrap_or(site.frame.origin);
    let dia_pt = site
        .frame
        .point([r, 0.0, site.height_mm])
        .unwrap_or(top_pt);
    let fillet_pt = site
        .frame
        .point([0.0, 0.0, site.height_mm - fillet * r * (1.0 - taper) * 0.5 + 0.15])
        .unwrap_or(top_pt);
    let nudge_pt = site
        .frame
        .point([-r, 0.0, site.height_mm * 0.45])
        .unwrap_or(site.frame.origin);
    let drop_pt = site
        .frame
        .point([0.0, 0.0, -drop_mm])
        .unwrap_or(site.frame.origin);
    let taper_pt = site
        .frame
        .point([r * (1.0 + taper * 0.5), 0.0, -drop_mm])
        .unwrap_or(drop_pt);
    let rot_pt = site
        .frame
        .point([0.0, r + 0.35, -drop_mm * 0.5])
        .unwrap_or(site.frame.origin);

    let mut events = Vec::new();
    let specs: Vec<(&'static str, &str, [f64; 3], egui::Color32, bool)> = {
        let mut v = vec![
            ("dia", "Prong Diameter", dia_pt, egui::Color32::from_rgb(245, 118, 198), false),
            ("height", "Prong Height", top_pt, egui::Color32::from_rgb(245, 224, 72), false),
            ("fillet", "Fillet (%)", fillet_pt, egui::Color32::from_rgb(92, 212, 245), false),
            ("nudge", "Nudge (%)", nudge_pt, egui::Color32::from_rgb(176, 108, 245), true),
            ("drop", "Drop", drop_pt, egui::Color32::from_rgb(245, 152, 62), false),
            ("taper", "Taper (%)", taper_pt, egui::Color32::from_rgb(245, 152, 62), false),
            ("rotate", "Rotate (°)", rot_pt, egui::Color32::from_rgb(235, 240, 248), false),
        ];
        if allow_angle {
            let ang_pt = site
                .frame
                .point([0.0, -(r + 0.45), 0.0])
                .unwrap_or(site.frame.origin);
            v.push((
                "angle",
                "Angle along Girdle (°)",
                ang_pt,
                egui::Color32::from_rgb(210, 232, 255),
                false,
            ));
        }
        v
    };
    let mut targets=Vec::new();
    for (tag, tip, world, color, square) in specs {
        if small_prong && !matches!(tag,"dia"|"height") {continue;}
        let (axis,gain)=match tag {
            "dia"=>(site.frame.x,2.),
            "height"=>(site.frame.z,1.),
            "drop"=>(site.frame.z,-1.),
            "fillet"=>(site.frame.z,-2./(r*(1.-taper)).max(0.01)),
            "taper"=>(site.frame.x,2./r.max(0.01)),
            "nudge"=>(site.frame.x,-1./site.diameter_mm.max(0.01)),
            "rotate"=>(site.frame.x,-57.2958/(r+0.35)),
            _=>(site.frame.x,57.2958/(r+0.45)),
        };
        if let Some(delta) = draw_vch_handle(
            ui,
            painter,
            view,
            viewport,
            rect,
            world,
            axis,
            gain,
            &mut targets,
            (tag, group_id),
            tip,
            color,
            square,
        ) {
            events.push((tag, delta));
        }
    }
    events
}

impl MatrixApp {
    /// Update live hover preview when moving the cursor over the bound Prong on Surface target.
    pub(super) fn prongs_surface_hover_ui(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
    ) {
        if !self.controller.prong_surface_ready() && !self.controller.bead_surface_ready() {
            return;
        }
        if !response.hovered() {
            return;
        }
        let Some(pos) = ui.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let screen = [pos.x as f64, pos.y as f64];
        if let Ok(ray) = view.camera.visible_ray(screen, viewport) {
            if self.controller.bead_surface_ready() {let _=self.controller.bead_surface_pointer(ray,false);}
            else {self.controller.prong_surface_hover(ray);}
        }
    }

    /// Draw 3D wireframe previews and viewport HUD for active Prong Builder/Editor/OnSurface.
    pub(super) fn prongs_preview_ui(
        &self,
        ui: &egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(pending) = self.controller.settings_pending() else {
            return;
        };
        let Ok(projector) = view.camera.projector(viewport) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let identity = Transform::identity();
        let stroke = egui::Stroke::new(1.25, PRONG_WIRE);
        let active_stroke = egui::Stroke::new(1.65, PRONG_ACTIVE_WIRE);
        let hover_stroke = egui::Stroke::new(1.35, PRONG_HOVER_WIRE);

        match &pending.draft {
            SettingsDraft::Prongs {
                gem_ids,
                row,
                set,
                pick_gems,
                ..
            } => {
                for body in &set.bodies {
                    let edges = super::gem::gem_preview_edges(body);
                    for [a, b] in
                        super::gem::gem_preview_segments_with_edges(body, &identity, &projector, &edges)
                    {
                        painter.line_segment([a, b], stroke);
                    }
                }
                let hud = if *pick_gems && row.is_none() {
                    if gem_ids.is_empty() {
                        "Prong Builder: Pick one or more gems".to_owned()
                    } else {
                        format!("Prong Builder: {} gem picked (pick 2+ gems)", gem_ids.len())
                    }
                } else {
                    format!(
                        "Prong Builder · {} prongs · {:.2} mm³",
                        set.count(),
                        set.volume_mm3
                    )
                };
                draw_prong_hud(ui, rect, hud, PRONG_WIRE);
            }
            SettingsDraft::Editor {
                selected,
                active_index,
                preview_meshes,
                pick_prong,
                pick_gem,
                ..
            } => {
                for (idx, mesh) in preview_meshes.iter().enumerate() {
                    let edges = super::gem::gem_preview_edges(mesh);
                    let s = if idx == *active_index { active_stroke } else { stroke };
                    for [a, b] in
                        super::gem::gem_preview_segments_with_edges(mesh, &identity, &projector, &edges)
                    {
                        painter.line_segment([a, b], s);
                    }
                }
                let hud = if *pick_prong && selected.is_empty() {
                    "Prong Editor: Pick a prong in viewport".to_owned()
                } else if *pick_gem {
                    "Prong Editor: Pick a gem to Set Gem".to_owned()
                } else {
                    format!(
                        "Prong Editor · {} prong(s) · Active #{}",
                        preview_meshes.len(),
                        active_index + 1
                    )
                };
                draw_prong_hud(ui, rect, hud, PRONG_ACTIVE_WIRE);
            }
            SettingsDraft::ProngSurface {
                surface,
                placed,
                preview,
                pick_surface,
                params,
                ..
            } => {
                for (_, _, body) in placed {
                    let edges = super::gem::gem_preview_edges(body);
                    for [a, b] in
                        super::gem::gem_preview_segments_with_edges(body, &identity, &projector, &edges)
                    {
                        painter.line_segment([a, b], stroke);
                    }
                }
                if let Some((site, body)) = preview {
                    let edges = super::gem::gem_preview_edges(body);
                    for [a, b] in
                        super::gem::gem_preview_segments_with_edges(body, &identity, &projector, &edges)
                    {
                        painter.line_segment([a, b], hover_stroke);
                    }
                    if let Ok(Some(proj)) = view.camera.project(site.frame.origin, viewport) {
                        let p = egui::pos2(proj.screen[0] as f32, proj.screen[1] as f32);
                        if rect.contains(p) {
                            let tag_rect = egui::Rect::from_min_size(
                                p + egui::vec2(8.0, -16.0),
                                egui::vec2(38.0, 15.0),
                            );
                            painter.rect_filled(tag_rect, 2.0, egui::Color32::WHITE);
                            painter.text(
                                tag_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "OnSrf",
                                egui::FontId::proportional(10.0),
                                egui::Color32::BLACK,
                            );
                        }
                    }
                }
                let hud = if *pick_surface || surface.is_none() {
                    "Prong on Surface: Pick a surface in viewport".to_owned()
                } else {
                    format!(
                        "Prong on Surface · D={:.2} H={:.2} Drop={:.2} · {} placed",
                        params.diameter_mm,
                        params.height_mm,
                        params.drop_mm,
                        placed.len()
                    )
                };
                draw_prong_hud(ui, rect, hud, PRONG_HOVER_WIRE);
            }
            _ => {}
        }
    }

    /// 3D VCH handles for Prong Builder (large & small representative prongs) and Prong Editor.
    pub(super) fn prongs_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        if self.controller.prong_tool_active().is_none(){return;}
        let Some(pending) = self.controller.settings_pending().cloned() else {
            return;
        };
        let painter = ui.painter_at(rect);

        match &pending.draft {
            SettingsDraft::Prongs {
                row: Some(row),
                params,
                set,
                pick_gems: false,
                ..
            } if !set.sites.is_empty() => {
                let largest = row
                    .stones
                    .iter()
                    .map(|s| s.diameter_mm)
                    .fold(0.0_f64, f64::max);
                let smallest = row
                    .stones
                    .iter()
                    .map(|s| s.diameter_mm)
                    .fold(f64::INFINITY, f64::min);
                let tapered = (largest - smallest).abs() > 1.0e-4;

                let large_idx = set
                    .sites
                    .iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| {
                        a.diameter_mm
                            .partial_cmp(&b.diameter_mm)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                let large_events = draw_site_vch_handles(
                    ui,
                    &painter,
                    view,
                    viewport,
                    rect,
                    &set.sites[large_idx],
                    params.drop_mm,
                    params.fillet,
                    params.taper,
                    0,
                    false,
                    false,
                );
                let small_events = if tapered {
                    let small_idx = set
                        .sites
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            a.diameter_mm
                                .partial_cmp(&b.diameter_mm)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|(i, _)| i)
                        .unwrap_or(0);
                    if small_idx != large_idx {
                        draw_site_vch_handles(
                            ui,
                            &painter,
                            view,
                            viewport,
                            rect,
                            &set.sites[small_idx],
                            params.drop_mm,
                            params.fillet,
                            params.taper,
                            1,
                            false,
                            true,
                        )
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                };

                if !large_events.is_empty() || !small_events.is_empty() {
                    if let Some(live) = self.controller.settings_pending_mut()
                        && let SettingsDraft::Prongs { params, .. } = &mut live.draft
                    {
                        for (tag, delta) in large_events {
                            match tag {
                                "dia" => {
                                    params.large_diameter_mm =
                                        (params.large_diameter_mm + delta).clamp(0.1, 10.0);
                                    params.small_diameter_mm =
                                        params.small_diameter_mm.min(params.large_diameter_mm);
                                }
                                "height" => {
                                    params.large_height_mm =
                                        (params.large_height_mm + delta).clamp(0.1, 50.0);
                                }
                                "fillet" => {
                                    params.fillet = (params.fillet + delta).clamp(0.0, 1.0);
                                }
                                "nudge" => {
                                    params.nudge = (params.nudge + delta).clamp(0.0, 0.5);
                                }
                                "drop" => {
                                    params.drop_mm = (params.drop_mm + delta).clamp(0.0, 20.0);
                                }
                                "taper" => {
                                    params.taper = (params.taper + delta).clamp(-0.5, 0.5);
                                }
                                "rotate" => {
                                    params.rotate_deg =
                                        (params.rotate_deg + delta).clamp(-180.0, 180.0);
                                }
                                _ => {}
                            }
                        }
                        for (tag, delta) in small_events {
                            match tag {
                                "dia" => {
                                    params.small_diameter_mm = (params.small_diameter_mm + delta)
                                        .clamp(0.1, params.large_diameter_mm);
                                }
                                "height" => {
                                    params.small_height_mm =
                                        (params.small_height_mm + delta).clamp(0.1, 50.0);
                                }
                                _ => {}
                            }
                        }
                    }
                    self.update_prong_builder_preview();
                }
            }
            SettingsDraft::Editor {
                selected,
                active_index,
                edits,
                added,
                pick_prong: false,
                pick_gem: false,
                ..
            } => {
                let mut cur_params = None;
                let active_site = if let Some((_, payload)) = selected.get(*active_index) {
                    let slot_edit = edits.get(*active_index).cloned().unwrap_or_default();
                    let mut sites = [payload.site.clone()];
                    if !slot_edit.is_empty() {
                        let _ = lamynus_core::settings::prong::edit_prong(
                            &mut sites,
                            0,
                            &payload.params,
                            &slot_edit,
                        );
                    }
                    let mut merged_p = payload.params.clone();
                    slot_edit.apply_to_params(&mut merged_p);
                    cur_params = Some((slot_edit, merged_p));
                    Some(sites.into_iter().next().unwrap())
                } else {
                    added
                        .get(active_index.saturating_sub(selected.len()))
                        .map(|(s, p)| {
                            cur_params = Some((ProngEdit::default(), p.clone()));
                            s.clone()
                        })
                };
                if let (Some(site), Some((slot_edit, base_params))) = (active_site, cur_params) {
                    let drop_val = slot_edit.drop_mm.unwrap_or(base_params.drop_mm);
                    let fillet_val = slot_edit.fillet.unwrap_or(base_params.fillet);
                    let taper_val = slot_edit.taper.unwrap_or(base_params.taper);
                    let allow_angle = matches!(site.kind, ProngSiteKind::Gem { .. });
                    let events = draw_site_vch_handles(
                        ui,
                        &painter,
                        view,
                        viewport,
                        rect,
                        &site,
                        drop_val,
                        fillet_val,
                        taper_val,
                        *active_index,
                        allow_angle,
                        false,
                    );
                    if !events.is_empty() {
                        if let Some(live) = self.controller.settings_pending_mut()
                            && let SettingsDraft::Editor {
                                selected,
                                active_index,
                                edits,
                                added,
                                ..
                            } = &mut live.draft
                        {
                            let cur_dia = slot_edit.diameter_mm.unwrap_or(site.diameter_mm);
                            let cur_ht = slot_edit.height_mm.unwrap_or(site.height_mm);
                            let cur_drop = slot_edit.drop_mm.unwrap_or(base_params.drop_mm);
                            let cur_fillet = slot_edit.fillet.unwrap_or(base_params.fillet);
                            let cur_nudge = slot_edit.nudge.unwrap_or(base_params.nudge);
                            let cur_taper = slot_edit.taper.unwrap_or(base_params.taper);
                            let cur_rot = slot_edit.rotate_deg.unwrap_or(base_params.rotate_deg);
                            let cur_ang = slot_edit.angle_deg.or(site.angle_deg).unwrap_or(0.0);

                            for (tag, delta) in events {
                                if let Some(ed) = edits.get_mut(*active_index) {
                                    match tag {
                                        "dia" => ed.diameter_mm = Some((cur_dia + delta).clamp(0.1, 10.0)),
                                        "height" => ed.height_mm = Some((cur_ht + delta).clamp(0.1, 50.0)),
                                        "fillet" => ed.fillet = Some((cur_fillet + delta).clamp(0.0, 1.0)),
                                        "nudge" => ed.nudge = Some((cur_nudge + delta).clamp(0.0, 0.5)),
                                        "drop" => ed.drop_mm = Some((cur_drop + delta).clamp(0.0, 20.0)),
                                        "taper" => ed.taper = Some((cur_taper + delta).clamp(-0.5, 0.5)),
                                        "rotate" => ed.rotate_deg = Some((cur_rot + delta).clamp(-180.0, 180.0)),
                                        "angle" if allow_angle => {
                                            ed.angle_deg = Some((cur_ang + delta).clamp(-360.0, 360.0));
                                        }
                                        _ => {}
                                    }
                                } else if let Some((s, p)) =
                                    added.get_mut(active_index.saturating_sub(selected.len()))
                                {
                                    let mut one = ProngEdit::default();
                                    match tag {
                                        "dia" => s.diameter_mm = (s.diameter_mm + delta).clamp(0.1, 10.0),
                                        "height" => s.height_mm = (s.height_mm + delta).clamp(0.1, 50.0),
                                        "fillet" => p.fillet = (p.fillet + delta).clamp(0.0, 1.0),
                                        "nudge" => one.nudge = Some((p.nudge + delta).clamp(0.0, 0.5)),
                                        "drop" => p.drop_mm = (p.drop_mm + delta).clamp(0.0, 20.0),
                                        "taper" => p.taper = (p.taper + delta).clamp(-0.5, 0.5),
                                        "rotate" => p.rotate_deg = (p.rotate_deg + delta).clamp(-180.0, 180.0),
                                        "angle" if allow_angle => {
                                            one.angle_deg = Some((cur_ang + delta).clamp(-360.0, 360.0));
                                        }
                                        _ => {}
                                    }
                                    if !one.is_empty() {
                                        let mut sites = [s.clone()];
                                        if lamynus_core::settings::prong::edit_prong(&mut sites, 0, p, &one).is_ok() {
                                            *s = sites.into_iter().next().unwrap();
                                            one.apply_to_params(p);
                                        }
                                    }
                                }
                            }
                        }
                        let _ = self.controller.prong_recompute();
                    }
                }
            }
            _ => {}
        }
    }

    // Refresh Info without moving keyboard focus from the field being edited.
    fn update_prong_builder_preview(&mut self) {
        match self.controller.prong_recompute() {
            Ok(()) => {
                if let Some(pending) = self.controller.settings_pending() {
                    self.status.info(&pending.message);
                }
            }
            Err(error) => {
                self.status.error(&error.to_string());
            }
        }
    }

    /// Floating panel UI for Prong Builder, Prong Editor, and Prong on Surface.
    pub(super) fn prongs_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = self.controller.settings_pending().cloned() else {
            return;
        };
        let style_name_key = egui::Id::new("prong_style_save_name");
        let mut save_name = ui
            .ctx()
            .data(|d| d.get_temp::<String>(style_name_key))
            .unwrap_or_default();

        match snapshot.draft {
            SettingsDraft::Prongs {
                gem_ids,
                row,
                mut params,
                set,
                mut closed,
                mut blend_taper,
                mut pick_gems,
                style_name,
                ..
            } => {
                let mut dirty = false;
                let mut do_load = false;
                let mut do_reset = false;
                let mut do_apply = false;
                let mut do_cancel = false;
                let mut apply_style: Option<String> = None;
                let mut save_style: Option<String> = None;
                let mut chose_mode = false;

                // A fresh vertical layout lets the cursor advance past the host's
                // fixed viewport height without folding the footer over the fields.
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width().min(ui.clip_rect().width()));
                    ui.horizontal(|ui| {
                        ui.strong("Prong Builder");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let stone_n = row.as_ref().map_or(gem_ids.len(), |r| r.len());
                            ui.label(format!("{stone_n} gem(s) · {} prong(s)", set.count()));
                        });
                    });
                    ui.separator();

                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Load Gems").clicked() {
                            do_load = true;
                        }
                        if ui
                            .selectable_label(pick_gems, if pick_gems { "Picking Gems…" } else { "Pick Gems" })
                            .clicked()
                        {
                            pick_gems = !pick_gems;
                        }
                        if ui.checkbox(&mut closed, "Closed").changed() {
                            dirty = true;
                        }
                    });
                    ui.separator();

                    let mut family = params.mode.family();
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Prong Mode");
                        for (label, mode) in [
                            ("Gem Flow", ProngMode::GEM_FLOW_DEFAULT),
                            ("Gem North", ProngMode::GEM_NORTH_DEFAULT),
                        ] {
                            if ui.selectable_label(family == mode.family(), label).clicked() {
                                chose_mode = true;
                                if family != mode.family() {
                                    family = mode.family();
                                    params.mode = mode;
                                    dirty = true;
                                }
                            }
                        }
                    });
                    ui.small(format!("MODE - {}", params.mode.name()));
                    let modes = if family == ProngFamily::GemFlow {
                        ProngMode::gem_flow_presets()
                    } else {
                        ProngMode::gem_north_presets()
                    };
                    // A fixed seven-column grid pushes the dimension editors out
                    // of the scroll clip on the standard and narrow tool panels.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(3., 3.);
                        for m in modes {
                            if draw_mode_tile(ui, m, params.mode == m) {
                                chose_mode = true;
                                dirty |= params.mode != m;
                                params.mode = m;
                            }
                        }
                    });
                    ui.separator();

                    // Keep the controls and footer in the same scrolling column.
                    ui.label(egui::RichText::new("Editing Dimensions").strong().small());
                    if drag_row(
                        ui,
                        "Large Prong Diameter",
                        &mut params.large_diameter_mm,
                        0.05..=10.0,
                        0.02,
                        " mm",
                        2,
                    ) {
                        params.small_diameter_mm =
                            params.small_diameter_mm.min(params.large_diameter_mm);
                        dirty = true;
                    }
                    dirty |= drag_row(
                        ui,
                        "Small Prong Diameter",
                        &mut params.small_diameter_mm,
                        0.05..=params.large_diameter_mm,
                        0.02,
                        " mm",
                        2,
                    );
                    dirty |= drag_row(
                        ui,
                        "Large Prong Height",
                        &mut params.large_height_mm,
                        0.1..=50.0,
                        0.02,
                        " mm",
                        2,
                    );
                    dirty |= drag_row(
                        ui,
                        "Small Prong Height",
                        &mut params.small_height_mm,
                        0.1..=50.0,
                        0.02,
                        " mm",
                        2,
                    );
                    dirty |= drag_row(ui, "Drop", &mut params.drop_mm, 0.0..=20.0, 0.02, " mm", 2);
                    dirty |= percent_row(ui, "Nudge", &mut params.nudge, 0.0..=50.0);
                    dirty |= percent_row(ui, "Fillet", &mut params.fillet, 0.0..=100.0);
                    dirty |= percent_row(ui, "Taper", &mut params.taper, -50.0..=50.0);
                    dirty |= drag_row(
                        ui,
                        "Rotate",
                        &mut params.rotate_deg,
                        -180.0..=180.0,
                        0.5,
                        "°",
                        1,
                    );
                    ui.separator();
                    ui.label(egui::RichText::new("Options").strong().small());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("End Prong Layout");
                        egui::ComboBox::from_id_salt("prong_end_layout")
                            .selected_text(params.end_mode.name())
                            .show_ui(ui, |ui| {
                                for end in [
                                    EndMode::FollowMode,
                                    EndMode::None,
                                    EndMode::One,
                                    EndMode::Two,
                                    EndMode::Left,
                                    EndMode::Right,
                                ] {
                                    if ui
                                        .selectable_label(params.end_mode == end, end.name())
                                        .clicked()
                                    {
                                        params.end_mode = end;
                                        dirty = true;
                                    }
                                }
                            });
                    });
                    ui.horizontal_wrapped(|ui| {
                        let mut auto_spacing = params.spacing_mm.is_none();
                        if ui.checkbox(&mut auto_spacing, "Auto Spacing").changed() {
                            params.spacing_mm = if auto_spacing { None } else { Some(1.0) };
                            dirty = true;
                        }
                        if let Some(sp) = &mut params.spacing_mm {
                            dirty |= ui
                                .add(
                                    egui::DragValue::new(sp)
                                        .range(0.05..=50.0)
                                        .speed(0.05)
                                        .suffix(" mm")
                                        .max_decimals(2),
                                )
                                .changed();
                        }
                    });
                    dirty |= ui.checkbox(&mut blend_taper, "Blend Tapered Row").changed();

                    let styles = self.controller.prong_styles().to_vec();
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Styles");
                        egui::ComboBox::from_id_salt("prong_builder_styles")
                            .selected_text(&style_name)
                            .show_ui(ui, |ui| {
                                for s in &styles {
                                    if ui
                                        .selectable_label(style_name == s.name, &s.name)
                                        .clicked()
                                    {
                                        apply_style = Some(s.name.clone());
                                    }
                                }
                            });
                        if ui.button("Reset").clicked() {
                            do_reset = true;
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut save_name)
                                .desired_width(130.0)
                                .hint_text("Style name…"),
                        );
                        if ui
                            .add_enabled(!save_name.trim().is_empty(), egui::Button::new("Save Style"))
                            .clicked()
                        {
                            save_style = Some(save_name.clone());
                        }
                    });

                    ui.separator();
                    if row.is_some() {
                        ui.small(format!(
                            "{} prongs · {:.3} mm³ · min H {:.2} mm",
                            set.count(),
                            set.volume_mm3,
                            set.min_height_mm
                        ));
                    } else {
                        ui.small("Pick gems in the viewport or click Load Gems.");
                    }
                    ui.horizontal_wrapped(|ui| {
                        do_apply = ui
                            .add_enabled(row.is_some() && !set.sites.is_empty(), super::theme::primary_button("Apply"))
                            .clicked();
                        do_cancel = ui.button("Cancel").clicked();
                    });
                });

                ui.ctx().data_mut(|d| d.insert_temp(style_name_key, save_name));
                if do_cancel {
                    self.controller.prong_cancel();
                    return;
                }
                if do_load {
                    let res = self.controller.prong_load_selected();
                    self.feedback(res);
                    return;
                }
                if do_reset {
                    let res = self.controller.prong_reset();
                    self.feedback(res);
                    return;
                }
                if let Some(name) = save_style {
                    let res = self.controller.prong_save_style(&name);
                    if res.is_ok() {
                        ui.ctx().data_mut(|d| d.insert_temp(style_name_key, String::new()));
                    }
                    self.feedback(res);
                    return;
                }
                if let Some(name) = apply_style {
                    let res = self.controller.prong_apply_style(&name);
                    self.feedback(res);
                    return;
                }
                if let Some(live) = self.controller.settings_pending_mut()
                    && let SettingsDraft::Prongs {
                        params: p,
                        closed: c,
                        blend_taper: b,
                        pick_gems: pg,
                        auto_mode,
                        ..
                    } = &mut live.draft
                {
                    if chose_mode {
                        *auto_mode = false;
                    }
                    *p = params;
                    *c = closed;
                    *b = blend_taper;
                    *pg = pick_gems;
                }
                if dirty {
                    self.update_prong_builder_preview();
                }
                if do_apply {
                    let res = self.controller.prong_apply();
                    self.feedback(res);
                }
            }
            SettingsDraft::Editor {
                selected,
                mut active_index,
                mut edits,
                params: _,
                mut added,
                preview_meshes,
                site_dirty,
                mut pick_prong,
                mut pick_gem,
            } => {
                let total = selected.len() + added.len();
                let mut dirty = false;
                let mut do_add = false;
                let mut do_reset = false;
                let mut do_apply = false;
                let mut do_cancel = false;

                ui.horizontal(|ui| {
                    ui.strong("Prong Editor");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{total} prong(s)"));
                    });
                });
                ui.separator();

                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(pick_prong, if pick_prong { "Picking Prong…" } else { "Edit Prong" })
                        .clicked()
                    {
                        pick_prong = !pick_prong;
                        if pick_prong {
                            pick_gem = false;
                        }
                    }
                    if ui.add_enabled(total > 0, egui::Button::new("Add Prong")).clicked() {
                        do_add = true;
                    }
                    if ui
                        .add_enabled_ui(total > 0, |ui| {
                            ui.selectable_label(
                                pick_gem,
                                if pick_gem { "Picking Gem…" } else { "Set Gem" },
                            )
                        })
                        .inner
                        .clicked()
                    {
                        pick_gem = !pick_gem;
                        if pick_gem {
                            pick_prong = false;
                        }
                    }
                    if ui.button("Reset").clicked() {
                        do_reset = true;
                    }
                });

                if total > 1 {
                    ui.horizontal(|ui| {
                        ui.label("Active Prong");
                        egui::ComboBox::from_id_salt("prong_editor_active")
                            .selected_text(format!("Prong {}", active_index + 1))
                            .show_ui(ui, |ui| {
                                for idx in 0..total {
                                    let kind = if idx < selected.len() { "Selected" } else { "Added" };
                                    if ui
                                        .selectable_label(
                                            active_index == idx,
                                            format!("Prong {} ({kind})", idx + 1),
                                        )
                                        .clicked()
                                    {
                                        active_index = idx;
                                    }
                                }
                            });
                    });
                }
                ui.separator();

                let slot_edit = edits.get(active_index).cloned().unwrap_or_default();
                if let Some((base_site, base_params)) = selected
                    .get(active_index)
                    .map(|(_, p)| (&p.site, &p.params))
                    .or_else(|| {
                        added
                            .get(active_index.saturating_sub(selected.len()))
                            .map(|(s, p)| (s, p))
                    })
                {
                    let mut dia = slot_edit.diameter_mm.unwrap_or(base_site.diameter_mm);
                    let mut ht = slot_edit.height_mm.unwrap_or(base_site.height_mm);
                    let mut drop = slot_edit.drop_mm.unwrap_or(base_params.drop_mm);
                    let mut nudge = slot_edit.nudge.unwrap_or(base_params.nudge);
                    let mut fillet = slot_edit.fillet.unwrap_or(base_params.fillet);
                    let mut taper = slot_edit.taper.unwrap_or(base_params.taper);
                    let mut rot = slot_edit.rotate_deg.unwrap_or(base_params.rotate_deg);
                    let can_angle = matches!(base_site.kind, ProngSiteKind::Gem { .. });
                    let mut ang = slot_edit.angle_deg.or(base_site.angle_deg).unwrap_or(0.0);
                    let mut pending_edit = ProngEdit::default();

                    egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Editing Dimensions").strong().small());
                        if drag_row(ui, "Prong Diameter", &mut dia, 0.05..=10.0, 0.02, " mm", 2) {
                            pending_edit.diameter_mm = Some(dia);
                            dirty = true;
                        }
                        if drag_row(ui, "Height", &mut ht, 0.1..=50.0, 0.02, " mm", 2) {
                            pending_edit.height_mm = Some(ht);
                            dirty = true;
                        }
                        if drag_row(ui, "Drop", &mut drop, 0.0..=20.0, 0.02, " mm", 2) {
                            pending_edit.drop_mm = Some(drop);
                            dirty = true;
                        }
                        if percent_row(ui, "Nudge", &mut nudge, 0.0..=50.0) {
                            pending_edit.nudge = Some(nudge);
                            dirty = true;
                        }
                        if percent_row(ui, "Fillet", &mut fillet, 0.0..=100.0) {
                            pending_edit.fillet = Some(fillet);
                            dirty = true;
                        }
                        if percent_row(ui, "Taper", &mut taper, -50.0..=50.0) {
                            pending_edit.taper = Some(taper);
                            dirty = true;
                        }
                        if drag_row(ui, "Rotate", &mut rot, -180.0..=180.0, 0.5, "°", 1) {
                            pending_edit.rotate_deg = Some(rot);
                            dirty = true;
                        }
                        ui.add_enabled_ui(can_angle, |ui| {
                            if drag_row(ui, "Angle", &mut ang, -360.0..=360.0, 1.0, "°", 1) {
                                pending_edit.angle_deg = Some(ang);
                                dirty = true;
                            }
                        });
                    });
                    if !pending_edit.is_empty() {
                        if let Some(target_edit) = edits.get_mut(active_index) {
                            if let Some(v) = pending_edit.diameter_mm { target_edit.diameter_mm = Some(v); }
                            if let Some(v) = pending_edit.height_mm { target_edit.height_mm = Some(v); }
                            if let Some(v) = pending_edit.drop_mm { target_edit.drop_mm = Some(v); }
                            if let Some(v) = pending_edit.nudge { target_edit.nudge = Some(v); }
                            if let Some(v) = pending_edit.fillet { target_edit.fillet = Some(v); }
                            if let Some(v) = pending_edit.taper { target_edit.taper = Some(v); }
                            if let Some(v) = pending_edit.rotate_deg { target_edit.rotate_deg = Some(v); }
                            if let Some(v) = pending_edit.angle_deg { target_edit.angle_deg = Some(v); }
                        } else if let Some((s, p)) = added.get_mut(active_index.saturating_sub(selected.len())) {
                            let mut sites = [s.clone()];
                            if lamynus_core::settings::prong::edit_prong(&mut sites, 0, p, &pending_edit).is_ok() {
                                *s = sites.into_iter().next().unwrap();
                                pending_edit.apply_to_params(p);
                            }
                        }
                    }
                } else {
                    ui.small("Click a prong in the viewport to begin editing.");
                }

                ui.separator();
                let has_changes = !edits.iter().all(ProngEdit::is_empty) || site_dirty || !added.is_empty();
                let _ = preview_meshes.len();
                ui.horizontal(|ui| {
                    do_apply = ui
                        .add_enabled(total > 0 && has_changes, super::theme::primary_button("Apply"))
                        .clicked();
                    do_cancel = ui.button("Cancel").clicked();
                });

                if do_cancel {
                    self.controller.prong_cancel();
                    return;
                }
                if do_reset {
                    let res = self.controller.prong_reset();
                    self.feedback(res);
                    return;
                }
                if do_add {
                    let res = self.controller.prong_editor_add_prong();
                    self.feedback(res);
                    return;
                }
                if let Some(live) = self.controller.settings_pending_mut()
                    && let SettingsDraft::Editor {
                        active_index: ai,
                        edits: eds,
                        added: ads,
                        pick_prong: pp,
                        pick_gem: pg,
                        ..
                    } = &mut live.draft
                {
                    *ai = active_index;
                    *eds = edits;
                    *ads = added;
                    *pp = pick_prong;
                    *pg = pick_gem;
                }
                if dirty {
                    let _ = self.controller.prong_recompute();
                }
                if do_apply {
                    let res = self.controller.prong_apply();
                    self.feedback(res);
                }
            }
            SettingsDraft::ProngSurface {
                surface,
                mut params,
                placed,
                mut pick_surface,
                style_name,
                ..
            } => {
                let mut dirty = false;
                let mut do_load = false;
                let mut do_undo = false;
                let mut do_keys = false;
                let mut do_reset = false;
                let mut do_apply = false;
                let mut do_cancel = false;
                let mut apply_style: Option<String> = None;
                let mut save_style: Option<String> = None;

                ui.horizontal(|ui| {
                    ui.strong("Prong on Surface");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{} placed", placed.len()));
                    });
                });
                ui.separator();

                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            pick_surface,
                            if pick_surface { "Picking Srf…" } else { "Start" },
                        )
                        .clicked()
                    {
                        pick_surface = !pick_surface;
                    }
                    if ui.button("Use Sel Srf").clicked() {
                        do_load = true;
                    }
                    if ui.checkbox(&mut params.flip, "Flip").changed() {
                        dirty = true;
                    }
                    if ui
                        .add_enabled(!placed.is_empty(), egui::Button::new("Undo Last"))
                        .clicked()
                    {
                        do_undo = true;
                    }
                });
                ui.separator();

                egui::ScrollArea::vertical().max_height(245.0).show(ui, |ui| {
                    ui.label(egui::RichText::new("Editing Dimensions").strong().small());
                    dirty |= drag_row(
                        ui,
                        "Prong Diameter [Q/E]",
                        &mut params.diameter_mm,
                        0.05..=10.0,
                        0.05,
                        " mm",
                        2,
                    );
                    dirty |= drag_row(
                        ui,
                        "Drop [W/S]",
                        &mut params.drop_mm,
                        -50.0..=50.0,
                        0.05,
                        " mm",
                        2,
                    );
                    dirty |= drag_row(
                        ui,
                        "Height [A/D]",
                        &mut params.height_mm,
                        0.1..=50.0,
                        0.05,
                        " mm",
                        2,
                    );
                    dirty |= percent_row(ui, "Fillet [Z/X]", &mut params.fillet, 0.0..=100.0);
                    dirty |= percent_row(ui, "Taper [F/V]", &mut params.taper, -50.0..=50.0);
                    dirty |= drag_row(
                        ui,
                        "Rotate",
                        &mut params.rotate_deg,
                        -180.0..=180.0,
                        0.5,
                        "°",
                        1,
                    );

                    ui.separator();
                    let styles = self.controller.prong_styles().to_vec();
                    ui.horizontal(|ui| {
                        ui.label("Styles");
                        egui::ComboBox::from_id_salt("prong_surface_styles")
                            .selected_text(&style_name)
                            .show_ui(ui, |ui| {
                                for s in &styles {
                                    if ui
                                        .selectable_label(style_name == s.name, &s.name)
                                        .clicked()
                                    {
                                        apply_style = Some(s.name.clone());
                                    }
                                }
                            });
                        if ui.button("Keys").clicked() {
                            do_keys = true;
                        }
                        if ui.button("Reset").clicked() {
                            do_reset = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut save_name)
                                .desired_width(130.0)
                                .hint_text("Style name…"),
                        );
                        if ui
                            .add_enabled(!save_name.trim().is_empty(), egui::Button::new("Save Style"))
                            .clicked()
                        {
                            save_style = Some(save_name.clone());
                        }
                    });
                });

                ui.separator();
                if surface.is_some() {
                    ui.small("Click on the surface to place prongs. Press Enter or Done when finished.");
                } else {
                    ui.small("Select a surface in the viewport to place prongs.");
                }
                ui.horizontal(|ui| {
                    let label = if placed.is_empty() { "Apply" } else { "Done" };
                    do_apply = ui
                        .add_enabled(surface.is_some(), super::theme::primary_button(label))
                        .clicked();
                    do_cancel = ui.button("Cancel").clicked();
                });

                ui.ctx().data_mut(|d| d.insert_temp(style_name_key, save_name));
                if do_cancel {
                    self.controller.prong_cancel();
                    return;
                }
                if do_load {
                    let res = self.controller.prong_load_selected();
                    self.feedback(res);
                    return;
                }
                if do_undo {
                    self.controller.prong_surface_undo_last();
                    return;
                }
                if do_keys {
                    let _ = self.controller.submit("Keys");
                    return;
                }
                if do_reset {
                    let res = self.controller.prong_reset();
                    self.feedback(res);
                    return;
                }
                if let Some(name) = save_style {
                    let res = self.controller.prong_save_style(&name);
                    if res.is_ok() {
                        ui.ctx().data_mut(|d| d.insert_temp(style_name_key, String::new()));
                    }
                    self.feedback(res);
                    return;
                }
                if let Some(name) = apply_style {
                    let res = self.controller.prong_apply_style(&name);
                    self.feedback(res);
                    return;
                }
                if let Some(live) = self.controller.settings_pending_mut()
                    && let SettingsDraft::ProngSurface {
                        params: p,
                        pick_surface: ps,
                        ..
                    } = &mut live.draft
                {
                    *p = params;
                    *ps = pick_surface;
                }
                if dirty {
                    let _ = self.controller.prong_recompute();
                }
                if do_apply {
                    let res = self.controller.prong_apply();
                    self.feedback(res);
                }
            }
            _ => {}
        }
    }
}
