// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gem Cutter and Gem Cutter Library commands (`LAMYNUS-L2-04-16`, `LAMYNUS-L3-04-16-001/002/003/005/
//! 006/007`).
//!
//! `Cutters > Gem Cutters` (`gvAzureCutter`) and `Cutters > Gem Cutter Library` are one staged
//! builder each: the icon reads the selected stones, builds a preview, publishes the manual's
//! options, and commits on Enter through the host transaction. The Interactive Boolean preview
//! is the *target minus the cutters*; the cutter bodies are kept or removed by the Preserve
//! option. Cancel throws the whole draft away.
//!
//! The geometry is the M07 cutter service (`lamynus_core::cutters`); this module only stages,
//! validates the selection, and commits. It never writes a second gem store: the stones are the
//! one `lamynus.gem` record, and every committed cutter carries the `lamynus.cutter` extension the
//! display filter already reads.
use lamynus_core::{
    Error, Result,
    cutters::{
        EdgeShape,
        boolean::{BooleanMode, CutterCut, CutterKeep, apply as apply_boolean},
        gem::{
            BottomDirection, CutterMode, GemCutterParams, GemCutterPlan, build as build_gem_cutter,
        },
        library::{CutterPreset, LibraryCutter, LibraryParams, build as build_library_cutter},
    },
    gem::{GemSpec, gem_record_in},
    geometry::{Geometry, Mesh, Transform},
    mesh_csg::CsgOptions,
    model::{CUTTER_EXTENSION_SLOT, Entity},
    transaction::Mutation,
};

use super::measure::{MeasureUnit, Measurement};
use super::*;

/// `Cutters > Gem Cutters` (`gvAzureCutter`).
pub const GEM_CUTTER: &str = "BuilderGemCutter";
/// `Cutters > Gem Cutter Library` (`gvGemCutterLibrary`).
pub const GEM_CUTTER_LIBRARY: &str = "BuilderGemCutterLibrary";

/// Version of the `lamynus.cutter` payload this owner writes.
pub const CUTTER_PAYLOAD_VERSION: u32 = 1;
/// Extension slot carried by a cut target: which cutter cut it and how much was removed.
pub const CUTTER_CUT_SLOT: &str = lamynus_core::model::CUTTER_CUT_EXTENSION_SLOT;

/// The two M07 cutter commands of this owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum CutterTool {
    GemCutter,
    GemCutterLibrary,
}

impl CutterTool {
    pub const ALL: [(&'static str, CutterTool); 2] = [
        (GEM_CUTTER, CutterTool::GemCutter),
        (GEM_CUTTER_LIBRARY, CutterTool::GemCutterLibrary),
    ];

    pub fn feature(self) -> &'static str {
        match self {
            Self::GemCutter => GEM_CUTTER,
            Self::GemCutterLibrary => GEM_CUTTER_LIBRARY,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GemCutter => "Gem Cutter",
            Self::GemCutterLibrary => "Gem Cutter Library",
        }
    }

    pub fn transaction_label(self) -> &'static str {
        match self {
            Self::GemCutter => "GemCutter",
            Self::GemCutterLibrary => "GemCutterLibrary",
        }
    }

    pub fn from_feature(feature: &str) -> Option<Self> {
        if let Some((_, tool)) = Self::ALL.into_iter().find(|(id, _)| *id == feature) {
            return Some(tool);
        }
        match feature {
            "LAMYNUS-CUTTER-001" => Some(Self::GemCutter),
            "LAMYNUS-CUTTER-002" => Some(Self::GemCutterLibrary),
            _ => None,
        }
    }

    /// Typed command names that reach the same handler.
    pub fn command_name(text: &str) -> Option<&'static str> {
        let key = text.trim().trim_start_matches('_').to_ascii_lowercase();
        match key.as_str() {
            "buildergemcutter" | "azurecutter" | "azure cutter" | "gemcutter" | "gem cutter"
            | "gvazurecutter" | "gvazure" | "gemcutters" | "lamynus-cutter-001" => Some(GEM_CUTTER),
            "buildergemcutterlibrary" | "gemcutterlibrary" | "gem cutter library"
            | "cutterslibrary" | "gvgemcutterlibrary" | "cutterlibrary" | "lamynus-cutter-002" => {
                Some(GEM_CUTTER_LIBRARY)
            }
            _ => None,
        }
    }

    pub fn handles(feature: &str) -> bool {
        Self::from_feature(feature).is_some()
    }
}

/// One selected stone: its document identity, spec and placement.
#[derive(Debug, Clone, PartialEq)]
pub struct CutterStone {
    pub id: lamynus_core::identity::ObjectId,
    pub label: String,
    pub spec: GemSpec,
    pub placement: Transform,
}

