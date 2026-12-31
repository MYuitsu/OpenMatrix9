// SPDX-License-Identifier: LGPL-2.1-or-later
//! Solid page. Closed-form checks use the same source dimensions on all routes.
use super::*;
use lamynus_addon_geom::mesh::{Mesh as Triangles, cuboid};

pub(super) fn block(fixture: &Fixture, doc: &mut Document, lo: Point3, hi: Point3) -> ObjectId {
    let dims = std::array::from_fn(|i| hi[i] - lo[i]);
    let b = lamynus_kernel::brep::box_brep(dims, 0.01, &Limits::default()).unwrap();
    let a = fixture.add_brep(doc, b);
    doc.entities.get_mut(&a).unwrap().placement = lamynus_core::geometry::Transform::translation(lo);
    a
}

fn body(doc: &mut Document, m: Triangles) -> ObjectId {
    add(
        doc,
        Geometry::Mesh(lamynus_core::geometry::Mesh {
            vertices: m.vertices,
            faces: m.triangles.into_iter().map(|t| t.to_vec()).collect(),
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
    )
}

fn mesh(e: &Entity) -> Triangles {
    let Geometry::Mesh(m) = &e.geometry else {
        panic!("{}: expected mesh, got {:?}", e.label, e.geometry.kind())
    };
    m.validate(&Limits::default()).unwrap();
    let vertices = m
        .vertices
        .iter()
        .map(|&p| e.placement.point(p).unwrap())
        .collect();
    let triangles = m
        .faces
        .iter()
        .flat_map(|f| f[1..].windows(2).map(|v| [f[0], v[0], v[1]]))
        .collect();
    Triangles {
        vertices,
        triangles,
    }
}

fn measure(e: &Entity, expected: f64, tol: f64) {
    if let Geometry::Brep(b) = &e.geometry {
        let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
        assert!(m.closed && m.solids == 1 && m.naked_edges == 0, "{m:?}");
        assert!(
            (m.volume_mm3 - expected).abs() < tol,
            "{} vs {expected}",
            m.volume_mm3
        );
        return;
    }
    let m = mesh(e);
    let v = m.volume().abs();
    assert!(
        (v - expected).abs() < tol,
        "{}: {v} mm³, expected {expected} ± {tol}",
        e.label
    );
    assert!(m.is_closed(), "{}: open at {v} mm³", e.label);
}

fn square(doc: &mut Document, x: f64, y: f64, z: f64, a: f64) -> ObjectId {
    let pts = [
        [x - a, y - a, z],
        [x + a, y - a, z],
        [x + a, y + a, z],
        [x - a, y + a, z],
        [x - a, y - a, z],
    ];
    add(
        doc,
        Geometry::Curve(lamynus_core::curve_build::polyline(&pts).unwrap()),
    )
}

fn accept_picks(w: &mut Window, r: Route) {
    if w.app.controller.addon_collects_objects() {
        w.enter(r);
    }
}
fn number(w: &mut Window, s: &str) {
    w.app
        .controller
        .submit(s)
        .unwrap_or_else(|e| panic!("{s}: {e} {}", w.note()));
}

#[test]
fn union() {
    boolean(1, "BooleanUnion", 162.);
}
#[test]
fn difference() {
    boolean(2, "BooleanDifference", 82.);
}
#[test]
fn intersection() {
    boolean(3, "BooleanIntersection", 18.);
}
#[test]
fn two_objects() {
    boolean(4, "BooleanTwoObjects", 162.);
}

fn wait_boolean(w: &mut Window) {
    let start = std::time::Instant::now();
    while w.app.controller.boolean_union_worker_pending() {
        if let Some(result) = w.app.controller.poll_boolean_union_worker() {
            result.unwrap_or_else(|e| panic!("{e:?} {}", w.note()));
        } else {
            assert!(start.elapsed().as_secs() < 60, "{}", w.note());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}
fn boolean(slot: usize, cmd: &str, v: f64) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = block(&fixture, &mut doc, [-4., -3., -1.], [1., 2., 3.]);
    let b = block(&fixture, &mut doc, [-1., -1., 0.], [4., 3., 4.]);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            let pick = |w: &mut Window, id, p| {
                if r == Route::Cmd {
                    if slot == 2 {
                        w.app.controller.solid_difference_pick(id, false).unwrap();
                    } else {
                        w.app.controller.solid_boolean_pick(id, false).unwrap();
                    }
                } else {
                    w.click(w.pos(p), PointerButton::Primary);
                }
            };
            pick(w, a, [-3., 0., 3.]);
            if slot == 31 {
                pick(w, b, [3., 1., 4.]);
            }
            if matches!(slot, 2 | 3 | 31) {
                w.enter(r);
            }
            if slot == 31 {
                pick(w, a, [-3., 0., 3.]);
            }
            pick(w, b, [3., 1., 4.]);
            w.enter(r);
            wait_boolean(w);
            if slot == 4 {
                assert!(w.app.controller.solid_boolean_two_preview().is_some());
                w.enter(r);
                wait_boolean(w);
            }
        },
        |c| {
            if slot == 31 {
                let mut parts: Vec<_> = outputs(&doc, c, 3)
                    .into_iter()
                    .map(|e| {
                        let Geometry::Brep(b) = &e.geometry else {
                            panic!()
                        };
                        let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
                        assert!(m.closed && m.solids == 1);
                        m.volume_mm3
                    })
                    .collect();
                parts.sort_by(f64::total_cmp);
                near([parts[0], parts[1], parts[2]], [18., 62., 82.], 0.0001);
            } else if slot == 2 {
                // Difference replaces the target. DeleteInput=No keeps the cutter.
                assert!(!c.document().entities.contains_key(&a));
                assert_eq!(c.document().entities[&b], doc.entities[&b]);
                assert_eq!(c.document().entities.len(), 2);
                measure(
                    c.document().entities.values().find(|e| e.id != b).unwrap(),
                    v,
                    0.0001,
                );
            } else {
                measure(outputs(&doc, c, 1)[0], v, 0.0001);
            }
        },
    );
}

#[test]
fn split() {
    boolean(31, "BooleanSplit", 162.);
}

#[test]
fn cap() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("missing wall");
    let lim = Limits::default();
    let solid = lamynus_kernel::brep::box_brep([6., 4., 2.], 0.01, &lim).unwrap();
    let open = lamynus_kernel::editing::remove_face(&solid, 0, 0.01, &lim).unwrap();
    let a = fixture.add_brep(&mut doc, open);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 4),
        "Cap",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [3., 2., 2.]);
            w.enter(r);
        },
        |c| measure(&c.document().entities[&a], 48., 0.0001),
    );
}

