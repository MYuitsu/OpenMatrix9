// SPDX-License-Identifier: LGPL-2.1-or-later
//! A mesh stroke is evaluated in world units using the displayed camera.
use crate::{
    camera::{CPlane, CPlanePreset, Camera, Projection, Ray, Viewport, add, cross, dot, mul, sub, unit},
    picking::triangle,
    scene::RenderBuffers,
    workspace::ViewState,
};
use om9_core::{
    Error, Result,
    geometry::{Mesh, Point3, Transform},
    gumball::Axis,
};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};
mod bounds;
use bounds::BoundsTree;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    Draw,
    Crease,
    Flatten,
    Inflate,
    Pinch,
    Smooth,
    Twist,
    Drag,
}

#[derive(Clone)]
struct Grab {
    start: [f64; 2],
    center: Point3,
    points: Vec<(usize, Point3, f64, usize)>,
}

// Each local reflection is its own inverse, including after affine placement.
// Evaluate all copies in the original brush's frame so Drag and Twist also
// reflect their direction and handedness.
#[derive(Clone, Copy, Default)]
struct MirrorFrame(Option<Transform>);

#[derive(Clone)]
struct MirrorIndex {
    lookup: Arc<MirrorLookup>,
    masks: Vec<u8>,
}
struct MirrorLookup {
    keys: Vec<[i64; 3]>,
    vertices: HashMap<[i64; 3], u32>,
}
impl MirrorIndex {
    fn partner(&self, pass: usize, vertex: usize) -> Option<usize> {
        let key = self.lookup.keys[vertex];
        if self.lookup.vertices.get(&key).copied() != Some(vertex as u32) {
            return None;
        }
        let mask = self.masks[pass - 1];
        let reflected = std::array::from_fn(|i| {
            if mask & (1 << i) != 0 {
                -key[i]
            } else {
                key[i]
            }
        });
        self.lookup
            .vertices
            .get(&reflected)
            .copied()
            .filter(|v| *v != u32::MAX)
            .map(|v| v as usize)
    }
}

impl MirrorFrame {
    fn vector(self, v: Point3) -> Point3 {
        let Some(m) = self.0 else {
            return v;
        };
        std::array::from_fn(|i| m.0[i][0] * v[0] + m.0[i][1] * v[1] + m.0[i][2] * v[2])
    }
    fn point(self, p: Point3) -> Point3 {
        let Some(m) = self.0 else {
            return p;
        };
        add(self.vector(p), [m.0[0][3], m.0[1][3], m.0[2][3]])
    }
}

#[derive(Default)]
struct Motion {
    weighted: Point3,
    weight: f64,
    base: Point3,
}
impl Motion {
    fn include(&mut self, base: Point3, delta: Point3, w: f64) {
        self.base = base;
        self.weighted = add(self.weighted, mul(delta, w));
        self.weight += w;
    }
}

/// Face-order adjacency in one allocation instead of a heap allocation per vertex.
struct VertexFans<T> {
    offsets: Vec<usize>,
    values: Vec<T>,
}
impl<T: Copy + Default> VertexFans<T> {
    fn collect(entries: impl Iterator<Item = (u32, T)> + Clone, count: usize) -> Result<Self> {
        let mut offsets = vec![0; count + 1];
        for (vertex, _) in entries.clone() {
            *offsets
                .get_mut(vertex as usize + 1)
                .ok_or(Error::Invalid("sculpt vertex index"))? += 1;
        }
        for i in 1..offsets.len() {
            offsets[i] += offsets[i - 1];
        }
        let mut values = vec![T::default(); offsets[count]];
        let mut cursor = offsets[..count].to_vec();
        for (vertex, value) in entries {
            let next = &mut cursor[vertex as usize];
            values[*next] = value;
            *next += 1;
        }
        Ok(Self { offsets, values })
    }
}
impl<T> std::ops::Index<usize> for VertexFans<T> {
    type Output = [T];
    fn index(&self, vertex: usize) -> &[T] {
        &self.values[self.offsets[vertex]..self.offsets[vertex + 1]]
    }
}

