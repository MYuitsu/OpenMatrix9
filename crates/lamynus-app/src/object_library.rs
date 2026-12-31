// SPDX-License-Identifier: LGPL-2.1-or-later
//! Bounded local 3DM inventory for Gem on Curve and Tools libraries.
//! Loading geometry remains a separate, staged operation.

use std::{path::{Path, PathBuf}, time::SystemTime};
use lamynus_core::{Error, Result, budget::Limits};

const MAX_DIRECTORY_ENTRIES: u64 = 4096;
const MAX_THUMBNAIL_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryItem {
    Folder { name: String, path: PathBuf },
    Object { name: String, path: PathBuf, bytes: u64, modified: SystemTime, thumbnail: Option<PathBuf> },
}

impl LibraryItem {
    pub fn name(&self) -> &str {
        match self { Self::Folder { name, .. } | Self::Object { name, .. } => name }
    }

    /// Check again before using a selected file; the isolated importer must
    /// still verify the file it actually opens.
    pub fn check_fresh(&self) -> Result<()> {
        let Self::Object { path, bytes, modified, .. } = self else { return Err(Error::Invalid("object library selection")); };
        let metadata = std::fs::symlink_metadata(path).map_err(|_| Error::Stale("object library file"))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() != *bytes
            || metadata.modified().ok() != Some(*modified) {
            return Err(Error::Stale("object library file"));
        }
        Ok(())
    }
}

/// List one directory at a time. Navigation is explicit; entries that are
/// symlinks, other file formats, or larger than the import budget are omitted.
pub fn list(directory: &Path, limits: &Limits) -> Result<Vec<LibraryItem>> {
    list_models(directory, limits, false)
}

/// Only the File library admits native archives. Tools and Gem on Curve stage 3DM.
pub(crate) fn list_models(directory: &Path, limits: &Limits, native: bool) -> Result<Vec<LibraryItem>> {
    let root = std::fs::symlink_metadata(directory).map_err(|error| Error::Io(error.to_string()))?;
    if !root.is_dir() || root.file_type().is_symlink() { return Err(Error::Invalid("object library directory")); }
    let mut output = Vec::new();
    let mut seen = 0u64;
    let mut label_bytes = 0u64;
    for entry in std::fs::read_dir(directory).map_err(|error| Error::Io(error.to_string()))? {
        seen = seen.checked_add(1).ok_or(Error::Overflow("object library entries"))?;
        if seen > limits.max_nodes.min(MAX_DIRECTORY_ENTRIES) { return Err(Error::Budget("object library entries")); }
        let entry = entry.map_err(|error| Error::Io(error.to_string()))?;
        let kind = entry.file_type().map_err(|error| Error::Io(error.to_string()))?;
        if kind.is_symlink() { continue; }
        let path = entry.path();
        let is_object = kind.is_file() && path.extension().is_some_and(|ext|
            ext.eq_ignore_ascii_case("3dm") || (native && ext.eq_ignore_ascii_case("lamx")));
        if !kind.is_dir() && !is_object { continue; }
        let name = if is_object { path.file_stem() } else { path.file_name() }
            .ok_or(Error::Invalid("object library name"))?.to_string_lossy().into_owned();
        if name.is_empty() || name.len() > limits.max_name_bytes { return Err(Error::Budget("object library name")); }
        label_bytes = label_bytes.checked_add(name.len() as u64).and_then(|n| n.checked_add(path.as_os_str().len() as u64 * 2))
            .and_then(|n| n.checked_add(std::mem::size_of::<LibraryItem>() as u64)).ok_or(Error::Overflow("object library memory"))?;
        if label_bytes > limits.max_bytes || output.len() as u64 >= limits.max_objects { return Err(Error::Budget("object library memory")); }
        let item = if kind.is_dir() {
            LibraryItem::Folder { name, path }
        } else {
            let metadata = std::fs::symlink_metadata(&path).map_err(|error| Error::Io(error.to_string()))?;
            if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() == 0 || metadata.len() > limits.max_bytes { continue; }
            let modified = metadata.modified().map_err(|error| Error::Io(error.to_string()))?;
            let thumbnail = ["png", "bmp"].into_iter().map(|ext| path.with_extension(ext)).find(|candidate| {
                std::fs::symlink_metadata(candidate).is_ok_and(|data| data.is_file() && !data.file_type().is_symlink()
                    && data.len() > 0 && data.len() <= limits.max_bytes.min(MAX_THUMBNAIL_BYTES))
            });
            LibraryItem::Object { name, path, bytes: metadata.len(), modified, thumbnail }
        };
        output.try_reserve(1).map_err(|_| Error::Budget("object library entries"))?;
        output.push(item);
    }
    output.sort_by(|a, b| matches!(a, LibraryItem::Object { .. }).cmp(&matches!(b, LibraryItem::Object { .. }))
        .then_with(|| a.name().to_lowercase().cmp(&b.name().to_lowercase())).then_with(|| a.name().cmp(b.name())));
    Ok(output)
}