#[test]
fn extract() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("extract top face");
    let a = block(&fixture, &mut doc, [-3., -2., 0.], [3., 2., 2.]);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 5),
        "ExtractSrf",
        |w, r| {
            if r == Route::Cmd {
                w.app.controller.select_objects(&[a]).unwrap();
                number(w, "5");
            } else {
                w.click(w.pos([1., 1., 2.]), PointerButton::Primary);
            }
            if w.app.controller.is_running() {
                w.enter(r);
            }
        },
        |c| {
            assert_eq!(c.document().entities.len(), 2);
            for e in c.document().entities.values() {
                let Geometry::Brep(b) = &e.geometry else {
                    panic!("expected face or shell")
                };
                let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
                let (count, area) = if e.id == a { (5, 64.) } else { (1, 24.) };
                assert_eq!(m.faces, count);
                assert!((m.area_mm2 - area).abs() < 0.001, "{m:?}");
            }
        },
    );
}

#[test]
fn extrusion() {
    profiles(9, "ExtrudeCrv");
}
#[test]
fn extrude_all() {
    profiles(10, "ExtrudeAll");
}
#[test]
fn pipe() {
    profiles(11, "Pipe");
}
#[test]
fn slab() {
    profiles(23, "Slab");
}

fn profiles(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = if slot == 23 {
        let poly = lamynus_core::curve_build::polyline(&[[-3., -2., 0.], [3., -2., 0.], [3., 2., 0.]])
            .unwrap();
        add(&mut doc, Geometry::Curve(poly))
    } else if slot == 11 {
        line(&mut doc, [-3., -2., 0.], [3., -2., 0.])
    } else {
        square(&mut doc, 0., 0., 0., 2.)
    };
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., -2., 0.]);
            accept_picks(w, r);
            if slot == 23 {
                w.app.set_object_snaps_enabled(false);
                w.point(r, [2., -1., 0.]);
            }
            number(w, if slot == 11 { "1" } else { "2" });
            if slot == 11 {
                number(w, "1");
                w.enter(r);
            }
        },
        |c| {
            let out = outputs(&doc, c, 1)[0];
            let v = match slot {
                11 => 6. * std::f64::consts::PI,
                23 => 18.,
                _ => 32.,
            };
            measure(out, v, 0.001);
        },
    );
}

