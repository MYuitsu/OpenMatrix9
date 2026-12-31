// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix Head Builder, Bezel Builder and Scallop Bezel commands (`LAMYNUS-L2-04-14`).
//!
//! The three Builder icons read the selected gem's `lamynus.gem` record and its girdle outline, and
//! commit through the host transaction so Undo restores the previous document. The commands are
//! staged: the icon builds a preview and publishes the clickable options; the user edits values
//! and presses Enter (commit) or Cancel (discard).
//!
//! This owner publishes only *head* settings. The prong/metal/bead family is `LAMYNUS-L2-04-15`;
//! both share the one gem record the gems owner publishes and never keep a second gem store.
use lamynus_core::{
    Error, Result,
    cutters::boolean::{BooleanMode, CutterCut, CutterKeep, apply as apply_boolean},
    gem::gem_record_in,
    geometry::{Geometry, Mesh, Transform},
    mesh_csg::CsgOptions,
    model::{
        CUTTER_CUT_EXTENSION_SLOT, CUTTER_EXTENSION_SLOT, Entity, Extension, SETTINGS_BEZEL_SLOT,
        SETTINGS_HEAD_SEAT_SLOT, SETTINGS_HEAD_SLOT, SETTINGS_SCALLOP_SLOT,
    },
    settings::{
        bezel::{
            BezelMode, BezelParams, BezelSetting, ScallopParams, ScallopSetting,
            build as build_bezel, build_scallop,
        },
        head::{
            GemGirdle, HeadEdit, HeadElement, HeadFeature, HeadField, HeadLevel, HeadMode,
            HeadParams, HeadSetting, HeadUpdate, Profile, ProfileKind, ProfileLibrary, SeatFrame,
            SeatParams, apply_edit as apply_head_edit, build as build_head, check as check_head,
            cut_seats, seat_frames, update as update_head,
        },
    },
    transaction::Mutation,
};

use super::measure::{MeasureUnit, Measurement};
use super::*;

/// `Setting > Head Builder` (`gvHeadBuilder`).
pub const HEAD_BUILDER: &str = "BuilderHead";
/// `Setting > Bezel Builder` (`gvBezelBuilder`).
pub const BEZEL_BUILDER: &str = "BuilderBezel";
/// `Setting > Scallop Bezel` (`gvBezelCutter`).
pub const BEZEL_CUTTER: &str = "BuilderBezelCutter";

const PAYLOAD_VERSION: u32 = 1;

/// One head/bezel command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadTool {
    HeadBuilder,
    BezelBuilder,
    BezelCutter,
}

impl HeadTool {
    pub const ALL: [(&'static str, HeadTool); 3] = [
        (HEAD_BUILDER, HeadTool::HeadBuilder),
        (BEZEL_BUILDER, HeadTool::BezelBuilder),
        (BEZEL_CUTTER, HeadTool::BezelCutter),
    ];

    pub fn feature(self) -> &'static str {
        match self {
            Self::HeadBuilder => HEAD_BUILDER,
            Self::BezelBuilder => BEZEL_BUILDER,
            Self::BezelCutter => BEZEL_CUTTER,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HeadBuilder => "Head Builder",
            Self::BezelBuilder => "Bezel Builder",
            Self::BezelCutter => "Scallop Bezel",
        }
    }

    pub fn from_feature(feature: &str) -> Option<Self> {
        if feature == "LAMYNUS-CUTTER-007" {
            return Some(Self::BezelCutter);
        }
        Self::ALL
            .into_iter()
            .find(|(id, _)| *id == feature)
            .map(|(_, tool)| tool)
    }
}

/// Whether this module owns the feature id.
pub fn handles_command(feature: &str) -> bool {
    HeadTool::from_feature(feature).is_some()
}

/// Typed command aliases that reach the same owner.
pub fn from_alias(text: &str) -> Option<&'static str> {
    let wanted = text.trim().trim_start_matches('_').to_ascii_lowercase();
    let wanted = match wanted.as_str() {
        "headbuilder" | "head builder" | "heads" | "gvheadbuilder" => HEAD_BUILDER,
        "bezelbuilder" | "bezel builder" | "bezel" | "gvbezelbuilder" | "gvbezel" => BEZEL_BUILDER,
        "builderbezelcutter"
        | "scallopbezel"
        | "scallop bezel"
        | "bezelcutter"
        | "bezel cutter"
        | "gvbezeltcutter"
        | "gvbezelcutter"
        | "lamynus-cutter-007" => BEZEL_CUTTER,
        _ => return None,
    };
    Some(wanted)
}

/// The payload every committed head body carries: the gem dependency and the typed builder state.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HeadPayload {
    pub version: u32,
    pub feature_id: String,
    pub gem_id: String,
    pub params: HeadParams,
    /// The level the head was last edited at, for the next edit session.
    pub level: HeadLevel,
    /// Seats cut into the stone when the head committed (0 = no seat cut).
    #[serde(default)]
    pub seat_count: u8,
    /// Stone volume the seat cut removed, mm³.
    #[serde(default)]
    pub seat_cut_removed_mm3: f64,
    /// Full seat parameters for replay; older documents may not contain them.
    #[serde(default)]
    pub seat_params: Option<SeatParams>,
}

impl HeadPayload {
    pub fn new(feature_id: &str, gem_id: &str, params: &HeadParams, level: HeadLevel) -> Self {
        Self {
            version: PAYLOAD_VERSION,
            feature_id: feature_id.to_owned(),
            gem_id: gem_id.to_owned(),
            params: params.clone(),
            level,
            seat_count: 0,
            seat_cut_removed_mm3: 0.0,
            seat_params: None,
        }
    }

    pub fn extension(&self) -> Result<Extension> {
        let payload = serde_json::to_string(self).map_err(|_| Error::Invalid("head payload"))?;
        Extension::new(self.version, payload)
    }

    pub fn from_extension(extension: &Extension) -> Option<Self> {
        let payload: Self = serde_json::from_str(&extension.payload).ok()?;
        (payload.version == PAYLOAD_VERSION).then_some(payload)
    }
}

/// The payload every committed bezel body carries.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BezelPayload {
    pub version: u32,
    pub feature_id: String,
    pub gem_id: String,
    pub params: BezelParams,
}

impl BezelPayload {
    pub fn new(feature_id: &str, gem_id: &str, params: &BezelParams) -> Self {
        Self {
            version: PAYLOAD_VERSION,
            feature_id: feature_id.to_owned(),
            gem_id: gem_id.to_owned(),
            params: params.clone(),
        }
    }

    pub fn extension(&self) -> Result<Extension> {
        let payload = serde_json::to_string(self).map_err(|_| Error::Invalid("bezel payload"))?;
        Extension::new(self.version, payload)
    }

    pub fn from_extension(extension: &Extension) -> Option<Self> {
        let payload: Self = serde_json::from_str(&extension.payload).ok()?;
        (payload.version == PAYLOAD_VERSION).then_some(payload)
    }
}

/// The payload every committed scallop cutter carries.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScallopPayload {
    pub version: u32,
    pub feature_id: String,
    pub gem_id: String,
    pub params: ScallopParams,
}

impl ScallopPayload {
    pub fn new(feature_id: &str, gem_id: &str, params: &ScallopParams) -> Self {
        Self {
            version: PAYLOAD_VERSION,
            feature_id: feature_id.to_owned(),
            gem_id: gem_id.to_owned(),
            params: params.clone(),
        }
    }

