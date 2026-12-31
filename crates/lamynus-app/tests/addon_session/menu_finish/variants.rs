// SPDX-License-Identifier: LGPL-2.1-or-later
//! The variant, not just the parent Box/Sphere command, must be repeatable.
use super::*;

fn check_volume(c: &Controller, expected: f64) {
    let actual = volume(c).unwrap();
    eprintln!(
        "measured {:?} {actual:.9} expected {expected:.9}",
        c.recent().back()
    );
    // The egui position is f32. Use the same relative bound as the nine
    // primary Solid icons, then check the generated shape and placement.
    assert!((actual - expected).abs() < expected * 1e-4);
}

fn box_case(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance(cmd);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            w.point(r, [0.; 3]);
            if matches!(slot, 34 | 37) {
                w.point(r, [4., 3., 0.]);
            } else {
                w.point(r, [4., 0., 0.]);
                w.app.controller.submit("3").unwrap();
            }
            assert!(w.app.controller.document().entities.is_empty());
            w.app.controller.submit("5").unwrap();
        },
        |c| {
            let expected = if slot == 37 { 240. } else { 60. };
            check_volume(c, expected);
        },
    );
}

#[test]
fn diagonal() {
    box_case(34, "_Box _Diagonal");
}
#[test]
fn three_point() {
    box_case(35, "_Box _3Point");
}
#[test]
fn vertical() {
    box_case(36, "_Box _Vertical");
}
#[test]
fn center() {
    box_case(37, "_Box _Center");
}

fn sphere_case(slot: usize, cmd: &str, n: usize) {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance(cmd);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            if slot == 42 {
                w.app.controller.submit("Point").unwrap();
            }
            for p in [
                [2., 0., 0.],
                [-2., 0., 0.],
                [0., 2., 0.],
                [0., 0., 2.],
                [0., -2., 0.],
            ]
            .into_iter()
            .take(n)
            {
                assert!(w.app.controller.document().entities.is_empty());
                if p[2] != 0. && r != Route::Cmd {
                    w.click(
                        w.view_point(ViewId::ThroughFinger, p),
                        PointerButton::Primary,
                    );
                } else {
                    w.point(r, p);
                }
            }
            if slot == 43 {
                w.enter(r);
            }
        },
        |c| {
            check_volume(c, 32. * std::f64::consts::PI / 3.);
            let e = c.document().entities.values().next().unwrap();
            near(e.placement.point([0.; 3]).unwrap(), [0.; 3], 0.0001);
        },
    );
}
#[test]
fn diameter() {
    sphere_case(38, "_Sphere _2Point", 2);
}
#[test]
fn circle() {
    sphere_case(39, "_Sphere _3Point", 3);
}
#[test]
fn four() {
    sphere_case(40, "_Sphere _4Point", 4);
}
#[test]
fn tangent_points() {
    sphere_case(42, "_Sphere _Tangent", 3);
}
#[test]
fn fit() {
    sphere_case(43, "_Sphere _FitPoints", 5);
}

#[test]
fn around() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("around");
    line(&mut doc, [-4., 1., 0.], [4., 1., 0.]);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 40),
        "_Sphere _AroundCurve",
        |w, r| {
            if r == Route::Cmd {
                w.app.controller.submit("Path=input.Edge1@2,1,0").unwrap();
            } else {
                w.app.set_object_snaps_enabled(false);
                w.point(r, [-1., 1., 0.]);
                w.point(r, [2., 1., 0.]);
            }
            w.app.controller.submit("2").unwrap();
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            near(e.placement.point([0.; 3]).unwrap(), [2., 1., 0.], 0.001);
            let Geometry::Brep(body) = &e.geometry else {
                panic!("expected sphere")
            };
            let m = lamynus_kernel::creation::measure(body, &Limits::default()).unwrap();
            assert!(m.closed && m.naked_edges == 0 && m.solids == 1);
            assert!((m.volume_mm3 - 32. * std::f64::consts::PI / 3.).abs() < 1e-6);
        },
    );
}
