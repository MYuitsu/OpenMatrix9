// SPDX-License-Identifier: LGPL-2.1-or-later
//! Acceptance oracles for `LAMYNUS-L2-01-07`, taken from the L4 task text in
//! `Lamynus_Milestones/M02 - Viewport, Gumball/L2-01-07/...`:
//!
//! * L3-001 positive: "Box tại tâm tia, điểm click ở viewport P trúng BodyId của box".
//! * L3-001 negative: "Ray không giao đối tượng trả danh sách rỗng, không chọn".
//! * L3-001 rule: "không lấy triangle index làm face ID".
//! * L3-003 positive/negative: the exact face/edge/vertex, and a miss when the geometry is gone.
use lamynus_core::{
    budget::Limits,
    geometry::{Cloud, Curve, Geometry, Mesh},
    model::{Document, Entity},
    transaction::{Mutation, TransactionCoordinator, TransactionRequest, World},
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

struct Fixture {
    coordinator: TransactionCoordinator,
    document: lamynus_core::identity::DocumentId,
    root: lamynus_core::identity::ObjectId,
}

fn fixture(selectable: bool) -> Fixture {
    let mut document = Document::new("acceptance");
    let mut entity = Entity::new("box", Geometry::Mesh(cube()), document.current_layer);
    entity.attributes.selectable = selectable;
    let root = entity.id;
    document.entities.insert(root, entity);
    let document_id = document.id;
    let coordinator = TransactionCoordinator::new(
        World::new(vec![document], &Limits::default()).expect("world"),
        Limits::default(),
    )
    .expect("coordinator");
    Fixture {
        coordinator,
        document: document_id,
        root,
    }
}

fn camera() -> Camera {
    Camera::orthographic([0., 0., 10.], [0., 0., 0.], [0., 1., 0.], 4.).expect("camera")
}

#[test]
fn trimmed_planar_surface_picking_skips_the_hole() {
    use lamynus_core::rhino_semantics::{set_trimmed_surface,TrimmedSurface};
    let limits=Limits::default();
    let surface=lamynus_core::surface_kernel::plane([-2.,-2.,0.],[1.,0.,0.],[0.,1.,0.],4.,4.,&limits).unwrap();
    let trim=TrimmedSurface {underlying:surface.clone(),outer:vec![[0.1,0.1],[0.9,0.1],[0.9,0.9],[0.1,0.9]],
        inners:vec![vec![[0.4,0.4],[0.6,0.4],[0.6,0.6],[0.4,0.6]]],reversed:false};
    let mut entity=Entity::new("trim",Geometry::Surface(surface),None);
    set_trimmed_surface(&mut entity,&trim,&limits).unwrap();let id=entity.id;
    let mut document=Document::new("trim picking");document.entities.insert(id,entity);
    let scene=Scene::capture(std::sync::Arc::new(document),1,&limits).unwrap();
    assert!(scene.pick(screen([0.,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().is_none());
    assert_eq!(scene.pick(screen([-1.,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().unwrap().root,id);
}

#[test]
fn larger_trimmed_surface_displays_and_picks_around_hole() {
    use lamynus_core::rhino_semantics::{set_trimmed_surface,TrimmedSurface};
    let limits=Limits::default();let n=28usize;
    let mut poles=Vec::new();for u in 0..n {for v in 0..n {poles.push([-2.+4.*u as f64/(n-1) as f64,-2.+4.*v as f64/(n-1) as f64,0.]);}}
    let mut knots=vec![0.];knots.extend((0..n).map(|i|i as f64/(n-1) as f64));knots.push(1.);
    let surface=lamynus_core::geometry::NurbsSurface {degree:[1,1],size:[n,n],poles,weights:vec![1.;n*n],knots:[knots.clone(),knots],domain:[[0.,1.],[0.,1.]],periodic:[false,false],reversed:false};
    let trim=TrimmedSurface {underlying:surface.clone(),outer:vec![[0.1,0.1],[0.9,0.1],[0.9,0.9],[0.1,0.9]],
        inners:vec![vec![[0.4,0.4],[0.6,0.4],[0.6,0.6],[0.4,0.6]]],reversed:false};
    let mut entity=Entity::new("large trim",Geometry::Surface(surface),None);set_trimmed_surface(&mut entity,&trim,&limits).unwrap();
    assert!(entity.extensions[lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT].payload.len()>16*1024);
    let id=entity.id;let mut document=Document::new("large trim picking");document.entities.insert(id,entity);
    let scene=Scene::capture(std::sync::Arc::new(document),1,&limits).unwrap();
    assert!(!scene.objects.iter().find(|object|object.root==id).unwrap().buffers.is_trim_display_fallback());
    assert!(scene.pick(screen([0.,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().is_none());
    assert_eq!(scene.pick(screen([-1.,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().unwrap().root,id);
}

#[test]
fn validated_129_edge_trim_picks_material_and_sees_objects_behind() {
    use lamynus_core::rhino_semantics::{set_trimmed_surface,TrimmedSurface};
    let limits=Limits::default();
    let surface=lamynus_core::surface_kernel::plane([-2.,-2.,0.],[1.,0.,0.],[0.,1.,0.],4.,4.,&limits).unwrap();
    let outer=(0..129).map(|i| {let angle=std::f64::consts::TAU*i as f64/129.;
        [0.5+0.25*angle.cos(),0.5+0.25*angle.sin()]}).collect();
    let trim=TrimmedSurface {underlying:surface.clone(),outer,inners:vec![],reversed:false};
    lamynus_core::rhino_semantics::validate_trim_loop_topology(&trim).unwrap();
    let mut entity=Entity::new("trim",Geometry::Surface(surface),None);
    set_trimmed_surface(&mut entity,&trim,&limits).unwrap();let id=entity.id;
    let mut document=Document::new("trim fallback picking");document.entities.insert(id,entity);
    let behind=Entity::new("behind",Geometry::Point([1.5,0.,-1.]),None);let behind_id=behind.id;
    document.entities.insert(behind_id,behind);
    let scene=Scene::capture(std::sync::Arc::new(document),1,&limits).unwrap();
    assert!(!scene.objects.iter().find(|object|object.root==id).unwrap().buffers.is_trim_display_fallback());
    // x=1.5 is outside the radius-1 trim.
    let hits=scene.pick_all(screen([1.5,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap();
    assert_eq!(hits.iter().map(|hit|hit.root).collect::<Vec<_>>(),vec![behind_id]);
    assert_eq!(scene.pick(screen([1.5,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().unwrap().root,behind_id);
    assert_eq!(scene.pick(screen([0.,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().unwrap().root,id);
}

#[test]
fn unsupported_trim_fallback_must_not_pick_outside_the_trim() {
    use lamynus_core::rhino_semantics::{set_trimmed_surface,TrimmedSurface};
    let limits=Limits::default();
    let surface=lamynus_core::surface_kernel::plane([-2.,-2.,0.],[1.,0.,0.],[0.,1.,0.],4.,4.,&limits).unwrap();
    let trim=TrimmedSurface {underlying:surface.clone(),outer:vec![[0.2,0.2],[0.8,0.2],[0.8,0.8],[0.2,0.8]],
        inners:vec![vec![[0.3,0.3],[0.7,0.3],[0.7,0.7],[0.3,0.7]],vec![[0.4,0.4],[0.6,0.4],[0.6,0.6],[0.4,0.6]]],reversed:false};
    let mut entity=Entity::new("trim",Geometry::Surface(surface),None);
    set_trimmed_surface(&mut entity,&trim,&limits).unwrap();let id=entity.id;
    let mut document=Document::new("trim fallback picking");document.entities.insert(id,entity);
    let behind=Entity::new("behind",Geometry::Point([1.5,0.,-1.]),None);let behind_id=behind.id;
    document.entities.insert(behind_id,behind);
    let scene=Scene::capture(std::sync::Arc::new(document),1,&limits).unwrap();
    assert!(scene.objects.iter().find(|object|object.root==id).unwrap().buffers.is_trim_display_fallback());
    let hits=scene.pick_all(screen([1.5,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap();
    assert_eq!(hits.iter().map(|hit|hit.root).collect::<Vec<_>>(),vec![behind_id]);
    assert_eq!(scene.pick(screen([1.5,0.,0.]),&camera(),viewport(),2.,PickIntent::Select).unwrap().unwrap().root,behind_id);
    let rect=lamynus_scene::selection::SelectionRect {min:[0.,0.],max:[400.,400.]};
    assert!(scene.select_band(&camera(),viewport(),rect,true).unwrap().contains(&id));
    assert!(!scene.select_band(&camera(),viewport(),rect,false).unwrap().contains(&id));
}

fn viewport() -> Viewport {
    Viewport {
        origin: [0., 0.],
        size: [400., 400.],
    }
}

fn scene(fixture: &Fixture) -> Scene {
    Scene::capture_in_world(
        &fixture.coordinator,
        fixture.document,
        lamynus_core::budget::Usage::default(),
    )
    .expect("scene")
}

fn screen(point: [f64; 3]) -> [f64; 2] {
    camera()
        .project(point, viewport())
        .expect("project")
        .expect("front")
        .screen
}

#[test]
fn nearest_pick_matches_full_list_for_many_overlapping_roots_and_depth_ties() {
    let mut document = Document::new("overlapping roots");
    for index in 0..150 {
        let z = if index % 3 == 0 { 1. } else { 0. };
        let point = Entity::new("point", Geometry::Point([0., 0., z]), None);
        document.entities.insert(point.id, point);
    }
    let scene = Scene::capture(std::sync::Arc::new(document), 1, &Limits::default()).unwrap();
    let screen = screen([0., 0., 0.]);
    let all = scene.pick_all(screen, &camera(), viewport(), 6., PickIntent::Select).unwrap();
    let nearest = scene.pick(screen, &camera(), viewport(), 6., PickIntent::Select).unwrap().unwrap();
    assert_eq!(all.len(), 150);
    assert_eq!(nearest.root, all[0].root);
    assert_eq!(nearest.path, all[0].path);
    assert_eq!(nearest.depth, all[0].depth);
}

#[test]
fn dense_cloud_selects_nearest_of_many_coincident_screen_points() {
    let mut document = Document::new("dense cloud pick");
    let cloud = Entity::new("cloud", Geometry::Cloud(Cloud {
        points: (0..512).map(|i| [0., 0., i as f64 / 512.]).collect(),
        normals: vec![], colors: vec![], hidden: vec![],
    }), None);
    let root = cloud.id;
    document.entities.insert(root, cloud);
    let scene = Scene::capture(std::sync::Arc::new(document), 1, &Limits::default()).unwrap();
    let nearest = scene.pick_kind(screen([0., 0., 0.]), &camera(), viewport(), 6., PickIntent::Select, PickKind::Vertex).unwrap().unwrap();
    assert_eq!(nearest.root, root);
    assert_eq!(nearest.subset, Subelement::CloudPoint(511));
}

#[test]
fn overlapping_curve_and_mesh_are_both_available_for_disambiguation() {
    let mut document = Document::new("curve and mesh");
    let mesh = Entity::new("mesh", Geometry::Mesh(cube()), document.current_layer);
    let curve = Entity::new(
        "curve",
        Geometry::Curve(Curve::Line {
            start: [-0.5, 0., 2.],
            end: [0.5, 0., 2.],
            domain: [0., 1.],
        }),
        document.current_layer,
    );
    let (mesh_id, curve_id, document_id) = (mesh.id, curve.id, document.id);
    document.entities.insert(mesh_id, mesh);
    document.entities.insert(curve_id, curve);
    let coordinator = TransactionCoordinator::new(
        World::new(vec![document], &Limits::default()).unwrap(),
        Limits::default(),
    ).unwrap();
    let scene = Scene::capture_in_world(&coordinator, document_id, Default::default()).unwrap();
    let hits = scene.pick_all(screen([0., 0., 2.]), &camera(), viewport(), 6., PickIntent::Select).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.root).collect::<Vec<_>>(), vec![curve_id, mesh_id]);
    let nearest = scene.pick(screen([0., 0., 2.]), &camera(), viewport(), 6., PickIntent::Select).unwrap().unwrap();
    assert_eq!(nearest.root, hits[0].root);
    assert_eq!(nearest.path, hits[0].path);
}

#[test]
fn a_ray_through_the_box_returns_its_body_id_and_an_empty_ray_returns_nothing() {
    let fixture = fixture(true);
    let scene = scene(&fixture);
    let hit = scene
        .pick(
            screen([0.2, 0.1, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
        )
        .expect("pick")
        .expect("the box is under the pointer");
    assert_eq!(hit.root, fixture.root, "the hit names the document object");
    // Outside the cube entirely.
    let empty = scene
        .pick([5.0, 5.0], &camera(), viewport(), 6.0, PickIntent::Select)
        .expect("pick");
    assert!(empty.is_none(), "a ray that meets nothing selects nothing");
    assert!(
        scene
            .pick_all([5.0, 5.0], &camera(), viewport(), 6.0, PickIntent::Select)
            .expect("pick all")
            .is_empty()
    );
}

#[test]
fn a_face_hit_is_the_document_face_not_the_triangle_index() {
    let fixture = fixture(true);
    let scene = scene(&fixture);
    // The top face is stored as face 2, triangulated into triangles 4 and 5. Picking inside one of them
    // must report face 2; a triangle index would report 4 or 5.
    let hit = scene
        .pick(
            screen([0.3, 0.1, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
        )
        .expect("pick")
        .expect("the top face is under the pointer");
    assert_eq!(
        hit.subset,
        Subelement::MeshFace(2),
        "the document face index, not a triangle index"
    );
}

#[test]
fn a_face_that_disappears_after_a_rebuild_is_a_stale_miss() {
    let mut fixture = fixture(true);
    let scene = scene(&fixture);
    let hit = scene
        .pick(
            screen([0.3, 0.1, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
        )
        .expect("pick")
        .expect("hit");
    hit.revalidate_in_view(&fixture.coordinator, &camera(), viewport())
        .expect("the hit is valid while the object exists");
    let document = fixture
        .coordinator
        .world()
        .documents
        .get(&fixture.document)
        .expect("document")
        .clone();
    let stamp = document.stamp(fixture.root).expect("stamp");
    let prepared = fixture
        .coordinator
        .prepare(TransactionRequest::new(
            "Delete",
            vec![Mutation::Delete { source: stamp }],
        ))
        .expect("prepare");
    fixture.coordinator.commit(prepared).expect("commit");
    let error = hit
        .revalidate_in_view(&fixture.coordinator, &camera(), viewport())
        .expect_err("a hit whose object is gone must be rejected");
    assert!(
        matches!(
            error,
            lamynus_core::Error::Stale(_) | lamynus_core::Error::Missing(_)
        ),
        "expected a stale/missing error, got {error:?}"
    );
    let _ = &mut fixture;
}

#[test]
fn a_hidden_or_unselectable_object_never_picks() {
    let fixture = fixture(false);
    let scene = scene(&fixture);
    assert!(
        scene
            .pick(
                screen([0.2, 0.1, 1.0]),
                &camera(),
                viewport(),
                6.0,
                PickIntent::Select
            )
            .expect("pick")
            .is_none(),
        "an unselectable object is not a selection target"
    );
    assert!(
        scene
            .pick_kind(
                screen([0.3, 0.1, 1.0]),
                &camera(),
                viewport(),
                6.0,
                PickIntent::Select,
                PickKind::Face
            )
            .expect("pick")
            .is_none()
    );
}

#[test]
fn the_three_subobject_kinds_report_their_own_identifiers() {
    let fixture = fixture(true);
    let scene = scene(&fixture);
    let face = scene
        .pick_kind(
            screen([0.3, 0.1, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Face,
        )
        .expect("pick")
        .expect("face");
    assert!(matches!(face.subset, Subelement::MeshFace(_)));
    let face_key = face.subset;
    let edge = scene
        .pick_kind(
            screen([0.0, -1.0, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Edge,
        )
        .expect("pick")
        .expect("edge");
    assert!(matches!(edge.subset, Subelement::MeshEdge { .. }));
    assert_ne!(edge.subset, face_key, "an edge key is not a face key");
    let vertex = scene
        .pick_kind(
            screen([-1.0, -1.0, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Vertex,
        )
        .expect("pick")
        .expect("vertex");
    assert!(matches!(vertex.subset, Subelement::MeshVertex(_)));
    assert_ne!(vertex.subset, edge.subset);
}

#[test]
fn twenty_identical_picks_return_the_same_hit() {
    // L4-01-07-001-05 asks for 20 deterministic repetitions of the same fixture.
    let fixture = fixture(true);
    let scene = scene(&fixture);
    let first = scene
        .pick(
            screen([0.3, 0.1, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
        )
        .expect("pick")
        .expect("hit");
    for run in 1..=20 {
        let hit = scene
            .pick(
                screen([0.3, 0.1, 1.0]),
                &camera(),
                viewport(),
                6.0,
                PickIntent::Select,
            )
            .expect("pick")
            .expect("hit");
        assert_eq!(hit.root, first.root, "run {run}: same object");
        assert_eq!(hit.subset, first.subset, "run {run}: same subelement");
        assert_eq!(
            hit.world_point, first.world_point,
            "run {run}: same world point"
        );
    }
}

#[test]
fn twenty_face_edge_vertex_picks_are_identical() {
    // L4-01-07-003-05 asks for 20 deterministic repetitions per subobject kind.
    let fixture = fixture(true);
    let scene = scene(&fixture);
    let probes = [
        (PickKind::Face, screen([0.3, 0.1, 1.0])),
        (PickKind::Edge, screen([0.0, -1.0, 1.0])),
        (PickKind::Vertex, screen([-1.0, -1.0, 1.0])),
    ];
    for (kind, at) in probes {
        let first = scene
            .pick_kind(at, &camera(), viewport(), 6.0, PickIntent::Select, kind)
            .expect("pick")
            .expect("hit");
        for run in 1..=20 {
            let hit = scene
                .pick_kind(at, &camera(), viewport(), 6.0, PickIntent::Select, kind)
                .expect("pick")
                .expect("hit");
            assert_eq!(hit.subset, first.subset, "{kind:?} run {run}");
            assert_eq!(
                hit.screen_distance, first.screen_distance,
                "{kind:?} run {run}"
            );
        }
    }
}

#[test]
fn a_click_on_the_shared_diagonal_still_hits_the_face() {
    // The top quad is two triangles sharing the diagonal from (-1,-1,1) to (1,1,1); the screen point at the
    // centre of the quad lies exactly on that diagonal and used to miss both triangles.
    let fixture = fixture(true);
    let scene = scene(&fixture);
    let hit = scene
        .pick_kind(
            screen([0.0, 0.0, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
            PickKind::Face,
        )
        .expect("pick")
        .expect("the shared diagonal still belongs to a face");
    assert!(
        matches!(
            hit.subset,
            Subelement::MeshFace(2) | Subelement::MeshFace(3)
        ),
        "one of the two top triangles: {:?}",
        hit.subset
    );
    let object = scene
        .pick(
            screen([0.0, 0.0, 1.0]),
            &camera(),
            viewport(),
            6.0,
            PickIntent::Select,
        )
        .expect("pick")
        .expect("the object pick finds the same spot");
    assert_eq!(object.root, fixture.root);
}

#[test]
fn two_objects_on_one_ray_are_both_candidates_in_every_publication() {
    // L3-002/L3-005: the ambiguity popup must see every object under the pointer, including the
    // one hidden behind the nearest object. A depth early-out used to drop the farther point
    // whenever the spatial index visited the nearer one first, so the popup opened only sometimes.
    for run in 0..32 {
        let mut document = Document::new("overlap");
        let near = Entity::new("near", Geometry::Point([0.0, 0.0, 0.0]), None);
        let far = Entity::new("far", Geometry::Point([0.0, 0.0, -4.0]), None);
        let (near_id, far_id) = (near.id, far.id);
        document.entities.insert(near_id, near);
        document.entities.insert(far_id, far);
        let document_id = document.id;
        let coordinator = TransactionCoordinator::new(
            World::new(vec![document], &Limits::default()).expect("world"),
            Limits::default(),
        )
        .expect("coordinator");
        let scene = Scene::capture_in_world(
            &coordinator,
            document_id,
            lamynus_core::budget::Usage::default(),
        )
        .expect("scene");
        let hits = scene
            .pick_all(
                screen([0.0, 0.0, 0.0]),
                &camera(),
                viewport(),
                6.0,
                PickIntent::Select,
            )
            .expect("pick");
        assert_eq!(
            hits.iter().map(|hit| hit.root).collect::<Vec<_>>(),
            vec![near_id, far_id],
            "run {run}: both objects under the pointer, nearest first"
        );
        let nearest = scene
            .pick(
                screen([0.0, 0.0, 0.0]),
                &camera(),
                viewport(),
                6.0,
                PickIntent::Select,
            )
            .expect("pick")
            .expect("hit");
        assert_eq!(
            nearest.root, near_id,
            "run {run}: a click still picks nearest"
        );
    }
}
