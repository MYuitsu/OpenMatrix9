// SPDX-License-Identifier: LGPL-2.1-or-later
use eframe::egui;
use om9_app::ui::MatrixApp;
use om9_scene::camera::Viewport;

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn basic_curve_size_and_spacing_handles_change_preview_and_undo() {
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_app::session::{InvocationOrigin, gem_placement::ON_CURVE};
    use om9_scene::workspace::ViewId;
    let curve = Entity::new("curve", Geometry::Curve(Curve::Line {
        start: [-10., 0., 0.], end: [10., 0., 0.], domain: [0., 1.],
    }), None);
    let id = curve.id;
    let mut document = Document::with_template_tolerance("basic gem handles");
    document.entities.insert(id, curve);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    let app = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
        output.textures_delta.clear();
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![]); frame(vec![]);
    let view_id = ViewId::LookingDown;
    for key in ["Size", "Spacing", "EndSize"] {
        if key == "EndSize" { app.borrow_mut().controller.submit("TaperGems=Yes").unwrap(); }
        frame(vec![]);
        let handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, key)))).unwrap().center();
        let before = {
            let app = app.borrow();
            let session = app.controller.gem_placement_session().unwrap();
            match key { "Size" => session.spec.length_mm, "Spacing" => distance(session.plans[0].stations[0].point, session.plans[0].stations[1].point) - session.spec.length_mm,
                _ => session.end_spec.as_ref().unwrap().length_mm }
        };
        let direction = {
            let app = app.borrow();
            let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let camera = &app.controller.workspace.views[&view_id].camera;
            let point = station.point;
            let next = std::array::from_fn(|i| point[i] + station.transform.0[i][0]);
            let a = camera.project(point, viewport).unwrap().unwrap().screen;
            let b = camera.project(next, viewport).unwrap().unwrap().screen;
            egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized()
        };
        let target = handle + direction * 6.0;
        frame(vec![egui::Event::PointerMoved(handle), button(handle, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        let app = app.borrow();
        let session = app.controller.gem_placement_session().unwrap();
        let after = match key { "Size" => session.spec.length_mm, "Spacing" => distance(session.plans[0].stations[0].point, session.plans[0].stations[1].point) - session.spec.length_mm,
            _ => session.end_spec.as_ref().unwrap().length_mm };
        assert!(after > before, "{key}: {before} -> {after}");
    }
    frame(vec![]);
    let roll = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-angle-rect", view_id as u8, "Roll")))).unwrap().center();
    let center = {
        let app = app.borrow();
        let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let p = app.controller.workspace.views[&view_id].camera.project(station.point, viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let d = roll - center;
    let target = center + egui::vec2(-d.y, d.x);
    frame(vec![egui::Event::PointerMoved(roll), button(roll, true)]);
    frame(vec![egui::Event::PointerMoved(target)]);
    frame(vec![button(target, false)]);
    assert!(app.borrow().controller.gem_placement_session().unwrap().params.rotation_deg.abs() > 45.0);
    frame(vec![]);
    let side = ViewId::ThroughFinger;
    let z_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", side as u8, "ZOffset")))).unwrap().center();
    let (before_z, z_target) = {
        let app = app.borrow();
        let session = app.controller.gem_placement_session().unwrap();
        let station = &session.plans[0].stations[0];
        let rect = app.view_rects[&side];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let camera = &app.controller.workspace.views[&side].camera;
        let next = std::array::from_fn(|i| station.point[i] + station.axis[i]);
        let a = camera.project(station.point, viewport).unwrap().unwrap().screen;
        let b = camera.project(next, viewport).unwrap().unwrap().screen;
        let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
        (session.params.z_offset_mm, z_handle + direction * 6.0)
    };
    frame(vec![egui::Event::PointerMoved(z_handle), button(z_handle, true)]);
    frame(vec![egui::Event::PointerMoved(z_target)]);
    frame(vec![button(z_target, false)]);
    assert!(app.borrow().controller.gem_placement_session().unwrap().params.z_offset_mm > before_z);
    let mut app = app.borrow_mut();
    let preview: Vec<_> = app.controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.transform).collect();
    app.controller.submit("").unwrap();
    assert!(app.controller.document().entities.len() > 1);
    for transform in preview {
        assert!(app.controller.document().entities.values().any(|entity| entity.id != id && entity.placement == transform));
    }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn multi_start_handle_drag_updates_preview_and_undo() {
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_app::session::{InvocationOrigin, gem_placement::ON_CURVE_MULTI};
    use om9_scene::workspace::ViewId;
    let line = |y| Entity::new("curve", Geometry::Curve(Curve::Line {
        start: [-5., y, 0.], end: [5., y, 0.], domain: [0., 1.],
    }), None);
    let a = line(0.);
    let b = line(3.);
    let ids = [a.id, b.id];
    let mut document = Document::with_template_tolerance("multi handles");
    document.entities.insert(a.id, a);
    document.entities.insert(b.id, b);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&ids).unwrap();
    app.controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("CuletDir=Down").unwrap();
    let app = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
        output.textures_delta.clear();
    };
    frame(vec![]); frame(vec![]);
    let view_id = ViewId::LookingDown;
    let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-row-limit-rect", view_id as u8, 0usize)))).unwrap().center();
    let target = {
        let app = app.borrow();
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let p = app.controller.workspace.views[&view_id].camera.project([-2., 0., 0.], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
    frame(vec![egui::Event::PointerMoved(target)]);
    frame(vec![button(target, false)]);
    frame(vec![]);
    let size_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "Size")))).unwrap().center();
    let (before_size, size_target) = {
        let app = app.borrow();
        let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let camera = &app.controller.workspace.views[&view_id].camera;
        let point = station.point;
        let next = std::array::from_fn(|i| point[i] + station.transform.0[i][0]);
        let a = camera.project(point, viewport).unwrap().unwrap().screen;
        let b = camera.project(next, viewport).unwrap().unwrap().screen;
        let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
        (station.spec.length_mm, size_handle + direction * 8.0)
    };
    frame(vec![egui::Event::PointerMoved(size_handle), button(size_handle, true)]);
    frame(vec![egui::Event::PointerMoved(size_target)]);
    frame(vec![button(size_target, false)]);
    frame(vec![]);
    let row_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "RowSpacing")))).unwrap().center();
    let (before_spacing, row_target) = {
        let app = app.borrow();
        let session = app.controller.gem_placement_session().unwrap();
        let first = &session.plans[0].stations[0];
        let other = &session.plans[1].stations[0];
        let separation: [f64; 3] = std::array::from_fn(|i| other.point[i] - first.point[i]);
        let along = (0..3).map(|i| separation[i] * first.tangent[i]).sum::<f64>();
        let delta: [f64; 3] = std::array::from_fn(|i| separation[i] - along * first.tangent[i]);
        let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
        let point = first.point;
        let next = std::array::from_fn(|i| point[i] + delta[i] / length);
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let camera = &app.controller.workspace.views[&view_id].camera;
        let a = camera.project(point, viewport).unwrap().unwrap().screen;
        let b = camera.project(next, viewport).unwrap().unwrap().screen;
        let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
        (length, row_handle + direction * 6.0)
    };
    frame(vec![egui::Event::PointerMoved(row_handle), button(row_handle, true)]);
    frame(vec![egui::Event::PointerMoved(row_target)]);
    frame(vec![button(row_target, false)]);
    let mut app = app.borrow_mut();
    let session = app.controller.gem_placement_session().unwrap();
    assert!((100.0 * session.plans[0].range[0] / session.plans[0].total_length_mm - 30.0).abs() < 0.1);
    assert!((session.plans[0].range[0] - 3.0).abs() < 0.02);
    assert!(session.spec.length_mm > before_size);
    let first = &session.plans[0].stations[0];
    let other = &session.plans[1].stations[0];
    let separation: [f64; 3] = std::array::from_fn(|i| other.point[i] - first.point[i]);
    let along = (0..3).map(|i| separation[i] * first.tangent[i]).sum::<f64>();
    let normal: [f64; 3] = std::array::from_fn(|i| separation[i] - along * first.tangent[i]);
    assert!(distance(normal, [0.; 3]) > before_spacing);
    app.controller.submit("").unwrap();
    assert!(app.controller.document().entities.len() > 2);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 2);
}

