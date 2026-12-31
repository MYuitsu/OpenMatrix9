// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 2, Transform Tools. Pick the source after starting the command.
use super::*;

const O: Point3 = [0.; 3];
const END: Point3 = [2., 3., 4.];

enum Step {
    Click(Point3),
    Button(&'static str),
    Number(&'static str, &'static str),
    Type(&'static str),
}
use Step::{Button, Click, Number, Type};

fn transform(
    slot: usize,
    cmd: &str,
    steps: &[Step],
    check: impl Fn(&Document, &Controller, ObjectId),
) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let id = line(&mut doc, O, END);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", slot - 1),
        cmd,
        |w, r| {
            w.app.set_object_snaps_enabled(false);
            w.pick(r, &[id], ViewId::LookingDown, [1., 1.5, 2.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            for step in steps {
                assert_eq!(
                    w.app.controller.document().entities,
                    doc.entities,
                    "{cmd} committed early"
                );
                match step {
                    Click(p) => w.point(r, *p),
                    Button(name) | Number(name, _) => {
                        w.rest();
                        let rect = w
                            .app
                            .command_option_token_rect(name)
                            .unwrap_or_else(|| panic!("{cmd} {name} {r:?} {}", w.note()));
                        w.click(rect.center(), PointerButton::Primary);
                        if let Number(_, digits) = step {
                            assert_eq!(w.app.transcript.draft(), format!("{name}="));
                            w.frame(vec![Event::Text(digits.to_string())]);
                            assert_eq!(w.app.transcript.draft(), format!("{name}={digits}"));
                            w.frame(vec![Event::Key {
                                key: egui::Key::Enter,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers::NONE,
                            }]);
                            w.rest();
                        }
                    }
                    Type(text) => w
                        .app
                        .controller
                        .submit(text)
                        .unwrap_or_else(|e| panic!("{cmd} {text} {e:?} {}", w.note())),
                }
            }
        },
        |c| check(&doc, c, id),
    );
}

fn affine(slot: usize, cmd: &str, steps: &[Step], start: Point3, end: Point3) {
    transform(slot, cmd, steps, |doc, c, id| {
        // Both Orient commands default to Copy=Yes.
        let result = if matches!(slot, 5 | 6) {
            outputs(doc, c, 1)[0]
        } else {
            assert_eq!(c.document().entities.len(), 1);
            &c.document().entities[&id]
        };
        check_segment(result, start, end, 0.001);
    });
}

#[test]
fn scale() {
    affine(1, "Scale", &[Click(O), Type("2")], O, [4., 6., 8.]);
}

#[test]
fn scale_2d() {
    affine(2, "Scale2D", &[Click(O), Type("2")], O, [4., 6., 4.]);
}

#[test]
fn scale_1d() {
    affine(
        3,
        "Scale1D",
        &[Click(O), Click([0., 2., 0.]), Click([0., 4., 0.])],
        O,
        [2., 6., 4.],
    );
}

#[test]
fn scale_copy_after_selecting_source() {
    for (slot, command, end) in [
        (1, "Scale", [4., 6., 8.]),
        (2, "Scale2D", [4., 6., 4.]),
        (3, "Scale1D", [2., 6., 4.]),
    ] {
        transform(
            slot,
            command,
            &[
                Button("Copy"),
                Click(O),
                Click([0., 2., 0.]),
                Click([0., 4., 0.]),
            ],
            |doc, c, id| {
                assert_eq!(doc.entities[&id], c.document().entities[&id]);
                check_segment(outputs(doc, c, 1)[0], O, end, 0.001);
            },
        );
    }
}

#[test]
fn copy_with_preselection() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("Copy");
    let id = line(&mut doc, O, END);
    for (slot, cmd, end) in [
        (0, "Scale", [4., 6., 8.]),
        (1, "Scale2D", [4., 6., 4.]),
        (2, "Scale1D", [2., 6., 4.]),
        (6, "Rotate3D", [2., -4., 3.]),
    ] {
        exercise_with_setup(
            &f,
            &doc,
            (3, "Transform", slot),
            cmd,
            |w, r| {
                w.app.set_object_snaps_enabled(false);
                if !w.app.controller.selected().contains(&id) {
                    w.pick(r, &[id], ViewId::LookingDown, [1., 1.5, 2.]);
                }
                assert!(w.app.controller.selected().contains(&id));
            },
            |w, r| {
                w.rest();
                assert!(!w.app.controller.addon_collects_objects());
                if r == Route::Cmd {
                    w.app.controller.submit("Copy=Yes").unwrap();
                } else {
                    let rect = w.app.command_option_token_rect("Copy").unwrap();
                    w.click(rect.center(), PointerButton::Primary);
                }
                let session = w.app.controller.addon_session().unwrap();
                let copy = session
                    .reply
                    .options
                    .iter()
                    .find(|o| o.name == "Copy")
                    .unwrap();
                assert_eq!(copy.value.as_deref(), Some("Yes"), "{cmd} {r:?}");
                w.point(r, O);
                match slot {
                    2 => w.point(r, [0., 2., 0.]),
                    6 => w.point(r, [2., 0., 0.]),
                    _ => {}
                }
                w.app
                    .controller
                    .submit(if slot == 6 { "90" } else { "2" })
                    .unwrap();
            },
            |c| {
                assert_eq!(doc.entities[&id], c.document().entities[&id]);
                check_segment(outputs(&doc, c, 1)[0], O, end, 0.001);
            },
        );
    }
}

#[test]
fn scale_mixed_sources_by_factor() {
    // Selecting the direction in Scale1D must not turn a typed factor into a distance.
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("Scale mixed sources");
    let a = line(&mut doc, O, END);
    let b = add(&mut doc, Geometry::Point([-3., 2., 1.]));
    for (slot, cmd, end, position) in [
        (0, "Scale", [4., 6., 8.], [-6., 4., 2.]),
        (1, "Scale2D", [4., 6., 4.], [-6., 4., 1.]),
        (2, "Scale1D", [2., 6., 4.], [-3., 4., 1.]),
    ] {
        exercise(
            &fixture,
            &doc,
            (3, "Transform", slot),
            cmd,
            |w, r| {
                w.app.set_object_snaps_enabled(false);
                w.pick(r, &[a], ViewId::LookingDown, [1., 1.5, 2.]);
                w.pick(r, &[a, b], ViewId::LookingDown, [-3., 2., 1.]);
                if w.app.controller.addon_collects_objects() {
                    w.enter(r);
                }
                w.rest();
                let copy = w
                    .app
                    .command_option_token_rect("Copy")
                    .unwrap_or_else(|| panic!("{cmd} {r:?} {}", w.note()));
                w.click(copy.center(), PointerButton::Primary);
                w.point(r, O);
                if slot == 2 {
                    w.point(r, [0., 3., 0.]);
                }
                assert_eq!(w.app.controller.document().entities, doc.entities);
                w.app
                    .controller
                    .submit("2")
                    .unwrap_or_else(|e| panic!("{cmd} {r:?} {e:?} {}", w.note()));
            },
            |c| {
                let copies = outputs(&doc, c, 2);
                let point = copies
                    .iter()
                    .find_map(|e| match e.geometry {
                        Geometry::Point(p) => Some(e.placement.point(p).unwrap()),
                        _ => None,
                    })
                    .expect("copy of point");
                near(point, position, 0.001);
                let segment = copies
                    .iter()
                    .find(|e| matches!(e.geometry, Geometry::Curve(_)))
                    .unwrap();
                check_segment(segment, O, end, 0.001);
            },
        );
    }
}

#[test]
fn polar_buttons_after_selecting_source() {
    transform(
        9,
        "ArrayPolar",
        &[
            Button("Origin"),
            Number("NumberOfItems", "2"),
            Number("Angle", "90"),
            Type(""),
        ],
        |doc, c, id| {
            assert_eq!(doc.entities[&id], c.document().entities[&id]);
            check_segment(outputs(doc, c, 1)[0], O, [-3., 2., 4.], 0.001);
        },
    );
}

#[test]
fn scale_nu() {
    affine(
        4,
        "ScaleNU",
        &[Click(O), Type("2"), Type("3"), Type("0.5")],
        O,
        [4., 9., 2.],
    );
}

#[test]
fn orient() {
    affine(
        5,
        "Orient",
        &[
            Click(O),
            Click([2., 0., 0.]),
            Click([4., 0., 0.]),
            Click([4., 2., 0.]),
        ],
        [4., 0., 0.],
        [1., 2., 4.],
    );
}

#[test]
fn orient_three() {
    affine(
        6,
        "Orient3Pt",
        &[
            Click(O),
            Click([2., 0., 0.]),
            Click([0., 2., 0.]),
            Click([4., 0., 0.]),
            Click([4., 2., 0.]),
            Click([2., 0., 0.]),
        ],
        [4., 0., 0.],
        [1., 2., 4.],
    );
}

#[test]
fn rotate_3d() {
    affine(
        7,
        "Rotate3D",
        &[Click(O), Click([2., 0., 0.]), Type("90")],
        O,
        [2., -4., 3.],
    );
}

#[test]
fn flatten() {
    affine(10, "ProjectToCPlane", &[], O, [2., 3., 0.]);
}

#[test]
fn shear() {
    affine(
        33,
        "Shear",
        &[Click(O), Click([2., 0., 0.]), Type("45")],
        O,
        [5., 3., 4.],
    );
}

#[test]
fn stretch() {
    affine(
        31,
        "Stretch",
        &[Click(O), Click([2., 0., 0.]), Click([3., 0., 0.])],
        O,
        [3., 3., 4.],
    );
}

fn deformation(slot: usize, cmd: &str, steps: &[Step], expected: impl Fn(f64) -> Point3) {
    transform(slot, cmd, steps, |_, c, id| {
        assert_eq!(c.document().entities.len(), 1);
        let ps = points(&c.document().entities[&id]);
        near(ps[0], O, 1e-7);
        near(*ps.last().unwrap(), expected(1.), 0.0001);
        for p in ps {
            near(p, expected(p[0] / 2.), 0.005);
        }
    });
}

#[test]
fn taper() {
    deformation(
        32,
        "Taper",
        &[Click(O), Click([2., 0., 0.]), Type("1"), Type("2")],
        |t| [2. * t, 3. * t * (1. + t), 4. * t * (1. + t)],
    );
}

#[test]
fn twist() {
    deformation(
        34,
        "Twist",
        &[Click(O), Click([2., 0., 0.]), Type("90")],
        |t| {
            let (s, c) = (t * std::f64::consts::FRAC_PI_2).sin_cos();
            [2. * t, t * (3. * c - 4. * s), t * (3. * s + 4. * c)]
        },
    );
}

#[test]
fn scale_decimal_comma() {
    affine(1, "Scale", &[Click(O), Type("2,5")], O, [5., 7.5, 10.]);
}

#[test]
fn rotate_reference() {
    affine(
        7,
        "Rotate3D",
        &[
            Click(O),
            Type("0,0,1"),
            Click([2., 0., 0.]),
            Click([0., 2., 0.]),
        ],
        O,
        [-3., 2., 4.],
    );
}

#[test]
fn array_polar() {
    transform(
        9,
        "ArrayPolar",
        &[Click(O), Type("2"), Type("360")],
        |doc, c, _| {
            check_segment(outputs(doc, c, 1)[0], O, [-2., -3., 4.], 0.001);
        },
    );
}

fn array(slot: usize, cmd: &str, steps: &[Step], offsets: &[Point3]) {
    transform(slot, cmd, steps, |doc, c, _| {
        let mut copies = outputs(doc, c, offsets.len());
        for &v in offsets {
            let at = copies
                .iter()
                .position(|e| {
                    let o = points(e)[0];
                    (0..3).all(|j| (v[j] - o[j]).abs() < 0.001)
                })
                .unwrap_or_else(|| panic!("{cmd} missing {v:?}"));
            check_segment(
                copies.swap_remove(at),
                v,
                std::array::from_fn(|j| END[j] + v[j]),
                0.001,
            );
        }
    });
}

#[test]
fn array_linear() {
    array(
        22,
        "ArrayLinear",
        &[Type("3"), Click(O), Click([3., -1., 0.])],
        &[[3., -1., 0.], [6., -2., 0.]],
    );
}

#[test]
fn array_xyz() {
    array(
        25,
        "Array",
        &[
            Type("2"),
            Type("2"),
            Type("2"),
            Type("3"),
            Type("5"),
            Type("7"),
        ],
        &[
            [0., 0., 7.],
            [0., 5., 0.],
            [0., 5., 7.],
            [3., 0., 0.],
            [3., 0., 7.],
            [3., 5., 0.],
            [3., 5., 7.],
        ],
    );
}

#[test]
fn scale_by_plane() {
    affine(
        30,
        "ScaleByPlane",
        &[Click([1., 1., 0.]), Type("2")],
        [-1., -1., 0.],
        [3., 5., 4.],
    );
}
#[test]
fn set_points() {
    affine(29, "SetPt", &[Click([1., 2., 0.])], O, [2., 3., 0.]);
}
#[test]
fn uvn() {
    affine(
        38,
        "MoveUVN",
        &[Type("1"), Type("-2"), Type("3")],
        [1., -2., 3.],
        [3., 1., 7.],
    );
}
#[test]
fn symmetry() {
    transform(18, "Symmetry", &[Click(O)], |doc, c, _| {
        check_segment(outputs(doc, c, 1)[0], O, [-2., 3., 4.], 0.001)
    });
}

#[test]
fn bend() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("quarter arc");
    let a = line(&mut doc, O, [4., 0., 0.]);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 7),
        "Bend",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [2., 0., 0.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, O);
            w.point(r, [4., 0., 0.]);
            w.app.controller.submit("90").unwrap();
        },
        |c| {
            let ps = points(&c.document().entities[&a]);
            let radius = 8. / std::f64::consts::PI;
            near(ps[0], O, 0.001);
            near(ps[64], [radius, 0., radius], 0.001);
            for &[x, y, z] in &ps {
                assert!(
                    y.abs() < 0.001 && (x.hypot(z - radius) - radius).abs() < 0.002,
                    "{x} {y} {z}"
                );
            }
        },
    );
}

