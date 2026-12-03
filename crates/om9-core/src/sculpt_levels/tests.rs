// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use std::collections::BTreeSet;

fn sheet(n: usize) -> Mesh {
    let vertices = (0..n * n)
        .map(|i| [(i % n) as f64, (i / n) as f64, 0.])
        .collect::<Vec<_>>();
    let mut faces = vec![];
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let a = (y * n + x) as u32;
            faces.push(vec![a, a + 1, a + 1 + n as u32, a + n as u32]);
        }
    }
    Mesh {
        vertices,
        faces,
        normals: vec![[0., 0., 1.]; n * n],
        colors: vec![[30, 60, 90, 255]; n * n],
        corner_uvs: vec![],
    }
}

#[test]
fn shared_midpoints_preserve_shape_and_face_corner_uv_seams() {
    let mut src = sheet(3);
    for (i, f) in src.faces.iter().enumerate() {
        src.corner_uvs.extend(f.iter().map(|_| [i as f64, 0.]));
    }
    let (fine, _) = subdivide(&src, false, &Limits::default(), &Cancellation::default()).unwrap();
    assert_eq!(fine.vertices.len(), 25);
    assert_eq!(triangles(&fine).unwrap().len(), 32);
    assert_eq!(&fine.vertices[..9], &src.vertices);
    assert!(fine.vertices.iter().all(|p| p[2] == 0.));
    for (i, uv) in fine.corner_uvs.chunks(16).enumerate() {
        assert!(uv.iter().all(|p| *p == [i as f64, 0.]));
    }
    assert!(fine.normals.iter().all(|&n| n == [0., 0., 1.]));
}

#[test]
fn detail_rotates_with_a_coarse_face_and_survives_level_serialization() {
    let src = sheet(3);
    let limits = Limits::default();
    let (mut fine, _) = subdivide(&src, false, &limits, &Cancellation::default()).unwrap();
    let last = fine.vertices.len() - 1;
    fine.vertices[last][2] = 0.125;
    let stack = Levels {
        lower: vec![Level {
            mesh: src.clone(),
            rounded: false,
            imported: vec![],
        }],
    };
    let mut loaded = Levels::decode(Some(&stack.encode().unwrap()), &limits).unwrap();
    let mut rotated = src;
    let transform = |[x, y, z]: Point3| [2. + x, -z, y];
    for p in &mut rotated.vertices {
        *p = transform(*p);
    }
    let result = loaded.propagate(&fine, 0, rotated, &limits).unwrap();
    for (&p, &q) in fine.vertices.iter().zip(&result.vertices) {
        assert_eq!(transform(p), q);
    }
}

#[test]
fn dynamic_splits_shared_edge_and_collapses_only_interior_patch() {
    let src = dynamic_triangles(&sheet(5)).unwrap();
    let limits = Limits::default();
    let interior = edge(6, 7);
    let split = remesh_patch(
        &src,
        &src.vertices,
        &BTreeSet::from([interior]),
        0.3,
        &limits,
    )
    .unwrap()
    .unwrap();
    assert_eq!(split.vertices.len(), src.vertices.len() + 1);
    assert_eq!(split.faces.len(), src.faces.len() + 2);
    assert_eq!(split.vertices.last().unwrap(), &[1.5, 1., 0.]);
    let collapsed = remesh_patch(
        &src,
        &src.vertices,
        &BTreeSet::from([interior]),
        2.,
        &limits,
    )
    .unwrap()
    .unwrap();
    assert_eq!(collapsed.faces.len(), src.faces.len() - 2);
    assert_eq!(collapsed.vertices.len(), src.vertices.len() - 1);
    for &p in &src.vertices {
        if p[0] == 0. || p[1] == 0. || p[0] == 4. || p[1] == 4. {
            assert!(collapsed.vertices.contains(&p));
        }
    }
    assert!(
        remesh_patch(&src, &src.vertices, &BTreeSet::from([(0, 1)]), 2., &limits)
            .unwrap()
            .is_none()
    );
    assert!(collapsed.normals.iter().all(|n| n[2] > 0.99));
}

#[test]
fn imported_detail_binds_to_its_own_side_of_a_thin_wall() {
    let mut src = sheet(9);
    let mut back = src.clone();
    for p in &mut back.vertices {
        p[2] = -0.05;
    }
    for f in &mut back.faces {
        f.reverse();
        for id in f {
            *id += 81;
        }
    }
    src.vertices.extend(back.vertices);
    src.faces.extend(back.faces);
    src.normals.extend(back.normals);
    src.colors.extend(back.colors);
    let limits = Limits::default();
    let low = coarse_level(&src, 180, &limits, &Cancellation::default()).unwrap();
    assert!(triangles(&low.mesh).unwrap().len() < 256);
    for (i, b) in low.imported.iter().enumerate() {
        assert!(
            b.ids
                .iter()
                .all(|&v| low.mesh.vertices[v as usize][2] == src.vertices[i][2])
        );
    }
}

#[test]
fn mirrored_dynamic_edits_agree_at_the_seam_and_on_both_sides() {
    let mut src = sheet(15);
    for p in &mut src.vertices {
        p[0] -= 7.;
    }
    let src = dynamic_triangles(&src).unwrap();
    let mut patch = BTreeSet::new();
    for f in &src.faces {
        for k in 0..3 {
            let a = f[k];
            let b = f[(k + 1) % 3];
            let m = mul(add(src.vertices[a as usize], src.vertices[b as usize]), 0.5);
            if (m[0].abs() - 2.).powi(2) + (m[1] - 7.).powi(2) < 7. {
                patch.insert(edge(a, b));
            }
        }
    }
    for target in [0.5, 2.] {
        let out = remesh_mirrored_patch(
            &src,
            &src.vertices,
            &patch,
            target,
            &Limits::default(),
            [true, false, false],
        )
        .unwrap()
        .unwrap();
        let key = |p: Point3| p.map(|v| (v * 1e6).round() as i64);
        let points: BTreeSet<_> = out.vertices.iter().copied().map(key).collect();
        for &[x, y, z] in &out.vertices {
            assert!(
                points.contains(&key([-x, y, z])),
                "unpaired point at {target} mm"
            );
        }
        let faces: BTreeSet<_> = out
            .faces
            .iter()
            .map(|f| {
                let mut p = f
                    .iter()
                    .map(|&v| key(out.vertices[v as usize]))
                    .collect::<Vec<_>>();
                p.sort();
                p
            })
            .collect();
        for face in &faces {
            let mut flipped = face.iter().map(|&[x, y, z]| [-x, y, z]).collect::<Vec<_>>();
            flipped.sort();
            assert!(faces.contains(&flipped), "unpaired triangle at {target} mm");
        }
    }
}
