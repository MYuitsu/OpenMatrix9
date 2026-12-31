// SPDX-License-Identifier: LGPL-2.1-or-later
//! Ornament & finishing builders: Pattern Builder (1..40), Nautilus Builder, Mill Work, Mill Area.
use super::{HandleSpec, built_with, curves};
use lamynus_addon_abi::session::{
    Event, Geo, IDENTITY, Input, ObjectMatrix, Reply, TransformOp, Vec3, add, compose, fmt,
    mirror, scale, sub, translation, unit,
};
use lamynus_addon_geom::mesh::{self, Frame, Mesh};
use lamynus_addon_geom::path::Path;
use serde_json::json;
use std::f64::consts::{PI, TAU};

const YELLOW: [u8; 3] = [248, 210, 78];
const RED: [u8; 3] = [242, 84, 76];
const BLUE: [u8; 3] = [97, 166, 255];
const WHITE: [u8; 3] = [240, 240, 240];

fn rot_plane(e: &Event, angle: f64) -> [f64; 16] {
    let n = e.plane.normal();
    let o = e.plane.origin;
    let (s, c) = angle.sin_cos();
    let rx = add(scale(e.plane.x, c), scale(e.plane.y, s));
    let ry = add(scale(e.plane.x, -s), scale(e.plane.y, c));
    let from = Frame::new(o, n, e.plane.x);
    let to = Frame::new(o, n, rx);
    let _ = ry;
    lamynus_addon_geom::path::frame_matrix(&from, &to, 1.0)
}

fn scale_plane(e: &Event, sx: f64, sy: f64) -> [f64; 16] {
    let o = e.plane.origin;
    let (x, y, z) = (e.plane.x, e.plane.y, e.plane.normal());
    let mut m = [0.0; 16];
    for r in 0..3 {
        for c in 0..3 {
            m[r * 4 + c] = x[r] * x[c] * sx + y[r] * y[c] * sy + z[r] * z[c];
        }
        m[r * 4 + 3] = o[r] - (m[r * 4] * o[0] + m[r * 4 + 1] * o[1] + m[r * 4 + 2] * o[2]);
    }
    m[15] = 1.0;
    m
}

/// The matrices of a pattern: the objects (drawn in the triangle between the CPlane x axis
/// and the diagonal) mirrored into a square tile, repeated `nx` × `ny` times `size` apart.
pub fn pattern_matrices(
    e: &Event,
    size: f64,
    nx: usize,
    ny: usize,
    mirror_tile: bool,
) -> Vec<[f64; 16]> {
    pattern_matrices_for(e, 1, size, nx, ny, 1.0, 1.0, mirror_tile)
}

/// Forty distinct pattern tiling modes (`pattern_id` in `1..=40`), combining tile symmetries,
/// lattice offsets, and per-cell alternating rotations/reflections.
pub fn pattern_matrices_for(
    e: &Event,
    pattern_id: usize,
    size: f64,
    nx: usize,
    ny: usize,
    x_scale: f64,
    y_scale: f64,
    mirror_tile: bool,
) -> Vec<[f64; 16]> {
    let o = e.plane.origin;
    let (x, y) = (e.plane.x, e.plane.y);
    let diag = unit(sub(x, y));
    let d = mirror(o, diag);
    let mx = mirror(o, x);
    let my = mirror(o, y);
    let r90 = rot_plane(e, PI / 2.0);
    let r180 = rot_plane(e, PI);
    let r270 = rot_plane(e, 3.0 * PI / 2.0);
    let r45 = rot_plane(e, PI / 4.0);

    let pid = pattern_id.clamp(1, 40) - 1;
    let sym_mode = pid % 8;
    let lattice_mode = pid / 8; // 0..5

    let tile: Vec<[f64; 16]> = if !mirror_tile {
        vec![IDENTITY]
    } else {
        match sym_mode {
            // 1: classic 8-fold D4 dihedral tile (matches legacy Pattern test)
            0 => {
                let mut t = Vec::new();
                for b in [IDENTITY, d] {
                    for m in [IDENTITY, mx, my, compose(&mx, &my)] {
                        t.push(compose(&m, &b));
                    }
                }
                t
            }
            // 2: 4-fold C4 pinwheel rotation
            1 => vec![IDENTITY, r90, r180, r270],
            // 3: 4-fold D2 horizontal/vertical reflection
            2 => vec![IDENTITY, mx, my, compose(&mx, &my)],
            // 4: 4-fold diagonal kaleidoscope
            3 => vec![IDENTITY, d, r180, compose(&r180, &d)],
            // 5: 2-fold C2 central inversion
            4 => vec![IDENTITY, r180],
            // 6: single horizontal reflection + shifted diagonal
            5 => vec![IDENTITY, mx, compose(&r90, &d)],
            // 7: 8-fold rotated 45° diamond rosette
            6 => {
                let mut t = Vec::new();
                for rot in [IDENTITY, r90, r180, r270] {
                    t.push(compose(&r45, &rot));
                    t.push(compose(&r45, &compose(&rot, &d)));
                }
                t
            }
            // 8: chevron mirror pair
            _ => vec![IDENTITY, my, compose(&r90, &mx), compose(&r270, &my)],
        }
    };

    let cell_scale = if (x_scale - 1.0).abs() < 1e-6 && (y_scale - 1.0).abs() < 1e-6 {
        None
    } else {
        Some(scale_plane(e, x_scale, y_scale))
    };
    let pitch = size * 2.0;

    let mut out = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (ox, oy, cell_op) = match lattice_mode {
                // 0: straight rectangular grid
                0 => (pitch * x_scale * i as f64, pitch * y_scale * j as f64, IDENTITY),
                // 1: half-drop brick along X on odd rows
                1 => (
                    pitch * x_scale * (i as f64 + if j % 2 == 1 { 0.5 } else { 0.0 }),
                    pitch * y_scale * j as f64,
                    IDENTITY,
                ),
                // 2: half-drop along Y on odd columns
                2 => (
                    pitch * x_scale * i as f64,
                    pitch * y_scale * (j as f64 + if i % 2 == 1 { 0.5 } else { 0.0 }),
                    IDENTITY,
                ),
                // 3: checkerboard alternating 90° weave
                3 => (
                    pitch * x_scale * i as f64,
                    pitch * y_scale * j as f64,
                    if (i + j) % 2 == 1 { r90 } else { IDENTITY },
                ),
                // 4: staggered diagonal herringbone
                _ => (
                    pitch * x_scale * (i as f64 + 0.5 * (j % 2) as f64),
                    pitch * y_scale * (j as f64 * 0.866),
                    if (i + j) % 2 == 1 { r180 } else { IDENTITY },
                ),
            };
            let shift = translation(add(scale(x, ox), scale(y, oy)));
            for t in &tile {
                let mut m = compose(&cell_op, t);
                if let Some(sc) = cell_scale {
                    m = compose(&sc, &m);
                }
                out.push(compose(&shift, &m));
            }
        }
    }
    out
}

