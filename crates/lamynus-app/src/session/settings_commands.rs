// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix setting-parts commands (`LAMYNUS-L2-04-15`).
//!
//! Eight Builder icons share this one owner: Prong Adder, Prong Editor, Prong On Surface,
//! Metal Piece, Channel Border Curve, Bead On Curve, Bead On Surface and Pull To Rail. They all
//! read the **same** gem objects the gems owner publishes (`lamynus.gem`) and all of them commit
//! through the host transaction, so Undo restores the previous document.
//!
//! The commands are staged: the icon builds a preview and publishes the clickable options; the
//! user edits values and presses Enter (commit) or Cancel (discard). Every prong body carries an
//! `lamynus.settings.prong` payload (the site and the parameters it was built from), which is what
//! makes the editor and the settings mass report associative instead of guessing.
use lamynus_core::{
    gem::{GemRecord, gem_record_in},
    geometry::{Curve, Geometry, Mesh, NurbsSurface, Point3, Transform},
    model::{Entity, Extension, SETTINGS_PRONG_SLOT},
    settings::{
        associative::{FeatureMassPart, settings_mass},
        bead::{
            BeadCurve, BeadDirection, BeadOnCurveParams, BeadOnSurfaceParams, SurfaceBead,
            bead_at_point_normal, bead_on_curve, bead_on_surface, build_bead_bodies,
        },
        channel_border::{ChannelBorder, ChannelBorderParams, ChannelExtension, build_border},
        gems::{GemRow, GemStone, RowShape},
        metal_piece::{
            MetalPiece, MetalPieceMode, MetalPieceParams, build as build_metal_piece,
            build_along_curve as build_metal_along_curve,
            build_with_border as build_metal_with_border,
        },
        prong::{
            EndMode, ProngEdit, ProngFamily, ProngMode, ProngParams, ProngSet, ProngSite,
            SurfaceProngParams,
            build_prong, build_prong_set_with_blend, edit_prong, prong_at_point_normal,
            prong_on_surface, reanchor_to_gem,
        },
        rail::{
            MeshPullReport, PullResult, Rail, RailPullMode, pull_mesh, pull_mesh_conform,
            pull_to_rail,
        },
    },
    transaction::Mutation,
};

use super::measure::{MeasureUnit, Measurement};
use super::*;

/// `Builder > Prong Adder`.
pub const PRONG_BUILDER: &str = "BuilderProngAdder";
/// `Builder > Prong Editor`.
pub const PRONG_EDITOR: &str = "BuilderProngEditor";
/// `Builder > Prong On Surface`.
pub const PRONG_ON_SURFACE: &str = "BuilderProngOnSurface";
/// `Builder > Metal Piece`.
pub const METAL_PIECE: &str = "BuilderMetalPiece";
/// `Builder > Channel Border Curve`.
pub const CHANNEL_BORDER: &str = "BuilderChannelBorderCurve";
/// `Builder > Bead On Curve`.
pub const BEAD_ON_CURVE: &str = "BuilderBeadOnCrv";
/// `Builder > Bead On Surface`.
pub const BEAD_ON_SURFACE: &str = "BuilderBeadOnSurface";
/// `Builder > Pull To Rail`.
pub const PULL_TO_RAIL: &str = "BuilderPullToRail";
/// `SettingsMass` is the mass read-out of the settings features built in this session. It has
/// no icon of its own; the sheet reaches it from the settings workflow, not a toolbar slot.
pub const SETTINGS_MASS: &str = "SettingsMass";

/// The payload slot every committed prong body carries.
pub const PRONG_SLOT: &str = SETTINGS_PRONG_SLOT;
const PAYLOAD_VERSION: u32 = 1;

/// Dedicated Prong UI panel tools (`Setting > Prong Builder`, `Prong Editor`, `Prong on Surface`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum ProngTool {
    Builder,
    Editor,
    OnSurface,
}

impl ProngTool {
    pub fn command(self) -> &'static str {
        match self {
            Self::Builder => PRONG_BUILDER,
            Self::Editor => PRONG_EDITOR,
            Self::OnSurface => PRONG_ON_SURFACE,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Builder => "Prong Builder",
            Self::Editor => "Prong Editor",
            Self::OnSurface => "Prong on Surface",
        }
    }

    pub fn settings_tool(self) -> SettingsTool {
        match self {
            Self::Builder => SettingsTool::ProngBuilder,
            Self::Editor => SettingsTool::ProngEditor,
            Self::OnSurface => SettingsTool::ProngOnSurface,
        }
    }
}

/// Named prong dimension style preset (shared by Prong Builder and Prong on Surface).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProngStylePreset {
    pub name: String,
    pub large_diameter_mm: f64,
    pub small_diameter_mm: f64,
    pub large_height_mm: f64,
    pub small_height_mm: f64,
    pub drop_mm: f64,
    pub nudge: f64,
    pub fillet: f64,
    pub taper: f64,
    pub rotate_deg: f64,
}

impl ProngStylePreset {
    pub fn apply_to_prong_params(&self, params: &mut ProngParams) {
        params.large_diameter_mm = self.large_diameter_mm;
        params.small_diameter_mm = self.small_diameter_mm;
        params.large_height_mm = self.large_height_mm;
        params.small_height_mm = self.small_height_mm;
        params.drop_mm = self.drop_mm;
        params.nudge = self.nudge;
        params.fillet = self.fillet;
        params.taper = self.taper;
        params.rotate_deg = self.rotate_deg;
    }

    pub fn apply_to_surface_params(&self, params: &mut SurfaceProngParams) {
        params.diameter_mm = self.large_diameter_mm;
        params.height_mm = self.large_height_mm;
        params.drop_mm = self.drop_mm;
        params.fillet = self.fillet;
        params.taper = self.taper;
        params.rotate_deg = self.rotate_deg;
    }
}

pub fn default_prong_styles() -> Vec<ProngStylePreset> {
    vec![
        ProngStylePreset {
            name: "Default".to_owned(),
            large_diameter_mm: 1.0,
            small_diameter_mm: 0.8,
            large_height_mm: 1.0,
            small_height_mm: 1.0,
            drop_mm: 0.5,
            nudge: 0.10,
            fillet: 0.0,
            taper: 0.0,
            rotate_deg: 0.0,
        },
        ProngStylePreset {
            name: "Micro Pave".to_owned(),
            large_diameter_mm: 0.55,
            small_diameter_mm: 0.50,
            large_height_mm: 0.55,
            small_height_mm: 0.50,
            drop_mm: 0.25,
            nudge: 0.10,
            fillet: 0.70,
            taper: 0.0,
            rotate_deg: 0.0,
        },
        ProngStylePreset {
            name: "Shared Classic".to_owned(),
            large_diameter_mm: 1.10,
            small_diameter_mm: 0.90,
            large_height_mm: 1.10,
            small_height_mm: 0.95,
            drop_mm: 0.60,
            nudge: 0.12,
            fillet: 0.50,
            taper: 0.05,
            rotate_deg: 0.0,
        },
        ProngStylePreset {
            name: "Cathedral Heavy".to_owned(),
            large_diameter_mm: 1.40,
            small_diameter_mm: 1.10,
            large_height_mm: 1.40,
            small_height_mm: 1.10,
            drop_mm: 0.80,
            nudge: 0.15,
            fillet: 0.65,
            taper: 0.10,
            rotate_deg: 0.0,
        },
        ProngStylePreset {
            name: "Low Dome".to_owned(),
            large_diameter_mm: 0.90,
            small_diameter_mm: 0.75,
            large_height_mm: 0.65,
            small_height_mm: 0.55,
            drop_mm: 0.35,
            nudge: 0.10,
            fillet: 1.0,
            taper: 0.0,
            rotate_deg: 0.0,
        },
        ProngStylePreset {
            name: "Flat Top".to_owned(),
            large_diameter_mm: 1.0,
            small_diameter_mm: 0.80,
            large_height_mm: 1.0,
            small_height_mm: 0.80,
            drop_mm: 0.50,
            nudge: 0.10,
            fillet: 0.0,
            taper: 0.12,
            rotate_deg: 0.0,
        },
    ]
}

fn default_prong_mode(count: usize) -> ProngMode {
    if count == 1 {
        ProngMode::GEM_NORTH_DEFAULT
    } else {
        ProngMode::GEM_FLOW_DEFAULT
    }
}

fn prong_row_ready(count: usize, mode: ProngMode) -> bool {
    count >= 2 || (count == 1 && mode.family() == ProngFamily::GemNorth)
}

pub fn empty_prong_set() -> ProngSet {
    ProngSet {
        sites: Vec::new(),
        bodies: Vec::new(),
        volume_mm3: 0.0,
        min_height_mm: 0.0,
        merged_prongs: 0,
    }
}

/// One setting-parts command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTool {
    ProngBuilder,
    ProngEditor,
    ProngOnSurface,
    MetalPiece,
    ChannelBorder,
    BeadOnCurve,
    BeadOnSurface,
    PullToRail,
}

impl SettingsTool {
    pub const ALL: [(&'static str, SettingsTool); 8] = [
        (PRONG_BUILDER, SettingsTool::ProngBuilder),
        (PRONG_EDITOR, SettingsTool::ProngEditor),
        (PRONG_ON_SURFACE, SettingsTool::ProngOnSurface),
        (METAL_PIECE, SettingsTool::MetalPiece),
        (CHANNEL_BORDER, SettingsTool::ChannelBorder),
        (BEAD_ON_CURVE, SettingsTool::BeadOnCurve),
        (BEAD_ON_SURFACE, SettingsTool::BeadOnSurface),
        (PULL_TO_RAIL, SettingsTool::PullToRail),
    ];

    pub fn feature(self) -> &'static str {
        match self {
            Self::ProngBuilder => PRONG_BUILDER,
            Self::ProngEditor => PRONG_EDITOR,
            Self::ProngOnSurface => PRONG_ON_SURFACE,
            Self::MetalPiece => METAL_PIECE,
            Self::ChannelBorder => CHANNEL_BORDER,
            Self::BeadOnCurve => BEAD_ON_CURVE,
            Self::BeadOnSurface => BEAD_ON_SURFACE,
            Self::PullToRail => PULL_TO_RAIL,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ProngBuilder => "Prong Builder",
            Self::ProngEditor => "Prong Editor",
            Self::ProngOnSurface => "Prong On Surface",
            Self::MetalPiece => "Metal Piece",
            Self::ChannelBorder => "Channel Border Curve",
            Self::BeadOnCurve => "Bead On Curve",
            Self::BeadOnSurface => "Bead On Surface",
            Self::PullToRail => "Pull To Rail",
        }
    }

    pub fn from_feature(feature: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|(id, _)| *id == feature)
            .map(|(_, tool)| tool)
    }
}

/// Whether this module owns the feature id.
pub fn handles_command(feature: &str) -> bool {
    SettingsTool::from_feature(feature).is_some()
}

/// Typed command aliases that reach the same owner.
pub fn from_alias(text: &str) -> Option<&'static str> {
    let wanted = text.trim().to_ascii_lowercase();
    let wanted = match wanted.as_str() {
        "gvprongadder" | "prongbuilder" | "prong builder" | "prongadder" | "prong adder" => PRONG_BUILDER,
        "gvprongeditor" | "prongeditor" | "prong editor" => PRONG_EDITOR,
        "gvprongonsurface" | "prongonsurface" | "prong on surface" => PRONG_ON_SURFACE,
        "gvmetalpiece" | "metalpiece" | "metal piece" | "metalfromgems" => METAL_PIECE,
        "gvchannelborder" | "gvchannelbordercurve" | "channelborder" | "channel border"
        | "channelbordercurve" => CHANNEL_BORDER,
        "gvbeadoncrv" | "beadoncurve" | "bead on curve" | "beadoncrv" | "milgrain" => BEAD_ON_CURVE,
        "gvorientonsurface" | "gvbeadonsurface" | "beadonsurface" | "bead on surface" => BEAD_ON_SURFACE,
        "gvpulltorail" | "pulltorail" | "pull to rail" => PULL_TO_RAIL,
        _ => return None,
    };
    Some(wanted)
}

/// The prong payload stored on a committed prong body.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProngPayload {
    pub version: u32,
    pub feature_id: String,
    pub prong_id: String,
    pub site: ProngSite,
    pub params: ProngParams,
}

impl ProngPayload {
    pub fn new(feature_id: &str, site: &ProngSite, params: &ProngParams) -> Self {
        Self {
            version: PAYLOAD_VERSION,
            feature_id: feature_id.to_owned(),
            prong_id: site.stable_id(),
            site: site.clone(),
            params: params.clone(),
        }
    }

    pub fn extension(&self) -> Result<Extension> {
        let payload = serde_json::to_string(self).map_err(|_| Error::Invalid("prong payload"))?;
        Extension::new(self.version, payload)
    }

    pub fn from_extension(extension: &Extension) -> Option<Self> {
        let payload: Self = serde_json::from_str(&extension.payload).ok()?;
        (payload.version == PAYLOAD_VERSION).then_some(payload)
    }
}

/// Surface target accepted by Prong on Surface & Bead on Surface (`Surface`, `Mesh`, or `Brep` display).
#[derive(Debug, Clone)]
pub enum SurfaceTarget {
    Nurbs(NurbsSurface),
    Trimmed(Box<lamynus_core::rhino_semantics::TrimmedSurface>),
    Mesh(Mesh),
}

impl SurfaceTarget {
    pub fn default_uv(&self) -> [f64; 2] {
        match self {
            Self::Nurbs(s) => [
                (s.domain[0][0] + s.domain[0][1]) * 0.5,
                (s.domain[1][0] + s.domain[1][1]) * 0.5,
            ],
            Self::Trimmed(trim) => trim.outer[0],
            Self::Mesh(_) => [0.5, 0.5],
        }
    }

    pub fn validate_uv(&self, uv: [f64; 2]) -> Result<()> {
        match self {
            Self::Nurbs(s) => {
                for (axis, value) in uv.iter().enumerate() {
                    if !value.is_finite()
                        || *value < s.domain[axis][0]
                        || *value > s.domain[axis][1]
                    {
                        return Err(Error::Invalid("surface uv"));
                    }
                }
                Ok(())
            }
            Self::Trimmed(trim) => if trim.contains_uv(uv) {Ok(())} else {Err(Error::Invalid("UV outside trimmed face"))},
            Self::Mesh(_) => {
                if uv.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)) {
                    Ok(())
                } else {
                    Err(Error::Invalid("surface uv"))
                }
            }
        }
    }

    pub fn sample_point_normal(&self, uv: [f64; 2], limits: &Limits) -> Result<(Point3, Point3)> {
        self.validate_uv(uv)?;
        match self {
            Self::Nurbs(_) | Self::Trimmed(_) => {
                let (s,reverse)=match self {Self::Nurbs(s)=>(s,false),Self::Trimmed(t)=>(&t.underlying,t.reversed),_=>unreachable!()};
                let pt = lamynus_core::surface_kernel::evaluate(s, uv[0], uv[1], limits)
                    .map_err(|_| Error::Invalid("surface evaluation"))?;
                let n = lamynus_core::surface_kernel::normal(s, uv[0], uv[1], limits)
                    .map_err(|_| Error::Invalid("surface normal"))?;
                Ok((pt, lamynus_core::settings::unit(if reverse {n.map(|x|-x)}else{n})?))
            }
            Self::Mesh(mesh) => {
                if mesh.faces.is_empty() || mesh.vertices.is_empty() {
                    return Err(Error::Invalid("settings surface mesh"));
                }
                let fi = ((uv[0].clamp(0.0, 0.999_999) * mesh.faces.len() as f64) as usize)
                    .min(mesh.faces.len() - 1);
                let face = &mesh.faces[fi];
                if face.len() < 3 {
                    return Err(Error::Invalid("mesh face"));
                }
                let a = mesh.vertices.get(face[0] as usize).copied().ok_or(Error::Invalid("mesh face"))?;
                let b = mesh.vertices.get(face[1] as usize).copied().ok_or(Error::Invalid("mesh face"))?;
                let c = mesh.vertices.get(face[2] as usize).copied().ok_or(Error::Invalid("mesh face"))?;
                let pt = [
                    (a[0] + b[0] + c[0]) / 3.0,
                    (a[1] + b[1] + c[1]) / 3.0,
                    (a[2] + b[2] + c[2]) / 3.0,
                ];
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let n = lamynus_core::settings::unit(lamynus_core::settings::cross(e1, e2))
                    .unwrap_or([0.0, 0.0, 1.0]);
                Ok((pt, n))
            }
        }
    }
}