/// The staged cutter builder.
#[derive(Debug, Clone)]
pub struct GemCutterSession {
    pub tool: CutterTool,
    pub stones: Vec<CutterStone>,
    /// Gem Cutter parameters (also the Gem mode of the library preview).
    pub params: GemCutterParams,
    /// Library preset controls.
    pub library: LibraryParams,
    pub boolean: BooleanMode,
    pub keep: CutterKeep,
    /// The metal body the Interactive Boolean cuts, when one is selected.
    pub target: Option<lamynus_core::identity::ObjectId>,
    pub target_mesh: Option<Mesh>,
    /// The target is a B-Rep solid (a Builder ring, a Solid menu body): the kernel cuts it on
    /// commit, exactly, instead of the mesh preview cut.
    pub target_brep: bool,
    pub target_placement: Transform,
    /// Built cutters, one plan per stone (Gem Cutter) or one cutter per stone (Library).
    pub gem_plans: Vec<GemCutterPlan>,
    pub library_cutters: Vec<LibraryCutter>,
    /// The target minus every cutter, when the Boolean is on.
    pub cut: Option<CutterCut>,
    /// Active viewport pick flags (pick gems or pick Boolean surface).
    pub pick_gems: bool,
    pub pick_surface: bool,
    /// Named quick-style label.
    pub style_name: String,
    pub message: String,
}

impl GemCutterSession {
    /// Open one builder for the current selection: the gems become the stones, and the first
    /// selected mesh body that is not a gem becomes the Boolean surface.
    pub fn open(controller: &Controller, tool: CutterTool) -> Result<Self> {
        let selection = controller.selected_ordered();
        let mut stones = Vec::new();
        let mut target = None;
        let mut target_mesh = None;
        let mut target_brep = false;
        let mut target_placement = Transform::identity();
        for id in &selection {
            let entity = controller
                .document()
                .entities
                .get(id)
                .ok_or(Error::Stale("cutter selection"))?;
            if let Some(record) = gem_record_in(controller.document(), *id) {
                // Bake the placement into the cutter so the committed body sits on the stone.
                stones.push(CutterStone {
                    id: *id,
                    label: record.asset.clone(),
                    spec: record.spec.clone(),
                    placement: entity.placement,
                });
                continue;
            }
            if target.is_none() {
                if let Geometry::Mesh(mesh) = &entity.geometry {
                    if entity.extension(CUTTER_EXTENSION_SLOT).is_none() {
                        target = Some(*id);
                        target_mesh = Some(mesh.clone());
                        target_placement = entity.placement;
                    }
                }
                #[cfg(feature = "occt-brep")]
                if matches!(entity.geometry, Geometry::Brep(_)) && entity.extension(CUTTER_EXTENSION_SLOT).is_none() {
                    target = Some(*id);
                    target_brep = true;
                }
            }
        }
        if stones.is_empty() && !selection.is_empty() {
            return Err(Error::Missing("cutter gems"));
        }
        let pick_gems = stones.is_empty();
        let params = if let Some(first) = stones.first() {
            GemCutterParams::for_gem(&first.spec)?
        } else {
            GemCutterParams::default()
        };
        let mut session = Self {
            tool,
            stones,
            params,
            library: LibraryParams::default(),
            boolean: BooleanMode::Off,
            keep: CutterKeep::Preserve,
            target,
            target_mesh,
            target_brep,
            target_placement,
            gem_plans: Vec::new(),
            library_cutters: Vec::new(),
            cut: None,
            pick_gems,
            pick_surface: false,
            style_name: "Default".to_owned(),
            message: String::new(),
        };
        if !pick_gems {
            session.recompute()?;
        } else {
            session.message = format!("{}: select gem(s) in the viewport", tool.label());
        }
        Ok(session)
    }

    /// Rebuild the cutters and, when the Boolean is on, the cut preview.
    pub fn recompute(&mut self) -> Result<()> {
        self.gem_plans.clear();
        self.library_cutters.clear();
        self.cut = None;
        if self.stones.is_empty() {
            self.message = format!("{}: select gem(s) in the viewport", self.tool.label());
            return Ok(());
        }
        let stones = self
            .stones
            .iter()
            .map(|stone| {
                (
                    format!("{}:{}", stone.label, stone.id),
                    stone.spec.clone(),
                    stone.placement,
                )
            })
            .collect::<Vec<_>>();
        match self.tool {
            CutterTool::GemCutter => {
                for (label, spec, placement) in &stones {
                    self.gem_plans
                        .push(build_gem_cutter(spec, placement, label, &self.params)?);
                }
            }
            CutterTool::GemCutterLibrary => {
                let preview_stones = if !self.library.draw_all && stones.len() > 1 {
                    &stones[..1]
                } else {
                    stones.as_slice()
                };
                for (label, spec, placement) in preview_stones {
                    self.library_cutters.push(build_library_cutter(
                        spec,
                        placement,
                        label,
                        &self.library,
                    )?);
                }
            }
        }
        // A B-Rep target is cut by the kernel on commit (see `gem_cutter_commit`).
        if self.boolean.cuts() && !self.target_brep {
            let target = self
                .target_mesh
                .as_ref()
                .ok_or(Error::Missing("cutter boolean surface"))?;
            let inv = lamynus_core::cutters::invert_transform(&self.target_placement)?;
            let bodies: Vec<Mesh> = self
                .body_meshes()
                .into_iter()
                .map(|m| lamynus_core::cutters::place(&m, &inv))
                .collect::<Result<Vec<_>>>()?;
            let mut cut = apply_boolean(
                target,
                &bodies,
                self.boolean,
                self.keep,
                CsgOptions::default(),
            )?;
            cut.result = lamynus_core::cutters::place(&cut.result, &self.target_placement)?;
            self.cut = Some(cut);
        }
        self.message = self.summary();
        Ok(())
    }