fn guide_triangles(e: &Event, size: f64) -> Vec<Geo> {
    let a = e.plane.at(0.0, 0.0, 0.0);
    let b = e.plane.at(size, 0.0, 0.0);
    let c = e.plane.at(size, size, 0.0);
    let d = e.plane.at(0.0, size, 0.0);
    vec![
        Geo::Polyline {
            points: vec![a, b, c],
            closed: true,
        },
        Geo::Polyline {
            points: vec![a, c, d],
            closed: true,
        },
    ]
}

fn transform_selection(
    e: &Event,
    label: &str,
    mats: Vec<[f64; 16]>,
    extra_preview: Vec<Geo>,
    extra_create: Vec<Geo>,
    handles: Vec<HandleSpec>,
) -> Reply {
    if e.selection.is_empty() || mats.is_empty() {
        let mut r = Reply::ask(
            format!("{label}: select the objects (around the CPlane origin), Enter"),
            json!({ "builder_handles": handles, "can_accept": false }),
        )
        .want(lamynus_addon_abi::session::Want::Objects);
        if !extra_preview.is_empty() {
            r = r.preview(extra_preview);
        }
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select objects"))
        } else {
            r
        };
    }
    let n = mats.len();
    if matches!(e.input, Input::Enter) {
        let mut r = Reply::finish_transform(TransformOp {
            matrices: mats,
            keep_original: false,
            per_object: Vec::new(),
        })
        .say(format!("{label}: {n} copies"));
        r.create = extra_create;
        return r;
    }
    let mut r = Reply::ask(
        format!("{label}: {n} copies. Adjust in the builder, Enter"),
        json!({ "builder_handles": handles, "can_accept": true }),
    )
    .want(lamynus_addon_abi::session::Want::Objects);
    r.preview_transforms = mats;
    if !extra_preview.is_empty() {
        r = r.preview(extra_preview);
    }
    r
}

fn pattern_pair_matrices_for(
    e: &Event,
    pattern_id: usize,
    size: f64,
    nx: usize,
    ny: usize,
    x_scale: f64,
    y_scale: f64,
    mirror_tile: bool,
) -> (Vec<[f64; 16]>, Vec<[f64; 16]>) {
    let o = e.plane.origin;
    let (x, y) = (e.plane.x, e.plane.y);
    let diag = unit(sub(x, y));
    let d = mirror(o, diag);
    let mx = mirror(o, x);
    let my = mirror(o, y);
    let r90 = rot_plane(e, PI / 2.0);
    let r180 = rot_plane(e, PI);
    let r270 = rot_plane(e, 3.0 * PI / 2.0);
    let r45 = rot_plane(e, PI / 4.0);

    let pid = pattern_id.clamp(1, 40) - 1;
    let sym_mode = pid % 8;
    let lattice_mode = pid / 8;

    let (tile1, tile2): (Vec<[f64; 16]>, Vec<[f64; 16]>) = if !mirror_tile {
        (vec![IDENTITY], vec![IDENTITY])
    } else {
        match sym_mode {
            0 => (
                vec![IDENTITY, mx, my, compose(&mx, &my)],
                vec![IDENTITY, mx, my, compose(&mx, &my)],
            ),
            1 => (
                vec![IDENTITY, r90, r180, r270],
                vec![r90, r180, r270, IDENTITY],
            ),
            2 => (vec![IDENTITY, mx, my], vec![IDENTITY, my, mx]),
            3 => (vec![IDENTITY, r180], vec![IDENTITY, r180]),
            4 => (vec![IDENTITY, compose(&mx, &my)], vec![r90, r270]),
            5 => (vec![IDENTITY, mx], vec![my, compose(&mx, &my)]),
            6 => (
                vec![IDENTITY, r90, r180, r270],
                vec![r45, compose(&r45, &r90), compose(&r45, &r180), compose(&r45, &r270)],
            ),
            _ => (vec![IDENTITY, d], vec![IDENTITY, compose(&r180, &d)]),
        }
    };

    let cell_scale = if (x_scale - 1.0).abs() < 1e-6 && (y_scale - 1.0).abs() < 1e-6 {
        None
    } else {
        Some(scale_plane(e, x_scale, y_scale))
    };
    let pitch = size * 2.0;

    let mut out1 = Vec::new();
    let mut out2 = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (ox, oy, cell_op) = match lattice_mode {
                0 => (pitch * x_scale * i as f64, pitch * y_scale * j as f64, IDENTITY),
                1 => (
                    pitch * x_scale * (i as f64 + if j % 2 == 1 { 0.5 } else { 0.0 }),
                    pitch * y_scale * j as f64,
                    IDENTITY,
                ),
                2 => (
                    pitch * x_scale * i as f64,
                    pitch * y_scale * (j as f64 + if i % 2 == 1 { 0.5 } else { 0.0 }),
                    IDENTITY,
                ),
                3 => (
                    pitch * x_scale * i as f64,
                    pitch * y_scale * j as f64,
                    if (i + j) % 2 == 1 { r90 } else { IDENTITY },
                ),
                _ => (
                    pitch * x_scale * (i as f64 + 0.5 * (j % 2) as f64),
                    pitch * y_scale * (j as f64 * 0.866),
                    if (i + j) % 2 == 1 { r180 } else { IDENTITY },
                ),
            };
            let shift = translation(add(scale(x, ox), scale(y, oy)));
            for t in &tile1 {
                let mut m = compose(&cell_op, t);
                if let Some(sc) = cell_scale {
                    m = compose(&sc, &m);
                }
                out1.push(compose(&shift, &m));
            }
            for t in &tile2 {
                let mut m = compose(&cell_op, t);
                if let Some(sc) = cell_scale {
                    m = compose(&sc, &m);
                }
                out2.push(compose(&shift, &m));
            }
        }
    }
    (out1, out2)
}

