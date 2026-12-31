// SPDX-License-Identifier: LGPL-2.1-or-later
//! Halo, cluster and baguette layout families (`LAMYNUS-L2-04-11`).
//!
//! The module owns the gem-layout half of the M05 advanced gem tools. Each entry point takes
//! already loaded gems and curve geometry and returns a pure plan of [`GemInstance`]s: nothing
//! here mutates a document, creates an entity or writes a history step. The caller turns one
//! plan into one transaction, so Cancel cannot leave a half-built halo behind.
//!
//! Owner split:
//!
//! * [`halo_layout`] — accent ring around one center stone (`LAMYNUS-L3-04-11-001`).
//! * [`cluster_layout`] — one or two concentric accent rings around a center stone
//!   (`LAMYNUS-L3-04-11-002`).
//! * [`baguette_channel`] / [`tapered_baguette`] — baguettes laid between two walls
//!   (`LAMYNUS-L3-04-11-003`, `-004`).
//! * [`gems_between_curves`] — stones that touch both bounding curves (`LAMYNUS-L3-04-11-005`).
//! * [`orient_to_gem`] — the rigid frame that aligns a companion object to a gem
//!   (`LAMYNUS-L3-04-11-006`).
//! * [`ClusterFeature`] — the persisted `lamynus.gem.cluster` record that makes an existing halo or
//!   cluster editable again (`LAMYNUS-L3-04-11-007`).
//!
//! Rules shared by every entry point:
//!
//! * units are document millimetres; no tolerance is invented as an acceptance threshold;
//! * a gem frame is right-handed with local `+Z` as the table axis, matching the gem mesh and
//!   the placement module (`crate::gem_placement`), so no second gem convention exists;
//! * a layout that cannot honour its own spacing or gap is refused by name instead of being
//!   silently compressed;
//! * the metal channel, prongs and the ring segment belong to the M06/M07 owners. This module
//!   lays out stones only and records the channel profile parameters for that downstream family.

use crate::{
    Error, Result,
    budget::Limits,
    curve_ops,
    gem::{CustomGemParams, GemCut, GemId, GemInstance, GemSpec},
    geometry::{Curve, Point3, Transform},
    identity::ObjectId,
    model::Extension,
};
use serde::{Deserialize, Serialize};

mod construction;
pub use construction::ClusterBoundary;

/// Version of the persisted halo/cluster feature record.
pub const CLUSTER_SCHEMA_VERSION: u32 = 1;
/// Extension slot of a halo/cluster/baguette feature record.
pub const CLUSTER_EXTENSION_SLOT: &str = "lamynus.gem.cluster";
/// Hard cap on accent stones in one layout, so a typo cannot exhaust memory.
pub const MAX_ACCENTS: usize = 512;

/* ---------------------------------- math ---------------------------------- */

fn add(a: Point3, b: Point3) -> Point3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Point3, b: Point3) -> Point3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: Point3, s: f64) -> Point3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: Point3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: Point3, name: &'static str) -> Result<Point3> {
    let length = norm(a);
    if !length.is_finite() || length <= 1.0e-12 {
        return Err(Error::Invalid(name));
    }
    Ok(mul(a, 1.0 / length))
}
fn finite(value: f64, name: &'static str) -> Result<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(Error::Invalid(name))
    }
}
fn in_range(value: f64, min: f64, max: f64, name: &'static str) -> Result<()> {
    finite(value, name)?;
    if value < min || value > max {
        return Err(Error::Invalid(name));
    }
    Ok(())
}

/// Build a right-handed affine frame from the gem axes and origin.
fn frame_transform(position: Point3, x: Point3, y: Point3, z: Point3) -> Result<Transform> {
    let mut matrix = [[0.0; 4]; 4];
    for row in 0..3 {
        matrix[row][0] = x[row];
        matrix[row][1] = y[row];
        matrix[row][2] = z[row];
        matrix[row][3] = position[row];
    }
    matrix[3] = [0.0, 0.0, 0.0, 1.0];
    let transform = Transform(matrix);
    transform.validate()?;
    Ok(transform)
}

/// Orthonormal frame with `z` as the table axis and `hint` deciding the roll about `z`.
fn frame_from(z: Point3, hint: Point3) -> Result<(Point3, Point3, Point3)> {
    let z = unit(z, "gem frame axis")?;
    let mut x = cross(hint, z);
    if norm(x) <= 1.0e-9 {
        let fallback = if z[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        x = cross(fallback, z);
    }
    let x = unit(x, "gem frame tangent")?;
    let y = unit(cross(z, x), "gem frame side")?;
    Ok((x, y, z))
}

fn rotate_about(axis: Point3, vector: Point3, degrees: f64) -> Point3 {
    if degrees == 0.0 {
        return vector;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let axis = unit(axis, "gem frame rotation axis").unwrap_or([0.0, 0.0, 1.0]);
    add(
        add(mul(vector, cos), mul(cross(axis, vector), sin)),
        mul(axis, dot(axis, vector) * (1.0 - cos)),
    )
}

fn position_of(transform: &Transform) -> Point3 {
    [transform.0[0][3], transform.0[1][3], transform.0[2][3]]
}

/// Map a point/axis from the center gem's local frame to world space.
fn map_local(origin: Point3, basis: [[f64; 3]; 3], local: Point3) -> Point3 {
    let mut point = origin;
    for axis in 0..3 {
        point = add(point, mul(basis[axis], local[axis]));
    }
    point
}

/* ---------------------------------- halo ---------------------------------- */

/// Parameters of the Halo Builder (`LAMYNUS-L3-04-11-001`).
///
/// Every distance follows the manual's mm units. The channel wall and profile values are
/// recorded so the downstream metal owner can build the setting from the same feature; the
/// stone layout only depends on the spacing and the accent size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HaloParams {
    /// The accent stone the halo is built from.
    pub accent: GemSpec,
    /// Minimum gap between two neighbouring accent stones, in mm.
    pub spacing_mm: f64,
    /// Gap between the center stone girdle and the inner accent girdle, in mm.
    pub spacing_from_center_mm: f64,
    /// Tilt of the accent table away from the center, in degrees (`-89..=89`).
    pub angle_deg: f64,
    /// Accent height relative to the halo ring plane, in mm.
    pub height_offset_mm: f64,
    /// Spin of every accent about its own table axis, in degrees.
    pub rotation_deg: f64,
    /// Z placement of the halo ring relative to the center girdle plane, in mm.
    pub placement_mm: f64,
    /// Inner channel wall thickness, in mm (owned downstream by the metal builder).
    pub inner_wall_mm: f64,
    /// Outer channel wall thickness, in mm.
    pub outer_wall_mm: f64,
    /// Channel profile width, in mm.
    pub profile_width_mm: f64,
    /// Channel profile height, in mm.
    pub profile_height_mm: f64,
    /// Gap between the accent stones and the channel wall, in mm.
    pub channel_spacing_mm: f64,
    /// Height of the channel wall above the girdle plane, in mm.
    #[serde(default)]
    pub channel_wall_height_mm: f64,
    /// Blend radius of the channel wall, in mm. Larger is a softer curve.
    #[serde(default)]
    pub channel_blend_mm: f64,
    /// Nudge of the prong edge in the channel, in mm.
    #[serde(default)]
    pub edge_nudge_mm: f64,
    /// How far a prong rises above the accent table, in mm.
    #[serde(default)]
    pub prong_height_offset_mm: f64,
    /// Fillet/roundness of the prong top, `0..=1`.
    #[serde(default)]
    pub prong_dome: f64,
    /// Overlap of the prong over the accent stone, in mm.
    #[serde(default)]
    pub gem_nudge_mm: f64,
    /// Prong base diameter as a fraction of the top (`-1..=1`).
    #[serde(default)]
    pub prong_taper: f64,
    /// Bottom of the prong relative to the accent culet, in mm.
    #[serde(default)]
    pub prong_vertical_mm: f64,
    /// Generate prongs as meshes instead of NURBS (downstream metal owner).
    #[serde(default)]
    pub prongs_meshed: bool,
    /// Explicit accent count; `None` derives it from the spacing.
    pub count: Option<usize>,
    /// Put the fixed accent at 12:00 instead of the default 3:00 (round center only).
    pub fix_position: bool,
    /// Distribute the accents by equal arc length instead of equal angle.
    pub even: bool,
    /// The halo follows the center silhouette. Off allows the accent shape override.
    pub match_shape: bool,
    /// Build the halo under-rail channel and shared accent prongs alongside the stones.
    #[serde(default)]
    pub build_metal: bool,
}

impl HaloParams {
    /// The builder defaults: a 1.3 mm accent with a 0.3 mm gap and no tilt.
    pub fn new(accent: GemSpec) -> Result<Self> {
        let params = Self {
            accent,
            spacing_mm: 0.3,
            spacing_from_center_mm: 0.0,
            angle_deg: 0.0,
            height_offset_mm: 0.0,
            rotation_deg: 0.0,
            placement_mm: 0.0,
            inner_wall_mm: 0.4,
            outer_wall_mm: 0.4,
            profile_width_mm: 1.2,
            profile_height_mm: 1.0,
            channel_spacing_mm: 0.0,
            channel_wall_height_mm: 0.0,
            channel_blend_mm: 0.4,
            edge_nudge_mm: 0.0,
            prong_height_offset_mm: 0.0,
            prong_dome: 0.5,
            gem_nudge_mm: 0.0,
            prong_taper: 0.0,
            prong_vertical_mm: 0.0,
            prongs_meshed: false,
            count: None,
            fix_position: false,
            even: true,
            match_shape: true,
            build_metal: true,
        };
        params.validate()?;
        Ok(params)
    }
    pub fn validate(&self) -> Result<()> {
        self.accent.validate()?;
        in_range(self.spacing_mm, 0.0, 100.0, "halo spacing")?;
        in_range(
            self.spacing_from_center_mm,
            0.0,
            100.0,
            "halo spacing from center",
        )?;
        in_range(self.angle_deg, -89.0, 89.0, "halo angle")?;
        in_range(self.height_offset_mm, -100.0, 100.0, "halo height offset")?;
        in_range(self.placement_mm, -100.0, 100.0, "halo placement")?;
        for (value, name) in [
            (self.inner_wall_mm, "halo inner wall"),
            (self.outer_wall_mm, "halo outer wall"),
            (self.profile_width_mm, "halo profile width"),
            (self.profile_height_mm, "halo profile height"),
            (self.channel_spacing_mm, "halo channel spacing"),
            (self.channel_wall_height_mm, "halo channel wall height"),
            (self.channel_blend_mm, "halo channel blend"),
            (self.edge_nudge_mm, "halo edge nudge"),
            (self.prong_height_offset_mm, "halo prong height offset"),
            (self.gem_nudge_mm, "halo gem nudge"),
            (self.prong_vertical_mm, "halo prong vertical"),
        ] {
            in_range(value, 0.0, 100.0, name)?;
        }
        in_range(self.prong_dome, 0.0, 1.0, "halo prong dome")?;
        in_range(self.prong_taper, -1.0, 1.0, "halo prong taper")?;
        finite(self.rotation_deg, "halo rotation")?;
        if let Some(count) = self.count {
            if count > MAX_ACCENTS {
                return Err(Error::Budget("halo accent count"));
            }
            if count < 3 {
                return Err(Error::Invalid("halo accent count"));
            }
        }
        Ok(())
    }
}

/// One computed halo: the accent instances and the realised ring metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct HaloLayout {
    pub params: HaloParams,
    /// Accent instances in ring order, starting at the fixed stone.
    pub accents: Vec<GemInstance>,
    /// Semi axes of the ring centerline in the center stone's local frame.
    pub radius_mm: [f64; 2],
    /// Smallest realised gap between two neighbouring accents, in mm.
    pub realized_spacing_mm: f64,
}

