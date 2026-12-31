// SPDX-License-Identifier: LGPL-2.1-or-later
//! CPU studio preview. All positions are in a detached, normalized display scene.
use super::{Light, Options};
use crate::session::Controller;
use glam::DVec3 as V;
use lamynus_core::{Error, Result, transaction::Cancellation};
use lamynus_scene::scene::RenderBuffers;

struct Triangle {
    p: V,
    u: V,
    v: V,
    normals: [V; 3],
    gem: bool,
}
struct Node {
    lo: V,
    hi: V,
    range: std::ops::Range<usize>,
    children: Option<[usize; 2]>,
}
pub(super) struct Model {
    tris: Vec<Triangle>,
    nodes: Vec<Node>,
    center: V,
    span: f64,
}
impl Model {
    pub fn capture(c: &Controller) -> Result<Self> {
        let mut tris = Vec::new();
        let scene = c.scene().ok_or(Error::Missing("render scene"))?;
        for obj in scene.objects.iter().filter(|o| o.visible) {
            let RenderBuffers::Mesh {
                vertices,
                triangles,
                ..
            } = obj.buffers.as_ref()
            else {
                continue;
            };
            if triangles.len() > 500_000 - tris.len() {
                return Err(Error::Budget("studio triangles"));
            }
            let gem = c
                .document()
                .entities
                .get(&obj.root)
                .is_some_and(|e| e.extension(lamynus_core::model::GEM_EXTENSION_SLOT).is_some())
                || lamynus_core::gem::gem_record_in(c.document(), obj.root).is_some();
            let pose = obj.display_transform()?;
            let point = |i: u32| pose.point(vertices[i as usize]).map(V::from_array);
            // Interpolate only shallow metal seams. Each gem facet keeps
            // its plane normal, including at the edge of the table.
            let start = tris.len();
            let mut smooth = std::collections::HashMap::<u32, V>::new();
            let mut corners = Vec::new();
            for (ids, _) in triangles {
                let p = point(ids[0])?;
                let u = point(ids[1])? - p;
                let v = point(ids[2])? - p;
                if let Some(normal) = u.cross(v).try_normalize() {
                    if !gem {
                        for &id in ids {
                            *smooth.entry(id).or_default() += u.cross(v);
                        }
                        corners.push(*ids);
                    }
                    tris.push(Triangle {
                        p,
                        u,
                        v,
                        normals: [normal; 3],
                        gem,
                    });
                }
            }
            for (face, ids) in tris[start..].iter_mut().zip(corners) {
                for (normal, id) in face.normals.iter_mut().zip(ids) {
                    let avg = smooth[&id].normalize_or_zero();
                    if avg.dot(*normal) > 0.9 {
                        *normal = avg;
                    }
                }
            }
        }
        if tris.is_empty() {
            return Err(Error::Missing("visible render meshes"));
        }
        Ok(Self {
            tris,
            nodes: Vec::new(),
            center: V::ZERO,
            span: 1.,
        })
    }
    fn partition(&mut self, start: usize, end: usize) -> usize {
        let id = self.nodes.len();
        let (mut lo, mut hi) = (V::splat(f64::INFINITY), V::splat(f64::NEG_INFINITY));
        for t in &self.tris[start..end] {
            for p in [t.p, t.p + t.u, t.p + t.v] {
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        self.nodes.push(Node {
            lo,
            hi,
            range: start..end,
            children: None,
        });
        if end - start > 8 {
            let axis = (hi - lo).max_position();
            let mid = (end + start) / 2;
            let center = |t: &Triangle| 3. * t.p[axis] + t.u[axis] + t.v[axis];
            self.tris[start..end]
                .select_nth_unstable_by(mid - start, |a, b| center(a).total_cmp(&center(b)));
            let children = [self.partition(start, mid), self.partition(mid, end)];
            self.nodes[id].children = Some(children);
        }
        id
    }
    fn hit(
        &self,
        index: usize,
        p: V,
        d: V,
        inv: V,
        best: &mut f64,
    ) -> Option<(&Triangle, f64, f64)> {
        let node = &self.nodes[index];
        let a = (node.lo - p) * inv;
        let b = (node.hi - p) * inv;
        if a.min(b).max_element().max(0.) > a.max(b).min_element().min(*best) {
            return None;
        }
        if let Some([left, right]) = node.children {
            let first = self.hit(left, p, d, inv, best);
            return self.hit(right, p, d, inv, best).or(first);
        }
        let mut found = None;
        for t in &self.tris[node.range.clone()] {
            let h = d.cross(t.v);
            let det = t.u.dot(h);
            if det.abs() < 1e-15 {
                continue;
            }
            let s = p - t.p;
            let u = s.dot(h) / det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = s.cross(t.u);
            let v = d.dot(q) / det;
            if v < 0. || u + v > 1. {
                continue;
            }
            let distance = t.v.dot(q) / det;
            if distance > self.span * 1e-8 && distance < *best {
                found = Some((t, u, v));
                *best = distance;
            }
        }
        found
    }
    fn trace(&self, mut p: V, mut d: V, opts: &Options) -> V {
        let mut energy = 1.;
        let mut color = V::ZERO;
        let mut inside = false;
        for bounce in 0..12 {
            let mut distance = f64::INFINITY;
            let inv = V::from_array(d.to_array().map(|f| if f == 0. { 1e30 } else { 1. / f }));
            let Some((t, u, v)) = self.hit(0, p, d, inv, &mut distance) else {
                let env = if bounce == 0 {
                    V::splat(0.985)
                } else {
                    studio(d)
                };
                return color + energy * env;
            };
            p += d * distance;
            let [a, b, c] = t.normals;
            let n = (a * (1. - u - v) + b * u + c * v).normalize();
            let n = if d.dot(n) > 0. { -n } else { n };
            let cos = -n.dot(d);
            let reflection = d + 2. * n * cos;
            let q = (p - self.center) / self.span;
            let mut lighting = V::ZERO;
            for light in &opts.lights {
                lighting += light.highlight(q, n, reflection);
            }
            if !t.gem {
                // White sweep and soft strip reflectors around the model.
                let strip = (reflection.y * 5.0 + reflection.x * 3.0).cos();
                let white = 0.76 + 0.16 * reflection.z + 0.21 * strip;
                let flag = 0.55 * (-95. * (reflection.y + 0.12).powi(2)).exp();
                let softbox = 0.48 * (-60. * (reflection.x - 0.24).powi(2)).exp();
                return color
                    + energy * ((white - flag + softbox).max(0.07) * opts.metal + lighting);
            }
            let eta = if inside { opts.ior } else { 1. / opts.ior };
            let k = 1. - eta * eta * (1. - cos * cos);
            if k < 0. {
                d = reflection;
                continue;
            }
            let base = ((opts.ior - 1.) / (opts.ior + 1.)).powi(2);
            let fresnel = base + (1. - base) * (1. - cos).powi(5);
            color += energy * fresnel * (studio(reflection) + lighting);
            energy *= 1. - fresnel;
            inside = !inside;
            d = (d * eta + (eta * cos - k.sqrt()) * n).normalize();
        }
        color + energy * V::splat(0.15)
    }
    pub fn render(mut self, opts: &Options, cancel: &Cancellation) -> Result<Vec<u8>> {
        self.partition(0, self.tris.len());
        let bounds = &self.nodes[0];
        self.center = (bounds.hi + bounds.lo) * 0.5;
        self.span = (bounds.hi - bounds.lo).max_element();
        if !self.span.is_finite() || self.span <= 0. {
            return Err(Error::Invalid("render bounds"));
        }
        let [w, h] = opts.size.map(|v| v as usize);
        let mut pixels = vec![0; w * h * 4];
        let grid = if opts.four { 2 } else { 1 };
        let (tw, th) = (w / grid, h / grid);
        for tile in 0..grid * grid {
            let (front, up) = opts.views[tile];
            let right = front.cross(up).normalize();
            let up = right.cross(front);
            let (mut lo, mut hi) = (V::splat(f64::INFINITY), V::splat(f64::NEG_INFINITY));
            for t in &self.tris {
                for point in [t.p, t.p + t.u, t.p + t.v] {
                    let delta = point - self.center;
                    let xy = V::new(delta.dot(right), delta.dot(up), 0.);
                    lo = lo.min(xy);
                    hi = hi.max(xy);
                }
            }
            let mid = (lo + hi) * 0.5;
            let scale = 1.12 * ((hi.x - lo.x) / tw as f64).max((hi.y - lo.y) / th as f64);
            let origin = self.center - front * self.span * 2. + right * mid.x + up * mid.y;
            for y in 0..th {
                if cancel.is_canceled() {
                    return Err(Error::Canceled);
                }
                for x in 0..tw {
                    let mut sum = V::ZERO;
                    let samples: &[(f64, f64)] = if opts.draft {
                        &[(0.5, 0.5)]
                    } else {
                        &[(0.25, 0.25), (0.75, 0.75)]
                    };
                    for &(dx, dy) in samples {
                        let p = origin
                            + scale
                                * (right * (x as f64 + dx - tw as f64 * 0.5)
                                    - up * (y as f64 + dy - th as f64 * 0.5));
                        sum += self.trace(p, front, opts);
                    }
                    let px = ((tile / grid * th + y) * w + tile % grid * tw + x) * 4;
                    for k in 0..3 {
                        pixels[px + k] = ((sum[k] / samples.len() as f64 * opts.exposure)
                            .clamp(0., 1.)
                            .sqrt()
                            * 255.) as u8;
                    }
                    pixels[px + 3] = 255;
                }
            }
        }
        Ok(pixels)
    }
}

fn studio(d: V) -> V {
    let a = d.x.atan2(d.y);
    let panel = (a * 3. + d.z * 1.7).cos();
    let intensity = if panel > 0.67 {
        1.3
    } else if panel < -0.82 {
        0.065
    } else {
        0.48 + 0.4 * d.z
    };
    V::new(0.95, 0.975, 1.) * intensity
}

impl Light {
    fn highlight(&self, p: V, n: V, reflection: V) -> V {
        let delta = self.position - p;
        let dir = delta.normalize_or_zero();
        let angle = dir.dot(reflection).max(0.);
        let (highlight, falloff) = match self.kind {
            "Directional" => (
                self.position
                    .normalize_or_zero()
                    .dot(reflection)
                    .max(0.)
                    .powi(64),
                1.,
            ),
            "Spot" => (
                angle.powi(100),
                dir.dot(self.position.normalize_or_zero()).max(0.).powi(16)
                    / delta.length_squared().max(0.05),
            ),
            "Rectangle" | "Linear" => {
                let offset = (reflection - dir).abs();
                let height = if self.kind == "Linear" { 0.035 } else { 0.22 };
                (
                    if offset.x < 0.36 && offset.y < height && angle > 0.88 {
                        1.
                    } else {
                        0.
                    },
                    1. / delta.length_squared().max(0.05),
                )
            }
            _ => (angle.powi(160), 1. / delta.length_squared().max(0.05)),
        };
        let direct = if self.kind == "Directional" {
            self.position.normalize_or_zero()
        } else {
            dir
        };
        V::splat(self.power * falloff * (highlight + 0.1 * n.dot(direct).max(0.)))
    }
}