#[test]
fn maelstrom() {
    transform(
        35,
        "Maelstrom",
        &[Click(O), Type("5"), Type("90")],
        |_, c, id| {
            for p in points(&c.document().entities[&id]) {
                let t = p[2] / 4.;
                let (s, cos) =
                    (std::f64::consts::FRAC_PI_2 * (1. - 13f64.sqrt() * t / 5.).powi(2)).sin_cos();
                near(
                    p,
                    [(2. * cos - 3. * s) * t, (2. * s + 3. * cos) * t, 4. * t],
                    0.003,
                );
            }
        },
    );
}

#[test]
fn soft_move() {
    transform(
        39,
        "SoftMove",
        &[Type("4"), Click(O), Click([0., 2., 0.])],
        |_, c, id| {
            let ps = points(&c.document().entities[&id]);
            near(ps[0], [0., 2., 0.], 0.001);
            near(ps[64], END, 0.001);
            for p in ps {
                let t = p[0] / 2.;
                near(
                    p,
                    [
                        2. * t,
                        3. * t + 2. * (1. - 29. * t * t / 16.).max(0.).powi(2),
                        4. * t,
                    ],
                    0.004,
                );
            }
        },
    );
}

#[test]
fn remap() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("remap axes");
    let a = line(&mut doc, O, END);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 36),
        "RemapCPlane",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [1., 1.5, 2.]);
            w.confirm_beside_dialog(r);
            if w.app.controller.addon_session().is_some() {
                w.confirm_beside_dialog(r);
            }
        },
        |c| check_segment(&c.document().entities[&a], O, [2., -4., 3.], 0.001),
    );
}