#[test]
fn advanced_start_handle_drag_updates_preview_and_undo() {
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_app::session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
    use om9_scene::workspace::ViewId;
    let path = Entity::new("curve", Geometry::Curve(Curve::Line {
        start: [-5., 0., 0.], end: [5., 0., 0.], domain: [0., 1.],
    }), None);
    let id = path.id;
    let mut document = Document::with_template_tolerance("advanced handles");
    document.entities.insert(id, path);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("CuletDir=Down").unwrap();
    let workbench = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
            egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| workbench.borrow_mut().show(ui));
        output.textures_delta.clear();
    };
    frame(vec![]); frame(vec![]);
    let view_id = ViewId::LookingDown;
    let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-row-limit-rect", view_id as u8, 0usize)))).unwrap().center();
    let target = {
        let app = workbench.borrow();
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let p = app.controller.workspace.views[&view_id].camera.project([-2., 0., 0.], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
    frame(vec![egui::Event::PointerMoved(target)]);
    frame(vec![button(target, false)]);
    let app = workbench.borrow();
    let session = app.controller.gem_placement_session().unwrap();
    assert!((100.0 * session.plans[0].range[0] / session.plans[0].total_length_mm - 30.0).abs() < 0.1);
    assert!((session.plans[0].range[0] - 3.0).abs() < 0.02);
    drop(app);
    frame(vec![]);
    let end = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(
        ("gem-row-limit-rect", view_id as u8, 1usize)))).unwrap().center();
    let target_end = {
        let app = workbench.borrow();
        let rect = app.view_rects[&view_id];
        let vp = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
        let p = app.controller.workspace.views[&view_id].camera.project([2., 0., 0.], vp).unwrap().unwrap();
        egui::pos2(p.screen[0] as f32, p.screen[1] as f32)
    };
    frame(vec![egui::Event::PointerMoved(end), button(end, true)]);
    frame(vec![egui::Event::PointerMoved(target_end)]);
    frame(vec![button(target_end, false)]);
    let mut app = workbench.borrow_mut();
    let range = app.controller.gem_placement_session().unwrap().plans[0].range;
    assert!((range[0] - 3.).abs() < 0.02 && (range[1] - 7.).abs() < 0.02, "{range:?}");
    app.controller.submit("").unwrap();
    assert!(app.controller.document().entities.len() > 1);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn list_position_handle_drag_routes_through_full_workbench() {
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_app::session::{InvocationOrigin, gem_placement::LIST_ON_CURVE};
    use om9_scene::workspace::ViewId;
    let path = Entity::new("curve", Geometry::Curve(Curve::Line {
        start: [-5.0, 0.0, 0.0], end: [5.0, 0.0, 0.0], domain: [0.0, 1.0],
    }), None);
    let id = path.id;
    let mut document = Document::with_template_tolerance("list workbench");
    document.entities.insert(id, path);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Sizes=2,1").unwrap();
    app.controller.submit("CuletDir=Down").unwrap();
    let app = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let raw = egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
        output.textures_delta.clear();
    };
    frame(vec![]);
    frame(vec![]);
    let view_id = ViewId::LookingDown;
    let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view_id as u8)))).unwrap().center();
    let target = {
        let app = app.borrow();
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let p = app.controller.workspace.views[&view_id].camera.project([-2.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
    frame(vec![egui::Event::PointerMoved(target)]);
    frame(vec![button(target, false)]);
    let mut app = app.borrow_mut();
    let session = app.controller.gem_placement_session().unwrap();
    assert!((session.list_position - 30.0).abs() < 0.1);
    assert!((session.plans[0].stations[0].point[0] + 2.0).abs() < 0.02);
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 3);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn count_position_drag_routes_through_full_workbench() {
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_app::session::{InvocationOrigin, gem_placement::COUNT_ON_CURVE};
    use om9_scene::workspace::ViewId;
    let path = Entity::new("curve", Geometry::Curve(Curve::Line {
        start: [-5.0, 0.0, 0.0], end: [5.0, 0.0, 0.0], domain: [0.0, 1.0],
    }), None);
    let id = path.id;
    let mut document = Document::with_template_tolerance("count workbench");
    document.entities.insert(id, path);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("CuletDir=Down").unwrap();
    let app = std::cell::RefCell::new(app);
    let ctx = egui::Context::default();
    let frame = |events: Vec<egui::Event>| {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let raw = egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
        output.textures_delta.clear();
    };
    frame(vec![]);
    frame(vec![]);
    let view_id = ViewId::LookingDown;
    let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view_id as u8))))
        .expect("position handle on the workbench").center();
    let target = {
        let app = app.borrow();
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let view = &app.controller.workspace.views[&view_id];
        let p = view.camera.project([3.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32, p[1] as f32)
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
    frame(vec![egui::Event::PointerMoved(target)]);
    frame(vec![button(target, false)]);
    frame(vec![]);
    let size = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "Size"))))
        .expect("size handle on the workbench").center();
    let delta = {
        let app = app.borrow();
        let rect = app.view_rects[&view_id];
        let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
        let camera = &app.controller.workspace.views[&view_id].camera;
        let a = camera.project([0.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        let b = camera.project([0.5, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32)
    };
    frame(vec![egui::Event::PointerMoved(size), button(size, true)]);
    frame(vec![egui::Event::PointerMoved(size + delta)]);
    frame(vec![button(size + delta, false)]);
    {
        let app = app.borrow();
        let session = app.controller.gem_placement_session().expect("builder remains open");
        assert!((session.count_position - 80.0).abs() < 0.1, "position: {}", session.count_position);
        assert!((session.plans[0].stations[0].point[0] - 3.0).abs() < 0.02);
        assert!((session.spec.length_mm - 3.0).abs() < 0.05, "size: {}", session.spec.length_mm);
    }
    let mut app = app.borrow_mut();
    app.controller.submit("").unwrap();
    let gem = app.controller.document().entities.values().find_map(|entity|
        om9_core::gem::gem_record(entity).map(|record| (entity, record))).unwrap();
    assert!((gem.0.placement.point([0.0; 3]).unwrap()[0] - 3.0).abs() < 0.02);
    assert!((gem.1.spec.length_mm - 3.0).abs() < 0.05);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn advanced_girdle_cubes_and_rotation_handles_drag_the_mirrored_row() {
    use om9_app::session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
    use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use om9_scene::{camera::Camera, workspace::ViewId};

    let path = Entity::new("rail", Geometry::Curve(Curve::Line {
        start: [-6., 0., 0.], end: [6., 0., 0.], domain: [0., 1.],
    }), None);
    let id = path.id;
    let mut document = Document::with_template_tolerance("Advanced girdle controls");
    document.entities.insert(id, path);
    let mut app = MatrixApp::new(document).unwrap();
    let across = ViewId::LookingDown;
    let along = ViewId::SideView;
    app.controller.workspace.views.get_mut(&across).unwrap().camera =
        Camera::orthographic([0., -24., 60.], [0.; 3], [0., 1., 0.], 9.).unwrap();
    app.controller.workspace.views.get_mut(&along).unwrap().camera =
        Camera::perspective([14., -4., 6.], [0.; 3], [0., 0., 1.], 0.58).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Menu).unwrap();
    for option in ["CuletDir=Down", "Start=10", "End=45", "Mirror=Yes", "Size=1.6", "Spacing=0.25", "SpacingMethod=Fixed"] {
        app.controller.submit(option).unwrap();
    }
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, mut events: Vec<egui::Event>, shift| {
        events.insert(0, egui::Event::ModifiersChanged(egui::Modifiers { shift, ..Default::default() }));
        let mut out = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400., 960.))),
            focused: true, events, ..Default::default()
        }, |ui| app.show(ui));
        out.textures_delta.clear();
    };
    let drag = |app: &mut MatrixApp, start, end, shift| {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers { shift, ..Default::default() },
        };
        frame(app, vec![egui::Event::PointerMoved(start), button(start, true)], shift);
        frame(app, vec![egui::Event::PointerMoved(end)], shift);
        frame(app, vec![button(end, false)], shift);
        frame(app, vec![], false);
    };
    let project = |app: &MatrixApp, view, p| {
        let rect = app.view_rects[&view];
        let vp = Viewport { origin: [rect.min.x.into(), rect.min.y.into()],
            size: [rect.width().into(), rect.height().into()] };
        let a = app.controller.workspace.views[&view].camera.project(p, vp).unwrap().unwrap().screen;
        egui::pos2(a[0] as f32, a[1] as f32)
    };
    // Measure screen scale with a unit vector parallel to the camera's image plane.
    let lift = |app: &MatrixApp, view, anchor: [f64; 3], axis: [f64; 3]| {
        let camera = &app.controller.workspace.views[&view].camera;
        let forward = std::array::from_fn(|i| camera.target[i] - camera.eye[i]);
        let right = om9_core::settings::cross(forward, camera.up);
        let len = distance(right, [0.;3]);
        let unit = std::array::from_fn(|i| anchor[i] + right[i] / len);
        let px = project(app, view, unit).distance(project(app, view, anchor));
        std::array::from_fn(|i| anchor[i] + 40.0 * axis[i] / f64::from(px))
    };
    let hit = |view: ViewId, kind: &str, name: &str| {
        ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new((kind, view as u8, name))))
    };
    for _ in 0..3 { frame(&mut app, vec![], false); }
    for key in ["EndSize", "EndYOffset", "EndZOffset"] {
        assert!(hit(across, "gem-count-linear-rect", key).is_none());
    }
    for option in ["TaperDiameter=On", "TaperYOffset=On", "TaperZOffset=On"] { app.controller.submit(option).unwrap(); }
    frame(&mut app, vec![], false);

    // Diameter changes twice the displacement at the girdle. Spacing measures
    // from the first stone's east edge and has unit gain.
    for (key, outward) in [("Size", 0.22), ("EndSize", -0.28), ("Spacing", 0.18)] {
        let session = app.controller.gem_placement_session().unwrap();
        let stations = &session.plans[0].stations;
        let station = &stations[if key == "EndSize" { stations.len() / 2 } else { 0 }];
        let diameter = station.spec.length_mm;
        let gap = 0.25;
        let before = if key == "Spacing" { gap } else if key == "Size" { session.spec.length_mm }
            else { session.end_spec.as_ref().unwrap().length_mm };
        let anchor = station.transform.point([diameter / 2. + if key == "Spacing" { gap } else { 0. }, 0., 0.]).unwrap();
        let side = if key == "Spacing" { -1. } else { 1. };
        let tip = lift(&app, across, anchor, [0., side, 0.]);
        let start = hit(across, "gem-count-linear-rect", key).expect(key).center();
        assert!(start.distance(project(&app, across, tip)) < 0.15, "{key} marker");
        let target = project(&app, across, [tip[0]+outward, tip[1], tip[2]]);
        drag(&mut app, start, target, false);
        let session = app.controller.gem_placement_session().unwrap();
        let after = if key == "Spacing" {
            let pair = &session.plans[0].stations[..2];
            distance(pair[0].point, pair[1].point) - 0.5 * (pair[0].spec.length_mm + pair[1].spec.length_mm)
        } else if key == "Size" { session.spec.length_mm }
            else { session.end_spec.as_ref().unwrap().length_mm };
        let expected = ((before + outward * if key == "Spacing" { 1. } else { 2. }) * 10.).trunc() / 10.;
        assert!((after - expected).abs() < 1e-6, "{key}: {after} vs {expected}");
    }
    // Roll and Tilt act on the full row, including its reflected half. Project
    // known 3D arcs instead of assuming a quarter-turn on screen is 90 degrees.
    for (key, view, change, expected, shift) in [("Tilt", along, 21.36_f64, 21.3, false),
        ("Roll", across, 29.4_f64, 25.0, true)] {
        let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
        let axis = |n: usize| std::array::from_fn(|i| station.transform.0[i][n]);
        let (radial, normal, radius) = if key == "Roll" {
            (axis(1), axis(2), station.spec.width_mm / 2.)
        } else { (axis(2), axis(0), station.spec.crown_height_mm + station.spec.girdle_mm * 0.5) };
        let anchor = std::array::from_fn(|i| station.point[i] + radius * radial[i]);
        let tip = lift(&app, view, anchor, radial);
        let start = hit(view, "gem-count-angle-rect", key).expect(key).center();
        assert!(start.distance(project(&app, view, tip)) < 0.15, "{key} marker");
        let tangent = om9_core::settings::cross(normal, radial);
        let radius = distance(tip, station.point);
        let (sn, cs) = change.to_radians().sin_cos();
        let target = std::array::from_fn(|i| station.point[i] + radius * (cs * radial[i] + sn * tangent[i]));
        let end = project(&app, view, target);
        drag(&mut app, start, end, shift);
        let session = app.controller.gem_placement_session().unwrap();
        let actual = if key == "Roll" { session.params.rotation_deg } else { session.count_tilt_deg };
        assert!((actual - expected).abs() < 1e-6, "{key}: {actual}");
    }

    for (key, end, axis, delta, snapped, shift) in [("YOffset", false, 1, 0.65, 0.6, false),
        ("ZOffset", false, 2, -0.72, -0.7, false), ("EndYOffset", true, 1, -0.91, -0.8, true),
        ("EndZOffset", true, 2, 0.83, 0.8, true)] {
        let session = app.controller.gem_placement_session().unwrap();
        let stations = &session.plans[0].stations;
        let station = &stations[if end { stations.len() / 2 } else { 0 }];
        let sign = if axis == 1 { 1. } else { -1. };
        let anchor = station.transform.point([0., sign * station.spec.width_mm / 2., 0.]).unwrap();
        let view = if axis == 1 { across } else { along };
        let raised = std::array::from_fn(|i| if axis == 1 { station.transform.0[i][2] } else { -station.transform.0[i][1] });
        let tip = lift(&app, view, anchor, raised);
        let start = hit(view, "gem-count-linear-rect", key).expect(key).center();
        assert!(start.distance(project(&app, view, tip)) < 0.15, "{key} handle position");
        let before: Vec<_> = stations.iter().map(|s| s.point).collect();
        let shifted = std::array::from_fn(|i| tip[i] + station.transform.0[i][axis] * delta);
        let target = project(&app, view, shifted);
        drag(&mut app, start, target, shift);
        let stations = &app.controller.gem_placement_session().unwrap().plans[0].stations;
        assert_eq!(before.len(), stations.len());
        for (i, (stone, p)) in stations.iter().zip(before).enumerate() {
            let t = i.min(stations.len() - 1 - i) as f64 / (stations.len() / 2) as f64;
            let mut world = p;
            world[axis] += snapped * if end { t } else { 1. - t };
            assert!(distance(world, stone.point) < 1e-6, "{key} station {i}: {:?} vs {world:?}", stone.point);
        }
    }
    let session = app.controller.gem_placement_session().unwrap();
    let preview: Vec<_> = session.plans[0].stations.iter().map(|s| s.transform).collect();
    let (tilt, roll) = (21.3_f64.to_radians(), 25_f64.to_radians());
    for tr in &preview {
        let east = [tr.0[0][0], tr.0[1][0], tr.0[2][0]];
        let up = [tr.0[0][2], tr.0[1][2], tr.0[2][2]];
        assert!(distance(up, [0., -tilt.sin(), tilt.cos()]) < 0.001);
        assert!(distance(east, [roll.cos(), roll.sin()*tilt.cos(), roll.sin()*tilt.sin()]) < 0.001);
    }
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), preview.len() + 1);
    for tr in preview { assert!(app.controller.document().entities.values().any(|e| e.placement == tr)); }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}
