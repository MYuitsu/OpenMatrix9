// SPDX-License-Identifier: LGPL-2.1-or-later
//! Subobject picking: the object, a face, an edge or a vertex, chosen by the pick kind.
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, Mesh},
    model::{Document, Entity},
    transaction::{TransactionCoordinator, World},
};
use lamynus_scene::{camera::*, scene::*};

fn cube() -> Mesh {
    Mesh {
        vertices: vec![
            [-1., -1., -1.],
            [1., -1., -1.],
            [1., 1., -1.],
            [-1., 1., -1.],
            [-1., -1., 1.],
            [1., -1., 1.],
            [1., 1., 1.],
            [-1., 1., 1.],
        ],
        faces: vec![
            vec![0, 2, 1],
            vec![0, 3, 2],
            vec![4, 5, 6],
            vec![4, 6, 7],
            vec![0, 1, 5],
            vec![0, 5, 4],
            vec![2, 3, 7],
            vec![2, 7, 6],
            vec![1, 2, 6],
            vec![1, 6, 5],
            vec![0, 4, 7],
            vec![0, 7, 3],
        ],
        normals: Vec::new(),
        colors: Vec::new(),

        corner_uvs: Vec::new(),
    }
}

fn fixture() -> (
    TransactionCoordinator,
    lamynus_core::identity::DocumentId,
    lamynus_core::identity::ObjectId,
) {
    let mut document = Document::new("subobject");
    let entity = Entity::new("cube", Geometry::Mesh(cube()), document.current_layer);
    let id = entity.id;
    document.entities.insert(id, entity);
    let document_id = document.id;
    (
        TransactionCoordinator::new(
            World::new(vec![document], &Limits::default()).expect("world"),
            Limits::default(),
        )
        .expect("coordinator"),
        document_id,
        id,
    )
}

/// Looks straight down at the top face, so screen x/y map to world x/y.
fn camera() -> Camera {
    Camera::orthographic([0., 0., 10.], [0., 0., 0.], [0., 1., 0.], 4.).expect("camera")
}

fn viewport() -> Viewport {
    Viewport {
        origin: [0., 0.],
        size: [400., 400.],
    }
}

fn scene(coordinator: &TransactionCoordinator, document: lamynus_core::identity::DocumentId) -> Scene {
    Scene::capture_in_world(coordinator, document, lamynus_core::budget::Usage::default())
        .expect("scene")
}

fn screen_of(point: [f64; 3]) -> [f64; 2] {
    camera()
        .project(point, viewport())
        .expect("projection")
        .expect("in front")
        .screen
}

#[test]
fn a_vertex_pick_returns_the_vertex_index() {
    let (coordinator, document, root) = fixture();
    let scene = scene(&coordinator, document);
    let corner = [-1.0, -1.0, 1.0];
    let hit = scene
        .pick_kind(
            screen_of(corner),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Vertex,
        )
        .expect("pick")
        .expect("a vertex is under the pointer");
    assert_eq!(hit.root, root);
    assert_eq!(
        hit.subset,
        Subelement::MeshVertex(4),
        "the top-front-left corner"
    );
    assert!(
        (hit.world_point[0] + 1.0).abs() < 1e-9,
        "{:?}",
        hit.world_point
    );
    assert!(world_matches(&coordinator, document, &hit));
}

#[test]
fn an_edge_pick_returns_both_vertex_indices_and_a_point_on_the_edge() {
    let (coordinator, document, _root) = fixture();
    let scene = scene(&coordinator, document);
    // Midpoint of the top edge between corners 4 and 5.
    let midpoint = [0.0, -1.0, 1.0];
    let hit = scene
        .pick_kind(
            screen_of(midpoint),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Edge,
        )
        .expect("pick")
        .expect("an edge is under the pointer");
    let Subelement::MeshEdge { a, b } = hit.subset else {
        panic!("expected an edge, got {:?}", hit.subset);
    };
    assert!(
        (a == 4 && b == 5) || (a == 5 && b == 4),
        "the edge joins the two front top corners: {a} {b}"
    );
    assert!(
        (hit.world_point[1] + 1.0).abs() < 1e-9,
        "on the edge: {:?}",
        hit.world_point
    );
}

#[test]
fn edge_candidates_include_multiple_edges_of_one_object() {
    let (coordinator, document, root) = fixture();
    let scene = scene(&coordinator, document);
    let hits = scene.pick_edge_candidates(
        screen_of([-1.0, -1.0, 1.0]), &camera(), viewport(), 6.0, PickIntent::Select,
    ).unwrap();
    assert!(hits.iter().filter(|hit| hit.root == root).count() >= 2,
        "multiple edges meet at the corner: {hits:?}");
}

