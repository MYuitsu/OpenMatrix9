// SPDX-License-Identifier: LGPL-2.1-or-later
//! Boolean Builder (`BuilderBooleanBuilder`, manual book 2 pp. 290–292 + `LAMYNUS-L3-04-18-006`).
//!
//! Performs Boolean Difference, Union, and Intersection with watertight solid validation,
//! `Keep Cutter`, `One by One` (leaving failed cutters behind for inspection), `Force Boolean`
//! (automatic micro-scale/offset retries), and `Auto Scale` / `Auto Move` coplanar fixes.
use crate::{
    Error, Result,
    cutters::volume_mm3,
    geometry::Mesh,
    mesh_csg::{BooleanOp, CsgOptions, mesh_boolean},
    settings::{inspect_solid, triangulate_mesh},
};

/// The three Boolean Builder operations (manual p. 290).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BooleanBuilderOp {
    #[default]
    Difference,
    Union,
    Intersection,
}

impl BooleanBuilderOp {
    pub const ALL: [Self; 3] = [Self::Difference, Self::Union, Self::Intersection];

    pub fn label(self) -> &'static str {
        match self {
            Self::Difference => "Difference",
            Self::Union => "Union",
            Self::Intersection => "Intersection",
        }
    }

    pub fn from_tag(tag: &str) -> Result<Self> {
        match tag.trim().to_ascii_lowercase().as_str() {
            "difference" | "diff" | "subtract" | "cut" => Ok(Self::Difference),
            "union" | "join" | "add" => Ok(Self::Union),
            "intersection" | "intersect" => Ok(Self::Intersection),
            _ => Err(Error::Invalid("boolean builder operation")),
        }
    }

    pub fn to_csg(self) -> BooleanOp {
        match self {
            Self::Difference => BooleanOp::Difference,
            Self::Union => BooleanOp::Union,
            Self::Intersection => BooleanOp::Intersection,
        }
    }
}

/// Coplanar troubleshooting adjustment for Object 1 or Object 2 (manual p. 292).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutoAdjust {
    pub scale_enabled: bool,
    pub scale_factor: f64,
    pub move_enabled: bool,
    pub move_mm: [f64; 3],
}

impl Default for AutoAdjust {
    fn default() -> Self {
        Self {
            scale_enabled: false,
            scale_factor: 1.001,
            move_enabled: false,
            move_mm: [0.0; 3],
        }
    }
}

impl AutoAdjust {
    pub fn validate(&self) -> Result<()> {
        if !self.scale_factor.is_finite() || !(0.5..=2.0).contains(&self.scale_factor) {
            return Err(Error::Invalid("boolean auto scale"));
        }
        if self.move_mm.iter().any(|v| !v.is_finite()) {
            return Err(Error::Invalid("boolean auto move"));
        }
        Ok(())
    }
}

/// Full Boolean Builder parameters (manual pp. 290–292).
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct BooleanBuilderParams {
    pub op: BooleanBuilderOp,
    pub keep_cutter: bool,
    pub one_by_one: bool,
    pub force_boolean: bool,
    pub auto_obj1: AutoAdjust,
    pub auto_obj2: AutoAdjust,
}

impl BooleanBuilderParams {
    pub fn validate(&self) -> Result<()> {
        self.auto_obj1.validate()?;
        self.auto_obj2.validate()?;
        Ok(())
    }
}

/// Watertight solid check report shown as green checkmark or red diagnostic in the builder.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidCheckReport {
    pub label: String,
    pub watertight: bool,
    pub volume_mm3: f64,
    pub triangles: usize,
    pub diagnostic: String,
}

