// SPDX-License-Identifier: LGPL-2.1-or-later
//! Planar construction outline used as the center of a Cluster Builder layout.
use super::*;
use i_overlay::mesh::float::{
    outline::offset::OutlineOffset,
    style::{LineJoin, OutlineStyle},
};

#[derive(Clone, Debug)]
pub struct ClusterBoundary {
    origin: Point3,
    axes: [Point3; 3],
    outline: Vec<[f64; 2]>,
    tolerance: f64,
}

impl ClusterBoundary {
    pub fn from_curve(curve: &Curve, tolerance: f64, limits: &Limits) -> Result<Self> {
        curve_ops::validate_ring_rail(curve, tolerance, limits)?;
        let mut points = Vec::new();
        for segment in curve_ops::explode_curve(curve, limits)? {
            let mut breaks = vec![0., 1.];
            if let Curve::Nurbs(n) = &segment {
                for &k in &n.knots {
                    if k > n.domain[0] && k < n.domain[1] {
                        let f = (k - n.domain[0]) / (n.domain[1] - n.domain[0]);
                        breaks.push(if n.reversed { 1. - f } else { f });
                    }
                }
                breaks.sort_by(f64::total_cmp);
                breaks.dedup();
            }
            let mut start = curve_ops::point_at(&segment, 0., limits)?;
            if points
                .last()
                .is_some_and(|last| norm(sub(*last, start)) > tolerance)
            {
                return Err(Error::Invalid("disconnected cluster construction curve"));
            }
            if points.is_empty() {
                points.push(start);
            }
            for pair in breaks.windows(2) {
                let end = curve_ops::point_at(&segment, pair[1], limits)?;
                sample_span(
                    &segment,
                    [pair[0], pair[1]],
                    [start, end],
                    tolerance * 0.25,
                    limits,
                    0,
                    &mut points,
                )?;
                start = end;
            }
        }
        // validate_ring_rail checks closure. Keep each vertex only once.
        points.pop();
        if points.len() < 3 {
            return Err(Error::Invalid("degenerate cluster construction curve"));
        }
        let normal = crate::slab::planar_hull_normal(&points, Some([0., 0., 1.]))?;
        Self::in_plane(&points, normal, tolerance)
    }

    /// Place the actual girdle of a noncircular center in document coordinates.
    pub(super) fn from_girdle(gem: &GemInstance) -> Result<Self> {
        let outline = crate::gem::girdle_outline(&gem.spec)?
            .into_iter()
            .map(|p| gem.placement.point(p))
            .collect::<Result<Vec<_>>>()?;
        let normal = crate::slab::planar_hull_normal(&outline, Some(gem.basis()[2]))?;
        // The source is faceted. Only the round offset joins need sampling.
        Self::in_plane(
            &outline,
            normal,
            gem.spec.width_mm.min(gem.spec.length_mm) * 1e-4,
        )
    }

