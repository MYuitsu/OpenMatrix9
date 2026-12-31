// SPDX-License-Identifier: LGPL-2.1-or-later
//! Picture-frame reference state embedded as an opaque `.lamx` resource.
use lamynus_core::{
    Error, Result,
    resource::{Resource, ResourceKind},
    transaction::{Mutation, TransactionRequest},
};

/// The JSON manifest is versioned by [`crate::pictureframe::PictureFrameStore`].
pub const PICTUREFRAME_STATE_RESOURCE: &str = "lamynus.pictureframe.v1";

impl super::Controller {
    pub fn embedded_pictureframes(&self) -> Result<Option<Vec<u8>>> {
        let mut found: Option<Vec<u8>> = None;
        for resource in self.document().resources.values() {
            if resource.name != PICTUREFRAME_STATE_RESOURCE {
                continue;
            }
            if !matches!(resource.kind, ResourceKind::OpaqueBinary) {
                return Err(Error::Invalid("picture frame resource kind"));
            }
            if found.is_some() {
                return Err(Error::Invalid("duplicate picture frame resource"));
            }
            found = Some(resource.payload()?.to_vec());
        }
        Ok(found)
    }

    /// Replace the reference-image manifest without an Undo entry; called before Save.
    pub fn store_pictureframes(&mut self, bytes: &[u8]) -> Result<()> {
        self.write_pictureframes(bytes, false)
    }

    fn write_pictureframes(&mut self, bytes: &[u8], recording: bool) -> Result<()> {
        if bytes.len() > 256 * 1024 * 1024 {
            return Err(Error::Budget("picture frame state bytes"));
        }
        self.store_ui_manifest(
            PICTUREFRAME_STATE_RESOURCE,
            "Picture Frames",
            bytes,
            recording,
        )
    }

    pub(super) fn store_ui_manifest(
        &mut self,
        key: &'static str,
        label: &'static str,
        bytes: &[u8],
        recording: bool,
    ) -> Result<()> {
        let mut existing = self.document().resources.values().filter(|r| r.name == key);
        if let Some(old) = existing.next()
            && existing.next().is_none()
            && matches!(old.kind, ResourceKind::OpaqueBinary)
            && old.payload()? == bytes
        {
            return Ok(());
        }
        let limits = *self.coordinator.limits();
        let resource = Resource::from_bytes(key, ResourceKind::OpaqueBinary, bytes, &limits)?;
        let mut mutations = Vec::new();
        for old in self.document().resources.values() {
            if old.name == key {
                mutations.push(Mutation::ResourceDelete {
                    document: self.document,
                    expected_revision: self.document().revision,
                    resource: old.id,
                });
            }
        }
        mutations.push(Mutation::ResourceInsert {
            document: self.document,
            expected_revision: self.document().revision,
            resource,
        });
        let mut request = TransactionRequest::new(label, mutations);
        request.recording = recording;
        self.commit_ui_metadata(request)
    }
}

use crate::pictureframe::{PictureFrame, PictureFrameStore, RasterAsset};
use lamynus_core::geometry::Point3;
use lamynus_scene::camera::CPlane;

pub(crate) struct Placement {
    pub context: super::CommandContext,
    pub origin: Option<Point3>,
    pub vertical: bool,
    plane: CPlane,
    asset: RasterAsset,
}

impl Placement {
    fn dimensions(&self, end: Point3) -> Result<(CPlane, f64)> {
        let origin = self.origin.ok_or(Error::Missing("picture frame corner"))?;
        let dot = |axis: Point3| (0..3).map(|i| (end[i] - origin[i]) * axis[i]).sum::<f64>();
        let (x, y) = (dot(self.plane.x), dot(self.plane.y));
        let width = x.hypot(y);
        if !width.is_finite() || width <= 1e-9 {
            return Err(Error::Invalid("picture frame length"));
        }
        let mut plane = self.plane;
        plane.origin = origin;
        plane.x = std::array::from_fn(|i| (self.plane.x[i] * x + self.plane.y[i] * y) / width);
        plane.y = if self.vertical {
            self.plane.normal()
        } else {
            std::array::from_fn(|i| (self.plane.y[i] * x - self.plane.x[i] * y) / width)
        };
        Ok((plane, width))
    }

