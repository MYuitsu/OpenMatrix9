// SPDX-License-Identifier: LGPL-2.1-or-later
//! Core geometry tests for M07 Cutters (`CutToFingerRail`, `PlaneAndCube`, `QuadFlip`,
//! `BooleanBuilder`).

use lamynus_core::{
    cutters::{
        boolean_builder::{
            AutoAdjust, BooleanBuilderOp, BooleanBuilderParams, check_solid,
            execute as execute_boolean_builder,
        },
        finger_rail::{
            FingerRailCutterParams, build_finger_cylinder_from_circle,
            build_finger_cylinder_from_curve, cut_targets_with_cylinder,
        },
        plane_cube::{
            CutterQuad, PlaneCubeKind, PlaneCubeParams, box_bounds, build_boolean_cutter_solid,
            build_plane_cube, closed_box,
        },
        quad_flip::{QuadFlipParams, quad_flip_mesh},
        solid, volume_mm3,
    },
    geometry::Mesh,
    mesh_csg::CsgOptions,
    settings::{inspect_solid, triangulate_mesh},
};

#[test]
fn finger_rail_extrudes_circle_and_curve_and_cuts_shank() {
    let params = FingerRailCutterParams::default();
    let cyl = build_finger_cylinder_from_circle(
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        8.5,
        &params,
    )
    .expect("circular finger rail cylinder");
    let tri_cyl = triangulate_mesh(&cyl).unwrap();
    let report = inspect_solid(&tri_cyl).unwrap();
    assert!(report.closed);
    assert!(report.volume_mm3 > 1000.0);

    // Non-circular closed curve extrusion
    let pts = vec![
        [-8.0, 0.0, -8.0],
        [8.0, 0.0, -8.0],
        [8.0, 0.0, 8.0],
        [-8.0, 0.0, 8.0],
    ];
    let prism =
        build_finger_cylinder_from_curve(&pts, [0.0, 1.0, 0.0], &params).expect("curve extrusion");
    assert!(inspect_solid(&triangulate_mesh(&prism).unwrap()).unwrap().closed);

    // Cut a shank block centered at origin
    let shank = closed_box([-12.0, -4.0, -12.0], [12.0, 4.0, 12.0]).unwrap();
    let cut = cut_targets_with_cylinder(&[shank], &cyl, false, CsgOptions::default())
        .expect("cut shank");
    assert_eq!(cut.results.len(), 1);
    assert!(cut.total_removed_mm3 > 100.0);
    assert!(inspect_solid(&cut.results[0]).unwrap().closed);
}

#[test]
fn plane_and_cube_builds_all_21_f4_shapes() {
    let mut kinds = Vec::new();
    kinds.extend(PlaneCubeKind::PLANES);
    kinds.extend(PlaneCubeKind::HALF_CUBES);
    for q in CutterQuad::ALL {
        kinds.push(PlaneCubeKind::QuarterX(q));
        kinds.push(PlaneCubeKind::QuarterY(q));
        kinds.push(PlaneCubeKind::QuarterZ(q));
    }
    assert_eq!(kinds.len(), 21);

    for kind in kinds {
        let params = PlaneCubeParams {
            kind,
            size_mm: 20.0,
            plane_thickness_mm: 0.1,
            offset_mm: [0.0; 3],
        };
        let body = build_plane_cube(&params).expect(kind.label());
        assert!(!body.mesh.vertices.is_empty());
        assert!(!body.mesh.faces.is_empty());
        if kind.is_plane() {
            assert!(!body.is_solid);
            let slab = build_boolean_cutter_solid(&params).unwrap();
            assert!(inspect_solid(&triangulate_mesh(&slab).unwrap()).unwrap().closed);
        } else {
            assert!(body.is_solid);
            assert!(body.volume_mm3 > 100.0);
            let (min, max) = box_bounds(&params);
            assert!(min[0] < max[0] && min[1] < max[1] && min[2] < max[2]);
        }
    }
}