#[test]
fn boss() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("boss");
    let border = lamynus_kernel::creation::Profile::new(vec![
        [-4., -4., 1.],
        [4., -4., 1.],
        [4., 4., 1.],
        [-4., 4., 1.],
    ])
    .unwrap();
    let face = lamynus_kernel::creation::planar(&border, 0.01, &Limits::default()).unwrap();
    let a = fixture.add_brep(&mut doc, face);
    let b = square(&mut doc, 0., 0., 3., 1.);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 20),
        "Boss",
        |w, r| {
            w.pick(r, &[b], ViewId::LookingDown, [1., 0., 3.]);
            w.enter(r);
            w.pick(r, &[a], ViewId::LookingDown, [3., 0., 1.]);
            if w.app.controller.is_running() {
                w.enter(r);
            }
        },
        |c| {
            let Geometry::Brep(b) = &c.document().entities[&a].geometry else {
                panic!()
            };
            let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
            assert_eq!(m.faces, 5);
            assert!((m.area_mm2 - 76.).abs() < 0.001, "{m:?}");
        },
    );
}
#[test]
fn make_hole() {
    plate(24, "MakeHole", 99.);
}
#[test]
fn linear_holes() {
    plate(25, "ArrayHole", 96.);
}
#[test]
fn polar_holes() {
    plate(26, "ArrayHolePolar", 96.);
}

fn plate(slot: usize, cmd: &str, volume: f64) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = body(&mut doc, cuboid([-5., -5., 0.], [5., 5., 1.]));
    let x = if slot == 26 { 3. } else { 0. };
    let b = square(&mut doc, x, 0., 1., 0.5);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            w.pick(r, &[b], ViewId::LookingDown, [x, 0.5, 1.]);
            w.pick(r, &[b, a], ViewId::LookingDown, [-5., 1., 1.]);
            accept_picks(w, r);
            w.app.set_object_snaps_enabled(false);
            match slot {
                21 => number(w, "2"),
                24 => w.enter(r),
                25 => {
                    number(w, "2");
                    number(w, "2");
                    for p in [[0.; 3], [2., 0., 0.], [0., 2., 0.]] {
                        w.point(r, p);
                    }
                }
                _ => {
                    w.point(r, [0.; 3]);
                    number(w, "4");
                    number(w, "360");
                }
            }
        },
        |c| measure(&c.document().entities[&a], volume, 0.001),
    );
}

#[test]
fn rib() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("rib to roof");
    let a = line(&mut doc, [-2., 0., 0.], [2., 0., 0.]);
    let b = body(&mut doc, cuboid([-5., -5., 3.], [5., 5., 4.]));
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 21),
        "Rib",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [1., 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [5., 0., 4.]);
            w.confirm_beside_dialog(r);
            w.confirm_beside_dialog(r);
        },
        |c| measure(outputs(&doc, c, 1)[0], 12., 0.001),
    );
}

#[test]
fn move_face() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("move side");
    let a = body(&mut doc, cuboid([-5., -5., -1.], [5., 5., 1.]));
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 27),
        "MoveFace",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [5., 1., 1.]);
            accept_picks(w, r);
            w.app.set_object_snaps_enabled(false);
            for x in [5., 5., 6.] {
                w.point(r, [x, 0., 0.]);
            }
        },
        |c| measure(&c.document().entities[&a], 220., 0.001),
    );
}

