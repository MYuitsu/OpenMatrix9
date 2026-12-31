// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_addon_geom::{fit, pick::SurfRef};

fn support(e: &Event) -> Result<SurfRef, String> {
    let mut candidates = e
        .selection
        .iter()
        .filter(|s| s.kind != "curve" && s.gem.is_none());
    let s = candidates.next().ok_or("select a support surface")?;
    if candidates.next().is_some() {
        return Err("select only one surface".into());
    }
    // Never derive a CAD result from a solid's display tessellation.
    if s.kind != "mesh" && !matches!(s.exact, Some(Geo::Surface { .. })) {
        return Err("select a single untrimmed NURBS surface or a source mesh".into());
    }
    SurfRef::of(s).ok_or_else(|| "invalid surface".into())
}

pub(super) fn center_line(e: &Event) -> Reply {
    built(
        e,
        "Center Line",
        "select a surface and two open curves on it, Enter",
        || {
            let cs = curves(e);
            if cs.len() != 2 || cs.iter().any(|c| c.closed) {
                return Err("select two open curves".into());
            }
            let target = if e.flag("cl_mean_only", false) && e.selection.len() == 2 {
                None
            } else {
                Some(support(e)?)
            };
            let a = Path::new(&cs[0].points, false).ok_or("invalid first curve")?;
            let b = Path::new(&cs[1].points, false).ok_or("invalid second curve")?;
            let flip = dist(a.at(0.), b.at(0.)) + dist(a.at(a.length()), b.at(b.length()))
                > dist(a.at(0.), b.at(b.length())) + dist(a.at(a.length()), b.at(0.));
            let mut pts = Vec::new();
            for i in 0..=64 {
                let f = i as f64 / 64.;
                let x = a.at(f * a.length());
                let y = b.at((if flip { 1. - f } else { f }) * b.length());
                let mut p = scale(add(x, y), 0.5);
                if let Some(ref surface) = target {
                    for q in [x, y] {
                        if dist(q, surface.closest(q).ok_or("projection failed")?.0) > 0.01 {
                            return Err("both curves must lie on the selected surface".into());
                        }
                    }
                    p = surface.closest(p).ok_or("projection failed")?.0;
                }
                pts.push(p);
            }
            let line = smooth(&pts, false).ok_or("degenerate center line")?;
            if let Some(ref surface) = target {
                for p in nurbs::samples(&line, 256) {
                    if dist(p, surface.closest(p).ok_or("projection failed")?.0) > 0.01 {
                        return Err("center line leaves the surface".into());
                    }
                }
            }
            Ok((vec![line], "center curve".into()))
        },
    )
}

pub(super) fn inset(e: &Event) -> Reply {
    let mut picks = Vec::<Vec3>::new();
    let mut target = None;
    if e.flag("si_reverse",false) {
        let mut surfaces = e.selection.iter().filter(|s|s.kind!="curve" && s.gem.is_none());
        let Some(s) = surfaces.next() else {
            return Reply::ask("Surface Inset: select the support surface first",json!({})).want(Want::Objects);
        };
        if surfaces.next().is_some() || support(e).is_err() {
            return Reply::ask("Surface Inset: select one source surface or mesh",json!({})).want(Want::Objects);
        }
        target = Some(&s.id);
        if e.state["inset_target"].as_str()==Some(s.id.as_str()) {
            picks = serde_json::from_value(e.state["inset_direction"].clone()).unwrap_or_default();
        }
        let mut invalid = false;
        match e.input {
            Input::Undo => { picks.pop(); }
            Input::Point {point} if picks.len()<2 => {
                if picks.first().is_some_and(|&p|dist(p,point)<1e-8) { invalid = true; }
                else { picks.push(point); }
            }
            _ => {}
        }
        if picks.len()<2 {
            let mut reply = Reply::ask(format!("Surface Inset: pick direction point {} of 2",picks.len()+1),
                json!({"inset_target":target,"inset_direction":picks,"can_accept":false})).want(Want::Point);
            reply.rubber_from = picks.first().copied();
            if !picks.is_empty() {
                reply.options.push(lamynus_addon_abi::session::OptionToken::action("Undo"));
            }
            return if invalid || matches!(e.input,Input::Enter) { reply.refuse("pick two distinct points") } else { reply };
        }
    }
    let mut reply = built(
        e,
        "Surface Inset",
        "select a surface and a closed curve on it, Enter",
        || {
            let surface = support(e)?;
            let cs = curves(e);
            if cs.len() != 1 || !cs[0].closed || e.selection.len() != 2 {
                return Err("select one closed curve on the surface".into());
            }
            let curve = cs[0];
            let length = e.number("si_depth", 0.5);
            let angle = e.number("si_angle", 0.).to_radians();
            let tol = e.number("si_tolerance", 0.01);
            if !(0.01..=0.1).contains(&tol)
                || length <= 0.
                || angle.abs() >= std::f64::consts::FRAC_PI_2
            {
                return Err("invalid length, angle or tolerance".into());
            }
            let path = Path::new(&curve.points, true).ok_or("invalid boundary")?;
            let count = e.number("si_splits", 64.).clamp(8., 512.) as usize;
            let mut ring: Vec<_> = (0..count)
                .map(|i| path.at(i as f64 * path.length() / count as f64))
                .collect();
            // Retain the corners of polygonal boundaries.
            let polygon = matches!(curve.exact, Some(Geo::Polyline { .. }))
                || (curve.exact.is_none() && curve.points.len() <= 16);
            if polygon {
                ring = curve.points.clone();
            }
            if ring.len() < 3 {
                return Err("degenerate boundary".into());
            }
            let mut bottom = Vec::new();
            let area = ring.iter().enumerate().fold([0.; 3], |acc, (i, &p)| {
                add(
                    acc,
                    cross(sub(p, ring[0]), sub(ring[(i + 1) % ring.len()], ring[0])),
                )
            });
            let reference = surface.closest(ring[0]).ok_or("projection failed")?.1;
            let direction = if dot(area, reference) < 0. { -1. } else { 1. };
            for (i, &p) in ring.iter().enumerate() {
                let (q, n) = surface.closest(p).ok_or("projection failed")?;
                if dist(p, q) > tol {
                    return Err("curve must lie on the support surface".into());
                }
                let tangent = unit(sub(
                    ring[(i + 1) % ring.len()],
                    ring[(i + ring.len() - 1) % ring.len()],
                ));
                let inside = scale(unit(cross(n, tangent)), direction);
                // Project the user direction into each local tangent plane.
                let pitch_axis = if let [a,b] = picks.as_slice() {
                    let v = unit(sub(*b,*a));
                    let projected = sub(v,scale(n,dot(n,v)));
                    if norm(projected)<1e-8 && angle.abs()>1e-9 {
                        return Err("direction is normal to the surface, pick another direction".into());
                    }
                    unit(projected)
                } else {
                    inside
                };
                bottom.push(add(
                    q,
                    scale(
                        sub(scale(pitch_axis, angle.sin()), scale(n, angle.cos())),
                        length,
                    ),
                ));
            }
            ring.push(ring[0]);
            bottom.push(bottom[0]);
            let degree = if polygon { 1 } else { 3 };
            let rows = [ring, bottom];
            let wall = if e.text("si_surface", "sweep") == "loft" {
                fit::surface_through(&rows, [1, degree])
            } else {
                let grid: Vec<_> = rows[0]
                    .iter()
                    .zip(&rows[1])
                    .map(|(&p, &q)| vec![p, q])
                    .collect();
                fit::surface_through(&grid, [degree, 1])
            }
            .ok_or("cannot fit inset wall")?;
            Ok((vec![wall], format!("inset wall {} mm", fmt(length))))
        },
    );
    if let Some(id)=target {
        reply.state["inset_target"]=json!(id);
        reply.state["inset_direction"]=json!(picks);
        if !reply.done {
            reply.options.push(lamynus_addon_abi::session::OptionToken::action("Undo"));
        }
        if !reply.done && curves(e).is_empty() {
            reply.prompt="Surface Inset: select the closed boundary on the surface, Enter".into();
        }
    }
    reply
}