/// The manual omits end controls on closed rows and reserves Channel for Round Corners.
pub fn metal_levels(closed:bool, mode:MetalPieceMode)->&'static [usize] {
    if closed { &[0,8,1,2] }
    else if mode==MetalPieceMode::RoundCorners { &[0,8,1,2,3,9,4,5,6,7] }
    else { &[0,8,1,2,3,4,5,6,7] }
}

/// What a started command is waiting to commit.
#[derive(Debug,Clone)]
pub enum BeadModel {
    Sphere,
    Pick { gem: bool },
    Gem(GemRecord),
    Object { source: lamynus_core::identity::SourceStamp, mesh: Mesh, width: f64 },
}

impl BeadModel {
    pub fn placement(b:&lamynus_core::settings::bead::Bead, factor:f64)->Transform {
        let f=&b.frame;
        Transform([[f.x[0]*factor,f.y[0]*factor,f.z[0]*factor,b.center[0]],
            [f.x[1]*factor,f.y[1]*factor,f.z[1]*factor,b.center[1]],
            [f.x[2]*factor,f.y[2]*factor,f.z[2]*factor,b.center[2]],[0.,0.,0.,1.]])
    }

    pub fn preview(&self,b:&lamynus_core::settings::bead::Bead)->Result<Option<Mesh>> {
        match self {
            Self::Object {mesh,width,..}=>transform_mesh(mesh,Self::placement(b,b.diameter_mm/width)).map(Some),
            Self::Gem(g)=>transform_mesh(&lamynus_core::gem::build_mesh(&g.spec)?.mesh,Self::placement(b,b.diameter_mm/g.spec.width_mm)).map(Some),
            _=>Ok(None),
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsDraft {
    Prongs {
        gem_ids: Vec<lamynus_core::identity::ObjectId>,
        row: Option<GemRow>,
        params: ProngParams,
        set: ProngSet,
        closed: bool,
        blend_taper: bool,
        pick_gems: bool,
        // Choose the layout from the row until the user sets a family or mode.
        auto_mode: bool,
        style_name: String,
    },
    Editor {
        selected: Vec<(lamynus_core::identity::ObjectId, ProngPayload)>,
        active_index: usize,
        edits: Vec<ProngEdit>,
        params: ProngParams,
        added: Vec<(ProngSite, ProngParams)>,
        preview_meshes: Vec<Mesh>,
        site_dirty: bool,
        pick_prong: bool,
        pick_gem: bool,
    },
    ProngSurface {
        surface_id: Option<lamynus_core::identity::ObjectId>,
        surface: Option<SurfaceTarget>,
        uv: [f64; 2],
        hover_uv: Option<[f64; 2]>,
        hit_point_normal: Option<(Point3, Point3)>,
        params: SurfaceProngParams,
        placed: Vec<(ProngSite, SurfaceProngParams, Mesh)>,
        preview: Option<(ProngSite, Mesh)>,
        pick_surface: bool,
        missed_click: bool,
        style_name: String,
    },
    Metal {
        level: usize,
        row: GemRow,
        params: MetalPieceParams,
        piece: MetalPiece,
        /// The curve picked with the gems: the sheet's `Curve` mode orients the metal to it.
        curve: Option<Curve>,
    },
    Border {
        row: GemRow,
        params: ChannelBorderParams,
        border: ChannelBorder,
    },
    Beads {
        model: BeadModel,
        curve: Curve,
        params: BeadOnCurveParams,
        row: BeadCurve,
    },
    SurfaceBead {
        missed_click: bool,
        guide: Option<lamynus_addon_geom::path::Path>,
        pick_guide: bool,
        placed: Vec<SurfaceBead>,
        hover: Option<SurfaceBead>,
        surface: SurfaceTarget,
        uv: [f64; 2],
        params: BeadOnSurfaceParams,
        bead: SurfaceBead,
    },
    Pull {
        rail: Rail,
        mode: RailPullMode,
        zone: f64,
        gap: f64,
        targets: Vec<lamynus_core::identity::ObjectId>,
        results: Vec<PullResult>,
        meshes: Vec<(lamynus_core::identity::ObjectId, Mesh)>,
    },
}

/// A staged command: the tool, its draft and the prompt message.
#[derive(Debug, Clone)]
pub struct SettingsPending {
    pub tool: SettingsTool,
    pub draft: SettingsDraft,
    pub message: String,
}

impl SettingsPending {
    pub fn prompt(&self) -> &'static str {
        match &self.draft {
            SettingsDraft::Prongs { pick_gems: true, row: None, gem_ids, .. }
                if gem_ids.len() == 1 =>
            {
                "Select a second gem for Gem Flow (or Esc to cancel)"
            }
            SettingsDraft::Prongs { pick_gems: true, .. } => {
                "Select one or more gems (Enter when done, or Esc to cancel)"
            }
            SettingsDraft::Editor { pick_prong: true, .. } => {
                "Select a prong to edit (or Esc to cancel)"
            }
            SettingsDraft::Editor { pick_gem: true, .. } => {
                "Select a gem to re-orient the active prong (or Esc to cancel)"
            }
            SettingsDraft::ProngSurface { pick_surface: true, .. } => {
                "Select a surface for Prong on Surface (or Esc to cancel)"
            }
            SettingsDraft::SurfaceBead{pick_guide:true,..}=>"Select a curve on the surface",
            SettingsDraft::Beads{model:BeadModel::Pick{gem:true},..}=>"Select a gem in the viewport",
            SettingsDraft::Beads{model:BeadModel::Pick{gem:false},..}=>"Select an object at F4",
            _ => match self.tool {
                SettingsTool::ProngBuilder => {
                    "Adjust prongs or press Enter to create"
                }
                SettingsTool::ProngEditor => {
                    "Edit prongs or press Enter to apply"
                }
                SettingsTool::ProngOnSurface => {
                    "Click surface to place · Q/E Dia, W/S Drop, A/D Ht, Z/X Fillet, F/V Taper, Keys, or Enter"
                }
                SettingsTool::MetalPiece => {
                    "Mode=, Wall=, Height=, Depth=, Offset=, Border=, or Enter"
                }
                SettingsTool::ChannelBorder => {
                    "Offset=, EndOffset=, VOffset=, Corner=, Extension=, or Enter"
                }
                SettingsTool::BeadOnCurve => {
                    "ObjectType=, Start=, End=, Spacing=, Count=, Size=, Taper=, or Enter"
                }
                SettingsTool::BeadOnSurface => "Click to place, Curve, Scale=, Offset=, Angle=, or Enter",
                SettingsTool::PullToRail => "Mode= or Enter",
            },
        }
    }
}

fn fraction_or_percent(text: &str, key: &str) -> Result<Option<f64>> {
    let Some(raw) = key_value(text, key) else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    let (num_str, had_pct) = match trimmed.strip_suffix('%') {
        Some(inner) => (inner.trim(), true),
        None => (trimmed, false),
    };
    let value = num_str
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or(Error::Invalid("settings numeric option"))?;
    if had_pct || value.abs() > 1.0 {
        Ok(Some(value / 100.0))
    } else {
        Ok(Some(value))
    }
}

fn key_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let (name, value) = text.split_once('=')?;
    if name.trim().eq_ignore_ascii_case(key) {
        Some(value.trim())
    } else {
        None
    }
}

fn number(text: &str, key: &str) -> Result<Option<f64>> {
    let Some(value) = key_value(text, key) else {
        return Ok(None);
    };
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(Some)
        .ok_or(Error::Invalid("settings numeric option"))
}

fn yes_no_value(text: &str, key: &str) -> Result<Option<bool>> {
    let Some(value) = key_value(text, key) else {
        return Ok(None);
    };
    match value.to_ascii_lowercase().as_str() {
        "yes" | "true" | "on" => Ok(Some(true)),
        "no" | "false" | "off" => Ok(Some(false)),
        _ => Err(Error::Invalid("settings yes/no option")),
    }
}

fn uv_value(text: &str) -> Result<Option<[f64; 2]>> {
    let Some(value) = key_value(text, "uv") else {
        return Ok(None);
    };
    let (u, v) = value
        .split_once(',')
        .ok_or(Error::Invalid("settings uv option"))?;
    let u = u
        .trim()
        .parse::<f64>()
        .map_err(|_| Error::Invalid("settings uv option"))?;
    let v = v
        .trim()
        .parse::<f64>()
        .map_err(|_| Error::Invalid("settings uv option"))?;
    Ok(Some([u, v]))
}

/// Order selected stones into a row by nearest-neighbour from the first selected gem. The
/// gems owner keeps the selection order meaningful, so the first gem anchors the chain even
/// when the rest was box-selected.
fn chain_order(stones: Vec<GemStone>) -> Vec<GemStone> {
    let mut remaining = stones;
    if remaining.len() < 3 {
        return remaining;
    }
    let mut ordered = vec![remaining.remove(0)];
    while !remaining.is_empty() {
        let last = ordered[ordered.len() - 1].center;
        let mut best = 0;
        let mut best_distance = f64::INFINITY;
        for (index, stone) in remaining.iter().enumerate() {
            let distance = (0..3)
                .map(|axis| (stone.center[axis] - last[axis]).powi(2))
                .sum::<f64>();
            if distance < best_distance {
                best_distance = distance;
                best = index;
            }
        }
        ordered.push(remaining.remove(best));
    }
    ordered
}

impl Controller {
    /// The staging slot, exposed for the option formatter and the tests.
    pub fn settings_pending(&self) -> Option<&SettingsPending> {
        self.settings_pending.as_ref()
    }

    /// The settings feature volumes this session committed, used by `SettingsMass`.
    pub fn settings_features(&self) -> &[(String, f64)] {
        &self.settings_volumes
    }

    /// Settings features committed as cutters: they remove metal and never add mass.
    pub fn settings_cutter_count(&self) -> usize {
        self.settings_cutters.len()
    }

    pub fn settings_mass_report(&self) -> Option<&SettingsMassReport> {
        self.last_settings_mass.as_ref()
    }

    /// The gem row of the current selection: gem objects only, ordered along the row.
    pub fn gem_row_from_selection(&self, closed: bool) -> Result<GemRow> {
        let ids = self.selected_ordered();
        self.gem_row_from_ids(&ids, closed)
    }

    /// Build an ordered [`GemRow`] from explicit document object IDs (extracting gem north axis).
    pub fn gem_row_from_ids(
        &self,
        ids: &[lamynus_core::identity::ObjectId],
        closed: bool,
    ) -> Result<GemRow> {
        if ids.is_empty() {
            return Err(Error::Missing("gem row selection"));
        }
        let mut stones = Vec::with_capacity(ids.len());
        for &id in ids {
            let entity = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Missing("gem row object"))?;
            let Some(record): Option<GemRecord> = gem_record_in(self.document(), id) else {
                if let Some(stone) = super::addon_session::matrix_row_stone(
                    entity, self.document().page_unit.factor(),
                ) {
                    stones.push(stone);
                    continue;
                }
                // A picked curve is the sheet's Curve mode input and rides along with the row;
                // any other non-gem object is refused instead of being silently dropped.
                match entity.geometry {
                    Geometry::Curve(_) => continue,
                    _ => return Err(Error::Invalid("settings need gem objects")),
                }
            };
            let matrix = entity.placement.0;
            let center: Point3 = [matrix[0][3], matrix[1][3], matrix[2][3]];
            let axis: Point3 = [matrix[0][2], matrix[1][2], matrix[2][2]];
            let north: Point3 = [matrix[0][1], matrix[1][1], matrix[2][1]];
            let mut stone = GemStone::round(
                record.gem_id.to_string(),
                center,
                record.spec.width_mm,
                axis,
            )?;
            if let Ok(with_n) = stone.clone().with_north(north) {
                stone = with_n;
            }
            stones.push(stone);
        }
        if stones.is_empty() {
            return Err(Error::Invalid("settings need gem objects"));
        }
        let shape = if closed {
            RowShape::Closed
        } else {
            RowShape::Open
        };
        GemRow::new(chain_order(stones), shape)
    }

