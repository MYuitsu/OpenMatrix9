// SPDX-License-Identifier: LGPL-2.1-or-later
//! Quad Flip Routines (`BuilderQuadFlip`, manual book 2 p. 290).
//!
//! Splits a design across the F4 planes to isolate the chosen Looking-Down quadrant (`Q1..Q4`),
//! mirrors that quadrant across X=0, Y=0, and both (XY), and optionally Boolean-unions the four
//! quadrants into one watertight closed solid.
use crate::{
    Error, Result,
    cutters::{
        plane_cube::{CutterQuad, closed_box},
        volume_mm3,
    },
    geometry::Mesh,
    mesh_csg::{BooleanOp, CsgOptions, mesh_boolean},
    settings::inspect_solid,
};

/// Parameters for `BuilderQuadFlip`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct QuadFlipParams {
    /// Which Looking-Down quadrant (`X/Y` sign) to keep and mirror into all four quadrants.
    pub quadrant: CutterQuad,
    /// When true, clip the source object to the chosen quadrant at X=0 and Y=0 before mirroring.
    pub split_at_f4: bool,
    /// When true, Boolean-union the four quadrants into one watertight solid.
    pub join_solid: bool,
}

impl Default for QuadFlipParams {
    fn default() -> Self {
        Self {
            quadrant: CutterQuad::Q1,
            split_at_f4: true,
            join_solid: false,
        }
    }
}

/// Result of running Quad Flip on one mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct QuadFlipResult {
    pub quadrant: CutterQuad,
    /// The isolated source quadrant plus its 3 mirrors (4 meshes), or `[joined]` if `join_solid`.
    pub meshes: Vec<Mesh>,
    pub joined: bool,
    pub total_volume_mm3: f64,
    pub summary: String,
}

/// Mirror a closed mesh across X=0 (`flip_x`) and/or Y=0 (`flip_y`), keeping outward winding.
pub fn mirror_mesh(mesh: &Mesh, flip_x: bool, flip_y: bool) -> Result<Mesh> {
    let vertices = mesh
        .vertices
        .iter()
        .map(|p| {
            [
                if flip_x { -p[0] } else { p[0] },
                if flip_y { -p[1] } else { p[1] },
                p[2],
            ]
        })
        .collect();
    let mut faces = mesh.faces.clone();
    if flip_x ^ flip_y {
        for face in &mut faces {
            face.reverse();
        }
    }
    let mirrored = Mesh {
        vertices,
        faces,
        normals: Vec::new(),
        colors: mesh.colors.clone(),
        corner_uvs: mesh.corner_uvs.clone(),
    };
    inspect_solid(&mirrored)?;
    Ok(mirrored)
}

fn mesh_bbox(mesh: &Mesh) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in &mesh.vertices {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    min[0].is_finite().then_some((min, max))
}

fn strictly_inside_quad(min: [f64; 3], max: [f64; 3], quad: CutterQuad) -> bool {
    let (sx, sy) = quad.signs();
    let ok_x = if sx > 0.0 { min[0] >= -1.0e-7 } else { max[0] <= 1.0e-7 };
    let ok_y = if sy > 0.0 { min[1] >= -1.0e-7 } else { max[1] <= 1.0e-7 };
    ok_x && ok_y
}

fn quad_clip_box(quad: CutterQuad, extent: f64, overlap: f64) -> Result<Mesh> {
    let (sx, sy) = quad.signs();
    let (x0, x1) = if sx > 0.0 { (-overlap, extent) } else { (-extent, overlap) };
    let (y0, y1) = if sy > 0.0 { (-overlap, extent) } else { (-extent, overlap) };
    closed_box([x0, y0, -extent], [x1, y1, extent])
}

