// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::geometry::{Mesh, Transform};
use lamynus_scene::{
    camera::{Camera, Projection, Viewport},
    sculpt::{GroupMapping, MeshFrame},
};

fn square(width: f64, transform: Transform) -> MeshFrame {
    let h = width / 2.;
    MeshFrame::new(
        &Mesh {
            vertices: vec![[-h, -h, 0.], [h, -h, 0.], [h, h, 0.], [-h, h, 0.]],
            faces: vec![vec![0, 1, 2, 3]],
            colors: vec![],
            corner_uvs: vec![],
            normals: vec![],
        },
        transform,
    )
    .unwrap()
}

#[test]
fn mask_regions_cover_only_visible_skin_unless_through_is_selected() {
    use lamynus_scene::sculpt::{Brush, MaskRegion, MaskShape, Stroke};
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    for z in [0., -0.01] {
        let i = mesh.vertices.len() as u32;
        mesh.vertices.extend([
            [-1., -1., z],
            [1., -1., z],
            [1., 1., z],
            [-1., 1., z],
            [0., 0., z],
        ]);
        for j in 0..4 {
            mesh.faces.push(vec![i + j, i + (j + 1) % 4, i + 4]);
        }
    }
    let triangles = lamynus_core::sculpt_levels::triangles(&mesh).unwrap();
    let camera = Camera {
        eye: [0., 0., 10.],
        target: [0.; 3],
        up: [0., 1., 0.],
        projection: Projection::Orthographic {
            vertical_span_mm: 4.,
        },
        near_mm: 0.1,
        far_mm: 100.,
        revision: 1,
    };
    let viewport = Viewport {
        origin: [0.; 2],
        size: [200.; 2],
    };
    for through in [false, true] {
        for shape in [
            MaskShape::Lasso,
            MaskShape::Polyline,
            MaskShape::Line,
            MaskShape::Box,
        ] {
            let mut s = Stroke::new(
                &mesh,
                &triangles,
                Transform::identity(),
                camera.clone(),
                viewport,
                Brush::Mask,
                20.,
                0.1,
                [100.; 2],
            )
            .unwrap();
            let mut r = MaskRegion::new(shape, through, [75., 75.]);
            if matches!(shape, MaskShape::Lasso | MaskShape::Polyline) {
                r.extend([125., 75.]);
                r.extend([125., 125.]);
                r.extend([75., 125.]);
            } else if shape == MaskShape::Line {
                r.extend([75., 125.]);
            } else {
                r.extend([125., 125.]);
            }
            assert!(Stroke::mask_region(&mut [&mut s], &r, false).unwrap());
            let values = s.mask().unwrap();
            assert_eq!(values[4], 255);
            assert_eq!(values[9], if through { 255 } else { 0 });
            assert_eq!(values[0], 0);
            assert_eq!(values[1], if shape == MaskShape::Line { 255 } else { 0 });
            assert!(s.edited(&mesh).unwrap().is_none());
        }
    }
}

#[test]
fn mirrored_mask_has_single_seam_gain_and_protects_anchored_destinations() {
    use lamynus_scene::sculpt::{Brush, Stroke};
    let mesh = Mesh {
        vertices: vec![
            [-1., -1., 0.],
            [1., -1., 0.],
            [1., 1., 0.],
            [-1., 1., 0.],
            [0., 0., 0.],
        ],
        faces: vec![vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4]],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    let triangles = lamynus_core::sculpt_levels::triangles(&mesh).unwrap();
    let camera = Camera {
        eye: [0., 0., 10.],
        target: [0.; 3],
        up: [0., 1., 0.],
        projection: Projection::Orthographic {
            vertical_span_mm: 4.,
        },
        near_mm: 0.1,
        far_mm: 100.,
        revision: 1,
    };
    let start = [100.; 2];
    let stroke = |brush| {
        Stroke::new(
            &mesh,
            &triangles,
            Transform::identity(),
            camera.clone(),
            Viewport {
                origin: [0.; 2],
                size: [200.; 2],
            },
            brush,
            95.,
            0.5,
            start,
        )
        .unwrap()
        .with_mirror_axes([true, false, false])
        .unwrap()
    };
    let mut mask = stroke(Brush::Mask);
    assert!(mask.dab(start).unwrap());
    assert_eq!(mask.mask().unwrap()[4], 128);
    assert!(mask.enable_dynamic(&mesh, 0.1, Default::default()).is_err());
    let mut grab = stroke(Brush::Drag)
        .with_mask(Some(std::sync::Arc::new(vec![255, 0, 0, 0, 255])))
        .unwrap();
    grab.dab(start).unwrap();
    grab.advance([100., 120.], true).unwrap();
    let edited = grab.edited(&mesh).unwrap().unwrap();
    assert_eq!(edited.vertices[0], mesh.vertices[0]);
    assert_ne!(edited.vertices[1], mesh.vertices[1]);
    assert_eq!(edited.vertices[4], mesh.vertices[4]);
}

