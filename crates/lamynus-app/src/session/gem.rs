// SPDX-License-Identifier: LGPL-2.1-or-later
//! Gem tools (`LAMYNUS-L2-04-09`).
//!
//! This module owns the Matrix gem command surface: the Loader (`gvLoader`, cut/shape/size),
//! the Custom Gem builder (`gvCustomGem`), the Emerald and Baguette builders
//! (`gvEmerald`/`gvBaguette`), the Gem Positioner (`gvGemPositioner`) and the F6 Gem
//! Properties editor. It is a dispatcher over the typed `lamynus_core::gem` owner:
//!
//! * the cut/shape/dimension schema, the canonical library, the procedural mesh and the
//!   girdle/facet reference API live in `lamynus_core::gem`;
//! * this module turns a command or a window edit into ONE document transaction
//!   (insert/replace/placement/definition), so Undo restores exactly the previous state;
//! * a preview is only the typed spec and its computed mesh in session state. Nothing is
//!   inserted into the document until Apply, so Cancel leaves no phantom object.
//!
//! The original Matrix command names are preserved (`gvLoader`, `gvEmerald`, `gvBaguette`,
//! `gvGemPositioner`) and are reachable from both the command line and the palette icons.

use std::{collections::BTreeMap, sync::OnceLock};

use lamynus_core::{
    Error, Result, curve_ops,
    gem::{
        CustomGemParams, GemAsset, GemCut, GemId, GemInstance, GemLibrary, GemMesh, GemRecord, GemShape,
        GemSize, GemSpec, build_mesh, gem_record, gem_record_in, instance_count,
    },
    geometry::{Geometry, Point3, Transform},
    identity::{DefinitionId, LayerId, ObjectId, SourceStamp},
    layers::PresetSlot,
    model::{Definition, Entity, GEM_EXTENSION_SLOT},
    transaction::{Mutation, TransactionRequest},
};

use super::Controller;
mod palette;
pub(crate) use palette::{gem_wire_profile,GemWireStyle};

/// `Builder Gem Loader` palette icon / `gvLoader` command (`LAMYNUS-GEM-001`).
pub const LOADER: &str = "LAMYNUS-GEM-001";
/// `Builder Emerald` palette icon / `gvEmerald` command (`LAMYNUS-GEM-013`).
pub const EMERALD: &str = "LAMYNUS-GEM-013";
/// `Builder Baguette` palette icon / `gvBaguette` command (`LAMYNUS-GEM-014`).
pub const BAGUETTE: &str = "LAMYNUS-GEM-014";
/// `Builder Gem Positioner` palette icon / `gvGemPositioner` command (`LAMYNUS-GEM-033`).
pub const POSITIONER: &str = "LAMYNUS-GEM-033";
/// `Builder Custom Gem` palette icon. The icon catalogued it without a feature id.
pub const CUSTOM: &str = "BuilderCustomGem";
/// The F6 Gem Properties action (`LAMYNUS-L3-04-09-007`).
pub const PROPERTIES: &str = "GemProperties";
/// Palette label of the loader.
pub const PALETTE_LOADER: &str = "BuilderGemLoader";
/// Palette label of the emerald builder.
pub const PALETTE_EMERALD: &str = "Emerald";
/// Palette label of the positioner.
pub const PALETTE_POSITIONER: &str = "BuilderGemPositioner";

/// The gem tool an open session represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum GemTool {
    Loader,
    Custom,
    Emerald,
    Baguette,
    Positioner,
}

impl GemTool {
    pub fn command(self) -> &'static str {
        match self {
            Self::Loader => LOADER,
            Self::Custom => CUSTOM,
            Self::Emerald => EMERALD,
            Self::Baguette => BAGUETTE,
            Self::Positioner => POSITIONER,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Loader => "Gem Loader",
            Self::Custom => "Custom Gem Builder",
            Self::Emerald => "Emerald Builder",
            Self::Baguette => "Baguette Builder",
            Self::Positioner => "Gem Positioner",
        }
    }
    /// The material token an asset starts with. Every gem is procedural; the token only
    /// selects the display cue, never a binary asset.
    pub fn default_material(self) -> &'static str {
        "diamond"
    }
}

/// Whether this module owns the feature id.
pub fn handles(feature: &str) -> bool {
    matches!(
        feature,
        LOADER
            | PALETTE_LOADER
            | EMERALD
            | PALETTE_EMERALD
            | BAGUETTE
            | "BuilderBaguette"
            | POSITIONER
            | PALETTE_POSITIONER
            | CUSTOM
            | PROPERTIES
    )
}

/// The typed command names that reach the same services.
pub fn command_name(text: &str) -> Option<&'static str> {
    match text.trim().to_ascii_lowercase().as_str() {
        "gvbuildergemloader" | "gvloader" | "gemloader" | "gem loader" | "loadgem" | "gem" => Some(LOADER),
        "gvemerald" | "builderemerald" | "emeraldbuilder" | "emerald builder" => Some(EMERALD),
        "gvbaguette" | "baguettebuilder" | "baguette builder" => Some(BAGUETTE),
        "gvgempositioner" | "gempositioner" | "gem positioner" | "positiongem" | "msr" => Some(POSITIONER),
        "gvcustomgem" | "customgem" | "custom gem" | "customgembuilder" => Some(CUSTOM),
        "gemproperties" | "gem properties" => Some(PROPERTIES),
        _ => [LOADER, PALETTE_LOADER, EMERALD, PALETTE_EMERALD, BAGUETTE,
            "BuilderBaguette", POSITIONER, PALETTE_POSITIONER, CUSTOM, PROPERTIES]
            .into_iter().find(|feature| feature.eq_ignore_ascii_case(text.trim())),
    }
}

/// Loader and Surface accept the legacy add-on's shape selector under Cut= as well
/// as the original cut family names.
pub(super) fn loader_cut(value: &str, cut: GemCut, shape: GemShape) -> Result<(GemCut, GemShape)> {
    if let Ok(family) = GemCut::from_tag(value) {
        let selected = if family.shapes().contains(&shape) { shape } else { family.shapes()[0] };
        return Ok((family, selected));
    }
    let tag = value.to_ascii_lowercase();
    let (family, shape) = match tag.as_str() {
        "cabochon_round" => (GemCut::Cabochon, GemShape::Round),
        "cabochon_oval" => (GemCut::Cabochon, GemShape::Oval),
        _ => {
            let shape = GemShape::from_tag(value)?;
            let family = if cut.shapes().contains(&shape) { cut } else { GemCut::Diamond };
            (family, shape)
        }
    };
    if !family.shapes().contains(&shape) {
        return Err(Error::Invalid("gem shape for cut"));
    }
    Ok((family, shape))
}

/// One palette for the picker, command validation and stored display colour.
/// Densities remain owned by the gem report.
pub(crate) const MATERIALS: &[(&str, &str, [u8; 4])] = &[
    ("diamond", "Diamond", [180, 180, 180, 255]),
    ("ruby", "Ruby", [190, 30, 45, 255]),
    ("sapphire", "Sapphire", [30, 60, 160, 255]),
    ("emerald", "Emerald", [20, 130, 70, 255]),
    ("amethyst", "Amethyst", [130, 70, 170, 255]),
    ("topaz", "Topaz", [230, 180, 60, 255]),
    ("clear", "Clear", [220, 225, 230, 255]),
    ("moissanite", "Moissanite", [197, 219, 215, 255]),
    ("cz", "Cubic Zirconia", [208, 218, 236, 255]),
    ("garnet", "Garnet", [135, 26, 46, 255]),
    ("aquamarine", "Aquamarine", [114, 206, 219, 255]),
    ("peridot", "Peridot", [165, 193, 58, 255]),
    ("tanzanite", "Tanzanite", [89, 77, 182, 255]),
];

pub fn material_color(material: &str) -> Option<[u8; 4]> {
    let material = material.trim();
    MATERIALS.iter().find_map(|&(tag, _, color)| tag.eq_ignore_ascii_case(material).then_some(color))
}

pub(crate) const LOADER_GALLERY_COLUMNS: usize = 5;

pub(crate) fn gem_library() -> &'static GemLibrary {
    static LIBRARY: OnceLock<GemLibrary> = OnceLock::new();
    LIBRARY.get_or_init(GemLibrary::canonical)
}

/// Sub-mode for the Emerald and Baguette builders (Size / Move / Rotate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GemBuilderMode {
    Size,
    Move,
    Rotate,
}

/// One open gem tool session. A session is the whole preview: no document object exists until
/// Apply commits one transaction.
#[derive(Debug, Clone)]
pub struct GemSession {
    pub tool: GemTool,
    pub builder_mode: GemBuilderMode,
    pub cut: GemCut,
    pub shape: GemShape,
    /// Selected index in the asset's size ladder.
    pub size_index: usize,
    /// Selected page of the size dial (the manual calls it a size dial).
    pub size_page: usize,
    pub(crate) loader_size_picker: bool,
    pub(crate) loader_corner_to_corner: bool,
    /// Keep the selected gem's original size while changing shape/cut.
    pub keep_original: bool,
    /// Length, width (or bottom width for Baguette) and total depth in millimetres.
    pub dimensions: [f64; 3],
    /// Top width in millimetres for tapered baguettes in Baguette Builder.
    pub baguette_width_top_mm: f64,
    pub girdle_mm: f64,
    pub corner_mm: f64,
    pub custom: CustomGemParams,
    /// The custom builder's closed planar profile, centred and in millimetres.
    pub profile: Option<Vec<[f64; 2]>>,
    /// The gem being replaced (the loader's optional existing `GemId`).
    pub replace: Option<ObjectId>,
    /// Exact version of the selected gem when the loader opened.
    pub replace_source: Option<SourceStamp>,
    /// The replaced gem's spec, kept so Keep Original Size can restore its dimensions.
    pub replace_spec: Option<GemSpec>,
    /// The gem the positioner edits.
    pub target: Option<ObjectId>,
    /// Positioner source occurrences and their revision stamps.
    pub positioner_targets: Vec<SourceStamp>,
    /// Frozen configurations created by the Positioner plus control.
    pub positioner_snapshots: Vec<Vec<Transform>>,
    positioner_document_revision: u64,
    /// The positioner's starting record, so its preview/apply never depends on session order.
    pub target_record: Option<GemRecord>,
    pub origin: Point3,
    pub points: Vec<Point3>,
    pub custom_styles: Vec<lamynus_core::gem_edits::GemStyle>,
    pub moved: Point3,
    pub rotation_deg: [f64; 3],
    pub scale: f64,
    pub duplicate: bool,
    /// Explicit target layer; `None` routes through the Gem layer default.
    pub layer: Option<LayerId>,
    pub material: String,
    /// Convert the authored mesh into an editable kernel B-Rep at commit time. Enabled when the
    /// OCCT kernel is compiled in; `BRep=No` keeps the portable mesh body.
    pub brep: bool,
}

