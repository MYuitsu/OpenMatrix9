// SPDX-License-Identifier: LGPL-2.1-or-later
//! Complete commands via typed input first, then a real icon, then the
//! history item produced by that click. Never seed History for these tests.
use super::*;
use lamynus_core::{identity::ObjectId, model::Entity};

struct Fixture {
    app: Option<Arc<Mutex<Host>>>,
    dir: PathBuf,
    features: Vec<(String, Option<String>)>,
    #[cfg(feature = "occt-brep")]
    breps: std::cell::RefCell<std::collections::BTreeMap<ObjectId, lamynus_core::brep::Brep>>,
}

impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("lamynus-routes-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self {
            app: Some(replay_host(&dir)),
            features: features(),
            dir,
            #[cfg(feature = "occt-brep")]
            breps: Default::default(),
        }
    }

    #[cfg(feature = "occt-brep")]
    fn add_brep(&self, doc: &mut Document, body: lamynus_core::brep::Brep) -> ObjectId {
        let source = body.clone().into_canonical_and_representation().0;
        let id = add(doc, Geometry::Brep(source));
        self.breps.borrow_mut().insert(id, body);
        id
    }

    fn window(&self, doc: &Document) -> Window {
        let names: Vec<_> = self
            .features
            .iter()
            .map(|(id, c)| FeatureName {
                id,
                command: c.as_deref(),
            })
            .collect();
        #[cfg(feature = "occt-brep")]
        let mut app = if doc
            .entities
            .values()
            .any(|e| matches!(e.geometry, Geometry::Brep(_)))
        {
            let mut displays = lamynus_core::legacy_v4::LegacyDisplays::default();
            let mut fresh = doc.clone();
            for e in fresh.entities.values_mut() {
                if let Geometry::Brep(source) = &mut e.geometry {
                    let fixtures = self.breps.borrow();
                    let original = &fixtures[&e.id];
                    let body = lamynus_core::brep::Brep::from_native(
                        original.source().to_owned(),
                        original.display().clone(),
                        &Limits::default(),
                    )
                    .unwrap();
                    let (canonical, display) = body.into_canonical_and_representation();
                    *source = canonical.clone();
                    displays.occt.push((canonical, display));
                }
            }
            let c =
                Controller::test_with_legacy_displays(fresh, Limits::default(), displays).unwrap();
            MatrixApp::from_controller(c).unwrap()
        } else {
            MatrixApp::new(doc.clone()).unwrap()
        };
        #[cfg(not(feature = "occt-brep"))]
        let mut app = MatrixApp::new(doc.clone()).unwrap();
        app.controller
            .attach_addons(self.app.as_ref().unwrap().clone(), &names);
        Window::new(app)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        drop(self.app.take());
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Cmd,
    Menu,
    History,
}

impl Window {
    fn enter(&mut self, route: Route) {
        if route == Route::Cmd {
            self.app
                .controller
                .submit("")
                .unwrap_or_else(|e| panic!("{e:?} {}", self.note()));
        } else {
            self.confirm();
        }
    }

    // Floating adjustment dialogs can overlap the top view.
    fn confirm_beside_dialog(&mut self, route: Route) {
        if route == Route::Cmd {
            self.enter(route);
        } else {
            self.click(
                self.app.view_rects[&ViewId::ThroughFinger].left_bottom() + Vec2::new(32., -32.),
                PointerButton::Secondary,
            );
        }
    }

    fn pick(&mut self, route: Route, ids: &[ObjectId], view: ViewId, point: Point3) {
        if route == Route::Cmd {
            self.app.controller.workspace.active = view;
            self.app.controller.note_session_pick(Some(point));
            self.app.controller.select_objects(ids).unwrap();
            self.app.controller.refresh_addon_session();
        } else {
            self.click(self.view_point(view, point), PointerButton::Primary);
            if !self.app.ambiguous_candidates().is_empty() {
                let target = ids.last().unwrap();
                let index = self
                    .app
                    .ambiguous_candidates()
                    .iter()
                    .position(|id| id == target)
                    .unwrap_or_else(|| {
                        panic!(
                            "missing {target:?} in {:?}",
                            self.app.ambiguous_candidates()
                        )
                    });
                self.rest();
                let popup = self
                    .ctx
                    .memory(|m| m.area_rect(egui::Id::new("lamynus-pick-popup")))
                    .unwrap();
                let row = popup.min + Vec2::new(34., 35. + index as f32 * 21.);
                self.click(row, PointerButton::Primary);
                assert!(
                    self.app.ambiguous_candidates().is_empty(),
                    "{}",
                    self.note()
                );
                assert!(
                    self.app.controller.selected().contains(target),
                    "{}",
                    self.note()
                );
            }
        }
    }

