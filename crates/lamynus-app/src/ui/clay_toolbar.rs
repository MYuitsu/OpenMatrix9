// SPDX-License-Identifier: LGPL-2.1-or-later
//! The TSClay toolbar: a T-Splines style strip of icons that TSClayHub (or any TSClay
//! command) opens. It holds the Hub on/off switch, the selection modes (vertex, edge, face,
//! object), the gumball handles and axes, Smooth / Box and the primitives. It floats where
//! the user drags it, and docks under the views or upright beside them when dropped near
//! that edge (or with its dock button).
use super::MatrixApp;
use crate::session::gumball::{GumballAlignment, GumballPivot};
use lamynus_addon_geom::subd::selection::Operation;
use eframe::egui::{self, Color32, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2};
use lamynus_scene::{gumball_view::Mode, scene::PickKind};

/// Where the toolbar sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClayDock {
    #[default]
    Floating,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ClayToolbar {
    pub open: bool,
    /// Hub on: the selection modes, gumball and hot keys work. Off: only this switch shows.
    pub hub_on: bool,
    pub dock: ClayDock,
    /// Points on Surface: cage points shown and picked where they sit on the smooth surface.
    pub points_on_surface: bool,
    /// The gumball and pick modes chosen in the Hub; they apply to every cage selected
    /// while the Hub is on (None: Move / Object).
    pub(super) want: Option<(Mode, PickKind)>,
    /// The floating position chosen by dragging, if any.
    floating_at: Option<Pos2>,
    /// The Smooth slider's last strength (None: the add-on's gentle default).
    smooth_strength: Option<f64>,
    /// The running TSClaySmooth has been given the slider's strength (however it was started:
    /// the Hub button or typed).
    smooth_synced: bool,
    /// How a drag in empty space picks cage parts while the Hub is in a part mode.
    pub select_tool: ClaySelectTool,
    /// The Hub's gumball switch: true hides the gumball while the Hub panel is open.
    pub gumball_off: bool,
}

/// The Hub's region selection tools (T-Splines / Blender style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClaySelectTool {
    /// A box: left to right picks what is wholly inside, right to left what it touches.
    #[default]
    Box,
    /// A free shape drawn with the pointer: picks what is wholly inside.
    Lasso,
    /// A round brush painted over the cage: picks everything it passes over.
    Paint,
}

/// The brush's radius in screen points.
pub const CLAY_BRUSH_RADIUS: f32 = 18.0;

/// TSClaySmooth, run from the Hub with its strength slider.
const SMOOTH_CODE: &str = "TSClaySmooth";
/// The slider's start: a gentle half pass (the add-on's own default).
const SMOOTH_DEFAULT: f64 = 0.5;
const SMOOTH_MIN: f64 = 0.05;
const SMOOTH_MAX: f64 = 10.0;