impl GemSession {
    pub(crate) fn allows_brep(&self) -> bool {
        cfg!(feature = "occt-brep") && self.shape != GemShape::DustMarquire
    }

    fn new(tool: GemTool, controller: &Controller) -> Result<Self> {
        let library = gem_library();
        let selection = controller.selected_ordered();
        let selected_gem = match selection.as_slice() {
            [id] => controller
                .document()
                .entities
                .get(id)
                .and_then(|_| gem_record_in(controller.document(), *id))
                .map(|record| (*id, record)),
            _ => None,
        };
        let mut session = Self {
            tool,
            builder_mode: GemBuilderMode::Size,
            cut: GemCut::Diamond,
            shape: GemShape::Round,
            size_index: 22,
            size_page: 1,
            loader_size_picker: false,
            loader_corner_to_corner: false,
            keep_original: false,
            dimensions: [6.0, 6.0, 3.9],
            baguette_width_top_mm: 3.5,
            girdle_mm: 0.15,
            corner_mm: 0.0,
            custom: CustomGemParams::default(),
            profile: None,
            replace: None,
            replace_source: None,
            replace_spec: None,
            target: None,
            positioner_targets: Vec::new(),
            positioner_snapshots: Vec::new(),
            positioner_document_revision: controller.document().revision,
            target_record: None,
            origin: [0.0; 3],
            points: Vec::new(),
            custom_styles: if tool == GemTool::Loader {
                lamynus_core::gem_edits::GemStyleStore::load_or_empty(&super::gem_edits::gem_style_path())
                    .map(|store| store.styles).unwrap_or_default()
            } else { Vec::new() },
            moved: [0.0; 3],
            rotation_deg: [0.0; 3],
            scale: 1.0,
            duplicate: false,
            layer: None,
            material: tool.default_material().to_owned(),
            brep: cfg!(feature = "occt-brep"),
        };
        match tool {
            GemTool::Loader => {
                if let Some((id, record)) = &selected_gem {
                    session.replace = Some(*id);
                    session.replace_source = Some(controller.document().stamp(*id)?);
                    session.replace_spec = Some(record.spec.clone());
                    session.shape = record.spec.shape;
                    session.cut = record.spec.cut;
                    session.material = record.material.clone();
                    session.dimensions = [
                        record.spec.length_mm,
                        record.spec.width_mm,
                        record.spec.depth_mm(),
                    ];
                    session.girdle_mm = record.spec.girdle_mm;
                    session.corner_mm = record.spec.corner_mm;
                    session.profile = record.spec.profile.clone();
                    if session.profile.is_some() {
                        session.custom = CustomGemParams {
                            facet_count: record.spec.facet_count, crown_angle_deg: record.spec.crown_angle_deg,
                            crown_height_mm: record.spec.crown_height_mm, girdle_mm: record.spec.girdle_mm,
                            pavilion_depth_mm: record.spec.pavilion_depth_mm, pavilion_rows: record.spec.pavilion_rows,
                            bulge: record.spec.bulge,
                        };
                    }
                }
                if session.replace.is_none()
                    && let Some(asset) = library.asset(session.shape, session.cut)
                    && let Some(index) = asset
                        .sizes
                        .iter()
                        .position(|size| (size.span_mm() - 6.0).abs() < 1.0e-9)
                {
                    session.select_loader_size(asset, index);
                }
                if session.replace.is_none() {
                    session.girdle_mm =
                        (session.dimensions[1].min(session.dimensions[0]) * 0.02).max(0.06);
                    session.corner_mm = session.shape.default_corner_ratio()
                        * session.dimensions[1].min(session.dimensions[0]);
                }
            }
            GemTool::Emerald => {
                session.shape = GemShape::Emerald;
                session.cut = GemCut::Gem;
                session.dimensions = [8.0, 6.0, 4.2];
                session.corner_mm = 1.2;
                session.girdle_mm = 0.15;
                session.size_index = 0;
            }
            GemTool::Baguette => {
                session.shape = GemShape::Baguette;
                session.cut = GemCut::Gem;
                session.dimensions = [7.0, 3.5, 2.8];
                session.baguette_width_top_mm = 3.5;
                session.corner_mm = 0.0;
                session.girdle_mm = 0.12;
                session.size_index = 0;
            }
            GemTool::Custom => {
                session.cut = GemCut::Gem;
                session.corner_mm = 0.0;
                session.size_index = 0;
                if !selection.is_empty() {
                    let profile = controller.selected_profile()?;
                    session.load_custom_profile(profile)?;
                }
            }
            GemTool::Positioner => {
                session.size_index = 0;
                if !selection.is_empty() {
                    session.load_positioner_targets(controller, &selection)?;
                }
            }
        }
        Ok(session)
    }

    pub(crate) fn load_custom_profile(&mut self, profile: Vec<[f64; 2]>) -> Result<()> {
        let spec = GemSpec::from_profile(&profile, self.cut, &self.custom)?;
        self.profile = Some(profile);
        self.dimensions = [spec.length_mm, spec.width_mm, spec.depth_mm()];
        self.corner_mm = 0.0;
        self.girdle_mm = spec.girdle_mm;
        self.custom = CustomGemParams {
            facet_count: spec.facet_count,
            crown_angle_deg: spec.crown_angle_deg,
            crown_height_mm: spec.crown_height_mm,
            girdle_mm: spec.girdle_mm,
            pavilion_depth_mm: spec.pavilion_depth_mm,
            pavilion_rows: spec.pavilion_rows,
            bulge: spec.bulge,
        };
        Ok(())
    }

