// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

// Consecutive triangles in a tessellated CAD face generally have good locality.
// Group them without sorting, so building a cold index stays linear.
const BLOCK: usize = 32;

#[derive(Clone, Copy)]
struct Box3 {
    lo: Point3,
    hi: Point3,
}
impl Box3 {
    fn empty() -> Self {
        Self {
            lo: [f64::INFINITY; 3],
            hi: [f64::NEG_INFINITY; 3],
        }
    }
    fn add(&mut self, p: Point3) {
        for (axis, value) in p.into_iter().enumerate() {
            self.lo[axis] = self.lo[axis].min(value);
            self.hi[axis] = self.hi[axis].max(value);
        }
    }
    fn union(a: Self, b: Self) -> Self {
        Self {
            lo: std::array::from_fn(|i| a.lo[i].min(b.lo[i])),
            hi: std::array::from_fn(|i| a.hi[i].max(b.hi[i])),
        }
    }
    fn hit(self, ray: Ray, mut far: f64) -> bool {
        let mut near = 0.0_f64;
        for i in 0..3 {
            let slack = 1e-10 * (1.0 + self.lo[i].abs().max(self.hi[i].abs()));
            let (a, b) = (
                self.lo[i] - slack - ray.origin[i],
                self.hi[i] + slack - ray.origin[i],
            );
            if ray.direction[i] == 0. {
                if a > 0. || b < 0. {
                    return false;
                }
            } else {
                let (a, b) = (a / ray.direction[i], b / ray.direction[i]);
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far {
                    return false;
                }
            }
        }
        true
    }
}

#[derive(Clone)]
pub(super) struct BoundsTree {
    boxes: Vec<Box3>,
    leaves: usize,
    incident: Arc<VertexFans<usize>>,
}
impl BoundsTree {
    pub fn new(
        vertices: &[Point3],
        triangles: &[([u32; 3], u32)],
        incident: Arc<VertexFans<usize>>,
    ) -> Self {
        let leaves = triangles.len().div_ceil(BLOCK).next_power_of_two();
        let mut boxes = vec![Box3::empty(); 2 * leaves];
        for (i, (ids, _)) in triangles.iter().enumerate() {
            let leaf = leaves + i / BLOCK;
            for &id in ids {
                let id = id as usize;
                boxes[leaf].add(vertices[id]);
            }
        }
        for i in (1..leaves).rev() {
            boxes[i] = Box3::union(boxes[i * 2], boxes[i * 2 + 1]);
        }
        Self {
            boxes,
            leaves,
            incident,
        }
    }
    pub fn moved(&mut self, id: usize, p: Point3) {
        let mut previous = None;
        for &face in &self.incident[id] {
            let leaf = self.leaves + face / BLOCK;
            if previous == Some(leaf) {
                continue;
            }
            previous = Some(leaf);
            let mut i = leaf;
            while i > 0 {
                let b = &mut self.boxes[i];
                if (0..3).all(|k| p[k] >= b.lo[k] && p[k] <= b.hi[k]) {
                    break;
                }
                b.add(p);
                i /= 2;
            }
        }
    }
    pub fn surface(
        &self,
        ray: Ray,
        vertices: &[Point3],
        triangles: &[([u32; 3], u32)],
    ) -> Option<(usize, Point3)> {
        let mut stack = vec![1];
        let mut closest = None;
        let mut depth = f64::INFINITY;
        while let Some(i) = stack.pop() {
            if self.boxes[i].lo[0] > self.boxes[i].hi[0] || !self.boxes[i].hit(ray, depth) {
                continue;
            }
            if i < self.leaves {
                stack.extend([2 * i + 1, 2 * i]);
                continue;
            }
            let start = (i - self.leaves) * BLOCK;
            for (offset, (ids, _)) in triangles[start..(start + BLOCK).min(triangles.len())]
                .iter()
                .enumerate()
            {
                let [a, b, c] = ids.map(|v| vertices[v as usize]);
                if let Some(p) = triangle(ray, a, b, c) {
                    let t = dot(sub(p, ray.origin), ray.direction);
                    if t < depth {
                        depth = t;
                        closest = Some((start + offset, p));
                    }
                }
            }
        }
        closest
    }
}