    pub(crate) fn corners(&self, end: Point3) -> Option<[Point3; 4]> {
        let (plane, width) = self.dimensions(end).ok()?;
        let height = width * f64::from(self.asset.height_px) / f64::from(self.asset.width_px);
        Some([
            plane.origin,
            plane.point([width, 0., 0.]).ok()?,
            plane.point([width, height, 0.]).ok()?,
            plane.point([0., height, 0.]).ok()?,
        ])
    }
}

impl super::Controller {
    pub(crate) fn begin_picture(&mut self, asset: RasterAsset) -> Result<()> {
        if self.is_running()
            || self.addon_session().is_some()
            || self.addon_builder().is_some()
            || self.file_operation().is_some()
            || self.layer_dialog().is_some()
        {
            return Err(Error::Busy);
        }
        self.picture_placement = Some(Placement {
            context: self.context(),
            plane: self.input_plane(),
            origin: None,
            vertical: false,
            asset,
        });
        self.command_run = self.command_run.wrapping_add(1);
        Ok(())
    }

    pub(super) fn submit_picture(&mut self, text: &str) -> Result<()> {
        let input = text.trim();
        let p = self
            .picture_placement
            .as_mut()
            .ok_or(Error::Missing("PictureFrame"))?;
        match input.to_ascii_lowercase().as_str() {
            "cancel" | "esc" => {
                self.cancel();
                return Ok(());
            }
            "vertical" | "vertical=yes" => {
                p.vertical = true;
                return Ok(());
            }
            "vertical=no" => {
                p.vertical = false;
                return Ok(());
            }
            _ => {}
        }
        let factor = self.document().page_unit.factor();
        let p = self.picture_placement.as_ref().unwrap();
        let point = if let (Some(origin), Ok(length)) = (p.origin, input.parse::<f64>()) {
            if !length.is_finite() || length <= 0. {
                return Err(Error::Invalid("picture frame length"));
            }
            std::array::from_fn(|i| origin[i] + length * factor * p.plane.x[i])
        } else {
            let coords = input
                .split(',')
                .map(|s| s.trim().parse::<f64>())
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|_| Error::Invalid("picture frame point"))?;
            let local = match coords.as_slice() {
                [x, y] => [*x, *y, 0.],
                [x, y, z] => [*x, *y, *z],
                _ => return Err(Error::Invalid("picture frame point")),
            };
            p.plane.point(local.map(|v| v * factor))?
        };
        self.accept_world_point(point)
    }

    pub(super) fn picture_point(&mut self, point: Point3) -> Result<()> {
        let p = self
            .picture_placement
            .as_ref()
            .ok_or(Error::Missing("PictureFrame"))?;
        self.validate_context(&p.context)?;
        let Some(origin) = p.origin else {
            let plane = self.input_plane();
            let p = self.picture_placement.as_mut().unwrap();
            p.plane = plane;
            p.origin = Some(point);
            return Ok(());
        };
        let (plane, width) = p.dimensions(point)?;
        let mut store = match self.embedded_pictureframes()? {
            None => PictureFrameStore::default(),
            Some(bytes) => serde_json::from_slice::<PictureFrameStore>(&bytes)
                .map_err(|_| Error::Invalid("picture frame manifest"))?,
        };
        if store.version != 1 {
            return Err(Error::Unsupported("picture frame version"));
        }
        let frame = PictureFrame::import_png(p.asset.clone(), &plane, origin, width)?;
        store.frames.push(frame.to_record(true));
        self.write_pictureframes(store.to_json()?.as_bytes(), true)?;
        self.picture_placement = None;
        Ok(())
    }
}
