// SPDX-License-Identifier: LGPL-2.1-or-later
#![cfg(feature = "occt-brep")]

//! A display-mesh hit is a candidate: verify its error against an analytic
//! sphere and the existing single-face kernel ray adapter independently.
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, Transform},
    model::{Document, Entity},
};
use lamynus_scene::{
    camera::{Camera, Viewport},
    scene::{PickIntent, PickKind, Subelement},
};

// Preserve the exact combined v4 source/display fixture through the normal
// migration path, which installs the representation before scene capture.
fn controller_with_brep_fixture(mut document: Document, name: &str, brep: lamynus_core::brep::Brep,
    limits: Limits) -> (lamynus_app::session::Controller, lamynus_core::identity::ObjectId) {
    let (source, _) = brep.clone().into_canonical_and_representation();
    let entity = Entity::new(name, Geometry::Brep(source), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    (controller_with_brep_displays(document, vec![(id, brep)], limits), id)
}

fn controller_with_brep_displays(document: Document, displays: Vec<(lamynus_core::identity::ObjectId, lamynus_core::brep::Brep)>,
    limits: Limits) -> lamynus_app::session::Controller {
    use sha2::{Digest, Sha256};
    let mut metadata = serde_json::to_value(document).unwrap();
    fn replace(value: &mut serde_json::Value, id: &str, legacy: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) if map.get("id").and_then(|value| value.as_str()) == Some(id)
                && map.get("geometry").is_some_and(|geometry| geometry.get("Brep").is_some()) => {
                    map.get_mut("geometry").unwrap()["Brep"] = legacy.clone(); true
                }
            serde_json::Value::Object(map) => map.values_mut().any(|child| replace(child, id, legacy)),
            serde_json::Value::Array(items) => items.iter_mut().any(|child| replace(child, id, legacy)),
            _ => false,
        }
    }
    for (id, brep) in displays {
        assert!(replace(&mut metadata, &id.to_string(), &serde_json::to_value(brep).unwrap()));
    }
    let metadata = serde_json::to_vec(&metadata).unwrap();
    let template = include_bytes!("../../lamynus-archive/tests/fixtures/Boolean2-D-after.lamx");
    let start = u64::from_le_bytes(template[40..48].try_into().unwrap()) as usize;
    let mut fixture = template[..start].to_vec();
    fixture[48..56].copy_from_slice(&(metadata.len() as u64).to_le_bytes());
    fixture[56..88].copy_from_slice(&Sha256::digest(&metadata));
    fixture.extend_from_slice(&metadata);
    let path = std::env::temp_dir().join(format!("lamynus-picking-fixture-{}.lamx", uuid::Uuid::new_v4()));
    std::fs::write(&path, fixture).unwrap();
    let controller = lamynus_app::session::Controller::from_file(&path, limits).unwrap();
    std::fs::remove_file(path).unwrap();
    controller
}

#[test]
fn existing_v4_brep_face_ids_resolve_to_their_original_surfaces() {
    let archive = include_bytes!("../../lamynus-archive/tests/fixtures/Boolean2-D-after.lamx");
    let limits = Limits::default();
    let (document, displays) = lamynus_archive::Archive::decode_v4_migration_candidate(archive, &limits, |_| Ok(())).unwrap();
    let mut checked = 0;
    for entity in document.entities.values() {
        let Geometry::Brep(brep) = &entity.geometry else { continue };
        let display = displays.occt.iter().find(|(source, _)| source.identity() == brep.identity())
            .expect("fixture must retain the matching display").1.display();
        for (index, face) in brep.topology().faces.iter().enumerate() {
            let triangle = display.triangles.iter().find(|triangle| triangle[3] as usize == index)
                .expect("each fixture face has a display triangle");
            let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|i| display.points[i as usize]);
            let u = std::array::from_fn::<_, 3, _>(|i| b[i] - a[i]);
            let v = std::array::from_fn::<_, 3, _>(|i| c[i] - a[i]);
            let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let length = normal[0].hypot(normal[1]).hypot(normal[2]);
            assert!(length > 0.);
            let direction = normal.map(|value| -value / length);
            let center = std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.);
            let origin = std::array::from_fn(|i| center[i] - direction[i]);
            let hit = lamynus_kernel::measurement::brep_face_ray_hit(
                brep, *face, Transform::identity(), origin, direction, center, 1e-6, &limits,
            ).unwrap();
            let distance = (0..3).map(|i| (hit[i] - center[i]).powi(2)).sum::<f64>().sqrt();
            assert!(distance <= display.deflection_mm + 1e-6, "face {index}: {distance}");
            checked += 1;
        }
    }
    assert!(checked > 1, "fixture must cover multiple B-rep faces");
}

#[test]
fn brep_display_is_an_occluder_even_without_reference_permission() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(3., 0.1, &limits).unwrap();
    let document = Document::with_template_tolerance("B-rep occlusion");
    let (controller, id) = controller_with_brep_fixture(document, "front", sphere, limits);
    let mut scene = lamynus_scene::scene::Scene::capture_in_world(controller.coordinator(), controller.document().id, Default::default()).unwrap();
    let object = scene.objects.iter_mut().find(|object| object.root == id).unwrap();
    object.selectable = false;
    object.reference_snappable = false;
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 10.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
    assert!(lamynus_scene::osnap::visible_display_occludes(&scene, &camera, viewport, cursor, [0., 0., -5.], 0., &[], None).unwrap());
    assert!(!lamynus_scene::osnap::visible_display_occludes(&scene, &camera, viewport, cursor, [0., 0., 5.], 0., &[], None).unwrap());
    assert!(!lamynus_scene::osnap::visible_display_occludes(&scene, &camera, viewport, cursor, [0., 0., -5.], 0., &[id], None).unwrap());
}

#[test]
fn analytic_sphere_silhouette_surface_candidate_coverage() {
    let limits = Limits::default();
    let radius = 5.0_f64;
    let sphere = lamynus_kernel::brep::sphere_brep(radius, radius * 0.1, &limits).unwrap();
    let document = Document::with_template_tolerance("sphere silhouette coverage");
    let (controller, id) = controller_with_brep_fixture(document, "sphere", sphere, limits);
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let mut found = 0;
    let mut missed = 0;
    for fraction in [0.9_f64, 0.95, 0.98, 0.99, 0.995, 0.999] {
        let start_missed = missed;
        for i in 0..24 {
            let angle = std::f64::consts::TAU * (i as f64 + 0.37) / 24.;
            let x = radius * fraction * angle.cos();
            let y = radius * fraction * angle.sin();
            let expected = [x, y, (radius * radius - x * x - y * y).sqrt()];
            let cursor = camera.project(expected, viewport).unwrap().unwrap().screen;
            let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
            if let Some(candidate) = candidates.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)) {
                let point = controller.refine_surface_snap(candidate, &camera, viewport).unwrap().world;
                let error = point.iter().zip(expected).map(|(actual, want)| (actual - want).powi(2)).sum::<f64>().sqrt();
                assert!(error < 1e-6, "analytic sphere error at fraction {fraction}: {error}");
                found += 1;
            } else {
                let ray = camera.visible_ray(cursor, viewport).unwrap();
                assert!(controller.scene().unwrap().spatial_index().unwrap().ray_candidates(ray.origin, ray.direction).contains(&0),
                    "the spatial index excluded an analytic sphere ray at fraction {fraction}");
                missed += 1;
            }
        }
        println!("radius_fraction={fraction} missed={}", missed - start_missed);
    }
    assert!(found > 0, "the fixture must exercise actual canonical refinement");
    println!("sphere silhouette: {found} refined hits, {missed} missing candidates, 144 rays");
}

