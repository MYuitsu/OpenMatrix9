// SPDX-License-Identifier: LGPL-2.1-or-later
//! Micro-prong cutter: the row of scallops a channel leaves between its stones
//! (`BuilderMicroProngCutter`).
//!
//! One cutter is a rounded scallop sunk into the channel wall at a station along the stone row.
//! `Count=0` places one scallop in every gap between two stones, which is the manual's default
//! for a channel; a positive `Count` distributes that many scallops evenly along the row so the
//! spacing is independent of the stones.
//!
//! `Angle=` shears each scallop along the row tangent, which is how a micro-prong leans towards
//! the stone it holds (`Angle=0` is straight down).

use crate::{
    Error, Result,
    cutters::{MAX_CUTTERS, MIN_CUTTER_MM, loft, place, volume_mm3, Ring},
    gem::GemSpec,
    geometry::{Mesh, Point3, Transform},
};

/// Micro Prong Cutter modes (manual p. 282: Standard, Middle, Basic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicroProngMode {
    /// Cutters centered on each gem with tapered outer ends to avoid overlapping neighbors.
    Standard,
    /// Cutters centered between gems (gaps) — default for backward compatibility.
    #[default]
    Middle,
    /// Cutters centered on each gem with uniform width (no end taper).
    Basic,
}

impl MicroProngMode {
    pub const ALL: [Self; 3] = [Self::Standard, Self::Middle, Self::Basic];

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Middle => "Middle",
            Self::Basic => "Basic",
        }
    }

    pub fn from_tag(tag: &str) -> Result<Self> {
        match tag.trim().to_ascii_lowercase().as_str() {
            "standard" | "std" => Ok(Self::Standard),
            "middle" | "mid" | "gap" => Ok(Self::Middle),
            "basic" => Ok(Self::Basic),
            _ => Err(Error::Invalid("microprong mode")),
        }
    }
}

fn default_true() -> bool {
    true
}

/// The typed parameters of the micro-prong cutter.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MicroProngParams {
    /// The scallop radius, mm.
    pub radius_mm: f64,
    /// How far the scallop sinks below the girdle plane, mm.
    pub depth_mm: f64,
    /// How far the scallop rises above the girdle plane, mm.
    pub height_mm: f64,
    /// `0` places one scallop per gap (Middle) or one per stone (Standard/Basic); positive places `count` along the row.
    pub count: usize,
    /// Extra room between the row ends and the first/last scallop, mm.
    pub spacing_mm: f64,
    /// The lean of the scallop along the row tangent, degrees.
    pub angle_deg: f64,
    /// Ring segments of one scallop.
    pub segments: usize,
    /// Builder mode (Standard, Middle, Basic).
    #[serde(default)]
    pub mode: MicroProngMode,
    /// Vertical Z offset of the cutter, mm (Drop, manual p. 282).
    #[serde(default)]
    pub drop_mm: f64,
    /// Middle width override (0 = use `radius_mm * 2`), mm.
    #[serde(default)]
    pub middle_width_mm: f64,
    /// Width adjustment: narrows cutter to leave thicker prongs behind, mm.
    #[serde(default)]
    pub width_adjustment_mm: f64,
    /// Perpendicular bend factor (-1..1).
    #[serde(default)]
    pub bend: f64,
    /// Extra length beyond the stone across the row, mm.
    #[serde(default)]
    pub length_mm: f64,
    /// End width at A (0 = automatic), mm.
    #[serde(default)]
    pub start_width_mm: f64,
    /// End width at B (0 = automatic), mm.
    #[serde(default)]
    pub end_width_mm: f64,
    /// Mirror A/B ends symmetrically.
    #[serde(default = "default_true")]
    pub mirror: bool,
    /// Flip A and B ends when `mirror` is off.
    #[serde(default)]
    pub flip: bool,
}

impl Default for MicroProngParams {
    fn default() -> Self {
        Self {
            radius_mm: 0.22,
            depth_mm: 0.40,
            height_mm: 0.30,
            count: 0,
            spacing_mm: 0.0,
            angle_deg: 0.0,
            segments: 16,
            mode: MicroProngMode::Middle,
            drop_mm: 0.0,
            middle_width_mm: 0.0,
            width_adjustment_mm: 0.0,
            bend: 0.0,
            length_mm: 0.0,
            start_width_mm: 0.0,
            end_width_mm: 0.0,
            mirror: true,
            flip: false,
        }
    }
}

