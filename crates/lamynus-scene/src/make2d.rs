// SPDX-License-Identifier: LGPL-2.1-or-later
//! Bounded hidden-line drawing from the current immutable display, Book 1 PDF pp.110–112.
//! Depth increases towards the eye. Reciprocal depth is affine after perspective division.
use crate::{
    camera::{CPlane, Camera, Projection, add, cross, dot, mul, sub, unit},
    scene::{RenderBuffers, SceneObject},
};
use lamynus_core::{
    Error, Result,
    geometry::{Point3, finite},
    identity::ObjectId,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layout {
    View,
    Plane,
    Us,
    Europe,
}
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub layout: Layout,
    pub hidden: bool,
    pub tangents: bool,
    pub rectangle: bool,
    pub aspect: f64,
}
#[derive(Debug, Clone)]
pub struct Stroke {
    pub source: ObjectId,
    pub points: [Point3; 2],
    pub hidden: bool,
    pub tangent: bool,
}
struct Frame {
    axes: [Point3; 3],
    origin: Point3,
    perspective: Option<f64>,
}
impl Frame {
    fn project(&self, p: Point3) -> Result<Point3> {
        let v = sub(p, self.origin);
        let [x, y, z] = self.axes.map(|a| dot(a, v));
        let q = if let Some(scale) = self.perspective {
            if z >= -1e-9 {
                return Err(Error::Invalid("Make2D object at or behind camera"));
            }
            [x * scale / -z, y * scale / -z, scale * scale / -z]
        } else {
            [x, y, z]
        };
        finite(q)?;
        Ok(q)
    }
}
fn signed(a: Point3, b: Point3, p: Point3) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}
/// Fraction of the line lying behind the triangle, clipped against all three
/// projected edges and then against the depth plane.
fn covered([p, q]: [Point3; 2], [a, b, c]: [Point3; 3], tol: f64) -> Option<[f64; 2]> {
    let area = signed(a, b, c);
    if area.abs() <= tol * tol {
        return None;
    }
    let mut lo = 0.0f64;
    let mut hi = 1.0f64;
    let mut clip = |s: f64, t: f64| {
        if s < 0. && t < 0. {
            return false;
        }
        if s < 0. {
            lo = lo.max(s / (s - t));
        }
        if t < 0. {
            hi = hi.min(s / (s - t));
        }
        hi > lo
    };
    let mut depths = [-p[2] - tol, -q[2] - tol];
    for (x, y, z) in [(a, b, c), (b, c, a), (c, a, b)] {
        let u = signed(x, y, p) / area;
        let v = signed(x, y, q) / area;
        if !clip(u, v) {
            return None;
        }
        depths[0] += u * z[2];
        depths[1] += v * z[2];
    }
    if !clip(depths[0], depths[1]) {
        return None;
    }
    Some([lo, hi])
}
type Key = [i64; 3];
fn key(p: Point3, tol: f64) -> Result<Key> {
    let q = p.map(|x| (x / tol).round());
    if q.iter().any(|v| !v.is_finite() || v.abs() > 9e15) {
        return Err(Error::Invalid("drawing coordinate range"));
    }
    Ok(q.map(|x| x as i64))
}
struct Edge {
    line: [Point3; 2],
    face: u32,
    normal: Point3,
    boundary: bool,
    contour: bool,
    seam: bool,
    tangent: bool,
}