    pub fn extension(&self) -> Result<Extension> {
        let payload = serde_json::to_string(self).map_err(|_| Error::Invalid("scallop payload"))?;
        Extension::new(self.version, payload)
    }

    pub fn from_extension(extension: &Extension) -> Option<Self> {
        let payload: Self = serde_json::from_str(&extension.payload).ok()?;
        (payload.version == PAYLOAD_VERSION).then_some(payload)
    }
}

/// What a started head/bezel command is waiting to commit.
// The Head variant carries the full staged setting; boxing it would churn every match arm.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum HeadDraft {
    Head {
        girdle: GemGirdle,
        /// The gem body the seat cut is applied to on commit.
        gem_object: lamynus_core::identity::ObjectId,
        feature: HeadFeature,
        setting: HeadSetting,
        seats: Vec<SeatFrame>,
        seat_params: SeatParams,
        level: HeadLevel,
        element: Option<HeadElement>,
    },
    Bezel {
        girdle: GemGirdle,
        params: BezelParams,
        bezel: BezelSetting,
    },
    Scallop {
        girdle: Option<GemGirdle>,
        params: ScallopParams,
        scallop: Option<ScallopSetting>,
        boolean: BooleanMode,
        keep: CutterKeep,
        target: Option<lamynus_core::identity::ObjectId>,
        target_mesh: Option<Mesh>,
        target_placement: Transform,
        cut: Option<CutterCut>,
        pick_gem: bool,
        pick_surface: bool,
    },
}

/// A staged head/bezel command.
#[derive(Debug, Clone)]
pub struct HeadPending {
    pub tool: HeadTool,
    pub draft: HeadDraft,
    pub message: String,
}

impl HeadPending {
    pub fn prompt(&self) -> &'static str {
        match self.tool {
            HeadTool::HeadBuilder => {
                "Mode=, Prongs=, Profile=, Rails=, Height=, Drop=, Level=, or Enter"
            }
            HeadTool::BezelBuilder => {
                "Mode=, Profile=, Height=, Top=, Base=, Angle=, Seat=, Boolean=, or Enter"
            }
            HeadTool::BezelCutter => {
                "Profile=, Count=, Position=, Angle=, Offset=, Depth=, Dims=, Boolean=, Preserve=, or Enter"
            }
        }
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
        .ok_or(Error::Invalid("head numeric option"))
}

fn count(text: &str, key: &str) -> Result<Option<u8>> {
    let Some(value) = key_value(text, key) else {
        return Ok(None);
    };
    value
        .parse::<u8>()
        .ok()
        .map(Some)
        .ok_or(Error::Invalid("head count option"))
}

fn yes_no_value(text: &str, key: &str) -> Result<Option<bool>> {
    let Some(value) = key_value(text, key) else {
        return Ok(None);
    };
    match value.to_ascii_lowercase().as_str() {
        "yes" | "true" | "on" => Ok(Some(true)),
        "no" | "false" | "off" => Ok(Some(false)),
        _ => Err(Error::Invalid("head yes/no option")),
    }
}

/// Parse a `Bezier:x,y;x,y;...` profile option into a sampled section. Any other value is a
/// profile name and returns `None`, so the caller can fall back to the library.
fn bezier_section(value: &str) -> Result<Option<Vec<(f64, f64)>>> {
    let Some((head, tail)) = value.split_once(':') else {
        return Ok(None);
    };
    if !head.trim().eq_ignore_ascii_case("bezier") {
        return Ok(None);
    }
    let mut control = Vec::new();
    for pair in tail.split(';') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let (x, y) = pair
            .split_once(',')
            .ok_or(Error::Missing("profile bezier point"))?;
        let x: f64 = x
            .trim()
            .parse()
            .map_err(|_| Error::Missing("profile bezier point"))?;
        let y: f64 = y
            .trim()
            .parse()
            .map_err(|_| Error::Missing("profile bezier point"))?;
        control.push((x, y));
    }
    Ok(Some(Profile::from_bezier("Bezier", &control, 64)?.points))
}

/// Resolve a name against the session's user profiles first, then the caller falls back to the
/// built-in library.
fn user_profile(profiles: &[Profile], name: &str) -> Option<Vec<(f64, f64)>> {
    profiles
        .iter()
        .find(|profile| profile.name.eq_ignore_ascii_case(name.trim()))
        .map(|profile| profile.points.clone())
}

/// Save the pending section under a name in the session's editable profile library.
fn save_profile(
    profiles: &mut Vec<Profile>,
    name: &str,
    section: Option<Vec<(f64, f64)>>,
    kind: Option<Vec<(f64, f64)>>,
) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Missing("profile name"));
    }
    let points = section.or(kind).ok_or(Error::Missing("profile section"))?;
    let profile = Profile::from_section(name, &points)?;
    profiles.retain(|saved| !saved.name.eq_ignore_ascii_case(name));
    profiles.push(profile);
    Ok(())
}

impl Controller {
    pub fn head_pending(&self) -> Option<&HeadPending> {
        self.head_pending.as_ref()
    }

    pub fn head_pending_mut(&mut self) -> Option<&mut HeadPending> {
        self.head_pending.as_mut()
    }

    pub fn bezel_cutter_active(&self) -> bool {
        self.head_pending
            .as_ref()
            .is_some_and(|p| p.tool == HeadTool::BezelCutter)
    }

    pub fn bezel_cutter_cancel(&mut self) -> bool {
        if self.bezel_cutter_active() {
            self.head_pending = None;
            true
        } else {
            false
        }
    }

    pub fn bezel_cutter_needs_pick(&self) -> bool {
        matches!(
            self.head_pending.as_ref().map(|p| &p.draft),
            Some(HeadDraft::Scallop {
                pick_gem: true,
                ..
            }) | Some(HeadDraft::Scallop {
                pick_surface: true,
                ..
            })
        )
    }