#[test]
fn coarse_sphere_face_hit_needs_kernel_refinement_for_world_coordinates() {
    let limits = Limits::default();
    for radius in [5.0_f64, 0.05] {
        let sphere = lamynus_kernel::brep::sphere_brep(radius, radius * 0.1, &limits).unwrap();
        let document = Document::with_template_tolerance("coarse sphere picking");
        let (controller, id) = controller_with_brep_fixture(document, "sphere", sphere, limits);
        let camera = Camera::orthographic(
            [0., 0., radius * 4.],
            [0., 0., 0.],
            [0., 1., 0.],
            radius * 2.4,
        )
        .unwrap();
        let viewport = Viewport {
            origin: [0., 0.],
            size: [600., 600.],
        };
        let x = radius * 0.426;
        let y = radius * 0.274;
        let expected = [x, y, (radius * radius - x * x - y * y).sqrt()];
        let screen = camera.project(expected, viewport).unwrap().unwrap().screen;
        let hit = controller
            .scene()
            .unwrap()
            .pick_kind(
                screen,
                &camera,
                viewport,
                1.,
                PickIntent::Select,
                PickKind::Face,
            )
            .unwrap()
            .unwrap();
        assert_eq!(hit.root, id);
        assert!(matches!(hit.subset, Subelement::BrepFace(_)));
        hit.revalidate_in_view(controller.coordinator(), &camera, viewport)
            .unwrap();
        let candidate_error = (hit.world_point[2] - expected[2]).abs();
        assert!(
            candidate_error > radius * 1e-6,
            "fixture must expose a measurable display-mesh approximation: {candidate_error}"
        );
        let snaps = lamynus_scene::osnap::candidates(
            controller.scene().unwrap(),
            &camera,
            viewport,
            screen,
            Default::default(),
            None,
        )
        .unwrap();
        let surface = snaps
            .iter()
            .find(|snap| snap.kind == lamynus_scene::osnap::SnapKind::Surface && snap.root == Some(id))
            .expect("surface snap candidate");
        let provenance = surface
            .surface_source
            .as_ref()
            .expect("B-rep surface candidate provenance");
        assert_eq!(provenance.source, hit.source);
        assert_eq!(provenance.scene_epoch, hit.world_epoch);
        assert_eq!(provenance.leaf, id);
        assert!(provenance.path.is_empty());
        assert_eq!(
            Some(hit.subset.clone()),
            provenance.face.map(Subelement::BrepFace)
        );
        let snap_error = (surface.world[2] - expected[2]).abs();
        assert!(
            snap_error > radius * 1e-6,
            "current surface snap must expose the same coarse-mesh limitation"
        );
        let refined = controller
            .refine_surface_snap(surface, &camera, viewport)
            .unwrap();
        assert!(
            refined
                .world
                .iter()
                .zip(expected)
                .map(|(actual, want)| (actual - want).powi(2))
                .sum::<f64>()
                .sqrt()
                < radius * 2e-7
        );
        assert!(
            refined.normal.is_none(),
            "an unverified display normal must not be presented as exact"
        );
        if std::env::var_os("LAMYNUS_BENCH_SURFACE_SNAP").is_some() {
            let mut durations = Vec::new();
            for _ in 0..40 {
                let start = std::time::Instant::now();
                controller
                    .refine_surface_snap(surface, &camera, viewport)
                    .unwrap();
                durations.push(start.elapsed().as_secs_f64() * 1000.);
            }
            durations.sort_by(f64::total_cmp);
            println!(
                "surface_refine_unoptimized_ms radius={radius} p50={:.4} p95={:.4} max={:.4}",
                durations[20], durations[38], durations[39]
            );
        }
        let mut stale = surface.clone();
        stale.surface_source.as_mut().unwrap().scene_epoch += 1;
        assert!(
            controller
                .refine_surface_snap(&stale, &camera, viewport)
                .is_err()
        );
        let mut bad_face = surface.clone();
        bad_face.surface_source.as_mut().unwrap().face = Some(uuid::Uuid::nil());
        assert!(
            controller
                .refine_surface_snap(&bad_face, &camera, viewport)
                .is_err()
        );
        let mut old_leaf = surface.clone();
        old_leaf.surface_source.as_mut().unwrap().leaf_geometry_revision += 1;
        assert!(
            controller
                .refine_surface_snap(&old_leaf, &camera, viewport)
                .is_err()
        );
        let mut old_display = surface.clone();
        old_display.surface_source.as_mut().unwrap().brep_display_fingerprint = Some(lamynus_scene::scene::BrepDisplayReceipt::Occt([0; 32]));
        assert!(
            controller
                .refine_surface_snap(&old_display, &camera, viewport)
                .is_err()
        );
        let mut bad_path = surface.clone();
        bad_path.surface_source.as_mut().unwrap().path.push(id);
        assert!(
            controller
                .refine_surface_snap(&bad_path, &camera, viewport)
                .is_err()
        );
        let mut stale_placement = surface.clone();
        stale_placement.surface_source.as_mut().unwrap().placement =
            Transform::translation([0., 0., 1.]);
        assert!(
            controller
                .refine_surface_snap(&stale_placement, &camera, viewport)
                .is_err()
        );
        let ray = camera.ray(screen, viewport).unwrap();
        let geometry = &controller.document().entities[&id].geometry;
        let exact = lamynus_kernel::measurement::surface_ray_hit(
            geometry,
            Transform::identity(),
            ray.origin,
            ray.direction,
            hit.world_point,
            radius * 1e-7,
            controller.coordinator().limits(),
        )
        .unwrap();
        let error = exact
            .iter()
            .zip(expected)
            .map(|(actual, want)| (actual - want).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            error < radius * 2e-7,
            "kernel ray versus analytic sphere: {error}"
        );
        let Geometry::Brep(brep) = geometry else {
            unreachable!()
        };
        let indexed = lamynus_kernel::measurement::brep_face_ray_hit(
            brep,
            provenance.face.unwrap(),
            Transform::identity(),
            ray.origin,
            ray.direction,
            surface.world,
            radius * 1e-7,
            controller.coordinator().limits(),
        )
        .unwrap();
        assert!(
            indexed
                .iter()
                .zip(expected)
                .map(|(actual, want)| (actual - want).powi(2))
                .sum::<f64>()
                .sqrt()
                < radius * 2e-7
        );
        assert!(
            lamynus_kernel::measurement::brep_face_ray_hit(
                brep,
                uuid::Uuid::nil(),
                Transform::identity(),
                ray.origin,
                ray.direction,
                surface.world,
                radius * 1e-7,
                controller.coordinator().limits()
            )
            .is_err()
        );
        println!(
            "radius_mm={radius}, display_candidate_error_mm={candidate_error:.9}, surface_snap_error_mm={snap_error:.9}, single_face_ray_error_mm={error:.12}"
        );
    }
}

#[test]
fn surface_scheduler_coalesces_input_and_rejects_stale_pending_work() {
    use lamynus_core::budget::memory::MemoryClass;
    let limits = Limits::default();
    let document = Document::with_template_tolerance("surface scheduler");
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.2, &limits).unwrap();
    let (mut controller, id) = controller_with_brep_fixture(document, "sphere", sphere.clone(), limits);
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let input = |controller: &lamynus_app::session::Controller, x: f64| {
        let cursor = camera.project([x, 1., (24. - x*x).sqrt()], viewport).unwrap().unwrap().screen;
        let candidates: Vec<_> = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap()
            .into_iter().filter(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface).collect();
        assert_eq!(candidates.len(), 1);
        (cursor, candidates)
    };
    let mut scheduler = lamynus_app::session::SurfaceSnapScheduler::default();
    // Another scheduler or worker can occupy the shared account. Keep only
    // the newest input while waiting instead of losing it as an error.
    let account = controller.coordinator().external_memory_account();
    let slot = account.try_acquire_surface_snap().unwrap();
    for x in [1., 1.1, 1.2] {
        let (cursor, candidates) = input(&controller, x);
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
        assert!(scheduler.matches_request(&controller, &candidates, &camera, viewport, cursor));
        assert!(!scheduler.matches_request(&controller, &candidates, &camera, viewport, [cursor[0]+1.,cursor[1]]));
        assert!(scheduler.poll(&controller).is_none());
        assert!(scheduler.is_busy());
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 1024 * 1024);
    }
    drop(slot);
    let (last_cursor, _) = input(&controller, 1.2);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let receipt = loop {
        if let Some(result) = scheduler.poll(&controller) { break result.unwrap(); }
        assert!(scheduler.is_busy() && std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    let hit = receipt.accept(&controller, &camera, viewport, last_cursor).unwrap().unwrap();
    assert!((hit.world[0] - 1.2).abs() < 1e-6);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    let slot = account.try_acquire_surface_snap().unwrap();
    let (cursor, candidates) = input(&controller, 1.);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    scheduler.submit(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
    scheduler.cancel();
    assert!(!scheduler.is_busy());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    scheduler.submit(&controller, candidates, camera.clone(), viewport, cursor, guard).unwrap();
    controller.select_objects(&[id]).unwrap();
    assert!(matches!(scheduler.poll(&controller), Some(Err(lamynus_core::Error::Stale(_)))));
    assert!(!scheduler.is_busy());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    drop(slot);
    controller.clear_selection();
    let mut last_cursor = [0.; 2];
    for i in 0..30 {
        let (cursor, candidates) = input(&controller, 1. + i as f64 * 0.01);
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates, camera.clone(), viewport, cursor, guard).unwrap();
        assert!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel) <= 2 * 1024 * 1024);
        last_cursor = cursor;
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let result = loop {
        if let Some(result) = scheduler.poll(&controller) { break result.unwrap(); }
        assert!(scheduler.is_busy() && std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    let hit = result.accept(&controller, &camera, viewport, last_cursor).unwrap().unwrap();
    assert!((hit.world[0] - 1.29).abs() < 1e-6);
    assert!(!scheduler.is_busy());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);

    // Identical candidate IDs/revisions in a replaced document must schedule
    // fresh work, not deduplicate against the older active request.
    let same_ids = controller_with_brep_displays(controller.document().clone(), vec![(id, sphere)], limits);
    let (cursor, candidates) = input(&controller, 1.2);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    scheduler.submit(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
    let guard = same_ids.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    assert!(matches!(scheduler.submit(&same_ids, candidates, camera.clone(), viewport, cursor, guard), Err(lamynus_core::Error::Stale(_))));
    let (cursor, candidates) = input(&same_ids, 1.2);
    let guard = same_ids.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    scheduler.submit(&same_ids, candidates, camera.clone(), viewport, cursor, guard).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let receipt = loop {
        if let Some(result) = scheduler.poll(&same_ids) { break result.unwrap(); }
        assert!(scheduler.is_busy() && std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    assert!(receipt.accept(&same_ids, &camera, viewport, cursor).unwrap().is_some());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    assert_eq!(same_ids.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);

    for x in [1., 1.1] {
        let (cursor, candidates) = input(&controller, x);
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates, camera.clone(), viewport, cursor, guard).unwrap();
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let result = loop {
        if let Some(result) = scheduler.poll(&same_ids) { break result; }
        assert!(scheduler.is_busy() && std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    assert!(matches!(result, Err(lamynus_core::Error::Stale(_))), "pending work must not migrate to a replacement snapshot");
    assert!(!scheduler.is_busy());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);

    for x in [1., 1.1] {
        let (cursor, candidates) = input(&controller, x);
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates, camera.clone(), viewport, cursor, guard).unwrap();
    }
    controller.select_objects(&[id]).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let error = loop {
        if let Some(result) = scheduler.poll(&controller) { break result.err().expect("pending request must be stale"); }
        assert!(scheduler.is_busy() && std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    assert!(matches!(error, lamynus_core::Error::Stale(_)));
    assert!(!scheduler.is_busy());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    for x in [1., 1.1] {
        let (cursor, candidates) = input(&controller, x);
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates, camera.clone(), viewport, cursor, guard).unwrap();
    }
    scheduler.cancel();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while scheduler.is_busy() {
        assert!(scheduler.poll(&controller).is_none(), "cancelled work must not be published");
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);

    let (cursor, candidates) = input(&controller, 1.2);
    let mut receipt = None;
    for _ in 0..100 {
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        scheduler.submit(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
        assert!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel) <= 1024 * 1024,
            "identical input must not create a second retained request");
        std::thread::sleep(std::time::Duration::from_millis(2));
        if let Some(result) = scheduler.poll(&controller) { receipt = Some(result.unwrap()); break; }
    }
    let hit = receipt.expect("unchanged repeated input must not starve the worker")
        .accept(&controller, &camera, viewport, cursor).unwrap().unwrap();
    assert!((hit.world[0] - 1.2).abs() < 1e-6);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
}

#[test]
fn surface_worker_and_stl_export_use_the_same_immutable_source() {
    use lamynus_core::budget::memory::MemoryClass;
    use lamynus_app::session::{StlExportProfile, SurfaceSnapJob};
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.2, &limits).unwrap();
    let original_source = sphere.source().to_owned();
    let document = Document::with_template_tolerance("surface and STL concurrency");
    let (mut controller, id) = controller_with_brep_fixture(document, "sphere", sphere, limits);
    controller.select_objects(&[id]).unwrap();
    let capture = controller.capture_stl_selected().unwrap();
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = camera.project([2., 1., 20_f64.sqrt()], viewport).unwrap().unwrap().screen;
    let candidate = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap()
        .into_iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)).unwrap();
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 8 * 1024 * 1024, None).unwrap();
    let document_owners = std::sync::Arc::strong_count(&controller.scene().unwrap().document);
    let mut snap = SurfaceSnapJob::start(&controller, vec![candidate; 256], camera.clone(), viewport, cursor, guard).unwrap();
    assert!(snap.try_result().is_none(), "fixture must begin while the snap worker is active");
    assert_eq!(std::sync::Arc::strong_count(&controller.scene().unwrap().document), document_owners,
        "source-only B-rep worker must not retain another document/display owner");
    let target = std::env::temp_dir().join(format!("lamynus-surface-export-{id:?}.stl"));
    let result = capture.export_with_profile(&target, StlExportProfile { linear_tolerance_mm: 0.01, angular_tolerance_rad: 0.3 }).unwrap();
    let completed_at_export_return = snap.try_result();
    println!("surface result available at STL return: {}", completed_at_export_return.is_some());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let receipt = if let Some(result) = completed_at_export_return { result.unwrap() } else {
        loop {
            if let Some(result) = snap.try_result() { break result.unwrap(); }
            assert!(std::time::Instant::now() < deadline, "Surface worker timed out");
            std::thread::yield_now();
        }
    };
    let hit = receipt.accept(&controller, &camera, viewport, cursor).unwrap().unwrap();
    assert!((hit.world[2] - 20_f64.sqrt()).abs() < 1e-6);
    let bytes = std::fs::read(&target).unwrap();
    std::fs::remove_file(&target).unwrap();
    let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + count * 50);
    assert_eq!(count, result.triangles);
    assert!(count > 100);
    for triangle in bytes[84..].chunks_exact(50) {
        for vertex in triangle[12..48].chunks_exact(12) {
            let coordinates: Vec<_> = vertex.chunks_exact(4).map(|word| f32::from_le_bytes(word.try_into().unwrap()) as f64).collect();
            let radius = coordinates.iter().map(|v| v*v).sum::<f64>().sqrt();
            assert!((radius - 5.).abs() < 1e-4, "encoded vertex departs from source sphere: {radius}");
        }
    }
    let Geometry::Brep(current) = &controller.document().entities[&id].geometry else { panic!("source changed type") };
    assert_eq!(current.source(), original_source);
    assert!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel) > 0);
    drop(snap);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
}

