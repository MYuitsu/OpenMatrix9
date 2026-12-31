// SPDX-License-Identifier: LGPL-2.1-or-later
//! Mesh Repair & Solid Merger (`BuilderMeshRepair`): cleans single meshes (weld, degenerate
//! cleanup, hole capping, outward orientation) or fuses multi-part heavy prong/shank assemblies
//! into a single watertight mesh using multi-threaded Voxel/SDF solid union.
use crate::{built, fmt, reduce, sel_mesh, solids, to_mesh};
use lamynus_addon_abi::session::{Event, Input, Reply, SelectedMesh, Want, cross, dist, norm, sub};
use lamynus_addon_geom::mesh::Mesh;
use lamynus_addon_geom::{sdf, shapes};
use serde_json::json;

/// Weld, drop degenerate triangles, fill holes and turn the normals outward.
pub fn repair(m: &SelectedMesh, tol: f64) -> Mesh {
    let welded = shapes::weld(&to_mesh(m), tol);
    let tris: Vec<[u32; 3]> = welded
        .triangles
        .iter()
        .copied()
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .filter(|t| {
            let [a, b, c] = [
                welded.vertices[t[0] as usize],
                welded.vertices[t[1] as usize],
                welded.vertices[t[2] as usize],
            ];
            norm(cross(sub(b, a), sub(c, a))) > 1e-16
        })
        .collect();
    let m = Mesh {
        vertices: welded.vertices,
        triangles: tris,
    };
    let (mut m, _) = shapes::cap_holes(&m);
    if m.volume() < 0.0 {
        for t in &mut m.triangles {
            t.swap(1, 2);
        }
    }
    m
}

/// Resolve voxel cell size (mm) from a named quality preset or custom value.
pub fn resolve_cell(preset: &str, custom_mm: f64) -> f64 {
    match preset {
        "fast" => 0.15,
        "standard" => 0.08,
        "fine" => 0.05,
        _ => custom_mm.clamp(0.03, 0.50),
    }
}

/// Fuse one or more meshes into a single watertight solid mesh with optional Taubin smoothing
/// and watertight-preserving triangle decimation.
pub fn merge_and_repair(
    meshes: &[Mesh],
    cell: f64,
    max_voxels: usize,
    smooth_iters: usize,
    simplify_percent: f64,
) -> Mesh {
    let refs: Vec<&Mesh> = meshes.iter().filter(|m| !m.triangles.is_empty()).collect();
    if refs.is_empty() {
        return Mesh::default();
    }
    let out = sdf::voxel_union(&refs, cell, max_voxels, smooth_iters);
    if out.triangles.is_empty() || simplify_percent >= 99.5 {
        return out;
    }
    let target = (simplify_percent / 100.0).clamp(0.05, 1.0);
    let want = ((out.triangles.len() as f64) * target).max(24.0);
    let b = out.bbox();
    let diag = dist(b[0], b[1]).max(1e-6);
    let sm = sel_mesh(&out);
    let (mut lo, mut hi) = (diag * 1e-5, diag / 4.0);
    let mut best = out.clone();
    for _ in 0..24 {
        let mid = (lo * hi).sqrt();
        let r = reduce(&sm, mid);
        if (r.triangles.len() as f64) > want {
            lo = mid;
        } else {
            hi = mid;
            best = r;
        }
    }
    let candidate = repair(&sel_mesh(&best), (cell * 0.01).max(1e-5));
    if !candidate.triangles.is_empty() && candidate.is_closed() {
        candidate
    } else {
        out
    }
}

