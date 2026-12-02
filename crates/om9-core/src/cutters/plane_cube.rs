// SPDX-License-Identifier: LGPL-2.1-or-later
//! Plane & Cube Cutters (`BuilderPlaneandCubeCutters`, manual book 2 pp. 288–290).
//!
//! Creates F4-oriented Cutting Planes (`X`, `Y`, `Z`), Half Cube Cutters (`-X`, `+X`, `-Y`, `+Y`,
//! `-Z`, `+Z`), and Quarter Cutters (`X/Y/Z` × `Quad 1..4`) for Boolean cuts and splits.
use crate::{
    Error, Result,
    cutters::{solid, volume_mm3},
    geometry::{Mesh, Point3},
};

/// The four Looking-Down / Through-Finger quadrants (manual pp. 289–290).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutterQuad {
    /// Upper-right (`+a, +b`).
    #[default]
    Q1,
    /// Upper-left (`-a, +b`).
    Q2,
    /// Lower-left (`-a, -b`).
    Q3,
    /// Lower-right (`+a, -b`).
    Q4,
}

impl CutterQuad {
    pub const ALL: [Self; 4] = [Self::Q1, Self::Q2, Self::Q3, Self::Q4];

    pub fn label(self) -> &'static str {
        match self {
            Self::Q1 => "Quad 1",
            Self::Q2 => "Quad 2",
            Self::Q3 => "Quad 3",
            Self::Q4 => "Quad 4",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Q1 => "Q1 (+,+)",
            Self::Q2 => "Q2 (-,+)",
            Self::Q3 => "Q3 (-,-)",
            Self::Q4 => "Q4 (+,-)",
        }
    }

    pub fn signs(self) -> (f64, f64) {
        match self {
            Self::Q1 => (1.0, 1.0),
            Self::Q2 => (-1.0, 1.0),
            Self::Q3 => (-1.0, -1.0),
            Self::Q4 => (1.0, -1.0),
        }
    }

    pub fn from_tag(tag: &str) -> Result<Self> {
        match tag.trim().to_ascii_lowercase().replace([' ', '-', '_'], "").as_str() {
            "1" | "q1" | "quad1" => Ok(Self::Q1),
            "2" | "q2" | "quad2" => Ok(Self::Q2),
            "3" | "q3" | "quad3" => Ok(Self::Q3),
            "4" | "q4" | "quad4" => Ok(Self::Q4),
            _ => Err(Error::Invalid("cutter quadrant")),
        }
    }
}

/// Every Plane & Cube cutter shape oriented around F4 (manual pp. 288–290).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaneCubeKind {
    PlaneX,
    PlaneY,
    PlaneZ,
    HalfCubeNegX,
    #[default]
    HalfCubePosX,
    HalfCubeNegY,
    HalfCubePosY,
    HalfCubeNegZ,
    HalfCubePosZ,
    QuarterX(CutterQuad),
    QuarterY(CutterQuad),
    QuarterZ(CutterQuad),
}