fn view(
    frame: Frame,
    objects: &[&SceneObject],
    options: Options,
    tol: f64,
    work: &mut usize,
    max: usize,
) -> Result<Vec<Stroke>> {
    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    for obj in objects {
        if obj.buffers.is_trim_display_fallback() {
            return Err(Error::Unsupported("Make2D requires a valid display"));
        }
        let point = |p: Point3| frame.project(obj.transform.point(p)?);
        match obj.buffers.as_ref() {
            RenderBuffers::Curve { points, .. } => {
                for pair in points.windows(2) {
                    edges.push((obj.root, [point(pair[0])?, point(pair[1])?], false));
                }
            }
            RenderBuffers::Mesh {
                vertices,
                triangles: faces,
                ..
            } if !faces.is_empty() => {
                let mut adjacency: BTreeMap<[Key; 2], Edge> = BTreeMap::new();
                let projected = vertices
                    .iter()
                    .map(|&v| point(v))
                    .collect::<Result<Vec<_>>>()?;
                for &(tri, face) in faces {
                    let [a, b, c] = tri.map(|i| projected.get(i as usize).copied());
                    let (Some(a), Some(b), Some(c)) = (a, b, c) else {
                        return Err(Error::Invalid("Make2D face"));
                    };
                    let Ok(n) = unit(cross(sub(b, a), sub(c, a))) else {
                        continue;
                    };
                    if signed(a, b, c).abs() > tol * tol {
                        triangles.push([a, b, c]);
                    }
                    for (p, q) in [(a, b), (b, c), (c, a)] {
                        let mut ids = [key(p, tol)?, key(q, tol)?];
                        ids.sort();
                        if ids[0] == ids[1] {
                            continue;
                        }
                        adjacency
                            .entry(ids)
                            .and_modify(|e| {
                                e.boundary = false;
                                e.contour |= (n[2] > 1e-9) != (e.normal[2] > 1e-9)
                                    && (n[2] < -1e-9 || e.normal[2] < -1e-9);
                                e.seam |= face != e.face;
                                e.tangent &= dot(n, e.normal).abs() > 0.999;
                            })
                            .or_insert(Edge {
                                line: [p, q],
                                face,
                                normal: n,
                                boundary: true,
                                contour: false,
                                seam: false,
                                tangent: true,
                            });
                    }
                }
                for e in adjacency.into_values() {
                    let tangent = !e.contour && !e.boundary && e.tangent;
                    if e.boundary || e.contour || (e.seam && (!tangent || options.tangents)) {
                        edges.push((obj.root, e.line, tangent));
                    }
                }
            }
            _ => return Err(Error::Unsupported("Make2D object type")),
        }
    }
    let mut out: BTreeMap<[Key; 2], Stroke> = BTreeMap::new();
    let mut blocked = Vec::new();
    for (source, [a, b], tangent) in edges {
        let d = sub(b, a);
        let length = d[0].hypot(d[1]);
        if length <= tol {
            continue;
        }
        *work = work
            .checked_sub(triangles.len() + 1)
            .ok_or(Error::Budget("Make2D visibility work"))?;
        blocked.clear();
        for &t in &triangles {
            if let Some(segment) = covered([a, b], t, tol) {
                blocked.push(segment);
            }
        }
        blocked.sort_by(|x, y| x[0].total_cmp(&y[0]));
        let mut emit = |start: f64, end: f64, hidden: bool| -> Result<()> {
            if (end - start) * length <= tol || (hidden && !options.hidden) {
                return Ok(());
            }
            let points = [start, end].map(|u| {
                let p = add(a, mul(d, u));
                [p[0], p[1], 0.]
            });
            let mut k = [key(points[0], tol)?, key(points[1], tol)?];
            k.sort();
            let line = Stroke {
                source,
                points,
                tangent,
                hidden,
            };
            // An exactly coincident visible edge wins over its hidden projection.
            if out
                .get(&k)
                .is_none_or(|s| (s.hidden, s.tangent) > (hidden, tangent))
            {
                out.insert(k, line);
            }
            if out.len() > max {
                return Err(Error::Budget("Make2D output curves"));
            }
            Ok(())
        };
        let (mut start, mut stop) = (0., 0.0f64);
        for &[a, b] in &blocked {
            if a > stop + tol / length {
                emit(start, stop, true)?;
                emit(stop, a, false)?;
                start = a;
            }
            stop = stop.max(b);
        }
        emit(start, stop, true)?;
        emit(stop, 1., false)?;
    }
    Ok(out.into_values().collect())
}

