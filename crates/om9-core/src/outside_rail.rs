// SPDX-License-Identifier: LGPL-2.1-or-later
//! Shared construction for the Matrix Outside Ring Rail preview and History replay.
use crate::{
    Error, Result,
    budget::Limits,
    geometry::{Curve, NurbsCurve, Point3},
    ring_rail_shape::RailShape,
};
use std::f64::consts::{PI, TAU};

/// Multi-purpose outside ring rail contour keys.
pub const OUTSIDE_RAIL_SHAPES: &[&str] = &[
    "smooth",
    "cathedral",
    "euro_shank",
    "square",
    "peaked",
    "oval",
    "bypass_taper",
];

/// The default smooth outside rail: radial thickness from the finger `top`, `side`, and `bottom`.
pub fn outside_rail_points(r: f64, top: f64, side: f64, bottom: f64, n: usize) -> Vec<Point3> {
    (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            let c = t.cos();
            let th = if c >= 0.0 {
                side + (top - side) * c * c
            } else {
                side + (bottom - side) * c * c
            };
            [t.sin() * (r + th), 0., t.cos() * (r + th)]
        })
        .collect()
}

/// Outside rail contour with selectable profile shape and Matrix `Lock` handle isolation.
pub fn outside_rail_shape_points(
    shape: &str,
    r: f64,
    top: f64,
    side: f64,
    bottom: f64,
    lock: bool,
    n: usize,
) -> Vec<Point3> {
    if shape == "smooth" && lock {
        return outside_rail_points(r, top, side, bottom, n);
    }
    // When Lock is OFF, top/bottom gently skew side thickness (per Matrix manual p.140).
    let eff_side = if lock {
        side
    } else {
        side * 0.76 + (top + bottom) * 0.12
    };
    (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            let c = t.cos();
            let s = t.sin();
            let base_th = if c >= 0.0 {
                eff_side + (top - eff_side) * c * c
            } else {
                eff_side + (bottom - eff_side) * c * c
            };
            let th = match shape {
                "cathedral" => {
                    if c >= 0.0 {
                        let lift = (PI * c).sin().max(0.0) * (top - eff_side).max(0.0) * 0.35;
                        eff_side + (top - eff_side) * c.powf(1.4) + lift
                    } else {
                        base_th
                    }
                }
                "euro_shank" => {
                    if c < 0.0 {
                        // A subquadratic lobe creates a local dip at all three
                        // lower handles. Bound the quadratic lift so the X and Z
                        // extrema stay at those handles even on smaller sizes.
                        let slope = bottom - eff_side;
                        let side_limit = (r + eff_side - 2.0 * slope) / 8.0;
                        let bottom_limit = (r + bottom + 2.0 * slope) / 8.0;
                        let lift = (bottom * 0.55).min(0.95 * side_limit.min(bottom_limit).max(0.0));
                        base_th + lift * (2.0 * c * s).powi(2)
                    } else {
                        base_th
                    }
                }
                "square" => {
                    let p = (c.abs().powf(3.2) + s.abs().powf(3.2)).powf(-1.0 / 3.2);
                    let scaled_r = r * p
                        + if c >= 0.0 {
                            top * c * c
                        } else {
                            bottom * c * c
                        }
                        + eff_side * s * s;
                    return [s * scaled_r, 0., c * scaled_r];
                }
                "peaked" => {
                    if c >= 0.0 {
                        eff_side + (top - eff_side) * c.powf(3.0)
                    } else {
                        base_th
                    }
                }
                // Shape terms vanish at the four dimension stations.
                "oval" => base_th * (1. - 0.12 * (2. * s * c).powi(2)),
                "bypass_taper" => base_th * (1. + 0.22 * s * (2. * s * c).powi(2)),
                _ => base_th,
            };
            [s * (r + th.max(0.1)), 0., c * (r + th.max(0.1))]
        })
        .collect()
}

/// The same physical dimensions drive preview, handles and replay. Rail axes
/// are the twelve and three o'clock directions, in document coordinates.
#[derive(Clone, Copy)]
pub struct Outside<'a> {
    pub shape: &'a str,
    pub top: f64,
    pub side: f64,
    pub bottom: f64,
    pub lock: bool,
    pub custom: Option<&'a RailShape>,
}

pub struct Contour {
    pub curve: NurbsCurve,
    pub handles: [(Point3, Point3); 4],
}

// A library profile is a radial template around F4. Reject folds and open
// outlines instead of silently picking one of several intersections.
fn radial(points: &[Point3], angle: f64) -> Result<f64> {
    let (s, c) = angle.sin_cos();
    let mut hit = None;
    for pair in points.windows(2) {
        let projection = |p: Point3| p[0] * c - p[2] * s;
        let (a, b) = (projection(pair[0]), projection(pair[1]));
        if (a > 0.) == (b > 0.) {
            continue;
        }
        let t = a / (a - b);
        let at = |j: usize| pair[0][j] * (1. - t) + pair[1][j] * t;
        let r = at(0) * s + at(2) * c;
        if r > 1e-8 && hit.replace(r).is_some() {
            return Err(Error::Invalid(
                "outside profile must have one radius in each direction",
            ));
        }
    }
    hit.ok_or(Error::Invalid("outside profile must surround its center"))
}

const COUNT: usize = 64;