#[test]
fn surface_worker_receipt_rejects_stale_cursor_camera_and_document() {
    use lamynus_core::budget::memory::MemoryClass;
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.2, &limits).unwrap();
    let document = Document::with_template_tolerance("surface worker");
    let (mut controller, id) = controller_with_brep_fixture(document, "sphere", sphere.clone(), limits);
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = camera.project([2., 1., 20_f64.sqrt()], viewport).unwrap().unwrap().screen;
    let candidates: Vec<_> = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap()
        .into_iter().filter(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface).collect();
    assert_eq!(candidates.len(), 1);
    let old_floor = 2 * std::mem::size_of::<lamynus_scene::osnap::SnapCandidate>() as u64;
    for extra_path in [false, true] {
        let mut oversized = candidates.clone();
        if extra_path { oversized[0].surface_source.as_mut().unwrap().path.reserve_exact(4096); }
        else { oversized.reserve_exact(4096); }
        let insufficient = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, old_floor, None).unwrap();
        assert!(matches!(lamynus_app::session::SurfaceSnapJob::start(&controller, oversized, camera.clone(), viewport, cursor, insufficient), Err(lamynus_core::Error::Budget(_))),
            "reservation must include retained {} capacity", if extra_path { "instance path" } else { "candidate vector" });
        assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    }
    let account = controller.coordinator().external_memory_account();
    let held_slot = account.try_acquire_surface_snap().unwrap();
    let blocked_guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    assert!(lamynus_app::session::SurfaceSnapJob::start(&controller, candidates.clone(), camera.clone(), viewport, cursor, blocked_guard).is_err());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0, "rejected worker must release its reservation");
    drop(held_slot);
    let get_receipt = |controller: &lamynus_app::session::Controller| {
        let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        let mut job = lamynus_app::session::SurfaceSnapJob::start(controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(result) = job.try_result() { break result.unwrap(); }
            assert!(std::time::Instant::now() < deadline, "surface worker timed out");
            std::thread::yield_now();
        }
    };
    let receipt = get_receipt(&controller);
    let retained = controller.coordinator().external_reserved_bytes(MemoryClass::Kernel);
    assert!(retained > 0 && retained < 1024 * 1024, "receipt must keep its own charge but release worker scratch");
    let hit = receipt.accept(&controller, &camera, viewport, cursor).unwrap().unwrap();
    assert!((hit.world[2] - 20_f64.sqrt()).abs() < 1e-6);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    assert!(get_receipt(&controller).accept(&controller, &camera, viewport, [cursor[0] + 1., cursor[1]]).is_err());
    let changed_camera = Camera::orthographic([1., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    assert!(get_receipt(&controller).accept(&controller, &changed_camera, viewport, cursor).is_err());
    let another = lamynus_app::session::Controller::new(Document::with_template_tolerance("another document"), limits).unwrap();
    assert!(get_receipt(&controller).accept(&another, &camera, viewport, cursor).is_err());
    let same_ids = controller_with_brep_displays(controller.document().clone(), vec![(id, sphere)], limits);
    assert!(get_receipt(&controller).accept(&same_ids, &camera, viewport, cursor).is_err(),
        "a replacement document allocation with identical IDs and revisions must reject an old receipt");
    let wrong_guard = another.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    assert!(lamynus_app::session::SurfaceSnapJob::start(&controller, candidates.clone(), camera.clone(), viewport, cursor, wrong_guard).is_err());
    let small_guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1, None).unwrap();
    assert!(lamynus_app::session::SurfaceSnapJob::start(&controller, candidates.clone(), camera.clone(), viewport, cursor, small_guard).is_err());
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let mut job = lamynus_app::session::SurfaceSnapJob::start(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let receipt = loop {
        if let Some(result) = job.try_result() { break result.unwrap(); }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    job.cancel();
    assert!(matches!(receipt.accept(&controller, &camera, viewport, cursor), Err(lamynus_core::Error::Canceled)));
    drop(job);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let mut cancelled = lamynus_app::session::SurfaceSnapJob::start(&controller, candidates.clone(), camera.clone(), viewport, cursor, guard).unwrap();
    cancelled.cancel();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        if let Some(result) = cancelled.try_result() {
            match result {
                Err(lamynus_core::Error::Canceled) => {},
                Ok(receipt) => assert!(matches!(receipt.accept(&controller, &camera, viewport, cursor), Err(lamynus_core::Error::Canceled))),
                Err(error) => panic!("unexpected cancellation result: {error}"),
            }
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    drop(cancelled);
    assert_eq!(controller.coordinator().external_reserved_bytes(MemoryClass::Kernel), 0);
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let dropped = lamynus_app::session::SurfaceSnapJob::start(&controller, vec![candidates[0].clone(); 20], camera.clone(), viewport, cursor, guard).unwrap();
    drop(dropped);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while controller.coordinator().external_reserved_bytes(MemoryClass::Kernel) != 0 {
        assert!(std::time::Instant::now() < deadline, "dropped worker must eventually release its reservation");
        std::thread::yield_now();
    }
    let stale_selection = get_receipt(&controller);
    controller.select_objects(&[id]).unwrap();
    assert!(stale_selection.accept(&controller, &camera, viewport, cursor).is_err());
    let stale_preview = get_receipt(&controller);
    controller.preview_gumball(Transform::translation([1., 0., 0.])).unwrap();
    assert!(stale_preview.accept(&controller, &camera, viewport, cursor).is_err());
    controller.clear_gumball_preview();
    let guard = controller.coordinator().reserve_external_memory(MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let mut running = lamynus_app::session::SurfaceSnapJob::start(&controller, vec![candidates[0].clone(); 20], camera.clone(), viewport, cursor, guard).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let stale = loop {
        if let Some(result) = running.try_result() { break result.unwrap(); }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    assert!(stale.accept(&controller, &camera, viewport, cursor).is_err());
}

#[test]
fn brep_face_ray_frame_returns_oriented_source_face_and_rejects_bad_witness() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.5, &limits).unwrap();
    let face = sphere.topology().faces[0];
    let ray = ([1., 0.5, 20.], [0., 0., -1.]);
    let frame = lamynus_kernel::measurement::try_brep_face_ray_frame(
        &sphere, face, Transform::identity(), ray.0, ray.1, 0.001, None, &limits,
    ).unwrap().unwrap();
    let z = (25_f64 - 1. - 0.25).sqrt();
    assert!((frame.point[2] - z).abs() < 1e-7);
    for i in 0..3 { assert!((frame.normal[i] - frame.point[i] / 5.).abs() < 1e-7); }
    let dot: f64 = frame.normal.iter().zip(frame.u_tangent).map(|(a,b)| a*b).sum();
    assert!(dot.abs() < 1e-10);
    assert!(lamynus_kernel::measurement::try_brep_face_ray_frame(
        &sphere, face, Transform::identity(), ray.0, [0.,0.,1.], 0.001, None, &limits,
    ).unwrap().is_none());
    let bad = ([[100.,100.,100.], [101.,100.,100.], [100.,101.,100.]], 0.1);
    assert!(lamynus_kernel::measurement::try_brep_face_ray_frame(
        &sphere, face, Transform::identity(), ray.0, ray.1, 0.001, Some(bad), &limits,
    ).is_err());
}

#[test]
fn brep_face_ray_frame_keeps_source_uv_under_affine_placement() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.5, &limits).unwrap();
    let face = sphere.topology().faces[0];
    let origin = [1., 0.5, 20.];
    let direction = [0., 0., -1.];
    let reference = lamynus_kernel::measurement::try_brep_face_ray_frame(
        &sphere, face, Transform::identity(), origin, direction, 0.001, None, &limits,
    ).unwrap().unwrap();
    for placement in [
        Transform([[2., 0.5, 0., 4.], [0., 1.5, 0.2, -3.], [0., 0., 0.75, 2.], [0., 0., 0., 1.]]),
        Transform([[-1., 0., 0., 2.], [0., 1., 0., 3.], [0., 0., 1., 4.], [0., 0., 0., 1.]]),
    ] {
        let world_origin = placement.point(origin).unwrap();
        let world_direction = std::array::from_fn(|i| (0..3).map(|j| placement.0[i][j] * direction[j]).sum());
        let actual = lamynus_kernel::measurement::try_brep_face_ray_frame(
            &sphere, face, placement, world_origin, world_direction, 0.001, None, &limits,
        ).unwrap().unwrap();
        assert!((actual.uv[0] - reference.uv[0]).abs() < 1e-10);
        assert!((actual.uv[1] - reference.uv[1]).abs() < 1e-10);
        let expected = placement.point(reference.point).unwrap();
        for i in 0..3 { assert!((actual.point[i] - expected[i]).abs() < 1e-8); }
        let inverse = lamynus_core::top11::inverse_affine(placement).unwrap();
        let expected_normal: [f64; 3] = std::array::from_fn(|i| (0..3).map(|j| inverse.0[j][i] * reference.normal[j]).sum());
        let length = expected_normal.iter().map(|v| v*v).sum::<f64>().sqrt();
        for i in 0..3 { assert!((actual.normal[i] - expected_normal[i]/length).abs() < 1e-8); }
    }
}

#[test]
fn brep_face_ray_frame_distinguishes_box_faces() {
    let limits = Limits::default();
    let body = lamynus_kernel::creation::primitive(
        lamynus_kernel::creation::Primitive::Box { x_mm: 10., y_mm: 10., z_mm: 10. }, 0.1, &limits,
    ).unwrap();
    let mut frames = Vec::new();
    for &face in &body.topology().faces {
        if let Some(frame) = lamynus_kernel::measurement::try_brep_face_ray_frame(
            &body, face, Transform::identity(), [5., 5., 20.], [0., 0., -1.], 0.001, None, &limits,
        ).unwrap() { frames.push(frame); }
    }
    frames.sort_by(|a, b| a.point[2].total_cmp(&b.point[2]));
    assert_eq!(frames.len(), 2);
    assert!((frames[0].point[2] - 0.).abs() < 1e-8);
    assert!((frames[1].point[2] - 10.).abs() < 1e-8);
    assert!(frames[0].normal[2] < -0.999999 && frames[1].normal[2] > 0.999999);
}

#[test]
fn cut_sampled_bezel_with_analytic_finger_cylinder() {
    use lamynus_core::{gem::GemSpec, settings::{bezel::{self, BezelParams}, head::GemGirdle}};
    use lamynus_kernel::{brep, gem::cut_setting_with_finger_cylinder};
    let limits = Limits::default();
    let spec = GemSpec::round(4., 2.6).unwrap();
    let girdle = GemGirdle::from_spec(&spec, &Transform::identity()).unwrap();
    let mesh = bezel::build(&girdle, &BezelParams { boolean: false, ..Default::default() }).unwrap().mesh;
    let source = brep::from_mesh(&mesh, 0.05, &limits).unwrap();
    let result = cut_setting_with_finger_cylinder(&mesh, Transform::translation([0.,0.,8.5]), 8., 0.05, &limits).unwrap();
    let initial_volume = brep::source_volume(&source, &limits).unwrap();
    let remaining_volume = brep::source_volume(&result, &limits).unwrap();
    assert!(remaining_volume > 0. && remaining_volume < initial_volume);
}

#[test]
fn finger_cylinder_retry_does_not_publish_a_remote_cutter() {
    use lamynus_core::{gem::GemSpec, settings::{bezel::{self, BezelParams}, head::GemGirdle}};
    use lamynus_kernel::gem::cut_setting_with_finger_cylinder;
    let limits = Limits::default();
    let spec = GemSpec::round(4., 2.6).unwrap();
    let girdle = GemGirdle::from_spec(&spec, &Transform::identity()).unwrap();
    let mesh = bezel::build(&girdle, &BezelParams { boolean: false, ..Default::default() }).unwrap().mesh;
    let before = mesh.clone();
    let result = cut_setting_with_finger_cylinder(&mesh, Transform::translation([0., 110., 8.5]), 8., 0.05, &limits);
    assert!(result.is_err(), "a distant 200 mm finger cylinder is not a usable bezel");
    assert_eq!(mesh, before);
}

#[test]
fn brep_face_ray_frame_respects_curved_trim_hole() {
    use lamynus_core::{geometry::NurbsSurface, rhino_semantics::TrimmedSurface, surface_kernel};
    let limits = Limits::default();
    let surface = NurbsSurface {
        degree: [2, 2], size: [3, 3],
        poles: (0..3).flat_map(|u| (0..3).map(move |v| [4. * u as f64 - 4., 4. * v as f64 - 4., if u == 1 && v == 1 { 2. } else { 0. }])).collect(),
        weights: vec![1.; 9], knots: [vec![0.,0.,0.,1.,1.,1.], vec![0.,0.,0.,1.,1.,1.]],
        domain: [[0.,1.], [0.,1.]], periodic: [false,false], reversed: false,
    };
    let trim = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![vec![[0.4,0.4], [0.4,0.6], [0.6,0.6], [0.6,0.4]]], reversed: false };
    let source = lamynus_kernel::measurement::trimmed_surface_to_face_source_admitted(&trim, &limits, |_, _| Ok(())).unwrap();
    let face = lamynus_kernel::brep::read_brep(&source, 0.05, &limits).unwrap();
    let id = face.topology().faces[0];
    let point = surface_kernel::evaluate(&surface, 0.25, 0.3, &limits).unwrap();
    let normal = surface_kernel::normal(&surface, 0.25, 0.3, &limits).unwrap();
    let hit = lamynus_kernel::measurement::try_brep_face_ray_frame(&face, id, Transform::identity(),
        [point[0], point[1], point[2] + 10.], [0.,0.,-1.], 1e-5, None, &limits).unwrap().unwrap();
    assert!((hit.uv[0]-0.25).abs() < 1e-7 && (hit.uv[1]-0.3).abs() < 1e-7);
    for i in 0..3 { assert!((hit.point[i]-point[i]).abs() < 1e-7 && (hit.normal[i]-normal[i]).abs() < 1e-7); }
    let restored = lamynus_kernel::measurement::try_brep_face_uv_frame(&face, id, Transform::identity(),
        hit.uv, 1e-5, &limits).unwrap().unwrap();
    for i in 0..3 { assert!((restored.point[i]-hit.point[i]).abs() < 1e-8 && (restored.normal[i]-hit.normal[i]).abs() < 1e-8); }
    assert!(lamynus_kernel::measurement::try_brep_face_uv_frame(&face, id, Transform::identity(),
        [0.5,0.5], 1e-5, &limits).unwrap().is_none());
    let grid = lamynus_kernel::measurement::brep_face_uv_grid(&face, id, Transform::identity(), 3, [0.5, 0.5], &limits).unwrap();
    assert_eq!(grid.len(), 8);
    assert!(grid.iter().all(|frame| (frame.uv[0] - 0.5).abs() > 1e-8 || (frame.uv[1] - 0.5).abs() > 1e-8));
    for frame in &grid {
        let expected = surface_kernel::evaluate(&surface, frame.uv[0], frame.uv[1], &limits).unwrap();
        for i in 0..3 { assert!((frame.point[i] - expected[i]).abs() < 1e-7); }
    }
    assert!(lamynus_kernel::measurement::brep_face_uv_grid(&face, id, Transform::identity(), 1, [0.5, 0.5], &limits).unwrap().is_empty());
    assert!(lamynus_kernel::measurement::try_brep_face_uv_frame(&face, id, Transform::identity(),
        [1.5,0.5], 1e-5, &limits).unwrap().is_none());
    assert!(lamynus_kernel::measurement::try_brep_face_uv_frame(&face, uuid::Uuid::nil(), Transform::identity(),
        hit.uv, 1e-5, &limits).is_err());
    let placement = Transform([[-1.,0.2,0.,2.], [0.,2.,0.,-1.], [0.,0.,0.5,3.], [0.,0.,0.,1.]]);
    let placed = lamynus_kernel::measurement::try_brep_face_uv_frame(&face, id, placement, hit.uv, 1e-5, &limits).unwrap().unwrap();
    let expected = placement.point(hit.point).unwrap();
    for i in 0..3 { assert!((placed.point[i] - expected[i]).abs() < 1e-8); }
    let hole = surface_kernel::evaluate(&surface, 0.5, 0.5, &limits).unwrap();
    assert!(lamynus_kernel::measurement::try_brep_face_ray_frame(&face, id, Transform::identity(),
        [hole[0], hole[1], hole[2]+10.], [0.,0.,-1.], 1e-5, None, &limits).unwrap().is_none());
    let (mut controller, source_id) = controller_with_brep_fixture(Document::with_template_tolerance("trimmed gem face"), "trim", face, limits);
    let camera = Camera::orthographic([point[0], point[1], 20.], [point[0], point[1], 0.], [0.,1.,0.], 10.).unwrap();
    let viewport = Viewport { origin: [0.,0.], size: [600.,600.] };
    let screen = camera.project(point, viewport).unwrap().unwrap().screen;
    let ray = camera.visible_ray(screen, viewport).unwrap();
    let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let picked = candidates.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(source_id)).unwrap();
    let source = picked.surface_source.as_ref().unwrap();
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_brep_face(source_id, source.face.unwrap(), source.face_witness.unwrap(), ray).unwrap();
    controller.submit("VerticalOffset=0.4").unwrap();
    controller.submit("Flip=On").unwrap();
    controller.submit("Grid=3").unwrap();
    let preview: Vec<_> = controller.gem_placement_session().unwrap().preview_stations().cloned().collect();
    assert_eq!(preview.len(), 8);
    for station in &preview {
        let uv = station.uv.unwrap();
        let surface_point = surface_kernel::evaluate(&surface, uv[0], uv[1], &limits).unwrap();
        let normal = surface_kernel::normal(&surface, uv[0], uv[1], &limits).unwrap();
        for axis in 0..3 {
            assert!((station.axis[axis] + normal[axis]).abs() < 1e-7);
            assert!((station.point[axis] - surface_point[axis] - 0.4 * normal[axis]).abs() < 1e-7);
        }
    }
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 9);
    for station in &preview {
        assert!(controller.document().entities.values().filter(|entity| entity.id != source_id).any(|entity| {
            let point = entity.placement.point([0.; 3]).unwrap();
            point.iter().zip(station.point).all(|(a, b)| (*a - b).abs() < 1e-7)
        }));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_brep_face(source_id, source.face.unwrap(), source.face_witness.unwrap(), ray).unwrap();
    controller.submit("Grid=3").unwrap();
    controller.select_objects(&[source_id]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    let changed = controller.document().clone();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document(), &changed);
    assert!(controller.gem_placement_cancel());
    controller.undo().unwrap();
    controller.select_objects(&[]).unwrap();
    controller.submit("_gvOrientGems").unwrap();
    controller.gem_placement_pick_brep_face(source_id, source.face.unwrap(), source.face_witness.unwrap(), ray).unwrap();
    assert!(controller.gem_surface_click(lamynus_scene::camera::Ray { origin: [hole[0],hole[1],hole[2]+10.], direction: [0.,0.,-1.] }, None).is_err());
    controller.submit("Snap=On").unwrap();
    assert!(controller.gem_surface_click(ray, Some(hole)).is_err());
    let snapped = surface_kernel::evaluate(&surface, 0.7, 0.3, &limits).unwrap();
    controller.gem_surface_click(ray, Some(snapped)).unwrap();
    let snapped_station = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    for i in 0..3 { assert!((snapped_station.point[i] - snapped[i]).abs() < 1e-6); }
    controller.submit("Undo").unwrap();
    controller.submit("Snap=Off").unwrap();
    controller.gem_surface_click(ray, None).unwrap();
    let preview = controller.gem_placement_session().unwrap().preview_stations().next().unwrap();
    for i in 0..3 { assert!((preview.point[i]-point[i]).abs() < 1e-6 && (preview.axis[i]-normal[i]).abs() < 1e-6); }
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn face_refinement_chooses_the_first_forward_sphere_intersection() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.5, &limits).unwrap();
    assert_eq!(sphere.display().faces.len(), 1);
    let z = (25_f64 - 1. - 0.25).sqrt();
    let hit = lamynus_kernel::measurement::brep_face_ray_hit(
        &sphere, sphere.display().faces[0], Transform::identity(),
        [1., 0.5, 20.], [0., 0., -1.], [1., 0.5, -z], 0.001, &limits,
    ).unwrap();
    assert!((hit[2] - z).abs() < 1e-7, "the back-side display reference must not select the rear hit: {hit:?}");
    let inside = lamynus_kernel::measurement::brep_face_ray_hit(
        &sphere, sphere.display().faces[0], Transform::identity(),
        [1., 0.5, 0.], [0., 0., 1.], [1., 0.5, -z], 0.001, &limits,
    ).unwrap();
    assert!((inside[2] - z).abs() < 1e-7, "an inside-origin ray must use its forward exit");
    assert!(lamynus_kernel::measurement::brep_face_ray_hit(
        &sphere, sphere.display().faces[0], Transform::identity(),
        [1., 0.5, 20.], [0., 0., 1.], [1., 0.5, z], 0.001, &limits,
    ).is_err(), "a backwards-facing ray must not select behind its origin");
}