    fn point(&mut self, route: Route, p: Point3) {
        if route == Route::Cmd {
            self.app
                .controller
                .submit(&format!("{},{},{}", p[0], p[1], p[2]))
                .unwrap_or_else(|e| panic!("point {p:?}: {e:?} {}", self.note()));
        } else {
            self.click(self.pos(p), PointerButton::Primary);
        }
    }

    pub(super) fn last_icon(&mut self) {
        self.rest();
        let n = self.app.controller.recent().len();
        assert!(n > 0, "no committed command in History: {}", self.note());
        let icon = self.app.rail_icon_rects[n - 1];
        let rail = self.app.sidebar_content_rect.unwrap();
        assert!(
            rail.contains(icon.center()),
            "History icon {icon:?} outside {rail:?}"
        );
        self.click(icon.center(), PointerButton::Primary);
    }
}

fn panel_label(w: &mut Window, label: &str) -> Option<Pos2> {
    let mut raw = lamynus_app::ui::menu_test_input(vec![]);
    eframe::App::raw_input_hook(&mut w.app, &w.ctx, &mut raw);
    w.ctx
        .run_ui(raw, |ui| w.app.show(ui))
        .shapes
        .iter()
        .find_map(|shape| {
            let egui::Shape::Text(text) = &shape.shape else {
                return None;
            };
            let p = text.pos + text.galley.size() / 2.;
            (text.galley.job.text == label && shape.clip_rect.contains(p)).then_some(p)
        })
}

fn click_panel_label(w: &mut Window, label: &str) {
    w.rest();
    let point = panel_label(w, label)
        .unwrap_or_else(|| panic!("missing visible panel control {label} {}", w.note()));
    w.click(point, PointerButton::Primary);
}

fn exercise(
    fixture: &Fixture,
    doc: &Document,
    menu: (usize, &str, usize),
    alias: &str,
    act: impl Fn(&mut Window, Route),
    check: impl Fn(&Controller),
) {
    exercise_with_setup(fixture, doc, menu, alias, |_, _| {}, act, check);
}

fn exercise_with_setup(
    fixture: &Fixture,
    doc: &Document,
    menu: (usize, &str, usize),
    alias: &str,
    prepare: impl Fn(&mut Window, Route),
    act: impl Fn(&mut Window, Route),
    check: impl Fn(&Controller),
) {
    check_routes(fixture, doc, menu, alias, true, prepare, act, check);
}

fn check_routes(
    fixture: &Fixture,
    doc: &Document,
    menu: (usize, &str, usize),
    alias: &str,
    edits: bool,
    prepare: impl Fn(&mut Window, Route),
    act: impl Fn(&mut Window, Route),
    check: impl Fn(&Controller),
) {
    let mut mouse = None;
    let (tab, category, slot) = menu;
    for route in [Route::Cmd, Route::Menu, Route::History] {
        let mut w = mouse.take().unwrap_or_else(|| fixture.window(doc));
        let c = &mut w.app.controller;
        assert_eq!(c.document().entities, doc.entities);
        c.clear_selection();
        c.workspace.active = ViewId::LookingDown;
        let old = c.recent().clone();
        prepare(&mut w, route);
        match route {
            Route::Cmd => w
                .app
                .controller
                .submit(alias)
                .unwrap_or_else(|e| panic!("{alias}: {e}")),
            Route::Menu => w.icon(tab, category, slot),
            Route::History => w.last_icon(),
        }
        assert_eq!(
            *w.app.controller.recent(),
            old,
            "{alias} started with an extra entry"
        );
        act(&mut w, route);
        let c = &w.app.controller;
        assert!(
            !c.is_running() && c.addon_session().is_none() && c.addon_builder().is_none(),
            "{route:?} {alias} did not finish: {}",
            w.note()
        );
        assert_eq!(
            c.coordinator().undo_len(),
            usize::from(edits),
            "{route:?} {alias}: {}",
            w.note()
        );
        check(c);
        let page = visible_menu_page(c, category);
        let key = page[slot].as_str();
        let code = c.icon_addon(key).unwrap_or_else(|| key.to_owned());
        let history_key = c
            .icon_target(key, None)
            .map(|target| target.command)
            .unwrap_or_else(|| code.clone());
        assert_eq!(
            c.recent().len(),
            old.len() + 1,
            "{route:?} {alias} {:?}",
            c.recent()
        );
        assert_eq!(c.recent().back(), Some(&history_key), "{route:?} {alias}");
        assert_eq!(
            c.repeat_slot(),
            Some(history_key.as_str()),
            "{route:?} {alias}"
        );
        let c = &mut w.app.controller;
        if !edits {
            assert_eq!(
                c.document().entities,
                doc.entities,
                "{route:?} {alias} mutated the drawing"
            );
            if route == Route::Menu {
                mouse = Some(w);
            }
            eprintln!("verified-run {category} {} {code} {route:?}", slot + 1);
            continue;
        }
        let result = c.document().entities.clone();
        c.undo().unwrap();
        assert_eq!(
            c.document().entities,
            doc.entities,
            "{route:?} {alias} Undo"
        );
        c.redo().unwrap();
        assert_eq!(c.document().entities, result, "{route:?} {alias} Redo");
        if route == Route::Menu {
            c.undo().unwrap();
            mouse = Some(w);
        }
        eprintln!("verified-run {category} {} {code} {route:?}", slot + 1);
    }
}

