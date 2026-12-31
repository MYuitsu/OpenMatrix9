// SPDX-License-Identifier: LGPL-2.1-or-later
//! Halo, cluster and baguette builders (`LAMYNUS-L2-04-11`).
//!
//! This module owns the Matrix command surface for the gem-layout family:
//!
//! * `BuilderHalo` / `gvHaloBuilder` — accent ring around one center stone (`-001`).
//! * `BuilderClusterBuilderOld` / `gvClusterBuilder` — edge-gem cluster (`-002`).
//! * `BuilderTaperBagChannel` / `gvTaperBagChannel` — baguette channel (`-003`).
//! * `BuilderTaperBagBetweenTwoCurves` / `gvTaperBagBetweenTwoCurves` — one tapered baguette
//!   between two walls (`-004`).
//! * `BuilderGemBetweenTwoCurves` / `gvGemsBetween2Crvs` — stones touching both curves (`-005`).
//! * `BuilderOrientToGem` / `OrientToGem` — align a companion object to a gem (`-006`).
//! * every committed layout stores one `lamynus.gem.cluster` feature, so re-running the builder
//!   edits the existing children instead of stacking a second halo (`-007`).
//!
//! The typed layout owner is `lamynus_core::gem_cluster`; this module only turns a command or a
//! window edit into one document transaction. The preview is pure session state and Apply is
//! atomic, so Cancel never leaves a phantom gem behind.

use lamynus_core::{
    Error, Result,
    gem::{GemId, GemInstance, GemRecord, GemSpec, build_mesh, gem_record_in},
    gem_cluster::{
        CLUSTER_EXTENSION_SLOT, ChannelParams, ClusterFeature, ClusterKind, ClusterParams,
        ClusterStart, HaloParams, MAX_ACCENTS, OrientOptions, baguette_channel, cluster_layout,
        gems_between_curves, halo_layout, orient_to_gem, tapered_baguette,
    },
    geometry::{Curve, Geometry, Transform},
    identity::{LayerId, ObjectId, SourceStamp},
    model::{Entity, GEM_EXTENSION_SLOT},
    transaction::Mutation,
};

use super::Controller;

mod stages;
pub use stages::ClusterStageAction;

/// `Builder Halo` palette icon / `gvHaloBuilder` command.
pub const HALO: &str = "BuilderHalo";
/// `Cluster Builder` palette icon / `gvClusterBuilder` command.
pub const CLUSTER: &str = "BuilderClusterBuilderOld";
/// `Baguette Channel` palette icon / `gvTaperBagChannel` command.
pub const CHANNEL: &str = "BuilderTaperBagChannel";
/// `Tapered Baguette Between Two Curves` palette icon / command.
pub const TAPERED: &str = "BuilderTaperBagBetweenTwoCurves";
/// `Gems Between 2 Curves` palette icon / `gvGemsBetween2Crvs` command.
pub const BETWEEN: &str = "BuilderGemBetweenTwoCurves";
/// `Orient to Gem` palette icon / `OrientToGem` command.
pub const ORIENT: &str = "BuilderOrientToGem";

/// The builder an open session represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum ClusterTool {
    Halo,
    Cluster,
    Channel,
    Tapered,
    Between,
    Orient,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrientPick { Gems, Objects }

impl ClusterTool {
    /// The Matrix command id the window and the command line report.
    pub fn command(self) -> &'static str {
        match self {
            Self::Halo => HALO,
            Self::Cluster => CLUSTER,
            Self::Channel => CHANNEL,
            Self::Tapered => TAPERED,
            Self::Between => BETWEEN,
            Self::Orient => ORIENT,
        }
    }
    /// The Matrix command-line name; the manual quotes these names.
    pub fn typed_name(self) -> &'static str {
        match self {
            Self::Halo => "gvHaloBuilder",
            Self::Cluster => "gvClusterBuilder",
            Self::Channel => "gvTaperBagChannel",
            Self::Tapered => "gvTaperBagBetweenTwoCurves",
            Self::Between => "gvGemsBetween2Crvs",
            Self::Orient => "OrientToGem",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Halo => "Halo Builder",
            Self::Cluster => "Cluster Builder",
            Self::Channel => "Baguette Channel",
            Self::Tapered => "Tapered Baguette Between Two Curves",
            Self::Between => "Gems Between 2 Curves",
            Self::Orient => "Orient to Gem",
        }
    }
    /// Curve tools take two walls; the two remaining tools take a center gem.
    pub fn uses_curves(self) -> bool {
        matches!(self, Self::Channel | Self::Tapered | Self::Between)
    }
    pub fn uses_center(self) -> bool {
        matches!(self, Self::Halo | Self::Cluster | Self::Orient)
    }
}

/// Whether this module owns the feature id.
pub fn handles(feature: &str) -> bool {
    matches!(
        feature,
        HALO | CLUSTER | CHANNEL | TAPERED | BETWEEN | ORIENT
    )
}

/// The typed command names that reach the same services.
pub fn command_name(text: &str) -> Option<&'static str> {
    match text.trim().to_ascii_lowercase().as_str() {
        "gvhalobuilder" | "halobuilder" | "halo builder" | "halo" => Some(HALO),
        "gvclusterbuilder" | "clusterbuilder" | "cluster builder" | "cluster" => Some(CLUSTER),
        "gvtaperbagchannel" | "taperbagchannel" | "baguettechannel" | "baguette channel" => Some(CHANNEL),
        "gvtaperbagbetweentwocurves" | "taperbagbetweentwocurves" => Some(TAPERED),
        "gvgemsbetween2crvs" | "gemsbetweencurves" | "gemsbetween2curves" | "gems between 2 curves" => Some(BETWEEN),
        "orienttogem" | "orient to gem" | "lamynus-gem-009" => Some(ORIENT),
        _ => [HALO, CLUSTER, CHANNEL, TAPERED, BETWEEN, ORIENT]
            .into_iter().find(|feature| feature.eq_ignore_ascii_case(text.trim())),
    }
}

/// The typed layout parameters of one session.
#[derive(Debug, Clone)]
pub enum LayoutKind {
    Halo(HaloParams),
    Cluster(ClusterParams),
    Channel(ChannelParams),
}

impl LayoutKind {
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Halo(_) => "halo",
            Self::Cluster(_) => "cluster",
            Self::Channel(_) => "channel",
        }
    }
    pub fn to_feature(
        &self,
        center: Option<ObjectId>,
        curves: [Option<ObjectId>; 2],
        accents: Vec<GemId>,
    ) -> ClusterFeature {
        let kind = match self {
            Self::Halo(params) => ClusterKind::Halo {
                params: params.clone(),
            },
            Self::Cluster(params) => ClusterKind::Cluster {
                params: params.clone(),
            },
            Self::Channel(params) => ClusterKind::Channel {
                params: params.clone(),
            },
        };
        let mut feature = ClusterFeature::new(kind, center, curves);
        feature.accents = accents;
        feature
    }
}

/// Active step in the Matrix-style Cluster Builder (Step 1: Gems, Step 2: Under Bezels, Step 3: Prongs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterStep {
    Gems,
    UnderBezels,
    Prongs,
}

/// One open halo/cluster/baguette builder. The session is the whole preview: no document object
/// exists until Apply commits one transaction.
#[derive(Debug, Clone)]
pub struct GemClusterSession {
    pub tool: ClusterTool,
    pub kind: LayoutKind,
    pub cluster_step: ClusterStep,
    /// Explicit Add/Undo commands publish one stage and keep the builder open.
    pub stages_used: bool,
    published_accents: std::sync::Arc<[GemInstance]>,
    pub stage_preview_clean: bool,
    /// The center gem (`-001`, `-002` and `-006`).
    pub center: Option<ObjectId>,
    pub center_instance: Option<GemInstance>,
    pub construction: Option<std::sync::Arc<lamynus_core::gem_cluster::ClusterBoundary>>,
    /// The two wall curves in selection order.
    pub curves: Vec<(ObjectId, Curve)>,
    /// The current preview accents; this is never written to the document before Apply.
    pub accents: Vec<GemInstance>,
    /// Optional generated metal preview meshes (halo rail/prongs, cluster under-bezels/prongs).
    pub metal_previews: Vec<(String, lamynus_core::geometry::Mesh)>,
    /// The entity that stores the `lamynus.gem.cluster` feature: the center gem or the first curve.
    pub host: Option<ObjectId>,
    /// The existing feature when the builder was opened for an edit (`-007`).
    pub edit: Option<ClusterFeature>,
    /// Revisions of source objects and existing children used by this preview.
    layout_sources: Vec<SourceStamp>,
    /// Selecting a center gem or the two source curves after opening a builder.
    pub layout_pick: bool,
    pub picking_channel_start: bool,
    /// World-space start marker, evaluated once per preview for all four viewports.
    pub channel_start_point: Option<lamynus_core::geometry::Point3>,
    /// The object a `-006` session orients.
    pub orient_object: Option<ObjectId>,
    pub orient_options: OrientOptions,
    orient_sources: Option<(SourceStamp, SourceStamp)>,
    pub orient_gems: Vec<(SourceStamp, GemInstance)>,
    pub orient_objects: Vec<SourceStamp>,
    pub orient_pick: Option<OrientPick>,
    orient_guide: Option<lamynus_core::gem::GemMesh>,
    orient_guide_id: Option<ObjectId>,
    orient_guide_binding: Option<(SourceStamp, SourceStamp, bool)>,
    /// Keep the kernel B-Rep body when the kernel is compiled in.
    pub brep: bool,
    pub status: Option<String>,
}