    fn settings_surface(&self, id: lamynus_core::identity::ObjectId) -> Result<SurfaceTarget> {
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Missing("settings surface"))?;
        match &entity.geometry {
            Geometry::Surface(surface) => {
                let mut world=surface.clone();
                for p in &mut world.poles {*p=entity.placement.point(*p)?;}
                if let Some(mut trim)=lamynus_core::rhino_semantics::trimmed_surface_of(entity,self.coordinator.limits())? {
                    trim.underlying=world;
                    Ok(SurfaceTarget::Trimmed(Box::new(trim)))
                } else {Ok(SurfaceTarget::Nurbs(world))}
            }
            Geometry::Mesh(mesh) => Ok(SurfaceTarget::Mesh(transform_mesh(mesh, entity.placement)?)),
            Geometry::Brep(brep) => {
                let rep = self.coordinator.brep_representation(brep)?;
                let disp = rep.display();
                let mut vertices = Vec::with_capacity(disp.points.len());
                for pt in &disp.points {
                    vertices.push(entity.placement.point(*pt)?);
                }
                let faces: Vec<Vec<u32>> = disp
                    .triangles
                    .iter()
                    .map(|t| vec![t[0], t[1], t[2]])
                    .collect();
                Ok(SurfaceTarget::Mesh(Mesh {
                    vertices,
                    faces,
                    normals: Vec::new(),
                    colors: Vec::new(),
                    corner_uvs: Vec::new(),
                }))
            }
            Geometry::NativeBrep(native) => {
                let rep = self
                    .coordinator
                    .representation_store()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get_native(native)?
                    .clone();
                Ok(SurfaceTarget::Mesh(transform_mesh(rep.display(), entity.placement)?))
            }
            _ => Err(Error::Invalid("settings need a selected surface")),
        }
    }

    fn settings_curve(&self, id: lamynus_core::identity::ObjectId) -> Result<Curve> {
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Missing("settings curve"))?;
        match &entity.geometry {
            Geometry::Curve(curve) if entity.placement==Transform::identity()=>Ok(curve.clone()),
            Geometry::Curve(_)=>match lamynus_core::top11::bake_geometry(&entity.geometry,entity.placement,self.coordinator.limits())? {
                Geometry::Curve(curve)=>Ok(curve),_=>Err(Error::Invalid("placed guide curve")),
            },
            _ => Err(Error::Invalid("settings need a selected curve")),
        }
    }

    /// The first picked curve in the selection: the sheet's `Curve` mode prompt ("select a
    /// curve on the target surface"). Gem bodies in the same selection stay the row input.
    fn picked_curve(&self) -> Option<Curve> {
        self.selected_ordered().into_iter().find_map(|id| {
            match self
                .document()
                .entities
                .get(&id)
                .map(|entity| &entity.geometry)
            {
                Some(Geometry::Curve(curve)) => Some(curve.clone()),
                _ => None,
            }
        })
    }

    /// Start one setting-parts command.
    pub fn dispatch_settings_tool(&mut self, feature: &str) -> Result<()> {
        let tool =
            SettingsTool::from_feature(feature).ok_or(Error::Unsupported("settings command"))?;
        if self.settings_pending.is_some() || self.is_running() {
            return Err(Error::Busy);
        }
        let limits = *self.coordinator.limits();
        let draft = match tool {
            SettingsTool::ProngBuilder => {
                let ids = self.selected_ordered();
                if ids.is_empty() {
                    SettingsDraft::Prongs {
                        gem_ids: Vec::new(),
                        row: None,
                        params: ProngParams::default(),
                        set: empty_prong_set(),
                        closed: false,
                        blend_taper: true,
                        pick_gems: true,
                        auto_mode: true,
                        style_name: "Default".to_owned(),
                    }
                } else {
                    let row = self.gem_row_from_ids(&ids, false)?;
                    let params = ProngParams {
                        mode: default_prong_mode(row.len()),
                        ..Default::default()
                    };
                    let set = build_prong_set_with_blend(&row, &params, true)?;
                    let gem_ids = ids
                        .into_iter()
                        .filter(|id| !matches!(self.document().entities[id].geometry, Geometry::Curve(_)))
                        .collect();
                    SettingsDraft::Prongs {
                        gem_ids,
                        row: Some(row),
                        params,
                        set,
                        closed: false,
                        blend_taper: true,
                        pick_gems: false,
                        auto_mode: true,
                        style_name: "Default".to_owned(),
                    }
                }
            }
            SettingsTool::ProngEditor => {
                let ids = self.selected_ordered();
                if ids.is_empty() {
                    SettingsDraft::Editor {
                        selected: Vec::new(),
                        active_index: 0,
                        edits: Vec::new(),
                        params: ProngParams::default(),
                        added: Vec::new(),
                        preview_meshes: Vec::new(),
                        site_dirty: false,
                        pick_prong: true,
                        pick_gem: false,
                    }
                } else {
                    let mut selected = Vec::new();
                    let mut preview_meshes = Vec::new();
                    for id in ids {
                        let entity = self
                            .document()
                            .entities
                            .get(&id)
                            .ok_or(Error::Missing("prong selection"))?;
                        let payload = entity
                            .extension(PRONG_SLOT)
                            .and_then(ProngPayload::from_extension)
                            .ok_or(Error::Invalid("prong editor needs prong bodies"))?;
                        preview_meshes.push(build_prong(&payload.site, &payload.params)?);
                        selected.push((id, payload));
                    }
                    let params = selected[0].1.params.clone();
                    let edits = vec![ProngEdit::default(); selected.len()];
                    SettingsDraft::Editor {
                        selected,
                        active_index: 0,
                        edits,
                        params,
                        added: Vec::new(),
                        preview_meshes,
                        site_dirty: false,
                        pick_prong: false,
                        pick_gem: false,
                    }
                }
            }
            SettingsTool::ProngOnSurface => {
                let selected_id = self.selected_ordered().into_iter().next();
                if let Some(id) = selected_id {
                    let surface = self.settings_surface(id)?;
                    let uv = surface.default_uv();
                    let params = SurfaceProngParams::default();
                    let preview = Some(build_surface_prong(&surface, uv, None, &params, &limits)?);
                    SettingsDraft::ProngSurface {
                        missed_click:false,
                        surface_id: Some(id),
                        surface: Some(surface),
                        uv,
                        hover_uv: None,
                        hit_point_normal: None,
                        params,
                        placed: Vec::new(),
                        preview,
                        pick_surface: false,
                        style_name: "Default".to_owned(),
                    }
                } else {
                    SettingsDraft::ProngSurface {
                        missed_click:false,
                        surface_id: None,
                        surface: None,
                        uv: [0.5, 0.5],
                        hover_uv: None,
                        hit_point_normal: None,
                        params: SurfaceProngParams::default(),
                        placed: Vec::new(),
                        preview: None,
                        pick_surface: true,
                        style_name: "Default".to_owned(),
                    }
                }
            }
            SettingsTool::MetalPiece => {
                let row = self.gem_row_from_selection(false)?;
                let params = MetalPieceParams::default();
                let curve = self.picked_curve();
                let piece = metal_piece_for(
                    &row,
                    self.settings_border.as_ref(),
                    curve.as_ref(),
                    &params,
                    &limits,
                )?;
                SettingsDraft::Metal {
                    level: 0,
                    row,
                    params,
                    piece,
                    curve,
                }
            }
            SettingsTool::ChannelBorder => {
                let row = self.gem_row_from_selection(false)?;
                let params = ChannelBorderParams::default();
                let border = build_border(&row, &params, &limits)?;
                SettingsDraft::Border {
                    row,
                    params,
                    border,
                }
            }
            SettingsTool::BeadOnCurve => {
                let id = *self
                    .selection
                    .iter()
                    .next()
                    .ok_or(Error::Missing("bead guide curve"))?;
                let curve = self.settings_curve(id)?;
                let params = BeadOnCurveParams::default();
                let row = bead_on_curve(&curve, &params, &limits)?;
                SettingsDraft::Beads { curve, params, row, model:BeadModel::Sphere }
            }
            SettingsTool::BeadOnSurface => {
                let id = *self
                    .selection
                    .iter()
                    .next()
                    .ok_or(Error::Missing("bead surface selection"))?;
                let surface = self.settings_surface(id)?;
                let uv = surface.default_uv();
                let params = BeadOnSurfaceParams::default();
                let (bead, _) = build_surface_bead(&surface, uv, &params, &limits)?;
                SettingsDraft::SurfaceBead {
                    guide:None, pick_guide:false, placed:Vec::new(), hover:None, missed_click:false,
                    surface,
                    uv,
                    params,
                    bead,
                }
            }
            SettingsTool::PullToRail => {
                let ids = self.selected_ordered();
                if ids.is_empty() {
                    return Err(Error::Missing("pull selection"));
                }
                let mut rail = None;
                let mut targets = Vec::new();
                for id in ids {
                    let entity = self
                        .document()
                        .entities
                        .get(&id)
                        .ok_or(Error::Missing("pull object"))?;
                    if let Some(parsed) = rail_from_entity(entity)?
                        && rail.is_none()
                    {
                        rail = Some(parsed);
                        continue;
                    }
                    targets.push(id);
                }
                if rail.is_none() {
                    for entity in self.document().entities.values() {
                        let label = entity.label.to_ascii_lowercase();
                        let is_ring_rail = label.contains("ring rail")
                            || label.contains("finger rail")
                            || entity.extensions.keys().any(|k| k.contains("ring_rail"));
                        if is_ring_rail && let Some(parsed) = rail_from_entity(entity)? {
                            rail = Some(parsed);
                            break;
                        }
                    }
                }
                let rail = rail.ok_or(Error::Missing("pull needs a selected circle rail"))?;
                if targets.is_empty() {
                    return Err(Error::Missing("pull selection"));
                }
                let mut results = Vec::new();
                let mut meshes = Vec::new();
                for id in &targets {
                    let entity = self
                        .document()
                        .entities
                        .get(id)
                        .ok_or(Error::Missing("pull object"))?;
                    let matrix = entity.placement.0;
                    let origin: Point3 = [matrix[0][3], matrix[1][3], matrix[2][3]];
                    let axis: Point3 = [matrix[0][2], matrix[1][2], matrix[2][2]];
                    results.push(pull_to_rail(origin, axis, &rail, RailPullMode::Rigid)?);
                    if let Geometry::Mesh(mesh) = &entity.geometry {
                        let world = transform_mesh(mesh, entity.placement)?;
                        let (pulled_world, _) = pull_mesh(&world, &rail, RailPullMode::Rigid)?;
                        let pulled = inverse_transform_mesh(&pulled_world, entity.placement)?;
                        meshes.push((*id, pulled));
                    }
                }
                SettingsDraft::Pull {
                    rail,
                    mode: RailPullMode::Rigid,
                    zone: 0.35,
                    gap: 0.0,
                    targets,
                    results,
                    meshes,
                }
            }
        };
        let mut staged = SettingsPending {
            tool,
            draft,
            message: String::new(),
        };
        staged.message = settings_message(&staged);
        let message = staged.message.clone();
        self.settings_pending = Some(staged);
        self.report_measurement(Measurement::with_text(
            tool.feature(),
            0.0,
            MeasureUnit::Count,
            message,
        ));
        Ok(())
    }

    /// The clickable option row of a staged command.
    pub fn settings_option_tokens(&self) -> Vec<(&'static str, &'static str)> {
        let Some(pending) = &self.settings_pending else {
            return Vec::new();
        };
        let mut tokens = match pending.tool {
            SettingsTool::ProngBuilder => vec![
                ("Mode=", "Mode="),
                ("Diameter=", "Diameter="),
                ("Height=", "Height="),
                ("Drop=", "Drop="),
                ("Nudge=", "Nudge="),
                ("Fillet=", "Fillet="),
                ("Taper=", "Taper="),
                ("Rotate=", "Rotate="),
                ("Ends=", "Ends="),
                ("Spacing=", "Spacing="),
                ("Reset", "Reset"),
            ],
            SettingsTool::ProngEditor => vec![
                ("Diameter=", "Diameter="),
                ("Height=", "Height="),
                ("Drop=", "Drop="),
                ("Nudge=", "Nudge="),
                ("Fillet=", "Fillet="),
                ("Taper=", "Taper="),
                ("Rotate=", "Rotate="),
                ("Angle=", "Angle="),
                ("AddProng", "AddProng"),
                ("Reset", "Reset"),
            ],
            SettingsTool::ProngOnSurface => vec![
                ("Diameter=", "Diameter="),
                ("Height=", "Height="),
                ("Drop=", "Drop="),
                ("Fillet=", "Fillet="),
                ("Taper=", "Taper="),
                ("Rotate=", "Rotate="),
                ("Flip=", "Flip="),
                ("UV=", "UV="),
                ("Keys", "Keys"),
                ("Reset", "Reset"),
            ],
            SettingsTool::MetalPiece => vec![
                ("Level", "Level"),
                ("Mode=", "Mode="),
                ("Wall=", "Wall="),
                ("Height=", "Height="),
                ("Depth=", "Depth="),
                ("Floor=", "Floor="),
                ("Offset=", "Offset="),
                ("EndOffset=", "EndOffset="),
                ("EndWidth=", "EndWidth="),
                ("Mirror=", "Mirror="),
                ("TweakCorners=", "TweakCorners="),
                ("Closed=", "Closed="),
                ("Border=", "Border="),
                ("Reset", "Reset"),
            ],
            SettingsTool::ChannelBorder => vec![
                ("Spacing=", "Spacing="),
                ("Offset=", "Offset="),
                ("EndOffset=", "EndOffset="),
                ("VOffset=", "VOffset="),
                ("Corner=", "Corner="),
                ("Extension=", "Extension="),
                ("Type=", "Type="),
                ("TweakCorners=", "TweakCorners="),
                ("Closed=", "Closed="),
                ("Reset", "Reset"),
            ],
            SettingsTool::BeadOnCurve => vec![
                ("ObjectType=", "ObjectType="),
                ("Start=", "Start="),
                ("End=", "End="),
                ("Spacing=", "Spacing="),
                ("Gap=", "Gap="),
                ("Count=", "Count="),
                ("Size=", "Size="),
                ("EndSize=", "EndSize="),
                ("Taper=", "Taper="),
                ("Roll=", "Roll="),
                ("ZOffset=", "ZOffset="),
                ("Mirror=", "Mirror="),
                ("Flip=", "Flip="),
                ("GemTops=", "GemTops="),
                ("Direction=", "Direction="),
                ("Reset", "Reset"),
            ],
            SettingsTool::BeadOnSurface => vec![
                ("Curve", "Curve"),
                ("Scale=", "Scale="),
                ("Offset=", "Offset="),
                ("Angle=", "Angle="),
                ("Flip=", "Flip="),
                ("UV=", "UV="),
                ("Reset", "Reset"),
            ],
            SettingsTool::PullToRail => vec![
                ("Mode=", "Mode="),
                ("Zone=", "Zone="),
                ("Gap=", "Gap="),
            ],
        };
        tokens.push(("Enter", "Enter"));
        tokens.push(("Cancel", "Cancel"));
        tokens
    }

    /// Submit one staged option (or commit/cancel). `None` means the input was not ours.
    pub fn submit_settings_text(&mut self, text: &str) -> Option<Result<()>> {
        self.settings_pending.as_ref()?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == "cancel" || lower == "esc" {
            self.settings_pending = None;
            return Some(Ok(()));
        }
        if lower == "enter" || trimmed.is_empty() {
            return Some(self.commit_settings_pending());
        }
        let result = self.apply_settings_option(trimmed);
        Some(result.map(|()| {
            if let Some(pending) = &self.settings_pending {
                self.report_measurement(Measurement::with_text(
                    pending.tool.feature(),
                    0.0,
                    MeasureUnit::Count,
                    pending.message.clone(),
                ));
            }
        }))
    }

    fn apply_settings_option(&mut self, text: &str) -> Result<()> {
        let original = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("settings session"))?;
        let mut pending = original.clone();
        match self.apply_option_to_draft(&mut pending, text) {
            Ok(()) => {
                let message = settings_message(&pending);
                pending.message = message;
                self.settings_pending = Some(pending);
                Ok(())
            }
            Err(error) => {
                // A refused value keeps the command and its last valid preview alive.
                self.settings_pending = Some(original);
                Err(error)
            }
        }
    }

    // Both the command line and the panel must drop the old North sites
    // when switching to Flow before a second gem has been supplied.
    fn refresh_prong_preview(&self, draft: &mut SettingsDraft) -> Result<()> {
        let SettingsDraft::Prongs {
            gem_ids, row, params, set, closed, blend_taper, pick_gems, ..
        } = draft else {
            return Err(Error::Unsupported("prong preview"));
        };
        params.validate()?;
        if !prong_row_ready(gem_ids.len(), params.mode) {
            *row = None;
            *set = empty_prong_set();
            if !gem_ids.is_empty() {
                *pick_gems = true;
            }
            return Ok(());
        }
        let gems = match row {
            Some(gems) if gems.is_closed() == *closed => gems,
            _ => row.insert(self.gem_row_from_ids(gem_ids, *closed)?),
        };
        *set = build_prong_set_with_blend(gems, params, *blend_taper)?;
        Ok(())
    }

    fn apply_option_to_draft(&mut self, pending: &mut SettingsPending, text: &str) -> Result<()> {
        let limits = *self.coordinator.limits();
        let border = self.settings_border.clone();
        match &mut pending.draft {
            SettingsDraft::Prongs {
                gem_ids,
                params,
                closed,
                style_name,
                auto_mode,
                ..
            } => {
                let lower = text.trim().to_ascii_lowercase();
                if lower == "reset" {
                    *params = ProngParams {
                        mode: default_prong_mode(gem_ids.len()),
                        ..Default::default()
                    };
                    *auto_mode = true;
                    *style_name = "Default".to_owned();
                } else {
                    if let Some(value) = number(text, "diameter")?.or(number(text, "largediameter")?) {
                        params.large_diameter_mm = value;
                        params.small_diameter_mm = params.small_diameter_mm.min(value);
                    }
                    if let Some(value) = number(text, "smalldiameter")? {
                        params.small_diameter_mm = value;
                    }
                    if let Some(value) = number(text, "height")?.or(number(text, "largeheight")?) {
                        params.large_height_mm = value;
                    }
                    if let Some(value) = number(text, "smallheight")? {
                        params.small_height_mm = value;
                    }
                    if let Some(value) = number(text, "drop")? {
                        params.drop_mm = value;
                    }
                    if let Some(value) = fraction_or_percent(text, "nudge")? {
                        params.nudge = value;
                    }
                    if let Some(value) = fraction_or_percent(text, "fillet")? {
                        params.fillet = value;
                    }
                    if let Some(value) = fraction_or_percent(text, "taper")? {
                        params.taper = value;
                    }
                    if let Some(value) = number(text, "rotate")? {
                        params.rotate_deg = value;
                    }
                    if let Some(value) = key_value(text, "spacing") {
                        if value.eq_ignore_ascii_case("auto") {
                            params.spacing_mm = None;
                        } else {
                            let parsed = value
                                .parse::<f64>()
                                .ok()
                                .filter(|v| v.is_finite())
                                .ok_or(Error::Invalid("settings numeric option"))?;
                            params.spacing_mm = Some(parsed);
                        }
                    }
                    if let Some(value) = key_value(text, "family") {
                        *auto_mode = false;
                        match value.trim().to_ascii_lowercase().replace([' ', '_', '-'], "").as_str() {
                            "gemflow" | "flow" => params.mode = ProngMode::GEM_FLOW_DEFAULT,
                            "gemnorth" | "north" => params.mode = ProngMode::GEM_NORTH_DEFAULT,
                            _ => return Err(Error::Invalid("prong family option")),
                        }
                    }
                    if let Some(value) = key_value(text, "mode") {
                        *auto_mode = false;
                        params.mode =
                            ProngMode::from_name(value).ok_or(Error::Invalid("prong mode option"))?;
                    }
                    if let Some(value) = key_value(text, "ends") {
                        params.end_mode =
                            EndMode::from_name(value).ok_or(Error::Invalid("prong ends option"))?;
                    }
                    if let Some(value) = yes_no_value(text, "closed")? {
                        *closed = value;
                    }
                    if let Some(value) = key_value(text, "style") {
                        let preset = self
                            .prong_styles
                            .iter()
                            .find(|s| s.name.eq_ignore_ascii_case(value.trim()))
                            .ok_or(Error::Invalid("prong style option"))?;
                        preset.apply_to_prong_params(params);
                        *style_name = preset.name.clone();
                    }
                }
                self.refresh_prong_preview(&mut pending.draft)?;
            }
            SettingsDraft::Editor {
                selected,
                active_index,
                edits,
                params,
                added,
                preview_meshes,
                site_dirty,
                ..
            } => {
                let lower = text.trim().to_ascii_lowercase();
                if lower == "reset" {
                    edits.fill(ProngEdit::default());
                    *site_dirty = false;
                    added.clear();
                    if let Some((_, first)) = selected.first() {
                        *params = first.params.clone();
                    }
                    *active_index = 0;
                    *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                } else if lower == "addprong" || lower == "add" {
                    let (base_site, base_params) =
                        editor_active_site_and_params(selected, edits, added, *active_index)?;
                    added.push((base_site, base_params));
                    *active_index = selected.len() + added.len() - 1;
                    *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                } else {
                    let mut one_edit = ProngEdit::default();
                    if let Some(value) = number(text, "diameter")? {
                        one_edit.diameter_mm = Some(value);
                    }
                    if let Some(value) = number(text, "height")? {
                        one_edit.height_mm = Some(value);
                    }
                    if let Some(value) = number(text, "drop")? {
                        one_edit.drop_mm = Some(value);
                    }
                    if let Some(value) = number(text, "angle")? {
                        one_edit.angle_deg = Some(value);
                    }
                    if let Some(value) = fraction_or_percent(text, "nudge")? {
                        one_edit.nudge = Some(value);
                    }
                    if let Some(value) = fraction_or_percent(text, "fillet")? {
                        one_edit.fillet = Some(value);
                    }
                    if let Some(value) = fraction_or_percent(text, "taper")? {
                        one_edit.taper = Some(value);
                    }
                    if let Some(value) = number(text, "rotate")? {
                        one_edit.rotate_deg = Some(value);
                    }
                    if one_edit.is_empty() {
                        return Err(Error::Missing("prong edit"));
                    }
                    if let Some(slot_edit) = edits.get_mut(*active_index) {
                        merge_prong_edit(slot_edit, &one_edit);
                    } else if let Some((site, p)) =
                        added.get_mut(active_index.saturating_sub(selected.len()))
                    {
                        let mut sites = [site.clone()];
                        let _ = edit_prong(&mut sites, 0, p, &one_edit)?;
                        *site = sites.into_iter().next().unwrap();
                        one_edit.apply_to_params(p);
                    } else {
                        return Err(Error::Missing("prong selection"));
                    }
                    *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                }
            }
            SettingsDraft::ProngSurface {
                surface,
                uv,
                hover_uv,
                hit_point_normal,
                params,
                preview,
                missed_click,
                style_name,
                ..
            } => {
                let lower = text.trim().to_ascii_lowercase();
                if lower == "keys" {
                    // Shortcut info is echoed via pending.message -> report_measurement.
                } else if lower == "reset" {
                    *params = SurfaceProngParams::default();
                    *style_name = "Default".to_owned();
                } else if lower == "flip" {
                    params.flip = !params.flip;
                } else if !apply_surface_key_shortcut(&lower, params) {
                    if let Some(value) = number(text, "diameter")? {
                        params.diameter_mm = value;
                    }
                    if let Some(value) = number(text, "height")? {
                        params.height_mm = value;
                    }
                    if let Some(value) = number(text, "drop")? {
                        params.drop_mm = value;
                    }
                    if let Some(value) = fraction_or_percent(text, "fillet")? {
                        params.fillet = value;
                    }
                    if let Some(value) = fraction_or_percent(text, "taper")? {
                        params.taper = value;
                    }
                    if let Some(value) = number(text, "rotate")? {
                        params.rotate_deg = value;
                    }
                    if let Some(value) = yes_no_value(text, "flip")? {
                        params.flip = value;
                    }
                    if let Some(value) = uv_value(text)? {
                        *missed_click=false;
                        *uv = value;
                        *hover_uv = None;
                        *hit_point_normal = None;
                    }
                    if let Some(value) = key_value(text, "style") {
                        let preset = self
                            .prong_styles
                            .iter()
                            .find(|s| s.name.eq_ignore_ascii_case(value.trim()))
                            .ok_or(Error::Invalid("prong style option"))?;
                        preset.apply_to_surface_params(params);
                        *style_name = preset.name.clone();
                    }
                }
                params.validate()?;
                if let Some(srf) = surface.as_ref() {
                    let active_uv = hover_uv.unwrap_or(*uv);
                    *preview = Some(build_surface_prong(
                        srf,
                        active_uv,
                        *hit_point_normal,
                        params,
                        &limits,
                    )?);
                }
            }
            SettingsDraft::Metal {
                row,
                params,
                piece,
                curve,
                level,
            } => {
                let levels=metal_levels(piece.closed_row,params.mode);
                if ["level","z","x"].iter().any(|command|text.eq_ignore_ascii_case(command)) {
                    let i=levels.iter().position(|v|v==level).unwrap_or(0);
                    let step=if text.eq_ignore_ascii_case("x"){levels.len()-1}else{1};
                    *level=levels[(i+step)%levels.len()];
                    return Ok(());
                } else if let Some(value)=key_value(text,"level") {
                    *level=value.parse::<usize>().ok().filter(|n|levels.contains(n)).ok_or(Error::Invalid("metal level"))?;
                    return Ok(());
                } else if text.trim().eq_ignore_ascii_case("reset") {
                    *level=0;
                    *params = MetalPieceParams::default();
                    *row = GemRow::new(row.stones.clone(), RowShape::Open)?;
                } else {
                    if let Some((key,value))=text.split_once('=') {
                        let keys=key.split('.').collect::<Vec<_>>();
                        let index=|s:&str,n:usize|s.parse::<usize>().ok().filter(|i|*i<n).ok_or(Error::Invalid("metal corner"));
                        let mm=||value.parse::<f64>().ok().filter(|v|v.is_finite() && v.abs()<=100.).ok_or(Error::Invalid("metal corner displacement"));
                        match keys.as_slice() {
                            ["profile",c,a]=>params.profile_edits[index(c,piece.section_vertices)?][index(a,2)?]=mm()?,
                            ["end",e,w,c,a]=>{
                                let end=index(e,2)?;
                                let wall=index(w,piece.bodies.len())?;
                                let corner=index(c,piece.section_vertices)?;
                                let axis=index(a,3)?;
                                let original=params.end_edits[end][wall][corner][axis];
                                let delta=mm()?-original;
                                for k in 0..piece.section_vertices {
                                    let grouped=match *level {
                                        4=>true,
                                        5=>k/2==corner/2,
                                        6=>(k==0 || k==3)==(corner==0 || corner==3),
                                        _=>k==corner,
                                    };
                                    if grouped {params.end_edits[end][wall][k][axis]+=delta;}
                                }
                            }
                            _=>{}
                        }
                    }
                    if let Some(value) = yes_no_value(text, "closed")? {
                        *row = GemRow::new(
                            row.stones.clone(),
                            if value { RowShape::Closed } else { RowShape::Open },
                        )?;
                    }
                    if let Some(value) = key_value(text, "mode") {
                        params.mode = MetalPieceMode::from_name(value)
                            .ok_or(Error::Invalid("metal piece mode option"))?;
                        if params.mode.wants_closed_row() && !row.is_closed() && row.stones.len() >= 3 {
                            *row = GemRow::new(row.stones.clone(), RowShape::Closed)?;
                        } else if !params.mode.wants_closed_row()
                            && params.mode != MetalPieceMode::Curve
                            && row.is_closed()
                        {
                            *row = GemRow::new(row.stones.clone(), RowShape::Open)?;
                        }
                    }
                    if let Some(value) = number(text, "wall")? {
                        params.wall_mm = value;
                    }
                    if let Some(value) = number(text, "height")? {
                        params.height_mm = value;
                    }
                    if let Some(value) = number(text, "depth")? {
                        params.depth_mm = value;
                    }
                    if let Some(value) = number(text, "floor")? {
                        params.floor_mm = value;
                    }
                    if let Some(value) = number(text, "offset")? {
                        params.gem_offset_mm = value;
                    }
                    if let Some(value) = number(text, "endoffset")? {
                        params.gem_end_offset_mm = value;
                    }
                    if let Some(v)=key_value(text,"topprofile") {
                        use lamynus_core::settings::metal_piece::MetalCap;
                        params.top_profile=MetalCap::CHOICES.iter().find(|(_,name)|name.eq_ignore_ascii_case(v)).map(|(cap,_)|*cap).ok_or(Error::Invalid("metal cap profile"))?;
                    }
                    if let Some(v)=number(text,"profileoffset")? {params.profile_offset_mm=v;}
                    if let Some(v)=number(text,"endcurvature")? {params.end_curvature_mm=v;}
                    if let Some(value) = number(text, "endwidth")? {
                        params.profile_end_width_mm = value;
                    }
                    if let Some(value) = yes_no_value(text, "mirror")? {
                        params.mirror_ends = value;
                    }
                    if let Some(value) = yes_no_value(text, "tweakcorners")? {
                        params.tweak_corners = value;
                    }
                    if let Some(value) = yes_no_value(text, "border")? {
                        params.use_border = value;
                    }
                }
                params.validate()?;
                *piece = metal_piece_for(row, border.as_ref(), curve.as_ref(), params, &limits)?;
                if !metal_levels(piece.closed_row,params.mode).contains(level){*level=0;}
            }
            SettingsDraft::Border {
                row,
                params,
                border,
            } => {
                if text.trim().eq_ignore_ascii_case("reset") {
                    *params = ChannelBorderParams::default();
                    *row = GemRow::new(row.stones.clone(), RowShape::Open)?;
                } else {
                    if let Some(value) = number(text, "spacing")? {
                        params.side_offset_mm = value;
                        params.end_offset_mm = value;
                    }
                    if let Some(value) = number(text, "offset")? {
                        params.side_offset_mm = value;
                    }
                    if let Some(value) = number(text, "endoffset")? {
                        params.end_offset_mm = value;
                    }
                    if let Some(value) = number(text, "voffset")? {
                        params.v_offset_mm = value;
                    }
                    if let Some(value) = number(text, "corner")? {
                        params.corner_angle = value;
                    }
                    if let Some(value) = key_value(text, "extension").or(key_value(text, "type")) {
                        params.extension = ChannelExtension::from_name(value)
                            .ok_or(Error::Invalid("channel border extension option"))?;
                    }
                    if let Some(value) = yes_no_value(text, "tweakcorners")? {
                        params.tweak_corners = value;
                    }
                    if let Some(value) = yes_no_value(text, "closed")? {
                        *row = GemRow::new(
                            row.stones.clone(),
                            if value { RowShape::Closed } else { RowShape::Open },
                        )?;
                    }
                }
                params.validate()?;
                *border = build_border(row, params, &limits)?;
            }
            SettingsDraft::Beads { curve, params, row, model } => {
                if text.trim().eq_ignore_ascii_case("reset") {
                    *params = BeadOnCurveParams::default();
                    *model=BeadModel::Sphere;
                } else {
                    if let Some(v)=key_value(text,"objecttype") {
                        *model=match v.to_ascii_lowercase().as_str() {
                            "sphere"=>BeadModel::Sphere,
                            "selectgem"=>BeadModel::Pick{gem:true},
                            "object"=>BeadModel::Pick{gem:false},
                            "roundgem"=>BeadModel::Gem(GemRecord::new(lamynus_core::gem::GemSpec::round(1.,0.62)?)),
                            _=>return Err(Error::Invalid("bead object type")),
                        };
                    }
                    if let Some(value) = number(text, "start")? {
                        params.start_fraction = value;
                    }
                    if let Some(value) = number(text, "end")? {
                        params.end_fraction = value;
                    }
                    if let Some(value) = number(text, "spacing")? {
                        params.spacing_mm = value;
                        params.gap_spacing = false;
                        params.count = None;
                    }
                    if let Some(value) = number(text, "gap")? {
                        params.spacing_mm = value;
                        params.gap_spacing = true;
                        params.count = None;
                    }
                    if let Some(value) = number(text, "count")? {
                        let rounded = value.round();
                        if (value - rounded).abs() > 1.0e-9 || !(2.0..=4096.0).contains(&rounded) {
                            return Err(Error::Invalid("bead count"));
                        }
                        params.count = Some(rounded as usize);
                    }
                    if let Some(value) = number(text, "size")? {
                        params.start_size_mm = value;
                    }
                    if let Some(value) = number(text, "endsize")? {
                        params.end_size_mm = value;
                    }
                    if let Some(value) = yes_no_value(text, "taper")? {
                        params.taper_gems = value;
                    }
                    if let Some(value) = number(text, "roll")? {
                        params.roll_deg = value;
                    }
                    if let Some(value) = number(text, "zoffset")? {
                        params.z_offset_mm = value;
                    }
                    if let Some(value) = yes_no_value(text, "mirror")? {
                        params.mirror = value;
                    }
                    if let Some(value) = yes_no_value(text, "flip")? {
                        params.flip = value;
                    }
                    if let Some(value) = yes_no_value(text, "gemtops")? {
                        params.gem_tops = value;
                    }
                    if let Some(value) = key_value(text, "direction") {
                        params.direction = parse_bead_direction(value)?;
                    }
                }
                params.validate()?;
                *row = bead_on_curve(curve, params, &limits)?;
            }
            SettingsDraft::SurfaceBead {
                surface,
                uv,
                params,
                bead,
                guide,pick_guide,hover,missed_click,..
            } => {
                let lower = text.trim().to_ascii_lowercase();
                if lower=="curve" || lower=="curve=on" { *pick_guide=true;return Ok(()); }
                if lower=="curve=off" || lower=="reset" { *guide=None; *pick_guide=false; }
                *hover=None;
                if lower == "reset" {
                    *params = BeadOnSurfaceParams::default();
                } else if lower == "flip" {
                    params.flip = !params.flip;
                } else {
                    if let Some(value) = number(text, "scale")? {
                        params.scale = value;
                    }
                    if let Some(value) = number(text, "offset")? {
                        params.vertical_offset_mm = value;
                    }
                    if let Some(value) = number(text, "angle")? {
                        params.object_angle_deg = value;
                    }
                    if let Some(value) = yes_no_value(text, "flip")? {
                        params.flip = value;
                    }
                    if let Some(value) = uv_value(text)? {
                        *missed_click=false;
                        *uv = value;
                    }
                }
                params.validate()?;
                let (built, _) = build_surface_bead(surface, *uv, params, &limits)?;
                *bead = built;
            }
            SettingsDraft::Pull {
                rail,
                mode,
                zone,
                gap,
                results,
                meshes,
                targets,
            } => {
                if let Some(value) = key_value(text, "mode") {
                    *mode = match value.to_ascii_lowercase().as_str() {
                        "rigid" => RailPullMode::Rigid,
                        "deform" => RailPullMode::Deform,
                        "conform" => RailPullMode::Conform,
                        _ => return Err(Error::Invalid("pull mode option")),
                    };
                }
                if let Some(value) = number(text, "zone")? {
                    let z = if value > 1.0 && value <= 100.0 {
                        value / 100.0
                    } else {
                        value
                    };
                    if !z.is_finite() || !(0.05..=1.0).contains(&z) {
                        return Err(Error::Invalid("rail conform zone"));
                    }
                    *zone = z;
                }
                if let Some(value) = number(text, "gap")? {
                    if !value.is_finite() || !(-5.0..=5.0).contains(&value) {
                        return Err(Error::Invalid("rail conform gap"));
                    }
                    *gap = value;
                }
                results.clear();
                meshes.clear();
                for id in targets.iter() {
                    let entity = self
                        .document()
                        .entities
                        .get(id)
                        .ok_or(Error::Missing("pull object"))?;
                    let matrix = entity.placement.0;
                    let origin: Point3 = [matrix[0][3], matrix[1][3], matrix[2][3]];
                    let axis: Point3 = [matrix[0][2], matrix[1][2], matrix[2][2]];
                    results.push(pull_to_rail(origin, axis, rail, *mode)?);
                    if let Geometry::Mesh(mesh) = &entity.geometry {
                        let world = transform_mesh(mesh, entity.placement)?;
                        let pulled_world = match *mode {
                            RailPullMode::Rigid => pull_mesh(&world, rail, RailPullMode::Rigid)?.0,
                            RailPullMode::Deform => pull_mesh(&world, rail, RailPullMode::Deform)?.0,
                            RailPullMode::Conform => pull_mesh_conform(&world, rail, *zone, *gap)?.0,
                        };
                        let pulled = inverse_transform_mesh(&pulled_world, entity.placement)?;
                        meshes.push((*id, pulled));
                    }
                }
            }
        }
        Ok(())
    }

    fn commit_settings_pending(&mut self) -> Result<()> {
        let pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("settings session"))?;
        match self.commit_settings_pending_inner(&pending) {
            Ok(()) => Ok(()),
            Err(err) => {
                self.settings_pending = Some(pending);
                Err(err)
            }
        }
    }

    fn commit_settings_pending_inner(&mut self, pending: &SettingsPending) -> Result<()> {
        let feature_id = format!(
            "{}-{:04}",
            pending.tool.feature(),
            self.settings_sequence.wrapping_add(1)
        );
        self.settings_sequence = self.settings_sequence.wrapping_add(1);
        let mut volumes = Vec::new();
        let mut cutters = Vec::new();
        let mut mutations = Vec::new();
        let layer = self.document().current_layer;
        match &pending.draft {
            SettingsDraft::Prongs { row, set, params, .. } => {
                if row.is_none() || set.sites.is_empty() {
                    return Err(Error::Missing("gem row selection"));
                }
                if set.bodies.len() != set.sites.len() {
                    return Err(Error::Invalid("prong body count"));
                }
                for (site, body) in set.sites.iter().zip(&set.bodies) {
                    let mut entity = Entity::new("Prong", Geometry::Mesh(body.clone()), layer);
                    entity.extensions.insert(
                        PRONG_SLOT.to_owned(),
                        ProngPayload::new(&feature_id, site, params).extension()?,
                    );
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                volumes.push((feature_id.clone(), set.volume_mm3));
            }
            SettingsDraft::Editor {
                selected,
                edits,
                added,
                site_dirty,
                ..
            } => {
                if selected.is_empty() && added.is_empty() {
                    return Err(Error::Missing("prong selection"));
                }
                if edits.iter().all(ProngEdit::is_empty) && !*site_dirty && added.is_empty() {
                    return Err(Error::Missing("prong edit"));
                }
                // Check overlap against neighboring unmodified document prongs as well.
                let edited_ids: std::collections::HashSet<lamynus_core::identity::ObjectId> =
                    selected.iter().map(|(id, _)| *id).collect();
                let external_sites: Vec<ProngSite> = self
                    .document()
                    .entities
                    .values()
                    .filter(|e| !edited_ids.contains(&e.id))
                    .filter_map(|e| e.extension(PRONG_SLOT).and_then(ProngPayload::from_extension))
                    .map(|p| p.site)
                    .collect();
                for ((id, payload), slot_edit) in selected.iter().zip(edits.iter()) {
                    if slot_edit.is_empty() && !*site_dirty {
                        continue;
                    }
                    let mut sites = Vec::with_capacity(1 + external_sites.len());
                    sites.push(payload.site.clone());
                    sites.extend(external_sites.iter().cloned());
                    let body = if !slot_edit.is_empty() {
                        edit_prong(&mut sites, 0, &payload.params, slot_edit)?
                    } else {
                        build_prong(&sites[0], &payload.params)?
                    };
                    let report = lamynus_core::settings::inspect_solid(&body)?;
                    volumes.push((format!("{feature_id}:{id}"), report.volume_mm3));
                    let mut edited = payload.clone();
                    edited.site = sites[0].clone();
                    slot_edit.apply_to_params(&mut edited.params);
                    let stamp = self.document().stamp(*id)?;
                    mutations.push(Mutation::Geometry {
                        source: stamp,
                        geometry: Geometry::Mesh(body),
                    });
                    mutations.push(Mutation::Extensions {
                        source: stamp,
                        extensions: std::collections::BTreeMap::from([(
                            PRONG_SLOT.to_owned(),
                            edited.extension()?,
                        )]),
                    });
                }
                for (site, added_params) in added {
                    let body = build_prong(site, added_params)?;
                    let report = lamynus_core::settings::inspect_solid(&body)?;
                    volumes.push((feature_id.clone(), report.volume_mm3));
                    let mut entity = Entity::new("Prong", Geometry::Mesh(body), layer);
                    entity.extensions.insert(
                        PRONG_SLOT.to_owned(),
                        ProngPayload::new(&feature_id, site, added_params).extension()?,
                    );
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
            }
            SettingsDraft::ProngSurface {
                surface,
                uv,
                hit_point_normal,
                params,
                placed, missed_click,
                ..
            } => {
                if !placed.is_empty() {
                    let mut total_vol = 0.0;
                    for (site, p, body) in placed {
                        let report = lamynus_core::settings::inspect_solid(body)?;
                        total_vol += report.volume_mm3;
                        let mut entity = Entity::new("Prong", Geometry::Mesh(body.clone()), layer);
                        entity.extensions.insert(
                            PRONG_SLOT.to_owned(),
                            ProngPayload::new(&feature_id, site, &p.to_prong_params()).extension()?,
                        );
                        mutations.push(Mutation::Insert {
                            document: self.document,
                            entity,
                        });
                    }
                    volumes.push((feature_id.clone(), total_vol));
                } else {
                    if *missed_click {return Err(Error::Missing("click on the selected surface"));}
                    let srf = surface
                        .as_ref()
                        .ok_or(Error::Missing("prong surface selection"))?;
                    let (site, body) = build_surface_prong(
                        srf,
                        *uv,
                        *hit_point_normal,
                        params,
                        self.coordinator.limits(),
                    )?;
                    let mut entity = Entity::new("Prong", Geometry::Mesh(body), layer);
                    entity.extensions.insert(
                        PRONG_SLOT.to_owned(),
                        ProngPayload::new(&feature_id, &site, &params.to_prong_params())
                            .extension()?,
                    );
                    let report = lamynus_core::settings::inspect_solid(&entity_mesh(&entity)?)?;
                    volumes.push((feature_id.clone(), report.volume_mm3));
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
            }
            SettingsDraft::Metal { piece, .. } => {
                for body in &piece.bodies {
                    let entity = Entity::new("Metal Piece", Geometry::Mesh(body.clone()), layer);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                // A cutter removes metal; it never adds mass. Everything else is a metal body.
                if piece.is_cutter {
                    cutters.push(feature_id.clone());
                } else {
                    volumes.push((feature_id.clone(), piece.volume_mm3));
                }
            }
            SettingsDraft::Border { border, .. } => {
                for (name, curve) in [
                    ("Channel Border Left", &border.left),
                    ("Channel Border Right", &border.right),
                ] {
                    let entity = Entity::new(name, Geometry::Curve(curve.clone()), layer);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
            }
            SettingsDraft::Beads { row, model, .. } if !matches!(model,BeadModel::Sphere) => {
                for b in &row.beads {
                    let mut copy=match model {
                        BeadModel::Gem(g)=>{
                            let mut source=g.clone();
                            source.gem_id=lamynus_core::gem::GemId::new();
                            let mut e=source.entity(layer)?;
                            e.placement=BeadModel::placement(b,b.diameter_mm/g.spec.width_mm);
                            e
                        }
                        BeadModel::Object{source,width,..}=>{
                            let original=self.document().resolve(source)?;
                            let mut e=Entity::new(&original.label,original.geometry.clone(),layer);
                            e.attributes=original.attributes.clone();
                            e.extensions=original.extensions.clone();
                            e.placement=BeadModel::placement(b,b.diameter_mm/width).compose(original.placement)?;
                            e
                        }
                        _=>return Err(Error::Missing("select a bead prototype in the viewport")),
                    };
                    copy.attributes.layer=layer;
                    mutations.push(Mutation::Insert{document:self.document,entity:copy});
                }
            }
            SettingsDraft::Beads { row, .. } => {
                let bodies = build_bead_bodies(row, 24)?;
                let mut volume = 0.0;
                for body in bodies {
                    volume += lamynus_core::settings::inspect_solid(&body)?.volume_mm3;
                    let entity = Entity::new("Bead", Geometry::Mesh(body), layer);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                volumes.push((feature_id.clone(), volume));
            }
            SettingsDraft::SurfaceBead { bead, placed, pick_guide,guide,missed_click,.. } => {
                if *missed_click && placed.is_empty(){return Err(Error::Missing("click on the selected surface"));}
                if *pick_guide || (placed.is_empty() && guide.is_some()) {return Err(Error::Missing("pick a point on the guide"));}
                let mut volume=0.;
                for b in if placed.is_empty() {std::slice::from_ref(bead)} else {placed.as_slice()} {
                    let body = lamynus_core::settings::sphere(b.frame.origin, b.diameter_mm, 24)?;
                    volume+=lamynus_core::settings::inspect_solid(&body)?.volume_mm3;
                    mutations.push(Mutation::Insert {document:self.document,entity:Entity::new("Bead",Geometry::Mesh(body),layer)});
                }
                volumes.push((feature_id.clone(),volume));
            }
            SettingsDraft::Pull {
                mode,
                targets,
                results,
                meshes,
                ..
            } => {
                for (id, result) in targets.iter().zip(results.iter()) {
                    match mode {
                        RailPullMode::Rigid => {
                            let entity = self
                                .document()
                                .entities
                                .get(id)
                                .ok_or(Error::Missing("pull object"))?;
                            let mut placement = entity.placement.0;
                            let matrix = entity.placement.0;
                            let origin: Point3 = [matrix[0][3], matrix[1][3], matrix[2][3]];
                            for axis in 0..3 {
                                placement[axis][3] += result.origin[axis] - origin[axis];
                            }
                            let stamp = self.document().stamp(*id)?;
                            mutations.push(Mutation::Placement {
                                source: stamp,
                                placement: lamynus_core::geometry::Transform(placement),
                            });
                        }
                        RailPullMode::Deform | RailPullMode::Conform => {}
                    }
                }
                    if *mode == RailPullMode::Deform || *mode == RailPullMode::Conform {
                    for (id, mesh) in meshes {
                        let stamp = self.document().stamp(*id)?;
                        mutations.push(Mutation::Geometry {
                            source: stamp,
                            geometry: Geometry::Mesh(mesh.clone()),
                        });
                    }
                }
            }
        }
        if mutations.is_empty() {
            return Err(Error::Invalid("settings commit"));
        }
        self.commit_utility_mutations("Settings", mutations)?;
        self.remember_feature(pending.tool.feature());
        if let SettingsDraft::Border { border, .. } = &pending.draft {
            // Only publish the border to Metal Piece after the document accepted both curves.
            self.settings_border = Some(border.clone());
        }
        self.settings_volumes.extend(volumes);
        self.settings_cutters.extend(cutters);
        self.report_measurement(Measurement::with_text(
            pending.tool.feature(),
            0.0,
            MeasureUnit::Count,
            format!("{} committed", pending.message),
        ));
        Ok(())
    }

    /// Mass of every settings feature this session committed, using the shared metal owner.
    pub fn calculate_settings_mass(
        &mut self,
        material: Option<&str>,
    ) -> Result<SettingsMassReport> {
        if self.settings_volumes.is_empty() {
            return Err(Error::Missing("settings mass features"));
        }
        let material = material.unwrap_or(lamynus_core::metal_weight::DEFAULT_MATERIAL_ID);
        let parts: Vec<FeatureMassPart> = self
            .settings_volumes
            .iter()
            .map(|(id, volume)| FeatureMassPart::new(id.clone(), *volume, material))
            .collect();
        let registry = self.metal_registry.clone();
        let breakdown = settings_mass(&parts, &registry)?;
        let material_name = registry
            .get(material)
            .map(|material| material.name.clone())
            .map_err(|_| Error::Missing("metal material density"))?;
        let excluded = self.settings_cutters.len();
        let cutter_volume: f64 = self
            .settings_cutter_volumes
            .iter()
            .map(|(_, volume)| *volume)
            .sum();
        let net_volume = (breakdown.total_volume_mm3 - cutter_volume).max(0.0);
        let scale = if breakdown.total_volume_mm3 > 0.0 {
            net_volume / breakdown.total_volume_mm3
        } else {
            1.0
        };
        let net_grams = breakdown.total_grams * scale;
        let net_dwt = breakdown.total_dwt * scale;
        let cutter_note = if excluded == 0 {
            String::new()
        } else if cutter_volume > 1.0e-9 {
            // Only cutters that recorded their removed volume can report a net mass.
            // The cutter's own volume is a bound on the metal it removes: the intersection with
            // the settings body is not measured here, so the report says "net metal" not "removed".
            format!(
                " · {} cutter{} excluded ({} mm³ of cutter volume; net metal {} mm³ · {} g)",
                excluded,
                if excluded == 1 { "" } else { "s" },
                Measurement::format_value(cutter_volume),
                Measurement::format_value(net_volume),
                Measurement::format_value(net_grams),
            )
        } else {
            match excluded {
                1 => " · 1 cutter excluded".to_owned(),
                count => format!(" · {count} cutters excluded"),
            }
        };
        let text = format!(
            "Settings Mass: {} — {} features, {} mm³ · {} g · {} dwt{}",
            material_name,
            breakdown.entries.len(),
            Measurement::format_value(breakdown.total_volume_mm3),
            Measurement::format_value(breakdown.total_grams),
            Measurement::format_value(breakdown.total_dwt),
            cutter_note,
        );
        let report = SettingsMassReport {
            material: material.to_owned(),
            material_name,
            volume_mm3: breakdown.total_volume_mm3,
            grams: breakdown.total_grams,
            dwt: breakdown.total_dwt,
            features: breakdown.entries.len(),
            excluded_cutters: excluded,
            cutter_volume_mm3: cutter_volume,
            net_volume_mm3: net_volume,
            net_grams,
            net_dwt,
            text: text.clone(),
        };
        self.last_settings_mass = Some(report.clone());
        self.report_measurement(Measurement::with_text(
            SETTINGS_MASS,
            report.grams,
            MeasureUnit::Gram,
            text,
        ));
        Ok(report)
    }

    pub fn settings_pending_mut(&mut self) -> Option<&mut SettingsPending> {
        self.settings_pending.as_mut()
    }

    pub fn bead_model_needs_pick(&self)->bool {
        matches!(self.settings_pending.as_ref().map(|p|&p.draft),Some(SettingsDraft::Beads{model:BeadModel::Pick{..},..}|SettingsDraft::SurfaceBead{pick_guide:true,..}))
    }

    pub fn accepts_settings_pick(&self,id:lamynus_core::identity::ObjectId)->bool {
        match self.settings_pending.as_ref().map(|p|&p.draft) {
            Some(SettingsDraft::SurfaceBead{pick_guide:true,..})=>self.document().entities.get(&id).is_some_and(|e|matches!(e.geometry,Geometry::Curve(_))),
            Some(SettingsDraft::Beads{model:BeadModel::Pick{gem:true},..}|SettingsDraft::Editor{pick_gem:true,..}|SettingsDraft::Prongs{pick_gems:true,..})=>gem_record_in(self.document(),id).is_some(),
            Some(SettingsDraft::Editor{pick_prong:true,..})=>self.document().entities.get(&id).is_some_and(|e|e.extension(PRONG_SLOT).is_some()),
            _=>true,
        }
    }

    pub fn bead_pick_model(&mut self,id:lamynus_core::identity::ObjectId)->Result<()> {
        if let Some(SettingsDraft::SurfaceBead {surface,pick_guide:true,..})=self.settings_pending.as_ref().map(|p|&p.draft) {
            let limits=self.coordinator.limits();
            let curve=self.settings_curve(id)?;
            let points=lamynus_core::curve_ops::sample_curve(&curve,65,limits)?;
            let tolerance=self.document().effective_tolerance()?.absolute_mm;
            for &q in &points {
                if near_surface(surface,q,tolerance,limits).is_none() {return Err(Error::Invalid("select a curve on the target surface"));}
            }
            let path=lamynus_addon_geom::path::Path::new(&points,lamynus_core::curve_ops::is_closed(&curve,tolerance,limits)?)
                .ok_or(Error::Invalid("bead guide"))?;
            if let Some(SettingsDraft::SurfaceBead {guide,pick_guide,..})=self.settings_pending.as_mut().map(|p|&mut p.draft) {
                *guide=Some(path);*pick_guide=false;
            }
            return Ok(());
        }
        let Some(SettingsDraft::Beads{model:BeadModel::Pick{gem},..})=self.settings_pending.as_ref().map(|p|&p.draft) else {
            return Err(Error::Missing("bead prototype prompt"));
        };
        let model=if *gem {
            BeadModel::Gem(gem_record_in(self.document(),id).ok_or(Error::Invalid("select a gem"))?)
        } else {
            let mesh=match self.settings_surface(id)? {
                SurfaceTarget::Mesh(mesh)=>mesh,
                _=>return Err(Error::Invalid("select a mesh or solid prototype")),
            };
            let (lo,hi)=lamynus_core::gem::mesh_bounds(&mesh)?;
            let width=(hi[0]-lo[0]).max(hi[1]-lo[1]);
            if width<=1e-9 {return Err(Error::Invalid("bead prototype width"));}
            BeadModel::Object{source:self.document().stamp(id)?,mesh,width}
        };
        if let Some(SettingsDraft::Beads{model:slot,..})=self.settings_pending.as_mut().map(|p|&mut p.draft){*slot=model;}
        Ok(())
    }

    pub fn bead_surface_ready(&self)->bool {
        matches!(self.settings_pending.as_ref().map(|p|&p.draft),Some(SettingsDraft::SurfaceBead{pick_guide:false,..}))
    }

    pub fn bead_surface_pointer(&mut self, ray:lamynus_scene::camera::Ray, click:bool)->Result<()> {
        let limits=*self.coordinator.limits();
        let tolerance=self.document().effective_tolerance()?.absolute_mm;
        let Some(SettingsDraft::SurfaceBead{surface,params,guide,hover,placed,missed_click,..})=self.settings_pending.as_mut().map(|p|&mut p.draft) else {return Err(Error::Missing("surface bead"));};
        *hover=None;
        let Some((uv,hit))=Self::surface_target_ray_hit(surface,ray,&limits) else {
            if click {*missed_click=true;}
            return Err(Error::Missing("click on the selected surface"));
        };
        let (p,n)=match hit {Some(h)=>h,None=>surface.sample_point_normal(uv,&limits)?};
        let b=if let Some(path)=guide {
            let s=path.closest(p);
            let (uv,p,n)=near_surface(surface,path.at(s),tolerance,&limits).ok_or(Error::Invalid("guide leaves target surface"))?;
            let (mut b,_)=bead_at_point_normal(p,n,uv,params)?;
            let f=lamynus_core::settings::Frame::from_axis(b.frame.origin,b.frame.z,path.tangent(s))?;
            let (sin,cos)=params.object_angle_deg.to_radians().sin_cos();
            let x=std::array::from_fn(|i|f.x[i]*cos+f.y[i]*sin);
            b.frame=lamynus_core::settings::Frame::from_axis(f.origin,f.z,x)?;
            b
        } else {bead_at_point_normal(p,n,uv,params)?.0};
        if click {placed.push(b.clone());}
        *hover=Some(b);
        Ok(())
    }

    pub fn prong_tool_active(&self) -> Option<ProngTool> {
        self.settings_pending.as_ref().and_then(|p| match p.tool {
            SettingsTool::ProngBuilder => Some(ProngTool::Builder),
            SettingsTool::ProngEditor => Some(ProngTool::Editor),
            SettingsTool::ProngOnSurface => Some(ProngTool::OnSurface),
            _ => None,
        })
    }

    pub fn prong_needs_pick(&self) -> bool {
        match self.settings_pending.as_ref().map(|p| &p.draft) {
            Some(SettingsDraft::Prongs { pick_gems: true, .. }) => true,
            Some(SettingsDraft::Editor { pick_prong: true, .. })
            | Some(SettingsDraft::Editor { pick_gem: true, .. }) => true,
            Some(SettingsDraft::ProngSurface { pick_surface: true, .. }) => true,
            _ => false,
        }
    }

    pub fn prong_surface_ready(&self) -> bool {
        matches!(
            self.settings_pending.as_ref().map(|p| &p.draft),
            Some(SettingsDraft::ProngSurface {
                surface: Some(_),
                pick_surface: false,
                ..
            })
        )
    }

    pub fn prong_cancel(&mut self) -> bool {
        if self.prong_tool_active().is_some() {
            self.settings_pending = None;
            true
        } else {
            false
        }
    }

    pub fn prong_apply(&mut self) -> Result<()> {
        if self.prong_tool_active().is_none() {
            return Err(Error::Missing("prong session"));
        }
        self.commit_settings_pending()
    }

    pub fn prong_styles(&self) -> &[ProngStylePreset] {
        &self.prong_styles
    }

    pub fn prong_save_style(&mut self, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::Missing("prong style name"));
        }
        let preset = match self.settings_pending.as_ref().map(|p| &p.draft) {
            Some(SettingsDraft::Prongs { params, .. }) => ProngStylePreset {
                name: name.to_owned(),
                large_diameter_mm: params.large_diameter_mm,
                small_diameter_mm: params.small_diameter_mm,
                large_height_mm: params.large_height_mm,
                small_height_mm: params.small_height_mm,
                drop_mm: params.drop_mm,
                nudge: params.nudge,
                fillet: params.fillet,
                taper: params.taper,
                rotate_deg: params.rotate_deg,
            },
            Some(SettingsDraft::ProngSurface { params, .. }) => ProngStylePreset {
                name: name.to_owned(),
                large_diameter_mm: params.diameter_mm,
                small_diameter_mm: params.diameter_mm,
                large_height_mm: params.height_mm,
                small_height_mm: params.height_mm,
                drop_mm: params.drop_mm,
                nudge: 0.10,
                fillet: params.fillet,
                taper: params.taper,
                rotate_deg: params.rotate_deg,
            },
            _ => return Err(Error::Missing("prong session")),
        };
        if let Some(existing) = self
            .prong_styles
            .iter_mut()
            .find(|s| s.name.eq_ignore_ascii_case(name))
        {
            *existing = preset;
        } else {
            self.prong_styles.push(preset);
        }
        if let Some(pending) = &mut self.settings_pending {
            match &mut pending.draft {
                SettingsDraft::Prongs { style_name, .. }
                | SettingsDraft::ProngSurface { style_name, .. } => {
                    *style_name = name.to_owned();
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn prong_apply_style(&mut self, name: &str) -> Result<()> {
        let Some(preset) = self
            .prong_styles
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name.trim()))
            .cloned()
        else {
            return Err(Error::Missing("prong style"));
        };
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        match &mut pending.draft {
            SettingsDraft::Prongs {
                params, style_name, ..
            } => {
                preset.apply_to_prong_params(params);
                *style_name = preset.name.clone();
            }
            SettingsDraft::ProngSurface {
                params, style_name, ..
            } => {
                preset.apply_to_surface_params(params);
                *style_name = preset.name.clone();
            }
            _ => {
                self.settings_pending = Some(pending);
                return Err(Error::Unsupported("prong style"));
            }
        }
        self.settings_pending = Some(pending);
        self.prong_recompute()
    }

    pub fn prong_reset(&mut self) -> Result<()> {
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        let res = self.apply_option_to_draft(&mut pending, "Reset");
        if res.is_ok() {
            pending.message = settings_message(&pending);
        }
        self.settings_pending = Some(pending);
        res
    }

    pub fn prong_recompute(&mut self) -> Result<()> {
        let limits = *self.coordinator.limits();
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        let result = (|| -> Result<()> {
            match &mut pending.draft {
                draft @ SettingsDraft::Prongs { .. } => self.refresh_prong_preview(draft)?,
                SettingsDraft::Editor {
                    selected,
                    edits,
                    added,
                    preview_meshes,
                    ..
                } => {
                    *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                }
                SettingsDraft::ProngSurface {
                    surface,
                    uv,
                    hover_uv,
                    hit_point_normal,
                    params,
                    preview,
                    ..
                } => {
                    params.validate()?;
                    if let Some(srf) = surface.as_ref() {
                        let active_uv = hover_uv.unwrap_or(*uv);
                        *preview = Some(build_surface_prong(
                            srf,
                            active_uv,
                            *hit_point_normal,
                            params,
                            &limits,
                        )?);
                    }
                }
                _ => return Err(Error::Unsupported("prong recompute")),
            }
            Ok(())
        })();
        if result.is_ok() {
            pending.message = settings_message(&pending);
        }
        self.settings_pending = Some(pending);
        result
    }

    pub fn prong_load_selected(&mut self) -> Result<()> {
        let ids = self.selected_ordered();
        if ids.is_empty() {
            return Err(Error::Missing("selection"));
        }
        let limits = *self.coordinator.limits();
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        let res = (|| -> Result<()> {
            match &mut pending.draft {
                SettingsDraft::Prongs {
                    gem_ids,
                    row,
                    params,
                    set,
                    closed,
                    blend_taper,
                    pick_gems,
                    auto_mode,
                    ..
                } => {
                    let built_row = self.gem_row_from_ids(&ids, *closed)?;
                    let mut next = params.clone();
                    if *auto_mode {
                        next.mode = default_prong_mode(built_row.len());
                    }
                    let ready = prong_row_ready(built_row.len(), next.mode);
                    let built_set = if ready {
                        build_prong_set_with_blend(&built_row, &next, *blend_taper)?
                    } else {
                        empty_prong_set()
                    };
                    *params = next;
                    *gem_ids = ids
                        .into_iter()
                        .filter(|id| !matches!(self.document().entities[id].geometry, Geometry::Curve(_)))
                        .collect();
                    *row = ready.then_some(built_row);
                    *set = built_set;
                    *pick_gems = !ready;
                }
                SettingsDraft::Editor {
                    selected,
                    active_index,
                    edits,
                    params,
                    added,
                    preview_meshes,
                    site_dirty,
                    pick_prong,
                    pick_gem,
                } => {
                    let mut next = Vec::new();
                    for id in ids {
                        let entity = self
                            .document()
                            .entities
                            .get(&id)
                            .ok_or(Error::Missing("prong selection"))?;
                        let payload = entity
                            .extension(PRONG_SLOT)
                            .and_then(ProngPayload::from_extension)
                            .ok_or(Error::Invalid("prong editor needs prong bodies"))?;
                        next.push((id, payload));
                    }
                    *params = next[0].1.params.clone();
                    *edits = vec![ProngEdit::default(); next.len()];
                    *selected = next;
                    *active_index = 0;
                    added.clear();
                    *site_dirty = false;
                    *pick_prong = false;
                    *pick_gem = false;
                    *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                }
                SettingsDraft::ProngSurface {
                    surface_id,
                    surface,
                    uv,
                    hover_uv,
                    hit_point_normal,
                    params,
                    preview,
                    pick_surface,
                    ..
                } => {
                    let id = ids[0];
                    let srf = self.settings_surface(id)?;
                    let mid = srf.default_uv();
                    *preview = Some(build_surface_prong(&srf, mid, None, params, &limits)?);
                    *surface_id = Some(id);
                    *surface = Some(srf);
                    *uv = mid;
                    *hover_uv = None;
                    *hit_point_normal = None;
                    *pick_surface = false;
                }
                _ => return Err(Error::Unsupported("prong load selection")),
            }
            Ok(())
        })();
        if res.is_ok() {
            pending.message = settings_message(&pending);
        }
        self.settings_pending = Some(pending);
        res
    }

    pub fn prong_pick_object(&mut self, id: lamynus_core::identity::ObjectId) -> Result<()> {
        let limits = *self.coordinator.limits();
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        let res = (|| -> Result<()> {
            match &mut pending.draft {
                SettingsDraft::Prongs {
                    gem_ids,
                    row,
                    params,
                    set,
                    closed,
                    blend_taper,
                    auto_mode,
                    ..
                } => {
                    if gem_record_in(self.document(), id).is_none()
                        && self.document().entities.get(&id).and_then(|e| {
                            super::addon_session::matrix_row_stone(e, self.document().page_unit.factor())
                        }).is_none()
                    {
                        return Err(Error::Invalid("settings need gem objects"));
                    }
                    if !gem_ids.contains(&id) {
                        let mut ids = gem_ids.clone();
                        ids.push(id);
                        let mut next = params.clone();
                        if *auto_mode {
                            next.mode = default_prong_mode(ids.len());
                        }
                        // An explicit Flow choice needs a second stone for direction.
                        if prong_row_ready(ids.len(), next.mode) {
                            let built_row = self.gem_row_from_ids(&ids, *closed)?;
                            let built_set = build_prong_set_with_blend(&built_row, &next, *blend_taper)?;
                            *row = Some(built_row);
                            *set = built_set;
                            *params = next;
                        }
                        *gem_ids = ids;
                    }
                }
                SettingsDraft::Editor {
                    selected,
                    active_index,
                    edits,
                    params,
                    added,
                    preview_meshes,
                    site_dirty,
                    pick_prong,
                    pick_gem,
                } => {
                    if *pick_gem {
                        let entity = self
                            .document()
                            .entities
                            .get(&id)
                            .ok_or(Error::Missing("gem selection"))?;
                        let record = gem_record_in(self.document(), id)
                            .ok_or(Error::Invalid("set gem needs a gem object"))?;
                        let m = entity.placement.0;
                        let center: Point3 = [m[0][3], m[1][3], m[2][3]];
                        let normal: Point3 = [m[0][2], m[1][2], m[2][2]];
                        let north: Point3 = [m[0][1], m[1][1], m[2][1]];
                        let radius = record.spec.width_mm * 0.5;
                        if *active_index < selected.len() {
                            let (_, payload) = &mut selected[*active_index];
                            reanchor_to_gem(
                                &mut payload.site,
                                center,
                                radius,
                                normal,
                                north,
                                &payload.params,
                            )?;
                            *site_dirty = true;
                        } else if let Some((site, p)) =
                            added.get_mut(active_index.saturating_sub(selected.len()))
                        {
                            reanchor_to_gem(site, center, radius, normal, north, p)?;
                        } else {
                            return Err(Error::Missing("prong selection"));
                        }
                        *pick_gem = false;
                        *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                    } else {
                        let entity = self
                            .document()
                            .entities
                            .get(&id)
                            .ok_or(Error::Missing("prong selection"))?;
                        let payload = entity
                            .extension(PRONG_SLOT)
                            .and_then(ProngPayload::from_extension)
                            .ok_or(Error::Invalid("prong editor needs prong bodies"))?;
                        if let Some(pos) = selected.iter().position(|(eid, _)| *eid == id) {
                            *active_index = pos;
                        } else {
                            selected.push((id, payload.clone()));
                            edits.push(ProngEdit::default());
                            *active_index = selected.len() - 1;
                            if selected.len() == 1 {
                                *params = payload.params.clone();
                            }
                        }
                        *pick_prong = false;
                        *preview_meshes = rebuild_editor_previews(selected, edits, added)?;
                    }
                }
                SettingsDraft::ProngSurface {
                    surface_id,
                    surface,
                    uv,
                    hover_uv,
                    hit_point_normal,
                    params,
                    preview,
                    pick_surface,
                    ..
                } => {
                    let srf = self.settings_surface(id)?;
                    let mid = srf.default_uv();
                    *preview = Some(build_surface_prong(&srf, mid, None, params, &limits)?);
                    *surface_id = Some(id);
                    *surface = Some(srf);
                    *uv = mid;
                    *hover_uv = None;
                    *hit_point_normal = None;
                    *pick_surface = false;
                }
                _ => return Err(Error::Unsupported("prong pick")),
            }
            Ok(())
        })();
        if res.is_ok() {
            pending.message = settings_message(&pending);
        }
        self.settings_pending = Some(pending);
        res
    }

    pub fn prong_editor_add_prong(&mut self) -> Result<()> {
        let mut pending = self
            .settings_pending
            .take()
            .ok_or(Error::Missing("prong session"))?;
        let res = self.apply_option_to_draft(&mut pending, "AddProng");
        if res.is_ok() {
            pending.message = settings_message(&pending);
        }
        self.settings_pending = Some(pending);
        res
    }

    /// Estimate the UV point on the active Prong on Surface NURBS surface hit by a camera ray.
    #[cfg(feature = "occt-brep")]
    fn prong_surface_ray_uv(
        surface: &NurbsSurface,
        ray: lamynus_scene::camera::Ray,
        limits: &Limits,
        trim:Option<&lamynus_core::rhino_semantics::TrimmedSurface>,
    ) -> Option<[f64; 2]> {
        lamynus_kernel::measurement::surface_ray_hits_uv(
            &Geometry::Surface(surface.clone()), Transform::identity(),
            ray.origin, ray.direction, 1e-7, limits,
        ).ok()?.into_iter().filter(|hit|trim.is_none_or(|t|t.contains_uv(hit.uv))).min_by(|a, b| a.distance.total_cmp(&b.distance)).map(|hit| hit.uv)
    }

    #[cfg(not(feature = "occt-brep"))]
    fn prong_surface_ray_uv(
        surface: &NurbsSurface,
        ray: lamynus_scene::camera::Ray,
        limits: &Limits,
        trim:Option<&lamynus_core::rhino_semantics::TrimmedSurface>,
    ) -> Option<[f64; 2]> {
        let [u0, u1] = surface.domain[0];
        let [v0, v1] = surface.domain[1];
        let du = u1 - u0;
        let dv = v1 - v0;
        if !du.is_finite() || !dv.is_finite() || du <= 0.0 || dv <= 0.0 {
            return None;
        }
        let sub3 = |a: Point3, b: Point3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot3 = |a: Point3, b: Point3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let norm3 = |a: Point3| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();

        let corners = [
            lamynus_core::surface_kernel::evaluate(surface, u0, v0, limits).ok()?,
            lamynus_core::surface_kernel::evaluate(surface, u1, v1, limits).ok()?,
        ];
        let diag = norm3(sub3(corners[1], corners[0]));
        let hit_tol = (diag * 1e-7).max(1e-8);

        let ray_dist2 = |pt: Point3| -> Option<f64> {
            let w = sub3(pt, ray.origin);
            let t = dot3(w, ray.direction);
            if !t.is_finite() || t <= 0.0 {
                return None;
            }
            let residual = std::array::from_fn(|i| w[i] - t * ray.direction[i]);
            Some(dot3(residual,residual))
        };

        const N: usize = 16;
        let mut best_uv = [u0 + du * 0.5, v0 + dv * 0.5];
        let mut best_d2 = f64::INFINITY;
        for i in 0..=N {
            let u = u0 + du * (i as f64 / N as f64);
            for j in 0..=N {
                let v = v0 + dv * (j as f64 / N as f64);
                if let Ok(pt) = lamynus_core::surface_kernel::evaluate(surface, u, v, limits)
                    && let Some(d2) = ray_dist2(pt)
                    && d2 < best_d2
                {
                    best_d2 = d2;
                    best_uv = [u, v];
                }
            }
        }
        let mut step_u = du / N as f64;
        let mut step_v = dv / N as f64;
        for _ in 0..18 {
            let center = best_uv;
            for iu in -2..=2 {
                let u = (center[0] + iu as f64 * step_u * 0.5).clamp(u0, u1);
                for iv in -2..=2 {
                    let v = (center[1] + iv as f64 * step_v * 0.5).clamp(v0, v1);
                    if let Ok(pt) = lamynus_core::surface_kernel::evaluate(surface, u, v, limits)
                        && let Some(d2) = ray_dist2(pt)
                        && d2 < best_d2
                    {
                        best_d2 = d2;
                        best_uv = [u, v];
                    }
                }
            }
            if best_d2 <= hit_tol * hit_tol { break; }
            step_u *= 0.4;
            step_v *= 0.4;
        }
        if best_d2.sqrt() <= hit_tol && trim.is_none_or(|t|t.contains_uv(best_uv)) {
            Some(best_uv)
        } else {
            None
        }
    }

    fn surface_target_ray_hit(
        surface: &SurfaceTarget,
        ray: lamynus_scene::camera::Ray,
        limits: &Limits,
    ) -> Option<([f64; 2], Option<(Point3, Point3)>)> {
        match surface {
            SurfaceTarget::Nurbs(nurbs) => {
                Self::prong_surface_ray_uv(nurbs, ray, limits,None).map(|uv| (uv, None))
            }
            SurfaceTarget::Trimmed(trim)=>Self::prong_surface_ray_uv(&trim.underlying,ray,limits,Some(trim)).map(|uv|(uv,None)),
            SurfaceTarget::Mesh(mesh) => {
                ray_hit_mesh(mesh, ray).map(|(uv, pt, n)| (uv, Some((pt, n))))
            }
        }
    }

    pub fn prong_surface_hover(&mut self, ray: lamynus_scene::camera::Ray) {
        let limits = *self.coordinator.limits();
        let Some(pending) = &mut self.settings_pending else {
            return;
        };
        let SettingsDraft::ProngSurface {
            surface: Some(surface),
            hover_uv,
            hit_point_normal,
            params,
            preview,
            pick_surface: false,
            ..
        } = &mut pending.draft
        else {
            return;
        };
        if let Some((uv, hit)) = Self::surface_target_ray_hit(surface, ray, &limits)
            && let Ok(built) = build_surface_prong(surface, uv, hit, params, &limits) {
                *hover_uv = Some(uv);
                *hit_point_normal = hit;
                *preview = Some(built);
        } else {
            *hover_uv = None;
            *hit_point_normal = None;
            *preview = None;
        }
    }

    pub fn prong_surface_click(&mut self, ray: lamynus_scene::camera::Ray) -> Result<()> {
        let limits = *self.coordinator.limits();
        let Some(pending) = &mut self.settings_pending else {
            return Err(Error::Missing("prong surface session"));
        };
        let SettingsDraft::ProngSurface {
            surface: Some(surface),
            uv,
            hover_uv,
            hit_point_normal,
            params,
            placed, missed_click,
            preview,
            pick_surface: false,
            ..
        } = &mut pending.draft
        else {
            return Err(Error::Missing("prong surface selection"));
        };
        let Some((hit_uv,hit))=Self::surface_target_ray_hit(surface,ray,&limits) else {
            *missed_click=true; *hover_uv=None; *preview=None; *hit_point_normal=None;
            return Err(Error::Missing("click on the selected surface"));
        };
        let (site, body) = build_surface_prong(surface, hit_uv, hit, params, &limits)?;
        *uv = hit_uv;
        *hover_uv = Some(hit_uv);
        *hit_point_normal = hit;
        *preview = Some((site.clone(), body.clone()));
        placed.push((site, params.clone(), body));
        pending.message = settings_message(pending);
        let msg = pending.message.clone();
        self.report_measurement(Measurement::with_text(
            PRONG_ON_SURFACE,
            0.0,
            MeasureUnit::Count,
            msg,
        ));
        Ok(())
    }

    pub fn prong_surface_undo_last(&mut self) -> bool {
        let Some(pending) = &mut self.settings_pending else {
            return false;
        };
        if let SettingsDraft::ProngSurface { placed, .. } = &mut pending.draft
            && placed.pop().is_some()
        {
            pending.message = settings_message(pending);
            return true;
        }
        false
    }
}

/// Parse `SettingsMass [material=<id>]`; a different command returns `Ok(None)`.
pub fn parse_mass_command(text: &str) -> Result<Option<Option<String>>> {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = if lower.starts_with("settingsmass") {
        &trimmed["settingsmass".len()..]
    } else if lower.starts_with("settings mass") {
        &trimmed["settings mass".len()..]
    } else {
        return Ok(None);
    };
    let mut material = None;
    for token in rest.split_whitespace() {
        if let Some((key, value)) = token.split_once('=')
            && key.eq_ignore_ascii_case("material")
        {
            if value.trim().is_empty() {
                return Err(Error::Missing("settings material id"));
            }
            material = Some(value.trim().to_owned());
        } else {
            return Err(Error::Invalid("settings mass option"));
        }
    }
    Ok(Some(material))
}

/// The settings mass read-out.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsMassReport {
    pub material: String,
    pub material_name: String,
    pub volume_mm3: f64,
    pub grams: f64,
    pub dwt: f64,
    pub features: usize,
    /// Cutter features committed in this session; they remove metal and are excluded from mass.
    pub excluded_cutters: usize,
    /// Total volume the cutters remove, mm³.
    pub cutter_volume_mm3: f64,
    /// Metal left after the cutters are subtracted, mm³.
    pub net_volume_mm3: f64,
    pub net_grams: f64,
    pub net_dwt: f64,
    pub text: String,
}

fn entity_mesh(entity: &Entity) -> Result<Mesh> {
    match &entity.geometry {
        Geometry::Mesh(mesh) => Ok(mesh.clone()),
        _ => Err(Error::Invalid("settings mesh")),
    }
}

fn apply_surface_key_shortcut(lower: &str, params: &mut SurfaceProngParams) -> bool {
    match lower {
        "q" => params.diameter_mm = (params.diameter_mm - 0.05).max(0.05),
        "e" => params.diameter_mm = (params.diameter_mm + 0.05).min(10.0),
        "w" => params.drop_mm = (params.drop_mm + 0.05).min(50.0),
        "s" => params.drop_mm = (params.drop_mm - 0.05).max(-50.0),
        "a" => params.height_mm = (params.height_mm - 0.05).max(0.1),
        "d" => params.height_mm = (params.height_mm + 0.05).min(50.0),
        "z" => params.fillet = (params.fillet - 0.01).clamp(0.0, 1.0),
        "x" => params.fillet = (params.fillet + 0.01).clamp(0.0, 1.0),
        "f" => params.taper = (params.taper + 0.01).clamp(-0.5, 0.5),
        "v" => params.taper = (params.taper - 0.01).clamp(-0.5, 0.5),
        _ => return false,
    }
    true
}

fn merge_prong_edit(dst: &mut ProngEdit, src: &ProngEdit) {
    if let Some(v) = src.diameter_mm { dst.diameter_mm = Some(v); }
    if let Some(v) = src.height_mm { dst.height_mm = Some(v); }
    if let Some(v) = src.drop_mm { dst.drop_mm = Some(v); }
    if let Some(v) = src.angle_deg { dst.angle_deg = Some(v); }
    if let Some(v) = src.nudge { dst.nudge = Some(v); }
    if let Some(v) = src.fillet { dst.fillet = Some(v); }
    if let Some(v) = src.taper { dst.taper = Some(v); }
    if let Some(v) = src.rotate_deg { dst.rotate_deg = Some(v); }
}

fn parse_bead_direction(raw: &str) -> Result<BeadDirection> {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    match lower.as_str() {
        "f4" | "center" => Ok(BeadDirection::F4),
        "down" | "z" => Ok(BeadDirection::Down),
        _ => {
            let coords_str = lower
                .strip_prefix("object:")
                .or_else(|| lower.strip_prefix("point:"))
                .unwrap_or(&lower);
            let parts: Vec<f64> = coords_str
                .split(',')
                .map(|s| s.trim().parse::<f64>())
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|_| Error::Invalid("bead direction option"))?;
            if parts.len() != 3 || !parts.iter().all(|v| v.is_finite()) {
                return Err(Error::Invalid("bead direction option"));
            }
            Ok(BeadDirection::Object([parts[0], parts[1], parts[2]]))
        }
    }
}

fn rail_from_entity(entity: &Entity) -> Result<Option<Rail>> {
    if let Geometry::Curve(Curve::Circle {
        center,
        x,
        y,
        radius,
        ..
    }) = &entity.geometry
    {
        let c = entity.placement.point(*center)?;
        let m = entity.placement.0;
        let vec_mul = |v: Point3| -> Point3 {
            [
                m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
                m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
                m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
            ]
        };
        let axis = lamynus_core::settings::unit(lamynus_core::settings::cross(vec_mul(*x), vec_mul(*y)))?;
        return Ok(Some(Rail::new(c, axis, *radius)?));
    }
    Ok(None)
}

fn transform_mesh(mesh: &Mesh, placement: Transform) -> Result<Mesh> {
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    for pt in &mesh.vertices {
        vertices.push(placement.point(*pt)?);
    }
    Ok(Mesh {
        vertices,
        faces: mesh.faces.clone(),
        normals: Vec::new(),
        colors: mesh.colors.clone(),
        corner_uvs: mesh.corner_uvs.clone(),
    })
}

fn inverse_transform_mesh(mesh: &Mesh, placement: Transform) -> Result<Mesh> {
    placement.validate()?;
    let m = placement.0;
    let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    let c01 = -(m[1][0] * m[2][2] - m[1][2] * m[2][0]);
    let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
    let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
    if !det.is_finite() || det.abs() <= 1.0e-12 {
        return Err(Error::Invalid("singular affine matrix"));
    }
    let inv_det = 1.0 / det;
    let inv = [
        [c00 * inv_det, (-(m[0][1] * m[2][2] - m[0][2] * m[2][1])) * inv_det, (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_det],
        [c01 * inv_det, (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_det, (-(m[0][0] * m[1][2] - m[0][2] * m[1][0])) * inv_det],
        [c02 * inv_det, (-(m[0][0] * m[2][1] - m[0][1] * m[2][0])) * inv_det, (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_det],
    ];
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    for pt in &mesh.vertices {
        let d = [pt[0] - m[0][3], pt[1] - m[1][3], pt[2] - m[2][3]];
        vertices.push([
            inv[0][0] * d[0] + inv[0][1] * d[1] + inv[0][2] * d[2],
            inv[1][0] * d[0] + inv[1][1] * d[1] + inv[1][2] * d[2],
            inv[2][0] * d[0] + inv[2][1] * d[1] + inv[2][2] * d[2],
        ]);
    }
    Ok(Mesh {
        vertices,
        faces: mesh.faces.clone(),
        normals: Vec::new(),
        colors: mesh.colors.clone(),
        corner_uvs: mesh.corner_uvs.clone(),
    })
}

fn build_surface_prong(
    target: &SurfaceTarget,
    uv: [f64; 2],
    hit: Option<(Point3, Point3)>,
    params: &SurfaceProngParams,
    limits: &Limits,
) -> Result<(ProngSite, Mesh)> {
    match target {
        SurfaceTarget::Nurbs(surface) => prong_on_surface(surface, uv, params, limits),
        SurfaceTarget::Mesh(_) | SurfaceTarget::Trimmed(_) => {
            let (pt, n) = match hit {
                Some(pair) => pair,
                None => target.sample_point_normal(uv, limits)?,
            };
            prong_at_point_normal(pt, n, params)
        }
    }
}

fn near_surface(surface:&SurfaceTarget,q:Point3,tolerance:f64,limits:&Limits)->Option<([f64;2],Point3,Point3)> {
    for a in [2,1,0] {
        for sign in [-1.,1.] {
            let mut origin=q;
            origin[a]+=sign*tolerance*2.;
            let mut direction=[0.;3];
            direction[a]=-sign;
            let ray=lamynus_scene::camera::Ray{origin,direction};
            let Some((uv,hit))=Controller::surface_target_ray_hit(surface,ray,limits) else {continue};
            let (p,n)=match hit {Some(h)=>h,None=>surface.sample_point_normal(uv,limits).ok()?};
            if lamynus_addon_abi::session::dist(p,q)<=tolerance {return Some((uv,p,n));}
        }
    }
    None
}

fn build_surface_bead(
    target: &SurfaceTarget,
    uv: [f64; 2],
    params: &BeadOnSurfaceParams,
    limits: &Limits,
) -> Result<(SurfaceBead, Mesh)> {
    match target {
        SurfaceTarget::Nurbs(surface) => bead_on_surface(surface, uv, params, limits),
        SurfaceTarget::Mesh(_) | SurfaceTarget::Trimmed(_) => {
            let (pt, n) = target.sample_point_normal(uv, limits)?;
            bead_at_point_normal(pt, n, uv, params)
        }
    }
}

fn ray_hit_mesh(mesh: &Mesh, ray: lamynus_scene::camera::Ray) -> Option<([f64; 2], Point3, Point3)> {
    if mesh.faces.is_empty() || mesh.vertices.is_empty() {
        return None;
    }
    let sub3 = |a: Point3, b: Point3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot3 = |a: Point3, b: Point3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross3 = |a: Point3, b: Point3| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let mut best_t = f64::INFINITY;
    let mut best = None;
    for (fi, face) in mesh.faces.iter().enumerate() {
        if face.len() < 3 {
            continue;
        }
        let Some(&v0) = mesh.vertices.get(face[0] as usize) else { continue; };
        for k in 1..face.len() - 1 {
            let Some(&v1) = mesh.vertices.get(face[k] as usize) else { continue; };
            let Some(&v2) = mesh.vertices.get(face[k + 1] as usize) else { continue; };
            let e1 = sub3(v1, v0);
            let e2 = sub3(v2, v0);
            let pvec = cross3(ray.direction, e2);
            let det = dot3(e1, pvec);
            if det.abs() < 1.0e-9 {
                continue;
            }
            let inv_det = 1.0 / det;
            let tvec = sub3(ray.origin, v0);
            let u = dot3(tvec, pvec) * inv_det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let qvec = cross3(tvec, e1);
            let v = dot3(ray.direction, qvec) * inv_det;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = dot3(e2, qvec) * inv_det;
            if t > 1.0e-6 && t < best_t {
                if let Ok(n) = lamynus_core::settings::unit(cross3(e1, e2)) {
                    let pt = [
                        ray.origin[0] + ray.direction[0] * t,
                        ray.origin[1] + ray.direction[1] * t,
                        ray.origin[2] + ray.direction[2] * t,
                    ];
                    let face_u = (fi as f64 + 0.5) / mesh.faces.len() as f64;
                    best_t = t;
                    best = Some(([face_u.clamp(0.0, 1.0), 0.5], pt, n));
                }
            }
        }
    }
    best
}

fn editor_active_site_and_params(
    selected: &[(lamynus_core::identity::ObjectId, ProngPayload)],
    edits: &[ProngEdit],
    added: &[(ProngSite, ProngParams)],
    active_index: usize,
) -> Result<(ProngSite, ProngParams)> {
    if let Some((_, payload)) = selected.get(active_index) {
        let mut site = payload.site.clone();
        let mut p = payload.params.clone();
        if let Some(slot_edit) = edits.get(active_index)
            && !slot_edit.is_empty()
        {
            let mut sites = [site];
            let _ = edit_prong(&mut sites, 0, &p, slot_edit)?;
            site = sites.into_iter().next().unwrap();
            slot_edit.apply_to_params(&mut p);
        }
        return Ok((site, p));
    }
    if let Some((site, p)) = added.get(active_index.saturating_sub(selected.len())) {
        return Ok((site.clone(), p.clone()));
    }
    Err(Error::Missing("prong selection"))
}

fn rebuild_editor_previews(
    selected: &[(lamynus_core::identity::ObjectId, ProngPayload)],
    edits: &[ProngEdit],
    added: &[(ProngSite, ProngParams)],
) -> Result<Vec<Mesh>> {
    let mut meshes = Vec::with_capacity(selected.len() + added.len());
    for (idx, (_, payload)) in selected.iter().enumerate() {
        let slot_edit = edits.get(idx);
        let body = if slot_edit.is_none_or(ProngEdit::is_empty) {
            build_prong(&payload.site, &payload.params)?
        } else {
            let mut sites = [payload.site.clone()];
            edit_prong(&mut sites, 0, &payload.params, slot_edit.unwrap())?
        };
        meshes.push(body);
    }
    for (site, p) in added {
        meshes.push(build_prong(site, p)?);
    }
    Ok(meshes)
}

fn settings_message(pending: &SettingsPending) -> String {
    match &pending.draft {
        SettingsDraft::Prongs {
            gem_ids,
            row,
            set,
            ..
        } => {
            if row.is_none() {
                if gem_ids.is_empty() {
                    "Prong Builder: pick gems in viewport or load selection".to_owned()
                } else {
                    format!(
                        "Prong Builder: {} gem picked (pick at least 2 gems)",
                        gem_ids.len()
                    )
                }
            } else {
                format!(
                    "Prong Builder: {} prongs, {} mm³, {} min height",
                    set.count(),
                    Measurement::format_value(set.volume_mm3),
                    Measurement::format_value(set.min_height_mm),
                )
            }
        }
        SettingsDraft::Editor {
            selected,
            active_index,
            edits,
            added,
            pick_prong,
            pick_gem,
            ..
        } => {
            if *pick_prong && selected.is_empty() {
                return "Prong Editor: pick a prong in viewport".to_owned();
            }
            if *pick_gem {
                return "Prong Editor: pick a gem to re-orient active prong".to_owned();
            }
            let active_edit = edits.get(*active_index).cloned().unwrap_or_default();
            let fields = [
                active_edit.diameter_mm.map(|value| format!("D={value}")),
                active_edit.height_mm.map(|value| format!("H={value}")),
                active_edit.drop_mm.map(|value| format!("Drop={value}")),
                active_edit.angle_deg.map(|value| format!("A={value}")),
                active_edit.nudge.map(|value| format!("N={value}")),
                active_edit.fillet.map(|value| format!("F={value}")),
                active_edit.taper.map(|value| format!("T={value}")),
                active_edit.rotate_deg.map(|value| format!("R={value}")),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
            let added_note = if added.is_empty() {
                String::new()
            } else {
                format!(", +{} added", added.len())
            };
            format!(
                "Prong Editor: {} selected{}, {}",
                selected.len(),
                added_note,
                if fields.is_empty() {
                    "no edit yet".to_owned()
                } else {
                    fields
                }
            )
        }
        SettingsDraft::ProngSurface {
            surface,
            params,
            uv,
            placed,
            ..
        } => {
            if surface.is_none() {
                "Prong On Surface: pick a surface in viewport".to_owned()
            } else {
                format!(
                    "Prong On Surface: D={} H={} Drop={} at uv {:.3},{:.3} ({} placed) · Keys: Q/E Dia, W/S Drop, A/D Ht, Z/X Fillet, F/V Taper",
                    Measurement::format_value(params.diameter_mm),
                    Measurement::format_value(params.height_mm),
                    Measurement::format_value(params.drop_mm),
                    uv[0],
                    uv[1],
                    placed.len(),
                )
            }
        }
        SettingsDraft::Metal { piece, .. } => format!("Metal Piece: {}", piece.summary()),
        SettingsDraft::Border { border, .. } => format!("Channel Border: {}", border.summary()),
        SettingsDraft::Beads { row, .. } => format!("Bead On Curve: {}", row.summary()),
        SettingsDraft::SurfaceBead {pick_guide:true,..} => "Select a curve on the target surface".into(),
        SettingsDraft::SurfaceBead { bead, .. } => format!(
            "Bead On Surface: D={} at uv {:.3},{:.3}",
            Measurement::format_value(bead.diameter_mm),
            bead.uv[0],
            bead.uv[1]
        ),
        SettingsDraft::Pull {
            rail,
            mode,
            targets,
            results,
            ..
        } => {
            let moved = results
                .iter()
                .map(|result| result.displacement_mm)
                .fold(0.0, f64::max);
            format!(
                "Pull To Rail: {:?} {} objects onto r={} rail, max move {}",
                mode,
                targets.len(),
                Measurement::format_value(rail.radius_mm),
                Measurement::format_value(moved)
            )
        }
    }
}

/// `MeshPullReport` is part of the pull evidence; keep it reachable from the command module.
pub fn pull_report_text(report: &MeshPullReport) -> String {
    format!(
        "{:?} pull: {} vertices, max {} mm, radial error {} mm",
        report.mode,
        report.vertices,
        Measurement::format_value(report.max_displacement_mm),
        Measurement::format_value(report.max_radial_error_mm)
    )
}

/// Stage Metal Piece: the row offset by default, the committed channel border with `Border=On`,
/// or the picked curve in `Curve` mode. A missing border or curve is a typed refusal, never a
/// silent row-offset body.
fn metal_piece_for(
    row: &GemRow,
    border: Option<&ChannelBorder>,
    curve: Option<&Curve>,
    params: &MetalPieceParams,
    limits: &Limits,
) -> Result<MetalPiece> {
    if params.use_border {
        let border = border.ok_or(Error::Missing("metal piece channel border"))?;
        return build_metal_with_border(row, border, params);
    }
    if params.mode == MetalPieceMode::Curve {
        // The sheet's Curve mode prompts for a curve on the target surface and orients the
        // metal to it; a committed channel border and a picked curve are both such a curve.
        let curve = curve.ok_or(Error::Missing("metal piece curve"))?;
        return build_metal_along_curve(row, curve, params, limits);
    }
    build_metal_piece(row, params)
}