/// A private import candidate. The owning transaction keeps its allocations
/// admitted until the caller drops it; it is never published by the browser.
pub struct StagedLibraryObject {
    transaction: lamynus_core::transaction::PreparedTransaction,
    document: lamynus_core::identity::DocumentId,
    epoch: u64,
    roots: Vec<lamynus_core::identity::ObjectId>,
    pub receipt: lamynus_exchange::ImportReceipt,
}

impl StagedLibraryObject {
    pub(crate) fn into_transaction(self) -> lamynus_core::transaction::PreparedTransaction {
        self.transaction
    }
    pub(crate) fn document_id(&self)->lamynus_core::identity::DocumentId { self.document }
    pub fn candidate_document(&self) -> &lamynus_core::model::Document {
        // The target is verified when the candidate is created and cannot change.
        &self.transaction.candidate_world().documents[&self.document]
    }
    pub fn roots(&self) -> &[lamynus_core::identity::ObjectId] { &self.roots }
    pub fn is_current(&self, coordinator: &lamynus_core::transaction::TransactionCoordinator) -> bool { coordinator.epoch() == self.epoch }
    pub fn held_usage(&self) -> lamynus_core::budget::Usage { self.transaction.held_usage() }

    /// Build render buffers while both the import and scene are still privately
    /// accounted. A changed document invalidates the candidate before capture.
    pub fn into_preview(self, coordinator: &lamynus_core::transaction::TransactionCoordinator) -> Result<LibraryPreview> {
        self.capture_preview(coordinator,true)
    }

    /// Direct insertion does not need the pattern spacing calculation. Its
    /// width is for display only, never a measurement used to place objects.
    pub fn into_catalog_preview(self,coordinator:&lamynus_core::transaction::TransactionCoordinator)->Result<LibraryPreview>{
        self.capture_preview(coordinator,false)
    }

    fn capture_preview(self, coordinator:&lamynus_core::transaction::TransactionCoordinator, pattern:bool)->Result<LibraryPreview> {
        if coordinator.epoch() != self.epoch { return Err(Error::Stale("object library document")); }
        let document = self.transaction.candidate_world().documents[&self.document].clone();
        let source_width = if pattern {crate::session::gem_placement::library_source_x_width(
            coordinator, &document, self.transaction.held_usage(), &self.roots)?} else {None};
        let (scene, reservation) = lamynus_scene::scene::Scene::capture_retained_reserved_with_physical_samples(
            coordinator, document, self.epoch, self.transaction.held_usage(), || None,
        )?;
        if !scene.objects.iter().any(|object| self.roots.contains(&object.root) && object.visible) {
            return Err(Error::Missing("object library display geometry"));
        }
        let width = match source_width { Some(width) => Some(width), None => display_x_width(&scene, &self.roots)? };
        Ok(LibraryPreview { scene, staged: self, width, source_measured: source_width.is_some(),
            curve_plans: std::cell::RefCell::new(None), projected_width: std::cell::RefCell::new(None), _reservation: reservation })
    }
}