    pub(crate) fn load_positioner_targets(&mut self, controller: &Controller, selection: &[ObjectId]) -> Result<()> {
        if selection.is_empty() {
            return Err(Error::Invalid("gem positioner needs one gem"));
        }
        let mut centers = Vec::with_capacity(selection.len());
        let mut first_record = None;
        let mut targets = Vec::with_capacity(selection.len());
        for id in selection {
            let entity = controller.document().entities.get(id).ok_or(Error::Stale("gem positioner target"))?;
            let (record, placement) = super::gem_placement::guide_gem_source(controller, entity)?
                .ok_or(Error::Invalid("gem positioner needs one gem"))?;
            if first_record.is_none() {
                first_record = Some(record);
            }
            centers.push(placement.point([0.; 3])?);
            controller.ensure_layer_writable(entity.attributes.layer)?;
            targets.push(controller.document().stamp(*id)?);
        }
        let id = selection[0];
        let record = first_record.ok_or(Error::Invalid("gem positioner needs one gem"))?;
        let entity = controller
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Stale("gem positioner target"))?;
        self.positioner_targets = targets;
        self.target = Some(id);
        self.target_record = Some(record.clone());
        self.shape = record.spec.shape;
        self.cut = record.spec.cut;
        self.dimensions = [
            record.spec.length_mm,
            record.spec.width_mm,
            record.spec.depth_mm(),
        ];
        self.girdle_mm = record.spec.girdle_mm;
        self.corner_mm = record.spec.corner_mm;
        self.material = record.material.clone();
        self.layer = entity.attributes.layer;
        self.origin = std::array::from_fn(|axis| centers.iter().map(|center| center[axis]).sum::<f64>() / centers.len() as f64);
        Ok(())
    }

    pub(crate) fn select_loader_asset(&mut self, cut: GemCut, shape: GemShape) {
        if self.cut == cut && self.shape == shape && self.profile.is_none() {
            return;
        }
        let library = gem_library();
        let Some(asset) = library.asset(shape, cut) else {
            return;
        };
        let span = self.dimensions[0].min(self.dimensions[1]);
        let Some((index, _)) = asset.sizes_for_axis(self.loader_corner_to_corner).iter().enumerate().min_by(|(_, a), (_, b)| {
            (a.span_mm() - span).abs().total_cmp(&(b.span_mm() - span).abs())
        }) else {
            return;
        };
        self.cut = cut;
        self.shape = shape;
        self.profile = None;
        self.select_loader_size(asset, index);
    }

    pub(crate) fn select_loader_size(&mut self, asset: &GemAsset, index: usize) {
        let size = asset.sizes_for_axis(self.loader_corner_to_corner)[index];
        self.size_index = index;
        self.size_page = asset.size_page_for(index, self.size_page);
        self.dimensions = [size.length_mm, size.width_mm, size.depth_mm];
        if let Ok(spec) = asset.spec_for(&size) {
            self.girdle_mm = spec.girdle_mm;
        }
        self.corner_mm = self.shape.default_corner_ratio() * size.span_mm();
    }

    pub(crate) fn toggle_loader_size_axis(&mut self, asset: &GemAsset) {
        let current = asset.sizes_for_axis(self.loader_corner_to_corner);
        let selected = current.iter().position(|size| {
            self.dimensions == [size.length_mm, size.width_mm, size.depth_mm]
        });
        self.loader_corner_to_corner = !self.loader_corner_to_corner;
        if let Some(index) = selected {
            self.select_loader_size(asset, index);
        }
    }

    pub fn load_custom_style(&mut self, name: &str) -> Result<()> {
        let style = self.custom_styles.iter().find(|style| style.name == name)
            .ok_or(Error::Missing("custom gem style"))?;
        let gem = style.apply(&GemRecord::new(self.spec()?))?;
        self.cut = gem.spec.cut;
        self.shape = gem.spec.shape;
        self.dimensions = [gem.spec.length_mm, gem.spec.width_mm, gem.spec.depth_mm()];
        self.girdle_mm = gem.spec.girdle_mm;
        self.corner_mm = gem.spec.corner_mm;
        self.profile = gem.spec.profile.clone();
        self.custom = CustomGemParams {
            facet_count: gem.spec.facet_count, crown_angle_deg: gem.spec.crown_angle_deg,
            crown_height_mm: gem.spec.crown_height_mm, girdle_mm: gem.spec.girdle_mm,
            pavilion_depth_mm: gem.spec.pavilion_depth_mm, pavilion_rows: gem.spec.pavilion_rows,
            bulge: gem.spec.bulge,
        };
        self.material = gem.material;
        self.size_page = 1;
        self.size_index = 0;
        self.loader_size_picker = true;
        Ok(())
    }

    /// The selected size of the library asset.
    pub fn size(&self) -> Option<GemSize> {
        let library = gem_library();
        let asset = library.asset(self.shape, self.cut)?;
        let sizes = asset.sizes_for_axis(self.loader_corner_to_corner);
        let index = self.size_index.min(sizes.len().saturating_sub(1));
        sizes.get(index).copied()
    }

    pub fn reset_builder(&mut self) {
        self.builder_mode = GemBuilderMode::Size;
        self.moved = [0.0; 3];
        self.rotation_deg = [0.0; 3];
        match self.tool {
            GemTool::Emerald => {
                self.dimensions = [8.0, 6.0, 4.2];
                self.corner_mm = 1.2;
                self.girdle_mm = 0.15;
            }
            GemTool::Baguette => {
                self.dimensions = [7.0, 3.5, 2.8];
                self.baguette_width_top_mm = 3.5;
                self.corner_mm = 0.0;
                self.girdle_mm = 0.12;
            }
            _ => {}
        }
    }

    /// The typed gem the session would commit. This is also the preview: computing it does not
    /// touch the document.
    pub fn spec(&self) -> Result<GemSpec> {
        if self.tool == GemTool::Positioner {
            return self
                .target_record
                .as_ref()
                .map(|record| record.spec.clone())
                .ok_or(Error::Invalid("gem positioner target is not a gem"));
        }
        if self.tool == GemTool::Custom && self.profile.is_none() {
            return Err(Error::Invalid("custom gem needs one closed curve"));
        }
        if self.tool == GemTool::Baguette
            && self.profile.is_none()
            && (self.baguette_width_top_mm - self.dimensions[1]).abs() > 1.0e-6
        {
            let [length, width_bottom, depth] = self.dimensions;
            let width_top = self.baguette_width_top_mm;
            if !length.is_finite()
                || !width_bottom.is_finite()
                || !width_top.is_finite()
                || !depth.is_finite()
                || length <= 0.05
                || width_bottom <= 0.05
                || width_top <= 0.05
                || width_bottom > length + 1.0e-9
                || width_top > length + 1.0e-9
            {
                return Err(Error::Invalid("tapered baguette dimensions"));
            }
            let half_length = length * 0.5;
            let profile = vec![
                [half_length, width_top * 0.5],
                [-half_length, width_bottom * 0.5],
                [-half_length, -width_bottom * 0.5],
                [half_length, -width_top * 0.5],
            ];
            let base = GemSpec::from_outer_dimensions(
                GemShape::Baguette,
                self.cut,
                length,
                width_bottom.max(width_top),
                depth,
            )?;
            let params = CustomGemParams {
                facet_count: base.facet_count.max(4),
                crown_angle_deg: base.crown_angle_deg,
                crown_height_mm: base.crown_height_mm,
                girdle_mm: self.girdle_mm,
                pavilion_depth_mm: base.pavilion_depth_mm,
                pavilion_rows: base.pavilion_rows,
                bulge: base.bulge,
            };
            let mut spec = GemSpec::from_profile(&profile, self.cut, &params)?;
            spec.shape = GemShape::Baguette;
            spec.cut = self.cut;
            spec.girdle_mm = self.girdle_mm;
            spec = spec.set_depth_mm(depth)?;
            spec.validate()?;
            return Ok(spec);
        }
        if let Some(profile) = &self.profile {
            let mut params = self.custom;
            params.girdle_mm = self.girdle_mm;
            let mut spec = GemSpec::from_profile(profile, self.cut, &params)?;
            spec.shape = self.shape;
            let dimensions = if self.keep_original {
                self.replace_spec.as_ref().map(|old| [old.length_mm, old.width_mm, old.depth_mm()])
                    .unwrap_or(self.dimensions)
            } else { self.dimensions };
            if (spec.length_mm - dimensions[0]).abs() > 1e-9 || (spec.width_mm - dimensions[1]).abs() > 1e-9 {
                spec = spec.set_girdle_mm(dimensions[0], dimensions[1])?;
            }
            let param_depth = spec.depth_mm();
            if (dimensions[2] - param_depth).abs() > 1.0e-9 {
                spec = spec.set_depth_mm(dimensions[2])?;
            }
            spec.validate()?;
            return Ok(spec);
        }
        if self.keep_original
            && let Some(old) = &self.replace_spec
        {
            let mut spec = GemSpec::from_outer_dimensions(
                self.shape,
                self.cut,
                old.length_mm,
                old.width_mm,
                old.depth_mm(),
            )?;
            spec.girdle_mm = old.girdle_mm;
            spec.corner_mm = old.corner_mm;
            spec = spec.set_depth_mm(old.depth_mm())?;
            spec.validate()?;
            return Ok(spec);
        }
        let asset = gem_library()
            .asset(self.shape, self.cut)
            .ok_or(Error::Invalid("gem shape for cut"))?;
        let [length, width, depth] = self.dimensions;
        let mut spec = GemSpec::from_outer_dimensions(self.shape, self.cut, length, width, depth)?;
        spec.facet_count = asset.facet_count;
        spec.pavilion_rows = asset.pavilion_rows;
        spec.bulge = asset.bulge;
        spec.girdle_mm = self.girdle_mm;
        if self.shape.default_corner_ratio() > 0.0 || self.corner_mm > 0.0 {
            spec.corner_mm = self.corner_mm;
        }
        // The typed depth is the total depth, so it must be re-split against the chosen girdle;
        // otherwise overriding the girdle thickness would silently change the total depth.
        spec = spec.set_depth_mm(depth)?;
        spec.validate()?;
        Ok(spec)
    }

    /// The built preview mesh of the session's current parameters.
    pub fn preview(&self) -> Result<GemMesh> {
        let mut spec = self.spec()?;
        // The positioner's Scale edits the committed spec; the preview must show the same size or
        // the overlay would disagree with the next Apply.
        if self.tool == GemTool::Positioner && (self.scale - 1.0).abs() > 1.0e-12 {
            spec = lamynus_core::gem_placement::scale_gem_spec(&spec, self.scale)?;
            spec.validate()?;
        }
        build_mesh(&spec)
    }

    /// One line describing the preview for the window.
    pub fn summary(&self) -> String {
        if self.tool == GemTool::Custom && self.profile.is_none() {
            return "Waiting for closed planar curve".to_owned();
        }
        if self.tool == GemTool::Positioner && self.target.is_none() {
            return "Waiting for gem selection".to_owned();
        }
        match self.preview() {
            Ok(mesh) => format!(
                "{:.2} x {:.2} x {:.2} mm · {:.2} mm3 · {}",
                mesh.extents_mm[0],
                mesh.extents_mm[1],
                mesh.extents_mm[2],
                mesh.volume_mm3,
                if mesh.closed { "closed" } else { "open" }
            ),
            Err(error) => format!("refused: {error}"),
        }
    }
}

/// The session preview in world space. Painting it never mutates the document.
#[derive(Debug, Clone, PartialEq)]
pub struct GemPreview {
    pub mesh: GemMesh,
    pub placement: Transform,
}

/// The F6 gem property editor state.
#[derive(Debug, Clone)]
pub struct GemPropertiesEditor {
    pub target: ObjectId,
    pub record: GemRecord,
    pub label: String,
    pub material: String,
    pub color: [u8; 4],
    pub layer: Option<LayerId>,
    pub length_mm: f64,
    pub width_mm: f64,
    pub depth_mm: f64,
    pub girdle_mm: f64,
    pub corner_mm: f64,
    /// How many placed instances share the definition (0 for a plain mesh entity).
    pub shared: usize,
    pub status: Option<String>,
}

impl GemPropertiesEditor {
    pub fn shared_definition(&self) -> bool {
        self.shared > 1
    }
    pub fn editable_geometry(&self) -> bool {
        self.shared == 0
    }
    pub fn summary(&self) -> String {
        format!(
            "{} · {} · {:.2} x {:.2} x {:.2} mm{}",
            self.label,
            self.material,
            self.length_mm,
            self.width_mm,
            self.depth_mm,
            if self.shared_definition() {
                " · used by several instances"
            } else {
                ""
            }
        )
    }
}

impl Controller {
    /// Route Matrix aliases and option macros to the same gem builder as the menu.
    pub(super) fn dispatch_shared_gem_basic(&mut self, input: &str) -> Option<Result<()>> {
        let text = input.trim().trim_start_matches('_');
        if let Some(feature) = command_name(text) { return Some(self.dispatch_gem(feature)); }
        let mut tokens = text.split_whitespace();
        let feature = command_name(tokens.next()?.trim_start_matches('_'))?;
        let tokens: Vec<_> = tokens.collect();
        Some((|| {
            if feature == PROPERTIES { return Err(Error::Invalid("gem properties macro option")); }
            for (index, token) in tokens.iter().enumerate() {
                if ["enter", "apply", "cancel", "esc", "exit"].iter().any(|word|
                    token.trim_start_matches('_').eq_ignore_ascii_case(word)) && index + 1 != tokens.len() {
                    return Err(Error::Invalid("gem macro command must be last"));
                }
            }
            self.dispatch_gem(feature)?;
            for token in tokens {
                let token = token.trim_start_matches('_');
                let option = token.split_once('=').map_or_else(|| token.to_owned(),
                    |(key, value)| format!("{key}={}", value.trim_start_matches('_')));
                if let Err(error) = self.gem_text(&option).unwrap_or(Err(Error::Invalid("gem macro option"))) {
                    self.gem_cancel();
                    return Err(error);
                }
            }
            Ok(())
        })())
    }