fn parse_id_list(raw: &str) -> Vec<String> {
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(super) fn pattern(e: &Event) -> Reply {
    let pattern_id = e.number("pat_pattern", 1.0).round().clamp(1.0, 40.0) as usize;
    let nx = e.number("pat_x_repeat", 3.0).round().clamp(1.0, 50.0) as usize;
    let ny = e.number("pat_y_repeat", 3.0).round().clamp(1.0, 50.0) as usize;
    let size = e.number("pat_size", 5.0).max(0.2);
    let x_scale = e.number("pat_x_scale", 100.0).clamp(20.0, 300.0) / 100.0;
    let y_scale = e.number("pat_y_scale", 100.0).clamp(20.0, 300.0) / 100.0;
    let mirror_tile = e.flag("pat_mirror", true);
    let show_tris = e.flag("pat_show_triangles", true);
    let explicit1 = parse_id_list(e.text("pat_set1_ids", ""));
    let explicit2 = parse_id_list(e.text("pat_set2_ids", ""));
    let auto_split = e.flag("pat_auto_split_triangles", true);

    let (set1_ids, set2_ids): (Vec<String>, Vec<String>) = if !explicit1.is_empty()
        || !explicit2.is_empty()
    {
        let s1: Vec<String> = e
            .selection
            .iter()
            .filter(|s| explicit1.iter().any(|id| id == &s.id))
            .map(|s| s.id.clone())
            .collect();
        let s2: Vec<String> = e
            .selection
            .iter()
            .filter(|s| explicit2.iter().any(|id| id == &s.id))
            .map(|s| s.id.clone())
            .collect();
        (s1, s2)
    } else if auto_split && e.selection.len() >= 2 {
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        for item in &e.selection {
            let center = [
                (item.bbox[0][0] + item.bbox[1][0]) * 0.5,
                (item.bbox[0][1] + item.bbox[1][1]) * 0.5,
                (item.bbox[0][2] + item.bbox[1][2]) * 0.5,
            ];
            let local = e.plane.local(center);
            if local[0] >= local[1] {
                s1.push(item.id.clone());
            } else {
                s2.push(item.id.clone());
            }
        }
        (s1, s2)
    } else {
        (e.selection.iter().map(|s| s.id.clone()).collect(), Vec::new())
    };

    let guides = if show_tris {
        guide_triangles(e, size)
    } else {
        Vec::new()
    };

    if (!explicit1.is_empty() || !explicit2.is_empty())
        && (set1_ids.is_empty() || set2_ids.is_empty()
            || set1_ids.len() != explicit1.len() || set2_ids.len() != explicit2.len()
            || set1_ids.iter().any(|id| set2_ids.contains(id)))
    {
        let r = Reply::ask(
            "Pattern Builder: assign different objects to both triangles",
            json!({"can_accept": false, "pat_set1_count": set1_ids.len(), "pat_set2_count": set2_ids.len()}),
        ).want(lamynus_addon_abi::session::Want::Objects).preview(guides);
        return if matches!(e.input, Input::Enter) { r.refuse("Assign both triangles") } else { r };
    }

    if !set1_ids.is_empty() && !set2_ids.is_empty() {
        let (mats1, mats2) =
            pattern_pair_matrices_for(e, pattern_id, size, nx, ny, x_scale, y_scale, mirror_tile);
        let mut per_object = Vec::new();
        for id in &set1_ids {
            for &matrix in &mats1 {
                if matrix != IDENTITY {
                    per_object.push(ObjectMatrix {
                        id: id.clone(),
                        matrix,
                    });
                }
            }
        }
        for id in &set2_ids {
            for &matrix in &mats2 {
                if matrix != IDENTITY {
                    per_object.push(ObjectMatrix {
                        id: id.clone(),
                        matrix,
                    });
                }
            }
        }
        let copy_count = per_object.len();
        let mut r = if matches!(e.input, Input::Enter) {
            Reply::finish_transform(TransformOp {
                matrices: Vec::new(),
                keep_original: true,
                per_object,
            })
            .say(format!(
                "Pattern Builder #{pattern_id}: {copy_count} copies ({} + {} objects)",
                set1_ids.len(),
                set2_ids.len()
            ))
        } else {
            let mut r = Reply::ask(
                format!(
                    "Pattern Builder #{pattern_id}: {copy_count} copies (Tri 1: {}, Tri 2: {}). Enter",
                    set1_ids.len(),
                    set2_ids.len()
                ),
                json!({
                    "builder_handles": [],
                    "can_accept": true,
                    "pat_set1_count": set1_ids.len(),
                    "pat_set2_count": set2_ids.len(),
                    "pattern_groups": [&set1_ids, &set2_ids, &mats2],
                }),
            )
            .want(lamynus_addon_abi::session::Want::Objects);
            r.preview_transforms = mats1;
            if !guides.is_empty() {
                r = r.preview(guides);
            }
            r
        };
        if !r.state.is_object() {
            r.state = json!({});
        }
        if let Some(obj) = r.state.as_object_mut() {
            obj.insert("pat_set1_count".into(), json!(set1_ids.len()));
            obj.insert("pat_set2_count".into(), json!(set2_ids.len()));
        }
        return r;
    }

    let mats = pattern_matrices_for(e, pattern_id, size, nx, ny, x_scale, y_scale, mirror_tile);
    let mut r = transform_selection(
        e,
        &format!("Pattern Builder #{pattern_id}"),
        mats,
        guides,
        Vec::new(),
        Vec::new(),
    );
    if let Some(op) = r.transform.as_mut() {
        op.keep_original = true;
        if !op.matrices.is_empty() && op.matrices[0] == IDENTITY {
            op.matrices.remove(0);
        }
    }
    if !r.state.is_object() {
        r.state = json!({});
    }
    if let Some(obj) = r.state.as_object_mut() {
        obj.insert("pat_set1_count".into(), json!(set1_ids.len()));
        obj.insert("pat_set2_count".into(), json!(set2_ids.len()));
    }
    r
}

/// Copies along a logarithmic spiral: each step drops scale by `shrink`.
pub fn nautilus_matrices(
    e: &Event,
    count: usize,
    turns: f64,
    start: f64,
    shrink: f64,
    radius: f64,
    flip: bool,
) -> Vec<[f64; 16]> {
    let o = e.plane.origin;
    let total = TAU * turns;
    (0..count)
        .map(|k| {
            let t = total * k as f64 / count.max(1) as f64;
            let a = start + if flip { -t } else { t };
            let s = shrink.powf(k as f64);
            let r = radius * s;
            let p = add(
                o,
                add(scale(e.plane.x, r * a.cos()), scale(e.plane.y, r * a.sin())),
            );
            let from = Frame::new(o, e.plane.normal(), e.plane.x);
            let to = Frame::new(
                p,
                e.plane.normal(),
                add(scale(e.plane.x, a.cos()), scale(e.plane.y, a.sin())),
            );
            lamynus_addon_geom::path::frame_matrix(&from, &to, s)
        })
        .collect()
}

pub(super) fn nautilus(e: &Event) -> Reply {
    let count = e.number("nau_amount", 24.0).round().clamp(2.0, 400.0) as usize;
    let turns = e.number("nau_length", 2.0).max(0.1);
    let start_deg = e.number("nau_rotation", 0.0);
    let start = start_deg.to_radians();
    let shrink = e.number("nau_shrink", 92.0).clamp(50.0, 100.0) / 100.0;
    let radius = e.number("nau_radius", 10.0).max(0.5);
    let flip = e.flag("nau_flip", false);
    let spiral_curve = e.flag("nau_spiral_curve", false);
    let nau_mode = e.text("nau_mode", "auto");
    let chambers = e.number("nau_chambers", 12.0).round().clamp(0.0, 64.0) as usize;

    let circle_curve = curves(e)
        .into_iter()
        .find(|c| c.closed && c.points.len() >= 3);
    if nau_mode == "nautilus_curve" || (nau_mode == "auto" && circle_curve.is_some()) {
        return built_with(
            e,
            "Nautilus Builder",
            "select a closed circle curve, Enter",
            || {
                let c = circle_curve.ok_or("select a closed circle")?;
                // Prefer the source circle over display tessellation. Its axes also
                // determine the plane of the ribs, spiral and viewport handles.
                let (plane, cx, cy, z0, base_r) = if let Some(Geo::Circle { center, x, y, radius: source }) = &c.exact {
                    let plane = lamynus_addon_abi::session::Plane { origin: *center, x: *x, y: *y };
                    (plane, 0., 0., 0., if nau_mode == "auto" { *source } else { radius })
                } else {
                    let plane = e.plane;
                    let local_pts: Vec<Vec3> =
                        c.points.iter().map(|&p| plane.local(p)).collect();
                    let local_pts = if local_pts.first() == local_pts.last() {
                        &local_pts[..local_pts.len()-1]
                    } else { &local_pts[..] };
                    let n = local_pts.len() as f64;
                    let cx = local_pts.iter().map(|p| p[0]).sum::<f64>() / n;
                    let cy = local_pts.iter().map(|p| p[1]).sum::<f64>() / n;
                    let z0 = local_pts.iter().map(|p| p[2]).sum::<f64>() / n;
                    let mr = local_pts
                        .iter()
                        .map(|p| (p[0] - cx).hypot(p[1] - cy))
                        .sum::<f64>()
                        / n;
                    // The host supplies defaults even for untouched options. In
                    // Auto, the selected circle defines the starting radius.
                    let r = if nau_mode == "auto" { mr } else { radius };
                    if !r.is_finite() || r <= 1e-6 {
                        return Err("select a non-degenerate circle".into());
                    }
                    (plane, cx, cy, z0, r)
                };

                let samples = (count * 3).clamp(48, 720);
                let total_ang = TAU * turns;
                let mut spiral_pts = Vec::with_capacity(samples + 1);
                for k in 0..=samples {
                    let u = k as f64 / samples as f64;
                    let t = total_ang * u;
                    let a = start + if flip { -t } else { t };
                    let r = base_r * shrink.powf(u * count as f64);
                    spiral_pts.push(plane.at(cx + r * a.cos(), cy + r * a.sin(), z0));
                }

                let mut create = vec![Geo::Polyline {
                    points: spiral_pts,
                    closed: false,
                }];

                for m in 0..chambers {
                    let u_out = (m as f64 + 0.5) / (chambers as f64 + 0.5) * (1.0 - 1.0 / turns.max(1.2)).clamp(0.15, 0.9);
                    let u_in = (u_out + 1.0 / turns.max(1.0)).min(1.0);
                    let t_out = total_ang * u_out;
                    let a = start + if flip { -t_out } else { t_out };
                    let r_out = base_r * shrink.powf(u_out * count as f64);
                    let r_in = base_r * shrink.powf(u_in * count as f64);
                    let p0 = [cx + r_in * a.cos(), cy + r_in * a.sin()];
                    let p1 = [cx + r_out * a.cos(), cy + r_out * a.sin()];
                    let dir_sign = if flip { -1.0 } else { 1.0 };
                    let bow = (r_out - r_in).abs() * 0.28 * dir_sign;
                    let perp = [-a.sin(), a.cos()];
                    let rib: Vec<Vec3> = (0..=6)
                        .map(|j| {
                            let s = j as f64 / 6.0;
                            let bulge = (PI * s).sin() * bow;
                            plane.at(
                                p0[0] + (p1[0] - p0[0]) * s + perp[0] * bulge,
                                p0[1] + (p1[1] - p0[1]) * s + perp[1] * bulge,
                                z0,
                            )
                        })
                        .collect();
                    create.push(Geo::Polyline {
                        points: rib,
                        closed: false,
                    });
                }

                let rad_dir = unit(add(
                    scale(plane.x, start.cos()),
                    scale(plane.y, start.sin()),
                ));
                let tan_dir = unit(add(
                    scale(plane.x, -start.sin()),
                    scale(plane.y, start.cos()),
                ));
                let center_w = plane.at(cx, cy, z0);
                let handle_pos = add(center_w, scale(rad_dir, base_r));
                let mut handles = vec![
                    HandleSpec {
                        id: "nau_radius".into(),
                        key: "nau_radius".into(),
                        label: "Radius".into(),
                        pos: handle_pos,
                        axis: rad_dir,
                        value: base_r,
                        min: 0.5,
                        max: 200.0,
                        scale: 1.0,
                        color: YELLOW,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "nau_rotation".into(),
                        key: "nau_rotation".into(),
                        label: "Rotation".into(),
                        pos: handle_pos,
                        axis: tan_dir,
                        value: start_deg,
                        min: -180.0,
                        max: 180.0,
                        scale: 180.0 / (PI * base_r.max(1.0)),
                        color: WHITE,
                        kind: "arrow",
                    },
                ];
                if nau_mode == "auto" {
                    handles[0].id = "nau_amount".into();
                    handles[0].key = "nau_amount".into();
                    handles[0].label = "Amount".into();
                    handles[0].value = count as f64;
                    handles[0].min = 2.;
                    handles[0].max = 400.;
                    handles[0].pos = add(center_w, scale(rad_dir, base_r * shrink.powf(count as f64)));
                    handles[0].axis = scale(rad_dir, -1.);
                }
                let n = create.len();
                Ok(super::BuiltReply {
                    create,
                    preview_extra: Vec::new(),
                    summary: format!(
                        "nautilus spiral r={} mm, {} turns, {chambers} chambers ({n} curves)",
                        fmt(base_r),
                        fmt(turns)
                    ),
                    handles,
                    delete: Vec::new(),
                })
            },
        );
    }

    let mats = nautilus_matrices(e, count, turns, start, shrink, radius, flip);
    let spiral_pts: Vec<Vec3> = (0..count)
        .map(|k| {
            let t = TAU * turns * k as f64 / count.max(1) as f64;
            let a = start + if flip { -t } else { t };
            let r = radius * shrink.powf(k as f64);
            e.plane.at(r * a.cos(), r * a.sin(), 0.0)
        })
        .collect();
    let spiral_geo = if spiral_curve && spiral_pts.len() >= 2 {
        vec![Geo::Polyline {
            points: spiral_pts,
            closed: false,
        }]
    } else {
        Vec::new()
    };

    let rad_dir = unit(add(
        scale(e.plane.x, start.cos()),
        scale(e.plane.y, start.sin()),
    ));
    let tan_dir = unit(add(
        scale(e.plane.x, -start.sin()),
        scale(e.plane.y, start.cos()),
    ));
    let handle_pos = add(e.plane.origin, scale(rad_dir, radius));
    let handles = vec![
        HandleSpec {
            id: "nau_radius".into(),
            key: "nau_radius".into(),
            label: "Radius".into(),
            pos: handle_pos,
            axis: rad_dir,
            value: radius,
            min: 0.5,
            max: 200.0,
            scale: 1.0,
            color: YELLOW,
            kind: "arrow",
        },
        HandleSpec {
            id: "nau_rotation".into(),
            key: "nau_rotation".into(),
            label: "Rotation".into(),
            pos: handle_pos,
            axis: tan_dir,
            value: start_deg,
            min: -180.0,
            max: 180.0,
            scale: 180.0 / (PI * radius.max(1.0)),
            color: WHITE,
            kind: "arrow",
        },
    ];

    let mut r = transform_selection(
        e,
        "Nautilus Builder",
        mats,
        spiral_geo.clone(),
        spiral_geo,
        handles,
    );
    if let Some(op) = r.transform.as_mut() {
        op.keep_original = true;
    }
    r
}

// ---- Mill work -------------------------------------------------------------------------------

/// A V-groove cutter along a segment: a triangular prism `width` wide, `depth` deep, its edge
/// down along `-up`.
fn v_groove(a: Vec3, b: Vec3, up: Vec3, width: f64, depth: f64) -> Option<Mesh> {
    let sec = vec![
        [0.0, -depth],
        [width / 2.0, depth * 0.2],
        [-width / 2.0, depth * 0.2],
    ];
    mesh::sweep(&[a, b], false, up, &sec)
}

pub(super) fn mill_work(e: &Event) -> Reply {
    let across = e.command == super::MILL_WORK_C;
    let label = if across {
        "Mill Work Across"
    } else {
        "Mill Work"
    };
    let mw_mode = e.text("mw_mode", "cutter").to_owned();
    let shape = e.text("mw_shape", "bead").to_owned();
    let size = e.number("mw_size", 0.5).max(0.05);
    let gap = e.number("mw_spacing", 0.1).max(0.0);
    let depth = e.number("mw_depth", 0.25).max(0.0);
    let knurl_len = e.number("mw_length", size * 3.0).max(0.1);
    let tool_d = e.number("mw_tool_diameter", 1.0).max(0.1);
    let stepdown = e.number("mw_stepdown", 0.25).max(0.02);
    let safe_z = e.number("mw_safe_z", 5.0).max(0.2);
    let rotary_axis = e.flag("mw_rotary_axis", across);

    built_with(
        e,
        label,
        "select curves on the metal's edge, Enter",
        || {
            let cs = curves(e);
            if cs.is_empty() {
                return Err("select a curve".into());
            }
            let up = e.plane.normal();
            if mw_mode == "toolpath" {
                let target_depth = depth.max(0.05);
                let passes = (target_depth / stepdown).ceil().clamp(1.0, 40.0) as usize;
                let mut out = Vec::new();
                let mut preview_extra = Vec::new();
                let mut total_len = 0.0;
                let mut sample_pt = None;

                for c in cs {
                    let path = Path::new(&c.points, c.closed).ok_or("curve")?;
                    let len = path.length();
                    total_len += len * passes as f64;
                    let centroid = scale(
                        c.points.iter().fold([0.0; 3], |acc, &p| add(acc, p)),
                        1.0 / c.points.len().max(1) as f64,
                    );
                    let steps = (len / (tool_d * 0.5).max(0.15)).ceil().clamp(8.0, 240.0) as usize;
                    for pass in 1..=passes {
                        let z_pass = target_depth * pass as f64 / passes as f64;
                        let mut pts = Vec::with_capacity(steps + 3);
                        let p_start = path.at(0.0);
                        let r_dir0 = if rotary_axis {
                            unit(sub(p_start, centroid))
                        } else {
                            up
                        };
                        let safe_dir0 = if r_dir0.iter().map(|v| v * v).sum::<f64>() > 0.5 {
                            r_dir0
                        } else {
                            up
                        };
                        pts.push(add(p_start, scale(safe_dir0, safe_z)));
                        for k in 0..=steps {
                            let s = len * k as f64 / steps as f64;
                            let p = path.at(s);
                            if sample_pt.is_none() && k == steps / 2 && pass == 1 {
                                sample_pt = Some((p, path.tangent(s)));
                            }
                            let n_dir = if rotary_axis {
                                let d = sub(p, centroid);
                                if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 1e-6 {
                                    unit(d)
                                } else {
                                    up
                                }
                            } else {
                                up
                            };
                            pts.push(add(p, scale(n_dir, -z_pass)));
                        }
                        let p_end = path.at(len);
                        let r_dir1 = if rotary_axis {
                            unit(sub(p_end, centroid))
                        } else {
                            up
                        };
                        let safe_dir1 = if r_dir1.iter().map(|v| v * v).sum::<f64>() > 0.5 {
                            r_dir1
                        } else {
                            up
                        };
                        pts.push(add(p_end, scale(safe_dir1, safe_z)));
                        out.push(Geo::Polyline {
                            points: pts,
                            closed: false,
                        });
                    }
                }

                let mut handles = Vec::new();
                if let Some((sp, stan)) = sample_pt {
                    if let Some(m) = mesh::pipe(
                        &[add(sp, scale(up, -target_depth)), add(sp, scale(up, safe_z))],
                        false,
                        tool_d / 2.0,
                        12,
                    ) {
                        preview_extra.push(m.geo("CAM Tool", None, None));
                    }
                    handles.push(HandleSpec {
                        id: "mw_tool_diameter".into(),
                        key: "mw_tool_diameter".into(),
                        label: "Tool Dia".into(),
                        pos: add(sp, scale(stan, tool_d / 2.0)),
                        axis: stan,
                        value: tool_d,
                        min: 0.1,
                        max: 10.0,
                        scale: 2.0,
                        color: YELLOW,
                        kind: "arrow",
                    });
                    handles.push(HandleSpec {
                        id: "mw_depth".into(),
                        key: "mw_depth".into(),
                        label: "Depth".into(),
                        pos: add(sp, scale(up, -depth)),
                        axis: scale(up, -1.0),
                        value: depth,
                        min: 0.0,
                        max: 5.0,
                        scale: 1.0,
                        color: RED,
                        kind: "arrow",
                    });
                    handles.push(HandleSpec {
                        id: "mw_stepdown".into(),
                        key: "mw_stepdown".into(),
                        label: "Stepdown".into(),
                        pos: add(sp, scale(up, stepdown)),
                        axis: up,
                        value: stepdown,
                        min: 0.02,
                        max: 2.0,
                        scale: 1.0,
                        color: BLUE,
                        kind: "arrow",
                    });
                }

                return Ok(super::BuiltReply {
                    create: out,
                    preview_extra,
                    summary: format!(
                        "{passes} CAM pass(es), {} mm toolpath{}",
                        fmt(total_len),
                        if rotary_axis { " (4-axis C)" } else { "" }
                    ),
                    handles,
                    delete: Vec::new(),
                });
            }

            let mut out = Vec::new();
            let mut sample_frame = None;
            for c in cs {
                let path = Path::new(&c.points, c.closed).ok_or("curve")?;
                let len = path.length();
                let pitch = (size + gap).max(0.05);
                let n = if c.closed {
                    (len / pitch).floor().max(1.0) as usize
                } else {
                    (((len - size).max(0.0)) / pitch).floor() as usize + 1
                };
                for k in 0..n {
                    let s = if c.closed {
                        len * k as f64 / n as f64
                    } else {
                        (size / 2.0 + k as f64 * pitch).min(len)
                    };
                    let f = path.frame(s, Some(up));
                    if k == n / 2 && sample_frame.is_none() {
                        sample_frame = Some(f);
                    }
                    let m = if across {
                        // Knurl: short cylinder across the curve, inset by `depth` along `-up`.
                        let c_pt = add(f.origin, scale(up, -depth));
                        let a = add(c_pt, scale(f.y, -knurl_len / 2.0));
                        let b = add(c_pt, scale(f.y, knurl_len / 2.0));
                        mesh::pipe(&[a, b], false, size / 2.0, 12)
                    } else if shape == "v" {
                        v_groove(
                            add(f.origin, scale(f.y, -size)),
                            add(f.origin, scale(f.y, size)),
                            up,
                            size,
                            depth,
                        )
                    } else {
                        Some(mesh::sphere(size / 2.0, 12).placed(&Frame::new(
                            add(f.origin, scale(f.z, size / 2.0 - depth)),
                            f.z,
                            f.x,
                        )))
                    };
                    if let Some(m) = m {
                        out.push(m.geo("Mill cutter", None, Some("Cutting")));
                    }
                }
            }
            let n = out.len();
            let handles = if let Some(f) = sample_frame {
                vec![
                    HandleSpec {
                        id: "mw_size".into(),
                        key: "mw_size".into(),
                        label: "Size".into(),
                        pos: add(f.origin, scale(f.y, size / 2.0)),
                        axis: f.y,
                        value: size,
                        min: 0.05,
                        max: 5.0,
                        scale: 2.0,
                        color: YELLOW,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "mw_depth".into(),
                        key: "mw_depth".into(),
                        label: "Depth".into(),
                        pos: add(f.origin, scale(up, -depth)),
                        axis: scale(up, -1.0),
                        value: depth,
                        min: 0.0,
                        max: 5.0,
                        scale: 1.0,
                        color: RED,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "mw_spacing".into(),
                        key: "mw_spacing".into(),
                        label: "Spacing".into(),
                        pos: add(f.origin, scale(f.x, size + gap)),
                        axis: f.x,
                        value: gap,
                        min: 0.0,
                        max: 5.0,
                        scale: 1.0,
                        color: BLUE,
                        kind: "arrow",
                    },
                ]
            } else {
                Vec::new()
            };

            Ok(super::BuiltReply {
                create: out,
                preview_extra: Vec::new(),
                summary: format!("{n} cutters {} mm", fmt(size)),
                handles,
                delete: Vec::new(),
            })
        },
    )
}

pub(super) fn mill_area(e: &Event) -> Reply {
    let mla_mode = e.text("mla_mode", "cutter").to_owned();
    let spacing = e.number("mla_spacing", 0.4).max(0.05);
    let width = e.number("mla_width", 0.3).max(0.02);
    let depth = e.number("mla_depth", 0.15).max(0.01);
    let angle_deg = e.number("mla_angle", 45.0);
    let angle = angle_deg.to_radians();
    let cross_hatch = e.flag("mla_cross", true);
    let tool_d = e.number("mla_tool_diameter", 1.5).max(0.1);
    let stepover = e.number("mla_stepover", 50.0).clamp(5.0, 100.0);
    let stepdown = e.number("mla_stepdown", 0.3).max(0.02);
    let safe_z = e.number("mla_safe_z", 5.0).max(0.2);
    let margin = e.number("mla_fixture_margin", 2.0).max(0.0);

    built_with(
        e,
        "Mill Area",
        "select a closed curve around the area, Enter",
        || {
            let sel_closed = curves(e)
                .into_iter()
                .find(|c| c.closed && c.points.len() >= 3);

            if mla_mode == "fixture_outline" {
                // A construction curve only. Dimensions are user inputs, not a
                // machine specification. Never emit passes or cutters here.
                let x = e.number("mla_fixture_x", 40.).max(0.1);
                let y = e.number("mla_fixture_y", 30.).max(0.1);
                let points = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                    .map(|(u,v)| e.plane.at(u*x/2., v*y/2., 0.)).to_vec();
                return Ok(super::BuiltReply {
                    create: vec![Geo::Polyline { points, closed: true }],
                    summary: format!("Fixture outline {} × {} mm", fmt(x), fmt(y)),
                    preview_extra: vec![], handles: vec![], delete: vec![],
                });
            }
            if mla_mode == "fixture_cam" {
                let (flat, z0): (Vec<[f64; 2]>, f64) = if let Some(c) = sel_closed {
                    let raw: Vec<[f64; 2]> = c
                        .points
                        .iter()
                        .map(|&p| {
                            let l = e.plane.local(p);
                            [l[0], l[1]]
                        })
                        .collect();
                    let cx = raw.iter().map(|p| p[0]).sum::<f64>() / raw.len() as f64;
                    let cy = raw.iter().map(|p| p[1]).sum::<f64>() / raw.len() as f64;
                    let z0 = c
                        .points
                        .iter()
                        .map(|&p| e.plane.local(p)[2])
                        .sum::<f64>()
                        / c.points.len() as f64;
                    let expanded = raw
                        .into_iter()
                        .map(|p| {
                            let dx = p[0] - cx;
                            let dy = p[1] - cy;
                            let r = dx.hypot(dy).max(1e-6);
                            let s = (r + margin) / r;
                            [cx + dx * s, cy + dy * s]
                        })
                        .collect();
                    (expanded, z0)
                } else {
                    let hx = 20.0 + margin;
                    let hy = 15.0 + margin;
                    (vec![[-hx, -hy], [hx, -hy], [hx, hy], [-hx, hy]], 0.0)
                };

                let cx = flat.iter().map(|p| p[0]).sum::<f64>() / flat.len() as f64;
                let cy = flat.iter().map(|p| p[1]).sum::<f64>() / flat.len() as f64;
                let pitch = (tool_d * stepover / 100.0).max(0.1);
                let passes = (depth / stepdown).ceil().clamp(1.0, 20.0) as usize;
                let dirs: Vec<f64> = if cross_hatch {
                    vec![angle, angle + PI / 2.0]
                } else {
                    vec![angle]
                };

                let mut out = vec![Geo::Polyline {
                    points: flat.iter().map(|p| e.plane.at(p[0], p[1], z0)).collect(),
                    closed: true,
                }];
                let mut segs = 0usize;
                for pass in 1..=passes {
                    let z_cut = z0 - depth * pass as f64 / passes as f64;
                    for &a in &dirs {
                        let (d, n) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
                        let proj: Vec<f64> =
                            flat.iter().map(|p| p[0] * n[0] + p[1] * n[1]).collect();
                        let (lo, hi) = (
                            proj.iter().cloned().fold(f64::MAX, f64::min),
                            proj.iter().cloned().fold(f64::MIN, f64::max),
                        );
                        let mut zig_pts = Vec::new();
                        let mut off = lo + pitch / 2.0;
                        let mut rev = false;
                        while off < hi {
                            let mut ts = Vec::new();
                            let k = flat.len();
                            for i in 0..k {
                                let (p, q) = (flat[i], flat[(i + 1) % k]);
                                let (hp, hq) = (
                                    p[0] * n[0] + p[1] * n[1] - off,
                                    q[0] * n[0] + q[1] * n[1] - off,
                                );
                                if (hp > 0.0) != (hq > 0.0) {
                                    let t = hp / (hp - hq);
                                    let x = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                                    ts.push(x[0] * d[0] + x[1] * d[1]);
                                }
                            }
                            ts.sort_by(f64::total_cmp);
                            for pair in ts.chunks(2) {
                                if let [t0, t1] = pair {
                                    let pa = [d[0] * t0 + n[0] * off, d[1] * t0 + n[1] * off];
                                    let pb = [d[0] * t1 + n[0] * off, d[1] * t1 + n[1] * off];
                                    let (s_pt, e_pt) = if rev { (pb, pa) } else { (pa, pb) };
                                    if zig_pts.is_empty() {
                                        zig_pts.push(e.plane.at(s_pt[0], s_pt[1], z0 + safe_z));
                                    }
                                    zig_pts.push(e.plane.at(s_pt[0], s_pt[1], z_cut));
                                    zig_pts.push(e.plane.at(e_pt[0], e_pt[1], z_cut));
                                    segs += 1;
                                    rev = !rev;
                                }
                            }
                            off += pitch;
                        }
                        if let Some(&last_w) = zig_pts.last() {
                            let l = e.plane.local(last_w);
                            zig_pts.push(e.plane.at(l[0], l[1], z0 + safe_z));
                            out.push(Geo::Polyline {
                                points: zig_pts,
                                closed: false,
                            });
                        }
                    }
                }

                let up = e.plane.normal();
                let center_w = e.plane.at(cx, cy, z0);
                let perp = unit(add(
                    scale(e.plane.x, -angle.sin()),
                    scale(e.plane.y, angle.cos()),
                ));
                let dir = unit(add(
                    scale(e.plane.x, angle.cos()),
                    scale(e.plane.y, angle.sin()),
                ));
                let handles = vec![
                    HandleSpec {
                        id: "mla_stepover".into(),
                        key: "mla_stepover".into(),
                        label: "Stepover %".into(),
                        pos: add(center_w, scale(perp, pitch)),
                        axis: perp,
                        value: stepover,
                        min: 5.0,
                        max: 100.0,
                        scale: 100.0 / tool_d.max(0.1),
                        color: BLUE,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "mla_depth".into(),
                        key: "mla_depth".into(),
                        label: "Depth".into(),
                        pos: add(center_w, scale(up, -depth)),
                        axis: scale(up, -1.0),
                        value: depth,
                        min: 0.01,
                        max: 5.0,
                        scale: 1.0,
                        color: RED,
                        kind: "arrow",
                    },
                    HandleSpec {
                        id: "mla_angle".into(),
                        key: "mla_angle".into(),
                        label: "Angle".into(),
                        pos: add(center_w, scale(dir, 2.0)),
                        axis: perp,
                        value: angle_deg,
                        min: -90.0,
                        max: 90.0,
                        scale: 90.0 / PI,
                        color: WHITE,
                        kind: "arrow",
                    },
                ];
                return Ok(super::BuiltReply {
                    create: out,
                    preview_extra: Vec::new(),
                    summary: format!("{passes} fixture CAM pass(es), {segs} raster lines"),
                    handles,
                    delete: Vec::new(),
                });
            }

            let c = sel_closed.ok_or("select a closed curve")?;
            let flat: Vec<[f64; 2]> = c
                .points
                .iter()
                .map(|&p| {
                    let l = e.plane.local(p);
                    [l[0], l[1]]
                })
                .collect();
            let cx = flat.iter().map(|p| p[0]).sum::<f64>() / flat.len() as f64;
            let cy = flat.iter().map(|p| p[1]).sum::<f64>() / flat.len() as f64;
            let z0 =
                c.points.iter().map(|&p| e.plane.local(p)[2]).sum::<f64>() / c.points.len() as f64;
            let mut out = Vec::new();
            let dirs: Vec<f64> = if cross_hatch {
                vec![angle, angle + PI / 2.0]
            } else {
                vec![angle]
            };
            let up = e.plane.normal();
            for a in dirs {
                let (d, n) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
                let proj: Vec<f64> = flat.iter().map(|p| p[0] * n[0] + p[1] * n[1]).collect();
                let (lo, hi) = (
                    proj.iter().cloned().fold(f64::MAX, f64::min),
                    proj.iter().cloned().fold(f64::MIN, f64::max),
                );
                let mut off = lo + spacing / 2.0;
                while off < hi {
                    let mut ts: Vec<f64> = Vec::new();
                    let k = flat.len();
                    for i in 0..k {
                        let (p, q) = (flat[i], flat[(i + 1) % k]);
                        let (hp, hq) = (
                            p[0] * n[0] + p[1] * n[1] - off,
                            q[0] * n[0] + q[1] * n[1] - off,
                        );
                        if (hp > 0.0) != (hq > 0.0) {
                            let t = hp / (hp - hq);
                            let x = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                            ts.push(x[0] * d[0] + x[1] * d[1]);
                        }
                    }
                    ts.sort_by(f64::total_cmp);
                    for pair in ts.chunks(2) {
                        if let [t0, t1] = pair {
                            let pa = [d[0] * t0 + n[0] * off, d[1] * t0 + n[1] * off];
                            let pb = [d[0] * t1 + n[0] * off, d[1] * t1 + n[1] * off];
                            if let Some(m) = v_groove(
                                e.plane.at(pa[0], pa[1], z0),
                                e.plane.at(pb[0], pb[1], z0),
                                up,
                                width,
                                depth,
                            ) {
                                out.push(m.geo("Mill cutter", None, Some("Cutting")));
                            }
                        }
                    }
                    off += spacing;
                }
            }
            let n = out.len();
            let center_w = e.plane.at(cx, cy, z0);
            let perp = unit(add(
                scale(e.plane.x, -angle.sin()),
                scale(e.plane.y, angle.cos()),
            ));
            let dir = unit(add(
                scale(e.plane.x, angle.cos()),
                scale(e.plane.y, angle.sin()),
            ));
            let handles = vec![
                HandleSpec {
                    id: "mla_spacing".into(),
                    key: "mla_spacing".into(),
                    label: "Spacing".into(),
                    pos: add(center_w, scale(perp, spacing)),
                    axis: perp,
                    value: spacing,
                    min: 0.05,
                    max: 5.0,
                    scale: 1.0,
                    color: BLUE,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "mla_depth".into(),
                    key: "mla_depth".into(),
                    label: "Depth".into(),
                    pos: add(center_w, scale(up, -depth)),
                    axis: scale(up, -1.0),
                    value: depth,
                    min: 0.01,
                    max: 5.0,
                    scale: 1.0,
                    color: RED,
                    kind: "arrow",
                },
                HandleSpec {
                    id: "mla_angle".into(),
                    key: "mla_angle".into(),
                    label: "Angle".into(),
                    pos: add(center_w, scale(dir, 2.0)),
                    axis: perp,
                    value: angle_deg,
                    min: -90.0,
                    max: 90.0,
                    scale: 90.0 / PI,
                    color: WHITE,
                    kind: "arrow",
                },
            ];

            Ok(super::BuiltReply {
                create: out,
                preview_extra: Vec::new(),
                summary: format!("{n} groove cutters"),
                handles,
                delete: Vec::new(),
            })
        },
    )
}