/// Inspect a mesh for Boolean Builder readiness (watertight manifold closed solid).
pub fn check_solid(label: &str, mesh: &Mesh) -> SolidCheckReport {
    let tri = match triangulate_mesh(mesh) {
        Ok(m) => m,
        Err(err) => {
            return SolidCheckReport {
                label: label.to_owned(),
                watertight: false,
                volume_mm3: 0.0,
                triangles: mesh.faces.len(),
                diagnostic: err.to_string(),
            };
        }
    };
    match inspect_solid(&tri) {
        Ok(report) => SolidCheckReport {
            label: label.to_owned(),
            watertight: report.closed,
            volume_mm3: report.volume_mm3,
            triangles: tri.faces.len(),
            diagnostic: if report.closed {
                format!("Watertight solid ({:.2} mm³)", report.volume_mm3)
            } else {
                "Open mesh (naked edges)".to_owned()
            },
        },
        Err(err) => SolidCheckReport {
            label: label.to_owned(),
            watertight: false,
            volume_mm3: 0.0,
            triangles: tri.faces.len(),
            diagnostic: err.to_string(),
        },
    }
}

/// Scale around the vertex centroid and/or translate a mesh for coplanar troubleshooting.
pub fn apply_auto_adjust(mesh: &Mesh, adjust: &AutoAdjust) -> Result<Mesh> {
    adjust.validate()?;
    if !adjust.scale_enabled && !adjust.move_enabled {
        return Ok(mesh.clone());
    }
    if mesh.vertices.is_empty() {
        return Err(Error::Invalid("empty mesh"));
    }
    let n = mesh.vertices.len() as f64;
    let centroid = [
        mesh.vertices.iter().map(|v| v[0]).sum::<f64>() / n,
        mesh.vertices.iter().map(|v| v[1]).sum::<f64>() / n,
        mesh.vertices.iter().map(|v| v[2]).sum::<f64>() / n,
    ];
    let s = if adjust.scale_enabled {
        adjust.scale_factor
    } else {
        1.0
    };
    let d = if adjust.move_enabled {
        adjust.move_mm
    } else {
        [0.0; 3]
    };
    let vertices = mesh
        .vertices
        .iter()
        .map(|v| {
            [
                centroid[0] + (v[0] - centroid[0]) * s + d[0],
                centroid[1] + (v[1] - centroid[1]) * s + d[1],
                centroid[2] + (v[2] - centroid[2]) * s + d[2],
            ]
        })
        .collect();
    Ok(Mesh {
        vertices,
        faces: mesh.faces.clone(),
        normals: Vec::new(),
        colors: mesh.colors.clone(),
        corner_uvs: mesh.corner_uvs.clone(),
    })
}

/// Output of executing Boolean Builder.
#[derive(Debug, Clone, PartialEq)]
pub struct BooleanBuilderResult {
    pub results: Vec<Mesh>,
    pub output_checks: Vec<SolidCheckReport>,
    pub succeeded_cutter_indices: Vec<usize>,
    pub failed_cutters: Vec<(usize, String)>,
    pub total_volume_mm3: f64,
    pub summary: String,
}

fn try_boolean(a: &Mesh, b: &Mesh, op: BooleanOp, options: CsgOptions) -> Result<Mesh> {
    let (res, report) = mesh_boolean(a, b, op, options)?;
    if res.faces.is_empty() || report.output_triangles == 0 {
        return Err(Error::Invalid("boolean result empty"));
    }
    Ok(res)
}