fn strength_text(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Icon {
    Hub,
    Pick(PickKind),
    Gumball(Mode),
    Align(GumballAlignment),
    PickAxes,
    Pivot(GumballPivot),
    Select(Operation),
    PointsOnSurface,
    SmoothBox,
    /// Blender's Smooth Vertices: a wavy line evened out.
    SmoothPoints,
    HotKeys,
    Region(ClaySelectTool),
    /// The gumball on / off switch: a coloured triad, struck through when off.
    GumballSwitch,
    Prim(&'static str),
    Dock,
    Close,
    Grip,
}

const SIZE: f32 = 26.0;
const INK: Color32 = Color32::from_rgb(205, 210, 215);
const FAINT: Color32 = Color32::from_rgb(110, 118, 125);
const HOT: Color32 = Color32::from_rgb(255, 196, 40);

fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, on: bool) {
    let c = rect.center();
    let r = rect.width() * 0.32;
    let ink = Stroke::new(1.4, INK);
    let faint = Stroke::new(1.0, FAINT);
    let hot = Stroke::new(2.4, HOT);
    let square = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    let p = |x: f32, y: f32| Pos2::new(c.x + x * r, c.y + y * r);
    match icon {
        Icon::Hub => {
            let colour = if on { Color32::from_rgb(70, 210, 110) } else { FAINT };
            let s = Stroke::new(2.0, colour);
            let points: Vec<Pos2> = (0..=28)
                .map(|i| {
                    let a = std::f32::consts::PI * (-0.3 + 1.6 * i as f32 / 28.0) - std::f32::consts::FRAC_PI_2 + std::f32::consts::PI;
                    Pos2::new(c.x + r * a.cos(), c.y - r * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(points, s));
            painter.line_segment([p(0.0, -1.15), p(0.0, -0.1)], s);
        }
        Icon::Pick(kind) => {
            painter.rect_stroke(square, 0.0, faint, egui::StrokeKind::Middle);
            painter.line_segment([p(0.0, -1.0), p(0.0, 1.0)], faint);
            painter.line_segment([p(-1.0, 0.0), p(1.0, 0.0)], faint);
            match kind {
                PickKind::Vertex => {
                    painter.circle_filled(p(0.0, 0.0), 3.2, HOT);
                }
                PickKind::Edge => {
                    painter.line_segment([p(0.0, -1.0), p(0.0, 0.0)], hot);
                }
                PickKind::Face => {
                    painter.rect_filled(Rect::from_two_pos(p(0.0, -1.0), p(1.0, 0.0)), 0.0, HOT);
                }
                _ => {
                    painter.rect_stroke(square, 0.0, hot, egui::StrokeKind::Middle);
                }
            }
        }
        Icon::Gumball(mode) => match mode {
            Mode::Move => {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    let tip = p(dx * 1.1, dy * 1.1);
                    painter.line_segment([c, tip], ink);
                    let side = Vec2::new(-dy, dx) * 3.0;
                    let back = Vec2::new(dx, dy) * 4.0;
                    painter.add(egui::Shape::convex_polygon(vec![tip, tip - back + side, tip - back - side], INK, Stroke::NONE));
                }
            }
            Mode::Rotate => {
                let points: Vec<Pos2> = (0..=24)
                    .map(|i| {
                        let a = 0.3 + 5.2 * i as f32 / 24.0;
                        Pos2::new(c.x + r * a.cos(), c.y - r * a.sin())
                    })
                    .collect();
                let tip = *points.last().expect("arc");
                painter.add(egui::Shape::line(points, ink));
                painter.add(egui::Shape::convex_polygon(vec![tip + Vec2::new(4.0, -1.0), tip + Vec2::new(-1.0, -4.0), tip + Vec2::new(-1.0, 3.0)], INK, Stroke::NONE));
            }
            Mode::Scale => {
                painter.rect_stroke(square, 0.0, ink, egui::StrokeKind::Middle);
                painter.rect_filled(Rect::from_two_pos(p(-1.0, 1.0), p(-0.2, 0.2)), 0.0, INK);
                painter.line_segment([p(-0.1, 0.1), p(0.9, -0.9)], ink);
            }
        },
        Icon::GumballSwitch => {
            let (red, green, blue) = if on {
                (Color32::from_rgb(220, 60, 60), Color32::from_rgb(60, 190, 80), Color32::from_rgb(70, 110, 235))
            } else {
                (FAINT, FAINT, FAINT)
            };
            let o = p(-0.45, 0.45);
            for (tip, colour) in [(p(1.05, 0.45), red), (p(-0.45, -1.05), green), (p(-1.05, 1.05), blue)] {
                let s = Stroke::new(1.8, colour);
                painter.line_segment([o, tip], s);
                painter.circle_filled(tip, 2.2, colour);
            }
            if !on {
                painter.line_segment([p(-1.1, -1.1), p(1.1, 1.1)], Stroke::new(2.2, Color32::from_rgb(230, 70, 60)));
            }
        }
        Icon::Align(alignment) => {
            let red = Stroke::new(1.8, Color32::from_rgb(220, 60, 60));
            let green = Stroke::new(1.8, Color32::from_rgb(60, 190, 80));
            let blue = Stroke::new(1.8, Color32::from_rgb(70, 110, 235));
            let o = p(-0.75, 0.75);
            // Each choice draws its triad its own way, with its letter in the corner.
            let (x, y, z) = match alignment {
                GumballAlignment::World => (p(0.3, 0.75), p(-0.75, -0.3), p(-0.05, 0.05)),
                GumballAlignment::Object => (p(0.15, 0.25), p(-0.35, -0.45), p(-0.95, 0.15)),
                GumballAlignment::Normal => (p(0.2, 0.75), p(-0.3, 0.35), p(-0.75, -0.6)),
                GumballAlignment::View => (p(0.3, 0.75), p(-0.75, -0.3), o),
                GumballAlignment::CPlane => (p(0.3, 0.75), p(-0.3, 0.2), p(-0.75, -0.3)),
                GumballAlignment::Shape => (p(0.35, 0.45), p(-0.95, 0.05), p(-0.45, -0.25)),
                GumballAlignment::Custom => (p(0.25, 0.5), p(-0.5, -0.25), p(-0.95, 0.35)),
            };
            if alignment == GumballAlignment::Normal {
                painter.add(egui::Shape::convex_polygon(vec![p(-1.0, 1.0), p(0.5, 1.0), p(0.0, 0.45), p(-1.0, 0.45)], Color32::from_rgb(70, 80, 92), Stroke::NONE));
            }
            if alignment == GumballAlignment::View {
                painter.circle_stroke(o, 3.0, blue);
            } else {
                painter.line_segment([o, z], blue);
            }
            painter.line_segment([o, x], red);
            painter.line_segment([o, y], green);
            let letter = match alignment {
                GumballAlignment::World => "W",
                GumballAlignment::Object => "O",
                GumballAlignment::Normal => "N",
                GumballAlignment::View => "V",
                GumballAlignment::CPlane => "C",
                GumballAlignment::Shape => "S",
                GumballAlignment::Custom => "U",
            };
            painter.text(p(0.75, -0.75), egui::Align2::CENTER_CENTER, letter, egui::FontId::proportional(10.0), if on { HOT } else { INK });
        }
        Icon::PickAxes => {
            let o = p(-0.7, 0.7);
            painter.line_segment([o, p(0.6, 0.7)], Stroke::new(1.8, Color32::from_rgb(220, 60, 60)));
            painter.line_segment([o, p(-0.7, -0.6)], Stroke::new(1.8, Color32::from_rgb(60, 190, 80)));
            painter.circle_filled(p(0.6, 0.7), 2.5, HOT);
            painter.circle_filled(p(-0.7, -0.6), 2.5, HOT);
            // A pointer arrow: the axes are clicked in the view.
            let t = p(0.35, -0.85);
            painter.add(egui::Shape::convex_polygon(vec![t, t + Vec2::new(0.0, 9.0), t + Vec2::new(6.0, 6.0)], INK, Stroke::NONE));
        }
        Icon::Pivot(pivot) => {
            let dot = |q: Pos2, filled: bool| {
                if filled {
                    painter.circle_filled(q, 2.2, INK);
                } else {
                    painter.circle_stroke(q, 2.2, faint);
                }
            };
            match pivot {
                GumballPivot::Bounds => {
                    painter.rect_stroke(square, 0.0, faint, egui::StrokeKind::Middle);
                    for q in [p(-1.0, -1.0), p(1.0, -1.0), p(-1.0, 1.0), p(1.0, 1.0)] {
                        dot(q, false);
                    }
                    painter.circle_filled(c, 3.0, HOT);
                }
                GumballPivot::Median => {
                    for q in [p(-0.9, 0.6), p(0.8, 0.9), p(0.4, -0.9), p(-0.5, -0.4)] {
                        dot(q, true);
                    }
                    painter.circle_filled(p(-0.05, 0.05), 3.0, HOT);
                }
                GumballPivot::Active => {
                    for q in [p(-0.9, 0.6), p(0.8, 0.9), p(-0.5, -0.4)] {
                        dot(q, true);
                    }
                    painter.circle_stroke(p(0.5, -0.6), 4.0, Stroke::new(1.6, HOT));
                    painter.circle_filled(p(0.5, -0.6), 2.0, HOT);
                }
                GumballPivot::Individual => {
                    for q in [p(-0.6, -0.5), p(0.6, -0.5), p(0.0, 0.6)] {
                        painter.circle_stroke(q, 4.0, faint);
                        painter.circle_filled(q, 2.0, HOT);
                    }
                }
            }
        }
        Icon::Select(operation) => {
            let hot1 = Stroke::new(2.0, HOT);
            match operation {
                Operation::Loop => {
                    painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(r * 1.05, r * 0.55), hot1));
                    painter.line_segment([p(-0.5, -1.0), p(-0.5, 1.0)], faint);
                    painter.line_segment([p(0.5, -1.0), p(0.5, 1.0)], faint);
                }
                Operation::Ring => {
                    painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(r * 1.05, r * 0.55), faint));
                    for x in [-0.75f32, -0.25, 0.25, 0.75] {
                        let h = 0.55 * (1.0 - x * x).sqrt();
                        painter.line_segment([p(x, -h - 0.35), p(x, h + 0.35)], hot1);
                    }
                }
                Operation::Grow | Operation::Shrink => {
                    painter.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 0.7)), 0.0, HOT);
                    let out = operation == Operation::Grow;
                    for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                        let (a, b) = if out { (0.5, 1.05) } else { (1.05, 0.55) };
                        let tip = p(dx * b, dy * b);
                        painter.line_segment([p(dx * a, dy * a), tip], ink);
                        let side = Vec2::new(-dy, dx) * 2.5;
                        let back = Vec2::new(dx, dy) * if out { 3.0 } else { -3.0 };
                        painter.add(egui::Shape::convex_polygon(vec![tip, tip - back + side, tip - back - side], INK, Stroke::NONE));
                    }
                }
                Operation::Step(_) => {}
            }
        }
        Icon::PointsOnSurface => {
            let points: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let t = i as f32 / 20.0;
                    p(-1.0 + 2.0 * t, 0.5 - 1.1 * (std::f32::consts::PI * t).sin())
                })
                .collect();
            painter.add(egui::Shape::line(points, ink));
            for (x, y) in [(-1.0f32, 1.0f32), (0.0, -1.1), (1.0, 1.0)] {
                painter.circle_stroke(p(x, y), 2.0, faint);
            }
            for t in [0.15f32, 0.5, 0.85] {
                painter.circle_filled(p(-1.0 + 2.0 * t, 0.5 - 1.1 * (std::f32::consts::PI * t).sin()), 2.6, if on { HOT } else { INK });
            }
        }
        Icon::SmoothBox => {
            painter.rect_stroke(square, 0.0, if on { faint } else { ink }, egui::StrokeKind::Middle);
            painter.circle_stroke(c, r * 0.9, if on { ink } else { faint });
        }
        Icon::SmoothPoints => {
            let wave: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    p(-1.0 + 2.0 * t, -0.35 + 0.45 * (std::f32::consts::TAU * 1.5 * t).sin())
                })
                .collect();
            painter.add(egui::Shape::line(wave, faint));
            painter.line_segment([p(-1.0, 0.75), p(1.0, 0.75)], ink);
            painter.line_segment([p(0.0, 0.1), p(0.0, 0.55)], ink);
        }
        Icon::HotKeys => {
            painter.rect_stroke(square, 2.0, if on { Stroke::new(1.6, HOT) } else { ink }, egui::StrokeKind::Middle);
            painter.text(c, egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(11.0), if on { HOT } else { INK });
        }
        Icon::Region(tool) => {
            let dash = Stroke::new(1.2, if on { HOT } else { INK });
            match tool {
                ClaySelectTool::Box => {
                    let b = Rect::from_two_pos(p(-1.0, -0.8), p(1.0, 0.8));
                    for (a, z) in [(b.left_top(), b.right_top()), (b.right_top(), b.right_bottom()), (b.right_bottom(), b.left_bottom()), (b.left_bottom(), b.left_top())] {
                        for k in 0..4 {
                            let t0 = k as f32 / 4.0;
                            painter.line_segment([a.lerp(z, t0), a.lerp(z, t0 + 0.14)], dash);
                        }
                    }
                    painter.circle_filled(p(-0.35, 0.1), 2.0, FAINT);
                    painter.circle_filled(p(0.4, -0.2), 2.0, FAINT);
                }
                ClaySelectTool::Lasso => {
                    let points: Vec<Pos2> = (0..=24)
                        .map(|i| {
                            let a = std::f32::consts::TAU * i as f32 / 24.0;
                            let k = 1.0 + 0.18 * (3.0 * a).sin();
                            p(0.95 * k * a.cos(), 0.7 * k * a.sin() - 0.15)
                        })
                        .collect();
                    painter.add(egui::Shape::line(points, dash));
                    painter.add(egui::Shape::line(vec![p(0.3, 0.45), p(0.1, 0.85), p(0.45, 1.05)], dash));
                }
                ClaySelectTool::Paint => {
                    painter.circle_stroke(p(0.2, -0.2), r * 0.75, dash);
                    painter.circle_filled(p(0.2, -0.2), 1.6, if on { HOT } else { INK });
                    painter.add(egui::Shape::line(vec![p(-1.0, 1.0), p(-0.6, 0.55), p(-0.45, 0.35)], Stroke::new(2.0, FAINT)));
                }
            }
        }
        Icon::Prim(kind) => match kind {
            "box" => {
                let f = Rect::from_two_pos(p(-1.0, -0.5), p(0.5, 1.0));
                painter.rect_stroke(f, 0.0, ink, egui::StrokeKind::Middle);
                painter.line_segment([p(-1.0, -0.5), p(-0.5, -1.0)], ink);
                painter.line_segment([p(0.5, -0.5), p(1.0, -1.0)], ink);
                painter.line_segment([p(0.5, 1.0), p(1.0, 0.5)], ink);
                painter.line_segment([p(-0.5, -1.0), p(1.0, -1.0)], ink);
                painter.line_segment([p(1.0, -1.0), p(1.0, 0.5)], ink);
            }
            "sphere" => {
                painter.circle_stroke(c, r, ink);
                painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(r, r * 0.35), faint));
            }
            "cylinder" => {
                painter.add(egui::Shape::ellipse_stroke(p(0.0, -0.75), Vec2::new(r * 0.8, r * 0.28), ink));
                painter.add(egui::Shape::ellipse_stroke(p(0.0, 0.75), Vec2::new(r * 0.8, r * 0.28), ink));
                painter.line_segment([p(-0.8, -0.75), p(-0.8, 0.75)], ink);
                painter.line_segment([p(0.8, -0.75), p(0.8, 0.75)], ink);
            }
            "cone" => {
                painter.add(egui::Shape::ellipse_stroke(p(0.0, 0.75), Vec2::new(r * 0.85, r * 0.28), ink));
                painter.line_segment([p(-0.85, 0.75), p(0.0, -1.0)], ink);
                painter.line_segment([p(0.85, 0.75), p(0.0, -1.0)], ink);
            }
            "torus" => {
                painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(r * 1.1, r * 0.6), ink));
                painter.add(egui::Shape::ellipse_stroke(c, Vec2::new(r * 0.45, r * 0.2), ink));
            }
            _ => {
                let q = [p(-1.0, 0.6), p(0.4, 0.6), p(1.0, -0.6), p(-0.4, -0.6)];
                painter.add(egui::Shape::closed_line(q.to_vec(), ink));
                painter.line_segment([p(-0.3, 0.6), p(0.3, -0.6)], faint);
                painter.line_segment([p(-0.7, 0.0), p(0.7, 0.0)], faint);
            }
        },
        Icon::Dock => {
            painter.rect_stroke(square, 1.0, ink, egui::StrokeKind::Middle);
            painter.rect_filled(Rect::from_two_pos(p(-1.0, 0.45), p(1.0, 1.0)), 0.0, INK);
        }
        Icon::Close => {
            painter.line_segment([p(-0.6, -0.6), p(0.6, 0.6)], ink);
            painter.line_segment([p(0.6, -0.6), p(-0.6, 0.6)], ink);
        }
        Icon::Grip => {
            for y in [-0.6, 0.0, 0.6] {
                for x in [-0.25, 0.25] {
                    painter.circle_filled(p(x, y), 1.4, FAINT);
                }
            }
        }
    }
}

