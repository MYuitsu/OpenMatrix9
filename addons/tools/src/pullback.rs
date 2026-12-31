// SPDX-License-Identifier: LGPL-2.1-or-later
//! `BuilderSurfacePullback` (Matrix 8/9 Tools > Surface Pullback):
//! Pulls a closed curve on/near a target surface to carve a tapered (`Bevel Edge` +
//! `Extrude Distance`) or straight pocket (`Drop Depth`), optionally generating a matching `Cap`
//! solid, and preserves CPlane-normal height-preserving `Project` mode for open curves/meshes.
use crate::{curves, fmt, smooth, solids, to_mesh};
use lamynus_addon_abi::session::{
    Event, Geo, Input, Replacement, Reply, Selected, SelectedMesh, Vec3, Want, add, cross, dist,
    dot, norm, scale, sub, unit,
};
use lamynus_addon_geom::csg::{self, Op};
use lamynus_addon_geom::mesh::Mesh;
use lamynus_addon_geom::path::Target;
use lamynus_addon_geom::shapes;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Default, Serialize, Deserialize)]
struct Group {
    items: Vec<Selected>,
}

fn closest_point_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return add(a, scale(ab, v));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return add(a, scale(ac, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    add(a, add(scale(ab, v), scale(ac, w)))
}

fn pull_to_surface(
    p: Vec3,
    mesh: &Mesh,
    cplane_n: Vec3,
    drop_target: Option<&Target>,
) -> (Vec3, Vec3) {
    if let Some(t) = drop_target
        && let Some((q, n)) = t.drop(add(p, scale(cplane_n, 1e6)))
        && dist(p, q) < 12.0
    {
        return (q, unit(n));
    }
    let mut best_d2 = f64::INFINITY;
    let mut best_q = p;
    let mut best_n = cplane_n;
    for t in &mesh.triangles {
        let a = mesh.vertices[t[0] as usize];
        let b = mesh.vertices[t[1] as usize];
        let c = mesh.vertices[t[2] as usize];
        let q = closest_point_on_tri(p, a, b, c);
        let d = sub(p, q);
        let d2 = dot(d, d);
        if d2 < best_d2 {
            best_d2 = d2;
            best_q = q;
            let cr = cross(sub(b, a), sub(c, a));
            if norm(cr) > 1e-12 {
                best_n = unit(cr);
            }
        }
    }
    (best_q, best_n)
}

fn dedup_loop(pts: &[Vec3]) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|&q| dist(p, q) > 1e-5) {
            out.push(p);
        }
    }
    if out.len() > 2 && dist(*out.last().unwrap(), out[0]) <= 1e-5 {
        out.pop();
    }
    out
}

fn ear_clip(poly: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let cross2 = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let in_tri = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        cross2(a, b, p) >= -1e-9 && cross2(b, c, p) >= -1e-9 && cross2(c, a, p) >= -1e-9
    };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n + 8 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (i0, i1, i2) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (poly[i0], poly[i1], poly[i2]);
            if cross2(a, b, c) <= 1e-10 {
                continue;
            }
            let contains = idx.iter().any(|&k| {
                k != i0 && k != i1 && k != i2 && in_tri(poly[k], a, b, c)
            });
            if !contains {
                tris.push([i0, i1, i2]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    }
    if tris.is_empty() && n >= 3 {
        for i in 1..n - 1 {
            tris.push([0, i, i + 1]);
        }
    }
    tris
}

