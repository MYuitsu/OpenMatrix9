// SPDX-License-Identifier: LGPL-2.1-or-later
//! Classify source leaves once on the scene preparation worker. A display
//! triangulation can have seams even where the CAD solid is closed.
use super::PresentationObject;
use lamynus_core::{
    geometry::Geometry,
    identity::ObjectId,
    model::{Document, Entity},
};
use std::collections::HashMap;

const UNKNOWN: [f32; 4] = [1., 0.68, 0.08, 1.];
const OPEN: [f32; 4] = [1., 0.12, 0.07, 1.];
const CLOSED: [f32; 4] = [0.24, 0.69, 0.63, 1.];

pub(super) struct Checks<'a> {
    document: &'a Document,
    members: HashMap<ObjectId, &'a Entity>,
    colors: HashMap<ObjectId, [f32; 4]>,
}

impl<'a> Checks<'a> {
    pub(super) fn new(document: &'a Document) -> Self {
        let members = document
            .definitions
            .values()
            .flat_map(|d| &d.members)
            .map(|e| (e.id, e))
            .collect();
        Self {
            document,
            members,
            colors: HashMap::new(),
        }
    }

    pub(super) fn tint(&mut self, object: &PresentationObject) -> [f32; 4] {
        let entity = self
            .document
            .entities
            .get(&object.leaf)
            .or_else(|| self.members.get(&object.leaf).copied());
        let Some(entity) = entity.filter(|e| {
            e.generation == object.leaf_generation
                && e.geometry_revision == object.leaf_geometry_revision
        }) else {
            return UNKNOWN;
        };
        *self.colors.entry(object.leaf).or_insert_with(|| {
            match closed(&entity.geometry, self.document) {
                Some(true) => CLOSED,
                Some(false) => OPEN,
                None => UNKNOWN,
            }
        })
    }
}

fn closed(geometry: &Geometry, _document: &Document) -> Option<bool> {
    #[cfg(feature = "occt-brep")]
    let limits = lamynus_core::budget::Limits::default();
    #[cfg(feature = "occt-brep")]
    let solid = |m: lamynus_kernel::creation::Measures| {
        m.closed && m.solids > 0 && m.naked_edges == 0 && m.volume_mm3.abs() > 0.
    };
    match geometry {
        Geometry::Surface(_) => Some(false),
        Geometry::Mesh(mesh) => Some(lamynus_core::metal_weight::closed_mesh_volume_mm3(mesh).is_ok()),
        #[cfg(feature = "occt-brep")]
        Geometry::Brep(brep) => lamynus_kernel::creation::measure(brep, &limits).ok().map(solid),
        #[cfg(feature = "occt-brep")]
        Geometry::NativeBrep(native) => {
            lamynus_kernel::creation::measure_native_3dm_cancellable_admitted(
                &native.payload,
                _document.effective_tolerance().ok()?.absolute_mm,
                &limits,
                &Default::default(),
                |_, _| Ok(()),
            )
            .ok()
            .map(solid)
        }
        _ => None,
    }
}