impl GemClusterSession {
    pub fn layout_sources_current(&self, document: &lamynus_core::model::Document) -> bool {
        self.layout_sources.iter().all(|stamp| document.resolve(stamp).is_ok())
    }

    fn orient_check_count(&self, limits: &lamynus_core::budget::Limits) -> Result<()> {
        if self.orient_gems.len() as u64 > limits.max_outputs || self.orient_objects.len() as u64 > limits.max_outputs {
            return Err(Error::Budget("orient sources"));
        }
        let count = self.orient_gems.len().checked_mul(self.orient_objects.len())
            .ok_or(Error::Budget("orient outputs"))?;
        if count as u64 > limits.max_outputs { return Err(Error::Budget("orient outputs")); }
        Ok(())
    }

    fn orient_refresh_primary(&mut self) {
        self.center = self.orient_gems.first().map(|(stamp, _)| stamp.object);
        self.center_instance = self.orient_gems.first().map(|(_, gem)| gem.clone());
        self.orient_object = self.orient_objects.first().map(|stamp| stamp.object);
        self.orient_sources = self.orient_gems.first().zip(self.orient_objects.first())
            .map(|((gem, _), object)| (*gem, *object));
    }

    pub fn orient_sources_current(&self, document: &lamynus_core::model::Document) -> bool {
        !self.orient_gems.is_empty() && !self.orient_objects.is_empty()
            && self.orient_gems.iter().all(|(stamp, _)| document.resolve(stamp).is_ok())
            && self.orient_objects.iter().all(|stamp| document.resolve(stamp).is_ok())
    }

    /// A materialized guide must still describe the current reference stone and scale.
    pub fn orient_guide_current(&self, document: &lamynus_core::model::Document) -> bool {
        let Some((guide, source, scale)) = self.orient_guide_binding else { return true };
        let Some(entity) = document.entities.get(&guide.object) else { return true };
        self.orient_gems.first().is_some_and(|(stamp, _)| *stamp == source)
            && self.orient_options.scale_to_gem == scale
            && entity.geometry_revision == guide.geometry_revision
    }

    pub fn orient_placements(&self, document: &lamynus_core::model::Document) -> Result<Vec<(SourceStamp, Transform)>> {
        if self.orient_gems.is_empty() || self.orient_objects.is_empty() {
            return Err(Error::Missing("orient sources"));
        }
        let count = self.orient_gems.len().checked_mul(self.orient_objects.len())
            .ok_or(Error::Budget("orient outputs"))?;
        let mut result = Vec::new();
        result.try_reserve_exact(count).map_err(|_| Error::Budget("orient outputs"))?;
        for (stamp, _) in &self.orient_gems {
            document.resolve(stamp).map_err(|_| Error::Stale("orient gem changed"))?;
        }
        for stamp in &self.orient_objects {
            let object = document.resolve(stamp).map_err(|_| Error::Stale("orient object changed"))?;
            for (_, gem) in &self.orient_gems {
                result.push((*stamp, orient_to_gem(gem, &object.placement, &self.orient_options)?));
            }
        }
        Ok(result)
    }

    pub fn orient_placement(&self, document: &lamynus_core::model::Document) -> Result<Transform> {
        let (gem_stamp, object_stamp) = self.orient_sources.ok_or(Error::Missing("orient sources"))?;
        if document.stamp(gem_stamp.object).ok() != Some(gem_stamp)
            || document.stamp(object_stamp.object).ok() != Some(object_stamp) {
            return Err(Error::Stale("orient sources changed"));
        }
        let gem = self.center_instance.as_ref().ok_or(Error::Missing("orient gem"))?;
        let object = document.entities.get(&object_stamp.object).ok_or(Error::Stale("orient object"))?;
        orient_to_gem(gem, &object.placement, &self.orient_options)
    }

    pub fn preview_count(&self) -> usize {
        if self.tool == ClusterTool::Orient {
            return self.orient_gems.len().saturating_mul(self.orient_objects.len());
        }
        self.accents.len()
    }
    pub fn summary(&self) -> String {
        match &self.kind {
            LayoutKind::Halo(params) => format!(
                "Halo · {} accents · {:.2} mm gap · {:.2} mm from center · {:.1}°",
                self.accents.len(),
                params.spacing_mm,
                params.spacing_from_center_mm,
                params.angle_deg
            ),
            LayoutKind::Cluster(params) => format!(
                "Cluster · {} accents · XY {:.2} · Z {:.2} mm · {:.1}°",
                self.accents.len(),
                params.xy_offset_mm,
                params.z_offset_mm,
                params.degree_deg
            ),
            LayoutKind::Channel(params) if self.tool == ClusterTool::Channel => format!(
                "Baguette Channel · {} stones · gap {:.2} mm", self.accents.len(), params.spacing_mm
            ),
            LayoutKind::Channel(params) => format!(
                "{} · {} stones · gap {:.2} mm · taper {:.0}%",
                if self.tool == ClusterTool::Between {
                    "Gems between curves"
                } else if self.tool == ClusterTool::Tapered {
                    "Tapered baguette"
                } else {
                    "Baguette channel"
                },
                self.accents.len(),
                params.spacing_mm,
                params.taper * 100.0
            ),
        }
    }
    pub fn prompt(&self) -> String {
        if self.picking_channel_start {
            return "Change Start: pick a point on either channel wall".to_owned();
        }
        if self.tool == ClusterTool::Orient {
            return match self.orient_pick {
                Some(OrientPick::Gems) => "OrientToGem: select gems, Enter when done".to_owned(),
                Some(OrientPick::Objects) => "OrientToGem: select objects, Enter when done".to_owned(),
                None => format!("OrientToGem: ScaleToGem={} | Set to Gems / Cancel",
                    if self.orient_options.scale_to_gem { "Yes" } else { "No" }),
            };
        }
        if self.layout_pick {
            return if self.tool == ClusterTool::Cluster { format!("{}: select center gem or closed construction curve", self.tool.typed_name()) }
                else if self.tool.uses_center() { format!("{}: select center gem", self.tool.typed_name()) }
                else { format!("{}: select curve {} of 2", self.tool.typed_name(), self.curves.len() + 1) };
        }
        match &self.kind {
            LayoutKind::Halo(_) => format!(
                "{}: spacing=0.3 angle=0 count=auto | Apply/Cancel",
                self.tool.typed_name()
            ),
            LayoutKind::Cluster(params) => format!(
                "{}: XY={:.2} Z={:.2} Degree={:.1} count={} start={:?} | Apply/Cancel",
                self.tool.typed_name(), params.xy_offset_mm, params.z_offset_mm, params.degree_deg,
                params.count.map_or_else(|| "auto".to_owned(), |count| count.to_string()), params.start
            ),
            LayoutKind::Channel(params) => match self.tool {
                ClusterTool::Tapered => format!(
                    "{}: PointA=0.5 PointB=0.5 WidthBottom= WidthTop= Flip=Off | Apply/Cancel",
                    self.tool.typed_name()
                ),
                ClusterTool::Between => format!(
                    "{}: Spacing=0.2 Mode=Spacing|Shape GemTop=Off Flip=Off | Apply/Cancel",
                    self.tool.typed_name()
                ),
                _ => format!(
                    "{}: Spacing={:.2} mm · {} stones",
                    self.tool.typed_name(), params.spacing_mm, self.preview_count()
                ),
            },
        }
    }
}

/// The default accent stone: a small round diamond that reads as a melee.
fn default_accent() -> Result<GemSpec> {
    GemSpec::round(1.3, 0.8)
}

/// The default channel section: a 4 x 1.5 mm baguette.
fn default_baguette() -> Result<GemSpec> {
    GemSpec::baguette(4.0, 1.5, 0.0, 1.2, 0.15)
}

fn default_section(tool: ClusterTool) -> Result<GemSpec> {
    match tool {
        ClusterTool::Between => GemSpec::round(1.5, 1.0),
        ClusterTool::Tapered => GemSpec::baguette(5.0, 2.0, 0.0, 1.6, 0.15),
        _ => default_baguette(),
    }
}

fn selected_curves(
    controller: &Controller,
    selection: &[ObjectId],
) -> Result<Vec<(ObjectId, Curve)>> {
    let limits = *controller.coordinator.limits();
    let mut curves = Vec::new();
    for id in selection {
        let entity = controller
            .document()
            .entities
            .get(id)
            .ok_or(Error::Stale("gem cluster selection"))?;
        if let Geometry::Curve(curve) = &entity.geometry {
            let baked = if entity.placement == Transform::identity() {
                curve.clone()
            } else {
                match lamynus_core::top11::bake_geometry(
                    &Geometry::Curve(curve.clone()),
                    entity.placement,
                    &limits,
                )? {
                    Geometry::Curve(curve) => curve,
                    _ => return Err(Error::Invalid("gem cluster curve")),
                }
            };
            curves.push((*id, baked));
        }
    }
    Ok(curves)
}

