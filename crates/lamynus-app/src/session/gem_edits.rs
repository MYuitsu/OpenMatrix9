// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gem instance edits and reports command surface (`LAMYNUS-L2-04-13`).
//!
//! Nine Matrix commands reach this module: Gem Positioner/Control/Match Attributes/Save+Load
//! Styles/Gem Update/Gem Map/Gem Report, plus the attribute-history report. Positioner and the
//! F6 properties editor already own their own surfaces (`session::gem`); this module covers the
//! remaining edit and report commands so every one of them shares ONE typed path:
//!
//! * `BuilderGemControl` edits cut/shape/dimensions/material/colour on the selected stones;
//! * `OthersMatchAttributes` copies the masked attributes from the first selected stone;
//! * `OthersSaveStyle` / `OthersLoadStyle` persist a versioned gem style store;
//! * `BuilderGemUpdate` rebuilds each stone's geometry from its stored record;
//! * `BuilderGemMap` and `BuilderGemReporter` write read-only map/report rows;
//! * `GemAttributeHistory` proves the ids and the placement link survive an edit.
//!
//! A mutating command builds every change in session state and commits ONE transaction on
//! Apply, so Undo restores exactly the previous records and geometry. Report commands never
//! touch the document. A failed apply keeps the session open for correction.

use std::path::PathBuf;

use lamynus_core::{
    Error, Result,
    gem::{GemCut, GemId, GemRecord, GemShape, GemSpec, build_mesh, gem_record, gem_record_in},
    gem_edits::{
        GemEdit, GemMapEntry, GemReport, GemStyle, GemStyleStore, MatchMask, gem_map, gem_report_with_dimensions,
        map_line, report_line,
    },
    geometry::{Geometry, Transform},
    identity::{ObjectId, SourceStamp},
    model::{Entity, GEM_EXTENSION_SLOT, GEM_PLACEMENT_EXTENSION_SLOT},
    transaction::Mutation,
};

use super::Controller;
use super::gem::material_color;

fn update_requires_link_replay(entity: &Entity) -> bool {
    entity.extension(lamynus_core::model::GEM_SPLOP_MORPH_SLOT).is_some()
        || entity.extension(GEM_PLACEMENT_EXTENSION_SLOT).is_some_and(|extension|
            lamynus_core::gem_placement::PlacementLink::from_extension(extension)
                .map_or(true, |link| link.surface_deformed))
}

/// `Builder Gem Control` palette icon / `gvGemControl` (`LAMYNUS-L3-04-13-002`).
pub const CONTROL: &str = "BuilderGemControl";
/// `Others Match Attributes` palette icon / `gvMatchAttributes` (`LAMYNUS-L3-04-13-003`).
pub const MATCH: &str = "OthersMatchAttributes";
/// `Others Save Style` palette icon / `gvSaveStyle` (`LAMYNUS-L3-04-13-004`).
pub const SAVE_STYLE: &str = "OthersSaveStyle";
/// `Others Load Style` palette icon / `gvLoadStyle` (`LAMYNUS-L3-04-13-005`).
pub const LOAD_STYLE: &str = "OthersLoadStyle";
/// `Builder Gem Update` palette icon / `gvGemUpdate` (`LAMYNUS-L3-04-13-006`).
pub const UPDATE: &str = "BuilderGemUpdate";
/// `Builder Gem Map` palette icon / `gvGemMap` (`LAMYNUS-L3-04-13-007`).
pub const MAP: &str = "BuilderGemMap";
/// `Builder Gem Reporter` palette icon / `gvGemReport` (`LAMYNUS-L3-04-13-008`).
pub const REPORTER: &str = "BuilderGemReporter";
/// Attribute-history report of the selected stones (`LAMYNUS-L3-04-13-009`).
pub const HISTORY: &str = "GemAttributeHistory";

pub(crate) fn estimate_carats(spec: &GemSpec) -> f64 {
    let k = match spec.shape {
        GemShape::Emerald | GemShape::Baguette | GemShape::Princess | GemShape::Octagon => 0.0082,
        _ => 0.0061,
    };
    (spec.length_mm * spec.width_mm * spec.depth_mm() * k).max(0.0)
}

const GEM_MAP_LAYOUT_PREFIX: &str = "lamynus.gem-map.layout.v1.";

/// A paper-space snapshot stays readable after its source gems move or are removed.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct GemMapLayout {
    pub rows: Vec<GemMapEntry>,
    pub estimated_carats: Vec<f64>,
    pub outlines: Vec<Vec<[f64; 2]>>,
    pub white_paper: bool,
    pub aspect: f32,
}

impl GemMapLayout {
    pub(crate) fn page_number(resource: &lamynus_core::resource::Resource) -> Option<u32> {
        use lamynus_core::resource::ResourceKind;
        if resource.kind != ResourceKind::OpaqueBinary { return None; }
        resource.name.strip_prefix(GEM_MAP_LAYOUT_PREFIX)?.parse().ok().filter(|n| *n > 0)
    }

    pub(crate) fn read(resource: &lamynus_core::resource::Resource) -> Result<Self> {
        let layout: Self = serde_json::from_slice(resource.payload()?)
            .map_err(|_| Error::Invalid("gem map layout data"))?;
        if !layout.aspect.is_finite() || layout.aspect <= 0.0 || layout.rows.is_empty() || layout.rows.len() > lamynus_core::gem_edits::MAX_REPORT_ROWS
            || layout.rows.len() != layout.estimated_carats.len() || layout.rows.len() != layout.outlines.len() {
            return Err(Error::Invalid("gem map layout rows"));
        }
        for (i, row) in layout.rows.iter().enumerate() {
            if row.number != i + 1 || !row.point.iter().all(|n| n.is_finite())
                || ![row.length_mm, row.width_mm].iter().all(|n| n.is_finite() && *n > 0.0)
                || layout.outlines[i].len() < 3 || !layout.outlines[i].iter().flatten().all(|v| v.is_finite())
                || !layout.estimated_carats[i].is_finite() || layout.estimated_carats[i] < 0.0 {
                return Err(Error::Invalid("gem map layout entry"));
            }
        }
        Ok(layout)
    }
}

/// The default style store file; `LAMYNUS_GEM_STYLE_FILE` overrides it.
const DEFAULT_STYLE_FILE: &str = "gem-styles.lamstyle";

/// The edit/report tool an open session represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GemEditsTool {
    Control,
    Match,
    SaveStyle,
    LoadStyle,
    Update,
    Map,
    Reporter,
    History,
    Links,
}

impl GemEditsTool {
    pub fn command(self) -> &'static str {
        match self {
            Self::Control => CONTROL,
            Self::Match => MATCH,
            Self::SaveStyle => SAVE_STYLE,
            Self::LoadStyle => LOAD_STYLE,
            Self::Update => UPDATE,
            Self::Map => MAP,
            Self::Reporter => REPORTER,
            Self::History => HISTORY,
            Self::Links => super::gem_placement::LINKS,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Control => "Gem Control",
            Self::Match => "Match Attributes",
            Self::SaveStyle => "Save Gem Style",
            Self::LoadStyle => "Load Gem Style",
            Self::Update => "Gem Update",
            Self::Map => "Gem Map",
            Self::Reporter => "Gem Reporter",
            Self::History => "Gem Attribute History",
            Self::Links => "Gem Placement Links",
        }
    }
    /// Whether Apply writes to the document or the style file.
    pub fn mutates(self) -> bool {
        matches!(
            self,
            Self::Control | Self::Match | Self::LoadStyle | Self::Update | Self::SaveStyle
        )
    }
    /// Read-only reports close on Enter and never commit.
    pub fn reports(self) -> bool {
        matches!(self, Self::Map | Self::Reporter | Self::History | Self::Links)
    }
}

/// Whether a feature belongs to this family.
pub fn handles(feature: &str) -> bool {
    matches!(
        feature,
        CONTROL | MATCH | SAVE_STYLE | LOAD_STYLE | UPDATE | MAP | REPORTER | HISTORY
    )
}

/// The typed command names that reach the same services.
pub fn command_name(text: &str) -> Option<&'static str> {
    match text.trim().to_ascii_lowercase().as_str() {
        "buildergemcontrol" | "gvgemcontrol" | "gemcontrol" | "gem control" => Some(CONTROL),
        "othersmatchattributes" | "gvmatchattributes" | "matchattributes" | "match attributes" => Some(MATCH),
        "otherssavestyle" | "gvstylessave" | "gvsavestyle" | "savestyle" | "save style" | "save gem style" => Some(SAVE_STYLE),
        "othersloadstyle" | "gvstylesload" | "gvloadstyle" | "loadstyle" | "load style" | "load gem style" => Some(LOAD_STYLE),
        "buildergemupdate" | "gvgemupdater" | "gvgemupdate" | "gemupdate" | "gem update" => Some(UPDATE),
        "buildergemmap" | "gvgemmap" | "gemmap" | "gem map" => Some(MAP),
        "buildergemreporter" | "gvbuildergemreporter" | "gvgemreport" | "gemreport" | "gem report" | "gemreporter" => Some(REPORTER),
        "gemattributehistory" | "gvgemhistory" | "gemhistory" | "gem attribute history" => Some(HISTORY),
        _ => None,
    }
}

/// One planned stone change: the record after the edit and whether the mesh must be rebuilt.
#[derive(Debug, Clone, PartialEq)]
pub struct GemEditPlan {
    pub target: ObjectId,
    pub record: GemRecord,
    pub geometry_changed: bool,
    /// An edited entity label, when `Label=` was used.
    pub label: Option<String>,
}

/// Disposable geometry for a style attribute change and the source it previews.
#[derive(Debug, Clone)]
pub struct GemAttributePreview {
    pub source: SourceStamp,
    pub mesh: lamynus_core::geometry::Mesh,
    pub placement: Transform,
}

/// A gem mesh changed by seats in a staged matched Head.
#[derive(Debug, Clone)]
pub struct GemMatchedSeat {
    pub target: ObjectId,
    pub mesh: lamynus_core::geometry::Mesh,
    pub payload: lamynus_core::model::Extension,
}

/// Read-only metadata from a Matrix style; numeric labels retain their archive names.
#[derive(Debug, Clone)]
pub struct MatrixStyleInspection {
    pub kinds: Vec<String>,
    pub fields: Vec<(String, String)>,
    /// Selected scalar values interpreted from local Prong-style samples.
    pub prong_summary: Vec<(String, String)>,
    pub prong_single_layout: Option<Vec<f64>>,
    /// Local sampled surface, before gem-frame placement.
    pub prong_surface_grid: Option<Vec<[f64; 3]>>,
    pub curves: Vec<(String, lamynus_core::geometry::NurbsCurve)>,
    /// Sampled once when a compatible archived Bezel face can be reconstructed.
    pub bezel_outer_grid: Option<Vec<[f64; 3]>>,
    source_sha256: [u8; 32],
}

fn inspect_matrix_style(style: &lamynus_exchange::matrix_style::MatrixStyle,
    limits: &lamynus_core::budget::Limits, source_sha256: [u8; 32]) -> Result<MatrixStyleInspection> {
    let mut kinds = Vec::new(); let mut fields = Vec::new(); let mut curves = Vec::new();
    let mut curve_points = 0_u64;
    for entry in &style.entries {
        if let Some(kind) = entry.name.strip_prefix("StyleSheet_")
            && kind != "Description" && !kind.is_empty() { kinds.push(kind.to_owned()); }
        let value = match entry.value_type {
            2 => style.integer(&entry.name)?.map(|value| value.to_string()),
            3 => match style.double(&entry.name) {
                // Some installed Matrix styles contain subnormal values. Rounding
                // them to four decimal places falsely presents them as zero; keep
                // the archived value visible without inferring its meaning.
                Ok(Some(value)) if value.is_subnormal() => Some(format!("{value:.4e} (subnormal)")),
                Ok(Some(value)) => Some(format!("{value:.4}")),
                Err(Error::Invalid(_)) => Some("unset / non-finite".to_owned()), Err(error) => return Err(error), _ => None },
            9 if entry.name == "StyleSheet_Description" => style.string(&entry.name, limits)?,
            15 => {
                if let Some(curve) = style.nurbs_curve(&entry.name, limits)? {
                    curve_points = curve_points.checked_add(curve.poles.len() as u64).ok_or(Error::Overflow("Matrix style preview points"))?;
                    if curve_points > limits.max_points || curves.len() as u64 >= limits.max_outputs {
                        return Err(Error::Budget("Matrix style preview curves"));
                    }
                    curves.push((entry.name.clone(), curve));
                }
                None
            },
            _ => None,
        };
        if let Some(value) = value {
            if fields.len() as u64 >= limits.max_outputs { return Err(Error::Budget("Matrix style preview fields")); }
            fields.push((entry.name.clone(), value));
        }
    }
    let mut prong_summary = Vec::new();
    if kinds.iter().any(|kind| kind.eq_ignore_ascii_case("Prongs")) {
        for (field, label, multiplier, unit) in [
            ("ProngbaseRadiusLarge", "Large top diameter (traced)", 2.0, "mm"),
            ("ProngDrop", "Drop", 1.0, "mm"),
            ("ProngTaper", "Taper (stored)", 1.0, "%"),
            ("ProngRotate", "Stored rotation", 1.0, "°"),
            ("Prongnudge", "Stored nudge", 1.0, "%"),
        ] {
            if let Ok(Some(value)) = style.double(field) {
                let value = value * multiplier;
                if value.is_finite() && !value.is_subnormal() {
                    prong_summary.push((label.to_owned(), format!("{value:.2} {unit}")));
                }
            }
        }
    }
    let mut prong_surface_grid = None;
    if let Ok(Some(section)) = style.single_gem_prong_section() {
        prong_summary.push(("Large bottom diameter (traced)".to_owned(), format!("{:.2} mm", 2.0 * section.bottom_radius_mm)));
        prong_summary.push(("Large cap height (traced)".to_owned(), format!("{:.2} mm", section.cap_height_mm)));
        prong_surface_grid = sampled_prong_surface_grid(section, limits).ok();
    }
    let prong_single_layout = style.single_gem_prong_layout().ok().flatten();
    Ok(MatrixStyleInspection { kinds, fields, prong_summary, prong_single_layout, prong_surface_grid, curves, bezel_outer_grid: None, source_sha256 })
}

fn sampled_prong_surface_grid(section: lamynus_exchange::matrix_style::MatrixProngSection,
    limits: &lamynus_core::budget::Limits) -> Result<Vec<[f64; 3]>> {
    const U: usize = 9;
    const V: usize = 33;
    if (U * V) as u64 > limits.max_points || ((U * V) * std::mem::size_of::<[f64; 3]>()) as u64 > limits.max_bytes {
        return Err(Error::Budget("Matrix prong preview"));
    }
    let surface = section.local_surface(limits)?;
    let mut points = Vec::with_capacity(U * V);
    for i in 0..U {
        for j in 0..V {
            points.push(lamynus_core::surface_kernel::evaluate(&surface,
                j as f64 / (V - 1) as f64, i as f64 / (U - 1) as f64, limits)?);
        }
    }
    Ok(points)
}

fn archived_bezel_outer_grid(bezel: &lamynus_exchange::matrix_style::MatrixBezelParameters,
    limits: &lamynus_core::budget::Limits) -> Result<Vec<[f64; 3]>> {
    const U: usize = 9;
    const V: usize = 33;
    if (U * V) as u64 > limits.max_points || ((U * V) * std::mem::size_of::<[f64; 3]>()) as u64 > limits.max_bytes {
        return Err(Error::Budget("Matrix bezel preview"));
    }
    let surface = bezel.archived_edge_outer_face(limits)?;
    let mut points = Vec::with_capacity(U * V);
    for i in 0..U {
        let u = surface.domain[0][0] + (surface.domain[0][1] - surface.domain[0][0]) * i as f64 / (U - 1) as f64;
        for j in 0..V {
            let v = surface.domain[1][0] + (surface.domain[1][1] - surface.domain[1][0]) * j as f64 / (V - 1) as f64;
            points.push(lamynus_core::surface_kernel::evaluate(&surface, u, v, limits)?);
        }
    }
    Ok(points)
}

/// Matrix's target-first, source-second Match selection workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GemMatchStage { Targets, Source, Styles }

/// A selected point or curve driving one Gem Control direction.
pub use lamynus_core::gem_placement::GemControlBinding as GemControlGuide;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GemControlPick { Gems, Culet, North }

/// The open edit/report session.
#[derive(Debug, Clone)]
pub struct GemEditsSession {
    /// Identifies transient UI drafts for this invocation, including across dock moves.
    pub id: uuid::Uuid,
    pub tool: GemEditsTool,
    pub match_stage: GemMatchStage,
    /// The selected stones, in selection order (the Match source is the first one).
    pub targets: Vec<ObjectId>,
    pub edit: GemEdit,
    pub label: Option<String>,
    pub mask: MatchMask,
    /// Explicit legacy `Mask=` selects gem-attribute matching.
    match_attributes_only: bool,
    pub style_name: Option<String>,
    pub style_category: String,
    pub style_description: String,
    /// Styles from the selected native Lamynus store, for graphical selection.
    pub style_choices: Vec<GemStyle>,
    pub style_path: PathBuf,
    /// Whether this invocation explicitly selected a style file.
    style_path_selected: bool,
    /// Continue selecting Load Style targets after the first gem.
    pub style_pick_more: bool,
    pub builtin_setting_style: Option<GemStyle>,
    /// Read-only Matrix Bezel archive inspection; it does not imply style application.
    pub matrix_bezel_preview: Option<std::sync::Arc<lamynus_exchange::matrix_style::MatrixBezelParameters>>,
    /// Original provenance for a Boolean bezel loaded from an Lamynus style store.
    saved_finger_cut: Option<[u8; 32]>,
    pub matrix_style_inspection: Option<std::sync::Arc<MatrixStyleInspection>>,
    /// An explicit `Density=` override; `None` uses the material table.
    pub density: Option<f64>,
    /// Optional export path for the map/report rows.
    pub file: Option<PathBuf>,
    report_revision: Option<u64>,
    /// Planned document changes for the mutating tools.
    pub plans: Vec<GemEditPlan>,
    pub attribute_previews: Vec<GemAttributePreview>,
    style_sources: Vec<SourceStamp>,
    /// Exact file bytes used to prepare a Load Style preview.
    load_style_digest: Option<[u8; 32]>,
    /// Store observed when the Save Style preview was prepared.
    save_style_store: Option<GemStyleStore>,
    /// New settings generated for Match Attributes, before commit.
    pub setting_plans: Vec<Entity>,
    pub setting_seat_edits: Vec<GemMatchedSeat>,
    /// Features available on the source and the features selected for Match.
    pub setting_choices: Vec<GemSettingReference>,
    pub selected_settings: std::collections::BTreeSet<String>,
    setting_sources: Vec<SourceStamp>,
    /// The typed rows of an open Gem Map, for the viewport overlay.
    pub map_rows: Vec<GemMapEntry>,
    pub map_specs: Vec<GemSpec>,
    pub(crate) map_estimated_carats: Vec<f64>,
    pub(crate) map_outlines: Vec<Vec<[f64; 2]>>,
    /// The typed report of an open Gem Reporter.
    pub report: Option<GemReport>,
    /// Representative source shape for each displayed report row.
    pub report_specs: Vec<Option<GemSpec>>,
    report_members: Vec<Vec<ObjectId>>,
    report_all: bool,
    /// Read-only text rows of the report tools.
    pub lines: Vec<String>,
    /// Style-store summary of Save Style (`replaced` or `added`).
    pub status: Option<String>,
    /// Gem Update discovered its targets from the whole document.
    pub update_scanned: bool,
    /// Revision of the document whose complete set of gems was scanned.
    update_document_revision: Option<u64>,
    /// Candidates that cannot be safely rebuilt.
    pub update_skipped: usize,
    update_sources: Vec<SourceStamp>,
    pub(crate) update_morphs: Vec<super::gem_placement::GemMorphUpdate>,
    /// Staged Gem Control frame edits and the exact objects they depend on.
    pub control_frames: Vec<(SourceStamp, Transform)>,
    /// Existing prongs staged at their new placements, plus all of their sources.
    pub control_prongs: Vec<(SourceStamp, Transform)>,
    control_setting_gems: std::collections::BTreeMap<ObjectId, ObjectId>,
    pub control_prong_geometry: std::collections::BTreeMap<ObjectId, lamynus_core::geometry::Mesh>,
    control_prong_sources: Vec<SourceStamp>,
    control_guides: Vec<SourceStamp>,
    control_pave_sources: Vec<(ObjectId, SourceStamp)>,
    pub control_pick: Option<GemControlPick>,
    pub control_culet: Option<GemControlGuide>,
    pub control_north: Option<GemControlGuide>,
    pub control_axis: lamynus_core::gem_placement::GemNorthAxis,
}

impl GemEditsSession {
    /// Whether Match is using the explicit gem-attribute mask path.
    pub fn matching_gem_attributes(&self) -> bool {
        self.tool == GemEditsTool::Match && self.match_attributes_only
    }

    /// A staged preview must not be presented or applied after its inputs change.
    pub(crate) fn preview_sources_current(&self, document: &lamynus_core::model::Document) -> bool {
        (!self.update_scanned || self.update_document_revision == Some(document.revision))
            && self.setting_sources.iter().chain(&self.style_sources).chain(&self.update_sources)
            .chain(&self.control_guides)
            .chain(&self.control_prong_sources)
            .all(|source| document.resolve(source).is_ok())
            && self.control_frames.iter().all(|(source, _)| document.resolve(source).is_ok())
            && self.control_prongs.iter().all(|(source, _)| document.resolve(source).is_ok())
            && self.control_pave_sources.iter().all(|(_, source)| document.resolve(source).is_ok())
            && self.update_morphs.iter().all(|plan|
                document.resolve(&plan.source).is_ok() && document.resolve(&plan.surface).is_ok())
    }

    pub(crate) fn report_is_current(&self, document: &lamynus_core::model::Document) -> bool {
        self.report_revision == Some(document.revision)
    }

    /// Number of stones this session would change, or the rows it would print.
    pub fn preview_count(&self) -> usize {
        if self.tool == GemEditsTool::Control && !self.control_frames.is_empty() {
            self.control_frames.len()
        } else if self.tool == GemEditsTool::Reporter {
            self.report.as_ref().map_or(0, |report| report.total_count)
        } else if self.tool == GemEditsTool::History {
            self.lines.iter().filter(|line| line.starts_with('#')).count()
        } else if self.tool == GemEditsTool::Map {
            self.map_rows.len()
        } else if self.tool.reports() {
            self.lines.len()
        } else if self.tool == GemEditsTool::SaveStyle {
            1
        } else if !self.setting_plans.is_empty() {
            self.setting_plans.len()
        } else if self.tool == GemEditsTool::Update {
            self.plans.len() + self.update_morphs.len()
        } else {
            self.plans.len()
        }
    }

    /// The plan for one stone, for the evidence accessors.
    pub fn plan(&self, target: ObjectId) -> Option<&GemEditPlan> {
        self.plans.iter().find(|plan| plan.target == target)
    }

    pub fn report_text(&self) -> String {
        if let Some(status) = &self.status {
            return status.clone();
        }
        self.lines.join("\n")
    }
}

pub(super) fn gem_style_path() -> PathBuf {
    if let Some(path) = std::env::var_os("LAMYNUS_GEM_STYLE_FILE") { return PathBuf::from(path); }
    let current = PathBuf::from(DEFAULT_STYLE_FILE);
    let legacy = PathBuf::from("gem-styles.json");
    if !current.exists() && legacy.exists() { legacy } else { current }
}

fn embedded_style_store(
    cache: &'static std::sync::OnceLock<Result<GemStyleStore>>,
    text: &'static str,
) -> Result<&'static GemStyleStore> {
    cache.get_or_init(|| GemStyleStore::from_json(text)).as_ref().map_err(Clone::clone)
}

pub(super) fn builtin_gem_attribute_store() -> Result<&'static GemStyleStore> {
    static STORE: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
    embedded_style_store(&STORE, include_str!("../../../../Resources/styles/gem-defaults.lamstyle"))
}

fn ensure_gem_style_store_path(path: &std::path::Path) -> Result<()> {
    if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mss")) {
        return Err(Error::Unsupported("Matrix style builder mapping"));
    }
    Ok(())
}

fn read_style_store(path: &std::path::Path, limits: &lamynus_core::budget::Limits) -> Result<Option<Vec<u8>>> {
    use std::io::Read;
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::Invalid("gem style file read")),
    };
    let size = file.metadata().map_err(|_| Error::Invalid("gem style file read"))?.len();
    if size > limits.max_bytes { return Err(Error::Budget("gem style file")); }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(usize::try_from(size).map_err(|_| Error::Overflow("gem style file"))?)
        .map_err(|_| Error::Budget("gem style file"))?;
    file.take(limits.max_bytes.saturating_add(1)).read_to_end(&mut bytes)
        .map_err(|_| Error::Invalid("gem style file read"))?;
    if bytes.len() as u64 > limits.max_bytes { return Err(Error::Budget("gem style file")); }
    Ok(Some(bytes))
}

fn load_style_store(path: &std::path::Path, limits: &lamynus_core::budget::Limits) -> Result<GemStyleStore> {
    let Some(bytes) = read_style_store(path, limits)? else { return Ok(GemStyleStore::new()); };
    let text = std::str::from_utf8(&bytes).map_err(|_| Error::Invalid("gem style file utf-8"))?;
    GemStyleStore::from_json(text)
}

/// Curve rows use only attribute styles. Parse the bounded store once, then
/// validate those entries without rebuilding unrelated setting geometry.
pub(super) fn load_curve_gem_styles(path: &std::path::Path, limits: &lamynus_core::budget::Limits) -> Result<GemStyleStore> {
    let Some(bytes) = read_style_store(path, limits)? else { return Ok(GemStyleStore::new()); };
    lamynus_archive::admit_json(&bytes, limits)?;
    let mut store: GemStyleStore = serde_json::from_slice(&bytes).map_err(|_| Error::Invalid("gem style json"))?;
    if store.styles.len() > lamynus_core::gem_edits::MAX_GEM_STYLES { return Err(Error::Budget("gem styles")); }
    let mut names = std::collections::BTreeSet::new();
    if store.styles.iter().any(|style| !names.insert(style.name.to_ascii_lowercase())) {
        return Err(Error::Invalid("gem style name duplicated"));
    }
    store.styles.retain(|style| style.setting.is_none());
    store.validate()?;
    Ok(store)
}