    /// Resolve gem girdle + optional bezel/metal boolean target from selection for Bezel Cutter.
    fn scallop_inputs_from_selection(
        &self,
    ) -> Result<(
        Option<GemGirdle>,
        Option<(lamynus_core::identity::ObjectId, Mesh, Transform)>,
    )> {
        let mut gem = None;
        let mut target = None;
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            if gem.is_none()
                && let Some(record) = gem_record_in(self.document(), id)
            {
                let mut girdle = GemGirdle::from_spec(&record.spec, &entity.placement)?;
                girdle.gem_id = format!("gem:{}", record.gem_id.object());
                girdle.validate()?;
                gem = Some(girdle);
                continue;
            }
            if target.is_none()
                && let Geometry::Mesh(mesh) = &entity.geometry
                && entity.extension(CUTTER_EXTENSION_SLOT).is_none()
                && entity.extension(SETTINGS_SCALLOP_SLOT).is_none()
            {
                if gem.is_none()
                    && let Some(ext) = entity.extension(SETTINGS_BEZEL_SLOT)
                    && let Some(bezel_payload) = BezelPayload::from_extension(ext)
                {
                    gem = self.find_gem_by_label_id(&bezel_payload.gem_id);
                }
                target = Some((id, mesh.clone(), entity.placement));
            }
        }
        Ok((gem, target))
    }

    fn find_gem_by_label_id(&self, gem_id: &str) -> Option<GemGirdle> {
        for (&id, entity) in &self.document().entities {
            let Some(record) = gem_record_in(self.document(), id) else {
                continue;
            };
            let formatted = format!("gem:{}", record.gem_id.object());
            if formatted == gem_id || record.asset == gem_id || entity.label == gem_id {
                let mut girdle = GemGirdle::from_spec(&record.spec, &entity.placement).ok()?;
                girdle.gem_id = formatted;
                girdle.validate().ok()?;
                return Some(girdle);
            }
        }
        None
    }

    /// The session's editable profile library: the Bezier profiles saved with `ProfileSave=`.
    pub fn head_profile_names(&self) -> Vec<String> {
        self.head_profiles
            .iter()
            .map(|profile| profile.name.clone())
            .collect()
    }

    /// The gem the head builder must be built on: exactly one selected gem record.
    fn head_gem_from_selection(&self) -> Result<(GemGirdle, lamynus_core::identity::ObjectId)> {
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            let Some(record) = gem_record_in(self.document(), id) else {
                continue;
            };
            let mut girdle = GemGirdle::from_spec(&record.spec, &entity.placement)?;
            girdle.gem_id = format!("gem:{}", record.gem_id.object());
            let girdle = {
                girdle.validate()?;
                girdle
            };
            return Ok((girdle, id));
        }
        Err(Error::Missing("head gem selection"))
    }

    pub fn dispatch_head_tool(&mut self, feature: &str) -> Result<()> {
        let tool = HeadTool::from_feature(feature).ok_or(Error::Unsupported("head command"))?;
        if self.head_pending.is_some() || self.settings_pending.is_some() || self.is_running() {
            return Err(Error::Busy);
        }
        let sequence = self.head_sequence.wrapping_add(1);
        let draft = match tool {
            HeadTool::HeadBuilder => {
                let (girdle, gem_object) = self.head_gem_from_selection()?;
                let mut params = HeadParams::basket(4);
                // Builder defaults follow the stone: the head base must stay above the culet and
                // the rails must hang outside the pavilion cone.
                params.head_drop_mm = (girdle.pavilion_depth_mm * 0.35).clamp(0.05, 0.9);
                params.rail_drop_mm =
                    (params.head_drop_mm + 0.5).min(girdle.pavilion_depth_mm * 0.9);
                let feature = HeadFeature::new(
                    format!("{HEAD_BUILDER}-{sequence:04}"),
                    girdle.gem_id.clone(),
                    params,
                );
                let setting = build_head(&girdle, &feature.params)?;
                let seat_params = SeatParams {
                    count: feature.params.prongs,
                    ..SeatParams::default()
                };
                let seats = seat_frames(&girdle, &seat_params)?;
                HeadDraft::Head {
                    girdle,
                    gem_object,
                    feature,
                    setting,
                    seats,
                    seat_params,
                    level: HeadLevel::Overall,
                    element: None,
                }
            }
            HeadTool::BezelBuilder => {
                let (girdle, _) = self.head_gem_from_selection()?;
                let params = BezelParams::default();
                let bezel = build_bezel(&girdle, &params)?;
                HeadDraft::Bezel {
                    girdle,
                    params,
                    bezel,
                }
            }
            HeadTool::BezelCutter => {
                let (girdle, target_info) = self.scallop_inputs_from_selection()?;
                if girdle.is_none() && !self.selection.is_empty() {
                    return Err(Error::Missing("head gem selection"));
                }
                let params = ScallopParams::default();
                let scallop = match &girdle {
                    Some(g) => Some(build_scallop(g, &params)?),
                    None => None,
                };
                let (target, target_mesh, target_placement) = match target_info {
                    Some((id, mesh, placement)) => (Some(id), Some(mesh), placement),
                    None => (None, None, Transform::identity()),
                };
                HeadDraft::Scallop {
                    pick_gem: girdle.is_none(),
                    girdle,
                    params,
                    scallop,
                    boolean: BooleanMode::Off,
                    keep: CutterKeep::Preserve,
                    target,
                    target_mesh,
                    target_placement,
                    cut: None,
                    pick_surface: false,
                }
            }
        };
        let mut staged = HeadPending {
            tool,
            draft,
            message: String::new(),
        };
        staged.message = head_message(&staged);
        let message = staged.message.clone();
        self.head_pending = Some(staged);
        self.report_measurement(Measurement::with_text(
            tool.feature(),
            0.0,
            MeasureUnit::Count,
            message,
        ));
        Ok(())
    }

    /// The clickable option row of a staged head/bezel command.
    pub fn head_option_tokens(&self) -> Vec<(&'static str, &'static str)> {
        let Some(pending) = &self.head_pending else {
            return Vec::new();
        };
        match (pending.tool, &pending.draft) {
            (HeadTool::HeadBuilder, HeadDraft::Head { level, .. }) => match level {
                HeadLevel::Overall => vec![
                    ("Mode=", "Mode="),
                    ("Prongs=", "Prongs="),
                    ("Profile=", "Profile="),
                    ("ProfileSave=", "ProfileSave="),
                    ("Rails=", "Rails="),
                    ("Height=", "Height="),
                    ("Drop=", "Drop="),
                    ("Size=", "Size="),
                    ("HeadAngleX=", "HeadAngleX="),
                    ("TopAngle=", "TopAngle="),
                    ("Nudge=", "Nudge="),
                    ("Dome=", "Dome="),
                    ("Shear=", "Shear="),
                    ("SeatDepth=", "SeatDepth="),
                    ("Level=", "Level="),
                    ("Reset", ""),
                    ("Enter", ""),
                    ("Cancel", ""),
                ],
                HeadLevel::Individual => vec![
                    ("Level=", "Level="),
                    ("Prong=", "Prong="),
                    ("Rail=", "Rail="),
                    ("Size=", "Size="),
                    ("ProngX=", "ProngX="),
                    ("ProngY=", "ProngY="),
                    ("RailDrop=", "RailDrop="),
                    ("RailSize=", "RailSize="),
                    ("RailY=", "RailY="),
                    ("Enter", ""),
                    ("Cancel", ""),
                ],
                HeadLevel::Grouped | HeadLevel::Ends => vec![
                    ("Level=", "Level="),
                    ("Size=", "Size="),
                    ("ProngX=", "ProngX="),
                    ("ProngY=", "ProngY="),
                    ("RailDrop=", "RailDrop="),
                    ("RailSize=", "RailSize="),
                    ("RailY=", "RailY="),
                    ("RailOffset=", "RailOffset="),
                    ("Enter", ""),
                    ("Cancel", ""),
                ],
            },
            (HeadTool::BezelBuilder, _) => vec![
                ("Mode=", "Mode="),
                ("Profile=", "Profile="),
                ("ProfileSave=", "ProfileSave="),
                ("Height=", "Height="),
                ("Top=", "Top="),
                ("Base=", "Base="),
                ("Dome=", "Dome="),
                ("Angle=", "Angle="),
                ("SeatAngle=", "SeatAngle="),
                ("SeatDepth=", "SeatDepth="),
                ("SeatLength=", "SeatLength="),
                ("Placement=", "Placement="),
                ("Scale=", "Scale="),
                ("ChamferX=", "ChamferX="),
                ("ChamferZ=", "ChamferZ="),
                ("Shear=", "Shear="),
                ("Boolean=", "Boolean="),
                ("Reset", ""),
                ("Enter", ""),
                ("Cancel", ""),
            ],
            (HeadTool::BezelCutter, _) => vec![
                ("Profile=", "Profile="),
                ("ProfileSave=", "ProfileSave="),
                ("Count=", "Count="),
                ("Position=", "Position="),
                ("Angle=", "Angle="),
                ("Offset=", "Offset="),
                ("Depth=", "Depth="),
                ("Dims=", "Dims="),
                ("Boolean=", "Boolean="),
                ("Preserve=", "Preserve="),
                ("Reset", ""),
                ("Enter", ""),
                ("Cancel", ""),
            ],
            _ => vec![("Enter", ""), ("Cancel", "")],
        }
    }

    pub fn submit_head_text(&mut self, text: &str) -> Option<Result<()>> {
        self.head_pending.as_ref()?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == "cancel" || lower == "esc" {
            self.head_pending = None;
            return Some(Ok(()));
        }
        if lower == "enter" || trimmed.is_empty() {
            return Some(self.commit_head_pending());
        }
        let result = self.apply_head_option(trimmed);
        Some(result.map(|()| {
            if let Some(pending) = &self.head_pending {
                self.report_measurement(Measurement::with_text(
                    pending.tool.feature(),
                    0.0,
                    MeasureUnit::Count,
                    pending.message.clone(),
                ));
            }
        }))
    }

    fn apply_head_option(&mut self, text: &str) -> Result<()> {
        let original = self
            .head_pending
            .take()
            .ok_or(Error::Missing("head settings session"))?;
        let mut pending = original.clone();
        match self.apply_option_to_head(&mut pending, text) {
            Ok(()) => {
                pending.message = head_message(&pending);
                self.head_pending = Some(pending);
                Ok(())
            }
            Err(error) => {
                // A refused value keeps the command and its last valid preview alive.
                self.head_pending = Some(original);
                Err(error)
            }
        }
    }

    fn apply_option_to_head(&mut self, pending: &mut HeadPending, text: &str) -> Result<()> {
        match &mut pending.draft {
            HeadDraft::Head {
                girdle,
                gem_object: _,
                feature,
                setting,
                seats,
                seat_params,
                level,
                element,
            } => {
                if text.trim().eq_ignore_ascii_case("reset") {
                    feature.params = HeadParams::default();
                    *seat_params = SeatParams::default();
                    *level = HeadLevel::Overall;
                    *element = None;
                    setting_apply(feature, girdle, setting)?;
                    *seats = seat_frames(girdle, seat_params)?;
                    return Ok(());
                }
                if let Some(value) = key_value(text, "mode") {
                    feature.params.mode = match value.to_ascii_lowercase().as_str() {
                        "basket" | "prong" | "prongs" => HeadMode::Basket,
                        "halfbezel" | "half bezel" | "half-bezel" | "bezel" => HeadMode::HalfBezel,
                        _ => return Err(Error::Invalid("head mode option")),
                    };
                }
                if let Some(value) = count(text, "prongs")? {
                    feature.params.prongs = value;
                }
                if let Some(value) = key_value(text, "profile") {
                    match bezier_section(value)? {
                        Some(points) => {
                            feature.params.prong_profile = "Bezier".to_string();
                            feature.params.profile_section = Some(points);
                        }
                        None => {
                            feature.params.prong_profile = value.to_owned();
                            feature.params.profile_section =
                                user_profile(&self.head_profiles, value);
                        }
                    }
                }
                if let Some(value) = key_value(text, "profilesave") {
                    let fallback =
                        ProfileLibrary::find(ProfileKind::Prong, &feature.params.prong_profile)
                            .ok()
                            .map(|profile| profile.points);
                    save_profile(
                        &mut self.head_profiles,
                        value,
                        feature.params.profile_section.clone(),
                        fallback,
                    )?;
                }
                if let Some(value) = number(text, "seatdepth")? {
                    seat_params.depth_mm = value;
                }
                if let Some(value) = key_value(text, "railprofile") {
                    feature.params.rail_profile = value.to_owned();
                }
                if let Some(value) = count(text, "rails")? {
                    feature.params.rail_count = value;
                }
                if let Some(value) = number(text, "headanglex")?.or(number(text, "headangle")?) {
                    feature.params.head_angle_x_deg = value;
                }
                if let Some(value) = number(text, "topangle")? {
                    feature.params.top_angle_deg = value;
                }
                if let Some(value) = number(text, "prongnudge")?.or(number(text, "nudge")?) {
                    feature.params.prong_nudge = if value > 0.5 && value <= 50.0 {
                        value / 100.0
                    } else {
                        value
                    };
                }
                if let Some(raw_dome) = key_value(text, "dome") {
                    if let Ok(Some(flag)) = yes_no_value(text, "dome") {
                        feature.params.dome = flag;
                        feature.params.dome_ratio = None;
                    } else if let Ok(v) = raw_dome.parse::<f64>()
                        && v.is_finite()
                    {
                        let ratio = if v > 1.0 && v <= 100.0 { v / 100.0 } else { v };
                        feature.params.dome_ratio = Some(ratio);
                        feature.params.dome = ratio > 0.0;
                    } else {
                        return Err(Error::Invalid("head prong dome"));
                    }
                }
                if let Some(value) = yes_no_value(text, "shearrails")?.or(yes_no_value(text, "shear")?) {
                    feature.params.shear_rails = value;
                }
                if let Some(value) = number(text, "prongx")? {
                    feature.params.prong_x_size_mm = Some(value);
                }
                if let Some(value) = number(text, "prongy")? {
                    feature.params.prong_y_size_mm = Some(value);
                }
                if let Some(value) = number(text, "raily")? {
                    feature.params.rail_y_size_mm = Some(value);
                }
                if let Some(value) = number(text, "span")? {
                    feature.params.half_bezel.span_deg = value;
                }
                if let Some(value) = number(text, "position")? {
                    feature.params.half_bezel.position_deg = value;
                }
                if let Some(value) = number(text, "thickness")? {
                    feature.params.half_bezel.thickness_mm = value;
                }
                if let Some(value) = number(text, "bezelheight")? {
                    feature.params.half_bezel.height_mm = value;
                }
                if let Some(value) = number(text, "seatangle")? {
                    feature.params.half_bezel.seat_angle_deg = value;
                    seat_params.seat_angle_deg = value;
                }
                if let Some(value) = count(text, "seats")? {
                    seat_params.count = value;
                }
                if let Some(value) = count(text, "level")? {
                    *level = HeadLevel::from_number(value)?;
                    if *level != HeadLevel::Individual {
                        *element = None;
                    }
                    return Ok(());
                }
                if let Some(value) = count(text, "prong")? {
                    if value == 0 || value as usize > setting.prongs.len() {
                        return Err(Error::Invalid("head prong index"));
                    }
                    *element = Some(HeadElement::Prong(value as usize - 1));
                    return Ok(());
                }
                if let Some(value) = count(text, "prongbase")? {
                    if value == 0 || value as usize > setting.prongs.len() {
                        return Err(Error::Invalid("head prong index"));
                    }
                    *element=Some(HeadElement::ProngBase(usize::from(value)-1));
                    return Ok(());
                }
                if let Some(value) = count(text, "rail")? {
                    if value == 0 || value as usize > setting.rails.len() {
                        return Err(Error::Invalid("head rail index"));
                    }
                    *element = Some(HeadElement::Rail(value as usize - 1));
                    return Ok(());
                }
                let mut edited = false;
                for key in ["selectedrailx","selectedraily","selectedrailoffset","selectedraildrop"] {
                    let Some(v)=number(text,key)? else {continue};
                    let Some(HeadElement::Rail(index))=*element else {return Err(Error::Invalid("select a rail"));};
                    if key!="selectedrailoffset" && v<0. {return Err(Error::Invalid("rail dimension"));}
                    for i in 0..setting.rails.len() {
                        if *level!=HeadLevel::Grouped && i!=index {continue;}
                        let d=feature.params.rail_dims.entry(i).or_default();
                        match key {
                            "selectedrailx"=>d.x_mm=Some(v),
                            "selectedraily"=>d.y_mm=Some(v),
                            "selectedrailoffset"=>d.offset_mm=Some(v),
                            _=>d.drop_mm=Some(v+if *level==HeadLevel::Grouped {(i as f64-index as f64)*feature.params.rail_step_mm} else {0.}),
                        }
                    }
                }
                for key in ["endx","endy","endnudge","endangle"] {
                    let Some(value)=number(text,key)? else {continue};
                    let (index,top)=match *element {
                        Some(HeadElement::Prong(i))=>(i,1),
                        Some(HeadElement::ProngBase(i))=>(i,0),
                        None=>(0,1),
                        _=>return Err(Error::Invalid("pick a prong end")),
                    };
                    for i in 0..setting.prongs.len() {
                        if *level==HeadLevel::Individual && i!=index {continue;}
                        let end=&mut feature.params.prong_ends.entry(i).or_default()[top];
                        match key {
                            "endx"=>end.x_mm=Some(value),
                            "endy"=>end.y_mm=Some(value),
                            "endnudge"=>end.radial_mm=value,
                            _=>end.angle_deg=value,
                        }
                    }
                }
                for (key, field) in [
                    ("height", HeadField::HeightAboveGirdle),
                    ("headdrop", HeadField::HeadDrop),
                    ("drop", HeadField::HeadDrop),
                    ("size", HeadField::ProngSize),
                    ("prongangle", HeadField::ProngAngle),
                    ("raildrop", HeadField::RailDrop),
                    ("railsize", HeadField::RailSize),
                    ("railx", HeadField::RailSize),
                    ("railoffset", HeadField::RailOffset),
                ] {
                    if let Some(value) = number(text, &key.to_ascii_lowercase())? {
                        let edit = HeadEdit {
                            level: *level,
                            element: *element,
                            field,
                            value,
                        };
                        apply_head_edit(setting, girdle, &mut feature.params, &edit)?;
                        edited = true;
                    }
                }
                if !edited {
                    // A structural option changed every prong/rail, so rebuild the whole preview.
                    setting_apply(feature, girdle, setting)?;
                }
                *seats = seat_frames(girdle, seat_params)?;
                Ok(())
            }
            HeadDraft::Bezel {
                girdle,
                params,
                bezel,
            } => {
                if text.trim().eq_ignore_ascii_case("reset") {
                    *params = BezelParams::mode(params.mode);
                    *bezel = build_bezel(girdle, params)?;
                    return Ok(());
                }
                if let Some(value) = key_value(text, "mode") {
                    params.mode = BezelMode::from_tag(value)?;
                }
                if let Some(value) = key_value(text, "profile") {
                    match bezier_section(value)? {
                        Some(points) => {
                            params.edge_profile = "Bezier".to_string();
                            params.section_points = Some(points);
                        }
                        None => {
                            params.edge_profile = value.to_owned();
                            params.section_points = user_profile(&self.head_profiles, value);
                        }
                    }
                }
                if let Some(value) = key_value(text, "profilesave") {
                    let fallback = ProfileLibrary::find(ProfileKind::Edge, &params.edge_profile)
                        .ok()
                        .map(|profile| profile.points);
                    save_profile(
                        &mut self.head_profiles,
                        value,
                        params.section_points.clone(),
                        fallback,
                    )?;
                }
                if let Some(value) = number(text, "height")? {
                    params.height_mm = value;
                }
                if let Some(value) = number(text, "top")? {
                    params.top_mm = value;
                }
                if let Some(value) = number(text, "base")? {
                    params.base_mm = value;
                }
                if let Some(value) = number(text, "dome")? {
                    params.dome_mm = value;
                }
                if let Some(value) = number(text, "angle")? {
                    params.angle_deg = value;
                }
                if let Some(value) = number(text, "seatangle")?.or(number(text, "seat")?) {
                    params.seat_angle_deg = value;
                }
                if let Some(value) = number(text, "seatdepth")? {
                    params.seat_depth_mm = value;
                }
                if let Some(value) = number(text, "seatlength")? {
                    params.seat_length_mm = value;
                }
                if let Some(value) = number(text, "placement")? {
                    params.placement_mm = value;
                }
                if let Some(value) = number(text, "scale")? {
                    params.scale = value;
                }
                if let Some(value) = number(text, "chamferx")? {
                    params.chamfer_x_mm = value;
                }
                if let Some(value) = number(text, "chamferz")? {
                    params.chamfer_z_mm = value;
                }
                if let Some(value) = yes_no_value(text, "shear")? {
                    params.shear_rails = value;
                }
                if let Some(value) = yes_no_value(text, "boolean")? {
                    params.boolean = value;
                }
                *bezel = build_bezel(girdle, params)?;
                Ok(())
            }
            HeadDraft::Scallop {
                girdle,
                params,
                scallop,
                boolean,
                keep,
                target,
                target_mesh,
                target_placement,
                cut,
                pick_gem,
                pick_surface,
            } => {
                let lower = text.trim().to_ascii_lowercase();
                if lower == "reset" {
                    *params = ScallopParams::default();
                    *boolean = BooleanMode::Off;
                    *keep = CutterKeep::Preserve;
                    *cut = None;
                    if let Some(g) = girdle {
                        *scallop = Some(build_scallop(g, params)?);
                    }
                    return Ok(());
                }
                if lower == "surface" {
                    *pick_surface = true;
                    return Ok(());
                }
                if let Some(value) = key_value(text, "profile") {
                    match bezier_section(value)? {
                        Some(points) => {
                            params.profile = "Bezier".to_string();
                            params.section_points = Some(points);
                        }
                        None => {
                            params.profile = value.to_owned();
                            params.section_points = user_profile(&self.head_profiles, value);
                        }
                    }
                }
                if let Some(value) = key_value(text, "profilesave") {
                    let fallback = ProfileLibrary::find(ProfileKind::Edge, &params.profile)
                        .ok()
                        .map(|profile| profile.points);
                    save_profile(
                        &mut self.head_profiles,
                        value,
                        params.section_points.clone(),
                        fallback,
                    )?;
                }
                if let Some(value) = count(text, "count")? {
                    params.count = value;
                }
                if let Some(value) = number(text, "angle")? {
                    params.angle_deg = value;
                }
                if let Some(value) = number(text, "offset")? {
                    params.offset_mm = value;
                }
                if let Some(value) = number(text, "depth")? {
                    params.depth_mm = value;
                }
                if let Some(value) = key_value(text, "boolean") {
                    *boolean = BooleanMode::from_tag(value)?;
                    if boolean.cuts() && target.is_none() {
                        return Err(Error::Missing("cutter boolean surface"));
                    }
                }
                if let Some(value) = key_value(text, "preserve") {
                    *keep = CutterKeep::from_tag(value)?;
                    if !keep.keeps() && !boolean.cuts() {
                        return Err(Error::Invalid("cutter preserve needs a boolean"));
                    }
                }
                // The dimensional Bezel Cutter Builder (`LAMYNUS-L3-04-16-004`): the Cutters
                // chapter's `gvBezelCutter` controls, carried by this shared owner.
                if let Some(value) = yes_no_value(text, "dims")? {
                    params.dims = if value {
                        Some(Default::default())
                    } else {
                        None
                    };
                }
                if let Some(value) = key_value(text, "position") {
                    let mut dims = params
                        .dims
                        .clone()
                        .ok_or(Error::Invalid("bezel cutter position needs Dims=on"))?;
                    dims.position = lamynus_core::cutters::bezel::CutterPosition::from_tag(value)?;
                    params.dims = Some(dims);
                }
                if params.dims.is_some() {
                    let mut dims = params.dims.clone().unwrap_or_default();
                    if let Some(value) = number(text, "height")? {
                        dims.height_mm = value;
                    }
                    if let Some(value) = number(text, "length")? {
                        dims.length_mm = value;
                    }
                    if let Some(value) = number(text, "scale2d")? {
                        dims.scale_2d_percent = value;
                    }
                    if let Some(value) = number(text, "cutterlength")? {
                        dims.cutter_length_mm = value;
                    }
                    if let Some(value) = number(text, "xinside")? {
                        dims.x_inside_mm = value;
                    }
                    if let Some(value) = number(text, "xoutside")? {
                        dims.x_outside_mm = value;
                    }
                    if let Some(value) = number(text, "yinside")? {
                        dims.y_inside_mm = value;
                    }
                    if let Some(value) = number(text, "youtside")? {
                        dims.y_outside_mm = value;
                    }
                    if let Some(value) = number(text, "cutterangle")? {
                        dims.cutter_angle_deg = value;
                    }
                    if let Some(value) = number(text, "xoffset")? {
                        dims.x_offset_mm = value;
                    }
                    if let Some(value) = number(text, "yoffset")? {
                        dims.y_offset_mm = value;
                    }
                    if let Some(value) = number(text, "zoffset")? {
                        dims.z_offset_mm = value;
                    }
                    if let Some(value) = count(text, "count")? {
                        dims.count = value;
                    }
                    dims.validate()?;
                    params.count = dims.count;
                    params.dims = Some(dims);
                }
                let Some(g) = girdle.as_ref() else {
                    *pick_gem = true;
                    return Err(Error::Missing("head gem selection"));
                };
                let built = build_scallop(g, params)?;
                *cut = if boolean.cuts() {
                    let mesh = target_mesh
                        .as_ref()
                        .ok_or(Error::Missing("cutter boolean surface"))?;
                    let inv = lamynus_core::cutters::invert_transform(target_placement)?;
                    let local_cutters: Vec<Mesh> = built
                        .cutters
                        .iter()
                        .map(|c| lamynus_core::cutters::place(c, &inv))
                        .collect::<Result<Vec<_>>>()?;
                    let mut res = apply_boolean(
                        mesh,
                        &local_cutters,
                        *boolean,
                        *keep,
                        CsgOptions::default(),
                    )?;
                    res.result = lamynus_core::cutters::place(&res.result, target_placement)?;
                    Some(res)
                } else {
                    None
                };
                *scallop = Some(built);
                Ok(())
            }
        }
    }

    fn commit_head_pending(&mut self) -> Result<()> {
        let pending = self
            .head_pending
            .take()
            .ok_or(Error::Missing("head settings session"))?;
        self.head_sequence = self.head_sequence.wrapping_add(1);
        let layer = self.document().current_layer;
        let mut mutations = Vec::new();
        let mut volumes: Vec<(String, f64)> = Vec::new();
        let mut cutters: Vec<String> = Vec::new();
        let mut cutter_volumes: Vec<(String, f64)> = Vec::new();
        match &pending.draft {
            HeadDraft::Head {
                girdle,
                gem_object,
                feature,
                setting,
                seat_params,
                level,
                ..
            } => {
                let validity = check_head(setting)?;
                if !validity.closed || !validity.positive_volume {
                    return Err(Error::Invalid("head solid validity"));
                }
                let mut payload = HeadPayload::new(
                    &feature.feature_id,
                    &feature.gem_id,
                    &feature.params,
                    *level,
                );
                payload.seat_params = Some(seat_params.clone());
                // The manual's head cuts the seats into the stone when the gem body is a mesh:
                // the gem body is replaced by the seated mesh in the same transaction, so Undo
                // restores the whole document. B-Rep gems keep their B-Rep source intact.
                let seat_source = match self.document().entities.get(gem_object) {
                    Some(entity) => match &entity.geometry {
                        Geometry::Mesh(mesh) => Some((mesh.clone(), entity.extensions.clone())),
                        Geometry::Brep(_) | Geometry::NativeBrep(_) => None,
                        _ => return Err(Error::Invalid("head gem body")),
                    },
                    None => return Err(Error::Missing("head gem body")),
                };
                if let Some((gem_mesh, gem_extensions)) = seat_source {
                    let seat_cut = cut_seats(&gem_mesh, girdle, seat_params)?;
                    if seat_cut.removed_mm3 > 1.0e-9 {
                        payload.seat_count = seat_cut.count() as u8;
                        payload.seat_cut_removed_mm3 = seat_cut.removed_mm3;
                        let source = self.document().stamp(*gem_object)?;
                        let mut extensions = gem_extensions;
                        extensions.insert(SETTINGS_HEAD_SEAT_SLOT.to_owned(), payload.extension()?);
                        mutations.push(Mutation::Geometry {
                            source,
                            geometry: Geometry::Mesh(seat_cut.seated.clone()),
                        });
                        mutations.push(Mutation::Extensions { source, extensions });
                    }
                }
                for prong in &setting.prongs {
                    let mut entity =
                        Entity::new("Prong", Geometry::Mesh(prong.mesh.clone()), layer);
                    entity
                        .extensions
                        .insert(SETTINGS_HEAD_SLOT.to_owned(), payload.extension()?);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                for rail in &setting.rails {
                    let mut entity =
                        Entity::new("Gallery Rail", Geometry::Mesh(rail.mesh.clone()), layer);
                    entity
                        .extensions
                        .insert(SETTINGS_HEAD_SLOT.to_owned(), payload.extension()?);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                if let Some(band) = &setting.half_bezel {
                    let mut entity =
                        Entity::new("Half Bezel", Geometry::Mesh(band.mesh.clone()), layer);
                    entity
                        .extensions
                        .insert(SETTINGS_HEAD_SLOT.to_owned(), payload.extension()?);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                volumes.push((feature.feature_id.clone(), setting.volume_mm3));
            }
            HeadDraft::Bezel {
                girdle,
                params,
                bezel,
            } => {
                let feature_id = format!("{BEZEL_BUILDER}-{:04}", self.head_sequence);
                let payload = BezelPayload::new(&feature_id, &girdle.gem_id, params);
                let (final_mesh, final_vol, rail_cut_applied) = if params.boolean
                    && let Some((cut_mesh, cut_vol)) =
                        self.subtract_document_finger_rail(girdle, params)
                {
                    (cut_mesh, cut_vol, true)
                } else {
                    (bezel.mesh.clone(), bezel.volume_mm3, false)
                };
                let mut entity = Entity::new("Bezel", Geometry::Mesh(final_mesh), layer);
                entity
                    .extensions
                    .insert(SETTINGS_BEZEL_SLOT.to_owned(), payload.extension()?);
                mutations.push(Mutation::Insert {
                    document: self.document,
                    entity,
                });
                if !rail_cut_applied && let Some(rail) = &bezel.finger_rail {
                    let mut entity =
                        Entity::new("Finger Rail", Geometry::Mesh(rail.clone()), layer);
                    entity
                        .extensions
                        .insert(SETTINGS_BEZEL_SLOT.to_owned(), payload.extension()?);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity,
                    });
                }
                volumes.push((feature_id, final_vol));
            }
            HeadDraft::Scallop {
                girdle,
                params,
                scallop,
                boolean,
                keep,
                target,
                cut,
                ..
            } => {
                let Some(girdle) = girdle.as_ref() else {
                    self.head_pending = Some(pending);
                    return Err(Error::Missing("head gem selection"));
                };
                let Some(scallop) = scallop.as_ref() else {
                    self.head_pending = Some(pending);
                    return Err(Error::Missing("head gem selection"));
                };
                let feature_id = format!("{BEZEL_CUTTER}-{:04}", self.head_sequence);
                let payload = ScallopPayload::new(&feature_id, &girdle.gem_id, params);
                let removed = cut.as_ref().map(|c| c.removed_mm3);
                if let Some(cut) = cut {
                    let target_id = target.ok_or(Error::Missing("cutter boolean surface"))?;
                    let entity = self
                        .document()
                        .entities
                        .get(&target_id)
                        .ok_or(Error::Stale("cutter boolean surface"))?;
                    let Geometry::Mesh(_) = entity.geometry else {
                        return Err(Error::Invalid("cutter boolean surface"));
                    };
                    let source = self.document().stamp(target_id)?;
                    let inv = lamynus_core::cutters::invert_transform(&entity.placement)?;
                    let local_result = lamynus_core::cutters::place(&cut.result, &inv)?;
                    let mut extensions = entity.extensions.clone();
                    let record = serde_json::json!({
                        "version": PAYLOAD_VERSION,
                        "kind": "bezel_cutter",
                        "seat": params.profile,
                        "removed_mm3": cut.removed_mm3,
                        "applied": cut.applied,
                        "preserve": keep.label(),
                    })
                    .to_string();
                    extensions.insert(
                        CUTTER_CUT_EXTENSION_SLOT.to_owned(),
                        Extension::new(PAYLOAD_VERSION, record)?,
                    );
                    mutations.push(Mutation::Geometry {
                        source,
                        geometry: Geometry::Mesh(local_result),
                    });
                    mutations.push(Mutation::Extensions { source, extensions });
                }
                if keep.keeps() || !boolean.cuts() {
                    let cutter_payload = crate::session::gem_cutters::CutterPayload {
                        version: PAYLOAD_VERSION,
                        kind: "bezel_cutter".to_owned(),
                        seat: params.profile.clone(),
                        gem_id: girdle.gem_id.clone(),
                        stones: 1,
                        volume_mm3: scallop.total_volume_mm3,
                        clearance_mm: 0.0,
                        boolean: boolean.label().to_owned(),
                        preserve: keep.label().to_owned(),
                        removed_mm3: removed,
                        params: serde_json::to_value(params).ok(),
                    };
                    for cutter in &scallop.cutters {
                        let mut entity =
                            Entity::new("Scallop Cutter", Geometry::Mesh(cutter.clone()), layer);
                        entity
                            .extensions
                            .insert(SETTINGS_SCALLOP_SLOT.to_owned(), payload.extension()?);
                        entity.extensions.insert(
                            CUTTER_EXTENSION_SLOT.to_owned(),
                            cutter_payload.to_extension()?,
                        );
                        mutations.push(Mutation::Insert {
                            document: self.document,
                            entity,
                        });
                    }
                }
                // A cutter removes metal; it never adds settings mass, but the removed volume is
                // recorded so the mass read-out can report the net metal.
                for (index, volume) in scallop.volumes_mm3.iter().enumerate() {
                    cutter_volumes.push((format!("{feature_id}:{:02}", index + 1), *volume));
                }
                cutters.push(feature_id);
            }
        }
        if mutations.is_empty() {
            return Err(Error::Invalid("head settings commit"));
        }
        self.commit_utility_mutations(pending.tool.label(), mutations)?;
        self.remember_feature(pending.tool.feature());
        for (id, volume) in volumes {
            self.settings_volumes.push((id, volume));
        }
        self.settings_cutters.extend(cutters);
        self.settings_cutter_volumes.extend(cutter_volumes);
        self.report_measurement(Measurement::with_text(
            pending.tool.feature(),
            0.0,
            MeasureUnit::Count,
            format!("{} committed", pending.message),
        ));
        Ok(())
    }

    pub fn bezel_cutter_recompute(&mut self) -> Result<()> {
        let Some(mut pending) = self.head_pending.clone() else {
            return Err(Error::Missing("head settings session"));
        };
        if let HeadDraft::Scallop {
            girdle,
            params,
            scallop,
            boolean,
            keep,
            target_mesh,
            target_placement,
            cut,
            ..
        } = &mut pending.draft
        {
            params.validate()?;
            if let Some(dims) = &params.dims {
                dims.validate()?;
                params.count = dims.count;
            }
            if let Some(g) = girdle.as_ref() {
                let built = build_scallop(g, params)?;
                *cut = if boolean.cuts() {
                    let mesh = target_mesh
                        .as_ref()
                        .ok_or(Error::Missing("cutter boolean surface"))?;
                    let inv = lamynus_core::cutters::invert_transform(target_placement)?;
                    let local_cutters: Vec<Mesh> = built
                        .cutters
                        .iter()
                        .map(|c| lamynus_core::cutters::place(c, &inv))
                        .collect::<Result<Vec<_>>>()?;
                    let mut res = apply_boolean(
                        mesh,
                        &local_cutters,
                        *boolean,
                        *keep,
                        CsgOptions::default(),
                    )?;
                    res.result = lamynus_core::cutters::place(&res.result, target_placement)?;
                    Some(res)
                } else {
                    None
                };
                *scallop = Some(built);
            }
        }
        pending.message = head_message(&pending);
        self.head_pending = Some(pending);
        Ok(())
    }

    pub fn bezel_cutter_commit(&mut self) -> Result<()> {
        self.commit_head_pending()
    }

    pub fn bezel_cutter_reset(&mut self) -> Result<()> {
        let Some(mut pending) = self.head_pending.clone() else {
            return Err(Error::Missing("head settings session"));
        };
        if let HeadDraft::Scallop {
            params,
            boolean,
            keep,
            cut,
            ..
        } = &mut pending.draft
        {
            *params = ScallopParams::default();
            *boolean = BooleanMode::Off;
            *keep = CutterKeep::Preserve;
            *cut = None;
        }
        self.head_pending = Some(pending);
        self.bezel_cutter_recompute()
    }

    pub fn bezel_cutter_pick_object(&mut self, id: lamynus_core::identity::ObjectId) -> Result<()> {
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Stale("bezel cutter pick"))?
            .clone();
        let Some(mut pending) = self.head_pending.clone() else {
            return Err(Error::Missing("head settings session"));
        };
        if let HeadDraft::Scallop {
            girdle,
            target,
            target_mesh,
            target_placement,
            boolean,
            pick_gem,
            pick_surface,
            ..
        } = &mut pending.draft
        {
            if *pick_gem {
                if let Some(record) = gem_record_in(self.document(), id) {
                    let mut g = GemGirdle::from_spec(&record.spec, &entity.placement)?;
                    g.gem_id = format!("gem:{}", record.gem_id.object());
                    g.validate()?;
                    *girdle = Some(g);
                    *pick_gem = false;
                } else if let Geometry::Mesh(mesh) = &entity.geometry
                    && let Some(ext) = entity.extension(SETTINGS_BEZEL_SLOT)
                    && let Some(bezel_payload) = BezelPayload::from_extension(ext)
                {
                    let g = self
                        .find_gem_by_label_id(&bezel_payload.gem_id)
                        .ok_or(Error::Missing("head gem selection"))?;
                    *girdle = Some(g);
                    *target = Some(id);
                    *target_mesh = Some(mesh.clone());
                    *target_placement = entity.placement;
                    *pick_gem = false;
                } else {
                    return Err(Error::Invalid("select a gem or bezel"));
                }
            } else if *pick_surface {
                let Geometry::Mesh(mesh) = &entity.geometry else {
                    return Err(Error::Invalid("select a bezel or metal mesh"));
                };
                if entity.extension(CUTTER_EXTENSION_SLOT).is_some()
                    || entity.extension(SETTINGS_SCALLOP_SLOT).is_some()
                {
                    return Err(Error::Invalid("cannot cut a cutter body"));
                }
                *target = Some(id);
                *target_mesh = Some(mesh.clone());
                *target_placement = entity.placement;
                *pick_surface = false;
                if !boolean.cuts() {
                    *boolean = BooleanMode::On;
                }
            } else {
                return Err(Error::Invalid("bezel cutter picker inactive"));
            }
        }
        self.head_pending = Some(pending);
        self.bezel_cutter_recompute()
    }

    pub fn bezel_cutter_load_selected_surface(&mut self) -> Result<()> {
        let mut found = None;
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            if gem_record_in(self.document(), id).is_some()
                || entity.extension(CUTTER_EXTENSION_SLOT).is_some()
                || entity.extension(SETTINGS_SCALLOP_SLOT).is_some()
            {
                continue;
            }
            if let Geometry::Mesh(mesh) = &entity.geometry {
                found = Some((id, mesh.clone(), entity.placement));
                break;
            }
        }
        let (id, mesh, placement) = found.ok_or(Error::Missing("select a bezel or metal body"))?;
        let Some(mut pending) = self.head_pending.clone() else {
            return Err(Error::Missing("head settings session"));
        };
        if let HeadDraft::Scallop {
            target,
            target_mesh,
            target_placement,
            boolean,
            pick_surface,
            ..
        } = &mut pending.draft
        {
            *target = Some(id);
            *target_mesh = Some(mesh);
            *target_placement = placement;
            *pick_surface = false;
            if !boolean.cuts() {
                *boolean = BooleanMode::On;
            }
        }
        self.head_pending = Some(pending);
        self.bezel_cutter_recompute()
    }
}

