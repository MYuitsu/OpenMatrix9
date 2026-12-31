// SPDX-License-Identifier: LGPL-2.1-or-later
use eframe::egui;
use lamynus_app::ui::MatrixApp;
use lamynus_scene::camera::Viewport;

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn basic_curve_size_and_spacing_handles_change_preview_and_undo() {
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_app::session::{InvocationOrigin, gem_placement::ON_CURVE};
    use lamynus_scene::workspace::ViewId;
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
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_app::session::{InvocationOrigin, gem_placement::ON_CURVE_MULTI};
    use lamynus_scene::workspace::ViewId;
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
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_app::session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
    use lamynus_scene::workspace::ViewId;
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
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_app::session::{InvocationOrigin, gem_placement::LIST_ON_CURVE};
    use lamynus_scene::workspace::ViewId;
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
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_app::session::{InvocationOrigin, gem_placement::COUNT_ON_CURVE};
    use lamynus_scene::workspace::ViewId;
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
        lamynus_core::gem::gem_record(entity).map(|record| (entity, record))).unwrap();
    assert!((gem.0.placement.point([0.0; 3]).unwrap()[0] - 3.0).abs() < 0.02);
    assert!((gem.1.spec.length_mm - 3.0).abs() < 0.05);
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn advanced_girdle_cubes_and_rotation_handles_drag_the_mirrored_row() {
    use lamynus_app::session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    use lamynus_scene::{camera::Camera, workspace::ViewId};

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
        let right = lamynus_core::settings::cross(forward, camera.up);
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
        let tangent = lamynus_core::settings::cross(normal, radial);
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

fn gesture_frame(app: &mut MatrixApp, ctx: &egui::Context, mut events: Vec<egui::Event>, shift: bool) -> egui::FullOutput {
    events.insert(0, egui::Event::ModifiersChanged(egui::Modifiers { shift, ..Default::default() }));
    let mut out = ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440., 960.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    out.textures_delta.clear();
    out
}

fn top_point(app: &MatrixApp, point: [f64; 3]) -> egui::Pos2 {
    let view = lamynus_scene::workspace::ViewId::LookingDown;
    let r = app.view_rects[&view];
    let viewport = Viewport { origin: [r.min.x.into(), r.min.y.into()], size: [r.width().into(), r.height().into()] };
    let p = app.controller.workspace.views[&view].camera.project(point, viewport).unwrap().unwrap().screen;
    egui::pos2(p[0] as f32, p[1] as f32)
}

fn click_top(app: &mut MatrixApp, ctx: &egui::Context, point: [f64; 3], shift: bool) {
    let pos = top_point(app, point);
    gesture_frame(app, ctx, vec![egui::Event::PointerMoved(pos)], shift);
    for pressed in [true, false] {
        gesture_frame(app, ctx, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers { shift, ..Default::default() } }], shift);
    }
}

#[test]
fn flow_draws_base_line_with_shift_or_plane_from_opposite_corners() {
    use super::*;
    for surface in [false, true] {
        let spec = GemSpec::round(1., 0.62).unwrap();
        let mut gem = Entity::new("free", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        let id = gem.id;
        gem.placement = Transform::translation([0., 1., 0.]);
        gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(id)).as_extension().unwrap());
        let target = if surface {
            let plane = lamynus_core::surface_kernel::plane([-5., -5., 4.], [1., 0., 0.], [0., 1., 0.], 10., 10., &Limits::default()).unwrap();
            Entity::new("target", Geometry::Surface(plane), None)
        } else { line("rail", [-5., 5., 0.], [5., 5., 0.]) };
        let target_id = target.id;
        let mut doc = Document::with_template_tolerance("flow construction");
        for e in [gem, target] { doc.entities.insert(e.id, e); }
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        // The target plane's corners sit directly above the intended construction points.
        app.set_object_snaps_enabled(false);
        app.controller.dispatch(FLOW, InvocationOrigin::Menu).unwrap();
        app.controller.submit(if surface { "Plane" } else { "Line" }).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..5 { gesture_frame(&mut app, &ctx, vec![], false); }
        let (a, b, expected) = if surface { ([5., 5., 0.], [-5., -5., 0.], [0., 1., 4.]) }
            else { ([-5., 0., 0.], [5., 2., 0.], [0., 6., 0.]) };
        click_top(&mut app, &ctx, a, false);
        click_top(&mut app, &ctx, b, !surface);
        app.controller.gem_placement_pick_target(target_id).unwrap();
        assert_eq!(app.controller.gem_placement_session().unwrap().preview_count(), 1);
        app.controller.submit("").unwrap();
        let doc = app.controller.document();
        assert_eq!(doc.entities.len(), 2);
        let point = doc.entities[&id].placement.point([0.; 3]).unwrap();
        assert!(distance(point, expected) < 0.002, "plane={surface} point={point:?}");
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities[&id].placement, Transform::translation([0., 1., 0.]));
    }
}