/// Split `mesh` (if needed) to `params.quadrant`, mirror 4-ways, and optionally join into one solid.
pub fn quad_flip_mesh(
    mesh: &Mesh,
    params: &QuadFlipParams,
    options: CsgOptions,
) -> Result<QuadFlipResult> {
    let solid_input = crate::settings::triangulate_mesh(mesh)?;
    inspect_solid(&solid_input)?;
    let (min, max) = mesh_bbox(&solid_input).ok_or(Error::Invalid("quad flip empty mesh"))?;
    let extent = min
        .iter()
        .chain(max.iter())
        .map(|v| v.abs())
        .fold(10.0_f64, f64::max)
        + 10.0;

    let base = if params.split_at_f4 && !strictly_inside_quad(min, max, params.quadrant) {
        let clip = crate::settings::triangulate_mesh(&quad_clip_box(params.quadrant, extent, 0.0)?)?;
        let (clipped, report) = mesh_boolean(&solid_input, &clip, BooleanOp::Intersection, options)?;
        if clipped.faces.is_empty() || report.output_triangles == 0 {
            return Err(Error::Invalid("quad flip empty quadrant"));
        }
        inspect_solid(&clipped)?;
        clipped
    } else {
        solid_input
    };

    let mx = mirror_mesh(&base, true, false)?;
    let my = mirror_mesh(&base, false, true)?;
    let mxy = mirror_mesh(&base, true, true)?;
    let four = vec![base, mx, my, mxy];

    if params.join_solid {
        // When clipped flush at X=0 / Y=0 (or touching only at F4 planes), internal seam faces have
        // identical coordinates and opposite windings across mirrored quadrants. Welding vertices and
        // cancelling opposite-winding seam triangles avoids BSP coplanar T-junction failures.
        if let Some(joined_mesh) = weld_mirrored_quadrants(&four)
            && inspect_solid(&joined_mesh).is_ok_and(|r| r.closed)
        {
            let vol = volume_mm3(&joined_mesh)?;
            return Ok(QuadFlipResult {
                quadrant: params.quadrant,
                meshes: vec![joined_mesh],
                joined: true,
                total_volume_mm3: vol,
                summary: format!(
                    "Quad Flip ({} joined): 1 watertight solid · {:.3} mm³",
                    params.quadrant.label(),
                    vol
                ),
            });
        }
        let mut current = four[0].clone();
        for part in &four[1..] {
            let (next, report) = mesh_boolean(&current, part, BooleanOp::Union, options)?;
            if next.faces.is_empty() || report.output_triangles == 0 {
                return Err(Error::Invalid("quad flip union failed"));
            }
            inspect_solid(&next)?;
            current = next;
        }
        let vol = volume_mm3(&current)?;
        return Ok(QuadFlipResult {
            quadrant: params.quadrant,
            meshes: vec![current],
            joined: true,
            total_volume_mm3: vol,
            summary: format!(
                "Quad Flip ({} joined): 1 watertight solid · {:.3} mm³",
                params.quadrant.label(),
                vol
            ),
        });
    }

    let total_volume_mm3: f64 = four.iter().filter_map(|m| volume_mm3(m).ok()).sum();
    Ok(QuadFlipResult {
        quadrant: params.quadrant,
        meshes: four,
        joined: false,
        total_volume_mm3,
        summary: format!(
            "Quad Flip ({}): 4 quadrant bodies · {:.3} mm³",
            params.quadrant.label(),
            total_volume_mm3
        ),
    })
}

fn weld_mirrored_quadrants(quads: &[Mesh]) -> Option<Mesh> {
    use std::collections::BTreeMap;
    let quant = |v: f64| -> i64 { (v * 1.0e5).round() as i64 };
    let mut map: BTreeMap<[i64; 3], u32> = BTreeMap::new();
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut intern = |p: [f64; 3]| -> u32 {
        let key = [quant(p[0]), quant(p[1]), quant(p[2])];
        if let Some(&idx) = map.get(&key) {
            idx
        } else {
            let idx = vertices.len() as u32;
            vertices.push([
                key[0] as f64 / 1.0e5,
                key[1] as f64 / 1.0e5,
                key[2] as f64 / 1.0e5,
            ]);
            map.insert(key, idx);
            idx
        }
    };

    // Count oriented vs unordered triangles: exact opposite-orientation seam pairs cancel cleanly.
    let mut tris: BTreeMap<[u32; 3], Vec<[u32; 3]>> = BTreeMap::new();
    for mesh in quads {
        for f in &mesh.faces {
            if f.len() < 3 {
                continue;
            }
            for i in 1..f.len() - 1 {
                let a = intern(mesh.vertices[f[0] as usize]);
                let b = intern(mesh.vertices[f[i] as usize]);
                let c = intern(mesh.vertices[f[i + 1] as usize]);
                if a == b || b == c || c == a {
                    continue;
                }
                let mut sorted = [a, b, c];
                sorted.sort_unstable();
                let list = tris.entry(sorted).or_default();
                let opposite = |p: [u32; 3], q: [u32; 3]| {
                    let same_cycle = p == q || [p[1], p[2], p[0]] == q || [p[2], p[0], p[1]] == q;
                    !same_cycle
                };
                if let Some(pos) = list.iter().position(|existing| opposite(*existing, [a, b, c])) {
                    list.remove(pos);
                } else {
                    list.push([a, b, c]);
                }
            }
        }
    }

    let mut raw_faces: Vec<[u32; 3]> = tris.into_values().flatten().collect();
    if raw_faces.is_empty() {
        return None;
    }
    // Compact used vertices so there are zero isolated vertices.
    let mut remap: BTreeMap<u32, u32> = BTreeMap::new();
    let mut used_vertices = Vec::new();
    for f in &mut raw_faces {
        for idx in f.iter_mut() {
            let next = if let Some(&v) = remap.get(idx) {
                v
            } else {
                let v = used_vertices.len() as u32;
                used_vertices.push(vertices[*idx as usize]);
                remap.insert(*idx, v);
                v
            };
            *idx = next;
        }
    }
    let faces = raw_faces.into_iter().map(|[a, b, c]| vec![a, b, c]).collect();
    Some(Mesh {
        vertices: used_vertices,
        faces,
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    })
}