#[test]
fn a_single_box_exposes_each_intersected_face_for_canonical_depth_comparison() {
    let limits = Limits::default();
    let brep = lamynus_kernel::creation::primitive(
        lamynus_kernel::creation::Primitive::Box { x_mm: 10., y_mm: 10., z_mm: 10. }, 0.1, &limits,
    ).unwrap();
    let display = brep.display().clone();
    let document = Document::with_template_tolerance("box face candidates");
    let (controller, id) = controller_with_brep_fixture(document, "box", brep, limits);
    let camera = Camera::orthographic([5., 5., 30.], [5., 5., 0.], [0., 1., 0.], 15.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = camera.project([4., 4., 10.], viewport).unwrap().unwrap().screen;
    let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
    let surfaces: Vec<_> = candidates.iter().filter(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)).collect();
    assert_eq!(surfaces.len(), 2, "both the front and back face must reach canonical refinement");
    assert_ne!(surfaces[0].surface_source.as_ref().unwrap().face, surfaces[1].surface_source.as_ref().unwrap().face);
    let single: Vec<_> = surfaces.iter().map(|candidate| controller.refine_surface_snap(candidate, &camera, viewport).unwrap().world).collect();
    let Geometry::Brep(brep) = &controller.document().entities[&id].geometry else { panic!("B-rep expected") };
    let face_ids: Vec<_> = surfaces.iter().map(|candidate| candidate.surface_source.as_ref().unwrap().face.unwrap()).collect();
    let ray = camera.visible_ray(cursor, viewport).unwrap();
    let batch = lamynus_kernel::measurement::brep_face_ray_hits(brep, &face_ids, Transform::identity(), ray.origin, ray.direction, 0.001, &limits).unwrap();
    for (candidate, expected) in surfaces.iter().zip(&single) {
        let selection = candidate.surface_source.as_ref().unwrap();
        let frame = lamynus_kernel::measurement::try_brep_face_ray_frame(brep, selection.face.unwrap(),
            Transform::identity(), ray.origin, ray.direction, 0.001, selection.face_witness, &limits).unwrap().unwrap();
        assert!(frame.point.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-7));
    }
    let fixed = lamynus_kernel::measurement::brep_face_ray_hits_fixed(brep, &face_ids, Transform::identity(), ray.origin, ray.direction, 0.001, &limits).unwrap();
    assert_eq!(fixed.as_slice(), batch.as_slice());
    for (a, b) in batch.iter().zip(&single) {
        assert!(a.iter().zip(b).all(|(x, y)| (x-y).abs() < 1e-7));
    }
    let mut invalid = face_ids.clone(); invalid.push(uuid::Uuid::nil());
    assert!(lamynus_kernel::measurement::brep_face_ray_hits(brep, &invalid, Transform::identity(), ray.origin, ray.direction, 0.001, &limits).is_err());
    assert!(lamynus_kernel::measurement::brep_face_ray_hits(brep, &[], Transform::identity(), ray.origin, ray.direction, 0.001, &limits).is_err());
    assert!(lamynus_kernel::measurement::brep_face_ray_hits(brep, &[face_ids[0]; 9], Transform::identity(), ray.origin, ray.direction, 0.001, &limits).is_err());
    let guard = controller.coordinator().reserve_external_memory(lamynus_core::budget::memory::MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let mut job = lamynus_app::session::SurfaceSnapJob::start(&controller, surfaces.iter().map(|candidate| (*candidate).clone()).collect(), camera.clone(), viewport, cursor, guard).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let receipt = loop {
        if let Some(result) = job.try_result() { break result.unwrap(); }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    let front = receipt.accept(&controller, &camera, viewport, cursor).unwrap().unwrap();
    assert!((front.world[2] - 10.).abs() < 1e-7);
    let missed_face = brep.topology().faces.iter().copied().find(|face| {
        lamynus_kernel::measurement::try_brep_face_ray_hit(brep, *face, Transform::identity(), ray.origin,
            ray.direction, surfaces[0].world, 0.001, &limits).unwrap().is_none()
    }).expect("a box side misses the vertical ray");
    let mut missed = surfaces[0].clone();
    missed.surface_source.as_mut().unwrap().face = Some(missed_face);
    let guard = controller.coordinator().reserve_external_memory(lamynus_core::budget::memory::MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    assert!(lamynus_app::session::SurfaceSnapJob::start(&controller, vec![surfaces[0].clone(), missed.clone()], camera.clone(), viewport, cursor, guard).is_err(),
        "a face ID changed without a matching display witness must be rejected");
    // Bind the missed face to its real display triangle. This synthetic broad-phase
    // false positive exercises a valid face whose exact ray misses, not a forged ID.
    let face_index = brep.topology().faces.iter().position(|face| *face == missed_face).unwrap();
    let (triangle_index, triangle) = display.triangles.iter().enumerate()
        .find(|(_, triangle)| triangle[3] as usize == face_index).unwrap();
    let source = missed.surface_source.as_mut().unwrap();
    source.face_witness = Some((std::array::from_fn(|i| display.points[triangle[i] as usize]), display.deflection_mm));
    source.face_witness_triangle = Some(triangle_index);
    let guard = controller.coordinator().reserve_external_memory(lamynus_core::budget::memory::MemoryClass::Kernel, 1024 * 1024, None).unwrap();
    let mut partial = lamynus_app::session::SurfaceSnapJob::start(&controller, vec![surfaces[0].clone(), missed], camera.clone(), viewport, cursor, guard).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let partial_receipt = loop {
        if let Some(result) = partial.try_result() { break result.unwrap(); }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    assert_eq!(partial_receipt.accept(&controller, &camera, viewport, cursor).unwrap().unwrap(), front,
        "a valid face missed by the exact ray must not discard another valid face");
    let mut z: Vec<_> = single.iter().map(|point| point[2]).collect();
    z.sort_by(f64::total_cmp);
    assert!((z[0] - 0.).abs() < 1e-7 && (z[1] - 10.).abs() < 1e-7);
}

#[test]
fn overlapping_surface_candidates_prefer_the_visible_front_sphere() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(3., 0.1, &limits).unwrap();
    let source = sphere.clone().into_canonical_and_representation().0;
    let first = Entity::new("first", Geometry::Brep(source.clone()), None);
    let second = Entity::new("second", Geometry::Brep(source), None);
    let (mut back, mut front) = if first.id < second.id { (first, second) } else { (second, first) };
    back.placement = Transform::translation([0., 0., -5.]);
    front.placement = Transform::translation([0., 0., 5.]);
    let front_id = front.id;
    let mut document = Document::with_template_tolerance("overlapping surface picking");
    let back_id = back.id;
    document.entities.insert(back_id, back);
    document.entities.insert(front.id, front);
    let controller = controller_with_brep_displays(document, vec![(back_id, sphere.clone()), (front_id, sphere)], limits);
    let viewport = Viewport { origin: [0., 0.], size: [640., 640.] };
    let expected = [1., 0.5, 5. + (9_f64 - 1. - 0.25).sqrt()];
    for camera in [
        Camera::orthographic([0., 0., 30.], [0., 0., 0.], [0., 1., 0.], 16.).unwrap(),
        Camera::perspective([0., 0., 30.], [0., 0., 0.], [0., 1., 0.], 0.8).unwrap(),
    ] {
        let cursor = camera.project(expected, viewport).unwrap().unwrap().screen;
        let snaps = lamynus_scene::osnap::candidates(
            controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None,
        ).unwrap();
        let surfaces: Vec<_> = snaps.iter().filter(|snap| snap.kind == lamynus_scene::osnap::SnapKind::Surface).collect();
        assert_eq!(surfaces.len(), 2);
        assert_eq!(surfaces[0].root, Some(front_id), "visible sphere must win regardless of ID");
        let refined = controller.refine_surface_snap(surfaces[0], &camera, viewport).unwrap();
        let error = refined.world.iter().zip(expected).map(|(a,b)| (a-b).powi(2)).sum::<f64>().sqrt();
        assert!(error < 1e-6, "wrong surface point: {error}");
        let guard = controller.coordinator().reserve_external_memory(lamynus_core::budget::memory::MemoryClass::Kernel, 1024 * 1024, None).unwrap();
        let mut worker = lamynus_app::session::SurfaceSnapJob::start(&controller, surfaces.iter().map(|candidate| (*candidate).clone()).collect(), camera.clone(), viewport, cursor, guard).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let receipt = loop {
            if let Some(result) = worker.try_result() { break result.unwrap(); }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        };
        let background = receipt.accept(&controller, &camera, viewport, cursor).unwrap().unwrap();
        assert_eq!(background, refined, "worker and direct refinement must produce the same candidate");
    }
}

#[test]
fn perspective_surface_snap_matches_sphere_and_rejects_outdated_context() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.5, &limits).unwrap();
    let document = Document::with_template_tolerance("perspective sphere picking");
    let (mut controller, id) = controller_with_brep_fixture(document, "sphere", sphere, limits);
    let camera = Camera::perspective([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 0.8).unwrap();
    let viewport = Viewport { origin: [12., 18.], size: [640., 480.] };
    let expected = [2., 1., 20_f64.sqrt()];
    let screen = camera.project(expected, viewport).unwrap().unwrap().screen;
    let snaps = lamynus_scene::osnap::candidates(
        controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None,
    ).unwrap();
    let candidate = snaps.iter().find(|snap| {
        snap.kind == lamynus_scene::osnap::SnapKind::Surface && snap.root == Some(id)
    }).expect("perspective surface candidate");
    let refined = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
    let distance = refined.world.iter().zip(expected)
        .map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
    assert!(distance < 1e-6, "analytic sphere mismatch: {distance}");
    let other_camera = Camera::perspective([1., 0., 20.], [0., 0., 0.], [0., 1., 0.], 0.8).unwrap();
    assert!(controller.refine_surface_snap(candidate, &other_camera, viewport).is_err());
    controller.select_objects(&[id]).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(controller.refine_surface_snap(candidate, &camera, viewport).is_err());
}

#[test]
fn perspective_surface_snap_refines_shared_triangle_edge_after_preview() {
    let limits = Limits::default();
    let surface = lamynus_core::surface_kernel::plane([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 2., 2., &limits).unwrap();
    let mut document = Document::with_template_tolerance("triangle seam snap");
    let mut entity = Entity::new("plane", Geometry::Surface(surface), None);
    entity.placement = Transform::translation([-25., -15., 0.]).compose(Transform::scale([1.5, 0.75, 1.]).unwrap()).unwrap();
    let id = entity.id;
    document.entities.insert(id, entity);
    let mut controller = lamynus_app::session::Controller::new(document, limits).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.preview_gumball(Transform::translation([0., 20., 0.])).unwrap();
    let camera = Camera::perspective([0., 0., 80.], [0., 0., 0.], [0., 1., 0.], 0.9).unwrap();
    let viewport = Viewport { origin: [10., 20.], size: [800., 600.] };
    let expected = [-23.5, 5.75, 0.];
    let screen = camera.project(expected, viewport).unwrap().unwrap().screen;
    let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, Default::default(), None).unwrap();
    let candidate = candidates.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)).expect("shared triangle edge candidate");
    let hit = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
    assert!(hit.world.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-7), "{:?}", hit.world);
    controller.clear_gumball_preview();
    assert!(controller.refine_surface_snap(candidate, &camera, viewport).is_err());
}

