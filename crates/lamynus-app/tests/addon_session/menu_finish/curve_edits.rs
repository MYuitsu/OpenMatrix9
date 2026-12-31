// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

#[test]
fn extend() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("extend");
    let a = line(&mut doc, [-3., 1., 0.], [3., 1., 0.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 26),
        "Extend",
        |w, r| {
            w.app.controller.submit("2").unwrap();
            w.pick(r, &[a], ViewId::LookingDown, [-2., 1., 0.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            check_segment(
                &c.document().entities[&a],
                [-5., 1., 0.],
                [3., 1., 0.],
                0.001,
            );
        },
    );
}

#[test]
fn continue_control() {
    continuation(false);
}
#[test]
fn continue_interp() {
    continuation(true);
}

fn continuation(interp: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("continue");
    let a = line(&mut doc, [-3., 1., 0.], [3., 1., 0.]);
    let (slot, cmd) = if interp {
        (34, "ContinueInterpCrv")
    } else {
        (41, "ContinueCurve")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-2., 1., 0.]);
            w.point(r, [-5., 3., 0.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let ps = points(&c.document().entities[&a]);
            near(ps[0], [3., 1., 0.], 0.001);
            near(*ps.last().unwrap(), [-5., 3., 0.], 0.001);
        },
    );
}

#[test]
fn convert() {
    circle_edit(false);
}
#[test]
fn seam() {
    circle_edit(true);
}

fn circle_edit(seam: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("circle");
    let a = add(
        &mut doc,
        Geometry::Curve(Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 1., 0.],
            radius: 4.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    let (slot, cmd) = if seam {
        (33, "CrvSeam")
    } else {
        (49, "Convert")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [4., 0., 0.]);
            if seam {
                if w.app.controller.addon_collects_objects() {
                    w.enter(r);
                }
                w.point(r, [4., 0., 0.]);
                w.point(r, [0., 4., 0.]);
            }
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let e = &c.document().entities[&a];
            assert_ne!(e.geometry, doc.entities[&a].geometry);
            let ps = points(e);
            near(ps[0], *ps.last().unwrap(), 1e-6);
            if seam {
                near(ps[0], [0., 4., 0.], 0.001);
            }
            for [x, y, z] in ps {
                assert!(
                    (x.hypot(y) - 4.).abs() < if seam { 0.001 } else { 0.01001 } && z.abs() < 1e-6
                );
            }
        },
    );
}

#[test]
fn polyline_on_surface() {
    draw_surface(false);
}
#[test]
fn interp_on_surface() {
    draw_surface(true);
}

fn draw_surface(interp: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("on plane");
    let a = patch(&mut doc);
    let (slot, cmd) = if interp {
        (48, "InterpCrvOnSrf")
    } else {
        (47, "PolylineOnSrf")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.app.set_object_snaps_enabled(false);
            for x in [-4., -2., 2., 4.] {
                w.point(r, [x, 1., 0.]);
            }
            w.enter(r);
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [-4., 1., 1.], [4., 1., 1.], 0.001),
    );
}

#[test]
fn section() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("section");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 50),
        "Section",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [2., -4., 0.]);
            w.point(r, [2., 4., 0.]);
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let y = points(e)[0][1].signum() * 3.;
            check_segment(e, [2., y, 1.], [2., -y, 1.], 0.001);
        },
    );
}

#[test]
fn border() {
    outline(39, "DupBorder");
}
#[test]
fn silhouette() {
    outline(52, "Silhouette");
}
#[test]
fn wireframe() {
    outline(53, "ExtractWireframe");
}

fn outline(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = if slot == 38 {
        mesh(&mut doc)
    } else {
        patch(&mut doc)
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities[&a], doc.entities[&a]);
            let es: Vec<_> = c
                .document()
                .entities
                .values()
                .filter(|e| e.id != a)
                .collect();
            assert!(!es.is_empty());
            let mut sides = [false; 4];
            for e in es {
                let ps = points(e);
                // A chained boundary can cross the midpoint between samples.
                for pair in ps.windows(2) {
                    for (i, edge) in [-5., 5., -3., 3.].into_iter().enumerate() {
                        let axis = i / 2;
                        if pair.iter().all(|p| (p[axis] - edge).abs() < 0.001)
                            && pair[0][1 - axis] * pair[1][1 - axis] <= 0.
                        {
                            sides[i] = true;
                        }
                    }
                }
                for [x, y, z] in ps {
                    assert!((z - 1.).abs() < 1e-6 && x.abs() <= 5.001 && y.abs() <= 3.001);
                    let distances = [
                        (x + 5.).abs(),
                        (x - 5.).abs(),
                        (y + 3.).abs(),
                        (y - 3.).abs(),
                    ];
                    if slot != 53 {
                        assert!(distances.iter().any(|d| *d < 0.001));
                    }
                }
            }
            assert_eq!(sides, [true; 4]);
        },
    );
}

