// SPDX-License-Identifier: LGPL-2.1-or-later
//! Curve-driven jewelry builders: Text on Curve, Rope, and Jump Ring.
use super::{AXIS, HandleSpec, built_with, curves, on_rail, ring_radius};
use lamynus_addon_abi::session::{Event, Geo, Vec3, add, cross, dot, fmt, scale, sub, unit};
use lamynus_addon_geom::mesh::{self, Frame, Mesh};
use lamynus_addon_geom::path::Path;
use lamynus_addon_geom::shapes;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const RED: [u8; 3] = [242, 68, 68];

// ---- Text on curve ---------------------------------------------------------------------------

/// Stroke text laid along a path: each letter upright on the curve (x along, y = `up`).
pub fn text_along(
    path: &Path,
    text: &str,
    height: f64,
    spacing: f64,
    start: f64,
    up: Option<Vec3>,
    flip: bool,
) -> Vec<Vec<Vec3>> {
    let w = height * 0.65;
    let mut s = start;
    let mut out = Vec::new();
    for ch in text.chars() {
        if s > path.length() + 1e-9 {
            break;
        }
        let f = path.frame(s + w / 2.0, up);
        let (ux, uy) = (f.x, if flip { scale(f.z, -1.0) } else { f.z });
        for stroke in shapes::glyph(ch) {
            out.push(
                stroke
                    .iter()
                    .map(|p| {
                        add(
                            f.origin,
                            add(scale(ux, (p[0] - 0.5) * w), scale(uy, p[1] * height)),
                        )
                    })
                    .collect(),
            );
        }
        s += w + height * spacing;
    }
    out
}

fn extrude_stroke(pts: &[Vec3], dir: Vec3, stroke_w: f64, depth: f64, both_sides: bool) -> Option<Mesh> {
    if pts.len() < 2 {
        return None;
    }
    let up = unit(dir);
    let (z0, z1) = if both_sides {
        (-depth / 2.0, depth / 2.0)
    } else {
        (0.0, depth)
    };
    let hw = (stroke_w / 2.0).max(0.03);
    let sec = vec![[hw, z0], [hw, z1], [-hw, z1], [-hw, z0]];
    mesh::sweep(pts, false, up, &sec)
}