fn selected_gems(controller: &Controller, selection: &[ObjectId]) -> Vec<ObjectId> {
    selection
        .iter()
        .copied()
        .filter(|id| gem_record_in(controller.document(), *id).is_some())
        .collect()
}

fn instance_for(controller: &Controller, id: ObjectId) -> Result<GemInstance> {
    let record = gem_record_in(controller.document(), id)
        .ok_or(Error::Invalid("gem cluster needs a gem"))?;
    let entity = controller
        .document()
        .entities
        .get(&id)
        .ok_or(Error::Stale("gem cluster center"))?;
    Ok(GemInstance {
        spec: record.spec,
        placement: entity.placement,
        label: record.asset,
    })
}

impl GemClusterSession {
    fn set_center_source(&mut self, controller: &Controller, id: ObjectId) -> Result<()> {
        if self.tool == ClusterTool::Cluster && gem_record_in(controller.document(), id).is_none() {
            let (_, curve) = selected_curves(controller, &[id])?.pop()
                .ok_or(Error::Invalid("select a center gem or a closed construction curve"))?;
            let boundary = lamynus_core::gem_cluster::ClusterBoundary::from_curve(
                &curve, controller.document().effective_tolerance()?.absolute_mm, controller.coordinator.limits())?;
            self.construction = Some(std::sync::Arc::new(boundary));
            self.center_instance = None;
        } else {
            self.center_instance = Some(instance_for(controller, id)?);
            self.construction = None;
        }
        self.center = Some(id);
        self.host = Some(id);
        Ok(())
    }

    /// Open the builder for `tool` from the current selection.
    ///
    /// A center gem that already carries the matching `lamynus.gem.cluster` feature opens as an
    /// edit session, so Halo > Edit regenerates the existing stones instead of adding a second
    /// halo (`-007`). Every other selection opens a fresh preview.
    fn open(tool: ClusterTool, controller: &Controller) -> Result<Self> {
        let selection = controller.selected_ordered();
        let mut session = Self {
            tool,
            kind: LayoutKind::Halo(HaloParams::new(default_accent()?)?),
            cluster_step: ClusterStep::Gems,
            stages_used: false,
            published_accents: Default::default(),
            stage_preview_clean: false,
            center: None,
            center_instance: None,
            construction: None,
            curves: Vec::new(),
            accents: Vec::new(),
            metal_previews: Vec::new(),
            host: None,
            edit: None,
            layout_sources: Vec::new(),
            layout_pick: false,
            picking_channel_start: false,
            channel_start_point: None,
            orient_object: None,
            orient_options: OrientOptions::default(),
            orient_sources: None,
            orient_gems: Vec::new(),
            orient_objects: Vec::new(),
            orient_pick: None,
            orient_guide: None,
            orient_guide_id: None,
            orient_guide_binding: None,
            brep: cfg!(feature = "occt-brep"),
            status: None,
        };
        if tool == ClusterTool::Orient {
            let gems = selected_gems(controller, &selection);
            for id in &gems {
                session.orient_gems.push((controller.document().stamp(*id)?, instance_for(controller, *id)?));
            }
            for id in selection.iter().filter(|id| !gems.contains(id)) {
                session.orient_objects.push(controller.document().stamp(*id)?);
            }
            session.orient_check_count(controller.coordinator.limits())?;
            session.orient_refresh_primary();
            session.orient_pick = if session.orient_gems.is_empty() { Some(OrientPick::Gems) }
                else if session.orient_objects.is_empty() { Some(OrientPick::Objects) } else { None };
        } else if tool.uses_center() {
            let candidates: Vec<_> = selection.iter().copied().filter(|id|
                gem_record_in(controller.document(), *id).is_some() || tool == ClusterTool::Cluster
                    && controller.document().entities.get(id).is_some_and(|e| matches!(e.geometry, Geometry::Curve(_)))
            ).collect();
            let center = match candidates.as_slice() {
                [id] => { session.set_center_source(controller, *id)?; Some(*id) }
                [] => None,
                _ => return Err(Error::Invalid("select one center source")),
            };
            session.layout_pick = center.is_none();
            if let Some(center) = center && let Some(feature) = matching_layout_feature(controller, center, tool, None)?
            {
                session.kind = LayoutKind::from_feature(&feature)?;
                session.edit = Some(feature);
            } else {
                let params = default_accent()?;
                session.kind = match tool {
                    ClusterTool::Halo => LayoutKind::Halo(HaloParams::new(params)?),
                    _ => LayoutKind::Cluster(ClusterParams::new(params)?),
                };
            }
        } else {
            session.curves = selected_curves(controller, &selection)?;
            if session.curves.len() > 2 {
                return Err(Error::Invalid("gem cluster needs two curves"));
            }
            session.layout_pick = session.curves.len() < 2;
            session.host = session.curves.first().map(|(id, _)| *id);
            if let Some(host) = session.host.filter(|_| !session.layout_pick)
                && let Some(feature) = matching_layout_feature(controller, host, tool,
                    Some([session.curves[0].0, session.curves[1].0]))?
            {
                session.kind = LayoutKind::from_feature(&feature)?;
                session.edit = Some(feature);
            } else {
                let mut params = ChannelParams::new(default_section(tool)?)?;
                if tool == ClusterTool::Tapered {
                    params.point_a = 0.5;
                    params.point_b = 0.5;
                    params.taper = 0.65;
                    params.straight = false;
                }
                session.kind = LayoutKind::Channel(params);
            }
        }
        if tool != ClusterTool::Orient {
            let mut ids = std::collections::BTreeSet::new();
            ids.extend(session.center);
            ids.extend(session.curves.iter().map(|(id, _)| *id));
            if let Some(edit) = &session.edit {
                ids.extend(edit.accents.iter().map(|id| id.object()));
                ids.extend(edit.metal_objects.iter().copied());
                ids.extend(edit.edge_profile_object);
            }
            session.layout_sources = ids.into_iter()
                .map(|id| controller.document().stamp(id))
                .collect::<Result<Vec<_>>>()?;
        }
        if !session.layout_pick {
            if let Err(error) = session.recompute(controller.coordinator.limits()) {
                if !matches!(session.kind, LayoutKind::Channel(_)) { return Err(error); }
                session.accents.clear();
                session.status = Some(error.to_string());
            }
        }
        Ok(session)
    }

    /// Recompute the whole preview from the typed parameters. Nothing is written.
    pub fn recompute(&mut self, limits: &lamynus_core::budget::Limits) -> Result<()> {
        self.stage_preview_clean = false;
        self.orient_guide = if self.tool == ClusterTool::Orient {
            self.center_instance.as_ref().map(|gem| {
                let mesh = build_mesh(&gem.spec)?;
                mesh.mesh.validate(limits)?;
                Ok::<_, Error>(mesh)
            }).transpose()?
        } else { None };
        self.channel_start_point = match (&self.kind, self.curves.as_slice()) {
            (LayoutKind::Channel(params), [(_, rail), _]) if self.tool == ClusterTool::Channel => {
                let length = lamynus_core::curve_ops::arc_length(rail, limits)?;
                let start = params.start_fraction.unwrap_or(params.point_a);
                let t = lamynus_core::curve_ops::parameter_at_length(rail, length * start, limits)?;
                Some(lamynus_core::curve_ops::point_at(rail, t, limits)?)
            }
            _ => None,
        };
        let (accents, metal) = if self.tool == ClusterTool::Orient {
            (Vec::new(), Vec::new())
        } else {
            self.layout_with_metal(limits)?
        };
        self.accents = accents;
        self.metal_previews = metal;
        self.status = None;
        Ok(())
    }

    fn layout_with_metal(
        &self,
        limits: &lamynus_core::budget::Limits,
    ) -> Result<(Vec<GemInstance>, Vec<(String, lamynus_core::geometry::Mesh)>)> {
        match &self.kind {
            LayoutKind::Halo(params) => {
                let center = self
                    .center_instance
                    .as_ref()
                    .ok_or(Error::Missing("halo center"))?;
                let layout = halo_layout(center, params)?;
                let metal = lamynus_core::gem_cluster::halo_metal_meshes(center, &layout)?;
                Ok((layout.accents, metal))
            }
            LayoutKind::Cluster(params) => {
                let center = self.center_instance.as_ref();
                if self.stages_used && self.cluster_step != ClusterStep::Gems {
                    let metal = self.cluster_step.metal_meshes(params, &self.published_accents, center)?;
                    return Ok((self.published_accents.to_vec(), metal));
                }
                let layout = match (&self.construction, center) {
                    (Some(boundary), None) => boundary.layout(params)?,
                    (None, Some(gem)) => cluster_layout(gem, params)?,
                    _ => return Err(Error::Missing("cluster center")),
                };
                let mut metal = lamynus_core::gem_cluster::cluster_under_bezel_meshes(center, &layout)?;
                metal.extend(lamynus_core::gem_cluster::cluster_prong_meshes(center, &layout)?);
                Ok((layout.accents, metal))
            }
            LayoutKind::Channel(params) => {
                let [(_, a), (_, b)] = self.curves.as_slice() else {
                    return Err(Error::Missing("gem cluster curves"));
                };
                let gems = match self.tool {
                    ClusterTool::Tapered => vec![tapered_baguette(a, b, params, limits)?.instance],
                    ClusterTool::Between => gems_between_curves(a, b, params, limits)?
                        .gems
                        .into_iter()
                        .map(|gem| gem.instance)
                        .collect(),
                    _ => baguette_channel(a, b, params, limits)?
                        .gems
                        .into_iter()
                        .map(|gem| gem.instance)
                        .collect(),
                };
                Ok((gems, Vec::new()))
            }
        }
    }
}