/// Open the tool for the current selection.
pub fn open(controller: &Controller, tool: GemEditsTool) -> Result<GemEditsSession> {
    let mut selection = controller.selected_ordered();
    let style_path = gem_style_path();
    let mut session = GemEditsSession {
        id: uuid::Uuid::new_v4(),
        tool,
        match_stage: GemMatchStage::Styles,
        targets: Vec::new(),
        edit: GemEdit::default(),
        label: None,
        mask: MatchMask::ALL,
        match_attributes_only: false,
        style_name: None,
        style_category: String::new(),
        style_description: String::new(),
        style_choices: Vec::new(),
        style_path,
        style_path_selected: false,
        style_pick_more: false,
        builtin_setting_style: None,
        matrix_bezel_preview: None,
        saved_finger_cut: None,
        matrix_style_inspection: None,
        density: None,
        file: None,
        report_revision: None,
        plans: Vec::new(),
        attribute_previews: Vec::new(),
        style_sources: Vec::new(),
        load_style_digest: None,
        save_style_store: None,
        setting_plans: Vec::new(),
        setting_seat_edits: Vec::new(),
        setting_choices: Vec::new(),
        selected_settings: std::collections::BTreeSet::new(),
        setting_sources: Vec::new(),
        map_rows: Vec::new(),
        map_specs: Vec::new(),
        map_outlines: Vec::new(),
        map_estimated_carats: Vec::new(),
        report: None,
        report_specs: Vec::new(),
        report_members: Vec::new(),
        report_all: false,
        lines: Vec::new(),
        status: None,
        update_scanned: false,
        update_document_revision: None,
        update_skipped: 0,
        update_sources: Vec::new(),
        update_morphs: Vec::new(),
        control_frames: Vec::new(),
        control_prongs: Vec::new(),
        control_setting_gems: std::collections::BTreeMap::new(),
        control_prong_geometry: std::collections::BTreeMap::new(),
        control_prong_sources: Vec::new(),
        control_guides: Vec::new(),
        control_pave_sources: Vec::new(),
        control_pick: None,
        control_culet: None,
        control_north: None,
        control_axis: lamynus_core::gem_placement::GemNorthAxis::YPositive,
    };

    if tool.reports() {
        // An empty selection means the whole document; a selection limits the report.
        session.report_all = selection.is_empty();
        session.targets = if selection.is_empty() {
            let mut targets = Vec::new();
            for entity in controller.document().entities.values() {
                if !report_gem_sources(controller, entity)?.is_empty() { targets.push(entity.id); }
            }
            targets
        } else {
            selection
        };
        return Ok(session);
    }

    if selection.is_empty() && tool == GemEditsTool::Update {
        session.update_scanned = true;
        session.update_document_revision = Some(controller.document().revision);
        for entity in controller.document().entities.values() {
            let candidate = entity.extension(GEM_EXTENSION_SLOT).is_some()
                || gem_record_in(controller.document(), entity.id).is_some();
            if !candidate { continue; }
            if matches!(entity.geometry, Geometry::Mesh(_)) && editable_gem(entity).is_some()
                && controller.ensure_layer_writable(entity.attributes.layer).is_ok()
                && (!update_requires_link_replay(entity) || entity.extension(lamynus_core::model::GEM_SPLOP_MORPH_SLOT).is_some())
            {
                selection.push(entity.id);
            } else {
                session.update_skipped += 1;
            }
        }
        if selection.is_empty() { return Ok(session); }
    }
    if selection.is_empty() && tool == GemEditsTool::Control {
        session.control_pick = Some(GemControlPick::Gems);
        return Ok(session);
    }
    if selection.is_empty() && matches!(tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) {
        return Ok(session);
    }
    if selection.is_empty() && tool != GemEditsTool::Match {
        return Err(Error::Invalid("gem edit needs a gem selection"));
    }
    let mut gems = Vec::new();
    for id in &selection {
        let entity = controller
            .document()
            .entities
            .get(id)
            .ok_or(Error::Stale("gem edit target"))?;
        if gem_record(entity).is_none() {
            return Err(Error::Invalid("gem edit needs gems"));
        }
        if matches!(entity.geometry, Geometry::Instance(_)) {
            return Err(Error::Invalid(
                "gem instance geometry is owned by a definition",
            ));
        }
        if tool == GemEditsTool::Update && update_requires_link_replay(entity)
            && entity.extension(lamynus_core::model::GEM_SPLOP_MORPH_SLOT).is_none() {
            return Err(Error::Unsupported("Gem Update cannot rebuild a deformed or unreadable placement; use Refresh Links"));
        }
        controller.ensure_layer_writable(entity.attributes.layer)?;
        gems.push(*id);
    }
    session.targets = gems;
    if tool == GemEditsTool::Control && session.targets.len() == 1
        && let Some(owner) = controller.document().history.owner(session.targets[0])
        && let Some(recipe) = controller.document().history.recipes.get(&owner)
        && recipe.command == lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND
        && let Some(lamynus_core::request::Value::Text(text)) = recipe.parameters.get("control") {
        let control: lamynus_core::gem_placement::GemControlRecipe = serde_json::from_str(text)
            .map_err(|_| Error::Invalid("gem control recipe"))?;
        session.control_culet = control.culet;
        session.control_north = control.north;
        session.control_axis = control.axis;
    }
    if tool == GemEditsTool::Match && session.targets.len() < 2 {
        session.match_stage = if session.targets.is_empty() { GemMatchStage::Targets } else { GemMatchStage::Source };
        return Ok(session);
    }
    if tool == GemEditsTool::Match {
        let source = *session.targets.last().ok_or(Error::Missing("gem match source"))?;
        let record = gem_record_in(controller.document(), source).ok_or(Error::Stale("gem match source"))?;
        session.setting_choices = linked_setting_styles(controller, record.gem_id)?;
        session.selected_settings = session.setting_choices.iter().filter(|style| style.supported())
            .map(GemSettingReference::key).collect();
    }
    if tool == GemEditsTool::SaveStyle {
        let source = *session.targets.first().ok_or(Error::Missing("gem style source"))?;
        let record = gem_record_in(controller.document(), source).ok_or(Error::Stale("gem style source"))?;
        session.setting_choices = linked_setting_styles(controller, record.gem_id)?;
        if let Some(style) = session.setting_choices.iter().find(|style| save_setting_supported(style)) {
            session.selected_settings.insert(style.key());
        }
    }
    Ok(session)
}

/// A builder feature linked to a gem. One feature may own several output bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GemSettingReference {
    pub kind: &'static str,
    pub feature_id: String,
    pub objects: Vec<ObjectId>,
    /// Whether this exact feature can currently be rebuilt safely.
    pub can_apply: bool,
    /// Whether its parameters can be saved without claiming it can be matched.
    pub can_save: bool,
}

impl GemSettingReference {
    pub fn key(&self) -> String { format!("{}:{}", self.kind, self.feature_id) }
    pub fn supported(&self) -> bool { self.can_apply }
    pub fn savable(&self) -> bool { self.can_save }
}

fn save_setting_supported(style: &GemSettingReference) -> bool {
    matches!(style.kind, "Bezel" | "Scallop" | "Head" | "Prong" | "Imported Bezel" | "Imported Prong") && style.savable()
}

fn style_rigid_transform(transform: lamynus_core::geometry::Transform) -> bool {
    if transform.validate().is_err() { return false; }
    let col = |i| [transform.0[0][i], transform.0[1][i], transform.0[2][i]];
    let dot = |a: [f64;3], b: [f64;3]| (0..3).map(|i| a[i]*b[i]).sum::<f64>();
    (0..3).all(|i| (dot(col(i),col(i))-1.).abs()<1e-7)
        && (0..3).all(|i| ((i+1)..3).all(|j| dot(col(i),col(j)).abs()<1e-7))
        && dot(col(0), [col(1)[1]*col(2)[2]-col(1)[2]*col(2)[1],
            col(1)[2]*col(2)[0]-col(1)[0]*col(2)[2], col(1)[0]*col(2)[1]-col(1)[1]*col(2)[0]]) > 1.-1e-7
}

fn style_transform_vector(transform: lamynus_core::geometry::Transform, v: [f64;3]) -> [f64;3] {
    std::array::from_fn(|i| (0..3).map(|j| transform.0[i][j]*v[j]).sum())
}

// Prong payloads describe the geometry before the body's placement is applied.
pub(super) fn placed_prong_site(body: &Entity, mut site: lamynus_core::settings::prong::ProngSite)
    -> Result<lamynus_core::settings::prong::ProngSite> {
    let transform = body.placement;
    if !style_rigid_transform(transform) { return Err(Error::Unsupported("prong body transform")); }
    site.frame.origin = transform.point(site.frame.origin)?;
    site.frame.x = style_transform_vector(transform, site.frame.x);
    site.frame.y = style_transform_vector(transform, site.frame.y);
    site.frame.z = style_transform_vector(transform, site.frame.z);
    site.anchor_center = transform.point(site.anchor_center)?;
    site.anchor_normal = style_transform_vector(transform, site.anchor_normal);
    site.anchor_side = style_transform_vector(transform, site.anchor_side);
    site.anchor_tangent = style_transform_vector(transform, site.anchor_tangent);
    Ok(site)
}

fn save_style_snapshot(controller: &Controller, session: &mut GemEditsSession,
    name: String, record: &GemRecord) -> Result<GemStyle> {
    use lamynus_core::{gem_edits::GemSettingStyle, model::{SETTINGS_BEZEL_SLOT, SETTINGS_SCALLOP_SLOT, SETTINGS_HEAD_SLOT}};
    use super::head_commands::{BezelPayload, ScallopPayload, HeadPayload};
    let source = *session.targets.first().ok_or(Error::Missing("gem style source"))?;
    session.setting_sources.push(controller.document().stamp(source)?);
    let mut style = GemStyle::from_record(name, record);
    let cat = session.style_category.trim();
    if !cat.is_empty() {
        style.category = Some(cat.to_owned());
    }
    let desc = session.style_description.trim();
    if !desc.is_empty() {
        style.description = Some(desc.to_owned());
    }
    let Some(key) = session.selected_settings.iter().next() else { return Ok(style) };
    if session.selected_settings.len() != 1 { return Err(Error::Invalid("select one setting style")); }
    let choices = linked_setting_styles(controller, record.gem_id)?;
    let selected = choices.iter().find(|item| item.key() == *key).ok_or(Error::Stale("setting style source"))?;
    if !save_setting_supported(selected) { return Err(Error::Unsupported("saving this setting style")); }
    if selected.kind == "Imported Prong" {
        let payload = checked_imported_prong_feature(controller, source, record, selected)?;
        let recipe = ImportedProngRecipe { section: payload.section, angles: payload.angles, nudge_percent: payload.nudge_percent, rotate_deg: payload.rotate_deg };
        let recipe = serde_json::to_string(&recipe).map_err(|_| Error::Invalid("imported prong style recipe"))?;
        for id in &selected.objects { session.setting_sources.push(controller.document().stamp(*id)?); }
        style.edit = GemEdit::default();
        style.version = lamynus_core::gem_edits::GEM_SETTING_STYLE_VERSION;
        style.setting = Some(GemSettingStyle::ImportedRoundProng { recipe, source_sha256: payload.source_sha256 });
        style.validate()?;
        return Ok(style);
    }
    if selected.kind == "Imported Bezel" {
        if selected.objects.len() != 1 { return Err(Error::Invalid("imported bezel bodies")); }
        let body = controller.document().entities.get(&selected.objects[0]).ok_or(Error::Stale("imported bezel source"))?;
        let raw = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
            .ok_or(Error::Missing("imported bezel metadata"))?)?;
        let (payload, parameters) = if raw.parameters.boolean {
            let target = controller.document().entities.get(&source).ok_or(Error::Stale("imported bezel gem"))?;
            check_imported_finger_cut_capture(&raw, target, record, body)?;
            let mut uncut = raw.parameters.clone();
            uncut.boolean = false;
            let mut sampled = uncut.sampled_round_bezel_recipe(controller.coordinator.limits())?;
            sampled.boolean = true;
            (raw, sampled)
        } else {
            let payload = checked_imported_bezel(controller, source, record, body)?;
            let parameters = payload.parameters.sampled_round_bezel_recipe(controller.coordinator.limits())?;
            (payload, parameters)
        };
        let recipe = serde_json::to_string(&parameters).map_err(|_| Error::Invalid("imported bezel style recipe"))?;
        session.setting_sources.push(controller.document().stamp(body.id)?);
        style.edit = GemEdit::default();
        style.version = lamynus_core::gem_edits::GEM_SETTING_STYLE_VERSION;
        style.setting = Some(GemSettingStyle::ImportedRoundBezel { recipe, source_sha256: payload.source_sha256 });
        style.validate()?;
        return Ok(style);
    }
    if selected.kind == "Prong" {
        use lamynus_core::{gem_edits::GemProngStyleSite, model::SETTINGS_PRONG_SLOT, settings::prong::ProngSiteKind};
        use super::settings_commands::ProngPayload;
        let entity = controller.document().entities.get(&source).ok_or(Error::Stale("prong style source"))?;
        if !style_rigid_transform(entity.placement) { return Err(Error::Unsupported("prong style source transform")); }
        let inverse = lamynus_core::top11::inverse_affine(entity.placement)?;
        let center = entity.placement.point([0.;3])?;
        let mut sites = Vec::new();
        for id in &selected.objects {
            let body = controller.document().entities.get(id).ok_or(Error::Stale("prong style source"))?;
            let payload = body.extension(SETTINGS_PRONG_SLOT).and_then(ProngPayload::from_extension).ok_or(Error::Invalid("prong style payload"))?;
            let mut site = placed_prong_site(body, payload.site)?;
            if !matches!(site.kind, ProngSiteKind::Gem { .. }) || site.anchor_id != record.gem_id.to_string()
                || (0..3).map(|i| (site.anchor_center[i]-center[i]).powi(2)).sum::<f64>().sqrt() > 1e-6 {
                return Err(Error::Stale("prong style anchor"));
            }
            site.frame.origin = inverse.point(site.frame.origin)?;
            site.frame.x = style_transform_vector(inverse, site.frame.x); site.frame.y = style_transform_vector(inverse, site.frame.y);
            site.frame.z = style_transform_vector(inverse, site.frame.z);
            site.anchor_normal = style_transform_vector(inverse, site.anchor_normal);
            site.anchor_side = style_transform_vector(inverse, site.anchor_side);
            site.anchor_tangent = style_transform_vector(inverse, site.anchor_tangent);
            site.anchor_center = [0.;3]; site.anchor_id.clear();
            sites.push(GemProngStyleSite { site, params: payload.params });
            session.setting_sources.push(controller.document().stamp(*id)?);
        }
        style.edit = GemEdit::default();
        style.version = lamynus_core::gem_edits::GEM_SETTING_STYLE_VERSION;
        style.setting = Some(GemSettingStyle::Prong { source: record.spec.clone(), sites });
        style.validate()?;
        return Ok(style);
    }
    let mut params = None;
    for id in &selected.objects {
        let entity = controller.document().entities.get(id).ok_or(Error::Stale("setting style source"))?;
        let current = match selected.kind {
            "Bezel" => GemSettingStyle::Bezel { shape: record.spec.shape, params: entity.extension(SETTINGS_BEZEL_SLOT)
                .and_then(BezelPayload::from_extension).ok_or(Error::Invalid("setting style bezel payload"))?.params },
            "Scallop" => GemSettingStyle::Scallop { shape: record.spec.shape, params: entity.extension(SETTINGS_SCALLOP_SLOT)
                .and_then(ScallopPayload::from_extension).ok_or(Error::Invalid("setting style scallop payload"))?.params },
            "Head" => {
                let payload = entity.extension(SETTINGS_HEAD_SLOT).and_then(HeadPayload::from_extension)
                    .ok_or(Error::Invalid("setting style head payload"))?;
                if payload.seat_count != 0 && payload.seat_params.is_none() { return Err(Error::Unsupported("head seat replay without stored parameters")); }
                GemSettingStyle::Head { shape: record.spec.shape, params: payload.params, level: payload.level, seats: payload.seat_params }
            }
            _ => return Err(Error::Unsupported("saving this setting style")),
        };
        if params.as_ref().is_some_and(|prior| prior != &current) { return Err(Error::Invalid("conflicting setting style")); }
        params = Some(current);
        session.setting_sources.push(controller.document().stamp(*id)?);
    }
    style.edit = GemEdit::default();
    style.version = lamynus_core::gem_edits::GEM_SETTING_STYLE_VERSION;
    style.setting = Some(params.ok_or(Error::Missing("setting style"))?);
    style.validate()?;
    Ok(style)
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ImportedBezelPayload {
    schema: String,
    pub(super) gem_id: GemId,
    source_sha256: [u8; 32],
    parameters: lamynus_exchange::matrix_style::MatrixBezelParameters,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    finger_cut: Option<ImportedBezelFingerCut>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportedBezelFingerCut {
    rail: ObjectId,
    radius_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capture: Option<ImportedBezelCutCapture>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportedBezelCutCapture {
    gem_placement: Transform,
    gem_geometry_revision: u64,
    gem_spec: GemSpec,
    #[serde(default = "Transform::identity")]
    body_placement: Transform,
    body_source_sha256: [u8; 32],
    body_topology_sha256: [u8; 32],
}

pub(super) fn imported_bezel_payload(extension: &lamynus_core::model::Extension) -> Result<ImportedBezelPayload> {
    if extension.version != 1 { return Err(Error::Invalid("imported bezel version")); }
    let payload: ImportedBezelPayload = serde_json::from_str(&extension.payload).map_err(|_| Error::Invalid("imported bezel metadata"))?;
    if payload.schema != "lamynus.imported-bezel.v1" { return Err(Error::Invalid("imported bezel schema")); }
    Ok(payload)
}

pub(super) fn checked_imported_bezel(controller: &Controller, source_id: ObjectId, source_record: &GemRecord,
    body: &Entity) -> Result<ImportedBezelPayload> {
    let payload = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
        .ok_or(Error::Missing("imported bezel metadata"))?)?;
    let source = controller.document().entities.get(&source_id).ok_or(Error::Stale("imported bezel gem"))?;
    if payload.parameters.boolean {
        check_imported_finger_cut_capture(&payload, source, source_record, body)?;
        // A verified world-space cut still cannot use the ordinary local-mesh
        // Flow/Match/Save replay; it must be rebuilt or transformed explicitly.
        return Err(Error::Unsupported("finger cut replay is not yet supported"));
    }
    let expected = payload.parameters.build_round_bezel_mesh(&source_record.spec, controller.coordinator.limits())?;
    if payload.gem_id != source_record.gem_id || body.placement != source.placement || body.geometry != Geometry::Mesh(expected) {
        return Err(Error::Unsupported("modified imported bezel cannot be reused"));
    }
    Ok(payload)
}

fn check_imported_finger_cut_capture(payload: &ImportedBezelPayload, source: &Entity,
    source_record: &GemRecord, body: &Entity) -> Result<()> {
    let cut = payload.finger_cut.as_ref().ok_or(Error::Unsupported("finger cut metadata missing"))?;
    let capture = cut.capture.as_ref().ok_or(Error::Unsupported("finger cut source proof missing"))?;
    let Geometry::Brep(brep) = &body.geometry else { return Err(Error::Unsupported("modified imported bezel cannot be reused")); };
    let (source_hash, topology_hash) = brep.canonical_fingerprints();
    if payload.gem_id != source_record.gem_id || source_record.spec != capture.gem_spec || source.placement != capture.gem_placement
        || source.geometry_revision != capture.gem_geometry_revision || body.placement != capture.body_placement
        || source_hash != capture.body_source_sha256 || topology_hash != capture.body_topology_sha256
        || !cut.radius_mm.is_finite() || cut.radius_mm <= 0.0 {
        return Err(Error::Unsupported("modified imported bezel cannot be reused"));
    }
    Ok(())
}

/// Flow a validated bezel as a rigid body. Boolean bodies contain world-space
/// geometry, whereas the older non-Boolean mesh is in gem-local coordinates.
pub(super) fn flow_imported_bezel_placement(controller: &Controller, source_id: ObjectId,
    record: &GemRecord, body: &Entity, next_gem: Transform) -> Result<Transform> {
    let payload = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
        .ok_or(Error::Missing("imported bezel metadata"))?)?;
    if payload.parameters.boolean {
        let source = controller.document().entities.get(&source_id).ok_or(Error::Stale("imported bezel gem"))?;
        check_imported_finger_cut_capture(&payload, source, record, body)?;
        let delta = next_gem.compose(lamynus_core::top11::inverse_affine(source.placement)?)?;
        delta.compose(body.placement)
    } else {
        checked_imported_bezel(controller, source_id, record, body)?;
        Ok(next_gem)
    }
}

/// Rebind provenance when Flow copies or moves a validated imported bezel.
pub(super) fn flow_imported_bezel_extension(body: &Entity, next_gem: GemId,
    gem_placement: Transform, gem_revision: u64, body_placement: Transform) -> Result<lamynus_core::model::Extension> {
    let mut payload = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
        .ok_or(Error::Missing("imported bezel metadata"))?)?;
    payload.gem_id = next_gem;
    if payload.parameters.boolean {
        let capture = payload.finger_cut.as_mut().and_then(|cut| cut.capture.as_mut())
            .ok_or(Error::Unsupported("finger cut source proof missing"))?;
        capture.gem_placement = gem_placement;
        capture.gem_geometry_revision = gem_revision;
        capture.body_placement = body_placement;
    }
    let json = serde_json::to_string(&payload).map_err(|_| Error::Invalid("flow imported bezel metadata"))?;
    lamynus_core::model::Extension::new(1, json)
}

fn plan_imported_round_bezel(controller: &Controller, session: &mut GemEditsSession,
    targets: &[ObjectId], params: &lamynus_exchange::matrix_style::MatrixBezelParameters, source_sha256: [u8; 32]) -> Result<()> {
    let limits = controller.coordinator.limits();
    let layer = controller.document().current_layer;
    controller.ensure_layer_writable(layer)?;
    let mut bytes = 0_u64;
    let mut plans: Vec<Entity> = Vec::new();
    let mut sources = Vec::new();
    // Reuse an already staged local mesh for repeated gem specifications.  The
    // cache holds only indices, so it does not retain an extra copy of a mesh.
    let mut mesh_cache: Vec<(GemSpec, usize, u64)> = Vec::new();
    for id in targets {
        let target = controller.document().entities.get(id).ok_or(Error::Stale("imported bezel target"))?;
        let record = editable_gem(target).ok_or(Error::Invalid("imported bezel target"))?;
        if !style_rigid_transform(target.placement) { return Err(Error::Unsupported("imported bezel target transform")); }
        controller.ensure_layer_writable(target.attributes.layer)?;
        let (mesh, mesh_bytes) = if let Some((_, index, mesh_bytes)) = mesh_cache.iter().find(|(spec, _, _)| *spec == record.spec) {
            let Geometry::Mesh(mesh) = &plans[*index].geometry else { return Err(Error::Invalid("imported bezel preview geometry")); };
            (mesh.clone(), *mesh_bytes)
        } else {
            let mesh = params.build_round_bezel_mesh(&record.spec, limits)?;
            let mesh_bytes = mesh.validate(limits)?.bytes;
            if mesh_cache.len() < 16 { mesh_cache.push((record.spec.clone(), plans.len(), mesh_bytes)); }
            (mesh, mesh_bytes)
        };
        bytes = bytes.checked_add(mesh_bytes).ok_or(Error::Overflow("imported bezel preview"))?;
        if bytes > limits.max_bytes || plans.len() as u64 >= limits.max_outputs {
            return Err(Error::Budget("imported bezel preview"));
        }
        let payload = ImportedBezelPayload { schema: "lamynus.imported-bezel.v1".to_owned(), gem_id: record.gem_id,
            source_sha256, parameters: params.clone(), finger_cut: None };
        let payload = serde_json::to_string(&payload).map_err(|_| Error::Invalid("imported bezel metadata"))?;
        let mut body = Entity::new("Imported Bezel", Geometry::Mesh(mesh), layer);
        body.placement = target.placement;
        body.extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), lamynus_core::model::Extension::new(1, payload)?);
        sources.push(controller.document().stamp(*id)?);
        plans.push(body);
    }
    session.setting_sources.extend(sources);
    session.setting_plans.extend(plans);
    Ok(())
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ImportedProngPayload {
    schema: String,
    pub(super) feature_id: String,
    pub(super) gem_id: GemId,
    source_sha256: [u8; 32],
    pub(super) section: lamynus_exchange::matrix_style::MatrixProngSection,
    pub(super) angle_deg: f64,
    #[serde(default = "default_imported_prong_angles")]
    angles: Vec<f64>,
    pub(super) nudge_percent: f64,
    #[serde(default)]
    pub(super) rotate_deg: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportedProngRecipe {
    section: lamynus_exchange::matrix_style::MatrixProngSection,
    #[serde(default = "default_imported_prong_angles")]
    angles: Vec<f64>,
    nudge_percent: f64,
    #[serde(default)]
    rotate_deg: f64,
}

fn default_imported_prong_angles() -> Vec<f64> { vec![45., 135., 225., 315.] }

fn validate_imported_prong_angles(angles: &[f64]) -> Result<()> {
    if !(2..=6).contains(&angles.len()) || angles.iter().any(|angle| !angle.is_finite() || !(0.0..360.0).contains(angle))
        || angles.iter().enumerate().any(|(i, angle)| angles[..i].contains(angle)) {
        return Err(Error::Invalid("imported prong angles"));
    }
    Ok(())
}

pub(super) fn imported_prong_payload(extension: &lamynus_core::model::Extension) -> Result<ImportedProngPayload> {
    if extension.version != 1 { return Err(Error::Invalid("imported prong version")); }
    let payload: ImportedProngPayload = serde_json::from_str(&extension.payload).map_err(|_| Error::Invalid("imported prong metadata"))?;
    validate_imported_prong_angles(&payload.angles)?;
    if payload.schema != "lamynus.imported-prong.v1" || payload.feature_id.is_empty()
        || !payload.angle_deg.is_finite() || !payload.nudge_percent.is_finite() || !payload.rotate_deg.is_finite() {
        return Err(Error::Invalid("imported prong metadata"));
    }
    Ok(payload)
}

/// Stage the sampled one-gem layout independently on selected targets. Size
/// interpolation and placement remain approximations of the native multi-gem builder.
fn plan_imported_prongs(controller: &Controller, session: &mut GemEditsSession,
    style: &lamynus_exchange::matrix_style::MatrixStyle, source_sha256: [u8; 32]) -> Result<()> {
    if session.targets.is_empty() { return Err(Error::Missing("prong preview gem")); }
    // Native dispatch repeats the one-gem layout only for middle option 10;
    // other multi-gem modes use separate shared-prong branches.
    if session.targets.len() > 1 && style.integer("ProngMiddleOption")? != Some(10) {
        return Err(Error::Unsupported("Matrix shared-prong multi-gem layout"));
    }
    // The native range is based on center-to-girdle distance, not diameter.
    let mut radii = Vec::with_capacity(session.targets.len());
    for &target in &session.targets { radii.push(verified_imported_prong_target(controller, target, true)?.spec.width_mm * 0.5); }
    let min = radii.iter().copied().fold(f64::INFINITY, f64::min);
    let max = radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let angles = style.single_gem_prong_layout()?.ok_or(Error::Unsupported("prong preview layout"))?;
    let rotate = style.double("ProngRotate")?.unwrap_or(0.0);
    let nudge = style.double("Prongnudge")?.ok_or(Error::Missing("Matrix prong nudge"))?;
    let mut staged = session.clone();
    let mut groups: Vec<(lamynus_exchange::matrix_style::MatrixProngSection, Vec<ObjectId>)> = Vec::new();
    for (&target, radius) in session.targets.iter().zip(radii) {
        let fraction = if max - min <= 0.001 { 1.0 } else { (radius - min) / (max - min) };
        let section = style.prong_section_at_fraction(fraction)?.ok_or(Error::Unsupported("prong preview layout"))?;
        if let Some((_, targets)) = groups.iter_mut().find(|(existing, _)| *existing == section) {
            targets.push(target);
        } else {
            groups.push((section, vec![target]));
        }
    }
    for (section, targets) in groups {
        plan_imported_prong_recipe(controller, &mut staged, &targets, section, angles.clone(), nudge, rotate, source_sha256)?;
    }
    session.setting_sources = staged.setting_sources;
    session.setting_plans = staged.setting_plans;
    Ok(())
}

fn verified_imported_prong_target(controller: &Controller, id: ObjectId, require_writable: bool) -> Result<GemRecord> {
    let target = controller.document().entities.get(&id).ok_or(Error::Stale("prong preview target"))?;
    let record = editable_gem(target).ok_or(Error::Invalid("prong preview target"))?;
    if require_writable { controller.ensure_layer_writable(target.attributes.layer)?; }
    if record.spec.shape != GemShape::Round || record.spec.profile.is_some() || !style_rigid_transform(target.placement) {
        return Err(Error::Unsupported("prong preview needs a rigid round gem"));
    }
    let verified = std::cell::RefCell::new(None);
    let (source_placement, source_spec) = super::gem_placement::object_prong_source(
        controller.document(), &[id], Some(id), &[], controller.coordinator.limits(), &verified)?;
    if source_spec != record.spec || source_placement != target.placement {
        return Err(Error::Unsupported("prong preview source mismatch"));
    }
    Ok(record)
}

fn plan_imported_prong_recipe(controller: &Controller, session: &mut GemEditsSession, targets: &[ObjectId],
    section: lamynus_exchange::matrix_style::MatrixProngSection, angles: Vec<f64>, nudge: f64,
    rotate_deg: f64, source_sha256: [u8; 32]) -> Result<()> {
    validate_imported_prong_angles(&angles)?;
    if !(0.0..=100.0).contains(&nudge) { return Err(Error::Invalid("Matrix prong nudge")); }
    if !rotate_deg.is_finite() || !(-180.0..=180.0).contains(&rotate_deg) { return Err(Error::Invalid("Matrix prong rotation")); }
    let layer = controller.document().current_layer;
    controller.ensure_layer_writable(layer)?;
    let mesh = section.sampled_mesh(controller.coordinator.limits())?;
    let bytes = mesh.validate(controller.coordinator.limits())?.bytes;
    let count = targets.len().checked_mul(angles.len()).ok_or(Error::Overflow("prong preview"))?;
    let existing_bytes = session.setting_plans.iter().try_fold(0_u64, |total, entity| {
        let Geometry::Mesh(mesh) = &entity.geometry else { return Err(Error::Invalid("prong preview geometry")) };
        total.checked_add(mesh.validate(controller.coordinator.limits())?.bytes).ok_or(Error::Overflow("prong preview"))
    })?;
    if count.checked_add(session.setting_plans.len()).ok_or(Error::Overflow("prong preview"))? as u64 > controller.coordinator.limits().max_outputs
        || bytes.checked_mul(count as u64).and_then(|value| value.checked_add(existing_bytes)).ok_or(Error::Overflow("prong preview"))? > controller.coordinator.limits().max_bytes {
        return Err(Error::Budget("prong preview"));
    }
    let mut plans = Vec::new();
    let mut sources = Vec::new();
    for &id in targets {
        let record = verified_imported_prong_target(controller, id, true)?;
        let target = &controller.document().entities[&id];
        let radius = record.spec.width_mm * 0.5 + section.top_radius_mm * (1.0 - nudge / 100.0);
        sources.push(controller.document().stamp(id)?);
        let feature_id = format!("imported-prong-{}", uuid::Uuid::new_v4());
        for &angle in &angles {
        let payload = ImportedProngPayload { schema: "lamynus.imported-prong.v1".to_owned(), feature_id: feature_id.clone(),
            gem_id: record.gem_id, source_sha256, section, angle_deg: angle, angles: angles.clone(), nudge_percent: nudge, rotate_deg };
        let payload = serde_json::to_string(&payload).map_err(|_| Error::Invalid("imported prong metadata"))?;
        let mut body = Entity::new("Imported Prong", Geometry::Mesh(mesh.clone()), layer);
        body.placement = imported_prong_placement(target.placement, radius, angle, rotate_deg)?;
        body.extensions.insert(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT.to_owned(), lamynus_core::model::Extension::new(1, payload)?);
        plans.push(body);
        }
    }
    session.setting_sources.extend(sources);
    session.setting_plans.extend(plans);
    Ok(())
}

pub(super) fn imported_prong_placement(gem: Transform, radius: f64, angle_deg: f64, rotate_deg: f64) -> Result<Transform> {
    let angle = angle_deg.to_radians();
    let (sin, cos) = angle.sin_cos();
    let offset = Transform::translation([radius * cos, radius * sin, 0.0]);
    let rotation = lamynus_core::top11::rotation([0.; 3], [-sin, cos, 0.], rotate_deg)?;
    gem.compose(offset.compose(rotation)?)
}

pub(super) fn checked_imported_prong_feature(controller: &Controller, source_id: ObjectId,
    source_record: &GemRecord, feature: &GemSettingReference) -> Result<ImportedProngPayload> {
    if !(2..=6).contains(&feature.objects.len()) { return Err(Error::Invalid("imported prong count")); }
    let record = verified_imported_prong_target(controller, source_id, false)?;
    if record.gem_id != source_record.gem_id || record.spec != source_record.spec {
        return Err(Error::Stale("imported prong gem"));
    }
    let source = &controller.document().entities[&source_id];
    let mut first: Option<ImportedProngPayload> = None;
    let mut expected_mesh = None;
    let mut seen = Vec::new();
    for id in &feature.objects {
        let body = controller.document().entities.get(id).ok_or(Error::Stale("imported prong source"))?;
        let payload = imported_prong_payload(body.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT)
            .ok_or(Error::Missing("imported prong metadata"))?)?;
        if payload.gem_id != record.gem_id || payload.feature_id != feature.feature_id
            || !(0.0..=100.0).contains(&payload.nudge_percent) {
            return Err(Error::Invalid("imported prong metadata"));
        }
        if let Some(previous) = &first {
            if payload.section != previous.section || payload.nudge_percent != previous.nudge_percent || payload.rotate_deg != previous.rotate_deg
                || payload.source_sha256 != previous.source_sha256 || payload.angles != previous.angles { return Err(Error::Invalid("conflicting imported prong metadata")); }
        }
        if payload.angles.len() != feature.objects.len() || !payload.angles.contains(&payload.angle_deg) {
            return Err(Error::Invalid("imported prong angle"));
        }
        if seen.contains(&payload.angle_deg) { return Err(Error::Invalid("duplicate imported prong angle")); }
        seen.push(payload.angle_deg);
        let radius = record.spec.width_mm * 0.5 + payload.section.top_radius_mm * (1.0 - payload.nudge_percent / 100.0);
        let expected_placement = imported_prong_placement(source.placement, radius, payload.angle_deg, payload.rotate_deg)?;
        if expected_mesh.is_none() { expected_mesh = Some(payload.section.sampled_mesh(controller.coordinator.limits())?); }
        if body.placement != expected_placement || !matches!((&body.geometry, &expected_mesh),
            (Geometry::Mesh(actual), Some(expected)) if actual == expected) {
            return Err(Error::Unsupported("modified imported prong cannot be reused"));
        }
        if first.is_none() { first = Some(payload); }
    }
    first.ok_or(Error::Missing("imported prong feature"))
}