pub fn drawing(
    camera: &Camera,
    plane: CPlane,
    objects: &[&SceneObject],
    options: Options,
    tol: f64,
    max: usize,
) -> Result<Vec<Stroke>> {
    camera.validate()?;
    plane.validate()?;
    if !tol.is_finite() || tol <= 0. || !(0.01..=100.).contains(&options.aspect) {
        return Err(Error::Invalid("Make2D scale"));
    }
    let mut remaining = 100_000usize;
    for object in objects {
        let n = match object.buffers.as_ref() {
            RenderBuffers::Mesh {
                vertices,
                triangles,
                ..
            } => vertices.len() + 3 * triangles.len(),
            RenderBuffers::Curve { points, .. } => points.len(),
            _ => return Err(Error::Unsupported("Make2D source")),
        };
        remaining = remaining
            .checked_sub(n)
            .ok_or(Error::Budget("Make2D display primitives"))?;
    }
    let x = [1., 0., 0.];
    let y = [0., 1., 0.];
    let z = [0., 0., 1.];
    let world = |axes| Frame {
        axes,
        origin: [0.; 3],
        perspective: None,
    };
    let [right, up, forward] = camera.basis()?;
    let target_dist = dot(sub(camera.target, camera.eye), forward);
    let perspective = matches!(camera.projection, Projection::Perspective { .. });
    let frames = match options.layout {
        Layout::View => vec![Frame {
            axes: [right, up, mul(forward, -1.)],
            origin: if perspective {
                camera.eye
            } else {
                camera.target
            },
            perspective: perspective.then_some(target_dist),
        }],
        Layout::Plane => vec![Frame {
            axes: [plane.x, plane.y, plane.normal()],
            origin: plane.origin,
            perspective: None,
        }],
        Layout::Us | Layout::Europe => vec![
            world([x, z, mul(y, -1.)]),
            world([x, y, z]),
            world([y, z, x]),
            world([
                unit([1., 1., 0.])?,
                unit([-1., 1., 2.])?,
                unit([1., -1., 1.])?,
            ]),
        ],
    };
    let mut work = 4_000_000usize;
    let mut sheets = vec![];
    let mut count = 0;
    let mut extent = [tol; 2];
    for (i, frame) in frames.into_iter().enumerate() {
        let mut strokes = view(frame, objects, options, tol, &mut work, max - count)?;
        let Some(first) = strokes.first() else {
            continue;
        };
        let source = first.source;
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for p in strokes.iter().flat_map(|s| s.points) {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let mut center = [(hi[0] + lo[0]) * 0.5, (hi[1] + lo[1]) * 0.5, 0.];
        let mut w = hi[0] - lo[0];
        let mut h = hi[1] - lo[1];
        if options.rectangle {
            if matches!(options.layout, Layout::Plane | Layout::View) {
                h = match camera.projection {
                    Projection::Perspective { vertical_fov_rad } => {
                        2. * (vertical_fov_rad * 0.5).tan() * target_dist
                    }
                    Projection::Orthographic { vertical_span_mm } => vertical_span_mm,
                };
                w = h * options.aspect;
                let delta = sub(camera.target, plane.origin);
                center = if options.layout == Layout::Plane {
                    [dot(delta, plane.x), dot(delta, plane.y), 0.]
                } else {
                    [0.; 3]
                };
            } else {
                h = h.max(w / options.aspect) * 1.1;
                w = h * options.aspect;
            }
            let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
                .map(|[u, v]| add(center, [u * w * 0.5, v * h * 0.5, 0.]));
            for k in 0..4 {
                strokes.push(Stroke {
                    source,
                    points: [corners[k], corners[(k + 1) % 4]],
                    hidden: false,
                    tangent: false,
                });
            }
        }
        extent[0] = extent[0].max(w);
        extent[1] = extent[1].max(h);
        count += strokes.len();
        if count > max {
            return Err(Error::Budget("Make2D curves"));
        }
        sheets.push((i, center, strokes));
    }
    if count == 0 {
        return Err(Error::Missing("no projected curves"));
    }
    let mut result = Vec::with_capacity(count);
    for (i, center, strokes) in sheets {
        let sign = if options.layout == Layout::Us {
            1.
        } else {
            -1.
        };
        let shift = [
            (i / 2) as f64 * extent[0] * 1.2 * sign,
            (i % 2) as f64 * extent[1] * 1.2 * sign,
            0.,
        ];
        for mut s in strokes {
            for point in &mut s.points {
                *point = match options.layout {
                    Layout::Plane => plane.point(*point)?,
                    Layout::View => *point,
                    _ => add(sub(*point, center), shift),
                };
            }
            result.push(s);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn make2d_visibility_interval_uses_crossings_and_relative_depth() {
        let t = [[0., 0., 2.], [4., 0., 2.], [0., 4., 2.]];
        let cut = covered([[-1., 1., 1.], [4., 1., 1.]], t, 0.001).unwrap();
        assert_eq!(cut, [0.2, 0.8]);
        assert!(covered([[-1., 1., 2.], [4., 1., 2.]], t, 0.001).is_none());
        let cut = covered([[0., 1., 1.], [3., 1., 3.]], t, 0.001).unwrap();
        assert!((cut[1] - 0.4995).abs() < 1e-10);
    }
}