#[test]
fn smart_flow() {
    smart(11, "gvSmartFlow");
}
#[test]
fn smart_rigid() {
    smart(12, "SmartFlowRigid");
}
#[test]
fn pattern() {
    smart(15, "SmartPattern");
}
#[test]
fn along_curve() {
    smart(21, "ArrayCrv");
}
#[test]
fn orient_perp() {
    smart(17, "OrientPerpToCrv");
}

fn smart(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-1., -2., 0.], [1., -2., 0.]);
    let b = line(&mut doc, [-4., 2., 0.], [4., 2., 0.]);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", slot - 1),
        cmd,
        |w, r| {
            w.app.set_object_snaps_enabled(false);
            w.pick(r, &[a], ViewId::LookingDown, [0., -2., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 2., 0.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            if matches!(slot, 15 | 21) {
                w.app.controller.submit("5").unwrap();
            }
            if slot == 17 {
                w.point(r, [-2., 2., 0.]);
                w.point(r, [2., 2., 0.]);
                w.enter(r);
            }
        },
        |c| {
            if matches!(slot, 11 | 12) {
                assert_eq!(c.document().entities.len(), 2);
                assert_eq!(c.document().entities[&b], doc.entities[&b]);
                let dx = if slot == 11 { 4. } else { 1. };
                check_segment(
                    &c.document().entities[&a],
                    [-dx, 2., 0.],
                    [dx, 2., 0.],
                    0.001,
                );
            } else {
                let xs: &[f64] = if slot == 17 {
                    &[-2., 2.]
                } else {
                    &[-4., -2., 0., 2., 4.]
                };
                let mut copies = outputs(&doc, c, xs.len());
                copies.sort_by(|a, b| points(a)[32][0].total_cmp(&points(b)[32][0]));
                for (e, &x) in copies.iter().zip(xs) {
                    let ps = points(e);
                    near(ps[32], [x, 2., 0.], 0.001);
                    if slot == 17 {
                        assert!((ps[0][0] - ps[64][0]).abs() < 0.001);
                        assert!(
                            ((ps[0][1] - ps[64][1]).hypot(ps[0][2] - ps[64][2]) - 2.).abs() < 0.001
                        );
                    } else {
                        check_segment(e, [x - 1., 2., 0.], [x + 1., 2., 0.], 0.001);
                    }
                }
            }
        },
    );
}

