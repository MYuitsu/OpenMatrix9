// SPDX-License-Identifier: LGPL-2.1-or-later
//! Clip derived presentation geometry only. The source, editable cage,
//! topology and picking buffers continue to refer to the full document.
use crate::session::Controller;
use lamynus_core::{
    Error, Result,
    geometry::{Point3, Transform},
    identity::ObjectId,
    retained::HostRef,
};
use lamynus_scene::scene::{RenderBuffers, Scene, SceneBuffers, SceneObject};
use std::{collections::BTreeMap, sync::Arc};

const SLOT: &str = "lamynus.rhino.clipping_plane";
#[derive(serde::Deserialize)]
struct Plane {
    enabled: bool,
    normal: Point3,
    origin_mm: Point3,
    depth_mm: Option<f64>,
    selective: bool,
    exclude: bool,
    objects: Vec<uuid::Uuid>,
    layers: Vec<i32>,
    viewports: Vec<uuid::Uuid>,
}

#[derive(Default)]
pub(crate) struct Sections {
    targets: BTreeMap<ObjectId, Vec<(Transform, Arc<Plane>)>>,
    order: BTreeMap<ObjectId, usize>,
}

impl Sections {
    pub fn new(scene: &Scene) -> Result<Self> {
        let mut result = Self::default();
        let doc = &scene.document;
        if !doc.entities.values().any(|e| e.extension(SLOT).is_some()) {
            return Ok(result);
        }
        for ns in doc.import_namespaces.values() {
            let mut planes = Vec::new();
            let mut layers = BTreeMap::new();
            for record in &ns.records {
                match record.host {
                    Some(HostRef::Object(id)) => {
                        let Some(entity) = doc.entities.get(&id) else {
                            continue;
                        };
                        let Some(ext) = entity.extension(SLOT) else {
                            continue;
                        };
                        let Ok(plane) = serde_json::from_str::<Plane>(&ext.payload) else {
                            continue;
                        };
                        // Rhino viewport ids have no Lamynus camera counterpart.
                        // An enabled, assigned plane applies to this import in all model views.
                        if plane.enabled
                            && !plane.viewports.is_empty()
                            && entity.attributes.visible
                            && scene.objects.iter().any(|o| o.root == id && o.visible)
                        {
                            planes.push((
                                lamynus_core::top11::inverse_affine(entity.placement)?,
                                Arc::new(plane),
                            ));
                        }
                    }
                    Some(HostRef::Layer(id)) => {
                        layers.insert(id, record.key.native_index);
                    }
                    _ => {}
                }
            }
            if planes.is_empty() {
                continue;
            }
            for (i, record) in ns.records.iter().enumerate() {
                let Some(HostRef::Object(id)) = record.host else {
                    continue;
                };
                let Some(entity) = doc.entities.get(&id) else {
                    continue;
                };
                result.order.insert(id, i);
                if entity.extension(SLOT).is_some() {
                    continue;
                }
                let layer = entity
                    .attributes
                    .layer
                    .and_then(|l| layers.get(&l).copied().flatten());
                for (inverse, p) in &planes {
                    let listed = p.objects.contains(&record.key.id)
                        || layer.is_some_and(|l| p.layers.contains(&l));
                    if !p.selective || listed != p.exclude {
                        result
                            .targets
                            .entry(id)
                            .or_default()
                            .push((*inverse, p.clone()));
                    }
                }
            }
        }
        Ok(result)
    }

    pub fn order(&self, id: ObjectId) -> usize {
        self.order.get(&id).copied().unwrap_or(usize::MAX)
    }

    pub fn display(&self, controller: &Controller, object: &SceneObject) -> Result<SceneBuffers> {
        let mut data = object.buffers.clone();
        let Some(planes) = self.targets.get(&object.root) else {
            return Ok(data);
        };
        for (inverse, plane) in planes {
            let to_plane = inverse.compose(object.display_transform()?)?;
            for flip in [false, true] {
                if flip && plane.depth_mm.is_none() {
                    break;
                }
                let distance = |p: Point3| -> Result<f64> {
                    let local = to_plane.point(p)?;
                    let d = (0..3)
                        .map(|i| (local[i] - plane.origin_mm[i]) * plane.normal[i])
                        .sum::<f64>();
                    let d = if flip {
                        plane.depth_mm.unwrap_or_default() - d
                    } else {
                        d
                    };
                    if d.is_finite() {
                        Ok(d)
                    } else {
                        Err(Error::Invalid("clip distance"))
                    }
                };
                let (n, t, e) = match data.as_ref() {
                    RenderBuffers::Points { points, .. } => (points.len(), 0, 0),
                    RenderBuffers::Curve { points, .. } => (0, 0, points.len().saturating_sub(1)),
                    RenderBuffers::Mesh {
                        triangles, edges, ..
                    } => (0, triangles.len(), edges.len()),
                };
                let peak = 512u64
                    .saturating_add((n as u64).saturating_mul(32))
                    .saturating_add((t as u64).saturating_mul(136))
                    .saturating_add((e as u64).saturating_mul(56));
                let physical =
                    lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                let lease = controller.coordinator().reserve_external_memory_with_held(
                    lamynus_core::budget::memory::MemoryClass::CpuCache,
                    peak,
                    physical,
                    controller.scene_cache_usage()?,
                )?;
                let clipped = cut(data.as_ref(), distance)?;
                data = SceneBuffers::transient(clipped, Arc::new(lease));
            }
        }
        Ok(data)
    }
}

