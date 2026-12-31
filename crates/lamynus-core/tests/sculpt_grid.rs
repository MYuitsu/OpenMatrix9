// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{
    budget::Limits,
    geometry::{Mesh, Transform},
    sculpt_grid::reconstruct,
    surface_kernel::evaluate,
};

fn grid() -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    for i in 0..4 {
        for j in 0..3 {
            mesh.vertices.push([i as f64, j as f64, 0.]);
            if i < 3 && j < 2 {
                let a = i * 3 + j;
                mesh.faces.push(vec![a, a + 3, a + 4, a + 1]);
            }
        }
    }
    mesh
}

#[test]
fn reordered_quads_keep_the_exact_grid_and_worst_cell() {
    let limits = Limits::default();
    let mut m = grid();
    m.faces.reverse();
    m.vertices[11][2] = 0.04;
    let fit = reconstruct(&m, Transform::identity(), &limits).unwrap();
    assert_eq!(fit.surface.size, [4, 3]);
    assert_eq!(fit.surface.poles, m.vertices);
    assert_eq!(fit.worst_cell, [2, 1]);
    assert_eq!(fit.bound_mm, 0.01);
    let center = evaluate(&fit.surface, 5. / 6., 0.75, &limits).unwrap();
    assert!((center[2] - 0.01).abs() < 1e-12);
    let scaled = reconstruct(&m, Transform::scale([1., 1., 2.]).unwrap(), &limits).unwrap();
    assert_eq!(scaled.bound_mm, 0.02);
}
#[test]
fn triangle_pairs_fit_and_control_point_remains_editable() {
    let limits = Limits::default();
    let mut m = grid();
    m.faces = m
        .faces
        .iter()
        .flat_map(|f| [vec![f[0], f[1], f[2]], vec![f[0], f[2], f[3]]])
        .collect();
    let mut fit = reconstruct(&m, Transform::identity(), &limits).unwrap();
    assert_eq!(fit.bound_mm, 0.);
    fit.surface.poles[4][2] = 1.;
    assert!((evaluate(&fit.surface, 1. / 3., 0.5, &limits).unwrap()[2] - 1.).abs() < 1e-12);
    m.faces[1].reverse();
    assert!(reconstruct(&m, Transform::identity(), &limits).is_err());
}
#[test]
fn holes_folds_duplicates_and_loose_vertices_are_refused() {
    for case in 0..4 {
        let mut m = grid();
        match case {
            0 => {
                m.faces.remove(2);
            }
            1 => m.vertices[4] = [2.5, 1., 0.],
            2 => m.faces.push(m.faces[0].clone()),
            _ => m.vertices.push([7.; 3]),
        }
        assert!(
            reconstruct(&m, Transform::identity(), &Limits::default()).is_err(),
            "{case}"
        );
    }
}