/// Approximate ellipse perimeter (Ramanujan) in the same units as the semi axes.
fn ellipse_perimeter(a: f64, b: f64) -> f64 {
    let h = ((a - b) / (a + b)).powi(2);
    std::f64::consts::PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()))
}

/// Build the halo accent ring around `center` (`LAMYNUS-L3-04-11-001`).
///
/// The ring centerline is the center girdle silhouette offset by `spacing_from_center` and the
/// accent half-width. The accent count is either explicit or the largest count that still keeps
/// `spacing_mm` between neighbours, and every produced neighbour pair is checked against that
/// gap afterwards, so a request with too many accents fails instead of overlapping.
pub fn halo_layout(center: &GemInstance, params: &HaloParams) -> Result<HaloLayout> {
    center.spec.validate()?;
    params.validate()?;
    let half_length = center.spec.length_mm * 0.5;
    let half_width = center.spec.width_mm * 0.5;
    let offset = params.spacing_from_center_mm + params.accent.width_mm * 0.5;
    let semi = if params.match_shape {
        [half_length + offset, half_width + offset]
    } else {
        let radius = half_length.max(half_width) + offset;
        [radius, radius]
    };
    if semi[0] <= 0.0 || semi[1] <= 0.0 {
        return Err(Error::Invalid("halo ring radius"));
    }
    let perimeter = ellipse_perimeter(semi[0], semi[1]);
    let pitch = params.accent.length_mm + params.spacing_mm;
    let count = match params.count {
        Some(count) => count,
        None => {
            let count = (perimeter / pitch).floor() as usize;
            if count < 3 {
                return Err(Error::Invalid("halo does not fit a ring"));
            }
            if count > MAX_ACCENTS {
                return Err(Error::Budget("halo accent count"));
            }
            count
        }
    };
    if count > MAX_ACCENTS {
        return Err(Error::Budget("halo accent count"));
    }
    // Equal arc length is the default: measure a dense ellipse and map each station by length.
    let samples = 4096usize;
    let mut lengths = Vec::with_capacity(samples + 1);
    let mut previous = [semi[0], 0.0];
    let mut total = 0.0;
    lengths.push(0.0);
    for index in 1..=samples {
        let angle = std::f64::consts::TAU * index as f64 / samples as f64;
        let point = [semi[0] * angle.cos(), semi[1] * angle.sin()];
        total += (point[0] - previous[0]).hypot(point[1] - previous[1]);
        lengths.push(total);
        previous = point;
    }
    let fixed_turn = if params.fix_position { 0.25 } else { 0.0 };
    let basis = center.basis();
    let origin = position_of(&center.placement);
    let mut accents = Vec::with_capacity(count);
    let mut realized = f64::INFINITY;
    let mut previous_position: Option<Point3> = None;
    for index in 0..count {
        let fraction = index as f64 / count as f64;
        let angle = if params.even {
            let target = total * (fraction + fixed_turn).rem_euclid(1.0);
            let mut low = 0usize;
            let mut high = samples;
            while low + 1 < high {
                let middle = (low + high) / 2;
                if lengths[middle] < target {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            let span = lengths[high] - lengths[low];
            let local = if span > 1.0e-12 {
                (target - lengths[low]) / span
            } else {
                0.0
            };
            std::f64::consts::TAU * (low as f64 + local) / samples as f64
        } else {
            std::f64::consts::TAU * (fraction + fixed_turn)
        };
        let angle = angle.rem_euclid(std::f64::consts::TAU);
        let (sin, cos) = angle.sin_cos();
        let local = [semi[0] * cos, semi[1] * sin, 0.0];
        let outward = unit([cos / semi[0], sin / semi[1], 0.0], "halo radial direction")?;
        let tangent = unit([-semi[0] * sin, semi[1] * cos, 0.0], "halo tangent")?;
        let (sin_angle, cos_angle) = params.angle_deg.to_radians().sin_cos();
        let local_up = unit(
            add(mul(outward, sin_angle), mul([0.0, 0.0, 1.0], cos_angle)),
            "halo accent axis",
        )?;
        let (mut x, mut y, z) = frame_from(local_up, tangent)?;
        x = rotate_about(z, x, params.rotation_deg);
        y = rotate_about(z, y, params.rotation_deg);
        let position = map_local(
            origin,
            basis,
            add(
                local,
                [0.0, 0.0, params.placement_mm + params.height_offset_mm],
            ),
        );
        let transform = frame_transform(
            position,
            map_local([0.0, 0.0, 0.0], basis, x),
            map_local([0.0, 0.0, 0.0], basis, y),
            map_local([0.0, 0.0, 0.0], basis, z),
        )?;
        // A neighbor closer than the requested pitch is a refused layout, never a squeeze.
        if let Some(previous) = previous_position {
            let distance = norm(sub(position, previous));
            let gap = distance - params.accent.length_mm;
            realized = realized.min(gap);
            if gap + 1.0e-6 < params.spacing_mm {
                return Err(Error::Invalid("halo spacing does not fit"));
            }
        }
        previous_position = Some(position);
        accents.push(GemInstance {
            spec: params.accent.clone(),
            placement: transform,
            label: format!("Halo {}", params.accent.shape.label()),
        });
    }
    // The closing pair is checked as well; the ring has no duplicated last stone.
    if accents.len() > 2 {
        let first = position_of(&accents[0].placement);
        let last = position_of(&accents[accents.len() - 1].placement);
        let gap = norm(sub(first, last)) - params.accent.length_mm;
        realized = realized.min(gap);
        if gap + 1.0e-6 < params.spacing_mm {
            return Err(Error::Invalid("halo spacing does not fit"));
        }
    }
    if !realized.is_finite() {
        realized = 0.0;
    }
    Ok(HaloLayout {
        params: params.clone(),
        accents,
        radius_mm: semi,
        realized_spacing_mm: realized,
    })
}

/* --------------------------------- cluster -------------------------------- */

/// Where the first cluster accent starts, read from the Looking Down view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClusterStart {
    /// 6 o'clock.
    Bottom,
    /// 12 o'clock.
    Top,
    /// 9 o'clock.
    Left,
    /// 3 o'clock.
    Right,
}

impl ClusterStart {
    pub fn angle_deg(self) -> f64 {
        match self {
            Self::Right => 0.0,
            Self::Top => 90.0,
            Self::Left => 180.0,
            Self::Bottom => 270.0,
        }
    }
}

fn default_cluster_bezel_wall() -> f64 {
    0.55
}
fn default_cluster_bezel_height() -> f64 {
    1.5
}
fn default_cluster_prong_diameter() -> f64 {
    0.75
}
fn default_cluster_prong_height() -> f64 {
    1.6
}

/// Section used by the Under Bezels stage. Dimensions are relative to each edge stone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterBezelSection {
    pub profile: String,
    pub height_percent: f64,
    pub diameter_percent: f64,
    pub girdle_distance_mm: f64,
}

impl Default for ClusterBezelSection {
    fn default() -> Self {
        Self {
            profile: "Circle".into(),
            height_percent: 50.0,
            diameter_percent: 50.0,
            girdle_distance_mm: 0.0,
        }
    }
}