pub(super) fn text_on_curve(e: &Event) -> lamynus_addon_abi::session::Reply {
    let text = e.text("toc_text", "Lamynus").to_owned();
    let font_other = e.text("toc_font_other", "").trim().to_owned();
    let font_name = if font_other.is_empty() {
        e.text("toc_font", "Arial").to_owned()
    } else {
        font_other
    };
    let h = e.number("toc_height", 2.0).max(0.2);
    let spacing = e.number("toc_spacing", 20.0) / 100.0;
    let align = e.text("toc_align", "left").to_owned();
    let bold = e.flag("toc_bold", false);
    let italic = e.flag("toc_italic", false);
    let orient = e.text("toc_orientation", "bottom").to_owned();
    let angle = e.number("toc_angle", 0.0).to_radians();
    let mirror_x = e.flag("toc_mirror_x", false);
    let mirror_y = e.flag("toc_mirror_y", false) || e.flag("toc_flip", false);
    let legacy_solid = e.settings.get("toc_solid").and_then(|v| v.as_bool());
    let extrusion = match legacy_solid {
        Some(false) => 0.0,
        _ => e.number("toc_extrusion", 0.4).max(0.0),
    };
    let both_sides = e.flag("toc_both_sides", false);
    let stroke_override = e.number("toc_stroke", 0.0);
    let facing = e.text("toc_facing", "cplane").to_owned();
    let start_frac = e.number("toc_start_frac", 0.0).clamp(0.0, 0.98);
    let end_frac = e.number("toc_end_frac", 1.0).clamp(start_frac + 0.02, 1.0);
    let legacy_start = e.settings.get("toc_start").and_then(|v| v.as_f64());

    built_with(e, "Text on Curve", "select a curve, Enter", || {
        let c = curves(e).into_iter().next().ok_or("select a curve")?;
        let path = Path::new(&c.points, c.closed).ok_or("curve")?;
        let len = path.length();
        let s_start = legacy_start.unwrap_or(len * start_frac).clamp(0.0, len);
        if len - s_start <= 1e-6 || len * end_frac <= s_start {
            return Err("choose a longer text span".into());
        }
        let s_end = len * end_frac;
        let span = (s_end - s_start).max(1e-4);

        let chars: Vec<char> = text.chars().collect();
        if chars.iter().all(|ch| ch.is_whitespace()) {
            return Err("enter text".into());
        }
        let y_shift = match orient.as_str() {
            "top" => -1.0,
            "center" => -0.5,
            _ => 0.0,
        };
        let up_hint = if facing == "outward" {
            None
        } else {
            Some(e.plane.normal())
        };
        let (sin_a, cos_a) = angle.sin_cos();

        let out: Vec<Geo> = if let Some((glyphs, total_w)) =
            crate::fonts::layout_text(&text, &font_name, bold, italic, h, spacing)
        {
            let s_base = match align.as_str() {
                "center" => s_start + (span - total_w) * 0.5,
                "right" => s_start + (span - total_w),
                _ => s_start,
            };
            let extra_justify = if align == "justify" && glyphs.len() > 1 {
                ((span - total_w) / (glyphs.len() - 1) as f64).max(0.0)
            } else {
                0.0
            };
            let (z0, z1) = if both_sides {
                (-extrusion / 2.0, extrusion / 2.0)
            } else {
                (0.0, extrusion)
            };
            let mut geos = Vec::new();
            for (idx, (x_glyph, glyph)) in glyphs.iter().enumerate() {
                let sg = s_base + x_glyph + idx as f64 * extra_justify;
                let g_cx = glyph.advance * 0.5;
                let map_pt = |p: [f64; 2], depth: f64| -> Vec3 {
                    let mx = if mirror_x { glyph.advance - p[0] } else { p[0] };
                    let my = if mirror_y { h - p[1] } else { p[1] };
                    let dx = mx - g_cx;
                    let dy = my + y_shift * h;
                    let rx = dx * cos_a - dy * sin_a;
                    let ry = dx * sin_a + dy * cos_a;
                    let s_at = (sg + g_cx + rx).clamp(0.0, len);
                    let f = path.frame(s_at, up_hint);
                    let (base_up, extrude_dir) = if facing == "outward" {
                        (f.z, f.y)
                    } else {
                        (f.y, f.z)
                    };
                    add(f.origin, add(scale(base_up, ry), scale(extrude_dir, depth)))
                };
                if extrusion > 1e-4 {
                    for m in crate::fonts::extrude_glyph_mapped(&glyph.parts, z0, z1, "flat", &map_pt)
                    {
                        geos.push(m.geo("Text", None, None));
                    }
                } else {
                    for contour in &glyph.contours {
                        if contour.len() >= 3 {
                            geos.push(Geo::Polyline {
                                points: contour.iter().map(|&p| map_pt(p, 0.0)).collect(),
                                closed: true,
                            });
                        }
                    }
                }
            }
            geos
        } else {
            let w = h * 0.65;
            let step_base = w + h * spacing;
            let text_w = (chars.len() as f64 * step_base - h * spacing).max(w);
            let (mut s, char_step) = match align.as_str() {
                "center" => (s_start + (span - text_w) * 0.5, step_base),
                "right" => (s_start + (span - text_w), step_base),
                "justify" if chars.len() > 1 => {
                    (s_start, ((span - w) / (chars.len() - 1) as f64).max(w * 0.6))
                }
                _ => (s_start, step_base),
            };
            let mut strokes = Vec::new();
            for ch in &chars {
                let f = path.frame((s + w / 2.0).clamp(0.0, len), up_hint);
                let (base_up, extrude_dir) = if facing == "outward" {
                    (f.z, f.y)
                } else {
                    (f.y, f.z)
                };
                for st in shapes::glyph(*ch) {
                    strokes.push((
                        extrude_dir,
                        st.iter()
                            .map(|p| {
                                let mut lx = if mirror_x { 1.0 - p[0] } else { p[0] };
                                let ly = if mirror_y { 1.0 - p[1] } else { p[1] };
                                if italic {
                                    lx += 0.25 * p[1];
                                }
                                let dx = (lx - 0.5) * w;
                                let dy = (ly + y_shift) * h;
                                let rx = dx * cos_a - dy * sin_a;
                                let ry = dx * sin_a + dy * cos_a;
                                add(f.origin, add(scale(f.x, rx), scale(base_up, ry)))
                            })
                            .collect::<Vec<_>>(),
                    ));
                }
                s += char_step;
            }
            if strokes.is_empty() {
                return Err("no letters to draw (A–Z, 0–9, - . & ♥)".into());
            }

            let base_w = if stroke_override > 0.0 {
                stroke_override
            } else {
                h * 0.14
            };
            let stroke_w = if bold { base_w * 1.55 } else { base_w };
            if extrusion > 1e-4 {
                strokes
                    .iter()
                    .filter_map(|(dir, pts)| {
                        extrude_stroke(pts, *dir, stroke_w, extrusion, both_sides)
                            .map(|m| m.geo("Text", None, None))
                    })
                    .collect()
            } else {
                strokes
                    .into_iter()
                    .map(|(_, pts)| Geo::Polyline {
                        points: pts,
                        closed: false,
                    })
                    .collect()
            }
        };
        if out.is_empty() {
            return Err("no letters to draw".into());
        }
        let n = text.chars().filter(|c| !c.is_whitespace()).count();

        // Red start/end dot VCHs per Matrix 9 Addendum p.90.
        let handles = vec![
            HandleSpec {
                id: "toc_start_frac".into(),
                key: "toc_start_frac".into(),
                label: "Start".into(),
                pos: path.at(s_start),
                axis: path.tangent(s_start),
                value: start_frac,
                min: 0.0,
                max: (end_frac - 0.02).max(0.0),
                scale: 1.0 / len.max(1e-4),
                color: RED,
                kind: "dot",
            },
            HandleSpec {
                id: "toc_end_frac".into(),
                key: "toc_end_frac".into(),
                label: "End".into(),
                pos: path.at(s_end),
                axis: path.tangent(s_end),
                value: end_frac,
                min: (start_frac + 0.02).min(1.0),
                max: 1.0,
                scale: 1.0 / len.max(1e-4),
                color: RED,
                kind: "dot",
            },
        ];

        Ok(super::BuiltReply {
            create: out,
            preview_extra: Vec::new(),
            summary: format!("\"{text}\": {n} letters {} mm ({font_name})", fmt(h)),
            handles,
            delete: Vec::new(),
        })
    })
}