#[test]
fn solid_points() {
    point_edit((2, "Solid", 29), "SolidPtOnCmd");
}

#[test]
fn transform_solid_points() {
    point_edit((3, "Transform", 18), "TransformSolidPoints");
}

fn point_edit(menu: (usize, &str, usize), cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("edit corner");
    let a = body(&mut doc, cuboid([-2., -2., 0.], [2., 2., 2.]));
    exercise(
        &fixture,
        &doc,
        menu,
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [2., 0., 2.]);
            accept_picks(w, r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [2., 2., 0.]);
            w.point(r, [3., 3., 0.]);
            w.enter(r);
        },
        |c| {
            let m = mesh(&c.document().entities[&a]);
            assert!(m.is_closed());
            assert_eq!(m.vertices.len(), 8);
            assert!(
                m.vertices.iter().any(|p| (p[0] - 3.).abs() < 0.001
                    && (p[1] - 3.).abs() < 0.001
                    && (p[2] - 2.).abs() < 0.001),
                "{:?}",
                m.vertices
            );
        },
    );
}

#[test]
fn move_hole() {
    let fixture = Fixture::new();
    let mut source = Document::with_template_tolerance("move rim");
    let a = body(&mut source, cuboid([-5., -5., -1.], [5., 5., 0.]));
    let b = square(&mut source, 0., 0., 0., 0.5);
    let mut setup = fixture.window(&source);
    let c = &mut setup.app.controller;
    c.select_objects(&[b, a]).unwrap();
    c.submit("MakeHole").unwrap();
    c.submit("").unwrap();
    let mut doc = c.document().clone();
    doc.entities.remove(&b);
    measure(&doc.entities[&a], 99., 0.001);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 26),
        "MoveHole",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-5., 0., 0.]);
            accept_picks(w, r);
            w.app.set_object_snaps_enabled(false);
            for p in [[0.5, 0.1, 0.], [0.; 3], [2., 1., 0.]] {
                w.point(r, p);
            }
        },
        |c| {
            let e = &c.document().entities[&a];
            measure(e, 99., 0.001);
            let m = mesh(e);
            for x in [1.5, 2.5] {
                for y in [0.5, 1.5] {
                    assert!(m.vertices.iter().any(|p| (p[0] - x).abs() < 0.001
                        && (p[1] - y).abs() < 0.001
                        && p[2].abs() < 0.001));
                }
            }
        },
    );
}

#[test]
fn text() {
    use lamynus_addons::settings::SettingValue as V;
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("straight type");
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 7),
        "Text",
        |w, r| {
            for (key, value) in [
                ("text_string", V::Str("I".into())),
                (
                    "text_font_other",
                    V::Str(
                        if cfg!(windows) {
                            "Arial"
                        } else {
                            "DejaVu Sans"
                        }
                        .into(),
                    ),
                ),
                ("text_height", V::Float(5.)),
                ("text_depth", V::Float(1.5)),
                ("text_fillet", V::Float(0.)),
            ] {
                w.app.controller.set_builder_value(key, value).unwrap();
            }
            w.point(r, [2., -1., 0.]);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Brep(b) = &e.geometry else {
                panic!("expected extruded text")
            };
            let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
            let [x, y, z, u, v, w] = m.bounds_mm;
            assert!(
                u > x && x >= 1.999 && v > y && z.abs() < 0.001 && (w - 1.5).abs() < 0.001,
                "{m:?}"
            );
            measure(e, (u - x) * (v - y) * 1.5, 0.001);
        },
    );
}

#[test]
fn multi_pipe() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("pair of pipes");
    let [a, b] = [-2., 2.].map(|y| line(&mut doc, [-3., y, 0.], [3., y, 0.]));
    exercise(
        &fixture,
        &doc,
        (2, "Solid", 32),
        "SolidGVDMultiPipe",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., -2., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [1., 2., 0.]);
            w.enter(r);
            number(w, "1");
            if w.app.controller.is_running() {
                number(w, "1");
            }
            if w.app.controller.is_running() {
                w.enter(r);
            }
        },
        |c| {
            for e in outputs(&doc, c, 2) {
                measure(e, 6. * std::f64::consts::PI, 0.001);
            }
        },
    );
}