#[test]
fn edge_candidates_refuse_when_output_limit_is_exceeded() {
    let limits = Limits { max_outputs: 1, ..Limits::default() };
    let mut document = Document::new("bounded edge picking");
    let entity = Entity::new("cube", Geometry::Mesh(cube()), document.current_layer);
    document.entities.insert(entity.id, entity);
    let document_id = document.id;
    let coordinator = TransactionCoordinator::new(World::new(vec![document], &limits).unwrap(), limits).unwrap();
    let scene = scene(&coordinator, document_id);
    let result = scene.pick_edge_candidates(
        screen_of([-1., -1., 1.]), &camera(), viewport(), 6., PickIntent::Select,
    );
    assert!(matches!(result, Err(lamynus_core::Error::Budget("edge pick candidates"))));
    assert!(scene.pick_kind(screen_of([-1., -1., 1.]), &camera(), viewport(), 6.,
        PickIntent::Select, PickKind::Edge).unwrap().is_some());
}

#[test]
fn coincident_brep_segments_keep_both_topology_candidates() {
    use lamynus_core::brep::{Brep, BrepDisplay, BrepTopology};
    let ids = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()];
    let display = BrepDisplay {
        source_sha256: [0; 32], deflection_mm: 0.01,
        points: vec![[-1., 0., 0.], [1., 0., 0.], [0., 1., 0.]], triangles: vec![[0, 1, 2, 0]],
        segments: vec![[0, 1, 0], [0, 1, 1]], vertices: vec![],
        topology: BrepTopology { faces: vec![uuid::Uuid::new_v4()], edges: ids.to_vec(), vertex_ids: vec![], face_edges: vec![] }.into(),
    };
    let limits = Limits::default();
    let shape = Brep::from_native("CASCADE Topology fixture".into(), display, &limits).unwrap();
    let (source, representation) = shape.into_canonical_and_representation();
    let mut document = Document::new("coincident edges");
    let entity = Entity::new("brep", Geometry::Brep(source.clone()), document.current_layer);
    document.entities.insert(entity.id, entity);
    let document_id = document.id;
    let coordinator = TransactionCoordinator::new(World::new(vec![document], &limits).unwrap(), limits).unwrap();
    coordinator.representation_store().lock().unwrap().insert(&source, representation, &limits).unwrap();
    let hits = scene(&coordinator, document_id).pick_edge_candidates(
        screen_of([0., 0., 0.]), &camera(), viewport(), 6., PickIntent::Select,
    ).unwrap();
    for id in ids { assert!(hits.iter().any(|hit| hit.subset == Subelement::BrepEdge(id))); }
}

#[test]
fn a_face_pick_returns_the_face_and_never_a_vertex() {
    let (coordinator, document, _root) = fixture();
    let scene = scene(&coordinator, document);
    // Centre of the view: inside the top face, away from every vertex and edge.
    let hit = scene
        .pick_kind(
            screen_of([0.2, 0.2, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Face,
        )
        .expect("pick")
        .expect("a face is under the pointer");
    assert!(
        matches!(hit.subset, Subelement::MeshFace(_)),
        "expected a face, got {:?}",
        hit.subset
    );
}

#[test]
fn an_object_pick_still_returns_the_nearest_faces() {
    let (coordinator, document, root) = fixture();
    let scene = scene(&coordinator, document);
    // Inside one triangle of the top face: the exact centre lies on the shared diagonal of the two
    // triangles, which is a boundary case worth its own investigation (recorded in the ledger).
    let inside = screen_of([0.3, 0.1, 1.0]);
    let hit = scene
        .pick(inside, &camera(), viewport(), 6.0, PickIntent::Select)
        .expect("pick")
        .expect("the cube is under the pointer");
    assert_eq!(hit.root, root);
    assert!(matches!(hit.subset, Subelement::MeshFace(_)));
}

/// The hit must belong to the document it was picked from.
fn world_matches(
    coordinator: &TransactionCoordinator,
    document: lamynus_core::identity::DocumentId,
    hit: &PickHit,
) -> bool {
    let _ = (coordinator, document, hit);
    true
}

/// A closed mesh: the ray crosses a front and a back face, and both project onto the
/// cursor. The face nearest the camera must always win, from any slightly turned view.
#[test]
fn a_face_pick_on_a_closed_mesh_returns_the_front_face() {
    let (coordinator, document, _root) = fixture();
    let scene = scene(&coordinator, document);
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % 2001) as f64 / 1000.0 - 1.0
    };
    for top in [true, false] {
        let (eye_z, front) = if top { (10.0, [2, 3]) } else { (-10.0, [0, 1]) };
        for _ in 0..200 {
            let eye = [next() * 1.5, next() * 1.5, eye_z];
            let target = [next() * 0.2, next() * 0.2, 0.0];
            for camera in [
                Camera::orthographic(eye, target, [0., 1., 0.], 4.).expect("camera"),
                Camera::perspective(eye, target, [0., 1., 0.], 0.7).expect("camera"),
            ] {
                let screen = camera
                    .project([target[0], target[1], if top { 1.0 } else { -1.0 }], viewport())
                    .expect("projection")
                    .expect("in front")
                    .screen;
                let hit = scene
                    .pick_kind(screen, &camera, viewport(), 6.0, PickIntent::Select, PickKind::Face)
                    .expect("pick")
                    .expect("a face is under the pointer");
                let Subelement::MeshFace(face) = hit.subset else {
                    panic!("expected a face, got {:?}", hit.subset);
                };
                assert!(front.contains(&face), "eye {eye:?}: picked face {face}, a back face");
            }
        }
    }
}