pub(super) fn map_mesh(e: &Event) -> Reply {
    built(
        e,
        "Mesh Mapper",
        "select a mesh, top then bottom or left then right guide, Enter",
        || {
            let cs = curves(e);
            let source = e
                .selection
                .iter()
                .find(|s| s.kind == "mesh" && s.gem.is_none())
                .ok_or("select a source mesh")?;
            if e.selection.len() != 3 || cs.len() != 2 || cs.iter().any(|c| c.closed) {
                return Err("two open guides and one source mesh required".into());
            }
            let mesh = source
                .mesh
                .as_ref()
                .filter(|m| !m.triangles.is_empty())
                .ok_or("missing mesh")?;
            let [lo, hi] = to_mesh(mesh).bbox();
            let span = sub(hi, lo);
            if span[0] <= 1e-9 || span[1] <= 1e-9 {
                return Err("mesh has no XY extent".into());
            }
            let sides = e.text("map_lines", "top_bottom") == "left_right";
            let maintain = e.flag("map_maintain_z", true);
            let guide = |c: &Selected| {
                let mut pts = c.points.clone();
                let d = sub(pts[pts.len() - 1], pts[0]);
                if if sides { d[1] > 0. } else { d[0] < 0. } {
                    pts.reverse();
                }
                Path::new(&pts, false).ok_or("invalid guide")
            };
            let a = guide(cs[0])?;
            let b = guide(cs[1])?;
            let mut vertices = Vec::with_capacity(mesh.vertices.len());
            for &p in &mesh.vertices {
                let x = (p[0] - lo[0]) / span[0];
                let y = (p[1] - lo[1]) / span[1];
                let (u, v) = if sides { (1. - y, x) } else { (x, 1. - y) };
                let start = a.at(u * a.length());
                let end = b.at(u * b.length());
                let width = dist(start, end);
                if width < 1e-9 {
                    return Err("guides meet or cross".into());
                }
                let mut q = add(start, scale(sub(end, start), v));
                let ratio = if maintain {
                    1.
                } else {
                    width / span[if sides { 0 } else { 1 }]
                };
                q[2] += (p[2] - lo[2]) * ratio;
                vertices.push(q);
            }
            let mapped = Mesh {
                vertices,
                triangles: mesh.triangles.clone(),
            };
            if mapped.triangles.iter().any(|t| {
                let [i, j, k] = t.map(|n| n as usize);
                let v = &mapped.vertices;
                i >= v.len()
                    || j >= v.len()
                    || k >= v.len()
                    || norm(cross(sub(v[j], v[i]), sub(v[k], v[i]))) < 1e-12
            }) {
                return Err("mapping would collapse a face".into());
            }
            if mapped.is_closed() && mapped.volume() * to_mesh(mesh).volume() <= 0. {
                return Err("check guide order and direction".into());
            }
            Ok((
                vec![mapped.geo("Mapped mesh", None, None)],
                "mapped copy".into(),
            ))
        },
    )
}