fn icon_button(ui: &mut egui::Ui, icon: Icon, selected: bool, on: bool, tip: &str) -> egui::Response {
    // Not focusable: a clicked Hub button must not keep the keyboard, or the next Enter (meant
    // for a typed command) re-clicks whichever button now sits at that place in the bar, e.g.
    // the cage/smooth toggle once Hub off has shrunk the bar, and the typed command is lost.
    let sense = if icon == Icon::Grip { Sense::CLICK | Sense::DRAG } else { Sense::CLICK };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SIZE), sense);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if selected {
            painter.rect_filled(rect.shrink(1.0), 3.0, Color32::from_rgb(60, 82, 110));
            painter.rect_stroke(rect.shrink(1.0), 3.0, Stroke::new(1.0, Color32::from_rgb(120, 160, 210)), egui::StrokeKind::Inside);
        } else if response.hovered() {
            painter.rect_filled(rect.shrink(1.0), 3.0, Color32::from_rgb(52, 58, 64));
        }
        paint(painter, rect, icon, on);
    }
    response.on_hover_text(tip)
}

#[derive(Default)]
struct Clicks {
    pick: Option<PickKind>,
    mode: Option<Mode>,
    hub: bool,
    smooth: bool,
    /// The clicked command runs to the end at once (its prompt's default, Enter).
    run_now: bool,
    hotkeys: bool,
    axes: Option<GumballAlignment>,
    pick_axes: bool,
    pivot: Option<GumballPivot>,
    multiple: bool,
    select: Option<Operation>,
    points_on_surface: bool,
    /// The Hub's Smooth button: open the strength slider (or apply when it is open).
    smooth_points: bool,
    smooth_set: Option<f64>,
    smooth_apply: bool,
    smooth_cancel: bool,
    region: Option<ClaySelectTool>,
    gumball_switch: bool,
    command: Option<&'static str>,
    dock: bool,
    close: bool,
    grip_drag: Option<Pos2>,
    grip_released: bool,
}

