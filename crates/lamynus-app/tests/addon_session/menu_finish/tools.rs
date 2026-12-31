// SPDX-License-Identifier: LGPL-2.1-or-later
use super::jewelry::bounds;
use super::*;

fn opts(w: &mut Window, ts: &[&str]) {
    for t in ts {
        w.app
            .controller
            .submit(t)
            .unwrap_or_else(|e| panic!("{t} {e:?} {}", w.note()));
    }
}
pub(super) fn circle(doc: &mut Document, p: Point3, radius: f64, vertical: bool) -> ObjectId {
    add(
        doc,
        Geometry::Curve(Curve::Circle {
            center: p,
            x: if vertical { [0., 0., 1.] } else { [1., 0., 0.] },
            y: if vertical { [1., 0., 0.] } else { [0., 1., 0.] },
            radius,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    )
}
fn ranges(e: &Entity) -> [Point3; 2] {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in points(e) {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    [lo, hi]
}

#[test]
fn profile_placer() {
    rail(2, "ProfilePlacer");
}
#[test]
fn profile_placer_cancel_discards_invalid_option() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("cancel profile option");
    let rail = circle(&mut doc, [0.; 3], 8., true);
    let mut w = f.window(&doc);
    w.pick(Route::Menu, &[rail], ViewId::ThroughFinger, [0., 0., 8.]);
    w.icon(7, "Tools", 1);
    assert!(w.app.controller.submit("Count=4").is_err());
    w.app.transcript.set_draft("Count=4");
    click_panel_label(&mut w, "✖ Cancel");
    w.rest();
    assert!(w.app.transcript.draft().is_empty());
    assert!(w.app.controller.addon_builder().is_none());
    assert_eq!(w.app.controller.document().entities, doc.entities);
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
}

#[test]
fn profile_placer_discrete_count() {
    use lamynus_addons::settings::SettingValue;
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("discrete profile layouts");
    let rail = circle(&mut doc, [0.; 3], 8., true);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 1),
        "ProfilePlacer",
        |w, r| w.pick(r, &[rail], ViewId::ThroughFinger, [0., 0., 8.]),
        |w, r| {
            opts(w, &["Shape=Flat", "Count=3"]);
            let c = &mut w.app.controller;
            assert!(c.submit("Count=4").is_err());
            assert!(c.set_builder_value("pp_count", SettingValue::Int(4)).is_err());
            assert_eq!(c.addon_builder().unwrap().value("pp_count"), Some(&SettingValue::Int(3)));
            assert_eq!(c.coordinator().undo_len(), 0);
            if r == Route::Cmd {
                opts(w, &["Count=5"]);
            } else {
                click_panel_label(w, "5");
            }
            assert_eq!(
                w.app.controller.addon_builder().unwrap().value("pp_count"),
                Some(&SettingValue::Int(5))
            );
            w.confirm_beside_dialog(r);
        },
        |c| {
            let entries = &c.document().entities;
            assert_eq!(entries.len(), 7);
            assert_eq!(entries[&rail], doc.entities[&rail]);
            let mut angles = Vec::new();
            for e in entries.values().filter(|e| e.id != rail) {
                let pts = points(e);
                let [x, _, z] = pts[0];
                let angle = (x.atan2(z).to_degrees().round() as i32).rem_euclid(360);
                angles.push(angle);
                let (width, height) = match angle {
                    0 => (4., 2.),
                    45 | 315 => (3.5, 1.9),
                    90 | 270 => (3., 1.8),
                    180 => (2.5, 1.5),
                    _ => panic!("unexpected profile at {angle}"),
                };
                let [lo, hi] = ranges(e);
                let radial = pts.iter().map(|[x, _, z]| x.hypot(*z));
                let min = radial.clone().fold(f64::INFINITY, f64::min);
                let max = radial.fold(f64::NEG_INFINITY, f64::max);
                near([hi[1] - lo[1], min, max], [width, 8., 8. + height], 1e-6);
            }
            angles.sort_unstable();
            assert_eq!(angles, [0, 45, 90, 180, 270, 315]);
        },
    );
}
#[test]
fn outside() {
    rail(3, "OutsideRingRail");
}
#[test]
fn custom() {
    rail(4, "CustomRail");
}
#[test]
fn advanced() {
    rail(22, "CustomRailAdvanced");
}
fn rail(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = circle(&mut doc, [0.; 3], 8., true);
    let mut ids = vec![a];
    if matches!(slot, 4 | 22) {
        ids.push(line(&mut doc, [-10., -2.5, 0.], [10., 2.5, 0.]));
    }
    if slot == 22 {
        ids.push(line(&mut doc, [0., -2., -10.], [0., 2., 10.]));
    }
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", slot - 1),
        cmd,
        |w, r| {
            if ids.len() == 1 {
                w.pick(r, &ids, ViewId::ThroughFinger, [0., 0., 8.]);
            } else {
                w.app.controller.select_objects(&ids).unwrap();
            }
        },
        |w, r| {
            if slot == 3 {
                opts(
                    w,
                    &["TopThickness=3", "SideThickness=2", "BottomThickness=1.5"],
                );
            }
            if slot == 22 {
                opts(w, &["SideBlend=0"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let es: Vec<_> = c
                .document()
                .entities
                .values()
                .filter(|e| !ids.contains(&e.id))
                .collect();
            assert!(!es.is_empty());
            if slot == 2 {
                assert!(es.len() >= 3);
                let top = es.iter().find(|e| ranges(e)[0][2] >= 7.99).unwrap();
                let [lo, hi] = ranges(top);
                near(
                    [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]],
                    [0., 4., 2.],
                    0.08,
                );
            } else if slot == 3 {
                assert_eq!(es.len(), 1);
                let [lo, hi] = ranges(es[0]);
                near([hi[2], lo[2], hi[0]], [11., -9.5, 10.], 0.08);
            } else {
                for e in es {
                    for [x, y, z] in points(e) {
                        assert!((x.hypot(z) - 8.).abs() < 0.05, "{x} {z}");
                        let side = if slot == 22 {
                            0.3 * (1. - z.abs() / 8.)
                        } else {
                            0.
                        };
                        let expected = (1. - side) * x / 4. + side * z / 5.;
                        assert!((y - expected).abs() < 0.05, "{x} {y} {z}");
                    }
                }
            }
        },
    );
}
#[test]
fn four() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("four");
    let ids = [(2., 0.), (-2., 0.), (2., 3.), (-2., 3.)]
        .map(|(y, z)| line(&mut doc, [-6., y, z], [6., y, z]));
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 4),
        "FourRailProfile",
        |w, _| w.app.controller.select_objects(&ids).unwrap(),
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let [lo, hi] = ranges(outputs(&doc, c, 1)[0]);
            near(lo, [0., -2., 0.], 0.08);
            near(hi, [0., 2., 3.], 0.08);
        },
    );
}