#[test]
fn local_sync_maps_five_mm_on_ten_fifteen_and_twenty_mm_petals() {
    let source = square(10., Transform::identity());
    let vp = Viewport {
        origin: [20., 70.],
        size: [800., 600.],
    };
    for projection in [
        Projection::Orthographic {
            vertical_span_mm: 30.,
        },
        Projection::Perspective {
            vertical_fov_rad: 0.8,
        },
    ] {
        let eye = Camera {
            eye: [0., 0., 40.],
            target: [0.; 3],
            up: [0., 1., 0.],
            projection,
            near_mm: 0.1,
            far_mm: 200.,
            revision: 1,
        };
        for width in [10., 15., 20.] {
            let target = square(
                width,
                Transform([
                    [0., -1., 0., 14.],
                    [1., 0., 0., -8.],
                    [0., 0., 1., 0.],
                    [0., 0., 0., 1.],
                ]),
            );
            for proportional in [true, false] {
                let mapped = source
                    .camera(target, &eye, GroupMapping::Sync { proportional })
                    .unwrap();
                let length = if proportional { width / 2. } else { 5. };
                for sign in [-1., 1.] {
                    let p = eye
                        .project([sign * 2.5, 0., 0.], vp)
                        .unwrap()
                        .unwrap()
                        .screen;
                    let ray = mapped.ray(p, vp).unwrap();
                    let t = -ray.origin[2] / ray.direction[2];
                    assert!((ray.origin[0] + ray.direction[0] * t - 14.).abs() < 1e-9);
                    assert!(
                        (ray.origin[1] + ray.direction[1] * t + 8. - sign * length / 2.).abs()
                            < 1e-9
                    );
                }
            }
        }
    }
}