pub struct Prepared {
    world: Vec<Point3>,
    triangles: Arc<Vec<([u32; 3], u32)>>,
    corners: Arc<VertexFans<[u32; 2]>>,
    bounds: BoundsTree,
    triangle_fans: Arc<VertexFans<usize>>,
    inverse: Transform,
    lookup: OnceLock<Arc<MirrorLookup>>,
}
impl Prepared {
    pub fn new(mesh: &Mesh, triangles: &[([u32; 3], u32)], placement: Transform) -> Result<Self> {
        let world = mesh
            .vertices
            .iter()
            .map(|&v| placement.point(v))
            .collect::<Result<Vec<_>>>()?;
        // Smooth along actual polygon edges, including on symmetric quads.
        let corners = VertexFans::collect(
            mesh.faces.iter().flat_map(|face| {
                let n = face.len();
                face.iter()
                    .enumerate()
                    .map(move |(j, &id)| (id, [face[(j + 1) % n], face[(j + n - 1) % n]]))
            }),
            world.len(),
        )?;
        let triangle_fans = Arc::new(VertexFans::collect(
            triangles
                .iter()
                .enumerate()
                .flat_map(|(face, (ids, _))| ids.iter().map(move |&v| (v, face))),
            world.len(),
        )?);
        let bounds = BoundsTree::new(&world, triangles, triangle_fans.clone());
        Ok(Self {
            triangle_fans,
            world,
            triangles: Arc::new(triangles.to_vec()),
            corners: Arc::new(corners),
            bounds,
            inverse: om9_core::top11::inverse_affine(placement)?,
            lookup: OnceLock::new(),
        })
    }
    pub fn preview(&self) -> RenderBuffers {
        RenderBuffers::Mesh {
            vertices: self.world.clone(),
            triangles: self.triangles.as_ref().clone(),
            edges: vec![],
        }
    }
    pub fn mirrored_hits(
        &self,
        camera: &Camera,
        viewport: Viewport,
        pos: [f64; 2],
        axes: [bool; 3],
    ) -> Result<Vec<[f64; 2]>> {
        let place = om9_core::top11::inverse_affine(self.inverse)?;
        let mask = (0..3).fold(0, |m, i| m | ((axes[i] as u8) << i));
        let mut frames = vec![MirrorFrame::default()];
        for bits in 1..=mask {
            if bits & !mask == 0 {
                let signs = std::array::from_fn(|i| if bits & (1 << i) == 0 { 1. } else { -1. });
                frames.push(MirrorFrame(Some(
                    place
                        .compose(Transform::scale(signs)?)?
                        .compose(self.inverse)?,
                )));
            }
        }
        hover_hits(camera, viewport, pos, &frames, |ray| {
            self.bounds.surface(ray, &self.world, &self.triangles)
        })
    }
}
fn hover_hits(
    camera: &Camera,
    viewport: Viewport,
    pos: [f64; 2],
    frames: &[MirrorFrame],
    surface: impl Fn(Ray) -> Option<(usize, Point3)>,
) -> Result<Vec<[f64; 2]>> {
    let ray = camera.ray(pos, viewport)?;
    if surface(ray).is_none() {
        return Ok(vec![]);
    }
    let mut marks = vec![pos];
    for &frame in frames.iter().skip(1) {
        let reflected = Ray {
            origin: frame.point(ray.origin),
            direction: unit(frame.vector(ray.direction))?,
        };
        if let Some((_, hit)) = surface(reflected)
            && let Some(p) = camera.project(hit, viewport)?
        {
            marks.push(p.screen);
        }
    }
    Ok(marks)
}
pub struct Stroke {
    pub camera: Camera,
    pub viewport: Viewport,
    brush: Brush,
    radius_px: f64,
    strength: f64,
    inverse: Transform,
    world: Vec<Point3>,
    triangles: Arc<Vec<([u32; 3], u32)>>,
    corners: Arc<VertexFans<[u32; 2]>>,
    prepared: Arc<Prepared>,
    dynamic: Option<Dynamic>,
    frames: Vec<MirrorFrame>,
    symmetry: Option<MirrorIndex>,
    bounds: BoundsTree,
    visited: Vec<u32>,
    generation: u32,
    touched: Vec<bool>,
    display_dirty: std::collections::BTreeSet<u32>,
    topology_revision: u64,
    last: [f64; 2],
    grab: Option<Grab>,
}