#[test]
fn pull_down() {
    on_plane(14, "SmartFlowPullDown");
}
#[test]
fn orient_on_surface() {
    on_plane(16, "OrientOnSrf");
}
#[test]
fn array_surface() {
    on_plane(23, "ArraySrf");
}
#[test]
fn flow_surface() {
    on_plane(27, "FlowAlongSrf");
}
#[test]
fn splop() {
    on_plane(28, "Splop");
}

fn on_plane(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-1., 0., 3.], [1., 0., 3.]);
    let b = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", slot - 1),
        cmd,
        |w, r| {
            w.app.set_object_snaps_enabled(false);
            w.pick(r, &[a], ViewId::ThroughFinger, [0., 0., 3.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 3., 1.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            match slot {
                16 => {
                    w.point(r, [2., 1., 0.]);
                    w.enter(r);
                }
                23 => {
                    for _ in 0..2 {
                        w.app.controller.submit("2").unwrap();
                    }
                }
                28 => {
                    w.point(r, [1., 0., 0.]);
                    w.app.controller.submit("90").unwrap();
                    w.app.controller.submit("2").unwrap();
                }
                _ => {}
            }
        },
        |c| match slot {
            23 => {
                let copies = outputs(&doc, c, 4);
                for x in [-2.5, 2.5] {
                    for y in [-1.5, 1.5] {
                        let e = copies
                            .iter()
                            .find(|e| {
                                let m = points(e)[32];
                                (m[0] - x).abs() < 0.001 && (m[1] - y).abs() < 0.001
                            })
                            .expect("grid center");
                        check_segment(e, [x - 1., y, 1.], [x + 1., y, 1.], 0.001);
                    }
                }
            }
            16 => check_segment(outputs(&doc, c, 1)[0], [1., 1., 1.], [3., 1., 1.], 0.001),
            _ => {
                assert_eq!(c.document().entities.len(), 2);
                assert_eq!(c.document().entities[&b], doc.entities[&b]);
                let e = &c.document().entities[&a];
                if slot == 28 {
                    check_segment(e, [1., -2., 1.], [1., 2., 1.], 0.001);
                } else {
                    check_segment(e, [-1., 0., 1.], [1., 0., 1.], 0.001);
                }
            }
        },
    );
}