fn add(doc: &mut Document, g: Geometry) -> ObjectId {
    let e = Entity::new("input", g, doc.current_layer);
    let id = e.id;
    doc.entities.insert(id, e);
    id
}

fn line(doc: &mut Document, start: Point3, end: Point3) -> ObjectId {
    add(
        doc,
        Geometry::Curve(Curve::Line {
            start,
            end,
            domain: [0., 1.],
        }),
    )
}

fn outputs<'a>(doc: &Document, c: &'a Controller, count: usize) -> Vec<&'a Entity> {
    for (id, source) in &doc.entities {
        assert_eq!(&c.document().entities[id], source, "source was modified");
    }
    let result: Vec<_> = c
        .document()
        .entities
        .values()
        .filter(|e| !doc.entities.contains_key(&e.id))
        .collect();
    assert_eq!(result.len(), count);
    result
}

fn near(p: Point3, q: Point3, tolerance: f64) {
    assert!(
        (0..3).all(|i| (p[i] - q[i]).abs() <= tolerance),
        "{p:?} vs {q:?}"
    );
}

fn points(e: &Entity) -> Vec<Point3> {
    let Geometry::Curve(curve) = &e.geometry else {
        panic!("expected a curve")
    };
    lamynus_core::curve_ops::sample_curve(curve, 65, &Limits::default())
        .unwrap()
        .into_iter()
        .map(|p| e.placement.point(p).unwrap())
        .collect()
}

fn project_case(pull: bool) {
    // Book 1 pp. 150–152. The normal foot on z=y/2 of (x,0,3)
    // is (x,1.2,0.6). Projection along the top view gives (x,0,0).
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("sloping target");
    let a = line(&mut doc, [-3., 0., 3.], [3., 0., 3.]);
    let t = 5f64.sqrt();
    let plane = lamynus_core::surface_kernel::plane(
        [-6., -4., -2.],
        [1., 0., 0.],
        [0., 2. / t, 1. / t],
        12.,
        4. * t,
        &Limits::default(),
    )
    .unwrap();
    let b = add(&mut doc, Geometry::Surface(plane));
    let (slot, cmd, y, z) = if pull {
        (14, "Pull", 1.2, 0.6)
    } else {
        (15, "Project", 0., 0.)
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [0., 0., 3.]);
            w.enter(r);
            assert_eq!(w.app.controller.document().entities, doc.entities);
            w.pick(r, &[a, b], ViewId::LookingDown, [2., 4., 2.]);
            w.enter(r);
        },
        |c| {
            let pts = points(outputs(&doc, c, 1)[0]);
            near(pts[0], [-3., y, z], 0.001);
            near(*pts.last().unwrap(), [3., y, z], 0.001);
            for p in pts {
                near(p, [p[0], y, z], 0.001);
            }
        },
    );
}

#[test]
fn pullback_sloped() {
    project_case(true);
}

