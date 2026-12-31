// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::{
    camera::{Camera, Projected, Projection, Ray, Viewport, add, cross, dot, mul, sub},
    scene::{PickHit, PickIntent, PickKind, RenderBuffers, SceneObject, Subelement},
};

pub(crate) trait PickScene {
    fn epoch(&self) -> u64;
    fn publication_id(&self) -> uuid::Uuid;
    fn objects(&self) -> &[SceneObject];
    fn limits(&self) -> &lamynus_core::budget::Limits;
    fn document_matches(&self, document: &lamynus_core::model::Document) -> bool;
    fn entity_for<'a>(&self, document: &'a lamynus_core::model::Document, object: &SceneObject) -> lamynus_core::Result<&'a lamynus_core::model::Entity>;
    fn spatial_index(&self) -> lamynus_core::Result<crate::scene::PickingIndex>;
    fn object_spheres(&self) -> lamynus_core::Result<crate::scene::ObjectSpheres>;
}

/// Screen-space distance from `point` to the segment `a`-`b`.
fn segment_distance(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let ap = [point[0] - a[0], point[1] - a[1]];
    let length2 = ab[0] * ab[0] + ab[1] * ab[1];
    if length2 <= 1e-18 {
        return distance(point, a);
    }
    let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / length2).clamp(0.0, 1.0);
    distance(point, [a[0] + ab[0] * t, a[1] + ab[1] * t])
}
use lamynus_core::{
    Error, Result,
    evaluation::{CurveEvaluator, Parameter},
    geometry::{Curve, Geometry, Point3, Transform},
};
/// The world point on the edge `a`-`b` that projects nearest the pointer, so the hit reports a real point
/// on the edge instead of the label's own guess.
fn edge_point(
    pointer: [f64; 2],
    [first, last]: [Projected; 2],
    [start, end]: [Point3; 2],
    projection: Projection,
) -> Result<Point3> {
    let ab = [
        last.screen[0] - first.screen[0],
        last.screen[1] - first.screen[1],
    ];
    let ap = [pointer[0] - first.screen[0], pointer[1] - first.screen[1]];
    let length2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if length2 <= 1e-18 {
        0.0
    } else {
        ((ap[0] * ab[0] + ap[1] * ab[1]) / length2).clamp(0.0, 1.0)
    };
    let t = projection.segment_source_fraction(t, [first.depth, last.depth])?;
    Ok(add(start, mul(sub(end, start), t)))
}