fn plan_saved_setting(controller: &Controller, session: &mut GemEditsSession,
    style: &lamynus_core::gem_edits::GemSettingStyle) -> Result<()> {
    use lamynus_core::{gem_edits::GemSettingStyle, model::{SETTINGS_BEZEL_SLOT, SETTINGS_SCALLOP_SLOT, SETTINGS_HEAD_SLOT},
        settings::{bezel, head::{self, GemGirdle}}};
    use super::head_commands::{BezelPayload, ScallopPayload, HeadPayload};
    if let GemSettingStyle::ImportedRoundProng { recipe, source_sha256 } = style {
        let recipe: ImportedProngRecipe = serde_json::from_str(recipe).map_err(|_| Error::Invalid("imported prong style recipe"))?;
        let targets = session.targets.clone();
        return plan_imported_prong_recipe(controller, session, &targets, recipe.section,
            recipe.angles, recipe.nudge_percent, recipe.rotate_deg, *source_sha256);
    }
    if let GemSettingStyle::ImportedRoundBezel { recipe, source_sha256 } = style {
        let parameters: lamynus_exchange::matrix_style::MatrixBezelParameters = serde_json::from_str(recipe)
            .map_err(|_| Error::Invalid("imported bezel style recipe"))?;
        let targets = session.targets.clone();
        return plan_imported_round_bezel(controller, session, &targets, &parameters, *source_sha256);
    }
    if let GemSettingStyle::Prong { source, sites } = style {
        use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::prong};
        use super::settings_commands::ProngPayload;
        let layer = controller.document().current_layer;
        controller.ensure_layer_writable(layer)?;
        let mut bytes = 0u64;
        for id in &session.targets {
            let entity = controller.document().entities.get(id).ok_or(Error::Stale("style target"))?;
            let record = gem_record(entity).ok_or(Error::Stale("style target"))?;
            if !style_rigid_transform(entity.placement) { return Err(Error::Unsupported("prong style target transform")); }
            let round_resize = source.shape == GemShape::Round && record.spec.shape == GemShape::Round;
            if !round_resize && record.spec != *source { return Err(Error::Unsupported("prong style requires identical fancy gems")); }
            controller.ensure_layer_writable(entity.attributes.layer)?;
            session.setting_sources.push(controller.document().stamp(*id)?);
            let center = entity.placement.point([0.;3])?;
            let feature = format!("loaded-prong-{}", uuid::Uuid::new_v4());
            for item in sites {
                let mut site = item.site.clone();
                let radius = site.placement_radius_mm + if round_resize { (record.spec.width_mm-source.width_mm)*0.5 } else { 0. };
                if !radius.is_finite() || radius <= 0. { return Err(Error::Invalid("prong style radius")); }
                let radial = site.frame.origin.map(|v| v/site.placement_radius_mm);
                let direction = style_transform_vector(entity.placement, radial);
                if ((direction.iter().map(|v| v*v).sum::<f64>()).sqrt()-1.).abs()>1e-6 { return Err(Error::Invalid("prong style frame")); }
                site.frame.origin = std::array::from_fn(|i| center[i] + direction[i]*radius);
                site.frame.x = style_transform_vector(entity.placement, site.frame.x); site.frame.y = style_transform_vector(entity.placement, site.frame.y);
                site.frame.z = style_transform_vector(entity.placement, site.frame.z);
                site.anchor_normal = style_transform_vector(entity.placement, site.anchor_normal);
                site.anchor_side = style_transform_vector(entity.placement, site.anchor_side);
                site.anchor_tangent = style_transform_vector(entity.placement, site.anchor_tangent);
                site.anchor_center = center; site.anchor_id = record.gem_id.to_string(); site.placement_radius_mm = radius;
                let mesh = prong::build_prong(&site, &item.params)?;
                bytes = bytes.checked_add(mesh.validate(controller.coordinator.limits())?.bytes).ok_or(Error::Overflow("prong style preview"))?;
                if bytes > controller.coordinator.limits().max_bytes || session.setting_plans.len() as u64 >= controller.coordinator.limits().max_outputs { return Err(Error::Budget("prong style preview")); }
                let mut body = Entity::new("Prong", Geometry::Mesh(mesh), layer);
                body.extensions.insert(SETTINGS_PRONG_SLOT.to_owned(), ProngPayload::new(&feature, &site, &item.params).extension()?);
                session.setting_plans.push(body);
            }
        }
        return Ok(());
    }
    let shape = match style { GemSettingStyle::Bezel { shape, .. } | GemSettingStyle::Scallop { shape, .. }
        | GemSettingStyle::Head { shape, .. } => *shape, GemSettingStyle::Prong { .. } | GemSettingStyle::ImportedRoundBezel { .. }
        | GemSettingStyle::ImportedRoundProng { .. } => unreachable!() };
    let layer = controller.document().current_layer;
    controller.ensure_layer_writable(layer)?;
    let mut bytes = 0u64;
    for id in &session.targets {
        let entity = controller.document().entities.get(id).ok_or(Error::Stale("style target"))?;
        let record = gem_record(entity).ok_or(Error::Stale("style target"))?;
        if record.spec.shape != shape { return Err(Error::Invalid("setting style requires matching gem shape")); }
        controller.ensure_layer_writable(entity.attributes.layer)?;
        session.setting_sources.push(controller.document().stamp(*id)?);
        let mut girdle = GemGirdle::from_spec(&record.spec, &entity.placement)?;
        girdle.gem_id = format!("gem:{}", record.gem_id.object());
        let feature = format!("loaded-setting-{}", uuid::Uuid::new_v4());
        let (slot, payload, bodies) = match style {
            GemSettingStyle::Bezel { params, .. } => {
                let result = bezel::build(&girdle, params)?;
                let mut bodies = vec![("Bezel", result.mesh)];
                if let Some(mesh) = result.finger_rail { bodies.push(("Finger Rail", mesh)); }
                (SETTINGS_BEZEL_SLOT, BezelPayload::new(&feature, &girdle.gem_id, params).extension()?, bodies)
            }
            GemSettingStyle::Scallop { params, .. } => {
                let result = bezel::build_scallop(&girdle, params)?;
                (SETTINGS_SCALLOP_SLOT, ScallopPayload::new(&feature, &girdle.gem_id, params).extension()?,
                    result.cutters.into_iter().map(|mesh| ("Scallop Cutter", mesh)).collect())
            }
            GemSettingStyle::Prong { .. } | GemSettingStyle::ImportedRoundBezel { .. } | GemSettingStyle::ImportedRoundProng { .. } => unreachable!(),
            GemSettingStyle::Head { params, level, seats, .. } => {
                let result = head::build(&girdle, params)?;
                let mut bodies = Vec::new();
                bodies.extend(result.prongs.into_iter().map(|item| ("Prong", item.mesh)));
                bodies.extend(result.rails.into_iter().map(|item| ("Gallery Rail", item.mesh)));
                if let Some(band) = result.half_bezel { bodies.push(("Half Bezel", band.mesh)); }
                let mut payload = HeadPayload::new(&feature, &girdle.gem_id, params, *level);
                payload.seat_params = seats.clone();
                if let Some(seats) = seats.as_ref().filter(|seats| seats.depth_mm > 0.) {
                    if entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT).is_some() {
                        return Err(Error::Unsupported("loading head seats on a gem with existing seat history"));
                    }
                    let Geometry::Mesh(mesh) = &entity.geometry else { return Err(Error::Unsupported("head seats require a mesh gem")); };
                    let world = lamynus_core::top11::bake_geometry(&Geometry::Mesh(mesh.clone()), entity.placement, controller.coordinator.limits())?;
                    let Geometry::Mesh(world) = world else { return Err(Error::Invalid("head seat gem")); };
                    let cut = head::cut_seats(&world, &girdle, seats)?;
                    if cut.removed_mm3 > 1e-9 {
                        payload.seat_count = cut.count() as u8;
                        payload.seat_cut_removed_mm3 = cut.removed_mm3;
                        let inverse = lamynus_core::top11::inverse_affine(entity.placement)?;
                        let local = lamynus_core::top11::bake_geometry(&Geometry::Mesh(cut.seated), inverse, controller.coordinator.limits())?;
                        let Geometry::Mesh(mesh) = local else { return Err(Error::Invalid("head seat result")); };
                        bytes = bytes.checked_add(mesh.validate(controller.coordinator.limits())?.bytes).ok_or(Error::Overflow("setting style seats"))?;
                        if bytes > controller.coordinator.limits().max_bytes { return Err(Error::Budget("setting style seats")); }
                        session.setting_seat_edits.push(GemMatchedSeat { target: *id, mesh, payload: payload.extension()? });
                    }
                }
                (SETTINGS_HEAD_SLOT, payload.extension()?, bodies)
            }
        };
        for (name, mesh) in bodies {
            bytes = bytes.checked_add(mesh.validate(controller.coordinator.limits())?.bytes).ok_or(Error::Overflow("setting style preview"))?;
            if bytes > controller.coordinator.limits().max_bytes || session.setting_plans.len() as u64 >= controller.coordinator.limits().max_outputs {
                return Err(Error::Budget("setting style preview"));
            }
            let mut body = Entity::new(name, Geometry::Mesh(mesh), layer);
            body.extensions.insert(slot.to_owned(), payload.clone());
            session.setting_plans.push(body);
        }
    }
    Ok(())
}

fn plan_gem_attribute_style(controller: &Controller, session: &mut GemEditsSession, style: &GemStyle) -> Result<()> {
    let limits = controller.coordinator.limits();
    let mut preview_bytes = 0u64;
    for target in session.targets.clone() {
        let entity = controller.document().entities.get(&target).ok_or(Error::Stale("gem style target"))?;
        let record = gem_record(entity).ok_or(Error::Stale("gem style target"))?;
        let applied = style.apply(&record)?;
        let source = controller.document().stamp(target)?;
        session.style_sources.push(source);
        if style.edit.changes_geometry() {
            let mesh = build_mesh(&applied.spec)?.mesh;
            preview_bytes = preview_bytes.checked_add(mesh.validate(limits)?.bytes)
                .ok_or(Error::Overflow("gem style preview"))?;
            if preview_bytes > limits.max_bytes { return Err(Error::Budget("gem style preview")); }
            session.attribute_previews.push(GemAttributePreview { source, mesh, placement: entity.placement });
        }
        session.plans.push(GemEditPlan { target, geometry_changed: style.edit.changes_geometry(), record: applied, label: None });
    }
    Ok(())
}

/// Discover existing setting records by gem identity rather than by proximity.
/// This index is read-only: a reference is not proof that a Matrix style can be replayed.
fn setting_features<'a>(entities: impl Iterator<Item = &'a Entity>, gem: GemId, max_outputs: u64)
    -> Result<std::collections::BTreeMap<(&'static str, String), Vec<ObjectId>>> {
    use lamynus_core::model::{SETTINGS_BEZEL_SLOT, SETTINGS_HEAD_SLOT, SETTINGS_SCALLOP_SLOT, SETTINGS_PRONG_SLOT};
    use super::head_commands::{BezelPayload, HeadPayload, ScallopPayload};
    use super::settings_commands::ProngPayload;
    use lamynus_core::settings::prong::ProngSiteKind;
    let plain = gem.to_string();
    let named = format!("gem:{plain}");
    let mut features = std::collections::BTreeMap::<(&'static str, String), Vec<ObjectId>>::new();
    let mut count = 0_u64;
    let mut insert = |kind, feature: String, entity: ObjectId| -> Result<()> {
        if feature.is_empty() { return Err(Error::Invalid("setting feature id")); }
        count = count.checked_add(1).ok_or(Error::Overflow("gem setting references"))?;
        if count > max_outputs { return Err(Error::Budget("gem setting references")); }
        features.entry((kind, feature)).or_default().push(entity);
        Ok(())
    };
    for entity in entities {
        if let Some(value) = entity.extension(SETTINGS_BEZEL_SLOT).and_then(BezelPayload::from_extension)
            && value.gem_id == named { insert("Bezel", value.feature_id, entity.id)?; }
        if let Some(value) = entity.extension(SETTINGS_HEAD_SLOT).and_then(HeadPayload::from_extension)
            && value.gem_id == named { insert("Head", value.feature_id, entity.id)?; }
        if let Some(value) = entity.extension(SETTINGS_SCALLOP_SLOT).and_then(ScallopPayload::from_extension)
            && value.gem_id == named { insert("Scallop", value.feature_id, entity.id)?; }
        if let Some(value) = entity.extension(SETTINGS_PRONG_SLOT).and_then(ProngPayload::from_extension)
            && matches!(value.site.kind, ProngSiteKind::Gem { .. }) && value.site.anchor_id == plain {
            insert("Prong", value.feature_id, entity.id)?;
        }
        if let Some(extension) = entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT) {
            let value = imported_bezel_payload(extension)?;
            if value.gem_id == gem { insert("Imported Bezel", entity.id.to_string(), entity.id)?; }
        }
        if let Some(extension) = entity.extension(lamynus_core::model::IMPORTED_PRONG_STYLE_SLOT) {
            let value = imported_prong_payload(extension)?;
            if value.gem_id == gem { insert("Imported Prong", value.feature_id, entity.id)?; }
        }
    }
    if features.len() as u64 > max_outputs { return Err(Error::Budget("gem setting features")); }
    Ok(features)
}

pub fn linked_setting_styles(controller: &Controller, gem: GemId) -> Result<Vec<GemSettingReference>> {
    use lamynus_core::model::SETTINGS_HEAD_SLOT;
    use super::head_commands::HeadPayload;
    let features = setting_features(controller.document().entities.values(), gem, controller.coordinator.limits().max_outputs)?;
    let source = controller.document().entities.values().find_map(|entity|
        gem_record(entity).filter(|record| record.gem_id == gem).map(|record| (entity, record)));
    let source_shape = source.as_ref().map(|(_, record)| record.spec.shape);
    Ok(features.into_iter().map(|((kind, feature_id), objects)| {
        let can_apply = match kind {
            "Bezel" | "Scallop" => true,
            // Replaying a cut needs the Ring Rail and a fresh Boolean; the
            // ordinary imported-mesh replay cannot reproduce that result.
            "Imported Bezel" => objects.iter().all(|id| controller.document().entities.get(id)
                .and_then(|entity| entity.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT))
                .and_then(|extension| imported_bezel_payload(extension).ok())
                .is_some_and(|payload| !payload.parameters.boolean && payload.finger_cut.is_none())),
            "Prong" => source_shape.is_some(),
            "Imported Prong" => source_shape == Some(GemShape::Round) && (2..=6).contains(&objects.len()),
            // Older seat-bearing records have insufficient parameters for replay.
            "Head" => objects.iter().all(|id| controller.document().entities.get(id)
                .and_then(|entity| entity.extension(SETTINGS_HEAD_SLOT)).and_then(HeadPayload::from_extension)
                .is_some_and(|payload| payload.seat_count == 0 || payload.seat_params.is_some())),
            _ => false,
        };
        let can_save = can_apply || (kind == "Imported Bezel" && objects.len() == 1
            && source.as_ref().is_some_and(|(source, record)| controller.document().entities.get(&objects[0])
                .and_then(|body| body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
                    .and_then(|extension| imported_bezel_payload(extension).ok())
                    .map(|payload| (body, payload)))
                .is_some_and(|(body, payload)| payload.parameters.boolean
                    && check_imported_finger_cut_capture(&payload, source, record, body).is_ok())));
        let can_apply = can_apply || (kind == "Imported Bezel" && can_save && cfg!(feature = "occt-brep"));
        GemSettingReference { kind, feature_id, objects, can_apply, can_save }
    }).collect())
}

fn plan_matching_prongs(controller: &Controller, session: &mut GemEditsSession, source_id: ObjectId,
    source_record: &GemRecord, style: &GemSettingReference, layer: Option<lamynus_core::identity::LayerId>, mesh_bytes: &mut u64) -> Result<()> {
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::prong::{self, ProngSiteKind}};
    use super::settings_commands::ProngPayload;
    let source = controller.document().entities.get(&source_id).ok_or(Error::Stale("gem match source"))?;
    if !style_rigid_transform(source.placement) { return Err(Error::Unsupported("prong match source transform")); }
    let inverse = lamynus_core::top11::inverse_affine(source.placement)?;
    let source_center = source.placement.point([0.;3])?;
    let mut features = std::collections::BTreeMap::new();
    for id in &style.objects {
        let body = controller.document().entities.get(id).ok_or(Error::Stale("gem match prong"))?;
        let payload = body.extension(SETTINGS_PRONG_SLOT).and_then(ProngPayload::from_extension).ok_or(Error::Invalid("gem match prong payload"))?;
        let source_site = placed_prong_site(body, payload.site.clone())?;
        if !matches!(source_site.kind, ProngSiteKind::Gem { .. }) || source_site.anchor_id != source_record.gem_id.to_string() {
            return Err(Error::Invalid("gem match prong anchor"));
        }
        let distance = |a: [f64;3], b: [f64;3]| (0..3).map(|i| (a[i]-b[i]).powi(2)).sum::<f64>().sqrt();
        if distance(source_site.anchor_center, source_center) > 1e-6 { return Err(Error::Stale("gem match prong anchor")); }
        session.setting_sources.push(controller.document().stamp(*id)?);
        for target in session.targets.iter().take(session.targets.len().saturating_sub(1)) {
            let entity = controller.document().entities.get(target).ok_or(Error::Stale("gem match target"))?;
            let record = gem_record(entity).ok_or(Error::Stale("gem match target"))?;
            if !style_rigid_transform(entity.placement) { return Err(Error::Unsupported("prong match target transform")); }
            let round_resize = source_record.spec.shape == GemShape::Round && record.spec.shape == GemShape::Round;
            if !round_resize && record.spec != source_record.spec {
                return Err(Error::Unsupported("prong match requires identical fancy gems"));
            }
            controller.ensure_layer_writable(entity.attributes.layer)?;
            session.setting_sources.push(controller.document().stamp(*target)?);
            let transform = entity.placement.compose(inverse)?;
            let vector = |v: [f64;3]| -> [f64;3] { std::array::from_fn(|i| (0..3).map(|j| transform.0[i][j]*v[j]).sum()) };
            let mut site = source_site.clone();
            let radius = site.placement_radius_mm + if round_resize { (record.spec.width_mm-source_record.spec.width_mm)*0.5 } else { 0. };
            if !radius.is_finite() || radius <= 0. || site.placement_radius_mm <= 1e-9 { return Err(Error::Invalid("gem match prong radius")); }
            let radial: [f64;3] = std::array::from_fn(|i| (site.frame.origin[i]-site.anchor_center[i])/site.placement_radius_mm);
            let direction = vector(radial);
            if ((direction.iter().map(|v| v*v).sum::<f64>()).sqrt()-1.).abs()>1e-6 { return Err(Error::Invalid("gem match prong frame")); }
            site.anchor_center = entity.placement.point([0.;3])?;
            site.frame.origin = std::array::from_fn(|i| site.anchor_center[i] + direction[i]*radius);
            site.frame.x = vector(site.frame.x); site.frame.y = vector(site.frame.y); site.frame.z = vector(site.frame.z);
            site.anchor_normal = vector(site.anchor_normal); site.anchor_side = vector(site.anchor_side); site.anchor_tangent = vector(site.anchor_tangent);
            site.placement_radius_mm = radius;
            site.anchor_id = record.gem_id.to_string();
            let mesh = prong::build_prong(&site, &payload.params)?;
            *mesh_bytes = mesh_bytes.checked_add(mesh.validate(controller.coordinator.limits())?.bytes).ok_or(Error::Overflow("gem match settings"))?;
            if *mesh_bytes > controller.coordinator.limits().max_bytes || session.setting_plans.len() as u64 >= controller.coordinator.limits().max_outputs {
                return Err(Error::Budget("gem match settings"));
            }
            // All prongs in this copied feature share one newly generated feature id.
            let feature = features.entry(*target).or_insert_with(|| format!("matched-prong-{}", uuid::Uuid::new_v4()));
            let mut result = Entity::new("Prong", Geometry::Mesh(mesh), layer);
            result.extensions.insert(SETTINGS_PRONG_SLOT.to_owned(), ProngPayload::new(feature, &site, &payload.params).extension()?);
            session.setting_plans.push(result);
        }
    }
    Ok(())
}