#[test]
fn quad_flip_splits_at_f4_mirrors_and_joins() {
    // Symmetric box crossing F4 axes (-4..+8, -3..+6, 0..+5)
    let src = closed_box([-4.0, -3.0, 0.0], [8.0, 6.0, 5.0]).unwrap();

    // Split to Q1 (+X=+8, +Y=+6, Z=+5 => q1 volume 8*6*5 = 240), mirrored to 4 quadrants = 960
    let split = quad_flip_mesh(
        &src,
        &QuadFlipParams {
            quadrant: CutterQuad::Q1,
            split_at_f4: true,
            join_solid: false,
        },
        CsgOptions::default(),
    )
    .expect("quad flip split");
    assert_eq!(split.meshes.len(), 4);
    assert!(!split.joined);
    assert!((split.total_volume_mm3 - 960.0).abs() < 2.0);

    // Join into single watertight solid
    let joined = quad_flip_mesh(
        &src,
        &QuadFlipParams {
            quadrant: CutterQuad::Q1,
            split_at_f4: true,
            join_solid: true,
        },
        CsgOptions::default(),
    )
    .expect("quad flip joined");
    assert_eq!(joined.meshes.len(), 1);
    assert!(joined.joined);
    assert!(inspect_solid(&joined.meshes[0]).unwrap().closed);
    assert!(joined.total_volume_mm3 > 900.0);
}

#[test]
fn boolean_builder_checks_watertight_ops_and_one_by_one_recovery() {
    let base = closed_box([-5.0, -5.0, -5.0], [5.0, 5.0, 5.0]).unwrap();
    let hit = closed_box([-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]).unwrap();
    // An engulfing cutter annihilates `base` (`Base - Big = empty`), causing Difference to fail so OneByOne keeps it.
    let engulf = closed_box([-10.0, -10.0, -10.0], [10.0, 10.0, 10.0]).unwrap();

    assert!(check_solid("base", &base).watertight);

    // Open single quad mesh fails watertight check
    let open_mesh = Mesh {
        vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        faces: vec![vec![0, 1, 2]],
        normals: Vec::new(),
        colors: Vec::new(),
        corner_uvs: Vec::new(),
    };
    assert!(!check_solid("open", &open_mesh).watertight);

    // Difference
    let diff = execute_boolean_builder(
        &[("Base".into(), base.clone())],
        &[("Cut".into(), hit.clone())],
        &BooleanBuilderParams {
            op: BooleanBuilderOp::Difference,
            ..Default::default()
        },
        CsgOptions::default(),
    )
    .expect("difference");
    let diff_vol = volume_mm3(&diff.results[0]).unwrap();
    assert!((diff_vol - (1000.0 - 64.0)).abs() < 2.0);

    // Union
    let side = closed_box([4.0, -2.0, -2.0], [8.0, 2.0, 2.0]).unwrap();
    let uni = execute_boolean_builder(
        &[("Base".into(), base.clone())],
        &[("Add".into(), side)],
        &BooleanBuilderParams {
            op: BooleanBuilderOp::Union,
            ..Default::default()
        },
        CsgOptions::default(),
    )
    .expect("union");
    assert!(volume_mm3(&uni.results[0]).unwrap() > 1030.0);

    // Intersection
    let inter = execute_boolean_builder(
        &[("Base".into(), base.clone())],
        &[("Inner".into(), hit.clone())],
        &BooleanBuilderParams {
            op: BooleanBuilderOp::Intersection,
            ..Default::default()
        },
        CsgOptions::default(),
    )
    .expect("intersection");
    assert!((volume_mm3(&inter.results[0]).unwrap() - 64.0).abs() < 2.0);

    // One-by-one keeps working even when one cutter fails (empty result), leaving the failed cutter behind.
    let ob1 = execute_boolean_builder(
        &[("Base".into(), base.clone())],
        &[("EngulfFail".into(), engulf), ("Hit".into(), hit.clone())],
        &BooleanBuilderParams {
            op: BooleanBuilderOp::Difference,
            one_by_one: true,
            auto_obj1: AutoAdjust {
                scale_enabled: true,
                scale_factor: 1.001,
                move_enabled: false,
                move_mm: [0.0; 3],
            },
            ..Default::default()
        },
        CsgOptions::default(),
    )
    .expect("one by one");
    assert!(ob1.succeeded_cutter_indices.contains(&1));
    assert!(ob1.failed_cutters.iter().any(|(idx, _)| *idx == 0));

    // Also test solid() helper directly for smoke parity
    let _ = solid(base.vertices, base.faces).unwrap();
}