    /// Open the loader, a builder or the positioner. The caller has already checked
    /// `availability`; this method does the selection and transaction work.
    pub fn dispatch_gem(&mut self, feature: &str) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let feature = match feature {
            PALETTE_LOADER => LOADER,
            PALETTE_EMERALD => EMERALD,
            "BuilderBaguette" => BAGUETTE,
            PALETTE_POSITIONER => POSITIONER,
            other => other,
        };
        if feature == PROPERTIES {
            return self.open_gem_properties();
        }
        let tool = match feature {
            LOADER => GemTool::Loader,
            CUSTOM => GemTool::Custom,
            EMERALD => GemTool::Emerald,
            BAGUETTE => GemTool::Baguette,
            POSITIONER => GemTool::Positioner,
            _ => return Err(Error::Unsupported("gem command")),
        };
        if self.gem_editor.is_some() {
            return Err(Error::Busy);
        }
        let session = GemSession::new(tool, self)?;
        // The session is the preview; building it once proves the initial parameters are legal
        // when the tool already has its required source object.
        let waiting_for_pick = (tool == GemTool::Custom && session.profile.is_none())
            || (tool == GemTool::Positioner && session.target.is_none());
        if !waiting_for_pick {
            let _ = session.preview()?;
        }
        self.gem_session = Some(session);
        self.events.emit(
            crate::command_events::EventKind::Started,
            tool.command(),
            tool.title(),
            None,
        );
        Ok(())
    }

    /// The open gem tool, if any.
    pub fn gem_session(&self) -> Option<&GemSession> {
        self.gem_session.as_ref()
    }
    pub fn gem_session_mut(&mut self) -> Option<&mut GemSession> {
        self.gem_session.as_mut()
    }
    pub fn gem_editor(&self) -> Option<&GemPropertiesEditor> {
        self.gem_editor.as_ref()
    }
    pub fn gem_editor_mut(&mut self) -> Option<&mut GemPropertiesEditor> {
        self.gem_editor.as_mut()
    }
    /// Ephemeral preview of the open tool: no document object is created.
    pub fn gem_preview(&self) -> Result<GemMesh> {
        self.gem_session
            .as_ref()
            .ok_or(Error::Missing("gem session"))?
            .preview()
    }

    /// Cancel: the session is dropped and the document was never touched.
    pub fn gem_cancel(&mut self) -> bool {
        let Some(session) = self.gem_session.take() else {
            return false;
        };
        self.events.emit(
            crate::command_events::EventKind::Finished,
            session.tool.command(),
            "gem canceled",
            Some(crate::command_events::EventOutcome::Cancelled),
        );
        true
    }

    /// Apply the open tool as ONE transaction (Insert, or Geometry+Extensions for a replacement,
    /// or Placement/DefinitionInsert for the positioner).
    pub fn gem_apply(&mut self) -> Result<()> {
        let session = self
            .gem_session
            .clone()
            .ok_or(Error::Missing("gem session"))?;
        let result = if session.tool == GemTool::Positioner {
            self.apply_gem_positioner(&session)
        } else {
            self.apply_gem_spec(&session)
        };
        match result {
            Ok(()) => {
                self.gem_session = None;
                if !self.finish_gem_command(session.tool.command()) { return Ok(()); }
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    session.tool.command(),
                    "gem applied",
                    None,
                );
                Ok(())
            }
            Err(error) => {
                self.coordinator.prune_orphaned_brep_representations();
                self.gem_session = Some(session);
                Err(error)
            }
        }
    }

    fn apply_gem_spec(&mut self, session: &GemSession) -> Result<()> {
        let spec = session.spec()?;
        spec.validate()?;
        let mesh = build_mesh(&spec)?;
        if !mesh.closed {
            return Err(Error::Invalid("gem mesh open"));
        }
        let layer = session.layer.or_else(|| session.replace
            .and_then(|id| self.document().entities.get(&id)?.attributes.layer));
        let brep = session.brep && session.allows_brep();
        if let Some(target) = session.replace {
            let source = session.replace_source.ok_or(Error::Stale("gem replacement source"))?;
            if source.object != target { return Err(Error::Stale("gem replacement source")); }
            self.document().resolve(&source)?;
            let entity = self
                .document()
                .entities
                .get(&target)
                .ok_or(Error::Stale("gem replacement"))?;
            if matches!(entity.geometry, Geometry::Instance(_)) {
                return Err(Error::Invalid(
                    "gem instance geometry is owned by a definition",
                ));
            }
            self.ensure_layer_writable(entity.attributes.layer)?;
            self.ensure_layer_writable(layer)?;
            let mut record = GemRecord::new(spec.clone()).with_material(
                &spec.asset_key(),
                &session.material,
                material_color(&session.material).unwrap_or([180, 180, 180, 255]),
            );
            if let Some(old) = gem_record(entity) {
                record.gem_id = old.gem_id;
            } else {
                record.gem_id = GemId(entity.id);
            }
            let mut extensions = entity.extensions.clone();
            extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            #[cfg(feature = "occt-brep")]
            let (geometry, mut reservation, proof) = self.gem_geometry_with_attestation(mesh, brep)?;
            #[cfg(not(feature = "occt-brep"))]
            let (geometry, mut reservation) = self.gem_geometry_with_guard(mesh, brep)?;
            let mut mutations = vec![
                Mutation::Geometry {
                    source,
                    geometry,
                },
                Mutation::Extensions { source, extensions },
            ];
            if entity.attributes.layer != layer {
                let mut attributes = entity.attributes.clone();
                attributes.layer = layer;
                mutations.push(Mutation::Attributes { source, attributes });
            }
            self.commit_gem_with_guard("Gem reload", mutations, reservation.as_mut())?;
            #[cfg(feature = "occt-brep")]
            if let Some((proof, storage)) = proof {
                if let Err(error) = self.retain_published_brep_proof(target, proof, storage) {
                    self.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
                        &format!("Could not retain BRep save evidence: {error}"), None);
                }
            }
            Ok(())
        } else {
            self.ensure_layer_writable(layer)?;
            let mut record = GemRecord::new(spec.clone()).with_material(
                &spec.asset_key(),
                &session.material,
                material_color(&session.material).unwrap_or([180, 180, 180, 255]),
            );
            let positions = if session.points.is_empty() {
                std::slice::from_ref(&session.origin)
            } else {
                session.points.as_slice()
            };
            let mut mutations = Vec::with_capacity(positions.len());
            let mut reservations = Vec::new();
            #[cfg(feature = "occt-brep")]
            let mut proofs = Vec::new();
            for point in positions {
                // Each B-rep reservation must describe one exclusive source. Cloning an
                // admitted B-rep into a batch gives every mutation the same storage owner.
                #[cfg(feature = "occt-brep")]
                let (geometry, reservation, proof) = self.gem_geometry_with_attestation(mesh.clone(), brep)?;
                #[cfg(not(feature = "occt-brep"))]
                let (geometry, reservation) = self.gem_geometry_with_guard(mesh.clone(), brep)?;
                let mut entity = Entity::new(
                    format!("{} {}", spec.shape.label(), spec.cut.label()), geometry, layer,
                );
                entity.placement = builder_placement(*point, session)?;
                record.gem_id = GemId(entity.id);
                entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                #[cfg(feature = "occt-brep")]
                if let Some((proof, storage)) = proof { proofs.push((entity.id, proof, storage)); }
                mutations.push(Mutation::Insert { document: self.document, entity });
                reservations.extend(reservation);
            }
            self.commit_gem_with_guards(
                "Gem loader", mutations, (!reservations.is_empty()).then_some(reservations.as_mut_slice()),
            )?;
            #[cfg(feature = "occt-brep")]
            for (id, proof, storage) in proofs {
                if let Err(error) = self.retain_published_brep_proof(id, proof, storage) {
                    self.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
                        &format!("Could not retain BRep save evidence: {error}"), None);
                }
            }
            Ok(())
        }
    }

    fn apply_gem_positioner(&mut self, session: &GemSession) -> Result<()> {
        self.check_positioner_sources(session)?;
        if !session.positioner_snapshots.is_empty() { return self.apply_gem_positioner_copies(session); }
        if session.positioner_targets.len() > 1 { return self.apply_gem_positioner_group(session); }
        let target = session
            .target
            .ok_or(Error::Missing("gem positioner target"))?;
        let source = self.document().stamp(target)?;
        let entity = self
            .document()
            .entities
            .get(&target)
            .ok_or(Error::Stale("gem positioner target"))?
            .clone();
        if session.duplicate {
            let mut record = super::gem_placement::guide_gem_source(self, &entity)?
                .map(|(record, _)| record)
                .ok_or(Error::Invalid("gem positioner target is not a gem"))?;
            let placement = self.gem_positioner_group_delta(session)?.compose(entity.placement)?;
            if let Geometry::Instance(definition_id) = entity.geometry {
                let mut instance = Entity::new(format!("{} instance", record.spec.shape.label()),
                    Geometry::Instance(definition_id), entity.attributes.layer);
                instance.attributes = entity.attributes.clone();
                instance.placement = placement;
                record.gem_id = GemId(instance.id);
                instance.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                return self.commit_gem("Gem duplicate", vec![Mutation::Insert { document: self.document, entity: instance }]);
            }
            let mut definition_member = Entity::new(
                format!("{} {}", record.spec.shape.label(), record.spec.cut.label()),
                entity.geometry.clone(), None,
            );
            // The occurrence owns its placement/history links; copying those
            // onto a shared definition would attach them to every duplicate.
            definition_member.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            let definition = Definition::new(record.spec.asset_key(), vec![definition_member]);
            let definition_id = definition.id;
            let instance = Entity::new(
                format!("{} instance", record.spec.shape.label()),
                Geometry::Instance(definition_id),
                entity.attributes.layer,
            );
            let mut instance = instance;
            instance.attributes = entity.attributes.clone();
            instance.placement = placement;
            record.gem_id = GemId(instance.id);
            instance.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            let revision = self.document().revision;
            self.commit_gem(
                "Gem duplicate",
                vec![
                    Mutation::DefinitionInsert {
                        document: self.document,
                        expected_revision: revision,
                        definition: Box::new(definition),
                        instances: vec![instance],
                    },
                    Mutation::Geometry {
                        source,
                        geometry: Geometry::Instance(definition_id),
                    },
                    Mutation::Placement {
                        source,
                        placement: entity.placement,
                    },
                ],
            )
        } else {
            let mut placement = self.gem_placement(&entity.placement, session)?;
            if matches!(entity.geometry, Geometry::Instance(_)) && (session.scale - 1.0).abs() > 1.0e-12 {
                placement = self.gem_positioner_group_delta(session)?.compose(entity.placement)?;
            }
            let mut mutations = vec![Mutation::Placement { source, placement }];
            let mut reservation = None;
            #[cfg(feature = "occt-brep")]
            let mut source_proof = None;
            if !matches!(entity.geometry, Geometry::Instance(_)) && (session.scale - 1.0).abs() > 1.0e-12 {
                let mut record = gem_record_in(self.document(), target)
                    .ok_or(Error::Invalid("gem positioner target is not a gem"))?;
                record.spec = lamynus_core::gem_placement::scale_gem_spec(&record.spec, session.scale)?;
                if let Some(carat) = &mut record.carat {
                    *carat *= session.scale.powi(3);
                    if !carat.is_finite() { return Err(Error::Invalid("gem positioner carat")); }
                }
                let mut extensions = entity.extensions.clone();
                extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                let (geometry, definition, evidence) = super::gem_placement::scaled_splop_geometry(self, &entity.geometry, session.scale)?;
                if definition.is_some() { return Err(Error::Invalid("gem positioner source definition")); }
                #[cfg(feature = "occt-brep")]
                if let Some((guard, proof, storage)) = evidence {
                    reservation = Some(guard);
                    source_proof = Some((proof, storage));
                }
                #[cfg(not(feature = "occt-brep"))]
                let _ = evidence;
                mutations.push(Mutation::Geometry { source, geometry });
                mutations.push(Mutation::Extensions { source, extensions });
            }
            self.commit_gem_with_guard("Gem positioner", mutations, reservation.as_mut())?;
            #[cfg(feature = "occt-brep")]
            if let Some((proof, storage)) = source_proof {
                if let Err(error) = self.retain_published_brep_proof(target, proof, storage) {
                    self.events.emit(crate::command_events::EventKind::Warn, session.tool.command(),
                        &format!("Could not retain BRep save evidence: {error}"), None);
                }
            }
            Ok(())
        }
    }

    fn check_positioner_sources(&self, session: &GemSession) -> Result<()> {
        if self.document().revision != session.positioner_document_revision {
            return Err(Error::Stale("gem positioner source changed"));
        }
        for stamp in &session.positioner_targets { self.document().resolve(stamp)?; }
        Ok(())
    }

    /// Local frame of the first selected occurrence, with scale/shear removed.
    pub(crate) fn gem_positioner_axes(&self, session: &GemSession) -> Result<[[f64; 3]; 3]> {
        self.check_positioner_sources(session)?;
        let stamp = session.positioner_targets.first().ok_or(Error::Missing("gem positioner target"))?;
        let entity = self.document().resolve(stamp)?;
        let matrix = super::gem_placement::guide_gem_source(self, entity)?
            .ok_or(Error::Missing("gem positioner source"))?.1.0;
        let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
        let normalize = |v: [f64; 3]| -> Result<[f64; 3]> {
            let length = dot(v, v).sqrt();
            if !length.is_finite() || length <= 1e-12 { return Err(Error::Invalid("gem positioner basis")); }
            Ok(v.map(|value| value / length))
        };
        let x = normalize([matrix[0][0], matrix[1][0], matrix[2][0]])?;
        let raw_y = [matrix[0][1], matrix[1][1], matrix[2][1]];
        let projection = dot(x, raw_y);
        let y = normalize(std::array::from_fn(|i| raw_y[i] - x[i] * projection))?;
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if dot(z, [matrix[0][2], matrix[1][2], matrix[2][2]]) < 0. { z = z.map(|value| -value); }
        Ok([x, y, z])
    }

    fn gem_positioner_rotation(&self, session: &GemSession) -> Result<Transform> {
        let [x, y, z] = self.gem_positioner_axes(session)?;
        let basis = Transform([[x[0], y[0], z[0], 0.], [x[1], y[1], z[1], 0.],
            [x[2], y[2], z[2], 0.], [0., 0., 0., 1.]]);
        let inverse = lamynus_core::top11::inverse_affine(basis)?;
        basis.compose(GemInstance::transform([0.; 3], session.rotation_deg, 1.0)?)?.compose(inverse)
    }

    pub(crate) fn gem_positioner_group_delta(&self, session: &GemSession) -> Result<Transform> {
        self.check_positioner_sources(session)?;
        let center = session.origin;
        let rotation = self.gem_positioner_rotation(session)?;
        Transform::translation(session.moved).compose(Transform::translation(center))?
            .compose(rotation)?.compose(Transform::scale([session.scale; 3])?)?
            .compose(Transform::translation(center.map(|value| -value)))
    }

    fn gem_positioner_active_placements(&self, session: &GemSession) -> Result<Vec<Transform>> {
        self.check_positioner_sources(session)?;
        let delta = self.gem_positioner_group_delta(session)?;
        session.positioner_targets.iter().map(|stamp| {
            let base = self.document().resolve(stamp)?.placement;
            delta.compose(base)
        }).collect()
    }

    pub fn gem_positioner_add_copy(&mut self) -> Result<()> {
        let session = self.gem_session.as_ref().ok_or(Error::Missing("gem positioner"))?;
        if session.tool != GemTool::Positioner { return Err(Error::Invalid("gem positioner copy")); }
        let groups = session.positioner_snapshots.len().checked_add(1).ok_or(Error::Overflow("gem positioner copies"))?;
        let count = groups.checked_mul(session.positioner_targets.len()).ok_or(Error::Overflow("gem positioner copies"))?;
        if count as u64 > self.coordinator.limits().max_outputs
            || (count as u64).saturating_mul(std::mem::size_of::<Transform>() as u64) > self.coordinator.limits().max_bytes {
            return Err(Error::Budget("gem positioner copies"));
        }
        let positions = self.gem_positioner_active_placements(session)?;
        let session = self.gem_session.as_mut().expect("active gem positioner");
        session.duplicate = false;
        session.positioner_snapshots.push(positions);
        Ok(())
    }

    fn apply_gem_positioner_copies(&mut self, session: &GemSession) -> Result<()> {
        let active = self.gem_positioner_active_placements(session)?;
        let count = session.positioner_targets.len();
        if session.positioner_snapshots.iter().any(|snapshot| snapshot.len() != count) {
            return Err(Error::Invalid("gem positioner copy count"));
        }
        let mut mutations = Vec::new();
        for (index, stamp) in session.positioner_targets.iter().enumerate() {
            let entity = self.document().resolve(stamp)?.clone();
            self.ensure_layer_writable(entity.attributes.layer)?;
            let mut record = super::gem_placement::guide_gem_source(self, &entity)?
                .map(|(record, _)| record).ok_or(Error::Missing("gem positioner record"))?;
            let (definition_id, definition) = if let Geometry::Instance(id) = entity.geometry {
                (id, None)
            } else {
                let mut member = Entity::new(&entity.label, entity.geometry.clone(), None);
                member.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                let definition = Definition::new(record.spec.asset_key(), vec![member]);
                (definition.id, Some(definition))
            };
            let mut copies = Vec::with_capacity(session.positioner_snapshots.len());
            for placement in session.positioner_snapshots.iter().skip(1).map(|snapshot| snapshot[index]).chain(std::iter::once(active[index])) {
                let mut copy = Entity::new(&entity.label, Geometry::Instance(definition_id), entity.attributes.layer);
                copy.attributes = entity.attributes.clone();
                copy.placement = placement;
                record.gem_id = GemId(copy.id);
                copy.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                copies.push(copy);
            }
            if let Some(definition) = definition {
                mutations.push(Mutation::DefinitionInsert { document: self.document, expected_revision: self.document().revision,
                    definition: Box::new(definition), instances: copies });
                mutations.push(Mutation::Geometry { source: *stamp, geometry: Geometry::Instance(definition_id) });
            } else {
                mutations.extend(copies.into_iter().map(|entity| Mutation::Insert { document: self.document, entity }));
            }
            mutations.push(Mutation::Placement { source: *stamp, placement: session.positioner_snapshots[0][index] });
        }
        self.commit_gem("Gem positioner", mutations)
    }

    fn apply_gem_positioner_group(&mut self, session: &GemSession) -> Result<()> {
        let delta = self.gem_positioner_group_delta(session)?;
        let mut mutations = Vec::new();
        for stamp in &session.positioner_targets {
            let entity = self.document().resolve(stamp)?.clone();
            self.ensure_layer_writable(entity.attributes.layer)?;
            let placement = delta.compose(entity.placement)?;
            if !session.duplicate {
                mutations.push(Mutation::Placement { source: *stamp, placement });
                continue;
            }
            let mut record = super::gem_placement::guide_gem_source(self, &entity)?
                .map(|(record, _)| record).ok_or(Error::Missing("gem positioner record"))?;
            let (definition_id, definition) = if let Geometry::Instance(id) = entity.geometry {
                (id, None)
            } else {
                let mut member = Entity::new(&entity.label, entity.geometry.clone(), None);
                member.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                let definition = Definition::new(record.spec.asset_key(), vec![member]);
                (definition.id, Some(definition))
            };
            let mut copy = Entity::new(&entity.label, Geometry::Instance(definition_id), entity.attributes.layer);
            copy.attributes = entity.attributes.clone();
            copy.placement = placement;
            record.gem_id = GemId(copy.id);
            copy.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            if let Some(definition) = definition {
                mutations.push(Mutation::DefinitionInsert { document: self.document,
                    expected_revision: self.document().revision, definition: Box::new(definition), instances: vec![copy] });
                mutations.push(Mutation::Geometry { source: *stamp, geometry: Geometry::Instance(definition_id) });
            } else {
                mutations.push(Mutation::Insert { document: self.document, entity: copy });
            }
        }
        self.commit_gem("Gem positioner", mutations)
    }

    fn gem_placement(&self, base: &Transform, session: &GemSession) -> Result<Transform> {
        let center = session.origin;
        let rotation = self.gem_positioner_rotation(session)?;
        let to_origin = Transform::translation([-center[0], -center[1], -center[2]]);
        let back = Transform::translation(center);
        let rotated = back.compose(rotation)?.compose(to_origin)?.compose(*base)?;
        Transform::translation(session.moved).compose(rotated)
    }

    /// Build the committed body for a preview mesh. The kernel conversion owns the same authored
    /// boundary as the mesh, so a B-Rep gem is still described by one `GemRecord`; an open or
    /// non-manifold mesh is refused instead of being sealed.
    pub(super) fn gem_geometry(&self, mesh: GemMesh, brep: bool) -> Result<Geometry> {
        #[cfg(feature = "occt-brep")]
        if brep {
            let shape = lamynus_kernel::gem::gem_brep(&mesh, self.coordinator.limits())
                .map_err(|error| Error::Io(format!("gem B-Rep conversion: {error}")))?;
            return Ok(Geometry::Brep(self.coordinator.register_brep_candidate(shape)?));
        }
        #[cfg(not(feature = "occt-brep"))]
        let _ = brep;
        Ok(Geometry::Mesh(mesh.mesh))
    }
    pub(super) fn gem_geometry_with_guard(&self, mesh: GemMesh, brep: bool)
        -> Result<(Geometry, Option<lamynus_core::transaction::ExternalMemoryReservation>)> {
        #[cfg(feature = "occt-brep")]
        if brep {
            let shape = lamynus_kernel::gem::gem_brep(&mesh, self.coordinator.limits())
                .map_err(|error| Error::Io(format!("gem B-Rep conversion: {error}")))?;
            let (source, guard) = self.reserve_solid_candidate(shape)?;
            return Ok((Geometry::Brep(source), Some(guard)));
        }
        #[cfg(not(feature = "occt-brep"))]
        let _ = brep;
        Ok((Geometry::Mesh(mesh.mesh), None))
    }

    #[cfg(feature = "occt-brep")]
    pub(super) fn gem_geometry_with_attestation(&self, mesh: GemMesh, brep: bool)
        -> Result<(Geometry, Option<lamynus_core::transaction::ExternalMemoryReservation>,
            Option<(lamynus_kernel::brep::TopologyAttestation, lamynus_core::transaction::ExternalMemoryReservation)>)> {
        if !brep { return Ok((Geometry::Mesh(mesh.mesh), None, None)); }
        let shape = lamynus_kernel::gem::gem_brep(&mesh, self.coordinator.limits())
            .map_err(|error| Error::Io(format!("gem B-Rep conversion: {error}")))?;
        let (source, guard, proof, storage) = self.reserve_attested_brep_candidate(shape)?;
        Ok((Geometry::Brep(source), Some(guard), Some((proof, storage))))
    }

    /// The session preview in world space: the mesh, its placement and nothing written to the
    /// document. The viewport overlay paints this so the loader/positioner show the gem before Apply.
    pub fn gem_world_preview(&self) -> Option<GemPreview> {
        let session = self.gem_session.as_ref()?;
        if let Some(target) = session.replace {
            let source = session.replace_source.as_ref()?;
            if source.object != target || self.document().resolve(source).is_err() { return None; }
        }
        let mesh = session.preview().ok()?;
        let placement = if let Some(target) = session.target {
            let entity = self.document().entities.get(&target)?;
            self.check_positioner_sources(session).ok()?;
            if session.positioner_targets.len() > 1 {
                self.gem_positioner_group_delta(session).ok()?.compose(entity.placement).ok()?
            } else {
                self.gem_placement(&entity.placement, session).ok()?
            }
        } else if let Some(replace) = session.replace {
            self.document().entities.get(&replace)?.placement
        } else {
            builder_placement(session.origin, session).ok()?
        };
        Some(GemPreview { mesh, placement })
    }

    /// The layer the next gem routes to: an explicitly chosen Gem layer wins, then the Gem 01
    /// preset, then the document's current layer. This is the L3-007 layer default.
    pub fn gem_layer(&self) -> Result<Option<LayerId>> {
        let gem_slot = PresetSlot::new(5).map_err(|_| Error::Invalid("gem layer slot"))?;
        if let Some(current) = self.document().current_layer
            && let Some(layer) = self.document().layers.get(&current)
            && layer.preset_slot.is_some_and(|slot| {
                crate::layer_command::group(slot) == crate::layer_command::group(gem_slot)
            })
        {
            return Ok(Some(current));
        }
        if let Some(id) = self.layer_id(gem_slot) {
            return Ok(Some(id));
        }
        Ok(self.document().current_layer)
    }

    pub(super) fn ensure_layer_writable(&self, layer: Option<LayerId>) -> Result<()> {
        let Some(id) = layer else {
            return Ok(());
        };
        let Some(layer) = self.document().layers.get(&id) else {
            return Ok(());
        };
        if layer.locked {
            return Err(Error::Invalid("gem layer locked"));
        }
        if !layer.visible {
            return Err(Error::Invalid("gem layer hidden"));
        }
        Ok(())
    }

    pub(super) fn commit_gem(&mut self, name: &str, mutations: Vec<Mutation>) -> Result<()> {
        self.commit_gem_with_guard(name, mutations, None)
    }
    fn commit_gem_with_guard(&mut self, name: &str, mutations: Vec<Mutation>,
        reservation: Option<&mut lamynus_core::transaction::ExternalMemoryReservation>) -> Result<()> {
        self.commit_gem_with_guards(name, mutations, reservation.map(std::slice::from_mut))
    }
    pub(super) fn commit_gem_with_guards(&mut self, name: &str, mutations: Vec<Mutation>,
        reservations: Option<&mut [lamynus_core::transaction::ExternalMemoryReservation]>) -> Result<()> {
        let result = self.commit_gem_inner(name, mutations, reservations);
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }
    fn commit_gem_inner(&mut self, name: &str, mut mutations: Vec<Mutation>,
        reservations: Option<&mut [lamynus_core::transaction::ExternalMemoryReservation]>) -> Result<()> {
        if mutations.is_empty() {
            return Ok(());
        }
        if self.gem_session().and_then(|session| session.layer).is_none() {
            self.route_gem_inserts(&mut mutations, &Default::default())?;
        }
        if self.source_mutations_update_join_history(&mutations)
            && (self.gem_edits.is_some() || self.gem_placement.is_some()) {
            if reservations.is_some() { return Err(Error::Unsupported("History update for reserved gem geometry")); }
            // The worker normally rejects concurrent commands. Suspend the
            // owning panel just while scheduling; its Apply caller closes it
            // only after the job was successfully accepted.
            let edits = self.gem_edits.take();
            let placement = self.gem_placement.take();
            let result = self.request_join_history_edit_worker(TransactionRequest::new(name, mutations));
            self.gem_edits = edits;
            self.gem_placement = placement;
            return result;
        }
        let old_scene = self.scene.as_ref().ok_or(Error::Missing("gem scene"))?;
        if old_scene.epoch != self.coordinator.epoch() {
            return Err(Error::Stale("gem scene"));
        }
        let held = self.scene_cache_usage()?;
        let request = TransactionRequest::new(name, mutations);
        let prepared = match reservations {
            Some(guards) => self.coordinator.prepare_with_reserved_brep_mutations(request, held, guards)?,
            None => self.coordinator.prepare_with_held_usage(request, held)?,
        };
        self.commit_with_candidate_scene(prepared, held)?;
        Ok(())
    }

    /// Sample a closed planar curve entity into the custom builder's profile.
    pub(super) fn profile_from_entity(&self, id: ObjectId) -> Result<Vec<[f64; 2]>> {
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Stale("custom gem profile"))?;
        let Geometry::Curve(curve) = &entity.geometry else {
            return Err(Error::Invalid("custom gem needs a curve"));
        };
        let points = curve_ops::sample_curve(curve, 64, self.coordinator.limits())?;
        let mut world = Vec::with_capacity(points.len());
        for point in &points {
            world.push(entity.placement.point(*point)?);
        }
        let z = world[0][2];
        if world.iter().any(|p| (p[2] - z).abs() > 1.0e-6) {
            return Err(Error::Invalid("custom gem profile must be planar"));
        }
        let scale = world
            .iter()
            .map(|p| p[0].abs().max(p[1].abs()))
            .fold(0.0_f64, f64::max)
            .max(1.0);
        let first = world[0];
        let last = world[world.len() - 1];
        if (first[0] - last[0]).hypot(first[1] - last[1]) > 1.0e-6 * scale {
            return Err(Error::Invalid("custom gem profile is not closed"));
        }
        let mut profile: Vec<[f64; 2]> = world.iter().map(|point| [point[0], point[1]]).collect();
        profile.pop();
        lamynus_core::gem::validate_profile(&profile)?;
        Ok(profile)
    }

    /// Sample the single selected closed planar curve into the custom builder's profile.
    pub(super) fn selected_profile(&self) -> Result<Vec<[f64; 2]>> {
        let selection = self.selected_ordered();
        let id = match selection.as_slice() {
            [id] => *id,
            _ => return Err(Error::Invalid("custom gem needs one closed curve")),
        };
        self.profile_from_entity(id)
    }

    pub fn gem_needs_viewport_pick(&self) -> Option<GemTool> {
        let session = self.gem_session.as_ref()?;
        match session.tool {
            GemTool::Custom if session.profile.is_none() => Some(GemTool::Custom),
            GemTool::Positioner if session.target.is_none() => Some(GemTool::Positioner),
            _ => None,
        }
    }

    pub fn gem_custom_pick_curve(&mut self, id: ObjectId) -> Result<()> {
        let profile = self.profile_from_entity(id)?;
        let session = self
            .gem_session
            .as_mut()
            .filter(|s| s.tool == GemTool::Custom)
            .ok_or(Error::Missing("custom gem session"))?;
        session.load_custom_profile(profile)
    }

    pub fn gem_positioner_pick_gem(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self
            .gem_session
            .clone()
            .filter(|s| s.tool == GemTool::Positioner)
            .ok_or(Error::Missing("gem positioner session"))?;
        session.load_positioner_targets(self, &[id])?;
        self.gem_session = Some(session);
        Ok(())
    }

    /// Open the F6 Gem Properties editor for the single selected gem.
    pub fn open_gem_properties(&mut self) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let selection = self.selected_ordered();
        let id = match selection.as_slice() {
            [id] => *id,
            _ => return Err(Error::Invalid("gem properties needs one gem")),
        };
        let entity = self
            .document()
            .entities
            .get(&id)
            .ok_or(Error::Stale("gem properties target"))?
            .clone();
        let record = gem_record_in(self.document(), id)
            .ok_or(Error::Invalid("gem properties needs a gem"))?;
        self.ensure_layer_writable(entity.attributes.layer)?;
        let shared = match entity.geometry {
            Geometry::Instance(definition) => instance_count(self.document(), definition),
            _ => 0,
        };
        self.gem_editor = Some(GemPropertiesEditor {
            target: id,
            label: entity.label.clone(),
            material: record.material.clone(),
            color: record.color,
            layer: entity.attributes.layer,
            length_mm: record.spec.length_mm,
            width_mm: record.spec.width_mm,
            depth_mm: record.spec.depth_mm(),
            girdle_mm: record.spec.girdle_mm,
            corner_mm: record.spec.corner_mm,
            record,
            shared,
            status: None,
        });
        Ok(())
    }

    /// Apply the property editor in one transaction: label, colour/material, layer and (when the
    /// gem is not shared) the regenerated mesh.
    pub fn gem_properties_apply(&mut self) -> Result<()> {
        let editor = self
            .gem_editor
            .clone()
            .ok_or(Error::Missing("gem properties editor"))?;
        if editor.label.trim().is_empty() {
            return Err(Error::Invalid("gem label"));
        }
        if editor.material.trim().is_empty() {
            return Err(Error::Invalid("gem material"));
        }
        if editor.shared_definition() {
            return Err(Error::Invalid("shared gem definition"));
        }
        self.ensure_layer_writable(editor.layer)?;
        let source = self.document().stamp(editor.target)?;
        let entity = self
            .document()
            .entities
            .get(&editor.target)
            .ok_or(Error::Stale("gem properties target"))?
            .clone();
        let geometry_changed = (editor.length_mm - editor.record.spec.length_mm).abs() > 1.0e-9
            || (editor.width_mm - editor.record.spec.width_mm).abs() > 1.0e-9
            || (editor.depth_mm - editor.record.spec.depth_mm()).abs() > 1.0e-9
            || (editor.girdle_mm - editor.record.spec.girdle_mm).abs() > 1.0e-9
            || (editor.corner_mm - editor.record.spec.corner_mm).abs() > 1.0e-9;
        let mut record = editor.record.clone();
        record.material = editor.material.clone();
        record.color = editor.color;
        let mut mutations = Vec::with_capacity(4);
        let mut reservation = None;
        #[cfg(feature = "occt-brep")]
        let mut brep_proof = None;
        if geometry_changed {
            if matches!(entity.geometry, Geometry::Instance(_)) {
                return Err(Error::Invalid(
                    "gem instance geometry is owned by a definition",
                ));
            }
            let mut spec = record.spec.clone();
            spec = spec.set_girdle_mm(editor.length_mm, editor.width_mm)?;
            spec.girdle_mm = editor.girdle_mm;
            spec.corner_mm = editor.corner_mm;
            spec = spec.set_depth_mm(editor.depth_mm)?;
            spec.validate()?;
            record.spec = spec;
            let mesh = build_mesh(&record.spec)?;
            let keep_brep = matches!(&entity.geometry, Geometry::Brep(_));
            #[cfg(feature = "occt-brep")]
            let (geometry, guard, proof) = self.gem_geometry_with_attestation(mesh, keep_brep)?;
            #[cfg(not(feature = "occt-brep"))]
            let (geometry, guard) = self.gem_geometry_with_guard(mesh, keep_brep)?;
            reservation = guard;
            #[cfg(feature = "occt-brep")]
            {
                brep_proof = proof;
            }
            mutations.push(Mutation::Geometry { source, geometry });
        }
        let mut extensions = entity.extensions.clone();
        extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
        mutations.push(Mutation::Extensions { source, extensions });
        let mut attributes = entity.attributes.clone();
        attributes.layer = editor.layer;
        attributes.color = Some(editor.color);
        if attributes != entity.attributes {
            mutations.push(Mutation::Attributes { source, attributes });
        }
        if editor.label != entity.label {
            mutations.push(Mutation::Label {
                source,
                label: editor.label.clone(),
            });
        }
        self.commit_gem_with_guard("Gem properties", mutations, reservation.as_mut())?;
        #[cfg(feature = "occt-brep")]
        if let Some((proof, storage)) = brep_proof {
            if let Err(error) = self.retain_published_brep_proof(editor.target, proof, storage) {
                self.events.emit(
                    crate::command_events::EventKind::Warn,
                    PROPERTIES,
                    &format!("Could not retain BRep save evidence: {error}"),
                    None,
                );
            }
        }
        // A property edit is one command: once committed the editor closes, so the panel never
        // keeps the controller busy and Undo is immediately available.
        self.gem_editor = None;
        Ok(())
    }

    pub fn gem_properties_close(&mut self) {
        self.gem_editor = None;
    }

    pub fn gem_loader_accepts_point(&self) -> bool {
        self.gem_session.as_ref().is_some_and(|session|
            matches!(session.tool, GemTool::Loader | GemTool::Emerald | GemTool::Baguette)
                && session.replace.is_none())
    }

    pub fn gem_loader_point(&mut self, point: Point3) -> Result<()> {
        if !self.gem_loader_accepts_point() || !point.iter().all(|coordinate| coordinate.is_finite()) {
            return Err(Error::Invalid("gem loader point"));
        }
        let limit = self.coordinator.limits().max_outputs;
        let session = self.gem_session.as_mut().expect("active loader");
        if session.points.len() as u64 >= limit {
            return Err(Error::Budget("gem loader points"));
        }
        session.points.push(point);
        Ok(())
    }

    /// Command-line / Enter handling for an open gem tool. `None` means no gem tool is open.
    pub fn gem_text(&mut self, text: &str) -> Option<Result<()>> {
        self.gem_session.as_ref()?;
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty() || lower == "apply" || lower == "enter" {
            return Some(self.gem_apply());
        }
        if lower == "cancel" || lower == "esc" || lower == "exit" {
            self.gem_cancel();
            return Some(Ok(()));
        }
        if lower == "reset"
            && matches!(
                self.gem_session.as_ref().map(|s| s.tool),
                Some(GemTool::Emerald | GemTool::Baguette)
            )
        {
            if let Some(session) = self.gem_session.as_mut() {
                session.reset_builder();
            }
            return Some(Ok(()));
        }
        if matches!(lower.as_str(), "+" | "add") && self.gem_session.as_ref()?.tool == GemTool::Positioner {
            return Some(self.gem_positioner_add_copy());
        }
        if lower == "onsurface" && self.gem_session.as_ref()?.tool == GemTool::Loader {
            let source = self.gem_session.take().expect("active loader");
            let result = source.spec().and_then(|spec| {
                self.dispatch_gem_placement(super::gem_placement::ON_SURFACE)?;
                self.gem_surface_set_gem(spec, source.material.clone());
                Ok(())
            });
            if result.is_err() {
                self.gem_session = Some(source);
            }
            return Some(result);
        }
        if self.gem_loader_accepts_point() {
            if matches!(lower.as_str(), "u" | "undo") {
                self.gem_session.as_mut()?.points.pop();
                return Some(Ok(()));
            }
            if trimmed.contains(',') && !trimmed.contains('=') {
                return Some(parse_point(trimmed).and_then(|point| self.gem_loader_point(point)));
            }
        }
        if let Some(result) = self.gem_option(trimmed) {
            return Some(result);
        }
        Some(Err(Error::Invalid("gem option")))
    }

    fn gem_option(&mut self, text: &str) -> Option<Result<()>> {
        let (key, value) = text.split_once('=')?;
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        let mut session = self.gem_session.clone()?;
        let result = (|| -> Result<()> {
            // A round loader stone has a single diameter. Use the same
            // size/depth calculation for the dial and either dimension.
            let option = if session.tool == GemTool::Loader && session.shape.is_round()
                && session.profile.is_none() && matches!(key.as_str(), "length" | "width")
                && (key != "width" || parse_mm(value)? != 0.0)
            {
                "size"
            } else {
                key.as_str()
            };
            match option {
                "shape" => {
                    let shape = GemShape::from_tag(value)?;
                    if !session.cut.shapes().contains(&shape) {
                        return Err(Error::Invalid("gem shape for cut"));
                    }
                    if session.tool == GemTool::Loader {
                        session.select_loader_asset(session.cut, shape);
                    } else {
                        session.shape = shape;
                        session.size_index = 0;
                        session.corner_mm = shape.default_corner_ratio()
                            * session.dimensions[1].min(session.dimensions[0]);
                    }
                }
                "cut" => {
                    let (cut, shape) = if session.tool == GemTool::Loader {
                        loader_cut(value, session.cut, session.shape)?
                    } else {
                        let cut = GemCut::from_tag(value)?;
                        (cut, if cut.shapes().contains(&session.shape) { session.shape } else { cut.shapes()[0] })
                    };
                    if session.tool == GemTool::Loader {
                        session.select_loader_asset(cut, shape);
                    } else {
                        session.cut = cut;
                        session.shape = shape;
                        session.size_index = 0;
                        session.size_page = 1;
                    }
                    session.loader_size_picker = false;
                }
                "size" => {
                    let value = value.trim_end_matches("mm").trim();
                    let (length, width) = match value.split_once(['x', 'X', '×']) {
                        Some((length, width)) => (
                            length
                                .trim()
                                .parse::<f64>()
                                .map_err(|_| Error::Invalid("gem size"))?,
                            width
                                .trim()
                                .parse::<f64>()
                                .map_err(|_| Error::Invalid("gem size"))?,
                        ),
                        None => {
                            let diameter = value
                                .parse::<f64>()
                                .map_err(|_| Error::Invalid("gem size"))?;
                            (diameter * session.shape.default_aspect(), diameter)
                        }
                    };
                    // Custom dimensions use the same reference depth ratio as the presets.
                    let asset = gem_library()
                        .asset(session.shape, session.cut)
                        .ok_or(Error::Invalid("gem shape for cut"))?;
                    let sizes = asset.sizes_for_axis(session.loader_corner_to_corner);
                    let index = sizes
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            let da = (a.length_mm - length).abs() + (a.width_mm - width).abs();
                            let db = (b.length_mm - length).abs() + (b.width_mm - width).abs();
                            da.total_cmp(&db)
                        })
                        .map(|(index, _)| index)
                        .unwrap_or(0);
                    let size = sizes[index];
                    session.select_loader_size(asset, index);
                    let depth = if session.loader_corner_to_corner && asset.has_corner_to_corner_sizes() {
                        length * (size.depth_mm / size.length_mm)
                    } else {
                        width * (size.depth_mm / size.width_mm)
                    };
                    session.dimensions = [length, width, depth];
                }
                "custom" if session.tool == GemTool::Loader => session.load_custom_style(value)?,
                "percentage" | "percent" if session.tool == GemTool::Loader => {
                    let percent = parse_mm(value.trim_end_matches('%'))?;
                    let alternate = session.loader_corner_to_corner
                        && gem_library().asset(session.shape, session.cut)
                            .is_some_and(GemAsset::has_corner_to_corner_sizes);
                    let span = session.dimensions[usize::from(!alternate)];
                    session.dimensions[2] = span * percent / 100.0;
                }
                "length" => {
                    session.dimensions[0] = parse_mm(value)?;
                }
                "width" => {
                    let width = parse_mm(value)?;
                    let was_straight = session.tool == GemTool::Baguette
                        && (session.baguette_width_top_mm - session.dimensions[1]).abs() <= 1.0e-6;
                    session.dimensions[1] = if width == 0.0 && session.tool == GemTool::Loader {
                        session.dimensions[0] / session.shape.default_aspect()
                    } else { width };
                    if was_straight {
                        session.baguette_width_top_mm = session.dimensions[1];
                    }
                }
                "widthbottom" | "width_bottom" if session.tool == GemTool::Baguette => {
                    session.dimensions[1] = parse_mm(value)?;
                }
                "widthtop" | "width_top" if session.tool == GemTool::Baguette => {
                    session.baguette_width_top_mm = parse_mm(value)?;
                }
                "depth" => {
                    session.dimensions[2] = parse_mm(value)?;
                }
                "girdle" => {
                    session.girdle_mm = parse_mm(value)?;
                }
                "corner" => {
                    session.corner_mm = parse_mm(value)?;
                }
                "keeporiginal" | "keep_original" | "keep original size" => {
                    session.keep_original = parse_bool(value)?;
                }
                "material" => {
                    if material_color(value).is_none() {
                        return Err(Error::Invalid("gem material"));
                    }
                    session.material = value.to_ascii_lowercase();
                }
                "facetcount" | "facets" => {
                    session.custom.facet_count = value
                        .parse()
                        .map_err(|_| Error::Invalid("gem facet count"))?;
                }
                "crownangle" => {
                    session.custom.crown_angle_deg = parse_mm(value)?;
                }
                "crownheight" => {
                    session.custom.crown_height_mm = parse_mm(value)?;
                }
                "paviliondepth" => {
                    session.custom.pavilion_depth_mm = parse_mm(value)?;
                }
                "pavilionrows" => {
                    session.custom.pavilion_rows = value
                        .parse()
                        .map_err(|_| Error::Invalid("gem pavilion rows"))?;
                }
                "bulge" => {
                    session.custom.bulge = parse_mm(value)?;
                }
                "move" => {
                    session.moved = parse_point(value)?;
                }
                "rotate" => {
                    session.rotation_deg = parse_point(value)?;
                }
                "scale" => {
                    session.scale = parse_mm(value)?;
                }
                "duplicate" => {
                    let duplicate = parse_bool(value)?;
                    if duplicate && !session.positioner_snapshots.is_empty() {
                        return Err(Error::Invalid("use + to add another positioner copy"));
                    }
                    session.duplicate = duplicate;
                }
                "origin" => {
                    session.origin = parse_point(value)?;
                }
                "brep" => {
                    let brep = parse_bool(value)?;
                    if brep && session.shape == GemShape::DustMarquire {
                        return Err(Error::Unsupported("Dust Marquire uses a mesh body"));
                    }
                    session.brep = brep;
                }
                "layer" => {
                    let layer = self.document().layers
                        .values()
                        .find(|layer| layer.name.eq_ignore_ascii_case(value))
                        .ok_or(Error::Invalid("gem layer"))?;
                    if layer.locked {
                        return Err(Error::Invalid("gem layer locked"));
                    }
                    session.layer = Some(layer.id);
                }
                _ => return Err(Error::Invalid("gem option")),
            }
            // Every accepted option must still describe a legal gem: preview it now, so the
            // command line refuses a bad value instead of accepting it and failing at Apply.
            if session.tool != GemTool::Positioner {
                session.spec()?;
            }
            Ok(())
        })();
        if result.is_ok() {
            self.gem_session = Some(session);
        }
        Some(result)
    }

    /// The prompt of the open gem tool, or `None` when no gem tool is open.
    pub fn gem_prompt(&self) -> Option<String> {
        let session = self.gem_session.as_ref()?;
        let spec = session.spec().ok();
        let suffix = match spec {
            Some(spec) => format!(
                "{} {:.2}x{:.2}x{:.2} mm",
                spec.shape.label(),
                spec.length_mm,
                spec.width_mm,
                spec.depth_mm()
            ),
            None => "refused".to_owned(),
        };
        Some(match session.tool {
            GemTool::Loader => format!(
                "Gem Loader [{} · {} · {}] (Enter=Apply, Shape=, Cut=, Size=, Length=, Width=, Depth=, Percentage=, KeepOriginal=, OnSurface): ",
                session.cut.label(),
                suffix,
                session.size().map(|size| size.label()).unwrap_or_default()
            ),
            GemTool::Custom if session.profile.is_none() => {
                "Custom Gem: select a closed planar curve in the viewport (Esc=Cancel): ".to_owned()
            }
            GemTool::Custom => format!(
                "Custom Gem [{} · {} facets] (Enter=Apply, CrownAngle=, FacetCount=, Bulge=): ",
                suffix, session.custom.facet_count
            ),
            GemTool::Emerald => format!(
                "Emerald Builder [{}] (Enter=Apply, Length=, Width=, Corner=, Depth=, Girdle=, Move=x,y,z, Rotate=x,y,z, Reset){}: ",
                suffix, if session.replace.is_none() { " Pick point or Enter" } else { "" }
            ),
            GemTool::Baguette => format!(
                "Baguette Builder [{}] (Enter=Apply, Length=, WidthBottom=, WidthTop=, Depth=, Girdle=, Move=x,y,z, Rotate=x,y,z, Reset){}: ",
                suffix, if session.replace.is_none() { " Pick point or Enter" } else { "" }
            ),
            GemTool::Positioner if session.target.is_none() => {
                "Gem Positioner (MSR): select a gem in the viewport (Esc=Cancel): ".to_owned()
            }
            GemTool::Positioner => format!(
                "Gem Positioner [move {:?} rotate {:?}] (Enter=Apply, +=Add copy, Move=x,y,z, Rotate=x,y,z, Scale=, Duplicate=Yes): ",
                session.moved, session.rotation_deg
            ),
        })
    }
}