    fn in_plane(points: &[Point3], normal: Point3, tolerance: f64) -> Result<Self> {
        let horizontal = if normal[0].abs() < 0.9999 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        let y = unit(cross(normal, horizontal), "cluster plane Y")?;
        let x = cross(y, normal);
        let origin = points[0];
        let mut outline: Vec<_> = points
            .iter()
            .map(|&p| {
                let d = sub(p, origin);
                [dot(d, x), dot(d, y)]
            })
            .collect();
        let area: f64 = outline
            .iter()
            .zip(outline.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
            .sum();
        if area.abs() < tolerance * tolerance {
            return Err(Error::Invalid("cluster boundary area"));
        }
        if area < 0. {
            outline.reverse();
        }
        Ok(Self {
            origin,
            axes: [x, y, normal],
            outline,
            tolerance,
        })
    }

    pub fn outline(&self) -> &[[f64; 2]] {
        &self.outline
    }

    pub fn layout(&self, params: &ClusterParams) -> Result<ClusterLayout> {
        params.validate()?;
        let mut accents = Vec::new();
        let mut earlier_sites = Vec::<[f64; 2]>::new();
        for ring in 0..params.rings {
            let offset = params.accent.length_mm * 0.5
                + params.xy_offset_mm
                + f64::from(ring) * params.ring_spacing_mm;
            // Round joins keep the same radial clearance when traversing a convex corner.
            let angle =
                (2. * (1. - (self.tolerance * 0.25 / offset).min(1.)).acos()).clamp(0.01, 0.2);
            let shapes = self
                .outline
                .outline(&OutlineStyle::new(offset).line_join(LineJoin::Round(angle)));
            let [shape] = shapes.as_slice() else {
                return Err(Error::Invalid("cluster offset must form a single ring"));
            };
            let [path] = shape.as_slice() else {
                return Err(Error::Invalid("cluster offset contains a hole"));
            };
            let path = RingPath::new(path, params.start)?;
            let diameter = params.accent.length_mm.max(params.accent.width_mm);
            let mut count = params
                .count
                .unwrap_or_else(|| (path.length / diameter).floor() as usize);
            if count > MAX_ACCENTS {
                return Err(Error::Budget("cluster accent count"));
            }
            let sites = loop {
                if count < 3 {
                    return Err(Error::Invalid("cluster does not fit a ring"));
                }
                let mut sites = Vec::with_capacity(count);
                for index in 0..count {
                    let (point, direction) = path.station(index as f64 / count as f64);
                    let intersects = |other: &[f64; 2]| {
                        (other[0] - point[0]).hypot(other[1] - point[1]) + 1e-6 < diameter
                    };
                    if earlier_sites.iter().any(intersects)
                        || sites.iter().any(|(other, _)| intersects(other))
                    {
                        break;
                    }
                    sites.push((point, direction));
                }
                if sites.len() == count {
                    break sites;
                }
                if params.count.is_some() {
                    return Err(Error::Invalid("cluster accent count overlaps"));
                }
                count -= 1;
            };
            if accents.len() + count > MAX_ACCENTS {
                return Err(Error::Budget("cluster accent count"));
            }
            let (sin, cos) = params.degree_deg.to_radians().sin_cos();
            for (point, direction) in sites {
                earlier_sites.push(point);
                let p = map_local(
                    self.origin,
                    self.axes,
                    [point[0], point[1], -params.z_offset_mm],
                );
                let tangent = add(
                    mul(self.axes[0], direction[0]),
                    mul(self.axes[1], direction[1]),
                );
                let outward = cross(tangent, self.axes[2]);
                let up = add(mul(self.axes[2], cos), mul(outward, sin));
                let (x, y, z) = frame_from(up, tangent)?;
                accents.push(GemInstance {
                    spec: params.accent.clone(),
                    placement: frame_transform(p, x, y, z)?,
                    label: format!("Cluster {}", params.accent.shape.label()),
                });
            }
        }
        // A freeform boundary has no single radius.
        Ok(ClusterLayout {
            params: params.clone(),
            accents,
            ring_radii_mm: Vec::new(),
        })
    }
}

fn sample_span(
    curve: &Curve,
    range: [f64; 2],
    ends: [Point3; 2],
    tolerance: f64,
    limits: &Limits,
    depth: usize,
    points: &mut Vec<Point3>,
) -> Result<()> {
    if depth > 20 || points.len() >= 4096 || points.len() as u64 >= limits.max_points {
        return Err(Error::Budget("cluster curve sampling"));
    }
    let [lo, hi] = range;
    let [a, b] = ends;
    let chord = sub(b, a);
    let mut split = None;
    for f in [0.5, 0.25, 0.75] {
        let t = lo + f * (hi - lo);
        let point = curve_ops::point_at(curve, t, limits)?;
        let s = if dot(chord, chord) > 0. {
            (dot(sub(point, a), chord) / dot(chord, chord)).clamp(0., 1.)
        } else {
            0.
        };
        if norm(sub(point, add(a, mul(chord, s)))) > tolerance {
            split = Some((t, point));
            break;
        }
    }
    if let Some((t, p)) = split {
        sample_span(curve, [lo, t], [a, p], tolerance, limits, depth + 1, points)?;
        sample_span(curve, [t, hi], [p, b], tolerance, limits, depth + 1, points)?;
    } else {
        points.push(b);
    }
    Ok(())
}

struct RingPath<'a> {
    points: &'a [[f64; 2]],
    distances: Vec<f64>,
    length: f64,
    start: f64,
}

impl<'a> RingPath<'a> {
    fn new(points: &'a [[f64; 2]], start: ClusterStart) -> Result<Self> {
        if points.len() < 3 {
            return Err(Error::Invalid("cluster offset collapsed"));
        }
        let (axis, sign) = match start {
            ClusterStart::Bottom => (1, -1.),
            ClusterStart::Top => (1, 1.),
            ClusterStart::Left => (0, -1.),
            ClusterStart::Right => (0, 1.),
        };
        let side = 1 - axis;
        let low = points.iter().map(|p| p[side]).fold(f64::INFINITY, f64::min);
        let high = points
            .iter()
            .map(|p| p[side])
            .fold(f64::NEG_INFINITY, f64::max);
        let middle = (low + high) * 0.5;
        let mut distances = vec![0.];
        let mut length = 0.;
        let mut crossing = None;
        for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
            let segment = (a[0] - b[0]).hypot(a[1] - b[1]);
            if segment <= 0. {
                return Err(Error::Invalid("degenerate cluster offset segment"));
            }
            if (a[side] <= middle) != (b[side] <= middle) {
                let f = (middle - a[side]) / (b[side] - a[side]);
                let rank = sign * (a[axis] + f * (b[axis] - a[axis]));
                if crossing.is_none_or(|(best, _)| rank > best) {
                    crossing = Some((rank, length + f * segment));
                }
            }
            length += segment;
            distances.push(length);
        }
        let (_, start) = crossing.ok_or(Error::Invalid("cluster start"))?;
        Ok(Self {
            points,
            distances,
            length,
            start,
        })
    }

    fn station(&self, fraction: f64) -> ([f64; 2], [f64; 2]) {
        let distance = (self.start + fraction * self.length).rem_euclid(self.length);
        let i = self
            .distances
            .partition_point(|d| *d <= distance)
            .saturating_sub(1)
            .min(self.points.len() - 1);
        let a = self.points[i];
        let b = self.points[(i + 1) % self.points.len()];
        let len = self.distances[i + 1] - self.distances[i];
        let tangent = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        (
            std::array::from_fn(|axis| a[axis] + (distance - self.distances[i]) * tangent[axis]),
            tangent,
        )
    }
}
