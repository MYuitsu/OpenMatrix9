// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskShape {
    #[default]
    Brush,
    Box,
    Lasso,
    Polyline,
    Line,
}

pub struct MaskRegion {
    pub shape: MaskShape,
    pub through: bool,
    pub path: Vec<[f64; 2]>,
}

impl MaskRegion {
    pub fn new(shape: MaskShape, through: bool, start: [f64; 2]) -> Self {
        Self {
            shape,
            through,
            path: vec![start],
        }
    }
    pub fn extend(&mut self, p: [f64; 2]) {
        let last = self.path.last_mut().expect("region starts at press");
        if matches!(self.shape, MaskShape::Lasso | MaskShape::Polyline) {
            if (p[0] - last[0]).hypot(p[1] - last[1]) >= 2. && self.path.len() < 4096 {
                self.path.push(p);
            }
        } else if self.path.len() > 1 {
            self.path[1] = p;
        } else {
            self.path.push(p);
        }
    }
    fn valid(&self) -> bool {
        let [a, b, ..] = self.path.as_slice() else {
            return false;
        };
        match self.shape {
            MaskShape::Brush => false,
            MaskShape::Box => (a[0] - b[0]).abs() >= 2. && (a[1] - b[1]).abs() >= 2.,
            MaskShape::Lasso | MaskShape::Polyline => self.path.len() >= 3,
            MaskShape::Line => (a[0] - b[0]).hypot(a[1] - b[1]) >= 3.,
        }
    }
    fn contains(&self, [x, y]: [f64; 2]) -> bool {
        let [a, b, ..] = self.path.as_slice() else {
            return false;
        };
        match self.shape {
            MaskShape::Brush => false,
            MaskShape::Box => {
                x >= a[0].min(b[0])
                    && x <= a[0].max(b[0])
                    && y >= a[1].min(b[1])
                    && y <= a[1].max(b[1])
            }
            MaskShape::Line => (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) <= 0.,
            MaskShape::Lasso | MaskShape::Polyline => {
                let mut inside = false;
                for (p, q) in self.path.iter().zip(self.path.iter().cycle().skip(1)) {
                    if (p[1] > y) != (q[1] > y)
                        && x < (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]) + p[0]
                    {
                        inside = !inside;
                    }
                }
                inside
            }
        }
    }
}

impl Stroke {
    /// Resolve every member before writing any mask. In Free mode all members
    /// share one camera, so a nearer member also occludes a farther one.
    pub fn mask_region(strokes: &mut [&mut Self], region: &MaskRegion, free: bool) -> Result<bool> {
        if !region.valid() {
            return Ok(false);
        }
        let mut selections = Vec::with_capacity(strokes.len());
        let bounds = if matches!(region.shape, MaskShape::Lasso | MaskShape::Polyline) {
            let mut low = region.path[0];
            let mut high = low;
            for point in &region.path {
                for axis in 0..2 {
                    low[axis] = low[axis].min(point[axis]);
                    high[axis] = high[axis].max(point[axis]);
                }
            }
            Some((low, high))
        } else {
            None
        };
        for s in strokes.iter() {
            if (s.brush != Brush::Mask && !s.paints_sets()) || s.dynamic.is_some() {
                return Err(Error::Invalid("region mask stroke"));
            }
            let projector = s.camera.projector(s.viewport)?;
            let mut selected = vec![false; s.world.len()];
            let [x, y] = s.viewport.origin;
            let [w, h] = s.viewport.size;
            for (i, &vertex) in s.world.iter().enumerate() {
                for frame in &s.frames {
                    let p = frame.point(vertex);
                    let Some(hit) = projector.project(p)? else {
                        continue;
                    };
                    let [u, v] = hit.screen;
                    if u < x
                        || v < y
                        || u > x + w
                        || v > y + h
                        || bounds.is_some_and(|(lo, hi)| {
                            u < lo[0] || v < lo[1] || u > hi[0] || v > hi[1]
                        })
                        || !region.contains(hit.screen)
                    {
                        continue;
                    }
                    if !region.through {
                        let ray = s.camera.visible_ray(hit.screen, s.viewport)?;
                        let depth = dot(sub(p, ray.origin), ray.direction);
                        let occludes = |other: &Stroke| {
                            other.surface(ray).is_some_and(|(_, q)| {
                                dot(sub(q, ray.origin), ray.direction)
                                    < depth - 1e-8 * depth.max(1.)
                            })
                        };
                        let hidden = if free {
                            strokes.iter().any(|other| occludes(other))
                        } else {
                            occludes(s)
                        };
                        if hidden {
                            continue;
                        }
                    }
                    selected[i] = true;
                    break;
                }
            }
            selections.push(selected);
        }
        let mut changed = false;
        for (s, selection) in strokes.iter_mut().zip(selections) {
            if s.paints_sets() {
                changed |= s.face_region(&selection)?;
                continue;
            }
            let target = if s.strength < 0. { 0 } else { 255 };
            let mask = Arc::make_mut(
                s.mask
                    .get_or_insert_with(|| Arc::new(vec![0; selection.len()])),
            );
            for (i, selected) in selection.into_iter().enumerate() {
                if selected && s.prepared.pinned.get(i) != Some(&true) && mask[i] != target {
                    mask[i] = target;
                    s.display_dirty.insert(i as u32);
                    changed = true;
                }
            }
        }
        Ok(changed)
    }
}