    /// The cutter bodies in world space, in commit order.
    pub fn body_meshes(&self) -> Vec<Mesh> {
        match self.tool {
            CutterTool::GemCutter => self
                .gem_plans
                .iter()
                .flat_map(|plan| plan.bodies.iter().map(|body| body.mesh.clone()))
                .collect(),
            CutterTool::GemCutterLibrary => self
                .library_cutters
                .iter()
                .map(|cutter| cutter.mesh.clone())
                .collect(),
        }
    }

    pub fn total_volume_mm3(&self) -> f64 {
        match self.tool {
            CutterTool::GemCutter => self
                .gem_plans
                .iter()
                .map(|plan| plan.total_volume_mm3)
                .sum(),
            CutterTool::GemCutterLibrary => self
                .library_cutters
                .iter()
                .map(|cutter| cutter.volume_mm3)
                .sum(),
        }
    }

    pub fn min_clearance_mm(&self) -> f64 {
        match self.tool {
            CutterTool::GemCutter => self
                .gem_plans
                .iter()
                .map(|plan| plan.min_clearance_mm)
                .fold(f64::INFINITY, f64::min),
            CutterTool::GemCutterLibrary => self
                .library_cutters
                .iter()
                .map(|cutter| cutter.min_clearance_mm)
                .fold(f64::INFINITY, f64::min),
        }
    }

    pub fn summary(&self) -> String {
        let cutters = self.body_meshes().len();
        let mut text = match self.tool {
            CutterTool::GemCutter => format!(
                "Gem Cutter {} on {} stone{} · {:.3} mm³",
                self.params.mode.label(),
                self.stones.len(),
                if self.stones.len() == 1 { "" } else { "s" },
                self.total_volume_mm3()
            ),
            CutterTool::GemCutterLibrary => format!(
                "Gem Cutter Library {} on {} stone{} · {:.3} mm³",
                self.library.preset.label(),
                self.stones.len(),
                if self.stones.len() == 1 { "" } else { "s" },
                self.total_volume_mm3()
            ),
        };
        if let Some(cut) = &self.cut {
            text.push_str(&format!(
                " · cut {:.3} mm³ ({})",
                cut.removed_mm3,
                if cut.keep_cutters {
                    "preserved"
                } else {
                    "removed"
                }
            ));
        } else if self.boolean.cuts() {
            text.push_str(" · no cut preview");
        }
        text.push_str(&format!(
            " · {cutters} cutter{} · clearance {:.2} mm",
            if cutters == 1 { "" } else { "s" },
            self.min_clearance_mm().max(0.0)
        ));
        text
    }