fn plan_matching_settings(controller: &Controller, session: &mut GemEditsSession,
    source_id: ObjectId, source_record: &GemRecord, styles: &[GemSettingReference]) -> Result<()> {
    use lamynus_core::{model::{SETTINGS_BEZEL_SLOT, SETTINGS_SCALLOP_SLOT, SETTINGS_HEAD_SLOT}, settings::{bezel, head::{self, GemGirdle}}};
    use super::head_commands::{BezelPayload, ScallopPayload, HeadPayload};
    #[derive(Clone, PartialEq)]
    enum Parameters { Bezel(bezel::BezelParams), Scallop(bezel::ScallopParams), Head(head::HeadParams, head::HeadLevel, Option<head::SeatParams>) }
    let layer = controller.document().current_layer;
    controller.ensure_layer_writable(layer)?;
    session.setting_sources.push(controller.document().stamp(source_id)?);
    let mut mesh_bytes = 0_u64;
    for style in styles {
        if style.kind == "Imported Prong" {
            let payload = checked_imported_prong_feature(controller, source_id, source_record, style)?;
            for id in &style.objects { session.setting_sources.push(controller.document().stamp(*id)?); }
            let targets = session.targets.iter().take(session.targets.len().saturating_sub(1)).copied().collect::<Vec<_>>();
            plan_imported_prong_recipe(controller, session, &targets, payload.section,
                payload.angles, payload.nudge_percent, payload.rotate_deg, payload.source_sha256)?;
            continue;
        }
        if style.kind == "Imported Bezel" {
            if style.objects.len() != 1 { return Err(Error::Invalid("imported bezel bodies")); }
            let body = controller.document().entities.get(&style.objects[0]).ok_or(Error::Stale("imported bezel source"))?;
            let payload = checked_imported_bezel(controller, source_id, source_record, body)?;
            session.setting_sources.push(controller.document().stamp(body.id)?);
            let targets = session.targets.iter().take(session.targets.len().saturating_sub(1)).copied().collect::<Vec<_>>();
            plan_imported_round_bezel(controller, session, &targets, &payload.parameters, payload.source_sha256)?;
            continue;
        }
        if style.kind == "Prong" {
            plan_matching_prongs(controller, session, source_id, source_record, style, layer, &mut mesh_bytes)?;
            continue;
        }
        let mut params = None;
        for id in &style.objects {
            let body = controller.document().entities.get(id).ok_or(Error::Stale("gem match setting"))?;
            let value = match style.kind {
                "Bezel" => Parameters::Bezel(body.extension(SETTINGS_BEZEL_SLOT).and_then(BezelPayload::from_extension)
                    .ok_or(Error::Invalid("gem match bezel payload"))?.params),
                "Scallop" => Parameters::Scallop(body.extension(SETTINGS_SCALLOP_SLOT).and_then(ScallopPayload::from_extension)
                    .ok_or(Error::Invalid("gem match scallop payload"))?.params),
                "Head" => {
                    let payload = body.extension(SETTINGS_HEAD_SLOT).and_then(HeadPayload::from_extension)
                        .ok_or(Error::Invalid("gem match head payload"))?;
                    if payload.seat_count != 0 && payload.seat_params.is_none() {
                        return Err(Error::Unsupported("head seat replay without stored parameters"));
                    }
                    Parameters::Head(payload.params, payload.level, payload.seat_params)
                }
                _ => return Err(Error::Unsupported("matching this setting type is not implemented")),
            };
            if params.as_ref().is_some_and(|existing| existing != &value) {
                return Err(Error::Invalid("conflicting gem match setting payloads"));
            }
            params = Some(value);
            session.setting_sources.push(controller.document().stamp(*id)?);
        }
        let params = params.ok_or(Error::Missing("gem match setting"))?;
        for target in session.targets.iter().take(session.targets.len().saturating_sub(1)) {
            let entity = controller.document().entities.get(target).ok_or(Error::Stale("gem match target"))?;
            let record = gem_record(entity).ok_or(Error::Stale("gem match target"))?;
            if record.spec.shape != source_record.spec.shape { return Err(Error::Invalid("setting style requires matching gem shape")); }
            controller.ensure_layer_writable(entity.attributes.layer)?;
            session.setting_sources.push(controller.document().stamp(*target)?);
            let mut girdle = GemGirdle::from_spec(&record.spec, &entity.placement)?;
            girdle.gem_id = format!("gem:{}", record.gem_id.object());
            let feature = format!("matched-{}-{}", style.kind.to_ascii_lowercase(), uuid::Uuid::new_v4());
            let (slot, payload, bodies) = match &params {
                Parameters::Bezel(params) => {
                    let setting = bezel::build(&girdle, params)?;
                    let mut bodies = vec![("Bezel", setting.mesh)];
                    if let Some(mesh) = setting.finger_rail { bodies.push(("Finger Rail", mesh)); }
                    (SETTINGS_BEZEL_SLOT, BezelPayload::new(&feature, &girdle.gem_id, params).extension()?, bodies)
                }
                Parameters::Scallop(params) => {
                    let setting = bezel::build_scallop(&girdle, params)?;
                    (SETTINGS_SCALLOP_SLOT, ScallopPayload::new(&feature, &girdle.gem_id, params).extension()?,
                        setting.cutters.into_iter().map(|mesh| ("Scallop Cutter", mesh)).collect())
                }
                Parameters::Head(params, level, seat_params) => {
                    let setting = head::build(&girdle, params)?;
                    let mut bodies = Vec::new();
                    bodies.extend(setting.prongs.into_iter().map(|item| ("Prong", item.mesh)));
                    bodies.extend(setting.rails.into_iter().map(|item| ("Gallery Rail", item.mesh)));
                    if let Some(band) = setting.half_bezel { bodies.push(("Half Bezel", band.mesh)); }
                    let mut payload = HeadPayload::new(&feature, &girdle.gem_id, params, *level);
                    payload.seat_params = seat_params.clone();
                    if let Some(seat_params) = seat_params.as_ref().filter(|seat| seat.depth_mm > 0.) {
                        if entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT).is_some() {
                            return Err(Error::Unsupported("matching head seats on a gem with existing seat history"));
                        }
                        if session.setting_seat_edits.iter().any(|edit| edit.target == *target) {
                            return Err(Error::Unsupported("multiple matched heads with seats on one gem"));
                        }
                        let Geometry::Mesh(local_mesh) = &entity.geometry else { return Err(Error::Unsupported("head seats require a mesh gem")); };
                        let world = lamynus_core::top11::bake_geometry(&Geometry::Mesh(local_mesh.clone()), entity.placement, controller.coordinator.limits())?;
                        let Geometry::Mesh(world) = world else { return Err(Error::Invalid("head seat gem")); };
                        let cut = head::cut_seats(&world, &girdle, seat_params)?;
                        if cut.removed_mm3 > 1e-9 {
                            payload.seat_count = cut.count() as u8;
                            payload.seat_cut_removed_mm3 = cut.removed_mm3;
                            let inverse = lamynus_core::top11::inverse_affine(entity.placement)?;
                            let local = lamynus_core::top11::bake_geometry(&Geometry::Mesh(cut.seated), inverse, controller.coordinator.limits())?;
                            let Geometry::Mesh(mesh) = local else { return Err(Error::Invalid("head seat result")); };
                            mesh_bytes = mesh_bytes.checked_add(mesh.validate(controller.coordinator.limits())?.bytes)
                                .ok_or(Error::Overflow("gem match seats"))?;
                            if mesh_bytes > controller.coordinator.limits().max_bytes { return Err(Error::Budget("gem match seats")); }
                            session.setting_seat_edits.push(GemMatchedSeat { target: *target, mesh, payload: payload.extension()? });
                        }
                    }
                    (SETTINGS_HEAD_SLOT, payload.extension()?, bodies)
                }
            };
            for (name, mesh) in bodies {
                let usage = mesh.validate(controller.coordinator.limits())?;
                mesh_bytes = mesh_bytes.checked_add(usage.bytes).ok_or(Error::Overflow("gem match settings"))?;
                if mesh_bytes > controller.coordinator.limits().max_bytes { return Err(Error::Budget("gem match settings")); }
                if session.setting_plans.len() as u64 >= controller.coordinator.limits().max_outputs {
                    return Err(Error::Budget("gem match settings"));
                }
                let mut body = Entity::new(name, Geometry::Mesh(mesh), layer);
                body.extensions.insert(slot.to_owned(), payload.clone());
                session.setting_plans.push(body);
            }
        }
    }
    session.status = Some(format!("{} matched setting object(s)", session.setting_plans.len()));
    Ok(())
}

/// Recompute the preview from the current session parameters.
fn stage_saved_finger_cut(session: &mut GemEditsSession, setting: &lamynus_core::gem_edits::GemSettingStyle) -> Result<bool> {
    let lamynus_core::gem_edits::GemSettingStyle::ImportedRoundBezel { recipe, source_sha256 } = setting else { return Ok(false) };
    let params: lamynus_exchange::matrix_style::MatrixBezelParameters = serde_json::from_str(recipe)
        .map_err(|_| Error::Invalid("imported bezel style recipe"))?;
    if !params.boolean { return Ok(false); }
    params.mode()?;
    session.matrix_bezel_preview = Some(std::sync::Arc::new(params));
    session.saved_finger_cut = Some(*source_sha256);
    session.status = Some(if cfg!(feature = "occt-brep") {
        "Calculate finger-cut preview using the current Ring Rail"
    } else { "Finger-cut preview requires the OCCT kernel" }.to_owned());
    Ok(true)
}

pub fn recompute(controller: &Controller, session: &mut GemEditsSession) -> Result<()> {
    recompute_with_style_input(controller, session, None)
}

// The file picker may already have read and identified the selected style.
// Reuse that exact snapshot for preview and its later freshness check.
fn recompute_with_style_input(controller: &Controller, session: &mut GemEditsSession,
    style_input: Option<(&[u8], bool)>) -> Result<()> {
    if session.tool.reports() && session.report_revision.is_some_and(|revision| revision != controller.document().revision) {
        return Err(Error::Stale("gem report source; reopen the report"));
    }
    session.plans.clear();
    session.attribute_previews.clear();
    session.style_sources.clear();
    session.load_style_digest = None;
    session.save_style_store = None;
    session.update_morphs.clear();
    session.setting_plans.clear();
    session.setting_seat_edits.clear();
    session.setting_sources.clear();
    session.matrix_bezel_preview = None;
    session.saved_finger_cut = None;
    session.matrix_style_inspection = None;
    session.style_choices.clear();
    session.lines.clear();
    session.status = None;
    if session.tool == GemEditsTool::Match && session.match_stage != GemMatchStage::Styles { return Ok(()); }
    match session.tool {
        GemEditsTool::Control => {
            if session.edit.is_empty() {
                return Err(Error::Invalid("gem edit needs a field"));
            }
            let limits = controller.coordinator.limits();
            let mut preview_bytes = 0u64;
            for target in session.targets.clone() {
                let source = controller.document().stamp(target)?;
                let entity = controller.document().resolve(&source)?;
                let record = gem_record(entity).ok_or(Error::Stale("gem control target"))?;
                let edited = session.edit.record(&record)?;
                session.style_sources.push(source);
                if session.edit.changes_geometry() {
                    let mesh = build_mesh(&edited.spec)?.mesh;
                    preview_bytes = preview_bytes.checked_add(mesh.validate(limits)?.bytes)
                        .ok_or(Error::Overflow("gem control preview"))?;
                    if preview_bytes > limits.max_bytes { return Err(Error::Budget("gem control preview")); }
                    session.attribute_previews.push(GemAttributePreview { source, mesh, placement: entity.placement });
                }
                session.plans.push(GemEditPlan {
                    target,
                    record: edited,
                    geometry_changed: session.edit.changes_geometry(),
                    label: session.label.clone(),
                });
            }
        }
        GemEditsTool::Match => {
            // Matrix asks for targets first and then the style-bearing source.
            // Explicit Mask= keeps the legacy gem-attribute matching path.
            if !session.match_attributes_only {
                let source_id = *session.targets.last().ok_or(Error::Missing("gem match source"))?;
                let source_entity = controller.document().entities.get(&source_id).ok_or(Error::Stale("gem match source"))?;
                let source_record = gem_record(source_entity).ok_or(Error::Stale("gem match source"))?;
                let styles = linked_setting_styles(controller, source_record.gem_id)?;
                session.setting_choices = styles;
                let selected: Vec<_> = session.setting_choices.iter().filter(|style| session.selected_settings.contains(&style.key())).cloned().collect();
                let mut finger = None;
                let mut remaining = Vec::new();
                for style in &selected {
                    if style.kind == "Imported Bezel" && style.objects.len() == 1 {
                        let body = controller.document().entities.get(&style.objects[0]).ok_or(Error::Stale("finger cut source"))?;
                        let payload = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
                            .ok_or(Error::Missing("finger cut metadata"))?)?;
                        if payload.parameters.boolean {
                            if finger.is_some() {
                                session.status = Some("Select only one Boolean bezel feature".to_owned());
                                return Ok(());
                            }
                            check_imported_finger_cut_capture(&payload, source_entity, &source_record, body)?;
                            finger = Some((payload, body.id));
                            continue;
                        }
                    }
                    remaining.push(style.clone());
                }
                if selected.is_empty() {
                    session.status = Some(if session.setting_choices.is_empty() { "No linked setting styles on the source gem" } else { "Select an available setting style" }.to_owned());
                } else if let Err(error) = if remaining.is_empty() { Ok(()) }
                    else { plan_matching_settings(controller, session, source_id, &source_record, &remaining) } {
                    // Keep the picker open so the user can remove an incompatible style.
                    // Never expose or commit a partial set of generated objects.
                    session.setting_plans.clear();
                    session.setting_seat_edits.clear();
                    session.setting_sources.clear();
                    session.status = Some(format!("Cannot preview selected styles: {error}"));
                } else if let Some((payload, body)) = finger {
                    session.setting_sources.push(controller.document().stamp(source_id)?);
                    session.setting_sources.push(controller.document().stamp(body)?);
                    session.saved_finger_cut = Some(payload.source_sha256);
                    session.matrix_bezel_preview = Some(std::sync::Arc::new(payload.parameters));
                    session.status = Some("Calculate finger-cut preview using the current Ring Rail".to_owned());
                }
                return Ok(());
            }
            let source = *session
                .targets
                .first()
                .ok_or(Error::Missing("gem match source"))?;
            let source_record = controller
                .document()
                .entities
                .get(&source)
                .and_then(gem_record)
                .ok_or(Error::Stale("gem match source"))?;
            session.style_sources.push(controller.document().stamp(source)?);
            let mut targets = Vec::new();
            for target in session.targets.iter().skip(1) {
                targets.push(
                    controller
                        .document()
                        .entities
                        .get(target)
                        .and_then(gem_record)
                        .ok_or(Error::Stale("gem match target"))?,
                );
            }
            let matched =
                lamynus_core::gem_edits::match_attributes(&source_record, &targets, session.mask)?;
            let geometry_changed = session.mask.cut || session.mask.shape || session.mask.dimensions;
            let limits = controller.coordinator.limits();
            let mut preview_bytes = 0u64;
            for (target, record) in session.targets.iter().skip(1).zip(matched) {
                let source = controller.document().stamp(*target)?;
                session.style_sources.push(source);
                if geometry_changed {
                    let entity = controller.document().resolve(&source)?;
                    let mesh = build_mesh(&record.spec)?.mesh;
                    preview_bytes = preview_bytes.checked_add(mesh.validate(limits)?.bytes)
                        .ok_or(Error::Overflow("gem match preview"))?;
                    if preview_bytes > limits.max_bytes { return Err(Error::Budget("gem match preview")); }
                    session.attribute_previews.push(GemAttributePreview { source, mesh, placement: entity.placement });
                }
                session.plans.push(GemEditPlan {
                    target: *target,
                    geometry_changed,
                    record,
                    label: None,
                });
            }
        }
        GemEditsTool::SaveStyle => {
            ensure_gem_style_store_path(&session.style_path)?;
            let source = *session
                .targets
                .first()
                .ok_or(Error::Missing("gem style source"))?;
            session.style_sources.push(controller.document().stamp(source)?);
            let record = controller
                .document()
                .entities
                .get(&source)
                .and_then(gem_record)
                .ok_or(Error::Stale("gem style source"))?;
            let name = session
                .style_name
                .clone()
                .unwrap_or_else(|| default_style_name(&record));
            let style = save_style_snapshot(controller, session, name, &record)?;
            let mut store = load_style_store(&session.style_path, controller.coordinator.limits())?;
            session.save_style_store = Some(store.clone());
            let replaced = store.insert(style)?;
            session.status = Some(format!(
                "{} · {} style(s) in {}",
                if replaced { "will replace on Apply" } else { "will save on Apply" },
                store.len(),
                session.style_path.display()
            ));
            session.plans.push(GemEditPlan {
                target: source,
                record,
                geometry_changed: false,
                label: None,
            });
        }
        GemEditsTool::LoadStyle => {
            if let Some(style) = session.builtin_setting_style.clone() {
                if let Some(setting) = &style.setting {
                    if stage_saved_finger_cut(session, setting)? { return Ok(()); }
                    plan_saved_setting(controller, session, setting)?;
                    session.status = Some(format!("{} · {} setting object(s) ready", style.name, session.setting_plans.len()));
                } else {
                    plan_gem_attribute_style(controller, session, &style)?;
                    session.status = Some(format!("{} · {} gem(s) ready", style.name, session.plans.len()));
                }
                return Ok(());
            }
            let limits = controller.coordinator.limits();
            let is_mss = session.style_path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mss"));
            let is_lamstyle = session.style_path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lamstyle"));
            let exists = session.style_path.try_exists().map_err(|error| Error::Io(error.to_string()))?;
            let bytes = if let Some((bytes, _)) = style_input {
                Some(std::borrow::Cow::Borrowed(bytes))
            } else if is_mss || is_lamstyle || exists {
                Some(std::borrow::Cow::Owned(lamynus_archive::read_bounded_file(&session.style_path, limits)?))
            } else { None };
            if let Some(bytes) = &bytes {
                use sha2::{Digest, Sha256};
                session.load_style_digest = Some(Sha256::digest(bytes).into());
            }
            let converted_style = if let Some((_, converted)) = style_input { converted } else {
                is_lamstyle && lamynus_exchange::lamynus_style::is_converted_style(bytes.as_ref().unwrap(), limits)?
            };
            let converted = if converted_style {
                Some(lamynus_exchange::lamynus_style::read_converted_style(bytes.as_ref().unwrap(), limits)?)
            } else { None };
            if converted.is_some() || is_mss {
                let bytes = bytes.as_ref().expect("style bytes loaded");
                let style = match converted { Some(style) => style,
                    None => lamynus_exchange::matrix_style::MatrixStyle::read(bytes, limits)? };
                let mut inspection = inspect_matrix_style(&style, limits, session.load_style_digest.expect("style digest calculated"))?;
                let mut unsupported = inspection.kinds.iter().find(|kind|
                    !kind.eq_ignore_ascii_case("Bezel") && !kind.eq_ignore_ascii_case("Prongs"))
                    .map(|kind| format!("Inspection only · {kind} style is not yet supported"));
                let mut import_status = Vec::new();
                if inspection.kinds.iter().any(|kind| kind.eq_ignore_ascii_case("Bezel")) {
                    match style.bezel_parameters(limits).and_then(|bezel| { bezel.mode()?; Ok(bezel) }) {
                        Ok(bezel) => {
                            inspection.bezel_outer_grid = archived_bezel_outer_grid(&bezel, limits).ok();
                            if !session.targets.is_empty() && unsupported.is_none() {
                                let targets = session.targets.clone();
                                match plan_imported_round_bezel(controller, session, &targets, &bezel, inspection.source_sha256) {
                                    Ok(()) => import_status.push(if bezel.mode()? == lamynus_exchange::matrix_style::MatrixBezelMode::UnderBezel {
                                        "Round Under Bezel preview · sampled approximation".to_owned()
                                    } else { "Round Bezel preview · sampled approximation".to_owned() }),
                                    Err(Error::Unsupported(_)) if bezel.boolean => {
                                        unsupported.get_or_insert_with(|| match controller.finger_cylinder_ring_rail() {
                                            Ok(Some((_, radius))) => format!("Inspection only · Ring Rail radius {radius:.2} mm found; finger Boolean is not yet available"),
                                            Ok(None) => "Inspection only · create a circular Ring Rail at F4; finger Boolean is not yet available".to_owned(),
                                            Err(error) => format!("Inspection only · {error}; finger Boolean is not yet available"),
                                        });
                                    },
                                    Err(Error::Invalid(message) | Error::Unsupported(message) | Error::Missing(message)) => {
                                        unsupported.get_or_insert_with(|| format!("Inspection only · {message}"));
                                    },
                                    Err(error) => return Err(error),
                                }
                            }
                            session.matrix_bezel_preview = Some(std::sync::Arc::new(bezel));
                        },
                        Err(Error::Invalid(_) | Error::Missing(_) | Error::Unsupported(_)) => {
                            unsupported.get_or_insert_with(|| "Bezel data incomplete or unsupported; raw fields shown, application unavailable".to_owned());
                        },
                        Err(error) => return Err(error),
                    }
                }
                if unsupported.is_none() && inspection.kinds.iter().any(|kind| kind.eq_ignore_ascii_case("Prongs")) && !session.targets.is_empty() {
                    match plan_imported_prongs(controller, session, &style, inspection.source_sha256) {
                        Ok(()) => import_status.push(if session.targets.len() > 1 {
                            "Prong preview · independent layouts · sampled approximation".to_owned()
                        } else { "Prong preview · sampled approximation".to_owned() }),
                        Err(Error::Invalid(message) | Error::Unsupported(message) | Error::Missing(message)) => {
                            unsupported.get_or_insert_with(|| format!("Inspection only · {message}"));
                        },
                        Err(error) => return Err(error),
                    }
                }
                session.matrix_style_inspection = Some(std::sync::Arc::new(inspection));
                session.status = Some(if let Some(status) = unsupported {
                    // A style is one request. Never publish just the supported
                    // pieces when another declared builder failed to map.
                    session.setting_plans.clear();
                    session.setting_seat_edits.clear();
                    session.setting_sources.clear();
                    status
                } else if !import_status.is_empty() { import_status.join(" · ") }
                else { "Matrix style inspected; application is not yet available".to_owned() });
                return Ok(());
            }
            ensure_gem_style_store_path(&session.style_path)?;
            let store = match bytes.as_ref() {
                Some(bytes) => GemStyleStore::from_json(std::str::from_utf8(bytes)
                    .map_err(|_| Error::Invalid("gem style file utf-8"))?)?,
                None => load_style_store(&session.style_path, limits)?,
            };
            session.style_choices = store.styles.clone();
            let name = session
                .style_name
                .clone()
                .ok_or(Error::Missing("gem style name"))?;
            let style = store
                .get(&name)
                .cloned()
                .ok_or(Error::Missing("gem style name"))?;
            if let Some(setting) = &style.setting {
                if stage_saved_finger_cut(session, setting)? { return Ok(()); }
                plan_saved_setting(controller, session, setting)?;
                session.status = Some(if matches!(setting, lamynus_core::gem_edits::GemSettingStyle::ImportedRoundProng { .. }) {
                    format!("Imported Prong · sampled approximation · {} object(s) ready", session.setting_plans.len())
                } else { format!("{} setting object(s) ready", session.setting_plans.len()) });
                return Ok(());
            }
            plan_gem_attribute_style(controller, session, &style)?;
        }
        GemEditsTool::Update => {
            session.update_sources.clear();
            let mut skipped = Vec::new();
            let mut preview_bytes = 0u64;
            for target in session.targets.clone() {
                let entity = &controller.document().entities[&target];
                if update_requires_link_replay(entity) {
                    match super::gem_placement::prepare_gem_morph_update(controller, target) {
                        Ok(plan) => { session.update_sources.push(plan.source); session.update_morphs.push(plan); },
                        Err(_) if session.update_scanned => { session.update_skipped += 1; skipped.push(target); },
                        Err(error) => return Err(error),
                    }
                    continue;
                }
                let source = controller.document().stamp(target)?;
                session.update_sources.push(source);
                let record = controller
                    .document()
                    .entities
                    .get(&target)
                    .and_then(gem_record)
                    .ok_or(Error::Stale("gem update target"))?;
                // Prove the stored record rebuilds before promising an update.
                let mesh = build_mesh(&record.spec)?;
                if !mesh.closed {
                    return Err(Error::Invalid("gem mesh open"));
                }
                let entity = &controller.document().entities[&target];
                if matches!(&entity.geometry, Geometry::Mesh(existing) if existing == &mesh.mesh) {
                    continue;
                }
                preview_bytes = preview_bytes.checked_add(mesh.mesh.validate(controller.coordinator.limits())?.bytes)
                    .ok_or(Error::Overflow("gem update preview"))?;
                if preview_bytes > controller.coordinator.limits().max_bytes { return Err(Error::Budget("gem update preview")); }
                session.attribute_previews.push(GemAttributePreview { source, mesh: mesh.mesh, placement: entity.placement });
                session.plans.push(GemEditPlan {
                    target,
                    geometry_changed: true,
                    record,
                    label: None,
                });
            }
            session.targets.retain(|target| !skipped.contains(target));
            if session.update_scanned {
                session.status = Some(format!(
                    "Gem Update: {} to rebuild, {} unchanged, {} skipped",
                    session.preview_count(),
                    session.targets.len() - session.preview_count(),
                    session.update_skipped,
                ));
            }
        }
        GemEditsTool::Map => {
            let mut entries = Vec::new();
            let mut specs = Vec::new();
            let mut outlines = Vec::new();
            let mut estimated_carats = Vec::new();
            let mut paths = Vec::new();
            let mut dimensions = Vec::new();
            let mut path_bytes = 0_u64;
            let mut spec_bytes = 0_u64;
            for target in &session.targets {
                let entity = controller
                    .document()
                    .entities
                    .get(target)
                    .ok_or(Error::Stale("gem map target"))?;
                let sources = report_gem_sources(controller, entity)?;
                if sources.is_empty() { return Err(Error::Stale("gem map target")); }
                for source in sources {
                    if entries.len() as u64 >= controller.coordinator.limits().max_outputs { return Err(Error::Budget("gem map occurrences")); }
                    let path = source.2.clone();
                    path_bytes = path_bytes.checked_add((path.len() * std::mem::size_of::<ObjectId>()) as u64).ok_or(Error::Overflow("gem map paths"))?;
                    if path_bytes > controller.coordinator.limits().max_bytes { return Err(Error::Budget("gem map paths")); }
                    let scales = report_orthogonal_scales(source.1)?;
                    let size = [source.0.spec.length_mm * scales[0], source.0.spec.width_mm * scales[1]];
                    let carats = estimate_carats(&source.0.spec) * scales.into_iter().product::<f64>();
                    if !carats.is_finite() || size.iter().any(|n| !n.is_finite() || *n <= 0.) {
                        return Err(Error::Invalid("gem map occurrence size"));
                    }
                    estimated_carats.push(carats);
                    let point = source.1.point([0.; 3])?;
                    let outline = lamynus_core::gem::girdle_outline(&source.0.spec)?.into_iter()
                        .map(|point| source.1.point(point).map(|world| [world[0], world[1]]))
                        .collect::<Result<Vec<_>>>()?;
                    spec_bytes = spec_bytes.checked_add((outline.len() * std::mem::size_of::<[f64; 2]>()) as u64)
                        .ok_or(Error::Overflow("gem map outlines"))?;
                    outlines.push(outline);
                    let profile_points = source.0.spec.profile.as_ref().map_or(0, Vec::len);
                    let bytes = (profile_points as u64).checked_mul(std::mem::size_of::<[f64; 2]>() as u64)
                        .and_then(|value| value.checked_add(std::mem::size_of::<GemSpec>() as u64))
                        .ok_or(Error::Overflow("gem map thumbnails"))?;
                    spec_bytes = spec_bytes.checked_add(bytes).ok_or(Error::Overflow("gem map thumbnails"))?;
                    if spec_bytes.checked_add(path_bytes).ok_or(Error::Overflow("gem map thumbnails"))?
                        > controller.coordinator.limits().max_bytes { return Err(Error::Budget("gem map thumbnails")); }
                    specs.push(source.0.spec.clone());
                    entries.push((GemId(*target), point, source.0.spec));
                    paths.push(path);
                    dimensions.push(size);
                }
            }
            let mut rows: Vec<GemMapEntry> = gem_map(&entries)?;
            for ((row, path), size) in rows.iter_mut().zip(paths).zip(dimensions) {
                row.member_path = path;
                row.length_mm = size[0];
                row.width_mm = size[1];
            }
            session.lines = rows.iter().map(map_line).collect();
            session.map_rows = rows;
            session.map_specs = specs;
            session.map_outlines = outlines;
            session.map_estimated_carats = estimated_carats;
        }
        GemEditsTool::Reporter => {
            let mut records = Vec::new();
            let mut volumes = Vec::new();
            let mut dimensions = Vec::new();
            let mut roots = Vec::new();
            // Definitions can contain many occurrences of the very same mesh.
            // The immutable document remains borrowed throughout this report, so
            // its mesh addresses identify sources only for this recomputation.
            let mut mesh_volumes = std::collections::BTreeMap::<*const lamynus_core::geometry::Mesh, f64>::new();
            #[cfg(feature = "occt-brep")]
            let mut brep_volumes = std::collections::BTreeMap::<lamynus_core::brep::BrepSourceIdentity, f64>::new();
            for target in &session.targets {
                let entity = controller
                    .document()
                    .entities
                    .get(target)
                    .ok_or(Error::Stale("gem report target"))?;
                let sources = report_gem_sources(controller, entity)?;
                if sources.is_empty() { return Err(Error::Stale("gem report target")); }
                for source in sources {
                    if records.len() as u64 >= controller.coordinator.limits().max_outputs { return Err(Error::Budget("gem report occurrences")); }
                    let (member, _) = report_definition_member(controller.document(), entity, &source.2)?;
                    let transform = source.1;
                    let scales = report_orthogonal_scales(transform)?;
                    let unequal_girdle = (scales[0] - scales[1]).abs() > scales[0].max(scales[1]) * 1e-7;
                    let (record, occurrence_dimensions) = if unequal_girdle {
                        let mut record = source.0;
                        if matches!(entity.geometry, Geometry::Instance(_)) { record.gem_id = GemId(entity.id); }
                        let dimensions = [record.spec.length_mm * scales[0], record.spec.width_mm * scales[1],
                            record.spec.depth_mm() * scales[2]];
                        (record, Some(dimensions))
                    } else {
                        (report_gem_occurrence(entity, source)?.0, None)
                    };
                    let matrix = transform.0;
                    let volume_scale = (matrix[0][0] * (matrix[1][1] * matrix[2][2] - matrix[1][2] * matrix[2][1])
                        - matrix[0][1] * (matrix[1][0] * matrix[2][2] - matrix[1][2] * matrix[2][0])
                        + matrix[0][2] * (matrix[1][0] * matrix[2][1] - matrix[1][1] * matrix[2][0])).abs();
                    let measured = match &member.geometry {
                        Geometry::Mesh(mesh) => {
                            let key = std::ptr::from_ref(mesh);
                            let volume = if let Some(volume) = mesh_volumes.get(&key) { *volume } else {
                                mesh.validate(controller.coordinator.limits())?;
                                let volume = lamynus_core::settings::inspect_oriented_solid(mesh)?.volume_mm3;
                                mesh_volumes.insert(key, volume);
                                volume
                            };
                            Some(volume * volume_scale)
                        }
                        #[cfg(feature = "occt-brep")]
                        Geometry::Brep(brep) => {
                            let volume = if let Some(volume) = brep_volumes.get(&brep.identity()) { *volume } else {
                                let held = controller.scene_cache_usage()?;
                                let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
                                let mut reservation = controller.coordinator.reserve_external_memory_with_held(
                                    lamynus_core::budget::memory::MemoryClass::Kernel, 1, physical(), held)?;
                                let tol = controller.document().effective_tolerance().map(|t| t.absolute_mm).unwrap_or(0.001);
                                let volume = super::metal::measure_metal_leaf_admitted(member, Transform::identity(), tol,
                                    controller.coordinator.limits(), &Default::default(), &mut |live, pending| {
                                        let needed = live.checked_add(pending).ok_or(Error::Overflow("gem report B-rep memory"))?.max(1);
                                        if needed > reservation.bytes() {
                                            let additional = needed - reservation.bytes();
                                            controller.coordinator.grow_external_memory_with_held(
                                                &mut reservation, additional, physical(), held)?;
                                        }
                                        reservation.set_allocated_bytes(live)?;
                                        reservation.recheck_pending()
                                    }).map_err(|error| match error {
                                Error::Invalid("metal weight geometry") => Error::Invalid("gem report B-rep geometry"),
                                Error::Invalid("metal weight requires a closed solid") => Error::Invalid("gem report requires a closed B-rep solid"),
                                other => other,
                                    })?;
                                brep_volumes.insert(brep.identity(), volume);
                                volume
                            };
                            Some(volume * volume_scale)
                        }
                        _ => {
                            if unequal_girdle { return Err(Error::Unsupported("gem report needs source volume for unequally scaled gems")); }
                            let planar = (0..3).map(|i| transform.0[i][0].powi(2)).sum::<f64>().sqrt();
                            let depth = (0..3).map(|i| transform.0[i][2].powi(2)).sum::<f64>().sqrt();
                            if (planar - depth).abs() > planar.max(depth) * 1e-7 {
                                return Err(Error::Unsupported("gem report needs source volume for depth-scaled gems"));
                            }
                            None
                        },
                    };
                    records.push(record);
                    volumes.push(measured);
                    dimensions.push(occurrence_dimensions);
                    roots.push(*target);
                }
            }
            let report = gem_report_with_dimensions(&records, &volumes, &dimensions, session.density)?;
            let key = |shape: GemShape, cut: GemCut, dims: [f64; 3], material: &str| {
                (shape.tag().to_owned(), cut.tag().to_owned(), (dims[0] * 1e6).round() as u64,
                    (dims[1] * 1e6).round() as u64, (dims[2] * 1e6).round() as u64,
                    material.trim().to_ascii_lowercase())
            };
            let mut groups = std::collections::BTreeMap::<_, std::collections::BTreeSet<ObjectId>>::new();
            let mut specs = std::collections::BTreeMap::new();
            for ((record, dims), root) in records.iter().zip(&dimensions).zip(roots) {
                let dims = dims.unwrap_or([record.spec.length_mm, record.spec.width_mm, record.spec.depth_mm()]);
                let group = key(record.spec.shape, record.spec.cut, dims, &record.material);
                specs.entry(group.clone()).or_insert_with(|| record.spec.clone());
                groups.entry(group).or_default().insert(root);
            }
            session.report_members = report.rows.iter().map(|row| groups.remove(&key(row.shape, row.cut,
                [row.length_mm, row.width_mm, row.depth_mm], &row.material)).unwrap_or_default().into_iter().collect()).collect();
            session.report_specs = report.rows.iter().map(|row| specs.remove(&key(row.shape, row.cut,
                [row.length_mm, row.width_mm, row.depth_mm], &row.material))).collect();
            session.lines = report.rows.iter().map(report_line).collect();
            let worst = report
                .worst_delta_percent
                .map(|delta| format!(" · worst Δ {delta:.1}%"))
                .unwrap_or_default();
            session.lines.push(format!(
                "TOTAL · {} stone(s) · {:.3} ct · {:.3} g{worst} · tolerance ±{:.0}% vs trade formula",
                report.total_count,
                report.total_carat,
                report.total_grams,
                report.tolerance_percent
            ));
            if report.assumed_density > 0 {
                session.lines.push(format!(
                    "ASSUMPTION · {} stone(s) have no known material density; diamond basis used",
                    report.assumed_density
                ));
            }
            if report.outside_tolerance > 0 {
                session.lines.push(format!(
                    "CHECK · {} row(s) fall outside ±{:.0}% of the trade formula",
                    report.outside_tolerance, report.tolerance_percent
                ));
            }
            session.lines.push(format!("BASIS · {}", report.basis));
            session.lines.push("NOT A CERTIFICATE · a gemologist must certify the final weight".to_owned());
            session.report = Some(report);
        }
        GemEditsTool::History => {
            let mut number = 0_usize;
            for target in &session.targets {
                let entity = controller
                    .document()
                    .entities
                    .get(target)
                    .ok_or(Error::Stale("gem history target"))?;
                let sources = report_gem_sources(controller, entity)?;
                if sources.is_empty() { return Err(Error::Stale("gem history target")); }
                let single_occurrence = sources.len() == 1;
                for source in sources {
                number += 1;
                if number as u64 > controller.coordinator.limits().max_outputs { return Err(Error::Budget("gem history occurrences")); }
                let member_id = source.0.gem_id;
                let path = source.2.clone();
                let dimensions = report_girdle_dimensions(&source.0, source.1)?;
                let mut record = source.0;
                if matches!(entity.geometry, Geometry::Instance(_)) { record.gem_id = GemId(entity.id); }
                if !path.is_empty() {
                    let path_text = path.iter().map(ToString::to_string).collect::<Vec<_>>().join(" / ");
                    session.lines.push(format!("#{number} · definition gem {} · entity {} · member {} · {} {} · {:.2} × {:.2} mm",
                        member_id.0, entity.id, path_text, record.spec.shape.label(), record.spec.cut.label(),
                        dimensions[0], dimensions[1]));
                    let (member, siblings) = report_definition_member(controller.document(), entity, &path)?;
                    if gem_record(member).is_some_and(|stored| stored.gem_id == member_id) {
                        if let Some(slot) = member.extension(GEM_PLACEMENT_EXTENSION_SLOT) {
                            match lamynus_core::gem_placement::PlacementLink::from_extension(slot) {
                                Ok(link) if link.gem == member_id => session.lines.push(format!("  stored member link {} {} · {} rev {} · {}",
                                    link.state.tag(), link.source.tag(), link.source.object(), link.source_revision,
                                    report_member_source_status(controller.document(), siblings, &link))),
                                _ => session.lines.push("  unreadable or mismatched member link".to_owned()),
                            }
                        }
                        for ((kind, feature), objects) in setting_features(siblings.iter(), member_id, controller.coordinator.limits().max_outputs)? {
                            session.lines.push(format!("  definition {kind} · {feature} · {} object(s)", objects.len()));
                        }
                        session.lines.push("  settings outside this definition are not checked".to_owned());
                    } else {
                        session.lines.push("  member links/settings not resolved".to_owned());
                    }
                    if single_occurrence {
                        if let Some(link) = entity.extension(GEM_PLACEMENT_EXTENSION_SLOT)
                            .and_then(|slot| lamynus_core::gem_placement::PlacementLink::from_extension(slot).ok()) {
                            session.lines.push(format!("  instance link {} rev {}", link.source.tag(), link.source_revision));
                        }
                        for setting in linked_setting_styles(controller, record.gem_id)? {
                            session.lines.push(format!("  instance {} · {} · {} object(s)", setting.kind, setting.feature_id, setting.objects.len()));
                        }
                    }
                    continue;
                }
                let link = entity
                    .extensions
                    .get(GEM_PLACEMENT_EXTENSION_SLOT)
                    .map(lamynus_core::gem_placement::PlacementLink::from_extension);
                let link_text = match link {
                    Some(Ok(link)) if link.gem == record.gem_id => format!("link {} rev {} · {} · {}",
                        link.source.tag(), link.source_revision, link.state.tag(),
                        report_member_source_status(controller.document(), &[], &link)),
                    Some(Ok(_)) => "placement link belongs to a different gem".to_owned(),
                    Some(Err(_)) => "placement link is not readable".to_owned(),
                    None => "no placement link".to_owned(),
                };
                session.lines.push(format!(
                    "#{} · gem {} · entity {} · {} {} · {:.2} × {:.2} mm · {}",
                    number,
                    record.gem_id.0,
                    entity.id,
                    record.spec.shape.label(),
                    record.spec.cut.label(),
                    dimensions[0],
                    dimensions[1],
                    link_text
                ));
                for setting in linked_setting_styles(controller, record.gem_id)? {
                    session.lines.push(format!("  {} · {} · {} object(s)", setting.kind, setting.feature_id, setting.objects.len()));
                }
                }
                let mut history_count = 0_u64;
                for recipe in controller.document().history.recipes.values() {
                    let produces = recipe.outputs.contains(target);
                    let uses = recipe.inputs.iter().any(|input| input.source.object == *target);
                    if !produces && !uses { continue; }
                    history_count = history_count.checked_add(1 + recipe.inputs.len() as u64).ok_or(Error::Budget("gem history recipes"))?;
                    if history_count > controller.coordinator.limits().max_outputs { return Err(Error::Budget("gem history recipes")); }
                    let role = match (produces, uses) {
                        (true, true) => "output and source",
                        (true, false) => "output",
                        _ => "source",
                    };
                    session.lines.push(format!("  History {role} · {} · {} · rev {} · {:?}",
                        recipe.command, recipe.id, recipe.revision, recipe.state));
                    for input in &recipe.inputs {
                        let state = if controller.document().resolve(&input.source).is_ok() { "current" } else { "changed or missing" };
                        session.lines.push(format!("    {} · {} · {state}", input.role, input.source.object));
                    }
                }
            }
        }
        GemEditsTool::Links => {
            session.lines = controller.gem_placement_links_for(&session.targets)?.lines().map(str::to_owned).collect();
        }
    }
    if session.tool.reports() {
        session.report_revision = Some(controller.document().revision);
    }
    Ok(())
}