#[test]
fn radial_turns_in_sectors_without_recentering_an_off_ring_member() {
    let source = square(2., Transform::translation([13., 2., 0.]));
    let eye = Camera {
        eye: [13., 2., 40.],
        target: [13., 2., 0.],
        up: [0., 1., 0.],
        projection: Projection::Orthographic {
            vertical_span_mm: 40.,
        },
        near_mm: 0.1,
        far_mm: 200.,
        revision: 1,
    };
    let mode = GroupMapping::Radial {
        center: [3., 2., 0.],
        axis: 2,
        sectors: 12,
    };
    for i in 0..12 {
        let (s, c) = (i as f64 * std::f64::consts::TAU / 12.).sin_cos();
        let target = square(2., Transform::translation([3. + 15. * c, 2. + 15. * s, 0.]));
        let mapped = source.camera(target, &eye, mode).unwrap();
        assert!((mapped.target[0] - 3. - 10. * c).abs() < 1e-9);
        assert!((mapped.target[1] - 2. - 10. * s).abs() < 1e-9);
        assert!((mapped.up[0] + s).abs() < 1e-9);
    }
    assert!(
        source
            .camera(square(2., Transform::translation([3., 2., 0.])), &eye, mode)
            .is_err()
    );
}
#[test]
fn face_paint_uses_polygon_ids_mirror_mask_and_real_edge_majorities() {
    use lamynus_scene::sculpt::{Brush, FaceMode, Stroke};
    use std::sync::Arc;
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    for y in 0..4 {
        for x in 0..4 {
            mesh.vertices.push([x as f64 - 1.5, y as f64 - 1.5, 0.]);
            let a = 4 * y + x;
            if x < 3 && y < 3 {
                mesh.faces.push(vec![a, a + 1, a + 5, a + 4]);
            }
        }
    }
    let tris = lamynus_core::sculpt_levels::triangles(&mesh).unwrap();
    let brush = |mode, ids, mirror, protected| {
        let mut s = Stroke::new(
            &mesh,
            &tris,
            Transform::identity(),
            Camera {
                eye: [0., 0., 10.],
                target: [0.; 3],
                up: [0., 1., 0.],
                projection: Projection::Orthographic {
                    vertical_span_mm: 4.,
                },
                near_mm: 0.1,
                far_mm: 100.,
                revision: 1,
            },
            Viewport {
                origin: [0.; 2],
                size: [200.; 2],
            },
            Brush::FaceSetPaint,
            8.,
            0.5,
            [100.; 2],
        )
        .unwrap()
        .with_mirror_axes([mirror, false, false])
        .unwrap()
        .with_mask(protected)
        .unwrap();
        s.set_face_ids(&mesh, Some(Arc::new(ids)), mode, 6).unwrap();
        s
    };
    let mut s = brush(FaceMode::New, vec![0; 9], true, None);
    assert!(s.dab([50., 100.]).unwrap());
    assert_eq!(s.face_ids().unwrap(), [0, 0, 0, 6, 0, 6, 0, 0, 0]);
    assert!(s.edited(&mesh).unwrap().is_none());
    let painted: Vec<_> = (0..16)
        .flat_map(|v| s.display_corners(v))
        .filter(|&(_, id)| id == 6)
        .collect();
    assert_eq!(painted.len(), 12);
    let mut mask = vec![0; 16];
    mask[5] = 255;
    let mut p = brush(FaceMode::New, vec![0; 9], true, Some(Arc::new(mask)));
    p.dab([50., 100.]).unwrap();
    assert_eq!(p.face_ids().unwrap(), [0, 0, 0, 0, 0, 6, 0, 0, 0]);
    let mut p = brush(
        FaceMode::Extend,
        vec![0, 0, 0, 3, 0, 0, 0, 0, 0],
        false,
        None,
    );
    p.dab([50., 100.]).unwrap();
    assert!(p.dab([100., 100.]).unwrap());
    assert_eq!(p.face_ids().unwrap()[4], 3);
    let mut p = brush(
        FaceMode::Extend,
        vec![0, 0, 0, 3, 0, 0, 0, 0, 0],
        false,
        None,
    );
    for x in [100., 50., 100.] {
        assert!(!p.dab([x, 100.]).unwrap());
    }
    let mut p = brush(FaceMode::Erase, vec![3; 9], false, None);
    assert!(p.dab([100., 100.]).unwrap());
    assert_eq!(p.face_ids().unwrap(), [3, 3, 3, 3, 0, 3, 3, 3, 3]);
    assert!(!p.dab([100., 100.]).unwrap());
    let mut p = brush(
        FaceMode::Smooth,
        vec![0, 3, 0, 3, 0, 3, 0, 2, 0],
        false,
        None,
    );
    assert!(p.dab([100., 100.]).unwrap());
    assert_eq!(p.face_ids().unwrap()[4], 3);
    let mut p = brush(
        FaceMode::Smooth,
        vec![0, 3, 0, 3, 0, 2, 0, 2, 0],
        false,
        None,
    );
    assert!(!p.dab([100., 100.]).unwrap());
}
#[test]
fn hidden_faces_receive_no_geometry_mask_or_set_edits() {
    use lamynus_scene::sculpt::{Brush, FaceMode, MaskRegion, MaskShape, Prepared, Stroke};
    use std::sync::Arc;
    let mesh = Mesh {
        vertices: vec![
            [-1., -1., 0.],
            [0., -1., 0.],
            [1., -1., 0.],
            [-1., 1., 0.],
            [0., 1., 0.],
            [1., 1., 0.],
        ],
        faces: vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4]],
        colors: vec![],
        normals: vec![],
        corner_uvs: vec![],
    };
    let triangles = lamynus_core::sculpt_levels::triangles(&mesh).unwrap();
    let prep = Arc::new(
        Prepared::visible(&mesh, &triangles, Transform::identity(), vec![false, true]).unwrap(),
    );
    let cam = Camera {
        eye: [0., 0., 10.],
        target: [0.; 3],
        up: [0., 1., 0.],
        projection: Projection::Orthographic {
            vertical_span_mm: 4.,
        },
        near_mm: 0.1,
        far_mm: 100.,
        revision: 1,
    };
    let vp = Viewport {
        origin: [0.; 2],
        size: [200.; 2],
    };
    let p = [75., 100.];
    assert_eq!(prep.visible_triangles(), 2);
    assert_eq!(prep.face_at(&cam, vp, p).unwrap(), Some(0));
    assert_eq!(prep.face_at(&cam, vp, [125., 100.]).unwrap(), None);
    let stroke = |brush| {
        Stroke::from_prepared(prep.clone(), cam.clone(), vp, brush, 100., 1., p)
            .unwrap()
            .with_mirror_axes([true, false, false])
            .unwrap()
    };
    let mut draw = stroke(Brush::Draw);
    assert!(draw.dab(p).unwrap());
    let edited = draw.edited(&mesh).unwrap().unwrap();
    assert_ne!(mesh.vertices[0], edited.vertices[0]);
    for &v in &mesh.faces[1] {
        assert_eq!(mesh.vertices[v as usize], edited.vertices[v as usize]);
    }
    let retained = draw.into_prepared();
    assert_eq!(retained.face_at(&cam, vp, [125., 100.]).unwrap(), None);
    let mut region = MaskRegion::new(MaskShape::Box, true, [1., 1.]);
    region.extend([199., 199.]);
    let mut mask = stroke(Brush::Mask);
    assert!(Stroke::mask_region(&mut [&mut mask], &region, false).unwrap());
    assert_eq!(mask.mask().unwrap().as_slice(), [255, 0, 0, 255, 0, 0]);
    let mut sets = stroke(Brush::FaceSetPaint);
    sets.set_face_ids(&mesh, Some(Arc::new(vec![1, 2])), FaceMode::New, 3)
        .unwrap();
    assert!(Stroke::mask_region(&mut [&mut sets], &region, false).unwrap());
    assert_eq!(sets.face_ids().unwrap(), [3, 2]);
    assert!(sets.display_corners(1).all(|(i, id)| i < 6 && id == 3));
}