#[test]
fn surface_candidate_index_tracks_preview_and_cancellation() {
    let limits = Limits::default();
    let document = Document::with_template_tolerance("surface preview index");
    let (mut controller, id) = controller_with_brep_fixture(document, "sphere", lamynus_kernel::brep::sphere_brep(3., 0.1, &limits).unwrap(), limits);
    controller.select_objects(&[id]).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let find = |controller: &lamynus_app::session::Controller, x: f64| {
        let camera = Camera::orthographic([x, 0., 100.], [x, 0., 0.], [0., 1., 0.], 20.).unwrap();
        let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, [300., 300.], Default::default(), None).unwrap();
        let candidate = candidates.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)).expect("surface candidate");
        let point = controller.refine_surface_snap(candidate, &camera, viewport).unwrap().world;
        assert!((point[0] - x).abs() < 1e-7 && (point[2] - 3.).abs() < 1e-7, "{point:?}");
    };
    find(&controller, 0.);
    controller.preview_gumball(Transform::translation([1000., 0., 0.])).unwrap();
    find(&controller, 1000.);
    controller.clear_gumball_preview();
    find(&controller, 0.);
}

#[test]
fn surface_snap_uses_first_hit_inside_the_camera_clip_slab() {
    let limits = Limits::default();
    let surface = lamynus_core::surface_kernel::cylinder(
        [0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 2., 10., &limits,
    ).unwrap();
    let sphere = lamynus_kernel::brep::sphere_brep(2., 0.1, &limits).unwrap();
    for is_brep in [false, true] {
    let mut document = Document::with_template_tolerance("clipped surface");
    let geometry = if is_brep { Geometry::Brep(sphere.clone().into_canonical_and_representation().0) } else { Geometry::Surface(surface.clone()) };
    let mut entity = Entity::new("surface", geometry, None);
    if is_brep { entity.placement = Transform::translation([0., 0., 5.]); }
    let id = entity.id;
    document.entities.insert(id, entity);
    let controller = if is_brep { controller_with_brep_displays(document, vec![(id, sphere.clone())], limits) }
        else { lamynus_app::session::Controller::new(document, limits).unwrap() };
    for perspective in [false, true] {
    let mut camera = if perspective {
        Camera::perspective([20., 0., 5.], [0., 0., 5.], [0., 0., 1.], 0.8).unwrap()
    } else { Camera::orthographic([20., 0., 5.], [0., 0., 5.], [0., 0., 1.], 10.).unwrap() };
    camera.near_mm = 20.;
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let screen = [300., 300.];
    let settings = lamynus_scene::osnap::SnapSettings { enabled: lamynus_scene::osnap::SnapKind::Surface.bit(), ..Default::default() };
    let snaps = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, settings, None).unwrap();
    let candidate = snaps.iter().find(|snap| snap.kind == lamynus_scene::osnap::SnapKind::Surface && snap.root == Some(id)).expect("visible rear surface candidate");
    let hit = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
    assert!((hit.world[0] + 2.).abs() < 1e-7, "{:?}", hit.world);
    camera.far_mm = 21.;
    let clipped = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, settings, None).unwrap();
    assert!(!clipped.iter().any(|snap| snap.kind == lamynus_scene::osnap::SnapKind::Surface && snap.root == Some(id)));
    }
    }
}