    /// The command line prompt of the open builder.
    pub fn prompt(&self) -> &'static str {
        match self.tool {
            CutterTool::GemCutter => {
                "Mode=, Style=, GirdleScale=, LowerSeatSize=, LowerDepth=, EdgeProfile=, Rebuild=, Boolean=, Preserve=, or Enter"
            }
            CutterTool::GemCutterLibrary => {
                "Preset=, ScaleX=, ScaleY=, ZScale=, ZOffset=, DrawAll=, Boolean=, Preserve=, or Enter"
            }
        }
    }

    /// The clickable options of the open builder.
    pub fn options(&self) -> Vec<(&'static str, &'static str)> {
        match self.tool {
            CutterTool::GemCutter => {
                let mut options = vec![("Mode=", "Mode="), ("Style=", "Style=")];
                options.extend(
                    self.params
                        .mode
                        .controls()
                        .iter()
                        .map(|option| (*option, *option)),
                );
                options.extend([
                    ("Rebuild=", "Rebuild="),
                    ("Boolean=", "Boolean="),
                    ("Preserve=", "Preserve="),
                    ("Reset", ""),
                    ("Enter", ""),
                    ("Cancel", ""),
                ]);
                options
            }
            CutterTool::GemCutterLibrary => vec![
                ("Preset=", "Preset="),
                ("ScaleX=", "ScaleX="),
                ("ScaleY=", "ScaleY="),
                ("ZScale=", "ZScale="),
                ("ZOffset=", "ZOffset="),
                ("DrawAll=", "DrawAll="),
                ("Boolean=", "Boolean="),
                ("Preserve=", "Preserve="),
                ("Reset", ""),
                ("Enter", ""),
                ("Cancel", ""),
            ],
        }
    }

    pub(crate) fn set_keep(&mut self, keep: CutterKeep) {
        self.keep = keep;
        if let Some(cut) = self.cut.as_mut() {
            cut.set_keep(self.boolean, keep);
            self.message = self.summary();
        }
    }

    /// Apply one typed option. A refused value keeps the previous preview alive.
    pub fn set_option(&mut self, text: &str) -> Result<()> {
        if self.cut.is_some() && self.boolean.cuts() {
            if let Some((key, value)) = text.split_once('=') {
                if key.trim().eq_ignore_ascii_case("preserve") {
                    self.set_keep(CutterKeep::from_tag(value.trim())?);
                    return Ok(());
                }
            }
        }
        let original = self.clone();
        if let Err(error) = self.apply_option(text) {
            *self = original;
            return Err(error);
        }
        self.recompute().map_err(|error| {
            *self = original;
            error
        })
    }

    pub fn apply_style_preset(&mut self, style: &str) -> Result<()> {
        let base = if let Some(first) = self.stones.first() {
            GemCutterParams::for_gem(&first.spec)?
        } else {
            GemCutterParams::default()
        };
        let mut p = base;
        let name = match style.trim().to_ascii_lowercase().replace([' ', '-', '_'], "").as_str() {
            "default" | "standard" => "Default",
            "deepazure" | "azure" => {
                p.mode = CutterMode::Azure;
                p.lower_depth_percent = 180.0;
                p.lower_seat_depth_percent = 30.0;
                "Deep Azure"
            }
            "flushseat" | "flush" => {
                p.mode = CutterMode::Gem;
                p.girdle_scale_percent = 102.0;
                p.upper_height_percent = 5.0;
                p.lower_depth_percent = 110.0;
                "Flush Seat"
            }
            "prongseat" | "prong" => {
                p.mode = CutterMode::Gem;
                p.girdle_scale_percent = 104.0;
                p.lower_seat_size_percent = 82.0;
                p.lower_depth_percent = 125.0;
                "Prong Seat"
            }
            "highcrown" | "crown" => {
                p.mode = CutterMode::Advanced;
                p.upper_seat_height_percent = 18.0;
                p.upper_height_percent = 45.0;
                "High Crown"
            }
            _ => return Err(Error::Invalid("cutter style")),
        };
        p.validate()?;
        self.params = p;
        self.style_name = name.to_owned();
        Ok(())
    }

    pub fn reset(&mut self) -> Result<()> {
        self.params = if let Some(first) = self.stones.first() {
            GemCutterParams::for_gem(&first.spec)?
        } else {
            GemCutterParams::default()
        };
        self.library = LibraryParams::default();
        self.boolean = BooleanMode::Off;
        self.keep = CutterKeep::Preserve;
        self.style_name = "Default".to_owned();
        Ok(())
    }

    fn apply_option(&mut self, text: &str) -> Result<()> {
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == "reset" {
            return self.reset();
        }
        if lower == "surface" {
            self.pick_surface = true;
            return Ok(());
        }
        let Some((name, value)) = trimmed.split_once('=') else {
            return Err(Error::Invalid("cutter option"));
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        let number = |what: &'static str| -> Result<f64> {
            value
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or(Error::Invalid(what))
        };
        let toggle = |what: &'static str| -> Result<bool> {
            match value.to_ascii_lowercase().as_str() {
                "on" | "yes" | "true" | "1" => Ok(true),
                "off" | "no" | "false" | "0" => Ok(false),
                _ => Err(Error::Invalid(what)),
            }
        };
        match name.as_str() {
            "mode" | "cuttermode" => {
                let mode = CutterMode::from_tag(value)?;
                self.params = self.params.with_mode(mode);
            }
            "style" => self.apply_style_preset(value)?,
            "rebuild" => self.params.rebuild = toggle("cutter rebuild")?,
            "drawall" => self.library.draw_all = toggle("cutter draw all")?,
            "preset" => {
                self.library.preset = CutterPreset::from_tag(value)?;
            }
            "boolean" => {
                self.boolean = BooleanMode::from_tag(value)?;
                if self.boolean.cuts() && self.target.is_none() {
                    return Err(Error::Missing("cutter boolean surface"));
                }
            }
            "preserve" => {
                self.keep = CutterKeep::from_tag(value)?;
                if !self.keep.keeps() && !self.boolean.cuts() {
                    // The manual's Preserve/Remove answer is about the cutter body *after* the
                    // cut; with the Boolean off there is no cut to remove them from.
                    return Err(Error::Invalid("cutter preserve needs a boolean"));
                }
            }
            "girdlescale" => self.params.girdle_scale_percent = number("cutter girdle scale")?,
            "girdlewidth" => self.params.girdle_width_percent = number("cutter girdle width")?,
            "lowertaper" => self.params.lower_taper_percent = number("cutter lower taper")?,
            "lowerdepth" => self.params.lower_depth_percent = number("cutter lower depth")?,
            "lowerseatsize" => {
                self.params.lower_seat_size_percent = number("cutter lower seat size")?
            }
            "lowerseatdepth" => {
                self.params.lower_seat_depth_percent = number("cutter lower seat depth")?
            }
            "upperseatsize" => {
                self.params.upper_seat_size_percent = number("cutter upper seat size")?
            }
            "upperseatheight" => {
                self.params.upper_seat_height_percent = number("cutter upper seat height")?
            }
            "uppertaper" => self.params.upper_taper_percent = number("cutter upper taper")?,
            "upperheight" => self.params.upper_height_percent = number("cutter upper height")?,
            "zoffset" if self.tool == CutterTool::GemCutter && !self.library_is_active() => {
                self.params.z_offset_percent = number("cutter z offset")?
            }
            "zoffset" => self.library.z_offset_mm = number("cutter library z offset")?,
            "scale2d" => {
                let percent = number("cutter 2d scale")?;
                self.library.scale_x_percent = percent;
                self.library.scale_y_percent = percent;
            }
            "scalex" => self.library.scale_x_percent = number("cutter library scale x")?,
            "scaley" => self.library.scale_y_percent = number("cutter library scale y")?,
            "zscale" => self.library.z_scale_percent = number("cutter library z scale")?,
            "edgeprofile" => self.params.edge = EdgeShape::from_tag(value)?,
            "bottomdir" => self.params.bottom = BottomDirection::from_tag(value)?,
            "segments" => {
                let segments = number("cutter segments")?;
                if segments.fract().abs() > 1.0e-9 || segments < 3.0 {
                    return Err(Error::Invalid("cutter segments"));
                }
                self.params.segments = segments as usize;
            }
            "clearance" => self.params.clearance_mm = number("cutter clearance")?,
            _ => {
                let control = rotation_control(&name).or_else(|| y_scale_control(&name));
                match control {
                    Some((kind, index)) => {
                        let value = number("cutter rotation")?;
                        match kind {
                            ControlKind::Rotation => self.params.rotations_deg[index] = value,
                            ControlKind::YScale => {
                                self.params.y_scales_percent[index] = value;
                            }
                        }
                    }
                    None => return Err(Error::Invalid("cutter option")),
                }
            }
        }
        Ok(())
    }

    /// The Gem Cutter owns `ZOffset=`; the Library owns `ZOffset=` in mm. The tool tells them
    /// apart, so the guard below only exists to keep the two branches readable.
    fn library_is_active(&self) -> bool {
        matches!(self.tool, CutterTool::GemCutterLibrary)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ControlKind {
    Rotation,
    YScale,
}

fn rotation_control(name: &str) -> Option<(ControlKind, usize)> {
    let value = name.strip_prefix("rotation")?;
    let index = value.parse::<usize>().ok()?;
    (1..=5)
        .contains(&index)
        .then(|| (ControlKind::Rotation, index - 1))
}

fn y_scale_control(name: &str) -> Option<(ControlKind, usize)> {
    let value = name.strip_prefix("yscale")?;
    let index = value.parse::<usize>().ok()?;
    (1..=5)
        .contains(&index)
        .then(|| (ControlKind::YScale, index - 1))
}

/// The typed payload every committed cutter carries in `lamynus.cutter`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CutterPayload {
    pub version: u32,
    /// `gem_cutter` or `gem_cutter_library`.
    pub kind: String,
    /// The mode or preset the cutter was built with (the display filter reads this as `seat`).
    pub seat: String,
    pub gem_id: String,
    pub stones: usize,
    pub volume_mm3: f64,
    pub clearance_mm: f64,
    pub boolean: String,
    pub preserve: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_mm3: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
}