#[test]
fn create_solid() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("six faces");
    let lim = Limits::default();
    let b = lamynus_kernel::brep::box_brep([4., 3., 2.], 0.01, &lim).unwrap();
    let faces: Vec<_> = (0..6)
        .map(|i| {
            let face = lamynus_kernel::editing::extract_face(&b, i, 0.01, &lim).unwrap();
            fixture.add_brep(&mut doc, face)
        })
        .collect();
    exercise_with_setup(
        &fixture,
        &doc,
        (2, "Solid", 31),
        "CreateSolid",
        |w, _| {
            w.app.controller.select_objects(&faces).unwrap();
        },
        |w, r| w.enter(r),
        |c| measure(outputs(&doc, c, 1)[0], 24., 0.0001),
    );
}

#[test]
fn shell() {
    edge_or_face(false);
}
#[test]
fn fillet_edge() {
    edge_or_face(true);
}

fn edge_or_face(fillet: bool) {
    use lamynus_scene::scene::Subelement;
    let fixture = Fixture::new();
    let (slot, cmd) = if fillet {
        (7, "FilletEdge")
    } else {
        (29, "Shell")
    };
    let mut doc = Document::with_template_tolerance(cmd);
    let a = block(&fixture, &mut doc, [-2., -2., 0.], [2., 2., 4.]);
    exercise(
        &fixture,
        &doc,
        (2, "Solid", slot - 1),
        cmd,
        |w, r| {
            number(
                w,
                if fillet {
                    "NextRadius=0.5"
                } else {
                    "Thickness=0.5"
                },
            );
            let pick = |w: &mut Window| {
                if r == Route::Cmd {
                    let c = &mut w.app.controller;
                    let Geometry::Brep(b) = &c.document().entities[&a].geometry else {
                        unreachable!()
                    };
                    let scene = c.scene().unwrap();
                    let reference = lamynus_app::session::SelectedSubobject {
                        root: a,
                        path: vec![],
                        source: scene.objects.iter().find(|o| o.root == a).unwrap().source,
                        world_epoch: scene.epoch,
                        subset: if fillet {
                            Subelement::BrepEdge(b.topology().edges[0])
                        } else {
                            Subelement::BrepFace(b.topology().faces[0])
                        },
                    };
                    if fillet {
                        c.solid_fillet_pick_edge(reference).unwrap();
                    } else {
                        c.solid_extract_pick_face(reference).unwrap();
                    }
                } else {
                    let p = if fillet { [0., -2., 4.] } else { [0., 1., 4.] };
                    w.click(w.view_point(ViewId::Perspective, p), PointerButton::Primary);
                    if !w.app.ambiguous_candidates().is_empty() {
                        w.rest();
                        let popup = w
                            .ctx
                            .memory(|m| m.area_rect(egui::Id::new("lamynus-pick-popup")))
                            .unwrap();
                        w.click(popup.min + Vec2::new(34., 35.), PointerButton::Primary);
                    }
                }
            };
            pick(w);
            if !fillet {
                assert_eq!(w.app.controller.subselection().len(), 1, "{r:?}");
                if r == Route::Cmd {
                    w.app.controller.submit("Undo").unwrap();
                } else {
                    w.rest();
                    let undo = w.app.command_option_token_rect("Undo").unwrap();
                    w.click(undo.center(), PointerButton::Primary);
                }
                assert!(
                    w.app.controller.subselection().is_empty(),
                    "{r:?} {}",
                    w.note()
                );
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                assert_eq!(w.app.controller.document().entities, doc.entities);
                pick(w);
                assert_eq!(w.app.controller.subselection().len(), 1, "{r:?}");
            }
            w.enter(r);
            if fillet {
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                assert!(
                    w.app.controller.solid_fillet_preview().is_some(),
                    "{}",
                    w.note()
                );
                w.enter(r);
            }
        },
        |c| {
            let v = if fillet {
                64. - (1. - std::f64::consts::FRAC_PI_4)
            } else {
                64. - 3. * 3. * 3.5
            };
            measure(&c.document().entities[&a], v, 0.001);
        },
    );
}

