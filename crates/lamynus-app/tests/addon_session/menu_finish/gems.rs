// SPDX-License-Identifier: LGPL-2.1-or-later
use super::jewelry::{row, stone};
use super::*;

use lamynus_core::gem::gem_record_in;

fn options(w: &mut Window, ts: &[&str]) {
    for t in ts {
        w.app
            .controller
            .submit(t)
            .unwrap_or_else(|e| panic!("{t}: {e:?} {}", w.note()));
    }
}
fn gem_points(doc: &Document, c: &Controller) -> Vec<(Point3, f64)> {
    let mut stones: Vec<_> = c
        .document()
        .entities
        .keys()
        .filter(|id| !doc.entities.contains_key(id))
        .filter_map(|&id| {
            let rec = gem_record_in(c.document(), id)?;
            let p = c.gem_row_from_ids(&[id], false).unwrap().stones[0].center;
            assert!(p.iter().all(|x| x.is_finite()));
            Some((p, rec.spec.length_mm))
        })
        .collect();
    stones.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    stones
}

#[test]
fn basic() {
    along(2, "gvGemOnCrv");
}
#[test]
fn advanced_short_command_frame() {
    use lamynus_app::dock_layout::PanelId;
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("Short command frame");
    let id = line(&mut doc, [-6., 0., 0.], [6., 0., 0.]);
    for selected in [false, true] {
        let mut app = f.window(&doc).app;
        app.dock.set_size(PanelId::CommandLine, 64.);
        let mut w = Window::new(app);
        if selected {
            w.app.controller.select_objects(&[id]).unwrap();
        }
        w.icon(8, "Gems", 2);
        if !selected {
            assert!(w.app.controller.prompt_text().contains("select a curve"));
        }
        let input = w.app.command_input_rect().unwrap();
        assert!(input.height() <= 64.);
        let cancel = |w: &Window| w.app.command_option_token_rect("Cancel");
        for token in ["Reset", "Enter", "Cancel"] {
            let hit = w
                .app
                .command_option_token_rect(token)
                .unwrap_or_else(|| panic!("{token} {}", w.note()));
            assert!(
                input.contains(hit.center()) && hit.height() > 5.,
                "{token} {hit:?}"
            );
        }
        if selected && w.ctx.pixels_per_point() >= 2. {
            for (dy, visible) in [(300., false), (-300., true)] {
                w.frame(vec![
                    Event::PointerMoved(input.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., dy),
                        phase: egui::TouchPhase::Move,
                        modifiers: Modifiers::NONE,
                    },
                ]);
                w.rest();
                assert_eq!(cancel(&w).is_some(), visible, "{dy} {:?}", cancel(&w));
            }
        }
        w.click(cancel(&w).unwrap().center(), PointerButton::Primary);
        assert!(!w.app.controller.is_running(), "{}", w.note());
        assert_eq!(w.app.controller.document().entities, doc.entities);
        assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    }
}