impl CutterPayload {
    pub fn to_extension(&self) -> Result<lamynus_core::model::Extension> {
        let payload = serde_json::to_string(self).map_err(|_| Error::Invalid("cutter payload"))?;
        lamynus_core::model::Extension::new(CUTTER_PAYLOAD_VERSION, payload)
    }
}

impl Controller {
    /// Route a single mesh target with host-readable gems to the native cutter.
    pub(super) fn native_library_selection(&self) -> bool {
        let mut has_gem = false;
        let mut bodies = 0;
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else { return false };
            if gem_record_in(self.document(), id).is_some() {
                has_gem = true;
            } else if entity.extension(lamynus_core::model::GEM_EXTENSION_SLOT).is_some() {
                return false;
            } else if matches!(entity.geometry, Geometry::Mesh(_))
                && entity.extension(CUTTER_EXTENSION_SLOT).is_none()
            {
                bodies += 1;
            }
        }
        has_gem && bodies == 1
    }

    /// Dispatch `BuilderGemCutter` / `BuilderGemCutterLibrary`.
    pub fn dispatch_gem_cutter(&mut self, feature: &str) -> Result<()> {
        let tool = CutterTool::from_feature(feature).ok_or(Error::Unsupported("cutter command"))?;
        if self.is_running() {
            return Err(Error::Busy);
        }
        let session = GemCutterSession::open(self, tool)?;
        let message = session.message.clone();
        self.gem_cutters = Some(session);
        self.report_measurement(Measurement::with_text(
            tool.feature(),
            0.0,
            MeasureUnit::Count,
            message,
        ));
        Ok(())
    }

    pub fn gem_cutter_session(&self) -> Option<&GemCutterSession> {
        self.gem_cutters.as_ref()
    }

    pub fn gem_cutter_session_mut(&mut self) -> Option<&mut GemCutterSession> {
        self.gem_cutters.as_mut()
    }

    /// The command line prompt of the open builder.
    pub fn gem_cutter_prompt(&self) -> Option<String> {
        self.gem_cutters
            .as_ref()
            .map(|session| session.prompt().to_owned())
    }

    /// Close the builder without committing.
    pub fn gem_cutter_cancel(&mut self) -> bool {
        self.gem_cutters.take().is_some()
    }

    pub fn gem_cutter_needs_pick(&self) -> bool {
        self.gem_cutters
            .as_ref()
            .is_some_and(|s| s.pick_gems || s.pick_surface)
    }

    pub fn gem_cutter_pick_object(&mut self, id: lamynus_core::identity::ObjectId) -> Result<()> {
        let Some(mut session) = self.gem_cutters.clone() else {
            return Err(Error::Missing("cutter session"));
        };
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Stale("cutter pick"))?;
        if session.pick_gems {
            let record = gem_record_in(self.document(), id)
                .ok_or(Error::Invalid("select a gem object"))?;
            if !session.stones.iter().any(|s| s.id == id) {
                session.stones.push(CutterStone {
                    id,
                    label: record.asset.clone(),
                    spec: record.spec.clone(),
                    placement: entity.placement,
                });
                if session.stones.len() == 1 {
                    session.params = GemCutterParams::for_gem(&record.spec)?;
                }
            }
            session.pick_gems = false;
        } else if session.pick_surface {
            let Geometry::Mesh(mesh) = &entity.geometry else {
                return Err(Error::Invalid("select a mesh body for Boolean"));
            };
            if entity.extension(CUTTER_EXTENSION_SLOT).is_some() {
                return Err(Error::Invalid("cannot cut a cutter body"));
            }
            session.target = Some(id);
            session.target_mesh = Some(mesh.clone());
            session.target_placement = entity.placement;
            session.pick_surface = false;
            if !session.boolean.cuts() {
                session.boolean = BooleanMode::On;
            }
        } else {
            return Err(Error::Invalid("cutter picker inactive"));
        }
        session.recompute()?;
        self.gem_cutters = Some(session);
        Ok(())
    }

    pub fn gem_cutter_load_selected_surface(&mut self) -> Result<()> {
        let mut found = None;
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            if gem_record_in(self.document(), id).is_some()
                || entity.extension(CUTTER_EXTENSION_SLOT).is_some()
            {
                continue;
            }
            if let Geometry::Mesh(mesh) = &entity.geometry {
                found = Some((id, mesh.clone(), entity.placement));
                break;
            }
        }
        let (id, mesh, placement) = found.ok_or(Error::Missing("select a mesh body"))?;
        let Some(mut session) = self.gem_cutters.clone() else {
            return Err(Error::Missing("cutter session"));
        };
        session.target = Some(id);
        session.target_mesh = Some(mesh);
        session.target_placement = placement;
        session.pick_surface = false;
        if !session.boolean.cuts() {
            session.boolean = BooleanMode::On;
        }
        session.recompute()?;
        self.gem_cutters = Some(session);
        Ok(())
    }

    pub fn gem_cutter_load_selected_gems(&mut self) -> Result<()> {
        let mut stones = Vec::new();
        for id in self.selected_ordered() {
            let Some(entity) = self.document().entities.get(&id) else {
                continue;
            };
            if let Some(record) = gem_record_in(self.document(), id) {
                stones.push(CutterStone {
                    id,
                    label: record.asset.clone(),
                    spec: record.spec.clone(),
                    placement: entity.placement,
                });
            }
        }
        if stones.is_empty() {
            return Err(Error::Missing("select gem(s)"));
        }
        let Some(mut session) = self.gem_cutters.clone() else {
            return Err(Error::Missing("cutter session"));
        };
        session.stones = stones;
        session.pick_gems = false;
        session.params = GemCutterParams::for_gem(&session.stones[0].spec)?;
        session.recompute()?;
        self.gem_cutters = Some(session);
        Ok(())
    }

    /// A typed option, Enter or Cancel. `None` when no builder is open.
    pub fn gem_cutter_text(&mut self, text: &str) -> Option<Result<()>> {
        let feature = self
            .gem_cutters
            .as_ref()
            .map(|session| session.tool.feature())?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower == "cancel" || lower == "esc" {
            self.gem_cutters = None;
            self.events.emit(
                crate::command_events::EventKind::Finished,
                feature,
                "cancelled",
                Some(crate::command_events::EventOutcome::Cancelled),
            );
            return Some(Ok(()));
        }
        if lower == "enter" || trimmed.is_empty() {
            return Some(self.gem_cutter_commit());
        }
        let result = self
            .gem_cutters
            .as_mut()
            .ok_or(Error::Missing("cutter session"))
            .and_then(|session| session.set_option(trimmed));
        if result.is_ok() {
            let message = self
                .gem_cutters
                .as_ref()
                .map(|session| session.message.clone())
                .unwrap_or_default();
            self.report_measurement(Measurement::with_text(
                feature,
                0.0,
                MeasureUnit::Count,
                message,
            ));
        }
        Some(result)
    }

    /// Commit the open builder through one host transaction: the Boolean cut of the target,
    /// then the cutter bodies (kept, or removed when the Preserve answer says so).
    pub fn gem_cutter_commit(&mut self) -> Result<()> {
        let mut session = self
            .gem_cutters
            .take()
            .ok_or(Error::Missing("cutter session"))?;
        if session.stones.is_empty() {
            self.gem_cutters = Some(session);
            return Err(Error::Missing("cutter gems"));
        }
        if session.tool == CutterTool::GemCutterLibrary && !session.library.draw_all {
            session.library.draw_all = true;
            session.recompute()?;
        }
        let bodies = session.body_meshes();
        if bodies.is_empty() {
            return Err(Error::Invalid("cutter bodies"));
        }
        let layer = self.document().current_layer;
        let mut mutations = Vec::new();
        let removed = session.cut.as_ref().map(|cut| cut.removed_mm3);
        #[cfg(feature = "occt-brep")]
        let mut brep_guards = Vec::new();
        #[cfg(feature = "occt-brep")]
        if session.boolean.cuts() && session.target_brep {
            let target = session.target.ok_or(Error::Missing("cutter boolean surface"))?;
            let limit = session.boolean.cutter_limit().unwrap_or(bodies.len()).min(bodies.len());
            let (cut, guard) = self.gem_cutter_brep_cut(target, &bodies[..limit])?;
            brep_guards.push(guard);
            let source = self.document().stamp(target)?;
            let mut extensions = self.document().entities.get(&target).ok_or(Error::Stale("cutter boolean surface"))?.extensions.clone();
            let record = serde_json::json!({
                "version": CUTTER_PAYLOAD_VERSION,
                "kind": match session.tool {
                    CutterTool::GemCutter => "gem_cutter",
                    CutterTool::GemCutterLibrary => "gem_cutter_library",
                },
                "seat": session.seat_label(),
                "applied": limit,
                "preserve": session.keep.label(),
            })
            .to_string();
            extensions.insert(
                CUTTER_CUT_SLOT.to_owned(),
                lamynus_core::model::Extension::new(CUTTER_PAYLOAD_VERSION, record)?,
            );
            mutations.push(Mutation::Geometry { source, geometry: Geometry::Brep(cut) });
            mutations.push(Mutation::Extensions { source, extensions });
        }
        if let Some(cut) = &session.cut {
            let target = session
                .target
                .ok_or(Error::Missing("cutter boolean surface"))?;
            let entity = self
                .document()
                .entities
                .get(&target)
                .ok_or(Error::Stale("cutter boolean surface"))?;
            let Geometry::Mesh(_) = entity.geometry else {
                return Err(Error::Invalid("cutter boolean surface"));
            };
            let source = self.document().stamp(target)?;
            let inv = lamynus_core::cutters::invert_transform(&entity.placement)?;
            let local_result = lamynus_core::cutters::place(&cut.result, &inv)?;
            let mut extensions = entity.extensions.clone();
            let record = serde_json::json!({
                "version": CUTTER_PAYLOAD_VERSION,
                "kind": match session.tool {
                    CutterTool::GemCutter => "gem_cutter",
                    CutterTool::GemCutterLibrary => "gem_cutter_library",
                },
                "seat": session.seat_label(),
                "removed_mm3": cut.removed_mm3,
                "applied": cut.applied,
                "preserve": session.keep.label(),
            })
            .to_string();
            extensions.insert(
                CUTTER_CUT_SLOT.to_owned(),
                lamynus_core::model::Extension::new(CUTTER_PAYLOAD_VERSION, record)?,
            );
            mutations.push(Mutation::Geometry {
                source,
                geometry: Geometry::Mesh(local_result),
            });
            mutations.push(Mutation::Extensions { source, extensions });
        }
        if session.keep.keeps() || !session.boolean.cuts() {
            for (index, mesh) in bodies.iter().enumerate() {
                let mut entity = Entity::new("Gem Cutter", Geometry::Mesh(mesh.clone()), layer);
                let payload = CutterPayload {
                    version: CUTTER_PAYLOAD_VERSION,
                    kind: match session.tool {
                        CutterTool::GemCutter => "gem_cutter".to_owned(),
                        CutterTool::GemCutterLibrary => "gem_cutter_library".to_owned(),
                    },
                    seat: session.seat_label().to_owned(),
                    gem_id: session
                        .stones
                        .get(index)
                        .or_else(|| session.stones.first())
                        .map(|stone| stone.label.clone())
                        .unwrap_or_default(),
                    stones: session.stones.len(),
                    volume_mm3: session.total_volume_mm3(),
                    clearance_mm: session.min_clearance_mm(),
                    boolean: session.boolean.label().to_owned(),
                    preserve: session.keep.label().to_owned(),
                    removed_mm3: removed,
                    params: serde_json::to_value(&session.params).ok(),
                };
                entity
                    .extensions
                    .insert(CUTTER_EXTENSION_SLOT.to_owned(), payload.to_extension()?);
                mutations.push(Mutation::Insert {
                    document: self.document,
                    entity,
                });
            }
        }
        if mutations.is_empty() {
            return Err(Error::Invalid("cutter commit is empty"));
        }
        #[cfg(feature = "occt-brep")]
        if !brep_guards.is_empty() {
            let target = session.target.into_iter().collect();
            let result = self.commit_solid_result_with_reserved_sources(
                session.tool.feature(),
                session.tool.transaction_label(),
                mutations,
                Some(target),
                &mut brep_guards,
            );
            if result.is_err() {
                self.coordinator.prune_orphaned_brep_representations();
            }
            result?;
            self.report_measurement(Measurement::with_text(
                session.tool.feature(),
                session.total_volume_mm3(),
                MeasureUnit::CubicMillimetre,
                session.message.clone(),
            ));
            return Ok(());
        }
        self.commit_utility_mutations(session.tool.transaction_label(), mutations)?;
        self.report_measurement(Measurement::with_text(
            session.tool.feature(),
            session.total_volume_mm3(),
            MeasureUnit::CubicMillimetre,
            session.message.clone(),
        ));
        Ok(())
    }
}

