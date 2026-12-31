// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::{
    Error, Result,
    budget::{Limits, Usage, name},
    geometry::{Geometry, Transform, Unit},
    identity::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod entity_wire;
pub(crate) use entity_wire::{creation_order, CREATION_ORDER_SLOT};

/// Scratch for a caller-admitted storage inventory. It is not document state.
#[derive(Default)]
pub(crate) struct BrepStorageIndex {
    source: BTreeSet<usize>, display: BTreeSet<usize>, topology: BTreeSet<usize>,
    native_source: BTreeSet<usize>, native_display: BTreeSet<usize>,
}
impl BrepStorageIndex {
    pub(crate) fn scratch_usage(breps: usize, native: usize, limits: &Limits) -> Result<Usage> {
        let mut usage = Usage::default();
        for count in [breps, breps, breps, native, native] {
            if count != 0 { usage.add(Usage::btree::<usize, ()>(count)?, limits)?; }
        }
        Ok(usage)
    }
    fn clear(&mut self) {
        self.source.clear(); self.display.clear(); self.topology.clear();
        self.native_source.clear(); self.native_display.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attributes {
    pub layer: Option<LayerId>,
    pub visible: bool,
    #[serde(default, skip_serializing_if = "not_hidden")]
    pub hidden: bool,
    pub selectable: bool,
    pub locked: bool,
    pub color: Option<[u8; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<LinePatternId>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub line_pattern_source: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialId>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub material_source: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_color: Option<[u8; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_weight_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_color_source: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_weight_source: Option<u32>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub display_order: i32,
    #[serde(default = "model_space", skip_serializing_if = "is_model_space")]
    pub space: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport_id: Option<ViewportId>,
}
fn is_zero_i32(value: &i32) -> bool {
    *value == 0
}
fn model_space() -> u32 {
    1
}
fn is_model_space(value: &u32) -> bool {
    *value == 1
}
fn not_hidden(value: &bool) -> bool {
    !*value
}
fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}
#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub id: ObjectId,
    pub label: String,
    pub generation: u64,
    pub geometry_revision: u64,
    pub attributes_revision: u64,
    /// Document revision and insertion index assigned by a committed creation.
    /// Imported or older records may carry no known creation order.
    pub creation_order: Option<[u64; 2]>,
    pub geometry: Geometry,
    pub placement: Transform,
    pub attributes: Attributes,
    /// Versioned jewellery semantic slots (LAMYNUS-L3-01-03-009). Optional and
    /// additive: an entity without extensions stays byte-identical on save.
    pub extensions: BTreeMap<String, Extension>,
}
impl Entity {
    pub fn new(
        label: impl Into<String>,
        geometry: Geometry,
        layer: impl Into<Option<LayerId>>,
    ) -> Self {
        let layer = layer.into();
        // Matrix9 geometry colour: unlayered authored geometry draws in the branded green.
        let color = if layer.is_none() {
            Some([0, 130, 85, 255])
        } else {
            None
        };
        Self {
            id: ObjectId::new(),
            label: label.into(),
            generation: 1,
            geometry_revision: 1,
            attributes_revision: 1,
            creation_order: None,
            geometry,
            placement: Transform::identity(),
            attributes: Attributes {
                layer,
                visible: true,
                hidden: false,
                selectable: true,
                locked: false,
                color,
                line_pattern: None,
                line_pattern_source: 0,
                material: None,
                material_source: 0,
                plot_color: None,
                plot_weight_mm: None,
                plot_color_source: None,
                plot_weight_source: None,
                display_order: 0,
                space: 1,
                viewport_id: None,
            },
            extensions: BTreeMap::new(),
        }
    }
    pub fn extension(&self, slot: &str) -> Option<&Extension> {
        self.extensions.get(slot)
    }
    /// The geometry revision plus its owning object is the display handle a
    /// renderer or picker caches; it is typed so a retired object can never be
    /// read as a live one.
    pub fn geometry_handle(&self) -> GeometryHandle {
        GeometryHandle {
            object: self.id,
            generation: self.generation,
            geometry_revision: self.geometry_revision,
        }
    }
}

/// Extension slots are namespaced names; the name is the persistence key and
/// the identity of the slot. Known slots keep their documented meaning, unknown
/// slots are preserved verbatim instead of being dropped on load.
/// A cage box created by `Transform > Create Cage` (the corners it was created with) and, on a
/// caged object, the back pointer to that cage.
pub const CAGE_EXTENSION_SLOT: &str = "lamynus.cage";
/// Authored T-Spline box-mode cage. Mesh face indices are the editable control faces.
pub const TSPLINE_BOX_CAGE_SLOT: &str = "lamynus.tspline.box_cage";
/// The authored From Lines polygons and the logical face IDs behind the display mesh.
pub const TSPLINE_FROM_LINES_SLOT: &str = "lamynus.tspline.from_lines";
pub const TSPLINE_BOX_METADATA: &str = r#"{"representation":"polygon_cage"}"#;

pub fn is_tspline_box_cage(entity: &Entity) -> bool {
    matches!(entity.geometry, Geometry::Mesh(_))
        && entity.extension(TSPLINE_BOX_CAGE_SLOT).is_some_and(|ext| {
            ext.version == 1
                && (ext.payload == TSPLINE_BOX_METADATA
                    || serde_json::from_str::<serde_json::Value>(&ext.payload)
                        .is_ok_and(|v| v["representation"] == "polygon_cage"))
        })
}
/// A Smart Flow link on a flowed object: the base and target surfaces, whether the transport is
/// rigid, the revision and the ACTIVE/BROKEN state.
pub const FLOW_EXTENSION_SLOT: &str = "lamynus.flow";
pub const GEM_EXTENSION_SLOT: &str = "lamynus.gem";
/// The curve/surface a placed gem follows (`LAMYNUS-L3-04-10-011`): the source object, the
/// station, the source revision and the `ACTIVE`/`BROKEN`/`CONFLICT` state.
pub const GEM_PLACEMENT_EXTENSION_SLOT: &str = "lamynus.gem.placement";
pub const GEM_CURVE_ROW_SLOT: &str = "lamynus.gem.curve_row";
/// The halo/cluster/baguette feature that owns a group of accent gems (`LAMYNUS-L3-04-11-007`):
/// the typed layout parameters, the center stone or wall curves and the ordered child ids.
pub const GEM_CLUSTER_EXTENSION_SLOT: &str = "lamynus.gem.cluster";
/// The persisted pavé surface layout of `LAMYNUS-L2-04-12` (`PaveFeature`).
pub const GEM_PAVE_EXTENSION_SLOT: &str = "lamynus.gem.pave";
/// A Pavé child's frame relative to its source surface at its stored UV.
pub const GEM_PAVE_FRAME_SLOT: &str = "lamynus.gem.pave_frame";
/// Sources and builder parameters for a committed Pavé prong.
pub const GEM_PAVE_PRONG_SLOT: &str = "lamynus.gem.pave_prong";
pub const RAIL_EXTENSION_SLOT: &str = "lamynus.rail";
pub const PLACED_PROFILE_SLOT: &str = "lamynus.placed_profile";
/// A setting part (prong, bead, metal piece) and the row/parameters it was built from.
pub const SETTINGS_PRONG_SLOT: &str = "lamynus.settings.prong";
/// Settings add-on recipes keyed by command, kept alongside the gem's typed source record.
pub const SETTING_STYLES_SLOT: &str = "lamynus.settings.addon_styles";
/// The head/bezel settings bodies of `LAMYNUS-L2-04-14`; their payload is the typed builder state.
pub const SETTINGS_HEAD_SLOT: &str = "lamynus.settings.head";
pub const SETTINGS_BEZEL_SLOT: &str = "lamynus.settings.bezel";
pub const SETTINGS_SCALLOP_SLOT: &str = "lamynus.settings.scallop";
/// The girdle seat cut a head committed on a gem body.
pub const SETTINGS_HEAD_SEAT_SLOT: &str = "lamynus.settings.head.seat";
pub const HEAD_EXTENSION_SLOT: &str = "lamynus.head";
pub const CUTTER_EXTENSION_SLOT: &str = "lamynus.cutter";
/// The Interactive Boolean a cutter command committed on a metal body (`LAMYNUS-L2-04-16`):
/// which cutter cut it, how many bodies were applied and how much metal was removed.
pub const CUTTER_CUT_EXTENSION_SLOT: &str = "lamynus.cutter.cut";
/// Trimming loops over the entity's surface (LAMYNUS-L2-02-01 L3-005). The surface itself
/// stays the entity geometry; the slot constrains the visible face.
pub const TRIM_SURFACE_EXTENSION_SLOT: &str = "lamynus.trim.surface";
/// Original mesh and placement parameters for replaying a non-rigid gem splop.
pub const GEM_SPLOP_MORPH_SLOT: &str = "lamynus.gem.splop_morph";
pub fn gem_splop_morph_payload_limit(limits: &Limits) -> usize {
    let limit = if limits.max_name_bytes < 16 * 1024 { limits.max_name_bytes }
        else { (8 * 1024 * 1024).max(limits.max_name_bytes) };
    limit.min(usize::try_from(limits.max_bytes).unwrap_or(usize::MAX))
}
/// Trim metadata contains a surface copy and is not a name. Keep its larger
/// limit separate so unrelated extension and name limits stay unchanged.
pub const TRIM_SURFACE_PAYLOAD_MAX: usize = 128 * 1024;
pub fn trim_surface_payload_limit(limits: &Limits) -> usize {
    let limit=if limits.max_name_bytes < 16 * 1024 { limits.max_name_bytes }
    else { TRIM_SURFACE_PAYLOAD_MAX.max(limits.max_name_bytes) };
    limit.min(usize::try_from(limits.max_bytes).unwrap_or(usize::MAX))
}
/// Four rail profile metadata (LAMYNUS-L3-03-17-019): the profile curve keeps its
/// geometry and records the four rails it was attached to plus its plane.
pub const FOUR_RAIL_PROFILE_EXTENSION_SLOT: &str = "lamynus.four-rail-profile";
/// Per-vertex UV channel and material name for a mesh; preserved through
/// repair/reduction so the geometry can keep its mapping.
pub const MESH_UV_EXTENSION_SLOT: &str = "lamynus.mesh.uv";
/// Lightweight extrusion parameters (LAMYNUS-L2-02-01 L3-008); the profile stays the geometry.
pub const EXTRUSION_EXTENSION_SLOT: &str = "lamynus.extrusion";
/// Lamynus-generated bezel from a user-provided converted Matrix style.
pub const IMPORTED_BEZEL_STYLE_SLOT: &str = "lamynus.settings.imported-bezel";
/// Lamynus-generated sampled prongs from a user-provided style.
pub const IMPORTED_PRONG_STYLE_SLOT: &str = "lamynus.settings.imported-prong";
pub fn extension_slot_known(slot: &str) -> bool {
    matches!(
        slot,
        GEM_EXTENSION_SLOT
            | GEM_PLACEMENT_EXTENSION_SLOT
            | GEM_SPLOP_MORPH_SLOT
            | GEM_CURVE_ROW_SLOT
            | GEM_CLUSTER_EXTENSION_SLOT
            | GEM_PAVE_EXTENSION_SLOT
            | GEM_PAVE_FRAME_SLOT
            | GEM_PAVE_PRONG_SLOT
            | crate::annotation::SLOT
            | RAIL_EXTENSION_SLOT
            | PLACED_PROFILE_SLOT
            | HEAD_EXTENSION_SLOT
            | CUTTER_EXTENSION_SLOT
            | CUTTER_CUT_EXTENSION_SLOT
            | TRIM_SURFACE_EXTENSION_SLOT
            | FOUR_RAIL_PROFILE_EXTENSION_SLOT
            | MESH_UV_EXTENSION_SLOT
            | EXTRUSION_EXTENSION_SLOT
            | IMPORTED_BEZEL_STYLE_SLOT
            | IMPORTED_PRONG_STYLE_SLOT
            | TSPLINE_BOX_CAGE_SLOT
            | "lamynus.rhino.clipping_plane"
            | "lamynus.rhino.section_style"
            | "lamynus.rhino.cloud_values"
            | crate::sculpt_levels::SLOT
            | crate::sculpt_mask::SLOT | crate::sculpt_face_sets::SLOT
            | crate::sculpt_face_sets::materials::SLOT
            | crate::sculpt_face_sets::edges::SLOT
            | crate::sculpt_levels::DYNAMIC_SLOT
            | TSPLINE_FROM_LINES_SLOT
            | CAGE_EXTENSION_SLOT
            | FLOW_EXTENSION_SLOT
            | SETTINGS_PRONG_SLOT
            | SETTING_STYLES_SLOT
    | SETTINGS_HEAD_SLOT
    | SETTINGS_BEZEL_SLOT
    | SETTINGS_SCALLOP_SLOT
    | SETTINGS_HEAD_SEAT_SLOT
    )
}
/// A slot name is a lowercase namespace plus a name, separated by a dot. A bare
/// word such as `"Gem"` is not a slot and must not be stored as one.
pub fn slot_name_valid(slot: &str) -> bool {
    let mut segments = slot.split('.');
    let Some(namespace) = segments.next() else {
        return false;
    };
    if namespace.is_empty()
        || !namespace
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        || !namespace
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
    {
        return false;
    }
    let mut count = 1;
    for segment in segments {
        if segment.is_empty()
            || !segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return false;
        }
        count += 1;
    }
    count >= 2
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    pub version: u32,
    /// Verbatim JSON object text. Unknown member names inside the payload are
    /// preserved because the record stores text, not a narrowed struct.
    pub payload: String,
}
impl Extension {
    pub fn new(version: u32, payload: impl Into<String>) -> Result<Self> {
        let extension = Self {
            version,
            payload: payload.into(),
        };
        extension.check_shape()?;
        Ok(extension)
    }
    fn check_shape(&self) -> Result<()> {
        if self.version == 0 {
            return Err(Error::Invalid("extension version"));
        }
        let object: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&self.payload).map_err(|_| Error::Invalid("extension payload"))?;
        if object.is_empty() {
            return Err(Error::Invalid("empty extension payload"));
        }
        Ok(())
    }
    pub fn validate(&self, l: &Limits) -> Result<Usage> {
        let usage = self.storage_usage(l)?;
        self.check_shape()?;
        Ok(usage)
    }
    pub(crate) fn validate_for_slot(&self, slot: &str, l: &Limits) -> Result<Usage> {
        let usage = self.storage_usage_for_slot(slot, l)?;
        self.check_shape()?;
        Ok(usage)
    }
    pub(crate) fn storage_usage_for_slot(&self, slot: &str, l: &Limits) -> Result<Usage> {
        if slot == GEM_SPLOP_MORPH_SLOT {
            self.storage_usage(&Limits { max_name_bytes: gem_splop_morph_payload_limit(l), ..*l })
        } else if slot == TRIM_SURFACE_EXTENSION_SLOT {
            self.storage_usage(&Limits { max_name_bytes: trim_surface_payload_limit(l), ..*l })
        } else if matches!(slot, TSPLINE_FROM_LINES_SLOT | crate::sculpt_levels::SLOT | crate::sculpt_mask::SLOT | crate::sculpt_face_sets::SLOT | crate::sculpt_face_sets::materials::SLOT | crate::sculpt_face_sets::edges::SLOT) {
            self.storage_usage(&Limits { max_name_bytes: usize::try_from(l.max_bytes).unwrap_or(usize::MAX), ..*l })
        } else { self.storage_usage(l) }
    }
    pub(crate) fn storage_usage(&self, l: &Limits) -> Result<Usage> {
        if self.version == 0 {
            return Err(Error::Invalid("extension version"));
        }
        if self.payload.len() > l.max_name_bytes {
            return Err(Error::Budget("extension payload"));
        }
        Ok(Usage {
            bytes: std::mem::size_of::<Self>() as u64 + self.payload.capacity() as u64,
            nodes: 1,
            ..Usage::default()
        })
    }
}

