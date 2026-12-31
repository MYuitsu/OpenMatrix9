// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaceMode {
    #[default]
    New,
    Extend,
    Smooth,
    Erase,
}

struct Polygon {
    center: Point3,
    vertices: Vec<u32>,
    neighbors: Vec<usize>,
}
pub(super) struct Paint {
    polygons: Vec<Polygon>,
    mode: FaceMode,
    target: Option<u32>,
}

impl Stroke {
    pub fn paints_sets(&self) -> bool {
        self.brush == Brush::FaceSetPaint
    }
    pub fn face_ids(&self) -> Option<&[u32]> {
        self.sets.as_deref().map(Vec::as_slice)
    }
    pub fn set_face_ids(
        &mut self,
        mesh: &Mesh,
        ids: Option<Arc<Vec<u32>>>,
        mode: FaceMode,
        next: u32,
    ) -> Result<()> {
        if self.dynamic.is_some()
            || mesh.vertices.len() != self.world.len()
            || ids.as_ref().is_some_and(|v| v.len() != mesh.faces.len())
            || self
                .triangles
                .iter()
                .any(|t| t.1 as usize >= mesh.faces.len())
        {
            return Err(Error::Invalid("Face Set topology"));
        }
        self.sets = ids;
        if !self.paints_sets() {
            return Ok(());
        }
        let mut polygons = Vec::with_capacity(mesh.faces.len());
        for face in &mesh.faces {
            if face.len() < 3 || face.iter().any(|&i| i as usize >= self.world.len()) {
                return Err(Error::Invalid("Face Set polygon"));
            }
            let center = mul(
                face.iter()
                    .fold([0.; 3], |sum, &i| add(sum, self.world[i as usize])),
                1. / face.len() as f64,
            );
            polygons.push(Polygon {
                center,
                vertices: face.clone(),
                neighbors: Vec::new(),
            });
        }
        for (_, a, b) in lamynus_core::sculpt_face_sets::shared_edges(mesh) {
            if self.prepared.hidden_faces.get(a) == Some(&true)
                || self.prepared.hidden_faces.get(b) == Some(&true)
            {
                continue;
            }
            polygons[a].neighbors.push(b);
            polygons[b].neighbors.push(a);
        }
        let target = match mode {
            FaceMode::New => Some(next),
            FaceMode::Erase => Some(0),
            _ => None,
        };
        self.sets
            .get_or_insert_with(|| Arc::new(vec![0; mesh.faces.len()]));
        self.paint = Some(Paint {
            mode,
            target,
            polygons,
        });
        Ok(())
    }

    // A triangle hit selects its source polygon, even on coarse meshes.
    // Grow over real edges only, testing adjacent centers against the footprint.
    pub(super) fn face_dab(
        &mut self,
        seed: usize,
        hit: Point3,
        radius: f64,
        ray: Ray,
    ) -> Result<bool> {
        let Some(paint) = &mut self.paint else {
            return Err(Error::Missing("Face Set tool"));
        };
        let start = self.triangles[seed].1 as usize;
        if paint.mode == FaceMode::Extend {
            // Sample exactly once. A stroke that starts on an unassigned
            // polygon must not silently pick up a group further along.
            let target = paint
                .target
                .get_or_insert(self.sets.as_ref().unwrap()[start]);
            if *target == 0 {
                return Ok(false);
            }
        }
        let mut selected = BTreeSet::new();
        for (pass, frame) in self.frames.iter().enumerate() {
            let center = frame.point(hit);
            let origin = frame.point(ray.origin);
            let first = if pass == 0 {
                start
            } else {
                let Some((t, p)) = self.surface(Ray {
                    origin,
                    direction: unit(frame.vector(ray.direction))?,
                }) else {
                    continue;
                };
                let delta = sub(p, center);
                if dot(delta, delta) > radius * radius {
                    continue;
                }
                self.triangles[t].1 as usize
            };
            let paint = self.paint.as_ref().unwrap();
            let mut queue = vec![first];
            let mut seen = BTreeSet::new();
            while let Some(i) = queue.pop() {
                if !seen.insert(i) {
                    continue;
                }
                let poly = &paint.polygons[i];
                if i != first {
                    let diff = sub(poly.center, center);
                    if dot(diff, diff) > radius * radius {
                        continue;
                    }
                    let sample = match self.camera.projection {
                        Projection::Orthographic { .. } => Ray {
                            origin: add(origin, diff),
                            direction: unit(frame.vector(ray.direction))?,
                        },
                        Projection::Perspective { .. } => Ray {
                            origin,
                            direction: unit(sub(poly.center, origin))?,
                        },
                    };
                    let Some((t, _)) = self.surface(sample) else {
                        continue;
                    };
                    if self.triangles[t].1 as usize != i {
                        continue;
                    }
                }
                selected.insert(i);
                queue.extend(&poly.neighbors);
            }
        }
        self.apply_faces(selected)
    }
    pub(super) fn face_region(&mut self, vertices: &[bool]) -> Result<bool> {
        let paint = self.paint.as_ref().ok_or(Error::Missing("Face Set tool"))?;
        let selected = paint
            .polygons
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                p.vertices
                    .iter()
                    .all(|&v| vertices[v as usize])
                    .then_some(i)
            })
            .collect();
        self.apply_faces(selected)
    }
    fn apply_faces(&mut self, selected: BTreeSet<usize>) -> Result<bool> {
        let paint = self.paint.as_ref().ok_or(Error::Missing("Face Set tool"))?;
        let ids = self.sets.as_mut().ok_or(Error::Missing("Face Set IDs"))?;
        let mut changes = Vec::new();
        for i in selected {
            if self.prepared.hidden_faces.get(i) == Some(&true) {
                continue;
            }
            let poly = &paint.polygons[i];
            // A polygon is indivisible. Any fully protected corner vetoes
            // relabelling. Strength must exceed partial protection as well.
            if self.strength == 0.
                || self.mask.as_ref().is_some_and(|m| {
                    poly.vertices
                        .iter()
                        .any(|&v| f64::from(m[v as usize]) >= self.strength.abs() * 255.)
                })
            {
                continue;
            }
            let target = if paint.mode == FaceMode::Smooth {
                let mut votes = std::collections::BTreeMap::new();
                for &n in &poly.neighbors {
                    *votes.entry(ids[n]).or_insert(0usize) += 1;
                }
                let Some((id, _)) = votes
                    .into_iter()
                    .find(|&(_, n)| n >= 2 && n * 2 > poly.neighbors.len())
                else {
                    continue;
                };
                id
            } else if let Some(id) = paint.target {
                id
            } else {
                continue;
            };
            if ids[i] != target {
                changes.push((i, target));
            }
        }
        if changes.is_empty() {
            return Ok(false);
        }
        let ids = Arc::make_mut(ids);
        for (i, id) in changes {
            ids[i] = id;
            self.display_dirty.extend(&paint.polygons[i].vertices);
        }
        Ok(true)
    }

    /// Expand only dirty source vertices into their private display corners.
    pub fn display_corners(&self, vertex: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.prepared.triangle_fans[vertex as usize]
            .iter()
            .filter_map(move |&t| {
                let (vs, face) = self.triangles[t];
                let slot = vs.iter().position(|&v| v == vertex)?;
                Some(((3 * t + slot) as u32, self.sets.as_ref()?[face as usize]))
            })
    }
}
