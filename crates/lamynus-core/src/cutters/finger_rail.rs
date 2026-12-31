// SPDX-License-Identifier: LGPL-2.1-or-later
//! Cut to Finger Rail (`gvCutRingRail` / `OthersCuttoFingerRail`, manual book 2 p. 288).
//!
//! Extrudes the Ring Rail along its normal into a closed watertight finger cylinder (or prism for
//! non-circular custom rails) and subtracts it from selected metal bodies via Boolean Difference.
use crate::{
    Error, Result,
    cutters::{MIN_CUTTER_MM, Ring, loft, solid, volume_mm3},
    geometry::{Mesh, Point3, Transform},
    mesh_csg::{BooleanOp, CsgOptions, mesh_boolean},
    settings::{add, cross, dot, mul, norm, unit},
};

/// Parameters for `OthersCuttoFingerRail` (`gvCutRingRail`).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FingerRailCutterParams {
    /// Length of the extruded finger cylinder perpendicular to the rail plane, mm.
    pub extrude_length_mm: f64,
    /// Optional radial clearance added to the rail radius, mm (0 = exact rail).
    pub clearance_mm: f64,
    /// Keep the finger cylinder cutter in the document after cutting.
    pub keep_cutter: bool,
    /// Circumferential segments for circular rails.
    pub segments: usize,
}

impl Default for FingerRailCutterParams {
    fn default() -> Self {
        Self {
            extrude_length_mm: 30.0,
            clearance_mm: 0.0,
            keep_cutter: false,
            segments: 64,
        }
    }
}

impl FingerRailCutterParams {
    pub fn validate(&self) -> Result<()> {
        if !self.extrude_length_mm.is_finite() || !(1.0..=200.0).contains(&self.extrude_length_mm)
        {
            return Err(Error::Invalid("finger rail cutter length"));
        }
        if !self.clearance_mm.is_finite() || !(-2.0..=5.0).contains(&self.clearance_mm) {
            return Err(Error::Invalid("finger rail cutter clearance"));
        }
        if !(12..=256).contains(&self.segments) {
            return Err(Error::Invalid("finger rail cutter segments"));
        }
        Ok(())
    }
}

/// Result of subtracting the finger cylinder from one or more metal targets.
#[derive(Debug, Clone, PartialEq)]
pub struct FingerRailCutResult {
    pub results: Vec<Mesh>,
    pub removed_mm3: Vec<f64>,
    pub total_removed_mm3: f64,
    pub cylinder_volume_mm3: f64,
    pub summary: String,
}