/// Scene and its import candidate share the same lifetime and accounting owner.
pub struct LibraryPreview {
    pub scene: lamynus_scene::scene::Scene,
    pub staged: StagedLibraryObject,
    /// Width from source geometry when supported, otherwise display samples.
    pub width: Option<f64>,
    pub source_measured: bool,
    pub(crate) curve_plans: std::cell::RefCell<Option<(lamynus_core::identity::ObjectId, u64, lamynus_core::Result<Vec<lamynus_core::gem_placement::CurvePlacement>>)>>,
    pub(crate) projected_width: std::cell::RefCell<Option<(u64, f64)>>,
    _reservation: lamynus_core::transaction::ExternalMemoryReservation,
}

fn display_x_width(scene: &lamynus_scene::scene::Scene, roots: &[lamynus_core::identity::ObjectId]) -> Result<Option<f64>> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for object in scene.objects.iter().filter(|object| object.visible && roots.contains(&object.root)) {
        let points = match object.buffers.as_ref() {
            lamynus_scene::scene::RenderBuffers::Points { points, .. } | lamynus_scene::scene::RenderBuffers::Curve { points, .. } => points,
            lamynus_scene::scene::RenderBuffers::Mesh { vertices, .. } => vertices,
        };
        for &point in points {
            let x = object.transform.point(point)?[0];
            if !x.is_finite() { return Err(Error::Invalid("object library display bounds")); }
            lo = lo.min(x); hi = hi.max(x);
        }
    }
    let width = hi - lo;
    Ok((width.is_finite() && width > 1e-9).then_some(width))
}

impl LibraryPreview {
    /// Occurrences in a curve station, sharing the Object on Curve transform.
    /// The iterator borrows retained render buffers rather than duplicating them.
    pub fn placements<'a>(&'a self, station: &'a lamynus_core::gem_placement::GemStation, width: f64)
        -> impl Iterator<Item = Result<(&'a lamynus_scene::scene::SceneObject, lamynus_core::geometry::Transform)>> + 'a {
        self.scene.objects.iter().filter(move |object| object.visible && self.staged.roots.contains(&object.root))
            .map(move |object| crate::session::gem_placement::object_pattern_occurrence(station, width, object.transform).map(|transform| (object, transform)))
    }
}

/// Prepare a selected 3DM through the isolated native importer without changing
/// the live document, history or selection. The source and prepared candidate
/// remain subject to the importer's capture and budget checks.
pub fn stage_object(
    item: &LibraryItem,
    host: &crate::three_dm_host::ThreeDmHost,
    coordinator: &lamynus_core::transaction::TransactionCoordinator,
    document: lamynus_core::identity::DocumentId,
    cancel: &lamynus_core::transaction::Cancellation,
) -> Result<StagedLibraryObject> {
    item.check_fresh()?;
    let LibraryItem::Object { path, .. } = item else { return Err(Error::Invalid("object library selection")); };
    let original = coordinator.world().documents.get(&document).ok_or(Error::Missing("object library document"))?;
    let options = lamynus_exchange::ImportOptions {
        mode: lamynus_exchange::ImportMode::Geometry,
        brep: if cfg!(feature = "occt-brep") { lamynus_exchange::BrepMode::EditableBestEffort } else { lamynus_exchange::BrepMode::RetainOpaque },
        ..Default::default()
    };
    let (transaction, receipt) = host.prepare_import_with_metadata(coordinator, document, path, &options, None, cancel)?;
    item.check_fresh()?;
    let candidate = transaction.candidate_world().documents.get(&document).ok_or(Error::Missing("object library candidate"))?;
    let roots: Vec<_> = candidate.entities.keys().filter(|id| !original.entities.contains_key(id)).copied().collect();
    if roots.is_empty() { return Err(Error::Missing("object library geometry")); }
    if roots.len() as u64 > coordinator.limits().max_objects { return Err(Error::Budget("object library geometry")); }
    Ok(StagedLibraryObject { transaction, document, epoch: coordinator.epoch(), roots, receipt })
}
