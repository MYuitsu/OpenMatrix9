// SPDX-License-Identifier: LGPL-2.1-or-later
//! Graphics for the placement Builder's source and parameter buttons.

use eframe::egui::{self, Color32, Painter, Pos2, Stroke, pos2, vec2};

use crate::ui::theme;

#[derive(Clone, Copy)]
pub(in crate::ui) enum Illustration {
    Curve,
    Surface,
    Start,
    End,
    Gap,
    Offset,
    Roll,
    Tilt,
    Size,
    Angle,
    Scale,
    SurfaceSpacing,
    GuideProfile,
    GuidePoints,
    GuideHorizontal,
    GuideVertical,
    GuideCulet,
    GuideNorth,
    GuideInfo,
    ProfileWidth,
    ProfileHeight,
    ProfileTwist,
    ProfileTilt,
    ProfileRoll,
    ProfileX,
    ProfileY,
    ProfileZ,
}

pub(in crate::ui) fn tile(
    ui: &mut egui::Ui,
    illustration: Illustration,
    label: &str,
    width: f32,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 56.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(
        egui::WidgetType::Button, ui.is_enabled(), selected, label,
    ));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        let border = if response.has_focus() {
            Stroke::new(1.5, theme::TITLE)
        } else if selected {
            Stroke::new(1.5, theme::ACCENT)
        } else {
            visuals.bg_stroke
        };
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect(rect, visuals.corner_radius, visuals.bg_fill, border, egui::StrokeKind::Inside);
        let center = pos2(rect.center().x, rect.top() + 20.0);
        illustration.paint(&painter, center, (width / 62.0).clamp(0.45, 1.0));
        painter.text(
            pos2(rect.center().x, rect.bottom() - 9.5), egui::Align2::CENTER_CENTER,
            label, egui::TextStyle::Small.resolve(ui.style()), theme::INK,
        );
    }
    response
}