pub(crate) fn builder_placement(point: Point3, session: &GemSession) -> Result<Transform> {
    if matches!(session.tool, GemTool::Emerald | GemTool::Baguette) {
        let position = [
            point[0] + session.moved[0],
            point[1] + session.moved[1],
            point[2] + session.moved[2],
        ];
        GemInstance::transform(position, session.rotation_deg, 1.0)
    } else {
        Ok(Transform::translation(point))
    }
}

fn parse_mm(value: &str) -> Result<f64> {
    let value = value.trim_end_matches("mm").trim();
    let number: f64 = value.parse().map_err(|_| Error::Invalid("gem number"))?;
    if !number.is_finite() {
        return Err(Error::Invalid("gem number"));
    }
    Ok(number)
}

fn parse_bool(value: &str) -> Result<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "yes" | "true" | "on" | "1" => Ok(true),
        "no" | "false" | "off" | "0" => Ok(false),
        _ => Err(Error::Invalid("gem flag")),
    }
}

fn parse_point(value: &str) -> Result<Point3> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != 3 {
        return Err(Error::Invalid("gem point"));
    }
    let mut point = [0.0; 3];
    for (axis, part) in parts.iter().enumerate() {
        point[axis] = parse_mm(part)?;
    }
    Ok(point)
}

/// The definition a gem instance belongs to, if it is an instance.
pub fn instance_definition(entity: &Entity) -> Option<DefinitionId> {
    match entity.geometry {
        Geometry::Instance(definition) => Some(definition),
        _ => None,
    }
}

/// A gem entity's own payload plus the payload of its definition member, which is what the
/// property editor and the positioner read.
pub fn entity_record(document: &lamynus_core::model::Document, entity: &Entity) -> Option<GemRecord> {
    gem_record(entity).or_else(|| match entity.geometry {
        Geometry::Instance(definition) => document
            .definitions
            .get(&definition)
            .and_then(|definition| definition.members.iter().find_map(gem_record)),
        _ => None,
    })
}

/// The extension map with `lamynus.gem` replaced, preserving every other slot.
pub fn with_gem_extension(
    entity: &Entity,
    record: &GemRecord,
) -> Result<BTreeMap<String, lamynus_core::model::Extension>> {
    let mut extensions = entity.extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
    Ok(extensions)
}

/// The stamp of one gem, for a caller that composes its own transaction.
pub fn gem_source(document: &lamynus_core::model::Document, id: ObjectId) -> Result<SourceStamp> {
    document.stamp(id)
}