// ---- Rope, jump ring -------------------------------------------------------------------------

/// Strands twisted around a path: `count` strands of radius `wire`, at `radius` from the
/// path, one turn every `pitch` mm.
pub fn rope_strands(
    path: &[Vec3],
    closed: bool,
    count: usize,
    radius: f64,
    pitch: f64,
    up: Vec3,
    steps_per_mm: f64,
) -> Vec<Vec<Vec3>> {
    let Some(p) = Path::new(path, closed) else {
        return Vec::new();
    };
    let len = p.length();
    let mut turns = len / pitch.max(0.1);
    if closed {
        turns = turns.round().max(1.0);
    }
    let n = (len * steps_per_mm).ceil().max(16.0) as usize;
    (0..count)
        .map(|k| {
            let phase = TAU * k as f64 / count as f64;
            (0..if closed { n } else { n + 1 })
                .map(|i| {
                    let s = len * i as f64 / n as f64;
                    let f = p.frame(s, Some(up));
                    let a = phase + TAU * turns * s / len;
                    add(
                        f.origin,
                        add(scale(f.y, radius * a.cos()), scale(f.z, radius * a.sin())),
                    )
                })
                .collect()
        })
        .collect()
}

fn pipe_with_cap(path: &[Vec3], closed: bool, r: f64, segs: usize, cap: &str) -> Option<Mesh> {
    if closed || cap == "flat" {
        return mesh::pipe(path, closed, r, segs);
    }
    let n = segs.max(4);
    if path.len() < 2 {
        return None;
    }
    let count = path.len();
    let tangent = |i: usize| -> Vec3 {
        unit(sub(path[(i + 1).min(count - 1)], path[i.saturating_sub(1)]))
    };
    let t0 = tangent(0);
    let mut x = Frame::new(path[0], t0, [0.0, 0.0, 1.0]).x;
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    let mut frames = Vec::with_capacity(count);
    for (i, &p) in path.iter().enumerate() {
        let t = tangent(i);
        x = unit(sub(x, scale(t, dot(x, t))));
        let y = cross(t, x);
        frames.push((p, t, x, y));
    }

    let circle_at = |center: Vec3, rx: Vec3, ry: Vec3, rad: f64| -> Vec<Vec3> {
        (0..n)
            .map(|j| {
                let a = TAU * j as f64 / n as f64;
                add(center, add(scale(rx, rad * a.cos()), scale(ry, rad * a.sin())))
            })
            .collect()
    };

    if cap == "round" {
        let (p0, t0, x0, y0) = frames[0];
        let dome_steps = 4usize;
        for s in 1..dome_steps {
            let a = FRAC_PI_2 * s as f64 / dome_steps as f64;
            rings.push(circle_at(
                add(p0, scale(t0, -r * a.cos())),
                x0,
                y0,
                r * a.sin(),
            ));
        }
        for &(p, _, x, y) in &frames {
            rings.push(circle_at(p, x, y, r));
        }
        let (p1, t1, x1, y1) = *frames.last().unwrap();
        for s in (1..dome_steps).rev() {
            let a = FRAC_PI_2 * s as f64 / dome_steps as f64;
            rings.push(circle_at(
                add(p1, scale(t1, r * a.cos())),
                x1,
                y1,
                r * a.sin(),
            ));
        }
        return Some(mesh::ring_stack(
            &rings,
            Some(add(p0, scale(t0, -r))),
            Some(add(p1, scale(t1, r))),
        ));
    }

    // cap == "none": open cylindrical tube with no end caps.
    for &(p, _, x, y) in &frames {
        rings.push(circle_at(p, x, y, r));
    }
    let mut m = Mesh::default();
    for ring in &rings {
        m.vertices.extend_from_slice(ring);
    }
    let rc = rings.len();
    let at = |k: usize, j: usize| (k * n + j % n) as u32;
    for k in 0..rc - 1 {
        for j in 0..n {
            let (a, b, c, d) = (at(k, j), at(k, j + 1), at(k + 1, j + 1), at(k + 1, j));
            m.triangles.push([a, b, c]);
            m.triangles.push([a, c, d]);
        }
    }
    Some(m)
}

