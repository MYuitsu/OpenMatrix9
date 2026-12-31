// SPDX-License-Identifier: LGPL-2.1-or-later
//! Book 1, pp. 149–150. An XY segment and an XZ rail intersect at
//! y = 2 and z = ±sqrt(25 - x²). Check each projection independently.
use super::*;
use lamynus_core::{identity::ObjectId, model::Entity};

fn sources() -> (Document, [ObjectId; 2]) {
    let mut doc = Document::with_template_tolerance("Two views");
    let ids = [
        Curve::Line {
            start: [-4., 2., 0.],
            end: [4., 2., 0.],
            domain: [0., 1.],
        },
        Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 0., 1.],
            radius: 5.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        },
    ]
    .map(|curve| {
        let e = Entity::new("source", Geometry::Curve(curve), doc.current_layer);
        let id = e.id;
        doc.entities.insert(id, e);
        id
    });
    (doc, ids)
}

fn projected(c: &Controller, ids: &[ObjectId; 2], full: bool, y: f64, z: f64) -> Vec<Geometry> {
    let mut branches = std::collections::BTreeMap::new();
    for (id, e) in &c.document().entities {
        if ids.contains(id) {
            continue;
        }
        let Geometry::Curve(curve) = &e.geometry else {
            panic!("expected projection")
        };
        let points = lamynus_core::curve_ops::sample_curve(curve, 129, &Limits::default()).unwrap();
        let upper = points[0][2] > z;
        assert!(branches.insert(upper, e.geometry.clone()).is_none());
        assert!((points[0][0] + 4.).abs() < 1e-6 && (points.last().unwrap()[0] - 4.).abs() < 1e-6);
        for p in points {
            let p = e.placement.point(p).unwrap();
            assert!(
                (p[1] - y).abs() < 1e-6 && (p[2] > z) == upper,
                "{p:?}, y={y} z={z}"
            );
            assert!((p[0].hypot(p[2] - z) - 5.).abs() < 0.001, "{p:?}");
        }
    }
    assert!(branches.contains_key(&true));
    assert_eq!(branches.contains_key(&false), full);
    branches.into_values().collect()
}