impl PlaneCubeKind {
    pub const PLANES: [Self; 3] = [Self::PlaneX, Self::PlaneY, Self::PlaneZ];
    pub const HALF_CUBES: [Self; 6] = [
        Self::HalfCubeNegX,
        Self::HalfCubePosX,
        Self::HalfCubeNegY,
        Self::HalfCubePosY,
        Self::HalfCubeNegZ,
        Self::HalfCubePosZ,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PlaneX => "X Plane Cutter",
            Self::PlaneY => "Y Plane Cutter",
            Self::PlaneZ => "Z Plane Cutter",
            Self::HalfCubeNegX => "-X Half Cube",
            Self::HalfCubePosX => "+X Half Cube",
            Self::HalfCubeNegY => "-Y Half Cube",
            Self::HalfCubePosY => "+Y Half Cube",
            Self::HalfCubeNegZ => "-Z Half Cube",
            Self::HalfCubePosZ => "+Z Half Cube",
            Self::QuarterX(q) => match q {
                CutterQuad::Q1 => "X Quarter Q1",
                CutterQuad::Q2 => "X Quarter Q2",
                CutterQuad::Q3 => "X Quarter Q3",
                CutterQuad::Q4 => "X Quarter Q4",
            },
            Self::QuarterY(q) => match q {
                CutterQuad::Q1 => "Y Quarter Q1",
                CutterQuad::Q2 => "Y Quarter Q2",
                CutterQuad::Q3 => "Y Quarter Q3",
                CutterQuad::Q4 => "Y Quarter Q4",
            },
            Self::QuarterZ(q) => match q {
                CutterQuad::Q1 => "Z Quarter Q1",
                CutterQuad::Q2 => "Z Quarter Q2",
                CutterQuad::Q3 => "Z Quarter Q3",
                CutterQuad::Q4 => "Z Quarter Q4",
            },
        }
    }

    pub fn is_plane(self) -> bool {
        matches!(self, Self::PlaneX | Self::PlaneY | Self::PlaneZ)
    }

    pub fn axis_quad(self) -> Option<(char, CutterQuad)> {
        match self {
            Self::QuarterX(q) => Some(('X', q)),
            Self::QuarterY(q) => Some(('Y', q)),
            Self::QuarterZ(q) => Some(('Z', q)),
            _ => None,
        }
    }

    pub fn from_tag(tag: &str) -> Result<Self> {
        let key = tag.trim().to_ascii_lowercase().replace([' ', '_'], "");
        match key.as_str() {
            "xplane" | "planex" | "xplanecutter" => Ok(Self::PlaneX),
            "yplane" | "planey" | "yplanecutter" => Ok(Self::PlaneY),
            "zplane" | "planez" | "zplanecutter" => Ok(Self::PlaneZ),
            "-x" | "negx" | "halfcubenegx" | "-xhalfcube" => Ok(Self::HalfCubeNegX),
            "+x" | "posx" | "halfcubeposx" | "+xhalfcube" | "x" => Ok(Self::HalfCubePosX),
            "-y" | "negy" | "halfcubenegy" | "-yhalfcube" => Ok(Self::HalfCubeNegY),
            "+y" | "posy" | "halfcubeposy" | "+yhalfcube" | "y" => Ok(Self::HalfCubePosY),
            "-z" | "negz" | "halfcubenegz" | "-zhalfcube" => Ok(Self::HalfCubeNegZ),
            "+z" | "posz" | "halfcubeposz" | "+zhalfcube" | "z" => Ok(Self::HalfCubePosZ),
            "xquad1" | "xq1" | "quarterxq1" => Ok(Self::QuarterX(CutterQuad::Q1)),
            "xquad2" | "xq2" | "quarterxq2" => Ok(Self::QuarterX(CutterQuad::Q2)),
            "xquad3" | "xq3" | "quarterxq3" => Ok(Self::QuarterX(CutterQuad::Q3)),
            "xquad4" | "xq4" | "quarterxq4" => Ok(Self::QuarterX(CutterQuad::Q4)),
            "yquad1" | "yq1" | "quarteryq1" => Ok(Self::QuarterY(CutterQuad::Q1)),
            "yquad2" | "yq2" | "quarteryq2" => Ok(Self::QuarterY(CutterQuad::Q2)),
            "yquad3" | "yq3" | "quarteryq3" => Ok(Self::QuarterY(CutterQuad::Q3)),
            "yquad4" | "yq4" | "quarteryq4" => Ok(Self::QuarterY(CutterQuad::Q4)),
            "zquad1" | "zq1" | "quarterzq1" => Ok(Self::QuarterZ(CutterQuad::Q1)),
            "zquad2" | "zq2" | "quarterzq2" => Ok(Self::QuarterZ(CutterQuad::Q2)),
            "zquad3" | "zq3" | "quarterzq3" => Ok(Self::QuarterZ(CutterQuad::Q3)),
            "zquad4" | "zq4" | "quarterzq4" => Ok(Self::QuarterZ(CutterQuad::Q4)),
            _ => Err(Error::Invalid("plane cube cutter kind")),
        }
    }
}

