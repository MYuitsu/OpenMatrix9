// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_addon_abi::session::{dist, sub, unit};
use lamynus_core::{identity::ObjectId, model::Entity};
const A: Point3 = [-3., -3., 0.];
const B: Point3 = [4., 2., 0.];
fn rails() -> (Document, [ObjectId; 2]) {
    let mut doc = Document::with_template_tolerance("Blend");
    let ids = [([-9., -3., 0.], A), (B, [4., 8., 0.])].map(|(start, end)| {
        let e = Entity::new(
            "source",
            Geometry::Curve(Curve::Line {
                start,
                end,
                domain: [0., 1.],
            }),
            doc.current_layer,
        );
        let id = e.id;
        doc.entities.insert(id, e);
        id
    });
    (doc, ids)
}
fn poles(c: &Controller, id: ObjectId) -> Vec<Point3> {
    let Geometry::Curve(Curve::Nurbs(n)) = &c.document().entities[&id].geometry else {
        panic!("missing NURBS")
    };
    n.poles.clone()
}
fn near(a: Point3, b: Point3) {
    assert!(dist(a, b) < 1e-4, "{a:?} != {b:?}");
}
fn move_and_check(c: &mut Controller, source: ObjectId, out: ObjectId) {
    c.set_history_update(true).unwrap();
    c.select_objects(&[source]).unwrap();
    c.top11_invoke(lamynus_core::top11::Top11Action::Move).unwrap();
    c.accept_world_point([0.; 3]).unwrap();
    c.accept_world_point([2., 1., 0.]).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while c.join_history_worker_pending() {
        if let Some(r) = c.poll_join_history_worker() {
            r.unwrap();
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let moved = poles(c, out);
    near(moved[0], [-1., -2., 0.]);
    near(*moved.last().unwrap(), B);
    c.undo().unwrap();
    near(poles(c, out)[0], A);
    c.redo().unwrap();
    assert_eq!(poles(c, out), moved);
}
#[test]
#[ignore = "Quick and adjustable blend, menu and CMD, archive and dependent move"]
fn menu_finish_blend_history() {
    let tmp = std::env::temp_dir().join(format!("lamynus-blend-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    for (slot, cmd) in [(10, "Blend"), (11, "BlendCrv")] {
        let (doc, ids) = rails();
        let make = || {
            let mut app = MatrixApp::new(doc.clone()).unwrap();
            app.controller.attach_addons(host.clone(), &names);
            app
        };
        let mut w = Window::new(make());
        let mut direct = make();
        w.icon(0, "Curve", slot);
        direct.controller.submit(cmd).unwrap();
        for (i, p) in [[-3.5, -3., 0.], [4., 2.5, 0.]].into_iter().enumerate() {
            w.click(w.pos(p), PointerButton::Primary);
            direct.controller.note_session_pick(Some(p));
            direct.controller.select_objects(&ids[..=i]).unwrap();
            direct.controller.refresh_addon_session();
        }
        if slot == 11 {
            w.confirm();
            direct.controller.submit("").unwrap();
        }
        let mut expected = None;
        for c in [&mut w.app.controller, &mut direct.controller] {
            assert!(c.addon_session().is_none(), "{}", c.prompt_text());
            assert_eq!(c.document().entities.len(), 3, "{cmd}");
            for id in ids {
                assert_eq!(c.document().entities[&id], doc.entities[&id]);
            }
            let r = c
                .document()
                .history
                .recipes
                .values()
                .next()
                .expect("blend history");
            assert_eq!(r.command, "CurveBlend");
            assert_eq!(
                r.inputs.iter().map(|s| s.source.object).collect::<Vec<_>>(),
                ids
            );
            let out = r.outputs[0];
            let v = poles(c, out);
            assert_eq!(v.len(), 6);
            near(v[0], A);
            near(v[5], B);
            near(unit(sub(v[1], v[0])), [1., 0., 0.]);
            near(unit(sub(v[5], v[4])), [0., 1., 0.]);
            if let Some(ref other) = expected {
                assert_eq!(other, &v);
            }
            expected = Some(v);
            c.undo().unwrap();
            assert_eq!(c.document().entities, doc.entities);
            c.redo().unwrap();
            let path = tmp.join(format!("{cmd}-{}.lamx", out));
            c.save_archive_for_batch(&path).unwrap();
            let restored = Controller::open_archive_for_batch(&path, Limits::default()).unwrap();
            let mut restored = MatrixApp::new(restored.document().clone()).unwrap();
            move_and_check(&mut restored.controller, ids[0], out);
        }
    }
    drop(host);
    fs::remove_dir_all(tmp).unwrap();
}

fn grip(w: &Window, i: usize) -> Point3 {
    serde_json::from_value(
        w.app.controller.addon_session().unwrap().reply.state["_handles"][i].clone(),
    )
    .unwrap()
}
fn drag(w: &mut Window, from: Point3, to: Point3, modifiers: Modifiers) {
    let a = w.pos(from);
    let b = w.pos(to);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    };
    w.frame_with(vec![Event::PointerMoved(a)], modifiers);
    w.frame_with(vec![button(a, true)], modifiers);
    w.frame_with(vec![Event::PointerMoved(a.lerp(b, 0.5))], modifiers);
    w.frame_with(vec![Event::PointerMoved(b)], modifiers);
    w.frame_with(vec![button(b, false)], modifiers);
    w.rest();
}
#[test]
#[ignore = "Adjustable Blend grip picking, Shift, Alt, Flip, Reset and Cancel"]
fn menu_finish_blend_drag() {
    let tmp = std::env::temp_dir().join(format!("lamynus-blend-drag-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let (doc, ids) = rails();
    let make = || {
        let mut app = MatrixApp::new(doc.clone()).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        app.controller.select_objects(&ids).unwrap();
        let mut w = Window::new(app);
        w.icon(0, "Curve", 11);
        w
    };
    let mut w = make();
    let before = [grip(&w, 0), grip(&w, 1)];
    drag(&mut w, [-8., 5., 0.], [-4., 6., 0.], Modifiers::NONE);
    near(grip(&w, 0), before[0]);
    near(grip(&w, 1), before[1]);
    w.click(w.pos(before[0]), PointerButton::Primary);
    near(grip(&w, 0), before[0]);
    drag(&mut w, before[0], [0., -3., 0.], Modifiers::SHIFT);
    near(grip(&w, 0), [0., -3., 0.]);
    near(grip(&w, 1), [4., -1., 0.]);
    assert_eq!(w.app.controller.document().entities, doc.entities);
    w.app.controller.submit("Reset").unwrap();
    near(grip(&w, 0), before[0]);
    near(grip(&w, 1), before[1]);
    w.app.controller.submit("Flip1").unwrap();
    let preview = |w: &Window| {
        let s = w.app.controller.addon_session().unwrap();
        let lamynus_addon_abi::session::Geo::Nurbs { points, .. } = &s.reply.preview[0] else {
            panic!("preview")
        };
        points.clone()
    };
    near(preview(&w)[0], [-9., -3., 0.]);
    w.app.controller.cancel();
    assert_eq!(w.app.controller.document().entities, doc.entities);
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    drop(w);
    let mut w = make();
    drag(&mut w, before[0], [-1., -1., 0.], Modifiers::ALT);
    near(grip(&w, 0), [-1., -1., 0.]);
    let v = preview(&w);
    w.confirm();
    let r = w
        .app
        .controller
        .document()
        .history
        .recipes
        .values()
        .next()
        .unwrap();
    let out = r.outputs[0];
    for (a, b) in v.iter().zip(poles(&w.app.controller, out)) {
        near(*a, b);
    }
    move_and_check(&mut w.app.controller, ids[0], out);
    drop((w, host));
    fs::remove_dir_all(tmp).unwrap();
}

fn click_option(w: &mut Window, name: &str) {
    w.rest();
    let rect = w
        .app
        .command_option_token_rect(name)
        .unwrap_or_else(|| panic!("missing {name} {}", w.note()));
    w.click(rect.center(), PointerButton::Primary);
}
#[test]
#[ignore = "Blend AtAngle, adjustable selection modes and curvature graph via command options"]
fn menu_finish_blend_option_clicks() {
    let tmp = std::env::temp_dir().join(format!("lamynus-blend-opts-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let (doc, ids) = rails();
    let make = |slot| {
        let mut app = MatrixApp::new(doc.clone()).unwrap();
        app.controller.attach_addons(host.clone(), &names);
        let mut w = Window::new(app);
        w.icon(0, "Curve", slot);
        w
    };
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        let mut w = make(10);
        w.click(w.pos([-3.5, -3., 0.]), PointerButton::Primary);
        click_option(&mut w, "AtAngle");
        w.click(w.pos([4., 2.5, 0.]), PointerButton::Primary);
        assert!(w.note().contains("Point on first"), "{}", w.note());
        w.click(w.pos([-5., -3., 0.]), PointerButton::Primary);
        w.click_with(w.pos([-4., 1., 0.]), PointerButton::Primary, modifiers);
        let r = w
            .app
            .controller
            .document()
            .history
            .recipes
            .values()
            .next()
            .unwrap_or_else(|| panic!("{}", w.note()));
        let ps = poles(&w.app.controller, r.outputs[0]);
        near(ps[0], [-5., -3., 0.]);
        near(*ps.last().unwrap(), B);
        near(
            unit(sub(ps[1], ps[0])),
            unit([if modifiers.shift { 0. } else { 1. }, 4., 0.]),
        );
    }
    for join in [false, true] {
        let mut w = make(11);
        let p = [-4., -3., 0.];
        let q = [4., 3., 0.];
        for point in [p, q] {
            w.click(w.pos(point), PointerButton::Primary);
        }
        click_option(&mut w, "Trim");
        if join {
            click_option(&mut w, "Join");
        }
        assert_eq!(w.app.controller.document().entities, doc.entities);
        let lamynus_addon_abi::session::Geo::Nurbs { points, .. } =
            &w.app.controller.addon_session().unwrap().reply.preview[0]
        else {
            panic!()
        };
        near(points[0], p);
        near(*points.last().unwrap(), q);
        w.confirm();
        let c = &mut w.app.controller;
        assert_eq!(
            c.document().entities.len(),
            if join { 1 } else { 3 },
            "{}",
            c.prompt_text()
        );
        assert!(c.document().history.recipes.is_empty());
        if !join {
            for (i, expected) in [p, q].into_iter().enumerate() {
                let Geometry::Curve(Curve::Line { start, end, .. }) =
                    &c.document().entities[&ids[i]].geometry
                else {
                    panic!()
                };
                near(if i == 0 { *end } else { *start }, expected);
            }
        }
        c.undo().unwrap();
        assert_eq!(c.document().entities, doc.entities);
    }
    let mut w = make(11);
    click_option(&mut w, "Edges");
    w.click(w.pos([-3.5, -3., 0.]), PointerButton::Primary);
    assert!(w.note().contains("Select surface edge"), "{}", w.note());
    click_option(&mut w, "Curves");
    w.click(w.pos([-3.5, -3., 0.]), PointerButton::Primary);
    click_option(&mut w, "Point");
    let q = [4., -1., 0.];
    w.click(w.pos(q), PointerButton::Primary);
    assert!(w.note().contains("Adjust the blend"), "{}", w.note());
    click_option(&mut w, "ShowCurvature");
    let r = &w.app.controller.addon_session().unwrap().reply;
    assert!(r.preview.len() > 20, "{}", w.note());
    assert!(r.state["_handles"][1].is_null());
    w.confirm();
    let c = &mut w.app.controller;
    assert!(c.addon_session().is_none(), "{}", c.prompt_text());
    assert_eq!(c.document().entities.len(), 3);
    assert!(c.document().history.recipes.is_empty());
    let id = *c
        .document()
        .entities
        .keys()
        .find(|id| !ids.contains(id))
        .unwrap();
    let ps = poles(c, id);
    assert_eq!(ps.len(), 4);
    near(ps[0], A);
    near(ps[3], q);
    c.undo().unwrap();
    assert_eq!(c.document().entities, doc.entities);
    drop((w, host));
    fs::remove_dir_all(tmp).unwrap();
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "BlendCrv takes an explicit edge with primary click, preserving the parent"]
fn menu_finish_blend_edges() {
    let tmp = std::env::temp_dir().join(format!("lamynus-blend-edge-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&tmp).unwrap();
    let features = features();
    let names: Vec<_> = features
        .iter()
        .map(|(id, c)| FeatureName {
            id,
            command: c.as_deref(),
        })
        .collect();
    let host = replay_host(&tmp);
    let (mut doc, ids) = rails();
    doc.entities.remove(&ids[1]);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.attach_addons(host.clone(), &names);
    app.controller.submit("Box 6 4 5").unwrap();
    let src = app.controller.document().clone();
    assert_eq!(src.entities.len(), 2);
    app.controller.select_objects(&[]).unwrap();
    let mut w = Window::new(app);
    w.icon(0, "Curve", 11);
    click_option(&mut w, "Edges");
    w.click(w.pos([1.5, 0., 5.]), PointerButton::Primary);
    assert!(w.note().contains("Select second"), "{}", w.note());
    w.click(w.pos([-3.5, -3., 0.]), PointerButton::Primary);
    assert!(w.note().contains("Adjust the blend"), "{}", w.note());
    w.confirm();
    assert_eq!(
        w.app.controller.document().entities.len(),
        3,
        "{}",
        w.note()
    );
    for (id, e) in &src.entities {
        assert_eq!(w.app.controller.document().entities[id], *e);
    }
    let out = *w
        .app
        .controller
        .document()
        .entities
        .keys()
        .find(|id| !src.entities.contains_key(id))
        .unwrap();
    let v = poles(&w.app.controller, out);
    near(v[0], [0., 0., 5.]);
    near(*v.last().unwrap(), A);
    w.app.controller.undo().unwrap();
    assert_eq!(w.app.controller.document().entities, src.entities);
    drop((w, host));
    fs::remove_dir_all(tmp).unwrap();
}