#[test]
fn off_axis_sphere_snap_respects_camera_clip_planes() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(2., 0.05, &limits).unwrap();
    let document = Document::with_template_tolerance("off-axis clipping");
    let (controller, id) = controller_with_brep_fixture(document, "sphere", sphere, limits);
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    let cursor = [330., 270.];
    for perspective in [false, true] {
        let mut camera = if perspective {
            Camera::perspective([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 0.8).unwrap()
        } else {
            Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 10.).unwrap()
        };
        camera.near_mm = 20.;
        camera.far_mm = 23.;
        let ray = camera.ray(cursor, viewport).unwrap();
        let dot = |a: [f64; 3], b: [f64; 3]| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let b = dot(ray.origin, ray.direction);
        let discriminant = b * b - (dot(ray.origin, ray.origin) - 4.);
        assert!(discriminant > 0.);
        let t = -b + discriminant.sqrt();
        let expected = std::array::from_fn::<_, 3, _>(|i| ray.origin[i] + t * ray.direction[i]);
        let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
        let candidate = candidates.iter().find(|c| c.kind == lamynus_scene::osnap::SnapKind::Surface && c.root == Some(id)).expect("visible back surface");
        let point = controller.refine_surface_snap(candidate, &camera, viewport).unwrap().world;
        assert!(point.iter().zip(expected).all(|(actual, want)| (actual - want).abs() < 1e-6), "{point:?} versus {expected:?}");
        camera.far_mm = 20.5;
        let clipped = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
        assert!(!clipped.iter().any(|c| c.kind == lamynus_scene::osnap::SnapKind::Surface && c.root == Some(id)));
    }
}

#[test]
fn nurbs_cylinder_snap_selects_first_forward_hit_and_rejects_stale_context() {
    let limits = Limits::default();
    let surface = lamynus_core::surface_kernel::cylinder(
        [0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 2., 10., &limits,
    ).unwrap();
    for scale_x in [2., -2.] {
        let mut document = Document::with_template_tolerance("NURBS cylinder snap");
        let mut entity = Entity::new("cylinder", Geometry::Surface(surface.clone()), None);
        entity.placement = Transform::scale([scale_x, 0.5, 1.5]).unwrap();
        let id = entity.id;
        document.entities.insert(id, entity);
        let mut controller = lamynus_app::session::Controller::new(document, limits).unwrap();
        let camera = Camera::perspective([20., 0., 7.5], [0., 0., 7.5], [0., 0., 1.], 0.8).unwrap();
        let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
        let screen = [300., 300.];
        let settings = lamynus_scene::osnap::SnapSettings { enabled: lamynus_scene::osnap::SnapKind::Surface.bit(), ..Default::default() };
        let snaps = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, screen, settings, None).unwrap();
        let candidate = snaps.iter().find(|snap| snap.kind == lamynus_scene::osnap::SnapKind::Surface && snap.root == Some(id)).expect("cylinder candidate");
        let hit = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
        assert!((hit.world[0] - 4.).abs() < 1e-7 && hit.world[1].abs() < 1e-7 && (hit.world[2] - 7.5).abs() < 1e-7, "{:?}", hit.world);
        let other_camera = Camera::perspective([20., 1., 7.5], [0., 0., 7.5], [0., 0., 1.], 0.8).unwrap();
        assert!(controller.refine_surface_snap(candidate, &other_camera, viewport).is_err());
        controller.select_objects(&[id]).unwrap();
        controller.numeric_move([1., 0., 0.]).unwrap();
        assert!(controller.refine_surface_snap(candidate, &camera, viewport).is_err());
    }
}