/// Parameters for Plane & Cube Cutters.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaneCubeParams {
    pub kind: PlaneCubeKind,
    /// Extent of the box/plane from F4, mm.
    pub size_mm: f64,
    /// Half-slab thickness when splitting with a Cutting Plane via Boolean, mm.
    pub plane_thickness_mm: f64,
    /// World offset from F4, mm.
    pub offset_mm: [f64; 3],
}

impl Default for PlaneCubeParams {
    fn default() -> Self {
        Self {
            kind: PlaneCubeKind::HalfCubePosX,
            size_mm: 40.0,
            plane_thickness_mm: 0.05,
            offset_mm: [0.0; 3],
        }
    }
}

impl PlaneCubeParams {
    pub fn validate(&self) -> Result<()> {
        if !self.size_mm.is_finite() || !(1.0..=500.0).contains(&self.size_mm) {
            return Err(Error::Invalid("plane cube size"));
        }
        if !self.plane_thickness_mm.is_finite() || !(0.005..=10.0).contains(&self.plane_thickness_mm)
        {
            return Err(Error::Invalid("plane thickness"));
        }
        if self.offset_mm.iter().any(|v| !v.is_finite()) {
            return Err(Error::Invalid("plane cube offset"));
        }
        Ok(())
    }
}

/// Built Plane or Cube cutter geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaneCubeBody {
    pub kind: PlaneCubeKind,
    pub mesh: Mesh,
    pub is_solid: bool,
    pub volume_mm3: f64,
    pub bounds: ([f64; 3], [f64; 3]),
    pub summary: String,
}

fn sorted_span(a: f64, b: f64) -> (f64, f64) {
    if a <= b { (a, b) } else { (b, a) }
}

/// Construct a closed watertight axis-aligned box in `[x0, x1] x [y0, y1] x [z0, z1]`.
pub fn closed_box(min: Point3, max: Point3) -> Result<Mesh> {
    let vertices = vec![
        [min[0], min[1], min[2]],
        [max[0], min[1], min[2]],
        [max[0], max[1], min[2]],
        [min[0], max[1], min[2]],
        [min[0], min[1], max[2]],
        [max[0], min[1], max[2]],
        [max[0], max[1], max[2]],
        [min[0], max[1], max[2]],
    ];
    let faces = vec![
        vec![0, 3, 2, 1],
        vec![4, 5, 6, 7],
        vec![0, 1, 5, 4],
        vec![1, 2, 6, 5],
        vec![2, 3, 7, 6],
        vec![3, 0, 4, 7],
    ];
    solid(vertices, faces)
}

