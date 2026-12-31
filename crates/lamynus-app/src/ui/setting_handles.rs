// SPDX-License-Identifier: LGPL-2.1-or-later
use super::MatrixApp;
use crate::session::{head_commands::HeadDraft, settings_commands::SettingsDraft};
use eframe::egui::{self, Color32, Pos2};
use lamynus_addon_abi::session::{Vec3, add, cross, scale, unit};
use lamynus_core::curve_ops;
use lamynus_core::{
    geometry::{Mesh, Transform},
    settings::{
        bezel::BezelMode,
        head::{GemGirdle, HeadElement, HeadLevel, HeadMode, ProfileKind, ProfileLibrary},
    },
};
use lamynus_scene::{camera::Viewport, workspace::ViewState};

const GOLD: Color32 = Color32::from_rgb(248, 210, 78);
const ORANGE: Color32 = Color32::from_rgb(250, 148, 65);
const RED: Color32 = Color32::from_rgb(242, 92, 83);
const BLUE: Color32 = Color32::from_rgb(97, 166, 255);
const VIOLET: Color32 = Color32::from_rgb(196, 127, 245);

fn offset(p: Vec3, axis: Vec3, distance: f64) -> Vec3 {
    add(p, scale(axis, distance))
}

struct Handles<'a> {
    ui: &'a mut egui::Ui,
    view: &'a ViewState,
    vp: Viewport,
    rect: egui::Rect,
    cmd: Option<String>,
    targets: Vec<egui::Rect>,
}