pub(super) fn report_definition_member<'a>(document: &'a lamynus_core::model::Document, root: &'a Entity,
    path: &[ObjectId]) -> Result<(&'a Entity, &'a [Entity])> {
    let mut entity = root;
    let mut siblings = &[][..];
    for member_id in path {
        let Geometry::Instance(id) = entity.geometry else { return Err(Error::Stale("gem history member path")); };
        let definition = document.definitions.get(&id).ok_or(Error::Stale("gem history definition"))?;
        siblings = &definition.members;
        entity = siblings.iter().find(|member| member.id == *member_id).ok_or(Error::Stale("gem history member"))?;
    }
    Ok((entity, siblings))
}

pub(super) fn report_member_source_status(document: &lamynus_core::model::Document, siblings: &[Entity],
    link: &lamynus_core::gem_placement::PlacementLink) -> &'static str {
    use lamynus_core::gem_placement::PlacementSource;
    let id = link.source.object();
    let mut candidates = siblings.iter().filter(|entity| entity.id == id)
        .chain(document.entities.get(&id));
    let Some(source) = candidates.next() else { return "source not found in definition or document"; };
    if candidates.next().is_some() { return "source identity ambiguous"; }
    let compatible = match link.source {
        PlacementSource::Curve { .. } => matches!(source.geometry, Geometry::Curve(_)),
        PlacementSource::Surface { .. } => matches!(source.geometry, Geometry::Surface(_) | Geometry::Brep(_) | Geometry::NativeBrep(_)),
    };
    if !compatible { "source geometry type changed" }
    else if source.geometry_revision != link.source_revision { "source geometry revision changed" }
    else { "source geometry revision matches" }
}

// Resolve gem occurrences through nested definitions, retaining each occurrence's transform.
pub(super) fn report_gem_sources(controller: &Controller, root: &Entity) -> Result<Vec<(GemRecord, Transform, Vec<ObjectId>)>> {
    fn visit(controller: &Controller, entity: &Entity, parent: Transform,
        ancestors: &mut Vec<lamynus_core::identity::DefinitionId>, nodes: &mut u64,
        path: &mut Vec<ObjectId>, path_bytes: &mut u64,
        output: &mut Vec<(GemRecord, Transform, Vec<ObjectId>)>) -> Result<()> {
        let limits = controller.coordinator.limits();
        *nodes = nodes.checked_add(1).ok_or(Error::Overflow("gem report instances"))?;
        if *nodes > limits.max_nodes { return Err(Error::Budget("gem report instances")); }
        let placement = parent.compose(entity.placement)?;
        let own = gem_record(entity);
        let Geometry::Instance(id) = entity.geometry else {
            if let Some(record) = own {
                if output.len() as u64 >= limits.max_outputs { return Err(Error::Budget("gem report occurrences")); }
                *path_bytes = path_bytes.checked_add((path.len() * std::mem::size_of::<ObjectId>()) as u64).ok_or(Error::Overflow("gem report paths"))?;
                if *path_bytes > limits.max_bytes { return Err(Error::Budget("gem report paths")); }
                output.push((record, placement, path.clone()));
            }
            return Ok(());
        };
        if ancestors.len() >= limits.max_depth { return Err(Error::Budget("gem report instance depth")); }
        if ancestors.contains(&id) { return Err(Error::Invalid("gem report instance cycle")); }
        let definition = controller.document().definitions.get(&id).ok_or(Error::Stale("gem report definition"))?;
        ancestors.push(id);
        let start = output.len();
        for member in &definition.members {
            path.push(member.id);
            visit(controller, member, placement, ancestors, nodes, path, path_bytes, output)?;
            path.pop();
        }
        ancestors.pop();
        if let Some(record) = own {
            if output.len() == start + 1 { output[start].0 = record; return Ok(()); }
            if definition.members.len() == 1 && !matches!(definition.members[0].geometry, Geometry::Instance(_)) {
                if output.len() as u64 >= limits.max_outputs { return Err(Error::Budget("gem report occurrences")); }
                path.push(definition.members[0].id);
                *path_bytes = path_bytes.checked_add((path.len() * std::mem::size_of::<ObjectId>()) as u64).ok_or(Error::Overflow("gem report paths"))?;
                if *path_bytes > limits.max_bytes { return Err(Error::Budget("gem report paths")); }
                output.push((record, placement.compose(definition.members[0].placement)?, path.clone()));
                path.pop();
                return Ok(());
            }
            return Err(Error::Unsupported("gem report needs an identifiable instance member"));
        }
        Ok(())
    }
    let mut output = Vec::new();
    visit(controller, root, Transform::identity(), &mut Vec::new(), &mut 0, &mut Vec::new(), &mut 0, &mut output)?;
    Ok(output)
}

pub(super) fn report_orthogonal_scales(transform: Transform) -> Result<[f64; 3]> {
    let col = |i: usize| [transform.0[0][i], transform.0[1][i], transform.0[2][i]];
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let scales = [dot(col(0), col(0)).sqrt(), dot(col(1), col(1)).sqrt(), dot(col(2), col(2)).sqrt()];
    if scales.iter().any(|scale| !scale.is_finite() || *scale <= 0.) {
        return Err(Error::Invalid("gem report scale"));
    }
    let normalized = |i: usize| col(i).map(|value| value / scales[i]);
    if !(0..3).all(|i| (dot(normalized(i), normalized(i)) - 1.).abs() < 1e-7)
        || !(0..3).all(|i| ((i + 1)..3).all(|j| dot(normalized(i), normalized(j)).abs() < 1e-7)) {
        return Err(Error::Unsupported("gem report needs orthogonal scales"));
    }
    Ok(scales)
}

fn report_girdle_dimensions(record: &GemRecord, transform: Transform) -> Result<[f64; 2]> {
    let scales = report_orthogonal_scales(transform)?;
    let dimensions = [record.spec.length_mm * scales[0], record.spec.width_mm * scales[1]];
    if dimensions.iter().any(|value| !value.is_finite() || *value <= 0.) {
        return Err(Error::Invalid("gem report dimensions"));
    }
    Ok(dimensions)
}

fn report_gem_occurrence(entity: &Entity, (mut record, transform, _): (GemRecord, Transform, Vec<ObjectId>)) -> Result<(GemRecord, [f64; 3])> {
    if matches!(entity.geometry, Geometry::Instance(_)) { record.gem_id = GemId(entity.id); }
    let scales = report_orthogonal_scales(transform)?;
    if (scales[0] - scales[1]).abs() > scales[0].max(scales[1]) * 1e-7 {
        return Err(Error::Unsupported("gem report needs equal girdle scales"));
    }
    if scales != [1.; 3] {
        record.spec.length_mm *= scales[0];
        record.spec.width_mm *= scales[0];
        record.spec.corner_mm *= scales[0];
        if let Some(profile) = &mut record.spec.profile {
            for point in profile { *point = point.map(|value| value * scales[0]); }
        }
        record.spec.girdle_mm *= scales[2];
        record.spec.crown_height_mm *= scales[2];
        record.spec.pavilion_depth_mm *= scales[2];
        record.spec.validate()?;
        // A stored carat value is tied to the original occurrence.
        record.carat = None;
    }
    Ok((record, transform.point([0.; 3])?))
}

fn default_style_name(record: &GemRecord) -> String {
    format!(
        "{} {:.2} mm",
        record.spec.shape.label(),
        record.spec.length_mm
    )
}

fn write_text_file(path: &std::path::Path, text: &str) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|_| Error::Invalid("gem report directory"))?;
    }
    std::fs::write(path, text).map_err(|_| Error::Invalid("gem report file"))
}

fn save_style_store(store: &GemStyleStore, path: &std::path::Path, limits: &lamynus_core::budget::Limits) -> Result<()> {
    use std::io::Write;
    let text = store.to_json()?;
    if text.len() as u64 > limits.max_bytes { return Err(Error::Budget("gem style file")); }
    let target = if path.is_absolute() { path.to_path_buf() } else {
        std::env::current_dir().map_err(|error| Error::Io(error.to_string()))?.join(path)
    };
    let parent = target.parent().ok_or(Error::Invalid("gem style directory"))?;
    std::fs::create_dir_all(parent).map_err(|error| Error::Io(error.to_string()))?;
    let name = target.file_name().ok_or(Error::Invalid("gem style filename"))?.to_string_lossy();
    let staging = parent.join(format!(".{name}.{}.tmp", uuid::Uuid::new_v4()));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let cleanup = Cleanup(staging);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&cleanup.0)
        .map_err(|error| Error::Io(error.to_string()))?;
    file.write_all(text.as_bytes()).and_then(|_| file.sync_all()).map_err(|error| Error::Io(error.to_string()))?;
    drop(file);
    let cancel = lamynus_core::transaction::Cancellation::default();
    let verified = lamynus_native_owner::VerifiedFile::open(&cleanup.0, limits.max_bytes, &cancel)
        .map_err(|error| Error::Io(format!("gem style file: {error:?}")))?;
    verified.publish(&target, &cancel).map_err(|error| Error::Io(format!("gem style publish: {error:?}")))
}

/// Apply the open session: ONE transaction for document edits, an atomic file write for a
/// style save, and an optional file export for the read-only reports.
pub fn apply(controller: &mut Controller, session: &GemEditsSession) -> Result<()> {
    match session.tool {
        GemEditsTool::Control
        | GemEditsTool::Match
        | GemEditsTool::LoadStyle
        | GemEditsTool::Update => {
            if session.tool == GemEditsTool::LoadStyle && let Some(expected) = session.load_style_digest {
                use sha2::{Digest, Sha256};
                let bytes = lamynus_archive::read_bounded_file(&session.style_path, controller.coordinator.limits())?;
                let actual: [u8; 32] = Sha256::digest(&bytes).into();
                if actual != expected { return Err(Error::Stale("style changed; inspect again")); }
            }
            if session.tool == GemEditsTool::Control && !session.control_frames.is_empty() {
                use lamynus_core::{gem_placement::{GemControlRecipe, GEM_CONTROL_HISTORY_COMMAND},
                    geometry::Unit, history::{EvaluationState, Recipe, ReplayEnvironment}, request::{Selection, SourceBinding, Value},
                    result::{ConversionReport, PublishedResult, ResultStatus}};
                if !session.preview_sources_current(controller.document()) { return Err(Error::Stale("gem control preview")); }
                for guide in &session.control_guides { controller.document().resolve(guide)?; }
                let mut mutations = Vec::with_capacity(session.control_frames.len() * 2);
                for (source, placement) in &session.control_prongs {
                    let body = controller.document().resolve(source)?;
                    controller.ensure_layer_writable(body.attributes.layer)?;
                    if let Some(mesh) = session.control_prong_geometry.get(&source.object) {
                        mutations.push(Mutation::GeometryPlacement { source: *source, geometry: Geometry::Mesh(mesh.clone()), placement: *placement });
                    } else {
                        mutations.push(Mutation::Placement { source: *source, placement: *placement });
                    }
                }
                let mut updated_recipes = Vec::new();
                let mut updated_results = Vec::new();
                for (source, placement) in &session.control_frames {
                    let pave = ensure_gem_control_target(controller, source.object)?;
                    let expected_owner = session.control_pave_sources.iter().find(|(id, _)| *id == source.object).map(|(_, stamp)| *stamp);
                    if pave.as_ref().map(|(stamp, _)| *stamp) != expected_owner { return Err(Error::Stale("Pavé gem ownership")); }
                    let entity = controller.document().resolve(source)?;
                    controller.ensure_layer_writable(entity.attributes.layer)?;
                    mutations.push(Mutation::Placement { source: *source, placement: *placement });
                    if let Some((_, frame)) = pave {
                        let mut extensions = entity.extensions.clone();
                        extensions.insert(lamynus_core::model::GEM_PAVE_FRAME_SLOT.to_owned(), frame.with_pose(entity.placement, *placement)?.to_extension()?);
                        mutations.push(Mutation::Extensions { source: *source, extensions });
                    }
                    let existing = controller.document().history.owner(source.object);
                    if controller.history_record || existing.is_some() {
                        let document = controller.document();
                        let mut ids = std::collections::BTreeSet::new();
                        let inputs = session.control_guides.iter().filter(|stamp| ids.insert(stamp.object))
                            .map(|stamp| SourceBinding { role: "guide".to_owned(), source: *stamp, selection: Selection::Whole }).collect();
                        let control = GemControlRecipe { culet: session.control_culet, north: session.control_north,
                            axis: session.control_axis, reference: entity.placement };
                        let mut recipe = if let Some(id) = existing {
                            let mut recipe = document.history.recipes.get(&id).ok_or(Error::Stale("gem control History"))?.clone();
                            recipe.inputs = inputs;
                            recipe.state = EvaluationState::Clean;
                            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("gem control History revision"))?;
                            recipe
                        } else {
                            Recipe::new(document.id, GEM_CONTROL_HISTORY_COMMAND, inputs, vec![source.object], ReplayEnvironment {
                                command_version: 1, solver: "lamynus".to_owned(), solver_version: "1".to_owned(), schema_version: 1,
                                length_unit: Unit::Millimeter, frame: Transform::identity(), tolerance: document.effective_tolerance()?,
                            })
                        };
                        recipe.parameters.insert("control".to_owned(), Value::Text(serde_json::to_string(&control)
                            .map_err(|_| Error::Invalid("gem control recipe"))?));
                        if existing.is_some() {
                            let result = PublishedResult { operation: GEM_CONTROL_HISTORY_COMMAND.to_owned(),
                                geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("gem control geometry revision"))?,
                                geometry_snapshot: entity.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                                conversion: ConversionReport::identity(entity.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current };
                            updated_results.push((source.object, result));
                            updated_recipes.push(Box::new(recipe));
                        } else {
                            mutations.push(Mutation::History { document: document.id, expected_revision: document.revision,
                                recipe: Box::new(recipe), published: Vec::new() });
                        }
                    }
                }
                // The same transaction changes the gems and the dependent
                // prong placements. Publish fresh recipe stamps for both so
                // the next guide edit can replay the prongs again.
                for (source, setting_placement) in &session.control_prongs {
                    if let Some(gem_id) = session.control_setting_gems.get(&source.object) {
                        let document = controller.document();
                        let entity = document.resolve(source)?;
                        let (gem_stamp, frame) = session.control_frames.iter().find(|(stamp, _)| stamp.object == *gem_id)
                            .ok_or(Error::Stale("gem control setting target"))?;
                        let gem = document.resolve(gem_stamp)?;
                        let record = editable_gem(gem).ok_or(Error::Stale("gem control setting gem"))?;
                        let existing = document.history.owner(source.object);
                        if !controller.history_record && existing.is_none() { continue; }
                        let mut input_stamp = *gem_stamp;
                        input_stamp.geometry_revision = input_stamp.geometry_revision.checked_add(1).ok_or(Error::Overflow("gem control revision"))?;
                        if session.control_pave_sources.iter().any(|(id, _)| *id == *gem_id) {
                            input_stamp.attributes_revision = input_stamp.attributes_revision.checked_add(1).ok_or(Error::Overflow("gem control attributes revision"))?;
                        }
                        let inputs = vec![SourceBinding { role: "gem".to_owned(), source: input_stamp, selection: Selection::Whole }];
                        let mut recipe = if let Some(id) = existing {
                            let mut recipe = document.history.recipes.get(&id).ok_or(Error::Stale("gem control setting History"))?.clone();
                            if recipe.command != lamynus_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND
                                || recipe.policy.lock || recipe.state != EvaluationState::Clean {
                                return Err(Error::Unsupported("gem control setting History owner"));
                            }
                            recipe.inputs = inputs;
                            recipe.state = EvaluationState::Clean;
                            recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("gem control setting revision"))?;
                            recipe
                        } else {
                            Recipe::new(document.id, lamynus_core::producers::GEM_CONTROL_SETTING_HISTORY_COMMAND,
                                inputs, vec![source.object], ReplayEnvironment { command_version: 1,
                                    solver: "lamynus".to_owned(), solver_version: "1".to_owned(), schema_version: 1,
                                    length_unit: Unit::Millimeter, frame: Transform::identity(), tolerance: document.effective_tolerance()? })
                        };
                        let local = lamynus_core::top11::inverse_affine(*frame)?.compose(*setting_placement)?;
                        recipe.parameters.insert("local".to_owned(), Value::Text(serde_json::to_string(&local)
                            .map_err(|_| Error::Invalid("gem control setting frame"))?));
                        recipe.parameters.insert("gem_spec".to_owned(), Value::Text(serde_json::to_string(&record.spec)
                            .map_err(|_| Error::Invalid("gem control setting size"))?));
                        if existing.is_some() {
                            updated_results.push((source.object, PublishedResult { operation: recipe.command.clone(),
                                geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("gem control setting revision"))?,
                                geometry_snapshot: entity.geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                                conversion: ConversionReport::identity(entity.geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
                            updated_recipes.push(Box::new(recipe));
                        } else {
                            mutations.push(Mutation::History { document: document.id, expected_revision: document.revision,
                                recipe: Box::new(recipe), published: Vec::new() });
                        }
                        continue;
                    }
                    let Some(owner) = controller.document().history.owner(source.object) else { continue };
                    let document = controller.document();
                    let entity = document.resolve(source)?;
                    let mut recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("Pavé prong History"))?.clone();
                    if recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND {
                        return Err(Error::Unsupported("Pavé prong History owner"));
                    }
                    for input in &mut recipe.inputs {
                        input.source = document.stamp(input.source.object)?;
                        if session.control_frames.iter().any(|(stamp, _)| stamp.object == input.source.object) {
                            input.source.geometry_revision = input.source.geometry_revision.checked_add(1).ok_or(Error::Overflow("gem control revision"))?;
                            if session.control_pave_sources.iter().any(|(id, _)| *id == input.source.object) {
                                input.source.attributes_revision = input.source.attributes_revision.checked_add(1).ok_or(Error::Overflow("gem control attributes revision"))?;
                            }
                        }
                    }
                    recipe.state = EvaluationState::Clean;
                    recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("Pavé prong History revision"))?;
                    let geometry = session.control_prong_geometry.get(&source.object).map(|mesh| Geometry::Mesh(mesh.clone()))
                        .unwrap_or_else(|| entity.geometry.clone());
                    updated_results.push((source.object, PublishedResult { operation: recipe.command.clone(),
                        geometry_revision: entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("Pavé prong revision"))?,
                        geometry_snapshot: geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                        conversion: ConversionReport::identity(geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
                    updated_recipes.push(Box::new(recipe));
                }
                if !updated_recipes.is_empty() {
                    mutations.push(Mutation::HistoryUpdate { document: controller.document().id,
                        expected_revision: controller.document().revision, recipes: updated_recipes, published: updated_results });
                }
                return controller.commit_gem("Gem Control", mutations);
            }
            if matches!(session.tool, GemEditsTool::Match | GemEditsTool::LoadStyle) && !session.setting_plans.is_empty() {
                for source in &session.setting_sources { controller.document().resolve(source)?; }
                for entity in &session.setting_plans { controller.ensure_layer_writable(entity.attributes.layer)?; }
                let mut mutations: Vec<_> = session.setting_plans.iter().cloned().map(|entity| Mutation::Insert {
                    document: controller.document, entity,
                }).collect();
                for seat in &session.setting_seat_edits {
                    let source = controller.document().stamp(seat.target)?;
                    let entity = controller.document().entities.get(&seat.target).ok_or(Error::Stale("gem match seat target"))?;
                    let mut extensions = entity.extensions.clone();
                    extensions.insert(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT.to_owned(), seat.payload.clone());
                    mutations.push(Mutation::Geometry { source, geometry: Geometry::Mesh(seat.mesh.clone()) });
                    mutations.push(Mutation::Extensions { source, extensions });
                }
                return controller.commit_gem("Match setting styles", mutations);
            }
            if session.tool == GemEditsTool::Update {
                if session.update_scanned && session.update_document_revision != Some(controller.document().revision) {
                    return Err(Error::Stale("Gem Update document scan; reopen the command"));
                }
                for source in &session.update_sources {
                    controller.document().resolve(source)?;
                }
                for plan in &session.update_morphs {
                    controller.document().resolve(&plan.source)?;
                    controller.document().resolve(&plan.surface)?;
                }
            }
            if session.tool == GemEditsTool::LoadStyle || (session.tool == GemEditsTool::Match && session.match_attributes_only)
                || (session.tool == GemEditsTool::Control && !session.plans.is_empty()) {
                for source in &session.style_sources { controller.document().resolve(source)?; }
            }
            if session.plans.is_empty() && session.update_morphs.is_empty() && session.tool == GemEditsTool::Update {
                return Ok(());
            }
            if session.plans.is_empty() && session.update_morphs.is_empty() {
                return Err(Error::Missing("gem edit plans"));
            }
            let result = (|| {
            #[cfg(feature = "occt-brep")]
            let mut guards = Vec::new();
            #[cfg(feature = "occt-brep")]
            let mut guard_storage = None;
            #[cfg(feature = "occt-brep")]
            let mut proofs = Vec::new();
            #[cfg(feature = "occt-brep")]
            let mut proof_storage = None;
            let mut mutations = Vec::new();
            for plan in &session.update_morphs {
                let entity = controller.document().resolve(&plan.source)?;
                controller.ensure_layer_writable(entity.attributes.layer)?;
                mutations.push(Mutation::Geometry { source: plan.source, geometry: Geometry::Mesh(plan.mesh.clone()) });
                mutations.push(Mutation::Placement { source: plan.source, placement: plan.placement });
                mutations.push(Mutation::Extensions { source: plan.source, extensions: plan.extensions.clone() });
            }
            for plan in &session.plans {
                let entity = controller
                    .document()
                    .entities
                    .get(&plan.target)
                    .ok_or(Error::Stale("gem edit target"))?
                    .clone();
                controller.ensure_layer_writable(entity.attributes.layer)?;
                let source = controller.document().stamp(plan.target)?;
                if plan.geometry_changed {
                    let mesh = build_mesh(&plan.record.spec)?;
                    if !mesh.closed {
                        return Err(Error::Invalid("gem mesh open"));
                    }
                    let brep = matches!(entity.geometry, Geometry::Brep(_));
                    #[cfg(feature = "occt-brep")]
                    let (geometry, guard, proof) = controller.gem_geometry_with_attestation(mesh, brep)?;
                    #[cfg(not(feature = "occt-brep"))]
                    let (geometry, guard) = controller.gem_geometry_with_guard(mesh, brep)?;
                    #[cfg(feature = "occt-brep")]
                    if let Some((proof, storage)) = proof {
                        controller.grow_solid_guard_vector(&mut proofs, &mut proof_storage, 1)?;
                        proofs.push((plan.target, proof, storage));
                    }
                    #[cfg(feature = "occt-brep")]
                    if let Some(guard) = guard {
                        controller.grow_solid_guard_vector(&mut guards, &mut guard_storage, 1)?;
                        guards.push(guard);
                    }
                    #[cfg(not(feature = "occt-brep"))]
                    let _ = guard;
                    mutations.push(Mutation::Geometry { source, geometry });
                }
                let mut extensions = entity.extensions.clone();
                extensions.insert(GEM_EXTENSION_SLOT.to_owned(), plan.record.as_extension()?);
                mutations.push(Mutation::Extensions { source, extensions });
                let edited_label = plan
                    .label
                    .as_deref()
                    .filter(|label| !label.trim().is_empty() && entity.label != *label);
                if let Some(label) = edited_label {
                    mutations.push(Mutation::Label {
                        source,
                        label: label.to_owned(),
                    });
                }
            }
            #[cfg(feature = "occt-brep")]
            let result = if guards.is_empty() { controller.commit_gem("Gem edit", mutations) }
                else { controller.commit_gem_with_guards("Gem edit", mutations, Some(&mut guards)) };
            #[cfg(not(feature = "occt-brep"))]
            let result = controller.commit_gem("Gem edit", mutations);
            #[cfg(feature = "occt-brep")]
            if result.is_ok() {
                for (id, proof, storage) in proofs {
                    if let Err(error) = controller.retain_published_brep_proof(id, proof, storage) {
                        controller.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
                            &format!("Could not retain BRep save evidence: {error}"), None);
                    }
                }
            }
            result
            })();
            if result.is_err() { controller.coordinator.prune_orphaned_brep_representations(); }
            result
        }
        GemEditsTool::SaveStyle => {
            ensure_gem_style_store_path(&session.style_path)?;
            for source in session.style_sources.iter().chain(&session.setting_sources) {
                controller.document().resolve(source)?;
            }
            let source = *session
                .targets
                .first()
                .ok_or(Error::Missing("gem style source"))?;
            let record = controller
                .document()
                .entities
                .get(&source)
                .and_then(gem_record)
                .ok_or(Error::Stale("gem style source"))?;
            let name = session
                .style_name
                .clone()
                .unwrap_or_else(|| default_style_name(&record));
            let mut store = load_style_store(&session.style_path, controller.coordinator.limits())?;
            if session.save_style_store.as_ref() != Some(&store) {
                return Err(Error::Stale("gem style store changed; refresh preview"));
            }
            let mut staged = session.clone();
            let style = save_style_snapshot(controller, &mut staged, name, &record)?;
            store.insert(style)?;
            save_style_store(&store, &session.style_path, controller.coordinator.limits())
        }
        GemEditsTool::Map | GemEditsTool::Reporter | GemEditsTool::History | GemEditsTool::Links => {
            let Some(path) = &session.file else { return Ok(()); };
            if session.report_revision != Some(controller.document().revision) {
                return Err(Error::Stale("gem report source; reopen the report"));
            }
            let text = if session.tool == GemEditsTool::Reporter
                && !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("txt")) {
                serde_json::to_string_pretty(session.report.as_ref().ok_or(Error::Missing("gem report"))?)
                    .map_err(|_| Error::Invalid("gem report json"))?
            } else {
                session.lines.join("\n")
            };
            write_text_file(path, &text)
        },
    }
}