/// Compute `(min, max)` bounds for any Half Cube or Quarter Cutter around F4 + `offset_mm`.
pub fn box_bounds(params: &PlaneCubeParams) -> ([f64; 3], [f64; 3]) {
    let s = params.size_mm;
    let t = params.plane_thickness_mm * 0.5;
    let (min, max) = match params.kind {
        PlaneCubeKind::PlaneX => ([-t, -s, -s], [t, s, s]),
        PlaneCubeKind::PlaneY => ([-s, -t, -s], [s, t, s]),
        PlaneCubeKind::PlaneZ => ([-s, -s, -t], [s, s, t]),
        PlaneCubeKind::HalfCubeNegX => ([-s, -s, -s], [0.0, s, s]),
        PlaneCubeKind::HalfCubePosX => ([0.0, -s, -s], [s, s, s]),
        PlaneCubeKind::HalfCubeNegY => ([-s, -s, -s], [s, 0.0, s]),
        PlaneCubeKind::HalfCubePosY => ([-s, 0.0, -s], [s, s, s]),
        PlaneCubeKind::HalfCubeNegZ => ([-s, -s, -s], [s, s, 0.0]),
        PlaneCubeKind::HalfCubePosZ => ([-s, -s, 0.0], [s, s, s]),
        PlaneCubeKind::QuarterX(q) => {
            let (sy, sz) = q.signs();
            let (y0, y1) = sorted_span(0.0, sy * s);
            let (z0, z1) = sorted_span(0.0, sz * s);
            ([-s, y0, z0], [s, y1, z1])
        }
        PlaneCubeKind::QuarterY(q) => {
            let (sx, sz) = q.signs();
            let (x0, x1) = sorted_span(0.0, sx * s);
            let (z0, z1) = sorted_span(0.0, sz * s);
            ([x0, -s, z0], [x1, s, z1])
        }
        PlaneCubeKind::QuarterZ(q) => {
            let (sx, sy) = q.signs();
            let (x0, x1) = sorted_span(0.0, sx * s);
            let (y0, y1) = sorted_span(0.0, sy * s);
            ([x0, y0, -s], [x1, y1, s])
        }
    };
    let off = params.offset_mm;
    (
        [min[0] + off[0], min[1] + off[1], min[2] + off[2]],
        [max[0] + off[0], max[1] + off[1], max[2] + off[2]],
    )
}

/// Build the Plane or Cube cutter body.
///
/// Half Cubes and Quarter Cutters build watertight closed solids; Cutting Planes build a single
/// quad plane mesh (for display/Split) unless `boolean_slab` is requested via `build_plane_slab`.
pub fn build_plane_cube(params: &PlaneCubeParams) -> Result<PlaneCubeBody> {
    params.validate()?;
    let (min, max) = box_bounds(params);
    let s = params.size_mm;
    let off = params.offset_mm;
    if params.kind.is_plane() {
        let vertices = match params.kind {
            PlaneCubeKind::PlaneX => vec![
                [off[0], -s + off[1], -s + off[2]],
                [off[0], s + off[1], -s + off[2]],
                [off[0], s + off[1], s + off[2]],
                [off[0], -s + off[1], s + off[2]],
            ],
            PlaneCubeKind::PlaneY => vec![
                [-s + off[0], off[1], -s + off[2]],
                [s + off[0], off[1], -s + off[2]],
                [s + off[0], off[1], s + off[2]],
                [-s + off[0], off[1], s + off[2]],
            ],
            PlaneCubeKind::PlaneZ => vec![
                [-s + off[0], -s + off[1], off[2]],
                [s + off[0], -s + off[1], off[2]],
                [s + off[0], s + off[1], off[2]],
                [-s + off[0], s + off[1], off[2]],
            ],
            _ => unreachable!(),
        };
        let mesh = Mesh {
            vertices,
            faces: vec![vec![0, 1, 2], vec![0, 2, 3]],
            normals: Vec::new(),
            colors: Vec::new(),
            corner_uvs: Vec::new(),
        };
        let summary = format!("{} ({}×{} mm at F4)", params.kind.label(), s * 2.0, s * 2.0);
        return Ok(PlaneCubeBody {
            kind: params.kind,
            mesh,
            is_solid: false,
            volume_mm3: 0.0,
            bounds: (min, max),
            summary,
        });
    }
    let mesh = closed_box(min, max)?;
    let volume_mm3 = volume_mm3(&mesh)?;
    let summary = format!(
        "{} ({:.1} mm extent · {:.1} mm³)",
        params.kind.label(),
        s,
        volume_mm3
    );
    Ok(PlaneCubeBody {
        kind: params.kind,
        mesh,
        is_solid: true,
        volume_mm3,
        bounds: (min, max),
        summary,
    })
}

/// Build a closed thin slab mesh for Boolean-splitting a solid with a Cutting Plane.
pub fn build_boolean_cutter_solid(params: &PlaneCubeParams) -> Result<Mesh> {
    params.validate()?;
    let (min, max) = box_bounds(params);
    closed_box(min, max)
}