#[test]
fn target() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("target");
    exercise(
        &f,
        &doc,
        (7, "Tools", 8),
        "SmartTarget",
        |w, r| {
            w.point(r, [1., 2., 0.]);
            w.point(r, [4., 2., 0.]);
        },
        |c| {
            for e in outputs(&doc, c, 2) {
                assert!(e.extension("lamynus.smart_target").is_some());
                if let Geometry::Point(p) = e.geometry {
                    near(p, [1., 2., 0.], 0.001);
                } else {
                    check_segment(e, [0., 2., 0.], [2., 2., 0.], 0.001);
                }
            }
        },
    );
}
fn handle(doc: &mut Document, p: Point3, q: Point3) -> ObjectId {
    let a = line(doc, p, q);
    doc.entities.get_mut(&a).unwrap().extensions.insert(
        "lamynus.smart_target".into(),
        lamynus_core::model::Extension::new(1, serde_json::json!({"role":"handle"}).to_string())
            .unwrap(),
    );
    a
}
#[test]
fn target_add() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("new handle");
    let a = handle(&mut doc, [-1., 0., 0.], [1., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 9),
        "SmartTargetAdd",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0.5, 0., 0.]),
        |w, r| {
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0., 3., 0.]);
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [0., -1., 0.], [0., 1., 0.], 0.001),
    );
}
#[test]
fn target_end() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("curve end");
    let a = line(&mut doc, [-4., 0., 0.], [4., 0., 0.]);
    exercise(
        &f,
        &doc,
        (7, "Tools", 10),
        "SmartTargetOnCrvEnd",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [3., 0., 0.]),
        |c| {
            for e in outputs(&doc, c, 2) {
                if let Geometry::Point(p) = e.geometry {
                    near(p, [4., 0., 0.], 0.001);
                } else {
                    let ps = points(e);
                    near(ps[32], [4., 0., 0.], 0.001);
                    assert!((ps[0][0] - ps[64][0]).abs() > 1.99);
                }
            }
        },
    );
}
#[test]
fn smart_blend() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("blend");
    let a = handle(&mut doc, [-1., 0., 0.], [1., 0., 0.]);
    let b = handle(&mut doc, [5., 3., 0.], [5., 5., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 11),
        "SmartBlend",
        |w, _| w.app.controller.select_objects(&[a, b]).unwrap(),
        |w, r| w.enter(r),
        |c| {
            let p = points(outputs(&doc, c, 1)[0]);
            near(p[0], [0.; 3], 0.001);
            near(p[64], [5., 4., 0.], 0.001);
            assert!(
                p[1][1].abs() < 0.1 * p[1][0].abs()
                    && (5. - p[63][0]).abs() < 0.1 * (4. - p[63][1]).abs()
            );
        },
    );
}
#[test]
fn smart_msr() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("msr");
    let a = handle(&mut doc, [-1., 0., 0.], [1., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 12),
        "SmartMSR",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0.5, 0., 0.]),
        |w, r| {
            opts(w, &["90", "150"]);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0.; 3]);
            w.point(r, [2., 1., 0.]);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            check_segment(
                &c.document().entities[&a],
                [2., -0.5, 0.],
                [2., 2.5, 0.],
                0.001,
            );
        },
    );
}
#[test]
fn join_history() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("parents");
    let a = line(&mut doc, [-4., 0., 0.], [0.; 3]);
    let b = line(&mut doc, [0.; 3], [4., 0., 0.]);
    exercise(
        &f,
        &doc,
        (7, "Tools", 13),
        "JoinHistory",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-2., 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [2., 0., 0.]);
            w.enter(r);
        },
        |c| {
            let p = points(outputs(&doc, c, 1)[0]);
            near(p[32], [0.; 3], 0.001);
            assert!(((p[0][0] - p[64][0]).abs() - 8.).abs() < 0.001);
        },
    );
}