fn crossing(a: Point3, b: Point3, da: f64, db: f64) -> Point3 {
    let t = da / (da - db);
    std::array::from_fn(|i| a[i] * (1. - t) + b[i] * t)
}

fn cut(input: &RenderBuffers, distance: impl Fn(Point3) -> Result<f64>) -> Result<RenderBuffers> {
    let (t, e) = match input {
        RenderBuffers::Points {
            points,
            native_indices,
        } => {
            let mut out = Vec::with_capacity(points.len());
            let mut ids = Vec::with_capacity(native_indices.len());
            for (i, &p) in points.iter().enumerate() {
                if distance(p)? >= 0. {
                    out.push(p);
                    if let Some(&id) = native_indices.get(i) {
                        ids.push(id)
                    }
                }
            }
            return Ok(RenderBuffers::Points {
                points: out,
                native_indices: ids,
            });
        }
        RenderBuffers::Curve { points, .. } => (0, points.len().saturating_sub(1)),
        RenderBuffers::Mesh {
            triangles, edges, ..
        } => (triangles.len(), edges.len()),
    };
    let count = t.saturating_mul(4).saturating_add(e.saturating_mul(2));
    if count > u32::MAX as usize {
        return Err(Error::Overflow("section vertices"));
    }
    let mut vertices = Vec::with_capacity(count);
    let mut triangles = Vec::with_capacity(t * 2);
    let mut edges = Vec::with_capacity(e);
    if let RenderBuffers::Mesh {
        vertices: v,
        triangles: tris,
        ..
    } = input
    {
        for &(indices, face) in tris {
            let start = vertices.len() as u32;
            let p = indices.map(|i| v[i as usize]);
            let d = [distance(p[0])?, distance(p[1])?, distance(p[2])?];
            for i in 0..3 {
                let j = (i + 1) % 3;
                if d[i] >= 0. {
                    vertices.push(p[i])
                }
                if (d[i] < 0. && d[j] > 0.) || (d[i] > 0. && d[j] < 0.) {
                    vertices.push(crossing(p[i], p[j], d[i], d[j]));
                }
            }
            let n = vertices.len() as u32 - start;
            if n < 3 {
                vertices.truncate(start as usize);
                continue;
            }
            for i in 2..n {
                triangles.push(([start, start + i - 1, start + i], face))
            }
        }
    }
    let mut segment = |a, b| -> Result<()> {
        let (da, db) = (distance(a)?, distance(b)?);
        if da < 0. && db < 0. {
            return Ok(());
        }
        let i = vertices.len() as u32;
        vertices.push(if da < 0. { crossing(a, b, da, db) } else { a });
        vertices.push(if db < 0. { crossing(a, b, da, db) } else { b });
        edges.push([i, i + 1]);
        Ok(())
    };
    match input {
        RenderBuffers::Mesh {
            vertices: v,
            edges: lines,
            ..
        } => {
            for &[a, b] in lines {
                segment(v[a as usize], v[b as usize])?
            }
        }
        RenderBuffers::Curve { points, .. } => {
            for w in points.windows(2) {
                segment(w[0], w[1])?
            }
        }
        _ => unreachable!(),
    }
    Ok(RenderBuffers::Mesh {
        vertices,
        triangles,
        edges,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rhino_section_preserves_faces_and_disjoint_curve_spans() {
        let source = RenderBuffers::Mesh {
            vertices: vec![[-1., 0., 0.], [1., 0., 0.], [1., 1., 0.]],
            triangles: vec![([0, 1, 2], 7)],
            edges: vec![[0, 1]],
        };
        let RenderBuffers::Mesh {
            vertices,
            triangles,
            edges,
        } = cut(&source, |p| Ok(p[0])).unwrap()
        else {
            panic!()
        };
        assert!(vertices.iter().all(|p| p[0] >= 0.));
        assert_eq!(triangles, vec![([0, 1, 2], 7), ([0, 2, 3], 7)]);
        assert_eq!(edges.len(), 1);
        let line = RenderBuffers::Curve {
            points: vec![[1., 0., 0.], [-1., 1., 0.], [1., 2., 0.]],
            parameters: vec![],
        };
        let RenderBuffers::Mesh {
            edges, vertices, ..
        } = cut(&line, |p| Ok(p[0])).unwrap()
        else {
            panic!()
        };
        assert_eq!(edges, vec![[0, 1], [2, 3]]);
        assert_eq!(vertices[1], [0., 0.5, 0.]);
        assert_eq!(vertices[2], [0., 1.5, 0.]);
    }
}
