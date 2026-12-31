#![cfg(feature = "occt-brep")]

use lamynus_app::session::Controller;
use lamynus_core::budget::Limits;
use lamynus_core::geometry::Geometry;
use lamynus_core::model::{Document, Entity};

#[test]
fn interp_curve_on_surface_projects_points() {
    let mut doc = Document::new("interp on surface");
    let surface = lamynus_core::surface_kernel::plane(
        [-20.0, -20.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        40.0,
        40.0,
        &Limits::default(),
    )
    .unwrap();
    let surface = Entity::new("plane", Geometry::Surface(surface), None);
    let mut ids = vec![surface.id];
    doc.entities.insert(surface.id, surface);
    for point in [[-5.0, 0.0, 5.0], [0.0, 5.0, 5.0], [5.0, 0.0, 5.0]] {
        let entity = Entity::new("p", Geometry::Point(point), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    c.select_objects(&ids).unwrap();
    c.submit("InterpCrvOnSrf").unwrap();
    let curve = c
        .document()
        .entities
        .values()
        .find(|entity| entity.label == "InterpCrvOnSrf")
        .unwrap();
    let Geometry::Curve(lamynus_core::geometry::Curve::Nurbs(curve)) = &curve.geometry else {
        panic!("nurbs");
    };
    assert!(curve.poles.iter().all(|point| point[2].abs() < 1e-6));
}