impl MatrixApp {
    /// The toolbar's state, for tests.
    pub fn clay_toolbar(&self) -> ClayToolbar {
        self.clay_toolbar
    }

    pub fn set_clay_toolbar(&mut self, open: bool, hub_on: bool, dock: ClayDock) {
        self.clay_toolbar.open = open;
        self.clay_toolbar.hub_on = hub_on;
        self.clay_toolbar.dock = dock;
    }

    /// Hub off (or the panel closed): the picked cage points / edges / faces are let go, so
    /// no cage wire, part highlight or part gumball stays on screen; the cage object itself
    /// stays selected as an ordinary object.
    fn clay_hub_off(&mut self) {
        self.controller.clear_cage_manipulator();
        if !self.controller.subselection().is_empty() {
            self.controller.clear_subselection();
        }
    }

    /// The Hub's hot keys (A S D F, W E R, T) win over the idle End snap key.
    pub(super) fn clay_hub_owns_keys(&self) -> bool {
        self.clay_toolbar.open && self.clay_toolbar.hub_on && self.clay_hotkeys
    }

    /// TSClayHub (its own command, like Clayoo's Clay Edit) opens the panel with the Hub on,
    /// whatever is selected.
    fn clay_toolbar_follow_commands(&mut self) {
        if self.controller.take_clay_hub_request() {
            self.clay_toolbar.open = true;
            self.clay_toolbar.hub_on = true;
        }
    }

