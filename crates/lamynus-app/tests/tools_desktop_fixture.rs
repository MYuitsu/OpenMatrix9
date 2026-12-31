// SPDX-License-Identifier: LGPL-2.1-or-later
//! Small, source-only document for the Tools desktop input checks.
use lamynus_addon_geom::mesh::{self, Frame};
use lamynus_app::session::Controller;
use lamynus_core::{
    budget::Limits,
    geometry::{Curve, Geometry, Mesh, NurbsSurface},
    model::{Document, Entity},
};

#[test]
fn tools_curved_four_rail_sources_round_trip() {
    four_rail_fixture("curved-four.lamx", |y, z| vec![[-10., y, z], [0., y, z + 4.], [10., y, z]]);
}

#[test]
fn tools_hairpin_four_rail_sources_round_trip() {
    four_rail_fixture("hairpin.lamx", |y, z| vec![[-8., y, z - 8.], [24., y, z], [-8., y, z + 8.]]);
}

fn four_rail_fixture(filename: &str, poles: impl Fn(f64, f64) -> Vec<[f64; 3]>) {
    use lamynus_core::geometry::NurbsCurve;
    let mut doc = Document::with_template_tolerance("Curved Four Rail");
    for (name, y, z) in [("Top", 3., 0.), ("Bottom", -3., 0.), ("Upper", 3., 3.), ("Lower", -3., 3.)] {
        let rail = Curve::Nurbs(NurbsCurve {
            degree: 2,
            poles: poles(y, z),
            weights: vec![1.; 3],
            knots: vec![0., 0., 0., 1., 1., 1.],
            domain: [0., 1.],
            periodic: false,
            reversed: y < 0.,
            seam: None,
        });
        let item = Entity::new(name, Geometry::Curve(rail), None);
        doc.entities.insert(item.id, item);
    }
    let output = std::env::var_os("LAMYNUS_TOOLS_FIXTURE_DIR");
    let path = match &output {
        Some(dir) => std::path::PathBuf::from(dir).join(filename),
        None => std::env::temp_dir().join(format!("lamynus-four-{}.lamx", uuid::Uuid::new_v4())),
    };
    assert!(!path.exists());
    let c = Controller::new(doc.clone(), Limits::default()).unwrap();
    c.save_archive_for_batch(&path).unwrap();
    let reopened = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
    assert_eq!(reopened.document().entities, doc.entities);
    if output.is_none() { std::fs::remove_file(path).unwrap(); }
}

#[test]
fn tools_desktop_sources_round_trip() {
    let mut doc = Document::with_template_tolerance("Tools input");
    let mut put = |name, geometry| {
        let item = Entity::new(name, geometry, None);
        doc.entities.insert(item.id, item);
    };
    let mesh = |m: mesh::Mesh| {
        Geometry::Mesh(Mesh {
            vertices: m.vertices,
            faces: m.triangles.into_iter().map(|t| t.to_vec()).collect(),
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        })
    };
    let band =
        mesh::torus(10., 1., 48, 12).placed(&Frame::new([0.; 3], [0., -1., 0.], [1., 0., 0.]));
    put("Band", mesh(band));
    put("Block", mesh(mesh::cuboid([-6., -5., -2.], [6., 5., 0.])));
    put("Cutter", mesh(mesh::cuboid([2., -2., -3.], [8., 2., 1.])));
    let mut open = mesh::cuboid([-2., -2., -2.], [2., 2., 0.]);
    open.triangles.pop();
    put("Open", mesh(open));
    put(
        "Rail",
        Geometry::Curve(lamynus_core::ring_size::front_rail([0.; 3], 18.).unwrap()),
    );
    for (name, x) in [("Outline", 0.), ("Overlap", 2.)] {
        put(
            name,
            Geometry::Curve(Curve::Circle {
                center: [x, 0., 0.],
                x: [1., 0., 0.],
                y: [0., 1., 0.],
                radius: 2.,
                domain: [0., std::f64::consts::TAU],
                angle_domain: None,
            }),
        );
    }
    put(
        "Sheet",
        Geometry::Surface(NurbsSurface {
            degree: [1, 1],
            size: [2, 2],
            poles: vec![[-6., -5., 0.], [-6., 5., 0.], [6., -5., 0.], [6., 5., 0.]],
            weights: vec![1.; 4],
            knots: [vec![0., 0., 1., 1.], vec![0., 0., 1., 1.]],
            domain: [[0., 1.]; 2],
            periodic: [false, false],
            reversed: false,
        }),
    );
    for (name, start, end) in [
        ("Top", [-5., 3., 0.], [5., 3., 0.]),
        ("Bottom", [-5., -3., 0.], [5., -3., 0.]),
        ("Upper", [-5., 3., 3.], [5., 3., 3.]),
        ("Lower", [-5., -3., 3.], [5., -3., 3.]),
        ("Shape", [-12., -1., 0.], [12., 5., 0.]),
        ("Side", [0., 1., -12.], [0., 3., 12.]),
    ] {
        put(
            name,
            Geometry::Curve(Curve::Line {
                start,
                end,
                domain: [0., 1.],
            }),
        );
    }
    let output = std::env::var_os("LAMYNUS_TOOLS_FIXTURE_DIR");
    let path = match &output {
        Some(dir) => std::path::PathBuf::from(dir).join("tools-input.lamx"),
        None => std::env::temp_dir().join(format!("lamynus-tools-{}.lamx", uuid::Uuid::new_v4())),
    };
    assert!(!path.exists());
    let c = Controller::new(doc, Limits::default()).unwrap();
    c.save_archive_for_batch(&path).unwrap();
    let c = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
    assert_eq!(c.document().entities.len(), 14);
    if output.is_none() {
        std::fs::remove_file(path).unwrap();
    }
}
