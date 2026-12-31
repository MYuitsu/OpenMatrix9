// SPDX-License-Identifier: LGPL-2.1-or-later
#![cfg(feature = "3dm-brep")]
use lamynus_core::{budget::Limits, geometry::{Curve, NurbsCurve, Transform}};
use lamynus_kernel::measurement::{curve_source_bounds, curve_source_bounds_supported};

#[test]
fn quadratic_curve_bounds_use_source_extrema_after_affine_transform() {
    let curve = Curve::Nurbs(NurbsCurve { degree: 2, poles: vec![[0.,0.,0.],[5.,1.,0.],[-2.,2.,0.]],
        weights: vec![1.,1.,1.], knots: vec![0.,0.,0.,1.,1.,1.], domain: [0.,1.],
        periodic: false, reversed: false, seam: None });
    let transform = Transform([[2.,0.,0.,1.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]);
    let bounds = curve_source_bounds(&curve, transform, &Limits::default()).unwrap();
    assert!((bounds[0] - (-3.)).abs() < 1e-5, "{bounds:?}");
    assert!((bounds[3] - (1. + 25./6.)).abs() < 1e-5, "{bounds:?}");
    assert!(curve_source_bounds_supported(&curve));
}

#[test]
fn rational_trimmed_curve_bounds_respect_domain_and_weights() {
    let curve = Curve::Nurbs(NurbsCurve { degree: 2, poles: vec![[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
        weights: vec![1.,std::f64::consts::FRAC_1_SQRT_2,1.], knots: vec![0.,0.,0.,1.,1.,1.],
        domain: [0.,0.5], periodic: false, reversed: false, seam: None });
    let bounds = curve_source_bounds(&curve, Transform::identity(), &Limits::default()).unwrap();
    assert!((bounds[0]-std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-5, "{bounds:?}");
    assert!((bounds[3]-1.).abs() < 1e-5, "{bounds:?}");
    assert!(bounds[1].abs() < 1e-5, "{bounds:?}");
    assert!((bounds[4]-std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-5, "{bounds:?}");
}