impl Outside<'_> {
    pub fn build(&self, rail: &Curve, limits: &Limits) -> Result<Contour> {
        if !OUTSIDE_RAIL_SHAPES.contains(&self.shape)
            || [self.top, self.side, self.bottom]
                .iter()
                .any(|v| !v.is_finite() || *v <= 0.)
        {
            return Err(Error::Invalid("outside rail parameters"));
        }
        let mut radii = [0.; COUNT];
        let (center, up, right) = match rail {
            Curve::Circle {
                center,
                x,
                y,
                radius,
                domain,
                angle_domain,
            } => {
                let span = angle_domain.unwrap_or(*domain);
                if (span[1] - span[0] - TAU).abs() > 1e-8 {
                    return Err(Error::Invalid("expected full ring rail"));
                }
                radii.fill(*radius);
                (*center, *x, *y)
            }
            _ => {
                crate::curve_ops::validate_ring_rail(rail, 1e-6, limits)?;
                let mut pts = crate::surface_kernel::sample_curve(rail, 513, limits)?;
                let center: Point3 = std::array::from_fn(|j| {
                    let (lo, hi) = pts
                        .iter()
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                            (a.min(p[j]), b.max(p[j]))
                        });
                    (lo + hi) * 0.5
                });
                for p in &mut pts {
                    for j in 0..3 {
                        p[j] -= center[j];
                    }
                    if p[1].abs() > 1e-6 {
                        return Err(Error::Unsupported("custom ring rail outside Front plane"));
                    }
                }
                for (i, r) in radii.iter_mut().enumerate() {
                    *r = radial(&pts, TAU * i as f64 / COUNT as f64)?;
                }
                (center, [0., 0., 1.], [1., 0., 0.])
            }
        };
        let radius = radii[0];
        let shape = if self.custom.is_some() {
            "smooth"
        } else {
            self.shape
        };
        let local = outside_rail_shape_points(
            shape,
            radius,
            self.top,
            self.side,
            self.bottom,
            self.lock,
            COUNT,
        );
        let mut profile = [1.; COUNT];
        if let Some(shape) = self.custom {
            let pts = crate::surface_kernel::sample_curve(shape.curve(), 513, limits)?;
            for (i, r) in profile.iter_mut().enumerate() {
                *r = radial(&pts, TAU * i as f64 / COUNT as f64)?;
            }
        }
        let mut handles = [([0.; 3], [0.; 3]); 4];
        let mut stations = [[0.; 3]; COUNT];
        for (i, p) in local.iter().enumerate() {
            let quadrant = i / (COUNT / 4);
            let t = TAU * i as f64 / COUNT as f64;
            let (s, c) = t.sin_cos();
            let dir: Point3 = std::array::from_fn(|j| up[j] * c + right[j] * s);
            let blend = (t - quadrant as f64 * PI / 2.).sin().powi(2);
            let ref_r = profile[quadrant * COUNT / 4] * (1. - blend)
                + profile[((quadrant + 1) % 4) * COUNT / 4] * blend;
            let target = (p[0].hypot(p[2]) + radii[i] - radius) * profile[i] / ref_r;
            if target <= radii[i] {
                return Err(Error::Invalid("outside profile crosses finger rail"));
            }
            stations[i] = std::array::from_fn(|j| center[j] + dir[j] * target);
            if i % (COUNT / 4) == 0 {
                handles[quadrant] = (stations[i], dir);
            }
        }
        // Four clamped cubic spans of interpolation, with a common tangent
        // at each dimension station. No solve crosses the Lock boundary.
        let mut poles = vec![stations[0]];
        let mut knots = vec![0.; 4];
        const N: usize = COUNT / 4;
        for q in 0..4 {
            let start = q * N;
            let mut segment = vec![[0.; 3]; N + 3];
            for (k, sign, idx) in [(q, 1., 0), ((q + 1) % 4, -1., N + 2)] {
                let (pt, _) = handles[k];
                let dir = handles[(k + 1) % 4].1;
                let r = (0..3)
                    .map(|j| (pt[j] - center[j]).powi(2))
                    .sum::<f64>()
                    .sqrt();
                segment[idx] = pt;
                segment[if idx == 0 { 1 } else { N + 1 }] =
                    std::array::from_fn(|j| pt[j] + sign * dir[j] * r * TAU / (3. * COUNT as f64));
            }
            // Solve the tridiagonal cubic interpolation system. Near the two
            // clamps the weights are 1/4, 7/12, 1/6 (and mirrored).
            let mut upper = [0.; N + 1];
            for k in 1..N {
                let a = if k == 1 { 0.25 } else { 1. / 6. };
                let b = if k == N - 1 { 0.25 } else { 1. / 6. };
                let diag = 1. - a - b - a * upper[k - 1];
                upper[k] = b / diag;
                segment[k + 1] =
                    std::array::from_fn(|j| (stations[start + k][j] - a * segment[k][j]) / diag);
            }
            for k in (1..N).rev() {
                for j in 0..3 {
                    segment[k + 1][j] -= upper[k] * segment[k + 2][j];
                }
            }
            poles.extend_from_slice(&segment[1..]);
            knots.extend((1..N).map(|k| (start + k) as f64));
            knots.extend([((q + 1) * N) as f64; 3]);
        }
        knots.push(COUNT as f64);
        let curve = NurbsCurve {
            degree: 3,
            weights: vec![1.; poles.len()],
            poles,
            knots,
            domain: [0., COUNT as f64],
            periodic: false,
            reversed: false,
            seam: None,
        };
        curve.validate(limits)?;
        Ok(Contour { curve, handles })
    }
}