#[test]
fn advanced() {
    along(3, "GemOnCrvAdvanced");
}
#[test]
fn count() {
    along(4, "BuilderGemCountOnCrv");
}
#[test]
fn list() {
    along(5, "GemListOnCrv");
}
#[test]
fn multi() {
    along(6, "GemOnCrvMulti");
}
fn along(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-6., 0., 0.], [6., 0., 0.]);
    let b = (slot == 6).then(|| line(&mut doc, [-6., 4., 0.], [6., 4., 0.]));
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 0., 0.]);
            if let Some(b) = b {
                if r == Route::Cmd {
                    w.app.controller.select_objects(&[a, b]).unwrap();
                } else {
                    w.click_with(
                        w.pos([1., 4., 0.]),
                        PointerButton::Primary,
                        Modifiers::SHIFT,
                    );
                }
            }
        },
        |w, r| {
            options(
                w,
                match slot {
                    4 => &["Count=Auto", "Size=2", "Gap=1"],
                    5 => &["Sizes=3,2,1"],
                    _ => &["Start=0", "End=100", "Size=2", "Step=4"],
                },
            );
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            if slot == 5 {
                assert_eq!(
                    stones.iter().map(|s| s.1).collect::<Vec<_>>(),
                    vec![3., 2., 1.]
                );
                for pair in stones.windows(2) {
                    assert!(pair[1].0[0] - pair[0].0[0] >= (pair[1].1 + pair[0].1) * 0.5 - 1e-6);
                }
                return;
            }
            let mut expected = vec![];
            for i in 0..4 {
                expected.push([
                    if slot == 4 {
                        -5. + 3. * i as f64
                    } else {
                        -6. + 4. * i as f64
                    },
                    0.,
                    0.,
                ]);
            }
            // Default hex rows are staggered by half a pitch, with 0.1 mm clearance.
            if b.is_some() {
                for x in [-4., 0., 4.] {
                    expected.push([x, 2.1, 0.]);
                }
            }
            assert_eq!(stones.len(), expected.len(), "{stones:?}");
            for p in expected {
                assert!(
                    stones.iter().any(|(q, d)| (*d - 2.).abs() < 1e-5
                        && (0..3).all(|i| (q[i] - p[i]).abs() < 0.001)),
                    "{p:?} {stones:?}"
                );
            }
        },
    );
}

#[test]
fn emerald() {
    faceted(13, "gvEmerald");
}
#[test]
fn baguette() {
    faceted(14, "gvBaguette");
}
fn faceted(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance(cmd);
    exercise(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| {
            options(
                w,
                &[
                    "BRep=Off",
                    "Width=3",
                    "Length=5",
                    "Move=1,2,0",
                    "Rotate=0,0,90",
                ],
            );
            w.point(r, [2., -1., 0.]);
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let spec = gem_record_in(c.document(), e.id).unwrap().spec;
            near([spec.length_mm, spec.width_mm, 0.], [5., 3., 0.], 1e-6);
            let p = gem_points(&doc, c)[0].0;
            near(p, [3., 1., 0.], 0.001);
            let [lo, hi] = jewelry::bounds(e);
            let mut d = [hi[0] - lo[0], hi[1] - lo[1]];
            d.sort_by(f64::total_cmp);
            near([d[0], d[1], 0.], [3., 5., 0.], 0.001);
        },
    );
}

#[test]
fn profile() {
    guide(7, "GemProfile");
}
#[test]
fn guides() {
    guide(8, "gvGemGemGuides");
}
fn guide(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let (doc, ids) = row(&f, &[0.]);
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| w.pick(r, &ids, ViewId::LookingDown, [0.; 3]),
        |w, r| {
            if slot == 7 {
                options(w, &["Width=4", "Height=2"]);
            } else {
                options(w, &["GuideMode=Scale", "GuideAmount=150"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let p = points(e);
            let span = |i: usize| {
                p.iter().map(|v| v[i]).fold(f64::NEG_INFINITY, f64::max)
                    - p.iter().map(|v| v[i]).fold(f64::INFINITY, f64::min)
            };
            let mut spans = [span(0), span(1), span(2)];
            spans.sort_by(f64::total_cmp);
            near(
                spans,
                if slot == 7 {
                    [0., 2., 4.]
                } else {
                    [0., 3., 3.]
                },
                0.025,
            );
        },
    );
}

#[test]
fn on_surface() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("gem on surface");
    let a = patch(&mut doc);
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", 10),
        "gvGemOnSurface",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 1.]),
        |w, r| {
            options(w, &["Size=1.5"]);
            w.app.set_object_snaps_enabled(false);
            for x in [-2., 2.] {
                if r == Route::Cmd {
                    w.app
                        .controller
                        .gem_surface_click(
                            lamynus_scene::camera::Ray {
                                origin: [x, 1., 12.],
                                direction: [0., 0., -1.],
                            },
                            None,
                        )
                        .unwrap();
                } else {
                    w.point(r, [x, 1., 1.]);
                }
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            assert_eq!(stones.len(), 2);
            for ((p, d), x) in stones.iter().zip([-2., 2.]) {
                near(*p, [x, 1., 1.], 0.005);
                assert!((d - 1.5).abs() < 0.001);
            }
        },
    );
}