#[test]
fn project_sloped() {
    project_case(false);
}

#[test]
fn intersection() {
    crossing(false);
}

#[test]
fn intersect_sets() {
    crossing(true);
}

fn crossing(sets: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("intersection");
    let a = line(&mut doc, [-5., 1., 0.], [4., 1., 0.]);
    let b = line(&mut doc, [2., -4., 0.], [2., 5., 0.]);
    let (slot, cmd) = if sets {
        (57, "IntersectTwoSets")
    } else {
        (16, "Intersect")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-3., 1., 0.]);
            if sets {
                w.enter(r);
            }
            w.pick(r, &[a, b], ViewId::LookingDown, [2., -3., 0.]);
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Point(p) = e.geometry else {
                panic!("expected intersection point")
            };
            near(e.placement.point(p).unwrap(), [2., 1., 0.], 1e-8);
        },
    );
}

fn marker(slot: usize, cmd: &str, expected: &[f64]) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-5., 1., 2.], [5., 1., 2.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-1., 1., 2.]);
            w.enter(r);
            if slot == 35 {
                assert_eq!(w.app.controller.document().entities, doc.entities);
                w.app.controller.submit("5").unwrap();
            }
        },
        |c| {
            let mut pts: Vec<_> = outputs(&doc, c, expected.len())
                .into_iter()
                .map(|e| {
                    let Geometry::Point(p) = e.geometry else {
                        panic!("expected point")
                    };
                    e.placement.point(p).unwrap()
                })
                .collect();
            pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
            for (&x, p) in expected.iter().zip(pts) {
                near(p, [x, 1., 2.], 1e-6);
            }
        },
    );
}

#[test]
fn mark_start() {
    marker(31, "CrvStart", &[-5.]);
}

#[test]
fn mark_end() {
    marker(32, "CrvEnd", &[5.]);
}

#[test]
fn divide() {
    marker(35, "Divide", &[-5., -3., -1., 1., 3., 5.]);
}

fn check_segment(e: &Entity, a: Point3, b: Point3, tol: f64) {
    let pts = points(e);
    let mut length = 0.;
    for pair in pts.windows(2) {
        length += (0..3)
            .map(|i| (pair[0][i] - pair[1][i]).powi(2))
            .sum::<f64>()
            .sqrt();
    }
    let expected = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
    assert!((length - expected).abs() < tol, "{length} vs {expected}");
    near(pts[0], a, tol);
    near(*pts.last().unwrap(), b, tol);
    let axis = (0..3)
        .max_by(|&i, &j| (a[i] - b[i]).abs().total_cmp(&(a[j] - b[j]).abs()))
        .unwrap();
    for p in pts {
        let t = (p[axis] - a[axis]) / (b[axis] - a[axis]);
        near(p, std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t), tol);
    }
}

fn parallel_lines(tween: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("parallel lines");
    let a = line(&mut doc, [-5., -3., 0.], [5., -3., 0.]);
    let b = line(&mut doc, [-5., 1., 2.], [5., 1., 2.]);
    let (slot, cmd) = if tween {
        (37, "TweenCurves")
    } else {
        (58, "MeanCrv")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-1., -3., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [-1., 1., 2.]);
            if tween {
                let session = w.app.controller.addon_session().unwrap();
                assert_eq!(session.reply.preview.len(), 1);
                assert_eq!(w.app.controller.document().entities, doc.entities);
                if r == Route::Cmd {
                    w.enter(r);
                } else {
                    w.dialog_click("OK");
                }
            }
        },
        |c| {
            check_segment(outputs(&doc, c, 1)[0], [-5., -1., 1.], [5., -1., 1.], 0.001);
        },
    );
}

#[test]
fn tween() {
    parallel_lines(true);
}

#[test]
fn mean() {
    parallel_lines(false);
}

#[test]
fn offset() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("offset");
    let a = line(&mut doc, [-5., -2., 0.], [5., -2., 0.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 17),
        "Offset",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-1., -2., 0.]);
            w.app.controller.submit("2").unwrap();
            w.point(r, [1., 3., 0.]);
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [-5., 0., 0.], [5., 0., 0.], 0.001),
    );
}