fn move_source(c: &mut Controller, source: ObjectId, delta: Point3) {
    c.set_history_update(true).unwrap();
    c.select_objects(&[source]).unwrap();
    c.top11_invoke(lamynus_core::top11::Top11Action::Move).unwrap();
    c.accept_world_point([0.; 3]).unwrap();
    c.accept_world_point(delta).unwrap();
    let start = std::time::Instant::now();
    while c.join_history_worker_pending() {
        if let Some(result) = c.poll_join_history_worker() {
            result.unwrap();
            break;
        }
        assert!(start.elapsed().as_secs() < 30);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[test]
fn menu_finish_two_views() {
    let tmp = std::env::temp_dir().join(format!("lamynus-two-views-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, cmd)| FeatureName {
            id,
            command: cmd.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    for installed in [false, true] {
        for (slot, full, reverse) in [
            (12, false, false),
            (12, false, true),
            (13, false, true),
            (13, true, false),
        ] {
            let direction = slot == 12 && reverse;
            let (doc, ids) = sources();
            let make = || {
                let mut app = MatrixApp::new(doc.clone()).unwrap();
                if installed {
                    app.controller.attach_addons(host.clone(), &names);
                }
                app.controller.set_history_record(true).unwrap();
                app
            };
            let mut direct = make();
            let cmd = if slot == 12 {
                "Crv2View"
            } else {
                "Crv2ViewHistory"
            };
            let c = &mut direct.controller;
            c.workspace.active = ViewId::LookingDown;
            c.submit(cmd).unwrap();
            if direction {
                c.submit("Direction").unwrap();
            }
            let order = if reverse { [1, 0] } else { [0, 1] };
            let ordered = order.map(|i| ids[i]);
            for n in 1..=2 {
                c.select_objects(&ordered[..n]).unwrap();
                c.refresh_addon_session();
            }
            if direction {
                c.submit("-4,-3,0").unwrap();
                c.submit("4,-3,0").unwrap();
            }
            let option = if full { "Full=True" } else { "Full=False" };
            if slot == 13 {
                c.submit(option).unwrap();
                c.submit("").unwrap();
            }
            let expected = projected(c, &ids, full, 2., 0.);
            let mut w = Window::new(make());
            for repeat in [false, true] {
                if repeat {
                    w.app.controller.clear_selection();
                    w.last_icon();
                } else {
                    w.icon(0, "Curve", slot);
                }
                if direction {
                    let toggle = w
                        .app
                        .command_option_token_rect("Direction")
                        .expect("Direction");
                    w.click(toggle.center(), PointerButton::Primary);
                }
                for i in order {
                    let (view, p) = [
                        (ViewId::LookingDown, [0., 2., 0.]),
                        (ViewId::ThroughFinger, [0., 0., 5.]),
                    ][i];
                    w.click(w.view_point(view, p), PointerButton::Primary);
                }
                if direction {
                    for x in [-4., 4.] {
                        assert_eq!(
                            w.app.controller.document().entities.len(),
                            2,
                            "{}",
                            w.note()
                        );
                        w.click(w.pos([x, -3., 0.]), PointerButton::Primary);
                    }
                }
                if slot == 13 {
                    assert_eq!(w.app.controller.document().entities.len(), 2);
                    w.app.controller.submit(option).unwrap();
                    assert!(
                        !w.app
                            .controller
                            .addon_session()
                            .unwrap()
                            .reply
                            .preview
                            .is_empty()
                    );
                    w.rest();
                    let at = w.app.view_rects[&ViewId::ThroughFinger].left_bottom() + Vec2::new(32., -32.);
                    w.click(at, PointerButton::Secondary);
                }
                assert_eq!(
                    w.app.controller.document().entities.len(),
                    2 + expected.len(),
                    "{}",
                    w.note()
                );
                let c = &mut w.app.controller;
                assert_eq!(projected(c, &ids, full, 2., 0.), expected);
                assert_eq!(c.coordinator().undo_len(), 1);
                assert_eq!(c.recent().len(), if repeat { 2 } else { 1 });
                let key = lamynus_app::menu_catalog::CURVE[slot];
                assert_eq!(c.recent().back().map(String::as_str), Some(key));
                c.undo().unwrap();
                assert_eq!(c.document().entities, doc.entities);
                if repeat {
                    c.redo().unwrap();
                    assert_eq!(projected(c, &ids, full, 2., 0.), expected);
                }
            }
            let c = &mut w.app.controller;
            if slot == 12 {
                assert!(c.document().history.recipes.is_empty());
                continue;
            }
            let recipe = c.document().history.recipes.values().next().unwrap();
            assert_eq!(recipe.command, "Crv2ViewHistory");
            assert_eq!(
                recipe
                    .inputs
                    .iter()
                    .map(|s| s.source.object)
                    .collect::<Vec<_>>(),
                ordered
            );
            assert_eq!(recipe.outputs.len(), expected.len());
            let path = tmp.join(format!("{}.lamx", recipe.id));
            c.save_archive_for_batch(&path).unwrap();
            let reopened = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
            // MatrixApp installs the source edit worker. A batch reader
            // alone only restores the document.
            let mut r = MatrixApp::new(reopened.document().clone())
                .unwrap()
                .controller;
            assert_eq!(projected(&r, &ids, full, 2., 0.), expected);
            move_source(&mut r, ids[0], [0., 1., 0.]);
            let moved = projected(&r, &ids, full, 3., 0.);
            move_source(&mut r, ids[1], [0., 0., 1.]);
            let both = projected(&r, &ids, full, 3., 1.);
            r.undo().unwrap();
            assert_eq!(projected(&r, &ids, full, 3., 0.), moved);
            r.redo().unwrap();
            assert_eq!(projected(&r, &ids, full, 3., 1.), both);
        }
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}
