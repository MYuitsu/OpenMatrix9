// SPDX-License-Identifier: LGPL-2.1-or-later
//! A degree-1 NURBS (a polygon as add-ons create it) is drawn through its exact corners:
//! uniform display samples alone would land beside a kink and cut the corner.
use lamynus_core::{
    budget::Limits,
    geometry::{Curve, Geometry, NurbsCurve},
    model::{Document, Entity},
};
use lamynus_scene::scene::{RenderBuffers, Scene};
use std::sync::Arc;

#[test]
fn degree_one_interior_wires_keep_rational_kinks_without_oversampling() {
    use lamynus_scene::scene::PreparedBrepBuffers;
    let limits = Limits::default();
    let poles = vec![[0., 0., 0.], [2., 0., 0.], [2., 3., 0.], [5., 3., 0.]];
    let curve = Curve::Nurbs(NurbsCurve {
        degree: 1, poles: poles.clone(), weights: vec![1., 2., 0.5, 1.],
        knots: vec![0., 0., 0.21, 0.73, 1., 1.], domain: [0., 1.],
        periodic: false, reversed: false, seam: None,
    });
    let (lines, _) = PreparedBrepBuffers::sample_interior_curves(&[curve.clone()], &limits, |_, _| Ok(())).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].len(), 4);
    for (point, expected) in lines[0].iter().zip(&poles) {
        assert!((0..3).all(|axis| (point[axis] - expected[axis]).abs() < 1e-10));
    }
    for index in 0..=100 {
        let point = lamynus_core::curve_ops::point_at(&curve, index as f64 / 100., &limits).unwrap();
        let distance = lines[0].windows(2).map(|segment| {
            let d = std::array::from_fn::<_, 3, _>(|i| segment[1][i] - segment[0][i]);
            let v = std::array::from_fn::<_, 3, _>(|i| point[i] - segment[0][i]);
            let t = (0..3).map(|i| d[i] * v[i]).sum::<f64>() / (0..3).map(|i| d[i] * d[i]).sum::<f64>();
            (0..3).map(|i| (v[i] - t.clamp(0., 1.) * d[i]).powi(2)).sum::<f64>().sqrt()
        }).fold(f64::INFINITY, f64::min);
        assert!(distance < 1e-9, "sample must remain on the exact polyline: {distance}");
    }
    let Curve::Nurbs(mut reversed) = curve else { unreachable!() };
    reversed.reversed = true;
    let (lines, _) = PreparedBrepBuffers::sample_interior_curves(&[Curve::Nurbs(reversed)], &limits, |_, _| Ok(())).unwrap();
    assert!(lines[0].len() >= 257, "reversed parameterization keeps its conservative sampling");
}

#[test]
fn degree_one_nurbs_keeps_its_corners() {
    // Chord-length knots that no 1/256 step hits.
    let poles = vec![
        [0., 0., 0.],
        [7., 0., 0.],
        [7., 3., 0.],
        [0., 3., 0.],
        [0., 0., 0.],
    ];
    let knots = vec![0., 0., 0.35, 0.5, 0.85, 1., 1.];
    let curve = Curve::Nurbs(NurbsCurve {
        degree: 1,
        poles: poles.clone(),
        weights: vec![1.; 5],
        knots,
        domain: [0., 1.],
        periodic: false,
        reversed: false,
        seam: None,
    });
    let mut doc = Document::new("polygon");
    let entity = Entity::new("Polygon", Geometry::Curve(curve), doc.current_layer);
    doc.entities.insert(entity.id, entity);
    let scene = Scene::capture(Arc::new(doc), 1, &Limits::default()).unwrap();
    let RenderBuffers::Curve { points, parameters } = scene.objects[0].buffers.as_ref() else {
        panic!("curve");
    };
    for corner in &poles {
        assert!(
            points
                .iter()
                .any(|p| (0..3).all(|i| (p[i] - corner[i]).abs() < 1e-12)),
            "corner {corner:?} is drawn"
        );
    }
    assert!(parameters.windows(2).all(|w| w[0] < w[1]), "increasing");
}