#[test]
fn tools_boolean() {
    builder_difference((7, "Tools", 28));
}
#[test]
fn cutters_boolean() {
    builder_difference((10, "Cutters", 10));
}
fn builder_difference(menu: (usize, &str, usize)) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("builder difference");
    let a = body(&mut doc, cuboid([-4., -3., -1.], [1., 2., 3.]));
    let b = body(&mut doc, cuboid([-1., -1., 0.], [4., 3., 4.]));
    exercise_with_setup(
        &f,
        &doc,
        menu,
        "BooleanBuilder",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [-3., 0., 3.]),
        |w, r| {
            w.app.controller.submit("KeepCutters=No").unwrap();
            w.confirm_beside_dialog(r);
            w.pick(r, &[b], ViewId::LookingDown, [3., 0., 4.]);
            w.confirm_beside_dialog(r);
            let start = std::time::Instant::now();
            while w.app.controller.boolean_builder_worker_pending() {
                if let Some(res) = w.app.controller.poll_boolean_builder_worker() {
                    res.unwrap();
                    break;
                }
                assert!(start.elapsed().as_secs() < 60);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        },
        |c| {
            let out = &c.document().entities;
            assert_eq!(out.len(), 1);
            measure(&out[&a], 100. - 2. * 3. * 3., 0.001);
        },
    );
}

#[test]
fn dupedge_brep_keeps_two_edges_after_a_miss() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("DupEdge on a placed BRep");
    let root = block(&fixture, &mut doc, [-10., -6., 0.], [10., 6., 8.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 38),
        "DupEdge",
        |w, route| {
            let first = w.view_point(ViewId::Perspective, [-10., 3., 8.]);
            let second = w.view_point(ViewId::Perspective, [-5., 6., 8.]);
            w.click(first, PointerButton::Primary);
            assert_eq!(w.app.controller.subselection().len(), 1, "{}", w.note());
            w.click(first, PointerButton::Primary);
            assert!(w.app.controller.subselection().is_empty());
            if route == Route::Cmd {
                assert!(w.app.controller.submit("").is_err());
            } else {
                w.confirm();
                assert!(
                    w.app
                        .status_line()
                        .contains("Select at least one BRep edge"),
                    "{}",
                    w.note()
                );
            }
            assert_eq!(w.app.controller.document().entities.len(), 1);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            w.click(first, PointerButton::Primary);
            w.click(second, PointerButton::Primary);
            assert!(
                w.app.status_line().contains("2 edges selected"),
                "{}",
                w.note()
            );
            let edges = w.app.controller.subselection().to_vec();
            assert_eq!(edges.len(), 2, "{}", w.note());
            let blank = w.app.view_rects[&ViewId::Perspective].right_bottom() - Vec2::splat(30.);
            w.click(blank, PointerButton::Primary);
            assert_eq!(w.app.controller.subselection(), edges.as_slice());
            if route == Route::Cmd {
                w.enter(route);
            } else {
                w.click(blank, PointerButton::Secondary);
            }
        },
        |c| {
            assert_eq!(c.document().entities[&root], doc.entities[&root]);
            let curves = outputs(&doc, c, 2);
            for end in [[-10., -6., 8.], [10., 6., 8.]] {
                let vertex = [-10., 6., 8.];
                let equal = |p: Point3, q: Point3| (0..3).all(|i| (p[i] - q[i]).abs() < 1e-7);
                assert!(
                    curves.iter().any(|e| {
                        let ps = points(e);
                        let last = *ps.last().unwrap();
                        (equal(ps[0], vertex) && equal(last, end))
                            || (equal(last, vertex) && equal(ps[0], end))
                    }),
                    "missing edge {vertex:?} to {end:?}"
                );
            }
        },
    );
}