#[test]
fn positioner() {
    let f = Fixture::new();
    let (doc, a) = stone(&f, "Size=2");
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", 34),
        "GemPositioner",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [2., -1., 1.]),
        |w, r| {
            options(w, &["Move=1,2,3"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let out = &c.document().entities;
            assert_eq!(out.len(), 1);
            near(
                c.gem_row_from_ids(&[a], false).unwrap().stones[0].center,
                [3., 1., 4.],
                0.001,
            );
            assert_eq!(out[&a].geometry, doc.entities[&a].geometry);
        },
    );
}

fn two(w: &mut Window, r: Route, a: (ObjectId, Point3), b: (ObjectId, Point3)) {
    if r == Route::Cmd {
        w.app.controller.select_objects(&[a.0, b.0]).unwrap();
    } else {
        w.pick(r, &[a.0], ViewId::LookingDown, a.1);
        w.click_with(w.pos(b.1), PointerButton::Primary, Modifiers::SHIFT);
        assert!(
            w.app.controller.selected().contains(&a.0)
                && w.app.controller.selected().contains(&b.0),
            "selected {:?} candidates {:?} target {:?}, {}",
            w.app.controller.selected(),
            w.app.ambiguous_candidates(),
            b.0,
            w.note()
        );
    }
}
#[test]
fn custom() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("custom gem");
    let a = add(
        &mut doc,
        Geometry::Curve(Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 1., 0.],
            radius: 3.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", 11),
        "CustomGem",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [3., 0., 0.]),
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let rec = gem_record_in(c.document(), e.id).unwrap();
            assert!(rec.spec.profile.is_some());
            near(
                [rec.spec.length_mm, rec.spec.width_mm, 0.],
                [6., 6., 0.],
                0.007,
            );
        },
    );
}
#[test]
fn orient() {
    let f = Fixture::new();
    let (mut doc, a) = stone(&f, "Size=2");
    let b = add(
        &mut doc,
        Geometry::Mesh(lamynus_core::settings::sphere([0.; 3], 0.4, 16).unwrap()),
    );
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", 8),
        "OrientToGem",
        |w, r| {
            // Frame the 0.8 mm guide and the 2 mm stone far enough apart
            // to select both without hitting the first object's handles.
            w.app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::LookingDown)
                .unwrap()
                .camera =
                lamynus_scene::camera::Camera::orthographic([0., 0., 100.], [0.; 3], [0., 1., 0.], 10.)
                    .unwrap();
            w.rest();
            two(w, r, (a, [2., -1., 1.]), (b, [0.; 3]));
        },
        |w, r| w.confirm_beside_dialog(r),
        |c| {
            let e = outputs(&doc, c, 1)[0];
            assert_eq!(e.geometry, doc.entities[&b].geometry);
            near(e.placement.point([0.; 3]).unwrap(), [2., -1., 1.], 1e-5);
        },
    );
}
#[test]
fn halo() {
    surround(10, "gvHaloBuilder");
}
#[test]
fn cluster() {
    surround(18, "ClusterBuilder");
}
fn surround(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let (doc, ids) = row(&f, &[0.]);
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| w.pick(r, &ids, ViewId::LookingDown, [0.; 3]),
        |w, r| {
            options(w, &["BRep=Off", "Count=6"]);
            if slot == 10 {
                options(w, &["FromCenter=0.5", "Height=0.3", "Angle=0"]);
            } else {
                options(w, &["xy=1", "z=0.5", "Degree=0"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            assert_eq!(stones.len(), 6);
            let mut angles = Vec::new();
            let p = stones[0].0;
            let radius = p[0].hypot(p[1]);
            assert!(radius > 1.);
            for ([x, y, z], d) in stones {
                assert!((x.hypot(y) - radius).abs() < 0.02);
                if slot == 10 {
                    assert!((radius - (1.5 + d / 2.)).abs() < 0.02, "r={radius} d={d}");
                }
                assert!(
                    (z - if slot == 10 { 0.3 } else { -0.5 }).abs() < 0.001,
                    "z={z}"
                );
                angles.push(y.atan2(x));
            }
            angles.sort_by(f64::total_cmp);
            for p in angles.windows(2) {
                assert!(
                    (p[1] - p[0] - std::f64::consts::FRAC_PI_3).abs() < 0.025,
                    "{angles:?}"
                );
            }
        },
    );
}
#[test]
fn channel() {
    between(15, "TaperBagChannel");
}
#[test]
fn tapered() {
    between(16, "TaperBagBetweenTwoCurves");
}
#[test]
fn between_curves() {
    between(17, "GemsBetweenCurves");
}
fn between(slot: usize, cmd: &str) {
    between_with_start(slot, cmd, false);
}

#[test]
fn channel_change_start() {
    between_with_start(15, "TaperBagChannel", true);
}

fn between_with_start(slot: usize, cmd: &str, change_start: bool) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-5., -1.5, 0.], [5., -1.5, 0.]);
    let b = line(&mut doc, [-5., 1.5, 0.], [5., 1.5, 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| two(w, r, (a, [1., -1.5, 0.]), (b, [1., 1.5, 0.])),
        |w, r| {
            assert!(
                w.app.controller.gem_cluster_session().is_some(),
                "{cmd} {r:?} {}",
                w.note()
            );
            options(w, &["BRep=Off"]);
            if change_start {
                if r == Route::Cmd {
                    w.app.controller.submit("ChangeStart").unwrap();
                } else {
                    w.rest();
                    let rect = w.app.command_option_token_rect("ChangeStart").unwrap();
                    w.click(rect.center(), PointerButton::Primary);
                }
                let picking = |w: &Window| {
                    w.app
                        .controller
                        .gem_cluster_session()
                        .unwrap()
                        .picking_channel_start
                };
                assert!(picking(w), "{r:?} {}", w.note());
                if r == Route::Cmd {
                    w.app.controller.submit("ChangeStart=10").unwrap();
                } else {
                    w.click(w.pos([0., 7., 0.]), PointerButton::Primary);
                    assert!(picking(w), "miss ended ChangeStart");
                    w.click(w.pos([-4., 1.5, 0.]), PointerButton::Primary);
                }
                assert!(!picking(w), "{r:?} {}", w.note());
                let session = w.app.controller.gem_cluster_session().unwrap();
                let start = session.channel_start_point.unwrap();
                assert!((start[0] + 4.).abs() < 0.1);
                // ChangeStart places the leading edge. The center is half a stone farther.
                let first = &session.accents[0];
                assert!((first.spec.length_mm - 4.).abs() < 0.001);
                near(first.placement.point([0.; 3]).unwrap(), [-2., 0., 0.], 0.1);
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                assert_eq!(w.app.controller.document().entities, doc.entities);
            }
            if slot == 16 {
                options(w, &["PointA=0.2", "PointB=0.8"]);
            }
            if slot == 17 {
                options(w, &["Spacing=0.2", "Mode=Spacing"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            if change_start {
                near(stones[0].0, [-2., 0., 0.], 0.1);
            }
            if slot == 16 {
                assert_eq!(stones.len(), 1);
                near(stones[0].0, [0.; 3], 0.001);
                assert!((stones[0].1 - 6f64.hypot(3.)).abs() < 0.001, "{stones:?}");
            } else {
                assert!(stones.len() >= 2, "{stones:?}");
            }
            for ([x, y, _], d) in &stones {
                assert!(x.abs() <= 5.001 && y.abs() < 0.01 && *d > 0., "{stones:?}");
            }
            if slot == 17 {
                for pair in stones.windows(2) {
                    assert!(pair[1].0[0] - pair[0].0[0] >= (pair[0].1 + pair[1].1) / 2. + 0.19);
                }
            } else if slot == 15 {
                for id in c.document().entities.keys() {
                    if let Some(rec) = gem_record_in(c.document(), *id) {
                        assert!(
                            (rec.spec.width_mm - 3.).abs() < 0.05,
                            "width {}",
                            rec.spec.width_mm
                        );
                    }
                }
            }
        },
    );
}
#[test]
fn pave_sphere() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("sphere");
    exercise(
        &f,
        &doc,
        (8, "Gems", 32),
        "PaveSphere",
        |w, r| {
            options(w, &["Radius=4", "Size=1", "Count=12"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            assert_eq!(stones.len(), 12);
            for ([x, y, z], d) in stones {
                assert!(
                    (x.hypot(y).hypot(z) - 4.).abs() < 0.001 && (d - 1.).abs() < 0.001,
                    "{x} {y} {z} {d}"
                );
            }
        },
    );
}

fn create_gem(doc: &mut Document, x: f64, size: f64) -> ObjectId {
    let spec = lamynus_core::gem::GemSpec::round(size, size * 0.62).unwrap();
    let mut e = lamynus_core::gem::GemRecord::new(spec).entity(None).unwrap();
    e.placement = lamynus_core::geometry::Transform::translation([x, 0., 0.]);
    let id = e.id;
    doc.entities.insert(id, e);
    id
}
#[test]
fn reporter() {
    readout(19, "gvBuilderGemReporter");
}
#[test]
fn map() {
    readout(20, "gvGemMap");
}
fn readout(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let (doc, ids) = row(&f, &[-2., 2.]);
    check_routes(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        false,
        |w, r| two(w, r, (ids[0], [-2., 0., 0.]), (ids[1], [2., 0., 0.])),
        |w, r| {
            let c = &w.app.controller;
            if slot == 19 {
                let report = c.gem_report_data().unwrap();
                assert_eq!(report.total_count, 2);
                assert_eq!(report.rows.len(), 1);
                assert_eq!(report.rows[0].count, 2);
                assert!(report.total_carat > 0.);
                assert!((report.total_carat * 0.2 - report.total_grams).abs() < 1e-6);
            } else {
                let entries = c.gem_map_rows();
                assert_eq!(
                    entries.iter().map(|e| e.number).collect::<Vec<_>>(),
                    vec![1, 2]
                );
            }
            w.confirm_beside_dialog(r);
        },
        |c| assert_eq!(c.document().revision, doc.revision),
    );
}
#[test]
fn update() {
    edit(34, "gvGemUpdater");
}
#[test]
fn control() {
    edit(27, "GemControl");
}
fn edit(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = create_gem(&mut doc, 0., if slot == 27 { 2. } else { 4. });
    if slot == 34 {
        doc.entities.get_mut(&a).unwrap().geometry = Geometry::Mesh(
            lamynus_core::gem::build_mesh(&lamynus_core::gem::GemSpec::round(2., 1.24).unwrap())
                .unwrap()
                .mesh,
        );
    }
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0.; 3]),
        |w, r| {
            if slot == 27 {
                options(w, &["Size=4"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = &c.document().entities[&a];
            let [lo, hi] = jewelry::bounds(e);
            near([hi[0] - lo[0], hi[1] - lo[1], 0.], [4., 4., 0.], 0.05);
            let record = gem_record_in(c.document(), a).unwrap();
            assert_eq!(record.spec.length_mm, 4.);
            assert_eq!(record.gem_id, gem_record_in(&doc, a).unwrap().gem_id);
        },
    );
}
#[test]
fn save() {
    style(29, "SaveStyle");
}
#[test]
fn load() {
    style(30, "LoadStyle");
}
#[test]
fn match_attributes() {
    style(28, "MatchAttributes");
}
fn style(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = create_gem(&mut doc, -3., 3.);
    let b = create_gem(&mut doc, 3., 2.);
    let file = |r| f.dir.join(format!("test-{r:?}.lamstyle"));
    let apply = |w: &mut Window, r: Route| {
        let path = format!("File={}", file(r).display());
        if slot == 30 {
            options(w, &[&path, "Name=Measured"]);
        } else {
            options(w, &["Name=Measured", &path]);
        }
    };
    if slot == 30 {
        let mut w = f.window(&doc);
        w.app.controller.select_objects(&[a]).unwrap();
        options(
            &mut w,
            &[
                "SaveStyle",
                "Name=Measured",
                &format!("File={}", file(Route::Cmd).display()),
                "",
            ],
        );
        for r in [Route::Menu, Route::History] {
            fs::copy(file(Route::Cmd), file(r)).unwrap();
        }
    }
    check_routes(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        slot != 29,
        |w, r| {
            if slot == 28 {
                two(w, r, (a, [-3., 0., 0.]), (b, [3., 0., 0.]));
            } else if slot == 29 {
                w.pick(r, &[a], ViewId::LookingDown, [-3., 0., 0.]);
            } else {
                w.pick(r, &[b], ViewId::LookingDown, [3., 0., 0.]);
            }
        },
        |w, r| {
            if slot == 28 {
                options(w, &["Mask=geometry"]);
            } else {
                apply(w, r);
            }
            w.confirm_beside_dialog(r);
            if slot == 29 {
                let mut verify = f.window(&doc);
                verify.app.controller.select_objects(&[b]).unwrap();
                options(
                    &mut verify,
                    &[
                        "LoadStyle",
                        &format!("File={}", file(r).display()),
                        "Name=Measured",
                        "",
                    ],
                );
                assert_eq!(
                    gem_record_in(verify.app.controller.document(), b)
                        .unwrap()
                        .spec
                        .length_mm,
                    3.
                );
            }
        },
        |c| {
            if slot != 29 {
                assert_eq!(
                    gem_record_in(c.document(), b).unwrap().spec,
                    gem_record_in(&doc, a).unwrap().spec
                );
                assert_eq!(
                    gem_record_in(c.document(), b).unwrap().gem_id,
                    gem_record_in(&doc, b).unwrap().gem_id
                );
                assert_eq!(c.document().entities[&a], doc.entities[&a]);
            }
        },
    );
}

#[test]
fn auto_pave() {
    pave(21, "AutoPave");
}
#[test]
fn manual_pave() {
    pave(22, "PaveBuilder");
}
fn pave(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = patch(&mut doc);
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0., 0., 1.]),
        |w, r| {
            assert!(
                w.app.controller.gem_pave_session().is_some(),
                "{}",
                w.note()
            );
            // Margin defines the inset of the centres. Reserve room for the entire girdle.
            options(w, &["Margin=1"]);
            if slot == 22 {
                options(w, &["Count=4"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let stones = gem_points(&doc, c);
            if slot == 22 {
                assert_eq!(stones.len(), 4);
            } else {
                assert!(stones.len() > 4);
            }
            for (i, ([x, y, z], d)) in stones.iter().enumerate() {
                assert!(
                    (*z - 1.).abs() < 1e-5 && x.abs() + d / 2. <= 5.01 && y.abs() + d / 2. <= 3.01,
                    "{x} {y} {z} {d}"
                );
                for ([u, v, _], other) in &stones[..i] {
                    assert!((x - u).hypot(y - v) >= (d + other) * 0.5 - 0.01);
                }
            }
        },
    );
}
#[test]
fn azure() {
    setting(23, "PaveAzure");
}
#[test]
fn pave_prong() {
    setting(24, "PaveProng");
}
#[test]
fn springs() {
    setting(25, "GemSprings");
}
fn setting(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = patch(&mut doc);
    let x = if slot == 25 { 0.35 } else { 1.1 };
    let mut ids = vec![a];
    for at in [-x, x] {
        let id = create_gem(&mut doc, at, 2.);
        doc.entities.get_mut(&id).unwrap().placement =
            lamynus_core::geometry::Transform::translation([at, 0., 1.]);
        ids.push(id);
        if slot == 23 {
            break;
        }
    }
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, _| w.app.controller.select_objects(&ids).unwrap(),
        |w, r| {
            assert!(
                w.app.controller.gem_pave_session().is_some(),
                "{}",
                w.note()
            );
            if slot == 23 {
                options(w, &["Depth=1", "Hex=On"]);
            }
            if slot == 24 {
                options(w, &["Height=1.4", "Drop=0.3"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            if slot == 25 {
                let [a, b] = [ids[1], ids[2]]
                    .map(|id| c.gem_row_from_ids(&[id], false).unwrap().stones[0].center);
                // A pair closes half its distance to a 2 mm pitch at each of 8 iterations.
                let expected = 2. - (2. - 2. * x) / 256.;
                near(
                    [a[0], b[0], a[1] - b[1]],
                    [-expected / 2., expected / 2., 0.],
                    0.00001,
                );
                near([a[2], b[2], 0.], [1., 1., 0.], 0.001);
                return;
            }
            let parts: Vec<_> = c
                .document()
                .entities
                .values()
                .filter(|e| !ids.contains(&e.id))
                .collect();
            if slot == 23 {
                assert_eq!(parts.len(), 1);
            } else {
                assert!(!parts.is_empty());
            }
            for e in parts {
                let Geometry::Mesh(m) = &e.geometry else {
                    panic!("pave body")
                };
                assert!(lamynus_core::settings::inspect_solid(m).unwrap().volume_mm3 > 0.);
                let [lo, hi] = jewelry::bounds(e);
                if slot == 24 {
                    near([lo[2], hi[2], 0.], [0.7, 2.4, 0.], 0.01);
                } else {
                    assert!(
                        lo[0] < -x
                            && hi[0] > -x
                            && lo[1] < 0.
                            && hi[1] > 0.
                            && hi[2] - lo[2] >= 0.99,
                        "{lo:?} {hi:?}"
                    );
                }
            }
        },
    );
}

#[test]
fn follow() {
    linked(26, "GemFollow");
}
#[test]
fn flow() {
    linked(31, "GemFlow");
}
#[test]
fn splop() {
    linked(32, "GemSplop");
}
fn linked(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-4., 0., 0.], [4., 0., 0.]);
    let mut w = f.window(&doc);
    w.app.controller.select_objects(&[a]).unwrap();
    options(&mut w, &["gvGemOnCrv", "Size=1", "Step=4", ""]);
    let mut doc = w.app.controller.document().clone();
    let mut stones: Vec<_> = doc
        .entities
        .keys()
        .copied()
        .filter(|id| gem_record_in(&doc, *id).is_some())
        .collect();
    assert_eq!(stones.len(), 3);
    stones.sort_by(|a, b| {
        doc.entities[a].placement.0[0][3].total_cmp(&doc.entities[b].placement.0[0][3])
    });
    let mut ids = stones.clone();
    if slot == 31 {
        ids.push(line(&mut doc, [-4., 3., 0.], [4., 3., 0.]));
    }
    if slot == 32 {
        ids.push(patch(&mut doc));
    }
    exercise_with_setup(
        &f,
        &doc,
        (8, "Gems", slot - 1),
        cmd,
        |w, _| w.app.controller.select_objects(&ids).unwrap(),
        |w, r| {
            if slot == 26 {
                options(w, &["NorthAxis=YNegative"]);
            }
            if slot == 32 {
                options(w, &["Copy=No", "ZOffset=1"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            for (a, x) in stones.iter().zip([-4., 0., 4.]) {
                let e = &c.document().entities[a];
                near(
                    e.placement.point([0.; 3]).unwrap(),
                    [
                        x,
                        if slot == 31 { 3. } else { 0. },
                        if slot == 32 { 2. } else { 0. },
                    ],
                    0.001,
                );
                if slot == 26 {
                    near(
                        e.placement.point([0., -1., 0.]).unwrap(),
                        [x + 1., 0., 0.],
                        0.001,
                    );
                }
                assert_eq!(
                    gem_record_in(c.document(), *a).unwrap().gem_id,
                    gem_record_in(&doc, *a).unwrap().gem_id
                );
            }
        },
    );
}
