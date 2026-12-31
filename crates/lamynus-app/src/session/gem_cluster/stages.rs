// SPDX-License-Identifier: LGPL-2.1-or-later
//! Document operations for the three individual Cluster Builder stages.
use super::*;
use lamynus_core::gem_cluster::{ClusterLayout, cluster_prong_meshes, cluster_under_bezel_meshes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClusterStageAction {
    Add,
    Select,
    Undo,
}

impl ClusterStep {
    pub fn add_label(self) -> &'static str {
        match self {
            Self::Gems => "Add Gems",
            Self::UnderBezels => "Add Bezels",
            Self::Prongs => "Add Prongs",
        }
    }

    pub(super) fn metal_meshes(self, params: &ClusterParams, accents: &[GemInstance], center: Option<&GemInstance>)
        -> Result<Vec<(String, lamynus_core::geometry::Mesh)>> {
        let mut layout = ClusterLayout { params: params.clone(), accents: Vec::new(), ring_radii_mm: Vec::new() };
        match self {
            Self::UnderBezels => {
                layout.params.build_under_bezels = true;
                let mut seats = Vec::with_capacity(accents.len());
                for gem in accents {
                    layout.accents.push(gem.clone());
                    for (_, mesh) in cluster_under_bezel_meshes(None, &layout)? {
                        seats.push(("Cluster Under Bezel".into(), mesh));
                    }
                    layout.accents.clear();
                }
                Ok(seats)
            }
            Self::Prongs => {
                layout.params.build_prongs = true;
                layout.accents.extend_from_slice(accents);
                cluster_prong_meshes(center, &layout)
            }
            Self::Gems => Ok(Vec::new()),
        }
    }

    // All releases write under-bezels first and the optional combined prong mesh last.
    fn objects(self, record: &ClusterFeature) -> Result<Vec<ObjectId>> {
        let ClusterKind::Cluster { params } = &record.kind else {
            return Err(Error::Invalid("cluster stage"));
        };
        let count = record.metal_objects.len().checked_sub(usize::from(params.build_prongs))
            .ok_or(Error::Invalid("missing cluster prong mesh"))?;
        if params.build_under_bezels != (count > 0) {
            return Err(Error::Invalid("cluster under bezel records"));
        }
        let ids: Vec<_> = match self {
            Self::Gems => record.accents.iter().map(|id| id.object()).chain(record.edge_profile_object).collect(),
            Self::UnderBezels => record.metal_objects[..count].to_vec(),
            Self::Prongs => record.metal_objects[count..].to_vec(),
        };
        Ok(ids)
    }
}

impl GemClusterSession {
    pub fn has_cluster_stage_objects(&self, stage: ClusterStep) -> bool {
        self.edit.as_ref().and_then(|f| stage.objects(f).ok()).is_some_and(|ids| !ids.is_empty())
    }
}

impl Controller {
    pub(super) fn cluster_edge_profile_curve(&self, session: &GemClusterSession) -> Result<Curve> {
        if let Some(center) = &session.center_instance {
            let mut outline = lamynus_core::gem::girdle_outline(&center.spec)?;
            outline.push(*outline.first().ok_or(Error::Missing("cluster gem outline"))?);
            let points = outline.into_iter().map(|p| center.placement.point(p)).collect::<Result<Vec<_>>>()?;
            lamynus_core::curve_build::polyline(&points)
        } else {
            let host = session.host.ok_or(Error::Missing("cluster construction curve"))?;
            selected_curves(self, &[host])?.pop().map(|(_, curve)| curve)
                .ok_or(Error::Missing("cluster construction curve"))
        }
    }