impl MicroProngParams {
    /// Defaults measured from the row: a scallop about an eighth of the widest stone, sunk a
    /// quarter of the deepest pavilion.
    pub fn for_row(stones: &[GemSpec]) -> Result<Self> {
        let widest = stones.iter().map(|spec| spec.width_mm).fold(0.0, f64::max);
        let deepest = stones
            .iter()
            .map(|spec| spec.pavilion_depth_mm)
            .fold(0.0, f64::max);
        if widest <= 0.0 || deepest <= 0.0 {
            return Err(Error::Invalid("microprong gems"));
        }
        let params = Self {
            radius_mm: (widest * 0.12).clamp(MIN_CUTTER_MM * 2.0, 1.20),
            depth_mm: (deepest * 0.25).max(MIN_CUTTER_MM),
            height_mm: 0.30,
            ..Self::default()
        };
        params.validate()?;
        Ok(params)
    }

    pub fn validate(&self) -> Result<()> {
        let values = [
            self.radius_mm,
            self.depth_mm,
            self.height_mm,
            self.spacing_mm,
            self.angle_deg,
            self.drop_mm,
            self.middle_width_mm,
            self.width_adjustment_mm,
            self.bend,
            self.length_mm,
            self.start_width_mm,
            self.end_width_mm,
        ];
        if values.iter().any(|value| !value.is_finite()) {
            return Err(Error::Invalid("microprong size"));
        }
        if self.radius_mm < MIN_CUTTER_MM || self.depth_mm < MIN_CUTTER_MM {
            return Err(Error::Invalid("microprong radius"));
        }
        if self.radius_mm > 4.0 {
            return Err(Error::Invalid("microprong radius"));
        }
        if self.height_mm < 0.0
            || self.spacing_mm < 0.0
            || self.middle_width_mm < 0.0
            || self.width_adjustment_mm < 0.0
            || self.length_mm < 0.0
            || self.start_width_mm < 0.0
            || self.end_width_mm < 0.0
        {
            return Err(Error::Invalid("microprong height"));
        }
        if !(-1.0..=1.0).contains(&self.bend) {
            return Err(Error::Invalid("microprong bend"));
        }
        if self.angle_deg.abs() > 60.0 {
            return Err(Error::Invalid("microprong angle"));
        }
        if !(6..=128).contains(&self.segments) {
            return Err(Error::Invalid("microprong segments"));
        }
        if self.count > MAX_CUTTERS {
            return Err(Error::Invalid("microprong count"));
        }
        Ok(())
    }
}

/// The built micro-prong set in world space.
#[derive(Debug, Clone, PartialEq)]
pub struct MicroProngCutter {
    /// The stones the set was built along, in row order (stable provenance).
    pub gem_ids: Vec<String>,
    pub cutters: Vec<Mesh>,
    pub volumes_mm3: Vec<f64>,
    pub total_volume_mm3: f64,
    pub summary: String,
}

impl MicroProngCutter {
    pub fn count(&self) -> usize {
        self.cutters.len()
    }

    pub fn is_cutter(&self) -> bool {
        true
    }
}