#[test]
fn cross_sections() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("cross sections");
    let a = line(&mut doc, [-5., -2., 0.], [5., -2., 0.]);
    let b = line(&mut doc, [-5., 2., 2.], [5., 2., 2.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 43),
        "CSec",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., -2., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [1., 2., 2.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            for x in [-3., 2.] {
                w.point(r, [x, -4., 0.]);
                w.point(r, [x, 4., 0.]);
                assert_eq!(w.app.controller.document().entities, doc.entities);
            }
            w.enter(r);
        },
        |c| {
            let mut es = outputs(&doc, c, 2);
            es.sort_by(|u, v| points(u)[0][0].total_cmp(&points(v)[0][0]));
            for (e, x) in es.into_iter().zip([-3., 2.]) {
                check_segment(e, [x, -2., 0.], [x, 2., 2.], 0.001);
            }
        },
    );
}

#[test]
fn angle_iso() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("angle iso");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 42),
        "AngleIsocurve",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.app.controller.submit("44").unwrap();
            w.app.controller.submit("D").unwrap();
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0., 0., 0.]);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let x = points(e)[0][0].signum() * 3.;
            check_segment(e, [x, x, 1.], [-x, -x, 1.], 0.001);
        },
    );
}

#[test]
fn curve_boolean() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("regions");
    let [a, b] = [-4., -1.].map(|x| {
        add(
            &mut doc,
            Geometry::Curve(
                lamynus_core::curve_build::rectangle([x, -2., 0.], [1., 0., 0.], [0., 1., 0.], 5., 4.)
                    .unwrap(),
            ),
        )
    });
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 36),
        "CurveBoolean",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-4., 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [4., 0., 0.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0., 0., 0.]);
            w.enter(r);
        },
        |c| {
            let ps = points(outputs(&doc, c, 1)[0]);
            near(ps[0], *ps.last().unwrap(), 1e-6);
            let mut sides = [false; 4];
            for [x, y, z] in ps {
                assert!(z.abs() < 1e-6 && x.abs() <= 1.001 && y.abs() <= 2.001);
                let gaps = [
                    (x + 1.).abs(),
                    (x - 1.).abs(),
                    (y + 2.).abs(),
                    (y - 2.).abs(),
                ];
                assert!(gaps.iter().any(|v| *v < 0.001));
                for (i, d) in gaps.into_iter().enumerate() {
                    sides[i] |= d < 0.001;
                }
            }
            assert_eq!(sides, [true; 4]);
        },
    );
}

#[test]
fn soft_edit() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("soft edit");
    let a = line(&mut doc, [-5., 0., 0.], [5., 0., 0.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 54),
        "SoftEditCrv",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [2., 0., 0.]);
            w.app.set_object_snaps_enabled(false);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.point(r, [0., 0., 0.]);
            w.app.controller.submit("Distance").unwrap();
            w.point(r, [3., 0., 0.]);
            w.point(r, [0., 2., 0.]);
            assert_eq!(w.app.controller.document().entities, doc.entities);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let ps = points(&c.document().entities[&a]);
            near(ps[0], [-5., 0., 0.], 0.001);
            near(ps[ps.len() / 2], [0., 2., 0.], 0.001);
            near(*ps.last().unwrap(), [5., 0., 0.], 0.001);
        },
    );
}

#[test]
fn match_curve() {
    connect(true);
}
#[test]
fn arc_blend() {
    connect(false);
}

fn connect(change: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("tangent");
    let a = line(&mut doc, [-5., 0., 0.], [0., 0., 0.]);
    let b = line(&mut doc, [3., 3., 0.], [3., 6., 0.]);
    let (slot, cmd) = if change {
        (51, "Match")
    } else {
        (56, "ArcBlend")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-1., 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [3., 4., 0.]);
            assert_eq!(w.app.controller.document().entities, doc.entities);
            if change {
                w.confirm_beside_dialog(r);
            } else {
                w.enter(r);
            }
        },
        |c| {
            if change {
                assert_eq!(c.document().entities.len(), 2);
                assert_eq!(c.document().entities[&b], doc.entities[&b]);
                let ps = points(&c.document().entities[&a]);
                near(ps[0], [-5., 0., 0.], 0.001);
                near(*ps.last().unwrap(), [3., 3., 0.], 0.001);
            } else {
                let mut ends = Vec::new();
                for e in outputs(&doc, c, 2) {
                    let ps = points(e);
                    ends.extend([ps[0], *ps.last().unwrap()]);
                    for [x, y, z] in ps {
                        assert!((x.hypot(y - 3.) - 3.).abs() < 0.001 && z.abs() < 1e-6);
                    }
                }
                ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
                near(ends[0], [0.; 3], 0.001);
                near(ends[1], ends[2], 0.001);
                near(ends[3], [3., 3., 0.], 0.001);
            }
        },
    );
}

