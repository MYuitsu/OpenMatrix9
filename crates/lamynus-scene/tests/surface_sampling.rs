// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, NurbsSurface},
    model::{Document, Entity},
};
use lamynus_scene::scene::{RenderBuffers, Scene};
use std::sync::Arc;

fn cylinder(radius: f64, swap: bool) -> NurbsSurface {
    let circle = [
        (1., 0.),
        (1., 1.),
        (0., 1.),
        (-1., 1.),
        (-1., 0.),
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (1., 0.),
    ];
    let mut poles = Vec::new();
    let mut weights = Vec::new();
    for k in 0..18 {
        let (i, j) = if swap { (k % 9, k / 9) } else { (k / 2, k % 2) };
        let (x, z) = circle[i];
        poles.push([x * radius, j as f64, z * radius]);
        weights.push(if i % 2 == 1 {
            std::f64::consts::FRAC_1_SQRT_2
        } else {
            1.
        });
    }
    let mut s = NurbsSurface {
        degree: [2, 1],
        size: [9, 2],
        poles,
        weights,
        knots: [
            vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.],
            vec![0., 0., 1., 1.],
        ],
        domain: [[0., 4.], [0., 1.]],
        periodic: [false; 2],
        reversed: false,
    };
    if swap {
        s.degree.swap(0, 1);
        s.size.swap(0, 1);
        s.knots.swap(0, 1);
        s.domain.swap(0, 1);
    }
    s
}

fn check_cylinder(radius: f64, swap: bool) -> usize {
    let limits = Limits::default();
    let mut doc = Document::new("revolved band");
    let scene = Scene::capture(Arc::new(doc.clone()), 1, &limits).unwrap();
    let e = Entity::new("band", Geometry::Surface(cylinder(radius, swap)), None);
    let id = e.id;
    let estimate = scene.update_usage(Some(&e)).unwrap();
    doc.entities.insert(id, e);
    let full = Scene::capture(Arc::new(doc.clone()), 2, &limits).unwrap();
    let updated = scene
        .update_owned(Arc::new(doc), 2, Some(id), &limits)
        .unwrap();
    let buffers = full.objects[0].buffers.as_ref();
    assert_eq!(buffers, updated.objects[0].buffers.as_ref());
    let RenderBuffers::Mesh {
        vertices,
        triangles,
        edges,
    } = buffers
    else {
        panic!("surface mesh")
    };
    assert_eq!(estimate.points, vertices.len() as u64);
    let check = |a: u32, b: u32| {
        let [x, _, z] = vertices[a as usize];
        let [u, _, w] = vertices[b as usize];
        let sag = (radius - (x + u).hypot(z + w) * 0.5).abs();
        assert!(sag <= 0.002, "R{radius} chord error {sag}");
    };
    for &([a, b, c], _) in triangles {
        check(a, b);
        check(b, c);
        check(c, a);
    }
    for &[a, b] in edges {
        check(a, b);
    }
    triangles.len()
}

#[test]
fn rational_surface_mesh_and_wires_follow_chord_tolerance_on_both_axes() {
    let band = check_cylinder(9., false);
    assert_eq!(band, check_cylinder(9., true));
    assert!(check_cylinder(1., false) < band);
}

#[test]
fn inflection_and_narrow_profile_corner_survive_sampling() {
    // The midpoint of this cubic lies on its chord. The quarter points do not.
    let mut poles = Vec::new();
    for (x, z) in [(0., 0.), (1., 2.), (2., -2.), (3., 0.)] {
        for (y, offset) in [(0., 0.), (0.01, 0.4), (1., 0.)] {
            poles.push([x, y, z + offset]);
        }
    }
    let s = NurbsSurface {
        degree: [3, 1],
        size: [4, 3],
        poles,
        weights: vec![1.; 12],
        knots: [
            vec![0., 0., 0., 0., 1., 1., 1., 1.],
            vec![0., 0., 0.01, 1., 1.],
        ],
        domain: [[0., 1.]; 2],
        periodic: [false; 2],
        reversed: false,
    };
    let mut doc = Document::new("curved strip");
    let e = Entity::new("strip", Geometry::Surface(s), None);
    doc.entities.insert(e.id, e);
    let scene = Scene::capture(Arc::new(doc), 1, &Limits::default()).unwrap();
    let RenderBuffers::Mesh {
        vertices,
        triangles,
        ..
    } = scene.objects[0].buffers.as_ref()
    else {
        panic!("surface mesh")
    };
    let grid = &vertices[..=triangles
        .iter()
        .flat_map(|(t, _)| t)
        .max()
        .copied()
        .unwrap() as usize];
    for sign in [-1., 1.] {
        assert!(
            grid.iter()
                .any(|[_, y, z]| (y - 0.01).abs() < 1e-8 && (z - 0.4) * sign > 0.55)
        );
    }
    let xs: Vec<_> = grid.iter().filter(|p| p[1] == 0.).map(|p| p[0]).collect();
    let (mut min, mut max) = (f64::INFINITY, 0.0_f64);
    for pair in xs.windows(2) {
        let width = pair[1] - pair[0];
        min = min.min(width);
        max = max.max(width);
    }
    assert!(
        min > 0. && max > 1.5 * min,
        "nonuniform curvature needs local refinement"
    );
}
