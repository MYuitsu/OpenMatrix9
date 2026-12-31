// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, Mesh, Transform},
    model::{Definition, Document, Entity},
};
use lamynus_scene::scene::Scene;
use std::{sync::Arc, time::Instant};

#[test]
#[ignore = "Release scene capture benchmark, independent of GPU speed"]
fn triangle_scene_scale() {
    let triangle = Geometry::Mesh(Mesh {
        vertices: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        faces: vec![vec![0, 1, 2]],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    });
    for (roots, copies) in [(20_000, 1), (1000, 100)] {
        let mut doc = Document::new("Triangle scene scale");
        let shape = if copies == 1 {
            triangle.clone()
        } else {
            let leaf = Definition::new(
                "triangle",
                vec![Entity::new("triangle", triangle.clone(), None)],
            );
            let id = leaf.id;
            doc.definitions.insert(id, leaf);
            let row = Definition::new(
                "row",
                (0..copies)
                    .map(|i| {
                        let mut e = Entity::new("copy", Geometry::Instance(id), None);
                        e.placement = Transform::translation([i as f64 * 2., 0., 0.]);
                        e
                    })
                    .collect(),
            );
            let row_id = row.id;
            doc.definitions.insert(row_id, row);
            Geometry::Instance(row_id)
        };
        for i in 0..roots {
            let mut e = Entity::new("root", shape.clone(), None);
            e.placement = Transform::translation([0., i as f64 * 2., 0.]);
            doc.entities.insert(e.id, e);
        }
        let doc = Arc::new(doc);
        let mut times = Vec::new();
        for epoch in 0..6 {
            let start = Instant::now();
            let scene = Scene::capture(doc.clone(), epoch + 1, &Limits::default()).unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(scene.objects.len(), roots * copies);
            if epoch > 0 {
                times.push(ms);
            }
        }
        times.sort_by(f64::total_cmp);
        println!(
            "LAMYNUS_SCALE roots={roots} copies={copies} median_ms={:.2} samples={times:?}",
            times[2]
        );
    }
}