#[test]
fn down_facing() {
    let fixture = Fixture::new();
    let (doc, a) = jewelry::stone(&fixture, "Size=4");
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 35),
        "gvMakeDownFacing",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [4., -1., 1.]);
            w.enter(r);
        },
        |c| {
            let before = &doc.entities[&a];
            let e = &c.document().entities[&a];
            let Geometry::Mesh(m) = &before.geometry else {
                panic!()
            };
            assert_eq!(before.geometry, e.geometry);
            for &local in &m.vertices {
                let [x, y, z] = before.placement.point(local).unwrap();
                near(
                    e.placement.point(local).unwrap(),
                    [x, -2. - y, 2. - z],
                    0.001,
                );
            }
        },
    );
}

#[test]
fn array_curve_surface() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("array on plane");
    let b = line(&mut doc, [-4., 1., 1.], [4., 1., 1.]);
    let a = line(&mut doc, [-1., -2., 3.], [1., -2., 3.]);
    let s = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 23),
        "ArrayCrvOnSrf",
        |w, r| {
            w.pick(r, &[b], ViewId::LookingDown, [-3., 1., 1.]);
            w.pick(r, &[b, a], ViewId::ThroughFinger, [0., -2., 3.]);
            w.pick(r, &[b, a, s], ViewId::LookingDown, [2., 3., 1.]);
            w.enter(r);
            w.app.controller.submit("3").unwrap();
        },
        |c| {
            let mut es = outputs(&doc, c, 3);
            es.sort_by(|a, b| points(a)[32][0].total_cmp(&points(b)[32][0]));
            for (e, x) in es.into_iter().zip([-4., 0., 4.]) {
                check_segment(e, [x - 1., 1., 1.], [x + 1., 1., 1.], 0.001);
            }
        },
    );
}

