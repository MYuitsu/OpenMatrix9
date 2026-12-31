// SPDX-License-Identifier: LGPL-2.1-or-later
//! `LAMYNUS-L3-02-03-004`: surface snap on a trimmed BRep display face.
#![cfg(all(windows, feature = "occt-brep"))]

use lamynus_core::{
    budget::Limits,
    geometry::Geometry,
    model::{Document, Entity},
    transaction::{TransactionCoordinator, World},
};
use lamynus_scene::camera::{Camera, Viewport};
use lamynus_scene::osnap::{SnapKind, SnapSettings, candidates};

#[test]
fn a_ray_through_a_brep_face_returns_a_surface_snap_on_the_trimmed_face() {
    let mut document = Document::with_template_tolerance("brep osnap");
    let (source, representation) = lamynus_kernel::brep::box_brep([10., 10., 10.], 0.02, &Limits::default())
        .unwrap().into_canonical_and_representation();
    let entity = Entity::new(
        "box",
        Geometry::Brep(source.clone()),
        None,
    );
    let id = entity.id;
    document.entities.insert(id, entity);
    let limits = Limits::default();
    let document_id = document.id;
    let mut coordinator = TransactionCoordinator::new(World::new(vec![document], &limits).unwrap(), limits).unwrap();
    let mut reservation = coordinator.reserve_external_memory_with_held(
        lamynus_core::budget::memory::MemoryClass::CpuCache, 4 * 1024 * 1024, None, Default::default()).unwrap();
    let displays = lamynus_core::legacy_v4::LegacyDisplays { occt: vec![(source, representation)], native: vec![] };
    coordinator.adopt_legacy_displays(displays, &mut reservation, Default::default()).unwrap();
    let scene = lamynus_scene::scene::Scene::capture_in_world(&coordinator, document_id, Default::default()).unwrap();
    let camera = Camera::orthographic([0., 0., 100.], [0.; 3], [0., 1., 0.], 40.).unwrap();
    let viewport = Viewport {
        origin: [0., 0.],
        size: [400., 400.],
    };
    let cursor = camera
        .project([0., 0., 10.], viewport)
        .unwrap()
        .unwrap()
        .screen;
    let settings = SnapSettings {
        radius_px: 8.,
        ..SnapSettings::default()
    };
    let result = candidates(
        &scene,
        &camera,
        viewport,
        cursor,
        settings,
        None,
    )
    .unwrap();
    let surface = result
        .iter()
        .find(|candidate| candidate.kind == SnapKind::Surface)
        .expect("surface snap");
    assert_eq!(surface.root, Some(id));
    assert!((surface.world[2] - 10.).abs() < 0.05);
    let normal = surface.normal.expect("face normal");
    assert!(normal[2].abs() > 0.99);

    let outside = candidates(
        &scene,
        &camera,
        viewport,
        camera
            .project([50., 0., 10.], viewport)
            .unwrap()
            .unwrap()
            .screen,
        settings,
        None,
    )
    .unwrap();
    assert!(
        !outside
            .iter()
            .any(|candidate| candidate.kind == SnapKind::Surface),
        "a ray outside the trimmed face must not snap"
    );
}