/// The prompt of an open session.
pub fn prompt(session: &GemEditsSession) -> String {
    if session.tool == GemEditsTool::Control {
        match session.control_pick {
            Some(GemControlPick::Gems) => return format!("Gem Control: select gems ({} selected), Enter=Done, Esc=Cancel: ", session.targets.len()),
            Some(GemControlPick::Culet) => return "Gem Control: select a point or curve for Culet: ".to_owned(),
            Some(GemControlPick::North) => return "Gem Control: select a point or curve for North: ".to_owned(),
            None if !session.control_frames.is_empty() => return format!("Gem Control: {} in preview, Z=Flip Culet, X=Flip North, Enter=Apply, Esc=Cancel: ", session.control_frames.len()),
            None if session.plans.is_empty() && !session.targets.is_empty() => return format!("Gem Control: {} gem(s) selected — pick Culet/North object (Z=Culet, X=North, Esc=Cancel): ", session.targets.len()),
            None => {}
        }
    }
    if session.style_pick_more {
        return format!("{}: select gems ({} selected), Enter=Done, Esc=Cancel: ", session.tool.title(), session.targets.len());
    }
    if matches!(session.tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) && session.targets.is_empty() {
        return format!("{}: select a gem in the viewport, Esc=Cancel: ", session.tool.title());
    }
    if session.tool == GemEditsTool::LoadStyle && session.preview_count() == 0 {
        return format!("Load Gem Style: {} gem(s) selected — choose a style or Name= File= (Enter=Apply, Esc=Cancel): ", session.targets.len());
    }
    if session.tool == GemEditsTool::Match {
        match session.match_stage {
            GemMatchStage::Targets => return format!("Match Attributes: select target gems ({} selected), Enter to select source, Esc=Cancel: ", session.targets.len()),
            GemMatchStage::Source => return "Match Attributes: select the source gem, Esc=Cancel: ".to_owned(),
            GemMatchStage::Styles => {}
        }
    }
    if matches!(session.tool, GemEditsTool::Update | GemEditsTool::Match) && let Some(status) = &session.status {
        return format!("{status} — (Enter=Apply, Esc=Cancel): ");
    }
    let options = match session.tool {
        GemEditsTool::Control => {
            "Cut= Shape= Size= Length= Width= Depth= Girdle= Corner= Material= Color= Label="
        }
        GemEditsTool::Match => "Mask= (all|geometry|finish)",
        GemEditsTool::SaveStyle | GemEditsTool::LoadStyle => "Name= File=",
        GemEditsTool::Update => "",
        GemEditsTool::Map | GemEditsTool::History | GemEditsTool::Links => "File=",
        GemEditsTool::Reporter => "Density= File=",
    };
    if options.is_empty() {
        return format!(
            "{}: {} item(s) — (Enter=Apply, Esc=Cancel): ",
            session.tool.title(),
            session.preview_count()
        );
    }
    format!(
        "{}: {} item(s) — {} (Enter=Apply, Esc=Cancel): ",
        session.tool.title(),
        session.preview_count(),
        options
    )
}

/// Parse and apply one option line; returns the recomputed session.
pub fn option(controller: &Controller, session: &mut GemEditsSession, text: &str) -> Result<()> {
    let (key, value) = match text.split_once('=') {
        Some(pair) => pair,
        None => ("", text),
    };
    let key = key.trim().to_ascii_lowercase();
    let value = value.trim();
    if key.is_empty() {
        return Err(Error::Invalid("gem edit option"));
    }
    let number = |value: &str| -> Result<f64> {
        value
            .trim_end_matches("mm")
            .trim()
            .parse::<f64>()
            .map_err(|_| Error::Invalid("gem edit option"))
    };
    if !option_used(session.tool, &key) {
        return Err(Error::Invalid("gem edit option"));
    }
    if session.tool == GemEditsTool::Control {
        session.control_frames.clear();
        session.control_prongs.clear();
        session.control_setting_gems.clear();
        session.control_prong_geometry.clear();
        session.control_prong_sources.clear();
        session.control_guides.clear();
        session.control_pave_sources.clear();
        session.control_culet = None;
        session.control_north = None;
    }
    match key.as_str() {
        "cut" => session.edit.cut = Some(GemCut::from_tag(value)?),
        "shape" => session.edit.shape = Some(GemShape::from_tag(value)?),
        "size" => {
            let diameter = number(value)?;
            session.edit.length_mm = Some(diameter);
            session.edit.width_mm = Some(diameter);
        }
        "length" => session.edit.length_mm = Some(number(value)?),
        "width" => session.edit.width_mm = Some(number(value)?),
        "depth" => session.edit.depth_mm = Some(number(value)?),
        "girdle" => session.edit.girdle_mm = Some(number(value)?),
        "corner" => session.edit.corner_mm = Some(number(value)?),
        "material" => {
            if value.is_empty() {
                return Err(Error::Invalid("gem edit material"));
            }
            session.edit.material = Some(value.to_owned());
        }
        "color" | "colour" => session.edit.color = Some(parse_color(value)?),
        "label" => {
            if value.is_empty() || value.len() > 120 {
                return Err(Error::Invalid("gem label"));
            }
            session.label = Some(value.to_owned());
        }
        "mask" => { session.mask = MatchMask::parse(value)?; session.match_attributes_only = true; },
        "feature" => {
            session.selected_settings.clear();
            if !value.eq_ignore_ascii_case("attributes") {
                let matches: Vec<_> = session.setting_choices.iter().filter(|style|
                    style.key().eq_ignore_ascii_case(value) || style.kind.eq_ignore_ascii_case(value)).collect();
                if matches.len() != 1 { return Err(Error::Invalid("choose one setting feature")); }
                let style = matches[0];
                if !save_setting_supported(style) { return Err(Error::Unsupported("saving this setting style")); }
                session.selected_settings.insert(style.key());
            }
        }
        "name" => {
            if value.is_empty() {
                return Err(Error::Invalid("gem style name"));
            }
            session.style_name = Some(value.to_owned());
            session.builtin_setting_style = None;
        }
        "category" => {
            session.style_category = value.to_owned();
        }
        "description" => {
            session.style_description = value.to_owned();
        }
        "file" => {
            if value.is_empty() {
                return Err(Error::Invalid("gem report file"));
            }
            // A style command names its store; a report names its export.
            if matches!(
                session.tool,
                GemEditsTool::SaveStyle | GemEditsTool::LoadStyle
            ) {
                session.style_path = PathBuf::from(value);
                session.style_path_selected = true;
                session.builtin_setting_style = None;
            } else {
                session.file = Some(PathBuf::from(value));
            }
        }
        "density" => {
            let density = number(value)?;
            // Refuse an impossible basis immediately instead of printing a wrong weight.
            lamynus_core::gem_edits::validate_density(density)?;
            session.density = Some(density);
        }
        _ => return Err(Error::Invalid("gem edit option")),
    }
    if session.targets.is_empty() && matches!(session.tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) {
        return Ok(());
    }
    match recompute(controller, session) {
        // Name and file can arrive in either order. Keep the pending choice
        // visible until it resolves, while Apply still refuses an empty plan.
        Err(Error::Missing("gem style name")) if session.tool == GemEditsTool::LoadStyle => {
            session.status = Some("Style not found in the selected file".to_owned());
            Ok(())
        }
        result => result,
    }
}

fn option_used(tool: GemEditsTool, key: &str) -> bool {
    match key {
        "cut" | "shape" | "size" | "length" | "width" | "depth" | "girdle" | "corner"
        | "material" | "color" | "colour" | "label" => tool == GemEditsTool::Control,
        "mask" => tool == GemEditsTool::Match,
        "feature" => tool == GemEditsTool::SaveStyle,
        "category" | "description" => tool == GemEditsTool::SaveStyle,
        "name" => matches!(tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle),
        "file" => matches!(
            tool,
            GemEditsTool::SaveStyle
                | GemEditsTool::LoadStyle
                | GemEditsTool::Map
                | GemEditsTool::Reporter
                | GemEditsTool::History
                | GemEditsTool::Links
        ),
        "density" => tool == GemEditsTool::Reporter,
        _ => false,
    }
}

fn parse_color(value: &str) -> Result<[u8; 4]> {
    if let Some(hex) = value.trim().strip_prefix('#') {
        if hex.len() == 6 {
            let parse = |range: std::ops::Range<usize>| -> Result<u8> {
                u8::from_str_radix(&hex[range], 16).map_err(|_| Error::Invalid("gem edit color"))
            };
            return Ok([parse(0..2)?, parse(2..4)?, parse(4..6)?, 255]);
        }
        return Err(Error::Invalid("gem edit color"));
    }
    material_color(value).ok_or(Error::Invalid("gem edit color"))
}

/// Whether the entity is a plain gem that an edit may rewrite.
pub fn editable_gem(entity: &Entity) -> Option<GemRecord> {
    if matches!(entity.geometry, Geometry::Instance(_)) {
        return None;
    }
    gem_record(entity)
}

/// Resolve the unique Pavé owner and relative frame, if this gem has one.
pub(super) fn ensure_gem_control_target(controller: &Controller, id: ObjectId) -> Result<Option<(SourceStamp, lamynus_core::gem_pave::PaveGemFrame)>> {
    ensure_gem_pave_target(controller, id, true)
}

pub(super) fn ensure_gem_follow_pave_target(controller: &Controller, id: ObjectId) -> Result<Option<(SourceStamp, lamynus_core::gem_pave::PaveGemFrame)>> {
    ensure_gem_pave_target(controller, id, true)
}

fn ensure_gem_pave_target(controller: &Controller, id: ObjectId, allow_settings: bool) -> Result<Option<(SourceStamp, lamynus_core::gem_pave::PaveGemFrame)>> {
    let document = controller.document();
    let entity = document.entities.get(&id).ok_or(Error::Stale("gem control target"))?;
    let record = editable_gem(entity).ok_or(Error::Invalid("select an editable gem"))?;
    if entity.extension(GEM_PLACEMENT_EXTENSION_SLOT).is_some()
        || entity.extension(lamynus_core::model::GEM_CURVE_ROW_SLOT).is_some() {
        return Err(Error::Unsupported("gem control on linked gems is not yet supported"));
    }
    if let Some(owner) = document.history.owner(id) {
        let recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("gem control History"))?;
        if recipe.command != lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND
            || recipe.policy.lock || recipe.state != lamynus_core::history::EvaluationState::Clean {
            return Err(Error::Unsupported("gem already has a different or unavailable History owner"));
        }
    }
    let mut owner = None;
    for host in document.entities.values() {
        if let Some(extension) = host.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) {
            let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
            if source.site.gems.iter().any(|gem| gem.object() == id) {
                if source.reference_body.is_none() { return Err(Error::Unsupported("Pavé prong lacks reference frames")); }
                match document.history.owner(host.id).and_then(|owner| document.history.recipes.get(&owner)) {
                    Some(recipe) if recipe.command == lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND
                        && !recipe.policy.lock && recipe.state == lamynus_core::history::EvaluationState::Clean => {},
                    None if !controller.history_record => {},
                    _ => return Err(Error::Unsupported("Pavé prong History is unavailable")),
                }
            }
        }
        if let Some(extension) = host.extension(lamynus_core::model::GEM_PAVE_EXTENSION_SLOT) {
            let feature = lamynus_core::gem_pave::PaveFeature::from_extension(extension)?;
            if let Some(index) = feature.gems.iter().position(|gem| *gem == record.gem_id || gem.object() == id) {
                if owner.is_some() || feature.surface != host.id { return Err(Error::Invalid("ambiguous Pavé gem owner")); }
                owner = Some((host, feature.uvs[index]));
            }
        }
    }
    if !allow_settings && !linked_setting_styles(controller, record.gem_id)?.is_empty() {
        return Err(Error::Unsupported("gem control on linked settings is not yet supported"));
    }
    let stored = entity.extension(lamynus_core::model::GEM_PAVE_FRAME_SLOT)
        .map(lamynus_core::gem_pave::PaveGemFrame::from_extension).transpose()?;
    match (owner, stored) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(Error::Stale("Pavé frame owner")),
        (Some((host, _)), Some(frame)) => {
            if frame.surface != host.id || frame.recorded != entity.placement { return Err(Error::Stale("pave gem frame")); }
            Ok(Some((document.stamp(host.id)?, frame)))
        }
        (Some((host, uv)), None) => {
            let Geometry::Surface(surface) = &host.geometry else { return Err(Error::Unsupported("Pavé control surface")); };
            let limits = controller.coordinator.limits();
            let surface = match lamynus_core::top11::bake_geometry(&Geometry::Surface(surface.clone()), host.placement, limits)? {
                Geometry::Surface(surface) => surface,
                _ => return Err(Error::Invalid("Pavé control surface")),
            };
            let trim = lamynus_core::rhino_semantics::trimmed_surface_of(host, limits)?;
            if let Some(trim) = &trim && lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? != Some(true) {
                return Err(Error::Invalid("Pavé gem outside trimmed surface"));
            }
            let base = lamynus_core::gem_pave::pave_surface_frame(&surface, uv, trim.as_ref().is_some_and(|trim| trim.reversed), limits)?;
            let displacement = (0..3).map(|row| (base.0[row][3] - entity.placement.0[row][3]).powi(2)).sum::<f64>().sqrt();
            if displacement > document.effective_tolerance()?.absolute_mm {
                return Err(Error::Stale("Pavé gem position does not match its surface UV"));
            }
            let frame = lamynus_core::gem_pave::PaveGemFrame { surface: host.id,
                local: super::gem_pave::relative_to_rigid_frame(base, entity.placement)?, recorded: entity.placement };
            frame.to_extension()?;
            Ok(Some((document.stamp(host.id)?, frame)))
        }
    }
}

/// A gem record by id, for tests and panels.
pub fn record(controller: &Controller, id: ObjectId) -> Option<GemRecord> {
    gem_record_in(controller.document(), id)
}

/// All gem ids in the document, in stable order.
pub fn all_gems(controller: &Controller) -> Vec<ObjectId> {
    controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record(entity).is_some())
        .map(|entity| entity.id)
        .collect()
}

/* --------------------------------- controller -------------------------------- */

fn clear_style_target_preview(session: &mut GemEditsSession) {
    session.plans.clear();
    session.attribute_previews.clear();
    session.style_sources.clear();
    session.load_style_digest = None;
    session.saved_finger_cut = None;
    session.setting_plans.clear();
    session.setting_seat_edits.clear();
    session.setting_sources.clear();
}

#[cfg(feature = "occt-brep")]
pub(super) fn control_prong_surface_mesh(controller: &Controller, body: &Entity,
    source: &lamynus_core::gem_pave::PaveProngSource, proposed: &[Transform]) -> Result<lamynus_core::geometry::Mesh> {
    control_prong_surface_mesh_with_specs(controller, body, source, proposed, None)
}