#[test]
fn flow_curve() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("flow between parallel rails");
    let a = line(&mut doc, [-2., -1., 0.], [2., -1., 0.]);
    let b = line(&mut doc, [-5., -2., 0.], [5., -2., 0.]);
    let d = line(&mut doc, [-5., 2., 0.], [5., 2., 0.]);
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 25),
        "Flow",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., -1., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [-4., -2., 0.]);
            w.pick(r, &[a, b, d], ViewId::LookingDown, [4., 2., 0.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 3);
            for id in [b, d] {
                assert_eq!(c.document().entities[&id], doc.entities[&id]);
            }
            check_segment(
                &c.document().entities[&a],
                [-2., 3., 0.],
                [2., 3., 0.],
                0.001,
            );
        },
    );
}

#[test]
fn create_cage() {
    transform(40, "CreateCage", &[], |doc, c, _| {
        let Geometry::Mesh(m) = &outputs(doc, c, 1)[0].geometry else {
            panic!()
        };
        assert_eq!(m.vertices.len(), 8);
        let pad = 0.02 * 29f64.sqrt();
        for p in &m.vertices {
            for i in 0..3 {
                assert!((p[i] + pad).abs().min((p[i] - END[i] - pad).abs()) < 1e-6);
            }
        }
    });
}