#[test]
fn auto_pave_base_direction_uses_two_picks_on_an_inclined_surface() {
    use super::*;
    use lamynus_app::session::gem_pave::{PaveKind, PaveTool};
    let limits = Limits::default();
    let host = lamynus_core::surface_kernel::plane([-6., -4., 2.], [1., 0., 0.], [0., 0.8, 0.6], 12., 12., &limits).unwrap();
    let entity = Entity::new("inclined", Geometry::Surface(host), None);
    let id = entity.id;
    let mut doc = Document::with_template_tolerance("base direction");
    doc.entities.insert(id, entity);
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    for _ in 0..5 { gesture_frame(&mut app, &ctx, vec![], false); }
    app.controller.gem_pave_request_start_point().unwrap();
    click_top(&mut app, &ctx, [-1.2, 0.8, 5.6], false);
    assert!(app.controller.gem_pave_needs_start_point());
    assert!(app.controller.gem_pave_apply().is_err());
    let toward = [1.8, 3.2, 7.4];
    let pos = top_point(&app, toward);
    let out = gesture_frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)], false);
    let guides = out.shapes.iter().filter(|shape| matches!(&shape.shape, egui::Shape::Path(path)
        if path.closed && path.points.len() == 32)).count();
    assert!(guides >= 7, "expected centre and six adjacent circles, found {guides}");
    click_top(&mut app, &ctx, toward, false);
    assert!(!app.controller.gem_pave_needs_start_point());
    let session = app.controller.gem_pave_session().unwrap();
    let PaveKind::Stone(params) = &session.kind else { panic!("stone parameters"); };
    assert!((params.start_uv[0] - 0.4).abs() < 0.001 && (params.start_uv[1] - 0.5).abs() < 0.001, "{:?}", params.start_uv);
    assert!((params.angle_deg - 45.).abs() < 0.1, "{}", params.angle_deg);
    assert!(session.preview_count() > 1);
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn count_and_list_keep_three_stones_across_a_corner_when_dragging_position_and_spacing() {
    use super::*;
    use lamynus_scene::workspace::ViewId;
    for command in [COUNT_ON_CURVE, LIST_ON_CURVE] {
        let rail = Entity::new("corner", Geometry::Curve(Curve::Nurbs(lamynus_core::geometry::NurbsCurve {
            degree: 1, poles: vec![[-10., 0., 0.], [0., 0., 0.], [0., 10., 0.]],
            weights: vec![1.; 3], knots: vec![0., 0., 0.5, 1., 1.],
            domain: [0., 1.], periodic: false, reversed: false, seam: None,
        })), None);
        let id = rail.id;
        let mut doc = Document::with_template_tolerance("corner");
        doc.entities.insert(id, rail);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(command, InvocationOrigin::Menu).unwrap();
        if command == COUNT_ON_CURVE {
            app.controller.submit("Count=3").unwrap();
        } else {
            app.controller.submit("Sizes=2,1.5,2").unwrap();
        }
        for option in ["Position=25", "CuletDir=Down", "Spacing=0.2"] { app.controller.submit(option).unwrap(); }
        let ctx = egui::Context::default();
        for _ in 0..4 { gesture_frame(&mut app, &ctx, vec![], false); }
        let drag = |app: &mut MatrixApp, from, to| {
            let button = |pos, pressed| egui::Event::PointerButton { pos, pressed,
                button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE };
            gesture_frame(app, &ctx, vec![egui::Event::PointerMoved(from), button(from, true)], false);
            gesture_frame(app, &ctx, vec![egui::Event::PointerMoved(to)], false);
            gesture_frame(app, &ctx, vec![button(to, false)], false);
            gesture_frame(app, &ctx, vec![], false);
        };
        let view = ViewId::LookingDown as u8;
        let start = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view)))).unwrap().center();
        let target = top_point(&app, [-3., 0., 0.]);
        drag(&mut app, start, target);
        let spacing = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view, "Spacing")))).unwrap().center();
        let delta = top_point(&app, [0.34, 0., 0.]) - top_point(&app, [0.; 3]);
        drag(&mut app, spacing, spacing + delta);
        let session = app.controller.gem_placement_session().unwrap();
        assert!((session.gap_mm - 0.5).abs() < 1e-6, "{command}: {}", session.gap_mm);
        let row = &session.plans[0].stations;
        assert_eq!(row.len(), 3);
        assert!((row[0].point[0] + 3.).abs() < 0.02 && row[2].point[1] > 0.);
        app.controller.submit("").unwrap();
        assert_eq!(gem_ids(&app.controller).len(), 3);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }
}