#[test]
fn trace() {
    let f = Fixture::new();
    let file = f.dir.join("square.pgm");
    let mut bytes = b"P5\n20 20\n255\n".to_vec();
    for i in 0..400 {
        bytes.push(
            if (5..15).contains(&(i / 20)) && (5..15).contains(&(i % 20)) {
                0
            } else {
                255
            },
        );
    }
    fs::write(&file, bytes).unwrap();
    let doc = Document::with_template_tolerance("traced square");
    exercise(
        &f,
        &doc,
        (7, "Tools", 14),
        "ImageTrace",
        |w, r| {
            opts(
                w,
                &[
                    &format!("File={}", file.display()),
                    "Width=20",
                    "Smooth=Off",
                ],
            );
            w.point(r, [-5., -5., 0.]);
        },
        |c| {
            let [lo, hi] = ranges(outputs(&doc, c, 1)[0]);
            near(lo, [0.; 3], 0.01);
            near(hi, [10., 10., 0.], 0.01);
        },
    );
}
#[test]
fn transform() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("right angle");
    let a = line(&mut doc, [-5., 0., 0.], [5., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 26),
        "CurveTransform",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [-3., 0., 0.]),
        |w, r| {
            opts(w, &["Hold=50", "Bend=50", "Angle=90"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let ps = points(&c.document().entities[&a]);
            near(ps[0], [-5., 0., 0.], 0.001);
            near(ps[64], [0., 5., 0.], 0.01);
        },
    );
}
#[test]
fn center() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("centre");
    let a = line(&mut doc, [-4., -2., 0.], [4., -2., 0.]);
    let b = line(&mut doc, [-4., 2., 0.], [4., 2., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 27),
        "CenterLine",
        |w, _| w.app.controller.select_objects(&[a, b]).unwrap(),
        |w, r| {
            opts(w, &["MeanOnly=Yes"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let ps = points(outputs(&doc, c, 1)[0]);
            near(ps[0], [-4., 0., 0.], 0.001);
            near(ps[64], [4., 0., 0.], 0.001);
            assert!(ps.iter().all(|p| p[1].abs() < 0.001));
        },
    );
}

fn cuboid(doc: &mut Document, lo: Point3, hi: Point3, open: bool) -> ObjectId {
    let m = lamynus_addon_geom::mesh::cuboid(lo, hi);
    let mut faces: Vec<_> = m.triangles.into_iter().map(|tri| tri.to_vec()).collect();
    if open {
        faces.truncate(10);
    }
    add(
        doc,
        Geometry::Mesh(lamynus_core::geometry::Mesh {
            vertices: m.vertices,
            faces,
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
    )
}
#[test]
fn checker() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("open cube");
    let a = cuboid(&mut doc, [-2.; 3], [2.; 3], true);
    check_routes(
        &f,
        &doc,
        (7, "Tools", 15),
        "ObjectChecker",
        false,
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 2.]),
        |w, r| {
            let p = w.app.controller.prompt_text();
            assert!(p.contains("1 of 1"), "{p}");
            w.confirm_beside_dialog(r);
        },
        |c| assert_eq!(c.document().revision, doc.revision),
    );
}
#[test]
fn repair() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("open cube");
    let a = cuboid(&mut doc, [-2.; 3], [2.; 3], true);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 16),
        "MeshRepair",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 2.]),
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Mesh(m) = &e.geometry else {
                panic!("mesh")
            };
            let v = lamynus_core::settings::inspect_solid(m).unwrap().volume_mm3;
            assert!((v - 64.).abs() < 0.01, "{v}");
        },
    );
}
#[test]
fn printing() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("sprues");
    let a = cuboid(&mut doc, [-4., -4., 2.], [4., 4., 5.], false);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 17),
        "3dPrinting",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 5.]),
        |w, r| {
            opts(w, &["SupportType=ring_sprue"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let es = outputs(&doc, c, 4);
            for e in es {
                let Geometry::Mesh(m) = &e.geometry else {
                    panic!("support")
                };
                assert!(lamynus_core::settings::inspect_solid(m).unwrap().volume_mm3 > 0.);
                let [lo, hi] = bounds(e);
                assert!(hi[2] > lo[2]);
            }
        },
    );
}
#[test]
fn reducer() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("sphere");
    let mesh = lamynus_core::settings::sphere([0.; 3], 6., 48).unwrap();
    let n = mesh.faces.len();
    let a = add(&mut doc, Geometry::Mesh(mesh));
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 24),
        "MeshReducer",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 3.]),
        |w, r| {
            opts(w, &["Percent=25"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Mesh(m) = &e.geometry else {
                panic!("reduced")
            };
            m.validate(&Limits::default()).unwrap();
            let n1 = m.faces.len();
            assert!(n1 < n / 2 && n1 > n / 10, "{n}->{n1}");
            let [lo, hi] = bounds(e);
            near(lo, [-3.; 3], 0.25);
            near(hi, [3.; 3], 0.25);
        },
    );
}
#[test]
fn mapper() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("mapped");
    let a = cuboid(&mut doc, [0.; 3], [1.; 3], false);
    let b = line(&mut doc, [0., 4., 0.], [8., 4., 0.]);
    let d = line(&mut doc, [0.; 3], [8., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 25),
        "MeshMapper",
        |w, _| w.app.controller.select_objects(&[a, b, d]).unwrap(),
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let [lo, hi] = bounds(outputs(&doc, c, 1)[0]);
            near(lo, [0.; 3], 0.001);
            near(hi, [8., 4., 1.], 0.001);
        },
    );
}
#[test]
fn object_curve() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("copies");
    let a = line(&mut doc, [-5., 0., 0.], [5., 0., 0.]);
    let b = cuboid(&mut doc, [0.; 3], [1.; 3], false);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 22),
        "ObjectOnCrv",
        |w, _| w.app.controller.select_objects(&[a, b]).unwrap(),
        |w, r| {
            opts(
                w,
                &["Count=3", "StartPosition=20", "EndPosition=80", "ZOffset=2"],
            );
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut es = outputs(&doc, c, 3);
            es.sort_by(|a, b| a.placement.0[0][3].total_cmp(&b.placement.0[0][3]));
            for (e, x) in es.iter().zip([-3., 0., 3.]) {
                near(e.placement.point([0.; 3]).unwrap(), [x, 0., 2.], 0.001);
            }
        },
    );
}
#[test]
fn profile() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("profile");
    exercise(
        &f,
        &doc,
        (7, "Tools", 18),
        "Profile",
        |w, r| {
            opts(w, &["Width=4", "Height=2"]);
            w.point(r, [1., -2., 0.]);
        },
        |c| {
            let [lo, hi] = ranges(outputs(&doc, c, 1)[0]);
            near(lo, [-1., -2., 0.], 0.05);
            near(hi, [3., 0., 0.], 0.05);
        },
    );
}
#[test]
fn profile_fit_and_origin_after_selection() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("Fit and Origin");
    let outline = [
        [1., 2., 0.],
        [9., 2., 0.],
        [9., 4., 0.],
        [8., 5., 0.],
        [1., 5., 0.],
        [1., 2., 0.],
    ];
    let source = add(
        &mut doc,
        Geometry::Curve(lamynus_core::curve_build::polyline(&outline).unwrap()),
    );
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 18),
        "Profile",
        |w, r| w.pick(r, &[source], ViewId::LookingDown, [5., 2., 0.]),
        |w, r| {
            opts(w, &["Width=4", "Height=2", "Fit=No", "Origin=No"]);
            for (token, key) in [("Fit", "prof_fit"), ("Origin", "prof_origin")] {
                if r == Route::Cmd {
                    opts(w, &[&format!("{token}=Yes")]);
                } else {
                    w.rest();
                    let rect = w
                        .app
                        .command_option_token_rect(token)
                        .unwrap_or_else(|| panic!("missing {token} {}", w.note()));
                    w.click(rect.center(), PointerButton::Primary);
                }
                let b = w.app.controller.addon_builder().unwrap();
                assert_eq!(b.value(key).unwrap().display(), "true", "{r:?} {token}");
                assert_eq!(w.app.controller.document().entities, doc.entities);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let [lo, hi] = ranges(outputs(&doc, c, 1)[0]);
            near(lo, [-2., 0., 0.], 0.01);
            near(hi, [2., 2., 0.], 0.01);
        },
    );
}