impl ClusterBezelSection {
    /// Unit cross sections shared by the illustrated picker and the seat generator.
    pub fn profiles() -> Vec<crate::settings::head::Profile> {
        use crate::settings::head::{Profile, ProfileKind, ProfileLibrary};
        let mut profiles = vec![Profile {
            name: "Circle".into(),
            points: (0..24).map(|i| {
                let (sin, cos) = (std::f64::consts::TAU * i as f64 / 24.0).sin_cos();
                ((1.0 + cos) / 2.0, (1.0 + sin) / 2.0)
            }).collect(),
        }];
        profiles.extend(ProfileLibrary::builtin(ProfileKind::Edge));
        profiles
    }

    pub fn find(name: &str) -> Result<crate::settings::head::Profile> {
        Self::profiles().into_iter().find(|p| p.name.eq_ignore_ascii_case(name))
            .ok_or(Error::Invalid("cluster edge profile"))
    }

    fn validate(&self) -> Result<()> {
        Self::find(&self.profile)?;
        in_range(self.height_percent, 1.0, 200.0, "bezel height percentage")?;
        in_range(self.diameter_percent, 1.0, 200.0, "bezel diameter percentage")?;
        finite(self.girdle_distance_mm, "bezel distance from girdle")?;
        Ok(())
    }
}

/// Parameters of the Cluster Builder (`LAMYNUS-L3-04-11-002`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterParams {
    pub accent: GemSpec,
    /// Distance between the center stone and the accent stones on XY, in mm.
    pub xy_offset_mm: f64,
    /// Distance between the center stone and the accent stones on Z, in mm; positive is down.
    pub z_offset_mm: f64,
    /// Outward radial tilt of every accent table, in degrees.
    pub degree_deg: f64,
    /// Explicit accent count per ring; `None` derives the maximum.
    pub count: Option<usize>,
    pub start: ClusterStart,
    /// One or two concentric rings of edge gems.
    pub rings: u32,
    /// Radial gap between two rings, in mm.
    pub ring_spacing_mm: f64,
    /// Absent in drawings with fixed-wall seats, which retain their original geometry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bezel_section: Option<ClusterBezelSection>,
    /// Step 2: generate under-bezel seats.
    #[serde(default)]
    pub build_under_bezels: bool,
    /// Step 2: wall thickness of each under-bezel ring, in mm.
    #[serde(default = "default_cluster_bezel_wall")]
    pub bezel_wall_mm: f64,
    /// Step 2: height of each under-bezel ring, in mm.
    #[serde(default = "default_cluster_bezel_height")]
    pub bezel_height_mm: f64,
    /// Step 3: generate prong work for center and accent stones.
    #[serde(default)]
    pub build_prongs: bool,
    /// Step 3: diameter of generated cluster prongs, in mm.
    #[serde(default = "default_cluster_prong_diameter")]
    pub prong_diameter_mm: f64,
    /// Step 3: total height of generated cluster prongs, in mm.
    #[serde(default = "default_cluster_prong_height")]
    pub prong_height_mm: f64,
}

impl ClusterParams {
    pub fn new(accent: GemSpec) -> Result<Self> {
        let ring_spacing_mm = accent.width_mm + 0.3;
        let params = Self {
            accent,
            xy_offset_mm: 0.0,
            z_offset_mm: 0.0,
            degree_deg: 0.0,
            count: None,
            start: ClusterStart::Bottom,
            rings: 1,
            ring_spacing_mm,
            bezel_section: Some(ClusterBezelSection::default()),
            build_under_bezels: false,
            bezel_wall_mm: default_cluster_bezel_wall(),
            bezel_height_mm: default_cluster_bezel_height(),
            build_prongs: false,
            prong_diameter_mm: default_cluster_prong_diameter(),
            prong_height_mm: default_cluster_prong_height(),
        };
        params.validate()?;
        Ok(params)
    }
    pub fn validate(&self) -> Result<()> {
        self.accent.validate()?;
        in_range(self.xy_offset_mm, 0.0, 100.0, "cluster xy offset")?;
        in_range(self.z_offset_mm, -100.0, 100.0, "cluster z offset")?;
        finite(self.degree_deg, "cluster degree")?;
        if !(1..=2).contains(&self.rings) {
            return Err(Error::Invalid("cluster ring count"));
        }
        in_range(self.ring_spacing_mm, 0.0, 100.0, "cluster ring spacing")?;
        if let Some(section) = &self.bezel_section {
            section.validate()?;
        }
        in_range(self.bezel_wall_mm, 0.1, 10.0, "cluster bezel wall")?;
        in_range(self.bezel_height_mm, 0.2, 20.0, "cluster bezel height")?;
        in_range(self.prong_diameter_mm, 0.15, 6.0, "cluster prong diameter")?;
        in_range(self.prong_height_mm, 0.3, 15.0, "cluster prong height")?;
        if self.rings > 1 && self.ring_spacing_mm <= 1.0e-9 {
            return Err(Error::Invalid("cluster second ring spacing"));
        }
        if let Some(count) = self.count {
            if count > MAX_ACCENTS {
                return Err(Error::Budget("cluster accent count"));
            }
            if count < 3 {
                return Err(Error::Invalid("cluster accent count"));
            }
        }
        Ok(())
    }
}

/// One computed cluster.
#[derive(Debug, Clone, PartialEq)]
pub struct ClusterLayout {
    pub params: ClusterParams,
    pub accents: Vec<GemInstance>,
    /// Radii of analytic circular rings, inner first. Freeform rings have no single radius.
    pub ring_radii_mm: Vec<f64>,
}

/// Build the cluster edge gems around `center` (`LAMYNUS-L3-04-11-002`).
///
/// `Positive Z Offset moves the accents down`, as the manual states, so the sign is inverted
/// once here and never in the UI. `Use Maximum Gems` (an absent count) derives the largest ring
/// that keeps the accents touching, while an explicit count is used exactly and checked for
/// crossing neighbours.
pub fn cluster_layout(center: &GemInstance, params: &ClusterParams) -> Result<ClusterLayout> {
    center.spec.validate()?;
    params.validate()?;
    if !center.spec.shape.is_round() || center.spec.profile.is_some()
        || (center.spec.length_mm - center.spec.width_mm).abs() > 1e-9 {
        return ClusterBoundary::from_girdle(center)?.layout(params);
    }
    let half = center.spec.length_mm.max(center.spec.width_mm) * 0.5;
    let mut accents = Vec::new();
    let mut ring_radii = Vec::with_capacity(params.rings as usize);
    let basis = center.basis();
    let origin = position_of(&center.placement);
    let table = map_local([0.0, 0.0, 0.0], basis, [0.0, 0.0, 1.0]);
    for ring in 0..params.rings as usize {
        let radius = half
            + params.xy_offset_mm
            + ring as f64 * params.ring_spacing_mm
            + params.accent.width_mm * 0.5;
        if radius <= 0.0 {
            return Err(Error::Invalid("cluster ring radius"));
        }
        let circumference = std::f64::consts::TAU * radius;
        let count = match params.count {
            Some(count) => count,
            None => {
                let count = (circumference / params.accent.length_mm).floor() as usize;
                if count < 3 {
                    return Err(Error::Invalid("cluster does not fit a ring"));
                }
                if count > MAX_ACCENTS {
                    return Err(Error::Budget("cluster accent count"));
                }
                count
            }
        };
        if count > MAX_ACCENTS {
            return Err(Error::Budget("cluster accent count"));
        }
        let start = params.start.angle_deg().to_radians();
        let mut previous: Option<Point3> = None;
        for index in 0..count {
            let angle = start + std::f64::consts::TAU * index as f64 / count as f64;
            let local = [
                radius * angle.cos(),
                radius * angle.sin(),
                -params.z_offset_mm,
            ];
            let position = map_local(origin, basis, local);
            let outward = unit(
                map_local([0.0, 0.0, 0.0], basis, [angle.cos(), angle.sin(), 0.0]),
                "cluster radial",
            )?;
            let tangent = unit(
                map_local([0.0, 0.0, 0.0], basis, [-angle.sin(), angle.cos(), 0.0]),
                "cluster tangent",
            )?;
            let (sin_tilt, cos_tilt) = params.degree_deg.to_radians().sin_cos();
            let tilted_up = unit(
                add(mul(outward, sin_tilt), mul(table, cos_tilt)),
                "cluster accent axis",
            )?;
            let (x, y, z) = frame_from(tilted_up, tangent)?;
            let transform = frame_transform(position, x, y, z)?;
            if let Some(previous) = previous {
                let gap = norm(sub(position, previous)) - params.accent.length_mm;
                if gap + 1.0e-6 < 0.0 {
                    return Err(Error::Invalid("cluster accent count overlaps"));
                }
            }
            previous = Some(position);
            accents.push(GemInstance {
                spec: params.accent.clone(),
                placement: transform,
                label: format!("Cluster {}", params.accent.shape.label()),
            });
        }
        ring_radii.push(radius);
    }
    Ok(ClusterLayout {
        params: params.clone(),
        accents,
        ring_radii_mm: ring_radii,
    })
}

/* --------------------------- channel / between curves --------------------- */

fn tapered_spec(
    base: &GemSpec,
    length_mm: f64,
    width_start_mm: f64,
    width_end_mm: f64,
) -> Result<GemSpec> {
    let width_start = width_start_mm.max(1.0e-3);
    let width_end = width_end_mm.max(1.0e-3);
    if width_start > length_mm + 1.0e-9 || width_end > length_mm + 1.0e-9 {
        return Err(Error::Invalid("channel gem width exceeds length"));
    }
    let half_length = length_mm * 0.5;
    let profile = vec![
        [half_length, width_end * 0.5],
        [-half_length, width_start * 0.5],
        [-half_length, -width_start * 0.5],
        [half_length, -width_end * 0.5],
    ];
    let params = CustomGemParams {
        facet_count: base.facet_count.max(4),
        crown_angle_deg: base.crown_angle_deg,
        crown_height_mm: base.crown_height_mm,
        girdle_mm: base.girdle_mm,
        pavilion_depth_mm: base.pavilion_depth_mm,
        pavilion_rows: base.pavilion_rows,
        bulge: base.bulge,
    };
    let mut spec = GemSpec::from_profile(&profile, GemCut::Gem, &params)?;
    // Keep the caller's family: a tapered baguette stays a baguette even though its outline is
    // stored as a custom profile.
    spec.shape = base.shape;
    spec.cut = base.cut;
    spec.validate()?;
    Ok(spec)
}

