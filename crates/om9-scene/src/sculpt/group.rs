// SPDX-License-Identifier: LGPL-2.1-or-later
//! A group keeps its separate mesh domains. Map the camera, not mesh vertices,
//! so a replay uses exactly the same rays, pixel spacing and brush falloff.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GroupMapping {
    Free,
    Sync {
        proportional: bool,
    },
    Radial {
        center: Point3,
        axis: usize,
        sectors: usize,
    },
}

#[derive(Clone, Copy)]
pub struct MeshFrame {
    center: Point3,
    axes: [Point3; 3],
    size: f64,
}
impl MeshFrame {
    pub fn new(mesh: &Mesh, placement: Transform) -> Result<Self> {
        let mut min = *mesh.vertices.first().ok_or(Error::Missing("mesh frame"))?;
        let mut max = min;
        for p in &mesh.vertices {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let center = placement.point(mul(add(min, max), 0.5))?;
        let mut axes = [[0.; 3]; 3];
        let mut size = 0f64;
        for i in 0..3 {
            let dir = placement.0.map(|row| row[i]);
            let v = [dir[0], dir[1], dir[2]];
            size = size.max((max[i] - min[i]) * dot(v, v).sqrt());
            axes[i] = unit(v)?;
        }
        if !size.is_finite() || size <= 1e-12 {
            return Err(Error::Invalid("mesh size"));
        }
        Ok(Self { center, axes, size })
    }
    fn rigid(&self) -> Result<()> {
        if dot(cross(self.axes[0], self.axes[1]), self.axes[2]) < 1. - 1e-9 {
            return Err(Error::Invalid(
                "Sync requires orthogonal, right-handed local axes",
            ));
        }
        Ok(())
    }

    pub fn camera(self, target: Self, camera: &Camera, mode: GroupMapping) -> Result<Camera> {
        let mut out = camera.clone();
        match mode {
            GroupMapping::Free => {}
            GroupMapping::Sync { proportional } => {
                self.rigid()?;
                target.rigid()?;
                let scale = if proportional {
                    target.size / self.size
                } else {
                    1.
                };
                let rotate = |v| {
                    (0..3).fold([0.; 3], |sum, i| {
                        add(sum, mul(target.axes[i], dot(v, self.axes[i])))
                    })
                };
                let map = |p| add(target.center, mul(rotate(sub(p, self.center)), scale));
                out.eye = map(camera.eye);
                out.target = map(camera.target);
                out.up = rotate(camera.up);
                out.near_mm *= scale;
                out.far_mm *= scale;
                if let Projection::Orthographic { vertical_span_mm } = &mut out.projection {
                    *vertical_span_mm *= scale;
                }
            }
            GroupMapping::Radial {
                center,
                axis,
                sectors,
            } => {
                if axis > 2 || !(2..=360).contains(&sectors) {
                    return Err(Error::Invalid("radial settings"));
                }
                let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
                let angle = |p| -> Result<f64> {
                    let v = sub(p, center);
                    if v[a].hypot(v[b]) < 1e-9 {
                        return Err(Error::Invalid(
                            "Radial needs mesh centers away from its axis",
                        ));
                    }
                    Ok(v[b].atan2(v[a]))
                };
                // Use the closest sector exactly once. An off-ring mesh is not
                // translated into place and receives a dab only if a ray hits it.
                let step = std::f64::consts::TAU / sectors as f64;
                let (s, c) = (((angle(target.center)? - angle(self.center)?) / step).round()
                    * step)
                    .sin_cos();
                let rotate = |mut p: Point3| {
                    (p[a], p[b]) = (c * p[a] - s * p[b], s * p[a] + c * p[b]);
                    p
                };
                out.eye = add(center, rotate(sub(camera.eye, center)));
                out.target = add(center, rotate(sub(camera.target, center)));
                out.up = rotate(camera.up);
            }
        }
        out.validate()?;
        Ok(out)
    }
}

impl Stroke {
    /// Pick the front member at every interpolated dab. Anchored brushes keep
    /// their first hit even after the pointer crosses a second object.
    pub fn free_sample(
        strokes: &mut [&mut Self],
        pos: [f64; 2],
        release: Option<bool>,
    ) -> Result<bool> {
        let first = strokes.first_mut().ok_or(Error::Missing("group stroke"))?;
        let samples = match release {
            None => vec![pos],
            Some(end) => first.sample_positions(pos, end),
        };
        let mut changed = false;
        for p in samples {
            let ray = strokes[0].camera.ray(p, strokes[0].viewport)?;
            let front = strokes
                .iter()
                .position(|stroke| stroke.grab.is_some())
                .or_else(|| {
                    strokes
                        .iter()
                        .enumerate()
                        .filter_map(|(i, stroke)| {
                            let (_, hit) = stroke.surface(ray)?;
                            Some((i, dot(sub(hit, ray.origin), ray.direction)))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|pair| pair.0)
                });
            for (i, stroke) in strokes.iter_mut().enumerate() {
                if Some(i) == front {
                    changed |= stroke.dab(p)?;
                } else {
                    stroke.previous_dab = p;
                }
            }
        }
        Ok(changed)
    }
}
