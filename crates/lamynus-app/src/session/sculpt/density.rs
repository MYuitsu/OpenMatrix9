use super::*;
use lamynus_core::{
    identity::ObjectId,
    model::{Extension, MESH_UV_EXTENSION_SLOT},
    rhino_semantics::mesh_uv_of,
    sculpt_levels::{self as levels, Levels},
    transaction::Cancellation,
};
use std::sync::mpsc;

pub(in crate::session) struct Working {
    pub(super) sets: Option<Arc<Vec<u32>>>,
    pub(super) set_rows: Vec<(u32,usize,bool)>,
    pub(super) mask: Option<Arc<Vec<u8>>>,
    pub(super) source: SourceStamp,
    pub(super) levels: Arc<Levels>,
    pub(super) index: usize,
    pub(super) triangles: usize,
    pub(super) vertices: usize,
    pub(super) dynamic_edge: Option<f64>,
    pub(super) prepared: Arc<Prepared>,
    pub(super) display: Option<Preview>,
    pending: Option<Job>,
    _owner: Arc<ExternalMemoryReservation>,
}
pub(crate) enum DensityAction {
    Lower,
    Raise(bool),
    Coarse(usize),
    Apply,
    Cancel,
    Dynamic(f64),
    Pause,
}
struct Output {
    levels: Levels,
    high: Mesh,
    index: usize,
    coarse: bool,
}
struct Job {
    rx: mpsc::Receiver<Result<Output>>,
    cancel: Cancellation,
    ready: Option<Output>,
    preview: Option<Preview>,
    _owner: Arc<ExternalMemoryReservation>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
fn dynamic_settings(edge_mm: f64) -> Result<Extension> {
    Extension::new(
        1,
        serde_json::json!({"dynamic":true,"edge_mm":edge_mm}).to_string(),
    )
}
pub(super) fn with_uv(entity: &Entity, mesh: &Mesh, limits: &Limits) -> Result<Mesh> {
    let mut m = mesh.clone();
    if m.corner_uvs.is_empty()
        && let Some(uv) = mesh_uv_of(entity, limits)?
    {
        if !uv.corners.is_empty() {
            m.corner_uvs = uv.corners
        } else if uv.uvs.len() == m.vertices.len() {
            m.corner_uvs = m
                .faces
                .iter()
                .flatten()
                .map(|&i| uv.uvs[i as usize])
                .collect()
        }
    }
    Ok(m)
}

impl Controller {
    pub(crate) fn sculpt_candidate(&self) -> Option<ObjectId> {
        let scene = self.scene()?;
        let matches = |id: ObjectId| {
            self.document()
                .entities
                .get(&id)
                .is_some_and(|e| matches!(e.geometry, Geometry::Mesh(_)))
                && scene.objects.iter().any(|o| {
                    o.root == id && o.leaf == id && o.editable && o.visible && o.selectable
                })
        };
        if let Some(w) = &self.sculpt_work
            && matches(w.source.object)
        {
            return Some(w.source.object);
        }
        let mut selected = self.selected().iter().copied().filter(|&id| matches(id));
        if let Some(id) = selected.next() {
            // A mixed preselection can contain several meshes. Lock the one
            // actually hit by the first stroke, independent of UUID order.
            return selected.next().is_none().then_some(id);
        }
        let mut iter = scene
            .objects
            .iter()
            .filter(|o| {
                o.root == o.leaf
                    && o.visible
                    && o.selectable
                    && o.editable
                    && self
                        .document()
                        .entities
                        .get(&o.root)
                        .is_some_and(|e| matches!(e.geometry, Geometry::Mesh(_)))
            })
            .map(|o| o.root);
        let first = iter.next()?;
        iter.next().is_none().then_some(first)
    }
    pub(super) fn prepare_sculpt(
        &mut self,
        source: SourceStamp,
        level: Option<usize>,
    ) -> Result<()> {
        if let Some(w) = &self.sculpt_work
            && w.source == source
            && level.is_none_or(|i| i == w.index)
        {
            return Ok(());
        }
        let obj = self.sculpt_object(&source)?;
        let entity = self.document().resolve(&source)?;
        let Geometry::Mesh(high) = &entity.geometry else {
            return Err(Error::Invalid("Sculpt needs a mesh"));
        };
        let ext = entity.extension(levels::SLOT);
        let bytes = high
            .validate(self.coordinator.limits())?
            .bytes
            .saturating_mul(10)
            + ext.map_or(0, |e| e.payload.len() as u64 * 8);
        let owner = Arc::new(self.sculpt_memory(bytes.max(1024))?);
        let layers = if let Some(w) = &self.sculpt_work
            && w.source == source
        {
            w.levels.clone()
        } else {
            Arc::new(Levels::decode(ext, self.coordinator.limits())?)
        };
        let index = level.unwrap_or(layers.lower.len()).min(layers.lower.len());
        let mask = self.read_mask(source, high)?;
        let mut set_rows=Vec::new();
        let mut hidden=Vec::new();
        let sets=if let Some(ext)=entity.extension(lamynus_core::sculpt_face_sets::SLOT){
            let state=lamynus_core::sculpt_face_sets::decode_visibility(high,ext)?;
            let mut counts=std::collections::BTreeMap::new();
            for &id in &state.ids{ *counts.entry(id).or_insert(0usize)+=1; }
            set_rows=counts.into_iter().map(|(id,n)|(id,n,state.hidden.contains(&id))).collect();
            hidden=state.hidden_faces();
            Some(Arc::new(state.ids))
        }else{None};
        if sets.is_some() && (index!=layers.lower.len() || entity.extension(levels::DYNAMIC_SLOT).is_some()) {
            return Err(Error::Invalid("Clear Face Sets before changing mesh levels"));
        }
        if mask.is_some() && (index!=layers.lower.len() || entity.extension(levels::DYNAMIC_SLOT).is_some()) {
            return Err(Error::Invalid("Clear the mask before changing mesh levels"));
        }
        let m = layers.mesh(high, index)?;
        let tris = levels::triangles(m)?;
        let prepared = Arc::new(Prepared::visible(m, &tris, obj.transform, hidden)?);
        let display = Some(Preview {
            paint_sets: false,
            source,
            buffers: SceneBuffers::transient(prepared.preview(), owner.clone()),
            id: uuid::Uuid::new_v4(),
            topology_revision: 0,
            group: GroupPreview::default(),
            patch: vec![],
        });
        let dynamic_edge = entity.extension(levels::DYNAMIC_SLOT).and_then(|e| {
            let stored = serde_json::from_str::<serde_json::Value>(&e.payload)
                .ok()
                .and_then(|v| v.get("edge_mm")?.as_f64())
                .filter(|v| v.is_finite() && *v > 0.)
                .unwrap_or(0.35);
            self.sculpt_work
                .as_ref()
                .filter(|w| w.source.object == source.object)
                .map(|w| w.dynamic_edge)
                .unwrap_or(Some(stored))
        });
        self.sculpt_work = Some(Working {
            sets,
            set_rows,
            mask,
            source,
            levels: layers.clone(),
            index,
            vertices: m.vertices.len(),
            triangles: prepared.visible_triangles(),
            dynamic_edge,
            prepared,
            display,
            pending: None,
            _owner: owner,
        });
        self.preview_revision = self.preview_revision.wrapping_add(1);
        Ok(())
    }
    fn level_preview(
        &self,
        source: SourceStamp,
        m: &Mesh,
        owner: &Arc<ExternalMemoryReservation>,
    ) -> Result<Preview> {
        let transform = self.sculpt_object(&source)?.transform;
        let vertices = m
            .vertices
            .iter()
            .map(|&p| transform.point(p))
            .collect::<Result<Vec<_>>>()?;
        let data = RenderBuffers::Mesh {
            vertices,
            triangles: levels::triangles(m)?,
            edges: vec![],
        };
        Ok(Preview {
            paint_sets: false,
            source,
            buffers: SceneBuffers::transient(data, owner.clone()),
            id: uuid::Uuid::new_v4(),
            topology_revision: 0,
            group: GroupPreview::default(),
            patch: Vec::new(),
        })
    }
    pub(crate) fn sculpt_hover(
        &self,
        camera: &Camera,
        vp: Viewport,
        pos: [f64; 2],
        axes: [bool; 3],
    ) -> Vec<[f64; 2]> {
        self.sculpt_work
            .as_ref()
            .filter(|w| self.document().resolve(&w.source).is_ok())
            .and_then(|w| w.prepared.mirrored_hits(camera, vp, pos, axes).ok())
            .unwrap_or_default()
    }
    pub(crate) fn sculpt_density_info(
        &self,
    ) -> Option<(&str, usize, usize, usize, bool, Option<f64>, bool, bool)> {
        let w = self.sculpt_work.as_ref()?;
        let e = self.document().resolve(&w.source).ok()?;
        Some((
            &e.label,
            w.index,
            w.levels.lower.len(),
            w.triangles,
            e.extension(levels::DYNAMIC_SLOT).is_some(),
            w.dynamic_edge,
            w.pending.is_some(),
            w.pending.as_ref().is_some_and(|j| j.ready.is_some()),
        ))
    }
    pub(crate) fn end_sculpt_work(&mut self) {
        self.cancel_sculpt_finish();
        self.clear_sculpt_preview();
        self.sculpt_work = None;
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }
    pub(crate) fn prepare_sculpt_candidate(&mut self) -> Result<()> {
        if let Some(id) = self.sculpt_candidate() {
            let stamp = self.document().stamp(id)?;
            let level = self
                .sculpt_work
                .as_ref()
                .filter(|w| w.source.object == id)
                .map(|w| w.index);
            self.prepare_sculpt(stamp, level)?;
        } else {
            self.sculpt_work = None
        }
        Ok(())
    }
    pub(super) fn commit_sculpt_geometry(
        &mut self,
        source: SourceStamp,
        label: &'static str,
        mesh: Mesh,
        levels: &Levels,
        index: usize,
    ) -> Result<()> {
        self.commit_sculpt_data(source, label, mesh, levels)?;
        let stamp = self.document().stamp(source.object)?;
        self.prepare_sculpt(stamp, Some(index))
    }
    pub(super) fn commit_sculpt_data(
        &mut self,
        source: SourceStamp,
        label: &'static str,
        mesh: Mesh,
        levels: &Levels,
    ) -> Result<()> {
        let entity = self.document().resolve(&source)?;
        let mut extensions = entity.extensions.clone();
        if entity.extension(levels::DYNAMIC_SLOT).is_some()
            && let Some(edge) = self.sculpt_work.as_ref().and_then(|w| w.dynamic_edge)
        {
            extensions.insert(levels::DYNAMIC_SLOT.into(), dynamic_settings(edge)?);
        }
        if !levels.lower.is_empty() {
            extensions.insert(levels::SLOT.into(), levels.encode()?);
        }
        if let Some(mut uv) = mesh_uv_of(entity, self.coordinator.limits())?
            && !mesh.corner_uvs.is_empty()
        {
            uv.corners = mesh.corner_uvs.clone();
            uv.uvs.clear();
            extensions.insert(MESH_UV_EXTENSION_SLOT.into(), uv.to_extension()?);
        }
        let mut edits = Vec::new();
        if !matches!(&entity.geometry,Geometry::Mesh(old) if old==&mesh) {
            edits.push(Mutation::Geometry {
                source,
                geometry: Geometry::Mesh(mesh),
            })
        }
        if extensions != entity.extensions {
            edits.push(Mutation::Extensions { source, extensions })
        }
        if !edits.is_empty() {
            self.commit_utility_mutations(label, edits)?;
        }
        Ok(())
    }
    pub(super) fn retain_sculpt_surface(
        &mut self,
        source: SourceStamp,
        levels: Levels,
        prepared: Prepared,
        vertices: usize,
        triangles: usize,
        new_owner: Option<Arc<ExternalMemoryReservation>>,
    ) -> Result<()> {
        let stamp = self.document().stamp(source.object)?;
        let w = self
            .sculpt_work
            .as_mut()
            .ok_or(Error::Missing("sculpt surface"))?;
        if let Some(owner) = new_owner {
            w._owner = owner;
        }
        w.prepared = Arc::new(prepared);
        w.display = Some(Preview {
            paint_sets: false,
            source: stamp,
            buffers: SceneBuffers::transient(w.prepared.preview(), w._owner.clone()),
            id: uuid::Uuid::new_v4(),
            topology_revision: 0,
            group: GroupPreview::default(),
            patch: vec![],
        });
        w.levels = Arc::new(levels);
        w.source = stamp;
        w.vertices = vertices;
        w.triangles = triangles;
        self.preview_revision = self.preview_revision.wrapping_add(1);
        Ok(())
    }
    pub(crate) fn sculpt_density(&mut self, action: DensityAction) -> Result<()> {
        let w = self
            .sculpt_work
            .as_ref()
            .ok_or(Error::Missing("select a sculpt mesh"))?;
        let source = w.source;
        if matches!(action, DensityAction::Cancel) {
            self.sculpt_work.as_mut().unwrap().pending = None;
            self.preview_revision = self.preview_revision.wrapping_add(1);
            return Ok(());
        }
        if self.sculpt_has_edge_marks() {
            return Err(Error::Invalid("Clear edge marks before changing mesh levels or topology"));
        }
        if self.sculpt_has_face_materials() {
            return Err(Error::Invalid("Reset face slots before changing mesh levels or topology"));
        }
        if w.sets.is_some() { return Err(Error::Invalid("Clear Face Sets before changing mesh levels or topology")); }
        if w.mask.is_some() {
            return Err(Error::Invalid("Clear the mask before changing mesh levels or topology"));
        }
        if matches!(action, DensityAction::Apply) {
            let out = self
                .sculpt_work
                .as_mut()
                .unwrap()
                .pending
                .take()
                .and_then(|mut j| j.ready.take())
                .ok_or(Error::Missing("coarse mesh preview"))?;
            return self.commit_sculpt_geometry(
                source,
                "Create coarse sculpt level",
                out.high,
                &out.levels,
                out.index,
            );
        }
        if w.pending.is_some() || self.is_running() {
            return Err(Error::Busy);
        }
        let entity = self.document().resolve(&source)?;
        let Geometry::Mesh(high) = &entity.geometry else {
            return Err(Error::Invalid("Sculpt mesh"));
        };
        match action {
            DensityAction::Lower => {
                return self.prepare_sculpt(source, Some(w.index.saturating_sub(1)));
            }
            DensityAction::Raise(_) if w.index < w.levels.lower.len() => {
                return self.prepare_sculpt(source, Some(w.index + 1));
            }
            DensityAction::Pause => {
                self.sculpt_work.as_mut().unwrap().dynamic_edge = None;
                return Ok(());
            }
            DensityAction::Dynamic(size) => {
                if !size.is_finite() || size <= 0. {
                    return Err(Error::Invalid("target edge length"));
                }
                if entity.extension(levels::DYNAMIC_SLOT).is_some() {
                    self.sculpt_work.as_mut().unwrap().dynamic_edge = Some(size);
                    return Ok(());
                }
                let m = with_uv(
                    entity,
                    w.levels.mesh(high, w.index)?,
                    self.coordinator.limits(),
                )?;
                let mesh = lamynus_core::sculpt_levels::dynamic_triangles(&m)?;
                let mut copy = Entity::new(
                    format!("{} · Dyntopo", entity.label),
                    Geometry::Mesh(mesh.clone()),
                    entity.attributes.layer,
                );
                copy.placement = entity.placement;
                copy.attributes = entity.attributes.clone();
                if let Some(mut uv) = mesh_uv_of(entity, self.coordinator.limits())? {
                    uv.uvs.clear();
                    uv.corners = mesh.corner_uvs;
                    copy.extensions
                        .insert(MESH_UV_EXTENSION_SLOT.into(), uv.to_extension()?);
                }
                copy.extensions
                    .insert(levels::DYNAMIC_SLOT.into(), dynamic_settings(size)?);
                let id = copy.id;
                let mut hidden = entity.attributes.clone();
                hidden.hidden = true;
                self.commit_utility_mutations(
                    "Create Dyntopo copy",
                    vec![
                        Mutation::Insert {
                            document: self.document().id,
                            entity: copy,
                        },
                        Mutation::Attributes {
                            source,
                            attributes: hidden,
                        },
                    ],
                )?;
                self.prepare_sculpt(self.document().stamp(id)?, None)?;
                self.sculpt_work.as_mut().unwrap().dynamic_edge = Some(size);
                return Ok(());
            }
            _ => {}
        }
        let limits = *self.coordinator.limits();
        let coarse = matches!(action, DensityAction::Coarse(_));
        if entity.extension(levels::DYNAMIC_SLOT).is_some() {
            return Err(Error::Invalid("use edge length on the Dyntopo copy"));
        }
        if w.levels.lower.len() >= limits.max_depth {
            return Err(Error::Budget("sculpt level depth"));
        }
        let owner =
            Arc::new(self.sculpt_memory(high.validate(&limits)?.bytes.saturating_mul(18) + 4096)?);
        let high = with_uv(entity, high, &limits)?;
        let mut layers = (*w.levels).clone();
        let cancel = Cancellation::default();
        let token = cancel.clone();
        let (tx, rx) = mpsc::sync_channel(1);
        let lease = owner.clone();
        std::thread::Builder::new()
            .name("lamynus-sculpt-density".into())
            .spawn(move || {
                let _lease = lease;
                let result = (|| match action {
                    DensityAction::Raise(rounded) => {
                        let (next, _) = levels::subdivide(&high, rounded, &limits, &token)?;
                        layers.lower.push(levels::Level {
                            mesh: high,
                            rounded,
                            imported: vec![],
                        });
                        Ok(Output {
                            index: layers.lower.len(),
                            levels: layers,
                            high: next,
                            coarse,
                        })
                    }
                    DensityAction::Coarse(target) => {
                        let low =
                            levels::coarse_level(layers.mesh(&high, 0)?, target, &limits, &token)?;
                        layers.lower.insert(0, low);
                        Ok(Output {
                            index: 0,
                            levels: layers,
                            high,
                            coarse,
                        })
                    }
                    _ => Err(Error::Invalid("sculpt density action")),
                })();
                let _ = tx.send(result);
            })
            .map_err(|_| Error::Budget("sculpt worker"))?;
        self.sculpt_work.as_mut().unwrap().pending = Some(Job {
            rx,
            cancel,
            ready: None,
            preview: None,
            _owner: owner,
        });
        Ok(())
    }
    pub(crate) fn poll_sculpt_density(&mut self) -> Result<bool> {
        let Some(w) = self.sculpt_work.as_mut() else {
            return Ok(false);
        };
        let source = w.source;
        let Some(job) = w.pending.as_mut() else {
            return Ok(false);
        };
        if job.ready.is_some() {
            return Ok(false);
        }
        let result = match job.rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return Ok(true),
            Err(_) => Err(Error::Canceled),
            Ok(r) => r,
        };
        let mut job = w.pending.take().unwrap();
        let out = result?;
        if out.coarse {
            let mesh = out.levels.mesh(&out.high, 0)?;
            job.preview = Some(self.level_preview(source, mesh, &job._owner)?);
            job.ready = Some(out);
            self.sculpt_work.as_mut().unwrap().pending = Some(job);
        } else {
            self.commit_sculpt_geometry(
                source,
                "Subdivide sculpt mesh",
                out.high,
                &out.levels,
                out.index,
            )?;
        }
        self.preview_revision = self.preview_revision.wrapping_add(1);
        Ok(true)
    }
    pub(super) fn idle_sculpt_preview(&self) -> Option<&Preview> {
        let w = self.sculpt_work.as_ref()?;
        w.pending
            .as_ref()
            .and_then(|j| j.preview.as_ref())
            .or(w.display.as_ref())
    }
}