#[test]
fn cage_edit() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("stretch cage");
    let a = line(&mut doc, O, END);
    let mut w = fixture.window(&doc);
    w.app.controller.select_objects(&[a]).unwrap();
    w.app.controller.submit("CreateCage").unwrap();
    w.app.controller.submit("").unwrap();
    doc = w.app.controller.document().clone();
    let cage = doc.entities.values_mut().find(|e| e.id != a).unwrap();
    let b = cage.id;
    let Geometry::Mesh(m) = &mut cage.geometry else {
        panic!()
    };
    for p in &mut m.vertices {
        p[2] *= 1.5;
    }
    let corner = m.vertices[0];
    exercise(
        &fixture,
        &doc,
        (3, "Transform", 19),
        "CageEdit",
        |w, r| {
            w.pick(r, &[b], ViewId::LookingDown, corner);
            w.pick(r, &[b, a], ViewId::LookingDown, [1., 1.5, 2.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities[&b], doc.entities[&b]);
            check_segment(&c.document().entities[&a], O, [2., 3., 6.], 0.001);
        },
    );
}

#[test]
fn flow_break_status() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("independent design");
    let a = line(&mut doc, O, END);
    let mut w = fixture.window(&doc);
    for r in [Route::Cmd, Route::Menu, Route::History] {
        if r == Route::Menu {
            w = fixture.window(&doc);
        }
        w.app.controller.select_objects(&[a]).unwrap();
        let old = w.app.controller.recent().len();
        w.app.controller.take_addon_messages();
        match r {
            Route::Cmd => w.app.controller.submit("SmartFlowBreak").unwrap(),
            Route::Menu => w.icon(3, "Transform", 12),
            Route::History => w.last_icon(),
        }
        let c = &mut w.app.controller;
        assert_eq!(c.document().entities, doc.entities);
        assert_eq!(c.coordinator().undo_len(), 0);
        assert!(c.addon_session().is_none() && !c.is_running());
        assert_eq!(c.recent().len(), old + 1);
        assert_eq!(c.recent().back().unwrap(), "gvSmartFlowBreak");
        assert_eq!(c.repeat_slot(), Some("gvSmartFlowBreak"));
        let msg = c.take_addon_messages().join(" ");
        let log = format!("{msg} {}", w.note());
        assert!(
            log.contains("1 objects") && log.contains("independent"),
            "{r:?} {log}"
        );
        eprintln!("verified-run Transform 13 gvSmartFlowBreak {r:?}");
    }
}