#[test]
fn auto_pave_picks_curve_boundary_and_external_seed_in_viewport() {
    use super::*;
    use lamynus_app::session::gem_pave::{PaveKind, PaveTool};
    use lamynus_core::gem_pave::{PaveStart, closed_polygon};
    let host = lamynus_core::surface_kernel::plane([-6., -6., 0.], [1., 0., 0.], [0., 1., 0.], 12., 12., &Limits::default()).unwrap();
    let surface = Entity::new("plane", Geometry::Surface(host), None);
    let guide = line("guide", [-4., 3., 0.], [4., 3., 0.]);
    let edge = Entity::new("boundary", Geometry::Curve(closed_polygon(&[
        [-5., -5., 0.], [5., -5., 0.], [5., 5., 0.], [-5., 5., 0.]
    ]).unwrap()), None);
    let spec = GemSpec::round(1., 0.62).unwrap();
    let mut gem = Entity::new("seed", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem.id)).as_extension().unwrap());
    let (host_id, guide_id, edge_id, seed_id) = (surface.id, guide.id, edge.id, gem.id);
    let mut doc = Document::with_template_tolerance("auto pave inputs");
    for e in [surface, guide, edge, gem] { doc.entities.insert(e.id, e); }
    let mut app = MatrixApp::new(doc).unwrap();
    app.controller.select_objects(&[host_id]).unwrap();
    app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Menu).unwrap();
    let ctx = egui::Context::default();
    for _ in 0..5 { gesture_frame(&mut app, &ctx, vec![], false); }
    for (option, point) in [("AttractorCurve", [0., 3., 0.]), ("EdgeCurves", [5., 0., 0.]), ("SeedGems", [0.; 3])] {
        app.controller.submit(option).unwrap();
        assert!(app.controller.gem_pave_apply().is_err());
        click_top(&mut app, &ctx, point, false);
        app.controller.submit("").unwrap_or_else(|err| panic!("{option}: {err:?}"));
    }
    let session = app.controller.gem_pave_session().unwrap();
    assert_eq!(session.attractor_source, Some(guide_id));
    assert_eq!(session.edge_sources, [edge_id]);
    assert_eq!(session.gems, [seed_id]);
    let PaveKind::Stone(params) = &session.kind else { panic!("stone parameters"); };
    assert_eq!(params.start, PaveStart::SeedGems);
    assert!(session.preview_count() > 0);
    for s in &session.layout.as_ref().unwrap().stations {
        assert!(s.point[0].abs() < 5. && s.point[1].abs() < 5.);
        assert!(s.point[0].hypot(s.point[1]) >= 0.5 + s.spec.length_mm * 0.5);
    }
    app.controller.submit("").unwrap();
    app.controller.select_objects(&[host_id]).unwrap();
    app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Menu).unwrap();
    assert_eq!(app.controller.gem_pave_session().unwrap().gems, [seed_id]);
    app.controller.submit("Cancel").unwrap();
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 4);
}

#[cfg(feature = "occt-brep")]
#[test]
fn pave_sphere_select_srf_uses_the_clicked_sphere_center_and_radius() {
    use super::*;
    use lamynus_app::session::gem_pave::PaveTool;
    let center = [3., -1., 2.];
    let mut app = MatrixApp::new(Document::with_template_tolerance("select srf")).unwrap();
    app.controller.solid_sphere_points(center, 4.).unwrap();
    let host = *app.controller.document().entities.keys().next().unwrap();
    app.controller.dispatch(PaveTool::Sphere.command(), InvocationOrigin::Menu).unwrap();
    app.controller.submit("Count=8").unwrap();
    let ctx = egui::Context::default();
    for _ in 0..5 { gesture_frame(&mut app, &ctx, vec![], false); }
    let out = gesture_frame(&mut app, &ctx, vec![], false);
    let pos = out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.job.text == "Select Srf" => Some(t.visual_bounding_rect().center()),
        _ => None,
    }).expect("Select Srf button");
    gesture_frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)], false);
    for pressed in [true, false] {
        gesture_frame(&mut app, &ctx, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE }], false);
    }
    assert!(app.controller.gem_pave_needs_surface());
    click_top(&mut app, &ctx, [4., -2., 2.], false);
    let session = app.controller.gem_pave_session().unwrap();
    assert_eq!(session.surface, Some(host));
    let check = |placement: Transform| {
        let point = placement.point([0.; 3]).unwrap();
        let radius = (0..3).map(|i| (point[i] - center[i]).powi(2)).sum::<f64>().sqrt();
        assert!((radius - 4.).abs() < 1e-6, "{point:?}");
    };
    assert_eq!(session.preview_count(), 8);
    for gem in session.sphere.as_ref().unwrap() { check(gem.placement); }
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.document().entities.len(), 9);
    for e in app.controller.document().entities.values().filter(|e| e.id != host) { check(e.placement); }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}
