// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{budget::Limits, geometry::Transform};
use lamynus_kernel::brep::{box_brep, sphere_brep, world_x_bounds};

#[test]
fn affine_x_bounds_preserve_analytic_sphere_and_box() {
    let limits = Limits::default();
    let sphere = sphere_brep(2., 0.5, &limits).unwrap();
    let cube = box_brep([2., 3., 4.], 0.5, &limits).unwrap();
    for row in [[1.,2.,-3.,5.], [-1.,0.,0.,-2.], [0.,0.,1.,3.]] {
        let mut transform = Transform::identity();
        // Retain an invertible affine matrix for each requested X direction.
        transform.0 = match row {
            [0.,0.,1.,3.] => [row,[0.,1.,0.,0.],[1.,0.,0.,0.],[0.,0.,0.,1.]],
            _ => [row,[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]],
        };
        let r = (row[0]*row[0] + row[1]*row[1] + row[2]*row[2]).sqrt() * 2.;
        let bounds = world_x_bounds(&sphere, &transform, &limits).unwrap();
        assert!((bounds[0] - (row[3] - r)).abs() < 1e-5, "{bounds:?}");
        assert!((bounds[1] - (row[3] + r)).abs() < 1e-5, "{bounds:?}");
        let extents = [2.,3.,4.];
        let lo = row[3] + (0..3).map(|i| (row[i] * extents[i]).min(0.)).sum::<f64>();
        let hi = row[3] + (0..3).map(|i| (row[i] * extents[i]).max(0.)).sum::<f64>();
        let bounds = world_x_bounds(&cube, &transform, &limits).unwrap();
        assert!((bounds[0] - lo).abs() < 1e-5, "{bounds:?} vs {lo}");
        assert!((bounds[1] - hi).abs() < 1e-5, "{bounds:?} vs {hi}");
    }
}