// Verify both members of a mixed selection after changing a live option.
// Toggle Copy after entering the first reference when the command permits it.
#[test]
fn transform_options_mixed_selection() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("Mixed source options");
    let a = line(&mut doc, O, END);
    let b = add(&mut doc, Geometry::Point([-3., 2., 1.]));
    for (slot, cmd, start, end, point) in [
        (4, "ScaleNU", O, [4., 9., 2.], [-6., 6., 0.5]),
        (5, "Orient", [4., 0., 0.], [-2., 4., 8.], [0., -6., 2.]),
        (6, "Orient3Pt", [4., 0., 0.], [-2., 4., 8.], [0., -6., 2.]),
        (7, "Rotate3D", O, [2., -4., 3.], [-3., -1., 2.]),
        (9, "ArrayPolar", O, [-2., -3., 4.], [3., -2., 1.]),
        (22, "ArrayLinear", [3., -1., 0.], [5., 2., 4.], [0., 1., 1.]),
        (25, "Array", [3., 0., 0.], [5., 3., 4.], [0., 2., 1.]),
        (30, "ScaleByPlane", O, [4., 6., 4.], [-6., 4., 1.]),
        (33, "Shear", O, [5., 3., 4.], [-1., 2., 1.]),
        (38, "MoveUVN", [1., -2., 3.], [3., 1., 7.], [-2., 0., 4.]),
    ] {
        let move_original = matches!(slot, 5 | 6);
        exercise(
            &fixture,
            &doc,
            (3, "Transform", slot - 1),
            cmd,
            |w, r| {
                w.app.set_object_snaps_enabled(false);
                w.pick(r, &[a], ViewId::LookingDown, [1., 1.5, 2.]);
                w.pick(r, &[a, b], ViewId::LookingDown, [-3., 2., 1.]);
                assert!(
                    w.app.controller.addon_collects_objects(),
                    "{cmd} {r:?} ended selection after one pick"
                );
                w.enter(r);
                if !matches!(slot, 22 | 25 | 38) {
                    w.point(r, O);
                }
                let toggle = |w: &mut Window, name: &str, expected: &str| {
                    if r == Route::Cmd {
                        w.app
                            .controller
                            .submit(&format!("{name}={expected}"))
                            .unwrap();
                    } else {
                        w.rest();
                        let hit = w
                            .app
                            .command_option_token_rect(name)
                            .unwrap_or_else(|| panic!("{cmd} {r:?} missing {name}: {}", w.note()));
                        w.click(hit.center(), PointerButton::Primary);
                    }
                    let reply = &w.app.controller.addon_session().unwrap().reply;
                    let token = reply.options.iter().find(|o| o.name == name).unwrap();
                    assert_eq!(token.value.as_deref(), Some(expected), "{cmd} {r:?} {name}");
                    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                    assert_eq!(w.app.controller.document().entities, doc.entities);
                };
                if !matches!(slot, 9 | 22 | 25) {
                    toggle(w, "Copy", if move_original { "No" } else { "Yes" });
                }
                let numbers = |w: &mut Window, values: &[&str]| {
                    for n in values {
                        w.app
                            .controller
                            .submit(n)
                            .unwrap_or_else(|e| panic!("{cmd} {r:?} {e:?} {}", w.note()));
                    }
                };
                match slot {
                    4 => numbers(w, &["2", "3", "0.5"]),
                    5 | 6 => {
                        w.point(r, [2., 0., 0.]);
                        toggle(w, "Scale", "Yes");
                        if slot == 6 {
                            w.point(r, [0., 2., 0.]);
                        }
                        w.point(r, [4., 0., 0.]);
                        w.point(r, [4., 4., 0.]);
                        if slot == 6 {
                            w.point(r, [0., 0., 0.]);
                        }
                    }
                    7 | 33 => {
                        w.point(r, [2., 0., 0.]);
                        numbers(w, &[if slot == 7 { "90" } else { "45" }]);
                    }
                    9 => numbers(w, &["2", "360"]),
                    22 => {
                        numbers(w, &["2"]);
                        w.point(r, O);
                        w.point(r, [3., -1., 0.]);
                    }
                    25 => numbers(w, &["2", "1", "1", "3", "5", "7"]),
                    30 => numbers(w, &["2"]),
                    38 => numbers(w, &["1", "-2", "3"]),
                    _ => unreachable!(),
                }
            },
            |c| {
                let result = if move_original {
                    assert_eq!(c.document().entities.len(), 2);
                    vec![&c.document().entities[&a], &c.document().entities[&b]]
                } else {
                    for source in [a, b] {
                        assert_eq!(doc.entities[&source], c.document().entities[&source]);
                    }
                    outputs(&doc, c, 2)
                };
                let segment = result
                    .iter()
                    .find(|e| matches!(e.geometry, Geometry::Curve(_)))
                    .unwrap();
                check_segment(segment, start, end, 0.001);
                let actual = result
                    .iter()
                    .find_map(|e| match e.geometry {
                        Geometry::Point(p) => Some(e.placement.point(p).unwrap()),
                        _ => None,
                    })
                    .unwrap();
                near(actual, point, 0.001);
            },
        );
    }
}