const PROFILE_SHAPES: [(&str, &str); 14] = [
    ("flat", "Flat"),
    ("d", "D-Shape"),
    ("comfort", "Comfort"),
    ("court", "Court"),
    ("knife", "Knife"),
    ("double_knife", "Dbl Knife"),
    ("round", "Round"),
    ("beveled", "Bevel"),
    ("concave", "Concave"),
    ("cathedral", "Cathedral"),
    ("cushion", "Cushion"),
    ("euro_shank", "Euro"),
    ("channel", "Channel"),
    ("signet", "Signet"),
];

#[test]
fn profile_placer_library_mirrored() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("mirrored profile library");
    let rail = circle(&mut doc, [0.; 3], 8., true);
    let mut outlines = Vec::new();
    for (shape, label) in PROFILE_SHAPES {
        let reference = std::cell::OnceCell::new();
        exercise_with_setup(
            &f,
            &doc,
            (7, "Tools", 1),
            "ProfilePlacer",
            |w, r| w.pick(r, &[rail], ViewId::ThroughFinger, [0., 0., 8.]),
            |w, r| {
                if r == Route::Cmd {
                    let token = shape.replace('_', "");
                    opts(w, &["Mode=RingSet", "Mode=FreePlace", "Orientation=YAxis", &format!("Shape={token}")]);
                } else {
                    let other = if shape == "flat" { "Shape=round" } else { "Shape=flat" };
                    opts(w, &["Mode=ring_set", other]);
                    click_panel_label(w, "Free Place");
                    click_panel_label(w, label);
                }
                opts(w, &["Position=45", "Mirror=Yes"]);
                let b = w.app.controller.addon_builder().unwrap();
                assert_eq!(b.value("pp_shape").unwrap().display(), shape, "{r:?}");
                assert_eq!(b.value("pp_mode").unwrap().display(), "free_place");
                let tokens = b.tokens_tr(w.app.controller.tr());
                assert!(tokens.iter().all(|(k, _)| k != "pp_count"));
                assert!(tokens.iter().take(3).any(|(k, _)| k == "pp_position"));
                assert_eq!(w.app.controller.document().entities, doc.entities);
                w.confirm_beside_dialog(r);
            },
            |c| {
                let mut pair = outputs(&doc, c, 2);
                pair.sort_by_key(|e| points(e)[0][0].is_sign_positive());
                let a = points(pair[0]);
                let b = points(pair[1]);
                assert_eq!(a.len(), b.len());
                near(b[0], *b.last().unwrap(), 1e-6);
                let expected = reference.get_or_init(|| b.clone());
                assert_eq!(b.len(), expected.len());
                for ((p, q), ref_pt) in a.iter().zip(&b).zip(expected) {
                    let [x, y, z] = *q;
                    assert!((x - z).abs() < 1e-6 && x > 0., "{shape} at 45 degrees");
                    near(*p, [-x, y, z], 1e-6);
                    near(*q, *ref_pt, 1e-6);
                }
                let [lo, hi] = ranges(pair[1]);
                near([lo[1], hi[1], lo[0].hypot(lo[2])], [-2., 2., 8.], 0.06);
                assert!((hi[0].hypot(hi[2]) - 10.).abs() < 0.06);
            },
        );
        let outline = reference.into_inner().unwrap();
        assert!(!outlines.contains(&outline), "duplicate outline {shape}");
        outlines.push(outline);
        eprintln!("verified-mirrored-profile {shape}");
    }
}