/// Parameters of the baguette channel and the between-curves tools
/// (`LAMYNUS-L3-04-11-003`, `-004`, `-005`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelParams {
    /// The stone section; its length is the nominal stone length along the channel.
    pub section: GemSpec,
    /// Gap between successive stones, in mm.
    pub spacing_mm: f64,
    /// Largest banking roll allowed on a non-planar pair of walls, in degrees.
    pub banking_deg: f64,
    /// Reverse the table direction relative to the wall normal.
    pub flip: bool,
    /// Put the start point at the middle of the first stone instead of its edge.
    pub middle: bool,
    /// Keep the section dimensions instead of following the wall gap.
    pub straight: bool,
    /// Lengthwise taper ratio (`0.05..=1.0`; `1.0` is straight).
    pub taper: f64,
    /// Start fraction of both curves (`0..=1`).
    pub point_a: f64,
    /// End fraction of both curves (`0..=1`, greater than `point_a`).
    pub point_b: f64,
    /// Candidate values entered in the Channel panel. Absent lists use the legacy scalar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lengths_mm: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspects_pct: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles_deg: Option<Vec<f64>>,
    /// Picked station on the first rail as an arc-length fraction. Older layouts use point_a.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_fraction: Option<f64>,
    /// Put the stone table, not its girdle, on the wall plane.
    pub gem_top: bool,
    /// Let the end stone end at the end of the walls instead of honouring the spacing exactly.
    pub auto_spacing: bool,
}

impl ChannelParams {
    pub fn new(section: GemSpec) -> Result<Self> {
        let params = Self {
            section,
            spacing_mm: 0.2,
            banking_deg: 0.0,
            flip: false,
            middle: false,
            straight: false,
            taper: 1.0,
            point_a: 0.0,
            point_b: 1.0,
            start_fraction: None,
            lengths_mm: None,
            aspects_pct: None,
            angles_deg: None,
            gem_top: false,
            auto_spacing: false,
        };
        params.validate()?;
        Ok(params)
    }
    pub fn validate(&self) -> Result<()> {
        self.section.validate()?;
        in_range(self.spacing_mm, 0.0, 100.0, "channel spacing")?;
        in_range(self.banking_deg, 0.0, 90.0, "channel banking")?;
        in_range(self.taper, 0.05, 1.0, "channel taper")?;
        in_range(self.point_a, 0.0, 1.0, "channel point a")?;
        in_range(self.point_b, 0.0, 1.0, "channel point b")?;
        for (list, minimum, maximum, name, allow_empty) in [
            (&self.lengths_mm, crate::gem::MIN_DIMENSION_MM, crate::gem::MAX_DIMENSION_MM, "channel sizes", false),
            (&self.aspects_pct, 5.0, 100.0, "channel aspects", self.straight),
            (&self.angles_deg, 0.0, 90.0, "channel banking angles", false),
        ] {
            if let Some(values) = list {
                if values.is_empty() && !allow_empty {
                    return Err(Error::Missing(name));
                }
                if values.len() > MAX_ACCENTS { return Err(Error::Budget(name)); }
                for value in values { in_range(*value, minimum, maximum, name)?; }
            }
        }
        if let Some(start) = self.start_fraction {
            in_range(start, 0.0, 1.0, "channel start")?;
        }
        Ok(())
    }
}

/// One stone of a channel layout.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelGem {
    pub instance: GemInstance,
    /// Distance between the two walls at the stone center, in mm.
    pub gap_mm: f64,
    /// Fraction along the channel (`0..=1`).
    pub station: f64,
    /// Stone length along the channel, in mm.
    pub length_mm: f64,
}

/// A computed channel layout.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelLayout {
    pub params: ChannelParams,
    pub gems: Vec<ChannelGem>,
    pub total_length_mm: f64,
    pub min_gap_mm: f64,
    pub max_gap_mm: f64,
}

/// The wall pair at a fraction of the channel.
fn channel_point(
    a: &Curve,
    b: &Curve,
    fraction: f64,
    limits: &Limits,
) -> Result<(Point3, Point3, Point3, Point3, f64)> {
    let fa =
        curve_ops::parameter_at_length(a, curve_ops::arc_length(a, limits)? * fraction, limits)?;
    let fb =
        curve_ops::parameter_at_length(b, curve_ops::arc_length(b, limits)? * fraction, limits)?;
    let pa = curve_ops::point_at(a, fa, limits)?;
    let pb = curve_ops::point_at(b, fb, limits)?;
    let ta = curve_ops::tangent_at(a, fa, limits)?;
    let tb = curve_ops::tangent_at(b, fb, limits)?;
    let gap = norm(sub(pb, pa));
    if !gap.is_finite() || gap <= 1.0e-9 {
        return Err(Error::Invalid("channel walls touch"));
    }
    Ok((pa, pb, ta, tb, gap))
}

fn channel_gem(
    params: &ChannelParams,
    fraction: f64,
    a: &Curve,
    b: &Curve,
    length_mm: f64,
    end_gaps: Option<(f64, f64)>,
    limits: &Limits,
) -> Result<ChannelGem> {
    let (pa, pb, ta, tb, gap) = channel_point(a, b, fraction, limits)?;
    let center = mul(add(pa, pb), 0.5);
    let across = unit(sub(pb, pa), "channel wall direction")?;
    let tangent = unit(add(ta, tb), "channel tangent")?;
    // The channel is right-handed with Z as the table axis. Z points up when the walls are
    // horizontal; banking then rolls the frame about the channel direction.
    let mut x = tangent;
    let mut y = across;
    let mut z = unit(cross(x, y), "channel normal")?;
    if z[2] < 0.0 {
        x = mul(x, -1.0);
        z = unit(cross(x, y), "channel normal")?;
    }
    if let Some(angles) = &params.angles_deg {
        // Roll around the local tangent, measured from its horizontal transverse axis.
        let horizontal = cross([0., 0., 1.], x);
        if norm(horizontal) > 1.0e-9 {
            let level_y = unit(horizontal, "channel level side")?;
            let level_z = cross(x, level_y);
            let natural = dot(y, level_z).atan2(dot(y, level_y)).to_degrees();
            let allowed = if natural.abs() < 1e-9 { 0.0 } else { nearest_choice(angles, natural.abs())?.copysign(natural) };
            y = rotate_about(x, level_y, allowed);
            z = rotate_about(x, level_z, allowed);
        }
    }
    // Flip the table relative to its oriented frame, including on horizontal rails.
    if params.flip {
        y = mul(y, -1.0);
        z = mul(z, -1.0);
    }
    if params.angles_deg.is_none() && params.banking_deg > 0.0 {
        let roll = params.banking_deg;
        y = rotate_about(x, y, roll);
        z = rotate_about(x, z, roll);
    }
    let width = if params.straight {
        params.section.width_mm
    } else {
        gap
    };
    let spec = if params.straight {
        params.section.clone().set_girdle_mm(length_mm, width)?
    } else if params.section.shape.is_round() {
        // A round stone spans the two walls: the width is the diameter.
        params.section.clone().set_girdle_mm(width, width)?
    } else if let Some((first, last)) = end_gaps {
        let (negative, positive) = if dot(x, tangent) >= 0.0 { (first, last) } else { (last, first) };
        let wide = negative.max(positive);
        let narrow = negative.min(positive);
        let aspects = params.aspects_pct.as_deref().ok_or(Error::Missing("channel aspects"))?;
        let ratio = nearest_choice(aspects, 100.0 * narrow / wide)? / 100.0;
        let width = wide.min(narrow / ratio).min(2.0 * gap / (1.0 + ratio));
        if ratio == 1.0 {
            params.section.clone().set_girdle_mm(length_mm, width)?
        } else {
            let ends = if negative >= positive { (width, width * ratio) } else { (width * ratio, width) };
            tapered_spec(&params.section, length_mm, ends.0, ends.1)?
        }
    } else if params.taper >= 1.0 {
        params.section.clone().set_girdle_mm(length_mm, width)?
    } else {
        tapered_spec(&params.section, length_mm, width, width * params.taper)?
    };
    let table_z = params.section.girdle_mm * 0.5 + params.section.crown_height_mm;
    let origin = if params.gem_top {
        sub(center, mul(z, table_z))
    } else {
        center
    };
    let transform = frame_transform(origin, x, y, z)?;
    Ok(ChannelGem {
        instance: GemInstance {
            spec,
            placement: transform,
            label: format!("Channel {}", params.section.shape.label()),
        },
        gap_mm: gap,
        station: fraction,
        length_mm,
    })
}

fn nearest_choice(values: &[f64], target: f64) -> Result<f64> {
    values.iter().copied().min_by(|a, b| (a - target).abs().total_cmp(&(b - target).abs()))
        .ok_or(Error::Missing("channel choices"))
}