impl Illustration {
    fn paint(self, painter: &Painter, center: Pos2, scale: f32) {
        let p = |x, y| center + vec2(x, y) * scale;
        let guide = Stroke::new(1.15, theme::ACCENT);
        let mark = Stroke::new(1.5, theme::TITLE);
        let gem = |x, y, size| stone(painter, p(x, y), size * scale);
        let line = |a, b, stroke| { painter.line_segment([a, b], stroke); };
        let arrow = |from, to| {
            line(from, to, mark);
            arrowhead(painter, from, to, mark, scale);
        };
        let dimension = |a, b| {
            arrow(a, b);
            arrowhead(painter, b, a, mark, scale);
        };

        match self {
            Self::Curve => {
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    [p(-27., 12.), p(-13., -20.), p(9., 18.), p(27., -12.)],
                    false, Color32::TRANSPARENT, guide,
                ));
                for (x, y) in [(-17., -1.), (0., -3.), (17., -4.)] {
                    gem(x, y, 6.5);
                }
            }
            Self::Surface => {
                let corners = [p(-29., 5.), p(-9., -11.), p(28., -4.), p(7., 13.)];
                painter.add(egui::Shape::convex_polygon(corners.to_vec(), theme::SELECTED, guide));
                for t in [0.25, 0.5, 0.75] {
                    line(corners[0].lerp(corners[1], t), corners[3].lerp(corners[2], t), guide);
                    line(corners[0].lerp(corners[3], t), corners[1].lerp(corners[2], t), guide);
                }
                gem(0., -4., 10.5);
            }
            Self::Start | Self::End => {
                let start = matches!(self, Self::Start);
                let sign = if start { -1.0 } else { 1.0 };
                line(p(-26., 9.), p(26., 9.), guide);
                for x in [-19., 0., 19.] { gem(x, 0., 8.); }
                line(p(sign * 26., -9.), p(sign * 26., 13.), mark);
                arrow(p(sign * 8., -13.), p(sign * 25., -13.));
            }
            Self::Gap | Self::SurfaceSpacing => {
                if matches!(self, Self::SurfaceSpacing) {
                    painter.circle_stroke(p(-18., 4.), 11.5 * scale, guide);
                    painter.circle_stroke(p(18., 4.), 11.5 * scale, guide);
                }
                gem(-18., 4., 11.);
                gem(18., 4., 11.);
                for x in [-6.5, 6.5] { line(p(x, -13.), p(x, -6.), mark); }
                dimension(p(-6.5, -10.), p(6.5, -10.));
            }
            Self::Offset => {
                line(p(-28., 13.), p(27., 13.), guide);
                gem(8., -4., 15.5);
                line(p(-26., -7.), p(-8., -7.), guide);
                dimension(p(-19., -7.), p(-19., 13.));
            }
            Self::Roll | Self::Angle => {
                let roll = matches!(self, Self::Roll);
                let y = if roll { 0. } else { -5. };
                gem(0., 3., 16.);
                let arc: Vec<_> = (0..=20).map(|i| {
                    let angle = 0.3 + i as f32 * 0.255;
                    let x = 22. * angle.cos();
                    p(x, y + 7. * angle.sin() + if roll { -0.35 * x } else { 0. })
                }).collect();
                arrowhead(painter, arc[17], arc[20], mark, scale);
                painter.add(egui::Shape::line(arc, mark));
            }
            Self::Tilt => {
                gem(0., 3., 16.);
                let arc: Vec<_> = (0..=18).map(|i| {
                    let angle = -1.25 + i as f32 * 0.14;
                    p(18. + 7. * angle.cos(), 1. + 18. * angle.sin())
                }).collect();
                arrowhead(painter, arc[15], arc[18], mark, scale);
                painter.add(egui::Shape::line(arc, mark));
            }
            Self::Size => {
                gem(0., 3., 17.);
                for x in [-17., 17.] { line(p(x, -16.), p(x, -5.), guide); }
                dimension(p(-17., -13.), p(17., -13.));
            }
            Self::Scale => {
                gem(0., 0., 13.);
                for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    arrow(p(15. * x, 6. * y), p(24. * x, 14. * y));
                }
            }
            Self::ProfileWidth | Self::ProfileHeight | Self::ProfileTwist | Self::ProfileTilt |
            Self::ProfileRoll | Self::ProfileX | Self::ProfileY | Self::ProfileZ => {
                let oval: Vec<_> = (0..=32).map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 32.;
                    p(17. * a.cos(), 10. * a.sin())
                }).collect();
                painter.add(egui::Shape::line(oval, guide));
                match self {
                    Self::ProfileWidth => dimension(p(-19., -14.), p(19., -14.)),
                    Self::ProfileHeight => dimension(p(23., -11.), p(23., 11.)),
                    Self::ProfileX | Self::ProfileY | Self::ProfileZ => {
                        let (from, to, label) = match self {
                            Self::ProfileX => (p(-12., 0.), p(23., 0.), "X"),
                            Self::ProfileY => (p(0., 9.), p(0., -19.), "Y"),
                            _ => (p(-8., 8.), p(17., -17.), "Z"),
                        };
                        arrow(from, to);
                        painter.text(to, egui::Align2::LEFT_BOTTOM, label,
                            egui::FontId::proportional(9. * scale), theme::TITLE);
                    }
                    _ => {
                        let (label, rx, ry) = match self {
                            Self::ProfileTwist => ("X", 18., 5.),
                            Self::ProfileTilt => ("Y", 6., 14.),
                            _ => ("Z", 21., 13.),
                        };
                        let arc: Vec<_> = (0..=20).map(|i| {
                            let a = -0.8 + i as f32 * 0.24;
                            p(rx * a.cos(), ry * a.sin())
                        }).collect();
                        arrowhead(painter, arc[17], arc[20], mark, scale);
                        painter.add(egui::Shape::line(arc, mark));
                        painter.text(p(18., -15.), egui::Align2::CENTER_CENTER, label,
                            egui::FontId::proportional(9. * scale), theme::TITLE);
                    }
                }
            }
            Self::GuideProfile | Self::GuidePoints | Self::GuideHorizontal | Self::GuideNorth | Self::GuideInfo => {
                let radius = 13.0 * scale;
                painter.circle_filled(center, radius, theme::SELECTED);
                painter.circle_stroke(center, radius, Stroke::new(1.1, theme::INK));
                let corners: Vec<_> = (0..8).map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 8.0;
                    center + vec2(a.cos(), a.sin()) * radius
                }).collect();
                painter.add(egui::Shape::closed_line(corners.clone(), guide));
                for c in &corners { line(*c, center, Stroke::new(0.65, theme::INK)); }
                match self {
                    Self::GuideProfile => { painter.circle_stroke(center, radius + 2.5 * scale, mark); },
                    Self::GuidePoints => for c in &corners { painter.circle_filled(*c, 2.1 * scale, theme::TITLE); },
                    Self::GuideHorizontal => for c in &corners {
                        let direction = (*c - center).normalized();
                        line(*c - direction * 3.0 * scale, *c + direction * 5.0 * scale, mark);
                    },
                    Self::GuideNorth => arrow(p(0., -9.), p(0., -20.)),
                    Self::GuideInfo => { painter.text(center, egui::Align2::CENTER_CENTER, "mm",
                        egui::FontId::proportional(9.0 * scale), theme::TITLE); },
                    _ => {}
                }
            }
            Self::GuideVertical => {
                gem(0., 2., 16.);
                for x in [-15., -8., 0., 8., 15.] { line(p(x, -4.), p(x, 8.), mark); }
            }
            Self::GuideCulet => {
                gem(0., -1., 14.);
                arrow(p(0., 5.), p(0., 17.));
            }
        }
    }
}

