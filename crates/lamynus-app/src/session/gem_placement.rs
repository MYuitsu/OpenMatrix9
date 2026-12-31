// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gems on curves and surfaces (`LAMYNUS-L2-04-10`).
//!
//! This module is the Matrix command surface of the placement family: `Gem on Curve`
//! (`gvGemOnCrv`), its advanced/taper and count/list/multi variants, `Gem on Surface`,
//! `Gem Follow`, `Gem Flow`, `Gem Splop`, `Gem Profile` and `Gem Guides`. It is a
//! dispatcher over the typed owner `lamynus_core::gem_placement`:
//!
//! * the domain (arc-length stations, surface frames, follow/flow/splop and the persisted
//!   link) lives in `lamynus_core::gem_placement`;
//! * this module turns a command into session state, computes the preview from the same
//!   service and commits ONE transaction on Apply, so Undo restores exactly the previous
//!   document;
//! * a preview never inserts an object; Cancel drops the session and leaves no phantom.
//!
//! The original Matrix command names are preserved and both the palette icons and the command
//! line reach the same handler.

use lamynus_core::{
    Error, Result,
    gem::{GemCut, GemId, GemRecord, GemShape, GemSpec, build_mesh, gem_record, girdle_outline},
    gem_placement::{
        CurveFit, CurveParams, CurvePlacement, GemCurveAnchor, GemStation, Orientation, PlacementLink, RowFit,
        PlacementSource, SplopParams, SurfaceParams, count_on_curve, flow_station,
        flow_surface_placement, place_on_curve, place_on_curve_variable,
        fit_gem_row, offset_station_y, place_gem_count_on_curve_with_offsets, place_gem_count_with_orientation, place_gem_count_with_target_frame, place_on_surface, scale_gem_spec, splop_station, station_at_arc, taper_specs, tilt_curve_station,
    },
    geometry::{Curve, Geometry, NurbsSurface, Point3, Transform},
    identity::{ObjectId, SourceStamp},
    model::{Entity, Extension, Group, GEM_EXTENSION_SLOT, GEM_PLACEMENT_EXTENSION_SLOT},
    transaction::Mutation,
};

use super::Controller;

/// `Builder Gem on Curve` palette icon / `gvGemOnCrv` (`LAMYNUS-L3-04-10-001`).
pub const ON_CURVE: &str = "BuilderGemOnCrv";
/// `Builder Gem on Curve Advanced` (`LAMYNUS-L3-04-10-002`).
pub const ON_CURVE_ADVANCED: &str = "BuilderGemOnCrvAdvanced";
/// `Builder Gem Count on Curve` (`LAMYNUS-L3-04-10-003`).
pub const COUNT_ON_CURVE: &str = "BuilderGemCountOnCrv";
/// `Builder Gem List on Curve` (`LAMYNUS-L3-04-10-004`).
pub const LIST_ON_CURVE: &str = "BuilderGemListOnCrv";
/// `Builder Gem on Curve Multi` (`LAMYNUS-L3-04-10-005`).
pub const ON_CURVE_MULTI: &str = "BuilderGemOnCrvMulti";
/// `Builder Gem on Surface` (`LAMYNUS-L3-04-10-007`).
pub const ON_SURFACE: &str = "BuilderGemOnSurface";
/// `Builder Gem Profile` (`LAMYNUS-L3-04-10-006`).
pub const PROFILE: &str = "BuilderGemProfile";
/// `Builder Gem Guides` (`LAMYNUS-L3-04-10-006`).
pub const GUIDES: &str = "BuilderGemGuides";
/// `Builder Gem Follow` (`LAMYNUS-L3-04-10-008`).
pub const FOLLOW: &str = "BuilderGemFollow";
/// Lamynus operation retained for rows that need to refresh their source link.
pub const REFRESH_LINKS: &str = "RefreshGemPlacementLinks";
/// `Builder GVD Gem Flow` (`LAMYNUS-L3-04-10-009`).
pub const FLOW: &str = "BuilderGVDGemFlow";
/// `Builder GVD Gem Splop` (`LAMYNUS-L3-04-10-010`).
pub const SPLOP: &str = "BuilderGVDGemSplop";
/// Command-line report of the placement links (`LAMYNUS-L3-04-10-011`).
pub const LINKS: &str = "GemPlacementLinks";

pub const EDIT_CURVE_ROW: &str = "EditGemOnCurve";
pub use lamynus_core::model::GEM_CURVE_ROW_SLOT as CURVE_ROW_SLOT;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct CurveRowOptions {
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) gap: f64,
    pub(crate) fit: RowFit,
    pub(crate) taper_gap: bool,
    pub(crate) mirror: bool,
    pub(crate) tops: bool,
    pub(crate) toward_origin: bool,
    pub(crate) flipped: bool,
    #[serde(default)]
    pub(crate) guide: Option<ObjectId>,
    #[serde(default)]
    pub(crate) snap_corners: bool,
    #[serde(default)]
    pub(crate) show_prongs: bool,
    #[serde(default)]
    pub(crate) prong_params: lamynus_core::settings::prong::ProngParams,
    /// Old recipes omit this field and retain the former two-size behavior.
    #[serde(default)]
    pub(crate) prong_blend: bool,
    #[serde(default)]
    pub(crate) sphere: bool,
    #[serde(default)]
    pub(crate) close: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) object_sources: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) object_prong_anchor: Option<ObjectId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) object_prong_path: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "is_zero_width")]
    pub(crate) object_width: f64,
    pub(crate) count: Option<usize>,
    pub(crate) center_step: Option<f64>,
}

fn is_zero_width(value: &f64) -> bool { *value == 0.0 }

impl Default for CurveRowOptions {
    fn default() -> Self {
        Self {
            start: 0.0, end: 100.0, gap: 0.2, fit: RowFit::Spacing,
            taper_gap: false, mirror: false, tops: false, toward_origin: false,
            flipped: false, guide: None, snap_corners: false,
            show_prongs: false, prong_params: Default::default(), prong_blend: true, sphere: false, close: false, object_sources: Vec::new(), object_prong_anchor: None, object_prong_path: Vec::new(), object_width: 0.0, count: None, center_step: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct CurveRowRecipe {
    id: ObjectId,
    source: ObjectId,
    index: usize,
    #[serde(default)]
    prong: bool,
    options: CurveRowOptions,
    spec: GemSpec,
    end_spec: Option<GemSpec>,
    z_offset: f64,
    roll: f64,
    #[serde(default)]
    follow_roll_delta: f64,
    material: String,
}

fn curve_row_recipe(entity: &Entity) -> Option<CurveRowRecipe> {
    let extension = entity.extension(CURVE_ROW_SLOT)?;
    (extension.version == 1).then(|| serde_json::from_str(&extension.payload).ok()).flatten()
}

fn curve_row_rolls(controller: &Controller, id: ObjectId)
    -> Result<(std::collections::BTreeMap<usize, f64>, Vec<SourceStamp>)> {
    let mut rolls = std::collections::BTreeMap::new();
    let mut stamps = Vec::new();
    let mut common = None;
    for entity in controller.document().entities.values() {
        if let Some(recipe) = curve_row_recipe(entity) && recipe.id == id {
            stamps.push(controller.document().stamp(entity.id)?);
            let mut shared = recipe.clone();
            shared.index = 0;
            shared.prong = false;
            shared.follow_roll_delta = 0.0;
            let shared = serde_json::to_string(&shared).map_err(|_| Error::Invalid("gem row recipe"))?;
            if common.as_ref().is_some_and(|expected| expected != &shared) {
                return Err(Error::Invalid("inconsistent gem row recipes"));
            }
            common.get_or_insert(shared);
            if !recipe.prong && recipe.options.object_sources.is_empty() {
                if !recipe.follow_roll_delta.is_finite()
                    || rolls.insert(recipe.index, recipe.follow_roll_delta).is_some() {
                    return Err(Error::Invalid("gem row station recipe"));
                }
            }
        }
    }
    Ok((rolls, stamps))
}

// Replay the persisted row before modifying its recipe; a manually moved stone
// must never acquire an offset derived from an unrelated baseline.
fn follow_row_recipe(session: &GemPlacementSession, controller: &Controller,
    mut recipe: CurveRowRecipe, before: Transform, after: Transform,
    cache: &mut std::collections::BTreeMap<ObjectId, Option<std::collections::BTreeMap<usize, Transform>>>)
    -> Result<Option<CurveRowRecipe>> {
    if recipe.prong || !recipe.options.object_sources.is_empty() { return Ok(None); }
    let frames = cache.entry(recipe.id).or_insert_with(|| {
        (|| -> Result<_> {
            let source = controller.document().entities.get(&recipe.source).ok_or(Error::Stale("gem row source"))?;
            let Geometry::Curve(curve) = &source.geometry else { return Err(Error::Invalid("gem row source")) };
            let mut replay = session.clone();
            replay.tool = GemPlacementTool::OnCurve;
            replay.curves = vec![(recipe.source, bake_curve(curve, source.placement, controller.coordinator.limits())?)];
            replay.edit_row = Some(recipe.id);
            (replay.row_rolls, replay.row_stamps) = curve_row_rolls(controller, recipe.id)?;
            replay.curve_row = recipe.options.clone();
            replay.spec = recipe.spec.clone();
            replay.end_spec = recipe.end_spec.clone();
            replay.material = recipe.material.clone();
            replay.params = CurveParams::spacing(INITIAL_SPACING_MM);
            replay.params.z_offset_mm = recipe.z_offset;
            replay.params.rotation_deg = recipe.roll;
            replay.recompute(controller)?;
            let plan = replay.plans.first().ok_or(Error::Missing("gem row preview"))?;
            Ok(plan.stations.iter().map(|station| (station.index, station.transform)).collect())
        })().ok()
    });
    let Some(frame) = frames.as_ref().and_then(|frames| frames.get(&recipe.index)) else { return Ok(None) };
    let tolerance = controller.document().effective_tolerance()?.absolute_mm;
    for i in 0..3 { for j in 0..4 {
        if (frame.0[i][j] - before.0[i][j]).abs() > if j == 3 { tolerance } else { 1e-8 } {
            return Ok(None);
        }
    }}
    recipe.follow_roll_delta = (recipe.follow_roll_delta + follow_frame_delta(before, after)).rem_euclid(360.0);
    Ok(Some(recipe))
}

pub(super) fn follow_frame_delta(before: Transform, after: Transform) -> f64 {
    let x = [before.0[0][0], before.0[1][0], before.0[2][0]];
    let next = [after.0[0][0], after.0[1][0], after.0[2][0]];
    let z = [before.0[0][2], before.0[1][2], before.0[2][2]];
    let cross = [x[1]*next[2]-x[2]*next[1], x[2]*next[0]-x[0]*next[2], x[0]*next[1]-x[1]*next[0]];
    (0..3).map(|i| z[i]*cross[i]).sum::<f64>().atan2((0..3).map(|i| x[i]*next[i]).sum()).to_degrees()
}

const DEFAULT_MATERIAL: &str = "diamond";
const DEFAULT_COLOR: [u8; 4] = [180, 180, 180, 255];
const INITIAL_SPACING_MM: f64 = 8.0;
const INITIAL_DIAMETER_MM: f64 = 6.0;

/// The placement tool an open session represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum GemPlacementTool {
    OnCurve,
    OnCurveAdvanced,
    CountOnCurve,
    ListOnCurve,
    OnCurveMulti,
    OnSurface,
    Follow,
    RefreshLinks,
    Flow,
    Splop,
    Profile,
    Guides,
}

impl GemPlacementTool {
    pub fn command(self) -> &'static str {
        match self {
            Self::OnCurve => ON_CURVE,
            Self::OnCurveAdvanced => ON_CURVE_ADVANCED,
            Self::CountOnCurve => COUNT_ON_CURVE,
            Self::ListOnCurve => LIST_ON_CURVE,
            Self::OnCurveMulti => ON_CURVE_MULTI,
            Self::OnSurface => ON_SURFACE,
            Self::Follow => FOLLOW,
            Self::RefreshLinks => REFRESH_LINKS,
            Self::Flow => FLOW,
            Self::Splop => SPLOP,
            Self::Profile => PROFILE,
            Self::Guides => GUIDES,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::OnCurve => "Gem on Curve",
            Self::OnCurveAdvanced => "Gem on Curve Advanced",
            Self::CountOnCurve => "Gem Count on Curve",
            Self::ListOnCurve => "Gem List on Curve",
            Self::OnCurveMulti => "Gem on Curve Multi",
            Self::OnSurface => "Gem on Surface",
            Self::Follow => "Gem Follow",
            Self::RefreshLinks => "Refresh Gem Placement Links",
            Self::Flow => "Gem Flow",
            Self::Splop => "Gem Splop",
            Self::Profile => "Gem Profile",
            Self::Guides => "Gem Guides",
        }
    }
    /// Tools that edit existing gems instead of inserting new ones.
    pub fn edits_existing(self) -> bool {
        matches!(self, Self::Follow | Self::RefreshLinks | Self::Flow | Self::Splop)
    }
    /// Tools that insert gems.
    pub fn inserts_gems(self) -> bool {
        matches!(
            self,
            Self::OnCurve
                | Self::OnCurveAdvanced
                | Self::CountOnCurve
                | Self::ListOnCurve
                | Self::OnCurveMulti
                | Self::OnSurface
        )
    }
}

/// Whether this module owns the feature id.
pub fn handles(feature: &str) -> bool {
    matches!(
        feature,
        ON_CURVE
            | ON_CURVE_ADVANCED
            | COUNT_ON_CURVE
            | LIST_ON_CURVE
            | ON_CURVE_MULTI
            | ON_SURFACE
            | PROFILE
            | GUIDES
            | FOLLOW
            | REFRESH_LINKS
            | FLOW
            | SPLOP
            | LINKS
    )
}

/// The typed command names that reach the same services.
pub fn command_name(text: &str) -> Option<&'static str> {
    match text.trim().to_ascii_lowercase().as_str() {
        "gvgemoncrv" | "gemoncrv" | "gem on curve" | "gemoncurve" | "buildergemoncrv" | "lamynus-gem-002" => Some(ON_CURVE),
        "gvgemoncrvadvanced" | "gemoncrvadvanced" | "gem on curve advanced" => {
            Some(ON_CURVE_ADVANCED)
        }
        "gvgemcountoncrv" | "gemcountoncrv" | "gem count on curve" => Some(COUNT_ON_CURVE),
        "gvgemlistoncrv" | "gemlistoncrv" | "gem list on curve" => Some(LIST_ON_CURVE),
        "gvgemoncrvmulti" | "gemoncrvmulti" | "gem on curve multi" => Some(ON_CURVE_MULTI),
        "gvorientgems" | "gvgemonsurface" | "gvgemonsrf" | "gemonsurface" | "gem on surface"
        | "buildergemonsurface" | "lamynus-gem-011" => Some(ON_SURFACE),
        "gvgemprofile" | "gemprofile" | "gem profile" => Some(PROFILE),
        "gvgemguides" | "gvgemgemguides" | "gemguides" | "gem guides" => Some(GUIDES),
        "gvgemfollow" | "gemfollow" | "gem follow" | "buildergemfollow" => Some(FOLLOW),
        "refreshgemplacementlinks" | "refresh gem placement links" => Some(REFRESH_LINKS),
        "gvgemflow" | "gemflow" | "gem flow" => Some(FLOW),
        "gvgemsplop" | "gemsplop" | "gem splop" => Some(SPLOP),
        "gemplacementlinks" | "gem placement links" | "gemlinks" => Some(LINKS),
        _ => [ON_CURVE, ON_CURVE_ADVANCED, COUNT_ON_CURVE, LIST_ON_CURVE, ON_CURVE_MULTI,
            ON_SURFACE, PROFILE, GUIDES, FOLLOW, REFRESH_LINKS, FLOW, SPLOP, LINKS]
            .into_iter().find(|feature| feature.eq_ignore_ascii_case(text.trim())),
    }
}

/// One gem edited by Follow/Flow/Splop.
#[derive(Debug, Clone)]
struct GemTarget {
    id: ObjectId,
    record: GemRecord,
    link: PlacementLink,
}

#[derive(Debug, Clone)]
struct SplopTarget {
    stamp: SourceStamp,
    record: GemRecord,
    link: Option<PlacementLink>,
}

/// One recomputed station for an existing gem. `station == None` means the source no longer
/// resolves: the link becomes a visible conflict while the gem keeps its last place.
#[derive(Debug, Clone)]
struct GemUpdate {
    gem: ObjectId,
    station: Option<GemStation>,
    link: PlacementLink,
    mesh: Option<lamynus_core::geometry::Mesh>,
}

/// A private, bounded snapshot is needed because Copy=No replaces the source mesh.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SplopMorphRecipe {
    version: u32,
    source_mesh: lamynus_core::geometry::Mesh,
    center_offset: [f64; 3],
    scale: f64,
    z_offset: f64,
    output_digest: [u8; 32],
}

fn splop_output_digest(mesh: &lamynus_core::geometry::Mesh, placement: Transform) -> Result<[u8; 32]> {
    use sha2::{Digest, Sha256};
    struct HashWriter(Sha256);
    impl std::io::Write for HashWriter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> { self.0.update(bytes); Ok(bytes.len()) }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    let mut writer = HashWriter(Sha256::new());
    serde_json::to_writer(&mut writer, &(mesh, placement)).map_err(|_| Error::Invalid("gem splop output hash"))?;
    Ok(writer.0.finalize().into())
}

fn splop_morph_extension(session: &GemPlacementSession, controller: &Controller, id: ObjectId,
    mesh: &lamynus_core::geometry::Mesh, placement: Transform) -> Result<lamynus_core::model::Extension> {
    let recipe = SplopMorphRecipe {
        version: 1,
        source_mesh: splop_original_mesh(controller, id)?.clone(),
        center_offset: session.splop_center_offset,
        scale: session.splop_radii[1] / session.splop_radii[0],
        z_offset: session.splop.z_offset_mm,
        output_digest: splop_output_digest(mesh, placement)?,
    };
    let payload = serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem splop recipe"))?;
    if payload.len() > lamynus_core::model::gem_splop_morph_payload_limit(controller.coordinator.limits()) {
        return Err(Error::Budget("gem splop recipe"));
    }
    lamynus_core::model::Extension::new(1, payload)
}

/// One open placement session. The session is the whole preview: nothing exists in the
/// document until Apply commits one transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GemBuilderPick {
    RowCurve,
    MultiPrimary,
    MultiSecondary,
    Surface,
    CuletGuide,
    CuletPoint,
    CuletCurve,
    CuletSurface,
    SurfaceGuide,
    Gem,
    PatternObject,
    ListGem,
    ReferenceGem,
    FollowGem,
    FlowGem,
    FlowBase,
    FlowLine,
    FlowPlane,
    FlowTarget,
    GuideGem,
    ProfileRail,
    SplopGem,
    SplopSurface,
    SplopCenter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MultiPattern { Square, SquarePinched, Hex, Arrow, ArrowPos, ArrowNeg }

/// User parameters retained between Count builder invocations, without document references.
#[derive(Debug, Clone)]
pub(super) struct GemCountSettings {
    spec: GemSpec,
    end_spec: Option<GemSpec>,
    material: String,
    count: Option<usize>,
    position: f64,
    end_z: Option<f64>,
    start_y: f64,
    end_y: Option<f64>,
    anchor: GemCurveAnchor,
    flip: bool,
    gap: f64,
    allowance: f64,
    reverse: bool,
    taper_gap: bool,
    z_offset: f64,
    rotation: f64,
    tilt: f64,
    pull: bool,
}

impl GemCountSettings {
    fn capture(session: &GemPlacementSession) -> Self {
        Self { spec: session.spec.clone(), end_spec: session.end_spec.clone(), material: session.material.clone(),
            count: session.count, position: if session.tool == GemPlacementTool::ListOnCurve { session.list_position } else { session.count_position }, end_z: session.count_end_z,
            start_y: session.count_start_y, end_y: session.count_end_y, anchor: session.count_anchor,
            flip: session.count_flip, gap: session.gap_mm, allowance: session.allowance_mm,
            reverse: session.list_reverse, taper_gap: session.curve_row.taper_gap,
            z_offset: session.params.z_offset_mm, rotation: session.params.rotation_deg, tilt: session.count_tilt_deg, pull: session.count_surface_pull }
    }

    fn restore(&self, session: &mut GemPlacementSession) {
        session.spec = self.spec.clone();
        session.end_spec = self.end_spec.clone();
        session.material = self.material.clone();
        session.count = self.count;
        if session.tool == GemPlacementTool::ListOnCurve { session.list_position = self.position; }
        else { session.count_position = self.position; }
        session.count_end_z = self.end_z;
        session.count_start_y = self.start_y;
        session.count_end_y = self.end_y;
        session.count_anchor = self.anchor;
        session.count_flip = self.flip;
        session.gap_mm = self.gap;
        session.allowance_mm = self.allowance;
        session.list_reverse = self.reverse;
        session.curve_row.taper_gap = self.taper_gap;
        session.params.z_offset_mm = self.z_offset;
        session.params.rotation_deg = self.rotation;
        session.count_tilt_deg = self.tilt;
        session.count_surface_pull = self.pull;
    }
}

#[derive(Debug, Clone)]
pub(super) struct GemListSettings {
    common: GemCountSettings,
    specs: Vec<GemSpec>,
}

impl GemListSettings {
    fn capture(session: &GemPlacementSession) -> Self {
        Self { common: GemCountSettings::capture(session), specs: session.list_specs.clone() }
    }
    fn restore(&self, session: &mut GemPlacementSession) {
        self.common.restore(session);
        if session.list_specs.is_empty() { session.list_specs = self.specs.clone(); }
    }
}

impl GemBuilderPick {
    pub(crate) fn prompt(self) -> &'static str {
        match self {
            Self::RowCurve => "Pick the row curve in the viewport",
            Self::MultiPrimary => "Pick the primary curve in the viewport",
            Self::MultiSecondary => "Pick a secondary curve in the viewport",
            Self::Surface => "Pick a surface or B-rep face in the viewport",
            Self::CuletGuide => "Pick a point, curve or surface to orient the culets",
            Self::CuletPoint => "Pick a point to orient the culets",
            Self::CuletCurve => "Pick a curve to orient the culets",
            Self::CuletSurface => "Pick a surface to orient the culets",
            Self::SurfaceGuide => "Pick a guide curve on the surface",
            Self::Gem => "Pick a gemstone to use as the pattern",
            Self::PatternObject => "Pick an object to use as the curve pattern",
            Self::ListGem => "Pick gems in order, then press Enter",
            Self::ReferenceGem => "Pick a gemstone for the spacing guides",
            Self::FollowGem => "Pick gems for Gem Follow; Enter to finish selection",
            Self::FlowGem => "Pick gems for Gem Flow; Enter to finish selection",
            Self::FlowBase => "Pick the base curve or surface for Gem Flow",
            Self::FlowLine => "Pick two points for the base line. Shift constrains the direction.",
            Self::FlowPlane => "Pick opposite corners of the base plane.",
            Self::FlowTarget => "Pick the target curve or surface for Gem Flow",
            Self::GuideGem => "Pick a gemstone for the profile",
            Self::ProfileRail => "Pick a rail curve for the profile",
            Self::SplopGem => "Pick a gemstone to splop",
            Self::SplopSurface => "Pick a surface or B-rep face for Gem Splop",
            Self::SplopCenter => "Pick the reference sphere center on the construction plane",
        }
    }

    pub(crate) fn accepts(self, document: &lamynus_core::model::Document, entity: &Entity) -> bool {
        match self {
            Self::RowCurve | Self::MultiPrimary | Self::MultiSecondary | Self::SurfaceGuide | Self::ProfileRail => matches!(entity.geometry, Geometry::Curve(_)),
            Self::Surface => matches!(entity.geometry, Geometry::Surface(_))
                || (cfg!(feature = "occt-brep") && matches!(entity.geometry, Geometry::Brep(_))),
            Self::CuletGuide => matches!(entity.geometry, Geometry::Point(_) | Geometry::Curve(_) | Geometry::Surface(_)),
            Self::CuletPoint => matches!(entity.geometry, Geometry::Point(_)),
            Self::CuletCurve => matches!(entity.geometry, Geometry::Curve(_)),
            Self::CuletSurface => matches!(entity.geometry, Geometry::Surface(_)),
            Self::SplopSurface => matches!(entity.geometry, Geometry::Surface(_))
                || (cfg!(feature = "occt-brep") && matches!(entity.geometry, Geometry::Brep(_))),
            Self::SplopCenter | Self::FlowLine | Self::FlowPlane => false,
            Self::FlowBase | Self::FlowTarget => matches!(entity.geometry, Geometry::Curve(_) | Geometry::Surface(_)),
            Self::FlowGem => gem_record(entity).is_some(),
            Self::GuideGem | Self::ReferenceGem => matches!(entity.geometry, Geometry::Instance(_)) || super::gem::entity_record(document, entity).is_some(),
            Self::Gem | Self::ListGem | Self::FollowGem | Self::SplopGem => super::gem::entity_record(document, entity).is_some(),
            Self::PatternObject => !matches!(entity.geometry, Geometry::Point(_)),
        }
    }
}

pub(crate) fn flow_base_dimensions(plane: lamynus_scene::camera::CPlane, point: Point3, ortho: bool) -> (f64, f64) {
    let project = |axis: Point3| (0..3).map(|i| (point[i] - plane.origin[i]) * axis[i]).sum::<f64>();
    let (x, y) = (project(plane.x), project(plane.y));
    if !ortho { (x, y) } else if x.abs() >= y.abs() { (x, 0.) } else { (0., y) }
}

fn count_surface_guide_orientation(
    surface: &NurbsSurface,
    trim: Option<&lamynus_core::rhino_semantics::TrimmedSurface>,
    point: Point3,
    flipped: bool,
    pull: bool,
    limits: &lamynus_core::budget::Limits,
) -> Result<(Point3, Orientation)> {
    let mut projected = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, point, limits)?;
    if let Some(trim) = trim
        && lamynus_core::rhino_semantics::classify_trim_uv(trim, projected.parameters)? != Some(true) {
        projected = closest_trim_boundary(surface, trim, point, limits)?;
    }
    let mut normal = lamynus_core::surface_kernel::normal(surface, projected.parameters[0], projected.parameters[1], limits)?;
    if flipped ^ trim.is_some_and(|trim| trim.reversed) { normal = normal.map(|v| -v); }
    Ok((if pull { projected.point } else { point }, Orientation::Axis(normal)))
}

fn count_surface_guide_trim(entity: &Entity, limits: &lamynus_core::budget::Limits)
    -> Result<Option<lamynus_core::rhino_semantics::TrimmedSurface>> {
    let trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, limits)?;
    if let Some(trim) = &trim {
        if !matches!(&entity.geometry, Geometry::Surface(surface) if *surface == trim.underlying) {
            return Err(Error::Invalid("trim surface source mismatch"));
        }
        lamynus_core::rhino_semantics::validate_trim_loop_topology_for_source_pick(trim)?;
    }
    Ok(trim)
}

/// Bounded nearest-witness search on polygonal UV trim edges; nonlinear edges are sampled.
fn closest_trim_boundary(
    surface: &NurbsSurface,
    trim: &lamynus_core::rhino_semantics::TrimmedSurface,
    point: Point3,
    limits: &lamynus_core::budget::Limits,
) -> Result<lamynus_core::curve_surface_ops::SurfaceProjection> {
    use lamynus_core::curve_surface_ops::SurfaceProjection;
    let mut best: Option<SurfaceProjection> = None;
    for polygon in std::iter::once(&trim.outer).chain(trim.inners.iter()) {
        for index in 0..polygon.len() {
            let a = polygon[index];
            let b = polygon[(index + 1) % polygon.len()];
            let evaluate = |t: f64| -> Result<SurfaceProjection> {
                let uv = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
                let witness = lamynus_core::surface_kernel::evaluate(surface, uv[0], uv[1], limits)?;
                let distance = witness.iter().zip(point).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
                if !distance.is_finite() { return Err(Error::Invalid("surface trim distance")); }
                Ok(SurfaceProjection { parameters: uv, point: witness, distance })
            };
            let mut local_t = 0.0;
            let mut local = evaluate(0.0)?;
            for step in 1..=8 {
                let t = step as f64 / 8.0;
                let candidate = evaluate(t)?;
                if candidate.distance < local.distance { local_t = t; local = candidate; }
            }
            let mut lo = (local_t - 0.125).max(0.0);
            let mut hi = (local_t + 0.125).min(1.0);
            for _ in 0..28 {
                let left = lo + (hi - lo) * 0.381_966_011_250_105_1;
                let right = hi - (hi - lo) * 0.381_966_011_250_105_1;
                let l = evaluate(left)?;
                let r = evaluate(right)?;
                if l.distance < local.distance { local = l; }
                if r.distance < local.distance { local = r; }
                if l.distance <= r.distance { hi = right; } else { lo = left; }
            }
            if best.as_ref().is_none_or(|candidate| local.distance < candidate.distance) { best = Some(local); }
        }
    }
    best.ok_or(Error::Invalid("empty surface trim"))
}

#[derive(Debug, Clone)]
pub struct GemPlacementSession {
    pub tool: GemPlacementTool,
    pub(crate) preview_id: ObjectId,
    pub(crate) preview_revision: u64,
    // Reuse the same source check across the panel and four viewport passes.
    curve_freshness: std::cell::Cell<Option<(lamynus_core::identity::SessionId, lamynus_core::identity::DocumentId, u64, u64, bool)>>,
    source_stamp: Option<SourceStamp>,
    guide_stamp: Option<SourceStamp>,
    orientation_stamps: Vec<SourceStamp>,
    object_stamps: Vec<SourceStamp>,
    object_definitions: Vec<(lamynus_core::identity::DefinitionId, u64)>,
    /// Last projected source width, keyed by document epoch and roll angle.
    object_roll_width: std::cell::RefCell<Option<(u64, u64, f64)>>,
    /// Projected width for a private Browser source, which is not yet in the document.
    browser_projected_width: Option<f64>,
    guide_definitions: Vec<(lamynus_core::identity::DefinitionId, u64)>,
    object_prong_verified: std::cell::RefCell<Option<(SourceStamp, Vec<ObjectId>)>>,
    follow_sources: Vec<(SourceStamp, GemSpec, Transform)>,
    follow_pave_frames: Vec<(ObjectId, SourceStamp, lamynus_core::gem_pave::PaveGemFrame)>,
    follow_control_history: Vec<(ObjectId, u64, lamynus_core::history::Recipe)>,
    follow_setting_history: Vec<(ObjectId, u64, lamynus_core::history::Recipe)>,
    pub(crate) follow_pave_prongs: Vec<(SourceStamp, Transform)>,
    pub(crate) follow_pave_meshes: std::collections::BTreeMap<ObjectId, lamynus_core::geometry::Mesh>,
    follow_pave_inputs: Vec<SourceStamp>,
    flow_free_sources: Vec<(SourceStamp, GemSpec, Transform)>,
    flow_free_stations: Vec<GemStation>,
    pub(crate) flow_prongs: Vec<(ObjectId, SourceStamp, Transform)>,
    // A base drawn within Flow is construction geometry, with no source object to resolve.
    pub(crate) flow_base_curve: Option<(Option<ObjectId>, Curve)>,
    pub(crate) flow_base_surface: Option<(Option<ObjectId>, NurbsSurface)>,
    pub(crate) flow_start: Option<lamynus_scene::camera::CPlane>,
    splop_sources: Vec<SplopTarget>,
    refresh_source_stamps: Vec<(ObjectId, Option<SourceStamp>)>,
    pub(crate) follow_axis: lamynus_core::gem_placement::GemNorthAxis,
    follow_stations: Vec<GemStation>,
    multi_source_stamps: Vec<SourceStamp>,
    pub(crate) multi_pattern: MultiPattern,
    pub(crate) multi_row_spacing: f64,
    pub(crate) curve_row: CurveRowOptions,
    pub(crate) builder_pick: Option<GemBuilderPick>,
    pub(crate) builder_styles: Vec<lamynus_core::gem_edits::GemStyle>,
    pub(crate) edit_row: Option<ObjectId>,
    row_rolls: std::collections::BTreeMap<usize, f64>,
    row_stamps: Vec<SourceStamp>,
    pub curve_prongs: Vec<lamynus_core::geometry::Mesh>,
    surface_hover: Option<(lamynus_scene::camera::Ray, Option<Point3>, Option<GemStation>)>,
    splop_hover_mesh: Option<lamynus_core::geometry::Mesh>,
    // Source object, source face ID and source-space display witness.
    pub(crate) surface_brep_face: Option<(ObjectId, uuid::Uuid, ([Point3; 3], f64))>,
    pub(crate) surface_flip: bool,
    pub surface_copy: bool,
    pub surface_snap: bool,
    pub(crate) surface_curve: bool,
    pub surface_spacing: f64,
    pub surface_guides: Vec<ObjectId>,
    pub material: String,
    pub spec: GemSpec,
    pub end_spec: Option<GemSpec>,
    pub params: CurveParams,
    pub surface_params: SurfaceParams,
    pub splop: SplopParams,
    pub splop_copy: bool,
    pub flow_copy: bool,
    pub flow_rigid: bool,
    pub flow_stretch: bool,
    pub flow_local: bool,
    pub flow_line: bool,
    pub flow_plane: bool,
    pub splop_rigid: bool,
    pub splop_radii: [f64; 2],
    pub splop_center_offset: [f64; 3],
    splop_points: Vec<Point3>,
    /// The run's curves with their world geometry, in selection order.
    pub curves: Vec<(ObjectId, Curve)>,
    /// Every selected surface, before a tool claims its target.
    pub surfaces: Vec<(ObjectId, NurbsSurface)>,
    /// The flow target curve (the selected curve).
    pub target: Option<(ObjectId, Curve)>,
    /// The flow target surface (the selected surface).
    pub target_surface: Option<(ObjectId, NurbsSurface)>,
    /// The surface a surface tool claims.
    pub surface: Option<(ObjectId, NurbsSurface)>,
    /// Gems edited by Follow/Flow/Splop.
    gems: Vec<GemTarget>,
    /// Curve plans of the preview (curve tools).
    pub plans: Vec<CurvePlacement>,
    /// Surface stations of the preview (surface tool).
    pub surface_stations: Vec<GemStation>,
    // Manual clicks preserve the material selected at each placement.
    surface_materials: Vec<String>,
    /// Recomputed stations for existing gems.
    updates: Vec<GemUpdate>,
    /// Explicit conflicts of a follow/flow/splop, as human-readable lines.
    pub conflicts: Vec<String>,
    /// Surface UV grid used by the surface tool.
    pub grid: usize,
    /// Exact station count requested with `Count=` (`LAMYNUS-L3-04-10-001`).
    pub count: Option<usize>,
    /// Start station for Gem Count on Curve, as a percentage of source arc length.
    pub count_position: f64,
    pub count_end_z: Option<f64>,
    pub count_start_y: f64,
    pub count_end_y: Option<f64>,
    pub count_anchor: GemCurveAnchor,
    pub count_toward_origin: bool,
    pub count_toward_y_axis: bool,
    pub count_tilt_deg: f64,
    pub count_surface_pull: bool,
    pub count_flip: bool,
    /// Gap and end allowance of the count tool.
    pub gap_mm: f64,
    pub allowance_mm: f64,
    /// Heterogeneous diameters of the list tool.
    pub diameters: Vec<f64>,
    /// Ordered stone specifications selected for Gem List on Curve.
    pub list_specs: Vec<GemSpec>,
    pub(crate) list_pending: Vec<SourceStamp>,
    /// Start position as a percentage of the source curve's arc length.
    pub list_position: f64,
    pub list_reverse: bool,
    /// Selected gemstone records, transforms and source stamps for profile/guides.
    pub guide_sources: Vec<(SourceStamp, GemSpec, Transform)>,
    /// Presence records that Gem View is active during this session.
    pub guide_saved_cameras: Option<std::collections::BTreeMap<lamynus_scene::workspace::ViewId, lamynus_scene::camera::Camera>>,
    pub guide_curves: Vec<(String, Curve)>,
    pub guide_points: Vec<Point3>,
    pub profile_size: [f64; 2],
    pub profile_rotation: [f64; 3],
    pub profile_offset: [f64; 3],
    pub profile_editing: bool,
    profile_edit_points: std::collections::BTreeMap<usize, Point3>,
    pub guide_profile: bool,
    pub guide_culet: bool,
    pub guide_north: bool,
    pub guide_information: bool,
    pub guide_info_axes: [bool; 3],
    pub guide_info_weight: bool,
    guide_flag_changes: GuideFlagChanges,
    pub guide_prong_points: bool,
    pub guide_horizontal_lines: bool,
    pub guide_vertical_lines: bool,
    pub guide_horizontal_length: f64,
    pub guide_vertical_length: f64,
    /// False uses a distance in mm; true uses a percentage of the girdle.
    pub guide_scale_mode: bool,
    pub guide_amount: f64,
    /// Latest feasible count of the count tool.
    pub fit: Option<CurveFit>,
}

/// View-only guides are scoped to the current open document and occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GemGuideFlags {
    pub culet: bool,
    pub north: bool,
    pub information: bool,
    pub axes: [bool; 3],
    pub weight: bool,
}

impl Default for GemGuideFlags {
    fn default() -> Self {
        Self { culet: false, north: false, information: false, axes: [true; 3], weight: false }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct GuideFlagChanges {
    culet: bool,
    north: bool,
    information: bool,
    axes: [bool; 3],
    weight: bool,
}

impl GemPlacementSession {
    pub(crate) fn profile_frame(&self) -> Result<Transform> {
        let (_, spec, placement) = self.guide_sources.first().ok_or(Error::Missing("profile gem"))?;
        let rotation = lamynus_core::gem::GemInstance::transform(self.profile_offset, self.profile_rotation, 1.)?;
        let scale = Transform::scale([self.profile_size[0] / spec.length_mm, self.profile_size[1] / spec.width_mm, 1.])?;
        placement.compose(rotation.compose(scale)?)
    }
    pub(crate) fn guide_flags_for(&self, controller: &Controller, id: ObjectId) -> GemGuideFlags {
        let mut flags = controller.gem_guide_flags(id);
        let changed = self.guide_flag_changes;
        if changed.culet { flags.culet = self.guide_culet; }
        if changed.north { flags.north = self.guide_north; }
        if changed.information { flags.information = self.guide_information; }
        for i in 0..3 { if changed.axes[i] { flags.axes[i] = self.guide_info_axes[i]; } }
        if changed.weight { flags.weight = self.guide_info_weight; }
        flags
    }

    fn sync_guide_controls(&mut self, controller: &Controller) {
        if self.guide_sources.is_empty() { return; }
        let flags: Vec<_> = self.guide_sources.iter().map(|(stamp, _, _)| self.guide_flags_for(controller, stamp.object)).collect();
        self.guide_culet = flags.iter().all(|flags| flags.culet);
        self.guide_north = flags.iter().all(|flags| flags.north);
        self.guide_information = flags.iter().all(|flags| flags.information);
        self.guide_info_axes = std::array::from_fn(|i| flags.iter().all(|flags| flags.axes[i]));
        self.guide_info_weight = flags.iter().all(|flags| flags.weight);
    }
}

/// Local gemstone weight; the occurrence transform is accounted for separately.
pub fn gem_guide_base_carat(record: &GemRecord) -> Option<f64> {
    if let Some(carat) = record.carat.filter(|value| value.is_finite() && *value > 0.0) { return Some(carat); }
    let density = lamynus_core::gem_edits::material_density(&record.material)?;
    lamynus_core::gem_edits::gem_weight(&record.spec, density).ok().map(|weight| weight.carat)
}

/// Information labels follow the gem's local axes even when the occurrence is rotated or scaled.
pub fn gem_guide_information(record: &GemRecord, placement: &Transform, flags: GemGuideFlags, base_carat: Option<f64>) -> String {
    let scales: [f64; 3] = std::array::from_fn(|column|
        (0..3).map(|row| placement.0[row][column].powi(2)).sum::<f64>().sqrt());
    let dimensions = [record.spec.length_mm, record.spec.width_mm, record.spec.depth_mm()];
    let mut lines = Vec::new();
    if flags.weight {
        let m = &placement.0;
        let determinant = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
        let weight = base_carat.filter(|_| determinant.is_finite() && determinant.abs() > 0.0)
            .map(|carat| format!("{:.3} ct", carat * determinant.abs()))
            .unwrap_or_else(|| "Weight unavailable".to_owned());
        lines.push(weight);
    }
    let axes: Vec<_> = ["X", "Y", "Z"].into_iter().enumerate().filter(|(i, _)| flags.axes[*i])
        .map(|(i, name)| format!("{name} {:.2}", dimensions[i] * scales[i])).collect();
    if !axes.is_empty() { lines.push(format!("{} mm", axes.join(" · "))); }
    lines.join("\n")
}

fn guide_gem_placement(document: &lamynus_core::model::Document, entity: &Entity) -> Result<Transform> {
    if let Geometry::Instance(id) = entity.geometry {
        let definition = document.definitions.get(&id).ok_or(Error::Missing("gem definition"))?;
        if definition.members.iter().any(|member| matches!(member.geometry, Geometry::Instance(_))) {
            return Err(Error::Unsupported("nested gem definition for guides"));
        }
        let mut recorded = definition.members.iter().filter_map(|member| gem_record(member).map(|record| (member, record)));
        let member = if let Some((member, record)) = recorded.next() {
            if recorded.next().is_some() { return Err(Error::Unsupported("ambiguous gem definition members")); }
            if !matches!(member.geometry, Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)) {
                return Err(Error::Unsupported("gem definition body for guides"));
            }
            if gem_record(entity).is_some_and(|root| root.spec != record.spec) {
                return Err(Error::Invalid("instance and member gem specifications disagree"));
            }
            member
        } else if gem_record(entity).is_some() {
            let mut bodies = definition.members.iter().filter(|member| matches!(member.geometry, Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)));
            let member = bodies.next().ok_or(Error::Missing("gem definition member"))?;
            if bodies.next().is_some() {
                return Err(Error::Unsupported("ambiguous gem definition members"));
            }
            member
        } else { return Err(Error::Missing("gem definition member")); };
        entity.placement.compose(member.placement)
    } else {
        Ok(entity.placement)
    }
}

fn guide_single_unrecorded_body(controller: &Controller, root: &Entity, record: &GemRecord) -> Result<Transform> {
    fn visit(controller: &Controller, entity: &Entity, parent: Transform, expected: &GemSpec,
        ancestors: &mut Vec<lamynus_core::identity::DefinitionId>, count: &mut u64,
        found: &mut Option<Transform>) -> Result<()> {
        let limits = controller.coordinator.limits();
        *count = count.checked_add(1).ok_or(Error::Overflow("gem guide members"))?;
        if *count > limits.max_nodes { return Err(Error::Budget("gem guide members")); }
        if gem_record(entity).is_some_and(|own| own.spec != *expected) {
            return Err(Error::Invalid("instance and member gem specifications disagree"));
        }
        let placement = parent.compose(entity.placement)?;
        match entity.geometry {
            Geometry::Instance(id) => {
                if ancestors.len() >= limits.max_depth { return Err(Error::Budget("gem guide instance depth")); }
                if ancestors.contains(&id) { return Err(Error::Invalid("gem guide instance cycle")); }
                let definition = controller.document().definitions.get(&id).ok_or(Error::Stale("gem definition"))?;
                ancestors.try_reserve(1).map_err(|_| Error::Budget("gem guide instance depth"))?;
                ancestors.push(id);
                for member in &definition.members { visit(controller, member, placement, expected, ancestors, count, found)?; }
                ancestors.pop();
            }
            Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_) => {
                if found.replace(placement).is_some() { return Err(Error::Unsupported("ambiguous gem definition members")); }
            }
            _ => {}
        }
        Ok(())
    }
    let mut found = None;
    visit(controller, root, Transform::identity(), &record.spec, &mut Vec::new(), &mut 0, &mut found)?;
    found.ok_or(Error::Missing("gem definition member"))
}

/// Resolve one occurrence, including a nested definition, without silently
/// choosing among multiple stones or conflicting instance/member records.
pub(super) fn guide_gem_source(controller: &Controller, entity: &Entity) -> Result<Option<(GemRecord, Transform)>> {
    if !matches!(entity.geometry, Geometry::Instance(_)) {
        return Ok(gem_record(entity).map(|record| (record, entity.placement)));
    }
    let sources = match super::gem_edits::report_gem_sources(controller, entity) {
        Ok(sources) => sources,
        Err(Error::Unsupported(_)) => {
            return match super::gem::entity_record(controller.document(), entity) {
                Some(record) => {
                    let placement = match guide_gem_placement(controller.document(), entity) {
                        Ok(placement) => placement,
                        Err(Error::Unsupported(_)) if gem_record(entity).is_some() => guide_single_unrecorded_body(controller, entity, &record)?,
                        Err(error) => return Err(error),
                    };
                    Ok(Some((record, placement)))
                }
                None => Err(Error::Unsupported("ambiguous gem definition members")),
            };
        }
        Err(error) => return Err(error),
    };
    if sources.is_empty() { return Ok(None); }
    if sources.len() != 1 { return Err(Error::Unsupported("ambiguous gem definition members")); }
    let (record, placement, path) = sources.into_iter().next().expect("one source");
    let mut member = entity;
    for id in path {
        if gem_record(member).is_some_and(|own| own.spec != record.spec) {
            return Err(Error::Invalid("instance and member gem specifications disagree"));
        }
        let Geometry::Instance(definition) = member.geometry else { return Err(Error::Invalid("gem member path")); };
        member = controller.document().definitions.get(&definition).ok_or(Error::Stale("gem definition"))?
            .members.iter().find(|item| item.id == id).ok_or(Error::Stale("gem member"))?;
    }
    if !matches!(member.geometry, Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)) {
        return Err(Error::Unsupported("gem definition body for guides"));
    }
    if gem_record(member).is_some_and(|own| own.spec != record.spec) {
        return Err(Error::Invalid("instance and member gem specifications disagree"));
    }
    Ok(Some((record, placement)))
}

/// The list retains physical dimensions, independent of the source instance's pose.
fn list_gem_spec(controller: &Controller, entity: &Entity) -> Result<GemSpec> {
    let (record, placement) = guide_gem_source(controller, entity)?.ok_or(Error::Missing("gem list item"))?;
    let [x, y, z] = super::gem_edits::report_orthogonal_scales(placement)?;
    let mut spec = record.spec;
    spec.length_mm *= x;
    spec.width_mm *= y;
    spec.corner_mm *= x.min(y);
    if let Some(profile) = &mut spec.profile {
        for point in profile {
            point[0] *= x;
            point[1] *= y;
        }
    }
    spec.girdle_mm *= z;
    spec.crown_height_mm *= z;
    spec.pavilion_depth_mm *= z;
    spec.validate()?;
    Ok(spec)
}

/// Sample the reference's transformed circular guide and offset it in its world
/// plane. `spacing_mm` is a world-space diameter increment, so each side moves
/// by half that value even when the reference instance is scaled or sheared.
pub fn surface_reference_spacing_ring(placement: Transform, diameter_mm: f64, spacing_mm: f64) -> Result<Vec<Point3>> {
    if !diameter_mm.is_finite() || diameter_mm <= 0. || !spacing_mm.is_finite() || spacing_mm < 0. {
        return Err(Error::Invalid("surface reference spacing"));
    }
    placement.validate()?;
    let axis_x = [placement.0[0][0], placement.0[1][0], placement.0[2][0]];
    let axis_y = [placement.0[0][1], placement.0[1][1], placement.0[2][1]];
    let cross = |a: Point3, b: Point3| [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
    let normalize = |v: Point3| -> Result<Point3> {
        let length = v.iter().map(|value| value * value).sum::<f64>().sqrt();
        if !length.is_finite() || length <= 1e-12 { return Err(Error::Invalid("surface reference frame")); }
        Ok(v.map(|value| value / length))
    };
    let normal = normalize(cross(axis_x, axis_y))?;
    let mut points = Vec::new();
    points.try_reserve_exact(25).map_err(|_| Error::Budget("surface reference ring"))?;
    for side in 0..=24 {
        let (sin, cos) = (std::f64::consts::TAU * side as f64 / 24.).sin_cos();
        let point = placement.point([diameter_mm * 0.5 * cos, diameter_mm * 0.5 * sin, 0.])?;
        let tangent = std::array::from_fn(|i| -sin * axis_x[i] + cos * axis_y[i]);
        let outward = normalize(cross(tangent, normal))?;
        let result = std::array::from_fn(|i| point[i] + 0.5 * spacing_mm * outward[i]);
        if result.iter().any(|value: &f64| !value.is_finite()) { return Err(Error::Invalid("surface reference ring")); }
        points.push(result);
    }
    Ok(points)
}

fn gem_girdle_curve(
    spec: &GemSpec,
    placement: Transform,
    size: [f64; 2],
    rotation: [f64; 3],
    offset: [f64; 3],
    use_profile_controls: bool,
    guide_adjustment: Option<(bool, f64)>,
    limits: &lamynus_core::budget::Limits,
) -> Result<Curve> {
    if use_profile_controls && (!size.iter().all(|v| v.is_finite() && *v > 0.0)
        || !rotation.iter().chain(offset.iter()).all(|v| v.is_finite())) {
        return Err(Error::Invalid("gem profile parameters"));
    }
    let mut outline = girdle_outline(spec)?;
    if let Some((scale_mode, amount)) = guide_adjustment {
        if !amount.is_finite() { return Err(Error::Invalid("gem guide amount")); }
        if scale_mode {
            if amount <= 0.0 { return Err(Error::Invalid("gem guide scale")); }
            for p in &mut outline { p[0] *= amount / 100.0; p[1] *= amount / 100.0; }
        } else if amount != 0.0 {
            outline = offset_girdle(&outline, amount)?;
        }
    }
    let mut points = Vec::new();
    points.try_reserve_exact(outline.len()).map_err(|_| Error::Budget("gem profile points"))?;
    let (sx, cx) = rotation[0].to_radians().sin_cos();
    let (sy, cy) = rotation[1].to_radians().sin_cos();
    let (sz, cz) = rotation[2].to_radians().sin_cos();
    for mut p in outline {
        if use_profile_controls {
            p[0] *= size[0] / spec.length_mm;
            p[1] *= size[1] / spec.width_mm;
            p = [p[0], p[1] * cx - p[2] * sx, p[1] * sx + p[2] * cx];
            p = [p[0] * cy + p[2] * sy, p[1], -p[0] * sy + p[2] * cy];
            p = [p[0] * cz - p[1] * sz, p[0] * sz + p[1] * cz, p[2]];
            for axis in 0..3 { p[axis] += offset[axis]; }
        }
        points.push(placement.point(p)?);
    }
    let mut segments = Vec::new();
    for index in 0..points.len() {
        let start = points[index];
        let end = points[(index + 1) % points.len()];
        if start != end {
            segments.push(Curve::Line { start, end, domain: [0.0, 1.0] });
        }
    }
    let curve = Curve::Polycurve { segments, reversed: false };
    curve.validate(limits)?;
    Ok(curve)
}

// Intersect adjacent offset edges, rejecting collapsed or self-intersecting
// results instead of committing an invalid guide.
fn offset_girdle(outline: &[Point3], amount: f64) -> Result<Vec<Point3>> {
    if outline.len() < 3 || !amount.is_finite() { return Err(Error::Invalid("gem guide outline")); }
    let n = outline.len();
    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let a = outline[i];
        let b = outline[(i + 1) % n];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy);
        if length <= 1e-12 { return Err(Error::Invalid("gem guide outline edge")); }
        edges.push(([dx / length, dy / length], [dy / length, -dx / length]));
    }
    let mut points = Vec::with_capacity(n);
    for i in 0..n {
        let prev = edges[(i + n - 1) % n];
        let next = edges[i];
        let denom = 1.0 + prev.1[0] * next.1[0] + prev.1[1] * next.1[1];
        if denom <= 1e-9 { return Err(Error::Invalid("gem guide offset corner")); }
        points.push([outline[i][0] + amount * (prev.1[0] + next.1[0]) / denom,
                     outline[i][1] + amount * (prev.1[1] + next.1[1]) / denom, outline[i][2]]);
    }
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let direction = edges[i].0;
        if (b[0] - a[0]) * direction[0] + (b[1] - a[1]) * direction[1] <= 1e-10 {
            return Err(Error::Invalid("gem guide offset collapses"));
        }
    }
    // Even when every edge retains its direction, distant portions of a
    // concave outline can cross. Adjacent segments share a valid endpoint.
    let cross = |a: Point3, b: Point3, c: Point3| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let on_segment = |a: Point3, b: Point3, p: Point3| {
        p[0] >= a[0].min(b[0]) - 1e-10 && p[0] <= a[0].max(b[0]) + 1e-10
            && p[1] >= a[1].min(b[1]) - 1e-10 && p[1] <= a[1].max(b[1]) + 1e-10
    };
    for i in 0..n {
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) { continue; }
            let (a, b, c, d) = (points[i], points[(i + 1) % n], points[j], points[(j + 1) % n]);
            let (ab_c, ab_d, cd_a, cd_b) = (cross(a, b, c), cross(a, b, d), cross(c, d, a), cross(c, d, b));
            let opposite = |x: f64, y: f64| (x > 1e-10 && y < -1e-10) || (x < -1e-10 && y > 1e-10);
            if (opposite(ab_c, ab_d) && opposite(cd_a, cd_b))
                || (ab_c.abs() <= 1e-10 && on_segment(a, b, c))
                || (ab_d.abs() <= 1e-10 && on_segment(a, b, d))
                || (cd_a.abs() <= 1e-10 && on_segment(c, d, a))
                || (cd_b.abs() <= 1e-10 && on_segment(c, d, b)) {
                return Err(Error::Invalid("gem guide offset intersects itself"));
            }
        }
    }
    Ok(points)
}

// Restore the requested arc-space clearance after corner snapping moves a
// station. Corner stations stay fixed; free stations move only as needed.
// This does not prove Euclidean clearance across a sharp bend.
fn reflow_snapped_open_row(plan: &mut CurvePlacement, curve: &Curve, params: &CurveParams,
    snapped: &std::collections::BTreeSet<usize>, gap: f64, taper_gap: bool,
    preserve_ends: bool, fit: Option<RowFit>, limits: &lamynus_core::budget::Limits) -> Result<()> {
    let n = plan.stations.len();
    if n < 2 || snapped.is_empty() || plan.closed || params.allow_overlap { return Ok(()); }
    let (sin, cos) = params.rotation_deg.to_radians().sin_cos();
    let extents = plan.stations.iter().map(|station| {
        let outline = girdle_outline(&station.spec)?;
        Ok(outline.iter().map(|point| point[0] * cos - point[1] * sin)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), value| (lo.min(value), hi.max(value))))
    }).collect::<Result<Vec<_>>>()?;
    let mean = ((extents[0].1 - extents[0].0) + (extents[n - 1].1 - extents[n - 1].0)) * 0.5;
    if !mean.is_finite() || mean <= 0. { return Err(Error::Invalid("gem corner clearance")); }
    let pitches: Vec<f64> = extents.windows(2).map(|pair| {
        let body = pair[0].1 - pair[1].0;
        body + if taper_gap { gap * body / mean } else { gap }
    }).collect();
    if pitches.iter().any(|pitch| !pitch.is_finite() || *pitch <= 0.) {
        return Err(Error::Invalid("gem corner clearance"));
    }
    let fixed: Vec<bool> = plan.stations.iter().enumerate().map(|(i, station)|
        snapped.contains(&station.index) || (preserve_ends && (i == 0 || i + 1 == n))).collect();
    let original: Vec<f64> = plan.stations.iter().map(|station| station.arc_length_mm).collect();
    let mut lower = vec![plan.range[0]; n];
    for i in 0..n {
        if i > 0 { lower[i] = lower[i - 1] + pitches[i - 1]; }
        if fixed[i] {
            if original[i] + 1e-9 < lower[i] { return Err(Error::Invalid("corner snaps cannot maintain gem spacing")); }
            lower[i] = original[i];
        }
    }
    let mut upper = vec![plan.range[1]; n];
    for i in (0..n).rev() {
        if i + 1 < n { upper[i] = upper[i + 1] - pitches[i]; }
        if fixed[i] {
            if original[i] > upper[i] + 1e-9 { return Err(Error::Invalid("corner snaps cannot maintain gem spacing")); }
            upper[i] = original[i];
        }
        if lower[i] > upper[i] + 1e-9 { return Err(Error::Invalid("corner snaps cannot maintain gem spacing")); }
    }
    let mut previous = plan.range[0];
    let mut placed = Vec::with_capacity(n);
    for i in 0..n {
        let min = if i == 0 { lower[i] } else { lower[i].max(previous + pitches[i - 1]) };
        let arc = original[i].max(min).min(upper[i]);
        if (arc - original[i]).abs() > 1e-9 {
            let index = plan.stations[i].index;
            plan.stations[i] = station_at_arc(curve, arc, &plan.stations[i].spec, params, limits)?;
            plan.stations[i].index = index;
        }
        previous = arc;
        placed.push(arc);
    }
    // Spacing mode retains equal extra clearance; Size Gems retains the
    // requested clearance. Do not silently turn either into uneven spacing.
    if matches!(fit, Some(RowFit::Spacing | RowFit::SizeGems)) {
        let tolerance = 1e-7 * (plan.range[1] - plan.range[0]).max(1.);
        let residuals: Vec<_> = placed.windows(2).zip(&pitches)
            .map(|(pair, pitch)| pair[1] - pair[0] - pitch).collect();
        let reference = if fit == Some(RowFit::SizeGems) { 0. } else { residuals[0] };
        if residuals.iter().any(|value| (*value - reference).abs() > tolerance) {
            return Err(Error::Invalid("corner snaps cannot maintain the selected spacing method"));
        }
    }
    Ok(())
}

// Approximate reference directions intersect Lamynus's own girdle. Rounded
// directions do not reproduce the original guide positions exactly.
fn gem_prong_points(spec: &GemSpec, placement: Transform, scale_mode: bool, amount: f64) -> Result<Vec<Point3>> {
    let supported = spec.shape == GemShape::Round
        || matches!(spec.shape, GemShape::Oval | GemShape::Marquise | GemShape::Pear) && spec.cut != GemCut::Pearl
        || spec.shape == GemShape::Princess && matches!(spec.cut, GemCut::Diamond | GemCut::Simple)
        || spec.shape == GemShape::Emerald && spec.cut != GemCut::Pearl
        || matches!(spec.shape, GemShape::CushionSquare | GemShape::Octagon) && spec.cut == GemCut::Diamond
        || spec.shape == GemShape::EmeraldSquare && matches!(spec.cut, GemCut::Diamond | GemCut::Simple);
    if !supported || spec.profile.is_some() {
        return Err(Error::Unsupported("prong points require a supported gem shape and cut"));
    }
    let mut outline = girdle_outline(spec)?;
    if scale_mode {
        if !amount.is_finite() || amount <= 0.0 { return Err(Error::Invalid("gem guide scale")); }
        for p in &mut outline { p[0] *= amount / 100.0; p[1] *= amount / 100.0; }
    } else if amount != 0.0 {
        outline = offset_girdle(&outline, amount)?;
    }
    let angles: &[f64] = if spec.shape == GemShape::Octagon {
        &[0., 15., 45., 75., 90., 105., 135., 165., 180., 195., 225., 255., 270., 285., 315., 345.]
    } else if spec.shape == GemShape::CushionSquare {
        &[0., 30., 45., 60., 90., 120., 135., 150., 180., 210., 225., 240., 270., 300., 315., 330.]
    } else if spec.shape == GemShape::EmeraldSquare && spec.cut == GemCut::Diamond {
        &[0., 35., 45., 55., 90., 125., 135., 145., 180., 215., 225., 235., 270., 305., 315., 325.]
    } else if spec.shape == GemShape::EmeraldSquare {
        &[0., 37.5, 45., 52.5, 90., 127.5, 135., 142.5, 180., 217.5, 225., 232.5, 270., 307.5, 315., 322.5]
    } else if spec.shape == GemShape::Pear && spec.cut == GemCut::Diamond {
        &[0., 30., 37.5, 75., 127.5, 150., 180., 210., 232.5, 285., 322.5, 330.]
    } else if spec.shape == GemShape::Pear && spec.cut == GemCut::Simple {
        &[0., 37.5, 47.5, 75., 115., 127.5, 180., 232.5, 245., 285., 312.5, 322.5]
    } else if spec.shape == GemShape::Pear {
        &[0., 37.5, 45., 75., 115., 127.5, 180., 232.5, 245., 285., 315., 322.5]
    } else if spec.shape == GemShape::Emerald && spec.cut == GemCut::Diamond {
        &[0., 37.5, 45., 55., 90., 125., 135., 142.5, 180., 217.5, 225., 235., 270., 305., 315., 322.5]
    } else if spec.shape == GemShape::Emerald {
        &[0., 40., 45., 52.5, 90., 127.5, 135., 140., 180., 220., 225., 232.5, 270., 307.5, 315., 320.]
    } else if spec.shape == GemShape::Princess {
        &[0., 35., 45., 55., 90., 125., 135., 145., 180., 215., 225., 235., 270., 305., 315., 325.]
    } else if spec.shape == GemShape::Marquise && spec.cut == GemCut::Diamond {
        &[0.0, 18.0, 45.0, 90.0, 135.0, 162.0, 180.0, 198.0, 225.0, 270.0, 315.0, 342.0]
    } else if spec.shape == GemShape::Marquise {
        &[0.0, 30.0, 60.0, 90.0, 120.0, 150.0, 180.0, 210.0, 240.0, 270.0, 300.0, 330.0]
    } else if spec.shape == GemShape::Oval && spec.cut != GemCut::Diamond {
        &[0.0, 22.5, 45.0, 90.0, 135.0, 157.5, 180.0, 202.5, 225.0, 270.0, 315.0, 337.5]
    } else {
        &[0.0, 30.0, 45.0, 90.0, 135.0, 150.0, 180.0, 210.0, 225.0, 270.0, 315.0, 330.0]
    };
    let mut result = Vec::with_capacity(angles.len());
    for &degrees in angles {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (mut dx, mut dy) = (cos * spec.length_mm, sin * spec.width_mm);
        let length = dx.hypot(dy);
        dx /= length;
        dy /= length;
        let mut nearest = f64::INFINITY;
        for i in 0..outline.len() {
            let a = outline[i];
            let b = outline[(i + 1) % outline.len()];
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let denom = dx * ey - dy * ex;
            if denom.abs() < 1e-12 { continue; }
            let distance = (a[0] * ey - a[1] * ex) / denom;
            let along = (a[0] * dy - a[1] * dx) / denom;
            if distance >= 0.0 && (-1e-9..=1.0 + 1e-9).contains(&along) { nearest = nearest.min(distance); }
        }
        if !nearest.is_finite() { return Err(Error::Invalid("gem guide ray intersection")); }
        result.push(placement.point([nearest * dx, nearest * dy, 0.0])?);
    }
    Ok(result)
}

fn guide_line(point: Point3, direction: Point3, length: f64) -> Result<Curve> {
    let magnitude = direction.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !length.is_finite() || length <= 0.0 || !magnitude.is_finite() || magnitude <= 1e-12 {
        return Err(Error::Invalid("prong guide line length or direction"));
    }
    let half = length / (2.0 * magnitude);
    let start = std::array::from_fn(|i| point[i] - direction[i] * half);
    let end = std::array::from_fn(|i| point[i] + direction[i] * half);
    Ok(Curve::Line { start, end, domain: [0.0, 1.0] })
}

// Find the closest intersection with a plane perpendicular to a previous-row
// tangent. Nonlinear crossings and sampled tangent extrema are refined separately.
fn multi_cross_section(curve: &Curve, origin: Point3, normal: Point3, tolerance: f64,
    limits: &lamynus_core::budget::Limits) -> Result<f64> {
    let signed = |fraction: f64| -> Result<(f64, Point3)> {
        let point = lamynus_core::curve_ops::point_at(curve, fraction, limits)?;
        Ok(((0..3).map(|i| (point[i] - origin[i]) * normal[i]).sum(), point))
    };
    let samples = if matches!(curve, Curve::Line { .. }) { 1usize } else { 128usize };
    let mut fractions: Vec<_> = (0..=samples).map(|index| index as f64 / samples as f64).collect();
    curve_parameter_boundaries(curve, 0.0, 1.0, &mut fractions);
    if fractions.len() as u64 > limits.max_points { return Err(Error::Budget("multi curve cross sections")); }
    fractions.sort_by(f64::total_cmp);
    fractions.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let derivative = |fraction: f64| -> Result<f64> {
        let tangent = lamynus_core::curve_ops::tangent_at(curve, fraction, limits)?;
        Ok((0..3).map(|axis| tangent[axis] * normal[axis]).sum())
    };
    let refine_crossing = |mut lo: f64, mut hi: f64, mut left: f64| -> Result<f64> {
        for _ in 0..40 {
            let mid = (lo + hi) * 0.5;
            let (middle, _) = signed(mid)?;
            if (left < 0.0) == (middle < 0.0) { lo = mid; left = middle; } else { hi = mid; }
        }
        Ok((lo + hi) * 0.5)
    };
    let mut hits = Vec::new();
    let (mut previous, _) = signed(0.0)?;
    let mut previous_derivative = if samples > 1 { derivative(0.0).ok() } else { None };
    let mut on_plane = previous.abs() <= tolerance;
    if on_plane { hits.push(0.0); }
    for interval in fractions.windows(2) {
        let [start, hi] = [interval[0], interval[1]];
        let (value, _) = signed(hi)?;
        let current_derivative = if samples > 1 { derivative(hi).ok() } else { None };
        if let (Some(left_derivative), Some(right_derivative)) = (previous_derivative, current_derivative)
            && left_derivative * right_derivative < 0.0 {
            let mut lo = start;
            let mut upper = hi;
            let mut left = left_derivative;
            for _ in 0..40 {
                let mid = (lo + upper) * 0.5;
                let middle = derivative(mid)?;
                if (left < 0.0) == (middle < 0.0) { lo = mid; left = middle; } else { upper = mid; }
            }
            let extremum = (lo + upper) * 0.5;
            let (extreme_value, _) = signed(extremum)?;
            if extreme_value.abs() <= tolerance { hits.push(extremum); }
            if previous * extreme_value < 0.0 {
                hits.push(refine_crossing(start, extremum, previous)?);
            }
            if extreme_value * value < 0.0 {
                hits.push(refine_crossing(extremum, hi, extreme_value)?);
            }
        }
        if value.abs() <= tolerance {
            if on_plane { return Err(Error::Unsupported("multi curve overlaps cross-section plane")); }
            hits.push(hi);
            on_plane = true;
        } else {
            if previous * value < 0.0 {
                hits.push(refine_crossing(start, hi, previous)?);
            }
            on_plane = false;
        }
        previous = value;
        previous_derivative = current_derivative;
    }
    let mut best: Option<(f64, f64)> = None;
    for fraction in hits {
        let (_, point) = signed(fraction)?;
        let distance = (0..3).map(|i| (point[i] - origin[i]).powi(2)).sum::<f64>();
        if best.is_none_or(|(_, current)| distance < current) { best = Some((fraction, distance)); }
    }
    best.map(|(fraction, _)| fraction).ok_or(Error::Missing("secondary curve cross-section"))
}

fn offset_station_tangent(station: &mut GemStation, offset: f64) -> Result<()> {
    if !offset.is_finite() { return Err(Error::Invalid("gem tangent offset")); }
    for axis in 0..3 {
        station.point[axis] += offset * station.tangent[axis];
        station.transform.0[axis][3] = station.point[axis];
    }
    Ok(())
}

// Matrix GetParamSplit divides the chord according to the adjacent radii,
// then projects that point back to the source curve.
fn multi_split_point(curve: &Curve, a: Point3, b: Point3, width_a: f64, width_b: f64,
    limits: &lamynus_core::budget::Limits) -> Result<Point3> {
    let distance = (0..3).map(|axis| (b[axis] - a[axis]).powi(2)).sum::<f64>().sqrt();
    if distance <= 1e-12 { return Err(Error::Invalid("multi split coincident stations")); }
    let weight = 0.5 + (width_a - width_b) / (4.0 * distance);
    let chord = std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * weight);
    Ok(lamynus_core::curve_surface_ops::closest_point_on_curve(curve, chord, limits)?.1)
}

fn multi_station_at_point(curve: &Curve, desired: Point3, spec: &GemSpec, params: &CurveParams,
    tolerance: f64, limits: &lamynus_core::budget::Limits) -> Result<GemStation> {
    let (closest, source_point, _) = lamynus_core::curve_surface_ops::closest_point_on_curve(curve, desired, limits)?;
    let target_arc = lamynus_core::curve_ops::length_between(curve, 0.0, closest, limits)?;
    let base = station_at_arc(curve, target_arc, spec, &params.with_z_offset(0.0), limits)?;
    let displacement: Point3 = std::array::from_fn(|i| desired[i] - source_point[i]);
    let axial = (0..3).map(|i| displacement[i] * base.axis[i]).sum::<f64>();
    let lateral = [base.axis[1] * base.tangent[2] - base.axis[2] * base.tangent[1],
        base.axis[2] * base.tangent[0] - base.axis[0] * base.tangent[2],
        base.axis[0] * base.tangent[1] - base.axis[1] * base.tangent[0]];
    let side_offset = (0..3).map(|i| displacement[i] * lateral[i]).sum::<f64>();
    let along = (0..3).map(|i| displacement[i] * base.tangent[i]).sum::<f64>();
    let mut station = station_at_arc(curve, target_arc, spec, &params.with_z_offset(axial), limits)?;
    if side_offset != 0.0 { offset_station_y(&mut station, side_offset)?; }
    if along.abs() > tolerance { offset_station_tangent(&mut station, along)?; }
    Ok(station)
}

// Exact world-X extrema for analytic curve sources, including partial arcs,
// affine placements and polycurves composed entirely of analytic segments.
// A polycurve containing a NURBS segment uses the scene fallback as a whole.
fn analytic_curve_x_bounds(curve: &Curve, placement: Transform, limits: &lamynus_core::budget::Limits) -> Result<Option<(f64, f64)>> {
    match curve {
        Curve::Line { start, end, .. } => {
            let a = placement.point(*start)?[0];
            let b = placement.point(*end)?[0];
            Ok(Some((a.min(b), a.max(b))))
        }
        Curve::Circle { center, x, y, radius, domain, angle_domain } => {
            let c = placement.point(*center)?[0];
            let x_point = std::array::from_fn(|i| center[i] + x[i] * radius);
            let y_point = std::array::from_fn(|i| center[i] + y[i] * radius);
            let a = placement.point(x_point)?[0] - c;
            let b = placement.point(y_point)?[0] - c;
            let [start, end] = angle_domain.unwrap_or(*domain);
            let value = |angle: f64| c + a * angle.cos() + b * angle.sin();
            let mut lo = value(start).min(value(end));
            let mut hi = value(start).max(value(end));
            let tau = std::f64::consts::TAU;
            for angle in [b.atan2(a), b.atan2(a) + std::f64::consts::PI] {
                if end - start >= tau || (angle - start).rem_euclid(tau) <= end - start {
                    let x = value(angle);
                    lo = lo.min(x);
                    hi = hi.max(x);
                }
            }
            Ok(Some((lo, hi)))
        }
        Curve::Polycurve { segments, .. } => {
            let mut bounds: Option<(f64, f64)> = None;
            for segment in segments {
                let Some((lo, hi)) = analytic_curve_x_bounds(segment, placement, limits)? else { return Ok(None) };
                bounds = Some(match bounds {
                    Some((current_lo, current_hi)) => (current_lo.min(lo), current_hi.max(hi)),
                    None => (lo, hi),
                });
            }
            Ok(bounds)
        }
        Curve::Nurbs(nurbs) if nurbs.degree == 1 && !nurbs.periodic && nurbs.seam.is_none() => {
            nurbs.validate(limits)?;
            let [start, end] = nurbs.domain;
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for i in 1..nurbs.poles.len() {
                let (a, b) = (nurbs.knots[i], nurbs.knots[i + 1]);
                let (left, right) = (a.max(start), b.min(end));
                if left >= right { continue; }
                let span = b - a;
                if !span.is_finite() || span <= 0. { return Ok(None); }
                let x0 = placement.point(nurbs.poles[i - 1])?[0];
                let x1 = placement.point(nurbs.poles[i])?[0];
                let weight_scale = nurbs.weights[i - 1].max(nurbs.weights[i]);
                let (w0, w1) = (nurbs.weights[i - 1] / weight_scale, nurbs.weights[i] / weight_scale);
                for t in [left, right] {
                    let x = if t == a { x0 } else if t == b { x1 } else {
                        let alpha = (t - a) / span;
                        let (p, q) = ((1. - alpha) * w0, alpha * w1);
                        let denominator = p + q;
                        if !denominator.is_finite() || denominator <= 0. { return Ok(None); }
                        (p / denominator) * x0 + (q / denominator) * x1
                    };
                    if !x.is_finite() { return Ok(None); }
                    lo = lo.min(x); hi = hi.max(x);
                }
            }
            // At a trimmed discontinuity the evaluator may choose the other
            // knot side for an included endpoint; include those values too.
            for fraction in [0., 1.] {
                let Ok(point) = lamynus_core::curve_ops::point_at(curve, fraction, limits) else { return Ok(None) };
                let x = placement.point(point)?[0];
                lo = lo.min(x); hi = hi.max(x);
            }
            if !lo.is_finite() || !hi.is_finite() { return Ok(None); }
            Ok(Some((lo, hi)))
        }
        Curve::Nurbs(_) => Ok(None),
    }
}

#[cfg(feature = "occt-brep")]
fn native_pattern_x_bounds(coordinator: &lamynus_core::transaction::TransactionCoordinator, document: &lamynus_core::model::Document,
    held: lamynus_core::budget::Usage, native: &lamynus_core::geometry::NativeBrepSource, placement: &Transform) -> Result<(f64, f64)> {
    let limits = coordinator.limits();
    let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
    let mut reservation = coordinator.reserve_external_memory_with_held(
        lamynus_core::budget::memory::MemoryClass::Kernel, 1, physical(), held)?;
    let source = lamynus_kernel::brep::from_3dm_source_admitted(&native.payload,
        document.effective_tolerance()?.absolute_mm, limits, |live, pending| {
            let needed = live.checked_add(pending).ok_or(Error::Overflow("native pattern source"))?.max(1);
            if needed > reservation.bytes() {
                let additional = needed - reservation.bytes();
                coordinator.grow_external_memory_with_held(&mut reservation, additional, physical(), held)?;
            }
            reservation.set_allocated_bytes(live)?;
            reservation.recheck_pending()?;
            Ok(())
        }).map_err(|error| Error::Io(format!("native pattern source: {error}")))?;
    let remaining = limits.remaining_after(lamynus_core::budget::Usage {
        bytes: source.capacity() as u64, ..Default::default()
    })?;
    let bounds = lamynus_kernel::brep::world_x_bounds_source(&source, placement, &remaining)
        .map_err(|error| Error::Io(format!("native pattern bounds: {error}")))?;
    Ok((bounds[0], bounds[1]))
}

// Use source geometry for instance patterns only when every leaf can be measured.
// Falling back as a whole avoids mixing different representations of one block.
fn instance_pattern_bounds(coordinator: &lamynus_core::transaction::TransactionCoordinator, document: &lamynus_core::model::Document,
    held: lamynus_core::budget::Usage, entity: &lamynus_core::model::Entity, parent: Transform, depth: usize, nodes: &mut u64) -> Result<Option<(f64, f64)>> {
    let limits = coordinator.limits();
    if depth > limits.max_depth { return Err(Error::Budget("object pattern depth")); }
    *nodes = nodes.checked_add(1).ok_or(Error::Overflow("object pattern nodes"))?;
    if *nodes > limits.max_nodes { return Err(Error::Budget("object pattern nodes")); }
    let placement = parent.compose(entity.placement)?;
    match &entity.geometry {
        Geometry::Instance(id) => {
            let definition = document.definitions.get(id).ok_or(Error::Missing("object pattern definition"))?;
            let mut bounds: Option<(f64, f64)> = None;
            for member in &definition.members {
                let Some((lo, hi)) = instance_pattern_bounds(coordinator, document, held, member, placement, depth + 1, nodes)? else { return Ok(None) };
                bounds = Some(match bounds { Some((a, b)) => (a.min(lo), b.max(hi)), None => (lo, hi) });
            }
            Ok(bounds)
        }
        Geometry::Curve(curve) => {
            if let Some(bounds) = analytic_curve_x_bounds(curve, placement, limits)? { return Ok(Some(bounds)); }
            #[cfg(feature = "occt-brep")]
            if lamynus_kernel::measurement::curve_source_bounds_supported(curve) {
                let _permit = coordinator.external_memory_account().try_acquire_surface_snap()?;
                let b = lamynus_kernel::measurement::curve_source_bounds(curve, placement, limits)
                    .map_err(|error| Error::Io(format!("object pattern curve bounds: {error}")))?;
                return Ok(Some((b[0], b[3])));
            }
            Ok(None)
        }
        Geometry::Point(point) => { let x = placement.point(*point)?[0]; Ok(Some((x, x))) }
        Geometry::Mesh(mesh) => {
            let mut lo = f64::INFINITY; let mut hi = f64::NEG_INFINITY;
            for point in &mesh.vertices { let x = placement.point(*point)?[0]; lo = lo.min(x); hi = hi.max(x); }
            Ok(if lo.is_finite() && hi.is_finite() { Some((lo, hi)) } else { None })
        }
        #[cfg(feature = "occt-brep")]
        Geometry::Brep(brep) => {
            let _permit = coordinator.external_memory_account().try_acquire_surface_snap()?;
            let b = lamynus_kernel::brep::world_x_bounds(brep, &placement, limits)
                .map_err(|error| Error::Io(format!("object pattern B-Rep bounds: {error}")))?;
            Ok(Some((b[0], b[1])))
        }
        #[cfg(feature = "occt-brep")]
        Geometry::NativeBrep(native) => Ok(Some(native_pattern_x_bounds(coordinator, document, held, native, &placement)?)),
        _ => Ok(None),
    }
}

/// Measure a private library candidate without relying on display tessellation.
/// Returns None when a source type has no exact measurement implementation.
pub(crate) fn library_source_x_width(coordinator: &lamynus_core::transaction::TransactionCoordinator,
    document: &lamynus_core::model::Document, held: lamynus_core::budget::Usage, ids: &[ObjectId]) -> Result<Option<f64>> {
    library_source_projected_width(coordinator, document, held, ids, Transform::identity())
}

pub(crate) fn library_source_projected_width(coordinator: &lamynus_core::transaction::TransactionCoordinator,
    document: &lamynus_core::model::Document, held: lamynus_core::budget::Usage, ids: &[ObjectId], projection: Transform) -> Result<Option<f64>> {
    if ids.is_empty() { return Err(Error::Missing("object library source")); }
    let mut bounds: Option<(f64,f64)> = None;
    let mut nodes = 0;
    for id in ids {
        let entity = document.entities.get(id).ok_or(Error::Stale("object library source"))?;
        let Some((lo,hi)) = instance_pattern_bounds(coordinator, document, held, entity, projection, 0, &mut nodes)? else { return Ok(None) };
        bounds = Some(match bounds { Some((a,b)) => (a.min(lo), b.max(hi)), None => (lo,hi) });
    }
    let (lo, hi) = bounds.ok_or(Error::Missing("object library source bounds"))?;
    let width = hi-lo;
    Ok((width.is_finite() && width > document.effective_tolerance()?.absolute_mm).then_some(width))
}

/// Capture source identities and world-space X extent of an object pattern.
/// B-reps and analytic curves use their source; other scene points may be sampled.
fn object_pattern_sources(controller: &Controller, ids: &[ObjectId], row: ObjectId) -> Result<(Vec<SourceStamp>, f64)> {
    object_pattern_sources_projected(controller, ids, row, Transform::identity())
}

// `projection` rotates the source before measuring its X extent. This is used
// to measure width along the row after the pattern's in-plane roll.
fn object_pattern_sources_projected(controller: &Controller, ids: &[ObjectId], row: ObjectId,
    projection: Transform) -> Result<(Vec<SourceStamp>, f64)> {
    if ids.is_empty() { return Err(Error::Missing("object on curve pattern")); }
    if ids.len() as u64 > controller.coordinator.limits().max_outputs { return Err(Error::Budget("object pattern sources")); }
    let mut unique = std::collections::BTreeSet::new();
    let mut stamps = Vec::new();
    for &id in ids {
        if id == row || !unique.insert(id) { return Err(Error::Invalid("object pattern source")); }
        stamps.push(controller.document().stamp(id)?);
    }
    let scene = controller.scene().ok_or(Error::Missing("object pattern scene"))?;
    let mut found = std::collections::BTreeSet::new();
    let mut exact_sources = std::collections::BTreeSet::new();
    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    for id in ids {
        let entity = controller.document().entities.get(id).ok_or(Error::Stale("object pattern source"))?;
        let projected = projection.compose(entity.placement)?;
        if matches!(entity.geometry, Geometry::Instance(_)) {
            if let Some((lo, hi)) = instance_pattern_bounds(&controller.coordinator, controller.document(), controller.scene_cache_usage()?, entity, projection, 0, &mut 0)? {
                minimum = minimum.min(lo); maximum = maximum.max(hi);
                found.insert(*id); exact_sources.insert(*id); continue;
            }
        }
        if let Geometry::Curve(curve) = &entity.geometry {
            if let Some((lo, hi)) = analytic_curve_x_bounds(curve, projected, controller.coordinator.limits())? {
                minimum = minimum.min(lo);
                maximum = maximum.max(hi);
                found.insert(*id);
                exact_sources.insert(*id);
                continue;
            }
        }
        #[cfg(feature = "occt-brep")]
        if let Geometry::Curve(curve) = &entity.geometry
            && lamynus_kernel::measurement::curve_source_bounds_supported(curve) {
            let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
            let bounds = lamynus_kernel::measurement::curve_source_bounds(curve, projected, controller.coordinator.limits())
                .map_err(|error| Error::Io(format!("object pattern curve bounds: {error}")))?;
            minimum = minimum.min(bounds[0]); maximum = maximum.max(bounds[3]);
            found.insert(*id); exact_sources.insert(*id); continue;
        }
        #[cfg(feature = "occt-brep")]
        if let Geometry::Brep(brep) = &entity.geometry {
            let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
            let bounds = lamynus_kernel::brep::world_x_bounds(brep, &projected, controller.coordinator.limits())
                .map_err(|error| Error::Io(format!("object pattern B-Rep bounds: {error}")))?;
            minimum = minimum.min(bounds[0]); maximum = maximum.max(bounds[1]);
            found.insert(*id); exact_sources.insert(*id); continue;
        }
        #[cfg(feature = "occt-brep")]
        if let Geometry::NativeBrep(native) = &entity.geometry {
            let (lo, hi) = native_pattern_x_bounds(&controller.coordinator, controller.document(), controller.scene_cache_usage()?, native, &projected)?;
            minimum = minimum.min(lo);
            maximum = maximum.max(hi);
            found.insert(*id);
            exact_sources.insert(*id);
        }
    }
    for object in scene.objects.iter().filter(|object| unique.contains(&object.root)) {
        if exact_sources.contains(&object.root) { continue; }
        let projected = projection.compose(object.transform)?;
        let points = match object.buffers.as_ref() {
            lamynus_scene::scene::RenderBuffers::Points { points, .. } | lamynus_scene::scene::RenderBuffers::Curve { points, .. } => points,
            lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } => vertices,
        };
        if points.is_empty() { continue; }
        found.insert(object.root);
        for &vertex in points {
            let point = projected.point(vertex)?;
            minimum = minimum.min(point[0]);
            maximum = maximum.max(point[0]);
        }
    }
    if found != unique { return Err(Error::Missing("object pattern display bounds")); }
    let width = maximum - minimum;
    if !width.is_finite() || width <= controller.document().effective_tolerance()?.absolute_mm {
        return Err(Error::Invalid("object pattern width"));
    }
    Ok((stamps, width))
}

#[path = "gem_pattern_definitions.rs"]
mod gem_pattern_definitions;
pub(super) use gem_pattern_definitions::{object_pattern_definitions, check_object_pattern_definitions};

fn set_object_pattern(session: &mut GemPlacementSession, controller: &Controller, ids: Vec<ObjectId>) -> Result<()> {
    let row = session.curves.first().map(|(id, _)| *id).ok_or(Error::Missing("select a row curve"))?;
    let (stamps, width) = object_pattern_sources(controller, &ids, row)?;
    let definitions = object_pattern_definitions(controller.document(), &ids, controller.coordinator.limits())?;
    session.curve_row.object_sources = ids;
    session.curve_row.object_prong_anchor = None;
    session.curve_row.object_prong_path.clear();
    session.curve_row.object_width = width;
    session.curve_row.sphere = false;
    session.curve_row.show_prongs = false;
    session.spec = GemSpec::round(width, width * 0.65)?;
    session.end_spec = None;
    session.object_stamps = stamps;
    session.object_definitions = definitions;
    *session.object_roll_width.borrow_mut() = None;
    *session.object_prong_verified.borrow_mut() = None;
    Ok(())
}

pub(crate) struct ObjectProngCandidate<'a> {
    pub(crate) entity: &'a Entity,
    pub(crate) spec: GemSpec,
    pub(crate) placement: Transform,
    pub(crate) root: ObjectId,
    pub(crate) path: Vec<ObjectId>,
}

impl ObjectProngCandidate<'_> {
    pub(crate) fn is_eligible(&self) -> bool {
        self.spec.shape == GemShape::Round && self.spec.profile.is_none()
            && (matches!(self.entity.geometry, Geometry::Mesh(_))
                || cfg!(feature = "occt-brep") && matches!(self.entity.geometry, Geometry::Brep(_)))
    }
}

/// Enumerate occurrences by root and member path, including repeated definitions.
pub(crate) fn object_prong_candidates<'a>(document: &'a lamynus_core::model::Document, ids: &[ObjectId], limits: &lamynus_core::budget::Limits) -> Result<Vec<ObjectProngCandidate<'a>>> {
    let mut candidates = Vec::new();
    let mut pending = Vec::new();
    let mut instance_gems = std::collections::BTreeMap::<(ObjectId, Vec<ObjectId>), usize>::new();
    for id in ids {
        let entity = document.entities.get(id).ok_or(Error::Stale("object prong source"))?;
        pending.push((*id, entity, Transform::identity(), Vec::new(), None::<(GemSpec, Vec<ObjectId>)>));
    }
    let mut nodes = 0u64;
    while let Some((root, entity, parent, path, inherited)) = pending.pop() {
        if path.len() > limits.max_depth { return Err(Error::Budget("object prong depth")); }
        nodes = nodes.checked_add(1).ok_or(Error::Overflow("object prong nodes"))?;
        if nodes > limits.max_nodes { return Err(Error::Budget("object prong nodes")); }
        let placement = parent.compose(entity.placement)?;
        if let Geometry::Instance(id) = &entity.geometry {
            let inherited = if entity.extension(GEM_EXTENSION_SLOT).is_some() {
                let record = gem_record(entity).ok_or(Error::Invalid("object prong gem record"))?;
                if let Some((spec, _)) = &inherited {
                    if *spec != record.spec { return Err(Error::Invalid("conflicting object gem metadata")); }
                    inherited
                } else {
                    instance_gems.insert((root, path.clone()), 0);
                    Some((record.spec, path.clone()))
                }
            } else { inherited };
            let definition = document.definitions.get(id).ok_or(Error::Missing("object prong definition"))?;
            for member in &definition.members {
                let mut member_path = path.clone();
                member_path.push(member.id);
                pending.push((root, member, placement, member_path, inherited.clone()));
            }
            continue;
        }
        let spec = if let Some((spec, owner)) = inherited {
            if entity.extension(GEM_EXTENSION_SLOT).is_some()
                && gem_record(entity).ok_or(Error::Invalid("object prong gem record"))?.spec != spec {
                return Err(Error::Invalid("conflicting object gem metadata"));
            }
            if matches!(entity.geometry, Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)) {
                *instance_gems.get_mut(&(root, owner)).ok_or(Error::Invalid("object gem owner"))? += 1;
                Some(spec)
            } else { None }
        } else if entity.extension(GEM_EXTENSION_SLOT).is_some() {
            Some(gem_record(entity).ok_or(Error::Invalid("object prong gem record"))?.spec)
        } else { None };
        if let Some(spec) = spec {
            if candidates.len() as u64 >= limits.max_outputs { return Err(Error::Budget("object prong candidates")); }
            candidates.push(ObjectProngCandidate { root, path, entity, spec, placement });
        }
    }
    if instance_gems.values().any(|count| *count != 1) { return Err(Error::Unsupported("instance gem requires one geometry body")); }
    Ok(candidates)
}

pub(crate) fn object_prong_candidate<'a>(document: &'a lamynus_core::model::Document, ids: &[ObjectId], anchor: Option<ObjectId>, path: &[ObjectId], limits: &lamynus_core::budget::Limits) -> Result<ObjectProngCandidate<'a>> {
    if anchor.is_some_and(|id| !ids.contains(&id)) || anchor.is_none() && !path.is_empty() {
        return Err(Error::Invalid("object prong anchor must be a pattern source"));
    }
    let roots = anchor.as_ref().map_or(ids, std::slice::from_ref);
    let mut candidates = object_prong_candidates(document, roots, limits)?.into_iter()
        .filter(|candidate| path.is_empty() || candidate.path == path);
    let candidate = candidates.next().ok_or(Error::Unsupported("object prongs require one round gem"))?;
    if candidates.next().is_some() { return Err(Error::Unsupported("object prongs require one gem anchor")); }
    if !candidate.is_eligible() { return Err(Error::Unsupported("object prongs require a procedural round gem")); }
    Ok(candidate)
}

/// Require an unmodified procedural round body with a verified girdle.
pub(crate) fn object_prong_source<'a>(document: &'a lamynus_core::model::Document, ids: &[ObjectId],
    anchor: Option<ObjectId>, path: &[ObjectId], _limits: &lamynus_core::budget::Limits, verified: &std::cell::RefCell<Option<(SourceStamp, Vec<ObjectId>)>>) -> Result<(Transform, GemSpec)> {
    let ObjectProngCandidate { entity, spec, placement, root, path } = object_prong_candidate(document, ids, anchor, path, _limits)?;
    let stamp = (document.stamp(root)?, path);
    if verified.borrow().as_ref() != Some(&stamp) {
        let expected = build_mesh(&spec)?;
        match &entity.geometry {
            Geometry::Mesh(mesh) if *mesh == expected.mesh => {},
            #[cfg(feature = "occt-brep")]
            Geometry::Brep(source) => {
                let rebuilt = lamynus_kernel::gem::gem_brep(&expected, _limits)
                    .map_err(|_| Error::Invalid("object prong gem verification"))?;
                if rebuilt.source() != source.source() {
                    return Err(Error::Unsupported("object prong B-rep differs from its gem record"));
                }
            }
            _ => return Err(Error::Unsupported("object prongs require an unmodified procedural round gem")),
        }
        *verified.borrow_mut() = Some(stamp);
    }
    uniform_prong_scale(placement)?;
    Ok((placement, spec))
}

fn uniform_prong_scale(transform: Transform) -> Result<f64> {
    let columns = std::array::from_fn::<_, 3, _>(|i| [transform.0[0][i], transform.0[1][i], transform.0[2][i]]);
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let scale = dot(columns[0], columns[0]).sqrt();
    if !scale.is_finite() || scale <= 1e-12 || !(0..3).all(|i| (dot(columns[i], columns[i]) / (scale * scale) - 1.).abs() < 1e-7)
        || !(0..3).all(|i| ((i + 1)..3).all(|j| (dot(columns[i], columns[j]) / (scale * scale)).abs() < 1e-7)) {
        return Err(Error::Unsupported("object prongs require a uniform transform"));
    }
    Ok(scale)
}

fn curve_parameter_boundaries(curve: &Curve, start: f64, end: f64, out: &mut Vec<f64>) {
        if let Curve::Polycurve { segments, reversed } = curve {
            let count = segments.len() as f64;
            let parameter = |x: f64| start + (end - start) * if *reversed { 1.0 - x } else { x };
            for i in 1..segments.len() { out.push(parameter(i as f64 / count)); }
            for (i, segment) in segments.iter().enumerate() {
                curve_parameter_boundaries(segment, parameter(i as f64 / count), parameter((i + 1) as f64 / count), out);
            }
        } else if let Curve::Nurbs(nurbs) = curve {
            let [lo, hi] = nurbs.domain;
            for &knot in &nurbs.knots {
                if knot < lo || knot > hi { continue; }
                let native = (knot - lo) / (hi - lo);
                let mut fraction = if nurbs.reversed { 1.0 - native } else { native };
                if let Some(seam) = nurbs.seam {
                    let origin = (seam - lo) / (hi - lo);
                    let offset = if nurbs.reversed { 1.0 - origin } else { origin };
                    fraction = (fraction - offset).rem_euclid(1.0);
                }
                if fraction > 0.0 && fraction < 1.0 { out.push(start + (end - start) * fraction); }
            }
        }
}

// Segment boundaries and NURBS knots need not be corners. Gather candidates in
// the outer curve's parameter space and compare tangents on both sides.
fn curve_corner_fractions(curve: &Curve, angular_tolerance: f64, absolute_tolerance: f64, limits: &lamynus_core::budget::Limits) -> Result<Vec<f64>> {
    let mut candidates = Vec::new();
    curve_parameter_boundaries(curve, 0.0, 1.0, &mut candidates);
    candidates.sort_by(f64::total_cmp);
    candidates.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let mut corners = Vec::new();
    for (index, &fraction) in candidates.iter().enumerate() {
        let left = if index == 0 { 0.0 } else { candidates[index - 1] };
        let right = candidates.get(index + 1).copied().unwrap_or(1.0);
        let epsilon = ((fraction - left).min(right - fraction) * 1e-6).max(1e-12);
        let a = lamynus_core::curve_ops::tangent_at(curve, fraction - epsilon, limits)?;
        let b = lamynus_core::curve_ops::tangent_at(curve, fraction + epsilon, limits)?;
        let dot = (0..3).map(|i| a[i] * b[i]).sum::<f64>().clamp(-1.0, 1.0);
        if dot.acos() > angular_tolerance { corners.push(fraction); }
    }
    if lamynus_core::curve_ops::is_closed(curve, absolute_tolerance, limits)? {
        let first = candidates.first().copied().unwrap_or(1.0);
        let last = candidates.last().copied().unwrap_or(0.0);
        let epsilon = (first.min(1.0 - last) * 1e-6).max(1e-12);
        let a = lamynus_core::curve_ops::tangent_at(curve, 1.0 - epsilon, limits)?;
        let b = lamynus_core::curve_ops::tangent_at(curve, epsilon, limits)?;
        let dot = (0..3).map(|i| a[i] * b[i]).sum::<f64>().clamp(-1.0, 1.0);
        if dot.acos() > angular_tolerance { corners.insert(0, 0.0); }
    }
    Ok(corners)
}

impl GemPlacementSession {
    /// Number of gems this session would insert or move.
    pub fn preview_count(&self) -> usize {
        if self.tool == GemPlacementTool::Follow { return self.follow_stations.len(); }
        if self.tool == GemPlacementTool::Flow { return self.flow_free_stations.len() + self.updates.iter().filter(|update| update.station.is_some()).count(); }
        if self.tool.edits_existing() {
            return self
                .updates
                .iter()
                .filter(|update| update.station.is_some())
                .count();
        }
        if self.tool == GemPlacementTool::Profile || self.tool == GemPlacementTool::Guides {
            return self.guide_curves.len() + self.guide_points.len();
        }
        self.plans.iter().map(CurvePlacement::count).sum::<usize>() + self.surface_stations.len()
    }

    /// Open a session for `tool` from the current selection and compute its preview.
    fn open(tool: GemPlacementTool, controller: &Controller) -> Result<Self> {
        Self::open_selected(tool, controller, controller.selected_ordered())
    }

    fn open_selected(tool: GemPlacementTool, controller: &Controller, selection: Vec<ObjectId>) -> Result<Self> {
        let limits = *controller.coordinator.limits();
        let mut curves = Vec::new();
        let mut surfaces = Vec::new();
        let mut gems = Vec::new();
        let mut selected_gem = None;
        let mut selected_specs = Vec::new();
        let mut guide_sources = Vec::new();
        let mut follow_sources = Vec::new();
        let mut flow_free_sources = Vec::new();
        let mut splop_sources = Vec::new();
        for id in &selection {
            let entity = controller
                .document()
                .entities
                .get(id)
                .ok_or(Error::Stale("gem placement selection"))?;
            match &entity.geometry {
                Geometry::Curve(curve) => {
                    curves.push((*id, bake_curve(curve, entity.placement, &limits)?));
                }
                Geometry::Surface(surface) => {
                    surfaces.push((*id, bake_surface(surface, entity.placement, &limits)?));
                }
                _ => {}
            }
            let guide_source = if matches!(tool, GemPlacementTool::Profile | GemPlacementTool::Guides) {
                guide_gem_source(controller, entity)?
            } else { None };
            let selected_record = guide_source.as_ref().map(|(record, _)| record.clone())
                .or_else(|| if matches!(tool, GemPlacementTool::Profile | GemPlacementTool::Guides) { None }
                    else { super::gem::entity_record(controller.document(), entity) });
            if let Some(mut record) = selected_record {
                if tool == GemPlacementTool::Splop && gem_record(entity).is_none() {
                    record.gem_id = GemId(*id);
                }
                if matches!(tool, GemPlacementTool::Follow | GemPlacementTool::RefreshLinks) {
                    follow_sources.push((controller.document().stamp(*id)?, record.spec.clone(), entity.placement));
                }
                if matches!(tool, GemPlacementTool::Profile | GemPlacementTool::Guides) {
                    let placement = guide_source.as_ref().expect("resolved guide source").1;
                    guide_sources.push((controller.document().stamp(*id)?, record.spec.clone(), placement));
                }
                if tool == GemPlacementTool::ListOnCurve {
                    selected_specs.push(list_gem_spec(controller, entity)?);
                }
                if selected_gem.is_none() {
                    selected_gem = Some(record.clone());
                }
                let link = entity
                    .extensions
                    .get(GEM_PLACEMENT_EXTENSION_SLOT)
                    .and_then(|extension| PlacementLink::from_extension(extension).ok());
                if tool == GemPlacementTool::Flow && entity.extension(GEM_PLACEMENT_EXTENSION_SLOT).is_none() && gem_record(entity).is_some() {
                    flow_free_sources.push((controller.document().stamp(*id)?, record.spec.clone(), entity.placement));
                }
                if tool == GemPlacementTool::Splop {
                    splop_sources.push(SplopTarget { stamp: controller.document().stamp(*id)?, record: record.clone(), link: link.clone() });
                }
                if let Some(link) = link {
                    gems.push(GemTarget {
                        id: *id,
                        record,
                        link,
                    });
                }
            }
        }
        // A selected gem's own size seeds the new row, so a row matches the stones around it.
        let diameter = match tool {
            GemPlacementTool::OnCurve | GemPlacementTool::OnCurveMulti => 1.5,
            GemPlacementTool::OnSurface => 1.3,
            GemPlacementTool::CountOnCurve | GemPlacementTool::OnCurveAdvanced => 2.0,
            _ => INITIAL_DIAMETER_MM,
        };
        let mut material = DEFAULT_MATERIAL.to_owned();
        let selected_gem_supplied = selected_gem.is_some();
        let spec = match selected_gem {
            Some(gem) if matches!(tool, GemPlacementTool::OnCurve | GemPlacementTool::CountOnCurve | GemPlacementTool::OnSurface) => {
                material = gem.material.clone();
                gem.spec
            }
            _ => match gems.first() {
                Some(gem) => gem.record.spec.clone(),
                None => GemSpec::round(diameter, diameter * 0.65)?,
            },
        };
        let mut session = Self {
            tool,
            preview_id: ObjectId::new(),
            preview_revision: 0,
            curve_freshness: std::cell::Cell::new(None),
            source_stamp: None,
            guide_stamp: None,
            orientation_stamps: Vec::new(),
            object_stamps: Vec::new(),
            object_definitions: Vec::new(),
            object_roll_width: std::cell::RefCell::new(None),
            browser_projected_width: None,
            guide_definitions: Vec::new(),
            object_prong_verified: std::cell::RefCell::new(None),
            follow_sources,
            follow_pave_frames: Vec::new(),
            follow_control_history: Vec::new(),
            follow_setting_history: Vec::new(),
            follow_pave_prongs: Vec::new(),
            follow_pave_meshes: std::collections::BTreeMap::new(),
            follow_pave_inputs: Vec::new(),
            flow_free_sources,
            flow_free_stations: Vec::new(),
            flow_prongs: Vec::new(),
            flow_start: None,
            flow_base_curve: None,
            flow_base_surface: None,
            splop_sources,
            refresh_source_stamps: Vec::new(),
            follow_axis: lamynus_core::gem_placement::GemNorthAxis::XPositive,
            follow_stations: Vec::new(),
            multi_source_stamps: Vec::new(),
            multi_pattern: MultiPattern::Hex,
            multi_row_spacing: 0.1,
            curve_row: CurveRowOptions::default(),
            builder_pick: None,
            builder_styles: if tool == GemPlacementTool::OnCurve {
                let mut builtins = super::gem_edits::builtin_gem_attribute_store()?.clone();
                if let Ok(user) = super::gem_edits::load_curve_gem_styles(&super::gem_edits::gem_style_path(), controller.coordinator.limits()) {
                    for style in user.styles { builtins.insert(style)?; }
                }
                builtins.styles.into_iter().filter(|style| style.setting.is_none()).collect()
            } else { Vec::new() },
            edit_row: None,
            row_rolls: Default::default(),
            row_stamps: Vec::new(),
            curve_prongs: Vec::new(),
            surface_hover: None,
            splop_hover_mesh: None,
            surface_brep_face: None,
            surface_flip: false,
            surface_copy: true,
            surface_snap: false,
            surface_curve: false,
            surface_spacing: 0.15,
            surface_guides: Vec::new(),
            material,
            spec,
            end_spec: None,
            params: CurveParams::spacing(INITIAL_SPACING_MM),
            surface_params: SurfaceParams::new(vec![[0.5, 0.5]]),
            splop: SplopParams::default(),
            splop_copy: true,
            flow_copy: false,
            flow_rigid: true,
            flow_stretch: false,
            flow_local: false,
            flow_line: false,
            flow_plane: false,
            splop_rigid: true,
            splop_radii: [1., 1.],
            splop_center_offset: [0.; 3],
            splop_points: Vec::new(),
            curves,
            surfaces,
            target: None,
            target_surface: None,
            surface: None,
            gems,
            plans: Vec::new(),
            surface_stations: Vec::new(),
            surface_materials: Vec::new(),
            updates: Vec::new(),
            conflicts: Vec::new(),
            grid: 0,
            count: (tool == GemPlacementTool::CountOnCurve).then_some(5),
            count_position: if tool == GemPlacementTool::CountOnCurve { 50.0 } else { 0.0 },
            count_end_z: None,
            count_start_y: 0.0,
            count_end_y: None,
            count_anchor: GemCurveAnchor::Girdle,
            count_toward_origin: false,
            count_toward_y_axis: matches!(tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve),
            count_tilt_deg: 0.0,
            count_surface_pull: false,
            count_flip: false,
            gap_mm: if matches!(tool, GemPlacementTool::ListOnCurve | GemPlacementTool::CountOnCurve) { 0.2 } else { 1.0 },
            allowance_mm: 0.0,
            diameters: Vec::new(),
            list_specs: selected_specs,
            list_pending: Vec::new(),
            list_position: 50.0,
            list_reverse: false,
            profile_size: guide_sources.first().map_or([1.0, 1.0], |(_, spec, _)| [spec.length_mm, spec.width_mm]),
            profile_rotation: [0.0; 3],
            profile_offset: [0.0; 3],
            profile_editing: false,
            profile_edit_points: Default::default(),
            guide_profile: true,
            guide_culet: false,
            guide_north: false,
            guide_information: false,
            guide_info_axes: [true; 3],
            guide_info_weight: false,
            guide_flag_changes: GuideFlagChanges::default(),
            guide_prong_points: false,
            guide_horizontal_lines: false,
            guide_vertical_lines: false,
            guide_horizontal_length: 1.0,
            guide_vertical_length: 1.0,
            guide_scale_mode: false,
            guide_amount: 0.0,
            guide_sources,
            guide_saved_cameras: None,
            guide_curves: Vec::new(),
            guide_points: Vec::new(),
            fit: None,
        };
        if tool == GemPlacementTool::Guides && !session.guide_sources.is_empty() {
            session.sync_guide_controls(controller);
        }
        if matches!(tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) {
            session.curve_row.start = 20.0;
            session.curve_row.end = 80.0;
        }
        if tool == GemPlacementTool::OnCurveMulti { session.curve_row.gap = 0.1; }
        // The selection contract per tool: the wrong input is a typed refusal before a
        // session exists.
        if tool == GemPlacementTool::CountOnCurve && let Some(settings) = &controller.gem_count_settings {
            let selected_template = selected_gem_supplied.then(|| (session.spec.clone(), session.material.clone()));
            settings.restore(&mut session);
            if let Some((spec, material)) = selected_template {
                session.end_spec = session.end_spec.as_ref().map(|end|
                    scale_gem_spec(&spec, end.length_mm / spec.length_mm)).transpose()?;
                session.spec = spec;
                session.material = material;
            }
        }
        if tool == GemPlacementTool::ListOnCurve && let Some(settings) = &controller.gem_list_settings {
            settings.restore(&mut session);
        }
        session.claim_selection()?;
        if matches!(tool, GemPlacementTool::OnSurface | GemPlacementTool::Splop)
            && let Some((id, _)) = &session.surface {
            let entity = controller.document().entities.get(id).ok_or(Error::Stale("gem surface"))?;
            count_surface_guide_trim(entity, controller.coordinator.limits())?;
        }
        if tool == GemPlacementTool::Splop && session.splop_sources.len() == 1 {
            let entity = controller.document().resolve(&session.splop_sources[0].stamp)?;
            let placement = guide_gem_placement(controller.document(), entity)?;
            session.splop.x_hint = [placement.0[0][0], placement.0[1][0], placement.0[2][0]];
            let spec = &session.splop_sources[0].record.spec;
            let radius = spec.length_mm.max(spec.width_mm).max(spec.depth_mm()) * 0.5;
            session.splop_radii = [radius, radius];
        }
        if tool == GemPlacementTool::Follow && session.follow_sources.len() < 2 {
            session.builder_pick = Some(GemBuilderPick::FollowGem);
        }
        if tool == GemPlacementTool::Flow {
            session.builder_pick = if session.gems.is_empty() && session.flow_free_sources.is_empty() { Some(GemBuilderPick::FlowGem) }
                else if !session.flow_free_sources.is_empty() { Some(GemBuilderPick::FlowBase) }
                else if session.target.is_none() && session.target_surface.is_none() { Some(GemBuilderPick::FlowTarget) }
                else { None };
        }
        session.update_source_stamp(controller)?;
        session.recompute(controller)?;
        Ok(session)
    }

    fn claim_selection(&mut self) -> Result<()> {
        match self.tool {
            GemPlacementTool::OnCurve => {
                if self.curves.is_empty() && !self.surfaces.is_empty() {
                    return Err(Error::Invalid("gem on curve needs one curve"));
                }
            }
            GemPlacementTool::CountOnCurve => {
                if self.curves.len() > 1 || !self.surfaces.is_empty() || self.gems.len() > 1 {
                    return Err(Error::Invalid("gem count on curve needs one curve"));
                }
            }
            GemPlacementTool::OnCurveAdvanced => {
                if self.curves.len() > 1 || !self.surfaces.is_empty() {
                    return Err(Error::Invalid("gem on curve needs one curve"));
                }
                if self.tool != GemPlacementTool::ListOnCurve && self.gems.len() > 1 {
                    return Err(Error::Invalid("gem on curve needs one curve"));
                }
            }
            GemPlacementTool::ListOnCurve => {
                if self.curves.len() > 1 || !self.surfaces.is_empty() {
                    return Err(Error::Invalid("gem list on curve needs one curve"));
                }
            }
            GemPlacementTool::OnCurveMulti => {
                if !self.surfaces.is_empty() {
                    return Err(Error::Invalid("gem on curve multi needs curves"));
                }
            }
            GemPlacementTool::OnSurface => {
                if self.surfaces.len() > 1 {
                    return Err(Error::Invalid("gem on surface needs one surface"));
                }
                self.surface = self.surfaces.first().cloned();
            }
            GemPlacementTool::RefreshLinks => {
                if self.gems.is_empty() {
                    return Err(Error::Invalid("gem follow needs placed gems"));
                }
            }
            GemPlacementTool::Follow => {},
            GemPlacementTool::Flow => {
                match (self.curves.len(), self.surfaces.len()) {
                    (0, 0) => {},
                    (1, 0) => {
                        self.target = self.curves.first().cloned();
                        self.curves.clear();
                    }
                    (0, 1) => self.target_surface = self.surfaces.first().cloned(),
                    _ => {
                        return Err(Error::Invalid("gem flow needs one target curve or surface"));
                    }
                }
            }
            GemPlacementTool::Splop => {
                if self.surfaces.len() > 1 {
                    return Err(Error::Invalid("gem splop needs one surface"));
                }
                self.surface = self.surfaces.first().cloned();
            }
            GemPlacementTool::Profile | GemPlacementTool::Guides => {
                if self.tool == GemPlacementTool::Profile { self.guide_sources.truncate(1); }
            }
        }
        Ok(())
    }

    /// Full recompute from the current parameters and the document state.
    fn recompute(&mut self, controller: &Controller) -> Result<()> {
        self.preview_revision = self.preview_revision.wrapping_add(1);
        self.plans.clear();
        self.curve_prongs.clear();
        if self.tool != GemPlacementTool::OnSurface || self.grid > 0 {
            self.surface_stations.clear();
            self.surface_materials.clear();
        }
        self.surface_hover = None;
        self.splop_hover_mesh = None;
        self.updates.clear();
        self.follow_stations.clear();
        self.follow_pave_frames.clear();
        self.follow_control_history.clear();
        self.follow_setting_history.clear();
        self.follow_pave_prongs.clear();
        self.follow_pave_meshes.clear();
        self.follow_pave_inputs.clear();
        self.flow_free_stations.clear();
        self.flow_prongs.clear();
        self.conflicts.clear();
        self.fit = None;
        let limits = *controller.coordinator.limits();
        match self.tool {
            GemPlacementTool::OnCurve => {
                if let Some((id, curve)) = self.curves.first().cloned() {
                    let total = lamynus_core::curve_ops::arc_length(&curve, &limits)?;
                    let mut params = self.params;
                    params.start_mm = self.curve_row.start / 100.0 * total;
                    params.end_mm = Some(if self.curve_row.mirror {
                        (2.0 * self.curve_row.end - self.curve_row.start).min(100.0)
                    } else { self.curve_row.end } / 100.0 * total);
                    if let Some(step) = self.curve_row.center_step {
                        params.spacing_mm = step;
                    }
                    let ratio = if let Some(width) = self.browser_projected_width {
                        if !width.is_finite() || width <= 0.0 || !self.curve_row.object_width.is_finite() || self.curve_row.object_width <= 0.0 {
                            return Err(Error::Invalid("object pattern width"));
                        }
                        width / self.curve_row.object_width
                    } else if self.curve_row.object_sources.is_empty() || params.rotation_deg.rem_euclid(360.).abs() < 1e-12 {
                        1.0
                    } else {
                        self.check_source(controller)?;
                        if !self.curve_row.object_width.is_finite() || self.curve_row.object_width <= 0.0 {
                            return Err(Error::Invalid("object pattern width"));
                        }
                        let key = (controller.coordinator.epoch(), params.rotation_deg.to_bits());
                        let cached = *self.object_roll_width.borrow();
                        let width = if let Some((_, _, width)) = cached.filter(|(epoch, angle, _)| (*epoch, *angle) == key) {
                            width
                        } else {
                            let (sin, cos) = params.rotation_deg.to_radians().sin_cos();
                            let rotation = Transform([[cos, -sin, 0., 0.], [sin, cos, 0., 0.],
                                [0., 0., 1., 0.], [0., 0., 0., 1.]]);
                            let (stamps, width) = object_pattern_sources_projected(controller,
                                &self.curve_row.object_sources, id, rotation)?;
                            if stamps != self.object_stamps { return Err(Error::Stale("object pattern source")); }
                            *self.object_roll_width.borrow_mut() = Some((key.0, key.1, width));
                            width
                        };
                        width / self.curve_row.object_width
                    };
                    let scaled_start = if ratio == 1.0 { None } else { Some(scale_gem_spec(&self.spec, ratio)?) };
                    let scaled_end = if ratio == 1.0 { None } else {
                        self.end_spec.as_ref().map(|spec| scale_gem_spec(spec, ratio)).transpose()?
                    };
                    let start_spec = scaled_start.as_ref().unwrap_or(&self.spec);
                    let end_spec = if ratio == 1.0 { self.end_spec.as_ref() } else { scaled_end.as_ref() };
                    let mut plan = if let Some(count) = self.curve_row.count {
                        let mut setup = self.clone();
                        setup.params = params;
                        setup.count = Some(count);
                        let plan = place_on_curve(&curve, start_spec, &setup.params_with_count(&curve, &limits)?, &limits)?;
                        if plan.count() != count {
                            return Err(Error::Invalid("gem count placement"));
                        }
                        plan
                    } else if self.curve_row.center_step.is_some() {
                        place_on_curve(&curve, start_spec, &params, &limits)?
                    } else {
                        fit_gem_row(&curve, start_spec, end_spec, &params,
                            self.curve_row.gap, self.curve_row.fit, self.curve_row.taper_gap, &limits)?
                    };
                    if self.curve_row.snap_corners && matches!(&curve, Curve::Polycurve { .. } | Curve::Nurbs(_)) {
                        let mut used = std::collections::BTreeSet::new();
                        let tolerance = controller.document().effective_tolerance()?;
                        let fitted = self.curve_row.center_step.is_none() && self.curve_row.count.is_none();
                        let preserve_ends = !plan.closed && fitted
                            && matches!(self.curve_row.fit, RowFit::Spacing | RowFit::SizeGems);
                        let fixed_arcs = (!plan.closed && fitted && self.curve_row.fit == RowFit::Fixed)
                            .then(|| plan.stations.iter().map(|station| station.arc_length_mm).collect::<Vec<_>>());
                        let last_index = plan.stations.len().saturating_sub(1);
                        for fraction in curve_corner_fractions(&curve, tolerance.angular_rad, tolerance.absolute_mm, &limits)? {
                            let arc = if fraction == 0.0 && params.start_mm > 0.0 { total } else {
                                lamynus_core::curve_ops::length_between(&curve, 0.0, fraction, &limits)?
                            };
                            if arc < params.start_mm || arc > params.end_mm.unwrap_or(total) { continue; }
                            let full_closed_range = fraction == 0.0 && params.start_mm == 0.0
                                && params.end_mm.unwrap_or(total) >= total;
                            let distance = |value: f64| {
                                let direct = (value - arc).abs();
                                if full_closed_range { direct.min((total - direct).abs()) } else { direct }
                            };
                            let nearest = plan.stations.iter_mut()
                                .filter(|station| !used.contains(&station.index) && (!preserve_ends
                                    || (station.index != 0 && station.index != last_index)
                                    || (station.arc_length_mm - arc).abs() <= 1e-9))
                                .min_by(|left, right| distance(left.arc_length_mm).total_cmp(&distance(right.arc_length_mm)));
                            if let Some(station) = nearest {
                                let index = station.index;
                                *station = station_at_arc(&curve, arc, &station.spec, &params, &limits)?;
                                station.index = index;
                                used.insert(index);
                            } else if preserve_ends { return Err(Error::Invalid("corner snap needs a free gem")); }
                        }
                        if let Some(original) = fixed_arcs && !used.is_empty() {
                            let mut shift = None;
                            for station in plan.stations.iter().filter(|station| used.contains(&station.index)) {
                                let delta = station.arc_length_mm - original[station.index];
                                if shift.is_some_and(|previous: f64| (previous - delta).abs() > 1e-8) {
                                    return Err(Error::Invalid("corner snaps cannot maintain fixed spacing"));
                                }
                                shift = Some(delta);
                            }
                            let shift = shift.expect("a corner was snapped");
                            for station in &mut plan.stations {
                                let arc = original[station.index] + shift;
                                if arc < plan.range[0] - 1e-9 || arc > plan.range[1] + 1e-9 {
                                    return Err(Error::Invalid("corner snap moves fixed row outside its range"));
                                }
                                let index = station.index;
                                *station = station_at_arc(&curve, arc.clamp(plan.range[0], plan.range[1]), &station.spec, &params, &limits)?;
                                station.index = index;
                            }
                        }
                        plan.stations.sort_by(|left, right| left.arc_length_mm.total_cmp(&right.arc_length_mm));
                        // Object patterns use a round planning spec whose diameter
                        // is the measured source width; the same arc constraints
                        // therefore apply to their stations and browser preview.
                        reflow_snapped_open_row(&mut plan, &curve, &params, &used,
                            if fitted { self.curve_row.gap } else { 0.0 },
                            fitted && self.curve_row.taper_gap,
                            preserve_ends, fitted.then_some(self.curve_row.fit), &limits)?;
                        for (index, station) in plan.stations.iter_mut().enumerate() {
                            station.index = index;
                        }
                        // Snap changes station positions; keep the row's arc gaps in sync
                        // with the positions used by preview, metadata and downstream tools.
                        plan.gaps_mm = plan.stations.windows(2).map(|pair|
                            pair[1].arc_length_mm - pair[0].arc_length_mm).collect();
                        let full_range = plan.range[0] <= 1e-9
                            && (plan.total_length_mm - plan.range[1]).abs() <= 1e-9 * plan.total_length_mm.max(1.0);
                        if plan.closed && full_range && plan.stations.len() > 1 {
                            plan.gaps_mm.push(plan.total_length_mm - plan.stations.last().unwrap().arc_length_mm
                                + plan.stations.first().unwrap().arc_length_mm);
                        }
                    }
                    if ratio != 1.0 {
                        for station in &mut plan.stations {
                            station.spec = scale_gem_spec(&station.spec, 1.0 / ratio)?;
                        }
                    }
                    if self.curve_row.toward_origin || self.curve_row.tops || self.curve_row.flipped
                        || self.curve_row.guide.is_some()
                    {
                        for station in &mut plan.stations {
                            let point = lamynus_core::curve_ops::point_at(&curve, station.fraction, &limits)?;
                            let axis = if let Some(id) = self.curve_row.guide {
                                let guide = controller.document().entities.get(&id).ok_or(Error::Stale("gem orientation guide"))?;
                                let target = match &guide.geometry {
                                    Geometry::Point(target) => guide.placement.point(*target)?,
                                    Geometry::Curve(curve) => lamynus_core::curve_surface_ops::closest_point_on_placed_curve(
                                        curve, guide.placement, point, &limits)?.1,
                                    Geometry::Surface(surface) => lamynus_core::curve_surface_ops::closest_point_on_surface(
                                        &bake_surface(surface, guide.placement, &limits)?, point, &limits)?.point,
                                    _ => return Err(Error::Invalid("gem orientation guide")),
                                };
                                std::array::from_fn(|index| point[index] - target[index])
                            } else if self.curve_row.toward_origin && point != [0.0; 3] {
                                point
                            } else { [0., 0., 1.] };
                            let sign = if self.curve_row.flipped { -1.0 } else { 1.0 };
                            let mut station_params = params;
                            station_params.orientation = Orientation::Axis(axis.map(|value| value * sign));
                            if self.curve_row.tops {
                                station_params.z_offset_mm -= station.spec.crown_height_mm;
                            }
                            let index = station.index;
                            *station = station_at_arc(&curve, station.arc_length_mm, &station.spec, &station_params, &limits)?;
                            station.index = index;
                        }
                    }
                    for station in &mut plan.stations {
                        if let Some(degrees) = self.row_rolls.get(&station.index) {
                            let (sin, cos) = degrees.to_radians().sin_cos();
                            for row in &mut station.transform.0[..3] {
                                let (x, y) = (row[0], row[1]);
                                row[0] = cos * x + sin * y;
                                row[1] = -sin * x + cos * y;
                            }
                            station.spin_deg += degrees;
                            station.transform.validate()?;
                        }
                    }
                    if self.curve_row.show_prongs {
                        use lamynus_core::settings::{gems::{GemRow, GemStone}, prong::build_prong_set_with_blend};
                        let stones = if self.curve_row.object_sources.is_empty() {
                            plan.stations.iter().map(|station| GemStone::round(
                                station.index.to_string(), station.point, station.spec.width_mm, station.axis)).collect::<Result<Vec<_>>>()?
                        } else {
                            let (source_placement, spec) = object_prong_source(controller.document(), &self.curve_row.object_sources,
                                self.curve_row.object_prong_anchor, &self.curve_row.object_prong_path, controller.coordinator.limits(), &self.object_prong_verified)?;
                            plan.stations.iter().map(|station| {
                                let transform = object_pattern_occurrence(station, self.curve_row.object_width, source_placement)?;
                                let scale = uniform_prong_scale(transform)?;
                                let axis = [transform.0[0][2] / scale, transform.0[1][2] / scale, transform.0[2][2] / scale];
                                GemStone::round(station.index.to_string(), transform.point([0.; 3])?, spec.width_mm * scale, axis)
                            }).collect::<Result<Vec<_>>>()?
                        };
                        let row = if plan.closed && plan.range == [0.0, plan.total_length_mm] {
                            GemRow::closed(stones)?
                        } else { GemRow::open(stones)? };
                        self.curve_prongs = build_prong_set_with_blend(&row, &self.curve_row.prong_params, self.curve_row.prong_blend)?.bodies;
                    }
                    plan.curve = Some(id);
                    self.plans.push(plan);
                }
            }
            GemPlacementTool::OnCurveAdvanced => {
                if let Some((id, curve)) = self.curves.first().cloned() {
                    let total = lamynus_core::curve_ops::arc_length(&curve, &limits)?;
                    let start = total * self.curve_row.start / 100.0;
                    let fit_curve = if self.curve_row.close && start > 1e-9 && start < total - 1e-9 {
                        let fraction = lamynus_core::curve_ops::parameter_at_length(&curve, start, &limits)?;
                        lamynus_core::curve_ops::set_seam(&curve, fraction, controller.document().effective_tolerance()?.absolute_mm, &limits)?
                    } else { curve.clone() };
                    let fit_total = if self.curve_row.close { lamynus_core::curve_ops::arc_length(&fit_curve, &limits)? } else { total };
                    let mut params = if self.curve_row.close { self.params.with_range(0.0, Some(fit_total)) }
                        else { self.params.with_range(start, Some(total * self.curve_row.end / 100.0)) };
                    let mut plan = if let Some(step) = self.curve_row.center_step {
                        params.spacing_mm = step;
                        let base = place_on_curve(&fit_curve, &self.spec, &params, &limits)?;
                        let specs = taper_specs(&self.spec, self.end_spec.as_ref().unwrap_or(&self.spec), base.count())?;
                        place_on_curve_variable(&fit_curve, &specs, &params, &limits)?
                    } else {
                        fit_gem_row(&fit_curve, &self.spec, self.end_spec.as_ref(), &params,
                            self.curve_row.gap, self.curve_row.fit, self.curve_row.taper_gap, &limits)?
                    };
                    if self.curve_row.close {
                        for station in &mut plan.stations {
                            station.arc_length_mm = (station.arc_length_mm + start).rem_euclid(total);
                            station.fraction = lamynus_core::curve_ops::parameter_at_length(&curve, station.arc_length_mm, &limits)?;
                        }
                        plan.total_length_mm = total;
                        plan.range = [0.0, total];
                    }
                    if self.curve_row.mirror && plan.stations.len() > 1 {
                        let midpoint = params.end_mm.expect("advanced end");
                        let mirrored_end = 2.0 * midpoint - params.start_mm;
                        if mirrored_end > total + 1e-9 {
                            return Err(Error::Invalid("mirrored gem row exceeds curve"));
                        }
                        // Matrix retains the last stone once, including in Fixed mode
                        // where it may sit slightly to one side of the midpoint.
                        let additional = plan.stations.len() - 1;
                        if plan.stations.len().saturating_add(additional) as u64 > limits.max_outputs {
                            return Err(Error::Budget("mirrored gem row"));
                        }
                        for index in (0..additional).rev() {
                            let original = &plan.stations[index];
                            let arc = 2.0 * midpoint - original.arc_length_mm;
                            let mut station = station_at_arc(&curve, arc, &original.spec, &params, &limits)?;
                            station.index = plan.stations.len();
                            plan.stations.push(station);
                        }
                        plan.range[1] = mirrored_end;
                        plan.gaps_mm = plan.stations.windows(2).map(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm).collect();
                    }
                    let guide = self.curve_row.guide.map(|id| controller.document().entities.get(&id)
                        .ok_or(Error::Stale("gem orientation guide"))).transpose()?;
                    let surface = if let Some(entity) = guide.filter(|e| matches!(e.geometry, Geometry::Surface(_))) {
                        let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
                        Some((bake_surface(surface, entity.placement, &limits)?, count_surface_guide_trim(entity, &limits)?))
                    } else { None };
                    let orientation = if let Some(entity) = guide {
                        match &entity.geometry {
                            Geometry::Point(point) => Orientation::TowardPoint { point: entity.placement.point(*point)?, flipped: self.count_flip },
                            Geometry::Curve(_) => Orientation::TowardPoint { point: [0.0; 3], flipped: self.count_flip },
                            Geometry::Surface(_) => Orientation::TowardSurface { flipped: self.count_flip },
                            _ => return Err(Error::Invalid("gem orientation guide")),
                        }
                    } else if self.count_toward_origin { Orientation::TowardOrigin { flipped: self.count_flip } }
                    else if self.count_toward_y_axis { Orientation::TowardYAxis { flipped: self.count_flip } }
                    else if self.count_flip { Orientation::Axis([0.0, 0.0, -1.0]) } else { Orientation::Upright };
                    let count = plan.stations.len();
                    for station in &mut plan.stations {
                        let source = lamynus_core::curve_ops::point_at(&curve, station.fraction, &limits)?;
                        let (base, frame) = if let Some((surface, trim)) = &surface {
                            count_surface_guide_orientation(surface, trim.as_ref(), source, self.count_flip, self.count_surface_pull, &limits)?
                        } else if let Some(entity) = guide.filter(|e| matches!(e.geometry, Geometry::Curve(_))) {
                            let Geometry::Curve(guide_curve) = &entity.geometry else { unreachable!() };
                            let target = lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide_curve, entity.placement, source, &limits)?.1;
                            (source, Orientation::TowardPoint { point: target, flipped: self.count_flip })
                        } else { (source, orientation) };
                        let index = station.index;
                        let t = if count <= 1 { 0.0 } else if self.curve_row.mirror {
                            index.min(count - 1 - index) as f64 / ((count - 1) / 2).max(1) as f64
                        } else { index as f64 / (count - 1) as f64 };
                        let z = self.params.z_offset_mm + (self.count_end_z.unwrap_or(self.params.z_offset_mm) - self.params.z_offset_mm) * t
                            + self.count_anchor.girdle_shift(&station.spec);
                        *station = station_at_arc(&curve, station.arc_length_mm, &station.spec,
                            &params.with_orientation(frame).with_z_offset(z), &limits)?;
                        station.index = index;
                        for axis in 0..3 {
                            station.point[axis] += base[axis] - source[axis];
                            station.transform.0[axis][3] = station.point[axis];
                        }
                        let y = self.count_start_y + (self.count_end_y.unwrap_or(self.count_start_y) - self.count_start_y) * t;
                        if y != 0.0 { offset_station_y(station, y)?; }
                        tilt_curve_station(station, self.count_tilt_deg)?;
                    }
                    plan.params.orientation = orientation;
                    plan.curve = Some(id);
                    self.plans.push(plan);
                }
            }
            GemPlacementTool::CountOnCurve => {
                if let Some((id, curve)) = self.curves.first().cloned() {
                    let orientation = if let Some(guide_id) = self.curve_row.guide {
                        let guide = controller.document().entities.get(&guide_id).ok_or(Error::Stale("gem orientation point"))?;
                        match &guide.geometry {
                            Geometry::Point(point) => Orientation::TowardPoint { point: guide.placement.point(*point)?, flipped: self.count_flip },
                            Geometry::Curve(_) => Orientation::TowardPoint { point: [0.0; 3], flipped: self.count_flip },
                            Geometry::Surface(_) => Orientation::TowardSurface { flipped: self.count_flip },
                            _ => return Err(Error::Invalid("gem orientation guide")),
                        }
                    } else if self.count_toward_origin {
                        Orientation::TowardOrigin { flipped: self.count_flip }
                    } else if self.count_toward_y_axis {
                        Orientation::TowardYAxis { flipped: self.count_flip }
                    } else if self.count_flip { Orientation::Axis([0.0, 0.0, -1.0]) }
                    else { Orientation::Upright };
                    if let Some(count) = self.count {
                        if count > 1_000 || count as u64 > limits.max_outputs {
                            return Err(Error::Budget("gem count on curve"));
                        }
                        let total = lamynus_core::curve_ops::arc_length(&curve, &limits)?;
                        let start = total * self.count_position / 100.0;
                        let params = CurveParams::spacing(self.params.spacing_mm)
                            .with_range(start, Some(total))
                            .with_z_offset(self.params.z_offset_mm)
                            .with_rotation(self.params.rotation_deg)
                            .with_orientation(orientation);
                        let specs = if let Some(end) = &self.end_spec {
                            taper_specs(&self.spec, end, count)?
                        } else {
                            let mut specs = Vec::new();
                            specs.try_reserve_exact(count).map_err(|_| Error::Budget("gem count on curve"))?;
                            specs.resize(count, self.spec.clone());
                            specs
                        };
                        let guide = self.curve_row.guide.and_then(|id| controller.document().entities.get(&id));
                        let mut plan = if let Some(guide) = guide.filter(|entity| matches!(entity.geometry, Geometry::Curve(_))) {
                            let Geometry::Curve(guide_curve) = &guide.geometry else { unreachable!() };
                            let orient = |point| -> Result<Orientation> {
                                let target = lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide_curve, guide.placement, point, &limits)?.1;
                                Ok(Orientation::TowardPoint { point: target, flipped: self.count_flip })
                            };
                            place_gem_count_with_orientation(&curve, &specs, &params, self.gap_mm, self.list_reverse, self.curve_row.taper_gap, self.count_end_z, [self.count_start_y, self.count_end_y.unwrap_or(self.count_start_y)], self.count_anchor, &orient, &limits)?
                        } else if let Some(guide) = guide.filter(|entity| matches!(entity.geometry, Geometry::Surface(_))) {
                            let Geometry::Surface(surface) = &guide.geometry else { unreachable!() };
                            let surface = bake_surface(surface, guide.placement, &limits)?;
                            let trim = count_surface_guide_trim(guide, &limits)?;
                            let frame = |point| count_surface_guide_orientation(&surface, trim.as_ref(), point, self.count_flip, self.count_surface_pull, &limits);
                            place_gem_count_with_target_frame(&curve, &specs, &params, self.gap_mm, self.list_reverse, self.curve_row.taper_gap, self.count_end_z, [self.count_start_y, self.count_end_y.unwrap_or(self.count_start_y)], self.count_anchor, &frame, &limits)?
                        } else {
                            place_gem_count_on_curve_with_offsets(&curve, &specs, &params, self.gap_mm, self.list_reverse, self.curve_row.taper_gap, self.count_end_z, [self.count_start_y, self.count_end_y.unwrap_or(self.count_start_y)], self.count_anchor, &limits)?
                        };
                        for station in &mut plan.stations { tilt_curve_station(station, self.count_tilt_deg)?; }
                        plan.curve = Some(id);
                        self.fit = None;
                        self.plans.push(plan);
                        return Ok(());
                    }
                    let fit = count_on_curve(
                        &curve,
                        &self.spec,
                        self.gap_mm,
                        self.allowance_mm,
                        &limits,
                    )?;
                    self.fit = Some(fit.clone());
                    if !fit.fits {
                        return Err(Error::Invalid("gem count on curve does not fit"));
                    }
                    let params = CurveParams::spacing(fit.spacing_mm)
                        .with_range(fit.first_center_mm, Some(fit.last_center_mm))
                        .with_z_offset(self.params.z_offset_mm)
                        .with_rotation(self.params.rotation_deg)
                        .with_orientation(orientation);
                    let initial_params = if matches!(params.orientation, Orientation::TowardSurface { .. }) {
                        params.with_orientation(Orientation::Upright)
                    } else { params };
                    let mut plan = place_on_curve(&curve, &self.spec, &initial_params, &limits)?;
                    plan.params = params;
                    for station in &mut plan.stations {
                        if let Some(guide) = self.curve_row.guide.and_then(|id| controller.document().entities.get(&id))
                            && let Geometry::Curve(guide_curve) = &guide.geometry {
                            let source = lamynus_core::curve_ops::point_at(&curve, station.fraction, &limits)?;
                            let target = lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide_curve, guide.placement, source, &limits)?.1;
                            let oriented = params.with_orientation(Orientation::TowardPoint { point: target, flipped: self.count_flip });
                            let index = station.index;
                            *station = station_at_arc(&curve, station.arc_length_mm, &station.spec, &oriented, &limits)?;
                            station.index = index;
                        }
                        if let Some(guide) = self.curve_row.guide.and_then(|id| controller.document().entities.get(&id))
                            && let Geometry::Surface(surface) = &guide.geometry {
                            let source = lamynus_core::curve_ops::point_at(&curve, station.fraction, &limits)?;
                            let surface = bake_surface(surface, guide.placement, &limits)?;
                            let trim = count_surface_guide_trim(guide, &limits)?;
                            let (base, orientation) = count_surface_guide_orientation(&surface, trim.as_ref(), source, self.count_flip, self.count_surface_pull, &limits)?;
                            let index = station.index;
                            *station = station_at_arc(&curve, station.arc_length_mm, &station.spec, &params.with_orientation(orientation), &limits)?;
                            station.index = index;
                            for axis in 0..3 {
                                station.point[axis] += base[axis] - source[axis];
                                station.transform.0[axis][3] = station.point[axis];
                            }
                        }
                        let shift = self.count_anchor.girdle_shift(&station.spec);
                        for axis in 0..3 {
                            station.point[axis] += station.axis[axis] * shift;
                            station.transform.0[axis][3] = station.point[axis];
                        }
                        station.z_offset_mm += shift;
                        tilt_curve_station(station, self.count_tilt_deg)?;
                    }
                    plan.curve = Some(id);
                    self.plans.push(plan);
                }
            }
            GemPlacementTool::ListOnCurve => {
                // Validate the entire list even while the user has not chosen a curve.
                if self.list_specs.len() > lamynus_core::gem_placement::MAX_STATIONS
                    || self.list_specs.len() as u64 > limits.max_outputs {
                    return Err(Error::Budget("gem list stations"));
                }
                for spec in &self.list_specs { spec.validate()?; }
                if let Some((id, curve)) = self.curves.first().cloned() {
                    let specs = &self.list_specs;
                    if specs.is_empty() { return Ok(()); }
                    let total = lamynus_core::curve_ops::arc_length(&curve, &limits)?;
                    let start = (total * self.list_position / 100.0).min(total);
                    let end = self.params.end_mm.unwrap_or(total).min(total).max(start);
                    let orientation = if let Some(guide_id) = self.curve_row.guide {
                        let guide = controller.document().entities.get(&guide_id).ok_or(Error::Stale("gem orientation guide"))?;
                        match &guide.geometry {
                            Geometry::Point(point) => Orientation::TowardPoint { point: guide.placement.point(*point)?, flipped: self.count_flip },
                            Geometry::Curve(_) => Orientation::TowardPoint { point: [0.0; 3], flipped: self.count_flip },
                            Geometry::Surface(_) => Orientation::TowardSurface { flipped: self.count_flip },
                            _ => return Err(Error::Invalid("gem orientation guide")),
                        }
                    } else if self.count_toward_origin { Orientation::TowardOrigin { flipped: self.count_flip } }
                    else if self.count_toward_y_axis { Orientation::TowardYAxis { flipped: self.count_flip } }
                    else if self.count_flip { Orientation::Axis([0.0, 0.0, -1.0]) }
                    else { Orientation::Upright };
                    let params = CurveParams::spacing(self.params.spacing_mm)
                        .with_range(start, Some(end))
                        .with_z_offset(self.params.z_offset_mm)
                        .with_rotation(self.params.rotation_deg)
                        .with_orientation(orientation)
                        .with_overlap(self.params.allow_overlap);
                    let offsets = [self.count_start_y, self.count_end_y.unwrap_or(self.count_start_y)];
                    let guide = self.curve_row.guide.and_then(|id| controller.document().entities.get(&id));
                    let mut plan = if let Some(guide) = guide.filter(|entity| matches!(entity.geometry, Geometry::Curve(_))) {
                        let Geometry::Curve(guide_curve) = &guide.geometry else { unreachable!() };
                        let orient = |point| -> Result<Orientation> {
                            let target = lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide_curve, guide.placement, point, &limits)?.1;
                            Ok(Orientation::TowardPoint { point: target, flipped: self.count_flip })
                        };
                        place_gem_count_with_orientation(&curve, specs, &params, self.gap_mm, self.list_reverse, false, self.count_end_z, offsets, self.count_anchor, &orient, &limits)?
                    } else if let Some(guide) = guide.filter(|entity| matches!(entity.geometry, Geometry::Surface(_))) {
                        let Geometry::Surface(surface) = &guide.geometry else { unreachable!() };
                        let surface = bake_surface(surface, guide.placement, &limits)?;
                        let trim = count_surface_guide_trim(guide, &limits)?;
                        let frame = |point| count_surface_guide_orientation(&surface, trim.as_ref(), point, self.count_flip, self.count_surface_pull, &limits);
                        place_gem_count_with_target_frame(&curve, specs, &params, self.gap_mm, self.list_reverse, false, self.count_end_z, offsets, self.count_anchor, &frame, &limits)?
                    } else {
                        place_gem_count_on_curve_with_offsets(&curve, specs, &params, self.gap_mm, self.list_reverse, false, self.count_end_z, offsets, self.count_anchor, &limits)?
                    };
                    for station in &mut plan.stations { tilt_curve_station(station, self.count_tilt_deg)?; }
                    plan.curve = Some(id);
                    self.plans.push(plan);
                }
            }
            GemPlacementTool::OnCurveMulti => {
                if self.curves.len() < 2 { return Ok(()); }
                let (primary_id, primary_curve) = &self.curves[0];
                let total = lamynus_core::curve_ops::arc_length(primary_curve, &limits)?;
                let start = total * self.curve_row.start / 100.0;
                let fit_curve = if self.curve_row.close && start > 1e-9 && start < total - 1e-9 {
                    let fraction = lamynus_core::curve_ops::parameter_at_length(primary_curve, start, &limits)?;
                    lamynus_core::curve_ops::set_seam(primary_curve, fraction, controller.document().effective_tolerance()?.absolute_mm, &limits)?
                } else { primary_curve.clone() };
                let orientation = if self.count_toward_origin { Orientation::TowardOrigin { flipped: self.count_flip } }
                    else if self.count_toward_y_axis { Orientation::TowardYAxis { flipped: self.count_flip } }
                    else if self.count_flip { Orientation::Axis([0.0, 0.0, -1.0]) } else { Orientation::Upright };
                let mut params = self.params.with_orientation(orientation).with_range(
                    if self.curve_row.close { 0.0 } else { start },
                    Some(if self.curve_row.close { total } else { total * self.curve_row.end / 100.0 }));
                let mut primary = if let Some(step) = self.curve_row.center_step {
                    params.spacing_mm = step;
                    let base = place_on_curve(&fit_curve, &self.spec, &params, &limits)?;
                    let specs = taper_specs(&self.spec, self.end_spec.as_ref().unwrap_or(&self.spec), base.count())?;
                    place_on_curve_variable(&fit_curve, &specs, &params, &limits)?
                } else {
                    if self.curve_row.gap < 0.0 { params.allow_overlap = true; }
                    fit_gem_row(&fit_curve, &self.spec, self.end_spec.as_ref(), &params, self.curve_row.gap,
                        self.curve_row.fit, self.curve_row.taper_gap, &limits)?
                };
                if self.curve_row.close {
                    for station in &mut primary.stations {
                        station.arc_length_mm = (station.arc_length_mm + start).rem_euclid(total);
                        station.fraction = lamynus_core::curve_ops::parameter_at_length(primary_curve, station.arc_length_mm, &limits)?;
                    }
                    primary.total_length_mm = total;
                    primary.range = [0.0, total];
                }
                if self.curve_row.mirror && primary.stations.len() > 1 {
                    let midpoint = primary.stations.last().expect("nonempty row").arc_length_mm;
                    let additional = primary.stations.len() - 1;
                    if primary.stations.len().saturating_add(additional) as u64 > limits.max_outputs {
                        return Err(Error::Budget("mirrored multi gem row"));
                    }
                    for index in (0..additional).rev() {
                        let original = &primary.stations[index];
                        let arc = 2.0 * midpoint - original.arc_length_mm;
                        if arc > total + 1e-9 { break; }
                        let mut station = station_at_arc(primary_curve, arc, &original.spec, &params, &limits)?;
                        station.index = primary.stations.len();
                        primary.stations.push(station);
                    }
                    primary.gaps_mm = primary.stations.windows(2).map(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm).collect();
                    primary.range[1] = primary.stations.last().expect("nonempty row").arc_length_mm;
                }
                primary.curve = Some(*primary_id);
                let origin = lamynus_core::curve_ops::point_at(primary_curve, 0.0, &limits)?;
                let mut reference = None;
                let mut sides: [Vec<(f64, usize)>; 2] = [Vec::new(), Vec::new()];
                for (index, (_, curve)) in self.curves.iter().enumerate().skip(1) {
                    let (_, nearest, distance) = lamynus_core::curve_surface_ops::closest_point_on_curve(curve, origin, &limits)?;
                    let vector: Point3 = std::array::from_fn(|axis| nearest[axis] - origin[axis]);
                    if distance <= controller.document().effective_tolerance()?.absolute_mm {
                        return Err(Error::Invalid("secondary curve coincides with primary start"));
                    }
                    let axis = *reference.get_or_insert(vector);
                    let dot = (0..3).map(|i| axis[i] * vector[i]).sum::<f64>();
                    sides[usize::from(dot < 0.0)].push((distance, index));
                }
                let actual_gap = if primary.stations.len() > 1 {
                    primary.stations.windows(2).map(|pair| {
                        let distance = (0..3).map(|i| (pair[1].point[i] - pair[0].point[i]).powi(2)).sum::<f64>().sqrt();
                        distance - (pair[0].spec.width_mm + pair[1].spec.width_mm) * 0.5
                    }).sum::<f64>() / (primary.stations.len() - 1) as f64
                } else { 0.0 };
                let source_distance = primary.stations.windows(2).try_fold(0.0, |sum, pair| -> Result<f64> {
                    let a = lamynus_core::curve_ops::parameter_at_length(primary_curve, pair[0].arc_length_mm, &limits)?;
                    let b = lamynus_core::curve_ops::parameter_at_length(primary_curve, pair[1].arc_length_mm, &limits)?;
                    let a = lamynus_core::curve_ops::point_at(primary_curve, a, &limits)?;
                    let b = lamynus_core::curve_ops::point_at(primary_curve, b, &limits)?;
                    Ok(sum + (0..3).map(|i| (b[i] - a[i]).powi(2)).sum::<f64>().sqrt())
                })?;
                let actual_distance = primary.stations.windows(2).map(|pair|
                    (0..3).map(|i| (pair[1].point[i] - pair[0].point[i]).powi(2)).sum::<f64>().sqrt()
                ).sum::<f64>();
                let distance_ratio = if source_distance > 1e-12 { actual_distance / source_distance } else { 1.0 };
                let mut visible_primary = primary.clone();
                if self.multi_pattern == MultiPattern::SquarePinched {
                    let len = visible_primary.stations.len();
                    visible_primary.stations = if len > 2 { visible_primary.stations[1..len - 1].to_vec() } else { Vec::new() };
                    for (index, station) in visible_primary.stations.iter_mut().enumerate() { station.index = index; }
                    visible_primary.gaps_mm = visible_primary.stations.windows(2)
                        .map(|pair| (pair[1].arc_length_mm - pair[0].arc_length_mm).abs()).collect();
                }
                self.plans.push(visible_primary);
                let tolerance = controller.document().effective_tolerance()?.absolute_mm;
                for (side_index, side) in sides.iter_mut().enumerate() {
                    side.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut previous_curve = primary_curve;
                    let mut previous = primary.clone();
                    let mut previous_source_arcs: Vec<_> = primary.stations.iter().map(|station| station.arc_length_mm).collect();
                    for (depth, &(_, index)) in side.iter().enumerate() {
                        let (id, curve) = &self.curves[index];
                        // Map every reference station to the next source. Matrix retains these
                        // anchors even when the visible pattern omits or splits some stones.
                        let mut sections = Vec::new();
                        for &arc in &previous_source_arcs {
                            let fraction = lamynus_core::curve_ops::parameter_at_length(previous_curve, arc, &limits)?;
                            let origin = lamynus_core::curve_ops::point_at(previous_curve, fraction, &limits)?;
                            let tangent = lamynus_core::curve_ops::tangent_at(previous_curve, fraction, &limits)?;
                            let target = multi_cross_section(curve, origin, tangent, tolerance, &limits)?;
                            let target_point = lamynus_core::curve_ops::point_at(curve, target, &limits)?;
                            let delta: Point3 = std::array::from_fn(|i| target_point[i] - origin[i]);
                            let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
                            if length <= tolerance { return Err(Error::Invalid("multi row direction")); }
                            let source_arc = lamynus_core::curve_ops::length_between(curve, 0.0, target, &limits)?;
                            sections.push((target_point, delta, length, source_arc, origin));
                        }
                        let mut anchors = Vec::new();
                        for (anchor_index, a) in previous.stations.iter().enumerate() {
                            let (_, delta, length, _, _) = sections[anchor_index];
                            let diameter = if sections.len() > 1 {
                                let chord = |i: usize, j: usize| (0..3).map(|axis|
                                    (sections[i].0[axis] - sections[j].0[axis]).powi(2)
                                ).sum::<f64>().sqrt();
                                let before = if anchor_index > 0 { chord(anchor_index - 1, anchor_index) } else { f64::INFINITY };
                                let after = if anchor_index + 1 < sections.len() { chord(anchor_index, anchor_index + 1) } else { f64::INFINITY };
                                before.min(after) * distance_ratio - actual_gap
                            } else { a.spec.width_mm };
                            if !diameter.is_finite() || diameter <= tolerance { return Err(Error::Invalid("multi secondary gem diameter")); }
                            let spec = scale_gem_spec(&a.spec, diameter / a.spec.width_mm)?;
                            let pinch = if self.multi_pattern == MultiPattern::SquarePinched && depth == 0 {
                                if anchor_index == 0 { (a.spec.width_mm + actual_gap) * 0.5 }
                                else if anchor_index + 1 == previous.stations.len() {
                                    (a.spec.width_mm + if side_index == 0 { self.multi_row_spacing } else { actual_gap }) * 0.5
                                } else { 0.0 }
                            } else { 0.0 };
                            let row_pitch = (a.spec.width_mm + spec.width_mm) * 0.5 + self.multi_row_spacing;
                            if row_pitch <= 0.0 { return Err(Error::Invalid("multi row spacing")); }
                            let distance = row_pitch - pinch;
                            let desired: Point3 = std::array::from_fn(|i| a.point[i] + delta[i] * distance / length);
                            anchors.push(multi_station_at_point(curve, desired, &spec, &params, tolerance, &limits)?);
                        }
                        let anchor_count = anchors.len();
                        let (count, split, start) = match self.multi_pattern {
                            MultiPattern::Square | MultiPattern::SquarePinched => (anchor_count, false, 0),
                            MultiPattern::Hex => (anchor_count.saturating_sub(usize::from(depth % 2 == 0 && !self.curve_row.close)), depth % 2 == 0, 0),
                            MultiPattern::Arrow => {
                                let count = anchor_count.saturating_sub(depth + 1);
                                (count, (anchor_count - count) % 2 != 0, (anchor_count - count) / 2)
                            },
                            MultiPattern::ArrowPos | MultiPattern::ArrowNeg => {
                                let count = anchor_count.saturating_sub((depth + 2) / 2);
                                let split = depth % 2 == 0;
                                let start = if self.multi_pattern == MultiPattern::ArrowNeg {
                                    anchor_count.saturating_sub(count + usize::from(split))
                                } else { 0 };
                                (count, split, start)
                            }
                        };
                        if count == 0 || (split && anchor_count < 2) { break; }
                        let mut stations = Vec::with_capacity(count);
                        for i in start..start + count {
                            let mut stone = if split {
                                let next = (i + 1) % anchor_count;
                                let prev = multi_split_point(previous_curve, sections[i].4, sections[next].4,
                                    previous.stations[i].spec.width_mm, previous.stations[next].spec.width_mm, &limits)?;
                                let target = multi_split_point(curve, sections[i].0, sections[next].0,
                                    anchors[i].spec.width_mm, anchors[next].spec.width_mm, &limits)?;
                                let direction: Point3 = std::array::from_fn(|axis| target[axis] - prev[axis]);
                                let length = direction.iter().map(|value| value * value).sum::<f64>().sqrt();
                                if length <= tolerance { return Err(Error::Invalid("multi split row direction")); }
                                let source_offset = |j: usize| (0..3).map(|axis|
                                    (sections[j].0[axis] - anchors[j].point[axis]) * sections[j].1[axis] / sections[j].2
                                ).sum::<f64>();
                                let offsets = [source_offset(i), source_offset(next)];
                                let offset = (offsets[0] + offsets[1]) * 0.5;
                                let desired = std::array::from_fn(|axis| {
                                    let residual = (0..2).map(|k| {
                                        let j = if k == 0 { i } else { next };
                                        anchors[j].point[axis] - sections[j].0[axis] + offsets[k] * sections[j].1[axis] / sections[j].2
                                    }).sum::<f64>() * 0.5;
                                    target[axis] - offset * direction[axis] / length + residual
                                });
                                let width = (anchors[i].spec.width_mm + anchors[next].spec.width_mm) * 0.5;
                                let spec = scale_gem_spec(&anchors[i].spec, width / anchors[i].spec.width_mm)?;
                                multi_station_at_point(curve, desired, &spec, &params, tolerance, &limits)?
                            } else { anchors[i].clone() };
                            stone.index = stations.len();
                            stations.push(stone);
                        }
                        if stations.is_empty() { return Err(Error::Invalid("secondary row has no stones")); }
                        let total = lamynus_core::curve_ops::arc_length(curve, &limits)?;
                        let closed = lamynus_core::curve_ops::is_closed(curve, tolerance, &limits)?;
                        let gap = |a: f64, b: f64| if self.curve_row.close && closed { (b - a).rem_euclid(total) } else { (b - a).abs() };
                        let mut gaps: Vec<_> = stations.windows(2).map(|pair| gap(pair[0].arc_length_mm, pair[1].arc_length_mm)).collect();
                        if self.curve_row.close && closed && stations.len() > 1 {
                            gaps.push(gap(stations.last().expect("nonempty row").arc_length_mm, stations[0].arc_length_mm));
                        }
                        let plan = CurvePlacement { curve: Some(*id), params, total_length_mm: total,
                            range: [0.0, total], closed, stations, gaps_mm: gaps };
                        self.plans.push(plan.clone());
                        previous = CurvePlacement { stations: anchors, ..plan };
                        previous_source_arcs = sections.iter().map(|section| section.3).collect();
                        previous_curve = curve;
                    }
                }
                let guide = self.curve_row.guide.map(|id| controller.document().entities.get(&id)
                    .ok_or(Error::Stale("gem orientation guide"))).transpose()?;
                let guide_surface = if let Some(entity) = guide.filter(|entity| matches!(entity.geometry, Geometry::Surface(_))) {
                    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
                    Some((bake_surface(surface, entity.placement, &limits)?, count_surface_guide_trim(entity, &limits)?))
                } else { None };
                for plan in &mut self.plans {
                    let curve = &self.curves.iter().find(|(id, _)| Some(*id) == plan.curve)
                        .ok_or(Error::Stale("multi row source"))?.1;
                    let marker = guide.map(|entity| match &entity.geometry {
                        Geometry::Point(point) => entity.placement.point(*point).map(|point| Orientation::TowardPoint { point, flipped: self.count_flip }),
                        Geometry::Curve(_) => Ok(Orientation::TowardPoint { point: [0.0; 3], flipped: self.count_flip }),
                        Geometry::Surface(_) => Ok(Orientation::TowardSurface { flipped: self.count_flip }),
                        _ => Err(Error::Invalid("gem orientation guide")),
                    }).transpose()?;
                    if let Some(marker) = marker { plan.params.orientation = marker; }
                    for station in &mut plan.stations {
                        if let Some(entity) = guide {
                            let source = lamynus_core::curve_ops::point_at(curve, station.fraction, &limits)?;
                            let (base, orientation) = if let Some((surface, trim)) = &guide_surface {
                                count_surface_guide_orientation(surface, trim.as_ref(), source, self.count_flip, self.count_surface_pull, &limits)?
                            } else if let Geometry::Curve(guide_curve) = &entity.geometry {
                                let target = lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide_curve, entity.placement, source, &limits)?.1;
                                (source, Orientation::TowardPoint { point: target, flipped: self.count_flip })
                            } else { (source, marker.expect("orientation marker")) };
                            let old = station.clone();
                            *station = station_at_arc(curve, old.arc_length_mm, &old.spec,
                                &params.with_orientation(orientation).with_z_offset(old.z_offset_mm), &limits)?;
                            station.index = old.index;
                            let displacement: Point3 = std::array::from_fn(|axis|
                                old.point[axis] - source[axis] - old.axis[axis] * old.z_offset_mm);
                            station.z_offset_mm += (0..3).map(|axis| displacement[axis] * station.axis[axis]).sum::<f64>();
                            for axis in 0..3 {
                                station.point[axis] += displacement[axis] + base[axis] - source[axis];
                                station.transform.0[axis][3] = station.point[axis];
                            }
                        }
                        let shift = self.count_anchor.girdle_shift(&station.spec);
                        station.z_offset_mm += shift;
                        for axis in 0..3 {
                            station.point[axis] += station.axis[axis] * shift;
                            station.transform.0[axis][3] = station.point[axis];
                        }
                    }
                }
            }
            GemPlacementTool::OnSurface => {
                if self.grid > 0 && let Some((id, surface)) = &self.surface {
                    let entity = controller.document().entities.get(id).ok_or(Error::Stale("gem surface"))?;
                    let mut uv = self.uv_grid(surface);
                    let trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits)?;
                    if let Some(trim) = &trim {
                        let mut filtered = Vec::with_capacity(uv.len());
                        for point in uv {
                            if lamynus_core::rhino_semantics::classify_trim_uv(trim, point)? == Some(true) { filtered.push(point); }
                        }
                        uv = filtered;
                    }
                    if uv.is_empty() {
                        return Ok(());
                    }
                    let reversed = trim.as_ref().is_some_and(|trim| trim.reversed);
                    let flip_basis = reversed ^ self.surface_flip;
                    let params = SurfaceParams {
                        uv,
                        z_offset_mm: self.surface_params.z_offset_mm * if reversed { -1. } else { 1. },
                        rotation_deg: self.surface_params.rotation_deg * if flip_basis { -1. } else { 1. },
                    };
                    let mut placement = place_on_surface(
                        &surface,
                        std::slice::from_ref(&self.spec),
                        &params,
                        &limits,
                    )?;
                    for station in &mut placement.stations {
                        if flip_basis {
                            for row in &mut station.transform.0[..3] { row[1] = -row[1]; row[2] = -row[2]; }
                            station.axis = station.axis.map(|value| -value);
                        }
                        station.z_offset_mm = self.surface_params.z_offset_mm;
                        station.spin_deg = self.surface_params.rotation_deg;
                        station.surface_flipped = self.surface_flip;
                    }
                    self.surface_stations = placement.stations;
                    self.surface_materials = vec![self.material.clone(); self.surface_stations.len()];
                }
                #[cfg(feature = "occt-brep")]
                if self.grid > 0 && let Some((id, face, _)) = self.surface_brep_face {
                    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem surface B-rep"))?;
                    let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Stale("gem surface B-rep")); };
                    let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
                    let frames = lamynus_kernel::measurement::brep_face_uv_grid(brep, face, entity.placement,
                        self.grid, self.surface_params.uv[0], &limits)
                        .map_err(|error| Error::Io(format!("gem surface B-rep grid: {error}")))?;
                    self.surface_stations = frames.into_iter().enumerate().map(|(index, frame)| {
                        let mut station = lamynus_core::gem_placement::station_on_surface_frame(frame.point, frame.u_tangent,
                            frame.normal, frame.uv, &self.spec, self.surface_params.z_offset_mm,
                            self.surface_params.rotation_deg, self.surface_flip)?;
                        station.index = index;
                        Ok(station)
                    }).collect::<Result<Vec<_>>>()?;
                    self.surface_materials = vec![self.material.clone(); self.surface_stations.len()];
                }
            }
            GemPlacementTool::Follow => {
                if self.follow_sources.len() >= 2 {
                    let placements: Vec<_> = self.follow_sources.iter().map(|(_, _, placement)| *placement).collect();
                    let frames = lamynus_core::gem_placement::follow_gem_north(&placements, self.follow_axis, &limits)?;
                    for ((stamp, spec, _), frame) in self.follow_sources.iter().zip(frames) {
                        let m = frame.0;
                        self.follow_stations.push(GemStation { index: self.follow_stations.len(), fraction: 0., arc_length_mm: 0.,
                            point: [m[0][3],m[1][3],m[2][3]], tangent: [m[0][0],m[1][0],m[2][0]], axis: [m[0][2],m[1][2],m[2][2]],
                            uv: None, transform: frame, spec: spec.clone(), z_offset_mm: 0., spin_deg: 0., surface_flipped: false,
                            gem: Some(GemId(stamp.object)) });
                    }
                    for ((stamp, _, old_frame), station) in self.follow_sources.iter().zip(&self.follow_stations) {
                        let document = controller.document();
                        let entity = document.resolve(stamp)?;
                        let record = gem_record(entity).ok_or(Error::Stale("gem follow input"))?;
                        let settings = super::gem_edits::linked_setting_styles(controller, record.gem_id)?;
                        let planned = (|| -> Result<Vec<(ObjectId, SourceStamp, Transform)>> {
                            if let Some(owner) = document.history.owner(stamp.object) {
                                use lamynus_core::{gem_placement::{GemControlRecipe, GEM_CONTROL_HISTORY_COMMAND}, history::EvaluationState, request::Value};
                                let mut recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("follow gem History"))?.clone();
                                if recipe.command != GEM_CONTROL_HISTORY_COMMAND || recipe.policy.lock || recipe.state != EvaluationState::Clean {
                                    return Err(Error::Unsupported("follow gem History"));
                                }
                                for input in &recipe.inputs { document.resolve(&input.source)?; }
                                let Some(Value::Text(text)) = recipe.parameters.get("control") else { return Err(Error::Invalid("gem control recipe")); };
                                let mut control: GemControlRecipe = serde_json::from_str(text).map_err(|_| Error::Invalid("gem control recipe"))?;
                                control.reference = station.transform;
                                let replay = control.frame_with(stamp.object, station.transform,
                                    |id| document.entities.get(&id).ok_or(Error::Stale("gem control guide")), &limits)?;
                                if (0..3).any(|i| (0..4).any(|j| (replay.0[i][j] - station.transform.0[i][j]).abs() > 1e-8)) {
                                    return Err(Error::Unsupported("follow direction conflicts with Gem Control guide"));
                                }
                                let revision = recipe.revision;
                                recipe.parameters.insert("control".to_owned(), Value::Text(serde_json::to_string(&control).map_err(|_| Error::Invalid("gem control recipe"))?));
                                self.follow_control_history.push((stamp.object, revision, recipe));
                            }
                            let mut is_pave = false;
                            for host in document.entities.values() {
                                if let Some(extension) = host.extension(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT) {
                                    let feature = lamynus_core::gem_pave::PaveFeature::from_extension(extension)?;
                                    is_pave |= feature.gems.iter().any(|gem| gem.object() == stamp.object);
                                }
                            }
                            if is_pave {
                                let (host, frame) = super::gem_edits::ensure_gem_follow_pave_target(controller, stamp.object)?
                                    .ok_or(Error::Stale("follow Pavé owner"))?;
                                self.follow_pave_frames.push((stamp.object, host, frame));
                            }
                            if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT) {
                                let seat = super::head_commands::HeadPayload::from_extension(extension).ok_or(Error::Invalid("follow head seat payload"))?;
                                if seat.seat_count == 0 || seat.gem_id != format!("gem:{}", record.gem_id.object())
                                    || !settings.iter().any(|setting| setting.kind == "Head" && setting.feature_id == seat.feature_id) {
                                    return Err(Error::Stale("follow head seat association"));
                                }
                            }
                            follow_settings_at(controller, *stamp, *old_frame, station.transform, &settings, &record, entity, &limits, true)
                        })();
                        match planned {
                            Ok(bodies) => {
                                for (_, body, _) in &bodies {
                                    if let Some(recipe) = document.history.owner(body.object).and_then(|id| document.history.recipes.get(&id)) {
                                        self.follow_setting_history.push((body.object, recipe.revision, recipe.clone()));
                                    }
                                }
                                self.flow_prongs.extend(bodies);
                            },
                            Err(error) => self.conflicts.push(format!("{}: {error}", stamp.object)),
                        }
                    }
                    if self.conflicts.is_empty() {
                        let document = controller.document();
                        let mut usage = lamynus_core::budget::Usage::default();
                        for body in document.entities.values() {
                            let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) else { continue };
                            let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
                            if !source.site.gems.iter().any(|gem| self.follow_sources.iter().any(|(stamp, _, _)| stamp.object == gem.object())) { continue; }
                            let staged = (|| -> Result<_> {
                                controller.ensure_layer_writable(body.attributes.layer)?;
                                if !matches!(body.geometry, Geometry::Mesh(_)) || source.reference_body.is_none()
                                    || source.source_specs.len() != source.site.gems.len() || source.reference_specs.len() != source.site.gems.len() {
                                    return Err(Error::Unsupported("follow Pavé prong reference"));
                                }
                                if let Some(owner) = document.history.owner(body.id) {
                                    let recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("follow Pavé prong History"))?;
                                    if recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND || recipe.policy.lock
                                        || recipe.state != lamynus_core::history::EvaluationState::Clean { return Err(Error::Unsupported("follow Pavé prong History")); }
                                }
                                let mut current = Vec::new();
                                let mut proposed = Vec::new();
                                let mut specs = Vec::new();
                                let mut inputs = Vec::new();
                                for (index, gem) in source.site.gems.iter().enumerate() {
                                    let entity = document.entities.get(&gem.object()).ok_or(Error::Stale("follow Pavé prong gem"))?;
                                    let (record, _) = guide_gem_source(controller, entity)?.ok_or(Error::Stale("follow Pavé prong gem"))?;
                                    let effective = super::gem_pave::cutter_instance_for(controller, entity)?.ok_or(Error::Stale("follow Pavé prong gem"))?;
                                    let delta = entity.placement.compose(lamynus_core::top11::inverse_affine(source.reference_gems[index])?)?;
                                    let expected = delta.compose(source.reference_instances[index])?;
                                    let length = record.spec.length_mm * source.reference_specs[index].length_mm / source.source_specs[index].length_mm;
                                    if (effective.spec.length_mm - length).abs() > length.max(1.) * 1e-8
                                        || (0..3).any(|i| (0..4).any(|j| (expected.0[i][j] - effective.placement.0[i][j]).abs() > 1e-8)) {
                                        return Err(Error::Stale("follow Pavé prong gem changed"));
                                    }
                                    current.push(entity.placement);
                                    proposed.push(self.follow_stations.iter().find(|station| station.gem.is_some_and(|id| id.object() == gem.object()))
                                        .map(|station| station.transform).unwrap_or(entity.placement));
                                    specs.push(record.spec);
                                    inputs.push(document.stamp(entity.id)?);
                                }
                                let expected = source.followed_placement_with_specs(&current, &specs)?;
                                if (0..3).any(|i| (0..4).any(|j| (expected.0[i][j] - body.placement.0[i][j]).abs() > 1e-8)) {
                                    return Err(Error::Stale("follow Pavé prong placement"));
                                }
                                let mesh = if let Some(surface) = source.surface {
                                    inputs.push(document.stamp(surface)?);
                                    let mesh = super::gem_edits::control_prong_surface_mesh(controller, body, &source, &proposed)?;
                                    usage.add(mesh.validate(&limits)?, &limits)?;
                                    Some(mesh)
                                } else { None };
                                Ok((document.stamp(body.id)?, source.followed_placement_with_specs(&proposed, &specs)?, inputs, mesh))
                            })();
                            match staged {
                                Ok((stamp, placement, inputs, mesh)) => {
                                    if let Some(mesh) = mesh { self.follow_pave_meshes.insert(body.id, mesh); }
                                    self.follow_pave_inputs.extend(inputs);
                                    self.follow_pave_prongs.push((stamp, placement));
                                }
                                Err(error) => self.conflicts.push(format!("{}: {error}", body.id)),
                            }
                        }
                    }
                }
            }
            GemPlacementTool::RefreshLinks => {
                for gem in self.gems.clone() {
                    if gem.link.surface_deformed {
                        match replay_splop_morph(self, controller, &gem) {
                            Ok(Some((station, mesh))) => {
                                let mut link = gem.link.clone();
                                if let PlacementSource::Surface { id } = link.source {
                                    link.refresh(self.source_revision(controller, id), link.arc_length_mm, link.station)?;
                                }
                                self.updates.push(GemUpdate { gem: gem.id, station: Some(station), link, mesh: Some(mesh) });
                            }
                            Ok(None) | Err(Error::Invalid(_) | Error::Missing(_) | Error::Stale(_) | Error::Unsupported(_) | Error::Budget(_)) => {
                                self.conflicts.push(format!("{}: non-rigid splop source or geometry changed", gem.id));
                                self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                            }
                            Err(error) => return Err(error),
                        }
                        continue;
                    }
                    if let PlacementSource::Surface { id } = gem.link.source {
                        let replay = surface_link_with_frame(controller, &gem.link, &gem.record.spec,
                            controller.document().entities.get(&gem.id).ok_or(Error::Stale("gem refresh target"))?.placement)
                            .and_then(|link| match link {
                                Some(link) => Ok(station_for_surface_link(controller, &link, &gem.record.spec)?.map(|station| (link, station))),
                                None => Ok(None),
                            });
                        let replay = match replay {
                            Ok(station) => station,
                            Err(Error::Invalid(_) | Error::Missing(_) | Error::Stale(_) | Error::Unsupported(_)) => None,
                            Err(error) => return Err(error),
                        };
                        if let Some((mut link, station)) = replay {
                            link.refresh(self.source_revision(controller, id), link.arc_length_mm, link.station)?;
                            self.updates.push(GemUpdate { gem: gem.id, station: Some(station), link, mesh: None });
                        } else {
                            self.conflicts.push(format!("{}: the surface station is unavailable", gem.id));
                            self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                        }
                        continue;
                    }
                    let PlacementSource::Curve { id } = gem.link.source else {
                        self.conflicts
                            .push(format!("{}: the link is not on a curve", gem.id));
                        continue;
                    };
                    let source =
                        controller.document().entities.get(&id).map(|entity| {
                            match &entity.geometry {
                                Geometry::Curve(curve) => {
                                    bake_curve(curve, entity.placement, &limits).ok()
                                }
                                _ => None,
                            }
                        });
                    let result = source
                        .flatten()
                        .ok_or(Error::Stale("gem follow source"))
                        .and_then(|curve| {
                            station_at_arc(
                                &curve,
                                gem.link.arc_length_mm,
                                &gem.record.spec,
                                &self.link_params_at_curve(&gem.link, controller, &curve, gem.link.arc_length_mm)?,
                                &limits,
                            )
                        });
                    match result {
                        Ok(mut station) => {
                            self.apply_link_surface_pull(&mut station, &gem.link, controller)?;
                            offset_station_y(&mut station, gem.link.y_offset_mm)?;
                            offset_station_tangent(&mut station, gem.link.x_offset_mm)?;
                            tilt_curve_station(&mut station, gem.link.tilt_deg)?;
                            let mut link = gem.link.clone();
                            link.refresh(
                                self.source_revision(controller, id),
                                station.arc_length_mm,
                                station.fraction,
                            )?;
                            self.updates.push(GemUpdate {
                                gem: gem.id,
                                station: Some(station),
                                link,
                                mesh: None,
                            });
                        }
                        Err(_) => {
                            self.conflicts
                                .push(format!("{}: the source station is gone", gem.id));
                            self.updates.push(GemUpdate {
                                gem: gem.id,
                                station: None,
                                link: conflicted(&gem.link),
                                mesh: None,
                            });
                        }
                    }
                }
            }
            GemPlacementTool::Flow => {
                if !self.flow_free_sources.is_empty() { self.flow_free_preview(controller, &limits)?; }
                if self.gems.is_empty() { return Ok(()); }
                if let Some((target_id, target)) = self.target.clone() {
                    self.flow_onto_curve(controller, target_id, &target, &limits)?;
                } else if let Some((target_id, target)) = self.target_surface.clone() {
                    self.flow_onto_surface(controller, target_id, &target, &limits)?;
                }
            }
            GemPlacementTool::Splop => {
                let Some(surface_id) = self.surface_source_id() else { return Ok(()) };
                if self.surface_brep_face.is_some() && self.splop_points.is_empty() { return Ok(()); }
                for gem in self.splop_sources.clone() {
                    let gem_id = gem.stamp.object;
                    let scaled_spec = scale_gem_spec(&gem.record.spec, self.splop_radii[1] / self.splop_radii[0])?;
                    let original = controller
                        .document()
                        .entities
                        .get(&gem_id)
                        .and_then(|entity| entity.placement.point([0.0, 0.0, 0.0]).ok());
                    let points: Vec<_> = if self.splop_points.is_empty() { vec![original] }
                        else { self.splop_points.iter().copied().map(Some).collect() };
                    for point in points {
                    let result = point
                        .ok_or(Error::Stale("gem splop gem"))
                        .and_then(|point| {
                            if let Some((_, surface)) = &self.surface {
                                splop_nurbs_station(controller, surface_id, surface, point, &scaled_spec, &self.splop)
                            } else {
                                splop_brep_point(self, controller, point, &scaled_spec)
                            }
                        });
                    match result {
                        Ok(mut station) => {
                            let factor = self.splop_radii[1] / self.splop_radii[0];
                            let offset = self.splop_center_offset.map(|value| -value * factor);
                            offset_surface_frame(&mut station, offset)?;
                            let Some(uv) = station.uv else {
                                self.conflicts.push(format!("{}: the splop has no surface parameters", gem_id));
                                if let Some(link) = &gem.link { self.updates.push(GemUpdate { gem: gem_id, station: None, link: conflicted(link), mesh: None }); }
                                continue;
                            };
                            let mut link = PlacementLink::new(
                                gem.record.gem_id,
                                PlacementSource::Surface { id: surface_id },
                                0.0,
                                0.0,
                                self.source_revision(controller, surface_id),
                                station.spec.length_mm.max(1.0e-6),
                                station.z_offset_mm,
                            )?
                            .with_uv(uv)?.with_x_offset(offset[0])?.with_y_offset(offset[1])?;
                            if let Some((_, face, _)) = self.surface_brep_face { link = link.with_surface_face(face)?; }
                            let link = match surface_link_with_frame(controller, &link, &station.spec, station.transform) {
                                Ok(Some(link)) => link,
                                Ok(None) | Err(Error::Invalid(_) | Error::Missing(_) | Error::Stale(_) | Error::Unsupported(_)) => {
                                    self.conflicts.push(format!("{}: the splop surface frame is unavailable", gem_id));
                                    if let Some(link) = &gem.link { self.updates.push(GemUpdate { gem: gem_id, station: None, link: conflicted(link), mesh: None }); }
                                    continue;
                                }
                                Err(error) => return Err(error),
                            };
                            let mesh = if self.splop_rigid { None } else { Some(splop_morphed_mesh(self, controller, &station, gem_id)?) };
                            let link = if mesh.is_some() {
                                let mut link = link;
                                link.surface_deformed = true;
                                link
                            } else { link };
                            self.updates.push(GemUpdate {
                                gem: gem_id,
                                station: Some(station),
                                link,
                                mesh,
                            });
                        }
                        Err(error) => {
                            self.conflicts
                                .push(format!("{}: the splop could not be resolved: {error}", gem_id));
                            if let Some(link) = &gem.link { self.updates.push(GemUpdate {
                                gem: gem_id, station: None, link: conflicted(link), mesh: None,
                            }); }
                        }
                    }
                    }
                }
            }
            GemPlacementTool::Profile | GemPlacementTool::Guides => {
                self.guide_curves.clear();
                self.guide_points.clear();
                for (index, (_, spec, placement)) in self.guide_sources.iter().enumerate() {
                    if self.tool == GemPlacementTool::Profile || self.guide_profile {
                    let mut curve = gem_girdle_curve(spec, *placement, self.profile_size,
                        self.profile_rotation, self.profile_offset, self.tool == GemPlacementTool::Profile,
                        (self.tool == GemPlacementTool::Guides).then_some((self.guide_scale_mode, self.guide_amount)), &limits)?;
                    if self.tool == GemPlacementTool::Profile && !self.profile_edit_points.is_empty() {
                        let frame = self.profile_frame()?;
                        for (&index, &point) in &self.profile_edit_points {
                            curve = lamynus_core::curve_ops::move_joint_grip(&curve, index, frame.point(point)?, true, &limits)?;
                        }
                    }
                    let label = if self.tool == GemPlacementTool::Profile {
                        "Gem profile".to_owned()
                    } else {
                        format!("Gem guide {}", index + 1)
                    };
                    self.guide_curves.push((label, curve));
                    }
                    if self.tool == GemPlacementTool::Guides && (self.guide_prong_points || self.guide_horizontal_lines || self.guide_vertical_lines) {
                        let points = gem_prong_points(spec, *placement, self.guide_scale_mode, self.guide_amount)?;
                        let center = placement.point([0.0, 0.0, 0.0])?;
                        let top = placement.point([0.0, 0.0, 1.0])?;
                        let vertical = std::array::from_fn(|i| top[i] - center[i]);
                        for point in points {
                            if self.guide_prong_points { self.guide_points.push(point); }
                            if self.guide_horizontal_lines {
                                let radial = std::array::from_fn(|i| point[i] - center[i]);
                                self.guide_curves.push(("Gem horizontal prong line".into(), guide_line(point, radial, self.guide_horizontal_length)?));
                            }
                            if self.guide_vertical_lines {
                                self.guide_curves.push(("Gem vertical prong line".into(), guide_line(point, vertical, self.guide_vertical_length)?));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn update_source_stamp(&mut self, controller: &Controller) -> Result<()> {
        let source = match self.tool {
            GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve => self.curves.first().map(|(id, _)| *id),
            GemPlacementTool::OnSurface => self.surface_source_id(),
            _ => None,
        };
        self.source_stamp = source.map(|id| controller.document().stamp(id)).transpose()?;
        self.multi_source_stamps = if self.tool == GemPlacementTool::OnCurveMulti {
            self.curves.iter().map(|(id, _)| controller.document().stamp(*id)).collect::<Result<Vec<_>>>()?
        } else { Vec::new() };
        self.object_stamps = self.curve_row.object_sources.iter().map(|id| controller.document().stamp(*id)).collect::<Result<Vec<_>>>()?;
        let definitions = object_pattern_definitions(controller.document(), &self.curve_row.object_sources, controller.coordinator.limits())?;
        if self.object_definitions != definitions { *self.object_prong_verified.borrow_mut() = None; }
        self.object_definitions = definitions;
        let guide_ids: Vec<_> = self.guide_sources.iter().map(|(stamp, _, _)| stamp.object).collect();
        self.guide_definitions = object_pattern_definitions(controller.document(), &guide_ids, controller.coordinator.limits())?;
        if matches!(self.tool, GemPlacementTool::RefreshLinks | GemPlacementTool::Flow | GemPlacementTool::Splop) {
            let mut ids = std::collections::BTreeSet::new();
            if matches!(self.tool, GemPlacementTool::RefreshLinks | GemPlacementTool::Flow) {
                ids.extend(self.gems.iter().map(|gem| gem.link.source.object()));
            }
            if matches!(self.tool, GemPlacementTool::Flow | GemPlacementTool::Splop) {
                ids.extend(self.gems.iter().map(|gem| gem.id));
                ids.extend(self.target.as_ref().map(|(id, _)| *id));
                ids.extend(self.target_surface.as_ref().map(|(id, _)| *id));
                ids.extend(self.flow_base_curve.as_ref().and_then(|(id, _)| *id));
                ids.extend(self.flow_base_surface.as_ref().and_then(|(id, _)| *id));
                ids.extend(self.surface.as_ref().map(|(id, _)| *id));
                ids.extend(self.surface_brep_face.map(|(id, _, _)| id));
            }
            self.refresh_source_stamps = ids.into_iter().map(|id| (id, controller.document().stamp(id).ok())).collect();
        }
        self.update_guide_stamp(controller)
    }

    fn update_guide_stamp(&mut self, controller: &Controller) -> Result<()> {
        let guide = match self.tool {
            GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve => self.curve_row.guide,
            GemPlacementTool::OnSurface if self.surface_curve => self.curves.first().map(|(id, _)| *id),
            _ => None,
        };
        self.guide_stamp = guide.map(|id| controller.document().stamp(id)).transpose()?;
        self.orientation_stamps = if self.tool == GemPlacementTool::Follow { Vec::new() } else {
            self.gems.iter().filter_map(|gem| gem.link.orientation_guide)
                .filter_map(|id| controller.document().stamp(id).ok()).collect()
        };
        Ok(())
    }

    fn check_source(&self, controller: &Controller) -> Result<()> {
        for stamp in [self.source_stamp, self.guide_stamp].into_iter().flatten() {
            if controller.document().stamp(stamp.object).ok() != Some(stamp) {
                return Err(Error::Stale("gem placement source changed"));
            }
        }
        for (stamp, _, _) in &self.guide_sources {
            controller.document().resolve(stamp)?;
        }
        for stamp in &self.multi_source_stamps { controller.document().resolve(stamp)?; }
        for stamp in &self.orientation_stamps { controller.document().resolve(stamp)?; }
        for stamp in &self.object_stamps { controller.document().resolve(stamp)?; }
        check_object_pattern_definitions(controller.document(), &self.object_definitions)?;
        check_object_pattern_definitions(controller.document(), &self.guide_definitions)?;
        for stamp in &self.row_stamps { controller.document().resolve(stamp)?; }
        if let Some(row_id) = self.edit_row {
            let existing: std::collections::BTreeSet<_> = self.row_stamps.iter().map(|stamp| stamp.object).collect();
            let current: std::collections::BTreeSet<_> = controller.document().entities.values()
                .filter(|entity| curve_row_recipe(entity).is_some_and(|recipe| recipe.id == row_id))
                .map(|entity| entity.id).collect();
            if current != existing { return Err(Error::Stale("gem row membership changed")); }
        }
        for (stamp, _, _) in &self.follow_sources { controller.document().resolve(stamp)?; }
        for (_, stamp, _) in &self.follow_pave_frames { controller.document().resolve(stamp)?; }
        for (id, revision, staged) in &self.follow_control_history {
            let document = controller.document();
            let recipe = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner)).ok_or(Error::Stale("follow gem History"))?;
            if recipe.id != staged.id || recipe.revision != *revision || recipe.policy.lock || recipe.state != lamynus_core::history::EvaluationState::Clean {
                return Err(Error::Stale("follow gem History"));
            }
            for input in &recipe.inputs { document.resolve(&input.source)?; }
        }
        for (id, revision, staged) in &self.follow_setting_history {
            let document = controller.document();
            let recipe = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner))
                .ok_or(Error::Stale("follow setting History"))?;
            if recipe.id != staged.id || recipe.revision != *revision || recipe.policy.lock
                || recipe.state != lamynus_core::history::EvaluationState::Clean {
                return Err(Error::Stale("follow setting History"));
            }
            for input in &recipe.inputs { document.resolve(&input.source)?; }
        }
        if self.tool == GemPlacementTool::Follow && !self.follow_stations.is_empty() && self.conflicts.is_empty() {
            for (_, stamp, _) in &self.flow_prongs {
                let staged = self.follow_setting_history.iter().any(|(id, _, _)| *id == stamp.object);
                if controller.document().history.owner(stamp.object).is_some() != staged {
                    return Err(Error::Stale("follow setting History changed"));
                }
            }
        }
        if self.tool == GemPlacementTool::Follow && !self.follow_stations.is_empty() && self.conflicts.is_empty() {
            for (stamp, _, _) in &self.follow_sources {
                let staged = self.follow_control_history.iter().any(|(id, _, _)| *id == stamp.object);
                if controller.document().history.owner(stamp.object).is_some() != staged { return Err(Error::Stale("follow gem History changed")); }
            }
        }
        if self.tool == GemPlacementTool::Follow && !self.follow_stations.is_empty() && self.conflicts.is_empty() {
            let mut owners = std::collections::BTreeSet::new();
            for host in controller.document().entities.values() {
                if let Some(extension) = host.extension(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT) {
                    let feature = lamynus_core::gem_pave::PaveFeature::from_extension(extension)?;
                    for gem in feature.gems {
                        if self.follow_sources.iter().any(|(stamp, _, _)| stamp.object == gem.object()) {
                            owners.insert((gem.object(), host.id));
                        }
                    }
                }
            }
            let staged: std::collections::BTreeSet<_> = self.follow_pave_frames.iter()
                .map(|(id, stamp, _)| (*id, stamp.object)).collect();
            if owners != staged { return Err(Error::Stale("follow Pavé ownership changed")); }
        }
        for (stamp, _, _) in &self.flow_free_sources { controller.document().resolve(stamp)?; }
        for (_, stamp, _) in &self.flow_prongs { controller.document().resolve(stamp)?; }
        if self.tool == GemPlacementTool::Flow && !self.flow_free_stations.is_empty() && self.conflicts.is_empty() {
            for (stamp, _, _) in &self.flow_free_sources {
                let staged = self.follow_control_history.iter().any(|(id, _, _)| *id == stamp.object);
                if controller.document().history.owner(stamp.object).is_some() != staged {
                    return Err(Error::Stale("flow gem History changed"));
                }
            }
            for (_, stamp, _) in &self.flow_prongs {
                let staged = self.follow_setting_history.iter().any(|(id, _, _)| *id == stamp.object);
                if controller.document().history.owner(stamp.object).is_some() != staged {
                    return Err(Error::Stale("flow setting History changed"));
                }
            }
        }
        for (stamp, _) in &self.follow_pave_prongs { controller.document().resolve(stamp)?; }
        for stamp in &self.follow_pave_inputs { controller.document().resolve(stamp)?; }
        if self.tool == GemPlacementTool::Follow && !self.follow_stations.is_empty() && self.conflicts.is_empty() {
            let mut current = std::collections::BTreeSet::new();
            for body in controller.document().entities.values() {
                if let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) {
                    let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
                    if source.site.gems.iter().any(|gem| self.follow_sources.iter().any(|(stamp, _, _)| stamp.object == gem.object())) {
                        current.insert(body.id);
                    }
                }
            }
            let staged = self.follow_pave_prongs.iter().map(|(stamp, _)| stamp.object).collect();
            if current != staged { return Err(Error::Stale("follow Pavé prongs changed")); }
        }
        if (self.tool == GemPlacementTool::Flow && !self.flow_free_stations.is_empty())
            || (self.tool == GemPlacementTool::Follow && !self.follow_stations.is_empty() && self.conflicts.is_empty()) {
            let sources = if self.tool == GemPlacementTool::Follow { &self.follow_sources } else { &self.flow_free_sources };
            for (stamp, _, _) in sources {
                let entity = controller.document().resolve(stamp)?;
                let record = gem_record(entity).ok_or(Error::Stale("flow gem"))?;
                let settings = super::gem_edits::linked_setting_styles(controller, record.gem_id)?;
                if settings.iter().any(|setting| !matches!(setting.kind, "Prong" | "Imported Prong" | "Imported Bezel" | "Bezel" | "Scallop" | "Head")) { return Err(Error::Stale("flow settings changed")); }
                let current: std::collections::BTreeSet<_> = settings.iter().flat_map(|setting| setting.objects.iter().copied()).collect();
                let staged: std::collections::BTreeSet<_> = self.flow_prongs.iter()
                    .filter(|(gem, _, _)| *gem == stamp.object).map(|(_, source, _)| source.object).collect();
                if current != staged { return Err(Error::Stale("flow prongs changed")); }
            }
        }
        for gem in &self.splop_sources { controller.document().resolve(&gem.stamp)?; }
        for (id, stamp) in &self.refresh_source_stamps {
            if controller.document().stamp(*id).ok() != *stamp {
                return Err(Error::Stale("gem placement input changed"));
            }
        }
        Ok(())
    }

    /// The curve preview and its handles are usable only while their inputs remain current.
    pub fn curve_preview_is_current(&self, controller: &Controller) -> bool {
        let key = (controller.coordinator.authority(), controller.document, controller.coordinator.epoch(), self.preview_revision);
        if let Some((authority, document, epoch, revision, valid)) = self.curve_freshness.get()
            && (authority, document, epoch, revision) == key { return valid; }
        let valid = self.check_source(controller).is_ok();
        self.curve_freshness.set(Some((key.0, key.1, key.2, key.3, valid)));
        valid
    }

    /// Surface preview is tied to the same source stamps as its eventual Apply.
    pub fn surface_preview_is_current(&self, controller: &Controller) -> bool {
        self.curve_preview_is_current(controller)
    }

    /// Profiles and guides also depend on the current definition behind an instance.
    pub fn guide_preview_is_current(&self, controller: &Controller) -> bool {
        self.check_source(controller).is_ok()
    }

    pub(crate) fn flow_preview_is_current(&self, controller: &Controller) -> bool {
        // Use the same cached source and setting-membership checks as Apply.
        // A newly attached setting must invalidate the visible preview too.
        self.curve_preview_is_current(controller)
    }

    pub fn previews_spheres(&self) -> bool {
        self.tool == GemPlacementTool::OnCurve && self.curve_row.sphere
    }

    pub(crate) fn follow_source_count(&self) -> usize { self.follow_sources.len() }
    pub(crate) fn flow_needs_base(&self) -> bool { !self.flow_free_sources.is_empty() }

    pub(crate) fn flow_source_count(&self) -> usize { self.gems.len() + self.flow_free_sources.len() }
    pub(crate) fn splop_source_count(&self) -> usize { self.splop_sources.len() }
    pub(crate) fn splop_reference_guides<'a>(&'a self, document: &'a lamynus_core::model::Document)
        -> impl Iterator<Item = (Transform, f64)> + 'a {
        self.splop_sources.iter().filter_map(move |source| {
            let entity = document.resolve(&source.stamp).ok()?;
            let transform = guide_gem_placement(document, entity).ok()?
                .compose(Transform::translation(self.splop_center_offset)).ok()?;
            let spec = &source.record.spec;
            Some((transform, if self.splop_sources.len() == 1 { self.splop_radii[0] }
                else { spec.length_mm.max(spec.width_mm).max(spec.depth_mm()) * 0.5 }))
        })
    }

    pub fn preview_stations(&self) -> impl Iterator<Item = &GemStation> {
        self.plans.iter().flat_map(|plan| &plan.stations)
            .chain(&self.surface_stations)
            .chain(self.surface_hover.iter().filter_map(|(_, _, station)| station.as_ref()))
            .chain(&self.follow_stations)
            .chain(&self.flow_free_stations)
            .chain(self.updates.iter().filter_map(|update| update.station.as_ref()))
    }

    pub(crate) fn preview_material(&self, index: usize) -> Option<&str> {
        if self.tool != GemPlacementTool::OnSurface { return None; }
        let offset = self.plans.iter().map(|plan| plan.stations.len()).sum::<usize>();
        let index = index.checked_sub(offset)?;
        if index < self.surface_stations.len() {
            return self.surface_materials.get(index).map(String::as_str);
        }
        (index == self.surface_stations.len() && self.surface_hover.as_ref().is_some_and(|(_, _, station)| station.is_some()))
            .then_some(self.material.as_str())
    }

    pub(crate) fn preview_mesh_for_station(&self, station: &GemStation) -> Option<&lamynus_core::geometry::Mesh> {
        if self.surface_hover.as_ref().and_then(|(_, _, item)| item.as_ref()).is_some_and(|item| std::ptr::eq(item, station)) {
            return self.splop_hover_mesh.as_ref();
        }
        self.updates.iter().find(|update| update.station.as_ref().is_some_and(|item| std::ptr::eq(item, station)))
            .and_then(|update| update.mesh.as_ref())
    }

    /// Resolve a rigid Splop station to its source occurrence for an exact-source preview.
    pub(crate) fn splop_preview_source(&self, station: &GemStation) -> Option<(ObjectId, f64)> {
        if self.tool == GemPlacementTool::Flow {
            return self.flow_free_stations.iter().position(|item| std::ptr::eq(item, station))
                .map(|index| (self.flow_free_sources[index].0.object, 1.));
        }
        if self.tool != GemPlacementTool::Splop || !self.splop_rigid { return None; }
        let id = if self.surface_hover.as_ref().and_then(|(_, _, item)| item.as_ref())
            .is_some_and(|item| std::ptr::eq(item, station)) {
            self.splop_sources.first()?.stamp.object
        } else {
            self.updates.iter().find(|update| update.station.as_ref().is_some_and(|item| std::ptr::eq(item, station)))?.gem
        };
        Some((id, self.splop_radii[1] / self.splop_radii[0]))
    }

    pub(crate) fn surface_source_id(&self) -> Option<ObjectId> {
        self.surface.as_ref().map(|(id, _)| *id).or_else(|| self.surface_brep_face.map(|(id, _, _)| id))
    }

    /// Resolve spacing guides from the current document, so edits and deletions
    /// to a reference stone cannot leave its old visual position on screen.
    pub fn surface_reference_guides<'a>(&'a self, controller: &'a Controller)
        -> impl Iterator<Item = (Transform, f64)> + 'a {
        self.surface_guides.iter().filter_map(move |id| {
            let entity = controller.document().entities.get(id)?;
            let (record, placement) = guide_gem_source(controller, entity).ok()??;
            Some((placement, record.spec.length_mm))
        })
    }

    fn uv_grid(&self, surface: &NurbsSurface) -> Vec<[f64; 2]> {
        let count = self.grid.clamp(1, 10);
        if count == 1 {
            return vec![self.surface_params.uv[0]];
        }
        let mut uvs = Vec::new();
        for i in 0..count {
            for j in 0..count {
                let u = (i as f64 + 1.0) / (count as f64 + 1.0);
                let v = (j as f64 + 1.0) / (count as f64 + 1.0);
                uvs.push(std::array::from_fn(|axis| {
                    let [min, max] = surface.domain[axis];
                    min + (max - min) * [u, v][axis]
                }));
            }
        }
        uvs
    }

    /// Derive the spacing of an exact `Count=` request over the requested range
    /// (`LAMYNUS-L3-04-10-001`). The end is recomputed from the spacing so the last station lands
    /// exactly on it instead of drifting past the curve.
    fn params_with_count(
        &self,
        curve: &Curve,
        limits: &lamynus_core::budget::Limits,
    ) -> Result<CurveParams> {
        let Some(count) = self.count else {
            return Ok(self.params);
        };
        if count == 0 {
            return Err(Error::Invalid("gem count"));
        }
        let total = lamynus_core::curve_ops::arc_length(curve, limits)?;
        let start = self.params.start_mm.clamp(0.0, total);
        let end = self
            .params
            .end_mm
            .unwrap_or(total)
            .clamp(start, total)
            .max(start);
        let spacing = if count > 1 {
            ((end - start) / (count - 1) as f64).max(1.0e-9)
        } else {
            (end - start).max(1.0)
        };
        let end = start + spacing * (count.saturating_sub(1)) as f64;
        Ok(CurveParams {
            spacing_mm: spacing,
            ..self.params.with_range(start, Some(end))
        })
    }

    /// Flow curve-linked gems from their base curve onto the target curve.
    fn flow_free_preview(&mut self, controller: &Controller, limits: &lamynus_core::budget::Limits) -> Result<()> {
        let document = controller.document();
        for (stamp, spec, placement) in &self.flow_free_sources {
            let entity = document.resolve(stamp)?;
            let record = gem_record(entity).ok_or(Error::Stale("gem flow input"))?;
            let mut pave_child = false;
            for host in document.entities.values() {
                if let Some(extension) = host.extension(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT) {
                    let feature = lamynus_core::gem_pave::PaveFeature::from_extension(extension)?;
                    if feature.gems.iter().any(|gem| *gem == record.gem_id || gem.object() == stamp.object) { pave_child = true; break; }
                }
            }
            let settings = super::gem_edits::linked_setting_styles(controller, record.gem_id)?;
            let control_history = match document.history.owner(stamp.object) {
                Some(id) => Some(document.history.recipes.get(&id).ok_or(Error::Stale("flow gem History"))?),
                None => None,
            };
            if control_history.is_some_and(|recipe| recipe.command != lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND
                    || recipe.policy.lock || recipe.state != lamynus_core::history::EvaluationState::Clean
                    || recipe.inputs.iter().any(|input| document.resolve(&input.source).is_err()))
                || entity.extension(lamynus_core::model::GEM_PAVE_FRAME_SLOT).is_some()
                || entity.extension(CURVE_ROW_SLOT).is_some()
                || pave_child
                || settings.iter().any(|setting| !matches!(setting.kind, "Prong" | "Imported Prong" | "Imported Bezel" | "Bezel" | "Scallop" | "Head")) {
                self.conflicts.push(format!("{}: linked settings or History require coordinated flow", stamp.object));
                continue;
            }
            let origin = placement.point([0.; 3])?;
            let result: Result<Option<GemStation>> = (|| {
                if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT) {
                    let seat = super::head_commands::HeadPayload::from_extension(extension)
                        .ok_or(Error::Invalid("flow head seat payload"))?;
                    if seat.seat_count == 0 || seat.gem_id != format!("gem:{}", record.gem_id.object())
                        || !settings.iter().any(|setting| setting.kind == "Head" && setting.feature_id == seat.feature_id) {
                        return Err(Error::Stale("flow head seat association"));
                    }
                }
                let (frame, fraction, arc) = match (&self.flow_base_curve, &self.target, &self.flow_base_surface, &self.target_surface) {
                    (Some((_, base)), Some((_, target)), None, None) => {
                        let line_base;
                        let effective_base = if self.flow_line {
                            let p0 = lamynus_core::curve_ops::point_at(base, 0.0, limits)?;
                            let p1 = lamynus_core::curve_ops::point_at(base, 1.0, limits)?;
                            line_base = Curve::Line {
                                start: if self.flow_plane { [p0[0], p0[1], 0.0] } else { p0 },
                                end: if self.flow_plane { [p1[0], p1[1], 0.0] } else { p1 },
                                domain: [0.0, 1.0],
                            };
                            &line_base
                        } else {
                            base
                        };
                        let sample_origin = if self.flow_plane {
                            [origin[0], origin[1], 0.0]
                        } else {
                            origin
                        };
                        let (fraction, _, _) = lamynus_core::curve_surface_ops::closest_point_on_curve(effective_base, sample_origin, limits)?;
                        let arc = lamynus_core::curve_ops::length_between(effective_base, 0., fraction, limits)?;
                        let base_station = station_at_arc(effective_base, arc, spec, &CurveParams::spacing(spec.length_mm), limits)?;
                        let mut station = base_station.clone();
                        station.transform = *placement;
                        station.point = sample_origin;
                        station.axis = [placement.0[0][2], placement.0[1][2], placement.0[2][2]];
                        if !station.frame_is_orthonormal() { return Err(Error::Invalid("gem flow needs a rigid frame")); }
                        let mut flowed = if self.flow_stretch {
                            let base_len = lamynus_core::curve_ops::arc_length(effective_base, limits)?;
                            let target_len = lamynus_core::curve_ops::arc_length(target, limits)?;
                            let frac = if base_len > 1e-9 { (arc / base_len).clamp(0.0, 1.0) } else { 0.0 };
                            let target_arc = frac * target_len;
                            let mut s = station_at_arc(target, target_arc, spec, &CurveParams::spacing(spec.length_mm), limits)?;
                            if !self.flow_rigid && base_len > 1e-9 {
                                let ratio = (target_len / base_len).clamp(0.2, 5.0);
                                s.spec = scale_gem_spec(spec, ratio)?;
                            }
                            s
                        } else {
                            flow_station(effective_base, target, &station, limits)?
                        };
                        if self.flow_local {
                            let base_inv = lamynus_core::top11::inverse_affine(base_station.transform)?;
                            let rel = base_inv.compose(*placement)?;
                            flowed.transform = flowed.transform.compose(rel)?;
                            flowed.point = flowed.transform.point([0.0, 0.0, 0.0])?;
                        }
                        (flowed.transform, flowed.fraction, flowed.arc_length_mm)
                    }
                    (None, None, Some((base_id, base)), Some((target_id, target))) => {
                        let uv = lamynus_core::curve_surface_ops::closest_point_on_surface(base, origin, limits)?.parameters;
                        if let Some(base_id) = base_id
                            && let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(&document.entities[base_id], limits)?
                            && lamynus_core::rhino_semantics::classify_trim_uv(&trim, uv)? != Some(true) { return Err(Error::Invalid("gem flow source outside trim")); }
                        let frame = lamynus_core::deform::rigid_flow(base, target, placement, limits)?;
                        let point = frame.point([0.; 3])?;
                        let uv = lamynus_core::curve_surface_ops::closest_point_on_surface(target, point, limits)?.parameters;
                        if let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(&document.entities[target_id], limits)? {
                            if lamynus_core::rhino_semantics::classify_trim_uv(&trim, uv)? != Some(true) { return Err(Error::Invalid("gem flow target outside trim")); }
                            let m = frame.0;
                            let station = lamynus_core::gem_pave::PaveStation { index: 0, uv, point,
                                tangent: [m[0][0],m[1][0],m[2][0]], normal: [m[0][2],m[1][2],m[2][2]],
                                spec: spec.clone(), transform: frame, gem: Some(GemId(stamp.object)) };
                            if !super::gem_pave::pave_footprint_inside(target, &trim, &station, limits)? {
                                return Err(Error::Invalid("gem flow girdle crosses trim"));
                            }
                        }
                        (frame, 0., 0.)
                    }
                    _ if (self.flow_base_curve.is_none() && self.flow_base_surface.is_none()) || (self.target.is_none() && self.target_surface.is_none()) => return Ok(None),
                    _ => return Err(Error::Invalid("gem flow base and target must have matching kinds")),
                };
                let m = frame.0;
                let station = GemStation { index: 0, fraction, arc_length_mm: arc, point: frame.point([0.;3])?,
                    tangent: [m[0][0],m[1][0],m[2][0]], axis: [m[0][2],m[1][2],m[2][2]], uv: None,
                    transform: frame, spec: spec.clone(), z_offset_mm: 0., spin_deg: 0., surface_flipped: false, gem: Some(GemId(stamp.object)) };
                if !station.frame_is_orthonormal() { return Err(Error::Invalid("gem flow needs a rigid frame")); }
                Ok(Some(station))
            })();
            match result {
                Ok(Some(station)) => {
                    let staged_control = (|| -> Result<_> {
                        let Some(recipe) = control_history else { return Ok(None) };
                        let mut staged = recipe.clone();
                        if !self.flow_copy {
                            let Some(lamynus_core::request::Value::Text(text)) = staged.parameters.get("control") else {
                                return Err(Error::Invalid("gem control recipe"));
                            };
                            let mut control: lamynus_core::gem_placement::GemControlRecipe = serde_json::from_str(text)
                                .map_err(|_| Error::Invalid("gem control recipe"))?;
                            control.reference = station.transform;
                            let replay = control.frame_with(stamp.object, station.transform,
                                |id| document.entities.get(&id).ok_or(Error::Stale("gem control guide")), limits)?;
                            if (0..3).any(|i| (0..4).any(|j| (replay.0[i][j] - station.transform.0[i][j]).abs() > 1e-8)) {
                                return Err(Error::Unsupported("flow direction conflicts with Gem Control guide"));
                            }
                            staged.parameters.insert("control".to_owned(), lamynus_core::request::Value::Text(
                                serde_json::to_string(&control).map_err(|_| Error::Invalid("gem control recipe"))?));
                        }
                        Ok(Some((stamp.object, recipe.revision, staged)))
                    })();
                    let staged_control = match staged_control {
                        Ok(staged) => staged,
                        Err(error) => { self.conflicts.push(format!("{}: {error}", stamp.object)); continue; }
                    };
                    let prongs = follow_settings_at(controller, *stamp, *placement, station.transform,
                        &settings, &record, entity, limits, true);
                    match prongs {
                        Ok(prongs) => {
                            if let Some(recipe) = staged_control { self.follow_control_history.push(recipe); }
                            for (_, body, _) in &prongs {
                                if let Some(recipe) = document.history.owner(body.object).and_then(|id| document.history.recipes.get(&id)) {
                                    self.follow_setting_history.push((body.object, recipe.revision, recipe.clone()));
                                }
                            }
                            self.flow_prongs.extend(prongs); self.flow_free_stations.push(station);
                        }
                        Err(error) => self.conflicts.push(format!("{}: {error}", stamp.object)),
                    }
                },
                Ok(None) => {},
                Err(error) => self.conflicts.push(format!("{}: {error}", stamp.object)),
            }
        }
        Ok(())
    }

    fn flow_onto_curve(
        &mut self,
        controller: &Controller,
        target_id: ObjectId,
        target: &Curve,
        limits: &lamynus_core::budget::Limits,
    ) -> Result<()> {
        for gem in self.gems.clone() {
            if gem.link.surface_deformed {
                self.conflicts.push(format!("{}: non-rigid splop cannot flow without replay", gem.id));
                self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                continue;
            }
            let PlacementSource::Curve { id } = gem.link.source else {
                self.conflicts
                    .push(format!("{}: the link is not on a curve", gem.id));
                continue;
            };
            let source =
                controller
                    .document()
                    .entities
                    .get(&id)
                    .and_then(|entity| match &entity.geometry {
                        Geometry::Curve(curve) => bake_curve(curve, entity.placement, limits).ok(),
                        _ => None,
                    });
            let result = source
                .ok_or(Error::Stale("gem flow source"))
                .and_then(|source| {
                    let station = station_at_arc(
                        &source,
                        gem.link.arc_length_mm,
                        &gem.record.spec,
                        &self.link_params_at_curve(&gem.link, controller, &source, gem.link.arc_length_mm)?,
                        limits,
                    )?;
                    let flowed = flow_station(&source, target, &station, limits)?;
                    if gem.link.curve_orientation.is_some() {
                        station_at_arc(target, flowed.arc_length_mm, &gem.record.spec, &self.link_params_at_curve(&gem.link, controller, target, flowed.arc_length_mm)?, limits)
                    } else { Ok(flowed) }
                });
            match result {
                Ok(mut station) => {
                    self.apply_link_surface_pull(&mut station, &gem.link, controller)?;
                    offset_station_y(&mut station, gem.link.y_offset_mm)?;
                    offset_station_tangent(&mut station, gem.link.x_offset_mm)?;
                    tilt_curve_station(&mut station, gem.link.tilt_deg)?;
                    let mut link = PlacementLink::new(
                        gem.record.gem_id,
                        PlacementSource::Curve { id: target_id },
                        station.arc_length_mm,
                        station.fraction,
                        self.source_revision(controller, target_id),
                        self.params.spacing_mm.max(1.0e-6),
                        station.z_offset_mm,
                    )?.with_x_offset(gem.link.x_offset_mm)?.with_y_offset(gem.link.y_offset_mm)?.with_tilt(gem.link.tilt_deg)?;
                    if let (Some(_), Some(spin)) = (gem.link.curve_orientation, gem.link.spin_deg) {
                        link = link.with_curve_frame(gem.link.curve_orientation.expect("stored orientation"), spin)?;
                        if let Some(guide) = gem.link.orientation_guide {
                            link = if gem.link.orientation_guide_is_curve { link.with_curve_orientation_guide(guide)? }
                                else if gem.link.orientation_guide_is_surface { link.with_surface_orientation_guide(guide)? }
                                else { link.with_orientation_guide(guide)? };
                            if gem.link.surface_pull { link = link.with_surface_pull(true)?; }
                        }
                    }
                    self.updates.push(GemUpdate {
                        gem: gem.id,
                        station: Some(station),
                        link,
                        mesh: None,
                    });
                }
                Err(_) => {
                    self.conflicts
                        .push(format!("{}: the flow could not be resolved", gem.id));
                    self.updates.push(GemUpdate {
                        gem: gem.id,
                        station: None,
                        link: conflicted(&gem.link),
                        mesh: None,
                    });
                }
            }
        }
        Ok(())
    }

    /// Flow surface-linked gems from their base surface onto the target surface.
    ///
    /// The frame is warped by the shared `deform::rigid_flow` owner, so the stone keeps its
    /// proportions; the new UV is read back from the target so the link stays usable.
    fn flow_onto_surface(
        &mut self,
        controller: &Controller,
        target_id: ObjectId,
        target: &NurbsSurface,
        limits: &lamynus_core::budget::Limits,
    ) -> Result<()> {
        for gem in self.gems.clone() {
            let PlacementSource::Surface { id } = gem.link.source else {
                self.conflicts
                    .push(format!("{}: the link is not on a surface", gem.id));
                continue;
            };
            let base =
                controller
                    .document()
                    .entities
                    .get(&id)
                    .and_then(|entity| match &entity.geometry {
                        Geometry::Surface(surface) => {
                            bake_surface(surface, entity.placement, limits).ok()
                        }
                        _ => None,
                    });
            let entity = controller.document().entities.get(&gem.id).cloned();
            let result = match (base, entity) {
                (Some(base), Some(entity)) => entity
                    .placement
                    .point([0.0, 0.0, 0.0])
                    .map_err(|_| Error::Invalid("gem flow frame"))
                    .and_then(|point| {
                        let base_entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem flow source"))?;
                        if let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(base_entity, limits)? {
                            let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(&base, point, limits)?;
                            if lamynus_core::rhino_semantics::classify_trim_uv(&trim, projection.parameters)? != Some(true) {
                                return Err(Error::Invalid("gem flow source outside trim"));
                            }
                        }
                        let matrix = entity.placement.0;
                        let station = GemStation {
                            index: 0,
                            fraction: 0.0,
                            arc_length_mm: 0.0,
                            point,
                            tangent: [matrix[0][0], matrix[1][0], matrix[2][0]],
                            axis: [matrix[0][2], matrix[1][2], matrix[2][2]],
                            uv: gem.link.uv,
                            transform: entity.placement,
                            spec: gem.record.spec.clone(),
                            z_offset_mm: gem.link.z_offset_mm,
                            spin_deg: 0.0,
                            surface_flipped: false,
                            gem: None,
                        };
                        let line = CurvePlacement {
                            curve: None,
                            params: CurveParams::spacing(gem.record.spec.length_mm.max(1.0e-6)),
                            total_length_mm: 0.0,
                            range: [0.0, 0.0],
                            closed: false,
                            stations: vec![station],
                            gaps_mm: Vec::new(),
                        };
                        flow_surface_placement(&base, target, &line, limits)
                    }),
                _ => Err(Error::Stale("gem flow source")),
            };
            match result {
                Ok(flowed) => {
                    let Some(station) = flowed.stations.into_iter().next() else {
                        return Err(Error::Invalid("gem flow station"));
                    };
                    let uv = lamynus_core::curve_surface_ops::closest_point_on_surface(
                        target,
                        station.point,
                        limits,
                    )
                    .map(|projection| projection.parameters)
                    .ok();
                    let mut link = PlacementLink::new(
                        gem.record.gem_id,
                        PlacementSource::Surface { id: target_id },
                        0.0,
                        0.0,
                        self.source_revision(controller, target_id),
                        station.spec.length_mm.max(1.0e-6),
                        station.z_offset_mm,
                    )?;
                    if let Some(uv) = uv {
                        link = link.with_uv(uv)?;
                    }
                    link = match surface_link_with_frame(controller, &link, &station.spec, station.transform) {
                        Ok(Some(link)) => link,
                        Ok(None) | Err(Error::Invalid(_) | Error::Missing(_) | Error::Stale(_) | Error::Unsupported(_)) => {
                            self.conflicts.push(format!("{}: the flowed frame cannot be linked to the target surface", gem.id));
                            conflicted(&link)
                        }
                        Err(error) => return Err(error),
                    };
                    if link.state != lamynus_core::gem_placement::LinkState::Active {
                        self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                        continue;
                    }
                    if !gem.link.surface_deformed && let Some(uv) = link.uv
                        && let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(&controller.document().entities[&target_id], limits)? {
                        let pave_station = lamynus_core::gem_pave::PaveStation { index: 0, uv, point: station.point,
                            normal: station.axis, tangent: station.tangent, spec: station.spec.clone(), transform: station.transform, gem: Some(gem.record.gem_id) };
                        if !super::gem_pave::pave_footprint_inside(target, &trim, &pave_station, limits)? {
                            self.conflicts.push(format!("{}: the gem girdle crosses the target trim", gem.id));
                            self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                            continue;
                        }
                    }
                    if gem.link.surface_deformed {
                        link.surface_deformed = true;
                        let target = GemTarget { id: gem.id, record: gem.record.clone(), link: link.clone() };
                        match replay_splop_morph(self, controller, &target) {
                            Ok(Some((station, mesh))) => self.updates.push(GemUpdate {
                                gem: gem.id, station: Some(station), link, mesh: Some(mesh),
                            }),
                            Ok(None) | Err(Error::Invalid(_) | Error::Missing(_) | Error::Stale(_) | Error::Unsupported(_) | Error::Budget(_)) => {
                                self.conflicts.push(format!("{}: non-rigid splop cannot be replayed on the flow target", gem.id));
                                self.updates.push(GemUpdate { gem: gem.id, station: None, link: conflicted(&gem.link), mesh: None });
                            }
                            Err(error) => return Err(error),
                        }
                    } else {
                        self.updates.push(GemUpdate { gem: gem.id, station: Some(station), link, mesh: None });
                    }
                }
                Err(_) => {
                    self.conflicts
                        .push(format!("{}: the flow could not be resolved", gem.id));
                    self.updates.push(GemUpdate {
                        gem: gem.id,
                        station: None,
                        link: conflicted(&gem.link),
                        mesh: None,
                    });
                }
            }
        }
        Ok(())
    }

    /// The parameters a link recorded, so a follow repeats the same frame rule.
    fn link_params_at_curve(&self, link: &PlacementLink, controller: &Controller, curve: &Curve, arc: f64) -> Result<CurveParams> {
        let mut orientation = link.curve_orientation.unwrap_or(self.params.orientation);
        if let Some(id) = link.orientation_guide {
            let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem orientation point"))?;
            let flipped = match orientation { Orientation::TowardPoint { flipped, .. } | Orientation::TowardSurface { flipped } => flipped,
                _ => return Err(Error::Invalid("gem orientation guide")) };
            if link.orientation_guide_is_surface {
                let Geometry::Surface(surface) = &entity.geometry else { return Err(Error::Stale("gem orientation surface")); };
                let limits = controller.coordinator.limits();
                let fraction = lamynus_core::curve_ops::parameter_at_length(curve, arc, limits)?;
                let source = lamynus_core::curve_ops::point_at(curve, fraction, limits)?;
                let surface = bake_surface(surface, entity.placement, limits)?;
                let trim = count_surface_guide_trim(entity, limits)?;
                orientation = count_surface_guide_orientation(&surface, trim.as_ref(), source, flipped, false, limits)?.1;
            } else {
            let point = match &entity.geometry {
                Geometry::Point(point) if !link.orientation_guide_is_curve => entity.placement.point(*point)?,
                Geometry::Curve(guide) if link.orientation_guide_is_curve => {
                    let limits = controller.coordinator.limits();
                    let fraction = lamynus_core::curve_ops::parameter_at_length(curve, arc, limits)?;
                    let source = lamynus_core::curve_ops::point_at(curve, fraction, limits)?;
                    lamynus_core::curve_surface_ops::closest_point_on_placed_curve(guide, entity.placement, source, limits)?.1
                }
                _ => return Err(Error::Stale("gem orientation guide")),
            };
            orientation = Orientation::TowardPoint { point, flipped };
            }
        }
        Ok(CurveParams {
            start_mm: 0.0,
            end_mm: None,
            spacing_mm: link.spacing_mm.max(1.0e-6),
            z_offset_mm: link.z_offset_mm,
            rotation_deg: link.spin_deg.unwrap_or(self.params.rotation_deg),
            orientation,
            allow_overlap: true,
            skip_seam: true,
        })
    }

    fn apply_link_surface_pull(&self, station: &mut GemStation, link: &PlacementLink, controller: &Controller) -> Result<()> {
        if !link.surface_pull { return Ok(()); }
        let id = link.orientation_guide.ok_or(Error::Missing("gem orientation surface"))?;
        let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem orientation surface"))?;
        let Geometry::Surface(surface) = &entity.geometry else { return Err(Error::Stale("gem orientation surface")); };
        let limits = controller.coordinator.limits();
        let source = std::array::from_fn(|axis| station.point[axis] - station.axis[axis] * station.z_offset_mm);
        let surface = bake_surface(surface, entity.placement, limits)?;
        let trim = count_surface_guide_trim(entity, limits)?;
        let (base, _) = count_surface_guide_orientation(&surface, trim.as_ref(), source, false, true, limits)?;
        for axis in 0..3 {
            station.point[axis] += base[axis] - source[axis];
            station.transform.0[axis][3] = station.point[axis];
        }
        Ok(())
    }

    fn source_revision(&self, controller: &Controller, id: ObjectId) -> u64 {
        controller
            .document()
            .entities
            .get(&id)
            .map_or(1, |entity| entity.geometry_revision)
    }
}

fn conflicted(link: &PlacementLink) -> PlacementLink {
    let mut link = link.clone();
    let _ = link.mark_conflict();
    link
}

/// The session prompt of the command line.
pub fn prompt(session: &GemPlacementSession) -> String {
    if session.tool == GemPlacementTool::Splop && session.splop_sources.is_empty() {
        return "Gem Splop: select a gem".to_owned();
    }
    if session.tool == GemPlacementTool::Splop && session.surface_source_id().is_none() {
        return "Gem Splop: select a surface".to_owned();
    }
    if session.tool == GemPlacementTool::Splop && session.splop_sources.len() == 1 {
        return "Gem Splop: pick a point or Enter (Copy= Rigid= ReferenceRadius= TargetRadius= CenterX= CenterY= CenterZ= ZOffset= Rotate=, Esc=Cancel)".to_owned();
    }
    if session.tool == GemPlacementTool::Follow {
        return format!("Gem Follow: {} gems (NorthAxis= X+/X-/Y+/Y-, Z=Next, Enter=Apply, Esc=Cancel)", session.follow_source_count());
    }
    if session.curves.is_empty() && matches!(session.tool,
        GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti
        | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve)
    {
        return format!("{}: select a curve", session.tool.title());
    }
    if matches!(session.tool, GemPlacementTool::Profile | GemPlacementTool::Guides) && session.guide_sources.is_empty() {
        return format!("{}: select a gem", session.tool.title());
    }
    if session.tool == GemPlacementTool::OnSurface {
        if session.surface_source_id().is_none() {
            return "Gem on Surface: select a surface".to_owned();
        }
        if session.grid == 0 {
            return format!("Gem on Surface: pick a point ({} placed) (Angle= VerticalOffset= Scale= Spacing= Copy= Snap= Flip= Curve= Gems= Start Reset)", session.surface_stations.len());
        }
    }
    let options = match session.tool {
        GemPlacementTool::OnCurve => "Start= End= Spacing= SpacingMethod= Count= ZOffset= Roll= Size= EndSize= CuletDir= Flip= GemTops= Mirror= TaperSpacing=",
        GemPlacementTool::OnCurveAdvanced => "Start= End= Spacing= SpacingMethod= Step= Size= TaperGems= EndSize= Mirror= Close= Placement= CuletDir= Flip= Pull= YOffset= TaperYOffset= EndYOffset= ZOffset= TaperZOffset= EndZOffset= Tilt= Roll= Copy Reset",
        GemPlacementTool::CountOnCurve => "Count= Position= Direction= Placement= CuletDir= Flip= Pull= Spacing= Gap= Allowance= YOffset= TaperYOffset= EndYOffset= ZOffset= TaperZOffset= EndZOffset= Tilt= Roll= Rotate= Size= TaperGems= TaperSpacing= EndSize= Copy Reset",
        GemPlacementTool::ListOnCurve => "Position= Direction= Placement= CuletDir= Flip= Pull= Spacing= Sizes= YOffset= TaperYOffset= EndYOffset= ZOffset= TaperZOffset= EndZOffset= Tilt= Roll= Copy Reset",
        GemPlacementTool::OnCurveMulti => "Start= End= Spacing= SpacingMethod= Step= RowSpacing= Pattern= Placement= CuletDir= Flip= Pull= Mirror= Close= ZOffset= Rotate= Size= TaperDiameter= EndSize= TaperSpacing=",
        GemPlacementTool::OnSurface => "U= V= Grid= ZOffset= Rotate= Size=",
        GemPlacementTool::Profile => "Width= Height= Tilt= Twist= Roll= XOffset= YOffset= ZOffset= Edit Move Add SelectRail Reset",
        GemPlacementTool::Guides => "BezelProfile= ProngPoints= HorizontalLines= VerticalLines= HorizontalLength= VerticalLength= Culet= North= Information= GuideMode= GuideAmount= Reset",
        GemPlacementTool::Follow => "NorthAxis=XPositive|XNegative|YPositive|YNegative (Z=Next)",
        GemPlacementTool::RefreshLinks => "",
        GemPlacementTool::Flow => "",
        GemPlacementTool::Splop => "Copy= Rigid= ReferenceRadius= TargetRadius= CenterX= CenterY= CenterZ= ZOffset= Rotate=",
    };
    if options.is_empty() {
        return format!(
            "{}: {} gem(s) — (Enter=Apply, Esc=Cancel): ",
            session.tool.title(),
            session.preview_count()
        );
    }
    format!(
        "{}: {} gem(s), spacing {:.3} mm — {} (Enter=Apply, Esc=Cancel): ",
        session.tool.title(),
        session.preview_count(),
        if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) { session.curve_row.gap } else { session.params.spacing_mm },
        options
    )
}

/// Whether a tool consumes an option key. Advertised keys are enforced so a typed option is
/// never accepted and silently ignored.
fn option_used(tool: GemPlacementTool, key: &str) -> bool {
    if tool == GemPlacementTool::Flow {
        return matches!(key, "copy" | "rigid" | "stretch" | "local" | "line" | "plane");
    }
    if tool == GemPlacementTool::Splop && matches!(key, "copy" | "rigid" | "referenceradius" | "targetradius" | "centerx" | "centery" | "centerz") { return true; }
    if tool == GemPlacementTool::Follow { return key == "northaxis"; }
    if tool == GemPlacementTool::Profile && matches!(key,
        "width" | "height" | "tilt" | "twist" | "roll" | "xoffset" | "yoffset" | "zoffset")
    {
        return true;
    }
    if tool == GemPlacementTool::Guides && matches!(key, "bezelprofile" | "prongpoints" | "horizontallines" | "verticallines" | "horizontallength" | "verticallength" | "culet" | "north" | "information" | "infox" | "infoy" | "infoz" | "weight" | "infoweight" | "guidemode" | "guideamount") {
        return true;
    }
    if tool == GemPlacementTool::CountOnCurve && matches!(key, "placement" | "culetdir" | "tilt" | "roll" | "pull" | "tapergems" | "taperspacing" | "endsize" | "taperzoffset" | "endzoffset" | "yoffset" | "taperyoffset" | "endyoffset") { return true; }
    if tool == GemPlacementTool::ListOnCurve && matches!(key, "placement" | "culetdir" | "tilt" | "roll" | "pull" | "taperzoffset" | "endzoffset" | "yoffset" | "taperyoffset" | "endyoffset") { return true; }
    if tool == GemPlacementTool::OnCurveAdvanced && matches!(key, "step" | "spacingmethod" | "layout" | "tapergems" | "taperdiameter" | "taperspacing" | "mirror" | "close" | "placement" | "culetdir" | "tilt" | "roll" | "pull" | "taperzoffset" | "endzoffset" | "yoffset" | "taperyoffset" | "endyoffset") { return true; }
    if tool == GemPlacementTool::OnCurveMulti && matches!(key, "pattern" | "rowspacing" | "step" | "spacingmethod" | "layout" | "placement" | "culetdir" | "flip" | "pull" | "mirror" | "close" | "roll" | "taperdiameter" | "tapergems" | "endsize" | "taperspacing") { return true; }
    if matches!(tool, GemPlacementTool::Guides | GemPlacementTool::Profile) { return false; }
    if tool == GemPlacementTool::OnCurve && matches!(key,
        "step" | "spacingmethod" | "layout" | "roll" | "startsize" | "endsize" | "tapergems" |
        "taperspacing" | "mirror" | "gemtops" | "culetdir" | "orient" | "objecttype" |
        "snaptocorners" | "showprongs" | "prongdiameter" | "prongheight" | "prongdrop" |
        "prongsmalldiameter" | "prongsmallheight" | "prongnudge" | "prongfillet" | "prongtaper" | "prongrotate" | "prongmode" | "prongblend" | "pronganchor" | "material" | "style")
    {
        return true;
    }
    if tool == GemPlacementTool::OnSurface && matches!(key,
        "angle" | "verticaloffset" | "scale" | "spacing" | "copy" | "snap" | "flip" | "curve" |
        "cut" | "shape" | "width" | "material" | "gems")
    {
        return true;
    }
    match key {
        "start" | "end" => matches!(
            tool,
            GemPlacementTool::OnCurve
                | GemPlacementTool::OnCurveAdvanced
                | GemPlacementTool::ListOnCurve
                | GemPlacementTool::OnCurveMulti
                | GemPlacementTool::Profile
                | GemPlacementTool::Guides
        ),
        "spacing" => matches!(
            tool,
            GemPlacementTool::OnCurve
                | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve
                | GemPlacementTool::ListOnCurve
                | GemPlacementTool::OnCurveMulti
                | GemPlacementTool::Profile
                | GemPlacementTool::Guides
        ),
        "count" => matches!(
            tool,
            GemPlacementTool::OnCurve | GemPlacementTool::CountOnCurve
        ),
        "zoffset" | "rotate" | "rotation" => matches!(
            tool,
            GemPlacementTool::OnCurve
                | GemPlacementTool::OnCurveAdvanced
                | GemPlacementTool::CountOnCurve
                | GemPlacementTool::ListOnCurve
                | GemPlacementTool::OnCurveMulti
                | GemPlacementTool::OnSurface
                | GemPlacementTool::Splop
                | GemPlacementTool::Profile
                | GemPlacementTool::Guides
        ),
        "size" => matches!(
            tool,
            GemPlacementTool::OnCurve
                | GemPlacementTool::OnCurveAdvanced
                | GemPlacementTool::CountOnCurve
                | GemPlacementTool::ListOnCurve
                | GemPlacementTool::OnCurveMulti
                | GemPlacementTool::OnSurface
                | GemPlacementTool::Profile
                | GemPlacementTool::Guides
        ),
        "endsize" => tool == GemPlacementTool::OnCurveAdvanced,
        "sizes" => tool == GemPlacementTool::ListOnCurve,
        "position" | "direction" => matches!(tool, GemPlacementTool::ListOnCurve | GemPlacementTool::CountOnCurve),
        "gap" | "allowance" => tool == GemPlacementTool::CountOnCurve,
        "u" | "v" | "grid" => tool == GemPlacementTool::OnSurface,
        "flip" | "overlap" => matches!(
            tool,
            GemPlacementTool::OnCurve
                | GemPlacementTool::OnCurveAdvanced
                | GemPlacementTool::CountOnCurve
                | GemPlacementTool::ListOnCurve
                | GemPlacementTool::OnCurveMulti
        ),
        _ => false,
    }
}

fn bake_curve(
    curve: &Curve,
    placement: Transform,
    limits: &lamynus_core::budget::Limits,
) -> Result<Curve> {
    if placement == Transform::identity() {
        return Ok(curve.clone());
    }
    match lamynus_core::top11::bake_geometry(&Geometry::Curve(curve.clone()), placement, limits)? {
        Geometry::Curve(curve) => Ok(curve),
        _ => Err(Error::Invalid("gem placement curve")),
    }
}

fn bake_surface(
    surface: &NurbsSurface,
    placement: Transform,
    limits: &lamynus_core::budget::Limits,
) -> Result<NurbsSurface> {
    if placement == Transform::identity() {
        return Ok(surface.clone());
    }
    match lamynus_core::top11::bake_geometry(&Geometry::Surface(surface.clone()), placement, limits)? {
        Geometry::Surface(surface) => Ok(surface),
        _ => Err(Error::Invalid("gem placement surface")),
    }
}

impl Controller {
    /// Move one profile edit point in the profile plane without changing the document.
    pub fn gem_profile_move_edit_point(&mut self, index: usize, world: Point3) -> Result<()> {
        let mut session = self.gem_placement.clone().filter(|s| s.tool == GemPlacementTool::Profile && s.profile_editing)
            .ok_or(Error::Missing("profile edit mode"))?;
        session.check_source(self)?;
        let curve = &session.guide_curves.first().ok_or(Error::Missing("profile curve"))?.1;
        let grips = lamynus_core::curve_ops::curve_grips(curve, 1e-9, self.coordinator.limits())?;
        if index % 2 != 0 || index >= grips.edit_points.len() { return Err(Error::Invalid("profile edit point")); }
        let local = lamynus_core::top11::inverse_affine(session.profile_frame()?)?.point(world)?;
        if local[2].abs() > self.document().effective_tolerance()?.absolute_mm {
            return Err(Error::Invalid("profile point must lie in its plane"));
        }
        session.profile_edit_points.insert(index, [local[0], local[1], 0.]);
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    /// Align all four cameras with the selected gem's local frame without editing the document.
    pub fn gem_guides_view_gem(&mut self) -> Result<()> {
        use lamynus_scene::{camera::Camera, workspace::ViewId};
        let session = self.gem_placement.as_ref().filter(|s| s.tool == GemPlacementTool::Guides)
            .ok_or(Error::Missing("gem guides"))?;
        let [(stamp, spec, placement)] = session.guide_sources.as_slice() else {
            return Err(Error::Invalid("Gem View requires exactly one gem"));
        };
        self.document().resolve(stamp)?;
        let center = placement.point([0.; 3])?;
        let column = |index: usize| -> Result<([f64; 3], f64)> {
            let v = [placement.0[0][index], placement.0[1][index], placement.0[2][index]];
            let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            if !n.is_finite() || n < 1e-12 { return Err(Error::Invalid("gem view frame")); }
            Ok((v.map(|x| x / n), n))
        };
        let (x, sx) = column(0)?;
        let (y, sy) = column(1)?;
        let (z, sz) = column(2)?;
        let size = (spec.length_mm * sx).max(spec.width_mm * sy).max(spec.depth_mm() * sz).max(0.1);
        let distance = size * 4.;
        let eye = |direction: [f64; 3]| std::array::from_fn(|i| center[i] + direction[i] * distance);
        let diagonal = std::array::from_fn(|i| (x[i] - y[i] + z[i]) / 3_f64.sqrt());
        let mut cameras = std::collections::BTreeMap::new();
        for (id, direction, up) in [(ViewId::LookingDown, z, y), (ViewId::ThroughFinger, y.map(|v| -v), z),
            (ViewId::SideView, x, z), (ViewId::Perspective, diagonal, z)] {
            let mut camera = if id == ViewId::Perspective {
                Camera::perspective(eye(direction), center, up, 35_f64.to_radians())?
            } else { Camera::orthographic(eye(direction), center, up, size * 2.5)? };
            let old = self.workspace.views.get(&id).ok_or(Error::Missing("gem view viewport"))?;
            camera.revision = old.camera.revision.checked_add(1).ok_or(Error::Overflow("camera revision"))?;
            cameras.insert(id, camera);
        }
        let saved = self.workspace.views.iter().map(|(id, view)| (*id, view.camera.clone())).collect();
        let session = self.gem_placement.as_mut().expect("gem guides session");
        if session.guide_saved_cameras.is_none() { session.guide_saved_cameras = Some(saved); }
        for (id, camera) in cameras { self.workspace.views.get_mut(&id).expect("validated viewport").camera = camera; }
        Ok(())
    }

    /// Restore the four default viewport cameras after Gem View.
    pub fn gem_guides_view_reset(&mut self) -> Result<()> {
        let session = self.gem_placement.as_ref().filter(|s| s.tool == GemPlacementTool::Guides)
            .ok_or(Error::Missing("gem guides"))?;
        let saved = session.guide_saved_cameras.as_ref().ok_or(Error::Missing("Gem View"))?;
        let mut restored = std::collections::BTreeMap::new();
        for id in saved.keys() {
            let current = self.workspace.views.get(id).ok_or(Error::Missing("gem view viewport"))?;
            let mut camera = lamynus_scene::workspace::Workspace::default_camera(*id);
            camera.revision = current.camera.revision.checked_add(1).ok_or(Error::Overflow("camera revision"))?;
            restored.insert(*id, camera);
        }
        for (id, camera) in restored { self.workspace.views.get_mut(&id).expect("validated viewport").camera = camera; }
        self.gem_placement.as_mut().expect("gem guides session").guide_saved_cameras = None;
        Ok(())
    }

    pub(crate) fn gem_guide_record(&self, id: ObjectId) -> Option<GemRecord> {
        let entity = self.document().entities.get(&id)?;
        guide_gem_source(self, entity).ok()?.map(|(record, _)| record)
    }

    /// Current view-only guide flags for one occurrence in this document session.
    pub fn gem_guide_flags(&self, id: ObjectId) -> GemGuideFlags {
        let document = self.document();
        if self.gem_guide_overlay_owner != Some((document.id, document.owner_session)) { return GemGuideFlags::default(); }
        self.gem_guide_overlays.get(&id).copied().unwrap_or_default()
    }

    /// Visible guide overlays, resolved against the current source and layer permissions.
    pub fn gem_guide_overlays(&self) -> impl Iterator<Item = (GemRecord, Transform, GemGuideFlags)> + '_ {
        let document = self.document();
        let current = self.gem_guide_overlay_owner == Some((document.id, document.owner_session));
        self.gem_guide_overlays.iter().filter_map(move |(id, flags)| {
            if !current || self.gem_placement.as_ref().is_some_and(|session|
                session.tool == GemPlacementTool::Guides && session.guide_sources.iter().any(|(stamp, _, _)| stamp.object == *id)) {
                return None;
            }
            let entity = document.entities.get(id)?;
            if !document.permissions_for_entity(entity, false).ok()?.visible { return None; }
            let (record, placement) = guide_gem_source(self, entity).ok()??;
            Some((record, placement, *flags))
        })
    }

    /// The same host-owned recipe is used by menu, F6 and CMD even with Matrix enabled.
    pub(super) fn dispatch_shared_gem(&mut self, input: &str) -> Option<Result<()>> {
        let spelling = input.trim().trim_start_matches('_');
        let phrase = spelling.to_ascii_lowercase();
        let exact_feature = command_name(spelling);
        let input = match phrase.as_str() {
            "gem loader" => "BuilderGemLoader",
            "gem on curve" => ON_CURVE,
            "gem on surface" => ON_SURFACE,
            "gem follow" => FOLLOW,
            _ => input,
        };
        let mut tokens = input.split_whitespace();
        let command = tokens.next()?.trim_start_matches('_');
        if command.eq_ignore_ascii_case(EDIT_CURVE_ROW) {
            return Some(if tokens.next().is_some() { Err(Error::Invalid("edit curve row macro option")) } else { self.edit_curve_row() });
        }
        let tool = if let Some(feature) = exact_feature { Some(feature) } else { match command.to_ascii_lowercase().as_str() {
            "gem" | "gvloader" | "gemloader" | "loadgem" | "gvbuildergemloader"
            | "buildergemloader" | "lamynus-gem-001" => None,
            _ => Some(command_name(command)?),
        }};
        let tokens: Vec<_> = if exact_feature.is_some() { Vec::new() } else { tokens.collect() };
        Some((|| {
            if self.is_running() {
                return Err(Error::Busy);
            }
            if tool == Some(LINKS) && !tokens.is_empty() { return Err(Error::Invalid("gem links macro option")); }
            for (index, token) in tokens.iter().enumerate() {
                if ["enter", "apply", "cancel", "esc", "exit"].iter().any(|word| token.trim_start_matches('_').eq_ignore_ascii_case(word))
                    && index + 1 != tokens.len() {
                    return Err(Error::Invalid("gem macro command must be last"));
                }
            }
            match tool {
                Some(feature) => self.dispatch_gem_placement(feature)?,
                None => self.dispatch_gem(super::gem::LOADER)?,
            }
            // The Matrix F6 Information macro displays data only; it does not
            // request the default profile or other construction geometry.
            let info_only = tool == Some(GUIDES) && tokens.last().is_some_and(|token|
                token.trim_start_matches('_').eq_ignore_ascii_case("enter"))
                && tokens.iter().any(|token| token.trim_start_matches('_').to_ascii_lowercase().starts_with("information="))
                && !tokens.iter().any(|token| {
                    let key = token.trim_start_matches('_').split('=').next().unwrap_or("");
                    ["bezelprofile", "prongpoints", "horizontallines", "verticallines"].iter().any(|name| key.eq_ignore_ascii_case(name))
                });
            if info_only {
                if let Some(result) = self.gem_placement_text("BezelProfile=Off") { result?; }
            }
            for token in tokens {
                let token = token.trim_start_matches('_');
                let option = token.split_once('=').map_or_else(
                    || token.to_owned(),
                    |(key, value)| format!("{key}={}", value.trim_start_matches('_')),
                );
                let result = match tool {
                    Some(_) => self.gem_placement_text(&option),
                    None => self.gem_text(&option),
                };
                if let Err(error) = result.unwrap_or(Err(Error::Invalid("gem macro option"))) {
                    self.gem_placement_cancel();
                    self.gem_cancel();
                    return Err(error);
                }
            }
            self.invoked_feature = self.is_running().then(|| tool.unwrap_or(super::gem::LOADER).to_owned());
            Ok(())
        })())
    }

    fn edit_curve_row(&mut self) -> Result<()> {
        if self.is_running() { return Err(Error::Busy); }
        let selection = self.selected_ordered();
        let document = self.document();
        let mut recipes = selection.iter().filter_map(|id| document.entities.get(id).and_then(curve_row_recipe));
        let recipe = recipes.next().ok_or(Error::Missing("select a Gem on Curve row"))?;
        if recipes.any(|item| item.id != recipe.id) {
            return Err(Error::Invalid("select stones from one curve row"));
        }
        let entity = document.entities.get(&recipe.source).ok_or(Error::Missing("gem curve source"))?;
        let Geometry::Curve(curve) = &entity.geometry else { return Err(Error::Invalid("gem curve source")); };
        let curve = bake_curve(curve, entity.placement, self.coordinator.limits())?;
        let mut session = GemPlacementSession::open(GemPlacementTool::OnCurve, self)?;
        session.curves = vec![(recipe.source, curve)];
        session.edit_row = Some(recipe.id);
        (session.row_rolls, session.row_stamps) = curve_row_rolls(self, recipe.id)?;
        session.curve_row = recipe.options;
        session.spec = recipe.spec;
        session.end_spec = recipe.end_spec;
        session.material = recipe.material;
        session.params.z_offset_mm = recipe.z_offset;
        session.params.rotation_deg = recipe.roll;
        if !session.curve_row.object_sources.is_empty() {
            let (_, width) = object_pattern_sources(self, &session.curve_row.object_sources, recipe.source)?;
            session.curve_row.object_width = width;
        }
        session.update_source_stamp(self)?;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        self.events.emit(crate::command_events::EventKind::Started, EDIT_CURVE_ROW, "Edit Gem on Curve", None);
        Ok(())
    }

    /// Open a placement tool. The caller has already checked `availability`; this method does
    /// the selection and preview work.
    pub fn dispatch_gem_placement(&mut self, feature: &str) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let feature = command_name(feature).unwrap_or(feature);
        if feature == LINKS {
            return self.dispatch_gem_edits(LINKS);
        }
        let tool = match feature {
            ON_CURVE => GemPlacementTool::OnCurve,
            ON_CURVE_ADVANCED => GemPlacementTool::OnCurveAdvanced,
            COUNT_ON_CURVE => GemPlacementTool::CountOnCurve,
            LIST_ON_CURVE => GemPlacementTool::ListOnCurve,
            ON_CURVE_MULTI => GemPlacementTool::OnCurveMulti,
            ON_SURFACE => GemPlacementTool::OnSurface,
            FOLLOW => GemPlacementTool::Follow,
            REFRESH_LINKS => GemPlacementTool::RefreshLinks,
            FLOW => GemPlacementTool::Flow,
            SPLOP => GemPlacementTool::Splop,
            PROFILE => GemPlacementTool::Profile,
            GUIDES => GemPlacementTool::Guides,
            _ => return Err(Error::Unsupported("gem placement command")),
        };
        let session = GemPlacementSession::open(tool, self)?;
        self.events.emit(
            crate::command_events::EventKind::Started,
            tool.command(),
            tool.title(),
            None,
        );
        self.gem_placement = Some(session);
        Ok(())
    }

    pub fn gem_surface_set_gem(&mut self, spec: GemSpec, material: String) {
        if let Some(session) = self.gem_placement.as_mut() {
            session.spec = spec;
            session.material = material;
            session.surface_hover = None;
        }
    }

    pub fn gem_list_set_specs(&mut self, specs: Vec<GemSpec>) -> Result<()> {
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem placement session"))?;
        if session.tool != GemPlacementTool::ListOnCurve {
            return Err(Error::Invalid("gem list session"));
        }
        session.check_source(self)?;
        session.list_specs = specs;
        session.diameters.clear();
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    /// Change a count or advanced builder's gemstone while retaining start/end diameters.
    pub fn gem_count_set_shape(&mut self, spec: GemSpec) -> Result<()> {
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem placement session"))?;
        if !matches!(session.tool, GemPlacementTool::CountOnCurve | GemPlacementTool::OnCurveAdvanced) {
            return Err(Error::Invalid("gem count or advanced session"));
        }
        session.check_source(self)?;
        spec.validate()?;
        let start = scale_gem_spec(&spec, session.spec.length_mm / spec.length_mm)?;
        session.end_spec = session.end_spec.as_ref().map(|end|
            scale_gem_spec(&start, end.length_mm / start.length_mm)).transpose()?;
        session.spec = start;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    pub fn gem_list_add_selected(&mut self) -> Result<()> {
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem placement session"))?;
        if session.tool != GemPlacementTool::ListOnCurve {
            return Err(Error::Invalid("gem list session"));
        }
        let mut specs = session.list_specs.clone();
        let old_len = specs.len();
        for id in self.selected_ordered() {
            if let Some(entity) = self.document().entities.get(&id)
                && super::gem::entity_record(self.document(), entity).is_some()
            {
                specs.push(list_gem_spec(self, entity)?);
            }
        }
        if specs.len() == old_len {
            return self.request_gem_builder_pick(GemBuilderPick::ListGem);
        }
        self.gem_list_set_specs(specs)
    }

    fn finish_gem_list_selection(&mut self) -> Result<()> {
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem list session"))?;
        if session.list_pending.is_empty() { return Err(Error::Missing("select gems to add")); }
        let mut specs = session.list_specs.clone();
        for stamp in &session.list_pending {
            let source = self.document().resolve(stamp)?;
            specs.push(list_gem_spec(self, source)?);
        }
        self.gem_list_set_specs(specs)?;
        self.cancel_gem_builder_pick();
        Ok(())
    }

    pub(crate) fn gem_builder_pick(&self) -> Option<GemBuilderPick> {
        let session = self.gem_placement.as_ref()?;
        session.builder_pick.or_else(|| match self.gem_placement_needs_target() {
            Some(GemPlacementTool::OnCurveMulti) if session.curves.is_empty() => Some(GemBuilderPick::MultiPrimary),
            Some(GemPlacementTool::OnCurveMulti) => Some(GemBuilderPick::MultiSecondary),
            Some(GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => Some(GemBuilderPick::RowCurve),
            Some(GemPlacementTool::OnSurface) => Some(GemBuilderPick::Surface),
            Some(GemPlacementTool::Profile | GemPlacementTool::Guides) => Some(GemBuilderPick::GuideGem),
            Some(GemPlacementTool::Follow) => Some(GemBuilderPick::FollowGem),
            Some(GemPlacementTool::Splop) if session.splop_sources.is_empty() => Some(GemBuilderPick::SplopGem),
            Some(GemPlacementTool::Splop) => Some(GemBuilderPick::SplopSurface),
            _ => None,
        })
    }

    pub(crate) fn request_gem_builder_pick(&mut self, pick: GemBuilderPick) -> Result<()> {
        let session = self.gem_placement.as_mut().ok_or(Error::Missing("gem placement builder"))?;
        let compatible = match (session.tool, pick) {
            (GemPlacementTool::OnCurve, GemBuilderPick::RowCurve) => session.edit_row.is_none(),
            (GemPlacementTool::OnCurveAdvanced, GemBuilderPick::RowCurve) => true,
            (GemPlacementTool::OnCurveMulti, GemBuilderPick::MultiPrimary | GemBuilderPick::MultiSecondary) => true,
            (GemPlacementTool::OnCurveMulti, GemBuilderPick::CuletPoint | GemBuilderPick::CuletCurve | GemBuilderPick::CuletSurface) => true,
            (GemPlacementTool::OnCurveAdvanced, GemBuilderPick::CuletPoint | GemBuilderPick::CuletCurve | GemBuilderPick::CuletSurface) => true,
            (GemPlacementTool::ListOnCurve, GemBuilderPick::RowCurve) => true,
            (GemPlacementTool::CountOnCurve, GemBuilderPick::RowCurve) => true,
            (GemPlacementTool::CountOnCurve, GemBuilderPick::CuletPoint) => true,
            (GemPlacementTool::CountOnCurve, GemBuilderPick::CuletCurve) => true,
            (GemPlacementTool::CountOnCurve, GemBuilderPick::CuletSurface) => true,
            (GemPlacementTool::ListOnCurve, GemBuilderPick::CuletPoint | GemBuilderPick::CuletCurve | GemBuilderPick::CuletSurface) => true,
            (GemPlacementTool::ListOnCurve, GemBuilderPick::ListGem) => true,
            (GemPlacementTool::Profile | GemPlacementTool::Guides, GemBuilderPick::GuideGem) => true,
            (GemPlacementTool::Profile, GemBuilderPick::ProfileRail) => !session.guide_curves.is_empty(),
            (GemPlacementTool::Follow, GemBuilderPick::FollowGem) => true,
            (GemPlacementTool::Flow, GemBuilderPick::FlowLine | GemBuilderPick::FlowPlane) => !session.flow_free_sources.is_empty(),
            (GemPlacementTool::Flow, GemBuilderPick::FlowGem | GemBuilderPick::FlowBase | GemBuilderPick::FlowTarget) => true,
            (GemPlacementTool::Splop, GemBuilderPick::SplopGem | GemBuilderPick::SplopSurface) => true,
            (GemPlacementTool::Splop, GemBuilderPick::SplopCenter) => session.splop_sources.len() == 1,
            (GemPlacementTool::OnCurve, GemBuilderPick::CuletGuide | GemBuilderPick::Gem) => true,
            (GemPlacementTool::OnCurve, GemBuilderPick::PatternObject) => true,
            (GemPlacementTool::OnSurface, GemBuilderPick::Surface) => session.surface_stations.is_empty(),
            (GemPlacementTool::OnSurface, GemBuilderPick::SurfaceGuide | GemBuilderPick::Gem |
                GemBuilderPick::ReferenceGem) => session.surface_source_id().is_some(),
            _ => false,
        };
        if !compatible {
            return Err(Error::Invalid("gem builder pick at this step"));
        }
        session.list_pending.clear();
        session.flow_start = None;
        session.builder_pick = Some(pick);
        session.surface_hover = None;
        Ok(())
    }

    pub(crate) fn cancel_gem_builder_pick(&mut self) {
        if let Some(session) = self.gem_placement.as_mut() {
            session.list_pending.clear();
            session.flow_start = None;
            session.builder_pick = None;
        }
    }

    pub fn gem_placement_needs_target(&self) -> Option<GemPlacementTool> {
        let session = self.gem_placement.as_ref()?;
        match session.tool {
            GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve if session.curves.is_empty() => Some(session.tool),
            GemPlacementTool::OnCurveMulti if session.curves.len() < 2 => Some(session.tool),
            GemPlacementTool::OnSurface if session.surface_source_id().is_none() => Some(session.tool),
            GemPlacementTool::Follow if session.follow_sources.len() < 2 => Some(session.tool),
            GemPlacementTool::Splop if session.splop_sources.is_empty() || session.surface_source_id().is_none() => Some(session.tool),
            GemPlacementTool::Profile | GemPlacementTool::Guides if session.guide_sources.is_empty() => Some(session.tool),
            _ => None,
        }
    }

    pub fn gem_placement_pick_target(&mut self, id: ObjectId) -> Result<()> {
        let pick = self.gem_builder_pick().ok_or(Error::Invalid("gem placement already has a target"))?;
        let document = self.document();
        let entity = document.entities.get(&id).ok_or(Error::Missing("gem target"))?;
        if !pick.accepts(document, entity) {
            return Err(Error::Invalid("object does not match the gem builder input"));
        }
        let limits = self.coordinator.limits();
        let mut session = self.gem_placement.clone().expect("active gem command");
        session.check_source(self)?;
        if pick == GemBuilderPick::ProfileRail {
            return self.gem_profile_place_on_rail(id, &session);
        }
        match pick {
            GemBuilderPick::MultiPrimary | GemBuilderPick::MultiSecondary => {
                let Geometry::Curve(curve) = &entity.geometry else { unreachable!() };
                if session.curves.iter().any(|(existing, _)| *existing == id) {
                    return Err(Error::Invalid("curve is already in the multi row"));
                }
                let source = (id, bake_curve(curve, entity.placement, limits)?);
                if pick == GemBuilderPick::MultiPrimary {
                    if session.curves.is_empty() { session.curves.push(source); }
                    else { session.curves[0] = source; }
                } else {
                    if session.curves.is_empty() { return Err(Error::Missing("select a primary curve first")); }
                    session.curves.push(source);
                }
            }
            GemBuilderPick::RowCurve | GemBuilderPick::SurfaceGuide => {
                let Geometry::Curve(curve) = &entity.geometry else { unreachable!() };
                session.curves = vec![(id, bake_curve(curve, entity.placement, limits)?)];
                if pick == GemBuilderPick::SurfaceGuide {
                    session.surface_curve = true;
                }
            }
            GemBuilderPick::Surface => {
                let Geometry::Surface(surface) = &entity.geometry else { return Err(Error::Invalid("select a specific B-rep face in the viewport")); };
                count_surface_guide_trim(entity, limits)?;
                session.surface = Some((id, bake_surface(surface, entity.placement, limits)?));
                session.surface_brep_face = None;
            }
            GemBuilderPick::SplopSurface => {
                let Geometry::Surface(surface) = &entity.geometry else { return Err(Error::Invalid("select a specific B-rep face in the viewport")); };
                count_surface_guide_trim(entity, limits)?;
                session.surface = Some((id, bake_surface(surface, entity.placement, limits)?));
                session.surface_brep_face = None;
                session.splop_points.clear();
            }
            GemBuilderPick::CuletGuide | GemBuilderPick::CuletPoint | GemBuilderPick::CuletCurve | GemBuilderPick::CuletSurface => {
                if session.curves.iter().any(|(source, _)| *source == id) {
                    return Err(Error::Invalid("choose a guide different from the row curve"));
                }
                session.curve_row.guide = Some(id);
                session.curve_row.toward_origin = false;
                session.count_toward_origin = false;
                session.count_toward_y_axis = false;
            }
            GemBuilderPick::Gem => {
                let record = super::gem::entity_record(document, entity).ok_or(Error::Missing("gem pattern"))?;
                session.spec = record.spec;
                session.material = record.material;
                session.curve_row.sphere = false;
                session.curve_row.object_sources.clear();
                session.curve_row.object_prong_anchor = None;
                session.curve_row.object_prong_path.clear();
            }
            GemBuilderPick::PatternObject => set_object_pattern(&mut session, self, vec![id])?,
            GemBuilderPick::ListGem => {
                if let Some(index) = session.list_pending.iter().position(|stamp| stamp.object == id) {
                    session.list_pending.remove(index);
                } else {
                    session.list_pending.push(document.stamp(id)?);
                }
                self.gem_placement = Some(session);
                return Ok(());
            }
            GemBuilderPick::GuideGem => {
                let (record, placement) = guide_gem_source(self, entity)?.ok_or(Error::Missing("gem profile source"))?;
                let source = (document.stamp(id)?, record.spec, placement);
                if session.tool == GemPlacementTool::Profile {
                    session.guide_sources.clear();
                    session.profile_size = [source.1.length_mm, source.1.width_mm];
                    session.profile_edit_points.clear();
                }
                if !session.guide_sources.iter().any(|(stamp, _, _)| stamp.object == id) {
                    session.guide_sources.push(source);
                }
                if session.tool == GemPlacementTool::Guides { session.sync_guide_controls(self); }
            }
            GemBuilderPick::ReferenceGem => {
                guide_gem_source(self, entity)?.ok_or(Error::Missing("gem reference source"))?;
                if !session.surface_guides.contains(&id) {
                    session.surface_guides.push(id);
                }
            }
            GemBuilderPick::FollowGem => {
                if let Some(index) = session.follow_sources.iter().position(|(stamp, _, _)| stamp.object == id) {
                    session.follow_sources.remove(index);
                } else {
                    if session.follow_sources.len() as u64 >= limits.max_outputs { return Err(Error::Budget("gem follow selection")); }
                    let record = super::gem::entity_record(document, entity).ok_or(Error::Missing("gem follow input"))?;
                    session.follow_sources.push((document.stamp(id)?, record.spec, entity.placement));
                }
            }
            GemBuilderPick::FlowGem => {
                if let Some(index) = session.gems.iter().position(|gem| gem.id == id) {
                    session.gems.remove(index);
                } else if let Some(index) = session.flow_free_sources.iter().position(|(stamp, _, _)| stamp.object == id) {
                    session.flow_free_sources.remove(index);
                } else {
                    if session.flow_source_count() as u64 >= limits.max_outputs { return Err(Error::Budget("gem flow selection")); }
                    let record = gem_record(entity).ok_or(Error::Missing("gem flow input"))?;
                    if let Some(extension) = entity.extension(GEM_PLACEMENT_EXTENSION_SLOT) {
                        let link = PlacementLink::from_extension(extension)?;
                        session.gems.push(GemTarget { id, record, link });
                    } else {
                        session.flow_free_sources.push((document.stamp(id)?, record.spec, entity.placement));
                    }
                }
            }
            GemBuilderPick::FlowBase => match &entity.geometry {
                Geometry::Curve(curve) => { session.flow_base_curve = Some((Some(id), bake_curve(curve, entity.placement, limits)?)); session.flow_base_surface = None; }
                Geometry::Surface(surface) => { session.flow_base_surface = Some((Some(id), bake_surface(surface, entity.placement, limits)?)); session.flow_base_curve = None; }
                _ => unreachable!(),
            },
            GemBuilderPick::FlowTarget => {
                match &entity.geometry {
                    Geometry::Curve(curve) => {
                        session.target = Some((id, bake_curve(curve, entity.placement, limits)?));
                        session.target_surface = None;
                    }
                    Geometry::Surface(surface) => {
                        session.target_surface = Some((id, bake_surface(surface, entity.placement, limits)?));
                        session.target = None;
                    }
                    _ => unreachable!(),
                }
            }
            GemBuilderPick::SplopGem => {
                if session.splop_sources.iter().any(|source| source.stamp.object == id) {
                    return Err(Error::Invalid("gem already selected for splop"));
                }
                let mut record = super::gem::entity_record(document, entity).ok_or(Error::Missing("gem splop input"))?;
                if gem_record(entity).is_none() { record.gem_id = GemId(id); }
                let link = entity.extensions.get(GEM_PLACEMENT_EXTENSION_SLOT)
                    .and_then(|extension| PlacementLink::from_extension(extension).ok());
                if session.splop_sources.is_empty() {
                    let placement = guide_gem_placement(document, entity)?;
                    session.splop.x_hint = [placement.0[0][0], placement.0[1][0], placement.0[2][0]];
                    let radius = record.spec.length_mm.max(record.spec.width_mm).max(record.spec.depth_mm()) * 0.5;
                    session.splop_radii = [radius, radius];
                }
                session.splop_sources.push(SplopTarget { stamp: document.stamp(id)?, record, link });
            }
            GemBuilderPick::SplopCenter => return Err(Error::Invalid("pick a sphere center point")),
            GemBuilderPick::ProfileRail | GemBuilderPick::FlowLine | GemBuilderPick::FlowPlane => unreachable!(),
        }
        session.builder_pick = if matches!(pick, GemBuilderPick::FollowGem | GemBuilderPick::FlowGem) { Some(pick) }
            else if pick == GemBuilderPick::FlowBase && session.target.is_none() && session.target_surface.is_none() { Some(GemBuilderPick::FlowTarget) }
            else { None };
        session.update_source_stamp(self)?;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    pub(crate) fn gem_flow_base_point(&mut self, point: Point3, plane: lamynus_scene::camera::CPlane, shift: bool) -> Result<()> {
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem flow session"))?;
        session.check_source(self)?;
        let Some(pick @ (GemBuilderPick::FlowLine | GemBuilderPick::FlowPlane)) = session.builder_pick else {
            return Err(Error::Invalid("Gem Flow base pick"));
        };
        let Some(start) = session.flow_start else {
            session.flow_start = Some(plane.with_origin(point)?);
            self.gem_placement = Some(session);
            return Ok(());
        };
        let (dx, dy) = flow_base_dimensions(start, point, pick == GemBuilderPick::FlowLine && (shift || self.ortho()));
        let tolerance = self.document().effective_tolerance()?.absolute_mm;
        if pick == GemBuilderPick::FlowLine {
            if dx.hypot(dy) <= tolerance { return Err(Error::Invalid("base line length")); }
            let end = start.point([dx, dy, 0.])?;
            session.flow_base_curve = Some((None, Curve::Line { start: start.origin, end, domain: [0., 1.] }));
            session.flow_base_surface = None;
            session.target_surface = None;
        } else {
            if dx.abs().min(dy.abs()) <= tolerance { return Err(Error::Invalid("base plane dimensions")); }
            let origin = start.point([dx.min(0.), dy.min(0.), 0.])?;
            let base = lamynus_core::surface_kernel::plane(origin, start.x, start.y, dx.abs(), dy.abs(), self.coordinator.limits())?;
            session.flow_base_surface = Some((None, base));
            session.flow_base_curve = None;
            session.target = None;
        }
        session.flow_start = None;
        session.flow_plane = false;
        session.flow_line = false;
        session.builder_pick = (session.target.is_none() && session.target_surface.is_none()).then_some(GemBuilderPick::FlowTarget);
        session.update_source_stamp(self)?;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    pub fn gem_splop_reference_center(&mut self, point: Point3) -> Result<()> {
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem splop command"))?;
        if session.tool != GemPlacementTool::Splop || session.builder_pick != Some(GemBuilderPick::SplopCenter)
            || session.splop_sources.len() != 1 {
            return Err(Error::Invalid("gem splop reference center at this step"));
        }
        session.check_source(self)?;
        let source = self.document().resolve(&session.splop_sources[0].stamp)?;
        let placement = guide_gem_placement(self.document(), source)?;
        session.splop_center_offset = lamynus_core::top11::inverse_affine(placement)?.point(point)?;
        session.builder_pick = None;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    /// Bind one displayed B-rep face only after its source witness and ray
    /// have both been verified. The source stamp guards the complete session.
    #[cfg(feature = "occt-brep")]
    pub fn gem_placement_pick_brep_face(&mut self, id: ObjectId, face: uuid::Uuid,
        witness: ([Point3; 3], f64), ray: lamynus_scene::camera::Ray) -> Result<()> {
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem placement builder"))?;
        let valid_surface = session.tool == GemPlacementTool::OnSurface && session.surface_stations.is_empty()
            && self.gem_builder_pick() == Some(GemBuilderPick::Surface);
        let valid_splop = session.tool == GemPlacementTool::Splop
            && self.gem_builder_pick() == Some(GemBuilderPick::SplopSurface);
        if !valid_surface && !valid_splop {
            return Err(Error::Invalid("gem surface face pick at this step"));
        }
        session.check_source(self)?;
        let entity = self.document().entities.get(&id).ok_or(Error::Missing("gem surface B-rep"))?;
        let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Invalid("gem surface B-rep")); };
        let tolerance = self.document().effective_tolerance()?.absolute_mm;
        let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
        lamynus_kernel::measurement::try_brep_face_ray_frame(brep, face, entity.placement, ray.origin, ray.direction,
            tolerance, Some(witness), self.coordinator.limits())
            .map_err(|error| Error::Io(format!("gem surface source face: {error}")))?
            .ok_or(Error::Missing("ray misses selected B-rep face"))?;
        let mut session = self.gem_placement.clone().expect("active gem placement");
        session.surface = None;
        session.surface_brep_face = Some((id, face, witness));
        session.splop_points.clear();
        session.grid = 0;
        session.builder_pick = None;
        session.update_source_stamp(self)?;
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    pub fn gem_surface_hover(&mut self, ray: Option<lamynus_scene::camera::Ray>, snap: Option<Point3>) {
        let Some(session) = self.gem_placement.as_ref() else { return; };
        if let Some(ray) = ray && session.surface_hover.as_ref()
            .is_some_and(|(current_ray, current_snap, station)| station.is_some() && *current_ray == ray && *current_snap == snap)
            && session.check_source(self).is_ok()
        {
            return;
        }
        let hover = ray.map(|ray| (ray, snap, self.gem_surface_station(ray, snap).ok()));
        if let Some(session) = self.gem_placement.as_mut() {
            session.surface_hover = hover;
        }
    }

    pub fn gem_surface_manual(&self) -> bool {
        self.gem_placement.as_ref().is_some_and(|session|
            session.tool == GemPlacementTool::OnSurface && session.surface_source_id().is_some()
                && session.builder_pick.is_none() && session.grid == 0)
    }

    pub fn gem_splop_manual(&self) -> bool {
        self.gem_placement.as_ref().is_some_and(|session|
            session.tool == GemPlacementTool::Splop && session.surface_source_id().is_some()
                && session.splop_sources.len() == 1 && session.builder_pick.is_none())
    }

    #[cfg(not(feature = "occt-brep"))]
    fn gem_splop_station(&self, _: lamynus_scene::camera::Ray) -> Result<GemStation> {
        Err(Error::Unsupported("splop surface picking requires OCCT"))
    }

    #[cfg(feature = "occt-brep")]
    fn gem_splop_station(&self, ray: lamynus_scene::camera::Ray) -> Result<GemStation> {
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem splop command"))?;
        if !self.gem_splop_manual() { return Err(Error::Invalid("gem splop point at this step")); }
        session.check_source(self)?;
        let spec = scale_gem_spec(&session.splop_sources[0].record.spec, session.splop_radii[1] / session.splop_radii[0])?;
        if let Some((id, face, witness)) = session.surface_brep_face {
            let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem splop B-rep"))?;
            let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Stale("gem splop B-rep")); };
            let tolerance = self.document().effective_tolerance()?.absolute_mm;
            let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
            let frame = lamynus_kernel::measurement::try_brep_face_ray_frame(brep, face, entity.placement,
                ray.origin, ray.direction, tolerance, Some(witness), self.coordinator.limits())
                .map_err(|error| Error::Io(format!("gem splop B-rep ray: {error}")))?
                .ok_or(Error::Missing("point on the selected B-rep face"))?;
            return lamynus_core::gem_placement::station_on_surface_frame(frame.point, session.splop.x_hint, frame.normal,
                frame.uv, &spec, session.splop.z_offset_mm,
                session.splop.rotation_deg, false);
        }
        let (id, surface) = session.surface.as_ref().ok_or(Error::Missing("gem splop surface"))?;
        let entity = self.document().entities.get(id).ok_or(Error::Stale("gem splop surface"))?;
        let limits = self.coordinator.limits();
        let tolerance = self.document().effective_tolerance()?.absolute_mm;
        let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
        let trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, limits)?;
        let mut hits = lamynus_kernel::measurement::surface_ray_hits_uv(&entity.geometry, entity.placement,
            ray.origin, ray.direction, tolerance, limits).map_err(|_| Error::Invalid("gem splop surface ray"))?;
        hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        for hit in hits {
            if let Some(trim) = &trim && lamynus_core::rhino_semantics::classify_trim_uv(trim, hit.uv)? != Some(true) { continue; }
            return splop_nurbs_station(self, *id, surface, hit.point, &spec, &session.splop);
        }
        Err(Error::Missing("point on the selected surface"))
    }

    pub fn gem_splop_hover(&mut self, ray: Option<lamynus_scene::camera::Ray>) {
        if let Some(ray) = ray && let Some(session) = self.gem_placement.as_ref()
            && session.surface_hover.as_ref().is_some_and(|(old, _, station)| *old == ray && station.is_some())
            && session.check_source(self).is_ok() { return; }
        let (hover, mesh) = match ray {
            Some(ray) => {
            let result = self.gem_splop_station(ray).and_then(|mut station| {
                let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem splop command"))?;
                let factor = session.splop_radii[1] / session.splop_radii[0];
                offset_surface_frame(&mut station, session.splop_center_offset.map(|value| -value * factor))?;
                let mesh = if session.splop_rigid { None } else {
                    Some(splop_morphed_mesh(session, self, &station, session.splop_sources[0].stamp.object)?)
                };
                Ok((station, mesh))
            });
            match result {
                Ok((station, mesh)) => (Some((ray, None, Some(station))), mesh),
                Err(_) => (Some((ray, None, None)), None),
            }
            }
            None => (None, None),
        };
        if let Some(session) = self.gem_placement.as_mut() {
            session.surface_hover = hover;
            session.splop_hover_mesh = mesh;
        }
    }

    pub fn gem_splop_click(&mut self, ray: lamynus_scene::camera::Ray) -> Result<()> {
        let station = self.gem_splop_station(ray)?;
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem splop command"))?;
        if !session.splop_copy { session.splop_points.clear(); }
        if session.splop_points.len() as u64 >= self.coordinator.limits().max_outputs {
            return Err(Error::Budget("gem splop placements"));
        }
        session.splop_points.push(std::array::from_fn(|i| station.point[i] - station.axis[i] * station.z_offset_mm));
        session.recompute(self)?;
        self.gem_placement = Some(session);
        Ok(())
    }

    pub fn gem_surface_click(&mut self, ray: lamynus_scene::camera::Ray, snap: Option<Point3>) -> Result<()> {
        let station = self.gem_surface_station(ray, snap)?;
        let limit = self.coordinator.limits().max_outputs;
        let session = self.gem_placement.as_mut().expect("active gem placement");
        if session.surface_stations.len() as u64 >= limit {
            return Err(Error::Budget("gem surface placement"));
        }
        session.surface_stations.push(station);
        session.surface_materials.push(session.material.clone());
        if !session.surface_copy && let Err(error) = self.gem_placement_apply() {
            if let Some(session) = self.gem_placement.as_mut() {
                session.surface_stations.pop();
                session.surface_materials.pop();
            }
            return Err(error);
        }
        Ok(())
    }

    #[cfg(not(feature = "occt-brep"))]
    fn gem_surface_station(&self, _: lamynus_scene::camera::Ray, _: Option<Point3>) -> Result<GemStation> {
        Err(Error::Unsupported("surface ray placement requires OCCT"))
    }

    #[cfg(feature = "occt-brep")]
    fn gem_surface_station(&self, ray: lamynus_scene::camera::Ray, snap: Option<Point3>) -> Result<GemStation> {
        use lamynus_core::curve_surface_ops::{closest_point_on_curve, closest_point_on_surface};
        use lamynus_core::rhino_semantics::{classify_trim_uv, trimmed_surface_of};

        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem surface command"))?;
        session.check_source(self)?;
        if let Some((id, face, witness)) = session.surface_brep_face {
            let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem surface B-rep"))?;
            let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Stale("gem surface B-rep")); };
            let tolerance = self.document().effective_tolerance()?.absolute_mm;
            let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
            let mut frame = lamynus_kernel::measurement::try_brep_face_ray_frame(brep, face, entity.placement, ray.origin,
                ray.direction, tolerance, Some(witness), self.coordinator.limits())
                .map_err(|error| Error::Io(format!("gem surface source face: {error}")))?
                .ok_or(Error::Missing("ray misses selected B-rep face"))?;
            let mut target = snap.filter(|_| session.surface_snap);
            if session.surface_curve {
                let (_, curve) = session.curves.first().ok_or(Error::Missing("select a guide curve with the surface"))?;
                target = Some(closest_point_on_curve(curve, target.unwrap_or(frame.point), self.coordinator.limits())?.1);
            }
            if let Some(target) = target {
                frame = lamynus_kernel::measurement::try_brep_face_point_frame(brep, face, entity.placement,
                    target, tolerance, witness, self.coordinator.limits())
                    .map_err(|error| Error::Io(format!("gem surface target frame: {error}")))?
                    .ok_or(Error::Invalid("snap or guide cannot be resolved on the selected face"))?;
            }
            return lamynus_core::gem_placement::station_on_surface_frame(frame.point, frame.u_tangent, frame.normal,
                frame.uv, &session.spec, session.surface_params.z_offset_mm, session.surface_params.rotation_deg,
                session.surface_flip);
        }
        let (id, surface) = session.surface.as_ref().ok_or(Error::Missing("gem surface"))?;
        let document = self.document();
        let entity = document.entities.get(id).ok_or(Error::Stale("gem surface"))?;
        let limits = self.coordinator.limits();
        let tolerance = document.effective_tolerance()?.absolute_mm;
        let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
        let trim = trimmed_surface_of(entity, limits)?;
        let inside = |uv| -> Result<bool> {
            Ok(match &trim {
                Some(trim) => classify_trim_uv(trim, uv)? == Some(true),
                None => true,
            })
        };
        let mut hits = lamynus_kernel::measurement::surface_ray_hits_uv(
            &entity.geometry, entity.placement, ray.origin, ray.direction, tolerance, limits,
        ).map_err(|_| Error::Invalid("gem surface ray"))?;
        hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        let mut source = None;
        for hit in hits {
            if inside(hit.uv)? {
                source = Some(hit);
                break;
            }
        }
        let hit = source.ok_or(Error::Missing("point on the selected face"))?;
        let mut uv = hit.uv;
        let mut target = snap.filter(|_| session.surface_snap);
        if session.surface_curve {
            let (_, curve) = session.curves.first().ok_or(Error::Missing("select a guide curve with the surface"))?;
            target = Some(closest_point_on_curve(curve, target.unwrap_or(hit.point), limits)?.1);
        }
        if let Some(target) = target {
            let projected = closest_point_on_surface(surface, target, limits)?;
            if projected.distance > tolerance || !inside(projected.parameters)? {
                return Err(Error::Invalid("snap or guide is off the selected face"));
            }
            uv = projected.parameters;
        }
        let reversed = trim.as_ref().is_some_and(|trim| trim.reversed);
        let flip_basis = reversed ^ session.surface_flip;
        let offset = session.surface_params.z_offset_mm * if reversed { -1.0 } else { 1.0 };
        let rotation = session.surface_params.rotation_deg * if flip_basis { -1.0 } else { 1.0 };
        let mut station = place_on_surface(surface, std::slice::from_ref(&session.spec),
            &SurfaceParams { uv: vec![uv], z_offset_mm: offset, rotation_deg: rotation },
            limits)?.stations.remove(0);
        if flip_basis {
            for row in &mut station.transform.0[..3] {
                row[1] = -row[1];
                row[2] = -row[2];
            }
            station.axis = station.axis.map(|component| -component);
        }
        station.z_offset_mm = session.surface_params.z_offset_mm;
        station.spin_deg = session.surface_params.rotation_deg;
        station.surface_flipped = session.surface_flip;
        Ok(station)
    }

    pub fn gem_placement_session(&self) -> Option<&GemPlacementSession> {
        self.gem_placement.as_ref()
    }

    /// Cancel: the session is dropped and the document was never touched.
    pub fn gem_placement_cancel(&mut self) -> bool {
        let Some(session) = self.gem_placement.take() else {
            return false;
        };
        if session.tool == GemPlacementTool::CountOnCurve {
            self.gem_count_settings = Some(GemCountSettings::capture(&session));
        }
        if session.tool == GemPlacementTool::ListOnCurve {
            self.gem_list_settings = Some(GemListSettings::capture(&session));
        }
        self.events.emit(
            crate::command_events::EventKind::Finished,
            session.tool.command(),
            "gem placement canceled",
            Some(crate::command_events::EventOutcome::Cancelled),
        );
        true
    }

    /// Command-line / Enter handling for an open placement tool. `None` means no tool is open.
    pub fn gem_placement_text(&mut self, text: &str) -> Option<Result<()>> {
        self.gem_placement.as_ref()?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if self.gem_placement.as_ref()?.tool == GemPlacementTool::Flow && matches!(lower.as_str(), "line" | "plane") {
            let pick = if lower == "line" { GemBuilderPick::FlowLine } else { GemBuilderPick::FlowPlane };
            return Some(self.request_gem_builder_pick(pick));
        }
        if self.gem_placement.as_ref()?.tool == GemPlacementTool::ListOnCurve {
            if self.gem_builder_pick() == Some(GemBuilderPick::ListGem) {
                if matches!(lower.as_str(), "back" | "esc" | "escape") {
                    self.cancel_gem_builder_pick();
                    return Some(Ok(()));
                }
                if matches!(lower.as_str(), "" | "enter" | "done") {
                    return Some(self.finish_gem_list_selection());
                }
            } else if lower == "addgemsfromselection" {
                return Some(self.gem_list_add_selected());
            }
        }
        if lower == "z" && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Follow) {
            return Some((|| {
                use lamynus_core::gem_placement::GemNorthAxis::*;
                let mut session = self.gem_placement.clone().expect("active gem follow");
                session.check_source(self)?;
                session.follow_axis = match session.follow_axis { XPositive => XNegative, XNegative => YPositive,
                    YPositive => YNegative, YNegative => XPositive };
                session.recompute(self)?;
                self.gem_placement = Some(session);
                Ok(())
            })());
        }
        if (trimmed.is_empty() || lower == "enter") && self.gem_placement.as_ref().is_some_and(|session|
            session.tool == GemPlacementTool::Follow && session.builder_pick == Some(GemBuilderPick::FollowGem)) {
            return Some((|| {
                let session = self.gem_placement.as_ref().expect("active gem follow");
                session.check_source(self)?;
                if session.follow_sources.len() < 2 { return Err(Error::Missing("select at least two gems")); }
                self.gem_placement.as_mut().expect("active gem follow").builder_pick = None;
                Ok(())
            })());
        }
        if (trimmed.is_empty() || lower == "enter") && self.gem_placement.as_ref().is_some_and(|session|
            session.tool == GemPlacementTool::Flow && session.builder_pick == Some(GemBuilderPick::FlowGem)) {
            return Some((|| {
                let session = self.gem_placement.as_ref().expect("active gem flow");
                session.check_source(self)?;
                if session.flow_source_count() == 0 { return Err(Error::Missing("select gems")); }
                let next = if !session.flow_free_sources.is_empty() && session.flow_base_curve.is_none() && session.flow_base_surface.is_none() { Some(GemBuilderPick::FlowBase) }
                    else if session.target.is_none() && session.target_surface.is_none() { Some(GemBuilderPick::FlowTarget) } else { None };
                self.gem_placement.as_mut().expect("active gem flow").builder_pick = next;
                Ok(())
            })());
        }
        if trimmed.is_empty() || lower == "apply" || lower == "enter" {
            return Some(self.gem_placement_apply());
        }
        if lower == "reset" && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::OnCurveMulti) {
            return Some((|| {
                let mut session = self.gem_placement.clone().expect("active gem placement");
                if session.builder_pick.is_some() { return Err(Error::Missing("complete the gem builder pick")); }
                for stamp in &session.multi_source_stamps { self.document().resolve(stamp)?; }
                session.spec = GemSpec::round(1.5, 1.5 * 0.65)?;
                session.material = DEFAULT_MATERIAL.to_owned();
                session.end_spec = None;
                session.params = CurveParams::spacing(INITIAL_SPACING_MM);
                session.curve_row = CurveRowOptions::default();
                session.curve_row.start = 20.0;
                session.curve_row.end = 80.0;
                session.curve_row.gap = 0.1;
                session.multi_pattern = MultiPattern::Hex;
                session.multi_row_spacing = 0.1;
                session.count_anchor = GemCurveAnchor::Girdle;
                session.count_toward_origin = false;
                session.count_toward_y_axis = true;
                session.count_flip = false;
                session.count_surface_pull = false;
                session.update_guide_stamp(self)?;
                session.recompute(self)?;
                self.gem_placement = Some(session);
                Ok(())
            })());
        }
        if matches!(lower.as_str(), "copy" | "reset") && self.gem_placement.as_ref().is_some_and(|s| matches!(s.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve)) {
            return Some((|| {
                let mut session = self.gem_placement.clone().expect("active gem placement");
                session.check_source(self)?;
                if session.builder_pick.is_some() { return Err(Error::Missing("complete the gem builder pick")); }
                if lower == "copy" {
                    if session.preview_count() == 0 { return Err(Error::Missing("gem placement preview")); }
                    apply(&session, self)?;
                    session.update_source_stamp(self)?;
                } else {
                    session.spec = GemSpec::round(2.0, 1.3)?;
                    session.material = DEFAULT_MATERIAL.to_owned();
                    session.end_spec = None;
                    session.params = CurveParams::spacing(INITIAL_SPACING_MM);
                    session.count = Some(5);
                    session.count_position = 50.0;
                    if session.tool == GemPlacementTool::ListOnCurve {
                        session.count = None;
                        session.list_position = 50.0;
                        session.list_specs.clear();
                        session.diameters.clear();
                    }
                    session.count_end_z = None;
                    session.count_start_y = 0.0;
                    session.count_end_y = None;
                    session.count_anchor = GemCurveAnchor::Girdle;
                    session.count_toward_origin = false;
                    session.count_toward_y_axis = true;
                    session.count_tilt_deg = 0.0;
                    session.count_surface_pull = false;
                    session.count_flip = false;
                    session.gap_mm = 0.2;
                    session.allowance_mm = 0.0;
                    session.list_reverse = false;
                    session.curve_row = CurveRowOptions::default();
                    if session.tool == GemPlacementTool::OnCurveAdvanced {
                        session.count = None;
                        session.curve_row.start = 20.0;
                        session.curve_row.end = 80.0;
                    }
                    session.update_guide_stamp(self)?;
                    session.recompute(self)?;
                }
                self.gem_placement = Some(session);
                Ok(())
            })());
        }
        if matches!(lower.as_str(), "edit" | "move") && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Profile) {
            let session = self.gem_placement.as_mut().expect("profile session");
            session.profile_editing = lower == "edit";
            return Some(Ok(()));
        }
        if lower == "add" && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Profile) {
            return Some(self.gem_profile_add());
        }
        if matches!(lower.as_str(), "selectrail" | "selectrailcurve")
            && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Profile) {
            return Some(self.request_gem_builder_pick(GemBuilderPick::ProfileRail));
        }
        if lower == "reset" && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Profile) {
            return Some((|| {
                let mut session = self.gem_placement.clone().expect("active gem placement");
                session.check_source(self)?;
                if let Some((_, spec, _)) = session.guide_sources.first() {
                    session.profile_size = [spec.length_mm, spec.width_mm];
                }
                session.profile_rotation = [0.0; 3];
                session.profile_offset = [0.0; 3];
                session.profile_editing = false;
                session.profile_edit_points.clear();
                session.recompute(self)?;
                self.gem_placement = Some(session);
                Ok(())
            })());
        }
        if matches!(lower.as_str(), "gobaltoggle" | "globaltoggle" | "guidesoff")
            && self
                .gem_placement
                .as_ref()
                .is_some_and(|s| s.tool == GemPlacementTool::Guides)
        {
            return Some((|| {
                let mut session = self.gem_placement.clone().expect("active gem placement");
                session.check_source(self)?;
                let any_on = session.guide_culet || session.guide_north || session.guide_information;
                let enable = lower != "guidesoff" && !any_on;
                session.guide_profile = false;
                session.guide_prong_points = false;
                session.guide_horizontal_lines = false;
                session.guide_vertical_lines = false;
                session.guide_culet = enable;
                session.guide_north = enable;
                session.guide_information = enable;
                session.guide_flag_changes = GuideFlagChanges {
                    culet: true,
                    north: true,
                    information: true,
                    axes: [false; 3],
                    weight: false,
                };
                session.recompute(self)?;
                self.gem_placement = Some(session);
                self.gem_placement_apply()
            })());
        }
        if lower == "reset" && self.gem_placement.as_ref().is_some_and(|s| s.tool == GemPlacementTool::Guides) {
            return Some((|| {
                let mut session = self.gem_placement.clone().expect("active gem placement");
                session.check_source(self)?;
                session.guide_profile = true;
                session.guide_culet = false;
                session.guide_north = false;
                session.guide_information = false;
                session.guide_info_axes = [true; 3];
                session.guide_info_weight = false;
                session.guide_flag_changes = GuideFlagChanges { culet: true, north: true, information: true, axes: [true; 3], weight: true };
                session.guide_prong_points = false;
                session.guide_horizontal_lines = false;
                session.guide_vertical_lines = false;
                session.guide_horizontal_length = 1.0;
                session.guide_vertical_length = 1.0;
                session.guide_scale_mode = false;
                session.guide_amount = 0.0;
                session.recompute(self)?;
                self.gem_placement = Some(session);
                Ok(())
            })());
        }
        if lower == "cancel" || lower == "esc" || lower == "exit" {
            self.gem_placement_cancel();
            return Some(Ok(()));
        }
        // Reset is visible as soon as Gem on Surface opens, before the
        // first target pick. Only the placement shortcuts require a face.
        let reset_surface = lower == "reset" && self.gem_placement.as_ref().is_some_and(|s|
            s.tool == GemPlacementTool::OnSurface && s.grid == 0);
        if reset_surface || (self.gem_surface_manual()
            && matches!(lower.as_str(), "start" | "undo" | "u" | "a" | "d" | "w" | "s" | "q" | "e"))
        {
            let session = self.gem_placement.as_mut().expect("active gem placement");
            session.surface_hover = None;
            match lower.as_str() {
                "start" => session.surface_hover = None,
                "reset" => {
                    session.surface_params = SurfaceParams::new(vec![[0.5, 0.5]]);
                    session.surface_spacing = 0.15;
                    session.surface_flip = false;
                    session.surface_copy = true;
                    session.surface_snap = false;
                    session.surface_curve = false;
                    session.surface_guides.clear();
                    session.guide_stamp = None;
                    session.surface_hover = None;
                }
                "u" | "undo" => { session.surface_stations.pop(); session.surface_materials.pop(); }
                "a" => session.surface_params.rotation_deg -= 5.0,
                "d" => session.surface_params.rotation_deg += 5.0,
                "w" => session.surface_params.z_offset_mm += 0.1,
                "s" => session.surface_params.z_offset_mm -= 0.1,
                "q" | "e" => {
                    return Some(scale_gem_spec(&session.spec, if lower == "q" { 0.95 } else { 1.05 })
                        .map(|spec| session.spec = spec));
                }
                _ => unreachable!(),
            }
            return Some(Ok(()));
        }
        Some(self.gem_placement_option(trimmed))
    }

    pub fn gem_placement_prompt(&self) -> Option<String> {
        let session = self.gem_placement.as_ref()?;
        Some(match session.builder_pick {
            Some(pick) => pick.prompt().to_owned(),
            None => prompt(session),
        })
    }

    fn gem_placement_option(&mut self, text: &str) -> Result<()> {
        let mut session = self
            .gem_placement
            .clone()
            .ok_or(Error::Missing("gem placement session"))?;
        session.check_source(self)?;
        let (key, value) = match text.split_once('=') {
            Some(pair) => pair,
            // A bare number is the Matrix spacing shortcut.
            None => ("spacing", text),
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if !option_used(session.tool, &key) {
            return Err(Error::Invalid("gem placement option"));
        }
        let number = |value: &str| -> Result<f64> {
            let number = value.trim_end_matches("mm").trim_end_matches('%').trim()
                .parse::<f64>().map_err(|_| Error::Invalid("gem placement option"))?;
            if !number.is_finite() { return Err(Error::Invalid("gem placement option")); }
            Ok(number)
        };
        let flag = || match value.to_ascii_lowercase().as_str() {
            "yes" | "true" | "1" | "on" => Ok(true),
            "no" | "false" | "0" | "off" => Ok(false),
            _ => Err(Error::Invalid("gem option flag")),
        };
        let pct = || {
            let fraction = number(value)?;
            if !(0.0..=100.0).contains(&fraction) { return Err(Error::Invalid("gem curve percent")); }
            Ok(fraction)
        };
        match key.as_str() {
            "northaxis" if session.tool == GemPlacementTool::Follow => {
                use lamynus_core::gem_placement::GemNorthAxis::*;
                session.follow_axis = match value.to_ascii_lowercase().as_str() {
                    "xpositive" | "x+" => XPositive, "xnegative" | "x-" => XNegative,
                    "ypositive" | "y+" => YPositive, "ynegative" | "y-" => YNegative,
                    _ => return Err(Error::Invalid("gem follow north axis")),
                };
            }
            "pattern" if session.tool == GemPlacementTool::OnCurveMulti => {
                session.multi_pattern = match value.to_ascii_lowercase().as_str() {
                    "square" => MultiPattern::Square, "squarepinched" => MultiPattern::SquarePinched,
                    "hex" => MultiPattern::Hex, "arrow" => MultiPattern::Arrow,
                    "arrowpos" => MultiPattern::ArrowPos, "arrowneg" => MultiPattern::ArrowNeg,
                    _ => return Err(Error::Unsupported("gem multi pattern")),
                };
            }
            "rowspacing" if session.tool == GemPlacementTool::OnCurveMulti => {
                let spacing = number(value)?;
                if session.spec.width_mm + spacing <= 0.0 { return Err(Error::Invalid("multi row spacing")); }
                session.multi_row_spacing = spacing;
            }
            "placement" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => {
                session.count_anchor = match value.to_ascii_lowercase().as_str() {
                    "girdle" => GemCurveAnchor::Girdle,
                    "table" => GemCurveAnchor::Table,
                    "culet" => GemCurveAnchor::Culet,
                    _ => return Err(Error::Invalid("gem count placement")),
                };
            }
            "bezelprofile" => session.guide_profile = flag()?,
            "prongpoints" => session.guide_prong_points = flag()?,
            "horizontallines" => session.guide_horizontal_lines = flag()?,
            "verticallines" => session.guide_vertical_lines = flag()?,
            "horizontallength" | "verticallength" => {
                let length = number(value)?;
                if length <= 0.0 { return Err(Error::Invalid("prong guide line length")); }
                if key == "horizontallength" { session.guide_horizontal_length = length; }
                else { session.guide_vertical_length = length; }
            }
            "culet" => { session.guide_culet = flag()?; session.guide_flag_changes.culet = true; },
            "north" => { session.guide_north = flag()?; session.guide_flag_changes.north = true; },
            "information" => { session.guide_information = flag()?; session.guide_flag_changes.information = true; },
            "infox" => { session.guide_info_axes[0] = flag()?; session.guide_flag_changes.axes[0] = true; },
            "infoy" => { session.guide_info_axes[1] = flag()?; session.guide_flag_changes.axes[1] = true; },
            "infoz" => { session.guide_info_axes[2] = flag()?; session.guide_flag_changes.axes[2] = true; },
            "weight" | "infoweight" => { session.guide_info_weight = flag()?; session.guide_flag_changes.weight = true; },
            "guidemode" => {
                session.guide_scale_mode = match value.to_ascii_lowercase().as_str() {
                    "offset" => false,
                    "scale" => true,
                    _ => return Err(Error::Invalid("gem guide mode")),
                };
                session.guide_amount = if session.guide_scale_mode { 100.0 } else { 0.0 };
            }
            "guideamount" => session.guide_amount = number(value)?,
            "start" if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) => session.curve_row.start = pct()?,
            "end" if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) => {
                if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) && session.curve_row.close {
                    return Err(Error::Invalid("turn off Close before editing End"));
                }
                session.curve_row.end = pct()?;
            }
            "spacing" if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) => {
                let gap = number(value)?;
                if gap < 0.0 && (session.tool != GemPlacementTool::OnCurveMulti || gap <= -session.spec.length_mm) { return Err(Error::Invalid("gem clearance")); }
                session.curve_row.gap = gap;
                session.curve_row.center_step = None;
            }
            "spacing" if session.tool == GemPlacementTool::OnSurface => {
                let gap = number(value)?;
                if gap < 0.0 { return Err(Error::Invalid("gem spacing guide")); }
                session.surface_spacing = gap;
            }
            "spacing" if matches!(session.tool, GemPlacementTool::ListOnCurve | GemPlacementTool::CountOnCurve) => {
                let gap = number(value)?;
                if gap < 0.0 { return Err(Error::Invalid("gem clearance")); }
                session.gap_mm = gap;
            }
            "step" => session.curve_row.center_step = Some(number(value)?),
            "spacingmethod" | "layout" => {
                session.curve_row.fit = match value.to_ascii_lowercase().as_str() {
                    "spacing" | "fit" => RowFit::Spacing,
                    "sizegems" | "size" | "gem" => RowFit::SizeGems,
                    "fixed" | "fixed_gap" => RowFit::Fixed,
                    _ => return Err(Error::Invalid("gem curve spacing method")),
                };
                session.curve_row.center_step = None;
            }
            "mirror" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) => {
                let enabled = flag()?;
                if enabled && session.curve_row.close { return Err(Error::Invalid("turn off Close before Mirror")); }
                if enabled != session.curve_row.mirror {
                    session.curve_row.end = if enabled {
                        (session.curve_row.start + session.curve_row.end) * 0.5
                    } else {
                        2.0 * session.curve_row.end - session.curve_row.start
                    };
                    session.curve_row.mirror = enabled;
                }
            }
            "close" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) => {
                let enabled = flag()?;
                if enabled {
                    let curve = session.curves.first().ok_or(Error::Missing("select a closed curve"))?;
                    if !lamynus_core::curve_ops::is_closed(&curve.1, self.document().effective_tolerance()?.absolute_mm, self.coordinator.limits())? {
                        return Err(Error::Invalid("Close requires a closed curve"));
                    }
                    if session.curve_row.mirror {
                        session.curve_row.end = 2.0 * session.curve_row.end - session.curve_row.start;
                        session.curve_row.mirror = false;
                    }
                }
                session.curve_row.close = enabled;
            }
            "mirror" => session.curve_row.mirror = flag()?,
            "gemtops" => session.curve_row.tops = flag()?,
            "snaptocorners" => session.curve_row.snap_corners = flag()?,
            "showprongs" => {
                let enabled = flag()?;
                if enabled && !session.curve_row.object_sources.is_empty() {
                    object_prong_source(self.document(), &session.curve_row.object_sources,
                        session.curve_row.object_prong_anchor, &session.curve_row.object_prong_path, self.coordinator.limits(), &session.object_prong_verified)?;
                }
                session.curve_row.show_prongs = enabled;
            }
            "prongdiameter" => {
                let diameter = number(value)?;
                session.curve_row.prong_params.large_diameter_mm = diameter;
                if session.end_spec.is_none() { session.curve_row.prong_params.small_diameter_mm = diameter; }
                session.curve_row.prong_params.validate()?;
            }
            "prongheight" => {
                let height = number(value)?;
                session.curve_row.prong_params.large_height_mm = height;
                if session.end_spec.is_none() { session.curve_row.prong_params.small_height_mm = height; }
                session.curve_row.prong_params.validate()?;
            }
            "prongdrop" => {
                session.curve_row.prong_params.drop_mm = number(value)?;
                session.curve_row.prong_params.validate()?;
            }
            "prongsmalldiameter" => {
                session.curve_row.prong_params.small_diameter_mm = number(value)?;
                session.curve_row.prong_params.validate()?;
            }
            "prongsmallheight" => {
                session.curve_row.prong_params.small_height_mm = number(value)?;
                session.curve_row.prong_params.validate()?;
            }
            "prongnudge" => { session.curve_row.prong_params.nudge = number(value)?; session.curve_row.prong_params.validate()?; }
            "prongfillet" => { session.curve_row.prong_params.fillet = number(value)?; session.curve_row.prong_params.validate()?; }
            "prongtaper" => { session.curve_row.prong_params.taper = number(value)?; session.curve_row.prong_params.validate()?; }
            "prongrotate" => { session.curve_row.prong_params.rotate_deg = number(value)?; session.curve_row.prong_params.validate()?; }
            "prongmode" => {
                session.curve_row.prong_params.mode = lamynus_core::settings::prong::ProngMode::from_name(value)
                    .ok_or(Error::Invalid("prong style"))?;
            }
            "prongblend" => session.curve_row.prong_blend = flag()?,
            "pronganchor" => {
                if session.curve_row.object_sources.is_empty() { return Err(Error::Invalid("prong anchor requires an object pattern")); }
                let mut parts = value.split('/');
                let first = parts.next().ok_or(Error::Invalid("object prong anchor"))?;
                let anchor = if first.eq_ignore_ascii_case("auto") { None } else {
                    Some(ObjectId(uuid::Uuid::parse_str(first).map_err(|_| Error::Invalid("object prong anchor"))?))
                };
                let path = parts.map(|part| uuid::Uuid::parse_str(part).map(ObjectId).map_err(|_| Error::Invalid("object prong path"))).collect::<Result<Vec<_>>>()?;
                if path.len() > self.coordinator.limits().max_depth { return Err(Error::Budget("object prong path")); }
                object_prong_candidate(self.document(), &session.curve_row.object_sources, anchor, &path, self.coordinator.limits())?;
                session.curve_row.object_prong_anchor = anchor;
                session.curve_row.object_prong_path = path;
            }
            "taperspacing" => {
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() {
                    return Err(Error::Invalid("set gem count before taper spacing"));
                }
                session.curve_row.taper_gap = flag()?;
            }
            "taperzoffset" => {
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() { return Err(Error::Invalid("set gem count before taper Z offset")); }
                session.count_end_z = flag()?.then_some(session.params.z_offset_mm);
            }
            "yoffset" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => {
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() { return Err(Error::Invalid("set gem count before Y offset")); }
                session.count_start_y = number(value)?;
            }
            "taperyoffset" => {
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() { return Err(Error::Invalid("set gem count before taper Y offset")); }
                session.count_end_y = flag()?.then_some(session.count_start_y);
            }
            "endyoffset" => {
                if session.count_end_y.is_none() { return Err(Error::Invalid("turn on taper Y offset")); }
                session.count_end_y = Some(number(value)?);
            }
            "endzoffset" => {
                if session.count_end_z.is_none() { return Err(Error::Invalid("turn on taper Z offset")); }
                session.count_end_z = Some(number(value)?);
            }
            "tapergems" | "taperdiameter" => {
                let enabled = flag()?;
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() {
                    return Err(Error::Invalid("set gem count before taper"));
                }
                let factor = if matches!(session.tool, GemPlacementTool::CountOnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) { 1.0 } else { 0.6 };
                session.end_spec = enabled.then(|| scale_gem_spec(&session.spec, factor)).transpose()?;
            }
            "culetdir" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => {
                match value.to_ascii_lowercase().as_str() {
                    "f4" => { session.curve_row.guide = None; session.count_toward_origin = true; session.count_toward_y_axis = false; }
                    "down" => { session.curve_row.guide = None; session.count_toward_origin = false; session.count_toward_y_axis = false; }
                    "yaxis" => { session.curve_row.guide = None; session.count_toward_origin = false; session.count_toward_y_axis = true; }
                    "point" => {
                        let id = self.selected_ordered().into_iter().find(|id| self.document().entities.get(id)
                            .is_some_and(|entity| matches!(entity.geometry, Geometry::Point(_))))
                            .ok_or(Error::Missing("selected culet direction point"))?;
                        session.curve_row.guide = Some(id);
                        session.count_toward_origin = false;
                        session.count_toward_y_axis = false;
                    }
                    "curve" => {
                        let id = self.selected_ordered().into_iter().find(|id| !session.curves.iter().any(|(source, _)| source == id) && self.document().entities.get(id)
                            .is_some_and(|entity| matches!(entity.geometry, Geometry::Curve(_))))
                            .ok_or(Error::Missing("selected culet direction curve"))?;
                        session.curve_row.guide = Some(id);
                        session.count_toward_origin = false;
                        session.count_toward_y_axis = false;
                    }
                    "surface" => {
                        let id = self.selected_ordered().into_iter().find(|id| self.document().entities.get(id)
                            .is_some_and(|entity| matches!(entity.geometry, Geometry::Surface(_))))
                            .ok_or(Error::Missing("selected culet direction surface"))?;
                        session.curve_row.guide = Some(id);
                        session.count_toward_origin = false;
                        session.count_toward_y_axis = false;
                    }
                    _ => return Err(Error::Invalid("gem count culet direction")),
                }
            }
            "culetdir" | "orient" => {
                session.curve_row.guide = None;
                session.curve_row.toward_origin = match value.to_ascii_lowercase().as_str() {
                    "f4" | "outward" => true,
                    "down" | "plane" => false,
                    "object" => {
                        let host = session.curves.first().map(|(id, _)| *id);
                        session.curve_row.guide = Some(self.selected_ordered().into_iter()
                            .find(|id| Some(*id) != host && self.document().entities.get(id)
                                .is_some_and(|entity| matches!(entity.geometry,
                                    Geometry::Curve(_) | Geometry::Surface(_) | Geometry::Point(_))))
                            .ok_or(Error::Missing("select an orientation curve, surface or point"))?);
                        false
                    }
                    _ => return Err(Error::Invalid("select a supported culet direction")),
                };
            }
            "objecttype" => match value.to_ascii_lowercase().as_str() {
                "roundgem" | "sphere" => {
                    session.spec = GemSpec::round(session.spec.length_mm, session.spec.depth_mm())?;
                    session.curve_row.sphere = value.eq_ignore_ascii_case("sphere");
                    session.curve_row.object_sources.clear();
                    session.curve_row.object_prong_anchor = None;
                    session.curve_row.object_prong_path.clear();
                    session.object_stamps.clear();
                    session.object_definitions.clear();
                }
                "selectgem" => {
                    let record = self.selected_ordered().iter().find_map(|id|
                        self.document().entities.get(id).and_then(|entity|
                            super::gem::entity_record(self.document(), entity)))
                        .ok_or(Error::Missing("select a gemstone"))?;
                    session.spec = record.spec;
                    session.material = record.material;
                    session.curve_row.sphere = false;
                    session.curve_row.object_sources.clear();
                    session.curve_row.object_prong_anchor = None;
                    session.curve_row.object_prong_path.clear();
                    session.object_stamps.clear();
                    session.object_definitions.clear();
                }
                "object" => {
                    let row = session.curves.first().map(|(id, _)| *id);
                    let ids = self.selected_ordered().into_iter().filter(|id| Some(*id) != row).collect();
                    set_object_pattern(&mut session, self, ids)?;
                }
                _ => return Err(Error::Unsupported("Gem on Curve object type")),
            },
            "style" => {
                let style = session.builder_styles.iter().find(|style| style.name.eq_ignore_ascii_case(value.trim()))
                    .ok_or(Error::Missing("gem style"))?;
                let styled = style.apply(&GemRecord::new(session.spec.clone()))?;
                session.spec = styled.spec;
                session.material = styled.material;
            }
            "copy" if session.tool == GemPlacementTool::Splop => {
                session.splop_copy = flag()?;
                if !session.splop_copy && session.splop_points.len() > 1 {
                    let last = *session.splop_points.last().expect("multiple splop points");
                    session.splop_points.clear();
                    session.splop_points.push(last);
                }
            }
            "copy" if session.tool == GemPlacementTool::Flow => session.flow_copy = flag()?,
            "rigid" if session.tool == GemPlacementTool::Flow => session.flow_rigid = flag()?,
            "stretch" if session.tool == GemPlacementTool::Flow => session.flow_stretch = flag()?,
            "local" if session.tool == GemPlacementTool::Flow => session.flow_local = flag()?,
            "line" if session.tool == GemPlacementTool::Flow => session.flow_line = flag()?,
            "plane" if session.tool == GemPlacementTool::Flow => session.flow_plane = flag()?,
            "rigid" if session.tool == GemPlacementTool::Splop => session.splop_rigid = flag()?,
            "referenceradius" | "targetradius" if session.tool == GemPlacementTool::Splop => {
                let radius = number(value)?;
                if radius <= 0. { return Err(Error::Invalid("gem splop radius")); }
                session.splop_radii[usize::from(key == "targetradius")] = radius;
            }
            "centerx" | "centery" | "centerz" if session.tool == GemPlacementTool::Splop => {
                let axis = match key.as_str() { "centerx" => 0, "centery" => 1, _ => 2 };
                session.splop_center_offset[axis] = number(value)?;
            }
            "copy" => session.surface_copy = flag()?,
            "snap" => session.surface_snap = flag()?,
            "curve" => {
                session.surface_curve = flag()?;
                if session.surface_curve && session.curves.is_empty() {
                    return Err(Error::Missing("select a guide curve with the surface"));
                }
            }
            "gems" => {
                session.surface_guides.clear();
                if flag()? {
                    for id in self.selected_ordered() {
                        let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem reference source"))?;
                        if guide_gem_source(self, entity)?.is_some() { session.surface_guides.push(id); }
                    }
                    if session.surface_guides.is_empty() {
                        return Err(Error::Missing("select reference stones"));
                    }
                }
            }
            "material" => {
                if super::gem::material_color(value).is_none() { return Err(Error::Invalid("gem material")); }
                session.material = value.to_ascii_lowercase();
            }
            "shape" | "cut" => {
                let (cut, shape) = if key == "shape" {
                    (session.spec.cut, GemShape::from_tag(value)?)
                } else {
                    super::gem::loader_cut(value, session.spec.cut, session.spec.shape)?
                };
                let size = session.spec.length_mm;
                session.spec = GemSpec::from_outer_dimensions(shape, cut, size, size / shape.default_aspect(), session.spec.depth_mm())?;
            }
            "width" if session.tool == GemPlacementTool::Profile => session.profile_size[0] = number(value)?,
            "height" if session.tool == GemPlacementTool::Profile => session.profile_size[1] = number(value)?,
            "twist" if session.tool == GemPlacementTool::Profile => session.profile_rotation[0] = number(value)?,
            "tilt" if session.tool == GemPlacementTool::Profile => session.profile_rotation[1] = number(value)?,
            "tilt" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => session.count_tilt_deg = number(value)?,
            "roll" if session.tool == GemPlacementTool::Profile => session.profile_rotation[2] = number(value)?,
            "xoffset" if session.tool == GemPlacementTool::Profile => session.profile_offset[0] = number(value)?,
            "yoffset" if session.tool == GemPlacementTool::Profile => session.profile_offset[1] = number(value)?,
            "zoffset" if session.tool == GemPlacementTool::Profile => session.profile_offset[2] = number(value)?,
            "width" => {
                let width = number(value)?;
                let length = session.spec.length_mm;
                let width = if width == 0.0 { length / session.spec.shape.default_aspect() } else { width };
                session.spec = session.spec.clone().set_girdle_mm(length, width)?;
            }
            "start" if session.tool == GemPlacementTool::ListOnCurve => {
                let start = number(value)?;
                let curve = &session.curves.first().ok_or(Error::Missing("gem list curve"))?.1;
                let total = lamynus_core::curve_ops::arc_length(curve, self.coordinator.limits())?;
                if start < 0.0 || start > total { return Err(Error::Invalid("gem list position")); }
                session.list_position = 100.0 * start / total;
            }
            "start" => session.params.start_mm = number(value)?,
            "position" if session.tool == GemPlacementTool::CountOnCurve => {
                if session.count.is_none() { return Err(Error::Invalid("set gem count before position")); }
                session.count_position = pct()?;
            }
            "position" => session.list_position = pct()?,
            "direction" => {
                if session.tool == GemPlacementTool::CountOnCurve && session.count.is_none() {
                    return Err(Error::Invalid("set gem count before direction"));
                }
                session.list_reverse = match value.to_ascii_lowercase().as_str() {
                    "start" | "reverse" => true,
                    "end" | "forward" => false,
                    _ => return Err(Error::Invalid("gem list direction")),
                };
            }
            "end" => {
                if value.eq_ignore_ascii_case("none") {
                    session.params.end_mm = None;
                } else {
                    session.params.end_mm = Some(number(value)?);
                }
            }
            "spacing" => session.params.spacing_mm = number(value)?,
            "count" if session.tool == GemPlacementTool::OnCurve && value.eq_ignore_ascii_case("auto") => {
                session.curve_row.count = None;
            }
            "count" if session.tool == GemPlacementTool::CountOnCurve && value.eq_ignore_ascii_case("auto") => {
                if session.end_spec.is_some() || session.curve_row.taper_gap || session.count_end_z.is_some() || session.count_start_y != 0.0 || session.count_end_y.is_some() { return Err(Error::Invalid("turn off taper and Y offset before auto fit")); }
                session.count = None;
            }
            "count" => {
                let count = number(value)?;
                if !(count.is_finite() && (1.0..=1_000.0).contains(&count)) {
                    return Err(Error::Invalid("gem count"));
                }
                if session.tool == GemPlacementTool::OnCurve {
                    session.curve_row.count = Some(count.round() as usize);
                } else {
                    session.count = Some(count.round() as usize);
                }
            }
            "zoffset" | "verticaloffset" => {
                let value = number(value)?;
                match session.tool {
                    GemPlacementTool::Splop => session.splop.z_offset_mm = value,
                    GemPlacementTool::OnSurface => session.surface_params.z_offset_mm = value,
                    _ => session.params.z_offset_mm = value,
                }
            }
            "rotate" | "rotation" | "roll" | "angle" => {
                let value = number(value)?;
                match session.tool {
                    GemPlacementTool::Splop => session.splop.rotation_deg = value,
                    GemPlacementTool::OnSurface => session.surface_params.rotation_deg = value,
                    _ => session.params.rotation_deg = value,
                }
            }
            "size" | "scale" | "startsize" => {
                let diameter = number(value)?;
                session.spec = if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::OnSurface) {
                    scale_gem_spec(&session.spec, diameter / session.spec.length_mm)?
                } else {
                    GemSpec::round(diameter, (diameter * 0.65).max(0.1))?
                };
            }
            "endsize" => {
                let diameter = number(value)?;
                if session.tool == GemPlacementTool::CountOnCurve && session.end_spec.is_none() {
                    return Err(Error::Invalid("turn on taper before end size"));
                }
                session.end_spec = Some(if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve) {
                    scale_gem_spec(&session.spec, diameter / session.spec.length_mm)?
                } else {
                    GemSpec::round(diameter, (diameter * 0.65).max(0.1))?
                });
            }
            "sizes" => {
                let mut diameters = Vec::new();
                for part in value.split(',') {
                    diameters.push(number(part)?);
                }
                session.list_specs = diameters.iter()
                    .map(|diameter| GemSpec::round(*diameter, (*diameter * 0.65).max(0.1)))
                    .collect::<Result<_>>()?;
                session.diameters = diameters;
            }
            "gap" => session.gap_mm = number(value)?,
            "allowance" => session.allowance_mm = number(value)?,
            "u" | "v" => {
                if session.tool == GemPlacementTool::OnSurface && !session.surface_stations.is_empty() && session.grid == 0 {
                    return Err(Error::Invalid("finish the manual surface placement first"));
                }
                session.grid = 1;
                session.surface_params.uv[0][usize::from(key == "v")] = number(value)?;
            }
            "grid" => {
                if !session.surface_stations.is_empty() && session.grid == 0 {
                    return Err(Error::Invalid("finish the manual surface placement first"));
                }
                session.grid = number(value)?.clamp(0.0, 10.0) as usize;
                session.surface_stations.clear();
                session.surface_materials.clear();
            }
            "flip" if session.tool == GemPlacementTool::OnSurface => session.surface_flip = flag()?,
            "flip" if session.tool == GemPlacementTool::OnCurve => session.curve_row.flipped = flag()?,
            "flip" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => session.count_flip = flag()?,
            "pull" if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) => session.count_surface_pull = flag()?,
            "flip" => {
                let flip = matches!(
                    value.to_ascii_lowercase().as_str(),
                    "yes" | "true" | "1" | "on"
                );
                session.params.orientation = if flip {
                    lamynus_core::gem_placement::Orientation::Axis([0.0, 0.0, -1.0])
                } else {
                    lamynus_core::gem_placement::Orientation::Upright
                };
            }
            "overlap" => {
                session.params.allow_overlap = matches!(
                    value.to_ascii_lowercase().as_str(),
                    "yes" | "true" | "1" | "on"
                );
            }
            _ => return Err(Error::Invalid("gem placement option")),
        }
        session.update_guide_stamp(self)?;
        match session.recompute(self) {
            Ok(()) => {}
            Err(Error::Invalid("gem row endpoints cannot maintain clearance"))
                if session.tool == GemPlacementTool::OnCurve && matches!(key.as_str(), "start" | "end") => {
                    // Keep the edited parameters so the other endpoint can be adjusted.
                    // The failed recompute has already cleared the old preview.
                    session.conflicts.push("The row endpoints are too close; adjust Start, End, size or spacing.".to_owned());
                }
            Err(error) => return Err(error),
        }
        self.gem_placement = Some(session);
        Ok(())
    }

    /// Derive the Browser's row from the measured source width without changing the gem session.
    pub(crate) fn gem_browser_plan(&self, width: f64, projected_width: f64) -> Result<GemPlacementSession> {
        let mut session = self.gem_placement.clone().ok_or(Error::Missing("gem placement session"))?;
        if session.tool != GemPlacementTool::OnCurve || session.edit_row.is_some() || session.builder_pick.is_some() {
            return Err(Error::Invalid("object library placement session"));
        }
        session.check_source(self)?;
        session.spec = GemSpec::round(width, width * 0.65)?;
        session.end_spec = None;
        session.curve_row.object_sources.clear();
        session.object_stamps.clear();
        session.object_definitions.clear();
        session.curve_row.object_width = width;
        session.browser_projected_width = Some(projected_width);
        session.curve_row.sphere = false;
        session.curve_row.show_prongs = false;
        session.recompute(self)?;
        Ok(session)
    }

    fn gem_browser_widths(&self, preview: &crate::object_library::LibraryPreview) -> Result<(f64, f64)> {
        if !preview.staged.is_current(&self.coordinator) { return Err(Error::Stale("object library preview")); }
        let width = preview.width.ok_or(Error::Missing("object library width"))?;
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem placement session"))?;
        let angle = session.params.rotation_deg;
        if angle.rem_euclid(360.).abs() < 1e-12 { return Ok((width, width)); }
        if !preview.source_measured { return Err(Error::Unsupported("rolled object library requires source bounds")); }
        let key = angle.to_bits();
        let cached = *preview.projected_width.borrow();
        if let Some((_, projected)) = cached.filter(|(cached, _)| *cached == key) {
            return Ok((width, projected));
        }
        let (sin, cos) = angle.to_radians().sin_cos();
        let rotation = Transform([[cos, -sin, 0., 0.], [sin, cos, 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let projected = library_source_projected_width(&self.coordinator, preview.staged.candidate_document(),
            preview.staged.held_usage(), preview.staged.roots(), rotation)?
            .ok_or(Error::Unsupported("rolled object library requires source bounds"))?;
        *preview.projected_width.borrow_mut() = Some((key, projected));
        Ok((width, projected))
    }

    pub(crate) fn gem_browser_plans<'a>(&self, preview: &'a crate::object_library::LibraryPreview)
        -> Result<std::cell::Ref<'a, Vec<CurvePlacement>>> {
        if !preview.staged.is_current(&self.coordinator) { return Err(Error::Stale("object library preview")); }
        let session = self.gem_placement.as_ref().ok_or(Error::Missing("gem placement session"))?;
        session.check_source(self)?;
        let revision = session.preview_revision;
        let id = session.preview_id;
        if preview.curve_plans.borrow().as_ref().is_none_or(|(cached_id, cached, _)| *cached_id != id || *cached != revision) {
            let (width, projected) = self.gem_browser_widths(preview)?;
            let plan = self.gem_browser_plan(width, projected).map(|plan| plan.plans);
            // Invalid parameter combinations remain invalid until the session changes;
            // resource, stale-source and I/O failures must remain retryable.
            if let Err(error) = &plan && !matches!(error, Error::Invalid(_)) {
                return Err(error.clone());
            }
            *preview.curve_plans.borrow_mut() = Some((id, revision, plan));
        }
        let cached = preview.curve_plans.borrow();
        if let Err(error) = &cached.as_ref().unwrap().2 { return Err(error.clone()); }
        Ok(std::cell::Ref::map(cached, |cache| cache.as_ref().unwrap().2.as_ref().unwrap()))
    }

    /// Place a user-selected library pattern with its imported source in one transaction.
    pub fn gem_browser_apply(&mut self, item: &crate::object_library::LibraryItem,
        preview: &crate::object_library::LibraryPreview, host: &crate::three_dm_host::ThreeDmHost) -> Result<()> {
        if !preview.staged.is_current(&self.coordinator) { return Err(Error::Stale("object library preview")); }
        if !preview.source_measured { return Err(Error::Unsupported("object library requires source bounds")); }
        let (width, projected) = self.gem_browser_widths(preview)?;
        let session = self.gem_browser_plan(width, projected)?;
        item.check_fresh()?;
        let crate::object_library::LibraryItem::Object { path, .. } = item else { return Err(Error::Invalid("object library selection")); };
        let plan = session.plans.first().ok_or(Error::Missing("object on curve stations"))?;
        let source_curve = plan.curve.ok_or(Error::Missing("object on curve source"))?;
        let cancel = lamynus_core::transaction::Cancellation::default();
        let options = lamynus_exchange::ImportOptions { mode: lamynus_exchange::ImportMode::Geometry,
            // Preserve imported native sources so the row and its source can be
            // saved/reopened without inventing topology attestations.
            brep: lamynus_exchange::BrepMode::RetainOpaque,
            ..Default::default() };
        let native = host.prepare_native_import(&self.coordinator, self.document, path, &options, &cancel)?;
        if native.receipt().source_sha256 != preview.staged.receipt.source_sha256 { return Err(Error::Stale("object library file")); }
        item.check_fresh()?;
        let sources = native.root_entities();
        if sources.len() != preview.staged.roots().len() { return Err(Error::Stale("object library import roots")); }
        let count = sources.len().checked_mul(plan.stations.len()).ok_or(Error::Overflow("object library outputs"))?;
        if count == 0 { return Err(Error::Missing("object library stations")); }
        if count as u64 > self.coordinator.limits().max_outputs { return Err(Error::Budget("object library outputs")); }
        let layer = self.document().current_layer;
        self.ensure_layer_writable(layer)?;
        let mut row = session.curve_row.clone();
        row.object_sources = sources.iter().map(|source| source.id).collect();
        row.object_width = width; row.sphere = false; row.show_prongs = false;
        let row_id = ObjectId::new();
        let template = CurveRowRecipe { id: row_id, source: source_curve, index: count, prong: false,
            options: row.clone(), spec: session.spec.clone(), end_spec: session.end_spec.clone(),
            z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg, follow_roll_delta: 0., material: session.material.clone() };
        let recipe_bytes = serde_json::to_vec(&template).map_err(|_| Error::Invalid("object library row recipe"))?.len() as u64;
        let limits = *self.coordinator.limits();
        let mut estimate = lamynus_core::budget::Usage::array::<Entity>(count)?;
        for source in sources {
            let mut per_output = source.geometry.validate(&limits)?;
            per_output.add(lamynus_core::budget::Usage::btree::<String, Extension>(source.extensions.len().saturating_add(1))?, &limits)?;
            let mut bytes = (source.label.len() as u64).checked_add(recipe_bytes.checked_mul(2).ok_or(Error::Overflow("object library recipe"))?)
                .ok_or(Error::Overflow("object library output"))?;
            for (key, value) in &source.extensions {
                bytes = bytes.checked_add(key.len() as u64).and_then(|n| n.checked_add(value.payload.len() as u64))
                    .ok_or(Error::Overflow("object library output"))?;
            }
            per_output.add(lamynus_core::budget::Usage { bytes, ..Default::default() }, &limits)?;
            for _ in &plan.stations { estimate.add(per_output, &limits)?; }
        }
        let held = self.scene_cache_usage()?;
        let physical = lamynus_native_owner::physical_memory().map(|p| (p.total_bytes,p.available_bytes));
        let reservation = self.coordinator.reserve_external_memory_with_held(lamynus_core::budget::memory::MemoryClass::CpuCache,
            estimate.bytes.max(1), physical, held)?;
        let mut outputs = Vec::new();
        outputs.try_reserve_exact(count).map_err(|_| Error::Budget("object library outputs"))?;
        for station in &plan.stations {
            let frame = object_pattern_transform(station, width)?;
            for (index, original) in sources.iter().enumerate() {
                let slot = station.index.checked_mul(sources.len()).and_then(|n| n.checked_add(index)).ok_or(Error::Overflow("object library row"))?;
                let label = if original.label.trim().is_empty() { "Library object" } else { &original.label };
                let mut entity = Entity::new(label, original.geometry.clone(), layer);
                entity.placement = frame.compose(original.placement)?;
                entity.extensions = original.extensions.clone();
                entity.extensions.remove(GEM_PLACEMENT_EXTENSION_SLOT);
                entity.extensions.remove(CURVE_ROW_SLOT);
                entity.extensions.remove(lamynus_core::model::GEM_PAVE_FRAME_SLOT);
                entity.extensions.remove(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT);
                if let Some(mut record) = lamynus_core::gem::gem_record(original) {
                    record.gem_id = GemId(entity.id);
                    entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                }
                let recipe = CurveRowRecipe { id: row_id, source: source_curve, index: slot, prong: false,
                    options: row.clone(), spec: session.spec.clone(), end_spec: session.end_spec.clone(),
                    z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg, follow_roll_delta: 0., material: session.material.clone() };
                entity.extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1, serde_json::to_string(&recipe)
                    .map_err(|_| Error::Invalid("object library row recipe"))?)?);
                outputs.push(entity);
            }
        }
        let (prepared, _) = native.prepare_with_inserts(&self.coordinator, &cancel, outputs)?;
        item.check_fresh()?;
        session.check_source(self)?;
        drop(reservation);
        self.commit_with_candidate_scene(prepared, held)?;
        self.gem_placement = None;
        self.finish_gem_command(session.tool.command());
        self.events.emit(crate::command_events::EventKind::Finished, session.tool.command(), "object library row applied", None);
        Ok(())
    }

    /// Apply the open tool as ONE transaction (Insert, or Placement+Extensions for an edit).
    /// A failed apply keeps the session open so the parameters can be corrected.
    pub fn gem_placement_apply(&mut self) -> Result<()> {
        let session = self
            .gem_placement
            .clone()
            .ok_or(Error::Missing("gem placement session"))?;
        if session.builder_pick.is_some() {
            return Err(Error::Missing("complete the gem builder pick"));
        }
        if session.tool == GemPlacementTool::OnCurve && !session.conflicts.is_empty() {
            return Err(Error::Invalid("gem row endpoints cannot maintain clearance"));
        }
        session.check_source(self)?;
        match apply(&session, self) {
            Ok(()) => {
                if session.tool == GemPlacementTool::Guides {
                    let document = self.document();
                    let owner = (document.id, document.owner_session);
                    if self.gem_guide_overlay_owner != Some(owner) {
                        self.gem_guide_overlays.clear();
                        self.gem_guide_overlay_owner = Some(owner);
                    }
                    for (stamp, _, _) in &session.guide_sources {
                        let flags = session.guide_flags_for(self, stamp.object);
                        if flags == GemGuideFlags::default() { self.gem_guide_overlays.remove(&stamp.object); }
                        else { self.gem_guide_overlays.insert(stamp.object, flags); }
                    }
                }
                if session.tool == GemPlacementTool::CountOnCurve {
                    self.gem_count_settings = Some(GemCountSettings::capture(&session));
                }
                if session.tool == GemPlacementTool::ListOnCurve {
                    self.gem_list_settings = Some(GemListSettings::capture(&session));
                }
                self.gem_placement = None;
                if !self.finish_gem_command(session.tool.command()) {
                    return Ok(());
                }
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    session.tool.command(),
                    "gem placement applied",
                    None,
                );
                Ok(())
            }
            Err(error) => {
                self.coordinator.prune_orphaned_brep_representations();
                self.gem_placement = Some(session);
                Err(error)
            }
        }
    }

    fn gem_profile_place_on_rail(&mut self, rail: ObjectId, session: &GemPlacementSession) -> Result<()> {
        if !session.guide_preview_is_current(self) { return Err(Error::Stale("gem profile preview")); }
        let profile = &session.guide_curves.first().ok_or(Error::Missing("gem profile"))?.1;
        let scaled_frame = session.profile_frame()?;
        let axis = |column: usize| -> Result<Point3> {
            let vector = [scaled_frame.0[0][column], scaled_frame.0[1][column], scaled_frame.0[2][column]];
            let norm = vector.iter().map(|v| v * v).sum::<f64>().sqrt();
            if !norm.is_finite() || norm <= 1e-12 { return Err(Error::Invalid("profile source frame")); }
            Ok(vector.map(|v| v / norm))
        };
        let x = axis(0)?;
        let y = axis(1)?;
        if (0..3).map(|i| x[i] * y[i]).sum::<f64>().abs() > 1e-8 {
            return Err(Error::Unsupported("sheared profile source frame"));
        }
        let z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let frame = Transform([
            [x[0], y[0], z[0], scaled_frame.0[0][3]],
            [x[1], y[1], z[1], scaled_frame.0[1][3]],
            [x[2], y[2], z[2], scaled_frame.0[2][3]],
            [0., 0., 0., 1.],
        ]);
        let local = lamynus_core::top11::bake_geometry(&Geometry::Curve(profile.clone()),
            lamynus_core::top11::inverse_affine(frame)?, self.coordinator.limits())?;
        let mut source = Entity::new("Gem profile source", local, self.document().current_layer);
        source.placement = frame;
        source.attributes.hidden = true;
        let mut builder = lamynus_core::builder::BuilderSession::new_with_pending_profile(self.document(), rail, source)?;
        builder.refresh(self.document(), &self.builder_registry()?)?;
        self.gem_placement = None;
        self.builder_saved.clear();
        self.builder = Some(builder);
        self.events.emit(crate::command_events::EventKind::Finished, session.tool.command(), "profile moved to rail", None);
        self.events.emit(crate::command_events::EventKind::Started, lamynus_core::builder::BuilderKind::RailProfile.command(), "builder", None);
        Ok(())
    }

    /// Add the current Gem Profile while keeping its builder open for further edits.
    pub fn gem_profile_add(&mut self) -> Result<()> {
        let session = self.gem_placement.clone().filter(|s| s.tool == GemPlacementTool::Profile)
            .ok_or(Error::Missing("gem profile session"))?;
        if session.builder_pick.is_some() { return Err(Error::Missing("complete the gem builder pick")); }
        session.check_source(self)?;
        apply_guides(&session, self)
    }

    /// Human-readable report of the placement links on the selected gems
    /// (`LAMYNUS-L3-04-10-011`). A gem without a link is reported as unlinked, never invented.
    pub fn gem_placement_links_report(&self) -> Result<String> {
        let selection = self.selected_ordered();
        let ids = if selection.is_empty() {
            self.document()
                .entities
                .values()
                .map(|entity| entity.id)
                .collect::<Vec<_>>()
        } else {
            selection
        };
        self.gem_placement_links_for(&ids)
    }

    pub(super) fn gem_placement_links_for(&self, ids: &[ObjectId]) -> Result<String> {
        let mut lines = Vec::new();
        for &id in ids {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            if matches!(entity.geometry, Geometry::Instance(_)) {
                for (_, _, path) in super::gem_edits::report_gem_sources(self, entity)? {
                    if path.is_empty() { continue; }
                    let (member, siblings) = super::gem_edits::report_definition_member(self.document(), entity, &path)?;
                    let member_record = gem_record(member);
                    if member_record.is_none() && member.extension(GEM_PLACEMENT_EXTENSION_SLOT).is_none() { continue; }
                    let path_text = path.iter().map(ToString::to_string).collect::<Vec<_>>().join(" / ");
                    let prefix = format!("{id}: definition member {path_text}");
                    match member.extension(GEM_PLACEMENT_EXTENSION_SLOT).map(PlacementLink::from_extension) {
                        Some(Ok(link)) if member_record.as_ref().is_some_and(|record| link.gem == record.gem_id) => {
                            lines.push(format!("{prefix} · {} {} · recorded {} · {} · arc {:.3} mm · station {:.4} · rev {}",
                                link.source.tag(), link.source.object(), link.state.tag(),
                                super::gem_edits::report_member_source_status(self.document(), siblings, &link),
                                link.arc_length_mm, link.station, link.source_revision));
                        }
                        Some(Ok(_)) if member_record.is_none() => lines.push(format!("{prefix} · member gem identity unavailable")),
                        Some(Ok(_)) => lines.push(format!("{prefix} · placement link belongs to a different gem")),
                        Some(Err(_)) => lines.push(format!("{prefix} · placement link is not readable")),
                        None => lines.push(format!("{prefix} · no placement link")),
                    }
                }
            }
            let Some(record) = gem_record(entity) else { continue; };
            match entity
                .extensions
                .get(GEM_PLACEMENT_EXTENSION_SLOT)
                .map(PlacementLink::from_extension)
            {
                Some(Ok(link)) => {
                    if link.gem != record.gem_id {
                        lines.push(format!("{id}: placement link belongs to a different gem"));
                        continue;
                    }
                    let source_status = match self.document().entities.get(&link.source.object()) {
                        None => "source missing",
                        Some(source) if !match link.source {
                            PlacementSource::Curve { .. } => matches!(source.geometry, Geometry::Curve(_)),
                            PlacementSource::Surface { .. } => matches!(source.geometry, Geometry::Surface(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)),
                        } => "source geometry type changed",
                        Some(source) if source.geometry_revision != link.source_revision => "source changed",
                        Some(_) => "source revision matches",
                    };
                    let guide_status = link.orientation_guide.map(|guide| {
                        if self.document().entities.contains_key(&guide) { "guide present" } else { "guide missing" }
                    });
                    lines.push(format!(
                        "{id}: {} {} · recorded {} · {}{} · arc {:.3} mm · station {:.4} · rev {} · uv {}",
                        link.source.tag(), link.source.object(), link.state.tag(), source_status,
                        guide_status.map_or_else(String::new, |status| format!(" · {status}")),
                        link.arc_length_mm, link.station, link.source_revision,
                        link.uv.map_or_else(|| "—".to_owned(), |uv| format!("{:.4},{:.4}", uv[0], uv[1]))
                    ));
                }
                Some(Err(_)) => lines.push(format!("{id}: placement link is not readable")),
                None => lines.push(format!("{id}: no placement link")),
            }
        }
        if lines.is_empty() {
            return Err(Error::Missing("gem placement links"));
        }
        Ok(lines.join("\n"))
    }

}

fn follow_or_flow_settings(
    controller: &Controller, stamp: SourceStamp, placement: Transform, station: &GemStation,
    settings: &[super::gem_edits::GemSettingReference], record: &GemRecord,
    entity: &Entity, limits: &lamynus_core::budget::Limits,
) -> Result<Vec<(ObjectId, SourceStamp, Transform)>> {
    follow_or_flow_settings_at(controller, stamp, placement, station.transform, settings, record, entity, limits)
}

pub(super) fn follow_or_flow_settings_at(
    controller: &Controller, stamp: SourceStamp, placement: Transform, target: Transform,
    settings: &[super::gem_edits::GemSettingReference], record: &GemRecord,
    entity: &Entity, limits: &lamynus_core::budget::Limits,
) -> Result<Vec<(ObjectId, SourceStamp, Transform)>> {
    follow_settings_at(controller, stamp, placement, target, settings, record, entity, limits, false)
}

pub(super) fn follow_settings_at(
    controller: &Controller, stamp: SourceStamp, placement: Transform, target: Transform,
    settings: &[super::gem_edits::GemSettingReference], record: &GemRecord,
    entity: &Entity, limits: &lamynus_core::budget::Limits, control_history: bool,
) -> Result<Vec<(ObjectId, SourceStamp, Transform)>> {
    let document = controller.document();
    use super::settings_commands::ProngPayload;
    use lamynus_core::model::SETTINGS_PRONG_SLOT;
    let delta = target.compose(lamynus_core::top11::inverse_affine(placement)?)?;
    let center = placement.point([0.; 3])?;
    let mut result = Vec::new();
    for setting in settings {
        if !matches!(setting.kind, "Prong" | "Imported Prong" | "Imported Bezel" | "Bezel" | "Scallop" | "Head") {
            return Err(Error::Unsupported("setting type"));
        }
        if setting.kind == "Imported Prong" {
            super::gem_edits::checked_imported_prong_feature(controller, stamp.object, record, setting)?;
        }
        for id in &setting.objects {
            let body = document.entities.get(id).ok_or(Error::Stale("flow prong"))?;
            controller.ensure_layer_writable(body.attributes.layer)?;
            if let Some(owner) = document.history.owner(*id) {
                let recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("setting History"))?;
                if !control_history || recipe.command != lamynus_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND
                    || recipe.policy.lock || recipe.state != lamynus_core::history::EvaluationState::Clean
                    || recipe.inputs.len() != 1 || recipe.inputs[0].role != "gem"
                    || recipe.inputs[0].source.object != stamp.object {
                    return Err(Error::Unsupported("flow prong History"));
                }
            }
            if !matches!(body.geometry, Geometry::Mesh(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)) {
                return Err(Error::Unsupported("flow prong geometry"));
            }
            let next_placement = if matches!(setting.kind, "Bezel" | "Scallop" | "Head") {
                use super::head_commands::{BezelPayload, HeadPayload, ScallopPayload};
                use lamynus_core::model::{SETTINGS_BEZEL_SLOT, SETTINGS_SCALLOP_SLOT, SETTINGS_HEAD_SLOT};
                let expected = format!("gem:{}", record.gem_id.object());
                let valid = match setting.kind {
                    "Bezel" => body.extension(SETTINGS_BEZEL_SLOT).and_then(BezelPayload::from_extension)
                        .is_some_and(|payload| payload.gem_id == expected && payload.feature_id == setting.feature_id),
                    "Scallop" => body.extension(SETTINGS_SCALLOP_SLOT).and_then(ScallopPayload::from_extension)
                        .is_some_and(|payload| payload.gem_id == expected && payload.feature_id == setting.feature_id),
                    "Head" => body.extension(SETTINGS_HEAD_SLOT).and_then(HeadPayload::from_extension)
                        .is_some_and(|payload| payload.gem_id == expected && payload.feature_id == setting.feature_id
                            && match entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT).and_then(HeadPayload::from_extension) {
                                Some(seat) if seat.feature_id == payload.feature_id => seat == payload,
                                _ => payload.seat_count == 0,
                            }),
                    _ => false,
                };
                if !valid { return Err(Error::Unsupported("flow setting payload or head seats")); }
                delta.compose(body.placement)?
            } else if setting.kind == "Imported Bezel" {
                super::gem_edits::flow_imported_bezel_placement(controller, stamp.object, record, body, target)?
            } else if setting.kind == "Imported Prong" {
                let payload = super::gem_edits::imported_prong_payload(body.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT)
                    .ok_or(Error::Invalid("flow imported prong payload"))?)?;
                let radius = record.spec.width_mm * 0.5 + payload.section.top_radius_mm * (1. - payload.nudge_percent / 100.);
                super::gem_edits::imported_prong_placement(target, radius, payload.angle_deg, payload.rotate_deg)?
            } else {
                let payload = body.extension(SETTINGS_PRONG_SLOT).and_then(ProngPayload::from_extension)
                    .ok_or(Error::Invalid("flow prong payload"))?;
                let site = super::gem_edits::placed_prong_site(body, payload.site)?;
                if site.anchor_id != record.gem_id.to_string()
                    || (0..3).map(|axis| (site.anchor_center[axis] - center[axis]).powi(2)).sum::<f64>().sqrt() > 1e-6 {
                    return Err(Error::Stale("flow prong anchor"));
                }
                delta.compose(body.placement)?
            };
            if result.len() as u64 >= limits.max_outputs { return Err(Error::Budget("flow prongs")); }
            result.push((stamp.object, document.stamp(*id)?, next_placement));
        }
    }
    Ok(result)
}

/// Turn the session into one transaction.
fn apply(session: &GemPlacementSession, controller: &mut Controller) -> Result<()> {
    if session.tool == GemPlacementTool::Follow {
        if !session.conflicts.is_empty() { return Err(Error::Invalid("resolve all gem follow conflicts before applying")); }
        if session.follow_sources.len() < 2 || session.follow_sources.len() != session.follow_stations.len() {
            return Err(Error::Missing("select at least two gems"));
        }
        let mut mutations = Vec::with_capacity(session.follow_sources.len());
        let mut unresolved_links = false;
        let mut row_frames = std::collections::BTreeMap::new();
        for ((stamp, spec, old_frame), station) in session.follow_sources.iter().zip(&session.follow_stations) {
            let entity = controller.document().resolve(stamp)?;
            controller.ensure_layer_writable(entity.attributes.layer)?;
            let mut extensions = entity.extensions.clone();
            let mut changed = false;
            if let Some((_, host, frame)) = session.follow_pave_frames.iter().find(|(id, _, _)| *id == stamp.object) {
                let current = super::gem_edits::ensure_gem_follow_pave_target(controller, stamp.object)?;
                if current.as_ref().map(|(stamp, _)| stamp) != Some(host) { return Err(Error::Stale("follow Pavé owner")); }
                extensions.insert(lamynus_core::model::GEM_PAVE_FRAME_SLOT.to_owned(), frame.with_pose(*old_frame, station.transform)?.to_extension()?);
                changed = true;
            }
            if let Some(extension) = entity.extensions.get(GEM_PLACEMENT_EXTENSION_SLOT) {
                let synchronized = PlacementLink::from_extension(extension).ok().and_then(|link|
                    follow_sync_link(session, controller, &link, spec, *old_frame, station.transform).ok().flatten());
                if let Some(link) = synchronized {
                    extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), link.to_extension()?);
                    changed = true;
                } else { unresolved_links = true; }
            }
            if entity.extensions.contains_key(CURVE_ROW_SLOT) {
                let recipe = curve_row_recipe(entity).and_then(|recipe|
                    follow_row_recipe(session, controller, recipe, *old_frame, station.transform, &mut row_frames).ok().flatten());
                if let Some(recipe) = recipe {
                    extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1,
                        serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem row recipe"))?)?);
                    changed = true;
                } else { unresolved_links = true; }
            }
            if changed { mutations.push(Mutation::Extensions { source: *stamp, extensions }); }
            mutations.push(Mutation::Placement { source: *stamp, placement: station.transform });
        }
        for (gem, stamp, placement) in &session.flow_prongs {
            let entity = controller.document().resolve(stamp)?;
            controller.ensure_layer_writable(entity.attributes.layer)?;
            if entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some() {
                let source = controller.document().entities.get(gem).ok_or(Error::Stale("follow setting gem"))?;
                let record = gem_record(source).ok_or(Error::Stale("follow setting gem"))?;
                let station = session.follow_stations.iter().find(|station| station.gem.is_some_and(|id| id.object() == *gem))
                    .ok_or(Error::Stale("follow setting preview"))?;
                let revision = source.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow gem revision"))?;
                let extension = super::gem_edits::flow_imported_bezel_extension(entity, record.gem_id, station.transform, revision, *placement)?;
                let mut extensions = entity.extensions.clone();
                extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), extension);
                mutations.push(Mutation::Extensions { source: *stamp, extensions });
            }
            mutations.push(Mutation::Placement { source: *stamp, placement: *placement });
        }
        let mut recipes = Vec::new();
        let mut published = Vec::new();
        for (id, revision, staged) in &session.follow_control_history {
            use lamynus_core::result::{ConversionReport, PublishedResult, ResultStatus};
            let document = controller.document();
            let entity = document.entities.get(id).ok_or(Error::Stale("follow gem History"))?;
            let current = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner)).ok_or(Error::Stale("follow gem History"))?;
            if current.id != staged.id || current.revision != *revision { return Err(Error::Stale("follow gem History")); }
            let mut recipe = staged.clone();
            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("follow gem History revision"))?;
            published.push((*id, PublishedResult { operation: recipe.command.clone(),
                geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow gem revision"))?,
                geometry_snapshot: entity.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                conversion: ConversionReport::identity(entity.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
            recipes.push(Box::new(recipe));
        }
        for (id, revision, staged) in &session.follow_setting_history {
            use lamynus_core::{request::Value, result::{ConversionReport, PublishedResult, ResultStatus}};
            let document = controller.document();
            let body = document.entities.get(id).ok_or(Error::Stale("follow setting History"))?;
            let current = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner))
                .ok_or(Error::Stale("follow setting History"))?;
            if current.id != staged.id || current.revision != *revision || current.policy.lock
                || current.state != lamynus_core::history::EvaluationState::Clean {
                return Err(Error::Stale("follow setting History"));
            }
            let (gem, _, placement) = session.flow_prongs.iter().find(|(_, source, _)| source.object == *id)
                .ok_or(Error::Stale("follow setting preview"))?;
            let station = session.follow_stations.iter().find(|station| station.gem.is_some_and(|gem_id| gem_id.object() == *gem))
                .ok_or(Error::Stale("follow setting gem"))?;
            let local = lamynus_core::top11::inverse_affine(station.transform)?.compose(*placement)?;
            let mut recipe = staged.clone();
            let input = recipe.inputs.first_mut().ok_or(Error::Stale("follow setting input"))?;
            if input.source.object != *gem || input.role != "gem" { return Err(Error::Stale("follow setting input")); }
            input.source = document.stamp(*gem)?;
            input.source.geometry_revision = input.source.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow gem revision"))?;
            if session.follow_pave_frames.iter().any(|(id, _, _)| *id == *gem) {
                input.source.attributes_revision = input.source.attributes_revision.checked_add(1).ok_or(Error::Overflow("follow gem attributes revision"))?;
            }
            recipe.parameters.insert("local".to_owned(), Value::Text(serde_json::to_string(&local)
                .map_err(|_| Error::Invalid("follow setting frame"))?));
            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("follow setting History revision"))?;
            published.push((*id, PublishedResult { operation: recipe.command.clone(),
                geometry_revision: body.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow setting revision"))?,
                geometry_snapshot: body.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                conversion: ConversionReport::identity(body.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
            recipes.push(Box::new(recipe));
        }
        for (stamp, placement) in &session.follow_pave_prongs {
            let document = controller.document();
            let entity = document.resolve(stamp)?;
            controller.ensure_layer_writable(entity.attributes.layer)?;
            let geometry = session.follow_pave_meshes.get(&stamp.object).map(|mesh| Geometry::Mesh(mesh.clone()));
            if let Some(geometry) = &geometry {
                mutations.push(Mutation::GeometryPlacement { source: *stamp, geometry: geometry.clone(), placement: *placement });
            } else { mutations.push(Mutation::Placement { source: *stamp, placement: *placement }); }
            if let Some(owner) = document.history.owner(stamp.object) {
                use lamynus_core::{history::EvaluationState, result::{ConversionReport, PublishedResult, ResultStatus}};
                let mut recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("follow Pavé prong History"))?.clone();
                if recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND || recipe.policy.lock || recipe.state != EvaluationState::Clean {
                    return Err(Error::Stale("follow Pavé prong History"));
                }
                for input in &mut recipe.inputs {
                    input.source = document.stamp(input.source.object)?;
                    if session.follow_sources.iter().any(|(source, _, _)| source.object == input.source.object) {
                        input.source.geometry_revision = input.source.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow gem revision"))?;
                        if session.follow_pave_frames.iter().any(|(id, _, _)| *id == input.source.object) {
                            input.source.attributes_revision = input.source.attributes_revision.checked_add(1).ok_or(Error::Overflow("follow gem attributes revision"))?;
                        }
                    }
                }
                recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("follow prong History revision"))?;
                let geometry = geometry.unwrap_or_else(|| entity.geometry.clone());
                published.push((stamp.object, PublishedResult { operation: recipe.command.clone(),
                    geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("follow prong revision"))?,
                    geometry_snapshot: geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                    conversion: ConversionReport::identity(geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
                recipes.push(Box::new(recipe));
            }
        }
        if !recipes.is_empty() {
            mutations.push(Mutation::HistoryUpdate { document: controller.document().id,
                expected_revision: controller.document().revision, recipes, published });
        }
        controller.commit_gem(session.tool.title(), mutations)?;
        if unresolved_links {
            controller.events.emit(crate::command_events::EventKind::Warn, FOLLOW,
                "Some linked rows could restore their prior orientation when refreshed or edited", None);
        }
        return Ok(());
    }
    if session.tool.inserts_gems() {
        return apply_inserts(session, controller);
    }
    if session.tool.edits_existing() {
        return apply_edits(session, controller);
    }
    apply_guides(session, controller)
}

pub(super) fn station_for_surface_link(controller: &Controller, link: &PlacementLink, spec: &GemSpec) -> Result<Option<GemStation>> {
    let PlacementSource::Surface { id } = link.source else { return Ok(None) };
    let Some(entity) = controller.document().entities.get(&id) else { return Ok(None) };
    let limits = controller.coordinator.limits();
    let (Some(uv), Some(rotation)) = (link.uv, link.surface_rotation_deg) else { return Ok(None) };
    let mut station = match &entity.geometry {
        Geometry::Surface(surface) if link.surface_face.is_none() => {
            let trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, limits)?;
            if let Some(trim) = &trim && lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? != Some(true) { return Ok(None); }
            let reversed = trim.as_ref().is_some_and(|trim| trim.reversed);
            let flip_basis = reversed ^ link.surface_flipped;
            let surface = bake_surface(surface, entity.placement, limits)?;
            let mut station = place_on_surface(&surface, std::slice::from_ref(spec), &SurfaceParams {
                uv: vec![uv], z_offset_mm: link.z_offset_mm * if reversed { -1. } else { 1. },
                rotation_deg: rotation * if flip_basis { -1. } else { 1. },
            }, limits)?.stations.remove(0);
            if flip_basis {
                for row in &mut station.transform.0[..3] { row[1] = -row[1]; row[2] = -row[2]; }
                station.axis = station.axis.map(|component| -component);
            }
            station.z_offset_mm = link.z_offset_mm;
            station.spin_deg = rotation;
            station.surface_flipped = link.surface_flipped;
            station
        }
        #[cfg(feature = "occt-brep")]
        Geometry::Brep(brep) => {
            let Some(face) = link.surface_face else { return Ok(None) };
            if !brep.topology().faces.contains(&face) { return Ok(None); }
            let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
            let tolerance = controller.document().effective_tolerance()?.absolute_mm;
            let Some(frame) = lamynus_kernel::measurement::try_brep_face_uv_frame(brep, face, entity.placement, uv, tolerance, limits)
                .map_err(|error| Error::Io(format!("gem surface link B-rep UV: {error}")))? else { return Ok(None) };
            lamynus_core::gem_placement::station_on_surface_frame(frame.point, frame.u_tangent, frame.normal,
                uv, spec, link.z_offset_mm, rotation, link.surface_flipped)?
        }
        _ => return Ok(None),
    };
    offset_surface_frame(&mut station, [link.x_offset_mm, link.y_offset_mm, 0.])?;
    Ok(Some(station))
}

fn offset_surface_frame(station: &mut GemStation, offset: [f64; 3]) -> Result<()> {
    if offset.iter().any(|value| !value.is_finite()) { return Err(Error::Invalid("gem surface frame offset")); }
    for row in 0..3 {
        station.point[row] += (0..3).map(|column| station.transform.0[row][column] * offset[column]).sum::<f64>();
        station.transform.0[row][3] = station.point[row];
    }
    station.z_offset_mm += offset[2];
    station.transform.validate()?;
    Ok(())
}

#[cfg(not(feature = "occt-brep"))]
fn splop_brep_point(_: &GemPlacementSession, _: &Controller, _: Point3, _: &GemSpec) -> Result<GemStation> {
    Err(Error::Unsupported("gem splop B-rep"))
}

#[cfg(feature = "occt-brep")]
fn splop_brep_point(session: &GemPlacementSession, controller: &Controller, point: Point3,
    spec: &GemSpec) -> Result<GemStation> {
    let (id, face, witness) = session.surface_brep_face.ok_or(Error::Missing("gem splop B-rep face"))?;
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem splop B-rep"))?;
    let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Stale("gem splop B-rep")); };
    let tolerance = controller.document().effective_tolerance()?.absolute_mm;
    let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
    let frame = lamynus_kernel::measurement::try_brep_face_point_frame(brep, face, entity.placement, point,
        tolerance, witness, controller.coordinator.limits())
        .map_err(|error| Error::Io(format!("gem splop B-rep point: {error}")))?
        .ok_or(Error::Invalid("gem splop point is off the selected face"))?;
    lamynus_core::gem_placement::station_on_surface_frame(frame.point, session.splop.x_hint, frame.normal,
        frame.uv, spec, session.splop.z_offset_mm, session.splop.rotation_deg, false)
}

fn read_splop_morph_recipe(entity: &Entity, limits: &lamynus_core::budget::Limits) -> Result<SplopMorphRecipe> {
    let extension = entity.extension(lamynus_core::model::GEM_SPLOP_MORPH_SLOT).ok_or(Error::Missing("gem splop recipe"))?;
    if extension.version != 1 || extension.payload.len() > lamynus_core::model::gem_splop_morph_payload_limit(limits) {
        return Err(Error::Invalid("gem splop recipe version or size"));
    }
    let recipe: SplopMorphRecipe = serde_json::from_str(&extension.payload).map_err(|_| Error::Invalid("gem splop recipe"))?;
    if recipe.version != 1 || !recipe.scale.is_finite() || recipe.scale <= 0. || !recipe.z_offset.is_finite()
        || recipe.center_offset.iter().any(|v| !v.is_finite()) { return Err(Error::Invalid("gem splop recipe parameters")); }
    recipe.source_mesh.validate(limits)?;
    Ok(recipe)
}

fn rebound_splop_morph_extension(entity: &Entity, mesh: &lamynus_core::geometry::Mesh,
    placement: Transform, limits: &lamynus_core::budget::Limits) -> Result<Extension> {
    let mut recipe = read_splop_morph_recipe(entity, limits)?;
    recipe.output_digest = splop_output_digest(mesh, placement)?;
    let payload = serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem splop recipe"))?;
    if payload.len() > lamynus_core::model::gem_splop_morph_payload_limit(limits) { return Err(Error::Budget("gem splop recipe")); }
    Extension::new(1, payload)
}

/// A staged non-rigid replay for Gem Update, guarded by both gem and surface stamps.
#[derive(Debug, Clone)]
pub(crate) struct GemMorphUpdate {
    pub source: SourceStamp,
    pub surface: SourceStamp,
    pub mesh: lamynus_core::geometry::Mesh,
    pub placement: Transform,
    pub extensions: std::collections::BTreeMap<String, Extension>,
}

pub(super) fn prepare_gem_morph_update(controller: &Controller, id: ObjectId) -> Result<GemMorphUpdate> {
    let session = GemPlacementSession::open_selected(GemPlacementTool::RefreshLinks, controller, vec![id])?;
    session.check_source(controller)?;
    let update = session.updates.first().filter(|_| session.updates.len() == 1 && session.conflicts.is_empty())
        .ok_or(Error::Invalid("non-rigid gem replay unavailable"))?;
    let station = update.station.as_ref().ok_or(Error::Invalid("non-rigid gem replay station"))?;
    let mesh = update.mesh.clone().ok_or(Error::Invalid("non-rigid gem replay mesh"))?;
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem update target"))?;
    let mut extensions = entity.extensions.clone();
    extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), update.link.to_extension()?);
    extensions.insert(lamynus_core::model::GEM_SPLOP_MORPH_SLOT.to_owned(),
        rebound_splop_morph_extension(entity, &mesh, station.transform, controller.coordinator.limits())?);
    Ok(GemMorphUpdate { source: controller.document().stamp(id)?,
        surface: controller.document().stamp(update.link.source.object())?, mesh, placement: station.transform, extensions })
}

fn replay_splop_morph(session: &GemPlacementSession, controller: &Controller, gem: &GemTarget)
    -> Result<Option<(GemStation, lamynus_core::geometry::Mesh)>> {
    let entity = controller.document().entities.get(&gem.id).ok_or(Error::Stale("gem splop target"))?;
    let Geometry::Mesh(current) = &entity.geometry else { return Ok(None) };
    let recipe = read_splop_morph_recipe(entity, controller.coordinator.limits())?;
    if splop_output_digest(current, entity.placement)? != recipe.output_digest { return Ok(None); }
    let PlacementSource::Surface { id } = gem.link.source else { return Ok(None) };
    let target = controller.document().entities.get(&id).ok_or(Error::Stale("gem splop surface"))?;
    let Some(station) = station_for_surface_link(controller, &gem.link, &gem.record.spec)? else { return Ok(None) };
    let mut replay = session.clone();
    replay.splop_center_offset = recipe.center_offset;
    replay.splop_radii = [1., recipe.scale];
    replay.splop.z_offset_mm = recipe.z_offset;
    match &target.geometry {
        Geometry::Surface(surface) if gem.link.surface_face.is_none() => {
            replay.surface = Some((id, bake_surface(surface, target.placement, controller.coordinator.limits())?));
            replay.surface_brep_face = None;
        }
        Geometry::Brep(_) => {
            let Some(face) = gem.link.surface_face else { return Ok(None) };
            return Ok(Some((station.clone(), splop_brep_morphed_mesh_for_face(&replay, controller, &station, &recipe.source_mesh, id, face)?)));
        }
        _ => return Ok(None),
    }
    let mesh = splop_morphed_mesh_from_source(&replay, controller, &station, &recipe.source_mesh)?;
    Ok(Some((station, mesh)))
}

fn splop_original_mesh(controller: &Controller, id: ObjectId) -> Result<&lamynus_core::geometry::Mesh> {
    let source = controller.document().entities.get(&id).ok_or(Error::Stale("gem splop source"))?;
    let geometry = match &source.geometry {
        Geometry::Instance(definition) => {
            let definition = controller.document().definitions.get(definition).ok_or(Error::Stale("gem splop definition"))?;
            if definition.members.len() != 1 { return Err(Error::Unsupported("non-rigid splop instance with multiple members")); }
            &definition.members[0].geometry
        }
        geometry => geometry,
    };
    match geometry { Geometry::Mesh(mesh) => Ok(mesh), _ => Err(Error::Unsupported("non-rigid splop requires a mesh gemstone")) }
}

fn splop_morphed_mesh(session: &GemPlacementSession, controller: &Controller,
    station: &GemStation, id: ObjectId) -> Result<lamynus_core::geometry::Mesh> {
    splop_morphed_mesh_from_source(session, controller, station, splop_original_mesh(controller, id)?)
}

fn splop_morphed_mesh_from_source(session: &GemPlacementSession, controller: &Controller,
    station: &GemStation, source_mesh: &lamynus_core::geometry::Mesh) -> Result<lamynus_core::geometry::Mesh> {
    let limits = controller.coordinator.limits();
    source_mesh.validate(limits)?;
    let Some((surface_id, surface)) = session.surface.as_ref() else {
        return splop_brep_morphed_mesh(session, controller, station, source_mesh);
    };
    let target = controller.document().entities.get(surface_id).ok_or(Error::Stale("gem splop surface"))?;
    let trim = lamynus_core::rhino_semantics::trimmed_surface_of(target, limits)?;
    if let Some(trim) = &trim { lamynus_core::rhino_semantics::validate_trim_loop_topology_for_source_pick(trim)?; }
    let uv = station.uv.ok_or(Error::Missing("gem splop UV"))?;
    let m = station.transform.0;
    let morph = lamynus_core::gem_placement::SplopSurfaceMorph::new(surface, uv,
        [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]],
        session.splop_radii[1] / session.splop_radii[0], session.splop.z_offset_mm, limits)?;
    let inverse = lamynus_core::top11::inverse_affine(station.transform)?;
    let mut mesh = source_mesh.clone();
    let mut parameters = Vec::with_capacity(if trim.is_some() { mesh.vertices.len() } else { 0 });
    for point in &mut mesh.vertices {
        let local = std::array::from_fn(|axis| point[axis] - session.splop_center_offset[axis]);
        let (uv, world) = morph.point_with_uv(local)?;
        if let Some(trim) = &trim {
            if lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? != Some(true) {
                return Err(Error::Invalid("non-rigid splop crosses trim"));
            }
            parameters.push(uv);
        }
        *point = inverse.point(world)?;
    }
    if let Some(trim) = &trim { validate_splop_mesh_trim(trim, surface, &mesh, &parameters)?; }
    mesh.normals.clear();
    mesh.validate(limits)?;
    Ok(mesh)
}

#[cfg(not(feature = "occt-brep"))]
fn splop_brep_morphed_mesh(_: &GemPlacementSession, _: &Controller, _: &GemStation,
    _: &lamynus_core::geometry::Mesh) -> Result<lamynus_core::geometry::Mesh> {
    Err(Error::Unsupported("non-rigid splop B-rep"))
}

#[cfg(feature = "occt-brep")]
fn splop_brep_morphed_mesh(session: &GemPlacementSession, controller: &Controller, station: &GemStation,
    source: &lamynus_core::geometry::Mesh) -> Result<lamynus_core::geometry::Mesh> {
    let (id, face, _) = session.surface_brep_face.ok_or(Error::Missing("gem splop B-rep face"))?;
    splop_brep_morphed_mesh_for_face(session, controller, station, source, id, face)
}

#[cfg(not(feature = "occt-brep"))]
fn splop_brep_morphed_mesh_for_face(_: &GemPlacementSession, _: &Controller, _: &GemStation,
    _: &lamynus_core::geometry::Mesh, _: ObjectId, _: uuid::Uuid) -> Result<lamynus_core::geometry::Mesh> {
    Err(Error::Unsupported("non-rigid splop B-rep"))
}

#[cfg(feature = "occt-brep")]
fn splop_brep_morphed_mesh_for_face(session: &GemPlacementSession, controller: &Controller, station: &GemStation,
    source: &lamynus_core::geometry::Mesh, id: ObjectId, face: uuid::Uuid) -> Result<lamynus_core::geometry::Mesh> {
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem splop B-rep"))?;
    let Geometry::Brep(brep) = &entity.geometry else { return Err(Error::Stale("gem splop B-rep")); };
    let limits = controller.coordinator.limits();
    let _permit = controller.coordinator.external_memory_account().try_acquire_surface_snap()?;
    let origin_uv = station.uv.ok_or(Error::Missing("gem splop UV"))?;
    let base = lamynus_kernel::measurement::try_brep_face_uv_derivatives(brep, face, entity.placement, &[origin_uv], limits)
        .map_err(|error| Error::Io(format!("gem splop B-rep derivatives: {error}")))?
        .and_then(|frames| frames.into_iter().next()).ok_or(Error::Invalid("gem splop B-rep UV"))?;
    let m = station.transform.0;
    let x = [m[0][0], m[1][0], m[2][0]];
    let y = [m[0][1], m[1][1], m[2][1]];
    let z = [m[0][2], m[1][2], m[2][2]];
    let dot = |a: Point3, b: Point3| (0..3).map(|axis| a[axis] * b[axis]).sum::<f64>();
    if dot(z, base.normal) < 1. - 1e-7 { return Err(Error::Invalid("gem splop B-rep frame")); }
    let a = dot(x, base.du); let b = dot(x, base.dv);
    let c = dot(y, base.du); let d = dot(y, base.dv);
    let det = a * d - b * c;
    let measure = dot(base.du, base.du).sqrt() * dot(base.dv, base.dv).sqrt();
    if !det.is_finite() || !measure.is_finite() || det.abs() <= 1e-9 * measure {
        return Err(Error::Invalid("singular gem splop B-rep frame"));
    }
    let factor = session.splop_radii[1] / session.splop_radii[0];
    let triangle_count = source.faces.iter().try_fold(0usize, |sum, face|
        sum.checked_add(face.len().saturating_sub(2))).ok_or(Error::Overflow("gem splop B-rep triangles"))?;
    if triangle_count == 0 || triangle_count as u64 > limits.max_outputs {
        return Err(Error::Budget("gem splop B-rep triangles"));
    }
    let bytes = source.vertices.len().checked_mul(std::mem::size_of::<[f64; 2]>()
        + std::mem::size_of::<lamynus_kernel::measurement::BrepFaceUvDerivatives>())
        .and_then(|value| triangle_count.checked_mul(std::mem::size_of::<[[f64; 2]; 3]>())
            .and_then(|other| value.checked_add(other))).ok_or(Error::Overflow("gem splop B-rep memory"))?;
    if bytes as u64 > limits.max_bytes { return Err(Error::Budget("gem splop B-rep memory")); }
    let mut uvs = Vec::new();
    uvs.try_reserve_exact(source.vertices.len()).map_err(|_| Error::Budget("gem splop B-rep UVs"))?;
    for point in &source.vertices {
        let px = (point[0] - session.splop_center_offset[0]) * factor;
        let py = (point[1] - session.splop_center_offset[1]) * factor;
        uvs.push([origin_uv[0] + (d * px - b * py) / det, origin_uv[1] + (-c * px + a * py) / det]);
    }
    let mut triangles = Vec::new();
    triangles.try_reserve_exact(triangle_count).map_err(|_| Error::Budget("gem splop B-rep triangles"))?;
    for face_indices in &source.faces {
        for index in 1..face_indices.len().saturating_sub(1) {
            if triangles.len() as u64 >= limits.max_outputs { return Err(Error::Budget("gem splop B-rep triangles")); }
            triangles.push([uvs[face_indices[0] as usize], uvs[face_indices[index] as usize], uvs[face_indices[index + 1] as usize]]);
        }
    }
    let inside = lamynus_kernel::measurement::brep_face_uv_triangles_inside(brep, face, &triangles, limits)
        .map_err(|error| Error::Io(format!("gem splop B-rep trim: {error}")))?;
    if !inside { return Err(Error::Invalid("non-rigid splop crosses B-rep trim")); }
    let frames = lamynus_kernel::measurement::try_brep_face_uv_derivatives(brep, face, entity.placement, &uvs, limits)
        .map_err(|error| Error::Io(format!("gem splop B-rep UVs: {error}")))?
        .ok_or(Error::Invalid("non-rigid splop outside B-rep face"))?;
    let inverse = lamynus_core::top11::inverse_affine(station.transform)?;
    let mut mesh = source.clone();
    for ((point, original), frame) in mesh.vertices.iter_mut().zip(&source.vertices).zip(frames) {
        let height = (original[2] - session.splop_center_offset[2]) * factor + session.splop.z_offset_mm;
        *point = inverse.point(std::array::from_fn(|axis| frame.point[axis] + frame.normal[axis] * height))?;
    }
    mesh.normals.clear();
    mesh.validate(limits)?;
    Ok(mesh)
}

fn splop_nurbs_station(controller: &Controller, id: ObjectId, surface: &NurbsSurface,
    point: Point3, spec: &GemSpec, params: &SplopParams) -> Result<GemStation> {
    let limits = controller.coordinator.limits();
    let station = splop_station(surface, point, spec, params, limits)?;
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem splop surface"))?;
    let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(entity, limits)? else { return Ok(station) };
    let uv = station.uv.ok_or(Error::Missing("gem splop UV"))?;
    if lamynus_core::rhino_semantics::classify_trim_uv(&trim, uv)? != Some(true) {
        return Err(Error::Invalid("gem splop point is outside trim"));
    }
    if !trim.reversed { return Ok(station); }
    let frame = lamynus_core::surface_kernel::derivatives(surface, uv[0], uv[1], limits)?;
    let normal = lamynus_core::surface_kernel::normal(surface, uv[0], uv[1], limits)?.map(|value| -value);
    lamynus_core::gem_placement::station_on_surface_frame(frame.point, station.tangent, normal, uv,
        spec, params.z_offset_mm, params.rotation_deg, false)
}

// Each source mesh edge is affine in the morph's UV plane. Reject ambiguous
// contact, crossings and holes contained inside a face; never fill a trim hole.
fn validate_splop_mesh_trim(trim: &lamynus_core::rhino_semantics::TrimmedSurface, surface: &NurbsSurface,
    mesh: &lamynus_core::geometry::Mesh, uv: &[[f64; 2]]) -> Result<()> {
    let loops = std::iter::once(&trim.outer).chain(trim.inners.iter());
    let edge_count: usize = loops.clone().map(Vec::len).sum();
    let corners = mesh.faces.iter().try_fold(0usize, |sum, face| sum.checked_add(face.len()))
        .ok_or(Error::Overflow("splop trim work"))?;
    if corners.checked_mul(edge_count).is_none_or(|count| count > 1_000_000) {
        return Err(Error::Budget("splop trim work"));
    }
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let x = (b[0] - a[0]) * (c[1] - a[1]);
        let y = (b[1] - a[1]) * (c[0] - a[0]);
        let scale = a.into_iter().chain(b).chain(c).map(f64::abs).fold(1., f64::max);
        let delta = (b[0] - a[0]).abs() + (b[1] - a[1]).abs() + (c[0] - a[0]).abs() + (c[1] - a[1]).abs();
        let error = 128. * f64::EPSILON * (x.abs() + y.abs() + scale * delta);
        let cross = x - y;
        if !cross.is_finite() || !error.is_finite() || cross.abs() <= error { None }
        else { Some(cross > 0.) }
    };
    for face in &mesh.faces {
        let polygon: Vec<_> = face.iter().map(|index| uv[*index as usize]).collect();
        for i in 0..polygon.len() {
            let a = polygon[i];
            let b = polygon[(i + 1) % polygon.len()];
            if (0..2).any(|axis| surface.periodic[axis]
                && (a[axis] - b[axis]).abs() > (surface.domain[axis][1] - surface.domain[axis][0]) * 0.5) {
                return Err(Error::Unsupported("non-rigid splop across trimmed seam"));
            }
            for boundary in loops.clone() {
                for j in 0..boundary.len() {
                    let c = boundary[j];
                    let d = boundary[(j + 1) % boundary.len()];
                    if (0..2).any(|axis| a[axis].max(b[axis]) < c[axis].min(d[axis])
                        || c[axis].max(d[axis]) < a[axis].min(b[axis])) { continue; }
                    let (Some(ab_c), Some(ab_d), Some(cd_a), Some(cd_b)) =
                        (orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b))
                        else { return Err(Error::Invalid("non-rigid splop touches trim")); };
                    if ab_c != ab_d && cd_a != cd_b { return Err(Error::Invalid("non-rigid splop crosses trim")); }
                }
            }
        }
        for hole in &trim.inners {
            match lamynus_core::rhino_semantics::classify_trim_loop_uv(&polygon, hole[0])? {
                Some(false) => {}
                _ => return Err(Error::Invalid("non-rigid splop covers trim hole")),
            }
        }
    }
    Ok(())
}

/// Upgrade old links only when the unchanged source reproduces the current pose.
fn surface_link_with_frame(controller: &Controller, link: &PlacementLink, spec: &GemSpec,
    current: Transform) -> Result<Option<PlacementLink>> {
    if link.surface_rotation_deg.is_some() { return Ok(Some(link.clone())); }
    let PlacementSource::Surface { id } = link.source else { return Ok(None) };
    let Some(source) = controller.document().entities.get(&id) else { return Ok(None) };
    if source.geometry_revision != link.source_revision || link.uv.is_none() { return Ok(None); }
    let tolerance = controller.document().effective_tolerance()?.absolute_mm;
    for flipped in [false, true] {
        let trial = link.clone().with_surface_frame(0., flipped)?;
        let Some(base) = station_for_surface_link(controller, &trial, spec)? else { continue };
        let dot = |column: usize| (0..3).map(|row| current.0[row][0] * base.transform.0[row][column]).sum::<f64>();
        let angle = dot(1).atan2(dot(0)).to_degrees();
        let candidate = link.clone().with_surface_frame(angle, flipped)?;
        let Some(station) = station_for_surface_link(controller, &candidate, spec)? else { continue };
        let matches = (0..3).all(|row| (0..4).all(|column| {
            let allowed = if column == 3 { tolerance } else { 1e-8 };
            (station.transform.0[row][column] - current.0[row][column]).abs() <= allowed
        }));
        if matches { return Ok(Some(candidate)); }
    }
    Ok(None)
}

// Update a link only if replaying its current recipe reproduces the pre-edit
// frame. Older, stale or otherwise divergent links remain intact.
fn follow_sync_link(session: &GemPlacementSession, controller: &Controller, link: &PlacementLink,
    spec: &GemSpec, before: Transform, after: Transform) -> Result<Option<PlacementLink>> {
    if !link.is_live() { return Ok(None); }
    let id = link.source.object();
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("gem follow curve"))?;
    if entity.geometry_revision != link.source_revision { return Ok(None); }
    let limits = controller.coordinator.limits();
    let baseline = match (&link.source, &entity.geometry) {
        (PlacementSource::Curve { .. }, Geometry::Curve(curve)) => {
            let curve = bake_curve(curve, entity.placement, limits)?;
            let mut station = station_at_arc(&curve, link.arc_length_mm, spec,
                &session.link_params_at_curve(link, controller, &curve, link.arc_length_mm)?, limits)?;
            session.apply_link_surface_pull(&mut station, link, controller)?;
            offset_station_y(&mut station, link.y_offset_mm)?;
            offset_station_tangent(&mut station, link.x_offset_mm)?;
            tilt_curve_station(&mut station, link.tilt_deg)?;
            station
        }
        (PlacementSource::Surface { .. }, _) => {
            let Some(station) = station_for_surface_link(controller, link, spec)? else { return Ok(None) };
            station
        }
        _ => return Ok(None),
    };
    let tolerance = controller.document().effective_tolerance()?.absolute_mm;
    for i in 0..3 {
        for j in 0..4 {
            let allowed = if j == 3 { tolerance } else { 1e-8 };
            if (baseline.transform.0[i][j] - before.0[i][j]).abs() > allowed { return Ok(None); }
        }
    }
    let delta = follow_frame_delta(before, after);
    match link.source {
        PlacementSource::Curve { .. } => Ok(Some(link.clone().with_curve_frame(link.curve_orientation.unwrap_or(session.params.orientation),
            link.spin_deg.unwrap_or(session.params.rotation_deg) + delta)?)),
        PlacementSource::Surface { .. } => Ok(Some(link.clone().with_surface_frame(
            link.surface_rotation_deg.expect("checked surface frame") + delta, link.surface_flipped)?)),
    }
}

fn apply_inserts(session: &GemPlacementSession, controller: &mut Controller) -> Result<()> {
    if !session.curve_row.object_sources.is_empty() {
        return apply_object_pattern(session, controller);
    }
    let layer = controller.gem_layer()?;
    if session.previews_spheres() || !session.curve_prongs.is_empty() {
        controller.ensure_layer_writable(layer)?;
    }
    let mut mutations = Vec::new();
    let row_id = session.edit_row.unwrap_or_else(ObjectId::new);
    let mut old_row = std::collections::BTreeMap::new();
    let mut old_prongs = Vec::new();
    if let Some(id) = session.edit_row {
        for entity in controller.document().entities.values() {
            if let Some(recipe) = curve_row_recipe(entity) && recipe.id == id {
                if recipe.prong {
                    old_prongs.push(entity.id);
                    continue;
                }
                if old_row.insert(recipe.index, entity.id).is_some() {
                    return Err(Error::Invalid("duplicate Gem on Curve row index"));
                }
            }
        }
        if old_row.is_empty() { return Err(Error::Stale("gem curve row")); }
    }
    for plan in &session.plans {
        let source = plan.curve.ok_or(Error::Missing("gem placement source"))?;
        let revision = revision_of(controller, source);
        for station in &plan.stations {
            let existing = old_row.remove(&station.index);
            let mut entity = gem_entity_for(station, layer, controller, &session.material)?;
            let mut record = gem_record(&entity).ok_or(Error::Invalid("gem record"))?;
            if session.previews_spheres() {
                entity.geometry = Geometry::Mesh(lamynus_core::settings::sphere([0.; 3], station.spec.length_mm, 24)?);
                entity.label = "Gem on Curve sphere".to_owned();
            }
            if let Some(id) = existing {
                let old = &controller.document().entities[&id];
                controller.ensure_layer_writable(old.attributes.layer)?;
                record.gem_id = gem_record(old).map_or(GemId(id), |stone| stone.gem_id);
                entity.extensions = old.extensions.clone();
                entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            }
            if session.previews_spheres() {
                entity.extensions.remove(GEM_EXTENSION_SLOT);
            }
            let multi_base = if session.tool == GemPlacementTool::OnCurveMulti {
                let curve = session.curves.iter().find(|(id, _)| *id == source).ok_or(Error::Stale("multi row source"))?;
                let point = lamynus_core::curve_ops::point_at(&curve.1, station.fraction, controller.coordinator.limits())?;
                if session.count_surface_pull {
                    if let Some(entity) = session.curve_row.guide.and_then(|id| controller.document().entities.get(&id)) {
                        if let Geometry::Surface(surface) = &entity.geometry {
                            let limits = controller.coordinator.limits();
                            let surface = bake_surface(surface, entity.placement, limits)?;
                            let trim = count_surface_guide_trim(entity, limits)?;
                            Some(count_surface_guide_orientation(&surface, trim.as_ref(), point, session.count_flip, true, limits)?.0)
                        } else { Some(point) }
                    } else { Some(point) }
                } else { Some(point) }
            } else { None };
            let count_y = if let Some(point) = multi_base {
                let lateral = [station.axis[1] * station.tangent[2] - station.axis[2] * station.tangent[1],
                    station.axis[2] * station.tangent[0] - station.axis[0] * station.tangent[2],
                    station.axis[0] * station.tangent[1] - station.axis[1] * station.tangent[0]];
                (0..3).map(|i| (station.point[i] - point[i]) * lateral[i]).sum()
            } else if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) {
                let count = if session.tool == GemPlacementTool::ListOnCurve { session.list_specs.len() } else { session.count.unwrap_or(plan.stations.len()) };
                let t = if count <= 1 { 0.0 } else if session.tool == GemPlacementTool::OnCurveAdvanced && session.curve_row.mirror {
                    station.index.min(count - 1 - station.index) as f64 / ((count - 1) / 2).max(1) as f64
                } else { station.index as f64 / (count - 1) as f64 };
                session.count_start_y + (session.count_end_y.unwrap_or(session.count_start_y) - session.count_start_y) * t
            } else { 0.0 };
            let count_x = if let Some(point) = multi_base {
                (0..3).map(|i| (station.point[i] - point[i]) * station.tangent[i]).sum()
            } else { 0.0 };
            let mut link = PlacementLink::new(
                record.gem_id,
                PlacementSource::Curve { id: source },
                station.arc_length_mm,
                station.fraction,
                revision,
                plan.params.spacing_mm.max(1.0e-6),
                station.z_offset_mm,
            )?.with_y_offset(count_y)?.with_x_offset(count_x)?;
            if session.tool == GemPlacementTool::OnCurve && !session.curve_row.toward_origin
                && !session.curve_row.tops && !session.curve_row.flipped && session.curve_row.guide.is_none() {
                link = link.with_curve_frame(plan.params.orientation, station.spin_deg)?;
            }
            if matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) {
                link = link.with_curve_frame(plan.params.orientation, station.spin_deg)?.with_tilt(session.count_tilt_deg)?;
                if let Some(guide) = session.curve_row.guide {
                    link = if controller.document().entities.get(&guide).is_some_and(|e| matches!(e.geometry, Geometry::Curve(_))) {
                        link.with_curve_orientation_guide(guide)?
                    } else if controller.document().entities.get(&guide).is_some_and(|e| matches!(e.geometry, Geometry::Surface(_))) {
                        link.with_surface_orientation_guide(guide)?
                    } else { link.with_orientation_guide(guide)? };
                    if link.orientation_guide_is_surface && session.count_surface_pull { link = link.with_surface_pull(true)?; }
                }
            }
            entity.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), link.to_extension()?);
            if session.tool == GemPlacementTool::OnCurve {
                let recipe = CurveRowRecipe {
                    id: row_id, source, index: station.index, prong: false, options: session.curve_row.clone(),
                    spec: session.spec.clone(), end_spec: session.end_spec.clone(),
                    z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg,
                    follow_roll_delta: session.row_rolls.get(&station.index).copied().unwrap_or(0.0),
                    material: session.material.clone(),
                };
                entity.extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1,
                    serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem row recipe"))?)?);
            }
            if let Some(id) = existing {
                let source = controller.document().stamp(id)?;
                mutations.push(Mutation::Geometry { source, geometry: entity.geometry });
                mutations.push(Mutation::Placement { source, placement: entity.placement });
                mutations.push(Mutation::Extensions { source, extensions: entity.extensions });
            } else {
                mutations.push(Mutation::Insert { document: controller.document, entity });
            }
        }
    }
    if !session.curve_prongs.is_empty() {
        let source = session.curves.first().ok_or(Error::Missing("gem row curve"))?.0;
        for (index, mesh) in session.curve_prongs.iter().enumerate() {
            let recipe = CurveRowRecipe {
                id: row_id, source, index, prong: true, options: session.curve_row.clone(),
                spec: session.spec.clone(), end_spec: session.end_spec.clone(),
                z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg,
                follow_roll_delta: 0.0,
                material: session.material.clone(),
            };
            let mut entity = Entity::new("Gem on Curve prong", Geometry::Mesh(mesh.clone()), layer);
            entity.extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1,
                serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem row recipe"))?)?);
            mutations.push(Mutation::Insert { document: controller.document, entity });
        }
    }
    for id in old_row.into_values().chain(old_prongs) {
        controller.ensure_layer_writable(controller.document().entities[&id].attributes.layer)?;
        mutations.push(Mutation::Delete { source: controller.document().stamp(id)? });
    }
    let Some(source) = session.surface_source_id() else {
        if mutations.is_empty() {
            return Err(Error::Missing("gem placement stations"));
        }
        return controller.commit_gem(session.tool.title(), mutations);
    };
    let revision = revision_of(controller, source);
    if session.surface_stations.len() != session.surface_materials.len() {
        return Err(Error::Invalid("gem surface placement materials"));
    }
    for (station, material) in session.surface_stations.iter().zip(&session.surface_materials) {
        let entity = gem_entity_for(station, layer, controller, material)?;
        let record = gem_record(&entity).ok_or(Error::Invalid("gem record"))?;
        let uv = station.uv.unwrap_or([0.5, 0.5]);
        let mut link = PlacementLink::new(
            record.gem_id,
            PlacementSource::Surface { id: source },
            0.0,
            0.0,
            revision,
            station.spec.length_mm.max(1.0e-6),
            station.z_offset_mm,
        )?
        .with_uv(uv)?
        .with_surface_frame(station.spin_deg, station.surface_flipped)?;
        if let Some((_, face, _)) = session.surface_brep_face { link = link.with_surface_face(face)?; }
        let mut entity = entity;
        entity.extensions.insert(
            GEM_PLACEMENT_EXTENSION_SLOT.to_owned(),
            link.to_extension()?,
        );
        mutations.push(Mutation::Insert {
            document: controller.document,
            entity,
        });
    }
    if mutations.is_empty() {
        return Err(Error::Missing("gem placement stations"));
    }
    controller.commit_gem(session.tool.title(), mutations)
}

/// Compose a station with one object occurrence (including nested instances).
pub(crate) fn object_pattern_occurrence(station: &GemStation, width: f64, occurrence: Transform) -> Result<Transform> {
    object_pattern_transform(station, width)?.compose(occurrence)
}

pub(crate) fn object_pattern_transform(station: &GemStation, width: f64) -> Result<Transform> {
    if !width.is_finite() || width <= 0.0 { return Err(Error::Invalid("object pattern width")); }
    let scale = station.spec.length_mm / width;
    station.transform.compose(Transform::scale([scale; 3])?)
}

fn apply_object_pattern(session: &GemPlacementSession, controller: &mut Controller) -> Result<()> {
    let plan = session.plans.first().ok_or(Error::Missing("object on curve stations"))?;
    let source = plan.curve.ok_or(Error::Missing("object on curve source"))?;
    let count = plan.stations.len().checked_mul(session.curve_row.object_sources.len())
        .ok_or(Error::Overflow("object pattern count"))?;
    if count == 0 { return Err(Error::Missing("object on curve stations")); }
    let total = count.checked_add(session.curve_prongs.len()).ok_or(Error::Overflow("object pattern outputs"))?;
    if total as u64 > controller.coordinator.limits().max_outputs { return Err(Error::Budget("object pattern outputs")); }
    let row_id = session.edit_row.unwrap_or_else(ObjectId::new);
    let mut old = std::collections::BTreeMap::new();
    let mut old_prongs = Vec::new();
    if session.edit_row.is_some() {
        for entity in controller.document().entities.values() {
            if let Some(recipe) = curve_row_recipe(entity) && recipe.id == row_id {
                if recipe.prong { old_prongs.push(entity.id); }
                else if old.insert(recipe.index, entity.id).is_some() { return Err(Error::Invalid("duplicate object row index")); }
            }
        }
        if old.is_empty() { return Err(Error::Stale("object curve row")); }
    }
    let mut mutations = Vec::new();
    let mut detached_pave = false;
    for station in &plan.stations {
        let frame = object_pattern_transform(station, session.curve_row.object_width)?;
        for (index, id) in session.curve_row.object_sources.iter().enumerate() {
            let slot = station.index.checked_mul(session.curve_row.object_sources.len()).and_then(|n| n.checked_add(index))
                .ok_or(Error::Overflow("object row index"))?;
            let existing = old.remove(&slot);
            let original = controller.document().entities.get(id).ok_or(Error::Stale("object pattern source"))?;
            controller.ensure_layer_writable(original.attributes.layer)?;
            let label = if original.label.trim().is_empty() { "Object" } else { &original.label };
            let mut entity = Entity::new(label, original.geometry.clone(), original.attributes.layer);
            entity.attributes = original.attributes.clone();
            entity.placement = frame.compose(original.placement)?;
            entity.extensions = original.extensions.clone();
            entity.extensions.remove(GEM_PLACEMENT_EXTENSION_SLOT);
            entity.extensions.remove(CURVE_ROW_SLOT);
            detached_pave |= entity.extensions.remove(lamynus_core::model::GEM_PAVE_FRAME_SLOT).is_some();
            detached_pave |= entity.extensions.remove(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT).is_some();
            if let Some(mut record) = super::gem::entity_record(controller.document(), original) {
                record.gem_id = GemId(existing.unwrap_or(entity.id));
                entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            }
            let recipe = CurveRowRecipe { id: row_id, source, index: slot, prong: false,
                options: session.curve_row.clone(), spec: session.spec.clone(), end_spec: session.end_spec.clone(),
                z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg, follow_roll_delta: 0.0, material: session.material.clone() };
            entity.extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1,
                serde_json::to_string(&recipe).map_err(|_| Error::Invalid("object row recipe"))?)?);
            if let Some(existing) = existing {
                controller.ensure_layer_writable(controller.document().entities[&existing].attributes.layer)?;
                let stamp = controller.document().stamp(existing)?;
                mutations.push(Mutation::Geometry { source: stamp, geometry: entity.geometry });
                mutations.push(Mutation::Placement { source: stamp, placement: entity.placement });
                mutations.push(Mutation::Attributes { source: stamp, attributes: entity.attributes });
                mutations.push(Mutation::Label { source: stamp, label: entity.label });
                mutations.push(Mutation::Extensions { source: stamp, extensions: entity.extensions });
            } else {
                mutations.push(Mutation::Insert { document: controller.document, entity });
            }
        }
    }
    if !session.curve_prongs.is_empty() {
        let layer = controller.gem_layer()?;
        controller.ensure_layer_writable(layer)?;
        for (index, mesh) in session.curve_prongs.iter().enumerate() {
            let recipe = CurveRowRecipe { id: row_id, source, index, prong: true,
                options: session.curve_row.clone(), spec: session.spec.clone(), end_spec: session.end_spec.clone(),
                z_offset: session.params.z_offset_mm, roll: session.params.rotation_deg, follow_roll_delta: 0., material: session.material.clone() };
            let mut entity = Entity::new("Gem on Curve prong", Geometry::Mesh(mesh.clone()), layer);
            entity.extensions.insert(CURVE_ROW_SLOT.to_owned(), Extension::new(1,
                serde_json::to_string(&recipe).map_err(|_| Error::Invalid("gem row recipe"))?)?);
            mutations.push(Mutation::Insert { document: controller.document, entity });
        }
    }
    for id in old.into_values().chain(old_prongs) {
        controller.ensure_layer_writable(controller.document().entities[&id].attributes.layer)?;
        mutations.push(Mutation::Delete { source: controller.document().stamp(id)? });
    }
    controller.commit_gem(session.tool.title(), mutations)?;
    if detached_pave {
        controller.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
            "Object pattern copies do not retain the source Pavé link", None);
    }
    Ok(())
}
/// Build the gem entity (mesh + `lamynus.gem` record) for one station, at the station's frame.
fn gem_entity_for(
    station: &GemStation,
    layer: Option<lamynus_core::identity::LayerId>,
    controller: &Controller,
    material: &str,
) -> Result<Entity> {
    let mesh = build_mesh(&station.spec)?;
    if !mesh.closed {
        return Err(Error::Invalid("gem mesh open"));
    }
    let mut entity = Entity::new(
        format!(
            "{} {}",
            station.spec.shape.label(),
            station.spec.cut.label()
        ),
        controller.gem_geometry(mesh, false)?,
        layer,
    );
    entity.placement = station.transform;
    let mut record = GemRecord::new(station.spec.clone()).with_material(
        &station.spec.asset_key(),
        material,
        super::gem::material_color(material).unwrap_or(DEFAULT_COLOR),
    );
    record.gem_id = GemId(entity.id);
    entity
        .extensions
        .insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
    Ok(entity)
}

fn revision_of(controller: &Controller, id: ObjectId) -> u64 {
    controller
        .document()
        .entities
        .get(&id)
        .map_or(1, |entity| entity.geometry_revision)
}

fn apply_edits(session: &GemPlacementSession, controller: &mut Controller) -> Result<()> {
    if session.tool == GemPlacementTool::Flow
        && (!session.conflicts.is_empty() || session.updates.len() != session.gems.len()
            || session.updates.iter().any(|update| update.station.is_none())
            || session.flow_free_sources.len() != session.flow_free_stations.len()) {
        return Err(Error::Invalid("resolve all gem flow conflicts before applying"));
    }
    let mut mutations = Vec::new();
    let mut flowed_gem_ids = std::collections::BTreeMap::new();
    let mut flowed_gem_frames = std::collections::BTreeMap::new();
    let mut flowed_history_sources = std::collections::BTreeMap::new();
    let mut copied_features = std::collections::BTreeMap::new();
    for ((stamp, _, _), station) in session.flow_free_sources.iter().zip(&session.flow_free_stations) {
        let entity = controller.document().resolve(stamp)?;
        controller.ensure_layer_writable(entity.attributes.layer)?;
        if session.flow_copy {
            let mut copy = Entity::new(&entity.label, entity.geometry.clone(), entity.attributes.layer);
            copy.attributes = entity.attributes.clone();
            copy.placement = station.transform;
            copy.extensions = entity.extensions.clone();
            let mut record = gem_record(entity).ok_or(Error::Missing("gem flow source"))?;
            record.gem_id = GemId(copy.id);
            flowed_gem_ids.insert(stamp.object, record.gem_id);
            flowed_gem_frames.insert(stamp.object, (record.gem_id, station.transform, copy.geometry_revision));
            copy.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT) {
                let mut payload = super::head_commands::HeadPayload::from_extension(extension)
                    .ok_or(Error::Invalid("flow head seat payload"))?;
                let feature = copied_features.entry((stamp.object, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-setting-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.gem_id = format!("gem:{}", record.gem_id.object());
                copy.extensions.insert(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT.to_owned(), payload.extension()?);
            }
            let pair = match (&session.flow_base_curve, &session.target, &session.flow_base_surface, &session.target_surface) {
                (Some((Some(base), _)), Some((target, _)), None, None) => Some((*base, *target)),
                (None, None, Some((Some(base), _)), Some((target, _))) => Some((*base, *target)),
                _ => None,
            };
            let history = if controller.history_record && let Some((base, target)) = pair
                && base != target && base != stamp.object && target != stamp.object {
                use lamynus_core::{geometry::Unit, history::{Recipe, ReplayEnvironment}, request::{Selection, SourceBinding}};
                let document = controller.document();
                let inputs = [("gem", stamp.object), ("base", base), ("target", target)].into_iter()
                    .map(|(role, id)| Ok(SourceBinding { role: role.to_owned(), source: document.stamp(id)?, selection: Selection::Whole }))
                    .collect::<Result<Vec<_>>>()?;
                let recipe = Recipe::new(document.id, lamynus_core::producers::GEM_FLOW_HISTORY_COMMAND, inputs, vec![copy.id], ReplayEnvironment {
                    command_version: 1, solver: "lamynus".to_owned(), solver_version: "1".to_owned(), schema_version: 1,
                    length_unit: Unit::Millimeter, frame: Transform::identity(), tolerance: document.effective_tolerance()?,
                });
                flowed_history_sources.insert(stamp.object, SourceStamp { object: copy.id, generation: copy.generation,
                    geometry_revision: copy.geometry_revision, attributes_revision: copy.attributes_revision, ..*stamp });
                Some(Mutation::History { document: document.id, expected_revision: document.revision,
                    recipe: Box::new(recipe), published: Vec::new() })
            } else { None };
            mutations.push(Mutation::Insert { document: controller.document, entity: copy });
            if let Some(history) = history { mutations.push(history); }
        } else {
            let record = gem_record(entity).ok_or(Error::Missing("gem flow source"))?;
            let revision = entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("gem flow revision"))?;
            flowed_gem_frames.insert(stamp.object, (record.gem_id, station.transform, revision));
            mutations.push(Mutation::Placement { source: *stamp, placement: station.transform });
        }
    }
    for (gem, stamp, placement) in &session.flow_prongs {
        let entity = controller.document().resolve(stamp)?;
        controller.ensure_layer_writable(entity.attributes.layer)?;
        if session.flow_copy {
            use super::settings_commands::ProngPayload;
            use lamynus_core::model::SETTINGS_PRONG_SLOT;
            let mut copy = Entity::new(&entity.label, entity.geometry.clone(), entity.attributes.layer);
            copy.attributes = entity.attributes.clone();
            copy.placement = *placement;
            copy.extensions = entity.extensions.clone();
            let copied_gem = *flowed_gem_ids.get(gem).ok_or(Error::Stale("flow copied gem"))?;
            if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_BEZEL_SLOT) {
                let mut payload = super::head_commands::BezelPayload::from_extension(extension).ok_or(Error::Invalid("flow bezel payload"))?;
                let feature = copied_features.entry((*gem, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-setting-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.gem_id = format!("gem:{}", copied_gem.object());
                copy.extensions.insert(lamynus_core::model::SETTINGS_BEZEL_SLOT.to_owned(), payload.extension()?);
            } else if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_SCALLOP_SLOT) {
                let mut payload = super::head_commands::ScallopPayload::from_extension(extension).ok_or(Error::Invalid("flow scallop payload"))?;
                let feature = copied_features.entry((*gem, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-setting-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.gem_id = format!("gem:{}", copied_gem.object());
                copy.extensions.insert(lamynus_core::model::SETTINGS_SCALLOP_SLOT.to_owned(), payload.extension()?);
            } else if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SLOT) {
                let mut payload = super::head_commands::HeadPayload::from_extension(extension).ok_or(Error::Invalid("flow head payload"))?;
                let feature = copied_features.entry((*gem, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-setting-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.gem_id = format!("gem:{}", copied_gem.object());
                copy.extensions.insert(lamynus_core::model::SETTINGS_HEAD_SLOT.to_owned(), payload.extension()?);
            } else if let Some(extension) = entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT) {
                let _ = extension;
                let (_, gem_placement, gem_revision) = flowed_gem_frames.get(gem).copied().ok_or(Error::Stale("flow copied gem"))?;
                let extension = super::gem_edits::flow_imported_bezel_extension(entity, copied_gem, gem_placement, gem_revision, *placement)?;
                copy.extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), extension);
            } else if let Some(extension) = entity.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT) {
                let mut payload = super::gem_edits::imported_prong_payload(extension)?;
                let feature = copied_features.entry((*gem, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-imported-prong-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.gem_id = copied_gem;
                let json = serde_json::to_string(&payload).map_err(|_| Error::Invalid("flow imported prong metadata"))?;
                copy.extensions.insert(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT.to_owned(), lamynus_core::model::Extension::new(1, json)?);
            } else {
                let mut payload = entity.extension(SETTINGS_PRONG_SLOT).and_then(ProngPayload::from_extension)
                    .ok_or(Error::Invalid("flow prong payload"))?;
                payload.site.anchor_id = copied_gem.to_string();
                let feature = copied_features.entry((*gem, payload.feature_id.clone()))
                    .or_insert_with(|| format!("flow-prong-{}", uuid::Uuid::new_v4()));
                payload.feature_id = feature.clone();
                payload.prong_id = payload.site.stable_id();
                copy.extensions.insert(SETTINGS_PRONG_SLOT.to_owned(), payload.extension()?);
            }
            let history = if let Some(target_gem) = flowed_history_sources.get(gem) {
                use lamynus_core::{geometry::Unit, history::{Recipe, ReplayEnvironment}, request::{Selection, SourceBinding}};
                let document = controller.document();
                let inputs = [("source_gem", document.stamp(*gem)?), ("target_gem", *target_gem), ("setting", *stamp)]
                    .into_iter().map(|(role, source)| SourceBinding { role: role.to_owned(), source, selection: Selection::Whole }).collect();
                let mut recipe = Recipe::new(document.id, lamynus_core::producers::GEM_FLOW_SETTING_HISTORY_COMMAND, inputs, vec![copy.id], ReplayEnvironment {
                    command_version: 1, solver: "lamynus".to_owned(), solver_version: "1".to_owned(), schema_version: 1,
                    length_unit: Unit::Millimeter, frame: Transform::identity(), tolerance: document.effective_tolerance()?,
                });
                let reference = document.entities.get(gem).ok_or(Error::Stale("flow setting gem"))?.placement;
                let spec = gem_record(document.entities.get(gem).ok_or(Error::Stale("flow setting gem"))?)
                    .ok_or(Error::Stale("flow setting gem"))?.spec;
                recipe.parameters.insert("reference".to_owned(), lamynus_core::request::Value::Text(
                    serde_json::to_string(&reference).map_err(|_| Error::Invalid("flow setting reference"))?));
                recipe.parameters.insert("body_reference".to_owned(), lamynus_core::request::Value::Text(
                    serde_json::to_string(&entity.placement).map_err(|_| Error::Invalid("flow setting body reference"))?));
                recipe.parameters.insert("reference_spec".to_owned(), lamynus_core::request::Value::Text(
                    serde_json::to_string(&spec).map_err(|_| Error::Invalid("flow setting reference size"))?));
                Some(Mutation::History { document: document.id, expected_revision: document.revision, recipe: Box::new(recipe), published: Vec::new() })
            } else { None };
            mutations.push(Mutation::Insert { document: controller.document, entity: copy });
            if let Some(history) = history { mutations.push(history); }
        } else {
            if entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some() {
                let (gem_id, gem_placement, gem_revision) = flowed_gem_frames.get(gem).copied().ok_or(Error::Stale("flow gem"))?;
                let extension = super::gem_edits::flow_imported_bezel_extension(entity, gem_id, gem_placement, gem_revision, *placement)?;
                let mut extensions = entity.extensions.clone();
                extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), extension);
                mutations.push(Mutation::Extensions { source: *stamp, extensions });
            }
            mutations.push(Mutation::Placement { source: *stamp, placement: *placement });
        }
    }
    if session.tool == GemPlacementTool::Flow && !session.flow_copy {
        use lamynus_core::{request::Value, result::{ConversionReport, PublishedResult, ResultStatus}};
        let document = controller.document();
        let mut recipes = Vec::new();
        let mut published = Vec::new();
        for (id, revision, staged) in &session.follow_control_history {
            let entity = document.entities.get(id).ok_or(Error::Stale("flow gem History"))?;
            let current = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner))
                .ok_or(Error::Stale("flow gem History"))?;
            if current.id != staged.id || current.revision != *revision || current.policy.lock
                || current.state != lamynus_core::history::EvaluationState::Clean { return Err(Error::Stale("flow gem History")); }
            let mut recipe = staged.clone();
            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("flow gem History revision"))?;
            published.push((*id, PublishedResult { operation: recipe.command.clone(),
                geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("flow gem revision"))?,
                geometry_snapshot: entity.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                conversion: ConversionReport::identity(entity.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
            recipes.push(Box::new(recipe));
        }
        for (id, revision, staged) in &session.follow_setting_history {
            let body = document.entities.get(id).ok_or(Error::Stale("flow setting History"))?;
            let current = document.history.owner(*id).and_then(|owner| document.history.recipes.get(&owner))
                .ok_or(Error::Stale("flow setting History"))?;
            if current.id != staged.id || current.revision != *revision || current.policy.lock
                || current.state != lamynus_core::history::EvaluationState::Clean { return Err(Error::Stale("flow setting History")); }
            let (gem, _, placement) = session.flow_prongs.iter().find(|(_, source, _)| source.object == *id)
                .ok_or(Error::Stale("flow setting preview"))?;
            let station = session.flow_free_stations.iter().find(|station| station.gem.is_some_and(|value| value.object() == *gem))
                .ok_or(Error::Stale("flow setting gem"))?;
            let local = lamynus_core::top11::inverse_affine(station.transform)?.compose(*placement)?;
            let mut recipe = staged.clone();
            let input = recipe.inputs.first_mut().ok_or(Error::Stale("flow setting input"))?;
            if input.source.object != *gem || input.role != "gem" { return Err(Error::Stale("flow setting input")); }
            input.source = document.stamp(*gem)?;
            input.source.geometry_revision = input.source.geometry_revision.checked_add(1).ok_or(Error::Overflow("flow gem revision"))?;
            recipe.parameters.insert("local".to_owned(), Value::Text(serde_json::to_string(&local)
                .map_err(|_| Error::Invalid("flow setting frame"))?));
            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("flow setting History revision"))?;
            published.push((*id, PublishedResult { operation: recipe.command.clone(),
                geometry_revision: body.geometry_revision.checked_add(1).ok_or(Error::Overflow("flow setting revision"))?,
                geometry_snapshot: body.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                conversion: ConversionReport::identity(body.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
            recipes.push(Box::new(recipe));
        }
        if !recipes.is_empty() {
            mutations.push(Mutation::HistoryUpdate { document: document.id, expected_revision: document.revision, recipes, published });
        }
    }
    #[cfg(feature = "occt-brep")]
    let mut guards = Vec::new();
    #[cfg(feature = "occt-brep")]
    let mut proofs = Vec::new();
    let mut detached_pave = false;
    for update in &session.updates {
        let entity = controller
            .document()
            .entities
            .get(&update.gem)
            .ok_or(Error::Stale("gem placement target"))?
            .clone();
        controller.ensure_layer_writable(entity.attributes.layer)?;
        if (session.tool == GemPlacementTool::Splop && session.splop_copy)
            || (session.tool == GemPlacementTool::Flow && session.flow_copy) {
            let Some(station) = &update.station else { continue };
            let factor = if session.tool == GemPlacementTool::Flow { 1. } else { session.splop_radii[1] / session.splop_radii[0] };
            let (geometry, definition, evidence) = if let Some(mesh) = &update.mesh {
                (Geometry::Mesh(mesh.clone()), None, None)
            } else { scaled_splop_geometry(controller, &entity.geometry, factor)? };
            let mut copy = Entity::new(&entity.label, geometry, entity.attributes.layer);
            #[cfg(feature = "occt-brep")]
            if let Some((guard, proof, storage)) = evidence {
                guards.push(guard);
                proofs.push((copy.id, proof, storage));
            }
            #[cfg(not(feature = "occt-brep"))]
            let _ = evidence;
            copy.attributes = entity.attributes.clone();
            copy.placement = station.transform;
            copy.extensions = entity.extensions.clone();
            copy.extensions.remove(CURVE_ROW_SLOT);
            copy.extensions.remove(lamynus_core::model::GEM_SPLOP_MORPH_SLOT);
            if let Some(mesh) = &update.mesh {
                let extension = if session.tool == GemPlacementTool::Flow {
                    rebound_splop_morph_extension(&entity, mesh, station.transform, controller.coordinator.limits())?
                } else { splop_morph_extension(session, controller, update.gem, mesh, station.transform)? };
                copy.extensions.insert(lamynus_core::model::GEM_SPLOP_MORPH_SLOT.to_owned(), extension);
            }
            detached_pave |= copy.extensions.remove(lamynus_core::model::GEM_PAVE_FRAME_SLOT).is_some();
            detached_pave |= copy.extensions.remove(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT).is_some();
            let mut record = super::gem::entity_record(controller.document(), &entity).ok_or(Error::Missing("gem splop source"))?;
            record.gem_id = GemId(copy.id);
            record.spec = station.spec.clone();
            if let Some(carat) = &mut record.carat {
                *carat *= factor.powi(3);
                if !carat.is_finite() { return Err(Error::Invalid("gem splop carat")); }
            }
            copy.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            let mut link = update.link.clone();
            link.gem = record.gem_id;
            copy.extensions.insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), link.to_extension()?);
            if let Some(definition) = definition {
                mutations.push(Mutation::DefinitionInsert { document: controller.document,
                    expected_revision: controller.document().revision, definition: Box::new(definition), instances: vec![copy] });
            } else {
                mutations.push(Mutation::Insert { document: controller.document, entity: copy });
            }
            continue;
        }
        let source = controller.document().stamp(update.gem)?;
        if let Some(station) = &update.station {
            if matches!(session.tool, GemPlacementTool::RefreshLinks | GemPlacementTool::Flow) && let Some(mesh) = &update.mesh {
                mutations.push(Mutation::Geometry { source, geometry: Geometry::Mesh(mesh.clone()) });
            }
            if session.tool == GemPlacementTool::Splop {
                let factor = session.splop_radii[1] / session.splop_radii[0];
                if let Some(mesh) = &update.mesh {
                    mutations.push(Mutation::Geometry { source, geometry: Geometry::Mesh(mesh.clone()) });
                } else if (factor - 1.).abs() > f64::EPSILON || matches!(entity.geometry, Geometry::Instance(_)) {
                    let (geometry, definition, evidence) = scaled_splop_geometry(controller, &entity.geometry, factor)?;
                    #[cfg(feature = "occt-brep")]
                    if let Some((guard, proof, storage)) = evidence {
                        guards.push(guard);
                        proofs.push((update.gem, proof, storage));
                    }
                    #[cfg(not(feature = "occt-brep"))]
                    let _ = evidence;
                    if let Some(definition) = definition {
                        mutations.push(Mutation::DefinitionInsert { document: controller.document,
                            expected_revision: controller.document().revision, definition: Box::new(definition), instances: Vec::new() });
                    }
                    mutations.push(Mutation::Geometry { source, geometry });
                }
            }
            mutations.push(Mutation::Placement {
                source,
                placement: station.transform,
            });
        }
        let mut extensions = entity.extensions.clone();
        if matches!(session.tool, GemPlacementTool::RefreshLinks | GemPlacementTool::Flow) && let (Some(station), Some(mesh)) = (&update.station, &update.mesh) {
            extensions.insert(lamynus_core::model::GEM_SPLOP_MORPH_SLOT.to_owned(),
                rebound_splop_morph_extension(&entity, mesh, station.transform, controller.coordinator.limits())?);
        }
        if session.tool == GemPlacementTool::Splop && let Some(station) = &update.station {
            extensions.remove(lamynus_core::model::GEM_SPLOP_MORPH_SLOT);
            if let Some(mesh) = &update.mesh {
                extensions.insert(lamynus_core::model::GEM_SPLOP_MORPH_SLOT.to_owned(),
                    splop_morph_extension(session, controller, update.gem, mesh, station.transform)?);
            }
            let mut record = super::gem::entity_record(controller.document(), &entity).ok_or(Error::Missing("gem splop source"))?;
            if gem_record(&entity).is_none() { record.gem_id = GemId(entity.id); }
            record.spec = station.spec.clone();
            if let Some(carat) = &mut record.carat {
                *carat *= (session.splop_radii[1] / session.splop_radii[0]).powi(3);
                if !carat.is_finite() { return Err(Error::Invalid("gem splop carat")); }
            }
            extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
        }
        extensions.insert(
            GEM_PLACEMENT_EXTENSION_SLOT.to_owned(),
            update.link.to_extension()?,
        );
        mutations.push(Mutation::Extensions { source, extensions });
    }
    if mutations.is_empty() {
        return Err(Error::Missing("gem placement updates"));
    }
    #[cfg(feature = "occt-brep")]
    controller.commit_gem_with_guards(session.tool.title(), mutations,
        (!guards.is_empty()).then_some(guards.as_mut_slice()))?;
    #[cfg(not(feature = "occt-brep"))]
    controller.commit_gem(session.tool.title(), mutations)?;
    #[cfg(feature = "occt-brep")]
    for (id, proof, storage) in proofs {
        if let Err(error) = controller.retain_published_brep_proof(id, proof, storage) {
            controller.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
                &format!("Could not retain BRep save evidence: {error}"), None);
        }
    }
    if detached_pave {
        controller.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
            "Copied gems were detached from their original Pavé layout", None);
    }
    for reason in &session.conflicts {
        controller.events.emit(
            crate::command_events::EventKind::Warn,
            session.tool.command(),
            reason.as_str(),
            None,
        );
    }
    Ok(())
}

#[cfg(feature = "occt-brep")]
pub(super) type SplopBrepEvidence = (lamynus_core::transaction::ExternalMemoryReservation,
    lamynus_kernel::brep::TopologyAttestation, lamynus_core::transaction::ExternalMemoryReservation);
#[cfg(not(feature = "occt-brep"))]
pub(super) type SplopBrepEvidence = ();

pub(super) fn scaled_splop_geometry(controller: &Controller, geometry: &Geometry, factor: f64)
    -> Result<(Geometry, Option<lamynus_core::model::Definition>, Option<SplopBrepEvidence>)> {
    if !factor.is_finite() || factor <= 0. { return Err(Error::Invalid("gem splop scale")); }
    if let Geometry::Instance(id) = geometry {
        let source = controller.document().definitions.get(id).ok_or(Error::Stale("gem splop definition"))?;
        let mut gem_members = source.members.iter().filter(|member| gem_record(member).is_some());
        let gem = gem_members.next().ok_or(Error::Missing("gem definition member"))?;
        if gem_members.next().is_some() { return Err(Error::Invalid("multiple gem definition members")); }
        let inverse = lamynus_core::top11::inverse_affine(gem.placement)?;
        let scale = Transform::scale([factor; 3])?;
        let mut members = Vec::with_capacity(source.members.len());
        for original in &source.members {
            let mut member = original.clone();
            member.id = ObjectId::new();
            member.creation_order = None;
            member.placement = scale.compose(inverse)?.compose(original.placement)?;
            if let Some(mut record) = gem_record(original) {
                record.gem_id = GemId(member.id);
                record.spec = scale_gem_spec(&record.spec, factor)?;
                if let Some(carat) = &mut record.carat {
                    *carat *= factor.powi(3);
                    if !carat.is_finite() { return Err(Error::Invalid("gem splop carat")); }
                }
                member.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            }
            members.push(member);
        }
        let definition = lamynus_core::model::Definition::new(format!("{} · Splop", source.label), members);
        return Ok((Geometry::Instance(definition.id), Some(definition), None));
    }
    if (factor - 1.).abs() <= f64::EPSILON { return Ok((geometry.clone(), None, None)); }
    #[cfg(feature = "occt-brep")]
    if let Geometry::Brep(source) = geometry {
        let transform = Transform::scale([factor; 3])?;
        let candidate = lamynus_kernel::transform_ops::transform_brep(
            source, &transform, lamynus_kernel::creation::DEFAULT_DEFLECTION_MM, controller.coordinator.limits(),
        ).map_err(|error| Error::Io(format!("gem splop B-rep scaling: {error}")))?;
        let (source, guard, proof, storage) = controller.reserve_attested_brep_candidate(candidate)?;
        return Ok((Geometry::Brep(source), None, Some((guard, proof, storage))));
    }
    let Geometry::Mesh(mut mesh) = geometry.clone() else { return Err(Error::Unsupported("scaled splop requires a mesh gemstone")); };
    for point in &mut mesh.vertices {
        for coordinate in point { *coordinate *= factor; }
    }
    Ok((Geometry::Mesh(mesh), None, None))
}

fn apply_guides(session: &GemPlacementSession, controller: &mut Controller) -> Result<()> {
    if session.guide_curves.is_empty() && session.guide_points.is_empty() {
        return if session.tool == GemPlacementTool::Guides && !session.guide_sources.is_empty() {
            Ok(())
        } else { Err(Error::Missing("gem placement guides")) };
    }
    let layer = controller.gem_layer()?;
    controller.ensure_layer_writable(layer)?;
    let mut mutations = Vec::new();
    let mut horizontal_ids = Vec::new();
    let mut vertical_ids = Vec::new();
    for (label, curve) in &session.guide_curves {
        let entity = Entity::new(label.clone(), Geometry::Curve(curve.clone()), layer);
        if label == "Gem horizontal prong line" { horizontal_ids.push(entity.id); }
        if label == "Gem vertical prong line" { vertical_ids.push(entity.id); }
        mutations.push(Mutation::Insert {
            document: controller.document,
            entity,
        });
    }
    for (name, ids) in [("Gem horizontal prong lines", horizontal_ids), ("Gem vertical prong lines", vertical_ids)] {
        if !ids.is_empty() {
            mutations.push(Mutation::GroupCreate { document: controller.document,
                expected_revision: controller.document().revision, group: Box::new(Group::new(name, ids)) });
        }
    }
    let mut point_ids = Vec::with_capacity(session.guide_points.len());
    for point in &session.guide_points {
        let entity = Entity::new("Gem prong point", Geometry::Point(*point), layer);
        point_ids.push(entity.id);
        mutations.push(Mutation::Insert { document: controller.document, entity });
    }
    if !point_ids.is_empty() {
        mutations.push(Mutation::GroupCreate { document: controller.document,
            expected_revision: controller.document().revision,
            group: Box::new(Group::new("Gem prong points", point_ids)) });
    }
    controller.commit_gem(session.tool.title(), mutations)
}

#[cfg(test)]
mod picker_tests {
    use super::*;

    #[test]
    fn nonrigid_splop_trim_refuses_crossings_and_enclosed_holes() {
        use lamynus_core::rhino_semantics::TrimmedSurface;
        let limits = lamynus_core::budget::Limits::default();
        let surface = lamynus_core::surface_kernel::plane([0.; 3], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits).unwrap();
        let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            inners: vec![vec![[0.45, 0.45], [0.55, 0.45], [0.55, 0.55], [0.45, 0.55]]], reversed: false };
        let mesh = lamynus_core::geometry::Mesh { vertices: vec![[0.; 3]; 3], faces: vec![vec![0, 1, 2]],
            normals: vec![], colors: vec![], corner_uvs: vec![] };
        assert!(validate_splop_mesh_trim(&trim, &surface, &mesh, &[[0.1, 0.1], [0.3, 0.1], [0.1, 0.3]]).is_ok());
        assert!(validate_splop_mesh_trim(&trim, &surface, &mesh, &[[0.1, 0.1], [0.9, 0.1], [0.5, 0.9]]).is_err());
        assert!(validate_splop_mesh_trim(&trim, &surface, &mesh, &[[0.3, 0.5], [0.7, 0.5], [0.7, 0.7]]).is_err());
    }

    #[test]
    fn nonrigid_splop_uses_the_preview_mesh_in_the_committed_copy() {
        let limits = lamynus_core::budget::Limits::default();
        let surface = lamynus_core::surface_kernel::plane([0., 0., 5.], [1., 0., 0.], [0., 1., 0.], 100., 100., &limits).unwrap();
        let surface = Entity::new("surface", Geometry::Surface(surface), None);
        let surface_id = surface.id;
        let target_surface = lamynus_core::surface_kernel::plane([0., 0., 10.], [1., 0., 0.], [0., 1., 0.], 100., 100., &limits).unwrap();
        let target_surface = Entity::new("flow target", Geometry::Surface(target_surface), None);
        let target_id = target_surface.id;
        let mut gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
        let gem_id = gem.id;
        gem.placement = Transform::translation([30., 30., 0.]);
        let mut document = lamynus_core::model::Document::with_template_tolerance("nonrigid splop");
        for entity in [surface, target_surface, gem] { document.entities.insert(entity.id, entity); }
        let mut controller = Controller::new(document, limits).unwrap();
        controller.select_objects(&[gem_id, surface_id]).unwrap();
        controller.dispatch(SPLOP, super::super::InvocationOrigin::Cmd).unwrap();
        controller.submit("Rigid=No").unwrap();
        #[cfg(feature = "occt-brep")]
        {
            let ray = lamynus_scene::camera::Ray { origin: [40., 40., 20.], direction: [0., 0., -1.] };
            controller.gem_splop_hover(Some(ray));
            let session = controller.gem_placement_session().unwrap();
            let hovered = session.preview_stations().next().unwrap();
            let hover_mesh = session.preview_mesh_for_station(hovered).unwrap().clone();
            controller.gem_splop_click(ray).unwrap();
            let session = controller.gem_placement_session().unwrap();
            let clicked = session.preview_stations().next().unwrap();
            let click_mesh = session.preview_mesh_for_station(clicked).unwrap();
            assert!(hover_mesh.vertices.iter().zip(&click_mesh.vertices).all(|(a, b)|
                (0..3).all(|axis| (a[axis] - b[axis]).abs() < 1e-7)));
        }
        let session = controller.gem_placement_session().unwrap();
        let station = session.preview_stations().next().unwrap();
        let expected_mesh = session.preview_mesh_for_station(station).unwrap().clone();
        let expected_placement = station.transform;
        controller.submit("").unwrap();
        let copy = controller.document().entities.values().find(|entity| entity.id != gem_id && gem_record(entity).is_some()).unwrap();
        assert_eq!(copy.placement, expected_placement);
        assert_eq!(copy.geometry, Geometry::Mesh(expected_mesh));
        let link = PlacementLink::from_extension(copy.extension(GEM_PLACEMENT_EXTENSION_SLOT).unwrap()).unwrap();
        assert_eq!(link.state, lamynus_core::gem_placement::LinkState::Active);
        assert!(link.surface_deformed);
        let recipe = read_splop_morph_recipe(copy, &limits).unwrap();
        let serialized = serde_json::to_string(&recipe).unwrap();
        let restored: SplopMorphRecipe = serde_json::from_str(&serialized).unwrap();
        let Geometry::Mesh(output_mesh) = &copy.geometry else { panic!("expected splop mesh") };
        assert_eq!(restored.output_digest, splop_output_digest(output_mesh, copy.placement).unwrap());
        let mut edited_mesh = output_mesh.clone();
        edited_mesh.vertices[0][0] += 0.1;
        assert_ne!(restored.output_digest, splop_output_digest(&edited_mesh, copy.placement).unwrap());
        let copy_id = copy.id;
        let before_geometry = copy.geometry.clone();
        let before_placement = copy.placement;
        controller.select_objects(&[copy_id]).unwrap();
        controller.dispatch(REFRESH_LINKS, super::super::InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let after = &controller.document().entities[&copy_id];
        assert_eq!(after.geometry, before_geometry);
        assert_eq!(after.placement, before_placement);
        assert_eq!(PlacementLink::from_extension(after.extension(GEM_PLACEMENT_EXTENSION_SLOT).unwrap()).unwrap().state,
            lamynus_core::gem_placement::LinkState::Active);
        controller.select_objects(&[copy_id, target_id]).unwrap();
        controller.dispatch(FLOW, super::super::InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 1);
        controller.submit("").unwrap();
        let flowed = &controller.document().entities[&copy_id];
        let flowed_link = PlacementLink::from_extension(flowed.extension(GEM_PLACEMENT_EXTENSION_SLOT).unwrap()).unwrap();
        assert_eq!(flowed_link.source, PlacementSource::Surface { id: target_id });
        assert!(flowed_link.surface_deformed);
        let Geometry::Mesh(flowed_mesh) = &flowed.geometry else { panic!("expected flowed mesh") };
        let recipe = read_splop_morph_recipe(flowed, &limits).unwrap();
        assert_eq!(recipe.output_digest, splop_output_digest(flowed_mesh, flowed.placement).unwrap());
        controller.undo().unwrap();
        assert_eq!(controller.document().entities[&copy_id].placement, before_placement);
        controller.select_objects(&[copy_id]).unwrap();
        controller.numeric_move([1., 0., 0.]).unwrap();
        let moved = controller.document().entities[&copy_id].placement;
        controller.dispatch(REFRESH_LINKS, super::super::InvocationOrigin::Cmd).unwrap();
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), 0);
        controller.submit("").unwrap();
        let conflicted_entity = &controller.document().entities[&copy_id];
        assert_eq!(conflicted_entity.placement, moved);
        assert_eq!(PlacementLink::from_extension(conflicted_entity.extension(GEM_PLACEMENT_EXTENSION_SLOT).unwrap()).unwrap().state,
            lamynus_core::gem_placement::LinkState::Conflict);
        controller.undo().unwrap();
        controller.undo().unwrap();
        controller.undo().unwrap();
        controller.undo().unwrap();
        assert!(!controller.document().entities.contains_key(&copy_id));
    }

    #[test]
    fn splop_reference_center_pick_uses_the_gem_frame() {
        let mut gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
        gem.placement = Transform([[0., -1., 0., 30.], [1., 0., 0., 30.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let id = gem.id;
        let mut document = lamynus_core::model::Document::with_template_tolerance("splop center");
        document.entities.insert(id, gem);
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(SPLOP, super::super::InvocationOrigin::Cmd).unwrap();
        controller.request_gem_builder_pick(GemBuilderPick::SplopCenter).unwrap();
        controller.gem_splop_reference_center([28., 31., 0.]).unwrap();
        let offset = controller.gem_placement_session().unwrap().splop_center_offset;
        assert!((offset[0] - 1.).abs() < 1e-9 && (offset[1] - 2.).abs() < 1e-9 && offset[2].abs() < 1e-9);
    }

    #[test]
    fn object_pattern_bounds_include_all_placed_sources_and_guard_identity() {
        use lamynus_core::model::Document;
        let line = |name, start, end| Entity::new(name, Geometry::Curve(Curve::Line {
            start, end, domain: [0., 1.],
        }), None);
        let row = line("row", [-10., 10., 0.], [10., 10., 0.]);
        let first = line("first", [-1., 0., 0.], [1., 0., 0.]);
        let mut second = line("second", [0., 1., 0.], [2., 1., 0.]);
        second.placement = Transform::translation([3., 0., 0.]);
        let ids = [row.id, first.id, second.id];
        let mut document = Document::with_template_tolerance("object pattern");
        for entity in [row, first, second] { document.entities.insert(entity.id, entity); }
        let controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        let (stamps, width) = object_pattern_sources(&controller, &ids[1..], ids[0]).unwrap();
        assert_eq!(stamps.iter().map(|stamp| stamp.object).collect::<Vec<_>>(), ids[1..]);
        assert!((width - 6.).abs() < 1e-8);
        let rotate = Transform([[0., -1., 0., 0.], [1., 0., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let (projected_stamps, projected_width) = object_pattern_sources_projected(&controller, &ids[1..], ids[0], rotate).unwrap();
        assert_eq!(projected_stamps, stamps);
        assert!((projected_width - 1.).abs() < 1e-8);
        assert!(object_pattern_sources(&controller, &[ids[0]], ids[0]).is_err());
        assert!(object_pattern_sources(&controller, &[ids[1], ids[1]], ids[0]).is_err());
    }

    #[test]
    fn object_pattern_measures_rotated_line_in_world_coordinates() {
        use lamynus_core::model::Document;
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0., 10., 0.], end: [20., 10., 0.], domain: [0., 1.],
        }), None);
        let mut pattern = Entity::new("rotated", Geometry::Curve(Curve::Line {
            start: [-1., -1., 0.], end: [1., 1., 0.], domain: [0., 1.],
        }), None);
        let c = std::f64::consts::FRAC_1_SQRT_2;
        pattern.placement = Transform([[c, c, 0., 0.], [-c, c, 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let ids = [row.id, pattern.id];
        let mut document = Document::with_template_tolerance("rotated object pattern");
        for entity in [row, pattern] { document.entities.insert(entity.id, entity); }
        let controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        let (_, width) = object_pattern_sources(&controller, &ids[1..], ids[0]).unwrap();
        assert!((width - 2.0 * 2.0_f64.sqrt()).abs() < 1e-8);
    }

    #[test]
    fn object_pattern_analytic_arc_bounds_use_angle_domain_and_affine_placement() {
        let curve = Curve::Circle {
            center: [1., 2., 0.], x: [1., 0., 0.], y: [0., 1., 0.], radius: 2.,
            domain: [10., 20.], angle_domain: Some([0., std::f64::consts::FRAC_PI_2]),
        };
        // X = 8 + 2 cos(t) + 4 sin(t), whose interior maximum is 8 + sqrt(20).
        let placement = Transform([[1., 2., 0., 3.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let (lo, hi) = analytic_curve_x_bounds(&curve, placement, &Default::default()).unwrap().unwrap();
        assert!((lo - 10.).abs() < 1e-10);
        assert!((hi - (8. + 20_f64.sqrt())).abs() < 1e-10);
        // A complementary arc has neither the maximum nor the minimum above.
        let mut arc = curve;
        if let Curve::Circle { angle_domain, .. } = &mut arc { *angle_domain = Some([0., 0.2]); }
        let (lo, hi) = analytic_curve_x_bounds(&arc, placement, &Default::default()).unwrap().unwrap();
        assert!((lo - 10.).abs() < 1e-10);
        assert!((hi - (8. + 2. * 0.2_f64.cos() + 4. * 0.2_f64.sin())).abs() < 1e-10);
    }

    #[test]
    fn object_pattern_degree_one_nurbs_uses_source_knots_and_trimmed_domain() {
        let mut nurbs = lamynus_core::geometry::NurbsCurve {
            degree: 1, poles: vec![[0.,0.,0.], [10.,0.,0.], [0.,0.,0.]],
            weights: vec![1.,1.,1.], knots: vec![0.,0.,0.0001,1.,1.],
            domain: [0.00005, 0.5], periodic: false, reversed: false, seam: None,
        };
        let placement = Transform([[2.,0.,0.,1.], [0.,1.,0.,0.], [0.,0.,1.,0.], [0.,0.,0.,1.]]);
        for reversed in [false, true] {
            nurbs.reversed = reversed;
            let (lo, hi) = analytic_curve_x_bounds(&Curve::Nurbs(nurbs.clone()), placement, &Default::default()).unwrap().unwrap();
            assert!((lo - 11.).abs() < 1e-8, "{lo}");
            assert!((hi - 21.).abs() < 1e-8, "{hi}");
        }
        nurbs.weights[0] = 2.;
        let (lo, hi) = analytic_curve_x_bounds(&Curve::Nurbs(nurbs.clone()), placement, &Default::default()).unwrap().unwrap();
        assert!((lo - (1. + 20. / 3.)).abs() < 1e-8, "{lo}");
        assert!((hi - 21.).abs() < 1e-8, "{hi}");
        nurbs.weights[0] = 1.;
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0.,10.,0.], end: [50.,10.,0.], domain: [0.,1.],
        }), None);
        let mut pattern = Entity::new("pattern", Geometry::Curve(Curve::Nurbs(nurbs.clone())), None);
        pattern.placement = placement;
        let (row_id, pattern_id) = (row.id, pattern.id);
        let mut document = lamynus_core::model::Document::with_template_tolerance("NURBS pattern");
        for entity in [row, pattern] { document.entities.insert(entity.id, entity); }
        let controller = Controller::new(document, Default::default()).unwrap();
        let (_, width) = object_pattern_sources(&controller, &[pattern_id], row_id).unwrap();
        assert!((width - 10.).abs() < 1e-8, "{width}");
        // A repeated knot can be discontinuous; both one-sided span limits matter.
        nurbs.poles.insert(2, [3.,0.,0.]);
        nurbs.weights.insert(2, 1.);
        nurbs.knots.insert(3, 0.0001);
        let (lo, hi) = analytic_curve_x_bounds(&Curve::Nurbs(nurbs.clone()), placement, &Default::default()).unwrap().unwrap();
        assert!((lo - (1. + 6. * (1. - (0.5 - 0.0001) / 0.9999))).abs() < 1e-8);
        assert!((hi - 21.).abs() < 1e-8);
        nurbs.domain = [0., 0.0001];
        let (lo, hi) = analytic_curve_x_bounds(&Curve::Nurbs(nurbs.clone()), placement, &Default::default()).unwrap().unwrap();
        assert!((lo - 1.).abs() < 1e-8 && (hi - 21.).abs() < 1e-8);
        nurbs.poles[2] = [100., 0., 0.];
        let curve = Curve::Nurbs(nurbs);
        let (lo, hi) = analytic_curve_x_bounds(&curve, placement, &Default::default()).unwrap().unwrap();
        for fraction in [0., 1.] {
            let x = placement.point(lamynus_core::curve_ops::point_at(&curve, fraction, &Default::default()).unwrap()).unwrap()[0];
            assert!(x >= lo - 1e-8 && x <= hi + 1e-8);
        }
        assert!(lo <= 1. && hi >= 21.);
    }

    #[test]
    fn object_pattern_uses_arc_source_for_width() {
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0., 10., 0.], end: [20., 10., 0.], domain: [0., 1.],
        }), None);
        let mut arc = Entity::new("arc", Geometry::Curve(Curve::Circle {
            center: [1., 2., 0.], x: [1., 0., 0.], y: [0., 1., 0.], radius: 2.,
            domain: [10., 20.], angle_domain: Some([0., std::f64::consts::FRAC_PI_2]),
        }), None);
        arc.placement = Transform([[1., 2., 0., 3.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let ids = [row.id, arc.id];
        let mut document = lamynus_core::model::Document::with_template_tolerance("arc pattern");
        for entity in [row, arc] { document.entities.insert(entity.id, entity); }
        let controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        let (_, width) = object_pattern_sources(&controller, &ids[1..], ids[0]).unwrap();
        assert!((width - (20_f64.sqrt() - 2.)).abs() < 1e-10);
    }

    #[test]
    fn object_pattern_polycurve_uses_all_analytic_segments() {
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0., 10., 0.], end: [20., 10., 0.], domain: [0., 1.],
        }), None);
        let mut pattern = Entity::new("polycurve", Geometry::Curve(Curve::Polycurve {
            reversed: true,
            segments: vec![
                Curve::Line { start: [-1., 0., 0.], end: [2., 0., 0.], domain: [0., 1.] },
                Curve::Polycurve { reversed: false, segments: vec![Curve::Circle {
                    center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.], radius: 2.,
                    domain: [0., std::f64::consts::FRAC_PI_2], angle_domain: None,
                }] },
            ],
        }), None);
        pattern.placement = Transform([[1., 1., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]]);
        let ids = [row.id, pattern.id];
        let mut document = lamynus_core::model::Document::with_template_tolerance("polycurve pattern");
        for entity in [row, pattern] { document.entities.insert(entity.id, entity); }
        let controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        let (_, width) = object_pattern_sources(&controller, &ids[1..], ids[0]).unwrap();
        assert!((width - (1. + 8_f64.sqrt())).abs() < 1e-10);

        let mixed = Curve::Polycurve { reversed: false, segments: vec![
            Curve::Line { start: [0., 0., 0.], end: [1., 0., 0.], domain: [0., 1.] },
            Curve::Nurbs(lamynus_core::geometry::NurbsCurve {
                degree: 1, poles: vec![[1., 0., 0.], [2., 0., 0.]], weights: vec![1., 1.],
                knots: vec![0., 0., 1., 1.], domain: [0., 1.], periodic: false, reversed: false, seam: None,
            }),
        ] };
        assert_eq!(analytic_curve_x_bounds(&mixed, Transform::identity(), &Default::default()).unwrap(), Some((0., 2.)));
    }

    #[test]
    fn browser_plan_uses_object_width_without_changing_gem_session() {
        use lamynus_core::model::Document;
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0., 0., 0.], end: [30., 0., 0.], domain: [0., 1.],
        }), None);
        let id = row.id;
        let mut document = Document::with_template_tolerance("browser width");
        document.entities.insert(id, row);
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        let original = controller.gem_placement_session().unwrap();
        let old_count = original.preview_count();
        let original_spec = original.spec.clone();
        let original_id = original.preview_id;
        let original_revision = original.preview_revision;
        let plan = controller.gem_browser_plan(4., 4.).unwrap();
        let stations: Vec<_> = plan.preview_stations().collect();
        assert!(stations.len() > 1 && stations.len() < old_count);
        assert!(stations.windows(2).all(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm >= 4. - 1e-9));
        assert_eq!(controller.gem_placement_session().unwrap().spec, original_spec);
        assert_eq!(controller.gem_placement_session().unwrap().preview_count(), old_count);
        controller.submit("SpacingMethod=Fixed").unwrap();
        controller.submit("Roll=90").unwrap();
        let wide = controller.gem_browser_plan(4., 4.).unwrap();
        let rotated = controller.gem_browser_plan(4., 2.).unwrap();
        assert!(rotated.preview_count() > wide.preview_count());
        assert!(rotated.preview_stations().all(|station| (station.spec.length_mm - 4.).abs() < 1e-8));
        assert!(rotated.preview_stations().collect::<Vec<_>>().windows(2)
            .all(|pair| pair[1].arc_length_mm - pair[0].arc_length_mm >= 2. - 1e-9));
        controller.submit("Spacing=1").unwrap();
        assert_ne!(controller.gem_placement_session().unwrap().preview_revision, original_revision);
        controller.gem_placement_cancel();
        controller.dispatch(ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        assert_ne!(controller.gem_placement_session().unwrap().preview_id, original_id);
    }

    #[test]
    fn object_pattern_pick_captures_source_and_refuses_stale_preview() {
        use lamynus_core::model::Document;
        let line = |name, start, end| Entity::new(name, Geometry::Curve(Curve::Line {
            start, end, domain: [0., 1.],
        }), None);
        let row = line("row", [0., 10., 0.], [30., 10., 0.]);
        let pattern = line("pattern", [-1., 0., 0.], [1., 0., 0.]);
        let (row_id, pattern_id) = (row.id, pattern.id);
        let mut document = Document::with_template_tolerance("object pattern pick");
        for entity in [row, pattern] { document.entities.insert(entity.id, entity); }
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[row_id]).unwrap();
        controller.dispatch(ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        controller.request_gem_builder_pick(GemBuilderPick::PatternObject).unwrap();
        assert!(controller.gem_placement_pick_target(row_id).is_err());
        controller.gem_placement_pick_target(pattern_id).unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.curve_row.object_sources, vec![pattern_id]);
        assert!((session.curve_row.object_width - 2.).abs() < 1e-8);
        controller.delete_objects(&[pattern_id]).unwrap();
        assert!(controller.submit("").is_err());
        assert_eq!(controller.document().entities.len(), 1);
    }

    #[test]
    fn object_pattern_applies_multiple_sources_in_one_undo() {
        use lamynus_core::model::Document;
        let line = |name, start, end| Entity::new(name, Geometry::Curve(Curve::Line {
            start, end, domain: [0., 1.],
        }), None);
        let row = line("row", [0., 10., 0.], [20., 10., 0.]);
        let first = line("first", [-1., 0., 0.], [1., 0., 0.]);
        let second = line("second", [-1., 1., 0.], [1., 1., 0.]);
        let ids = [row.id, first.id, second.id];
        let mut document = Document::with_template_tolerance("object pattern apply");
        for entity in [row, first, second] { document.entities.insert(entity.id, entity); }
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[ids[0]]).unwrap();
        controller.dispatch(ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        let mut session = controller.gem_placement.clone().unwrap();
        set_object_pattern(&mut session, &controller, ids[1..].to_vec()).unwrap();
        session.recompute(&controller).unwrap();
        let expected: Vec<_> = session.plans[0].stations.iter().map(|station|
            object_pattern_transform(station, session.curve_row.object_width).unwrap()).collect();
        controller.gem_placement = Some(session);
        controller.submit("").unwrap();
        let created: Vec<_> = controller.document().entities.values().filter(|entity| !ids.contains(&entity.id)).collect();
        assert_eq!(created.len(), expected.len() * 2);
        for frame in expected {
            assert_eq!(created.iter().filter(|entity| entity.placement == frame).count(), 2);
        }
        assert!(created.iter().all(|entity| matches!(entity.geometry, Geometry::Curve(_))));
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 3);
    }

    #[test]
    fn multi_cross_section_finds_tangent_and_two_nearby_crossings() {
        let limits = lamynus_core::budget::Limits::default();
        let curve = Curve::Circle { center: [0.; 3], x: [1., 0., 0.], y: [0., 1., 0.], radius: 10.,
            domain: [0., std::f64::consts::TAU], angle_domain: None };
        let theta = std::f64::consts::TAU * 16.5 / 128.0;
        let normal = [theta.cos(), theta.sin(), 0.];
        for plane_radius in [10.0, 9.9999] {
            let origin = normal.map(|component| component * plane_radius);
            let fraction = multi_cross_section(&curve, origin, normal, 1e-8, &limits).unwrap();
            let point = lamynus_core::curve_ops::point_at(&curve, fraction, &limits).unwrap();
            let signed = (0..3).map(|i| (point[i] - origin[i]) * normal[i]).sum::<f64>();
            assert!(signed.abs() < 1e-8, "plane radius {plane_radius}, residual {signed}");
            assert!((fraction - theta / std::f64::consts::TAU).abs() < 0.002);
        }
    }

    #[test]
    fn multi_cross_section_finds_crossings_in_short_polycurve_segments() {
        let limits = lamynus_core::budget::Limits::default();
        let point = |index: usize| [index as f64 * 0.01, if index == 61 { 1.0 } else { -1.0 }, 0.];
        for reversed in [false, true] {
            let curve = Curve::Polycurve {
                segments: (0..256).map(|index| Curve::Line {
                    start: point(index), end: point(index + 1), domain: [0., 1.],
                }).collect(), reversed,
            };
            let origin = [0.605, 0., 0.];
            let fraction = multi_cross_section(&curve, origin, [0., 1., 0.], 1e-8, &limits).unwrap();
            let hit = lamynus_core::curve_ops::point_at(&curve, fraction, &limits).unwrap();
            assert!(hit[1].abs() < 1e-8);
            assert!((hit[0] - origin[0]).abs() < 1e-7);
        }
    }

    #[test]
    fn trim_boundary_projection_finds_a_hole_edge() {
        let limits = lamynus_core::budget::Limits::default();
        let surface = lamynus_core::surface_kernel::plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 100.0, 100.0, &limits).unwrap();
        let [u, v] = surface.domain;
        let uv = |x: f64, y: f64| [u[0] + x * (u[1] - u[0]), v[0] + y * (v[1] - v[0])];
        let trim = lamynus_core::rhino_semantics::TrimmedSurface { underlying: surface.clone(),
            outer: vec![uv(0., 0.), uv(1., 0.), uv(1., 1.), uv(0., 1.)],
            inners: vec![vec![uv(0.4, 0.4), uv(0.4, 0.6), uv(0.6, 0.6), uv(0.6, 0.4)]], reversed: false };
        let projection = closest_trim_boundary(&surface, &trim, [50.0, 50.0, 5.0], &limits).unwrap();
        assert!((projection.distance - 125.0_f64.sqrt()).abs() < 1e-6);
        let p = projection.point;
        assert!(((p[0] - 40.0).abs() < 1e-5 || (p[0] - 60.0).abs() < 1e-5)
            || ((p[1] - 40.0).abs() < 1e-5 || (p[1] - 60.0).abs() < 1e-5));
        let outside = closest_trim_boundary(&surface, &trim, [120.0, 50.0, 5.0], &limits).unwrap();
        assert!((outside.distance - 425.0_f64.sqrt()).abs() < 1e-6);
        assert!((outside.point[0] - 100.0).abs() < 1e-6 && (outside.point[1] - 50.0).abs() < 1e-5);
    }

    #[test]
    fn count_surface_picker_accepts_only_a_surface() {
        let source = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [10.0, 20.0, 5.0], end: [90.0, 20.0, 5.0], domain: [0.0, 1.0],
        }), None);
        let surface = lamynus_core::surface_kernel::plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 100.0, 100.0, &lamynus_core::budget::Limits::default()).unwrap();
        let guide = Entity::new("surface", Geometry::Surface(surface), None);
        let (source_id, guide_id) = (source.id, guide.id);
        let mut document = lamynus_core::model::Document::with_template_tolerance("surface picker");
        for entity in [source, guide] { document.entities.insert(entity.id, entity); }
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[source_id]).unwrap();
        controller.dispatch(COUNT_ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        controller.request_gem_builder_pick(GemBuilderPick::CuletSurface).unwrap();
        assert!(controller.gem_placement_pick_target(source_id).is_err());
        controller.gem_placement_pick_target(guide_id).unwrap();
        assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[2] > 0.999));
    }

    #[test]
    fn count_curve_picker_rejects_other_types_and_the_source() {
        let make_curve = |name, y| Entity::new(name, Geometry::Curve(Curve::Line {
            start: [0.0, y, 0.0], end: [40.0, y, 0.0], domain: [0.0, 1.0],
        }), None);
        let source = make_curve("source", 0.0);
        let guide = make_curve("guide", 10.0);
        let point = Entity::new("point", Geometry::Point([0.0, 10.0, 0.0]), None);
        let (source_id, guide_id, point_id) = (source.id, guide.id, point.id);
        let mut document = lamynus_core::model::Document::with_template_tolerance("curve picker");
        for entity in [source, guide, point] { document.entities.insert(entity.id, entity); }
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[source_id]).unwrap();
        controller.dispatch(COUNT_ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        controller.request_gem_builder_pick(GemBuilderPick::CuletCurve).unwrap();
        assert!(controller.gem_placement_pick_target(point_id).is_err());
        assert!(controller.gem_placement_pick_target(source_id).is_err());
        controller.gem_placement_pick_target(guide_id).unwrap();
        assert!(controller.gem_placement_session().unwrap().plans[0].stations.iter().all(|s| s.axis[1] < -0.999));
    }

    #[test]
    fn count_culet_picker_filters_before_selecting_and_applies_point() {
        let curve = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [0.0, 0.0, 0.0], end: [30.0, 0.0, 0.0], domain: [0.0, 1.0],
        }), None);
        let point = Entity::new("point", Geometry::Point([0.0, 10.0, 0.0]), None);
        let (curve_id, point_id) = (curve.id, point.id);
        let mut document = lamynus_core::model::Document::with_template_tolerance("picker");
        document.entities.insert(curve_id, curve);
        document.entities.insert(point_id, point);
        let mut controller = Controller::new(document, lamynus_core::budget::Limits::default()).unwrap();
        controller.select_objects(&[curve_id]).unwrap();
        controller.dispatch(COUNT_ON_CURVE, super::super::InvocationOrigin::Cmd).unwrap();
        controller.request_gem_builder_pick(GemBuilderPick::CuletPoint).unwrap();
        let pick = controller.gem_builder_pick().unwrap();
        assert!(!pick.accepts(controller.document(), &controller.document().entities[&curve_id]));
        assert!(pick.accepts(controller.document(), &controller.document().entities[&point_id]));
        assert!(controller.gem_placement_pick_target(curve_id).is_err());
        controller.gem_placement_pick_target(point_id).unwrap();
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.curve_row.guide, Some(point_id));
        assert!(session.plans[0].stations.iter().all(|station| station.axis[1] < -0.999));
    }
}