#[test]
fn plane() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("plane");
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 4),
        "Plane",
        |w, r| {
            w.point(r, [1., -1., 0.]);
            assert!(w.app.controller.document().entities.is_empty());
            w.point(r, [5., 2., 0.]);
        },
        |c| check_corners(c, [1., -1.], [5., 2.]),
    );
}

fn patch(doc: &mut Document) -> ObjectId {
    let plane = lamynus_core::surface_kernel::plane(
        [-5., -3., 1.],
        [1., 0., 0.],
        [0., 1., 0.],
        10.,
        6.,
        &Limits::default(),
    )
    .unwrap();
    add(doc, Geometry::Surface(plane))
}

#[test]
fn extract_iso() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("isocurve");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 19),
        "ExtractIsocurve",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [2., 1., 0.]);
            w.enter(r);
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [2., -3., 1.], [2., 3., 1.], 0.001),
    );
}

#[test]
fn create_uv() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("UV");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 23),
        "CreateUVCrv",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.enter(r);
        },
        |c| {
            let pts = points(outputs(&doc, c, 1)[0]);
            near(pts[0], *pts.last().unwrap(), 1e-7);
            for p in pts {
                let [x, y, z] = p;
                assert!(
                    z.abs() < 1e-7
                        && (-1e-6..=10.000001).contains(&x)
                        && (-1e-6..=6.000001).contains(&y)
                );
                assert!(
                    x.abs()
                        .min((x - 10.).abs())
                        .min(y.abs())
                        .min((y - 6.).abs())
                        < 1e-6
                );
            }
        },
    );
}

#[test]
fn apply_uv() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("apply UV");
    let a = patch(&mut doc);
    let b = line(&mut doc, [1., 4., 0.], [5., 4., 0.]);
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 24),
        "ApplyCrv",
        |w, r| {
            w.pick(r, &[b], ViewId::LookingDown, [2., 4., 0.]);
            w.pick(r, &[b, a], ViewId::LookingDown, [1., 3., 1.]);
            w.enter(r);
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [-4., 1., 1.], [0., 1., 1.], 0.001),
    );
}

#[test]
fn planar_surface() {
    surface_boundary(true);
}
#[test]
fn edge_surface() {
    surface_boundary(false);
}

fn surface_boundary(planar: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("surface boundary");
    let (slot, cmd) = if planar {
        (3, "PlanarSrf")
    } else {
        (12, "EdgeSrf")
    };
    let (a, b, y1, y2) = if planar {
        let mut rect = |x: f64, y: f64| {
            add(
                &mut doc,
                Geometry::Curve(
                    lamynus_core::curve_build::rectangle(
                        [-x, -y, 0.],
                        [1., 0., 0.],
                        [0., 1., 0.],
                        2. * x,
                        2. * y,
                    )
                    .unwrap(),
                ),
            )
        };
        (rect(4., 3.), rect(2., 1.), 3., 1.)
    } else {
        (
            line(&mut doc, [-4., -3., 0.], [4., -3., 0.]),
            line(&mut doc, [-4., 3., 0.], [4., 3., 0.]),
            -3.,
            3.,
        )
    };
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., y1, 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., y2, 0.]);
            assert_eq!(w.app.controller.document().entities, doc.entities);
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            if planar {
                let Geometry::Brep(body) = &e.geometry else {
                    panic!("trimmed face expected")
                };
                let m = lamynus_kernel::creation::measure(body, &Limits::default()).unwrap();
                assert_eq!(m.faces, 1);
                assert!((m.area_mm2 - 40.).abs() < 1e-5);
            } else {
                check_corners(c, [-4., -3.], [4., 3.]);
            }
        },
    );
}

#[test]
fn fillet() {
    join_corner(false);
}
#[test]
fn chamfer() {
    join_corner(true);
}

fn join_corner(chamfer: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("right angle");
    let a = line(&mut doc, [-5., 0., 0.], [0., 0., 0.]);
    let b = line(&mut doc, [0., 0., 0.], [0., 5., 0.]);
    let (slot, cmd) = if chamfer {
        (22, "Chamfer")
    } else {
        (20, "Fillet")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-2., 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 2., 0.]);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 3);
            check_segment(
                &c.document().entities[&a],
                [-5., 0., 0.],
                [-1., 0., 0.],
                0.001,
            );
            check_segment(
                &c.document().entities[&b],
                [0., 1., 0.],
                [0., 5., 0.],
                0.001,
            );
            let e = c
                .document()
                .entities
                .values()
                .find(|e| e.id != a && e.id != b)
                .unwrap();
            if chamfer {
                check_segment(e, [-1., 0., 0.], [0., 1., 0.], 0.001);
            } else {
                let ps = points(e);
                near(ps[0], [-1., 0., 0.], 0.001);
                near(*ps.last().unwrap(), [0., 1., 0.], 0.001);
                for p in ps {
                    assert!(((p[0] + 1.).hypot(p[1] - 1.) - 1.).abs() < 0.001 && p[2].abs() < 1e-7);
                }
            }
        },
    );
}

