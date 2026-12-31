#![cfg(feature = "occt-brep")]

use lamynus_app::session::Controller;
use lamynus_core::budget::Limits;
use lamynus_core::geometry::Geometry;
use lamynus_core::model::{Document, Entity};

#[test]
fn sweep2_builds_a_surface_from_profile_and_two_rails() {
    let mut doc = Document::new("sweep2");
    let curves = [
        ([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]),
        ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
        ([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]),
    ];
    let mut ids = Vec::new();
    for (start, end) in curves {
        let entity = Entity::new(
            "curve",
            Geometry::Curve(lamynus_core::geometry::Curve::Line {
                start,
                end,
                domain: [0.0, 1.0],
            }),
            None,
        );
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.select_objects(&ids).unwrap();
    c.submit("Sweep2").unwrap();
    assert!(c
        .document()
        .entities
        .values()
        .any(|entity| matches!(entity.geometry, Geometry::Surface(_))));
}