pub(super) fn rope(e: &Event) -> lamynus_addon_abi::session::Reply {
    let count = e.number("rope_strands", 3.0).round().clamp(1.0, 6.0) as usize;
    let wire = e.number("rope_wire", 0.6).max(0.1);
    let has_twists = e.settings.contains_key("rope_twists");
    let twists = e.number("rope_twists", 12.0).max(0.5);
    let legacy_pitch = e.number("rope_pitch", 3.0).max(0.1);
    let thread_spacing = e.number("rope_spacing", 0.0).max(0.0);
    let cap = e.text("rope_cap", "flat").to_owned();
    let ring_rail_r = super::selected_ring_rail(e);
    let r_ring = ring_rail_r.unwrap_or_else(|| ring_radius(e, "rope"));

    built_with(
        e,
        "Rope",
        "select a curve or enable Ring, Enter",
        || {
            let explicit_curve = curves(e).into_iter().next();
            let (path, closed, up) = match explicit_curve {
                Some(c) => {
                    let up = if c.points.iter().all(|p| p[1].abs() < 1e-6) { AXIS } else { e.plane.normal() };
                    (c.points.clone(), c.closed, up)
                }
                None if !e.flag("rope_ring", false) => return Err("select a curve".into()),
                None => (
                    (0..256)
                        .map(|k| on_rail(r_ring + wire * 1.5, TAU * k as f64 / 256.0).0)
                        .collect(),
                    true,
                    AXIS,
                ),
            };
            let p = Path::new(&path, closed).ok_or("curve")?;
            let len = p.length();
            let pitch = if has_twists || !e.settings.contains_key("rope_pitch") {
                (len / twists.max(0.5)).max(0.15)
            } else {
                legacy_pitch
            };
            let base_r = if count == 1 {
                0.0
            } else {
                wire * 0.5 / (PI / count as f64).sin().max(0.3) * 0.95
            };
            let radius = base_r + thread_spacing;
            let strands = rope_strands(&path, closed, count, radius, pitch, up, 6.0);
            let out: Vec<Geo> = strands
                .iter()
                .filter_map(|s| {
                    pipe_with_cap(s, closed, wire / 2.0, 12, &cap)
                        .map(|m| m.geo("Rope strand", None, None))
                })
                .collect();
            let n = out.len();
            Ok(super::BuiltReply {
                create: out,
                preview_extra: Vec::new(),
                summary: format!("{n} strands {} mm ({cap} cap)", fmt(wire)),
                handles: Vec::new(),
                delete: Vec::new(),
            })
        },
    )
}