#[test]
fn fillet_corners() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("round polyline");
    let poly =
        lamynus_core::curve_build::polyline(&[[-5., 0., 0.], [0., 0., 0.], [0., 5., 0.]]).unwrap();
    let a = add(&mut doc, Geometry::Curve(poly));
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 21),
        "FilletCorners",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-2., 0., 0.]);
            w.enter(r);
            w.app.controller.submit("1").unwrap();
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let ps = points(&c.document().entities[&a]);
            near(ps[0], [-5., 0., 0.], 1e-6);
            near(*ps.last().unwrap(), [0., 5., 0.], 1e-6);
            let mut arc = 0;
            for p in ps {
                if p[0] <= -1. {
                    assert!(p[1].abs() < 1e-6);
                } else if p[1] >= 1. {
                    assert!(p[0].abs() < 1e-6);
                } else {
                    arc += 1;
                    assert!(((p[0] + 1.).hypot(p[1] - 1.) - 1.).abs() < 0.001);
                }
            }
            assert!(arc > 1);
        },
    );
}

#[test]
fn refit() {
    refit_line(true);
}
#[test]
fn rebuild() {
    refit_line(false);
}

fn refit_line(fit: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("fit");
    let a = line(&mut doc, [-5., 1., 0.], [5., 1., 0.]);
    let (slot, cmd) = if fit { (9, "FitCrv") } else { (8, "Rebuild") };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 1., 0.]);
            if w.app.controller.addon_session().unwrap().reply.want
                == lamynus_addon_abi::session::Want::Objects
            {
                w.enter(r);
            }
            w.app.controller.submit("DeleteInput=No").unwrap();
            assert_eq!(w.app.controller.document().entities, doc.entities);
            if fit {
                if r == Route::Cmd {
                    w.app.controller.submit("FittingTolerance=0.01").unwrap();
                    w.enter(r);
                } else {
                    w.app.controller.submit("0.01").unwrap();
                }
            } else {
                w.rest();
                w.confirm_beside_dialog(r);
            }
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [-5., 1., 0.], [5., 1., 0.], 0.001),
    );
}

#[test]
fn offset_on_surface() {
    surface_offset(false);
}
#[test]
fn offset_normal() {
    surface_offset(true);
}

fn surface_offset(normal: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("offset on plane");
    let a = line(&mut doc, [-4., -1., 1.], [4., -1., 1.]);
    let b = patch(&mut doc);
    let (slot, cmd, y, z) = if normal {
        (55, "OffsetNormal", -1., 3.)
    } else {
        (18, "OffsetCrvOnSrf", 1., 1.)
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., -1., 1.]);
            assert!(
                w.app.controller.selected().contains(&a),
                "{cmd} {:?} {}",
                w.app.controller.selected(),
                w.note()
            );
            w.pick(r, &[a, b], ViewId::LookingDown, [1., 3., 1.]);
            if normal {
                w.app.controller.submit("2").unwrap();
                w.enter(r);
            } else {
                w.app.controller.submit("Distance=2").unwrap();
                w.point(r, [1., 2., 0.]);
            }
        },
        |c| check_segment(outputs(&doc, c, 1)[0], [-4., y, z], [4., y, z], 0.001),
    );
}

