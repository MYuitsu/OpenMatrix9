// SPDX-License-Identifier: LGPL-2.1-or-later
//! 3D Printing Supports (`Builder3dPrinting`): combines Matrix 9 RP supports (Tapered, Cylinder,
//! Tree/Support Ring, Ring Sprue, Rectangle/Oval/Outline bases, Mirror X/Y) with BelSupport-style
//! overhang & hanging-island analysis, automatic support placement, click-to-add manual supports,
//! and integrated watertight auto-repair.
use crate::{mesh_repair, solids, to_mesh};
use lamynus_addon_abi::session::{
    Event, Geo, Input, Reply, Vec3, Want, add, cross, dist, norm, scale, sub, unit,
};
use lamynus_addon_geom::mesh::{self, Mesh};
use lamynus_addon_geom::shapes;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::f64::consts::TAU;

#[derive(Default, Serialize, Deserialize)]
struct PrintState {
    manual_points: Vec<Vec3>,
    setting_snapshot: String,
}

#[derive(Debug, Clone)]
pub struct OverhangReport {
    pub island_tips: Vec<Vec3>,
    pub overhang_tips: Vec<Vec3>,
    pub overhang_face_count: usize,
    pub marker_lines: Vec<Geo>,
}

fn ensure_outward(mut m: Mesh) -> Mesh {
    if m.volume() < 0.0 {
        for t in &mut m.triangles {
            t.swap(1, 2);
        }
    }
    m
}

/// Analyze downward-facing overhang faces and hanging Z-minimum islands across `meshes`.
pub fn analyze_overhangs(meshes: &[Mesh], overhang_deg: f64, spacing_mm: f64) -> OverhangReport {
    let cos_thresh = overhang_deg.clamp(5.0, 89.0).to_radians().cos();
    let spacing = spacing_mm.max(0.4);

    let mut raw_islands: Vec<Vec3> = Vec::new();
    let mut raw_overhangs: Vec<Vec3> = Vec::new();
    let mut overhang_face_count = 0usize;
    let mut marker_lines = Vec::new();

    for m in meshes {
        if m.vertices.is_empty() || m.triangles.is_empty() {
            continue;
        }
        let mut min_nbr_z = vec![f64::INFINITY; m.vertices.len()];
        let mut has_nbr = vec![false; m.vertices.len()];
        for t in &m.triangles {
            for &(a, b) in &[(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let za = m.vertices[a as usize][2];
                let zb = m.vertices[b as usize][2];
                if zb < min_nbr_z[a as usize] {
                    min_nbr_z[a as usize] = zb;
                }
                if za < min_nbr_z[b as usize] {
                    min_nbr_z[b as usize] = za;
                }
                has_nbr[a as usize] = true;
                has_nbr[b as usize] = true;
            }
        }
        let mut lowest_v = m.vertices[0];
        for (vi, &p) in m.vertices.iter().enumerate() {
            if p[2] < lowest_v[2] {
                lowest_v = p;
            }
            if has_nbr[vi] && p[2] < min_nbr_z[vi] - 1e-4 {
                raw_islands.push(p);
            }
        }
        raw_islands.push(lowest_v);

        for t in &m.triangles {
            let a = m.vertices[t[0] as usize];
            let b = m.vertices[t[1] as usize];
            let c = m.vertices[t[2] as usize];
            let cr = cross(sub(b, a), sub(c, a));
            let len = norm(cr);
            if len < 1e-12 {
                continue;
            }
            let nz = cr[2] / len;
            if nz < -cos_thresh {
                overhang_face_count += 1;
                let center = scale(add(add(a, b), c), 1.0 / 3.0);
                raw_overhangs.push(center);
                if marker_lines.len() < 400 {
                    marker_lines.push(Geo::Line {
                        start: center,
                        end: [center[0], center[1], center[2] - 0.6],
                    });
                }
            }
        }
    }

    raw_islands.sort_by(|a, b| a[2].total_cmp(&b[2]));
    let mut island_tips: Vec<Vec3> = Vec::new();
    for p in raw_islands {
        if !island_tips.iter().any(|&q| dist(p, q) < 0.6) {
            island_tips.push(p);
            if island_tips.len() >= 48 {
                break;
            }
        }
    }

    raw_overhangs.sort_by(|a, b| a[2].total_cmp(&b[2]));
    let mut overhang_tips: Vec<Vec3> = Vec::new();
    for p in raw_overhangs {
        let too_close = island_tips
            .iter()
            .chain(overhang_tips.iter())
            .any(|&q| {
                let dxy = (p[0] - q[0]).hypot(p[1] - q[1]);
                let dz = (p[2] - q[2]).abs();
                dxy < spacing && dz < spacing * 1.5
            });
        if !too_close {
            overhang_tips.push(p);
            if island_tips.len() + overhang_tips.len() >= 120 {
                break;
            }
        }
    }

    OverhangReport {
        island_tips,
        overhang_tips,
        overhang_face_count,
        marker_lines,
    }
}

fn ring_at(center: Vec3, r: f64, n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|k| {
            let a = TAU * k as f64 / n as f64;
            [center[0] + r * a.cos(), center[1] + r * a.sin(), center[2]]
        })
        .collect()
}