fn build_frustum_rings(
    surface_loop: &[Vec3],
    avg_n: Vec3,
    top_lift: f64,
    drop_depth: f64,
    bevel_edge: bool,
    extrude_distance: f64,
) -> Option<(Vec<Vec3>, Vec<Vec3>, Vec3)> {
    let mut base = dedup_loop(surface_loop);
    if base.len() < 3 {
        return None;
    }
    let center = scale(
        base.iter().fold([0.0; 3], |s, &p| add(s, p)),
        1.0 / base.len() as f64,
    );
    let mut u_axis = unit(sub(base[0], center));
    if norm(u_axis) < 1e-6 {
        let alt = if avg_n[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        u_axis = unit(cross(avg_n, alt));
    } else {
        u_axis = unit(sub(u_axis, scale(avg_n, dot(u_axis, avg_n))));
    }
    let v_axis = unit(cross(avg_n, u_axis));

    let area2: f64 = (0..base.len())
        .map(|i| {
            let p = sub(base[i], center);
            let q = sub(base[(i + 1) % base.len()], center);
            dot(p, u_axis) * dot(q, v_axis) - dot(q, u_axis) * dot(p, v_axis)
        })
        .sum();
    if area2 < 0.0 {
        base.reverse();
    }

    let ext = extrude_distance.max(drop_depth + 0.15);
    let bot_scale = if bevel_edge {
        (1.0 - drop_depth / ext).clamp(0.10, 0.98)
    } else {
        1.0
    };
    let top_scale = if bevel_edge && top_lift > 1e-5 {
        1.0 + top_lift / ext
    } else {
        1.0
    };

    let scale_ring = |scale_xy: f64, z_shift: f64| -> Vec<Vec3> {
        base.iter()
            .map(|&p| {
                let d = sub(p, center);
                let dn = scale(avg_n, dot(d, avg_n));
                let dt = sub(d, dn);
                add(
                    add(center, add(scale(dt, scale_xy), dn)),
                    scale(avg_n, z_shift),
                )
            })
            .collect()
    };

    let top = scale_ring(top_scale, top_lift);
    let bot = scale_ring(bot_scale, -drop_depth);
    Some((top, bot, center))
}

fn closed_frustum_mesh(top: &[Vec3], bot: &[Vec3], avg_n: Vec3) -> Option<Mesh> {
    let n = top.len();
    if n < 3 || bot.len() != n {
        return None;
    }
    let center = scale(top.iter().fold([0.0; 3], |s, &p| add(s, p)), 1.0 / n as f64);
    let mut u_axis = unit(sub(top[0], center));
    u_axis = unit(sub(u_axis, scale(avg_n, dot(u_axis, avg_n))));
    let v_axis = unit(cross(avg_n, u_axis));
    let poly2d: Vec<[f64; 2]> = top
        .iter()
        .map(|&p| {
            let d = sub(p, center);
            [dot(d, u_axis), dot(d, v_axis)]
        })
        .collect();
    let cap_tris = ear_clip(&poly2d);

    let mut mesh = Mesh::default();
    mesh.vertices.extend_from_slice(top);
    mesh.vertices.extend_from_slice(bot);

    // Side quads
    for k in 0..n {
        let kn = (k + 1) % n;
        let (t0, t1, b1, b0) = (k as u32, kn as u32, (n + kn) as u32, (n + k) as u32);
        mesh.triangles.push([t0, b0, b1]);
        mesh.triangles.push([t0, b1, t1]);
    }
    // Top cap (+avg_n)
    for [a, b, c] in &cap_tris {
        mesh.triangles.push([*a as u32, *b as u32, *c as u32]);
    }
    // Bottom cap (-avg_n)
    for [a, b, c] in &cap_tris {
        mesh.triangles
            .push([(n + *a) as u32, (n + *c) as u32, (n + *b) as u32]);
    }
    if mesh.volume() < 0.0 {
        for t in &mut mesh.triangles {
            t.swap(1, 2);
        }
    }
    Some(mesh)
}

/// Split T-junction edges on CSG Boolean output so every edge is shared by two opposite
/// half-edges and `Mesh::is_closed()` passes cleanly.
fn heal_tjunctions(mut m: Mesh) -> Mesh {
    let tol2 = 1e-10;
    for _pass in 0..4 {
        let mut edge_count = std::collections::HashMap::<(u32, u32), u32>::new();
        for t in &m.triangles {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *edge_count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        let open_verts: Vec<u32> = {
            let mut set = std::collections::BTreeSet::new();
            for (&(a, b), &c) in &edge_count {
                if c != 2 {
                    set.insert(a);
                    set.insert(b);
                }
            }
            set.into_iter().collect()
        };
        if open_verts.is_empty() {
            break;
        }
        let mut changed = false;
        let mut next_tris = Vec::with_capacity(m.triangles.len() + 16);
        for &t in &m.triangles {
            let mut split: Option<(usize, u32)> = None;
            'edge: for k in 0..3 {
                let (i0, i1) = (t[k], t[(k + 1) % 3]);
                let key = (i0.min(i1), i0.max(i1));
                if edge_count.get(&key).copied().unwrap_or(0) == 2 {
                    continue;
                }
                let (pa, pb) = (m.vertices[i0 as usize], m.vertices[i1 as usize]);
                let ab = sub(pb, pa);
                let ab2 = dot(ab, ab);
                if ab2 < 1e-12 {
                    continue;
                }
                for &vi in &open_verts {
                    if vi == i0 || vi == i1 || vi == t[(k + 2) % 3] {
                        continue;
                    }
                    let pv = m.vertices[vi as usize];
                    let proj = dot(sub(pv, pa), ab) / ab2;
                    if proj > 1e-5 && proj < 1.0 - 1e-5 {
                        let q = add(pa, scale(ab, proj));
                        let err = sub(pv, q);
                        if dot(err, err) < tol2 {
                            split = Some((k, vi));
                            break 'edge;
                        }
                    }
                }
            }
            if let Some((k, vi)) = split {
                let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
                next_tris.push([a, vi, c]);
                next_tris.push([vi, b, c]);
                changed = true;
            } else {
                next_tris.push(t);
            }
        }
        m.triangles = next_tris;
        if !changed {
            break;
        }
    }
    m
}

fn run_inset_pullback(
    e: &Event,
    target: &Selected,
    target_sm: &SelectedMesh,
    curve: &Selected,
    mode: &str,
    drop_depth: f64,
    bevel_edge: bool,
    extrude_distance: f64,
    keep_original: bool,
) -> Reply {
    let cplane_n = e.plane.normal();
    let drop_target = Target::new(target_sm, cplane_n);
    if target.kind!="mesh" {
        return Reply::ask("Surface Pullback",json!({})).refuse("select a source mesh for mesh cutting, or Surface Inset for a NURBS wall");
    }
    let target_mesh = to_mesh(target_sm);

    let pulled: Vec<(Vec3, Vec3)> = curve
        .points
        .iter()
        .map(|&p| pull_to_surface(p, &target_mesh, cplane_n, drop_target.as_ref()))
        .collect();
    let loop_pts: Vec<Vec3> = pulled.iter().map(|&(p, _)| p).collect();
    let mut avg_n = unit(pulled.iter().fold([0.0; 3], |s, &(_, n)| add(s, n)));
    if norm(avg_n) < 1e-6 {
        avg_n = cplane_n;
    }

    let Some((cutter_top, cutter_bot, center)) =
        build_frustum_rings(&loop_pts, avg_n, 0.45, drop_depth, bevel_edge, extrude_distance)
    else {
        return Reply::ask("Surface Pullback: closed curve needs at least 3 distinct points", json!({}))
            .refuse("Surface Pullback: invalid closed curve");
    };
    let Some(cutter) = closed_frustum_mesh(&cutter_top, &cutter_bot, avg_n) else {
        return Reply::ask("Surface Pullback: unable to build inset cutter", json!({}))
            .refuse("Surface Pullback: cutter error");
    };

    if matches!(e.input, Input::Enter) {
        let carved = if target_mesh.is_closed() {
            let b = heal_tjunctions(shapes::weld(
                &csg::boolean(&target_mesh, &cutter, Op::Difference),
                1e-5,
            ));
            if b.triangles.is_empty() {
                cutter.clone()
            } else {
                b
            }
        } else {
            cutter.clone()
        };

        let cap_mesh = if mode == "cap" {
            let flush = build_frustum_rings(&loop_pts, avg_n, 0.0, drop_depth, bevel_edge, extrude_distance)
                .and_then(|(t, b, _)| closed_frustum_mesh(&t, &b, avg_n));
            if target_mesh.is_closed() {
                let isect = heal_tjunctions(shapes::weld(
                    &csg::boolean(&target_mesh, &cutter, Op::Intersection),
                    1e-5,
                ));
                if !isect.triangles.is_empty() && isect.volume() > 1e-5 {
                    Some(isect)
                } else {
                    flush
                }
            } else {
                flush
            }
        } else {
            None
        };

        let what = format!(
            "{} (depth {} mm{})",
            if mode == "cap" { "Insert + Cap" } else { "Insert Only" },
            fmt(drop_depth),
            if bevel_edge {
                format!(", bevel extrude {} mm", fmt(extrude_distance))
            } else {
                String::new()
            }
        );

        let mut created = Vec::new();
        let mut replace = Vec::new();
        if keep_original {
            created.push(carved.geo(&format!("{} Inset", target.name), None, None));
        } else {
            replace.push(Replacement {
                id: target.id.clone(),
                geo: carved.geo(&target.name, None, None),
            });
        }
        if let Some(cap) = cap_mesh {
            created.push(cap.geo("Surface Pullback Cap", None, None));
        }
        let mut r = Reply::finish(created).say(format!("Surface Pullback: {what}"));
        r.replace = replace;
        return r;
    }

    // Preview: surface loop + recessed floor loop + 4 bevel struts + Drop Depth VCH arrow
    let mut preview = Vec::new();
    let Some((surf_top, surf_bot, _)) =
        build_frustum_rings(&loop_pts, avg_n, 0.0, drop_depth, bevel_edge, extrude_distance)
    else {
        return Reply::ask("Surface Pullback: adjust settings", json!({})).want(Want::Objects);
    };
    preview.extend(smooth(&surf_top, true));
    preview.extend(smooth(&surf_bot, true));
    let step = (surf_top.len() / 4).max(1);
    for k in (0..surf_top.len()).step_by(step) {
        preview.push(Geo::Line {
            start: surf_top[k],
            end: surf_bot[k],
        });
    }

    let handles = json!([{
        "id": "sp_depth",
        "key": "sp_drop_depth",
        "label": "DropDepth",
        "pos": add(center, scale(avg_n, -drop_depth)),
        "axis": scale(avg_n, -1.0),
        "value": drop_depth,
        "min": 0.05,
        "max": 20.0,
        "scale": 1.0,
        "color": [255, 205, 70],
        "kind": "arrow"
    }]);
    let state = json!({
        "sp_has_pair": true,
        "builder_handles": handles,
    });
    Reply::ask(
        format!(
            "Surface Pullback ({}): depth {} mm{}. Drag depth handle or adjust in builder, Enter to apply",
            if mode == "cap" { "Cap" } else { "Insert Only" },
            fmt(drop_depth),
            if bevel_edge {
                format!(", bevel {} mm", fmt(extrude_distance))
            } else {
                String::new()
            }
        ),
        state,
    )
    .want(Want::Objects)
    .preview(preview)
}

pub fn surface_pullback(e: &Event) -> Reply {
    let label = "Surface Pullback";
    let mode = e.text("sp_mode", "insert_only").to_owned();
    let drop_depth = e.number("sp_drop_depth", 0.8).clamp(0.05, 20.0);
    let bevel_edge = e.flag("sp_bevel_edge", false);
    let extrude_distance = e.number("sp_extrude_distance", 4.0).clamp(0.15, 50.0);
    let keep_original = e.flag("sp_keep_original", false);

    // 1-step convenience: closed curve + target solid both already selected (in Inset/Cap modes).
    if mode != "project" {
        let solid_sel = solids(e).into_iter().next();
        let closed_crv = curves(e).into_iter().find(|c| c.closed);
        if let (Some(target), Some(crv)) = (solid_sel, closed_crv)
            && let Some(target_sm) = target.mesh.as_ref()
        {
            return run_inset_pullback(
                e,
                target,
                target_sm,
                crv,
                &mode,
                drop_depth,
                bevel_edge,
                extrude_distance,
                keep_original,
            );
        }
    }

    // Standard 2-step flow (locking items first, then selecting target surface).
    let mut st: Group = crate::load(e);
    if st.items.is_empty() {
        if matches!(e.input, Input::Enter) && !e.selection.is_empty() {
            st.items = e.selection.clone();
            return Reply::ask(
                format!(
                    "{label}: {} objects. Now select the target surface, Enter",
                    st.items.len()
                ),
                crate::save(&st),
            )
            .want(Want::Objects);
        }
        return Reply::ask(
            format!("{label}: select closed inset curve (or flat design on CPlane) + target surface, Enter"),
            crate::save(&st),
        )
        .want(Want::Objects);
    }

    let ids: Vec<&str> = st.items.iter().map(|s| s.id.as_str()).collect();
    let Some(target) = e
        .selection
        .iter()
        .find(|s| !ids.contains(&s.id.as_str()) && s.mesh.is_some())
    else {
        return Reply::ask(
            format!("{label}: select the target surface, Enter"),
            crate::save(&st),
        )
        .want(Want::Objects);
    };

    let target_sm = target.mesh.as_ref().unwrap();

    if mode != "project"
        && st.items.len() == 1
        && st.items[0].kind == "curve"
        && st.items[0].closed
    {
        return run_inset_pullback(
            e,
            target,
            target_sm,
            &st.items[0],
            &mode,
            drop_depth,
            bevel_edge,
            extrude_distance,
            keep_original,
        );
    }

    // Legacy / `project` mode: preserve CPlane height along dropped surface normal.
    let n = e.plane.normal();
    let t = Target::new(target_sm, n);
    let pull = |p: Vec3| -> Vec3 {
        let h = e.plane.local(p)[2];
        t.as_ref()
            .and_then(|t| t.drop(add(p, scale(n, 1e6))))
            .map_or(p, |(q, nn)| add(q, scale(nn, h)))
    };
    let mut out = Vec::new();
    for s in &st.items {
        if let Some(m) = &s.mesh {
            let v: Vec<Vec3> = m.vertices.iter().map(|&p| pull(p)).collect();
            out.push(Geo::Mesh {
                name: format!("{} on surface", s.name),
                vertices: v,
                triangles: m.triangles.clone(),
                meta: None,
                layer: None,
            });
        } else if s.kind == "curve" {
            let p: Vec<Vec3> = s.points.iter().map(|&p| pull(p)).collect();
            out.extend(smooth(&p, s.closed));
        }
    }
    if !matches!(e.input, Input::Enter) {
        return Reply::ask(
            format!("{label}: {} objects onto the surface, Enter", out.len()),
            crate::save(&st),
        )
        .want(Want::Objects)
        .preview(
            out.iter()
                .filter(|g| !matches!(g, Geo::Mesh { .. }))
                .cloned()
                .collect(),
        );
    }
    let k = out.len();
    Reply::finish(out).say(format!("{label}: {k} objects"))
}