/// Select at each station from the supplied lengths. A shorter candidate is useful only if
/// its actual stone can fit across the walls at that station.
fn fit_channel_choices(
    usable: f64,
    params: &ChannelParams,
    closed: bool,
    gem_at: impl Fn(f64, f64) -> Result<ChannelGem>,
) -> Result<Vec<ChannelGem>> {
    let mut choices = params.lengths_mm.clone().unwrap_or_else(|| vec![params.section.length_mm]);
    choices.sort_unstable_by(|a, b| b.total_cmp(a));
    let mut remaining = usable - if closed { params.spacing_mm } else { 0.0 };
    let mut gems: Vec<ChannelGem> = Vec::new();
    let mut edge = 0.;
    loop {
        let mut pick = None;
        let mut mismatch = None;
        for &length in choices.iter().filter(|&&l| l <= remaining + 1e-9) {
            let start = if gems.is_empty() && params.middle { -length * 0.5 } else { edge };
            match gem_at(start, length) {
                Ok(gem) => { pick = Some((start, gem)); break; }
                Err(error @ Error::Invalid("gem width exceeds length" | "channel gem width exceeds length"))
                    if choices.len() > 1 => mismatch = Some(error),
                Err(error) => return Err(error),
            }
        }
        let Some((start, gem)) = pick else {
            if let Some(error) = mismatch && (gems.is_empty() || remaining >= choices[0]) {
                return Err(error);
            }
            break;
        };
        if gems.len() == MAX_ACCENTS { return Err(Error::Budget("channel stone count")); }
        edge = start + gem.length_mm + params.spacing_mm;
        remaining -= gem.length_mm + params.spacing_mm;
        gems.push(gem);
    }
    if gems.is_empty() { return Err(Error::Invalid("channel is shorter than one stone")); }
    let gaps = if closed { gems.len() } else { gems.len() - 1 };
    if params.auto_spacing && gaps > 0 {
        let used: f64 = gems.iter().map(|gem| gem.length_mm).sum();
        let gap = (usable - used) / gaps as f64;
        if (gap - params.spacing_mm).abs() > 1e-9 {
            edge = if params.middle { -gems[0].length_mm * 0.5 } else { 0.0 };
            for gem in &mut gems {
                *gem = gem_at(edge, gem.length_mm)?;
                edge += gem.length_mm + gap;
            }
        }
    }
    Ok(gems)
}

/// Lay baguettes between two wall curves (`LAMYNUS-L3-04-11-003`).
///
/// The stones contact both walls by their width, so the width is the local wall gap (unless
/// `straight` keeps the section). The length is the nominal section length; `taper` tapers the
/// two ends of each stone, and `straight` removes that taper.
pub fn baguette_channel(
    a: &Curve,
    b: &Curve,
    params: &ChannelParams,
    limits: &Limits,
) -> Result<ChannelLayout> {
    params.validate()?;
    if params.point_b <= params.point_a {
        return Err(Error::Invalid("channel range"));
    }
    let total_a = curve_ops::arc_length(a, limits)?;
    let total_b = curve_ops::arc_length(b, limits)?;
    let shorter = total_a.min(total_b);
    if !shorter.is_finite() || shorter <= 1.0e-9 {
        return Err(Error::Invalid("channel curve length"));
    }
    let start = params.start_fraction.unwrap_or(params.point_a);
    let full_loop = params.point_a == 0.0 && params.point_b == 1.0
        && curve_ops::is_closed(a, 1.0e-9 * total_a.max(1.0), limits)?
        && curve_ops::is_closed(b, 1.0e-9 * total_b.max(1.0), limits)?;
    if !full_loop && (start < params.point_a || start >= params.point_b) {
        return Err(Error::Invalid("channel start outside wall range"));
    }
    let usable = if full_loop { shorter } else { shorter * (params.point_b - start) };
    let station = |distance: f64| {
        let f = start + distance / shorter;
        if full_loop { f.rem_euclid(1.0) } else { f.clamp(params.point_a, params.point_b) }
    };
    let gems = fit_channel_choices(usable, params, full_loop, |leading_edge, length| {
        let fraction = station(leading_edge + length * 0.5);
        let end_gaps = if params.aspects_pct.is_some() && !params.straight {
            let first = channel_point(a, b, station(leading_edge), limits)?.4;
            let last = channel_point(a, b, station(leading_edge + length), limits)?.4;
            Some((first, last))
        } else { None };
        channel_gem(params, fraction, a, b, length, end_gaps, limits)
    })?;
    let min_gap = gems.iter().map(|stone| stone.gap_mm).fold(f64::INFINITY, f64::min);
    let max_gap = gems.iter().map(|stone| stone.gap_mm).fold(0.0, f64::max);
    Ok(ChannelLayout {
        params: params.clone(),
        gems,
        total_length_mm: usable,
        min_gap_mm: if min_gap.is_finite() { min_gap } else { 0.0 },
        max_gap_mm: if max_gap.is_finite() { max_gap } else { 0.0 },
    })
}