impl LayoutKind {
    fn from_feature(feature: &ClusterFeature) -> Result<Self> {
        Ok(match &feature.kind {
            ClusterKind::Halo { params } => Self::Halo(params.clone()),
            ClusterKind::Cluster { params } => Self::Cluster(params.clone()),
            ClusterKind::Channel { params } => Self::Channel(params.clone()),
        })
    }
}

fn tool_matches(tool: ClusterTool, feature: &ClusterFeature) -> bool {
    matches!(
        (tool, &feature.kind),
        (ClusterTool::Halo, ClusterKind::Halo { .. })
            | (ClusterTool::Cluster, ClusterKind::Cluster { .. })
            | (
                ClusterTool::Channel | ClusterTool::Tapered | ClusterTool::Between,
                ClusterKind::Channel { .. }
            )
    )
}

/// One source currently owns one layout record; never silently replace a different one.
fn matching_layout_feature(controller: &Controller, host: ObjectId, tool: ClusterTool,
    curves: Option<[ObjectId; 2]>) -> Result<Option<ClusterFeature>> {
    let Some(mut feature) = controller.cluster_feature(host)? else { return Ok(None) };
    if !tool_matches(tool, &feature) {
        return Err(Error::Unsupported("source already owns a different gem layout"));
    }
    if let Some(curves) = curves {
        if feature.curves != [Some(curves[0]), Some(curves[1])] {
            return Err(Error::Invalid("existing gem layout uses different curves"));
        }
        let expected = channel_builder(tool).ok_or(Error::Invalid("channel builder"))?;
        match feature.channel_builder {
            Some(actual) if actual == expected => {}
            Some(_) => return Err(Error::Unsupported("source already owns a different channel builder")),
            None => {
                if !legacy_channel_matches(controller, &feature, tool, curves)? {
                    return Err(Error::Unsupported("legacy channel layout does not match this builder"));
                }
                // Record the chosen builder only when the edit is committed.
                feature.channel_builder = Some(expected);
            }
        }
    } else if feature.center != Some(host) {
        return Err(Error::Stale("gem layout center"));
    }
    Ok(Some(feature))
}