fn mesh(doc: &mut Document) -> ObjectId {
    add(
        doc,
        Geometry::Mesh(lamynus_core::geometry::Mesh {
            vertices: vec![[-5., -3., 1.], [5., -3., 1.], [5., 3., 1.], [-5., 3., 1.]],
            faces: vec![vec![0, 1, 2], vec![0, 2, 3]],
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
    )
}

#[test]
fn sketch() {
    stroke(44, "Sketch");
}
#[test]
fn sketch_on_surface() {
    stroke(45, "SketchOnSrf");
}
#[test]
fn sketch_on_mesh() {
    stroke(46, "SketchOnMesh");
}

fn stroke(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let target = match slot {
        45 => Some(patch(&mut doc)),
        46 => Some(mesh(&mut doc)),
        _ => None,
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            if let Some(a) = target {
                w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
                if w.app.controller.addon_collects_objects() {
                    w.enter(r);
                }
            }
            w.app.set_object_snaps_enabled(false);
            let sample = |i: usize| {
                let t = i as f64 / 24.;
                [-4. + 8. * t, 1. - 4. * (t - 0.5).powi(2), 0.]
            };
            if r == Route::Cmd {
                w.point(r, sample(0));
                for i in 1..24 {
                    w.app.controller.session_hover(sample(i));
                }
                w.point(r, sample(24));
            } else {
                let contact = |pos, pressed| Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                let p = w.pos(sample(0));
                w.frame(vec![Event::PointerMoved(p)]);
                w.frame(vec![contact(p, true)]);
                for i in 1..=24 {
                    w.frame(vec![Event::PointerMoved(w.pos(sample(i)))]);
                }
                w.frame(vec![contact(w.pos(sample(24)), false)]);
                w.rest();
            }
        },
        |c| {
            let ps = points(outputs(&doc, c, 1)[0]);
            let z = if target.is_some() { 1. } else { 0. };
            near(ps[0], [-4., 0., z], 0.01);
            near(*ps.last().unwrap(), [4., 0., z], 0.01);
            for [x, y, h] in ps {
                assert!(
                    (h - z).abs() < 0.001 && (y - (1. - x * x / 16.)).abs() < 0.05,
                    "{cmd} {x} {y} {h}"
                );
            }
        },
    );
}

#[test]
fn dup_edge_mesh() {
    outline(38, "DupEdge");
}

#[test]
fn round_placed_rectangle() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("placed corners");
    let poly = lamynus_core::curve_build::polyline(&[
        [-4., -3., 0.],
        [-4., 3., 0.],
        [4., 3., 0.],
        [4., -3., 0.],
        [-4., -3., 0.],
    ])
    .unwrap();
    let a = add(&mut doc, Geometry::Curve(poly));
    doc.entities.get_mut(&a).unwrap().placement =
        lamynus_core::geometry::Transform::translation([1., 1., 2.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 21),
        "FilletCorners",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 4., 2.]);
            w.enter(r);
            w.app.controller.submit("1").unwrap();
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let ps = points(&c.document().entities[&a]);
            near(ps[0], *ps.last().unwrap(), 1e-6);
            let mut quadrants = [false; 4];
            for [x, y, z] in ps {
                let (dx, dy) = (x - 1., y - 1.);
                let (a, b) = ((dx.abs() - 3.).max(0.), (dy.abs() - 2.).max(0.));
                assert!(
                    (a.hypot(b) - 1.).abs() < 0.001 && (z - 2.).abs() < 1e-6,
                    "{x} {y} {z}"
                );
                if a > 0.01 && b > 0.01 {
                    quadrants[(dx > 0.) as usize * 2 + (dy > 0.) as usize] = true;
                }
            }
            assert_eq!(quadrants, [true; 4]);
        },
    );
}

#[test]
fn cancel_before_target_preserves_history() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("cancel pull");
    let source = line(&mut doc, [-3., 0., 2.], [3., 0., 2.]);
    patch(&mut doc);
    let mut w = fixture.window(&doc);
    w.icon(0, "Curve", 31);
    w.pick(Route::Menu, &[source], ViewId::ThroughFinger, [0., 0., 2.]);
    w.confirm();
    let old = w.app.controller.recent().clone();
    assert_eq!(old.len(), 1);
    let before = w.app.controller.document().entities.clone();
    w.app.controller.clear_selection();
    w.icon(0, "Curve", 14);
    w.pick(Route::Menu, &[source], ViewId::ThroughFinger, [0., 0., 2.]);
    w.confirm();
    assert!(w.app.controller.addon_collects_objects());
    w.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    w.rest();
    let c = &w.app.controller;
    assert!(c.addon_session().is_none());
    assert_eq!(c.document().entities, before);
    assert_eq!(c.coordinator().undo_len(), 1);
    assert_eq!(c.recent(), &old);
    assert_eq!(c.repeat_slot(), old.back().map(String::as_str));
}