/// One manually placed tapered baguette between two curves (`LAMYNUS-L3-04-11-004`).
///
/// Point A lies on curve `a` and Point B lies on curve `b` as independent arc-length fractions,
/// so the baguette bridges directly across the two curves from `pa` to `pb`. Its length is the
/// span `|pb - pa|`, its bottom width sits at `pa` (`params.section.width_mm`) and its top width
/// sits at `pb` (`width_bottom * params.taper`, or equal when `params.straight`).
pub fn tapered_baguette(
    a: &Curve,
    b: &Curve,
    params: &ChannelParams,
    limits: &Limits,
) -> Result<ChannelGem> {
    params.validate()?;
    let total_a = curve_ops::arc_length(a, limits)?;
    let total_b = curve_ops::arc_length(b, limits)?;
    if !total_a.is_finite() || total_a <= 1.0e-9 || !total_b.is_finite() || total_b <= 1.0e-9 {
        return Err(Error::Invalid("channel curve length"));
    }
    let fa = curve_ops::parameter_at_length(a, total_a * params.point_a, limits)?;
    let fb = curve_ops::parameter_at_length(b, total_b * params.point_b, limits)?;
    let pa = curve_ops::point_at(a, fa, limits)?;
    let pb = curve_ops::point_at(b, fb, limits)?;
    let ta = curve_ops::tangent_at(a, fa, limits)?;
    let tb = curve_ops::tangent_at(b, fb, limits)?;
    let span = sub(pb, pa);
    let length = norm(span);
    if !length.is_finite() || length <= 1.0e-9 {
        return Err(Error::Invalid("tapered baguette length"));
    }
    let center = mul(add(pa, pb), 0.5);
    let x = unit(span, "tapered baguette span")?;
    let raw_tangent = add(ta, tb);
    let hint = if norm(raw_tangent) > 1.0e-9 {
        raw_tangent
    } else if norm(ta) > 1.0e-9 {
        ta
    } else {
        [0.0, 1.0, 0.0]
    };
    let mut z = cross(x, hint);
    if norm(z) <= 1.0e-9 {
        let fallback = if x[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        z = cross(x, fallback);
    }
    let mut z = unit(z, "tapered baguette normal")?;
    if z[2] < 0.0 {
        z = mul(z, -1.0);
    }
    if params.flip {
        z = mul(z, -1.0);
    }
    let y = unit(cross(z, x), "tapered baguette width axis")?;
    let width_bottom = params.section.width_mm;
    let width_top = if params.straight {
        width_bottom
    } else {
        width_bottom * params.taper
    };
    let spec = if params.straight || (width_top - width_bottom).abs() <= 1.0e-6 {
        params
            .section
            .clone()
            .set_girdle_mm(length, width_bottom)?
    } else {
        tapered_spec(&params.section, length, width_bottom, width_top)?
    };
    let table_z = params.section.girdle_mm * 0.5 + params.section.crown_height_mm;
    let origin = if params.gem_top {
        sub(center, mul(z, table_z))
    } else {
        center
    };
    let transform = frame_transform(origin, x, y, z)?;
    Ok(ChannelGem {
        instance: GemInstance {
            spec,
            placement: transform,
            label: format!("Tapered {}", params.section.shape.label()),
        },
        gap_mm: length,
        station: 0.5 * (params.point_a + params.point_b),
        length_mm: length,
    })
}

/// Lay stones that touch both bounding curves (`LAMYNUS-L3-04-11-005`).
///
/// For round stones following the wall gap (`!params.straight`), each stone's diameter equals the
/// local wall gap and the step to the next stone advances by `0.5 * d_i + spacing + 0.5 * d_{i+1}`
/// along the centerline so graduated stones never overlap on converging or diverging walls.
/// `Mode=Spacing/Shape` is represented by `auto_spacing`: on (`Shape`), residual slack is
/// distributed across gaps so the last stone ends at the end of the walls; off (`Spacing`), the
/// requested spacing is honoured exactly.
pub fn gems_between_curves(
    a: &Curve,
    b: &Curve,
    params: &ChannelParams,
    limits: &Limits,
) -> Result<ChannelLayout> {
    params.validate()?;
    if params.point_b <= params.point_a {
        return Err(Error::Invalid("channel range"));
    }
    if params.straight || !params.section.shape.is_round() {
        return baguette_channel(a, b, params, limits);
    }
    const SAMPLES: usize = 128;
    let mut fracs = Vec::with_capacity(SAMPLES + 1);
    let mut gaps = Vec::with_capacity(SAMPLES + 1);
    let mut arcs = Vec::with_capacity(SAMPLES + 1);
    let mut prev_center: Option<Point3> = None;
    let mut accum = 0.0;
    for step in 0..=SAMPLES {
        let f = params.point_a + (params.point_b - params.point_a) * step as f64 / SAMPLES as f64;
        let (pa, pb, _, _, gap) = channel_point(a, b, f, limits)?;
        let center = mul(add(pa, pb), 0.5);
        if let Some(prev) = prev_center {
            accum += norm(sub(center, prev));
        }
        prev_center = Some(center);
        fracs.push(f);
        gaps.push(gap);
        arcs.push(accum);
    }
    let total = accum;
    if !total.is_finite() || total <= 1.0e-9 {
        return Err(Error::Invalid("channel curve length"));
    }
    let sample_at = |s: f64| -> (f64, f64) {
        let s = s.clamp(0.0, total);
        let idx = arcs.partition_point(|&v| v < s);
        if idx == 0 {
            return (fracs[0], gaps[0]);
        }
        if idx >= arcs.len() {
            return (*fracs.last().unwrap(), *gaps.last().unwrap());
        }
        let s0 = arcs[idx - 1];
        let s1 = arcs[idx];
        let t = if s1 - s0 > 1.0e-12 {
            (s - s0) / (s1 - s0)
        } else {
            0.0
        };
        (
            fracs[idx - 1] + (fracs[idx] - fracs[idx - 1]) * t,
            gaps[idx - 1] + (gaps[idx] - gaps[idx - 1]) * t,
        )
    };
    let step_stations = |spacing: f64, limit: Option<usize>| -> Result<Vec<(f64, f64, f64)>> {
        let mut s0 = if params.middle {
            0.0
        } else {
            let mut s = 0.5 * sample_at(0.0).1;
            for _ in 0..6 {
                s = (0.5 * sample_at(s).1).clamp(0.0, total);
            }
            s
        };
        let (f0, d0) = sample_at(s0);
        if !params.middle && s0 + 0.5 * d0 > total + 1.0e-6 {
            return Err(Error::Invalid("channel is shorter than one stone"));
        }
        if s0 > total + 1.0e-6 {
            return Err(Error::Invalid("channel is shorter than one stone"));
        }
        s0 = s0.clamp(0.0, total);
        let mut out = vec![(s0, f0, d0)];
        loop {
            if let Some(max_count) = limit
                && out.len() >= max_count
            {
                break;
            }
            let (s_curr, _, d_curr) = *out.last().unwrap();
            let mut s_next = s_curr + d_curr + spacing;
            for _ in 0..6 {
                let d_est = sample_at(s_next.min(total)).1;
                s_next = s_curr + 0.5 * d_curr + spacing + 0.5 * d_est;
            }
            if s_next <= s_curr + 1.0e-9 {
                break;
            }
            let (f_next, d_next) = sample_at(s_next);
            if limit.is_none() && s_next + 0.5 * d_next > total + 1.0e-6 {
                break;
            }
            if s_next > total + 1.0e-6 {
                break;
            }
            if out.len() >= MAX_ACCENTS {
                return Err(Error::Budget("channel stone count"));
            }
            out.push((s_next, f_next, d_next));
        }
        Ok(out)
    };
    let mut stations = step_stations(params.spacing_mm, None)?;
    if params.auto_spacing && stations.len() > 1 {
        let count = stations.len();
        let (s_last, _, d_last) = *stations.last().unwrap();
        let slack = total - (s_last + 0.5 * d_last);
        if slack > 1.0e-6 {
            let mut lo = params.spacing_mm;
            let mut hi = params.spacing_mm + (slack / (count - 1) as f64) * 2.0 + 1.0;
            for _ in 0..18 {
                let mid = 0.5 * (lo + hi);
                let trial = step_stations(mid, Some(count))?;
                let end_edge = if trial.len() < count {
                    total + 1.0
                } else {
                    let (sl, _, dl) = *trial.last().unwrap();
                    sl + 0.5 * dl
                };
                if end_edge > total {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            let adjusted = step_stations(lo, Some(count))?;
            if adjusted.len() == count {
                stations = adjusted;
            }
        }
    }
    let mut gems = Vec::with_capacity(stations.len());
    let mut min_gap = f64::INFINITY;
    let mut max_gap = f64::NEG_INFINITY;
    for (_, fraction, diameter) in stations {
        let gem = channel_gem(params, fraction, a, b, diameter, None, limits)?;
        min_gap = min_gap.min(gem.gap_mm);
        max_gap = max_gap.max(gem.gap_mm);
        gems.push(gem);
    }
    Ok(ChannelLayout {
        params: params.clone(),
        gems,
        total_length_mm: total,
        min_gap_mm: if min_gap.is_finite() { min_gap } else { 0.0 },
        max_gap_mm: if max_gap.is_finite() { max_gap } else { 0.0 },
    })
}

/* ------------------------------- orient to gem ---------------------------- */

/// Options of Orient to Gem (`LAMYNUS-L3-04-11-006`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrientOptions {
    /// Scale a companion modeled for a 10 mm reference gem to the target gem length.
    pub scale_to_gem: bool,
    /// Offset of the object origin in the gem frame, in mm.
    pub offset_mm: [f64; 3],
}

impl Default for OrientOptions {
    fn default() -> Self {
        Self {
            scale_to_gem: true,
            offset_mm: [0.0, 0.0, 0.0],
        }
    }
}

/// Orient a companion object to a gem frame (`LAMYNUS-L3-04-11-006`).
///
/// The input placement is expressed in the reference frame at F4. Its offsets, orientation and
/// scale are carried into the gem frame, so companion objects keep their relative arrangement.
pub fn orient_to_gem(
    gem: &GemInstance,
    object: &Transform,
    options: &OrientOptions,
) -> Result<Transform> {
    gem.spec.validate()?;
    object.validate()?;
    for value in options.offset_mm {
        finite(value, "orient offset")?;
    }
    let basis = gem.basis();
    let origin = position_of(&gem.placement);
    let mut position = origin;
    for (axis, offset) in basis.iter().zip(options.offset_mm) {
        position = add(position, mul(*axis, offset));
    }
    for axis in &basis {
        if axis.iter().any(|value| !value.is_finite()) {
            return Err(Error::Invalid("orient gem basis"));
        }
    }
    let frame = frame_transform(position, basis[0], basis[1], basis[2])?;
    if options.scale_to_gem {
        let scale = gem.spec.length_mm / 10.0;
        frame.compose(Transform::scale([scale; 3])?)?.compose(*object)
    } else {
        frame.compose(*object)
    }
}

/* ------------------------------ feature record ---------------------------- */

/// The layout family recorded on a center stone or a pair of curves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "layout", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClusterKind {
    Halo { params: HaloParams },
    Cluster { params: ClusterParams },
    Channel { params: ChannelParams },
}

impl ClusterKind {
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Halo { .. } => "halo",
            Self::Cluster { .. } => "cluster",
            Self::Channel { .. } => "channel",
        }
    }
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Halo { params } => params.validate(),
            Self::Cluster { params } => params.validate(),
            Self::Channel { params } => params.validate(),
        }
    }
}

/// The persisted editable halo/cluster/baguette feature (`LAMYNUS-L3-04-11-007`).
///
/// The record stores the typed parameters, the source objects and the ordered child gem ids.
/// Re-running the builder reads this record, regenerates the plan and matches children by
/// position in `accents`, which keeps the ids of the stones that still exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelBuilder { Channel, Tapered, Between }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterFeature {
    pub version: u32,
    /// The center stone for a halo or a cluster.
    pub center: Option<ObjectId>,
    /// The two wall curves for a channel layout.
    pub curves: [Option<ObjectId>; 2],
    /// Ordered child gem ids, one per accent instance.
    pub accents: Vec<GemId>,
    /// Optional generated metal entities (halo rail/prongs, cluster under-bezels/prongs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metal_objects: Vec<ObjectId>,
    /// Construction profile generated by the explicit Edge Gems stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_profile_object: Option<ObjectId>,
    pub kind: ClusterKind,
    /// Distinguishes the three channel commands that share the same parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_builder: Option<ChannelBuilder>,
}