/// Admit a legacy feature only if the requested builder reproduces its existing children.
fn legacy_channel_matches(controller: &Controller, feature: &ClusterFeature, tool: ClusterTool,
    ids: [ObjectId; 2]) -> Result<bool> {
    let ClusterKind::Channel { params } = &feature.kind else { return Ok(false) };
    let curves = selected_curves(controller, &ids)?;
    let [(_, a), (_, b)] = curves.as_slice() else { return Ok(false) };
    let limits = controller.coordinator.limits();
    let proposed = match tool {
        ClusterTool::Channel => baguette_channel(a, b, params, limits)
            .map(|layout| layout.gems.into_iter().map(|gem| gem.instance).collect::<Vec<_>>()),
        ClusterTool::Tapered => tapered_baguette(a, b, params, limits).map(|gem| vec![gem.instance]),
        ClusterTool::Between => gems_between_curves(a, b, params, limits)
            .map(|layout| layout.gems.into_iter().map(|gem| gem.instance).collect::<Vec<_>>()),
        _ => return Ok(false),
    };
    let Ok(proposed) = proposed else { return Ok(false) };
    if proposed.is_empty() || proposed.len() != feature.accents.len() { return Ok(false); }
    for (gem, id) in proposed.iter().zip(&feature.accents) {
        let Ok(existing) = instance_for(controller, id.object()) else { return Ok(false) };
        if existing.spec != gem.spec || (0..4).any(|i| (0..4).any(|j|
            (existing.placement.0[i][j] - gem.placement.0[i][j]).abs() > 1e-8)) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn channel_builder(tool: ClusterTool) -> Option<lamynus_core::gem_cluster::ChannelBuilder> {
    use lamynus_core::gem_cluster::ChannelBuilder;
    match tool {
        ClusterTool::Channel => Some(ChannelBuilder::Channel),
        ClusterTool::Tapered => Some(ChannelBuilder::Tapered),
        ClusterTool::Between => Some(ChannelBuilder::Between),
        _ => None,
    }
}

impl Controller {
    /// Resolve Matrix command aliases and macros before any add-on override.
    pub(super) fn dispatch_shared_gem_cluster(&mut self, input: &str) -> Option<Result<()>> {
        let text = input.trim().trim_start_matches('_');
        if let Some(feature) = command_name(text) {
            return Some(self.dispatch_gem_cluster(feature));
        }
        let mut tokens = text.split_whitespace();
        let feature = command_name(tokens.next()?.trim_start_matches('_'))?;
        let tokens: Vec<_> = tokens.collect();
        Some((|| {
            for (index, token) in tokens.iter().enumerate() {
                if ["enter", "apply", "cancel", "esc", "addgems", "addbezels", "addprongs", "undostage", "selectstage"].iter().any(|word|
                    token.trim_start_matches('_').eq_ignore_ascii_case(word)) && index + 1 != tokens.len() {
                    return Err(Error::Invalid("gem layout macro command must be last"));
                }
            }
            self.dispatch_gem_cluster(feature)?;
            for token in tokens {
                let token = token.trim_start_matches('_');
                let option = token.split_once('=').map_or_else(|| token.to_owned(),
                    |(key, value)| format!("{key}={}", value.trim_start_matches('_')));
                if let Err(error) = self.gem_cluster_text(&option).unwrap_or(Err(Error::Invalid("gem layout macro option"))) {
                    self.gem_cluster_cancel();
                    return Err(error);
                }
            }
            Ok(())
        })())
    }

    pub fn gem_orient_request_pick(&mut self, pick: OrientPick) -> Result<()> {
        let session = self.gem_cluster.as_mut().filter(|session| session.tool == ClusterTool::Orient)
            .ok_or(Error::Missing("orient session"))?;
        session.orient_pick = Some(pick);
        Ok(())
    }

    pub fn gem_orient_pick_object(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_cluster.clone().filter(|session| session.tool == ClusterTool::Orient)
            .ok_or(Error::Missing("orient session"))?;
        let stamp = self.document().stamp(id)?;
        match session.orient_pick.ok_or(Error::Missing("orient selection mode"))? {
            OrientPick::Gems => {
                let gem = instance_for(self, id)?;
                if let Some(index) = session.orient_gems.iter().position(|(source, _)| source.object == id) {
                    session.orient_gems.remove(index);
                } else { session.orient_gems.push((stamp, gem)); }
            }
            OrientPick::Objects => {
                if gem_record_in(self.document(), id).is_some() { return Err(Error::Invalid("select an object, not a gem")); }
                if let Some(index) = session.orient_objects.iter().position(|source| source.object == id) {
                    session.orient_objects.remove(index);
                } else { session.orient_objects.push(stamp); }
            }
        }
        session.orient_check_count(self.coordinator.limits())?;
        session.orient_refresh_primary();
        session.recompute(self.coordinator.limits())?;
        self.gem_cluster = Some(session);
        Ok(())
    }

    pub fn gem_orient_finish_pick(&mut self) -> Result<()> {
        let session = self.gem_cluster.as_mut().filter(|session| session.tool == ClusterTool::Orient)
            .ok_or(Error::Missing("orient session"))?;
        session.orient_pick = match session.orient_pick {
            Some(OrientPick::Gems) if session.orient_gems.is_empty() => return Err(Error::Missing("orient gems")),
            Some(OrientPick::Gems) if session.orient_objects.is_empty() => Some(OrientPick::Objects),
            Some(OrientPick::Objects) if session.orient_objects.is_empty() => return Err(Error::Missing("orient objects")),
            _ => None,
        };
        Ok(())
    }

    pub fn gem_orient_cancel_pick(&mut self) -> Result<()> {
        let session = self.gem_cluster.as_mut().filter(|session| session.tool == ClusterTool::Orient)
            .ok_or(Error::Missing("orient session"))?;
        if session.orient_gems.is_empty() || session.orient_objects.is_empty() {
            return Err(Error::Missing("orient sources"));
        }
        session.orient_pick = None;
        Ok(())
    }

    /// Open a halo/cluster/baguette builder from the current selection.
    pub fn dispatch_gem_cluster(&mut self, feature: &str) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let tool = match feature {
            HALO => ClusterTool::Halo,
            CLUSTER => ClusterTool::Cluster,
            CHANNEL => ClusterTool::Channel,
            TAPERED => ClusterTool::Tapered,
            BETWEEN => ClusterTool::Between,
            ORIENT => ClusterTool::Orient,
            _ => return Err(Error::Unsupported("gem cluster command")),
        };
        if self.gem_session.is_some() || self.gem_editor.is_some() || self.gem_placement.is_some() {
            return Err(Error::Busy);
        }
        let session = GemClusterSession::open(tool, self)?;
        self.events.emit(
            crate::command_events::EventKind::Started,
            tool.command(),
            tool.title(),
            None,
        );
        self.gem_cluster = Some(session);
        Ok(())
    }

    /// The open builder, if any.
    pub fn gem_cluster_session(&self) -> Option<&GemClusterSession> {
        self.gem_cluster.as_ref()
    }

    /// Store an edited session after a successful recompute. Invalid parameters keep the old
    /// preview, so a window edit can never leave a half-updated builder.
    pub fn gem_cluster_set(&mut self, mut session: GemClusterSession) -> Result<()> {
        if session.tool != ClusterTool::Orient && !session.layout_sources_current(self.document()) {
            return Err(Error::Stale("gem layout sources changed"));
        }
        if !session.layout_pick {
            if let Err(error) = session.recompute(self.coordinator.limits()) {
                if session.status.is_none() && session.tool != ClusterTool::Channel { return Err(error); }
                session.accents.clear();
                session.status = Some(error.to_string());
            }
        }
        self.gem_cluster = Some(session);
        Ok(())
    }

    /// Add a source curve to a channel builder opened before its selection.
    pub fn gem_cluster_pick_curve(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_cluster.clone().ok_or(Error::Missing("gem layout session"))?;
        if !session.layout_pick || session.tool.uses_center() || session.tool == ClusterTool::Orient {
            return Err(Error::Invalid("gem layout curve selection"));
        }
        if !session.layout_sources_current(self.document()) { return Err(Error::Stale("gem layout sources changed")); }
        if session.curves.iter().any(|(selected, _)| *selected == id) {
            return Err(Error::Invalid("select a different curve"));
        }
        let mut selected = selected_curves(self, &[id])?;
        let curve = selected.pop().ok_or(Error::Invalid("select a curve"))?;
        session.curves.push(curve);
        session.layout_sources.push(self.document().stamp(id)?);
        if session.curves.len() == 2 {
            let host = session.curves[0].0;
            session.host = Some(host);
            if let Some(feature) = matching_layout_feature(self, host, session.tool,
                Some([session.curves[0].0, session.curves[1].0]))? {
                session.kind = LayoutKind::from_feature(&feature)?;
                for child in &feature.accents { session.layout_sources.push(self.document().stamp(child.object())?); }
                session.edit = Some(feature);
            }
            session.layout_pick = false;
            if let Err(error) = session.recompute(self.coordinator.limits()) {
                session.accents.clear();
                session.status = Some(error.to_string());
            }
        }
        self.gem_cluster = Some(session);
        Ok(())
    }

    pub fn gem_cluster_request_center(&mut self) -> Result<()> {
        let session = self.gem_cluster.as_mut().ok_or(Error::Missing("gem layout session"))?;
        if !matches!(session.tool, ClusterTool::Halo | ClusterTool::Cluster) {
            return Err(Error::Invalid("gem layout center selection"));
        }
        session.layout_pick = true;
        Ok(())
    }

    pub fn gem_cluster_pick_center(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_cluster.clone().ok_or(Error::Missing("gem layout session"))?;
        if !session.layout_pick || !matches!(session.tool, ClusterTool::Halo | ClusterTool::Cluster) {
            return Err(Error::Invalid("gem layout center selection"));
        }
        session.set_center_source(self, id)?;
        session.stages_used = false;
        session.stage_preview_clean = false;
        let mut sources = vec![self.document().stamp(id)?];
        let edit = matching_layout_feature(self, id, session.tool, None)?;
        if let Some(feature) = &edit {
            session.kind = LayoutKind::from_feature(feature)?;
            if let Some(profile) = feature.edge_profile_object { sources.push(self.document().stamp(profile)?); }
            for child in &feature.accents { sources.push(self.document().stamp(child.object())?); }
            for metal in &feature.metal_objects {
                if self.document().entities.contains_key(metal) {
                    sources.push(self.document().stamp(*metal)?);
                }
            }
        }
        session.edit = edit;
        session.layout_sources = sources;
        session.layout_pick = false;
        session.recompute(self.coordinator.limits())?;
        self.gem_cluster = Some(session);
        Ok(())
    }

    /// Cancel: the session is dropped and the document was never touched.
    pub fn gem_cluster_cancel(&mut self) -> bool {
        let Some(session) = self.gem_cluster.take() else {
            return false;
        };
        self.events.emit(
            crate::command_events::EventKind::Finished,
            session.tool.command(),
            "gem layout canceled",
            Some(crate::command_events::EventOutcome::Cancelled),
        );
        true
    }

    /// The `lamynus.gem.cluster` feature on an entity, when it parses and validates.
    pub fn cluster_feature(&self, host: ObjectId) -> Result<Option<ClusterFeature>> {
        let Some(entity) = self.document().entities.get(&host) else {
            return Ok(None);
        };
        let Some(extension) = entity.extensions.get(CLUSTER_EXTENSION_SLOT) else {
            return Ok(None);
        };
        ClusterFeature::from_extension(extension)
            .map(Some)
            .map_err(|_| Error::Invalid("gem cluster feature record"))
    }

    /// Apply the open builder as one transaction.
    pub fn gem_cluster_apply(&mut self) -> Result<()> {
        let session = self
            .gem_cluster
            .clone()
            .ok_or(Error::Missing("gem cluster session"))?;
        if session.picking_channel_start {
            return Err(Error::Missing("pick a channel start point"));
        }
        let result = if session.stages_used {
            Ok(())
        } else if session.tool == ClusterTool::Orient {
            self.apply_orient_to_gem(&session)
        } else {
            self.apply_cluster_layout(&session, false)
        };
        match result {
            Ok(()) => {
                self.gem_cluster = None;
                if !self.finish_gem_command(session.tool.command()) { return Ok(()); }
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    session.tool.command(),
                    "gem layout applied",
                    None,
                );
                Ok(())
            }
            Err(error) => {
                self.gem_cluster = Some(session);
                Err(error)
            }
        }
    }

    #[cfg(feature = "occt-brep")]
    fn cluster_child_geometry_attested(
        &self,
        instance: &GemInstance,
        brep: bool,
    ) -> Result<(
        lamynus_core::geometry::Geometry,
        Option<lamynus_core::transaction::ExternalMemoryReservation>,
        Option<(lamynus_kernel::brep::TopologyAttestation, lamynus_core::transaction::ExternalMemoryReservation)>,
    )> {
        let mesh = build_mesh(&instance.spec)?;
        if !mesh.closed {
            return Err(Error::Invalid("gem mesh open"));
        }
        self.gem_geometry_with_attestation(mesh, brep)
    }

    #[cfg(not(feature = "occt-brep"))]
    fn cluster_child_geometry(
        &self,
        instance: &GemInstance,
        brep: bool,
    ) -> Result<(lamynus_core::geometry::Geometry, Option<lamynus_core::transaction::ExternalMemoryReservation>)> {
        let mesh = build_mesh(&instance.spec)?;
        if !mesh.closed {
            return Err(Error::Invalid("gem mesh open"));
        }
        self.gem_geometry_with_guard(mesh, brep)
    }

    fn apply_cluster_layout(&mut self, session: &GemClusterSession, edges_only: bool) -> Result<()> {
        if session.layout_pick { return Err(Error::Missing("select gem layout source")); }
        if session.status.is_some() { return Err(Error::Invalid("resolve gem layout preview error")); }
        if !session.layout_sources_current(self.document()) {
            return Err(Error::Stale("gem layout sources changed"));
        }
        if session.accents.len() > MAX_ACCENTS {
            return Err(Error::Budget("gem cluster accent count"));
        }
        let layer = self.gem_layer()?;
        let host = session.host.ok_or(Error::Missing("gem cluster host"))?;
        let host_entity = self
            .document()
            .entities
            .get(&host)
            .ok_or(Error::Stale("gem cluster host"))?
            .clone();
        let existing = session
            .edit
            .as_ref()
            .map(|feature| feature.accents.clone())
            .unwrap_or_default();
        let result = (|| {
        #[cfg(feature = "occt-brep")]
        let mut guards = Vec::new();
        #[cfg(feature = "occt-brep")]
        let mut guard_storage = None;
        #[cfg(feature = "occt-brep")]
        let mut proofs = Vec::new();
        let document = self.document;
        let mut mutations = Vec::new();
        let mut gem_ids = Vec::with_capacity(session.accents.len());
        for (index, instance) in session.accents.iter().enumerate() {
            #[cfg(feature = "occt-brep")]
            let (geometry, guard, proof) = self.cluster_child_geometry_attested(instance, session.brep)?;
            #[cfg(not(feature = "occt-brep"))]
            let (geometry, guard) = self.cluster_child_geometry(instance, session.brep)?;
            #[cfg(feature = "occt-brep")]
            if let Some(guard) = guard {
                self.grow_solid_guard_vector(&mut guards, &mut guard_storage, 1)?;
                guards.push(guard);
            }
            #[cfg(not(feature = "occt-brep"))]
            let _ = guard;
            if let Some(id) = existing.get(index).copied() {
                let Some(entity) = self.document().entities.get(&id.object()) else {
                    return Err(Error::Stale("gem cluster child"));
                };
                let source = self.document().stamp(id.object())?;
                let mut record = gem_record_in(self.document(), id.object())
                    .unwrap_or_else(|| GemRecord::new(instance.spec.clone()));
                record.spec = instance.spec.clone();
                record.asset = instance.spec.asset_key();
                let mut extensions = entity.extensions.clone();
                extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                #[cfg(feature = "occt-brep")]
                if let Some((proof, storage)) = proof {
                    proofs.push((id.object(), proof, storage));
                }
                mutations.push(Mutation::Geometry { source, geometry });
                mutations.push(Mutation::Placement {
                    source,
                    placement: instance.placement,
                });
                mutations.push(Mutation::Extensions { source, extensions });
                gem_ids.push(id);
            } else {
                let mut record = GemRecord::new(instance.spec.clone());
                let mut entity = Entity::new(
                    format!(
                        "{} {}",
                        instance.spec.shape.label(),
                        instance.spec.cut.label()
                    ),
                    geometry,
                    layer,
                );
                // The gem id is the document entity id, exactly like the loader, so a saved
                // feature points at the real child after save/open.
                record.gem_id = GemId(entity.id);
                entity.placement = instance.placement;
                entity
                    .extensions
                    .insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                #[cfg(feature = "occt-brep")]
                if let Some((proof, storage)) = proof {
                    proofs.push((entity.id, proof, storage));
                }
                gem_ids.push(record.gem_id);
                mutations.push(Mutation::Insert { document, entity });
            }
        }
        // A smaller edit removes the now-unused children; Undo restores them with the same ids.
        for id in existing.iter().skip(session.accents.len()) {
            let source = self.document().stamp(id.object())?;
            mutations.push(Mutation::Delete { source });
        }
        let mut metal_ids = Vec::new();
        if edges_only {
            if let Some(previous) = &session.edit {
                metal_ids.clone_from(&previous.metal_objects);
            }
        } else {
            // Replace any previous generated metal entities (halo rail/prongs, cluster under-bezels/prongs).
            if let Some(previous) = &session.edit {
                for id in &previous.metal_objects {
                    if self.document().entities.contains_key(id) {
                        let source = self.document().stamp(*id)?;
                        mutations.push(Mutation::Delete { source });
                    }
                }
            }
            let metal_layer = lamynus_core::layers::PresetSlot::new(1)
                .ok()
                .and_then(|slot| self.layer_id(slot))
                .or(self.document().current_layer);

            for (label, mesh) in &session.metal_previews {
                mesh.validate(self.coordinator.limits())?;
                let entity = Entity::new(label.clone(), Geometry::Mesh(mesh.clone()), metal_layer);
                metal_ids.push(entity.id);
                mutations.push(Mutation::Insert { document, entity });
            }
        }
        let mut feature = session.kind.to_feature(
            session.center,
            [
                session.curves.first().map(|(id, _)| *id),
                session.curves.get(1).map(|(id, _)| *id),
            ],
            gem_ids,
        );
        let previous_profile = session.edit.as_ref().and_then(|f| f.edge_profile_object);
        if edges_only || previous_profile.is_some() {
            let curve = self.cluster_edge_profile_curve(session)?;
            let geometry = Geometry::Curve(curve);
            feature.edge_profile_object = Some(if let Some(id) = previous_profile {
                let source = self.document().stamp(id)?;
                mutations.push(Mutation::Geometry { source, geometry });
                mutations.push(Mutation::Placement { source, placement: Transform::identity() });
                id
            } else {
                let entity = Entity::new("Cluster Gem Profile", geometry, self.document().current_layer);
                let id = entity.id;
                mutations.push(Mutation::Insert { document, entity });
                id
            });
        }
        feature.metal_objects = metal_ids;
        feature.channel_builder = channel_builder(session.tool);
        if let Some(previous) = &session.edit {
            feature.version = previous.version;
        }
        let source = self.document().stamp(host)?;
        let mut extensions = host_entity.extensions.clone();
        extensions.insert(CLUSTER_EXTENSION_SLOT.to_owned(), feature.to_extension()?);
        mutations.push(Mutation::Extensions { source, extensions });
        #[cfg(feature = "occt-brep")]
        let result = if guards.is_empty() { self.commit_gem(if edges_only { "Add Gems" } else { session.tool.title() }, mutations) }
            else { self.commit_gem_with_guards(session.tool.title(), mutations, Some(&mut guards)) };
        #[cfg(not(feature = "occt-brep"))]
        let result = self.commit_gem(session.tool.title(), mutations);
        #[cfg(feature = "occt-brep")]
        if result.is_ok() {
            for (id, proof, storage) in proofs {
                if let Err(error) = self.retain_published_brep_proof(id, proof, storage) {
                    self.events.emit(
                        crate::command_events::EventKind::Warn,
                        session.tool.command(),
                        &format!("Could not retain BRep save evidence: {error}"),
                        None,
                    );
                }
            }
        }
        result
        })();
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }

    fn apply_orient_to_gem(&mut self, session: &GemClusterSession) -> Result<()> {
        if session.orient_pick.is_some() { return Err(Error::Invalid("finish orient selection")); }
        if !session.orient_guide_current(self.document()) {
            return Err(Error::Stale("reference gem no longer matches the current gem or scale"));
        }
        let plans = session.orient_placements(self.document())?;
        let limits = self.coordinator.limits();
        let mut usage = lamynus_core::budget::Usage::default();
        for (source, _) in &plans {
            let entity = self.document().resolve(source)?;
            self.ensure_layer_writable(entity.attributes.layer)?;
            if !entity.extensions.is_empty() {
                return Err(Error::Unsupported("orient copy of dependent objects"));
            }
            usage.add(entity.geometry.validate(limits)?, limits)?;
            usage.add(lamynus_core::budget::Usage { bytes: entity.label.len() as u64, objects: 1, outputs: 1,
                ..Default::default() }, limits)?;
        }
        let mut mutations = Vec::new();
        mutations.try_reserve_exact(plans.len()).map_err(|_| Error::Budget("orient outputs"))?;
        for (source, placement) in plans {
            let entity = self.document().resolve(&source)?;
            let mut copy = Entity::new(&entity.label, entity.geometry.clone(), entity.attributes.layer);
            copy.attributes = entity.attributes.clone();
            copy.placement = placement;
            mutations.push(Mutation::Insert { document: self.document, entity: copy });
        }
        self.commit_gem("Orient to Gem", mutations)
    }

    /// Mesh preview for the same source and transform that Apply will use.
    pub fn gem_orient_mesh_preview(&self) -> Option<(&lamynus_core::geometry::Mesh, Transform)> {
        let session = self.gem_cluster.as_ref()?;
        if session.tool != ClusterTool::Orient { return None; }
        if !session.orient_sources_current(self.document()) { return None; }
        let placement = session.orient_placement(self.document()).ok()?;
        let entity = self.document().entities.get(&session.orient_object?)?;
        match &entity.geometry {
            Geometry::Mesh(mesh) => Some((mesh, placement)),
            _ => None,
        }
    }

    /// Temporary guide at F4, derived from the first selected gem and never added to the document.
    pub fn gem_orient_guide_preview(&self) -> Option<(&lamynus_core::gem::GemMesh, Transform)> {
        let session = self.gem_cluster.as_ref()?;
        if session.tool != ClusterTool::Orient { return None; }
        if session.orient_guide_id.is_some_and(|id| self.document().entities.contains_key(&id)) { return None; }
        let (stamp, gem) = session.orient_gems.first()?;
        self.document().resolve(stamp).ok()?;
        let scale = if session.orient_options.scale_to_gem { 10.0 / gem.spec.length_mm } else { 1.0 };
        Some((session.orient_guide.as_ref()?, Transform::scale([scale; 3]).ok()?))
    }

    /// Insert the F4 reference gem as an independently unlockable document object.
    pub fn gem_orient_show_guide(&mut self) -> Result<ObjectId> {
        let session = self.gem_cluster.as_ref().filter(|session| session.tool == ClusterTool::Orient)
            .ok_or(Error::Missing("orient to gem"))?;
        if session.orient_guide_id.is_some_and(|id| self.document().entities.contains_key(&id)) {
            return Err(Error::Invalid("orient guide already exists"));
        }
        let (source, original) = session.orient_gems.first().ok_or(Error::Missing("orient gem"))?;
        self.document().resolve(source)?;
        let scale = if session.orient_options.scale_to_gem { 10. / original.spec.length_mm } else { 1. };
        let guide = original.clone().scaled(scale)?;
        let layer = self.gem_layer()?;
        self.ensure_layer_writable(layer)?;
        let mut entity = Entity::new("Orient guide gem", Geometry::Mesh(build_mesh(&guide.spec)?.mesh), layer);
        entity.attributes.locked = true;
        let mut record = gem_record_in(self.document(), source.object).ok_or(Error::Stale("orient gem record"))?;
        record.gem_id = GemId(entity.id);
        record.spec = guide.spec;
        record.carat = None;
        entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
        let id = entity.id;
        let source = *source;
        let scaled = session.orient_options.scale_to_gem;
        self.commit_gem("Show Orient Guide", vec![Mutation::Insert { document: self.document, entity }])?;
        let stamp = self.document().stamp(id)?;
        let session = self.gem_cluster.as_mut().ok_or(Error::Missing("orient to gem"))?;
        session.orient_guide_id = Some(id);
        session.orient_guide_binding = Some((stamp, source, scaled));
        Ok(id)
    }

    /// The live preview of every accent, world space and unwritten.
    pub fn gem_cluster_world_preview(&self) -> Vec<(lamynus_core::gem::GemMesh, Transform)> {
        let Some(session) = self.gem_cluster.as_ref() else {
            return Vec::new();
        };
        if session.stage_preview_clean || session.stages_used && session.cluster_step != ClusterStep::Gems
            || session.tool != ClusterTool::Orient && (session.layout_pick || !session.layout_sources_current(self.document())) {
            return Vec::new();
        }
        session
            .accents
            .iter()
            .filter_map(|instance| {
                build_mesh(&instance.spec)
                    .ok()
                    .map(|mesh| (mesh, instance.placement))
            })
            .collect()
    }

    /// The command-line entry point of an open builder.
    pub fn gem_cluster_text(&mut self, text: &str) -> Option<Result<()>> {
        let session = self.gem_cluster.as_ref()?;
        if session.stages_used && matches!(text.trim().to_ascii_lowercase().as_str(), "" | "enter" | "apply" | "commit" | "done") {
            return Some(self.gem_cluster_apply());
        }
        if session.tool == ClusterTool::Cluster {
            let stage = session.cluster_step;
            let action = match text.trim().trim_start_matches('_').to_ascii_lowercase().as_str() {
                "addgems" => Some((ClusterStep::Gems, ClusterStageAction::Add)),
                "addbezels" => Some((ClusterStep::UnderBezels, ClusterStageAction::Add)),
                "addprongs" => Some((ClusterStep::Prongs, ClusterStageAction::Add)),
                "selectstage" => Some((stage, ClusterStageAction::Select)),
                "undostage" => Some((stage, ClusterStageAction::Undo)),
                _ => None,
            };
            if let Some((stage, action)) = action {
                return Some(self.cluster_stage_action(stage, action));
            }
        }
        if session.tool == ClusterTool::Orient && session.orient_pick.is_some()
            && (text.trim().is_empty() || text.trim().eq_ignore_ascii_case("enter")) {
            return Some(self.gem_orient_finish_pick());
        }
        let mut session = session.clone();
        let mut apply = false;
        let mut cancel = false;
        let outcome: Result<()> = (|| {
            let tokens: Vec<&str> = text.split_whitespace().collect();
            if tokens.is_empty() {
                // Empty Enter is Apply, exactly like the other gem builders.
                apply = true;
            }
            let mut input = tokens.into_iter().peekable();
            while let Some(token) = input.next() {
                let lower = token.trim().trim_start_matches('_').to_ascii_lowercase();
                if matches!(lower.as_str(), "apply" | "enter" | "commit") {
                    apply = true;
                    continue;
                }
                if matches!(lower.as_str(), "cancel" | "esc" | "abort") {
                    cancel = true;
                    continue;
                }
                if lower == "changestart" && session.tool == ClusterTool::Channel {
                    if session.curves.len() != 2 {
                        return Err(Error::Missing("select both channel walls first"));
                    }
                    session.picking_channel_start = true;
                    continue;
                }
                if lower == "reset" {
                    session.picking_channel_start = false;
                    let accent = match &session.kind {
                        LayoutKind::Halo(params) => params.accent.clone(),
                        LayoutKind::Cluster(params) => params.accent.clone(),
                        LayoutKind::Channel(params) => params.section.clone(),
                    };
                    session.kind = match session.tool {
                        ClusterTool::Halo => LayoutKind::Halo(HaloParams::new(accent)?),
                        ClusterTool::Cluster => LayoutKind::Cluster(ClusterParams::new(accent)?),
                        _ => LayoutKind::Channel(ChannelParams::new(accent)?),
                    };
                    continue;
                }
                // Native panel macros terminate each numeric list with _Enter. That delimiter
                // finishes the list; a subsequent command-level Enter commits the channel.
                let (name, assignment) = lower.split_once('=').map_or((lower.as_str(), None), |(k, v)| (k, Some(v)));
                if session.tool == ClusterTool::Channel && matches!(name, "lengths" | "aspect" | "angles") {
                    let mut values = Vec::new();
                    let mut append = |word: &str| -> Result<()> {
                        if values.len() >= MAX_ACCENTS { return Err(Error::Budget("channel list")); }
                        values.push(word.parse::<f64>().map_err(|_| Error::Invalid("channel list value"))?);
                        Ok(())
                    };
                    if let Some(csv) = assignment {
                        for value in csv.split(',') { append(value)?; }
                    } else {
                        while let Some(word) = input.next_if(|v| !v.trim_start_matches('_').eq_ignore_ascii_case("enter")) {
                            append(word)?;
                        }
                        input.next_if(|v| v.trim_start_matches('_').eq_ignore_ascii_case("enter"));
                    }
                    let LayoutKind::Channel(params) = &mut session.kind else { return Err(Error::Invalid("channel list")); };
                    match name {
                        "lengths" => params.lengths_mm = Some(values),
                        "aspect" => params.aspects_pct = Some(values),
                        _ => params.angles_deg = Some(values),
                    }
                    params.validate()?;
                    continue;
                }
                if session.tool == ClusterTool::Channel && lower == "spacing" {
                    let value = input.next().ok_or(Error::Missing("channel spacing"))?;
                    let LayoutKind::Channel(params) = &mut session.kind else { return Err(Error::Invalid("channel spacing")); };
                    params.spacing_mm = value.parse().map_err(|_| Error::Invalid("channel spacing"))?;
                    params.validate()?;
                    continue;
                }
                let Some((key, value)) = lower.split_once('=') else {
                    return Err(Error::Invalid("gem layout option"));
                };
                let number = || -> Result<f64> {
                    value
                        .parse::<f64>()
                        .map_err(|_| Error::Invalid("gem layout number"))
                };
                let flag = value == "on" || value == "yes" || value == "true";
                match key {
                    "length" => {
                        let value = number()?;
                        match &mut session.kind {
                            LayoutKind::Halo(params) => {
                                params.accent = params
                                    .accent
                                    .clone()
                                    .set_girdle_mm(value, params.accent.width_mm.min(value))?
                            }
                            LayoutKind::Cluster(params) => {
                                params.accent = params
                                    .accent
                                    .clone()
                                    .set_girdle_mm(value, params.accent.width_mm.min(value))?
                            }
                            LayoutKind::Channel(params) => {
                                params.lengths_mm = None;
                                params.section = params
                                    .section
                                    .clone()
                                    .set_girdle_mm(value, params.section.width_mm.min(value))?
                            }
                        }
                    }
                    "width" => {
                        let value = number()?;
                        match &mut session.kind {
                            LayoutKind::Halo(params) => {
                                params.accent = params
                                    .accent
                                    .clone()
                                    .set_girdle_mm(params.accent.length_mm.max(value), value)?
                            }
                            LayoutKind::Cluster(params) => {
                                params.accent = params
                                    .accent
                                    .clone()
                                    .set_girdle_mm(params.accent.length_mm.max(value), value)?
                            }
                            LayoutKind::Channel(params) => {
                                params.section = params
                                    .section
                                    .clone()
                                    .set_girdle_mm(params.section.length_mm.max(value), value)?
                            }
                        }
                    }
                    "depth" => {
                        let value = number()?;
                        match &mut session.kind {
                            LayoutKind::Halo(params) => {
                                params.accent = params.accent.clone().set_depth_mm(value)?
                            }
                            LayoutKind::Cluster(params) => {
                                params.accent = params.accent.clone().set_depth_mm(value)?
                            }
                            LayoutKind::Channel(params) => {
                                params.section = params.section.clone().set_depth_mm(value)?
                            }
                        }
                    }
                    "girdle" => {
                        let value = number()?;
                        match &mut session.kind {
                            LayoutKind::Halo(params) => {
                                params.accent =
                                    params.accent.clone().set_girdle_mm_thickness(value)?
                            }
                            LayoutKind::Cluster(params) => {
                                params.accent =
                                    params.accent.clone().set_girdle_mm_thickness(value)?
                            }
                            LayoutKind::Channel(params) => {
                                params.section =
                                    params.section.clone().set_girdle_mm_thickness(value)?
                            }
                        }
                    }
                    "spacing" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.spacing_mm = number()?,
                        LayoutKind::Channel(params) => params.spacing_mm = number()?,
                        LayoutKind::Cluster(_) => {
                            return Err(Error::Invalid("cluster has no spacing"));
                        }
                    },
                    "innerwall" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.inner_wall_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has an inner wall")),
                    },
                    "outerwall" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.outer_wall_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has an outer wall")),
                    },
                    "profilewidth" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.profile_width_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a profile width")),
                    },
                    "profileheight" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.profile_height_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a profile height")),
                    },
                    "channelspacing" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.channel_spacing_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a channel spacing")),
                    },
                    "wallheight" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.channel_wall_height_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a wall height")),
                    },
                    "blend" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.channel_blend_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a blend")),
                    },
                    "edgenudge" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.edge_nudge_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has an edge nudge")),
                    },
                    "prongheight" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.prong_height_offset_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a prong height")),
                    },
                    "prongdome" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.prong_dome = number()?,
                        _ => return Err(Error::Invalid("only halo has a prong dome")),
                    },
                    "gemnudge" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.gem_nudge_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a gem nudge")),
                    },
                    "prongtaper" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.prong_taper = number()?,
                        _ => return Err(Error::Invalid("only halo has a prong taper")),
                    },
                    "prongvertical" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.prong_vertical_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a prong vertical")),
                    },
                    "prongsmeshed" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.prongs_meshed = flag,
                        _ => return Err(Error::Invalid("only halo meshes prongs")),
                    },
                    "metal" | "buildmetal" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.build_metal = flag || value == "1",
                        _ => return Err(Error::Invalid("only halo toggles metal")),
                    },
                    "underbezels" | "bezels" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.build_under_bezels = flag || value == "1",
                        _ => return Err(Error::Invalid("only cluster has under bezels")),
                    },
                    "edgeprofile" | "bezelheightpercent" | "bezeldiameterpercent" | "girdledistance" => {
                        let LayoutKind::Cluster(params) = &mut session.kind else {
                            return Err(Error::Invalid("only cluster has an edge profile"));
                        };
                        let section = params.bezel_section.get_or_insert_with(Default::default);
                        match key {
                            "edgeprofile" => section.profile = lamynus_core::gem_cluster::ClusterBezelSection::find(value)?.name,
                            "bezelheightpercent" => section.height_percent = number()?,
                            "bezeldiameterpercent" => section.diameter_percent = number()?,
                            _ => section.girdle_distance_mm = number()?,
                        }
                    }
                    "bezelwall" => match &mut session.kind {
                        LayoutKind::Cluster(params) => {
                            params.bezel_wall_mm = number()?;
                            params.bezel_section = None;
                        }
                        _ => return Err(Error::Invalid("only cluster has a bezel wall")),
                    },
                    "bezelheight" => match &mut session.kind {
                        LayoutKind::Cluster(params) => {
                            params.bezel_height_mm = number()?;
                            params.bezel_section = None;
                        }
                        _ => return Err(Error::Invalid("only cluster has a bezel height")),
                    },
                    "prongs" | "buildprongs" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.build_prongs = flag || value == "1",
                        _ => return Err(Error::Invalid("only cluster toggles prongs")),
                    },
                    "prongdiameter" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.prong_diameter_mm = number()?,
                        _ => return Err(Error::Invalid("only cluster has a prong diameter")),
                    },
                    "clusterprongheight" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.prong_height_mm = number()?,
                        _ => return Err(Error::Invalid("only cluster has a prong height")),
                    },
                    "count" => {
                        let count = value
                            .parse::<usize>()
                            .map_err(|_| Error::Invalid("gem layout count"))?;
                        match &mut session.kind {
                            LayoutKind::Halo(params) => params.count = Some(count),
                            LayoutKind::Cluster(params) => params.count = Some(count),
                            LayoutKind::Channel(_) => {
                                return Err(Error::Invalid("channel has no count"));
                            }
                        }
                    }
                    "angle" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.angle_deg = number()?,
                        _ => return Err(Error::Invalid("only halo has an angle")),
                    },
                    "fromcenter" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.spacing_from_center_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a center offset")),
                    },
                    "height" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.height_offset_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a height offset")),
                    },
                    "placement" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.placement_mm = number()?,
                        _ => return Err(Error::Invalid("only halo has a placement")),
                    },
                    "rotation" | "degree" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.rotation_deg = number()?,
                        LayoutKind::Cluster(params) => params.degree_deg = number()?,
                        LayoutKind::Channel(_) => {
                            return Err(Error::Invalid("channel has no rotation"));
                        }
                    },
                    "xy" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.xy_offset_mm = number()?,
                        _ => return Err(Error::Invalid("only cluster has an xy offset")),
                    },
                    "z" => match &mut session.kind {
                        LayoutKind::Cluster(params) => params.z_offset_mm = number()?,
                        _ => return Err(Error::Invalid("only cluster has a z offset")),
                    },
                    "start" => match &mut session.kind {
                        LayoutKind::Cluster(params) => {
                            params.start = match value {
                                "top" => ClusterStart::Top,
                                "left" => ClusterStart::Left,
                                "right" => ClusterStart::Right,
                                "bottom" => ClusterStart::Bottom,
                                _ => return Err(Error::Invalid("cluster start point")),
                            }
                        }
                        _ => return Err(Error::Invalid("only cluster has a start point")),
                    },
                    "taper" => match &mut session.kind {
                        LayoutKind::Channel(params) => { params.taper = number()?.clamp(0.05, 1.0); params.aspects_pct = None; }
                        _ => return Err(Error::Invalid("only a channel has a taper")),
                    },
                    "banking" => match &mut session.kind {
                        LayoutKind::Channel(params) => { params.banking_deg = number()?; params.angles_deg = None; }
                        _ => return Err(Error::Invalid("only a channel has banking")),
                    },
                    "changestart" if session.tool == ClusterTool::Channel => {
                        let LayoutKind::Channel(params) = &mut session.kind else {
                            return Err(Error::Invalid("channel start"));
                        };
                        let percent = number()?;
                        if !(0.0..=100.0).contains(&percent) {
                            return Err(Error::Invalid("channel start percentage"));
                        }
                        params.start_fraction = Some(percent / 100.0);
                        session.picking_channel_start = false;
                    }
                    "pointa" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.point_a = number()?,
                        _ => return Err(Error::Invalid("only a channel has points")),
                    },
                    "pointb" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.point_b = number()?,
                        _ => return Err(Error::Invalid("only a channel has points")),
                    },
                    "flip" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.flip = flag || value == "1",
                        _ => return Err(Error::Invalid("only a channel flips")),
                    },
                    "middle" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.middle = flag || value == "1",
                        _ => return Err(Error::Invalid("only a channel has a middle")),
                    },
                    "straight" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.straight = flag || value == "1",
                        _ => return Err(Error::Invalid("only a channel is straight")),
                    },
                    "even" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.even = flag,
                        _ => return Err(Error::Invalid("only halo is even")),
                    },
                    "match" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.match_shape = flag,
                        _ => return Err(Error::Invalid("only halo matches a shape")),
                    },
                    "fix" => match &mut session.kind {
                        LayoutKind::Halo(params) => params.fix_position = flag,
                        _ => return Err(Error::Invalid("only halo fixes a position")),
                    },
                    "scaletogem" => {
                        if session.tool != ClusterTool::Orient {
                            return Err(Error::Invalid("only orient scales to a gem"));
                        }
                        session.orient_options.scale_to_gem = flag;
                    }
                    "autospacing" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.auto_spacing = flag,
                        _ => return Err(Error::Invalid("only a channel auto-spaces")),
                    },
                    "mode" => match &mut session.kind {
                        LayoutKind::Channel(params) => match value {
                            "spacing" => params.auto_spacing = false,
                            "shape" => params.auto_spacing = true,
                            _ => return Err(Error::Invalid("channel mode (Spacing or Shape)")),
                        },
                        _ => return Err(Error::Invalid("only a channel has a spacing mode")),
                    },
                    "gemtop" | "gem_top" => match &mut session.kind {
                        LayoutKind::Channel(params) => params.gem_top = flag || value == "1",
                        _ => return Err(Error::Invalid("only a channel has gem top")),
                    },
                    "widthbottom" | "width_bottom" => match &mut session.kind {
                        LayoutKind::Channel(params) => {
                            let width = number()?;
                            params.section = params
                                .section
                                .clone()
                                .set_girdle_mm(params.section.length_mm.max(width), width)?;
                        }
                        _ => return Err(Error::Invalid("only a channel has width bottom")),
                    },
                    "widthtop" | "width_top" => match &mut session.kind {
                        LayoutKind::Channel(params) => {
                            let top = number()?;
                            if !top.is_finite() || top <= 0.0 || params.section.width_mm <= 0.0 {
                                return Err(Error::Invalid("channel width top"));
                            }
                            params.taper = (top / params.section.width_mm).clamp(0.05, 1.0);
                        }
                        _ => return Err(Error::Invalid("only a channel has width top")),
                    },
                    "brep" => session.brep = flag || value == "1",
                    _ => return Err(Error::Invalid("gem layout option")),
                }
            }
            Ok(())
        })();
        if let Err(error) = outcome {
            return Some(Err(error));
        }
        if cancel {
            self.gem_cluster_cancel();
            return Some(Ok(()));
        }
        if session.tool != ClusterTool::Orient && !session.layout_sources_current(self.document()) {
            return Some(Err(Error::Stale("gem layout sources changed")));
        }
        if session.layout_pick {
            if apply { return Some(Err(Error::Missing("select gem layout source"))); }
            self.gem_cluster = Some(session);
            return Some(Ok(()));
        }
        if let Err(error) = session.recompute(self.coordinator.limits()) {
            if session.status.is_some() {
                session.accents.clear();
                session.status = Some(error.to_string());
                self.gem_cluster = Some(session);
            }
            return Some(Err(error));
        }
        self.gem_cluster = Some(session);
        if apply {
            return Some(self.gem_cluster_apply());
        }
        Some(Ok(()))
    }

    /// The prompt line of the open builder.
    pub fn gem_cluster_prompt(&self) -> Option<String> {
        self.gem_cluster.as_ref().map(GemClusterSession::prompt)
    }

    /// The host layer of a builder edit, used by the window when it reports the target.
    pub fn gem_cluster_layer(&self) -> Result<Option<LayerId>> {
        self.gem_layer()
    }
}