fn arrowhead(painter: &Painter, from: Pos2, to: Pos2, pen: Stroke, scale: f32) {
    let back = (from - to).normalized();
    let across = vec2(-back.y, back.x);
    painter.add(egui::Shape::line(vec![
        to + (back * 4.5 + across * 2.8) * scale,
        to,
        to + (back * 4.5 - across * 2.8) * scale,
    ], pen));
}

fn stone(painter: &Painter, center: Pos2, size: f32) {
    let p = |x, y| center + vec2(x, y) * size;
    let left = p(-1., -0.14);
    let right = p(1., -0.14);
    let shoulder_left = p(-0.54, -0.62);
    let shoulder_right = p(0.54, -0.62);
    let table_left = p(-0.42, -0.27);
    let table_right = p(0.42, -0.27);
    let culet = p(0., 0.65);
    let edge = Stroke::new(0.8, theme::TOOL_FIELD);
    let light = theme::INK.lerp_to_gamma(theme::SNAP_ON, 0.25);
    let middle = theme::INK.lerp_to_gamma(theme::SNAP_ON, 0.58);
    let dark = theme::SNAP_ON.lerp_to_gamma(theme::BODY, 0.38);
    for (face, color) in [
        ([left, shoulder_left, table_left, left], middle),
        ([shoulder_left, shoulder_right, table_right, table_left], light),
        ([table_right, shoulder_right, right, table_right], middle),
        ([left, table_left, culet, left], dark),
        ([table_left, table_right, culet, table_left], middle),
        ([table_right, right, culet, table_right], dark),
    ] {
        let len = if face[0] == face[3] { 3 } else { 4 };
        painter.add(egui::Shape::convex_polygon(face[..len].to_vec(), color, edge));
    }
    painter.add(egui::Shape::closed_line(
        vec![left, shoulder_left, shoulder_right, right, culet], Stroke::new(0.9, theme::INK),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_tiles_draw_and_select_an_axis() {
        let ctx = egui::Context::default();
        let rects = std::cell::RefCell::new(Vec::new());
        let clicked = std::cell::Cell::new(None);
        let frame = |events: Vec<egui::Event>| {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(720., 200.))), events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| {
                ui.horizontal(|ui| {
                    for (index, art) in [Illustration::ProfileWidth, Illustration::ProfileHeight,
                        Illustration::ProfileTwist, Illustration::ProfileTilt, Illustration::ProfileRoll,
                        Illustration::ProfileX, Illustration::ProfileY, Illustration::ProfileZ].into_iter().enumerate() {
                        let response = tile(ui, art, "", 60., index == 0);
                        if rects.borrow().len() < 8 { rects.borrow_mut().push(response.rect); }
                        if response.clicked() { clicked.set(Some(index)); }
                    }
                });
            });
            assert!(output.shapes.len() > 30, "profile illustrations are painted");
            output.textures_delta.clear();
        };
        frame(vec![]);
        let target = rects.borrow()[7].center();
        frame(vec![egui::Event::PointerMoved(target), egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(vec![egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(clicked.get(), Some(7));
    }

    #[test]
    fn guide_tiles_draw_and_respond_to_pointer_input() {
        let ctx = egui::Context::default();
        let rects = std::cell::RefCell::new(Vec::new());
        let clicked = std::cell::Cell::new(None);
        let frame = |events: Vec<egui::Event>| {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(400.0, 240.0))), events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| {
                    ui.horizontal(|ui| {
                        for (index, art) in [Illustration::GuideProfile, Illustration::GuidePoints,
                            Illustration::GuideHorizontal, Illustration::GuideVertical,
                            Illustration::GuideCulet, Illustration::GuideNorth, Illustration::GuideInfo]
                            .into_iter().enumerate() {
                            let response = tile(ui, art, "", 48.0, index == 1);
                            if rects.borrow().len() < 7 { rects.borrow_mut().push(response.rect); }
                            if response.clicked() { clicked.set(Some(index)); }
                        }
                    });
            });
            assert!(output.shapes.len() > 20, "the tiles contain drawn illustrations");
            output.textures_delta.clear();
        };
        frame(vec![]);
        let target = rects.borrow()[2].center();
        frame(vec![egui::Event::PointerMoved(target), egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(vec![egui::Event::PointerButton {
            pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
        assert_eq!(clicked.get(), Some(2));
    }
}