pub fn mesh_repair(e: &Event) -> Reply {
    let tol = e.number("mr_tolerance", 0.001);
    let mode = e.text("mr_mode", "auto").to_owned();
    let preset = e.text("mr_preset", "standard").to_owned();
    let custom_res = e.number("mr_resolution", 0.08);
    let smooth_iters = e.number("mr_smooth_iters", 1.0).round().clamp(0.0, 5.0) as usize;
    let simplify_percent = e.number("mr_simplify_percent", 100.0).clamp(10.0, 100.0);
    let delete_input = e.flag("mr_delete_input", false);

    let objs = solids(e);
    if objs.is_empty() {
        let r = Reply::ask(
            "Mesh Repair: select meshes or solids to repair/merge, Enter",
            json!({}),
        )
        .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse("Mesh Repair: select meshes or solids")
        } else {
            r
        };
    }

    let in_parts = objs.len();
    let in_tris: usize = objs
        .iter()
        .filter_map(|s| s.mesh.as_ref())
        .map(|m| m.triangles.len())
        .sum();
    let cell = resolve_cell(&preset, custom_res);
    let merge = mode == "voxel_union" || (mode == "auto" && in_parts >= 2);

    if objs
        .iter()
        .any(|s| s.mesh.as_ref().is_none_or(|m| m.triangles.is_empty()))
    {
        return Reply::ask("Mesh Repair", json!({}))
            .refuse("missing geometry for one or more inputs");
    }
    if !merge {
        let mut r = built(e, "Mesh Repair", "select meshes to repair, Enter", || {
            let mut items = Vec::new();
            for s in &objs {
                let m = repair(s.mesh.as_ref().ok_or("missing source mesh")?, tol);
                if m.triangles.is_empty() || !m.is_closed() {
                    return Err(format!(
                        "{}: repair left open or non-manifold edges",
                        s.name
                    ));
                }
                items.push(m.geo(&s.name, None, None));
            }
            Ok((items, format!("{} meshes repaired", objs.len())))
        });
        if r.done && delete_input {
            r.delete = objs.iter().map(|s| s.id.clone()).collect();
        }
        if !r.done {
            r.state = json!({
                "mr_input_parts": in_parts,
                "mr_input_tris": in_tris,
                "mr_cell_mm": cell,
                "mr_will_merge": false,
            });
        }
        return r;
    }

    let raw_meshes: Vec<Mesh> = objs
        .iter()
        .filter_map(|s| s.mesh.as_ref())
        .map(to_mesh)
        .collect();

    if !matches!(e.input, Input::Enter) {
        let preview_cell = (cell * 2.5).max(0.20);
        let preview_mesh = merge_and_repair(&raw_meshes, preview_cell, 350_000, 0, 100.0);
        let preview_tris = preview_mesh.triangles.len();
        let state = json!({
            "mr_input_parts": in_parts,
            "mr_input_tris": in_tris,
            "mr_preview_tris": preview_tris,
            "mr_cell_mm": cell,
            "mr_will_merge": true,
        });
        return Reply::ask(
            format!(
                "Mesh Repair: {in_parts} parts ({in_tris} tris) → 1 solid preview (~{preview_tris} tris, cell {} mm). Enter to fuse",
                fmt(cell)
            ),
            state,
        )
        .want(Want::Objects)
        .preview(preview_mesh.wire());
    }

    let start = std::time::Instant::now();
    let out = merge_and_repair(&raw_meshes, cell, 4_000_000, smooth_iters, simplify_percent);
    if out.triangles.is_empty() {
        return Reply::ask("Mesh Repair: failed to fuse selected geometry", json!({}))
            .refuse("Mesh Repair: voxel union produced empty mesh");
    }
    let elapsed_ms = start.elapsed().as_millis();
    let (open, nm) = out.open_and_nonmanifold_edges();
    let vol = out.volume();
    if open != 0 || nm != 0 || !vol.is_finite() || vol.abs() <= 1e-12 {
        return Reply::ask("Mesh Repair", json!({})).refuse(format!(
            "incomplete repair: {open} open, {nm} non-manifold edges"
        ));
    }
    let out_tris = out.triangles.len();
    let mut r = Reply::finish(vec![out.geo("Merged solid mesh", None, None)]).say(format!(
        "Mesh Repair: {in_parts} parts ({in_tris} tris) → 1 watertight mesh ({out_tris} tris, {open} open, {nm} non-manifold, vol {} mm³, {elapsed_ms} ms)",
        fmt(vol)
    ));
    if delete_input {
        r.delete = objs.iter().map(|s| s.id.clone()).collect();
    }
    r
}