impl Handles<'_> {
    fn settings(&mut self, draft: &SettingsDraft, limits: &lamynus_core::budget::Limits) {
        match draft {
            SettingsDraft::SurfaceBead {
                placed,
                hover,
                guide,
                ..
            } => {
                if let Some(path) = guide {
                    self.path(&path.points, path.closed);
                }
                for b in placed.iter().chain(hover.iter()) {
                    if let Ok(mesh) = lamynus_core::settings::sphere(b.frame.origin, b.diameter_mm, 12)
                    {
                        self.wire(&mesh);
                    }
                }
            }
            SettingsDraft::Border {
                row,
                params,
                border,
            } => {
                self.path(&border.left_points, border.closed);
                self.path(&border.right_points, border.closed);
                let i = row.len() / 2;
                let (Ok(side), Ok(z), Ok(stone)) = (row.side_at(i), row.normal_at(i), row.stone(i))
                else {
                    return;
                };
                let center = offset(stone.center, z, params.v_offset_mm);
                let r = stone.radius_mm() + params.side_offset_mm;
                self.arrow(
                    "offset",
                    "Side Offset",
                    offset(center, side, r),
                    side,
                    params.side_offset_mm,
                    1.,
                    GOLD,
                );
                self.arrow(
                    "voffset",
                    "V Offset",
                    offset(center, side, -r),
                    z,
                    params.v_offset_mm,
                    1.,
                    ORANGE,
                );
                if !border.closed
                    && let Some(&p) = border.left_points.last()
                    && let Ok(t) = row.tangent_at(row.len() - 1)
                {
                    self.arrow(
                        "endoffset",
                        "End Offset",
                        p,
                        t,
                        params.end_offset_mm,
                        1.,
                        ORANGE,
                    );
                }
            }
            SettingsDraft::Beads {
                curve,
                params,
                row,
                model,
            } => {
                let (Some(first), Some(last)) = (row.beads.first(), row.beads.last()) else {
                    return;
                };
                for bead in &row.beads {
                    if let Ok(Some(mesh)) = model.preview(bead) {
                        self.wire(&mesh);
                        continue;
                    }
                    let circle = |a, b| {
                        (0..24)
                            .map(|i| {
                                let (s, c) = (std::f64::consts::TAU * i as f64 / 24.).sin_cos();
                                offset(
                                    offset(bead.center, a, bead.diameter_mm * c / 2.),
                                    b,
                                    bead.diameter_mm * s / 2.,
                                )
                            })
                            .collect::<Vec<_>>()
                    };
                    self.path(&circle(bead.frame.x, bead.frame.y), true);
                    self.path(&circle(bead.frame.x, bead.frame.z), true);
                }
                let total = row.span_length_mm / (params.end_fraction - params.start_fraction);
                for (key, label, frac, b, sign) in [
                    ("start", "Start", params.start_fraction, first, -1.),
                    ("end", "End", params.end_fraction, last, 1.),
                ] {
                    if let Ok(t) = curve_ops::tangent_at(curve, b.fraction, limits) {
                        self.arrow(
                            key,
                            label,
                            b.center,
                            scale(t, sign),
                            frac,
                            sign / total,
                            GOLD,
                        );
                    }
                }
                let middle = &row.beads[row.beads.len() / 2];
                if let Ok(t) = curve_ops::tangent_at(curve, middle.fraction, limits) {
                    self.arrow(
                        if params.gap_spacing { "gap" } else { "spacing" },
                        "Spacing",
                        middle.center,
                        t,
                        params.spacing_mm,
                        1.,
                        VIOLET,
                    );
                }
                self.arrow(
                    "zoffset",
                    "Z Offset",
                    middle.center,
                    middle.frame.z,
                    params.z_offset_mm,
                    1.,
                    RED,
                );
                self.arrow(
                    "roll",
                    "Roll",
                    offset(middle.center, middle.frame.x, middle.diameter_mm / 2.),
                    middle.frame.y,
                    params.roll_deg,
                    114.5916 / middle.diameter_mm,
                    Color32::WHITE,
                );
                self.arrow(
                    "size",
                    "Start Size",
                    first.center,
                    first.frame.y,
                    params.start_size_mm,
                    2.,
                    BLUE,
                );
                if params.taper_gems {
                    self.arrow(
                        "endsize",
                        "End Size",
                        last.center,
                        last.frame.z,
                        params.end_size_mm,
                        2.,
                        BLUE,
                    );
                }
            }
            SettingsDraft::Metal {
                row,
                params,
                piece,
                level,
                ..
            } => {
                for body in &piece.bodies {
                    self.wire(body);
                }
                if (1..=7).contains(level) {
                    let ring = piece.section_vertices;
                    for (wall, body) in piece.bodies.iter().enumerate() {
                        let count =
                            (body.vertices.len() - if piece.closed_row { 0 } else { 2 }) / ring;
                        let section = (count / 2) * ring;
                        let side_sign = if wall == 0 { 1. } else { -1. };
                        let middle = row.len() / 2;
                        let (Ok(side), Ok(z)) = (row.side_at(middle), row.normal_at(middle)) else {
                            continue;
                        };
                        if *level <= 2 {
                            if wall > 0 {
                                continue;
                            }
                            let axis = usize::from(*level == 1);
                            for k in 0..ring {
                                self.arrow(
                                    &format!("profile.{k}.{axis}"),
                                    "Profile corner",
                                    body.vertices[section + k],
                                    if axis == 1 { z } else { side },
                                    params.profile_edits[k][axis],
                                    1.,
                                    if k % 3 == 0 { RED } else { ORANGE },
                                );
                            }
                        } else if !piece.closed_row {
                            for end in 0..=usize::from(!params.mirror_ends) {
                                let index = if end == 0 { 0 } else { row.len() - 1 };
                                let (Ok(side), Ok(z), Ok(t)) = (
                                    row.side_at(index),
                                    row.normal_at(index),
                                    row.tangent_at(index),
                                ) else {
                                    continue;
                                };
                                let axes = [
                                    scale(side, side_sign),
                                    z,
                                    scale(t, if end == 0 { -1. } else { 1. }),
                                ];
                                for k in 0..ring {
                                    if (*level == 4 && k != 0)
                                        || (*level == 5 && k % 2 != 0)
                                        || (*level == 6 && k > 1)
                                    {
                                        continue;
                                    }
                                    let tip = body.vertices
                                        [(if end == 0 { 0 } else { count - 1 }) * ring + k];
                                    for (a, dir) in axes
                                        .into_iter()
                                        .enumerate()
                                        .take(if *level == 3 { 1 } else { 3 })
                                    {
                                        self.arrow(
                                            &format!("end.{end}.{wall}.{k}.{a}"),
                                            "End corner",
                                            tip,
                                            dir,
                                            params.end_edits[end][wall][k][a],
                                            1.,
                                            [RED, ORANGE, VIOLET][a],
                                        );
                                    }
                                }
                            }
                        }
                    }
                    return;
                }
                let i = row.len() / 2;
                let (Ok(side), Ok(z), Ok(stone)) = (row.side_at(i), row.normal_at(i), row.stone(i))
                else {
                    return;
                };
                let inside = offset(stone.center, side, stone.radius_mm() + params.gem_offset_mm);
                let inside = offset(inside, z, -params.profile_offset_mm);
                let outside = offset(inside, side, params.wall_mm);
                if *level == 8 {
                    self.arrow(
                        "profileoffset",
                        "Profile Offset",
                        offset(stone.center, side, -stone.radius_mm()),
                        scale(z, -1.),
                        params.profile_offset_mm,
                        1.,
                        GOLD,
                    );
                    self.arrow(
                        "offset",
                        "Gem Offset",
                        inside,
                        side,
                        params.gem_offset_mm,
                        1.,
                        GOLD,
                    );
                }
                if *level == 0 {
                    self.arrow(
                        "wall",
                        "Wall Thickness",
                        outside,
                        side,
                        params.wall_mm,
                        1.,
                        ORANGE,
                    );
                    self.arrow(
                        "height",
                        "Height",
                        offset(outside, z, params.height_mm),
                        z,
                        params.height_mm,
                        1.,
                        RED,
                    );
                    self.arrow(
                        "depth",
                        "Depth",
                        offset(outside, z, -params.depth_mm),
                        scale(z, -1.),
                        params.depth_mm,
                        1.,
                        RED,
                    );
                }
                if !row.is_closed()
                    && let Ok(end) = row.stone(0)
                    && let Ok(t) = row.tangent_at(0)
                {
                    let cap = offset(end.center, t, -params.gem_end_offset_mm);
                    if *level == 8 {
                        self.arrow(
                            "endoffset",
                            "End Offset",
                            cap,
                            scale(t, -1.),
                            params.gem_end_offset_mm,
                            1.,
                            GOLD,
                        );
                    }
                    use lamynus_core::settings::metal_piece::MetalPieceMode;
                    if *level == 0
                        && matches!(
                            params.mode,
                            MetalPieceMode::RoundCorners | MetalPieceMode::PinchedEnds
                        )
                    {
                        self.arrow(
                            "endwidth",
                            "Profile End Width",
                            offset(cap, side, end.radius_mm()),
                            side,
                            params.profile_end_width_mm,
                            1.,
                            ORANGE,
                        );
                    }
                    if *level == 9 && params.mode == MetalPieceMode::RoundCorners {
                        self.arrow(
                            "endcurvature",
                            "End Curvature",
                            offset(cap, side, -end.radius_mm()),
                            scale(t, -1.),
                            params.end_curvature_mm,
                            1.,
                            VIOLET,
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn profile(&mut self, ui: &mut egui::Ui, key: &str, selected: &str, kind: ProfileKind) {
        egui::ComboBox::from_id_salt(key)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for p in ProfileLibrary::builtin(kind) {
                    let response = ui
                        .horizontal(|ui| {
                            let (r, hit) =
                                ui.allocate_exact_size(egui::vec2(24., 20.), egui::Sense::click());
                            let points = p
                                .points
                                .iter()
                                .map(|&(x, y)| {
                                    egui::pos2(
                                        r.left() + 2. + 20. * x as f32,
                                        r.bottom() - 2. - 16. * y as f32,
                                    )
                                })
                                .collect();
                            ui.painter().add(egui::Shape::closed_line(
                                points,
                                egui::Stroke::new(1.2, GOLD),
                            ));
                            hit.union(ui.selectable_label(p.name == selected, &p.name))
                        })
                        .inner;
                    if response.clicked() {
                        self.cmd = Some(format!("{key}={}", p.name));
                        ui.close();
                    }
                }
            });
    }
    fn head_controls(&mut self, draft: &HeadDraft) {
        let ctx = self.ui.ctx().clone();
        egui::Area::new(self.ui.id().with(("head settings", self.view.id as u8)))
            .fixed_pos(self.rect.left_top() + egui::vec2(8., 32.))
            .movable(false)
            .show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| match draft {
                    HeadDraft::Head { feature, level, .. } => {
                        let p = &feature.params;
                        ui.horizontal(|ui| {
                            let half = p.mode == HeadMode::HalfBezel;
                            if ui.selectable_label(half, "Half Bezel").clicked() {
                                self.cmd = Some(format!(
                                    "mode={}",
                                    if half { "basket" } else { "halfbezel" }
                                ));
                            }
                            for n in 1..=4 {
                                if ui
                                    .selectable_label(level.number() == n, n.to_string())
                                    .on_hover_text(format!("Level {n}"))
                                    .clicked()
                                {
                                    self.cmd = Some(format!("level={n}"));
                                }
                            }
                        });
                        if p.mode != HeadMode::HalfBezel {
                            self.profile(ui, "profile", &p.prong_profile, ProfileKind::Prong);
                        }
                        self.profile(ui, "railprofile", &p.rail_profile, ProfileKind::Rail);
                    }
                    HeadDraft::Bezel { params, .. } => {
                        ui.horizontal(|ui| {
                            for (mode, label, tag) in [
                                (BezelMode::Bezel, "Bezel", "bezel"),
                                (BezelMode::UnderBezel, "Under Bezel", "underbezel"),
                                (BezelMode::GalleryRail, "Gallery Rail", "galleryrail"),
                            ] {
                                if ui.selectable_label(params.mode == mode, label).clicked() {
                                    self.cmd = Some(format!("mode={tag}"));
                                }
                            }
                        });
                        self.profile(ui, "profile", &params.edge_profile, ProfileKind::Edge);
                    }
                    _ => {}
                });
            });
    }
    fn project(&self, p: Vec3) -> Option<Pos2> {
        let s = self.view.camera.project(p, self.vp).ok()??.screen;
        Some(egui::pos2(s[0] as f32, s[1] as f32))
    }

    fn wire(&self, mesh: &Mesh) {
        let Ok(projector) = self.view.camera.projector(self.vp) else {
            return;
        };
        let edges = super::gem::gem_preview_edges(mesh);
        let painter = self.ui.painter_at(self.rect);
        for segment in super::gem::gem_preview_segments_with_edges(
            mesh,
            &Transform::identity(),
            &projector,
            &edges,
        ) {
            painter.line_segment(segment, egui::Stroke::new(1., GOLD.gamma_multiply(0.75)));
        }
    }

    fn arrow(
        &mut self,
        key: &str,
        label: &str,
        p: Vec3,
        axis: Vec3,
        value: f64,
        gain: f64,
        color: Color32,
    ) {
        let (Some(at), Some(end)) = (self.project(p), self.project(add(p, axis))) else {
            return;
        };
        if !self.rect.contains(at) {
            return;
        }
        let direction = end - at;
        if direction.length_sq() < 0.01 {
            return;
        }
        let unit = direction.normalized();
        let mut tip = at + unit * 17.;
        for _ in 0..8 {
            let box_at_tip = egui::Rect::from_center_size(tip, egui::vec2(16., 16.));
            if self.targets.iter().all(|r| !r.intersects(box_at_tip)) {
                break;
            }
            tip += unit * 16.;
        }
        self.targets
            .push(egui::Rect::from_center_size(tip, egui::vec2(15., 15.)));
        let id = egui::Id::new(("setting arrow", self.view.id as u8, key));
        let response = self.ui.interact(
            egui::Rect::from_center_size(tip, egui::vec2(15., 15.)),
            id,
            egui::Sense::drag(),
        );
        let painter = self.ui.painter_at(self.rect);
        let fill = if response.hovered() || response.dragged() {
            Color32::WHITE
        } else {
            color
        };
        painter.arrow(at, tip - at, egui::Stroke::new(1.5, fill));
        if matches!(key, "offset" | "endoffset" | "profileoffset") && color == GOLD {
            painter.rect_filled(
                egui::Rect::from_center_size(tip, egui::vec2(7., 7.)),
                0.,
                fill,
            );
        }
        if response.dragged() {
            let delta = self.ui.input(|i| i.pointer.delta());
            let change = f64::from(delta.dot(direction) / direction.length_sq()) * gain;
            if change != 0. {
                let next = value + change;
                let next = match key {
                    "size" | "endsize" => next.clamp(0.01, 20.),
                    "roll" => next.clamp(-180., 180.),
                    "headanglex" => next.clamp(0., 60.),
                    "topangle" => next.clamp(0., 90.),
                    _ => next,
                };
                self.cmd = Some(format!("{key}={next}"));
            }
        }
        response.on_hover_text(format!("{label}  {value:.3}"));
    }

    fn path(&self, path: &[Vec3], closed: bool) {
        let painter = self.ui.painter_at(self.rect);
        for (a, b) in path
            .iter()
            .zip(path.iter().cycle().skip(1))
            .take(path.len().saturating_sub(usize::from(!closed)))
        {
            if let (Some(a), Some(b)) = (self.project(*a), self.project(*b)) {
                painter.line_segment([a, b], egui::Stroke::new(1.5, GOLD));
            }
        }
    }

    fn pick(&mut self, at: Vec3, label: &str, command: String) {
        let Some(at) = self.project(at) else { return };
        if !self.rect.contains(at) {
            return;
        }
        let at = at + egui::vec2(-10., -9.);
        let id = egui::Id::new(("setting pick", self.view.id as u8, &command));
        if self
            .ui
            .interact(
                egui::Rect::from_center_size(at, egui::vec2(16., 16.)),
                id,
                egui::Sense::click(),
            )
            .clicked()
        {
            self.cmd = Some(command);
        }
        self.ui.painter_at(self.rect).text(
            at,
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(15.),
            GOLD,
        );
    }

    fn section(
        &mut self,
        g: &GemGirdle,
        fraction: f64,
        radial: f64,
        axial: f64,
        vertical: bool,
        key: &str,
        label: &str,
        value: f64,
        gain: f64,
        color: Color32,
    ) {
        let Ok(p) = g.point_at_fraction(fraction) else {
            return;
        };
        let Ok(out) = g.outward_at(p) else { return };
        self.arrow(
            key,
            label,
            offset(offset(p, out, radial), g.normal, axial),
            if vertical { g.normal } else { out },
            value,
            gain,
            color,
        );
    }

    fn head(&mut self, draft: &HeadDraft) {
        match draft {
            HeadDraft::Bezel {
                girdle: g,
                params: p,
                bezel,
            } => {
                self.wire(&bezel.mesh);
                let high = bezel
                    .section
                    .iter()
                    .map(|v| v.1)
                    .fold(f64::NEG_INFINITY, f64::max);
                let low = bezel
                    .section
                    .iter()
                    .map(|v| v.1)
                    .fold(f64::INFINITY, f64::min);
                let radius = p.effective_top_mm();
                for (i, (key, label, v, r, z, vertical, gain)) in [
                    (
                        "height",
                        "Bezel Height",
                        p.height_mm,
                        0.,
                        low,
                        true,
                        -1. / p.scale,
                    ),
                    (
                        "top",
                        "Top Thickness",
                        p.top_mm,
                        radius,
                        high,
                        false,
                        1. / p.scale,
                    ),
                    (
                        "base",
                        "Bottom Thickness",
                        p.base_mm,
                        p.effective_base_mm(),
                        low,
                        false,
                        1. / p.scale,
                    ),
                    (
                        "angle",
                        "Bezel Angle",
                        p.angle_deg,
                        0.,
                        low,
                        false,
                        57.2958 / p.effective_height_mm(),
                    ),
                    ("placement", "Placement", p.placement_mm, 0., high, true, 1.),
                    (
                        "seatdepth",
                        "Seat Depth",
                        p.seat_depth_mm,
                        0.,
                        high - p.seat_depth_mm,
                        true,
                        -1.,
                    ),
                    (
                        "seatlength",
                        "Seat Length",
                        p.seat_length_mm,
                        -p.seat_length_mm,
                        high,
                        false,
                        -1.,
                    ),
                    (
                        "seatangle",
                        "Seat Angle",
                        p.seat_angle_deg,
                        -p.seat_length_mm,
                        high - p.seat_depth_mm,
                        true,
                        -57.2958 / p.seat_length_mm.max(0.1),
                    ),
                    ("dome", "Dome Height", p.dome_mm, radius, high, true, 1.),
                    (
                        "chamferx",
                        "Chamfer X",
                        p.chamfer_x_mm,
                        radius,
                        high,
                        false,
                        1.,
                    ),
                    (
                        "chamferz",
                        "Chamfer Z",
                        p.chamfer_z_mm,
                        radius,
                        high,
                        true,
                        -1.,
                    ),
                    (
                        "scale",
                        "Scale",
                        p.scale,
                        radius,
                        high,
                        false,
                        1. / p.top_mm.max(0.01),
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    if p.mode == BezelMode::GalleryRail
                        && !matches!(key, "height" | "top" | "angle" | "placement" | "scale")
                    {
                        continue;
                    }
                    if p.mode != BezelMode::Bezel && matches!(key, "chamferx" | "chamferz") {
                        continue;
                    }
                    self.section(
                        g,
                        i as f64 / 12.,
                        r,
                        z,
                        vertical,
                        key,
                        label,
                        v,
                        gain,
                        if key == "angle" { Color32::WHITE } else { GOLD },
                    );
                }
            }
            HeadDraft::Scallop {
                girdle: Some(g),
                params,
                pick_gem: false,
                pick_surface: false,
                ..
            } => {
                let Some(d) = &params.dims else {
                    self.section(
                        g,
                        0.,
                        params.offset_mm,
                        -params.depth_mm,
                        true,
                        "depth",
                        "Depth",
                        params.depth_mm,
                        -1.,
                        BLUE,
                    );
                    self.section(
                        g,
                        0.5,
                        params.offset_mm,
                        0.,
                        false,
                        "offset",
                        "Offset",
                        params.offset_mm,
                        1.,
                        ORANGE,
                    );
                    return;
                };
                let ((ri, xi, zi, yi), (ro, xo, zo, yo)) = d.ends();
                let factor = 100. / d.scale_2d_percent;
                for (i, (key, label, v, r, t, z, axis, gain)) in [
                    (
                        "xinside",
                        "X Inside",
                        d.x_inside_mm,
                        ri,
                        xi * 0.5,
                        zi,
                        0,
                        2. * factor,
                    ),
                    (
                        "xoutside",
                        "X Outside",
                        d.x_outside_mm,
                        ro,
                        xo * 0.5,
                        zo,
                        0,
                        2. * factor,
                    ),
                    (
                        "yinside",
                        "Y Inside",
                        d.y_inside_mm,
                        ri,
                        0.,
                        zi + yi,
                        2,
                        factor,
                    ),
                    (
                        "youtside",
                        "Y Outside",
                        d.y_outside_mm,
                        ro,
                        0.,
                        zo + yo,
                        2,
                        factor,
                    ),
                    (
                        "cutterlength",
                        "Cutter Length",
                        d.cutter_length_mm,
                        ri,
                        0.,
                        zi,
                        1,
                        -1.,
                    ),
                    (
                        "cutterangle",
                        "Cutter Angle",
                        d.cutter_angle_deg,
                        ro,
                        0.,
                        zo,
                        2,
                        57.2958 * d.cutter_angle_deg.to_radians().cos().powi(2)
                            / d.cutter_length_mm,
                    ),
                    ("xoffset", "X Offset", d.x_offset_mm, ro, 0., zo, 0, 1.),
                    ("yoffset", "Y Offset", d.y_offset_mm, ro, 0., zo, 1, 1.),
                    ("zoffset", "Z Offset", d.z_offset_mm, ri, 0., zi, 2, 1.),
                ]
                .into_iter()
                .enumerate()
                {
                    let fraction = (i as f64 + d.position.start_fraction()) / f64::from(d.count)
                        + d.x_offset_mm / g.outline_length_mm();
                    let Ok(p) = g.point_at_fraction(fraction) else {
                        continue;
                    };
                    let Ok(out) = g.outward_at(p) else { continue };
                    let axes = [unit(cross(g.normal, out)), out, g.normal];
                    let tip = offset(
                        offset(offset(p, out, r + d.y_offset_mm), axes[0], t),
                        g.normal,
                        z,
                    );
                    self.arrow(key, label, tip, axes[axis], v, gain, ORANGE);
                }
            }
            HeadDraft::Head {
                girdle: g,
                feature,
                setting,
                level,
                element,
                ..
            } => {
                for mesh in setting.bodies() {
                    self.wire(mesh);
                }
                let p = &feature.params;
                let selected_prong = match element {
                    Some(HeadElement::Prong(i) | HeadElement::ProngBase(i)) => Some(*i),
                    Some(_) => None,
                    None => Some(0),
                };
                for prong in &setting.prongs {
                    let f = &prong.frame;
                    let ends = p.prong_ends.get(&prong.index).copied().unwrap_or_default();
                    let base = ends[0].point(g, f.origin, f.x);
                    let tip = ends[1].point(
                        g,
                        offset(f.origin, f.z, prong.height_mm + p.head_drop_mm),
                        f.x,
                    );
                    if *level != HeadLevel::Overall
                        && (*level == HeadLevel::Individual || prong.index == 0)
                    {
                        self.pick(tip, "P", format!("prong={}", prong.index + 1));
                        if level.number() >= 3 {
                            self.pick(base, "P", format!("prongbase={}", prong.index + 1));
                        }
                    }
                    if selected_prong != Some(prong.index) {
                        continue;
                    }
                    if level.number() >= 3 {
                        let top = usize::from(!matches!(element, Some(HeadElement::ProngBase(_))));
                        let end = ends[top];
                        let ex = end.direction(g.normal, f.x);
                        let ey = end.direction(g.normal, f.y);
                        let at = if top == 1 { tip } else { base };
                        let x = end
                            .x_mm
                            .unwrap_or(p.prong_x_size_mm.unwrap_or(prong.diameter_mm));
                        let y = end
                            .y_mm
                            .unwrap_or(p.prong_y_size_mm.unwrap_or(prong.diameter_mm));
                        self.arrow(
                            "endx",
                            "Prong X Size",
                            offset(at, ex, x / 2.),
                            ex,
                            x,
                            2.,
                            GOLD,
                        );
                        self.arrow(
                            "endy",
                            "Prong Y Size",
                            offset(at, ey, y / 2.),
                            ey,
                            y,
                            2.,
                            GOLD,
                        );
                        self.arrow(
                            "endnudge",
                            "Prong Nudge",
                            offset(at, ex, -x / 2.),
                            scale(ex, -1.),
                            end.radial_mm,
                            -1.,
                            VIOLET,
                        );
                        self.arrow(
                            "endangle",
                            "Prong Angle",
                            offset(at, ey, -y / 2.),
                            scale(ey, -1.),
                            end.angle_deg,
                            -360. / g.outline_length_mm(),
                            Color32::WHITE,
                        );
                        continue;
                    }
                    let grouped = *level == HeadLevel::Grouped;
                    let diameter = if grouped {
                        p.prong_x_size_mm.unwrap_or(prong.diameter_mm)
                    } else {
                        prong.diameter_mm
                    };
                    self.arrow(
                        if grouped { "prongx" } else { "size" },
                        "Prong Size",
                        offset(tip, f.x, diameter / 2.),
                        f.x,
                        diameter,
                        2.,
                        GOLD,
                    );
                    if matches!(level, HeadLevel::Overall) {
                        self.arrow(
                            "height",
                            "Height",
                            tip,
                            f.z,
                            p.height_above_girdle_mm,
                            1.,
                            GOLD,
                        );
                        self.arrow(
                            "headanglex",
                            "Head Angle",
                            offset(f.origin, f.x, -prong.diameter_mm / 2.),
                            scale(f.x, -1.),
                            p.head_angle_x_deg,
                            114.59 / (prong.height_mm + p.head_drop_mm),
                            Color32::WHITE,
                        );
                        self.arrow(
                            "topangle",
                            "Top Angle",
                            offset(tip, f.y, -prong.diameter_mm / 2.),
                            scale(f.y, -1.),
                            p.top_angle_deg,
                            57.2958 / prong.diameter_mm,
                            Color32::WHITE,
                        );
                        if let Some(rail) = setting.rails.first() {
                            self.section(
                                g,
                                0.25,
                                rail.size_mm,
                                -rail.drop_mm,
                                true,
                                "raildrop",
                                "Rail Drop",
                                rail.drop_mm,
                                -1.,
                                GOLD,
                            );
                        }
                        self.arrow(
                            "drop",
                            "Head Drop",
                            f.origin,
                            scale(g.normal, -1.),
                            p.head_drop_mm,
                            1.,
                            GOLD,
                        );
                    }
                    if *level != HeadLevel::Individual {
                        self.arrow(
                            "prongangle",
                            "Prong Angle",
                            f.origin,
                            f.y,
                            p.prong_angle_deg,
                            360. / g.outline_length_mm(),
                            Color32::WHITE,
                        );
                        self.arrow(
                            "prongy",
                            "Prong Y Size",
                            tip,
                            f.y,
                            p.prong_y_size_mm.unwrap_or(p.prong_size_mm),
                            2.,
                            GOLD,
                        );
                        self.arrow(
                            "nudge",
                            "Prong Nudge",
                            f.origin,
                            f.x,
                            p.prong_nudge,
                            1. / prong.diameter_mm,
                            VIOLET,
                        );
                    }
                }
                if *level != HeadLevel::Overall {
                    for rail in &setting.rails {
                        let Some(&at) = rail.mesh.vertices.first() else {
                            continue;
                        };
                        self.pick(at, "R", format!("rail={}", rail.index + 1));
                        if *element != Some(HeadElement::Rail(rail.index)) {
                            continue;
                        }
                        let Ok(out) = g.outward_at(at) else { continue };
                        let d = p.rail_dims.get(&rail.index).copied().unwrap_or_default();
                        self.arrow(
                            "selectedrailx",
                            "Rail X Size",
                            at,
                            out,
                            rail.size_mm,
                            1.,
                            GOLD,
                        );
                        self.arrow(
                            "selectedraildrop",
                            "Rail Drop",
                            at,
                            scale(g.normal, -1.),
                            rail.drop_mm,
                            1.,
                            GOLD,
                        );
                        let offset = d.offset_mm.unwrap_or(p.rail_x_offset_mm);
                        self.section(
                            g,
                            0.5,
                            offset,
                            -rail.drop_mm,
                            false,
                            "selectedrailoffset",
                            "Rail X Offset",
                            offset,
                            1.,
                            GOLD,
                        );
                        let y = d.y_mm.or(p.rail_y_size_mm).unwrap_or(rail.size_mm);
                        self.section(
                            g,
                            0.3,
                            offset,
                            -rail.drop_mm + y,
                            true,
                            "selectedraily",
                            "Rail Y Size",
                            y,
                            1.,
                            GOLD,
                        );
                    }
                }
                if let Some(band) = &setting.half_bezel {
                    if let Ok(tip) = g.point_at_fraction((band.start_deg + band.span_deg) / 360.)
                        && let Ok(out) = g.outward_at(tip)
                    {
                        let (key, v) = if level.number() < 3 {
                            ("span", band.span_deg)
                        } else {
                            ("position", band.start_deg)
                        };
                        self.arrow(
                            key,
                            "Half Bezel",
                            tip,
                            unit(cross(g.normal, out)),
                            v,
                            360. / g.outline_length_mm(),
                            Color32::WHITE,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

impl MatrixApp {
    pub(super) fn setting_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view: &ViewState,
        vp: Viewport,
        rect: egui::Rect,
    ) {
        let mut h = Handles {
            ui,
            view,
            vp,
            rect,
            cmd: None,
            targets: Vec::new(),
        };
        if let Some(p) = self.controller.head_pending() {
            h.head(&p.draft);
            if !matches!(p.draft, HeadDraft::Scallop { .. })
                && view.id == self.controller.workspace.active
            {
                h.head_controls(&p.draft);
            }
            if let Some(cmd) = h.cmd
                && let Some(Err(e)) = self.controller.submit_head_text(&cmd)
            {
                self.status.error(&e.to_string());
            }
        } else if let Some(p) = self.controller.settings_pending() {
            h.settings(&p.draft, self.controller.coordinator().limits());
            if let SettingsDraft::SurfaceBead {
                guide, pick_guide, ..
            } = &p.draft
                && view.id == self.controller.workspace.active
            {
                let ctx = h.ui.ctx().clone();
                egui::Area::new(h.ui.id().with("surface bead guide"))
                    .fixed_pos(rect.left_top() + egui::vec2(8., 32.))
                    .movable(false)
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            let active = guide.is_some() || *pick_guide;
                            if ui.selectable_label(active, "Curve").clicked() {
                                h.cmd = Some(if active { "Curve=off" } else { "Curve" }.into());
                            }
                            if *pick_guide {
                                ui.label("Select a curve on the surface");
                            }
                        });
                    });
            }
            if let SettingsDraft::Beads { model, .. } = &p.draft
                && view.id == self.controller.workspace.active
            {
                let ctx = h.ui.ctx().clone();
                egui::Area::new(h.ui.id().with("bead prototype"))
                    .fixed_pos(rect.left_top() + egui::vec2(8., 32.))
                    .movable(false)
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.menu_button("Object Type", |ui| {
                                for item in ["Sphere", "RoundGem", "SelectGem", "Object"] {
                                    if ui.button(item).clicked() {
                                        h.cmd = Some(format!("objecttype={item}"));
                                        ui.close();
                                    }
                                }
                            });
                            if let crate::session::settings_commands::BeadModel::Pick { gem } =
                                model
                            {
                                ui.label(if *gem {
                                    "Select a gem"
                                } else {
                                    "Select an object at F4"
                                });
                            }
                        });
                    });
            }
            if let SettingsDraft::Metal {
                level,
                params,
                piece,
                ..
            } = &p.draft
                && view.id == self.controller.workspace.active
            {
                use lamynus_core::settings::metal_piece::{MetalCap, MetalPieceMode};
                const LEVELS: [&str; 10] = [
                    "Dimensions",
                    "Corner Heights",
                    "Corner Widths",
                    "End Widths",
                    "End One",
                    "End Top",
                    "End Side",
                    "End Full",
                    "Position",
                    "Channel",
                ];
                let ctx = h.ui.ctx().clone();
                egui::Area::new(h.ui.id().with("metal controls"))
                    .fixed_pos(rect.left_top() + egui::vec2(8., 32.))
                    .movable(false)
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.menu_button(params.mode.name(), |ui| {
                                for mode in MetalPieceMode::OPEN
                                    .into_iter()
                                    .chain(MetalPieceMode::CLOSED)
                                {
                                    if ui
                                        .selectable_label(mode == params.mode, mode.name())
                                        .clicked()
                                    {
                                        h.cmd = Some(format!("mode={}", mode.name()));
                                        ui.close();
                                    }
                                }
                            });
                            ui.menu_button("Top Profile", |ui| {
                                for (cap, name) in MetalCap::CHOICES {
                                    if ui
                                        .selectable_label(cap == params.top_profile, name)
                                        .clicked()
                                    {
                                        h.cmd = Some(format!("topprofile={name}"));
                                        ui.close();
                                    }
                                }
                            });
                            if ui.button(format!("Level · {}", LEVELS[*level])).clicked() {
                                h.cmd = Some("Level".into());
                            }
                            ui.menu_button("Choose Level", |ui| {
                                for &n in crate::session::settings_commands::metal_levels(
                                    piece.closed_row,
                                    params.mode,
                                ) {
                                    if ui.selectable_label(*level == n, LEVELS[n]).clicked() {
                                        h.cmd = Some(format!("level={n}"));
                                        ui.close();
                                    }
                                }
                            });
                            if !piece.closed_row
                                && ui.selectable_label(params.mirror_ends, "Mirror").clicked()
                            {
                                h.cmd = Some(format!("mirror={}", !params.mirror_ends));
                            }
                        });
                    });
            }
            if let Some(cmd) = h.cmd
                && let Some(Err(e)) = self.controller.submit_settings_text(&cmd)
            {
                self.status.error(&e.to_string());
            }
        }
    }
}
