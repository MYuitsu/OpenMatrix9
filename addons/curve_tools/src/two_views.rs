// SPDX-License-Identifier: LGPL-2.1-or-later
//! Intersect the two extruded view curves at matching projected stations.
//! Store the axes with the result so changing the active viewport cannot swap
//! the upper and lower branches, including after an archive round trip.
use super::{CurveRef, Geo, Plane, Vec3, cross, dist, dot, norm, scale, sub, unit};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Projection {
    pub plane: Plane,
    pub top: usize,
}

fn extent(points: &[Vec3; 33], axis: Vec3) -> f64 {
    let (min, max) = points.iter()
        .map(|&point| dot(point, axis))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        });
    max - min
}

impl Projection {
    pub fn infer(
        curves: [&CurveRef; 2],
        active: &Plane,
        direction: Option<Vec3>,
    ) -> Result<Self, String> {
        let mut plane = active.clone();
        // All candidate axes use the same parameter stations. Evaluate the
        // two source curves once, including when the fallback plane wins.
        let stations = curves.map(|curve| std::array::from_fn(|i| curve.at(i as f64 / 32.)));
        // The standard ring views are XY / XZ. Use world height even if the
        // click which completed the selection was in Through Finger.
        let world = Plane::default();
        if direction.is_none() {
            let mut best = None;
            for (x, y) in [
                ([1., 0., 0.], [0., 1., 0.]),
                ([0., 1., 0.], [-1., 0., 0.]),
                ([0., 0., 1.], [1., 0., 0.]),
                (active.x, active.y),
            ] {
                let z = cross(x, y);
                for top in 0..2 {
                    let a = &stations[top];
                    let b = &stations[1 - top];
                    if extent(a, x).min(extent(b, x)) < 1e-8 {
                        continue;
                    }
                    let error = extent(a, z) + extent(b, y);
                    if best.as_ref().is_none_or(|(score, _)| error + 1e-8 < *score) {
                        best = Some((
                            error,
                            Self {
                                top,
                                plane: Plane {
                                    origin: [0.; 3],
                                    x,
                                    y,
                                },
                            },
                        ));
                    }
                }
            }
            if let Some((err, candidate)) = best
                && err < 1e-6
            {
                return Ok(candidate);
            }
        } else if let Some(v) = direction {
            let normal = active.normal();
            let y = cross(normal, v);
            if norm(y) < 1e-9 {
                return Err(
                    "Direction needs two different points in the construction plane".into(),
                );
            }
            plane.x = unit(cross(y, normal));
            plane.y = unit(y);
        }
        plane.origin = world.origin;
        let top =
            usize::from(extent(&stations[0], plane.normal()) > extent(&stations[1], plane.normal()));
        Ok(Self { plane, top })
    }

    pub fn build(&self, curves: [&CurveRef; 2], full: bool) -> Result<Vec<Geo>, String> {
        let p = &self.plane;
        if self.top > 1
            || !p
                .x
                .iter()
                .chain(&p.y)
                .chain(&p.origin)
                .all(|v| v.is_finite())
            || (norm(p.x) - 1.).abs() > 1e-8
            || (norm(p.y) - 1.).abs() > 1e-8
            || dot(p.x, p.y).abs() > 1e-8
        {
            return Err("Invalid projection axes".into());
        }
        let top = curves[self.top];
        let front = curves[1 - self.top];
        let (lo, hi, circle, fr) = match &front.exact {
            Some(Geo::Circle {
                center,
                x,
                y,
                radius,
            }) if dot(unit(cross(*x, *y)), p.y).abs() > 1. - 1e-10 => {
                let c = p.local(*center);
                (c[0] - radius, c[0] + radius, Some((c, *radius)), Vec::new())
            }
            _ => {
                let fr: Vec<_> = (0..=512)
                    .map(|i| p.local(front.at(i as f64 / 512.)))
                    .collect();
                let (lo, hi) = fr.iter().map(|q| q[0])
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| {
                        (a.min(x), b.max(x))
                    });
                (lo, hi, None, fr)
            }
        };
        if hi - lo < 1e-9 {
            return Err("Profile has no span along the projection axis".into());
        }
        let heights = |x: f64| -> Option<(f64, f64)> {
            if let Some((c, r)) = circle {
                let dz = (r * r - (x - c[0]).powi(2)).max(0.).sqrt();
                return Some((c[2] + dz, c[2] - dz));
            }
            let mut zs = fr.windows(2).filter_map(|w| {
                let (a, b) = (w[0], w[1]);
                let dx = b[0] - a[0];
                if dx.abs() < 1e-12 {
                    return None;
                }
                let t = (x - a[0]) / dx;
                (-1e-9..=1. + 1e-9)
                    .contains(&t)
                    .then(|| a[2] + (b[2] - a[2]) * t.clamp(0., 1.))
            });
            let first = zs.next()?;
            Some(zs.fold((first, first), |(h, l), z| (h.max(z), l.min(z))))
        };
        let local = |t: f64| p.local(top.at(t));
        let mut runs: Vec<Vec<Vec3>> = Vec::new();
        let mut run = Vec::new();
        let mut prev = local(0.);
        // Include both overlap boundaries even if neither is a sampled point.
        for i in 1..=200 {
            let t = i as f64 / 200.;
            let next = local(t);
            let x0 = prev[0];
            let x1 = next[0];
            let mut boundary = |x: f64| {
                let (mut a, mut b) = (t - 1. / 200., t);
                for _ in 0..35 {
                    let mid = (a + b) * 0.5;
                    if (local(mid)[0] < x) == (x1 > x0) {
                        a = mid;
                    } else {
                        b = mid;
                    }
                }
                let mut q = local((a + b) * 0.5);
                q[0] = x;
                run.push(q);
            };
            for x in if x1 > x0 { [lo, hi] } else { [hi, lo] } {
                if (x0 - x) * (x1 - x) < 0. {
                    boundary(x);
                }
            }
            if i == 1 && (lo..=hi).contains(&x0) {
                run.insert(0, prev);
            }
            if (lo..=hi).contains(&x1) {
                run.push(next);
            } else if !run.is_empty() {
                runs.push(std::mem::take(&mut run));
            }
            prev = next;
        }
        if !run.is_empty() {
            runs.push(run);
        }
        if top.closed
            && runs.len() > 1
            && dist(runs[0][0], *runs.last().unwrap().last().unwrap()) < 1e-8
        {
            let mut last = runs.pop().unwrap();
            last.pop();
            last.append(&mut runs[0]);
            runs[0] = last;
        }
        let mut result = Vec::new();
        for run in runs {
            let mut upper = Vec::new();
            let mut lower = Vec::new();
            for [x, y, _] in run {
                let (a, b) = heights(x).ok_or("Missing profile intersection")?;
                upper.push(p.at(x, y, a));
                lower.push(p.at(x, y, b));
            }
            if upper.len() < 2 {
                continue;
            }
            let closed =
                top.closed && upper.len() > 3 && dist(upper[0], *upper.last().unwrap()) < 1e-8;
            if closed {
                upper.pop();
                lower.pop();
            }
            let both = full && upper.iter().zip(&lower).any(|(&a, &b)| dist(a, b) > 1e-8);
            let fit =
                |pts: &[Vec3]| super::smooth(pts, closed).ok_or("Could not fit view intersection");
            result.push(fit(&upper)?);
            if both {
                result.push(fit(&lower)?);
            }
        }
        if result.is_empty() {
            return Err("The two views do not overlap along the projection axis".into());
        }
        Ok(result)
    }
}