impl Controller {
    /// The B-Rep `target` minus the cutter bodies (world meshes), in the target's own frame:
    /// each body becomes a closed B-Rep and is subtracted by the kernel's checked Boolean.
    #[cfg(feature = "occt-brep")]
    fn gem_cutter_brep_cut(
        &self,
        target: lamynus_core::identity::ObjectId,
        bodies: &[Mesh],
    ) -> Result<(lamynus_core::brep::CanonicalBrep, lamynus_core::transaction::ExternalMemoryReservation)> {
        use lamynus_kernel::editing::{self, BooleanOutcome};
        let entity = self.document().entities.get(&target).ok_or(Error::Stale("cutter boolean surface"))?;
        let to_local = rigid_inverse(&entity.placement).ok_or(Error::Unsupported(
            "the cutter Boolean needs a rigid placement on the solid",
        ))?;
        let limits = self.coordinator.limits();
        let deflection = self.solid_output_deflection(target)?;
        let source = self.solid_brep(target)?;
        let mut tools = Vec::new();
        for mesh in bodies {
            let mut local = mesh.clone();
            for v in &mut local.vertices {
                *v = to_local.point(*v)?;
            }
            tools.push(
                lamynus_kernel::brep::from_mesh(&local, deflection, limits)
                    .map_err(|error| Error::Io(format!("cutter body: {error}")))?,
            );
        }
        if tools.is_empty() {
            return Err(Error::Invalid("cutter bodies"));
        }
        // All cutters in one OCCT cut per group of 128 (seats side by side overlap): one result
        // check per group instead of a checked Boolean per stone.
        let mut body: Option<lamynus_core::brep::Brep> = None;
        for group in tools.chunks(128) {
            let outcome = match &body {
                Some(b) => editing::cut_tools(b, group, deflection, limits),
                None => editing::cut_tools(source, group, deflection, limits),
            }
            .map_err(|error| Error::Io(format!("cutter boolean: {error}")))?;
            body = Some(match outcome {
                BooleanOutcome::Body(b) => b,
                BooleanOutcome::Empty => return Err(Error::Invalid("the cutters remove the whole solid")),
            });
        }
        let body = body.ok_or(Error::Invalid("cutter bodies"))?;
        self.reserve_solid_candidate(body)
    }
}