/// Closest point of a 2D triangle to `p`, as barycentric `(u, v)` with the third weight `1 - u - v`.
///
/// Used as the screen-space fallback when the exact ray test misses: a ray through the shared diagonal of a
/// quad used to fall between both triangles, which left a hole exactly along every diagonal.
fn closest_on_triangle_2d(
    p: [f64; 2],
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
) -> Option<(f64, f64)> {
    // A triangle seen edge-on projects to a segment, so the divisions below can divide by zero.
    let checked = |u: f64, v: f64| -> Option<(f64, f64)> {
        if u.is_finite() && v.is_finite() && u >= -1e-9 && v >= -1e-9 && u + v <= 1.0 + 1e-9 {
            Some((u, v))
        } else {
            None
        }
    };
    let ab = [b[0] - a[0], b[1] - a[1]];
    let ac = [c[0] - a[0], c[1] - a[1]];
    let ap = [p[0] - a[0], p[1] - a[1]];
    let d1 = ab[0] * ap[0] + ab[1] * ap[1];
    let d2 = ac[0] * ap[0] + ac[1] * ap[1];
    if d1 <= 0.0 && d2 <= 0.0 {
        return checked(0.0, 0.0);
    }
    let bp = [p[0] - b[0], p[1] - b[1]];
    let d3 = ab[0] * bp[0] + ab[1] * bp[1];
    let d4 = ac[0] * bp[0] + ac[1] * bp[1];
    if d3 >= 0.0 && d4 <= d3 {
        return checked(1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        if (d1 - d3).abs() <= 1e-18 {
            return None;
        }
        return checked(d1 / (d1 - d3), 0.0);
    }
    let cp = [p[0] - c[0], p[1] - c[1]];
    let d5 = ab[0] * cp[0] + ab[1] * cp[1];
    let d6 = ac[0] * cp[0] + ac[1] * cp[1];
    if d6 >= 0.0 && d5 <= d6 {
        return checked(0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        if (d2 - d6).abs() <= 1e-18 {
            return None;
        }
        return checked(0.0, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let denominator = (d4 - d3) + (d5 - d6);
        if denominator.abs() <= 1e-18 {
            return None;
        }
        let w = (d4 - d3) / denominator;
        return checked(1.0 - w, w);
    }
    let denominator = va + vb + vc;
    if denominator.abs() <= 1e-18 {
        return None;
    }
    let v = vb / denominator;
    let w = vc / denominator;
    checked(v, w)
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Barycentric slack: a ray through the shared edge of two triangles used to miss both, which left a hole
/// along every quad diagonal in picking.
const TRIANGLE_EPSILON: f64 = 1e-9;

pub(crate) fn triangle(ray: Ray, a: Point3, b: Point3, c: Point3) -> Option<Point3> {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let p = cross(ray.direction, e2);
    let determinant = dot(e1, p);
    if !determinant.is_finite() || determinant == 0. {
        return None;
    }
    let t = sub(ray.origin, a);
    let u = dot(t, p) / determinant;
    if u < -TRIANGLE_EPSILON || u > 1. + TRIANGLE_EPSILON {
        return None;
    }
    let q = cross(t, e1);
    let v = dot(ray.direction, q) / determinant;
    if v < -TRIANGLE_EPSILON || u + v > 1. + TRIANGLE_EPSILON {
        return None;
    }
    let depth = dot(e2, q) / determinant;
    if !depth.is_finite() || depth < 0. {
        return None;
    }
    Some(add(ray.origin, mul(ray.direction, depth)))
}
#[allow(clippy::too_many_arguments)] // Explicit source basis + view-space query.
fn curve_parameter(
    c: &Curve,
    evaluator: &CurveEvaluator<'_>,
    transform: Transform,
    screen: [f64; 2],
    camera: &Camera,
    viewport: Viewport,
    points: &[Point3],
    parameters: &[f64],
) -> Result<Option<f64>> {
    if let Curve::Line { start, end, domain } = c {
        let a = transform.point(*start)?;
        let b = transform.point(*end)?;
        let ray = camera.ray(screen, viewport)?;
        let d = sub(b, a);
        let v = sub(a, ray.origin);
        let aa = dot(d, d);
        let bb = dot(d, ray.direction);
        let cc = dot(ray.direction, ray.direction);
        let denominator = aa * cc - bb * bb;
        if !denominator.is_finite() || denominator <= 0. {
            return Ok(None);
        }
        let t = ((bb * dot(ray.direction, v) - cc * dot(d, v)) / denominator).clamp(0., 1.);
        return Ok(Some(domain[0] + (domain[1] - domain[0]) * t));
    }
    let mut best = None;
    for (i, p) in points.iter().enumerate() {
        if let Some(projected) = camera.project(transform.point(*p)?, viewport)? {
            let d = distance(screen, projected.screen);
            if best.is_none_or(|(_, old)| d < old) {
                best = Some((i, d));
            }
        }
    }
    let Some((i, _)) = best else {
        return Ok(None);
    };
    let mut left = parameters[i.saturating_sub(1)];
    let mut right = parameters[(i + 1).min(parameters.len() - 1)];
    let metric = |u| -> Result<f64> {
        let p = evaluator.evaluate(Parameter::Native(u), 0, transform)?[0];
        Ok(camera
            .project(p, viewport)?
            .map_or(f64::INFINITY, |p| distance(screen, p.screen)))
    };
    for _ in 0..36 {
        let a = left + (right - left) / 3.;
        let b = right - (right - left) / 3.;
        if metric(a)? <= metric(b)? {
            right = b;
        } else {
            left = a;
        }
    }
    Ok(Some(left + (right - left) / 2.))
}
#[allow(clippy::too_many_arguments)] // Keep world hit and view/provenance inputs explicit.
fn hit(
    scene: &impl PickScene,
    object: &SceneObject,
    camera: &Camera,
    viewport: Viewport,
    screen: [f64; 2],
    world_point: Point3,
    subset: Subelement,
    tolerance: f64,
) -> Result<Option<PickHit>> {
    let Some(p) = camera.project(world_point, viewport)? else {
        return Ok(None);
    };
    let d = distance(screen, p.screen);
    if d > tolerance {
        return Ok(None);
    }
    Ok(Some(PickHit {
        root: object.root,
        path: object.path.clone(),
        subset,
        world_point,
        source: object.source,
        world_epoch: scene.epoch(),
        scene_publication: scene.publication_id(),
        screen_distance: d,
        depth: p.depth,
        camera: camera.clone(),
        viewport,
    }))
}
pub(crate) fn pick(
    scene: &impl PickScene,
    document: &lamynus_core::model::Document,
    screen: [f64; 2],
    camera: &Camera,
    viewport: Viewport,
    tolerance: f64,
    intent: PickIntent,
) -> Result<Option<PickHit>> {
    Ok(pick_candidates(
        scene,
        document,
        screen,
        camera,
        viewport,
        tolerance,
        intent,
        PickKind::Object,
        true,
        false,
    )?
    .into_iter()
    .next())
}

fn hit_order(left: &PickHit, right: &PickHit) -> std::cmp::Ordering {
    left.depth.total_cmp(&right.depth)
        .then(left.root.cmp(&right.root))
        .then(left.path.cmp(&right.path))
}

/// Every object under the pointer, nearest first. One hit per object: the ambiguity popup offers objects,
/// not individual faces of the same object.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pick_candidates<'a>(
    scene: &'a impl PickScene,
    document: &'a lamynus_core::model::Document,
    screen: [f64; 2],
    camera: &Camera,
    viewport: Viewport,
    tolerance: f64,
    intent: PickIntent,
    kind: PickKind,
    nearest_only: bool,
    all_edges: bool,
) -> Result<Vec<PickHit>> {
    if !scene.document_matches(document) {
        return Err(Error::Stale("scene document owner"));
    }
    pick_candidates_resolved(scene,screen,camera,viewport,tolerance,intent,kind,nearest_only,all_edges,|_,object| {
        let entity=scene.entity_for(document,object)?;
        Ok(PickData {hidden_faces:Vec::new(),curve:match &entity.geometry {Geometry::Curve(curve)=>Some(curve),_=>None},
            cloud:matches!(entity.geometry,Geometry::Cloud(_)),display:object.pick_brep_display(entity)?,
            mesh_vertices:match &entity.geometry {Geometry::Mesh(m)=>Some(m.vertices.len()),_=>None}})
    })
}

pub(crate) struct PickData<'a> {
    pub hidden_faces: Vec<bool>,
    pub curve: Option<&'a Curve>,
    pub cloud: bool,
    pub display: Option<&'a lamynus_core::brep::BrepDisplay>,
    /// Vertices of the document mesh; display-only points after them are never picked.
    pub mesh_vertices: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pick_candidates_resolved<'a>(
    scene:&'a impl PickScene, screen:[f64;2], camera:&Camera, viewport:Viewport, tolerance:f64,
    intent:PickIntent, kind:PickKind, nearest_only:bool, all_edges:bool,
    resolve:impl Fn(usize,&'a SceneObject)->Result<PickData<'a>>,
) -> Result<Vec<PickHit>> {
    if !tolerance.is_finite() || tolerance < 0. {
        return Err(Error::Invalid("pixel pick tolerance"));
    }
    let ray = camera.ray(screen, viewport)?;
    let world_per_pixel = match camera.projection {
        crate::camera::Projection::Perspective { vertical_fov_rad } => {
            let distance = ((camera.eye[0] - camera.target[0]).powi(2)
                + (camera.eye[1] - camera.target[1]).powi(2)
                + (camera.eye[2] - camera.target[2]).powi(2))
            .sqrt();
            2.0 * (vertical_fov_rad * 0.5).tan() * distance / viewport.size[1].max(1.0)
        }
        crate::camera::Projection::Orthographic { vertical_span_mm } => {
            vertical_span_mm / viewport.size[1].max(1.0)
        }
    };
    let padding = tolerance.max(0.0) * world_per_pixel;
    let spatial = scene.spatial_index()?;
    let spheres = scene.object_spheres()?;
    let candidates = spatial.ray_candidates_fat(ray.origin, ray.direction, padding);
    let mut hits: Vec<PickHit> = Vec::new();
    let mut best_depth = f64::INFINITY;
    for index in candidates {
        let object = &scene.objects()[index];
        let mut best: Option<PickHit> = None;
        let mut edge_hits: Vec<PickHit> = Vec::new();
        let mut edge_allocation_failed = false;
        let allowed = object.visible
            && match intent {
                PickIntent::Select => object.selectable,
                PickIntent::Reference { snap_locked: true } => object.reference_snappable,
                PickIntent::Reference { snap_locked: false } => object.reference_unlocked,
            };
        if !allowed {
            continue;
        }
        // A fallback is the untrimmed support surface, so none of its
        // displayed vertices, edges or faces is a verified pick location.
        if object.buffers.is_trim_display_fallback() {
            continue;
        }
        let (centre, radius) = spheres[index];
        let mut sphere_depth = f64::INFINITY;
        if radius > 0.0
            && let Some(projected) = camera.project(centre, viewport)?
        {
            sphere_depth = projected.depth;
            let height = viewport.size[1].max(1.0);
            let wpp = match camera.projection {
                crate::camera::Projection::Perspective { vertical_fov_rad } => {
                    2.0 * (vertical_fov_rad * 0.5).tan() * projected.depth / height
                }
                crate::camera::Projection::Orthographic { vertical_span_mm } => {
                    vertical_span_mm / height
                }
            };
            let pixel_radius = radius / wpp.max(1e-9) * 1.1;
            let dx = projected.screen[0] - screen[0];
            let dy = projected.screen[1] - screen[1];
            if (dx * dx + dy * dy).sqrt() > pixel_radius + tolerance {
                continue;
            }
        }
        // The depth early-out is only sound when one nearest hit is wanted. A disambiguation
        // query must keep every distinct object under the pointer, including one hidden behind
        // the nearest object, so it must not prune by the depth of an earlier candidate.
        if nearest_only && sphere_depth - radius > best_depth {
            continue;
        }
        let transform = object.display_transform()?;
        // Resolve the document first to reject stale source/leaf receipts.
        // Triangle and segment offsets then use the display that supplied the
        // scene buffers, rather than assuming the document mesh has that order.
        let data=resolve(index,object)?;
        let brep_display = data.display.map(|display| (display, display.topology.as_ref()));
        let mut consider = |mut candidate: PickHit| {
            if let Some((display, topology)) = brep_display {
                let mapped = match candidate.subset {
                    Subelement::MeshFace(face) => topology.faces.get(face as usize).copied().map(Subelement::BrepFace),
                    Subelement::MeshVertex(vertex) => display.vertices.iter().position(|offset| *offset == vertex)
                        .and_then(|index| topology.vertex_ids.get(index)).copied().map(Subelement::BrepVertex),
                    Subelement::MeshEdge { a, b } => display.segments.iter()
                        .find(|[x, y, _]| (*x == a && *y == b) || (*x == b && *y == a))
                        .and_then(|[_, _, edge]| topology.edges.get(*edge as usize)).copied().map(Subelement::BrepEdge),
                    Subelement::BrepEdge(id) if all_edges && topology.edges.contains(&id) => Some(Subelement::BrepEdge(id)),
                    _ => None,
                };
                let Some(subset) = mapped else { return; };
                candidate.subset = subset;
            }
            if all_edges {
                if let Some(existing) = edge_hits.iter_mut().find(|hit| hit.subset == candidate.subset) {
                    if candidate.screen_distance < existing.screen_distance {
                        *existing = candidate;
                    }
                } else if edge_hits.len() as u64 >= scene.limits().max_outputs
                    || (edge_hits.len() as u64 + 1).saturating_mul(std::mem::size_of::<PickHit>() as u64) > scene.limits().max_bytes
                    || edge_hits.try_reserve(1).is_err() {
                    edge_allocation_failed = true;
                } else {
                    edge_hits.push(candidate);
                }
                return;
            }
            // Candidates within half a pixel of each other overlap on screen:
            // the one nearer the camera wins (front face, front point or edge).
            const SAME_PIXEL: f64 = 0.5;
            if best.as_ref().is_none_or(|old| {
                let d = candidate.screen_distance - old.screen_distance;
                d < -SAME_PIXEL || (d.abs() <= SAME_PIXEL && candidate.depth < old.depth)
            }) {
                best = Some(candidate);
            }
        };
        match object.buffers.as_ref() {
            RenderBuffers::Points {
                points,
                native_indices,
            } => {
                if matches!(kind, PickKind::Face | PickKind::Edge) {
                    continue;
                }
                for (i, p) in points.iter().enumerate() {
                    let subset = if data.cloud
                    {
                        Subelement::CloudPoint(native_indices[i])
                    } else {
                        Subelement::Whole
                    };
                    if let Some(h) = hit(
                        scene,
                        object,
                        camera,
                        viewport,
                        screen,
                        transform.point(*p)?,
                        subset,
                        tolerance,
                    )? {
                        consider(h);
                    }
                }
            }
            RenderBuffers::Curve { points, parameters } => {
                if matches!(kind, PickKind::Face | PickKind::Vertex) {
                    continue;
                }
                let curve=data.curve.ok_or(Error::Invalid("curve cache source"))?;
                if matches!(curve, Curve::Polycurve { .. }) {
                    // Polyline display retains exact direct-line endpoints but
                    // has no certified global native parameter. Object/reference
                    // picks are exact; segment subobject bindings are deferred.
                    if kind != PickKind::Object {
                        continue;
                    }
                    for pair in points.windows(2) {
                        let Some([a, b]) = camera
                            .clip_segment(transform.point(pair[0])?, transform.point(pair[1])?)?
                        else {
                            continue;
                        };
                        let (Some(pa), Some(pb)) =
                            (camera.project(a, viewport)?, camera.project(b, viewport)?)
                        else {
                            continue;
                        };
                        let point = edge_point(screen, [pa, pb], [a, b], camera.projection)?;
                        if let Some(candidate) = hit(
                            scene,
                            object,
                            camera,
                            viewport,
                            screen,
                            point,
                            Subelement::Whole,
                            tolerance,
                        )? {
                            consider(candidate);
                        }
                    }
                } else {
                    let evaluator = CurveEvaluator::capture(curve, scene.limits())?;
                    if let Some(parameter) = curve_parameter(
                        curve, &evaluator, transform, screen, camera, viewport, points, parameters,
                    )? {
                        let p = evaluator.evaluate(Parameter::Native(parameter), 0, transform)?[0];
                        if let Some(h) = hit(
                            scene,
                            object,
                            camera,
                            viewport,
                            screen,
                            p,
                            Subelement::CurveParameter(parameter),
                            tolerance,
                        )? {
                            consider(h);
                        }
                    }
                }
            }
            RenderBuffers::Mesh {
                vertices,
                triangles,
                edges,
            } => {
                if kind == PickKind::Vertex {
                    for (index, vertex) in vertices.iter().enumerate().take(data.mesh_vertices.unwrap_or(usize::MAX)) {
                        if let Some(h) = hit(
                            scene,
                            object,
                            camera,
                            viewport,
                            screen,
                            transform.point(*vertex)?,
                            Subelement::MeshVertex(index as u32),
                            tolerance,
                        )? {
                            consider(h);
                        }
                    }
                } else if kind == PickKind::Edge {
                    // Use document polygon boundaries, never tessellation diagonals.
                    for (segment_index, [first, second]) in edges.iter().enumerate() {
                        // BRep buffers may append render-only interior wires.
                        // They do not map to a topology edge or pick candidate.
                        if let Some((display, _)) = brep_display {
                            if segment_index >= display.segments.len() {
                                if (*first as usize) < display.points.len() || (*second as usize) < display.points.len() {
                                    return Err(Error::Stale("BRep interior wire buffer"));
                                }
                                continue;
                            }
                        }
                        let (a, b) = (
                            (*first).min(*second) as usize,
                            (*first).max(*second) as usize,
                        );
                        let Some([world_start, world_end]) = camera.clip_segment(
                            transform.point(vertices[a])?,
                            transform.point(vertices[b])?,
                        )?
                        else {
                            continue;
                        };
                        let (Ok(Some(start)), Ok(Some(end))) = (
                            camera.project(world_start, viewport),
                            camera.project(world_end, viewport),
                        ) else {
                            continue;
                        };
                        // The edge is picked at the point on it nearest the pointer.
                        let midpoint = edge_point(
                            screen,
                            [start, end],
                            [world_start, world_end],
                            camera.projection,
                        )?;
                        if segment_distance(screen, start.screen, end.screen) > tolerance {
                            continue;
                        }
                        if let Some(h) = hit(
                            scene,
                            object,
                            camera,
                            viewport,
                            screen,
                            midpoint,
                            Subelement::MeshEdge {
                                a: a as u32,
                                b: b as u32,
                            },
                            tolerance,
                        )? {
                            if all_edges {
                                if let Some((display, topology)) = brep_display {
                                    let [x, y, edge] = display.segments.get(segment_index)
                                        .ok_or(Error::Stale("BRep display edge buffer"))?;
                                    if !((*x == a as u32 && *y == b as u32) || (*x == b as u32 && *y == a as u32)) {
                                        return Err(Error::Stale("BRep display edge buffer"));
                                    }
                                    let id = topology.edges.get(*edge as usize)
                                        .ok_or(Error::Stale("BRep display edge topology"))?;
                                    let mut candidate = h;
                                    candidate.subset = Subelement::BrepEdge(*id);
                                    consider(candidate);
                                } else {
                                    consider(h);
                                }
                            } else {
                                consider(h);
                            }
                        }
                    }
                }
                // A vertex or edge pick never falls back to the whole face test.
                if matches!(kind, PickKind::Object | PickKind::Face) {
                    // Reuse shared vertices within this query and its fallback.
                    let mut world_vertices = vec![None; vertices.len()];
                    let mut world_vertex = |index: u32| -> Result<[f64; 3]> {
                        let index = index as usize;
                        if let Some(point) = world_vertices[index] {
                            return Ok(point);
                        }
                        let point = transform.point(vertices[index])?;
                        world_vertices[index] = Some(point);
                        Ok(point)
                    };
                    // Every triangle the ray crosses projects onto the cursor, so keep
                    // only the hit nearest the camera (never a back face of a closed cage).
                    let mut front: Option<PickHit> = None;
                    for (indices, face) in triangles {
                        if data.hidden_faces.get(*face as usize)==Some(&true){continue;}
                        let a = world_vertex(indices[0])?;
                        let b = world_vertex(indices[1])?;
                        let c = world_vertex(indices[2])?;
                        if let Some(p) = triangle(ray, a, b, c)
                            && let Some(h) = hit(
                                scene,
                                object,
                                camera,
                                viewport,
                                screen,
                                p,
                                Subelement::MeshFace(*face),
                                tolerance,
                            )?
                            && front.as_ref().is_none_or(|f| h.depth < f.depth)
                        {
                            front = Some(h);
                        }
                    }
                    let face_hit = front.is_some();
                    if let Some(h) = front {
                        consider(h);
                    }
                    if !face_hit {
                        // Screen-space fallback for a ray that threaded exactly through a shared edge.
                        let mut nearest: Option<(f64, PickHit)> = None;
                        for (indices, face) in triangles {
                            if data.hidden_faces.get(*face as usize)==Some(&true){continue;}
                            let a = world_vertex(indices[0])?;
                            let b = world_vertex(indices[1])?;
                            let c = world_vertex(indices[2])?;
                            let (Ok(Some(pa)), Ok(Some(pb)), Ok(Some(pc))) = (
                                camera.project(a, viewport),
                                camera.project(b, viewport),
                                camera.project(c, viewport),
                            ) else {
                                continue;
                            };
                            let Some((u, v)) =
                                closest_on_triangle_2d(screen, pa.screen, pb.screen, pc.screen)
                            else {
                                continue;
                            };
                            let weights = match camera.projection {
                                crate::camera::Projection::Perspective { .. } => {
                                    [(1.0 - u - v) / pa.depth, u / pb.depth, v / pc.depth]
                                }
                                crate::camera::Projection::Orthographic { .. } => {
                                    [1.0 - u - v, u, v]
                                }
                            };
                            let sum: f64 = weights.iter().sum();
                            let world = std::array::from_fn(|i| {
                                (a[i] * weights[0] + b[i] * weights[1] + c[i] * weights[2]) / sum
                            });
                            if !world.iter().all(|value| value.is_finite()) {
                                continue;
                            }
                            if let Some(h) = hit(
                                scene,
                                object,
                                camera,
                                viewport,
                                screen,
                                world,
                                Subelement::MeshFace(*face),
                                tolerance,
                            )? && nearest
                                .as_ref()
                                .is_none_or(|(best, _)| h.screen_distance < *best)
                            {
                                nearest = Some((h.screen_distance, h));
                            }
                        }
                        if let Some((_, h)) = nearest {
                            consider(h);
                        }
                    }
                }
            }
        }
        if edge_allocation_failed { return Err(Error::Budget("edge pick candidates")); }
        if all_edges {
            let count = hits.len().checked_add(edge_hits.len()).ok_or(Error::Overflow("edge pick candidates"))?;
            if count as u64 > scene.limits().max_outputs
                || (count as u64).saturating_mul(std::mem::size_of::<PickHit>() as u64) > scene.limits().max_bytes {
                return Err(Error::Budget("edge pick candidates"));
            }
            hits.try_reserve(edge_hits.len()).map_err(|_| Error::Budget("edge pick candidates"))?;
            hits.extend(edge_hits);
        } else if let Some(best) = best {
            best_depth = best_depth.min(best.depth);
            if nearest_only {
                if hits.first().is_none_or(|current| hit_order(&best, current).is_lt()) {
                    hits.clear();
                    hits.push(best);
                }
            } else {
                hits.push(best);
            }
        }
    }
    if nearest_only { return Ok(hits); }
    hits.sort_by(hit_order);
    if !all_edges {
        let mut roots = std::collections::BTreeSet::new();
        hits.retain(|hit| roots.insert(hit.root));
    }
    Ok(hits)
}