/// Build an orthonormal transform whose local Z lies along `normal`, local X along `x_axis`.
fn frame_transform(center: Point3, normal: Point3, x_axis: Point3) -> Result<Transform> {
    let w = unit(normal)?;
    let proj = crate::settings::sub(x_axis, mul(w, dot(x_axis, w)));
    let u = if norm(proj) > 1.0e-9 {
        unit(proj)?
    } else {
        let fallback = if w[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        unit(cross(fallback, w))?
    };
    let v = unit(cross(w, u))?;
    Ok(Transform([
        [u[0], v[0], w[0], center[0]],
        [u[1], v[1], w[1], center[1]],
        [u[2], v[2], w[2], center[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]))
}

/// Build a closed watertight cylinder from a circular Ring Rail.
pub fn build_finger_cylinder_from_circle(
    center: Point3,
    normal: Point3,
    x_axis: Point3,
    radius_mm: f64,
    params: &FingerRailCutterParams,
) -> Result<Mesh> {
    params.validate()?;
    if !radius_mm.is_finite() || radius_mm <= 0.0 {
        return Err(Error::Invalid("finger rail radius"));
    }
    let radius = radius_mm + params.clearance_mm;
    if radius < MIN_CUTTER_MM {
        return Err(Error::Invalid("finger rail radius"));
    }
    let half = params.extrude_length_mm * 0.5;
    let rings = [Ring::round(-half, radius), Ring::round(half, radius)];
    let local = loft(&rings, params.segments)?;
    let placement = frame_transform(center, normal, x_axis)?;
    crate::cutters::place(&local, &placement)
}

/// Extrude any closed planar Ring Rail polyline along `normal` into a watertight solid.
pub fn build_finger_cylinder_from_curve(
    points: &[Point3],
    normal: Point3,
    params: &FingerRailCutterParams,
) -> Result<Mesh> {
    params.validate()?;
    if points.len() < 3 {
        return Err(Error::Invalid("finger rail curve"));
    }
    let w = unit(normal)?;
    let mut ring = points.to_vec();
    if ring.len() > 3 {
        let first = ring[0];
        let last = ring[ring.len() - 1];
        if norm(crate::settings::sub(first, last)) < 1.0e-6 {
            ring.pop();
        }
    }
    if ring.len() < 3 {
        return Err(Error::Invalid("finger rail curve"));
    }
    let n = ring.len();
    let centroid = mul(
        ring.iter().fold([0.0; 3], |acc, &p| add(acc, p)),
        1.0 / n as f64,
    );
    if params.clearance_mm.abs() > 1.0e-9 {
        for p in &mut ring {
            let radial = crate::settings::sub(*p, centroid);
            let r = norm(radial);
            if r > 1.0e-9 {
                let scale = ((r + params.clearance_mm) / r).max(0.05);
                *p = add(centroid, mul(radial, scale));
            }
        }
    }
    let half = params.extrude_length_mm * 0.5;
    let mut vertices = Vec::with_capacity(n * 2 + 2);
    for &p in &ring {
        vertices.push(add(p, mul(w, -half)));
    }
    for &p in &ring {
        vertices.push(add(p, mul(w, half)));
    }
    let bot_center = vertices.len() as u32;
    vertices.push(add(centroid, mul(w, -half)));
    let top_center = vertices.len() as u32;
    vertices.push(add(centroid, mul(w, half)));

    let mut faces = Vec::with_capacity(n * 3);
    for i in 0..n {
        let next = (i + 1) % n;
        let b0 = i as u32;
        let b1 = next as u32;
        let t0 = (n + i) as u32;
        let t1 = (n + next) as u32;
        faces.push(vec![b0, b1, t1, t0]);
        faces.push(vec![bot_center, b1, b0]);
        faces.push(vec![top_center, t0, t1]);
    }
    solid(vertices, faces)
}

/// Subtract `cylinder` from every target mesh and validate watertight closed solids.
pub fn cut_targets_with_cylinder(
    targets: &[Mesh],
    cylinder: &Mesh,
    keep_cutter: bool,
    options: CsgOptions,
) -> Result<FingerRailCutResult> {
    if targets.is_empty() {
        return Err(Error::Missing("finger rail targets"));
    }
    let solid_cutter = crate::settings::triangulate_mesh(cylinder)?;
    let cyl_vol = volume_mm3(&solid_cutter)?;
    let mut results = Vec::with_capacity(targets.len());
    let mut removed_mm3 = Vec::with_capacity(targets.len());
    for target in targets {
        let solid_target = crate::settings::triangulate_mesh(target)?;
        let before_vol = volume_mm3(&solid_target)?;
        let (next, report) = mesh_boolean(&solid_target, &solid_cutter, BooleanOp::Difference, options)?;
        if next.faces.is_empty() || report.output_triangles == 0 {
            return Err(Error::Invalid("finger rail boolean result"));
        }
        let after_vol = volume_mm3(&next)?;
        let removed = (before_vol - after_vol).max(0.0);
        if removed <= 1.0e-9 {
            return Err(Error::Invalid("finger rail cutter missed target"));
        }
        results.push(next);
        removed_mm3.push(removed);
    }
    let total_removed_mm3: f64 = removed_mm3.iter().sum();
    let summary = format!(
        "Cut to Finger Rail: {} body{} cut · {:.3} mm³ removed · cutter {}",
        results.len(),
        if results.len() == 1 { "" } else { "ies" },
        total_removed_mm3,
        if keep_cutter { "kept" } else { "removed" }
    );
    Ok(FingerRailCutResult {
        results,
        removed_mm3,
        total_removed_mm3,
        cylinder_volume_mm3: cyl_vol,
        summary,
    })
}