/// The inverse of a rigid placement (rotation and translation), or `None` when it scales,
/// shears or projects.
#[cfg(feature = "occt-brep")]
fn rigid_inverse(t: &Transform) -> Option<Transform> {
    let m = t.0;
    if m[3] != [0.0, 0.0, 0.0, 1.0] {
        return None;
    }
    for i in 0..3 {
        for j in 0..3 {
            let d: f64 = (0..3).map(|k| m[k][i] * m[k][j]).sum();
            if (d - if i == j { 1.0 } else { 0.0 }).abs() > 1e-9 {
                return None;
            }
        }
    }
    let mut r = [[0.0; 4]; 4];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = m[j][i];
        }
        r[i][3] = -(0..3).map(|k| m[k][i] * m[k][3]).sum::<f64>();
    }
    r[3][3] = 1.0;
    Some(Transform(r))
}

impl GemCutterSession {
    /// The mode or preset, as the `seat` field of the `lamynus.cutter` record.
    pub fn seat_label(&self) -> &str {
        match self.tool {
            CutterTool::GemCutter => self.params.mode.label(),
            CutterTool::GemCutterLibrary => self.library.preset.label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_cutter_commands_resolve_and_share_one_handler() {
        assert_eq!(
            CutterTool::from_feature(GEM_CUTTER),
            Some(CutterTool::GemCutter)
        );
        assert_eq!(
            CutterTool::from_feature(GEM_CUTTER_LIBRARY),
            Some(CutterTool::GemCutterLibrary)
        );
        assert_eq!(CutterTool::command_name("gvAzureCutter"), Some(GEM_CUTTER));
        assert_eq!(
            CutterTool::command_name("gvGemCutterLibrary"),
            Some(GEM_CUTTER_LIBRARY)
        );
        assert_eq!(CutterTool::command_name("not a command"), None);
    }

    #[test]
    fn rotation_and_y_scale_controls_are_parsed() {
        assert_eq!(
            rotation_control("rotation3"),
            Some((ControlKind::Rotation, 2))
        );
        assert_eq!(y_scale_control("yscale5"), Some((ControlKind::YScale, 4)));
        assert_eq!(rotation_control("rotation6"), None);
        assert_eq!(y_scale_control("yscale0"), None);
    }
}