#[test]
fn profile_library() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("Profile library");
    let mut outlines = Vec::new();
    for (shape, label) in PROFILE_SHAPES {
        let reference = std::cell::OnceCell::new();
        exercise(
            &f,
            &doc,
            (7, "Tools", 18),
            "Profile",
            |w, r| {
                opts(w, &["Width=4", "Height=2"]);
                if r == Route::Cmd {
                    opts(w, &[&format!("Shape={shape}")]);
                } else {
                    // A retained previous choice must not mask a missed click.
                    opts(
                        w,
                        &[if shape == "flat" {
                            "Shape=round"
                        } else {
                            "Shape=flat"
                        }],
                    );
                    click_panel_label(w, label);
                }
                let b = w.app.controller.addon_builder().unwrap();
                assert_eq!(b.value("prof_shape").unwrap().display(), shape, "{r:?}");
                w.point(r, [1., -2., 0.]);
            },
            |c| {
                let curve = outputs(&doc, c, 1)[0];
                let pts = points(curve);
                let [lo, hi] = ranges(curve);
                near(lo, [-1., -2., 0.], 0.06);
                near(hi, [3., 0., 0.], 0.06);
                near(pts[0], *pts.last().unwrap(), 1e-6);
                let local: Vec<_> = pts
                    .iter()
                    .map(|p| [p[0] - lo[0], p[1] - lo[1], p[2] - lo[2]])
                    .collect();
                let expected = reference.get_or_init(|| local.clone());
                assert_eq!(local.len(), expected.len());
                for (a, b) in local.iter().zip(expected) {
                    near(*a, *b, 1e-5);
                }
            },
        );
        let outline = reference.into_inner().unwrap();
        assert!(
            !outlines.contains(&outline),
            "duplicate profile shape {shape}"
        );
        outlines.push(outline);
        eprintln!("verified-profile {shape}");
    }
}