    /// Keeps the cage editing in step with the Hub: while it is on, a selected cage is edited
    /// in the Hub's modes (selecting a cage after choosing a mode, or switching the Hub off
    /// and on again, picks up where it was).
    fn clay_toolbar_sync(&mut self) {
        if let Some(setting) = self.controller.cage_manipulator_setting() {
            self.clay_toolbar.want = Some(setting);
        }
        if !self.clay_toolbar.open || !self.clay_toolbar.hub_on || self.controller.is_running()
            || self.controller.addon_session().is_some() || !self.controller.clay_cages_selected()
        {
            return;
        }
        let want = self.clay_toolbar.want.unwrap_or((Mode::Move, PickKind::Object));
        if self.controller.cage_manipulator_setting() != Some(want) || self.controller.cage_manipulator_mode().is_none() {
            let _ = self.controller.clay_hud_set(Some(want.0), Some(want.1));
        }
    }

    /// Matrix 9 Clayoo hot keys while the Hub is on: A S D F pick vertices / edges / faces /
    /// object, W E R the preferred gumball handle (hold ` to type a command instead).
    fn clay_hotkeys_input(&self, ctx: &egui::Context, clicks: &mut Clicks) {
        if !self.clay_hotkeys || egui::Popup::is_any_open(ctx) || ctx.input(|i| i.key_down(Key::Backtick)) {
            return;
        }
        let take = |key: Key, letter: &str| {
            ctx.input_mut(|i| {
                let hit = i.consume_key(Modifiers::NONE, key);
                if hit {
                    i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t.eq_ignore_ascii_case(letter)));
                }
                hit
            })
        };
        for (key, letter, kind) in [(Key::A, "a", PickKind::Vertex), (Key::S, "s", PickKind::Edge), (Key::D, "d", PickKind::Face), (Key::F, "f", PickKind::Object)] {
            if take(key, letter) {
                clicks.pick = Some(kind);
            }
        }
        for (key, letter, mode) in [(Key::W, "w", Mode::Move), (Key::E, "e", Mode::Rotate), (Key::R, "r", Mode::Scale)] {
            if take(key, letter) {
                clicks.mode = Some(mode);
            }
        }
        if take(Key::T, "t") {
            clicks.multiple = true;
        }
        if take(Key::G, "g") {
            clicks.gumball_switch = true;
        }
    }

    pub(super) fn clay_toolbar_ui(&mut self, ctx: &egui::Context) {
        self.clay_toolbar_follow_commands();
        // The control cage shows only while the Hub is on (editing); otherwise, and in
        // Wireframe views, a cage draws its smooth surface's own face curves.
        let wireframe = self.controller.workspace.views.get(&self.controller.workspace.active)
            .is_some_and(|view| view.mode == lamynus_scene::workspace::DisplayMode::Wireframe);
        crate::gpu_viewport::set_cage_wire_smooth(!(self.clay_toolbar.open && self.clay_toolbar.hub_on) || wireframe);
        if !self.clay_toolbar.open || self.f6_open || self.viewport_menu_owns_frame {
            return;
        }
        let views = self.view_rects.values().copied().reduce(|a, b| a.union(b));
        let Some(views) = views else { return };
        self.clay_toolbar_sync();
        let running = self.controller.is_running();
        let ready = self.clay_toolbar.hub_on && !running;
        let mut clicks = Clicks::default();
        if ready {
            self.clay_hotkeys_input(ctx, &mut clicks);
        }
        let (mode, kind) = self.clay_toolbar.want.unwrap_or((Mode::Move, PickKind::Object));
        let alignment = self.controller.gumball_alignment();
        let pivot = self.controller.gumball_pivot_mode();
        let points_on_surface = self.clay_toolbar.points_on_surface;
        let parts = self.controller.cage_component_mode().is_some();
        let hotkeys = self.clay_hotkeys;
        let smoothing = self.controller.addon_session().is_some_and(|s| s.code == SMOOTH_CODE);
        // A Strength= typed at the command line moves the slider too.
        if smoothing && self.clay_toolbar.smooth_synced {
            let live = self.controller.addon_session()
                .and_then(|s| s.reply.options.iter().find(|o| o.name == "Strength"))
                .and_then(|o| o.value.as_deref())
                .and_then(|v| v.trim().parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v > 0.0);
            if let Some(v) = live {
                self.clay_toolbar.smooth_strength = Some(v.clamp(SMOOTH_MIN, SMOOTH_MAX));
            }
        }
        let strength = self.clay_toolbar.smooth_strength.unwrap_or(SMOOTH_DEFAULT);
        let hub_on = self.clay_toolbar.hub_on;
        let region_tool = self.clay_toolbar.select_tool;
        let gumball_on = !self.clay_toolbar.gumball_off;
        let dock = self.clay_toolbar.dock;
        let vertical = matches!(dock, ClayDock::Left | ClayDock::Right);
        let row_one = |ui: &mut egui::Ui, clicks: &mut Clicks| {
            let g = icon_button(ui, Icon::Grip, false, false, "Kéo để dời bảng; thả sát mép dưới / trái / phải vùng view để kẹp vào");
            if g.dragged() {
                clicks.grip_drag = ui.input(|i| i.pointer.latest_pos());
            }
            if g.drag_stopped() {
                clicks.grip_released = true;
            }
            if icon_button(ui, Icon::Hub, hub_on, hub_on, if hub_on { "Tắt Hub TSClay" } else { "Bật Hub TSClay" }).clicked() {
                clicks.hub = true;
            }
            if hub_on {
                ui.separator();
                ui.add_enabled_ui(ready, |ui| {
                    for (k, tip) in [
                        (PickKind::Vertex, "Chọn điểm (A)"),
                        (PickKind::Edge, "Chọn cạnh (S)"),
                        (PickKind::Face, "Chọn mặt (D)"),
                        (PickKind::Object, "Chọn cả vật (F)"),
                    ] {
                        if icon_button(ui, Icon::Pick(k), ready && kind == k, false, tip).clicked() {
                            clicks.pick = Some(k);
                        }
                    }
                });
                ui.separator();
                ui.add_enabled_ui(ready, |ui| {
                    for (m, tip) in [
                        (Mode::Move, "Gumball dời: chỉ mũi tên (W)"),
                        (Mode::Rotate, "Gumball xoay: chỉ vòng xoay (E)"),
                        (Mode::Scale, "Gumball co giãn: chỉ ô scale (R)"),
                    ] {
                        if icon_button(ui, Icon::Gumball(m), ready && mode == m, false, tip).clicked() {
                            clicks.mode = Some(m);
                        }
                    }
                });
                let tip = if gumball_on {
                    "Tắt gumball (G). Bấm lại để bật. Khi Hub bật, gumball dùng cho lồng, curve, surface và điểm điều khiển."
                } else {
                    "Bật gumball (G)"
                };
                if icon_button(ui, Icon::GumballSwitch, gumball_on, gumball_on, tip).clicked() {
                    clicks.gumball_switch = true;
                }
                ui.separator();
                ui.add_enabled_ui(ready && parts, |ui| {
                    for (op, tip) in [
                        (Operation::Loop, "Chọn vòng (Loop) theo phần đang chọn"),
                        (Operation::Ring, "Chọn vành (Ring) theo cạnh đang chọn"),
                        (Operation::Grow, "Nới vùng chọn (Grow)"),
                        (Operation::Shrink, "Thu vùng chọn (Shrink)"),
                    ] {
                        if icon_button(ui, Icon::Select(op), false, false, tip).clicked() {
                            clicks.select = Some(op);
                        }
                    }
                });
                ui.separator();
                for (t, tip) in [
                    (ClaySelectTool::Box, "Chọn vùng hộp: kéo trái → phải chọn phần nằm trọn trong hộp, phải → trái chọn cả phần chạm hộp (điểm luôn phải nằm trong). Shift thêm, Ctrl bớt."),
                    (ClaySelectTool::Lasso, "Chọn vùng lasso: vẽ vòng tự do quanh phần cần chọn (chọn phần nằm trọn trong vòng). Shift thêm, Ctrl bớt."),
                    (ClaySelectTool::Paint, "Cọ tròn: kéo cọ qua lồng để tô chọn mọi điểm / cạnh / mặt cọ đi qua. Shift thêm, Ctrl bớt."),
                ] {
                    if icon_button(ui, Icon::Region(t), region_tool == t, region_tool == t, tip).clicked() {
                        clicks.region = Some(t);
                    }
                }
                ui.separator();
                if icon_button(ui, Icon::SmoothBox, false, false, "Bản mịn / lồng (Tab)").clicked() {
                    clicks.smooth = true;
                }
                if icon_button(ui, Icon::SmoothPoints, smoothing, smoothing, "Smooth (Blender): mở thanh trượt độ mượt cho điểm / cạnh / mặt đang chọn (không chọn = cả vật); kéo để xem trước, Enter hoặc Áp dụng để làm").clicked() {
                    clicks.smooth_points = true;
                }
                if icon_button(ui, Icon::PointsOnSurface, points_on_surface, points_on_surface, "Points on Surface: hiện và chọn điểm lồng ngay trên bề mặt mịn").clicked() {
                    clicks.points_on_surface = true;
                }
                ui.separator();
                if icon_button(ui, Icon::HotKeys, hotkeys, hotkeys, "Phím tắt Clayoo: A S D F, W E R, Tab. Giữ phím ` để gõ lệnh.").clicked() {
                    clicks.hotkeys = true;
                }
            }
            ui.separator();
            if icon_button(ui, Icon::Dock, dock != ClayDock::Floating, false, "Kẹp bảng: nổi → dưới view → dọc trái → dọc phải").clicked() {
                clicks.dock = true;
            }
            if icon_button(ui, Icon::Close, false, false, "Đóng bảng TSClay (gọi lại bằng TSClayHub)").clicked() {
                clicks.close = true;
            }
        };
        // The second row: axes and pivot (Blender), then the primitives.
        let row_two = |ui: &mut egui::Ui, clicks: &mut Clicks| {
            // Blender's Transform Orientation, one icon each, right in the Hub.
            for (a, tip) in [
                (GumballAlignment::World, "Trục World (Global): trục thế giới"),
                (GumballAlignment::Object, "Trục Object (Local): trục của vật"),
                (GumballAlignment::Normal, "Trục Normal: Z theo pháp tuyến của mặt / cạnh / điểm đang chọn"),
                (GumballAlignment::View, "Trục View: theo màn hình (X phải, Y lên, Z hướng về mắt)"),
                (GumballAlignment::CPlane, "Trục CPlane: mặt phẳng dựng của view"),
                (GumballAlignment::Shape, "Trục Shape: theo khối, cạnh dài nhất là X"),
                (GumballAlignment::Custom, "Trục Custom: trục đã bấm chọn"),
            ] {
                if icon_button(ui, Icon::Align(a), alignment == a, alignment == a, tip).clicked() {
                    clicks.axes = Some(a);
                }
            }
            if icon_button(ui, Icon::PickAxes, false, false, "Bấm chọn trục Custom trong view: điểm X, rồi điểm Y; Z tự tính").clicked() {
                clicks.pick_axes = true;
            }
            ui.separator();
            // Blender's Pivot Point; Individual is the Multiple Gumball (T).
            for (v, tip) in [
                (GumballPivot::Bounds, "Tâm: giữa khung bao phần đang chọn"),
                (GumballPivot::Median, "Tâm: trung bình các điểm đang chọn (Median)"),
                (GumballPivot::Active, "Tâm: phần chọn sau cùng (Active)"),
                (GumballPivot::Individual, "Multiple Gumball (T): mỗi phần xoay / co giãn quanh tâm riêng của nó"),
            ] {
                if icon_button(ui, Icon::Pivot(v), pivot == v, false, tip).clicked() {
                    clicks.pivot = Some(v);
                }
            }
                ui.separator();
            for (code, prim, tip) in [
                ("TSClayBox", "box", "Hộp"),
                ("TSClaySphere", "sphere", "Cầu"),
                ("TSClayCylinder", "cylinder", "Trụ"),
                ("TSClayCone", "cone", "Nón"),
                ("TSClayTorus", "torus", "Xuyến"),
                ("TSClayPlane", "plane", "Mặt phẳng"),
            ] {
                if icon_button(ui, Icon::Prim(prim), false, false, tip).clicked() {
                    clicks.command = Some(code);
                }
            }
        };
        let frame = egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(34, 38, 43, 240))
            .stroke(Stroke::new(1.0, Color32::from_rgb(78, 86, 94)))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::same(3));
        let id = egui::Id::new("tsclay-toolbar");
        let area = egui::Area::new(id).order(egui::Order::Foreground).movable(false);
        let area = match dock {
            ClayDock::Floating => area.current_pos(self.clay_toolbar.floating_at.unwrap_or(views.left_top() + Vec2::new(6.0, 24.0))),
            ClayDock::Bottom => area.pivot(egui::Align2::LEFT_BOTTOM).current_pos(views.left_bottom() + Vec2::new(2.0, -2.0)),
            ClayDock::Left => area.current_pos(views.left_top() + Vec2::new(2.0, 2.0)),
            ClayDock::Right => area.pivot(egui::Align2::RIGHT_TOP).current_pos(views.right_top() + Vec2::new(-2.0, 2.0)),
        };
        let shown = area.show(ctx, |ui| {
            frame.show(ui, |ui| {
                // Two rows under the views, two columns beside them.
                if vertical {
                    ui.horizontal_top(|ui| {
                        // Narrow columns: a separator would otherwise take the whole width.
                        ui.vertical(|ui| {
                            ui.set_max_width(SIZE + 2.0);
                            row_one(ui, &mut clicks)
                        });
                        if hub_on {
                            ui.vertical(|ui| {
                                ui.set_max_width(SIZE + 2.0);
                                row_two(ui, &mut clicks)
                            });
                        }
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| row_one(ui, &mut clicks));
                        if hub_on {
                            ui.horizontal(|ui| row_two(ui, &mut clicks));
                        }
                    });
                }
            });
        });
        let size = shown.response.rect.size();
        // The Smooth slider: open while TSClaySmooth runs from the Hub. Dragging previews the
        // result live; Enter / Áp dụng applies it, Esc / Huỷ leaves the cage as it was.
        if smoothing && hub_on {
            let bar = shown.response.rect;
            let panel = egui::Area::new(egui::Id::new("tsclay-smooth-slider")).order(egui::Order::Foreground).movable(false);
            let panel = if dock == ClayDock::Bottom {
                panel.pivot(egui::Align2::LEFT_BOTTOM).current_pos(bar.left_top() + Vec2::new(0.0, -4.0))
            } else if dock == ClayDock::Right {
                panel.pivot(egui::Align2::RIGHT_TOP).current_pos(bar.left_top() + Vec2::new(-4.0, 0.0))
            } else if dock == ClayDock::Left {
                panel.current_pos(bar.right_top() + Vec2::new(4.0, 0.0))
            } else {
                panel.current_pos(bar.left_bottom() + Vec2::new(0.0, 4.0))
            };
            panel.show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Độ mượt");
                        let mut v = strength;
                        let r = super::builder_panel::range_slider(ui, &mut v, SMOOTH_MIN, SMOOTH_MAX, SMOOTH_MIN);
                        if r.changed() {
                            clicks.smooth_set = Some(v);
                        }
                        ui.monospace(format!("{:>5}", strength_text(v)));
                        if ui.add(egui::Button::new("Áp dụng").sense(Sense::CLICK)).on_hover_text("Làm mượt với độ này (Enter)").clicked() {
                            clicks.smooth_apply = true;
                        }
                        if ui.add(egui::Button::new("Huỷ").sense(Sense::CLICK)).on_hover_text("Bỏ, giữ lồng như cũ (Esc)").clicked() {
                            clicks.smooth_cancel = true;
                        }
                    });
                });
            });
        }
        if clicks.smooth_points {
            if smoothing {
                clicks.smooth_apply = true;
            } else if !running {
                let result = self.controller.submit(SMOOTH_CODE);
                self.feedback(result);
            }
            self.focus_cmd = true;
        }
        // However Smooth was started (this button or typed), it starts at the slider's
        // strength, so the slider and the preview always agree.
        let smoothing_now = self.controller.addon_session().is_some_and(|s| s.code == SMOOTH_CODE);
        if !smoothing_now {
            self.clay_toolbar.smooth_synced = false;
        } else if !self.clay_toolbar.smooth_synced && hub_on {
            self.clay_toolbar.smooth_synced = true;
            if clicks.smooth_set.is_none() {
                let result = self.controller.submit(&format!("Strength={}", strength_text(strength)));
                self.feedback(result);
            }
        }
        if let Some(v) = clicks.smooth_set {
            let v = v.clamp(SMOOTH_MIN, SMOOTH_MAX);
            self.clay_toolbar.smooth_strength = Some(v);
            if smoothing {
                let result = self.controller.submit(&format!("Strength={}", strength_text(v)));
                self.feedback(result);
            }
        }
        if clicks.smooth_apply && smoothing {
            let result = self.controller.submit("");
            self.feedback(result);
            self.focus_cmd = true;
        }
        if clicks.smooth_cancel && smoothing {
            self.controller.cancel();
            self.focus_cmd = true;
        }
        if let Some(pointer) = clicks.grip_drag {
            // The grip sits at the strip's start: keep it under the pointer.
            self.clay_toolbar.dock = ClayDock::Floating;
            self.clay_toolbar.floating_at = Some(pointer - Vec2::splat(SIZE * 0.5 + 3.0));
        }
        if clicks.grip_released {
            let r = shown.response.rect;
            const SNAP: f32 = 28.0;
            self.clay_toolbar.dock = if (r.bottom() - views.bottom()).abs() < SNAP {
                ClayDock::Bottom
            } else if (r.left() - views.left()).abs() < SNAP {
                ClayDock::Left
            } else if (r.right() - views.right()).abs() < SNAP {
                ClayDock::Right
            } else {
                ClayDock::Floating
            };
        }
        let _ = size;
        if clicks.dock {
            self.clay_toolbar.dock = match dock {
                ClayDock::Floating => ClayDock::Bottom,
                ClayDock::Bottom => ClayDock::Left,
                ClayDock::Left => ClayDock::Right,
                ClayDock::Right => ClayDock::Floating,
            };
        }
        if clicks.close {
            self.clay_toolbar.open = false;
            self.clay_hub_off();
        }
        if clicks.hub {
            self.clay_toolbar.hub_on = !hub_on;
            if hub_on {
                // Off: cages go back to ordinary objects; the modes are kept for next time.
                self.clay_hub_off();
            }
            // Typing goes straight back to the command line, as after any Matrix button.
            self.focus_cmd = true;
        }
        if clicks.hotkeys {
            self.clay_hotkeys = !hotkeys;
        }
        if clicks.gumball_switch {
            self.clay_toolbar.gumball_off = gumball_on;
            self.status.info(if gumball_on { "Gumball: off" } else { "Gumball: on" });
            self.focus_cmd = true;
        }
        if let Some(t) = clicks.region {
            self.clay_toolbar.select_tool = t;
            // A region tool picks parts: from Object mode it switches to points.
            if kind == PickKind::Object {
                clicks.pick = Some(PickKind::Vertex);
            }
            self.focus_cmd = true;
        }
        if let Some(a) = clicks.axes {
            self.controller.set_gumball_alignment(a);
        }
        if clicks.multiple {
            clicks.pivot = Some(if pivot == GumballPivot::Individual { GumballPivot::Bounds } else { GumballPivot::Individual });
        }
        if let Some(v) = clicks.pivot {
            self.controller.set_gumball_pivot_mode(v);
        }
        if clicks.points_on_surface {
            self.clay_toolbar.points_on_surface = !points_on_surface;
        }
        if let Some(op) = clicks.select {
            let result = self.controller.select_cage_components(op);
            self.feedback(result);
        }
        if clicks.pick_axes {
            let result = self.controller.submit(crate::session::tspline_manipulator::GUMBALL_AXIS);
            self.feedback(result);
        }
        if ready && (clicks.pick.is_some() || clicks.mode.is_some()) {
            let want = (clicks.mode.unwrap_or(mode), clicks.pick.unwrap_or(kind));
            self.clay_toolbar.want = Some(want);
            if self.controller.clay_cages_selected() && self.controller.addon_session().is_none() {
                let result = self.controller.clay_hud_set(Some(want.0), Some(want.1));
                self.feedback(result);
            }
        }
        if clicks.smooth {
            let result = self.controller.submit("TSClaySmoothToggle");
            self.feedback(result);
        }
        if let Some(code) = clicks.command {
            if !running {
                let mut result = self.controller.submit(code);
                if result.is_ok() && clicks.run_now
                    && self.controller.addon_session().is_some_and(|s| s.code == code)
                {
                    result = self.controller.submit("");
                }
                self.feedback(result);
            }
        }
    }
}