pub(super) fn jump_ring(e: &Event) -> lamynus_addon_abi::session::Reply {
    let rail_kind = e.text("jr_rail_profile", "round").to_owned();
    let bend = e.number("jr_curve_bend", 0.6);
    let has_rail_axes =
        e.settings.contains_key("jr_rail_height") || e.settings.contains_key("jr_rail_width");
    let has_legacy_diam = e.settings.contains_key("jr_diameter");
    let d = e.number("jr_diameter", 5.0).max(0.5);
    let ratio = e.number("jr_ratio", 100.0) / 100.0;
    let rail_h = e.number("jr_rail_height", d).max(0.5);
    let rail_w = e.number("jr_rail_width", d * ratio).max(0.5);
    let wire = e.number("jr_wire", 0.8).max(0.1);
    let width = e.number("jr_width", 0.8).max(0.1);
    let inside = e.text("jr_shape", "inside") == "inside";
    let section = e.text("jr_profile", "round").to_owned();

    built_with(
        e,
        "Jump Ring",
        "adjust in the builder, Enter to create",
        || {
            let (dx, dy) = if has_rail_axes || !has_legacy_diam {
                let y = if matches!(rail_kind.as_str(), "oval" | "curved_oval")
                    && (rail_w - rail_h).abs() < 1e-6
                {
                    rail_h * 1.35
                } else {
                    rail_w
                };
                (rail_h, y)
            } else {
                let eff_ratio = if matches!(rail_kind.as_str(), "oval" | "curved_oval")
                    && (ratio - 1.0).abs() < 1e-6
                {
                    1.35
                } else {
                    ratio
                };
                (d, d * eff_ratio)
            };
            let curved = matches!(rail_kind.as_str(), "curved_round" | "curved_oval");
            let (a, b) = if inside {
                ((dx + wire) / 2.0, (dy + wire) / 2.0)
            } else {
                ((dx - wire) / 2.0, (dy - wire) / 2.0)
            };
            let rail: Vec<Vec3> = (0..96)
                .map(|k| {
                    let t = TAU * k as f64 / 96.0;
                    let z = if curved { bend * (2.0 * t).cos() } else { 0.0 };
                    e.plane.at(a.max(0.2) * t.cos(), b.max(0.2) * t.sin(), z)
                })
                .collect();
            // Sweep coordinates are radial then axial. Use the same radial
            // thickness for the inside/outside offset across all profiles.
            let sec: Vec<[f64; 2]> = match section.as_str() {
                "square" => vec![
                    [wire / 2.0, -width / 2.0],
                    [wire / 2.0, width / 2.0],
                    [-wire / 2.0, width / 2.0],
                    [-wire / 2.0, -width / 2.0],
                ],
                "half_round" => (0..=12)
                    .map(|k| {
                        let angle = PI * k as f64 / 12.0;
                        [wire / 2.0 * angle.cos(), width * angle.sin()]
                    }).collect(),
                _ => (0..16)
                    .map(|k| {
                        let t = TAU * k as f64 / 16.0;
                        [wire / 2.0 * t.cos(), width / 2.0 * t.sin()]
                    })
                    .collect(),
            };
            let m = mesh::sweep(&rail, true, e.plane.normal(), &sec).ok_or("jump ring")?;
            Ok(super::BuiltReply {
                create: vec![m.geo("Jump ring", None, None)],
                preview_extra: Vec::new(),
                summary: format!(
                    "{} × {} mm {}, wire {} ({rail_kind})",
                    fmt(dx),
                    fmt(dy),
                    if inside { "inside" } else { "outside" },
                    fmt(wire)
                ),
                handles: Vec::new(),
                delete: Vec::new(),
            })
        },
    )
}