#[test]
fn merge() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("union");
    let a = circle(&mut doc, [-1., 0., 0.], 2., false);
    let b = circle(&mut doc, [1., 0., 0.], 2., false);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 19),
        "ProfileMerge",
        |w, _| w.app.controller.select_objects(&[a, b]).unwrap(),
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let [lo, hi] = ranges(outputs(&doc, c, 1)[0]);
            near(lo, [-3., -2., 0.], 0.06);
            near(hi, [3., 2., 0.], 0.06);
        },
    );
}
#[test]
fn end_cap() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("cap");
    let a = circle(&mut doc, [0.; 3], 2., false);
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 20),
        "ProfileEndCap",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [2., 0., 0.]),
        |w, r| {
            opts(w, &["Amount=1.5"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Surface(s) = &e.geometry else {
                panic!("cap")
            };
            let t = s.domain;
            let eval =
                |u, v| lamynus_core::surface_kernel::evaluate(s, u, v, &Limits::default()).unwrap();
            let p = eval(t[0][0], t[1][0]);
            assert!((p[0].hypot(p[1]) - 2.).abs() < 1e-4);
            near(eval(t[0][0], t[1][1]), [0., 0., 1.5], 0.001);
        },
    );
}
#[cfg(feature = "occt-brep")]
#[test]
fn weights() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("Gold");
    let b = lamynus_kernel::brep::box_brep([4., 3., 2.], 0.01, &Limits::default()).unwrap();
    let a = f.add_brep(&mut doc, b);
    check_routes(
        &f,
        &doc,
        (7, "Tools", 5),
        "MetalWeights",
        false,
        |w, r| {
            assert!(!w.app.controller.metal_panel_open());
            w.pick(r, &[a], ViewId::LookingDown, [2., 1., 2.]);
            assert!(w.app.controller.selected().contains(&a));
        },
        |w, _| {
            assert!(w.app.controller.metal_panel_open());
            calculate_gold(&mut w.app.controller).unwrap();
            let start = std::time::Instant::now();
            while w.app.controller.metal_worker_pending() {
                assert!(start.elapsed().as_secs() < 30);
                if let Some(res) = w.app.controller.poll_metal_worker() {
                    res.unwrap();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            // Calculate keeps the palette open. Close it before the next pick and replay.
            w.app.controller.close_metal_panel();
            w.rest();
        },
        |c| {
            let m = c.metal_report().unwrap();
            near(
                [m.volume_mm3, m.grams, m.dwt],
                [24., 0.372, 0.372 / 1.55517384],
                1e-6,
            );
        },
    );
}

#[test]
fn resize() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("resize");
    let rail = circle(&mut doc, [0.; 3], 8., true);
    let m = lamynus_addon_geom::mesh::torus(9., 1., 64, 16);
    let b = add(
        &mut doc,
        Geometry::Mesh(lamynus_core::geometry::Mesh {
            vertices: m.vertices.iter().map(|p| [p[0], -p[2], p[1]]).collect(),
            faces: m.triangles.into_iter().map(|tri| tri.to_vec()).collect(),
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
    );
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", 6),
        "RingResizer",
        |w, _| w.app.controller.select_objects(&[b, rail]).unwrap(),
        |w, r| {
            opts(
                w,
                &[
                    "SizeSystem=vnm",
                    "Sizes=18",
                    "Spacing=25",
                    "ProtectHead=Off",
                ],
            );
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let mut r = [f64::INFINITY, 0_f64];
            for [x, _, z] in jewelry::mesh_points(e) {
                let t = (x - 25.).hypot(z);
                r[0] = r[0].min(t);
                r[1] = r[1].max(t);
            }
            near([r[0], r[1], 0.], [9., 11., 0.], 0.001);
        },
    );
}

#[test]
fn pullback() {
    carve(8, "SurfacePullback");
}
#[test]
fn inset() {
    carve(24, "SurfaceInset");
}
fn carve(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = cuboid(&mut doc, [-5., -5., 0.], [5., 5., 3.], false);
    let ps = [
        [-2., -2., 3.],
        [2., -2., 3.],
        [2., 2., 3.],
        [-2., 2., 3.],
        [-2., -2., 3.],
    ];
    let b = add(
        &mut doc,
        Geometry::Curve(lamynus_core::curve_build::polyline(&ps).unwrap()),
    );
    exercise_with_setup(
        &f,
        &doc,
        (7, "Tools", slot - 1),
        cmd,
        |w, _| w.app.controller.select_objects(&[a, b]).unwrap(),
        |w, r| {
            if slot == 8 {
                opts(w, &["Mode=cap", "DropDepth=1", "BevelEdge=Off"]);
            } else {
                opts(w, &["Length=0.7", "Angle=15"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            if slot == 8 {
                let es = &c.document().entities;
                let volume = |e: &Entity| {
                    let Geometry::Mesh(m) = &e.geometry else {
                        panic!("mesh")
                    };
                    let m = lamynus_addon_geom::mesh::Mesh {
                        vertices: m.vertices.clone(),
                        triangles: m.faces.iter().map(|f| [f[0], f[1], f[2]]).collect(),
                    };
                    m.volume().abs()
                };
                let cap = es
                    .values()
                    .find(|e| !doc.entities.contains_key(&e.id))
                    .unwrap();
                near([volume(&es[&a]), volume(cap), 0.], [284., 16., 0.], 0.001);
            } else {
                let e = outputs(&doc, c, 1)[0];
                let Geometry::Surface(s) = &e.geometry else {
                    panic!("inset wall")
                };
                let t = s.domain;
                let eval =
                    |u, v| lamynus_core::surface_kernel::evaluate(s, u, v, &Limits::default()).unwrap();
                let p = eval(t[0][0], t[1][0]);
                let q = eval(t[0][0], t[1][1]);
                near(p, eval(t[0][1], t[1][0]), 0.001);
                assert!(
                    q[2] < p[2]
                        && ((p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]) - 0.7).abs()
                            < 0.001
                );
            }
        },
    );
}