struct Dynamic {
    mesh: Mesh,
    target: f64,
    limits: om9_core::budget::Limits,
    changed: bool,
    axes: [bool; 3],
}

fn local_axis(placement: Transform, axis: Axis) -> Result<Point3> {
    unit(std::array::from_fn(|row| placement.0[row][axis.index()]))
}

/// Align the camera and its grid to a standard world plane at the current framing.
pub fn focus_world_view(view: &mut ViewState, preset: CPlanePreset) -> Result<()> {
    let mut plane = CPlane::preset(preset);
    let camera = &view.camera;
    let offset = sub(camera.eye, camera.target);
    let distance = offset[0].hypot(offset[1]).hypot(offset[2]);
    let mut next = camera.clone();
    next.eye = add(camera.target, mul(plane.normal(), distance));
    next.up = plane.y;
    if let Projection::Perspective { vertical_fov_rad } = camera.projection {
        next.projection = Projection::Orthographic {
            vertical_span_mm: 2. * distance * (vertical_fov_rad / 2.).tan(),
        };
    }
    next.revision = camera
        .revision
        .checked_add(1)
        .ok_or(Error::Overflow("camera revision"))?;
    next.validate()?;
    plane.revision = view.cplane.revision.checked_add(1).ok_or(Error::Overflow("CPlane revision"))?;
    view.camera = next;
    view.cplane = plane;
    Ok(())
}

/// Positive mesh axes in screen-right, screen-down and camera-forward coordinates.
/// Translation, pan, object scale and the location of the world origin do not affect this compass.
pub fn compass_axes(camera: &Camera, placement: Transform) -> Result<[Point3; 3]> {
    let [right, up, forward] = camera.basis()?;
    let mut axes = [[0.; 3]; 3];
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let direction = local_axis(placement, axis)?;
        axes[axis.index()] = [
            dot(direction, right),
            -dot(direction, up),
            dot(direction, forward),
        ];
    }
    Ok(axes)
}

fn plane_point(ray: Ray, center: Point3, normal: Point3) -> Point3 {
    add(
        ray.origin,
        mul(
            ray.direction,
            dot(sub(center, ray.origin), normal) / dot(ray.direction, normal),
        ),
    )
}