impl ClusterFeature {
    pub fn new(kind: ClusterKind, center: Option<ObjectId>, curves: [Option<ObjectId>; 2]) -> Self {
        Self {
            version: CLUSTER_SCHEMA_VERSION,
            center,
            curves,
            accents: Vec::new(),
            metal_objects: Vec::new(),
            edge_profile_object: None,
            kind,
            channel_builder: None,
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.version != CLUSTER_SCHEMA_VERSION {
            return Err(Error::Invalid("cluster feature version"));
        }
        self.kind.validate()?;
        if let Some(profile) = self.edge_profile_object {
            if !matches!(self.kind, ClusterKind::Cluster { .. }) || profile.is_nil()
                || self.center == Some(profile) || self.metal_objects.contains(&profile)
                || self.accents.iter().any(|id| id.object() == profile) {
                return Err(Error::Invalid("cluster edge profile object"));
            }
        }
        if self.channel_builder.is_some() && !matches!(self.kind, ClusterKind::Channel { .. }) {
            return Err(Error::Invalid("channel builder on non-channel feature"));
        }
        if matches!(self.kind, ClusterKind::Channel { .. }) {
            if self.curves.iter().any(Option::is_none) {
                return Err(Error::Invalid("channel feature curves"));
            }
        } else if self.center.is_none() {
            return Err(Error::Invalid("cluster feature center"));
        }
        if self.accents.len() > MAX_ACCENTS {
            return Err(Error::Budget("cluster feature accents"));
        }
        if self.accents.iter().any(|id| id.is_nil()) {
            return Err(Error::Invalid("cluster feature gem id"));
        }
        let mut seen = std::collections::BTreeSet::new();
        if self.accents.iter().any(|id| !seen.insert(*id)) {
            return Err(Error::Invalid("cluster feature duplicate gem id"));
        }
        Ok(())
    }
    pub fn to_json(&self) -> Result<String> {
        self.validate()?;
        serde_json::to_string(self).map_err(|_| Error::Invalid("cluster feature json"))
    }
    pub fn from_json(text: &str) -> Result<Self> {
        let feature: Self =
            serde_json::from_str(text).map_err(|_| Error::Invalid("cluster feature json"))?;
        feature.validate()?;
        Ok(feature)
    }
    pub fn to_extension(&self) -> Result<Extension> {
        Extension::new(self.version, self.to_json()?)
    }
    pub fn from_extension(extension: &Extension) -> Result<Self> {
        if extension.version != CLUSTER_SCHEMA_VERSION {
            return Err(Error::Invalid("cluster feature extension version"));
        }
        Self::from_json(&extension.payload)
    }
}

/* ------------------------- halo / cluster metalwork ----------------------- */

fn append_mesh(target: &mut crate::geometry::Mesh, piece: &crate::geometry::Mesh) {
    let base = target.vertices.len() as u32;
    target.vertices.extend_from_slice(&piece.vertices);
    for face in &piece.faces {
        target
            .faces
            .push(face.iter().map(|&idx| idx + base).collect());
    }
}

/// Build a closed domed prong along local +Z from `z_bottom` to `z_top`, transformed into `frame`.
fn build_domed_prong(
    position: Point3,
    axis: Point3,
    z_bottom: f64,
    z_top: f64,
    base_radius: f64,
    top_radius: f64,
    dome: f64,
) -> Result<crate::geometry::Mesh> {
    let base_r = base_radius.max(0.08);
    let top_r = top_radius.max(0.08);
    let cap = (dome.clamp(0.0, 1.0) * top_r).min((z_top - z_bottom) * 0.45);
    let shoulder = (z_top - cap).max(z_bottom + 0.05);
    let mut profile = vec![(0.0, z_bottom), (base_r, z_bottom), (top_r, shoulder)];
    if cap > 1.0e-5 {
        for step in 1..=5 {
            let a = std::f64::consts::FRAC_PI_2 * step as f64 / 5.0;
            profile.push((top_r * a.cos(), shoulder + cap * a.sin()));
        }
    } else {
        profile.push((0.0, z_top));
    }
    let mut mesh = crate::settings::revolve_profile(&profile, 16)?;
    let frame = crate::settings::Frame::from_axis(position, axis, [1.0, 0.0, 0.0])?;
    for v in &mut mesh.vertices {
        *v = frame.point(*v)?;
    }
    Ok(mesh)
}

/// Build a closed hollow rectangular-section elliptical ring in the center stone's local frame.
fn build_closed_ring_tube(
    origin: Point3,
    basis: [Point3; 3],
    inner_semi: [f64; 2],
    outer_semi: [f64; 2],
    z_bottom: f64,
    z_top: f64,
    segments: usize,
) -> Result<crate::geometry::Mesh> {
    if inner_semi[0] <= 0.05
        || inner_semi[1] <= 0.05
        || outer_semi[0] <= inner_semi[0] + 0.02
        || outer_semi[1] <= inner_semi[1] + 0.02
        || z_top <= z_bottom + 0.02
    {
        return Err(Error::Invalid("halo/cluster metal ring dimensions"));
    }
    let mut vertices = Vec::with_capacity(segments * 4);
    for i in 0..segments {
        let a = std::f64::consts::TAU * i as f64 / segments as f64;
        let (s, c) = a.sin_cos();
        let pts = [
            [inner_semi[0] * c, inner_semi[1] * s, z_bottom],
            [outer_semi[0] * c, outer_semi[1] * s, z_bottom],
            [outer_semi[0] * c, outer_semi[1] * s, z_top],
            [inner_semi[0] * c, inner_semi[1] * s, z_top],
        ];
        for p in pts {
            vertices.push(map_local(origin, basis, p));
        }
    }
    let mut faces = Vec::with_capacity(segments * 8);
    for i in 0..segments {
        let next = (i + 1) % segments;
        let a = (i * 4) as u32;
        let b = (next * 4) as u32;
        for edge in 0..4u32 {
            let e2 = (edge + 1) % 4;
            let (v00, v01, v10, v11) = (a + edge, a + e2, b + edge, b + e2);
            faces.push(vec![v00, v10, v11]);
            faces.push(vec![v00, v11, v01]);
        }
    }
    Ok(crate::geometry::Mesh {
        vertices,
        faces,
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    })
}

/// Build closed halo rail and shared accent prong meshes from a computed [`HaloLayout`].
pub fn halo_metal_meshes(
    center: &GemInstance,
    layout: &HaloLayout,
) -> Result<Vec<(String, crate::geometry::Mesh)>> {
    let params = &layout.params;
    if !params.build_metal || layout.accents.is_empty() {
        return Ok(Vec::new());
    }
    let origin = position_of(&center.placement);
    let basis = center.basis();
    let half_w = params.accent.width_mm * 0.5;
    let inner_offset = half_w + params.channel_spacing_mm + params.inner_wall_mm.max(0.15);
    let outer_offset = half_w + params.channel_spacing_mm + params.outer_wall_mm.max(0.15);
    let inner_semi = [
        (layout.radius_mm[0] - inner_offset).max(0.2),
        (layout.radius_mm[1] - inner_offset).max(0.2),
    ];
    let outer_semi = [
        (layout.radius_mm[0] + outer_offset).max(inner_semi[0] + 0.3),
        (layout.radius_mm[1] + outer_offset).max(inner_semi[1] + 0.3),
    ];
    let z_ref = params.placement_mm + params.height_offset_mm;
    let z_bottom = z_ref - params.profile_height_mm.max(0.45);
    let z_top = z_ref + params.channel_wall_height_mm.max(0.12);
    let rail = build_closed_ring_tube(origin, basis, inner_semi, outer_semi, z_bottom, z_top, 48)?;

    let mut prongs = crate::geometry::Mesh {
        vertices: Vec::new(),
        faces: Vec::new(),
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    };
    let n = layout.accents.len();
    let top_r = (params.spacing_mm * 0.45 + params.gem_nudge_mm * 0.25).clamp(0.16, 0.7);
    let base_r = (top_r * (1.0 + params.prong_taper * 0.35)).clamp(0.12, 1.0);
    let z_prong_top =
        params.accent.girdle_mm * 0.5 + params.accent.crown_height_mm + params.prong_height_offset_mm;
    let z_prong_bottom = -(params.accent.pavilion_depth_mm + params.prong_vertical_mm + 0.35);
    for i in 0..n {
        let a = &layout.accents[i];
        let b = &layout.accents[(i + 1) % n];
        let pa = position_of(&a.placement);
        let pb = position_of(&b.placement);
        let mid = mul(add(pa, pb), 0.5);
        let avg_up = unit(add(a.basis()[2], b.basis()[2]), "halo prong axis")
            .unwrap_or_else(|_| a.basis()[2]);
        let radial = unit(add(a.basis()[0], b.basis()[0]), "halo prong radial")
            .unwrap_or_else(|_| a.basis()[0]);
        let spread = (half_w * 0.72 + params.edge_nudge_mm).max(0.15);
        for sign in [-1.0, 1.0] {
            let site = add(mid, mul(radial, sign * spread));
            if let Ok(piece) = build_domed_prong(
                site,
                avg_up,
                z_prong_bottom,
                z_prong_top,
                base_r,
                top_r,
                params.prong_dome,
            ) {
                append_mesh(&mut prongs, &piece);
            }
        }
    }
    let mut out = vec![("Halo Rail".to_owned(), rail)];
    if !prongs.faces.is_empty() {
        out.push(("Halo Prongs".to_owned(), prongs));
    }
    Ok(out)
}

/// Build Cluster Step 2 under-bezel seat rings beneath center and accent stones.
pub fn cluster_under_bezel_meshes<'a>(
    center: impl Into<Option<&'a GemInstance>>,
    layout: &ClusterLayout,
) -> Result<Vec<(String, crate::geometry::Mesh)>> {
    let params = &layout.params;
    if !params.build_under_bezels {
        return Ok(Vec::new());
    }
    let mut combined = crate::geometry::Mesh {
        vertices: Vec::new(),
        faces: Vec::new(),
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    };
    if let Some(section) = &params.bezel_section {
        section.validate()?;
        let profile = ClusterBezelSection::find(&section.profile)?;
        for gem in &layout.accents {
            let rx = gem.spec.length_mm * section.diameter_percent / 200.0;
            let ry = gem.spec.width_mm * section.diameter_percent / 200.0;
            let height = gem.spec.depth_mm() * section.height_percent / 100.0;
            let top = -section.girdle_distance_mm;
            // Preserve an open bore when the requested stone diameter is very small.
            let wall_fraction = (params.bezel_wall_mm / rx.min(ry)).min(0.5);
            let contour: Vec<_> = profile.points.iter().map(|&(r, z)| {
                (rx * (1.0 - wall_fraction * (1.0 - r)), top - height * (1.0 - z))
            }).collect();
            let mut ring = crate::settings::triangulate_mesh(
                &crate::settings::revolve_profile(&contour, 32)?
            )?;
            for vertex in &mut ring.vertices {
                vertex[1] *= ry / rx;
                *vertex = gem.placement.point(*vertex)?;
            }
            append_mesh(&mut combined, &ring);
        }
    } else {
        // Drawings and macros using the original fixed-mm parameters also seat the centre.
        for gem in center.into().into_iter().chain(layout.accents.iter()) {
            let pos = position_of(&gem.placement);
            let basis = gem.basis();
            let rx = gem.spec.length_mm * 0.5;
            let ry = gem.spec.width_mm * 0.5;
            let inner = [(rx - 0.14).max(0.15), (ry - 0.14).max(0.15)];
            let outer = [rx + params.bezel_wall_mm, ry + params.bezel_wall_mm];
            let z_top = -gem.spec.girdle_mm * 0.5;
            let z_bottom = z_top - params.bezel_height_mm;
            if let Ok(ring) = build_closed_ring_tube(pos, basis, inner, outer, z_bottom, z_top, 24) {
                append_mesh(&mut combined, &ring);
            }
        }
    }
    if combined.faces.is_empty() {
        Ok(Vec::new())
    } else {
        Ok(vec![("Cluster Under Bezels".to_owned(), combined)])
    }
}

