// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{budget::Limits, gem::{build_mesh, GemSpec}, transaction::Cancellation, Error};
use lamynus_kernel::brep::{from_mesh, from_mesh_cancellable_admitted, source_volume};

#[test]
fn admitted_gem_conversion_honors_refusal_and_cancellation() {
    let limits = Limits::default();
    let mesh = build_mesh(&GemSpec::round(4., 2.6).unwrap()).unwrap().mesh;
    let unchanged = mesh.clone();
    let cancel = Cancellation::default();
    let mut calls = 0;
    let refused = from_mesh_cancellable_admitted(&mesh, 0.05, &limits, &cancel, |_, pending| {
        calls += 1;
        assert!(pending > 0);
        Err(Error::Budget("fixture admission"))
    });
    assert!(matches!(refused, Err(Error::Budget("fixture admission"))));
    assert_eq!(calls, 1);
    assert_eq!(mesh, unchanged);

    let cancel = Cancellation::default();
    let canceled = from_mesh_cancellable_admitted(&mesh, 0.05, &limits, &cancel, |_, _| {
        cancel.cancel(); Ok(())
    });
    assert!(matches!(canceled, Err(Error::Canceled)));
    assert_eq!(mesh, unchanged);

    let cancel = Cancellation::default();
    let admitted = from_mesh_cancellable_admitted(&mesh, 0.05, &limits, &cancel, |_, _| Ok(())).unwrap();
    let ordinary = from_mesh(&mesh, 0.05, &limits).unwrap();
    let a = source_volume(&admitted, &limits).unwrap();
    let b = source_volume(&ordinary, &limits).unwrap();
    assert!((a - b).abs() < 1e-8 && a > 0.);
}

#[test]
fn admitted_finger_cut_matches_existing_cut_and_honors_cancel() {
    use lamynus_core::{geometry::Transform, settings::{bezel::{self, BezelParams}, head::GemGirdle}};
    use lamynus_kernel::gem::{cut_setting_with_finger_cylinder, cut_setting_with_finger_cylinder_cancellable_admitted};
    let limits = Limits::default();
    let spec = GemSpec::round(4., 2.6).unwrap();
    let girdle = GemGirdle::from_spec(&spec, &Transform::identity()).unwrap();
    let mesh = bezel::build(&girdle, &BezelParams { boolean: false, ..Default::default() }).unwrap().mesh;
    let placement = Transform::translation([0., 0., 8.5]);
    let cancel = Cancellation::default();
    let refused = cut_setting_with_finger_cylinder_cancellable_admitted(&mesh, placement, 8., 0.05, &limits, &cancel,
        |_, _| Err(Error::Budget("fixture finger admission")));
    assert!(matches!(refused, Err(Error::Budget("fixture finger admission"))));
    cancel.cancel();
    assert!(matches!(cut_setting_with_finger_cylinder_cancellable_admitted(&mesh, placement, 8., 0.05, &limits, &cancel,
        |_, _| Ok(())), Err(Error::Canceled)));
    let cancel = Cancellation::default();
    let mut admissions = 0;
    let result = cut_setting_with_finger_cylinder_cancellable_admitted(&mesh, placement, 8., 0.05, &limits, &cancel,
        |_, _| { admissions += 1; Ok(()) }).unwrap();
    assert!(admissions > 1);
    let ordinary = cut_setting_with_finger_cylinder(&mesh, placement, 8., 0.05, &limits).unwrap();
    let a = source_volume(&result, &limits).unwrap();
    let b = source_volume(&ordinary, &limits).unwrap();
    assert!(a > 0. && (a - b).abs() < 1e-7);
}