    pub fn cluster_stage_action(&mut self, stage: ClusterStep, action: ClusterStageAction) -> Result<()> {
        let mut session = self.gem_cluster_session().filter(|s| s.tool == ClusterTool::Cluster)
            .cloned().ok_or(Error::Missing("cluster builder"))?;
        let host = session.host.filter(|_| !session.layout_pick).ok_or(Error::Missing("cluster source"))?;
        if !session.layout_sources_current(self.document()) { return Err(Error::Stale("cluster sources")); }
        if stage == ClusterStep::Prongs && action != ClusterStageAction::Add {
            return Err(Error::Unsupported("prong stage action"));
        }
        let existing = session.edit.as_ref().map(|f| stage.objects(f)).transpose()?.unwrap_or_default();
        if action != ClusterStageAction::Add && existing.is_empty() {
            return Err(Error::Missing("objects from this cluster stage"));
        }
        if action == ClusterStageAction::Select {
            return self.select_objects(&existing);
        }
        session.cluster_step = stage;
        if stage == ClusterStep::Gems && action == ClusterStageAction::Add {
            // Preserve parameters and objects previously published by the two metal stages.
            let mut write = session.clone();
            let LayoutKind::Cluster(params) = &mut write.kind else { return Err(Error::Invalid("cluster")); };
            if let Some(ClusterKind::Cluster { params: old }) = write.edit.as_ref().map(|f| &f.kind) {
                params.bezel_section.clone_from(&old.bezel_section);
                params.bezel_wall_mm = old.bezel_wall_mm;
                params.bezel_height_mm = old.bezel_height_mm;
                params.prong_diameter_mm = old.prong_diameter_mm;
                params.prong_height_mm = old.prong_height_mm;
                params.build_under_bezels = old.build_under_bezels;
                params.build_prongs = old.build_prongs;
            } else {
                params.build_under_bezels = false;
                params.build_prongs = false;
            }
            self.apply_cluster_layout(&write, true)?;
        } else {
            let mut feature = session.edit.clone().ok_or(Error::Missing("add edge gems first"))?;
            if action == ClusterStageAction::Add && feature.accents.is_empty() {
                return Err(Error::Missing("add edge gems first"));
            }
            let mut mutations = Vec::new();
            for id in &existing {
                mutations.push(Mutation::Delete { source: self.document().stamp(*id)? });
            }
            let retained: Vec<_> = feature.metal_objects.iter().copied().filter(|id| !existing.contains(id)).collect();
            let LayoutKind::Cluster(draft) = &mut session.kind else { return Err(Error::Invalid("cluster")); };
            let ClusterKind::Cluster { params } = &mut feature.kind else { return Err(Error::Invalid("cluster")); };
            match stage {
                ClusterStep::Gems => {
                    feature.accents.clear();
                    feature.edge_profile_object = None;
                }
                ClusterStep::UnderBezels => {
                    draft.build_under_bezels = action == ClusterStageAction::Add;
                    params.build_under_bezels = draft.build_under_bezels;
                    params.bezel_section.clone_from(&draft.bezel_section);
                    params.bezel_wall_mm = draft.bezel_wall_mm;
                    params.bezel_height_mm = draft.bezel_height_mm;
                }
                ClusterStep::Prongs => {
                    draft.build_prongs = true;
                    params.build_prongs = true;
                    params.prong_diameter_mm = draft.prong_diameter_mm;
                    params.prong_height_mm = draft.prong_height_mm;
                }
            }
            let mut created = Vec::new();
            if action == ClusterStageAction::Add {
                let accents = feature.accents.iter().map(|id| instance_for(self, id.object()))
                    .collect::<Result<Vec<_>>>()?;
                let layer = lamynus_core::layers::PresetSlot::new(1).ok().and_then(|s| self.layer_id(s))
                    .or(self.document().current_layer);
                for (label, mesh) in stage.metal_meshes(params, &accents, session.center_instance.as_ref())? {
                    mesh.validate(self.coordinator.limits())?;
                    let entity = Entity::new(label, Geometry::Mesh(mesh), layer);
                    created.push(entity.id);
                    mutations.push(Mutation::Insert { document: self.document, entity });
                }
                if created.is_empty() { return Err(Error::Invalid("empty cluster stage")); }
            }
            feature.metal_objects = if stage == ClusterStep::UnderBezels {
                created.into_iter().chain(retained).collect()
            } else {
                retained.into_iter().chain(created).collect()
            };
            let source = self.document().stamp(host)?;
            let mut extensions = self.document().resolve(&source)?.extensions.clone();
            if feature.accents.is_empty() && feature.edge_profile_object.is_none() && feature.metal_objects.is_empty() {
                extensions.remove(CLUSTER_EXTENSION_SLOT);
            } else {
                extensions.insert(CLUSTER_EXTENSION_SLOT.to_owned(), feature.to_extension()?);
            }
            mutations.push(Mutation::Extensions { source, extensions });
            let name = match (stage, action) {
                (ClusterStep::Gems, ClusterStageAction::Undo) => "Undo Edge Gems",
                (ClusterStep::UnderBezels, ClusterStageAction::Undo) => "Undo Under Bezels",
                _ => stage.add_label(),
            };
            self.commit_gem(name, mutations)?;
        }

        session.edit = self.cluster_feature(host)?;
        session.layout_sources = std::iter::once(host).chain(session.edit.iter().flat_map(|f| {
            f.accents.iter().map(|id| id.object()).chain(f.metal_objects.iter().copied()).chain(f.edge_profile_object)
        })).map(|id| self.document().stamp(id)).collect::<Result<_>>()?;
        session.published_accents = session.edit.iter().flat_map(|f| &f.accents)
            .map(|id| instance_for(self, id.object())).collect::<Result<Vec<_>>>()?.into();
        session.stages_used = true;
        session.stage_preview_clean = true;
        self.gem_cluster = Some(session);
        Ok(())
    }
}