/// Tapered BelSupport-style support column with small contact tip, neck, vertical shaft, and
/// flared foot resting on `base_z`.
pub fn tapered_support(tip: Vec3, base_z: f64, tip_d: f64, shaft_d: f64) -> Mesh {
    let r_tip = (tip_d / 2.0).max(0.1);
    let r_shaft = (shaft_d / 2.0).max(r_tip);
    let r_foot = (r_shaft * 1.55).max(r_shaft + 0.15);
    let z_top = tip[2] + 0.12;
    let z_neck = (z_top - 0.8).max(base_z + 0.35);
    let z_foot_top = (base_z + 0.55).min((base_z + z_neck) * 0.5);
    let n = 14;
    let rings = vec![
        ring_at([tip[0], tip[1], base_z], r_foot, n),
        ring_at([tip[0], tip[1], z_foot_top], r_shaft, n),
        ring_at([tip[0], tip[1], z_neck], r_shaft, n),
        ring_at([tip[0], tip[1], z_top], r_tip, n),
    ];
    ensure_outward(mesh::ring_stack(
        &rings,
        Some([tip[0], tip[1], z_top + 0.05]),
        Some([tip[0], tip[1], base_z]),
    ))
}

/// Straight cylindrical support column from `base_z` up to `tip`.
pub fn cylinder_support(tip: Vec3, base_z: f64, shaft_d: f64) -> Mesh {
    let r = (shaft_d / 2.0).max(0.15);
    let z_top = tip[2] + 0.12;
    let n = 14;
    let rings = vec![
        ring_at([tip[0], tip[1], base_z], r * 1.25, n),
        ring_at([tip[0], tip[1], (base_z + 0.4).min(z_top)], r, n),
        ring_at([tip[0], tip[1], z_top], r, n),
    ];
    ensure_outward(mesh::ring_stack(
        &rings,
        Some([tip[0], tip[1], z_top + 0.05]),
        Some([tip[0], tip[1], base_z]),
    ))
}

fn tilted_branch(start: Vec3, tip: Vec3, r_start: f64, r_tip: f64) -> Mesh {
    let end = add(tip, [0.0, 0.0, 0.12]);
    let dir = unit(sub(end, start));
    let up_ref = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(up_ref, dir));
    let v = cross(dir, u);
    let n = 12;
    let ring = |c: Vec3, r: f64| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let a = TAU * k as f64 / n as f64;
                add(c, add(scale(u, r * a.cos()), scale(v, r * a.sin())))
            })
            .collect()
    };
    let neck = add(end, scale(dir, -(0.5_f64.min(dist(start, end) * 0.4))));
    let rings = vec![
        ring(start, r_start),
        ring(neck, r_start * 0.78),
        ring(end, r_tip),
    ];
    ensure_outward(mesh::ring_stack(&rings, Some(end), Some(start)))
}

/// Matrix Support Ring / Tree supports: one central anchor trunk branching out to every tip.
pub fn tree_supports(tips: &[Vec3], base_z: f64, tip_d: f64, shaft_d: f64) -> Vec<Mesh> {
    if tips.is_empty() {
        return Vec::new();
    }
    let count = tips.len() as f64;
    let cx = tips.iter().map(|p| p[0]).sum::<f64>() / count;
    let cy = tips.iter().map(|p| p[1]).sum::<f64>() / count;
    let min_tip_z = tips.iter().map(|p| p[2]).fold(f64::MAX, f64::min);
    let trunk_top_z = (min_tip_z - 1.5).max(base_z + 1.0);
    let trunk_top = [cx, cy, trunk_top_z];
    let r_trunk_bot = (shaft_d * 1.25).max(0.7);
    let r_trunk_top = (shaft_d * 0.85).max(0.5);
    let n = 16;
    let trunk = ensure_outward(mesh::ring_stack(
        &[
            ring_at([cx, cy, base_z], r_trunk_bot, n),
            ring_at(trunk_top, r_trunk_top, n),
        ],
        Some([cx, cy, trunk_top_z + 0.15]),
        Some([cx, cy, base_z]),
    ));
    let mut out = vec![trunk];
    let r_branch = (shaft_d * 0.48).max(0.25);
    let r_tip = (tip_d / 2.0).max(0.12);
    for &tip in tips {
        if tip[2] <= trunk_top_z + 0.2 {
            out.push(tapered_support(tip, base_z, tip_d, shaft_d));
        } else {
            out.push(tilted_branch(trunk_top, tip, r_branch, r_tip));
        }
    }
    out
}