/// Run Boolean Builder over `objects` (Object 1) and `cutters` (Object 2).
pub fn execute(
    objects: &[(String, Mesh)],
    cutters: &[(String, Mesh)],
    params: &BooleanBuilderParams,
    options: CsgOptions,
) -> Result<BooleanBuilderResult> {
    params.validate()?;
    if objects.is_empty() {
        return Err(Error::Missing("boolean builder objects"));
    }
    if cutters.is_empty() {
        return Err(Error::Missing("boolean builder cutters"));
    }
    let mut prepared_objs = Vec::with_capacity(objects.len());
    for (label, mesh) in objects {
        let tri = triangulate_mesh(mesh)?;
        inspect_solid(&tri).map_err(|_| Error::Invalid("boolean builder non-watertight object"))?;
        prepared_objs.push((label.clone(), apply_auto_adjust(&tri, &params.auto_obj1)?));
    }
    let mut prepared_cutters = Vec::with_capacity(cutters.len());
    for (label, mesh) in cutters {
        let tri = triangulate_mesh(mesh)?;
        inspect_solid(&tri).map_err(|_| Error::Invalid("boolean builder non-watertight cutter"))?;
        prepared_cutters.push((label.clone(), apply_auto_adjust(&tri, &params.auto_obj2)?));
    }

    let op = params.op.to_csg();
    let mut results = Vec::with_capacity(prepared_objs.len());
    let mut succeeded = vec![false; prepared_cutters.len()];
    let mut failed_cutters: Vec<(usize, String)> = Vec::new();

    if params.one_by_one {
        for (_, obj_mesh) in &prepared_objs {
            let mut current = obj_mesh.clone();
            for (idx, (c_label, c_mesh)) in prepared_cutters.iter().enumerate() {
                match try_boolean(&current, c_mesh, op, options) {
                    Ok(next) => {
                        current = next;
                        succeeded[idx] = true;
                    }
                    Err(err) if params.force_boolean => {
                        let retries = [
                            AutoAdjust {
                                scale_enabled: true,
                                scale_factor: 1.0005,
                                move_enabled: true,
                                move_mm: [1.0e-4, 1.3e-4, -1.1e-4],
                            },
                            AutoAdjust {
                                scale_enabled: true,
                                scale_factor: 1.001,
                                move_enabled: true,
                                move_mm: [-1.7e-4, 1.1e-4, 1.5e-4],
                            },
                            AutoAdjust {
                                scale_enabled: true,
                                scale_factor: 0.999,
                                move_enabled: true,
                                move_mm: [2.1e-4, -1.9e-4, 1.2e-4],
                            },
                        ];
                        let mut recovered = None;
                        for retry in retries {
                            if let Ok(nudged) = apply_auto_adjust(c_mesh, &retry)
                                && let Ok(next) = try_boolean(&current, &nudged, op, options)
                            {
                                recovered = Some(next);
                                break;
                            }
                        }
                        if let Some(next) = recovered {
                            current = next;
                            succeeded[idx] = true;
                        } else if !failed_cutters.iter().any(|(i, _)| *i == idx) {
                            failed_cutters.push((idx, format!("{c_label}: {err}")));
                        }
                    }
                    Err(err) => {
                        if !failed_cutters.iter().any(|(i, _)| *i == idx) {
                            failed_cutters.push((idx, format!("{c_label}: {err}")));
                        }
                    }
                }
            }
            results.push(current);
        }
    } else {
        for (_, obj_mesh) in &prepared_objs {
            let mut current = obj_mesh.clone();
            for (c_label, c_mesh) in &prepared_cutters {
                current = try_boolean(&current, c_mesh, op, options)
                    .map_err(|err| Error::Io(format!("{c_label}: {err}")))?;
            }
            results.push(current);
        }
        succeeded.fill(true);
    }

    let mut output_checks = Vec::with_capacity(results.len());
    let mut total_volume_mm3 = 0.0;
    for (idx, mesh) in results.iter().enumerate() {
        let label = objects.get(idx).map(|(l, _)| l.as_str()).unwrap_or("Boolean");
        let report = check_solid(label, mesh);
        total_volume_mm3 += volume_mm3(mesh).unwrap_or(report.volume_mm3);
        output_checks.push(report);
    }

    let succeeded_cutter_indices = succeeded
        .iter()
        .enumerate()
        .filter_map(|(i, &ok)| ok.then_some(i))
        .collect::<Vec<_>>();
    let summary = if failed_cutters.is_empty() {
        format!(
            "Boolean {}: {} object{}, {} cutter{} · {:.3} mm³",
            params.op.label(),
            results.len(),
            if results.len() == 1 { "" } else { "s" },
            cutters.len(),
            if cutters.len() == 1 { "" } else { "s" },
            total_volume_mm3
        )
    } else {
        format!(
            "Boolean {}: {}/{} cutters applied ({} failed kept for inspection) · {:.3} mm³",
            params.op.label(),
            succeeded_cutter_indices.len(),
            cutters.len(),
            failed_cutters.len(),
            total_volume_mm3
        )
    };
    Ok(BooleanBuilderResult {
        results,
        output_checks,
        succeeded_cutter_indices,
        failed_cutters,
        total_volume_mm3,
        summary,
    })
}