#[test]
fn indexed_brep_face_ray_resolves_every_transformed_box_face() {
    let limits = Limits::default();
    let brep = lamynus_kernel::brep::box_brep([2., 4., 6.], 0.1, &limits).unwrap();
    for scale_x in [2., -2.] {
        let placement = Transform::scale([scale_x, 0.5, 1.5]).unwrap();
        let mut document = Document::with_template_tolerance("placed box face picking");
        let mut entity = Entity::new("box", Geometry::Brep(brep.clone().into_canonical_and_representation().0), None);
        entity.placement = placement;
        let id = entity.id;
        document.entities.insert(id, entity);
        let controller = controller_with_brep_displays(document, vec![(id, brep.clone())], limits);
        let center = [scale_x, 1., 4.5];
        let viewport = Viewport {
            origin: [0., 0.],
            size: [600., 600.],
        };
        for axis in 0..3 {
            for side in [-1., 1.] {
                let mut eye = center;
                eye[axis] += side * 30.;
                let up = if axis == 2 {
                    [0., 1., 0.]
                } else {
                    [0., 0., 1.]
                };
                let camera = Camera::orthographic(eye, center, up, 15.).unwrap();
                let screen = [300., 300.];
                let hit = controller
                    .scene()
                    .unwrap()
                    .pick_kind(
                        screen,
                        &camera,
                        viewport,
                        1.,
                        PickIntent::Select,
                        PickKind::Face,
                    )
                    .unwrap()
                    .unwrap();
                let Subelement::BrepFace(face) = hit.subset else {
                    panic!("B-rep face expected")
                };
                let ray = camera.ray(screen, viewport).unwrap();
                let point = lamynus_kernel::measurement::brep_face_ray_hit(
                    &brep,
                    face,
                    placement,
                    ray.origin,
                    ray.direction,
                    hit.world_point,
                    1e-7,
                    &limits,
                )
                .unwrap();
                let grouped = lamynus_kernel::measurement::brep_face_ray_hits(
                    &brep, &[face, face], placement, ray.origin, ray.direction, 1e-7, &limits,
                ).unwrap();
                assert!(grouped.iter().all(|p| p.iter().zip(point).all(|(a,b)| (a-b).abs() < 1e-7)));
                let expected_axis = match (axis, side < 0.) {
                    (0, true) => (2. * scale_x).min(0.),
                    (0, false) => (2. * scale_x).max(0.),
                    (_, true) => 0.,
                    (_, false) => [4., 2., 9.][axis],
                };
                assert!(
                    (point[axis] - expected_axis).abs() < 1e-7,
                    "axis={axis} side={side} point={point:?}"
                );
            }
        }
    }
}

#[test]
fn surface_candidate_resolves_the_correct_shared_instance_and_rejects_stale_context() {
    use lamynus_core::model::Definition;
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.5, &limits).unwrap();
    let mut document = Document::with_template_tolerance("shared sphere snaps");
    let member = Entity::new("member", Geometry::Brep(sphere.clone().into_canonical_and_representation().0), None);
    let member_id = member.id;
    let definition = Definition::new("sphere definition", vec![member]);
    let definition_id = definition.id;
    document.definitions.insert(definition_id, definition);
    let mut first = Entity::new("left", Geometry::Instance(definition_id), None);
    first.placement = Transform::translation([-10., 0., 0.]);
    let first_id = first.id;
    let mut second = Entity::new("right", Geometry::Instance(definition_id), None);
    second.placement = Transform::translation([10., 0., 0.]);
    let second_id = second.id;
    document.entities.insert(first_id, first);
    document.entities.insert(second_id, second);
    let mut controller = controller_with_brep_displays(document, vec![(member_id, sphere)], limits);
    let camera = Camera::orthographic([0., 0., 40.], [0., 0., 0.], [0., 1., 0.], 40.).unwrap();
    let viewport = Viewport {
        origin: [0., 0.],
        size: [800., 800.],
    };
    let mut saved = None;
    for (root, x) in [(first_id, -10.), (second_id, 10.)] {
        let exact = [
            x + 2.13,
            1.37,
            (25.0_f64 - 2.13_f64.powi(2) - 1.37_f64.powi(2)).sqrt(),
        ];
        let cursor = camera.project(exact, viewport).unwrap().unwrap().screen;
        let snaps = lamynus_scene::osnap::candidates(
            controller.scene().unwrap(),
            &camera,
            viewport,
            cursor,
            Default::default(),
            None,
        )
        .unwrap();
        let candidate = snaps
            .iter()
            .find(|candidate| {
                candidate.kind == lamynus_scene::osnap::SnapKind::Surface
                    && candidate.root == Some(root)
            })
            .unwrap();
        let source = candidate.surface_source.as_ref().unwrap();
        assert_eq!(source.path, vec![member_id]);
        assert_eq!(source.leaf, member_id);
        assert_eq!(source.source.object, root);
        let refined = controller
            .refine_surface_snap(candidate, &camera, viewport)
            .unwrap();
        assert!(
            refined
                .world
                .iter()
                .zip(exact)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt()
                < 1e-7
        );
        saved = Some(candidate.clone());
    }
    controller.select_objects(&[second_id]).unwrap();
    controller.numeric_move([0., 0., 1.]).unwrap();
    assert!(
        controller
            .refine_surface_snap(&saved.unwrap(), &camera, viewport)
            .is_err(),
        "edited occurrence must invalidate the old candidate"
    );
}

#[test]
fn hole_face_source_remesh_reconstructs_display_probe() {
    use lamynus_kernel::{creation::{self, Primitive, Profile}, editing::{self, BooleanOp, BooleanOutcome}};
    let limits = Limits::default();
    let profile = Profile::new(vec![[-5.,-5.,0.],[5.,-5.,0.],[5.,5.,0.],[-5.,5.,0.]]).unwrap();
    for deflection in [0.2,0.1] {
        let block = creation::extrude(&profile, [0.,0.,10.], true, deflection, &limits).unwrap();
        let cutter = creation::primitive(Primitive::Cylinder { radius_mm: 2., height_mm: 10. }, deflection, &limits).unwrap();
        let BooleanOutcome::Body(body) = editing::boolean(&block,&cutter,BooleanOp::Difference,deflection,&limits).unwrap() else { panic!("cut") };
        let document = Document::with_template_tolerance("hole source remesh");
        let (mut controller,id)=controller_with_brep_fixture(document,"body",body.clone(),limits);
        let reopened=controller.document();
        let Geometry::Brep(reopened_body)=&reopened.entities[&id].geometry else {panic!("reopened B-rep")};
        let stamp=reopened.stamp(id).unwrap();
        let display_pin=controller.scene().unwrap().root_brep_display_pin(&stamp).unwrap().unwrap();
        let actual=display_pin.display();
        assert_eq!(body.source(),reopened_body.source());
        assert_eq!(body.display().points,actual.points);
        assert_eq!(body.display().triangles,actual.triangles);
        let captured = lamynus_kernel::brep::capture_source_topology(reopened_body.source(),deflection,0.3,&limits,|_,_| Ok(())).unwrap();
        let fresh=captured.brep().display();
        assert_eq!(actual.points,fresh.points,"same-source mesh vertices at deflection {deflection}");
        assert_eq!(actual.triangles,fresh.triangles,"same-source face triangles at deflection {deflection}");
        assert_eq!(actual.topology.face_edges,fresh.topology.face_edges,"same-source face/edge incidence");
        let top=*actual.triangles.iter().find(|tri|tri[..3].iter().all(|index|(actual.points[*index as usize][2]-10.).abs()<1e-7)).unwrap();
        let mut forged_points=actual.points.clone();let start=forged_points.len() as u32;
        for angle in [0.,std::f64::consts::TAU/3.,2.*std::f64::consts::TAU/3.] {
            forged_points.push([2.*angle.cos(),2.*angle.sin(),10.]);
        }
        let mut forged=actual.triangles.clone();forged.push([start,start+1,start+2,top[3]]);
        assert!(forged_points!=fresh.points && forged!=fresh.triangles,
            "a triangle spanning the hole cannot match the fresh source mesh");
        let mut relabeled=actual.triangles.clone();
        relabeled[0][3]=(relabeled[0][3]+1) % actual.topology.faces.len() as u32;
        assert_ne!(relabeled,fresh.triangles,"changing a face association cannot match the fresh source mesh");
        let stamp=controller.document().stamp(id).unwrap();
        let lease=controller.coordinator().capture_brep_source(&stamp).unwrap();
        let display=display_pin.display();
        let triangle=*display.triangles.iter().find(|tri|tri[..3].iter().all(|index|(display.points[*index as usize][2]-10.).abs()<1e-7)).unwrap();
        let witness=std::array::from_fn(|index|display.points[triangle[index] as usize]);
        let cancel=lamynus_core::transaction::Cancellation::default();
        editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,witness,1e-6,&limits,&cancel,|_,_|Ok(())).unwrap();
        let center=std::array::from_fn(|axis|(witness[0][axis]+witness[1][axis]+witness[2][axis])/3.);
        assert!(editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,
            [witness[0],witness[1],center],1e-6,&limits,&cancel,|_,_|Ok(())).is_err(),"witness must belong to the selected display face");
        let mut corrupted=display.clone();
        corrupted.points=forged_points;corrupted.triangles=forged;
        assert!(editing::verify_captured_face_display_cancellable(&lease,&corrupted,triangle[3] as usize,witness,1e-6,&limits,&cancel,|_,_|Ok(())).is_err());
        let mut corrupted=display.clone();corrupted.triangles=relabeled;
        assert!(editing::verify_captured_face_display_cancellable(&lease,&corrupted,triangle[3] as usize,witness,1e-6,&limits,&cancel,|_,_|Ok(())).is_err());
        let canceled=lamynus_core::transaction::Cancellation::default();canceled.cancel();
        assert!(matches!(editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,witness,1e-6,&limits,&canceled,|_,_|Ok(())),Err(lamynus_core::Error::Canceled)));
        assert!(matches!(editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,witness,1e-6,&limits,&cancel,|_,_|Err(lamynus_core::Error::Budget("fixture"))),Err(lamynus_core::Error::Budget(_))));
        let mut validation_calls=0;
        lease.validate_canonical_admitted(&limits,|_,_|{validation_calls+=1;Ok(())}).unwrap();
        let mut calls=0;
        assert!(matches!(editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,witness,1e-6,&limits,&cancel,|_,_|{
            calls+=1;if calls>validation_calls {Err(lamynus_core::Error::Budget("remesh fixture"))} else {Ok(())}
        }),Err(lamynus_core::Error::Budget("remesh fixture"))));
        assert!(calls>validation_calls,"the refusal must occur during remesh admission");
        let mid_cancel=lamynus_core::transaction::Cancellation::default();let mut calls=0;
        assert!(matches!(editing::verify_captured_face_display_cancellable(&lease,display,triangle[3] as usize,witness,1e-6,&limits,&mid_cancel,|_,_|{
            calls+=1;if calls>validation_calls {mid_cancel.cancel();Err(lamynus_core::Error::Canceled)} else {Ok(())}
        }),Err(lamynus_core::Error::Canceled)));
        let key=display.topology.faces[triangle[3] as usize];
        drop(lease);
        controller.select_objects(&[id]).unwrap();
        controller.select_subobject(id,lamynus_scene::scene::Subelement::BrepFace(key)).unwrap();
        let reservation=controller.coordinator().reserve_external_memory(lamynus_core::budget::memory::MemoryClass::Kernel,16*1024*1024,None).unwrap();
        let mut job=lamynus_app::session::face_verification::FaceVerificationJob::start(&controller,controller.subselection()[0].clone(),reservation).unwrap();
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(20);
        let receipt=loop { if let Some(result)=job.try_result() {break result.unwrap()}
            assert!(std::time::Instant::now()<deadline);std::thread::sleep(std::time::Duration::from_millis(2)); };
        assert!(receipt.accept(&controller).is_ok());
        controller.clear_subselection();
        assert!(receipt.accept(&controller).is_err());
    }
}