/// Rebuild the preview after a structural parameter change.
fn setting_apply(
    feature: &mut HeadFeature,
    girdle: &GemGirdle,
    setting: &mut HeadSetting,
) -> Result<()> {
    feature.params.validate()?;
    *setting = update_head(feature, girdle)?.0;
    Ok(())
}

fn head_message(pending: &HeadPending) -> String {
    match &pending.draft {
        HeadDraft::Head {
            feature,
            setting,
            seats,
            seat_params,
            level,
            ..
        } => {
            let ignored = if setting.prong_profile_ignored {
                " · prong profile ignored (half bezel)"
            } else {
                ""
            };
            let seat_note = if seat_params.depth_mm > 0.0 {
                format!(" · seats cut {:.2} mm deep", seat_params.depth_mm)
            } else {
                String::new()
            };
            format!(
                "{} · {} prongs · {} rails · {:.1} mm above girdle · {:.3} mm³ · {} seats · level {}{}{}",
                pending.tool.label(),
                setting.prongs.len(),
                setting.rails.len(),
                feature.params.height_above_girdle_mm,
                setting.volume_mm3,
                seats.len(),
                level.number(),
                ignored,
                seat_note
            )
        }
        HeadDraft::Bezel { params, bezel, .. } => format!(
            "{} · {} · {:.2} mm high · scale {:.2} · {:.3} mm³",
            pending.tool.label(),
            params.mode.label(),
            params.effective_height_mm(),
            params.scale,
            bezel.volume_mm3
        ),
        HeadDraft::Scallop { scallop, cut, .. } => match scallop {
            Some(scallop) => {
                let mut msg = format!(
                    "{} · {} cutters · {:.3} mm³ cutter volume",
                    pending.tool.label(),
                    scallop.count(),
                    scallop.total_volume_mm3
                );
                if let Some(cut) = cut {
                    msg.push_str(&format!(" · cut {:.3} mm³", cut.removed_mm3));
                }
                msg
            }
            None => format!("{}: select a gem or bezel in the viewport", pending.tool.label()),
        },
    }
}