/// Build Cluster Step 3 prong work around center and accent stones.
pub fn cluster_prong_meshes<'a>(
    center: impl Into<Option<&'a GemInstance>>,
    layout: &ClusterLayout,
) -> Result<Vec<(String, crate::geometry::Mesh)>> {
    let params = &layout.params;
    if !params.build_prongs {
        return Ok(Vec::new());
    }
    let mut combined = crate::geometry::Mesh {
        vertices: Vec::new(),
        faces: Vec::new(),
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    };
    let radius = params.prong_diameter_mm * 0.5;
    if let Some(center) = center.into() {
        let center_pos = position_of(&center.placement);
        let center_basis = center.basis();
        let center_r = center.spec.length_mm.max(center.spec.width_mm) * 0.5 + radius * 0.45;
        let center_top = center.spec.girdle_mm * 0.5 + center.spec.crown_height_mm + 0.25;
        let center_bot = center_top - params.prong_height_mm.max(center.spec.depth_mm() * 0.8);
        for corner in 0..4 {
            let a = std::f64::consts::FRAC_PI_4 + std::f64::consts::FRAC_PI_2 * corner as f64;
            let site = map_local(center_pos, center_basis, [center_r * a.cos(), center_r * a.sin(), 0.0]);
            if let Ok(piece) = build_domed_prong(site, center_basis[2], center_bot, center_top, radius, radius * 0.9, 0.7) {
                append_mesh(&mut combined, &piece);
            }
        }
    }
    let accent_r = params.accent.length_mm * 0.5 + radius * 0.4;
    let accent_top = params.accent.girdle_mm * 0.5 + params.accent.crown_height_mm + 0.15;
    let accent_bot = accent_top - params.prong_height_mm;
    for gem in &layout.accents {
        let pos = position_of(&gem.placement);
        let basis = gem.basis();
        for angle_deg in [-35.0_f64, 35.0_f64] {
            let (s, c) = angle_deg.to_radians().sin_cos();
            let offset = add(mul(basis[0], accent_r * c), mul(basis[1], accent_r * s));
            let site = add(pos, offset);
            if let Ok(piece) = build_domed_prong(site, basis[2], accent_bot, accent_top, radius * 0.85, radius * 0.75, 0.7) {
                append_mesh(&mut combined, &piece);
            }
        }
    }
    if combined.faces.is_empty() {
        Ok(Vec::new())
    } else {
        Ok(vec![("Cluster Prongs".to_owned(), combined)])
    }
}

/* ---------------------------------- tests --------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve_build;
    use crate::gem::build_mesh;

    fn round(diameter: f64) -> GemSpec {
        GemSpec::round(diameter, diameter * 0.61).unwrap()
    }
    fn baguette(length: f64, width: f64) -> GemSpec {
        GemSpec::baguette(length, width, 0.0, width * 0.55, 0.15).unwrap()
    }
    fn center() -> GemInstance {
        GemInstance::at(round(6.5), [0.0, 0.0, 0.0]).unwrap()
    }

    #[test]
    fn halo_ring_is_closed_and_keeps_the_requested_gap() {
        let mut params = HaloParams::new(round(1.3)).unwrap();
        params.spacing_mm = 0.3;
        params.spacing_from_center_mm = 0.5;
        let layout = halo_layout(&center(), &params).unwrap();
        assert!(layout.accents.len() >= 8, "{}", layout.accents.len());
        assert!(layout.realized_spacing_mm >= 0.3 - 1.0e-6);
        for (index, accent) in layout.accents.iter().enumerate() {
            build_mesh(&accent.spec).unwrap();
            accent.placement.validate().unwrap();
            assert!(accent.placement.0[2][3].abs() < 1.0e-9);
            if index > 0 {
                let previous = position_of(&layout.accents[index - 1].placement);
                assert!(
                    norm(sub(position_of(&accent.placement), previous)) > params.accent.length_mm
                );
            }
        }
    }

    #[test]
    fn a_halo_with_too_many_accents_is_refused() {
        let mut params = HaloParams::new(round(1.3)).unwrap();
        params.count = Some(60);
        let error = halo_layout(&center(), &params).unwrap_err();
        assert!(format!("{error}").contains("spacing"));
    }

    #[test]
    fn cluster_offsets_and_start_point_move_the_ring() {
        let mut params = ClusterParams::new(round(1.3)).unwrap();
        params.xy_offset_mm = 1.0;
        params.z_offset_mm = 0.5;
        params.count = Some(10);
        params.start = ClusterStart::Top;
        let layout = cluster_layout(&center(), &params).unwrap();
        assert_eq!(layout.accents.len(), 10);
        let first = position_of(&layout.accents[0].placement);
        assert!((first[2] + 0.5).abs() < 1.0e-9);
        assert!(layout.ring_radii_mm[0] > 3.25 + 1.0);
    }

    #[test]
    fn a_channel_keeps_the_gap_and_tapers() {
        let limits = Limits::default();
        let a = curve_build::polyline(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]).unwrap();
        let b = curve_build::polyline(&[[0.0, 3.0, 0.0], [10.0, 2.0, 0.0]]).unwrap();
        let mut params = ChannelParams::new(baguette(4.0, 1.5)).unwrap();
        params.taper = 0.5;
        let layout = baguette_channel(&a, &b, &params, &limits).unwrap();
        assert!(!layout.gems.is_empty());
        assert!(layout.min_gap_mm >= 2.0 - 1.0e-9);
        assert!(layout.max_gap_mm <= 3.0 + 1.0e-9);
        let first = &layout.gems[0];
        build_mesh(&first.instance.spec).unwrap();
    }

    #[test]
    fn a_zero_gap_channel_is_refused() {
        let limits = Limits::default();
        let a = curve_build::polyline(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]).unwrap();
        let b = curve_build::polyline(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]).unwrap();
        let params = ChannelParams::new(baguette(4.0, 1.5)).unwrap();
        let error = baguette_channel(&a, &b, &params, &limits).unwrap_err();
        assert!(format!("{error}").contains("touch") || format!("{error}").contains("length"));
    }

    #[test]
    fn orient_to_gem_uses_the_gem_axes() {
        let gem = GemInstance::at(round(6.5), [1.0, 2.0, 3.0])
            .unwrap()
            .with_rotation([10.0, 20.0, 30.0])
            .unwrap();
        let object = Transform::translation([9.0, 9.0, 9.0]);
        let transform = orient_to_gem(&gem, &object, &OrientOptions { scale_to_gem: false, ..Default::default() }).unwrap();
        let basis = gem.basis();
        for (axis, direction) in basis.iter().enumerate() {
            for (row, value) in direction.iter().enumerate() {
                assert!((transform.0[row][axis] - value).abs() < 1.0e-9);
            }
        }
        let expected = gem.placement.point([9.0, 9.0, 9.0]).unwrap();
        for (actual, expected) in position_of(&transform).iter().zip(expected) {
            assert!((actual - expected).abs() < 1.0e-9);
        }
    }

    #[test]
    fn orient_to_gem_preserves_object_offset_and_shape_in_gem_frame() {
        let gem = GemInstance::at(round(6.5), [10.0, 20.0, 3.0]).unwrap()
            .with_rotation([0.0, 0.0, 90.0]).unwrap();
        let object = Transform::translation([2.0, 1.0, 0.0])
            .compose(Transform::scale([2.0, 3.0, 1.0]).unwrap()).unwrap();
        let result = orient_to_gem(&gem, &object, &OrientOptions { scale_to_gem: false, ..Default::default() }).unwrap();
        for (point, expected) in [([0., 0., 0.], [9., 22., 3.]),
            ([1., 0., 0.], [9., 24., 3.]), ([0., 1., 0.], [6., 22., 3.])] {
            for (actual, expected) in result.point(point).unwrap().into_iter().zip(expected) {
                assert!((actual - expected).abs() < 1.0e-9);
            }
        }
    }

    #[test]
    fn the_feature_record_roundtrips_and_rejects_duplicate_ids() {
        let mut params = HaloParams::new(round(1.3)).unwrap();
        params.spacing_mm = 0.4;
        let kind = ClusterKind::Halo { params };
        let mut feature = ClusterFeature::new(kind, Some(ObjectId::new()), [None, None]);
        feature.accents.push(GemId::new());
        let text = feature.to_json().unwrap();
        let read = ClusterFeature::from_json(&text).unwrap();
        assert_eq!(read, feature);
        assert_eq!(
            ClusterFeature::from_extension(&feature.to_extension().unwrap()).unwrap(),
            feature
        );
        let mut broken = feature.clone();
        broken.accents.push(broken.accents[0]);
        let error = broken.to_json().unwrap_err();
        assert!(format!("{error}").contains("duplicate"));
    }

    #[test]
    fn a_shape_override_ring_is_circular_and_keeps_the_center_size() {
        let mut params = HaloParams::new(round(1.3)).unwrap();
        params.match_shape = false;
        let layout = halo_layout(&center(), &params).unwrap();
        assert!((layout.radius_mm[0] - layout.radius_mm[1]).abs() < 1.0e-9);
    }
}