/// Cached display identity for one object: name, colour and the visibility and
/// lock flags after the owning layer chain is applied.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayAttributes {
    pub object: ObjectId,
    pub name: String,
    pub color: Option<[u8; 4]>,
    pub visible: bool,
    pub selectable: bool,
    pub editable: bool,
    pub layer: Option<LayerId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryHandle {
    pub object: ObjectId,
    pub generation: u64,
    pub geometry_revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FeatureKind {
    Annotation,
    Dimension,
    Construction,
    Semantic,
}
impl FeatureKind {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Annotation => "annotation",
            Self::Dimension => "dimension",
            Self::Construction => "construction",
            Self::Semantic => "semantic",
        }
    }
    pub fn from_tag(tag: &str) -> Result<Self> {
        match tag {
            "annotation" => Ok(Self::Annotation),
            "dimension" => Ok(Self::Dimension),
            "construction" => Ok(Self::Construction),
            "semantic" => Ok(Self::Semantic),
            _ => Err(Error::Unsupported("feature kind")),
        }
    }
}

/// A non-geometric document feature. It owns a stable `FeatureId` for its whole
/// lifetime and never reuses the ID of a deleted feature.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    pub id: FeatureId,
    pub label: String,
    pub kind: FeatureKind,
    pub outputs: Vec<ObjectId>,
    pub revision: u64,
}
impl Feature {
    pub fn new(label: impl Into<String>, kind: FeatureKind, outputs: Vec<ObjectId>) -> Self {
        Self {
            id: FeatureId::new(),
            label: label.into(),
            kind,
            outputs,
            revision: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: GroupId,
    pub name: String,
    pub members: Vec<ObjectId>,
    pub revision: u64,
}
impl Group {
    pub fn new(name: impl Into<String>, members: Vec<ObjectId>) -> Self {
        Self {
            id: GroupId::new(),
            name: name.into(),
            members,
            revision: 1,
        }
    }
    pub fn contains(&self, id: ObjectId) -> bool {
        self.members.contains(&id)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub id: DefinitionId,
    pub label: String,
    pub revision: u64,
    pub members: Vec<Entity>,
}
impl Definition {
    pub fn new(label: impl Into<String>, members: Vec<Entity>) -> Self {
        Self {
            id: DefinitionId::new(),
            label: label.into(),
            revision: 1,
            members,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub id: LayerId,
    pub name: String,
    pub parent: Option<LayerId>,
    pub visible: bool,
    pub selectable: bool,
    pub locked: bool,
    pub color: [u8; 4],
    pub revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<LinePatternId>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub line_pattern_source: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_color: Option<[u8; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_weight_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset_slot: Option<crate::layers::PresetSlot>,
}
impl Layer {
    pub fn new(name: impl Into<String>, color: [u8; 4]) -> Self {
        Self {
            id: LayerId::new(),
            name: name.into(),
            parent: None,
            visible: true,
            selectable: true,
            locked: false,
            color,
            revision: 1,
            line_pattern: None,
            line_pattern_source: 0,
            material: None,
            plot_color: None,
            plot_weight_mm: None,
            preset_slot: None,
        }
    }
    pub fn preset(slot: crate::layers::PresetSlot) -> Self {
        let mut layer = Self::new(slot.name(), slot.color());
        layer.preset_slot = Some(slot);
        layer
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions {
    pub visible: bool,
    pub selectable: bool,
    pub editable: bool,
    pub reference_snappable: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub id: DocumentId,
    pub name: String,
    pub epoch: u64,
    pub session_generation: u64,
    #[serde(default = "SessionId::legacy_nil")]
    pub owner_session: SessionId,
    pub revision: u64,
    pub context_revision: u64,
    pub page_unit: Unit,
    /// One document tolerance policy (LAMYNUS-L3-01-08-003). `None` means the document
    /// states no tolerance: no default is invented, so readers must ask explicitly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<crate::history::Tolerance>,
    pub current_layer: Option<LayerId>,
    pub layer_order: Vec<LayerId>,
    #[serde(deserialize_with = "crate::identity::unique_uuid_map")]
    pub layers: BTreeMap<LayerId, Layer>,
    #[serde(deserialize_with = "crate::identity::unique_uuid_map")]
    pub entities: BTreeMap<ObjectId, Entity>,
    #[serde(deserialize_with = "crate::identity::unique_uuid_map")]
    pub definitions: BTreeMap<DefinitionId, Definition>,
    pub history: crate::history::HistoryGraph,
    #[serde(deserialize_with = "crate::identity::unique_uuid_map")]
    pub results: BTreeMap<ObjectId, crate::result::PublishedResult>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::identity::unique_uuid_map"
    )]
    pub resources: BTreeMap<ResourceId, crate::resource::Resource>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::identity::unique_uuid_map"
    )]
    pub retained_sources: BTreeMap<SourceId, crate::retained::RetainedSource>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::identity::unique_uuid_map"
    )]
    pub import_namespaces: BTreeMap<ImportNamespaceId, crate::retained::ImportNamespace>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::identity::unique_uuid_map"
    )]
    pub groups: BTreeMap<GroupId, Group>,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::identity::unique_uuid_map"
    )]
    pub features: BTreeMap<FeatureId, Feature>,
    #[serde(
        default,
        skip_serializing_if = "crate::exchange::ExchangeMetadata::is_empty"
    )]
    pub exchange: crate::exchange::ExchangeMetadata,
}
struct DefinitionPath<'a> {
    id: DefinitionId,
    parent: Option<&'a DefinitionPath<'a>>,
}
impl Document {
    pub(crate) fn record_creation_order(&self, entity: &mut Entity, next: &mut u64) -> Result<()> {
        // Preserve opaque future versions of the creation metadata on a copy.
        if entity.extensions.contains_key(entity_wire::CREATION_ORDER_SLOT) {
            entity.creation_order = None;
            return Ok(());
        }
        let revision = self.revision.checked_add(1).ok_or(Error::Overflow("document revision"))?;
        entity.creation_order = Some([revision, *next]);
        *next = next.checked_add(1).ok_or(Error::Overflow("object creation order"))?;
        Ok(())
    }

    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: DocumentId::new(),
            name: name.into(),
            epoch: 1,
            session_generation: 1,
            owner_session: SessionId::new(),
            revision: 1,
            context_revision: 1,
            page_unit: Unit::Millimeter,
            tolerance: None,
            current_layer: None,
            layer_order: vec![],
            layers: BTreeMap::new(),
            entities: BTreeMap::new(),
            definitions: BTreeMap::new(),
            history: crate::history::HistoryGraph::default(),
            results: BTreeMap::new(),
            resources: BTreeMap::new(),
            retained_sources: BTreeMap::new(),
            import_namespaces: BTreeMap::new(),
            groups: BTreeMap::new(),
            features: BTreeMap::new(),
            exchange: crate::exchange::ExchangeMetadata::default(),
        }
    }
    /// A new document that starts with the Lamynus template tolerance policy. The policy
    /// is written into the document explicitly (never a hidden fallback), so a saved
    /// and reopened document still states the tolerance it was created with.
    pub fn with_template_tolerance(name: impl Into<String>) -> Self {
        let mut document = Self::new(name);
        document.tolerance = Some(crate::history::Tolerance::lamynus_template());
        document
    }
    /// The document's own tolerance policy, if it states one (LAMYNUS-L3-01-08-003).
    pub fn tolerance(&self) -> Option<&crate::history::Tolerance> {
        self.tolerance.as_ref()
    }
    /// The tolerance a reader must use. A document that states none is `Missing`,
    /// never an invented default.
    pub fn effective_tolerance(&self) -> Result<crate::history::Tolerance> {
        let tolerance = self
            .tolerance
            .as_ref()
            .ok_or(Error::Missing("document tolerance"))?;
        tolerance.validate()?;
        Ok(tolerance.clone())
    }
    pub fn stamp(&self, id: ObjectId) -> Result<SourceStamp> {
        let e = self.entities.get(&id).ok_or(Error::Missing("object"))?;
        Ok(SourceStamp {
            document: self.id,
            document_epoch: self.epoch,
            session_generation: self.session_generation,
            owner_session: self.owner_session,
            context_revision: self.context_revision,
            object: e.id,
            generation: e.generation,
            geometry_revision: e.geometry_revision,
            attributes_revision: e.attributes_revision,
        })
    }
    pub fn resolve(&self, stamp: &SourceStamp) -> Result<&Entity> {
        if stamp.document != self.id || &self.stamp(stamp.object)? != stamp {
            return Err(Error::Stale("source stamp"));
        }
        self.entities
            .get(&stamp.object)
            .ok_or(Error::Missing("object"))
    }
    /// Fresh runtime ownership even when two opens start with identical stored
    /// counters. Rebind only complete stamps proved current before renewal;
    /// stale/unresolved references never become valid merely by changing owner.
    pub fn renew_session(&mut self, limits: &Limits) -> Result<()> {
        let next_session = self
            .session_generation
            .checked_add(1)
            .ok_or(Error::Overflow("session generation"))?;
        let next_epoch = self
            .epoch
            .checked_add(1)
            .ok_or(Error::Overflow("document epoch"))?;
        let mut usage = self.validate(limits)?;
        usage.add(Usage::array::<SourceStamp>(self.entities.len())?, limits)?;
        let mut current = Vec::new();
        current
            .try_reserve_exact(self.entities.len())
            .map_err(|_| Error::Budget("session stamp capture"))?;
        for id in self.entities.keys() {
            current.push(self.stamp(*id)?);
        }
        current.sort_unstable();
        let owner = SessionId::new();
        let rebind = |stamp: &mut SourceStamp| {
            if current.binary_search(stamp).is_ok() {
                stamp.session_generation = next_session;
                stamp.document_epoch = next_epoch;
                stamp.owner_session = owner;
            }
        };
        for recipe in self.history.recipes.values_mut() {
            for binding in &mut recipe.inputs {
                rebind(&mut binding.source);
            }
        }
        for result in self.results.values_mut() {
            for stamp in &mut result.source_stamps {
                rebind(stamp);
            }
        }
        self.session_generation = next_session;
        self.epoch = next_epoch;
        self.owner_session = owner;
        Ok(())
    }
    pub fn layer_permissions(&self, id: Option<LayerId>, snap_locked: bool) -> Result<Permissions> {
        self.layer_permissions_with(id, snap_locked, |id| self.layers.get(&id))
    }
    /// The same layer-chain rule, resolved by a caller-supplied lookup so a staged
    /// or proposed layer record can be evaluated before it is published.
    pub fn layer_permissions_with<'l>(
        &self,
        id: Option<LayerId>,
        snap_locked: bool,
        resolve: impl Fn(LayerId) -> Option<&'l Layer>,
    ) -> Result<Permissions> {
        let mut p = Permissions {
            visible: true,
            selectable: true,
            editable: true,
            reference_snappable: true,
        };
        let mut current = id;
        let mut visited = BTreeSet::new();
        while let Some(id) = current {
            if !visited.insert(id) {
                return Err(Error::Invalid("layer cycle"));
            }
            let l = resolve(id).ok_or(Error::Missing("layer"))?;
            p.visible &= l.visible;
            p.selectable &= l.selectable && !l.locked;
            p.editable &= !l.locked;
            p.reference_snappable &= !l.locked || snap_locked;
            current = l.parent;
        }
        p.selectable &= p.visible;
        // A layer Off can still receive new output. Entity editing/picking
        // separately masks visibility; lock alone denies layer writes.
        p.reference_snappable &= p.visible;
        Ok(p)
    }
    pub fn permissions(&self, id: ObjectId, snap_locked: bool) -> Result<Permissions> {
        let e = self.entities.get(&id).ok_or(Error::Missing("object"))?;
        self.permissions_for_entity(e, snap_locked)
    }
    pub fn permissions_for_entity(&self, e: &Entity, snap_locked: bool) -> Result<Permissions> {
        self.permissions_for_attributes(&e.attributes, snap_locked)
    }
    /// Effective flags for one attributes record, so a staged record that is not
    /// yet published can be evaluated with the same layer chain rules.
    pub fn permissions_for_attributes(
        &self,
        attributes: &Attributes,
        snap_locked: bool,
    ) -> Result<Permissions> {
        self.permissions_for_attributes_with(attributes, snap_locked, |id| self.layers.get(&id))
    }
    /// The same attributes rule with a caller-supplied layer lookup for staged layers.
    pub fn permissions_for_attributes_with<'l>(
        &self,
        attributes: &Attributes,
        snap_locked: bool,
        resolve: impl Fn(LayerId) -> Option<&'l Layer>,
    ) -> Result<Permissions> {
        let mut p = self.layer_permissions_with(attributes.layer, snap_locked, resolve)?;
        p.visible &= attributes.visible && !attributes.hidden;
        p.selectable &= p.visible && attributes.selectable && !attributes.locked;
        p.editable &= p.visible && !attributes.locked;
        p.reference_snappable &= p.visible && (!attributes.locked || snap_locked);
        Ok(p)
    }
    /// Display identity of one object: name, colour and the effective
    /// visibility/selectability/editing flags after the whole layer chain.
    pub fn display_attributes(&self, id: ObjectId) -> Result<DisplayAttributes> {
        let e = self.entities.get(&id).ok_or(Error::Missing("object"))?;
        let p = self.permissions_for_entity(e, false)?;
        Ok(DisplayAttributes {
            object: e.id,
            name: e.label.clone(),
            color: e.attributes.color.or_else(|| {
                e.attributes
                    .layer
                    .and_then(|l| self.layers.get(&l))
                    .map(|l| l.color)
            }),
            visible: p.visible,
            selectable: p.selectable,
            editable: p.editable,
            layer: e.attributes.layer,
        })
    }
    pub fn geometry_handle(&self, id: ObjectId) -> Result<GeometryHandle> {
        Ok(self
            .entities
            .get(&id)
            .ok_or(Error::Missing("object"))?
            .geometry_handle())
    }
    /// A handle that no longer matches the live object is `Stale`, never a live
    /// object: a retired or edited object must not be drawn or serialised as if
    /// the cached handle were still current.
    pub fn resolve_handle(&self, handle: &GeometryHandle) -> Result<&Entity> {
        let e = self
            .entities
            .get(&handle.object)
            .ok_or(Error::Stale("geometry handle"))?;
        if e.geometry_handle() != *handle {
            return Err(Error::Stale("geometry handle"));
        }
        Ok(e)
    }
    pub fn geometry_kind(&self, id: ObjectId) -> Result<crate::geometry::GeometryKind> {
        Ok(self
            .entities
            .get(&id)
            .ok_or(Error::Missing("object"))?
            .geometry
            .kind())
    }
    pub fn feature(&self, id: FeatureId) -> Result<&Feature> {
        self.features.get(&id).ok_or(Error::Missing("feature"))
    }
    pub fn group(&self, id: GroupId) -> Result<&Group> {
        self.groups.get(&id).ok_or(Error::Missing("group"))
    }
    /// Groups are a membership overlay; they never merge geometric identity, so
    /// this reports every group that currently lists the object.
    pub fn groups_of(&self, id: ObjectId) -> Vec<GroupId> {
        self.groups
            .values()
            .filter(|g| g.contains(id))
            .map(|g| g.id)
            .collect()
    }
    pub fn extension(&self, id: ObjectId, slot: &str) -> Result<Option<&Extension>> {
        Ok(self
            .entities
            .get(&id)
            .ok_or(Error::Missing("object"))?
            .extension(slot))
    }
    /// Slots that carry data but have no meaning in this build. They are
    /// reported rather than dropped so an unknown jewellery record survives.
    pub fn unknown_extension_slots(&self) -> BTreeSet<String> {
        let mut slots = BTreeSet::new();
        for entity in self.entities.values() {
            for slot in entity.extensions.keys() {
                if !extension_slot_known(slot) {
                    slots.insert(slot.clone());
                }
            }
        }
        slots
    }
    /// Build one occurrence of a definition. The definition keeps the body
    /// topology; the occurrence only stores a placement and a layer.
    pub fn instance(
        &self,
        definition: DefinitionId,
        placement: Transform,
        layer: Option<LayerId>,
    ) -> Result<Entity> {
        if !self.definitions.contains_key(&definition) {
            return Err(Error::Missing("instance definition"));
        }
        placement.validate()?;
        let label = self
            .definitions
            .get(&definition)
            .map(|d| d.label.clone())
            .unwrap_or_default();
        let mut entity = Entity::new(label, Geometry::Instance(definition), layer);
        entity.placement = placement;
        Ok(entity)
    }
    /// Membership is an overlay on top of stable object identity: removing an
    /// object drops it from every group, deletes a group that just lost its last
    /// member, and drops features that no longer have any output. The object's
    /// geometry and the surviving objects' identities are untouched.
    pub(crate) fn prune_membership(&mut self, removed: ObjectId) -> Result<()> {
        let mut emptied = Vec::new();
        for (id, group) in self.groups.iter_mut() {
            if group.members.contains(&removed) {
                group.members.retain(|member| *member != removed);
                group.revision = group
                    .revision
                    .checked_add(1)
                    .ok_or(Error::Overflow("group revision"))?;
                if group.members.is_empty() {
                    emptied.push(*id);
                }
            }
        }
        for id in emptied {
            self.groups.remove(&id);
        }
        self.features
            .retain(|_, feature| !feature.outputs.contains(&removed));
        Ok(())
    }
    fn validate_entity(
        &self,
        e: &Entity,
        l: &Limits,
        total: &mut Usage,
        ids: &mut BTreeSet<ObjectId>,
    ) -> Result<()> {
        if e.id.is_nil()
            || !ids.insert(e.id)
            || e.generation == 0
            || e.geometry_revision == 0
            || e.attributes_revision == 0
        {
            return Err(Error::Invalid("entity identity/revision"));
        }
        if !e.extensions.is_empty() {
            total.add(Usage::btree::<String, Extension>(e.extensions.len())?, l)?;
        }
        for (slot, extension) in &e.extensions {
            if !slot_name_valid(slot) {
                return Err(Error::Invalid("extension slot"));
            }
            total.add(
                Usage {
                    bytes: slot.capacity() as u64,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(extension.validate_for_slot(slot, l)?, l)?;
            if slot == TRIM_SURFACE_EXTENSION_SLOT {
                let trim = crate::rhino_semantics::TrimmedSurface::from_extension(extension, l)?;
                match &e.geometry {
                    Geometry::Surface(surface) if surface == &trim.underlying => {}
                    Geometry::Surface(_) => return Err(Error::Invalid("trimmed surface underlying mismatch")),
                    _ => return Err(Error::Invalid("trimmed surface requires surface geometry")),
                }
            } else if slot == crate::sculpt_face_sets::SLOT {
                let Geometry::Mesh(mesh) = &e.geometry else {
                    return Err(Error::Invalid("face sets need a mesh"));
                };
                crate::sculpt_face_sets::decode(mesh, extension)?;
            } else if slot == crate::sculpt_face_sets::edges::SLOT {
                let Geometry::Mesh(mesh) = &e.geometry else {
                    return Err(Error::Invalid("edge marks need a mesh"));
                };
                crate::sculpt_face_sets::edges::Marks::decode(mesh, extension)?;
            } else if slot == crate::sculpt_face_sets::materials::SLOT {
                let Geometry::Mesh(mesh) = &e.geometry else {
                    return Err(Error::Invalid("face materials need a mesh"));
                };
                let slots = crate::sculpt_face_sets::materials::decode(mesh, extension)?;
                if slots.iter().flatten().any(|id| !self.exchange.materials.contains_key(id)) {
                    return Err(Error::Missing("face material"));
                }
            } else if slot == crate::sculpt_mask::SLOT {
                let Geometry::Mesh(mesh) = &e.geometry else {
                    return Err(Error::Invalid("sculpt mask needs a mesh"));
                };
                crate::sculpt_mask::decode(mesh, extension)?;
            } else if slot == GEM_PAVE_FRAME_SLOT {
                crate::gem_pave::PaveGemFrame::from_extension(extension)?;
            } else if slot == GEM_PAVE_PRONG_SLOT {
                crate::gem_pave::PaveProngSource::from_extension(extension)?;
            } else if slot == TSPLINE_FROM_LINES_SLOT {
                crate::cage::from_lines::CageRecord::read_with_limits(e,l)?;
            } else {
                crate::rhino_semantics::validate_extension(slot, &extension.payload, l)?;
            }
            if slot == MESH_UV_EXTENSION_SLOT {
                let uv = crate::rhino_semantics::MeshUv::from_extension(extension, l)?;
                if let Some(texture) = uv.pbr.texture.as_deref().filter(|value| value.starts_with("lamynus-resource:")) {
                    let id = crate::rhino_semantics::embedded_texture_id(texture)?;
                    let resource = self.resources.get(&id).ok_or(Error::Missing("mesh texture resource"))?;
                    if !matches!(resource.kind, crate::resource::ResourceKind::OpaqueBinary) {
                        return Err(Error::Invalid("mesh texture resource kind"));
                    }
                }
            }
            if slot==crate::annotation::SLOT&&extension.version==1 {
                crate::annotation::Annotation::read(e)?.layout(l)?;
            }
        }
        name(&e.label, l)?;
        e.placement.validate()?;
        if e.attributes
            .layer
            .is_some_and(|id| !self.layers.contains_key(&id))
        {
            return Err(Error::Missing("entity layer"));
        }
        total.add(
            Usage {
                bytes: e.label.capacity() as u64,
                objects: 1,
                ..Usage::default()
            },
            l,
        )?;
        if matches!(&e.geometry, Geometry::Brep(brep) if brep.has_allocation_owner()) {
            return Err(Error::Unsupported("transient leased BRep geometry"));
        }
        let mut geometry = match &e.geometry {
            Geometry::Brep(brep) if self.identical_brep_validated_before(e, brep) => {
                let mut usage = Usage { bytes: std::mem::size_of::<Geometry>() as u64, ..Usage::default() };
                usage.add(brep.storage_usage(l)?, l)?;
                usage
            }
            geometry => geometry.validate(l)?,
        };
        if let Geometry::Brep(brep) = &e.geometry {
            if self.brep_source_seen_before(e, brep.source_allocation_key()) {
                geometry.bytes = geometry.bytes.checked_sub(brep.source_allocation_bytes()?)
                    .ok_or(Error::Overflow("shared BRep source accounting"))?;
            }
            if self.brep_topology_seen_before(e, brep.topology_allocation_key()) {
                geometry.bytes = geometry.bytes.checked_sub(brep.topology_allocation_bytes()?)
                    .ok_or(Error::Overflow("shared BRep topology accounting"))?;
            }
        }
        if let Geometry::NativeBrep(brep) = &e.geometry {
            if self.native_brep_payload_seen_before(e, brep.payload_allocation_key()) {
                geometry.bytes = geometry.bytes.checked_sub(brep.payload_allocation_bytes()?)
                    .ok_or(Error::Overflow("shared native BRep payload accounting"))?;
            }
        }
        total.add(geometry, l)?;
        if let Geometry::Instance(id) = e.geometry
            && !self.definitions.contains_key(&id)
        {
            return Err(Error::Missing("instance definition"));
        }
        Ok(())
    }
    fn visit_definition(
        &self,
        id: DefinitionId,
        l: &Limits,
        depth: usize,
        active: &mut BTreeSet<DefinitionId>,
        expanded: &mut Usage,
    ) -> Result<()> {
        if depth > l.max_depth {
            return Err(Error::Budget("instance depth"));
        }
        if !active.insert(id) {
            return Err(Error::Invalid("definition cycle"));
        }
        let def = self
            .definitions
            .get(&id)
            .ok_or(Error::Missing("definition"))?;
        for e in &def.members {
            expanded.add(
                Usage {
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            if let Geometry::Instance(child) = e.geometry {
                self.visit_definition(child, l, depth + 1, active, expanded)?;
            }
        }
        active.remove(&id);
        Ok(())
    }
    pub fn validate(&self, l: &Limits) -> Result<Usage> {
        self.validate_internal(l, true)
    }
    /// Conservative owned bytes for cloning this document while the source
    /// remains alive. Resource payloads, B-rep sources and native B-rep
    /// payloads are Arc-backed and remain shared by Document::clone.
    pub fn clone_owned_bytes_estimate(&self, l: &Limits) -> Result<u64> {
        let validated=self.validate(l)?;
        self.clone_owned_bytes_estimate_from_validated(validated)
    }

    /// `validated` must describe this exact immutable document and have been
    /// checked against the caller's current limits.
    pub(crate) fn clone_owned_bytes_estimate_from_validated(&self, validated:Usage) -> Result<u64> {
        let mut bytes = validated.bytes;
        for resource in self.resources.values() {
            bytes = bytes.checked_sub(resource.payload()?.len() as u64)
                .ok_or(Error::Overflow("clone shared resource accounting"))?;
        }
        for entity in self.entities.values().chain(self.definitions.values().flat_map(|d| &d.members)) {
            let shared = match &entity.geometry {
                Geometry::Brep(brep) if !self.brep_source_seen_before(entity, brep.source_allocation_key()) =>
                    brep.source_allocation_bytes()?,
                Geometry::NativeBrep(brep) if !self.native_brep_payload_seen_before(entity, brep.payload_allocation_key()) =>
                    brep.payload_allocation_bytes()?,
                _ => 0,
            };
            bytes = bytes.checked_sub(shared).ok_or(Error::Overflow("clone shared geometry accounting"))?;
            if let Geometry::Brep(brep) = &entity.geometry
                && !self.brep_topology_seen_before(entity, brep.topology_allocation_key()) {
                bytes = bytes.checked_sub(brep.topology_allocation_bytes()?)
                    .ok_or(Error::Overflow("clone shared BRep topology accounting"))?;
            }
        }
        Ok(bytes)
    }
    /// Archive preflight only: validate typed metadata and charge prospective
    /// embedded payload storage before hydration. Runtime owners use validate.
    pub fn validate_manifest(&self, l: &Limits) -> Result<Usage> {
        self.validate_internal(l, false)
    }
    /// Estimate owned storage and the validation scratch admitted by this
    /// document. This does not establish that the document is valid.
    pub fn validation_peak_estimate(&self, l: &Limits, require_resource_payloads: bool) -> Result<Usage> {
        let mut peak = self.storage_usage_internal(l, require_resource_payloads, None, false)?;
        peak.add(self.validation_scratch_usage(l)?, l)?;
        Ok(peak)
    }
    /// Nonallocating inventory of immutable owned storage. Cross-document
    /// callers reserve every peer before any identity/graph validation scratch.
    pub(crate) fn storage_usage(&self, l: &Limits) -> Result<Usage> {
        self.storage_usage_internal(l, true, None, false)
    }
    /// The caller must admit `BrepStorageIndex::scratch_usage` before use.
    pub(crate) fn storage_usage_indexed(&self, l: &Limits, index: &mut BrepStorageIndex) -> Result<Usage> {
        index.clear();
        self.storage_usage_internal(l, true, Some(index), false)
    }
    /// Nonallocating duplicate-inclusive upper bound for admission only.
    pub(crate) fn storage_usage_upper(&self, l: &Limits) -> Result<Usage> {
        self.storage_usage_internal(l, true, None, true)
    }
    fn brep_source_seen_before(&self, entity: &Entity, key: usize) -> bool {
        // ponytail: allocation-free scan is quadratic in BRep count; use an
        // admitted pointer index if large-document profiling justifies it.
        self.entities.values().chain(self.definitions.values().flat_map(|d| &d.members))
            .take_while(|prior| !std::ptr::eq(*prior, entity))
            .any(|prior| matches!(&prior.geometry, Geometry::Brep(brep) if brep.source_allocation_key() == key))
    }
    /// Traversal order is the same as validate_internal: entities first,
    /// then definition members. Any earlier matching BRep has already passed
    /// validation in this invocation; no proof survives the borrowed traversal.
    fn identical_brep_validated_before(&self, entity: &Entity, brep: &crate::brep::CanonicalBrep) -> bool {
        self.entities.values().chain(self.definitions.values().flat_map(|definition| &definition.members))
            .take_while(|prior| !std::ptr::eq(*prior, entity))
            .any(|prior| matches!(&prior.geometry, Geometry::Brep(previous) if brep.shares_validation_payload(previous)))
    }
    fn brep_topology_seen_before(&self, entity: &Entity, key: usize) -> bool {
        self.entities.values().chain(self.definitions.values().flat_map(|d| &d.members))
            .take_while(|prior| !std::ptr::eq(*prior, entity))
            .any(|prior| matches!(&prior.geometry, Geometry::Brep(brep) if brep.topology_allocation_key() == key))
    }
    fn native_brep_payload_seen_before(&self, entity: &Entity, key: usize) -> bool {
        self.entities.values().chain(self.definitions.values().flat_map(|d| &d.members))
            .take_while(|prior| !std::ptr::eq(*prior, entity))
            .any(|prior| matches!(&prior.geometry, Geometry::NativeBrep(brep) if brep.payload_allocation_key() == key))
    }
    fn result_geometry_seen_before(&self, id: ObjectId, matches: impl Fn(&Geometry) -> bool) -> bool {
        self.entities.values().chain(self.definitions.values().flat_map(|definition| &definition.members))
            .map(|entity| &entity.geometry).chain(self.results.range(..id).map(|(_, result)| &result.geometry_snapshot))
            .any(matches)
    }
    fn result_shared_source_bytes(&self, id: ObjectId, geometry: &Geometry,
        mut index: Option<&mut BrepStorageIndex>) -> Result<u64> {
        match geometry {
            Geometry::Brep(brep) => {
                let source = brep.source_allocation_key();
                let topology = brep.topology_allocation_key();
                let source_seen = match index.as_deref_mut() {
                    Some(index) => !index.source.insert(source),
                    None => self.result_geometry_seen_before(id, |geometry|
                        matches!(geometry, Geometry::Brep(previous) if previous.source_allocation_key() == source)),
                };
                let topology_seen = match index.as_deref_mut() {
                    Some(index) => !index.topology.insert(topology),
                    None => self.result_geometry_seen_before(id, |geometry|
                        matches!(geometry, Geometry::Brep(previous) if previous.topology_allocation_key() == topology)),
                };
                let source_bytes = if source_seen { brep.source_allocation_bytes()? } else { 0 };
                let topology_bytes = if topology_seen { brep.topology_allocation_bytes()? } else { 0 };
                source_bytes.checked_add(topology_bytes).ok_or(Error::Overflow("shared result BRep storage"))
            }
            Geometry::NativeBrep(brep) => {
                let key = brep.payload_allocation_key();
                let seen = match index {
                    Some(index) => !index.native_source.insert(key),
                    None => self.result_geometry_seen_before(id, |geometry|
                        matches!(geometry, Geometry::NativeBrep(previous) if previous.payload_allocation_key() == key)),
                };
                if seen { brep.payload_allocation_bytes() } else { Ok(0) }
            }
            _ => Ok(0),
        }
    }
    fn storage_usage_internal(&self, l: &Limits, payloads: bool, mut index: Option<&mut BrepStorageIndex>, upper: bool) -> Result<Usage> {
        let mut total = Usage::array::<Self>(1)?;
        total.add(
            Usage {
                bytes: self.name.capacity() as u64,
                ..Usage::default()
            },
            l,
        )?;
        for storage in [
            Usage::array::<LayerId>(self.layer_order.capacity())?,
            Usage::btree::<ObjectId, Entity>(self.entities.len())?,
            Usage::btree::<LayerId, Layer>(self.layers.len())?,
            Usage::btree::<DefinitionId, Definition>(self.definitions.len())?,
            Usage::btree::<ObjectId, crate::result::PublishedResult>(self.results.len())?,
            Usage::btree::<ResourceId, crate::resource::Resource>(self.resources.len())?,
        ] {
            total.add(storage, l)?;
        }
        // An empty optional table is never serialised and owns no node, so it
        // charges nothing: a document without groups/features/extensions keeps
        // exactly the budget profile it had before those fields existed.
        if !self.groups.is_empty() {
            total.add(Usage::btree::<GroupId, Group>(self.groups.len())?, l)?;
        }
        if !self.features.is_empty() {
            total.add(Usage::btree::<FeatureId, Feature>(self.features.len())?, l)?;
        }
        for group in self.groups.values() {
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Group>() as u64 + group.name.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<ObjectId>(group.members.capacity())?, l)?;
        }
        for feature in self.features.values() {
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Feature>() as u64 + feature.label.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<ObjectId>(feature.outputs.capacity())?, l)?;
        }
        if !self.exchange.is_empty() {
            total.add(self.exchange.validate(l)?, l)?;
        }
        for resource in self.resources.values() {
            total.add(
                if payloads {
                    resource.validate(l)?
                } else {
                    resource.manifest_usage(l)?
                },
                l,
            )?;
        }
        for layer in self.layers.values() {
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Layer>() as u64 + layer.name.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
        }
        for definition in self.definitions.values() {
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Definition>() as u64
                        + definition.label.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<Entity>(definition.members.capacity())?, l)?;
        }
        for entity in self
            .entities
            .values()
            .chain(self.definitions.values().flat_map(|d| &d.members))
        {
            total.add(
                Usage {
                    bytes: entity.label.capacity() as u64,
                    objects: 1,
                    ..Usage::default()
                },
                l,
            )?;
            let mut geometry_usage = match &entity.geometry {
                Geometry::Brep(brep) => {
                    let mut usage = Usage::array::<Geometry>(1)?;
                    usage.add(brep.storage_usage(l)?, l)?;
                    usage
                }
                geometry => geometry.validate(l)?,
            };
            if let Geometry::Brep(brep) = &entity.geometry {
                if !upper && match index.as_deref_mut() {
                    Some(index) => !index.source.insert(brep.source_allocation_key()),
                    None => self.brep_source_seen_before(entity, brep.source_allocation_key()),
                } {
                    geometry_usage.bytes = geometry_usage.bytes.checked_sub(brep.source_allocation_bytes()?)
                        .ok_or(Error::Overflow("shared BRep source accounting"))?;
                }
                if !upper && match index.as_deref_mut() {
                    Some(index) => !index.topology.insert(brep.topology_allocation_key()),
                    None => self.brep_topology_seen_before(entity, brep.topology_allocation_key()),
                } {
                    geometry_usage.bytes = geometry_usage.bytes.checked_sub(brep.topology_allocation_bytes()?)
                        .ok_or(Error::Overflow("shared BRep topology accounting"))?;
                }
            }
            if let Geometry::NativeBrep(brep) = &entity.geometry {
                if !upper && match index.as_deref_mut() {
                    Some(index) => !index.native_source.insert(brep.payload_allocation_key()),
                    None => self.native_brep_payload_seen_before(entity, brep.payload_allocation_key()),
                } {
                    geometry_usage.bytes = geometry_usage.bytes.checked_sub(brep.payload_allocation_bytes()?)
                        .ok_or(Error::Overflow("shared native BRep payload accounting"))?;
                }
            }
            total.add(geometry_usage, l)?;
            if !entity.extensions.is_empty() {
                total.add(
                    Usage::btree::<String, Extension>(entity.extensions.len())?,
                    l,
                )?;
            }
            for (slot, extension) in &entity.extensions {
                total.add(
                    Usage {
                        bytes: slot.capacity() as u64,
                        ..Usage::default()
                    },
                    l,
                )?;
                total.add(extension.storage_usage_for_slot(slot, l)?, l)?;
            }
        }
        let mut expanded = Usage::default();
        for id in self.definitions.keys() {
            self.definition_storage_nodes(*id, l, 0, None, &mut expanded)?;
        }
        total.add(expanded, l)?;
        total.add(
            Usage::btree::<HistoryId, crate::history::Recipe>(self.history.recipes.len())?,
            l,
        )?;
        for recipe in self.history.recipes.values() {
            total.add(Self::recipe_storage_usage(recipe, l)?, l)?;
        }
        total.add(
            crate::associative::references_usage(&self.history.references, l)?,
            l,
        )?;
        total.add(self.retained_owned_usage(l)?, l)?;
        for (id, result) in &self.results {
            let mut result_usage = result.validate(*id, self, l)?;
            if !upper {
                let shared = self.result_shared_source_bytes(*id, &result.geometry_snapshot, index.as_deref_mut())?;
                result_usage.bytes = result_usage.bytes.checked_sub(shared).ok_or(Error::Overflow("shared result storage"))?;
            }
            total.add(result_usage, l)?;
        }
        Ok(total)
    }
    pub(crate) fn recipe_storage_usage(
        recipe: &crate::history::Recipe,
        l: &Limits,
    ) -> Result<Usage> {
        let mut total = Usage::default();
        total.add(
            Usage {
                history: 1,
                ..Usage::array::<crate::history::Recipe>(1)?
            },
            l,
        )?;
        for text in [
            &recipe.command,
            &recipe.environment.solver,
            &recipe.environment.solver_version,
        ] {
            total.add(
                Usage {
                    bytes: text.capacity() as u64,
                    ..Usage::default()
                },
                l,
            )?;
        }
        total.add(
            Usage::array::<crate::request::SourceBinding>(recipe.inputs.capacity())?,
            l,
        )?;
        total.add(Usage::array::<ObjectId>(recipe.outputs.capacity())?, l)?;
        for input in &recipe.inputs {
            total.add(input.owned_usage(l)?, l)?;
        }
        total.add(crate::request::options_usage(&recipe.parameters, l)?, l)?;
        if let crate::history::EvaluationState::Dirty(text)
        | crate::history::EvaluationState::Unresolved(text)
        | crate::history::EvaluationState::Failed(text) = &recipe.state
        {
            total.add(
                Usage {
                    bytes: text.capacity() as u64,
                    ..Usage::default()
                },
                l,
            )?;
        }
        total.add(crate::associative::ports_usage(recipe, l)?, l)?;

        Ok(total)
    }
    fn definition_storage_nodes(
        &self,
        id: DefinitionId,
        l: &Limits,
        depth: usize,
        parent: Option<&DefinitionPath<'_>>,
        expanded: &mut Usage,
    ) -> Result<()> {
        if depth > l.max_depth {
            return Err(Error::Budget("instance depth"));
        }
        let mut ancestor = parent;
        while let Some(path) = ancestor {
            if path.id == id {
                return Err(Error::Invalid("definition cycle"));
            }
            ancestor = path.parent;
        }
        let path = DefinitionPath { id, parent };
        let definition = self
            .definitions
            .get(&id)
            .ok_or(Error::Missing("definition"))?;
        for entity in &definition.members {
            expanded.add(
                Usage {
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            if let Geometry::Instance(child) = entity.geometry {
                self.definition_storage_nodes(child, l, depth + 1, Some(&path), expanded)?;
            }
        }
        Ok(())
    }
    /// Conservative temporary storage estimate for document validation. Owned
    /// document storage is separate; allocator and native overhead are excluded.
    pub fn validation_scratch_usage(&self, l: &Limits) -> Result<Usage> {
        let objects = self
            .definitions
            .values()
            .try_fold(self.entities.len(), |n, d| {
                n.checked_add(d.members.len())
                    .ok_or(Error::Overflow("validation entities"))
            })?;
        let outputs = self
            .history
            .recipes
            .values()
            .map(|r| r.outputs.len())
            .max()
            .unwrap_or(0);
        let mut scratch = Usage::default();
        // Shape and known-semantic validation parse one extension at a time.
        // Reserve for its decoded JSON tree and typed values before validating.
        if let Some(max_payload) = self.entities.values()
            .chain(self.definitions.values().flat_map(|d| &d.members))
            .flat_map(|entity| entity.extensions.values())
            .map(|extension| extension.payload.len()).max() {
            let bytes = u64::try_from(max_payload).map_err(|_| Error::Overflow("extension validation scratch"))?
                .checked_mul(64).and_then(|n| n.checked_add(4096))
                .ok_or(Error::Overflow("extension validation scratch"))?;
            scratch.add(Usage { bytes, ..Usage::default() }, l)?;
        }
        for storage in [
            Usage::btree::<LayerId, ()>(self.layer_order.len())?,
            Usage::btree::<ObjectId, ()>(objects)?,
            Usage::btree::<LayerId, ()>(self.layers.len())?,
            Usage::btree::<DefinitionId, ()>(
                self.definitions.len().min(l.max_depth.saturating_add(1)),
            )?,
            Usage::btree::<ObjectId, ()>(outputs)?,
            self.retained_validation_scratch_usage(l)?,
            self.history.execution_scratch_usage()?,
        ] {
            scratch.add(storage, l)?;
        }
        Ok(scratch)
    }
    fn validate_internal(&self, l: &Limits, require_resource_payloads: bool) -> Result<Usage> {
        // No validation set or graph traversal is allocated until owned storage
        // and its entire conservative scratch profile fit together.
        let storage = self.storage_usage_internal(l, require_resource_payloads, None, false)?;
        let mut admitted = storage;
        admitted.add(self.validation_scratch_usage(l)?, l)?;
        if self.id.is_nil()
            || [
                self.epoch,
                self.session_generation,
                self.revision,
                self.context_revision,
            ]
            .contains(&0)
        {
            return Err(Error::Invalid("document identity/revision"));
        }
        name(&self.name, l)?;
        if let Some(tolerance) = &self.tolerance {
            tolerance.validate()?;
        }
        let mut total = Usage {
            bytes: std::mem::size_of::<Self>() as u64 + self.name.capacity() as u64,
            ..Usage::default()
        };
        total.add(Usage::array::<LayerId>(self.layer_order.capacity())?, l)?;
        total.add(Usage::btree::<ObjectId, Entity>(self.entities.len())?, l)?;
        total.add(Usage::btree::<LayerId, Layer>(self.layers.len())?, l)?;
        total.add(
            Usage::btree::<DefinitionId, Definition>(self.definitions.len())?,
            l,
        )?;
        total.add(
            Usage::btree::<ObjectId, crate::result::PublishedResult>(self.results.len())?,
            l,
        )?;
        total.add(
            Usage::btree::<ResourceId, crate::resource::Resource>(self.resources.len())?,
            l,
        )?;
        if !self.groups.is_empty() {
            total.add(Usage::btree::<GroupId, Group>(self.groups.len())?, l)?;
        }
        if !self.features.is_empty() {
            total.add(Usage::btree::<FeatureId, Feature>(self.features.len())?, l)?;
        }
        if !self.exchange.is_empty() {
            total.add(self.exchange.validate(l)?, l)?;
        }
        for (id, group) in &self.groups {
            if id.is_nil() || *id != group.id || group.revision == 0 {
                return Err(Error::Invalid("group ID/revision"));
            }
            name(&group.name, l)?;
            if group.members.is_empty() {
                return Err(Error::Invalid("empty group"));
            }
            for (index, member) in group.members.iter().enumerate() {
                if member.is_nil() || !self.entities.contains_key(member) {
                    return Err(Error::Missing("group member"));
                }
                // One object may join several groups, but never twice in the
                // same group. The scan keeps validation allocation-free.
                if group.members[..index].contains(member) {
                    return Err(Error::Invalid("duplicate group member"));
                }
            }
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Group>() as u64 + group.name.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<ObjectId>(group.members.capacity())?, l)?;
        }
        for (id, feature) in &self.features {
            if id.is_nil() || *id != feature.id || feature.revision == 0 {
                return Err(Error::Invalid("feature ID/revision"));
            }
            name(&feature.label, l)?;
            for output in &feature.outputs {
                if output.is_nil() || !self.entities.contains_key(output) {
                    return Err(Error::Missing("feature output"));
                }
            }
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Feature>() as u64 + feature.label.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<ObjectId>(feature.outputs.capacity())?, l)?;
        }
        for (id, resource) in &self.resources {
            if *id != resource.id {
                return Err(Error::Invalid("resource map key"));
            }
            total.add(
                if require_resource_payloads {
                    resource.validate(l)?
                } else {
                    resource.manifest_usage(l)?
                },
                l,
            )?;
        }
        let mut order = BTreeSet::new();
        for id in &self.layer_order {
            if !order.insert(id) || !self.layers.contains_key(id) {
                return Err(Error::Invalid("layer order"));
            }
        }
        if order.len() != self.layers.len()
            || self.current_layer.is_some_and(|id| !order.contains(&id))
        {
            return Err(Error::Invalid("current layer/order"));
        }
        let mut preset_slots = [false; 33];
        for (id, layer) in &self.layers {
            if let Some(slot) = layer.preset_slot {
                if !crate::layers::valid_label(slot, &layer.name) {
                    return Err(Error::Invalid("Lamynus preset label"));
                }
                if !slot.accepts_stored_color(layer.color) {
                    return Err(Error::Invalid("Lamynus basic preset palette"));
                }
                // Generic imported layers may share display labels. An Lamynus
                // Advanced custom label must be unambiguous even after restore
                // or a batch that changes a generic layer's name.
                if slot.is_custom()
                    && layer.name != slot.name()
                    && self.layers.values().any(|other| {
                        other.id != layer.id && crate::layers::same_name(&layer.name, &other.name)
                    })
                {
                    return Err(Error::Invalid("duplicate Lamynus custom layer label"));
                }
                let seen = &mut preset_slots[(slot.number() - 1) as usize];
                if *seen {
                    return Err(Error::Invalid("duplicate Lamynus preset slot"));
                }
                *seen = true;
            }
            if id.is_nil() || *id != layer.id || layer.revision == 0 {
                return Err(Error::Invalid("layer ID/revision"));
            }
            name(&layer.name, l)?;
            self.layer_permissions(Some(*id), false)?;
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Layer>() as u64 + layer.name.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
        }
        let mut ids = BTreeSet::new();
        for (id, e) in &self.entities {
            if *id != e.id {
                return Err(Error::Invalid("entity key"));
            }
            self.validate_entity(e, l, &mut total, &mut ids)?;
        }
        for (id, def) in &self.definitions {
            if id.is_nil() || *id != def.id || def.revision == 0 {
                return Err(Error::Invalid("definition identity"));
            }
            name(&def.label, l)?;
            total.add(
                Usage {
                    bytes: std::mem::size_of::<Definition>() as u64 + def.label.capacity() as u64,
                    nodes: 1,
                    ..Usage::default()
                },
                l,
            )?;
            total.add(Usage::array::<Entity>(def.members.capacity())?, l)?;
            for e in &def.members {
                self.validate_entity(e, l, &mut total, &mut ids)?;
            }
        }
        let mut expanded = Usage::default();
        // Validate orphan definitions too, since they are persistent masters.
        for id in self.definitions.keys() {
            self.visit_definition(*id, l, 0, &mut BTreeSet::new(), &mut expanded)?;
        }
        total.add(expanded, l)?;
        total.add(self.history.owned_usage(self, l)?, l)?;
        total.add(self.retained_owned_usage(l)?, l)?;
        for (id, result) in &self.results {
            let mut result_usage = result.validate(*id, self, l)?;
            let shared = self.result_shared_source_bytes(*id, &result.geometry_snapshot, None)?;
            result_usage.bytes = result_usage.bytes.checked_sub(shared).ok_or(Error::Overflow("shared result storage"))?;
            total.add(result_usage, l)?;
        }
        total.check(l)?;
        let mut verification_held = total;
        verification_held.add(Usage::btree::<ObjectId, ()>(ids.len())?, l)?;
        verification_held.add(Usage::btree::<LayerId, ()>(order.len())?, l)?;
        self.validate_retained(l, verification_held)?;
        self.history.execution_order_bounded(l, verification_held)?;
        debug_assert_eq!(total, storage);
        Ok(total)
    }
    pub fn member_transform(&self, root: ObjectId, path: &[ObjectId]) -> Result<Transform> {
        let mut entity = self
            .entities
            .get(&root)
            .ok_or(Error::Missing("instance root"))?;
        let mut matrix = entity.placement;
        let mut visited = BTreeSet::new();
        for id in path {
            if !visited.insert(*id) {
                return Err(Error::Invalid("duplicate occurrence path"));
            }
            let Geometry::Instance(def) = entity.geometry else {
                return Err(Error::Invalid("non-instance path"));
            };
            let definition = self
                .definitions
                .get(&def)
                .ok_or(Error::Missing("definition"))?;
            entity = definition
                .members
                .iter()
                .find(|e| e.id == *id)
                .ok_or(Error::Missing("instance member"))?;
            matrix = matrix.compose(entity.placement)?;
        }
        Ok(matrix)
    }
    pub(crate) fn invalidate_dependents(&mut self, changed: ObjectId, missing: bool) -> Result<()> {
        let affected = self.history.invalidate(changed, missing)?;
        for id in affected {
            if let Some(result) = self.results.get_mut(&id) {
                result.status = crate::result::ResultStatus::Stale;
            }
        }
        Ok(())
    }
    pub(crate) fn invalidate_results(&mut self, changed: ObjectId, missing: bool) -> Result<()> {
        self.invalidate_dependents(changed, missing)?;
        if let Some(result) = self.results.get_mut(&changed) {
            result.status = crate::result::ResultStatus::Stale;
        }
        if let Some(owner) = self.history.owner(changed) {
            let recipe = self
                .history
                .recipes
                .get_mut(&owner)
                .ok_or(Error::Missing("recipe owner"))?;
            recipe.revision = recipe
                .revision
                .checked_add(1)
                .ok_or(Error::Overflow("recipe revision"))?;
            recipe.state = if missing {
                crate::history::EvaluationState::Unresolved(
                    "output was deleted or transferred".into(),
                )
            } else {
                crate::history::EvaluationState::Dirty("output geometry edited".into())
            };
        }
        Ok(())
    }
}