#[test]
fn through_points_options_before_picks() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("interpolation before picking");
    let pts = [[-4., 0., 0.], [0., 2., 0.], [4., 0., 0.]];
    let ids = pts.map(|p| add(&mut doc, Geometry::Point(p)));
    exercise(
        &f,
        &doc,
        (0, "Curve", 25),
        "CurveThroughPt",
        |w, r| {
            for (name, value) in [
                ("CurveType", "Interpolated"),
                ("Knots", "SqrtChrd"),
                ("Degree", "2"),
            ] {
                if r == Route::Cmd || name == "Degree" {
                    w.app.controller.submit(&format!("{name}={value}")).unwrap();
                } else {
                    w.rest();
                    let rect = w.app.command_option_token_rect(name).unwrap();
                    w.click(rect.center(), PointerButton::Primary);
                }
                let s = w.app.controller.addon_session().unwrap();
                let token = s.reply.options.iter().find(|o| o.name == name).unwrap();
                assert_eq!(token.value.as_deref(), Some(value), "{name} {r:?}");
                assert!(w.app.controller.addon_collects_objects());
            }
            for (i, p) in pts.into_iter().enumerate() {
                w.pick(r, &ids[..=i], ViewId::LookingDown, p);
            }
            w.enter(r);
        },
        |c| {
            let ps = points(outputs(&doc, c, 1)[0]);
            // A quadratic control polygon would only reach y=1.
            near(ps[ps.len() / 2], pts[1], 1e-6);
        },
    );
}

#[test]
fn through_points() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("control points");
    let poles = [[-5., 0., 0.], [-2., 2., 0.], [2., 2., 0.], [5., 0., 0.]];
    let ids = poles.map(|p| add(&mut doc, Geometry::Point(p)));
    exercise(
        &fixture,
        &doc,
        (0, "Curve", 25),
        "CurveThroughPt",
        |w, r| {
            for (i, p) in poles.into_iter().enumerate() {
                w.pick(r, &ids[..=i], ViewId::LookingDown, p);
            }
            w.enter(r);
        },
        |c| {
            let mut ps = points(outputs(&doc, c, 1)[0]);
            if ps[0][0] > 0. {
                ps.reverse();
            }
            // Independent cubic Bezier evaluated at 0, 1/2, 1.
            near(ps[0], poles[0], 1e-6);
            near(ps[ps.len() / 2], [0., 1.5, 0.], 1e-6);
            near(*ps.last().unwrap(), poles[3], 1e-6);
        },
    );
}

#[path = "transforms.rs"]
mod transforms;

#[cfg(feature = "occt-brep")]
#[path = "variants.rs"]
mod variants;

#[test]
fn quick_blend() {
    blend(false);
}
#[test]
fn adjustable_blend() {
    blend(true);
}

fn blend(adjustable: bool) {
    use lamynus_addon_abi::session::{sub, unit};
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("blend");
    let (a, b) = ([-3., -3., 0.], [4., 2., 0.]);
    let x = line(&mut doc, [-9., -3., 0.], a);
    let y = line(&mut doc, b, [4., 8., 0.]);
    let (slot, cmd) = if adjustable {
        (11, "BlendCrv")
    } else {
        (10, "Blend")
    };
    exercise(
        &fixture,
        &doc,
        (0, "Curve", slot),
        cmd,
        |w, r| {
            w.pick(r, &[x], ViewId::LookingDown, [-3.5, -3., 0.]);
            w.pick(r, &[x, y], ViewId::LookingDown, [4., 2.5, 0.]);
            if adjustable {
                w.enter(r);
            }
        },
        |c| {
            let out = outputs(&doc, c, 1)[0];
            let Geometry::Curve(Curve::Nurbs(n)) = &out.geometry else {
                panic!("expected NURBS")
            };
            let ps = &n.poles;
            assert_eq!(ps.len(), 6);
            near(ps[0], a, 1e-5);
            near(ps[5], b, 1e-5);
            near(unit(sub(ps[1], ps[0])), [1., 0., 0.], 1e-5);
            near(unit(sub(ps[5], ps[4])), [0., 1., 0.], 1e-5);
            let recipe = c.document().history.recipes.values().next().unwrap();
            assert_eq!(recipe.outputs, [out.id]);
            assert_eq!(
                recipe
                    .inputs
                    .iter()
                    .map(|s| s.source.object)
                    .collect::<Vec<_>>(),
                [x, y]
            );
        },
    );
}

#[path = "jewelry.rs"]
mod jewelry;

#[path = "surfaces.rs"]
mod surfaces;

#[path = "curve_edits.rs"]
mod curve_edits;

#[cfg(feature = "occt-brep")]
#[path = "solid_edits.rs"]
mod solid_edits;

mod gems;

mod builders;

mod tools;

#[cfg(feature = "test-fixtures")]
#[path = "option_routes.rs"]
mod option_routes;