/// Convex hull in 2D using Andrew's monotone chain algorithm.
fn convex_hull_2d(mut pts: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    if pts.len() <= 3 {
        return pts;
    }
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then_with(|| a[1].total_cmp(&b[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    if pts.len() <= 3 {
        return pts;
    }
    let cross2 = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross2(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross2(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Build support base mesh (`none`, `rectangle`, `oval`, or `outline`) beneath `base_z`.
pub fn make_base(
    shape: &str,
    pts_xy: &[[f64; 2]],
    bbox: [Vec3; 2],
    base_z: f64,
    thickness: f64,
) -> Option<Mesh> {
    if shape == "none" || thickness <= 0.01 {
        return None;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (bbox[0][0], bbox[1][0], bbox[0][1], bbox[1][1]);
    for p in pts_xy {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    match shape {
        "oval" => {
            let cx = (x0 + x1) * 0.5;
            let cy = (y0 + y1) * 0.5;
            let rx = ((x1 - x0) * 0.5 + 2.2).max(2.5);
            let ry = ((y1 - y0) * 0.5 + 2.2).max(2.5);
            let n = 48;
            let outline: Vec<Vec3> = (0..n)
                .map(|k| {
                    let a = TAU * k as f64 / n as f64;
                    [cx + rx * a.cos(), cy + ry * a.sin(), base_z - thickness]
                })
                .collect();
            shapes::prism(&outline, &[], [0.0, 0.0, thickness]).map(ensure_outward)
        }
        "outline" => {
            let mut seeds = pts_xy.to_vec();
            if seeds.len() < 3 {
                seeds.extend([[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
            }
            let hull = convex_hull_2d(seeds);
            let padded = mesh::offset_outline(&hull, 2.0);
            if padded.len() >= 3 {
                let outline: Vec<Vec3> = padded
                    .into_iter()
                    .map(|p| [p[0], p[1], base_z - thickness])
                    .collect();
                shapes::prism(&outline, &[], [0.0, 0.0, thickness]).map(ensure_outward)
            } else {
                Some(mesh::cuboid(
                    [x0 - 2.0, y0 - 2.0, base_z - thickness],
                    [x1 + 2.0, y1 + 2.0, base_z],
                ))
            }
        }
        _ => {
            let pad_y = ((y1 - y0) * 0.5 + 2.2).max(3.0);
            let cy = (y0 + y1) * 0.5;
            Some(mesh::cuboid(
                [x0 - 2.0, cy - pad_y, base_z - thickness],
                [x1 + 2.0, cy + pad_y, base_z],
            ))
        }
    }
}

fn parse_manual_points(raw: &str) -> Vec<Vec3> {
    let trimmed = raw.strip_prefix("set:").unwrap_or(raw);
    trimmed
        .split(';')
        .filter_map(|item| {
            let nums: Vec<f64> = item
                .split(',')
                .filter_map(|v| v.trim().parse::<f64>().ok())
                .collect();
            (nums.len() == 3 && nums.iter().all(|v| v.is_finite()))
                .then_some([nums[0], nums[1], nums[2]])
        })
        .collect()
}

fn snap_to_surface(meshes: &[Mesh], p: Vec3, max_dist: f64) -> Vec3 {
    let mut best = p;
    let mut best_d = max_dist;
    for m in meshes {
        for &v in &m.vertices {
            let d = dist(p, v);
            if d < best_d {
                best_d = d;
                best = v;
            }
        }
    }
    best
}

fn expand_mirrored_tips(tips: &[Vec3], mirror_x: bool, mirror_y: bool) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::new();
    let mut push_unique = |p: Vec3| {
        if !out.iter().any(|&q| dist(p, q) < 0.4) {
            out.push(p);
        }
    };
    for &p in tips {
        push_unique(p);
        if mirror_x {
            push_unique([-p[0], p[1], p[2]]);
        }
        if mirror_y {
            push_unique([p[0], -p[1], p[2]]);
        }
        if mirror_x && mirror_y {
            push_unique([-p[0], -p[1], p[2]]);
        }
    }
    out
}

pub fn printing(e: &Event) -> Reply {
    if e.text("pr_support_type", "tapered") == "blend" {
        return crate::blend_supports::step(e);
    }
    if e.text("pr_support_type", "tapered") == "tapered_line" {
        return crate::tapered_supports::step(e);
    }
    if e.text("pr_support_type", "tapered") == "cylinder" && !e.flag("pr_auto_supports", true) {
        return crate::cylinder_supports::step(e);
    }
    let support_type = e.text("pr_support_type", "tapered").to_owned();
    let auto_supports = e.flag("pr_auto_supports", true);
    let overhang_deg = e.number("pr_overhang_angle", 45.0);
    let spacing = e.number("pr_density_spacing", 3.5);
    let tip_d = e.number("pr_tip_diameter", 0.55);
    let sprues = e.number("pr_sprues", 3.0).round().clamp(1.0, 12.0) as usize;
    let shaft_d = e.number("pr_diameter", 1.2);
    let len = e.number("pr_length", 4.0);
    let base_enabled = e.flag("pr_base", true);
    let base_shape = if !base_enabled {
        "none".to_owned()
    } else {
        e.text("pr_base_shape", "oval").to_owned()
    };
    let base_thickness = e.number("pr_base_thickness", 1.2);
    let mirror_x = e.flag("pr_mirror_x", false);
    let mirror_y = e.flag("pr_mirror_y", false);
    let auto_repair = e.flag("pr_auto_repair", false);
    let manual_raw = e.text("pr_manual_points", "").to_owned();

    let mut st: PrintState = serde_json::from_value(e.state.clone()).unwrap_or_default();
    if manual_raw != st.setting_snapshot {
        st.manual_points = parse_manual_points(&manual_raw);
        st.setting_snapshot = manual_raw;
    }

    let objs = solids(e);
    if objs.is_empty() {
        let state = json!({
            "manual_points": st.manual_points,
            "setting_snapshot": st.setting_snapshot,
            "pr_manual_list": st.manual_points,
        });
        let r = Reply::ask("3D Printing Supports: select the model(s), Enter", state)
            .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("3D Printing Supports: select the model")
        } else {
            r
        };
    }

    let raw_meshes: Vec<Mesh> = objs
        .iter()
        .filter_map(|s| s.mesh.as_ref())
        .map(to_mesh)
        .collect();

    if let Input::Point { point } = e.input {
        let snapped = snap_to_surface(&raw_meshes, point, 2.5);
        st.manual_points.push(snapped);
    }

    let mut bbox = raw_meshes[0].bbox();
    for m in raw_meshes.iter().skip(1) {
        let mb = m.bbox();
        for axis in 0..3 {
            bbox[0][axis] = bbox[0][axis].min(mb[0][axis]);
            bbox[1][axis] = bbox[1][axis].max(mb[1][axis]);
        }
    }
    let bottom = bbox[0][2];
    let base_z = bottom - len;

    // Print-readiness health check.
    let mut open_edges = 0usize;
    let mut non_manifold = 0usize;
    for m in &raw_meshes {
        let (o, nm) = m.open_and_nonmanifold_edges();
        open_edges += o;
        non_manifold += nm;
    }
    let ready = open_edges == 0 && non_manifold == 0 && raw_meshes.len() == 1;

    let report = analyze_overhangs(&raw_meshes, overhang_deg, spacing);
    let mut auto_tips = if auto_supports && support_type != "ring_sprue" {
        let mut all = report.island_tips.clone();
        all.extend(report.overhang_tips.iter().copied());
        all
    } else {
        Vec::new()
    };

    let mut combined_tips = Vec::new();
    if support_type == "ring_sprue" {
        let low: Vec<Vec3> = raw_meshes
            .iter()
            .flat_map(|m| m.vertices.iter().copied())
            .filter(|v| v[2] < bottom + (bbox[1][2] - bottom) * 0.12)
            .collect();
        let (x0, x1) = low
            .iter()
            .fold((f64::MAX, f64::MIN), |a, v| (a.0.min(v[0]), a.1.max(v[0])));
        let y_mid = if low.is_empty() {
            (bbox[0][1] + bbox[1][1]) * 0.5
        } else {
            low.iter().map(|v| v[1]).sum::<f64>() / low.len() as f64
        };
        for k in 0..sprues {
            let x = if sprues == 1 {
                (x0 + x1) * 0.5
            } else {
                x0 + (x1 - x0) * (k as f64 + 0.5) / sprues as f64
            };
            let tip = low
                .iter()
                .copied()
                .filter(|v| (v[0] - x).abs() < 0.8)
                .min_by(|a, c| (a[0] - x).abs().total_cmp(&(c[0] - x).abs()))
                .unwrap_or([x, y_mid, bottom]);
            combined_tips.push(tip);
        }
    } else {
        if auto_tips.is_empty() && st.manual_points.is_empty() {
            auto_tips.push([(bbox[0][0] + bbox[1][0]) * 0.5, (bbox[0][1] + bbox[1][1]) * 0.5, bottom]);
        }
        combined_tips.extend(auto_tips.iter().copied());
    }
    combined_tips.extend(st.manual_points.iter().copied());
    let final_tips = expand_mirrored_tips(&combined_tips, mirror_x, mirror_y);

    let mut support_meshes: Vec<(&'static str, Mesh)> = Vec::new();
    match support_type.as_str() {
        "cylinder" => {
            for &tip in &final_tips {
                support_meshes.push(("Support cylinder", cylinder_support(tip, base_z, shaft_d)));
            }
        }
        "tree" => {
            for (idx, m) in tree_supports(&final_tips, base_z, tip_d, shaft_d)
                .into_iter()
                .enumerate()
            {
                let name = if idx == 0 { "Support trunk" } else { "Support branch" };
                support_meshes.push((name, m));
            }
        }
        "ring_sprue" => {
            for &tip in &final_tips {
                support_meshes.push(("Sprue", tapered_support(tip, base_z, shaft_d * 0.75, shaft_d)));
            }
        }
        _ => {
            for &tip in &final_tips {
                support_meshes.push(("Support", tapered_support(tip, base_z, tip_d, shaft_d)));
            }
        }
    }

    let pts_xy: Vec<[f64; 2]> = final_tips.iter().map(|p| [p[0], p[1]]).collect();
    if let Some(base_mesh) = make_base(&base_shape, &pts_xy, bbox, base_z, base_thickness) {
        support_meshes.push(("Support base", base_mesh));
    }

    let auto_count = if support_type == "ring_sprue" {
        sprues
    } else {
        auto_tips.len()
    };
    let manual_count = st.manual_points.len();
    let total_supports = final_tips.len();

    if matches!(e.input, Input::Enter) {
        let mut created: Vec<Geo> = support_meshes
            .into_iter()
            .map(|(name, m)| m.geo(name, None, Some("Supports")))
            .collect();
        let mut repaired_msg = String::new();
        if auto_repair && !ready {
            let fused = mesh_repair::merge_and_repair(&raw_meshes, 0.10, 2_000_000, 1, 100.0);
            if fused.triangles.is_empty() || !fused.is_closed() {
                return Reply::ask("3D Printing",json!({})).refuse("automatic repair could not create a closed print copy");
            } else {
                created.push(fused.geo("Repaired print solid", None, None));
                repaired_msg = " + repaired solid".to_owned();
            }
        }
        let reply = Reply::finish(created).say(format!(
            "3D Printing Supports: {total_supports} supports ({support_type}, {auto_count} auto, {manual_count} manual){repaired_msg}"
        ));
        return reply;
    }

    let mut preview: Vec<Geo> = support_meshes
        .iter()
        .flat_map(|(_, m)| m.wire())
        .collect();
    preview.extend(report.marker_lines);
    let state = json!({
        "manual_points": st.manual_points,
        "setting_snapshot": st.setting_snapshot,
        "pr_manual_list": st.manual_points,
        "pr_health": {
            "ready": ready,
            "open_edges": open_edges,
            "non_manifold": non_manifold,
            "parts": raw_meshes.len(),
            "auto_count": auto_count,
            "manual_count": manual_count,
            "total_supports": total_supports,
            "overhang_faces": report.overhang_face_count,
        }
    });
    Reply::ask(
        format!(
            "3D Printing Supports: {total_supports} supports ({auto_count} auto, {manual_count} manual). Click model to add support, Enter to create"
        ),
        state,
    )
    .want(Want::Point)
    .preview(preview)
}