/// Build one scallop per station along the ordered stone row.
pub fn build_row(
    stones: &[(String, GemSpec, Transform)],
    params: &MicroProngParams,
) -> Result<MicroProngCutter> {
    if stones.is_empty() {
        return Err(Error::Missing("microprong gems"));
    }
    params.validate()?;
    let centres = stones
        .iter()
        .map(|(_, _, placement)| placement.point([0.0, 0.0, 0.0]))
        .collect::<Result<Vec<_>>>()?;
    let count = centres.len();
    let tangent = if count >= 2 {
        crate::settings::unit(crate::settings::sub(centres[count - 1], centres[0]))?
    } else {
        [1.0, 0.0, 0.0]
    };
    let girdle = stones
        .iter()
        .map(|(_, spec, _)| spec.girdle_mm * 0.5)
        .fold(0.0, f64::max);

    // Stations: for Middle mode, one per gap by default; for Standard/Basic, one centered on each stone.
    let mut stations: Vec<(Point3, Point3, f64, f64)> = Vec::new();
    let station_tangent = |index: usize| -> Point3 {
        if count < 2 {
            return tangent;
        }
        let delta = if index == 0 {
            crate::settings::sub(centres[1], centres[0])
        } else if index + 1 == count {
            crate::settings::sub(centres[count - 1], centres[count - 2])
        } else {
            crate::settings::sub(centres[index + 1], centres[index - 1])
        };
        crate::settings::unit(delta).unwrap_or(tangent)
    };
    let (start_w, end_w) = if params.mirror {
        let w = params.start_width_mm.max(params.end_width_mm);
        (w, w)
    } else if params.flip {
        (params.end_width_mm, params.start_width_mm)
    } else {
        (params.start_width_mm, params.end_width_mm)
    };
    if params.count == 0 {
        match params.mode {
            MicroProngMode::Middle => {
                if count == 1 {
                    stations.push((centres[0], tangent, stones[0].1.width_mm, 1.0));
                } else {
                    for index in 0..count - 1 {
                        let mid = crate::settings::mul(
                            crate::settings::add(centres[index], centres[index + 1]),
                            0.5,
                        );
                        let seg_tan = crate::settings::unit(crate::settings::sub(
                            centres[index + 1],
                            centres[index],
                        ))
                        .unwrap_or(tangent);
                        let end_scale = if index == 0 && start_w > 0.0 {
                            (start_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
                        } else if index + 2 == count && end_w > 0.0 {
                            (end_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
                        } else {
                            1.0
                        };
                        stations.push((
                            mid,
                            seg_tan,
                            stones[index].1.width_mm.min(stones[index + 1].1.width_mm),
                            end_scale,
                        ));
                    }
                }
            }
            MicroProngMode::Standard | MicroProngMode::Basic => {
                for (index, (_, spec, _)) in stones.iter().enumerate() {
                    let end_scale = if index == 0 && start_w > 0.0 {
                        (start_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
                    } else if index + 1 == count && end_w > 0.0 {
                        (end_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
                    } else {
                        1.0
                    };
                    stations.push((centres[index], station_tangent(index), spec.width_mm, end_scale));
                }
            }
        }
    } else {
        let mut total = 0.0;
        for pair in centres.windows(2) {
            total += crate::settings::norm(crate::settings::sub(pair[1], pair[0]));
        }
        let start = crate::settings::add(
            centres[0],
            crate::settings::mul(tangent, params.spacing_mm),
        );
        let usable = (total - params.spacing_mm * 2.0).max(0.0);
        let avg_w = stones.iter().map(|(_, s, _)| s.width_mm).sum::<f64>() / count as f64;
        for index in 0..params.count {
            let t = if params.count == 1 {
                0.0
            } else {
                index as f64 / (params.count - 1) as f64
            };
            let end_scale = if index == 0 && start_w > 0.0 {
                (start_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
            } else if index + 1 == params.count && end_w > 0.0 {
                (end_w / (params.radius_mm * 2.0)).clamp(0.2, 3.0)
            } else {
                1.0
            };
            stations.push((
                crate::settings::add(start, crate::settings::mul(tangent, usable * t)),
                tangent,
                avg_w,
                end_scale,
            ));
        }
    }
    if stations.is_empty() {
        return Err(Error::Invalid("microprong row"));
    }

    let shear = params.angle_deg.to_radians().tan();
    let mut cutters = Vec::with_capacity(stations.len());
    let mut volumes = Vec::with_capacity(stations.len());
    let base_radius = if params.middle_width_mm > 0.0 {
        (params.middle_width_mm * 0.5).max(MIN_CUTTER_MM)
    } else {
        params.radius_mm
    };
    let effective_radius = (base_radius - params.width_adjustment_mm * 0.5).max(MIN_CUTTER_MM);
    for (station, tan, stone_width, end_scale) in stations {
        let mut across = crate::settings::cross([0.0, 0.0, 1.0], tan);
        if crate::settings::norm(across) < 1.0e-9 {
            across = [0.0, 1.0, 0.0];
        }
        let across = crate::settings::unit(across)?;
        let r = (effective_radius * end_scale).max(MIN_CUTTER_MM);
        let mesh = if matches!(params.mode, MicroProngMode::Standard | MicroProngMode::Basic) {
            // Centered on the stone across the row: a closed block/scallop spanning the stone width + length.
            let half_across = (stone_width * 0.5 + params.length_mm).max(r);
            let outer_half_tan = if params.mode == MicroProngMode::Standard {
                (r * 0.75).max(MIN_CUTTER_MM)
            } else {
                r
            };
            let top = girdle + params.height_mm + params.drop_mm;
            let bottom = -params.depth_mm + params.drop_mm;
            let bend_shift = params.bend * r;
            let corner = |along_tan: f64, across_dist: f64, z: f64| -> Point3 {
                let lift = (z - bottom) * shear;
                [
                    station[0] + tan[0] * (along_tan + lift) + across[0] * (across_dist + bend_shift),
                    station[1] + tan[1] * (along_tan + lift) + across[1] * (across_dist + bend_shift),
                    station[2] + z,
                ]
            };
            let vertices = vec![
                corner(-outer_half_tan, -half_across, bottom),
                corner(outer_half_tan, -half_across, bottom),
                corner(r, 0.0, bottom),
                corner(outer_half_tan, half_across, bottom),
                corner(-outer_half_tan, half_across, bottom),
                corner(-r, 0.0, bottom),
                corner(-outer_half_tan, -half_across, top),
                corner(outer_half_tan, -half_across, top),
                corner(r, 0.0, top),
                corner(outer_half_tan, half_across, top),
                corner(-outer_half_tan, half_across, top),
                corner(-r, 0.0, top),
            ];
            let faces = vec![
                vec![0, 5, 4, 3, 2, 1],
                vec![6, 7, 8, 9, 10, 11],
                vec![0, 1, 7, 6],
                vec![1, 2, 8, 7],
                vec![2, 3, 9, 8],
                vec![3, 4, 10, 9],
                vec![4, 5, 11, 10],
                vec![5, 0, 6, 11],
            ];
            crate::cutters::solid(vertices, faces)?
        } else {
            let mut local_params = *params;
            local_params.radius_mm = r;
            let rings = scallop_rings(&local_params, girdle);
            let local = loft(&rings, params.segments)?;
            let shifted_station = [station[0], station[1], station[2] + params.drop_mm];
            let placed = place(&local, &Transform::translation(shifted_station))?;
            // Lean the scallop along the row tangent / bend across when non-zero.
            if shear.abs() > 1.0e-9 || params.bend.abs() > 1.0e-9 {
                let z_bottom = shifted_station[2] - params.depth_mm;
                let span = (girdle + params.height_mm + params.depth_mm).max(MIN_CUTTER_MM);
                let vertices = placed
                    .vertices
                    .iter()
                    .map(|point| {
                        let dz = point[2] - z_bottom;
                        let lift = dz * shear;
                        let bend_off = params.bend * r * (dz / span);
                        [
                            point[0] + tan[0] * lift + across[0] * bend_off,
                            point[1] + tan[1] * lift + across[1] * bend_off,
                            point[2],
                        ]
                    })
                    .collect::<Vec<_>>();
                let sheared = Mesh {
                    vertices,
                    faces: placed.faces.clone(),
                    normals: Vec::new(),
                    colors: placed.colors.clone(),
                    corner_uvs: placed.corner_uvs.clone(),
                };
                crate::settings::inspect_solid(&sheared)?;
                sheared
            } else {
                placed
            }
        };
        let volume = volume_mm3(&mesh)?;
        volumes.push(volume);
        cutters.push(mesh);
    }
    let total: f64 = volumes.iter().sum();
    let summary = format!(
        "Micro Prong Cutter {:.2} mm × {} on {} stone{} · {:.3} mm³",
        params.radius_mm,
        cutters.len(),
        count,
        if count == 1 { "" } else { "s" },
        total
    );
    Ok(MicroProngCutter {
        gem_ids: stones.iter().map(|(id, _, _)| id.clone()).collect(),
        cutters,
        volumes_mm3: volumes,
        total_volume_mm3: total,
        summary,
    })
}

/// The rounded scallop rings: a bottom pole, a curved wall and the top ring at the girdle plane.
fn scallop_rings(params: &MicroProngParams, girdle_half: f64) -> Vec<Ring> {
    let steps = 5;
    let mut rings = Vec::with_capacity(steps + 1);
    let top = girdle_half + params.height_mm;
    let bottom = -params.depth_mm;
    for step in 0..=steps {
        let t = step as f64 / steps as f64;
        let z = bottom + (top - bottom) * t;
        let radius = params.radius_mm * (1.0 - (1.0 - t) * (1.0 - t)).sqrt();
        rings.push(Ring::round(z, radius));
    }
    rings
}