/// The mass-report view of a committed head: its parameters and the gem it depends on.
pub fn head_feature_summary(payload: &HeadPayload) -> String {
    format!(
        "{} on {} ({} prongs)",
        payload.params.mode.label(),
        payload.gem_id,
        payload.params.prongs
    )
}

/// The typed update path a future edit session uses: same gem preserves ids, a new gem replaces.
pub fn updated_setting(
    payload: &HeadPayload,
    girdle: &GemGirdle,
) -> Result<(HeadSetting, HeadUpdate)> {
    let feature = HeadFeature::new(
        payload.feature_id.clone(),
        payload.gem_id.clone(),
        payload.params.clone(),
    );
    update_head(&feature, girdle)
}

impl Controller {
    fn subtract_document_finger_rail(
        &self,
        girdle: &GemGirdle,
        params: &BezelParams,
    ) -> Option<(Mesh, f64)> {
        let mut target_circle = None;
        for entity in self.document().entities.values() {
            let label = entity.label.to_ascii_lowercase();
            let is_rail = label.contains("ring rail")
                || label.contains("finger rail")
                || entity.extensions.keys().any(|k| k.contains("ring_rail"));
            if !is_rail {
                continue;
            }
            if let Geometry::Curve(lamynus_core::geometry::Curve::Circle {
                center,
                x,
                y,
                radius,
                ..
            }) = &entity.geometry
            {
                let c = entity.placement.point(*center).ok()?;
                let m = entity.placement.0;
                let vec_mul = |v: [f64; 3]| -> [f64; 3] {
                    [
                        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
                        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
                        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
                    ]
                };
                let xw = vec_mul(*x);
                let yw = vec_mul(*y);
                let axis = lamynus_core::settings::unit(lamynus_core::settings::cross(xw, yw)).ok()?;
                target_circle = Some((c, axis, *radius));
                break;
            }
        }
        let (center, axis, radius) = target_circle?;
        lamynus_core::settings::bezel::trim_to_finger_rail(girdle, params, center, axis, radius)
            .ok()
            .flatten()
    }
}

/// A mesh body of a committed head, used by tests and by the mass check.
pub fn body_mesh(mesh: &Mesh) -> Result<lamynus_core::settings::SolidReport> {
    lamynus_core::settings::inspect_solid(mesh)
}