impl Stroke {
    /// A responsive brush can continue from this exact topology and anchor
    /// while the owned Dyntopo evaluator processes subsequent input samples.
    pub fn fixed_topology_preview(&self) -> Self {
        Self {
            camera: self.camera.clone(),
            viewport: self.viewport,
            brush: self.brush,
            radius_px: self.radius_px,
            strength: self.strength,
            inverse: self.inverse,
            world: self.world.clone(),
            triangles: self.triangles.clone(),
            corners: self.corners.clone(),
            prepared: self.prepared.clone(),
            dynamic: None,
            frames: self.frames.clone(),
            symmetry: self.symmetry.clone(),
            bounds: self.bounds.clone(),
            visited: vec![0; self.world.len()],
            generation: 0,
            touched: self.touched.clone(),
            display_dirty: self.display_dirty.clone(),
            topology_revision: self.topology_revision,
            last: self.last,
            grab: self.grab.clone(),
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mesh: &Mesh,
        triangles: &[([u32; 3], u32)],
        placement: Transform,
        camera: Camera,
        viewport: Viewport,
        brush: Brush,
        radius_px: f64,
        strength: f64,
        start: [f64; 2],
    ) -> Result<Self> {
        let prepared = Arc::new(Prepared::new(mesh, triangles, placement)?);
        Self::from_prepared(
            prepared, camera, viewport, brush, radius_px, strength, start,
        )
    }
    pub fn from_prepared(
        prepared: Arc<Prepared>,
        camera: Camera,
        viewport: Viewport,
        brush: Brush,
        radius_px: f64,
        strength: f64,
        start: [f64; 2],
    ) -> Result<Self> {
        let world = prepared.world.clone();
        Ok(Self {
            camera,
            viewport,
            brush,
            radius_px,
            strength,
            inverse: prepared.inverse,
            corners: prepared.corners.clone(),
            frames: vec![MirrorFrame::default()],
            symmetry: None,
            bounds: prepared.bounds.clone(),
            display_dirty: Default::default(),
            topology_revision: 0,
            touched: vec![false; world.len()],
            visited: vec![0; world.len()],
            generation: 0,
            world,
            triangles: prepared.triangles.clone(),
            prepared,
            dynamic: None,
            last: start,
            grab: None,
        })
    }

    pub fn with_mirror_axes(mut self, axes: [bool; 3]) -> Result<Self> {
        if self.grab.is_some() || self.touched.iter().any(|&changed| changed) {
            return Err(Error::Invalid("change mirror axes between sculpt strokes"));
        }
        self.frames.truncate(1);
        self.symmetry = None;
        let mask = axes
            .into_iter()
            .enumerate()
            .fold(0u8, |bits, (i, on)| bits | ((on as u8) << i));
        if mask != 0 {
            let placement = om9_core::top11::inverse_affine(self.inverse)?;
            if self.prepared.lookup.get().is_none() {
                let local = self
                    .world
                    .iter()
                    .map(|&p| self.inverse.point(p))
                    .collect::<Result<Vec<_>>>()?;
                let extent = local.iter().flatten().fold(0f64, |a, &v| a.max(v.abs()));
                let cell = (extent * 1e-10).max(1e-12);
                let key = |p: Point3| p.map(|v| (v / cell).round() as i64);
                let keys = local.iter().map(|&p| key(p)).collect::<Vec<_>>();
                let mut index = HashMap::with_capacity(local.len());

                for (i, &k) in keys.iter().enumerate() {
                    index
                        .entry(k)
                        .and_modify(|found| *found = u32::MAX)
                        .or_insert(i as u32);
                }
                let _ = self.prepared.lookup.set(Arc::new(MirrorLookup {
                    keys,
                    vertices: index,
                }));
            }
            let mut masks = Vec::new();
            for bits in 1..=mask {
                if bits & !mask != 0 {
                    continue;
                }
                let signs = std::array::from_fn(|i| if bits & (1 << i) != 0 { -1. } else { 1. });
                let reflected = placement
                    .compose(Transform::scale(signs)?)?
                    .compose(self.inverse)?;
                self.frames.push(MirrorFrame(Some(reflected)));
                masks.push(bits);
            }
            self.symmetry = Some(MirrorIndex {
                lookup: self.prepared.lookup.get().unwrap().clone(),
                masks,
            });
        }
        Ok(self)
    }

    fn surface(&self, ray: Ray) -> Option<(usize, Point3)> {
        self.bounds.surface(ray, &self.world, &self.triangles)
    }

    fn neighborhood(
        &mut self,
        seed: usize,
        hit: Point3,
        radius: f64,
        facing: Point3,
        frame: MirrorFrame,
    ) -> Vec<(usize, f64, Point3, Point3)> {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.visited.fill(0);
            self.generation = 1;
        }
        let mut queue = self.triangles[seed].0.map(|i| i as usize).to_vec();
        let mut points = Vec::new();
        while let Some(i) = queue.pop() {
            if self.visited[i] == self.generation {
                continue;
            }
            self.visited[i] = self.generation;
            let p = frame.point(self.world[i]);
            let offset = sub(p, hit);
            let d = dot(offset, offset) / (radius * radius);
            if d >= 1. {
                continue;
            }
            let mut normal = [0.; 3];
            let mut neighbors = Vec::new();
            for &[next, prev] in &self.corners[i] {
                let [a, b] = [next, prev].map(|j| frame.point(self.world[j as usize]));
                normal = add(normal, cross(sub(a, p), sub(b, p)));
                neighbors.extend([next as usize, prev as usize]);
            }
            let Ok(normal) = unit(normal) else { continue };
            if dot(normal, facing) <= 0. {
                continue;
            }
            neighbors.sort_unstable();
            neighbors.dedup();
            let mean = mul(
                neighbors
                    .iter()
                    .fold([0.; 3], |s, &j| add(s, frame.point(self.world[j]))),
                1. / neighbors.len() as f64,
            );
            queue.extend(neighbors);
            points.push((i, (1. - d).powi(2), normal, mean));
        }
        points
    }

