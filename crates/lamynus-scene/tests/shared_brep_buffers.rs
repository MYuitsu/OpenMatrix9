// SPDX-License-Identifier: LGPL-2.1-or-later
use std::sync::{Arc, Mutex};
use lamynus_core::{brep::{Brep, BrepDisplay, BrepRepresentationStore, BrepTopology},
    budget::Limits, geometry::{Geometry, Transform}, model::{Document, Entity}};
use lamynus_scene::scene::Scene;

#[test]
fn independent_objects_share_only_the_same_canonical_source() {
    let make = || Brep::from_native("CASCADE Topology shared fixture".into(), BrepDisplay {
        source_sha256: [0; 32], deflection_mm: 0.1,
        points: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]], triangles: vec![[0, 1, 2, 0]],
        segments: vec![], vertices: vec![], topology: BrepTopology {
            faces: vec![uuid::Uuid::from_u128(1)], edges: vec![], vertex_ids: vec![], face_edges: vec![],
        }.into(),
    }, &Limits::default()).unwrap();
    let original = make();
    let (source, representation) = original.clone().into_canonical_and_representation();
    let first = Entity::new("first", Geometry::Brep(source.clone()), None);
    let mut second = Entity::new("second", Geometry::Brep(source.clone()), None);
    second.placement = Transform::translation([3., 0., 0.]);
    let ids = [first.id, second.id];
    let mut doc = Document::new("shared geometry");
    doc.entities.insert(first.id, first);
    doc.entities.insert(second.id, second);
    let limits = Limits { max_points: 3, ..Limits::default() };
    let mut store = BrepRepresentationStore::default();
    store.insert(&source, representation, &limits).unwrap();
    let store = Arc::new(Mutex::new(store));
    let scene = Scene::capture_with_representations(Arc::new(doc.clone()), 1, &limits, store.clone()).unwrap();
    assert_eq!(scene.objects.len(), 2);
    assert!(scene.objects[0].buffers.ptr_eq(&scene.objects[1].buffers));
    for id in ids {
        let object = scene.objects.iter().find(|object| object.root == id).unwrap();
        assert!(object.pick_brep_display(&doc.entities[&id]).unwrap().is_some());
        assert_eq!(object.transform, doc.entities[&id].placement);
    }
    let unbounded = Limits::default();
    let scene = Scene::capture_with_representations(Arc::new(doc.clone()), 1, &unbounded, store.clone()).unwrap();
    let (buffers, _) = Scene::prepare_brep_buffers(&original, &unbounded, |_, _| Ok(())).unwrap();
    let changed = scene.try_replace_root_brep_display(&doc.stamp(ids[0]).unwrap(), &original, buffers,
        [0, 0], Arc::new(()), Arc::new(())).unwrap();
    let first = changed.objects.iter().find(|object| object.root == ids[0]).unwrap();
    let second = changed.objects.iter().find(|object| object.root == ids[1]).unwrap();
    assert!(!first.buffers.ptr_eq(&second.buffers));
    assert!(second.buffers.ptr_eq(&scene.objects.iter().find(|object| object.root == ids[1]).unwrap().buffers));
    assert!(first.pick_brep_display(&doc.entities[&ids[0]]).unwrap().is_some());
    assert!(second.pick_brep_display(&doc.entities[&ids[1]]).unwrap().is_some());
    let (different, representation) = make().into_canonical_and_representation();
    store.lock().unwrap().insert(&different, representation, &limits).unwrap();
    doc.entities.get_mut(&ids[1]).unwrap().geometry = Geometry::Brep(different);
    assert!(matches!(Scene::capture_with_representations(Arc::new(doc), 1, &limits, store),
        Err(lamynus_core::Error::Budget("points"))));
}