#[cfg(feature = "occt-brep")]
pub(super) fn control_prong_surface_mesh_with_specs(controller: &Controller, body: &Entity,
    source: &lamynus_core::gem_pave::PaveProngSource, proposed: &[Transform],
    specs: Option<&[lamynus_core::gem::GemSpec]>) -> Result<lamynus_core::geometry::Mesh> {
    use lamynus_core::{associative::{InputSnapshot, RebuildRequest}, producers::FeatureProducer};
    if proposed.len() != source.site.gems.len() || specs.is_some_and(|specs| specs.len() != proposed.len()) {
        return Err(Error::Invalid("Pavé prong source count"));
    }
    let mut inputs = Vec::new();
    for (index, (gem, placement)) in source.site.gems.iter().zip(proposed).enumerate() {
        let mut entity = controller.document().entities.get(&gem.object()).ok_or(Error::Stale("Pavé prong gem"))?.clone();
        entity.placement = *placement;
        if let Some(specs) = specs {
            let mut record = lamynus_core::gem::gem_record(&entity).ok_or(Error::Unsupported("Pavé prong instance sizing"))?;
            record.spec = specs[index].clone();
            entity.extensions.insert(lamynus_core::model::GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
        }
        inputs.push(InputSnapshot { role: "gem".into(), object: entity.id, entity });
    }
    let id = source.surface.ok_or(Error::Missing("Pavé prong surface"))?;
    let entity = controller.document().entities.get(&id).ok_or(Error::Stale("Pavé prong surface"))?.clone();
    inputs.push(InputSnapshot { role: "surface".into(), object: id, entity });
    let request = RebuildRequest { recipe: lamynus_core::identity::HistoryId::new(),
        command: lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND.into(), document: controller.document().id,
        parameters: Default::default(), inputs, outputs: vec![body.id], output_snapshot: Some(Box::new(body.clone())) };
    let outputs = lamynus_kernel::associative::PaveProngSurfaceProducer.produce_with_limits(&request,
        controller.coordinator.limits(), &lamynus_core::transaction::Cancellation::default())?;
    match outputs.into_iter().next().map(|output| output.geometry) {
        Some(Geometry::Mesh(mesh)) => Ok(mesh),
        _ => Err(Error::Invalid("Pavé prong preview geometry")),
    }
}

#[cfg(not(feature = "occt-brep"))]
pub(super) fn control_prong_surface_mesh(_: &Controller, _: &Entity, _: &lamynus_core::gem_pave::PaveProngSource,
    _: &[Transform]) -> Result<lamynus_core::geometry::Mesh> {
    Err(Error::Unsupported("Pavé prong surface replay requires OCCT"))
}

#[cfg(not(feature = "occt-brep"))]
pub(super) fn control_prong_surface_mesh_with_specs(_: &Controller, _: &Entity, _: &lamynus_core::gem_pave::PaveProngSource,
    _: &[Transform], _: Option<&[lamynus_core::gem::GemSpec]>) -> Result<lamynus_core::geometry::Mesh> {
    Err(Error::Unsupported("Pavé prong surface replay requires OCCT"))
}

impl Controller {
    /// Start the imported bezel cuts without modifying the document.
    #[cfg(feature = "occt-brep")]
    #[allow(dead_code)]
    pub(crate) fn start_finger_cut_preview(&mut self) -> Result<()> {
        use lamynus_core::budget::memory::MemoryClass;
        use super::gem_style_worker::{FingerCutCandidate, FingerCutGuard, FingerCutState};
        if self.finger_cut.is_some() { return Err(Error::Busy); }
        let session = self.gem_edits.as_ref().filter(|session| matches!(session.tool, GemEditsTool::LoadStyle | GemEditsTool::Match))
            .ok_or(Error::Missing("gem style session"))?;
        let matching = session.tool == GemEditsTool::Match;
        if matching && (session.match_stage != GemMatchStage::Styles || session.match_attributes_only || session.targets.len() < 2) {
            return Err(Error::Missing("finger cut match targets"));
        }
        let target_ids = if matching { &session.targets[..session.targets.len() - 1] } else { &session.targets[..] };
        if session.style_pick_more || target_ids.is_empty() { return Err(Error::Missing("finger cut targets")); }
        if target_ids.len() as u64 > self.coordinator.limits().max_outputs { return Err(Error::Budget("finger cut targets")); }
        let prongs = if session.saved_finger_cut.is_some() { 0 } else {
            let inspection = session.matrix_style_inspection.as_ref().ok_or(Error::Missing("inspected Matrix style"))?;
            let bezels = inspection.kinds.iter().filter(|kind| kind.eq_ignore_ascii_case("Bezel")).count();
            let prongs = inspection.kinds.iter().filter(|kind| kind.eq_ignore_ascii_case("Prongs")).count();
            if bezels != 1 || prongs > 1 || inspection.kinds.len() != bezels + prongs {
                return Err(Error::Unsupported("finger cut supports Bezel and Prongs styles"));
            }
            prongs
        };
        let params = session.matrix_bezel_preview.as_ref().filter(|params| params.boolean)
            .ok_or(Error::Missing("Boolean bezel parameters"))?;
        for id in target_ids {
            let target = self.document().entities.get(id).ok_or(Error::Stale("finger cut target"))?;
            editable_gem(target).ok_or(Error::Invalid("finger cut target"))?;
            if !style_rigid_transform(target.placement) { return Err(Error::Unsupported("finger cut target transform")); }
            self.ensure_layer_writable(target.attributes.layer)?;
        }
        let (rail, radius) = self.finger_cylinder_ring_rail()?.ok_or(Error::Missing("finger Ring Rail"))?;
        let digest = if matching { None } else { Some(session.load_style_digest.ok_or(Error::Missing("style source digest"))?) };
        let provenance = session.saved_finger_cut.or(digest).ok_or(Error::Missing("finger cut provenance"))?;
        let held = self.scene_cache_usage()?;
        let physical = lamynus_native_owner::physical_memory().map(|p| (p.total_bytes, p.available_bytes));
        let count = target_ids.len();
        let per_target = std::mem::size_of::<lamynus_core::identity::SourceStamp>()
            + std::mem::size_of::<FingerCutCandidate>() + std::mem::size_of::<lamynus_core::transaction::ExternalMemoryReservation>()
            + std::mem::size_of::<Entity>() + std::mem::size_of::<lamynus_core::transaction::Mutation>();
        let mut curve_bytes = 0_u64;
        for curve in [&params.edge_curve, &params.gallery_profile_curve, &params.bezel_profile_curve,
            &params.top_outer_curve, &params.bottom_outer_curve].into_iter().flatten() {
            curve_bytes = curve_bytes.checked_add(curve.validate(self.coordinator.limits())?.bytes)
                .ok_or(Error::Overflow("finger cut parameters"))?;
        }
        // Each output stores the archived parameters as JSON; reserve for the
        // cloned curves, serialized values, vector metadata and transaction.
        let payload_budget = curve_bytes.checked_mul(16).and_then(|n| n.checked_add(16 * 1024))
            .ok_or(Error::Overflow("finger cut payload"))?;
        // A sampled prong has at most 33 x 32 vertices. Account for six
        // prongs per gem, their staged copies and their transaction copies.
        let prong_budget = if prongs == 0 { 0 } else { 6_u64 * (33 * 32 * 192 * 2 + 8192) };
        let matching_extras = if matching {
            let plans = session.setting_plans.iter().try_fold(0_u64, |total, entity|
                total.checked_add(entity.geometry.validate(self.coordinator.limits())?.bytes.saturating_mul(2).saturating_add(8192))
                    .ok_or(Error::Overflow("finger cut matching settings")))?;
            session.setting_seat_edits.iter().try_fold(plans, |total, seat|
                total.checked_add(seat.mesh.validate(self.coordinator.limits())?.bytes.saturating_mul(2).saturating_add(8192))
                    .ok_or(Error::Overflow("finger cut matching seats")))?
        } else { 0 };
        let estimate = (count as u64).checked_mul((per_target as u64).checked_add(payload_budget)
            .and_then(|n| n.checked_add(prong_budget)).ok_or(Error::Overflow("finger cut batch"))?).and_then(|n| n.checked_add(4096))
            .and_then(|n| n.checked_add(matching_extras))
            .ok_or(Error::Overflow("finger cut batch"))?;
        let mut batch_owner = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, estimate, physical, held)?;
        let mut targets = Vec::new();
        targets.try_reserve_exact(count).map_err(|_| Error::Budget("finger cut targets"))?;
        for id in target_ids { targets.push(self.document().stamp(*id)?); }
        let mut completed = Vec::new();
        completed.try_reserve_exact(count).map_err(|_| Error::Budget("finger cut results"))?;
        let (extras, extra_sources) = if matching {
            batch_owner.recheck_pending()?;
            (session.setting_plans.clone(), session.setting_sources.clone())
        } else if prongs == 0 { (Vec::new(), Vec::new()) } else {
            use sha2::{Digest, Sha256};
            let bytes = lamynus_archive::read_bounded_file(&session.style_path, self.coordinator.limits())?;
            let current: [u8; 32] = Sha256::digest(&bytes).into();
            if Some(current) != digest { return Err(Error::Stale("finger cut style changed")); }
            let style = if session.style_path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mss")) {
                lamynus_exchange::matrix_style::MatrixStyle::read(&bytes, self.coordinator.limits())?
            } else { lamynus_exchange::lamynus_style::read_converted_style(&bytes, self.coordinator.limits())? };
            let mut staging = session.clone();
            staging.setting_plans.clear();
            staging.setting_sources.clear();
            batch_owner.recheck_pending()?;
            plan_imported_prongs(self, &mut staging, &style, current)?;
            (staging.setting_plans, staging.setting_sources)
        };
        if count.checked_add(extras.len()).ok_or(Error::Overflow("finger cut outputs"))? as u64 > self.coordinator.limits().max_outputs {
            return Err(Error::Budget("finger cut outputs"));
        }
        let extra_bytes = extras.iter().try_fold(0_u64, |total, entity| {
            let mut bytes = entity.geometry.validate(self.coordinator.limits())?.bytes;
            bytes = bytes.checked_add(entity.label.len() as u64).ok_or(Error::Overflow("finger cut prongs"))?;
            for (key, value) in &entity.extensions {
                bytes = bytes.checked_add((key.len() + value.payload.len()) as u64).ok_or(Error::Overflow("finger cut prongs"))?;
            }
            total.checked_add(bytes).ok_or(Error::Overflow("finger cut prongs"))
        })?;
        let allocated = (targets.capacity() as u64).checked_mul(std::mem::size_of::<lamynus_core::identity::SourceStamp>() as u64)
            .and_then(|n| n.checked_add((completed.capacity() * std::mem::size_of::<FingerCutCandidate>()) as u64))
            .and_then(|n| n.checked_add(extra_bytes))
            .and_then(|n| n.checked_add(4096)).ok_or(Error::Overflow("finger cut batch"))?;
        if allocated > batch_owner.bytes() { return Err(Error::Budget("finger cut batch estimate")); }
        batch_owner.set_allocated_bytes(allocated)?;
        let guard = FingerCutGuard { session: session.id, document: self.document, epoch: self.coordinator.epoch(),
            targets, extras, extra_sources, rail, radius, path: (!matching).then(|| session.style_path.clone()), digest,
            style_name: session.style_name.clone(), provenance,
            match_source: if matching { Some(self.document().stamp(*session.targets.last().unwrap())?) } else { None },
            match_styles: if matching { session.selected_settings.clone() } else { Default::default() } };
        self.check_finger_cut_guard(&guard, true)?;
        let job = self.start_finger_cut_item(&guard, 0)?;
        self.finger_cut = Some(FingerCutState::Running { guard, job, completed, batch_owner });
        Ok(())
    }

    #[cfg(feature = "occt-brep")]
    fn start_finger_cut_item(&self, guard: &super::gem_style_worker::FingerCutGuard, index: usize)
        -> Result<super::gem_style_worker::FingerCutJob> {
        use lamynus_core::budget::{memory::MemoryClass, Usage};
        let session = self.gem_edits.as_ref().ok_or(Error::Stale("finger cut session"))?;
        let params = session.matrix_bezel_preview.as_ref().filter(|params| params.boolean)
            .ok_or(Error::Stale("finger cut parameters"))?;
        let stamp = guard.targets.get(index).ok_or(Error::Invalid("finger cut target index"))?;
        let target = self.document().resolve(stamp)?;
        let record = editable_gem(target).ok_or(Error::Invalid("finger cut target"))?;
        let limits = *self.coordinator.limits();
        let edge = params.edge_curve.as_ref().ok_or(Error::Missing("Matrix bezel edge"))?.validate(&limits)?.bytes;
        let estimate = edge.checked_mul(6).and_then(|n| n.checked_add(2 * 1024 * 1024))
            .ok_or(Error::Overflow("finger cut input"))?;
        let held = self.scene_cache_usage()?;
        let physical = lamynus_native_owner::physical_memory().map(|p| (p.total_bytes, p.available_bytes));
        let mut owner = self.coordinator.reserve_external_memory_with_held(MemoryClass::CpuCache, estimate, physical, held)?;
        let mesh = params.build_round_bezel_before_finger_cut(&record.spec, &limits)?;
        let bytes = mesh.validate(&limits)?.bytes;
        if bytes > owner.bytes() { return Err(Error::Budget("finger cut input estimate")); }
        owner.set_allocated_bytes(bytes)?;
        owner.shrink_to(bytes)?;
        super::gem_style_worker::FingerCutJob::start(&self.coordinator, held, mesh, owner, target.placement, guard.radius, 0.05, self.viewport_detail.angular())
    }

    #[cfg(feature = "occt-brep")]
    fn check_finger_cut_guard(&self, guard: &super::gem_style_worker::FingerCutGuard, check_file: bool) -> Result<()> {
        use sha2::{Digest, Sha256};
        let session = self.gem_edits.as_ref().ok_or(Error::Stale("finger cut session"))?;
        let matching = guard.match_source.is_some();
        let target_count = guard.targets.len();
        if session.id != guard.session || session.style_pick_more
            || session.tool != if matching { GemEditsTool::Match } else { GemEditsTool::LoadStyle }
            || session.targets.len() != target_count + usize::from(matching)
            || session.targets.iter().take(target_count).zip(&guard.targets).any(|(id, stamp)| *id != stamp.object)
            || guard.match_source.is_some_and(|source| session.targets.last() != Some(&source.object))
            || (matching && (session.match_stage != GemMatchStage::Styles || session.selected_settings != guard.match_styles))
            || guard.path.as_ref().is_some_and(|path| session.style_path != *path) || session.style_name != guard.style_name
            || session.saved_finger_cut.or(guard.digest) != Some(guard.provenance)
            || (!matching && session.load_style_digest != guard.digest) || self.document != guard.document
            || self.coordinator.epoch() != guard.epoch {
            return Err(Error::Stale("finger cut session changed"));
        }
        for target in &guard.targets { self.document().resolve(target)?; }
        for source in &guard.extra_sources { self.document().resolve(source)?; }
        if let Some(source) = guard.match_source { self.document().resolve(&source)?; }
        self.document().resolve(&guard.rail)?;
        if self.finger_cylinder_ring_rail()? != Some((guard.rail, guard.radius)) {
            return Err(Error::Stale("finger Ring Rail changed"));
        }
        if check_file && let Some(path) = guard.path.as_ref() {
            let bytes = lamynus_archive::read_bounded_file(path, self.coordinator.limits())?;
            let digest: [u8; 32] = Sha256::digest(&bytes).into();
            if Some(digest) != guard.digest { return Err(Error::Stale("finger cut style changed")); }
        }
        Ok(())
    }

    /// Poll without waiting. A stale result is dropped without changing the document.
    #[cfg(feature = "occt-brep")]
    #[allow(dead_code)]
    pub(crate) fn poll_finger_cut_preview(&mut self) -> Option<Result<()>> {
        use super::gem_style_worker::FingerCutState;
        let state = self.finger_cut.take()?;
        let (guard, job, mut completed, batch_owner) = match state {
            FingerCutState::Running { guard, job, completed, batch_owner } => (guard, job, completed, batch_owner),
            FingerCutState::Ready { guard, candidates, batch_owner } => {
                if let Err(error) = self.check_finger_cut_guard(&guard, false) {
                    if let Some(session) = self.gem_edits.as_mut() { session.status = Some("Finger-cut preview is stale".to_owned()); }
                    return Some(Err(error));
                }
                self.finger_cut = Some(FingerCutState::Ready { guard, candidates, batch_owner });
                return None;
            }
        };
        if let Err(error) = self.check_finger_cut_guard(&guard, false) {
            if let Some(session) = self.gem_edits.as_mut() { session.status = Some("Finger-cut preview is stale".to_owned()); }
            return Some(Err(error));
        }
        match job.poll() {
            None => { self.finger_cut = Some(FingerCutState::Running { guard, job, completed, batch_owner }); None }
            Some(Err(error)) => Some(Err(error)),
            Some(Ok(candidate)) => {
                completed.push(candidate);
                if completed.len() < guard.targets.len() {
                    let next = match self.start_finger_cut_item(&guard, completed.len()) {
                        Ok(job) => job,
                        Err(error) => return Some(Err(error)),
                    };
                    self.finger_cut = Some(FingerCutState::Running { guard, job: next, completed, batch_owner });
                    return None;
                }
                if let Err(error) = self.check_finger_cut_guard(&guard, true) { return Some(Err(error)); }
                self.finger_cut = Some(FingerCutState::Ready { guard, candidates: completed, batch_owner });
                if let Some(session) = self.gem_edits.as_mut() {
                    session.status = Some("Finger-cut preview ready · sampled approximation".to_owned());
                }
                Some(Ok(()))
            }
        }
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_active(&self) -> bool { self.finger_cut.is_some() }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_running(&self) -> bool {
        matches!(self.finger_cut, Some(super::gem_style_worker::FingerCutState::Running { .. }))
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_progress(&self) -> Option<(usize, usize)> {
        match self.finger_cut.as_ref()? {
            super::gem_style_worker::FingerCutState::Running { guard, completed, .. } => Some((completed.len(), guard.targets.len())),
            super::gem_style_worker::FingerCutState::Ready { guard, .. } => Some((guard.targets.len(), guard.targets.len())),
        }
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn discard_finger_cut_preview(&mut self) {
        self.finger_cut = None;
        if let Some(session) = self.gem_edits.as_mut() {
            session.status = Some("Finger-cut preview discarded".to_owned());
        }
    }

    /// Borrow only a current candidate; it remains outside the document.
    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_display(&self) -> Option<&lamynus_core::brep::BrepDisplay> {
        self.finger_cut_displays()?.next()
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_displays(&self) -> Option<impl Iterator<Item = &lamynus_core::brep::BrepDisplay>> {
        let Some(super::gem_style_worker::FingerCutState::Ready { guard, candidates, .. }) = &self.finger_cut else { return None };
        self.check_finger_cut_guard(guard, false).ok()?;
        Some(candidates.iter().map(|candidate| candidate.body.display()))
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn finger_cut_extras(&self) -> Option<&[Entity]> {
        let Some(super::gem_style_worker::FingerCutState::Ready { guard, .. }) = &self.finger_cut else { return None };
        self.check_finger_cut_guard(guard, false).ok()?;
        Some(&guard.extras)
    }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    #[doc(hidden)]
    pub fn test_start_finger_cut(&mut self) -> Result<()> { self.start_finger_cut_preview() }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    #[doc(hidden)]
    pub fn test_poll_finger_cut(&mut self) -> Option<Result<()>> { self.poll_finger_cut_preview() }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    #[doc(hidden)]
    pub fn test_finger_cut_display(&self) -> Option<&lamynus_core::brep::BrepDisplay> { self.finger_cut_display() }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    #[doc(hidden)]
    pub fn test_finger_cut_extra_count(&self) -> usize { self.finger_cut_extras().map_or(0, <[Entity]>::len) }

    #[cfg(all(feature = "occt-brep", feature = "test-fixtures"))]
    #[doc(hidden)]
    pub fn test_check_finger_cut_capture(&self, gem: ObjectId, body: ObjectId) -> Result<()> {
        let source = self.document().entities.get(&gem).ok_or(Error::Missing("finger cut gem"))?;
        let record = gem_record(source).ok_or(Error::Missing("finger cut gem record"))?;
        let body = self.document().entities.get(&body).ok_or(Error::Missing("finger cut body"))?;
        let payload = imported_bezel_payload(body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT)
            .ok_or(Error::Missing("finger cut metadata"))?)?;
        check_imported_finger_cut_capture(&payload, source, &record, body)
    }

    #[cfg(feature = "occt-brep")]
    fn apply_finger_cut_preview(&mut self) -> Result<()> {
        use super::gem_style_worker::FingerCutState;
        let state = self.finger_cut.take().ok_or(Error::Missing("finger cut preview"))?;
        let (guard, candidates, batch_owner) = match state {
            FingerCutState::Running { guard, job, completed, batch_owner } => {
                self.finger_cut = Some(FingerCutState::Running { guard, job, completed, batch_owner });
                return Err(Error::Busy);
            }
            FingerCutState::Ready { guard, candidates, batch_owner } => (guard, candidates, batch_owner),
        };
        self.check_finger_cut_guard(&guard, true)?;
        if candidates.len() != guard.targets.len() { return Err(Error::Invalid("finger cut batch size")); }
        let result = (|| {
            let params = self.gem_edits.as_ref().and_then(|session| session.matrix_bezel_preview.as_ref())
                .filter(|params| params.boolean).cloned().ok_or(Error::Stale("finger cut parameters"))?;
            let layer = self.document().current_layer;
            self.ensure_layer_writable(layer)?;
            let held = self.scene_cache_usage()?;
            let mut owners = Vec::new();
            let mut mutations = Vec::new();
            let (mut proofs, _proof_storage) = self.reserve_solid_guard_vector_with_held(candidates.len(), held)?;
            owners.try_reserve_exact(candidates.len()).map_err(|_| Error::Budget("finger cut owners"))?;
            mutations.try_reserve_exact(candidates.len().checked_add(guard.extras.len()).ok_or(Error::Overflow("finger cut mutations"))?)
                .map_err(|_| Error::Budget("finger cut mutations"))?;
            for (stamp, candidate) in guard.targets.iter().zip(candidates) {
                batch_owner.recheck_pending()?;
                let target = self.document().resolve(stamp)?;
                self.ensure_layer_writable(target.attributes.layer)?;
                let gem = editable_gem(target).ok_or(Error::Stale("finger cut gem"))?;
                let (body_source_sha256, body_topology_sha256) = candidate.body.canonical_fingerprints();
                let payload = ImportedBezelPayload { schema: "lamynus.imported-bezel.v1".to_owned(), gem_id: gem.gem_id,
                    source_sha256: guard.provenance, parameters: (*params).clone(),
                    finger_cut: Some(ImportedBezelFingerCut { rail: guard.rail.object, radius_mm: guard.radius,
                        capture: Some(ImportedBezelCutCapture { gem_placement: target.placement,
                            gem_geometry_revision: target.geometry_revision, gem_spec: gem.spec.clone(), body_placement: Transform::identity(),
                            body_source_sha256, body_topology_sha256 }) }) };
                let payload = serde_json::to_string(&payload).map_err(|_| Error::Invalid("imported bezel metadata"))?;
                let extension = lamynus_core::model::Extension::new(1, payload)?;
                let mut owner = candidate.owner;
                let body = self.coordinator.register_reserved_brep_candidate(candidate.body, &mut owner, held)?;
                let mut entity = Entity::new("Imported Bezel", Geometry::Brep(body), layer);
                proofs.push((entity.id, candidate.proof, candidate.proof_owner));
                // Worker cuts are already in world coordinates.
                entity.extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), extension);
                mutations.push(lamynus_core::transaction::Mutation::Insert { document: self.document, entity });
                owners.push(owner);
            }
            for entity in &guard.extras {
                batch_owner.recheck_pending()?;
                self.ensure_layer_writable(entity.attributes.layer)?;
                mutations.push(lamynus_core::transaction::Mutation::Insert { document: self.document, entity: entity.clone() });
            }
            if guard.match_source.is_some() {
                let session = self.gem_edits.as_ref().ok_or(Error::Stale("finger cut match"))?;
                for seat in &session.setting_seat_edits {
                    batch_owner.recheck_pending()?;
                    let source = self.document().stamp(seat.target)?;
                    let entity = self.document().resolve(&source)?;
                    self.ensure_layer_writable(entity.attributes.layer)?;
                    let mut extensions = entity.extensions.clone();
                    extensions.insert(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT.to_owned(), seat.payload.clone());
                    mutations.push(lamynus_core::transaction::Mutation::Geometry { source, geometry: Geometry::Mesh(seat.mesh.clone()) });
                    mutations.push(lamynus_core::transaction::Mutation::Extensions { source, extensions });
                }
            }
            self.check_finger_cut_guard(&guard, true)?;
            let command = if guard.match_source.is_some() { MATCH } else { LOAD_STYLE };
            self.commit_gem_with_guards("Load Style finger cut", mutations, Some(&mut owners))?;
            for (id, proof, storage) in proofs {
                if let Err(error) = self.retain_published_brep_proof(id, proof, storage) {
                    self.events.emit(crate::command_events::EventKind::Warn, command,
                        &format!("Could not retain BRep save evidence: {error}"), None);
                }
            }
            Ok(())
        })();
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }

    /// Stage directional control from selected source objects without changing the document.
    pub fn gem_control_set_guides(
        &mut self,
        culet: Option<GemControlGuide>,
        north: Option<GemControlGuide>,
        axis: lamynus_core::gem_placement::GemNorthAxis,
    ) -> Result<()> {
        use lamynus_core::gem_placement::GemControlRecipe;
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem control session"))?;
        if session.tool != GemEditsTool::Control { return Err(Error::Invalid("gem control session")); }
        if session.targets.is_empty() { return Err(Error::Missing("select gems first")); }
        if culet.is_none() && north.is_none() {
            session.control_frames.clear();
            session.control_prongs.clear();
            session.control_setting_gems.clear();
            session.control_prong_geometry.clear();
            session.control_prong_sources.clear();
            session.control_guides.clear();
            session.control_pave_sources.clear();
            session.control_culet = None;
            session.control_north = None;
            session.control_axis = axis;
            session.control_pick = None;
            self.gem_edits = Some(session);
            return Ok(());
        }
        let document = self.document();
        let mut guides = Vec::new();
        for guide in [culet, north].into_iter().flatten() {
            if session.targets.contains(&guide.object) { return Err(Error::Invalid("gem cannot control itself")); }
            let entity = document.entities.get(&guide.object).ok_or(Error::Stale("gem control guide"))?;
            if !matches!(entity.geometry, Geometry::Point(_) | Geometry::Curve(_)) {
                return Err(Error::Invalid("gem control guide must be a point or curve"));
            }
            guides.push(document.stamp(guide.object)?);
        }
        let mut frames = Vec::new();
        let mut pave_sources = Vec::new();
        for id in &session.targets {
            let entity = document.entities.get(id).ok_or(Error::Stale("gem control target"))?;
            if let Some((stamp, _)) = ensure_gem_control_target(self, *id)? { pave_sources.push((*id, stamp)); }
            let recipe = GemControlRecipe { culet, north, axis, reference: entity.placement };
            let frame = recipe.frame(document, *id, self.coordinator.limits())?;
            frames.push((document.stamp(*id)?, frame));
        }
        let mut prongs = Vec::new();
        let mut prong_sources = Vec::new();
        let mut prong_geometry = std::collections::BTreeMap::new();
        let mut prong_usage = lamynus_core::budget::Usage::default();
        for body in document.entities.values() {
            let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) else { continue };
            let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
            if !source.site.gems.iter().any(|gem| session.targets.contains(&gem.object())) { continue; }
            if !matches!(body.geometry, Geometry::Mesh(_)) { return Err(Error::Invalid("Pavé prong body")); }
            self.ensure_layer_writable(body.attributes.layer)?;
            if source.source_specs.len() != source.site.gems.len() || source.reference_specs.len() != source.site.gems.len() {
                return Err(Error::Unsupported("Pavé prong lacks gem reference geometry"));
            }
            let mut current = Vec::new();
            let mut proposed = Vec::new();
            let mut specs = Vec::new();
            for (index, gem) in source.site.gems.iter().enumerate() {
                let id = gem.object();
                let entity = document.entities.get(&id).ok_or(Error::Stale("Pavé prong gem"))?;
                let (record, _) = super::gem_placement::guide_gem_source(self, entity)?.ok_or(Error::Stale("Pavé prong gem"))?;
                let effective = super::gem_pave::cutter_instance_for(self, entity)?.ok_or(Error::Stale("Pavé prong gem"))?;
                let delta = entity.placement.compose(lamynus_core::top11::inverse_affine(source.reference_gems[index])?)?;
                let expected = delta.compose(source.reference_instances[index])?;
                let scale = source.reference_specs[index].length_mm / source.source_specs[index].length_mm;
                let length = record.spec.length_mm * scale;
                if (effective.spec.length_mm - length).abs() > length.max(1.0) * 1e-8
                    || (0..3).any(|i| (0..4).any(|j| (expected.0[i][j] - effective.placement.0[i][j]).abs() > 1e-8)) {
                    return Err(Error::Stale("Pavé prong gem geometry changed"));
                }
                current.push(entity.placement);
                specs.push(record.spec);
                proposed.push(frames.iter().find(|(stamp, _)| stamp.object == id).map(|(_, frame)| *frame).unwrap_or(entity.placement));
                prong_sources.push(document.stamp(id)?);
            }
            let expected = source.followed_placement_with_specs(&current, &specs)?;
            if (0..3).any(|i| (0..4).any(|j| (expected.0[i][j] - body.placement.0[i][j]).abs() > 1e-8)) {
                return Err(Error::Stale("Pavé prong placement changed"));
            }
            if let Some(surface) = source.surface {
                prong_sources.push(document.stamp(surface)?);
                let mesh = control_prong_surface_mesh(self, body, &source, &proposed)?;
                prong_usage.add(mesh.validate(self.coordinator.limits())?, self.coordinator.limits())?;
                prong_geometry.insert(body.id, mesh);
            }
            prongs.push((document.stamp(body.id)?, source.followed_placement_with_specs(&proposed, &specs)?));
            if prongs.len() as u64 > self.coordinator.limits().max_outputs { return Err(Error::Budget("Pavé control prongs")); }
        }
        let mut setting_gems = std::collections::BTreeMap::new();
        for (stamp, frame) in &frames {
            let gem = document.resolve(stamp)?;
            let record = editable_gem(gem).ok_or(Error::Stale("gem control setting gem"))?;
            let settings = linked_setting_styles(self, record.gem_id)?;
            for (gem_id, setting, placement) in super::gem_placement::follow_settings_at(
                self, *stamp, gem.placement, *frame, &settings, &record, gem,
                self.coordinator.limits(), true,
            )? {
                if prongs.iter().any(|(source, _)| source.object == setting.object)
                    || setting_gems.insert(setting.object, gem_id).is_some() {
                    return Err(Error::Unsupported("setting shared by controlled gems"));
                }
                prongs.push((setting, placement));
                if prongs.len() as u64 > self.coordinator.limits().max_outputs {
                    return Err(Error::Budget("gem control settings"));
                }
            }
        }
        session.control_setting_gems = setting_gems;
        session.control_frames = frames;
        session.control_prongs = prongs;
        session.control_prong_geometry = prong_geometry;
        session.control_prong_sources = prong_sources;
        session.control_guides = guides;
        session.control_pave_sources = pave_sources;
        session.control_culet = culet;
        session.control_north = north;
        session.control_axis = axis;
        session.control_pick = None;
        session.edit = GemEdit::default();
        session.label = None;
        session.plans.clear();
        session.attribute_previews.clear();
        session.style_sources.clear();
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_control_request_pick(&mut self, pick: GemControlPick) -> Result<()> {
        let session = self.gem_edits.as_mut().ok_or(Error::Missing("gem control session"))?;
        if session.tool != GemEditsTool::Control { return Err(Error::Invalid("gem control session")); }
        if pick != GemControlPick::Gems && session.targets.is_empty() { return Err(Error::Missing("select gems first")); }
        session.control_pick = Some(pick);
        Ok(())
    }

    pub fn gem_control_finish_gems(&mut self) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem control session"))?;
        if session.tool != GemEditsTool::Control || session.control_pick != Some(GemControlPick::Gems) {
            return Err(Error::Invalid("gem control gem selection"));
        }
        if session.targets.is_empty() { return Err(Error::Missing("select at least one gem")); }
        if session.targets.len() == 1
            && let Some(owner) = self.document().history.owner(session.targets[0])
            && let Some(recipe) = self.document().history.recipes.get(&owner)
            && recipe.command == lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND
            && let Some(lamynus_core::request::Value::Text(text)) = recipe.parameters.get("control") {
            let control: lamynus_core::gem_placement::GemControlRecipe = serde_json::from_str(text)
                .map_err(|_| Error::Invalid("gem control recipe"))?;
            session.control_culet = control.culet;
            session.control_north = control.north;
            session.control_axis = control.axis;
        }
        session.control_pick = None;
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_control_cancel_pick(&mut self) -> Result<()> {
        let session = self.gem_edits.as_mut().ok_or(Error::Missing("gem control session"))?;
        if session.tool != GemEditsTool::Control || session.control_pick.is_none() || session.targets.is_empty() {
            return Err(Error::Invalid("gem control selection"));
        }
        session.control_pick = None;
        Ok(())
    }

    pub fn gem_control_pick_object(&mut self, id: ObjectId) -> Result<()> {
        let session = self.gem_edits.clone().ok_or(Error::Missing("gem control session"))?;
        match session.control_pick.ok_or(Error::Invalid("gem control selection"))? {
            GemControlPick::Gems => {
                let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem control target"))?;
                if editable_gem(entity).is_none() { return Err(Error::Invalid("select an editable gem")); }
                ensure_gem_control_target(self, id)?;
                self.ensure_layer_writable(entity.attributes.layer)?;
                let mut updated = session;
                if let Some(index) = updated.targets.iter().position(|target| *target == id) { updated.targets.remove(index); }
                else { updated.targets.push(id); }
                updated.control_frames.clear();
                updated.control_prongs.clear();
                updated.control_setting_gems.clear();
                updated.control_prong_geometry.clear();
                updated.control_prong_sources.clear();
                updated.control_guides.clear();
                updated.control_pave_sources.clear();
                updated.control_culet = None;
                updated.control_north = None;
                updated.edit = GemEdit::default();
                updated.label = None;
                updated.plans.clear();
                updated.attribute_previews.clear();
                updated.style_sources.clear();
                self.gem_edits = Some(updated);
                Ok(())
            }
            pick => {
                let guide = GemControlGuide { object: id, mode: lamynus_core::gem_placement::GemControlDirection::Toward, away: false };
                let (culet, north) = if pick == GemControlPick::Culet { (Some(guide), session.control_north) }
                    else { (session.control_culet, Some(guide)) };
                self.gem_control_set_guides(culet, north, session.control_axis)
            }
        }
    }

    /// Dispatch one edit/report command. A command that needs parameters opens first and asks
    /// for them; a report opens with its rows already computed.
    pub fn dispatch_gem_edits(&mut self, feature: &str) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let feature = command_name(feature).unwrap_or(feature);
        let tool = match feature {
            CONTROL => GemEditsTool::Control,
            MATCH => GemEditsTool::Match,
            SAVE_STYLE => GemEditsTool::SaveStyle,
            LOAD_STYLE => GemEditsTool::LoadStyle,
            UPDATE => GemEditsTool::Update,
            MAP => GemEditsTool::Map,
            REPORTER => GemEditsTool::Reporter,
            HISTORY => GemEditsTool::History,
            super::gem_placement::LINKS => GemEditsTool::Links,
            _ => return Err(Error::Unsupported("gem edit command")),
        };
        let mut session = open(self, tool)?;
        if !(tool == GemEditsTool::SaveStyle && session.targets.is_empty()) && matches!(
            tool,
            GemEditsTool::Match
                | GemEditsTool::SaveStyle
                | GemEditsTool::Update
                | GemEditsTool::Map
                | GemEditsTool::Reporter
                | GemEditsTool::History
                | GemEditsTool::Links
        ) {
            recompute(self, &mut session)?;
        }
        self.events.emit(
            crate::command_events::EventKind::Started,
            tool.command(),
            tool.title(),
            None,
        );
        if tool == GemEditsTool::Links {
            self.events.emit(crate::command_events::EventKind::Progress, tool.command(), &session.lines.join("\n"), None);
        }
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_match_needs_pick(&self) -> bool {
        self.gem_edits.as_ref().is_some_and(|s| s.tool == GemEditsTool::Match && s.match_stage != GemMatchStage::Styles)
    }

    /// Matrix's style commands also accept the source/target after the command opens.
    pub fn gem_style_needs_pick(&self) -> bool {
        self.gem_edits.as_ref().is_some_and(|s|
            matches!(s.tool, GemEditsTool::SaveStyle | GemEditsTool::LoadStyle) && (s.targets.is_empty() || s.style_pick_more))
    }

    pub fn gem_style_request_more_targets(&mut self) -> Result<()> {
        let session = self.gem_edits.as_mut().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::LoadStyle { return Err(Error::Invalid("gem style target selection")); }
        session.style_pick_more = true;
        clear_style_target_preview(session);
        Ok(())
    }

    pub fn gem_style_finish_targets(&mut self) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::LoadStyle || !session.style_pick_more { return Err(Error::Invalid("gem style target selection")); }
        if session.targets.is_empty() { return Err(Error::Missing("select a gem")); }
        session.style_pick_more = false;
        let no_initial_store = session.builtin_setting_style.is_none() && !session.style_path_selected && session.style_name.is_none()
            && !session.style_path.try_exists().map_err(|error| Error::Io(error.to_string()))?;
        if no_initial_store { session.status = Some("Choose a style file or a Lamynus preset".to_owned()); }
        else {
            match recompute(self, &mut session) {
                Err(Error::Missing("gem style name")) => session.status = Some("Style not found in the selected file".to_owned()),
                result => result?,
            }
        }
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_style_pick_gem(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if !self.gem_style_needs_pick() { return Err(Error::Invalid("gem style picking")); }
        let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem style selection"))?;
        if editable_gem(entity).is_none() { return Err(Error::Invalid("gem style needs an editable gem")); }
        self.ensure_layer_writable(entity.attributes.layer)?;
        if session.style_pick_more && session.targets.contains(&id) {
            session.targets.retain(|target| *target != id);
        } else {
            if session.targets.len() as u64 >= self.coordinator.limits().max_outputs { return Err(Error::Budget("gem style targets")); }
            session.targets.push(id);
        }
        if session.tool == GemEditsTool::SaveStyle {
            let record = gem_record(entity).ok_or(Error::Stale("gem style source"))?;
            session.setting_choices = linked_setting_styles(self, record.gem_id)?;
            if let Some(style) = session.setting_choices.iter().find(|style| save_setting_supported(style)) {
                session.selected_settings.insert(style.key());
            }
        }
        let no_initial_store = session.tool == GemEditsTool::LoadStyle
            && session.builtin_setting_style.is_none() && !session.style_path_selected && session.style_name.is_none()
            && !session.style_path.try_exists().map_err(|error| Error::Io(error.to_string()))?;
        if session.style_pick_more {
            clear_style_target_preview(&mut session);
            session.status = Some(format!("{} gem(s) selected · finish selection to preview", session.targets.len()));
        } else if session.targets.is_empty() {
            session.plans.clear();
            session.setting_plans.clear();
            session.attribute_previews.clear();
            session.status = Some("Select at least one gem".to_owned());
        } else if no_initial_store {
            session.status = Some("Choose a style file or a Lamynus preset".to_owned());
        } else {
            match recompute(self, &mut session) {
                Err(Error::Missing("gem style name")) if session.tool == GemEditsTool::LoadStyle => {
                    session.status = Some("Style not found in the selected file".to_owned());
                }
                result => result?,
            }
        }
        self.select_objects(&session.targets)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_match_finish_targets(&mut self) -> Result<()> {
        let session = self.gem_edits.as_mut().ok_or(Error::Missing("gem match session"))?;
        if session.tool != GemEditsTool::Match || session.match_stage != GemMatchStage::Targets { return Err(Error::Invalid("gem match target selection")); }
        if session.targets.is_empty() { return Err(Error::Missing("select at least one target gem")); }
        session.match_stage = GemMatchStage::Source;
        Ok(())
    }

    pub fn gem_match_pick_gem(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem match session"))?;
        if session.tool != GemEditsTool::Match || session.match_stage == GemMatchStage::Styles { return Err(Error::Invalid("gem match picking")); }
        let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem match selection"))?;
        let record = editable_gem(entity).ok_or(Error::Invalid("gem match needs an editable gem"))?;
        self.ensure_layer_writable(entity.attributes.layer)?;
        if let Some(index) = session.targets.iter().position(|target| *target == id) {
            if session.match_stage == GemMatchStage::Targets {
                session.targets.remove(index);
                self.gem_edits = Some(session);
                return Ok(());
            }
            return Err(Error::Invalid("gem match source and targets must differ"));
        }
        if session.targets.len() as u64 >= self.coordinator.limits().max_outputs { return Err(Error::Budget("gem match selection")); }
        session.targets.push(id);
        if session.match_stage == GemMatchStage::Source {
            session.match_stage = GemMatchStage::Styles;
            session.setting_choices = linked_setting_styles(self, record.gem_id)?;
            session.selected_settings = session.setting_choices.iter().filter(|style| style.supported()).map(GemSettingReference::key).collect();
            recompute(self, &mut session)?;
        }
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Resolve CMD/F6 spellings through the same host-owned edit services as the menu.
    pub(super) fn dispatch_shared_gem_edits(&mut self, input: &str) -> Option<Result<()>> {
        let text = input.trim().trim_start_matches('_');
        if let Some(feature) = command_name(text) {
            return Some(self.dispatch_gem_edits(feature));
        }
        let (command, tail) = text.split_once(char::is_whitespace)?;
        let feature = command_name(command)?;
        Some((|| {
            // Quotes retain spaces in paths and labels. Reject malformed input
            // before opening or mutating a command session.
            let mut tokens = Vec::new();
            let mut token = String::new();
            let mut quoted = false;
            for ch in tail.chars() {
                if ch == '"' { quoted = !quoted; }
                else if ch.is_whitespace() && !quoted {
                    if !token.is_empty() { tokens.push(std::mem::take(&mut token)); }
                } else { token.push(ch); }
            }
            if quoted { return Err(Error::Invalid("unterminated gem edit macro quote")); }
            if !token.is_empty() { tokens.push(token); }
            let mut options = Vec::new();
            let count = tokens.len();
            for (index, token) in tokens.into_iter().enumerate() {
                let token = token.trim_start_matches('_');
                if ["enter", "apply", "cancel", "esc", "exit"].iter().any(|word| token.eq_ignore_ascii_case(word)) {
                    if index + 1 != count { return Err(Error::Invalid("gem edit macro command must be last")); }
                    options.push(token.to_owned());
                    continue;
                }
                let (key, value) = token.split_once('=')
                    .ok_or(Error::Invalid("gem edit macro option"))?;
                if key.is_empty() || value.is_empty() { return Err(Error::Invalid("gem edit macro option")); }
                let value = if ["file", "name", "label"].iter().any(|field| key.eq_ignore_ascii_case(field)) {
                    value
                } else { value.trim_start_matches('_') };
                options.push(format!("{key}={value}"));
            }
            self.dispatch_gem_edits(feature)?;
            for option in options {
                if let Err(error) = self.gem_edits_text(&option).unwrap_or(Err(Error::Invalid("gem edit macro option"))) {
                    self.gem_edits_cancel();
                    return Err(error);
                }
            }
            Ok(())
        })())
    }

    /// Inspect a selected converted or Matrix style path without lossy path-to-command conversion.
    pub fn gem_inspect_matrix_style(&mut self, path: PathBuf) -> Result<()> {
        if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mss") || extension.eq_ignore_ascii_case("lamstyle") || extension.eq_ignore_ascii_case("json")) {
            return Err(Error::Invalid("style file extension"));
        }
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::LoadStyle { return Err(Error::Invalid("gem style session")); }
        session.style_path = path;
        session.style_path_selected = true;
        session.builtin_setting_style = None;
        let mut style_input = None;
        if session.style_path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("lamstyle") || ext.eq_ignore_ascii_case("json")) {
            let limits = self.coordinator.limits();
            let bytes = lamynus_archive::read_bounded_file(&session.style_path, limits)?;
            let converted = !session.style_path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                && lamynus_exchange::lamynus_style::is_converted_style(&bytes, limits)?;
            if !converted {
                let store = GemStyleStore::from_json(std::str::from_utf8(&bytes).map_err(|_| Error::Invalid("gem style utf-8"))?)?;
                session.style_choices = store.styles.clone();
                if session.style_name.as_ref().is_none_or(|name| store.get(name).is_none()) {
                    session.style_name = None;
                    session.plans.clear();
                    session.attribute_previews.clear();
                    session.style_sources.clear();
                    session.setting_plans.clear();
                    session.setting_seat_edits.clear();
                    session.setting_sources.clear();
                    session.matrix_bezel_preview = None;
                    session.matrix_style_inspection = None;
                    session.status = Some("Choose a style name".to_owned());
                    self.gem_edits = Some(session);
                    return Ok(());
                }
            }
            style_input = Some((bytes, converted));
        }
        recompute_with_style_input(self, &mut session, style_input.as_ref().map(|(bytes, converted)| (bytes.as_slice(), *converted)))?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Export the inspected local Matrix archive into a new provenance-marked Lamynus file.
    pub fn gem_convert_matrix_style(&self, destination: &std::path::Path) -> Result<()> {
        use sha2::{Digest, Sha256};
        use std::io::Write;
        let session = self.gem_edits.as_ref().filter(|session| session.tool == GemEditsTool::LoadStyle)
            .ok_or(Error::Missing("gem style session"))?;
        if !session.style_path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mss"))
            || !destination.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lamstyle")) {
            return Err(Error::Invalid("style conversion extensions"));
        }
        let inspection = session.matrix_style_inspection.as_ref().ok_or(Error::Missing("inspected Matrix style"))?;
        let limits = self.coordinator.limits();
        let bytes = lamynus_archive::read_bounded_file(&session.style_path, limits)?;
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if digest != inspection.source_sha256 { return Err(Error::Stale("Matrix style changed; inspect again")); }
        let output = lamynus_exchange::lamynus_style::convert_matrix_style(&bytes, limits)?;
        let target = if destination.is_absolute() { destination.to_path_buf() } else {
            std::env::current_dir().map_err(|error| Error::Io(error.to_string()))?.join(destination)
        };
        let parent = target.parent().ok_or(Error::Invalid("style destination directory"))?;
        struct Staging(Option<std::path::PathBuf>);
        impl Drop for Staging { fn drop(&mut self) { if let Some(path) = &self.0 { let _ = std::fs::remove_file(path); } } }
        let staging_path = parent.join(format!(".lamynus-style-{}.tmp", uuid::Uuid::new_v4()));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&staging_path)
            .map_err(|error| Error::Io(error.to_string()))?;
        let mut staging = Staging(Some(staging_path));
        file.write_all(&output).and_then(|_| file.sync_all()).map_err(|error| Error::Io(error.to_string()))?;
        drop(file);
        let cancel = lamynus_core::transaction::Cancellation::default();
        let verified = lamynus_native_owner::VerifiedFile::open(staging.0.as_ref().unwrap(), limits.max_bytes, &cancel)
            .map_err(|error| Error::Io(format!("converted style staging: {error:?}")))?;
        verified.publish_new(&target, &cancel).map_err(|error| Error::Io(format!("converted style publication: {error:?}")))?;
        staging.0 = None;
        Ok(())
    }

    /// Choose a named style from the selected Lamynus store and stage its preview.
    pub fn gem_load_select_style(&mut self, name: &str) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::LoadStyle || !session.style_choices.iter().any(|style| style.name == name) {
            return Err(Error::Invalid("gem style choice"));
        }
        session.style_name = Some(name.to_owned());
        session.builtin_setting_style = None;
        if session.style_pick_more {
            clear_style_target_preview(&mut session);
            session.status = Some("Finish selecting gems to preview the style".to_owned());
        } else {
            recompute(self, &mut session)?;
        }
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Set a native save-dialog path without converting it through a command string.
    pub fn gem_save_choose_path(&mut self, path: PathBuf) -> Result<()> {
        if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lamstyle")) {
            return Err(Error::Invalid("style file extension"));
        }
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::SaveStyle || session.targets.is_empty() {
            return Err(Error::Invalid("gem style session"));
        }
        session.style_path = path;
        recompute(self, &mut session)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Toggle one source feature and regenerate the live setting preview.
    pub fn gem_match_select_style(&mut self, key: &str, selected: bool) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem match session"))?;
        if session.tool != GemEditsTool::Match { return Err(Error::Invalid("gem match session")); }
        let choice = session.setting_choices.iter().find(|style| style.key() == key).ok_or(Error::Missing("gem match style"))?;
        if !choice.supported() { return Err(Error::Unsupported("matching this setting type is not implemented")); }
        if selected { session.selected_settings.insert(key.to_owned()); } else { session.selected_settings.remove(key); }
        session.match_attributes_only = false;
        recompute(self, &mut session)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Choose one linked Lamynus setting to save, or select gem attributes instead.
    pub fn gem_save_select_style(&mut self, key: Option<&str>) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::SaveStyle { return Err(Error::Invalid("gem style session")); }
        session.selected_settings.clear();
        if let Some(key) = key {
            let choice = session.setting_choices.iter().find(|style| style.key() == key)
                .ok_or(Error::Missing("setting style"))?;
            if !save_setting_supported(choice) { return Err(Error::Unsupported("saving this setting style")); }
            session.selected_settings.insert(key.to_owned());
        }
        recompute(self, &mut session)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Stage an Lamynus-authored gem or setting preset without creating a file.
    pub fn gem_load_builtin_setting(&mut self, name: &str) -> Result<()> {
        let mut session = self.gem_edits.clone().ok_or(Error::Missing("gem style session"))?;
        if session.tool != GemEditsTool::LoadStyle { return Err(Error::Invalid("gem style session")); }
        static BEZEL: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
        static SCALLOP: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
        static HEAD: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
        static PRONG: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
        static OVAL: std::sync::OnceLock<Result<GemStyleStore>> = std::sync::OnceLock::new();
        let gems = builtin_gem_attribute_store()?;
        let store = if gems.get(name).is_some() { gems } else { match name {
            "Lamynus Round Bezel" => embedded_style_store(&BEZEL, include_str!("../../../../Resources/styles/bezel-round.lamstyle"))?,
            "Lamynus Round Scallop" => embedded_style_store(&SCALLOP, include_str!("../../../../Resources/styles/scallop-round.lamstyle"))?,
            "Lamynus Round Head" => embedded_style_store(&HEAD, include_str!("../../../../Resources/styles/head-round.lamstyle"))?,
            "Lamynus Round Prong" => embedded_style_store(&PRONG, include_str!("../../../../Resources/styles/prong-round.lamstyle"))?,
            "Lamynus Oval Bezel" | "Lamynus Oval Scallop" | "Lamynus Oval Head" =>
                embedded_style_store(&OVAL, include_str!("../../../../Resources/styles/oval-settings.lamstyle"))?,
            _ => return Err(Error::Missing("built-in setting style")),
        }};
        let style = store.get(name).cloned().ok_or(Error::Missing("built-in setting style"))?;
        session.style_name = Some(style.name.clone());
        session.builtin_setting_style = Some(style);
        if session.style_pick_more {
            clear_style_target_preview(&mut session);
            session.status = Some("Finish selecting gems to preview the style".to_owned());
        } else {
            recompute(self, &mut session)?;
        }
        self.gem_edits = Some(session);
        Ok(())
    }

    pub fn gem_load_builtin_bezel(&mut self) -> Result<()> { self.gem_load_builtin_setting("Lamynus Round Bezel") }

    /// Cancel the open tool. Returns whether one was open.
    pub fn gem_edits_cancel(&mut self) -> bool {
        let Some(session) = self.gem_edits.take() else {
            return false;
        };
        #[cfg(feature = "occt-brep")]
        { self.finger_cut = None; }
        self.events.emit(
            crate::command_events::EventKind::Finished,
            session.tool.command(),
            "gem edit canceled",
            Some(crate::command_events::EventOutcome::Cancelled),
        );
        true
    }

    /// Command-line / Enter handling for an open edit/report tool.
    pub fn gem_edits_text(&mut self, text: &str) -> Option<Result<()>> {
        self.gem_edits.as_ref()?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty() || lower == "apply" || lower == "enter" {
            if let Some(pick) = self.gem_edits.as_ref().and_then(|s| s.control_pick) {
                return Some(if pick == GemControlPick::Gems { self.gem_control_finish_gems() }
                    else { Err(Error::Missing("select the gem control guide")) });
            }
            if self.gem_edits.as_ref().is_some_and(|session| session.style_pick_more) {
                return Some(self.gem_style_finish_targets());
            }
            if self.gem_style_needs_pick() { return Some(Err(Error::Missing("select a gem"))); }
            if self.gem_match_needs_pick() {
                return Some(match self.gem_edits.as_ref().map(|s| s.match_stage) {
                    Some(GemMatchStage::Targets) => self.gem_match_finish_targets(),
                    _ => Err(Error::Missing("select the source gem")),
                });
            }
            return Some(self.gem_edits_apply());
        }
        if lower == "cancel" || lower == "esc" || lower == "exit" {
            self.gem_edits_cancel();
            return Some(Ok(()));
        }
        Some(self.gem_edits_option(trimmed))
    }

    pub fn gem_edits_prompt(&self) -> Option<String> {
        self.gem_edits.as_ref().map(prompt)
    }

    fn gem_edits_option(&mut self, text: &str) -> Result<()> {
        let mut session = self
            .gem_edits
            .clone()
            .ok_or(Error::Missing("gem edit session"))?;
        option(self, &mut session, text)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Apply the open tool. A document edit commits ONE transaction; a style save writes the
    /// store atomically; a report just closes. A refusal keeps the session open.
    pub fn gem_edits_apply(&mut self) -> Result<()> {
        #[cfg(feature = "occt-brep")]
        if self.finger_cut.is_some() {
            if let Err(error) = self.apply_finger_cut_preview() {
                if self.finger_cut.is_none() && let Some(session) = self.gem_edits.as_mut() {
                    session.status = Some("Finger-cut preview is no longer available; recalculate it".to_owned());
                }
                return Err(error);
            }
            let session = self.gem_edits.take().ok_or(Error::Missing("gem edit session"))?;
            self.finish_gem_command(session.tool.command());
            self.events.emit(crate::command_events::EventKind::Finished, session.tool.command(),
                "finger cut style applied", None);
            return Ok(());
        }
        if self.gem_edits.as_ref().is_some_and(|session| session.matrix_bezel_preview.as_ref().is_some_and(|params| params.boolean)) {
            return Err(Error::Missing("calculate finger-cut preview before Apply"));
        }
        let session = self
            .gem_edits
            .clone()
            .ok_or(Error::Missing("gem edit session"))?;
        if session.style_pick_more { return Err(Error::Missing("finish selecting style targets")); }
        match apply(self, &session) {
            Ok(()) => {
                self.gem_edits = None;
                if !self.finish_gem_command(session.tool.command()) {
                    return Ok(());
                }
                let outcome = if session.tool == GemEditsTool::Update && session.update_scanned {
                    format!("Gem Update: {} rebuilt, {} unchanged, {} skipped",
                        session.preview_count(), session.targets.len() - session.preview_count(), session.update_skipped)
                } else {
                    "gem edit applied".to_owned()
                };
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    session.tool.command(),
                    outcome.as_str(),
                    None,
                );
                Ok(())
            }
            Err(error) => {
                self.gem_edits = Some(session);
                Err(error)
            }
        }
    }

    /// The open session, for the panel and the tests.
    pub fn gem_edits_session(&self) -> Option<&GemEditsSession> {
        self.gem_edits.as_ref()
    }

    /// The report rows or the style-store status of the open tool.
    pub fn gem_edits_report_text(&self) -> Option<String> {
        self.gem_edits.as_ref().map(GemEditsSession::report_text)
    }

    /// The planned stone changes of the open tool.
    pub fn gem_edits_plans(&self) -> Vec<GemEditPlan> {
        self.gem_edits
            .as_ref()
            .map(|session| session.plans.clone())
            .unwrap_or_default()
    }

    /// The numbered rows of an open Gem Map, for the viewport overlay and the key window.
    pub fn gem_map_rows(&self) -> Vec<GemMapEntry> {
        self.gem_edits
            .as_ref()
            .filter(|session| session.tool == GemEditsTool::Map)
            .map(|session| session.map_rows.clone())
            .unwrap_or_default()
    }

    /// The typed count/weight report of an open Gem Reporter.
    pub fn gem_report_data(&self) -> Option<GemReport> {
        self.gem_edits
            .as_ref()
            .filter(|session| session.tool == GemEditsTool::Reporter)
            .and_then(|session| session.report.clone())
    }

    /// Select the document roots represented by one current report row.
    pub fn gem_report_select_row(&mut self, index: usize) -> Result<()> {
        let session = self.gem_edits.as_ref().filter(|session| session.tool == GemEditsTool::Reporter)
            .ok_or(Error::Missing("gem reporter"))?;
        if !session.report_is_current(self.document()) { return Err(Error::Stale("gem report; update first")); }
        let ids = session.report_members.get(index).ok_or(Error::Invalid("gem report row"))?.clone();
        self.select_objects(&ids)
    }

    /// Save the current report without closing its panel.
    pub fn gem_report_export(&mut self, path: PathBuf) -> Result<()> {
        if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("txt")) {
            return Err(Error::Invalid("gem report requires a .txt path"));
        }
        let mut session = self.gem_edits.clone().filter(|session| session.tool == GemEditsTool::Reporter)
            .ok_or(Error::Missing("gem reporter"))?;
        session.file = Some(path);
        apply(self, &session)
    }

    /// Recalculate the original report scope after document edits.
    pub fn gem_report_refresh(&mut self) -> Result<()> {
        self.refresh_gem_report(GemEditsTool::Reporter)
    }

    /// Recalculate the original map scope after document edits.
    pub fn gem_map_refresh(&mut self) -> Result<()> {
        self.refresh_gem_report(GemEditsTool::Map)
    }

    /// Create a numbered Gem Map page without adding objects to model space.
    pub fn gem_map_create_layout(&mut self) -> Result<usize> {
        self.create_gem_map_page(true, 1.0).map(|(_, count)| count)
    }

    pub(crate) fn create_gem_map_page(&mut self, white_paper: bool, aspect: f32) -> Result<(lamynus_core::identity::ResourceId, usize)> {
        use lamynus_core::resource::{Resource, ResourceKind};
        let session = self.gem_edits.as_ref().filter(|s| s.tool == GemEditsTool::Map)
            .ok_or(Error::Missing("gem map session"))?;
        let doc = self.document();
        if !session.report_is_current(doc) { return Err(Error::Stale("gem map; update first")); }
        let count = session.map_rows.len();
        if count == 0 { return Err(Error::Missing("no gems in map")); }
        let page = doc.resources.values().filter_map(GemMapLayout::page_number).max()
            .unwrap_or(0).checked_add(1).ok_or(Error::Overflow("gem map page number"))?;
        let snapshot = GemMapLayout {
            rows: session.map_rows.clone(), estimated_carats: session.map_estimated_carats.clone(),
            outlines: session.map_outlines.clone(),
            white_paper, aspect,
        };
        let bytes = serde_json::to_vec(&snapshot).map_err(|_| Error::Invalid("gem map layout data"))?;
        let resource = Resource::from_bytes(&format!("{GEM_MAP_LAYOUT_PREFIX}{page}"),
            ResourceKind::OpaqueBinary, &bytes, self.coordinator.limits())?;
        let id = resource.id;
        self.commit_gem("Create Gem Map Layout", vec![Mutation::ResourceInsert {
            document: doc.id, expected_revision: doc.revision, resource,
        }])?;
        // Only a paper-space page was added. The live report still describes the model.
        let revision = self.document().revision;
        if let Some(session) = &mut self.gem_edits { session.report_revision = Some(revision); }
        Ok((id, count))
    }

    fn refresh_gem_report(&mut self, tool: GemEditsTool) -> Result<()> {
        let mut session = self.gem_edits.clone().filter(|session| session.tool == tool)
            .ok_or(Error::Missing("gem report or map"))?;
        if session.report_all {
            let mut targets = Vec::new();
            for entity in self.document().entities.values() {
                if !report_gem_sources(self, entity)?.is_empty() { targets.push(entity.id); }
            }
            session.targets = targets;
        } else {
            session.targets.retain(|id| self.document().entities.contains_key(id));
        }
        session.report_revision = None;
        recompute(self, &mut session)?;
        self.gem_edits = Some(session);
        Ok(())
    }

    /// Change selected gemstones in one Undo step, overriding a unique instance locally.
    pub fn gem_report_set_material(&mut self, material: &str) -> Result<()> {
        let session = self.gem_edits.as_ref().filter(|session| session.tool == GemEditsTool::Reporter)
            .ok_or(Error::Missing("gem reporter"))?;
        if !session.report_is_current(self.document()) { return Err(Error::Stale("gem report; update first")); }
        let material = material.trim().to_ascii_lowercase();
        if lamynus_core::gem_edits::material_density(&material).is_none() { return Err(Error::Invalid("gem material")); }
        let selection = self.selected_ordered();
        if selection.is_empty() { return Err(Error::Missing("select gems for material")); }
        let mut mutations = Vec::new();
        for id in selection {
            if !session.targets.contains(&id) { return Err(Error::Invalid("selected object is outside the report")); }
            let entity = self.document().entities.get(&id).ok_or(Error::Stale("gem report selection"))?;
            let mut record = if matches!(entity.geometry, Geometry::Instance(_)) {
                let mut sources = report_gem_sources(self, entity)?;
                if sources.len() != 1 { return Err(Error::Unsupported("material requires one gem per selected instance")); }
                let mut record = sources.pop().expect("one source").0;
                record.gem_id = GemId(id);
                record
            } else {
                editable_gem(entity).ok_or(Error::Unsupported("material requires editable gems"))?
            };
            self.ensure_layer_writable(entity.attributes.layer)?;
            if record.material.eq_ignore_ascii_case(&material) { continue; }
            if self.document().history.recipes.values().any(|recipe|
                recipe.state != lamynus_core::history::EvaluationState::Detached && recipe.policy.update
                    && recipe.inputs.iter().any(|input| input.source.object == id)) {
                return Err(Error::Unsupported("material change has dependent History"));
            }
            record.material = material.clone();
            let mut extensions = entity.extensions.clone();
            extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            mutations.push(Mutation::Extensions { source: self.document().stamp(id)?, extensions });
        }
        if !mutations.is_empty() { self.commit_gem("Set Gem Material", mutations)?; }
        self.gem_report_refresh()
    }
}