#[test]
fn indexed_face_refinement_respects_a_trimmed_through_hole() {
    use lamynus_kernel::{creation::{self, Primitive, Profile}, editing::{self, BooleanOp, BooleanOutcome}};
    let limits = Limits::default();
    let profile = Profile::new(vec![[-5., -5., 0.], [5., -5., 0.], [5., 5., 0.], [-5., 5., 0.]]).unwrap();
    let block = creation::extrude(&profile, [0., 0., 10.], true, 0.2, &limits).unwrap();
    let cutter = creation::primitive(Primitive::Cylinder { radius_mm: 2., height_mm: 10. }, 0.2, &limits).unwrap();
    let BooleanOutcome::Body(body) = editing::boolean(&block, &cutter, BooleanOp::Difference, 0.2, &limits).unwrap() else { panic!("cut must retain a solid") };
    let display = body.display();
    let top = *display.triangles.iter().find(|tri| tri[..3].iter().all(|i| (display.points[*i as usize][2] - 10.).abs() < 1e-7)).unwrap();
    let witness = std::array::from_fn(|i| display.points[top[i] as usize]);
    // This independent all-triangle check conservatively rejects the original
    // coarse hole chords; source-remesh verification is exercised separately.
    assert!(editing::verify_face_display(&body, display, top[3] as usize, witness, 1e-6, &limits).is_err());
    let mut through_trim = display.clone();
    let start = through_trim.points.len() as u32;
    for angle in [0., std::f64::consts::TAU / 3., 2. * std::f64::consts::TAU / 3.] {
        through_trim.points.push([2. * angle.cos(), 2. * angle.sin(), 10.]);
    }
    through_trim.triangles.push([start, start+1, start+2, top[3]]);
    assert!(editing::verify_face_display(&body, &through_trim, top[3] as usize, witness, 1e-6, &limits).is_err(),
        "triangle spanning a trimmed hole must fail even though its vertices lie on the boundary");
    let document = Document::with_template_tolerance("trimmed hole snap");
    let (controller, id) = controller_with_brep_fixture(document, "drilled block", body, limits);
    let camera = Camera::orthographic([0., 0., 30.], [0., 0., 0.], [0., 1., 0.], 14.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [700., 700.] };
    let cursor = camera.project([3., 1., 10.], viewport).unwrap().unwrap().screen;
    let snaps = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
    let candidate = snaps.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface && candidate.root == Some(id)).unwrap();
    let refined = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
    assert!((refined.world[2] - 10.).abs() < 1e-7);
    let mut through_hole = candidate.clone();
    through_hole.surface_source.as_mut().unwrap().cursor = camera.project([0., 0., 10.], viewport).unwrap().unwrap().screen;
    assert!(controller.refine_surface_snap(&through_hole, &camera, viewport).is_err(), "the trimmed top face must not intersect inside its hole");
    let Geometry::Brep(body) = &controller.document().entities[&id].geometry else { panic!("B-rep expected") };
    let hole_cursor = through_hole.surface_source.as_ref().unwrap().cursor;
    let ray = camera.visible_ray(hole_cursor, viewport).unwrap();
    let face = through_hole.surface_source.as_ref().unwrap().face.unwrap();
    assert!(lamynus_kernel::measurement::brep_face_ray_hits(body, &[face, face], Transform::identity(), ray.origin, ray.direction, 0.001, &limits).is_err(),
        "grouped refinement must also reject a ray through a trimmed hole");
}

#[test]
fn displayed_hole_chord_does_not_authorize_a_source_surface_hit() {
    use lamynus_kernel::{creation::{self, Primitive, Profile}, editing::{self, BooleanOp, BooleanOutcome}};
    let limits = Limits::default();
    let profile = Profile::new(vec![[-5.,-5.,0.], [5.,-5.,0.], [5.,5.,0.], [-5.,5.,0.]]).unwrap();
    let block = creation::extrude(&profile, [0.,0.,10.], true, 0.2, &limits).unwrap();
    let cutter = creation::primitive(Primitive::Cylinder { radius_mm: 2., height_mm: 10. }, 0.2, &limits).unwrap();
    let BooleanOutcome::Body(body) = editing::boolean(&block, &cutter, BooleanOp::Difference, 0.2, &limits).unwrap() else { panic!("cut") };
    let display = body.display();
    let top = display.triangles.iter().find(|tri| tri[..3].iter().all(|i| (display.points[*i as usize][2]-10.).abs()<1e-7)).unwrap();
    let face_id = display.topology.faces[top[3] as usize];
    let mut closest = (f64::INFINITY, [0.; 3]);
    for tri in display.triangles.iter().filter(|tri| tri[3] == top[3]) {
        for j in 0..3 {
            let a = display.points[tri[j] as usize];
            let b = display.points[tri[(j+1)%3] as usize];
            let c = display.points[tri[(j+2)%3] as usize];
            let dx=b[0]-a[0]; let dy=b[1]-a[1];
            let length_squared=dx*dx+dy*dy;
            if length_squared == 0. { continue; }
            let t=(-(a[0]*dx+a[1]*dy)/length_squared).clamp(0.,1.);
            let edge=[a[0]+t*dx,a[1]+t*dy,10.];
            let point=[edge[0]*0.9999+c[0]*0.0001,edge[1]*0.9999+c[1]*0.0001,10.];
            let radius=point[0].hypot(point[1]);
            if radius < closest.0 { closest=(radius,point); }
        }
    }
    assert!(closest.0 < 2.-1e-4, "fixture must exercise a displayed chord inside the exact hole");
    let document=Document::with_template_tolerance("hole chord");
    let (controller,id)=controller_with_brep_fixture(document,"drilled",body,limits);
    let camera=Camera::orthographic([0.,0.,30.],[0.,0.,0.],[0.,1.,0.],14.).unwrap();
    let viewport=Viewport {origin:[0.,0.],size:[700.,700.]};
    let cursor=camera.project(closest.1,viewport).unwrap().unwrap().screen;
    let candidates=lamynus_scene::osnap::candidates(controller.scene().unwrap(),&camera,viewport,cursor,Default::default(),None).unwrap();
    let candidate=candidates.iter().find(|candidate| candidate.root==Some(id) && candidate.kind==lamynus_scene::osnap::SnapKind::Surface
        && candidate.surface_source.as_ref().is_some_and(|source| source.face==Some(face_id))).expect("display triangle covers the chord");
    assert!(matches!(controller.refine_surface_snap(candidate,&camera,viewport),
        Err(lamynus_core::Error::Missing("visible exact surface snap intersection"))),
        "display coverage must not produce a point inside the exact hole");
    let reservation = controller.coordinator().reserve_external_memory(
        lamynus_core::budget::memory::MemoryClass::Kernel, 1024*1024, None).unwrap();
    let mut job = lamynus_app::session::SurfaceSnapJob::start(&controller, vec![candidate.clone()], camera.clone(), viewport, cursor, reservation).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let receipt = loop {
        if let Some(result) = job.try_result() { break result.unwrap(); }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(receipt.accept(&controller, &camera, viewport, cursor).unwrap().is_none(),
        "background refinement must not publish a point inside the exact hole");
}

#[test]
fn surface_snap_on_drilled_block_checks_source_through_hole() {
    use lamynus_kernel::{creation::{self,Primitive,Profile},editing::{self,BooleanOp,BooleanOutcome}};
    let limits=Limits::default();
    let profile=Profile::new(vec![[-5.,-5.,0.],[5.,-5.,0.],[5.,5.,0.],[-5.,5.,0.]]).unwrap();
    let block=creation::extrude(&profile,[0.,0.,10.],true,0.2,&limits).unwrap();
    let cutter=creation::primitive(Primitive::Cylinder {radius_mm:2.,height_mm:10.},0.2,&limits).unwrap();
    let BooleanOutcome::Body(body)=editing::boolean(&block,&cutter,BooleanOp::Difference,0.2,&limits).unwrap() else {panic!("cut")};
    let doc=Document::with_template_tolerance("drilled block surface snap");
    let (c,id)=controller_with_brep_fixture(doc,"drilled block",body,limits);
    let camera=Camera::orthographic([0.,0.,30.],[0.,0.,0.],[0.,1.,0.],14.).unwrap();
    let viewport=Viewport {origin:[0.,0.],size:[700.,700.]};
    let cursor=camera.project([3.,1.,10.],viewport).unwrap().unwrap().screen;
    let snaps=lamynus_scene::osnap::candidates(c.scene().unwrap(),&camera,viewport,cursor,Default::default(),None).unwrap();
    let candidate=snaps.iter().find(|s|s.kind==lamynus_scene::osnap::SnapKind::Surface&&s.root==Some(id)).unwrap();
    let point=c.refine_surface_snap(candidate,&camera,viewport).unwrap().world;
    assert!((0..3).all(|i|(point[i]-[3.,1.,10.][i]).abs()<1e-6),"{point:?}");
    let mut in_hole=candidate.clone();
    in_hole.surface_source.as_mut().unwrap().cursor=camera.project([0.,0.,10.],viewport).unwrap().unwrap().screen;
    assert!(c.refine_surface_snap(&in_hole,&camera,viewport).is_err());
}

#[test]
fn surface_snap_refines_near_both_sides_of_periodic_sphere_seam() {
    let limits = Limits::default();
    let sphere = lamynus_kernel::brep::sphere_brep(5., 0.1, &limits).unwrap();
    let document = Document::with_template_tolerance("sphere seam snap");
    let (controller, _) = controller_with_brep_fixture(document, "sphere", sphere, limits);
    let camera = Camera::orthographic([0., 0., 20.], [0., 0., 0.], [0., 1., 0.], 12.).unwrap();
    let viewport = Viewport { origin: [0., 0.], size: [600., 600.] };
    for y in [-0.0001_f64, 0.0, 0.0001] {
        let expected = [3.5, y, (25. - 3.5_f64.powi(2) - y * y).sqrt()];
        let cursor = camera.project(expected, viewport).unwrap().unwrap().screen;
        let candidates = lamynus_scene::osnap::candidates(controller.scene().unwrap(), &camera, viewport, cursor, Default::default(), None).unwrap();
        let candidate = candidates.iter().find(|candidate| candidate.kind == lamynus_scene::osnap::SnapKind::Surface).expect("surface near seam");
        let refined = controller.refine_surface_snap(candidate, &camera, viewport).unwrap();
        let error = refined.world.iter().zip(expected).map(|(a,b)| (a-b).powi(2)).sum::<f64>().sqrt();
        assert!(error < 1e-6, "y={y} error={error}");
    }
}