    pub fn enable_dynamic(
        &mut self,
        mesh: &Mesh,
        target: f64,
        limits: om9_core::budget::Limits,
    ) -> Result<()> {
        if !target.is_finite() || target <= 0. {
            return Err(Error::Invalid("dynamic edge length"));
        }
        let axes = std::array::from_fn(|i| {
            self.symmetry
                .as_ref()
                .is_some_and(|s| s.masks.contains(&(1 << i)))
        });
        self.dynamic = Some(Dynamic {
            mesh: mesh.clone(),
            target,
            limits,
            axes,
            changed: false,
        });
        Ok(())
    }
    fn adapt(&mut self, screen: [f64; 2]) -> Result<bool> {
        let Some(dynamic) = &self.dynamic else {
            return Ok(false);
        };
        if self.grab.is_some() {
            return Ok(false);
        }
        let target = dynamic.target;
        let ray = self.camera.ray(screen, self.viewport)?;
        let Some((_, hit)) = self.surface(ray) else {
            return Ok(false);
        };
        let view = unit(sub(self.camera.target, self.camera.eye))?;
        let outer = self
            .camera
            .ray([screen[0] + self.radius_px, screen[1]], self.viewport)?;
        let delta = sub(plane_point(outer, hit, view), hit);
        let radius2 = dot(delta, delta);
        let mut patch = std::collections::BTreeSet::new();
        for &frame in &self.frames {
            let flipped = Ray {
                origin: frame.point(ray.origin),
                direction: unit(frame.vector(ray.direction))?,
            };
            let Some((tri, surface)) = self.surface(flipped) else {
                continue;
            };
            let separation = sub(frame.point(surface), hit);
            if dot(separation, separation) > radius2 {
                continue;
            }
            let seeds = self.triangles[tri].0;
            let [a, b, c] = seeds.map(|i| self.world[i as usize]);
            let facing = cross(sub(b, a), sub(c, a));
            let mut q = seeds.to_vec();
            let mut seen = std::collections::HashSet::new();
            while let Some(v) = q.pop() {
                if !seen.insert(v) {
                    continue;
                }
                let p = self.world[v as usize];
                let delta = sub(p, surface);
                let inside = dot(delta, delta) <= radius2;
                if !inside && !seeds.contains(&v) {
                    continue;
                }
                let mut n = [0.; 3];
                for &[j, k] in &self.corners[v as usize] {
                    n = add(
                        n,
                        cross(
                            sub(self.world[j as usize], p),
                            sub(self.world[k as usize], p),
                        ),
                    )
                }
                if dot(n, facing) <= 0. {
                    continue;
                }
                for &[j, _] in &self.corners[v as usize] {
                    let mid = sub(mul(add(p, self.world[j as usize]), 0.5), surface);
                    if dot(mid, mid) <= radius2
                        || (seeds.contains(&v) && seeds.contains(&j) && !inside)
                    {
                        patch.insert(om9_core::sculpt_levels::edge(v, j));
                    }
                    if inside {
                        q.push(j)
                    }
                }
            }
        }
        if patch.is_empty() {
            return Ok(false);
        }
        // Reject the common already-at-target case before materialising a new mesh.
        if patch.iter().all(|&(a, b)| {
            let d = sub(self.world[a as usize], self.world[b as usize]);
            ((target * 0.65).powi(2)..=(target * 1.45).powi(2)).contains(&dot(d, d))
        }) {
            return Ok(false);
        }
        let mut dynamic = self.dynamic.take().unwrap();
        // The worker can lend all face buffers to the remesher. Retain the old
        // vertex attributes until it confirms an actual topology edit.
        let mut current = dynamic.mesh;
        let mut original = None;
        if !self.display_dirty.is_empty() {
            let faces = std::mem::take(&mut current.faces);
            original = Some(current.clone());
            current.faces = faces;
            self.apply_vertex_edits(&mut current)?;
        }
        let (next, changed) = om9_core::sculpt_levels::remesh_owned_patch(
            current,
            &self.world,
            &patch,
            target,
            &dynamic.limits,
            dynamic.axes,
        )?;
        dynamic.mesh = next;
        if !changed {
            if let Some(mut original) = original {
                original.faces = dynamic.mesh.faces;
                dynamic.mesh = original;
            }
            self.dynamic = Some(dynamic);
            return Ok(false);
        }
        dynamic.changed = true;
        let triangles = om9_core::sculpt_levels::triangles(&dynamic.mesh)?;
        let place = om9_core::top11::inverse_affine(self.inverse)?;
        let mut next = Self::new(
            &dynamic.mesh,
            &triangles,
            place,
            self.camera.clone(),
            self.viewport,
            self.brush,
            self.radius_px,
            self.strength,
            self.last,
        )?
        .with_mirror_axes(dynamic.axes)?;
        next.topology_revision = self.topology_revision.wrapping_add(1);
        next.dynamic = Some(dynamic);
        *self = next;
        Ok(true)
    }
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }
    pub fn into_prepared(self) -> Prepared {
        Prepared {
            world: self.world,
            triangles: self.triangles,
            corners: self.corners,
            bounds: self.bounds,
            triangle_fans: self.prepared.triangle_fans.clone(),
            inverse: self.inverse,
            lookup: OnceLock::new(),
        }
    }
    pub fn vertex_count(&self) -> usize {
        self.world.len()
    }
    pub fn dab(&mut self, screen: [f64; 2]) -> Result<bool> {
        let topology_changed = self.adapt(screen)?;
        let ray = self.camera.ray(screen, self.viewport)?;
        let view = unit(sub(self.camera.target, self.camera.eye))?;
        let mut motions = HashMap::<usize, Motion>::new();
        if let Some(grab) = &self.grab {
            let delta = if screen == grab.start {
                [0.; 3]
            } else {
                sub(plane_point(ray, grab.center, view), grab.center)
            };
            for &(i, p, w, f) in &grab.points {
                let offset = mul(self.frames[f].vector(delta), self.strength * w);
                motions.entry(i).or_default().include(p, offset, w);
            }
            return Ok(self.apply_motions(motions, true));
        }
        let Some((seed, hit)) = self.surface(ray) else {
            return Ok(false);
        };
        let edge = self
            .camera
            .ray([screen[0] + self.radius_px, screen[1]], self.viewport)?;
        let span = sub(plane_point(edge, hit, view), hit);
        let radius = dot(span, span).sqrt();
        let mut anchors = Vec::new();
        let mut primary_anchors = 0;
        let mut primary_changes: Vec<(usize, Point3, f64)> = Vec::new();
        for f in 0..self.frames.len() {
            let frame = self.frames[f];
            let seed = if f == 0 {
                seed
            } else {
                // Drive geometrically paired vertices directly from the original
                // dab. Picking a different triangle diagonal on a sharply folded
                // quad must not change the reflected brush or its falloff.
                let pairs = self.symmetry.as_ref().expect("mirror index");
                for &(i, delta, w) in &primary_changes {
                    if let Some(j) = pairs.partner(f, i) {
                        motions.entry(j).or_default().include(
                            self.world[j],
                            frame.vector(delta),
                            w,
                        );
                    }
                }
                for a in 0..primary_anchors {
                    let (i, _, w, _) = anchors[a];
                    if let Some(j) = pairs.partner(f, i) {
                        anchors.push((j, self.world[j], w, f));
                    }
                }
                let reflected = Ray {
                    origin: frame.point(ray.origin),
                    direction: unit(frame.vector(ray.direction))?,
                };
                let Some((t, p)) = self.surface(reflected) else {
                    continue;
                };
                let separation = sub(frame.point(p), hit);
                if dot(separation, separation) >= radius * radius {
                    continue;
                }
                t
            };
            let [a, b, c] = self.triangles[seed]
                .0
                .map(|i| frame.point(self.world[i as usize]));
            let facing = unit(cross(sub(b, a), sub(c, a)))?;
            let points = self.neighborhood(seed, hit, radius, facing, frame);
            if points.is_empty() {
                continue;
            }
            if self.brush == Brush::Drag {
                anchors.extend(
                    points
                        .into_iter()
                        .filter(|(i, _, _, _)| {
                            f == 0 || self.symmetry.as_ref().unwrap().partner(f, *i).is_none()
                        })
                        .map(|(i, w, _, _)| (i, self.world[i], w, f)),
                );
                if f == 0 {
                    primary_anchors = anchors.len();
                }
            } else {
                self.brush_motion(f, points, hit, radius, ray.direction, &mut motions)?;
                if f == 0 && self.frames.len() > 1 {
                    primary_changes.extend(
                        motions
                            .iter()
                            .map(|(&i, m)| (i, mul(m.weighted, 1. / m.weight), m.weight)),
                    );
                }
            }
        }
        if !anchors.is_empty() {
            self.grab = Some(Grab {
                start: screen,
                center: hit,
                points: anchors,
            });
        }
        Ok(self.apply_motions(motions, false) || topology_changed)
    }

    fn brush_motion(
        &self,
        frame_index: usize,
        points: Vec<(usize, f64, Point3, Point3)>,
        hit: Point3,
        radius: f64,
        direction: Point3,
        motions: &mut HashMap<usize, Motion>,
    ) -> Result<()> {
        let frame = self.frames[frame_index];
        let mut centroid = [0.; 3];
        let mut average_normal = [0.; 3];
        let mut total = 0.;
        for &(i, w, n, _) in &points {
            centroid = add(centroid, mul(frame.point(self.world[i]), w));
            average_normal = add(average_normal, mul(n, w));
            total += w;
        }
        centroid = mul(centroid, 1. / total);
        let mut axis = unit(average_normal)?;
        // Face the viewer even on an imported mesh with reversed winding.
        let orientation = if dot(axis, direction) > 0. { -1. } else { 1. };
        axis = mul(axis, orientation);
        for (i, w, n, mean) in points {
            if frame_index > 0
                && self
                    .symmetry
                    .as_ref()
                    .unwrap()
                    .partner(frame_index, i)
                    .is_some()
            {
                continue;
            }
            let p = frame.point(self.world[i]);
            let radial = sub(p, hit);
            let tangent = sub(radial, mul(axis, dot(radial, axis)));
            let gain = self.strength * w;
            let delta = match self.brush {
                Brush::Draw => mul(axis, radius * 0.26 * gain),
                Brush::Inflate => mul(n, orientation * radius * 0.32 * gain),
                Brush::Crease => add(
                    mul(tangent, -0.38 * gain),
                    mul(axis, -radius * 0.27 * gain * w),
                ),
                Brush::Flatten => mul(axis, dot(sub(centroid, p), axis) * gain),
                Brush::Pinch => mul(tangent, -0.52 * gain),
                Brush::Smooth => mul(sub(mean, p), gain),
                Brush::Twist => {
                    let (sin, cos) = (0.68 * gain).sin_cos();
                    add(mul(tangent, cos - 1.), mul(cross(axis, tangent), sin))
                }
                Brush::Drag => unreachable!(),
            };
            if dot(delta, delta) > (radius * 1e-12).powi(2) {
                motions
                    .entry(i)
                    .or_default()
                    .include(self.world[i], frame.vector(delta), w);
            }
        }
        Ok(())
    }

    fn apply_motions(&mut self, motions: HashMap<usize, Motion>, anchored: bool) -> bool {
        let mut changed = false;
        for (i, m) in motions {
            // Blend coincident copies against the same pre-dab vertex. A seam
            // receives one stroke's strength and opposing components cancel.
            let next = add(m.base, mul(m.weighted, 1. / m.weight));
            if self.world[i] != next {
                changed = true;
                for &face in &self.prepared.triangle_fans[i] {
                    self.display_dirty.extend(self.triangles[face].0);
                }
            }
            self.bounds.moved(i, next);
            self.world[i] = next;
            self.touched[i] = (!anchored && self.touched[i]) || next != m.base;
        }
        changed
    }

    pub fn advance(&mut self, pos: [f64; 2], release: bool) -> Result<bool> {
        let start = self.last;
        let dx = pos[0] - start[0];
        let dy = pos[1] - start[1];
        let length = dx.hypot(dy);
        if length < 0.01 {
            return Ok(false);
        }
        if self.brush == Brush::Drag {
            self.last = pos;
            return self.dab(pos);
        }
        let spacing = (self.radius_px * 0.38).max(2.);
        let steps = (length / spacing).floor() as usize;
        if steps == 0 && !release {
            return Ok(false);
        }
        let covered = if release {
            length
        } else {
            steps as f64 * spacing
        };
        let samples = steps.clamp(1, 24);
        let mut changed = false;
        for i in 1..=samples {
            let t = covered / length * i as f64 / samples as f64;
            self.last = [start[0] + dx * t, start[1] + dy * t];
            changed |= self.dab(self.last)?;
        }
        Ok(changed)
    }

    pub fn hover_marks(&self, pos: [f64; 2]) -> Result<Vec<[f64; 2]>> {
        hover_hits(&self.camera, self.viewport, pos, &self.frames, |ray| {
            self.surface(ray)
        })
    }
    pub fn topology_revision(&self) -> u64 {
        self.topology_revision
    }

    /// Includes adjacent vertices whose area-weighted display normal changed.
    /// A cumulative patch lets a renderer skip intermediate pointer frames.
    pub fn display_patch(&self) -> Vec<(u32, [f32; 6])> {
        self.display_dirty
            .iter()
            .map(|&id| {
                let sum =
                    self.prepared.triangle_fans[id as usize]
                        .iter()
                        .fold([0.; 3], |sum, &f| {
                            let [a, b, c] = self.triangles[f].0.map(|v| self.world[v as usize]);
                            add(sum, cross(sub(b, a), sub(c, a)))
                        });
                let [x, y, z] = self.world[id as usize];
                let [a, b, c] = unit(sum).unwrap_or([0.; 3]);
                (
                    id,
                    [x as f32, y as f32, z as f32, a as f32, b as f32, c as f32],
                )
            })
            .collect()
    }
    pub fn preview(&self) -> RenderBuffers {
        RenderBuffers::Mesh {
            vertices: self.world.clone(),
            triangles: self.triangles.as_ref().clone(),
            edges: Vec::new(),
        }
    }

    pub fn edited(&self, original: &Mesh) -> Result<Option<Mesh>> {
        if let Some(d) = &self.dynamic {
            let changed = self.edited_vertices(&d.mesh)?;
            return Ok(changed.or_else(|| d.changed.then(|| d.mesh.clone())));
        }
        self.edited_vertices(original)
    }
    /// Materialize the exact worker result before waking the document/UI thread.
    pub fn finish_dynamic_mesh(&mut self) -> Result<Option<Mesh>> {
        let mut dynamic = self
            .dynamic
            .take()
            .ok_or(Error::Missing("dynamic stroke"))?;
        let moved = self.apply_vertex_edits(&mut dynamic.mesh)?;
        Ok((moved || dynamic.changed).then_some(dynamic.mesh))
    }
    fn edited_vertices(&self, original: &Mesh) -> Result<Option<Mesh>> {
        if self.display_dirty.is_empty() {
            return Ok(None);
        }
        let mut mesh = original.clone();
        Ok(self.apply_vertex_edits(&mut mesh)?.then_some(mesh))
    }
    fn apply_vertex_edits(&self, mesh: &mut Mesh) -> Result<bool> {
        let mut dirty_normals = std::collections::BTreeSet::new();
        let mut changed = false;
        for &id in &self.display_dirty {
            let i = id as usize;
            if !self.touched[i] {
                continue;
            }
            let position = self.inverse.point(self.world[i])?;
            if position != mesh.vertices[i] {
                mesh.vertices[i] = position;
                changed = true;
                if !mesh.normals.is_empty() {
                    for &face in &self.prepared.triangle_fans[i] {
                        dirty_normals.extend(self.triangles[face].0);
                    }
                }
            }
        }
        if !changed {
            return Ok(false);
        }
        for id in dirty_normals {
            let i = id as usize;
            let mut sum = [0.; 3];
            for &face in &self.prepared.triangle_fans[i] {
                let [a, b, c] = self.triangles[face].0.map(|v| mesh.vertices[v as usize]);
                sum = add(sum, cross(sub(b, a), sub(c, a)));
            }
            if let Ok(n) = unit(sum) {
                mesh.normals[i] = n;
            }
        }
        Ok(true)
    }
}
